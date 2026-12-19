use crate::ai::api::stream_api_completion;
use crate::ai::{build_raw_context_text, cli, collect_basket_images, ImageAttachment};
use crate::db::Database;
use crate::models::{AiStreamEvent, AppSettings, EngineRef, ScratError, ScratResult};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Instant;
use tauri::{AppHandle, Emitter, Manager};
use tokio::sync::oneshot;

#[derive(Default)]
pub struct ActiveGenerationState {
    pub cancel_tokens: Mutex<HashMap<String, oneshot::Sender<()>>>,
}

impl ActiveGenerationState {
    pub fn register(&self, request_id: &str) -> oneshot::Receiver<()> {
        let (tx, rx) = oneshot::channel();
        self.cancel_tokens
            .lock()
            .unwrap()
            .insert(request_id.to_string(), tx);
        rx
    }

    pub fn cancel(&self, request_id: &str) -> bool {
        if let Some(tx) = self.cancel_tokens.lock().unwrap().remove(request_id) {
            let _ = tx.send(());
            true
        } else {
            false
        }
    }

    pub fn clear(&self, request_id: &str) {
        self.cancel_tokens.lock().unwrap().remove(request_id);
    }
}

fn check_quota(db: &Database, settings: &AppSettings) -> ScratResult<()> {
    if settings.monthly_token_quota > 0 {
        let usage = db.get_usage_summary()?;
        if usage.month_tokens as u64 >= settings.monthly_token_quota {
            return Err(ScratError::Ai(format!(
                "Plafond mensuel personnel atteint ({} / {} tokens).",
                usage.month_tokens, settings.monthly_token_quota
            )));
        }
    }
    Ok(())
}

fn resolve_explicit_model(settings: &AppSettings, engine_ref: &EngineRef) -> Option<String> {
    if engine_ref.engine_type == "cli" {
        let cfg = settings
            .cli_configs
            .iter()
            .find(|c| c.id == engine_ref.engine_id)?;
        let candidate = if !engine_ref.model.trim().is_empty() {
            engine_ref.model.trim()
        } else {
            cfg.selected_model.trim()
        };
        if candidate.is_empty() || candidate == cfg.command || candidate == cfg.name {
            None
        } else {
            Some(candidate.to_string())
        }
    } else {
        let prov = settings
            .api_configs
            .iter()
            .find(|a| a.id == engine_ref.engine_id)?;
        let candidate = if !engine_ref.model.trim().is_empty() {
            engine_ref.model.trim()
        } else if !prov.selected_model.trim().is_empty() {
            prov.selected_model.trim()
        } else {
            prov.default_model.trim()
        };
        if candidate.is_empty() {
            None
        } else {
            Some(candidate.to_string())
        }
    }
}

fn emit_stream(
    app: &AppHandle,
    request_id: &str,
    mode: &str,
    chunk: &str,
    done: bool,
    error: Option<String>,
    engine_label: Option<String>,
    fallback_used: bool,
) {
    let _ = app.emit(
        "ai-stream-event",
        AiStreamEvent {
            request_id: request_id.to_string(),
            mode: mode.to_string(),
            chunk: chunk.to_string(),
            done,
            error,
            engine_label,
            fallback_used,
        },
    );
}

async fn invoke_single_engine(
    app: &AppHandle,
    request_id: &str,
    mode: &str,
    settings: &AppSettings,
    engine_ref: &EngineRef,
    system_prompt: &str,
    user_prompt: &str,
    images: &[ImageAttachment],
    fallback_used: bool,
) -> ScratResult<(String, i64, i64, f64, String, String)> {
    if engine_ref.engine_type == "cli" {
        let cfg = settings
            .cli_configs
            .iter()
            .find(|c| c.id == engine_ref.engine_id)
            .ok_or_else(|| ScratError::Ai(format!("CLI inconnu : {}", engine_ref.engine_id)))?;

        let combined = format!("{}\n\n---\n\n{}", system_prompt, user_prompt);
        let selected = resolve_explicit_model(settings, engine_ref);

        let initial_label = match selected.as_deref() {
            Some(m) => format!("{} · {}", m, cfg.name),
            None => cfg.name.clone(),
        };
        let req_id = request_id.to_string();
        let mode_str = mode.to_string();
        let app_c = app.clone();
        let lbl_c = initial_label.clone();

        let (output, detected_model) =
            cli::run_cli_streaming(cfg, selected.as_deref(), &combined, |chunk| {
                emit_stream(
                    &app_c,
                    &req_id,
                    &mode_str,
                    chunk,
                    false,
                    None,
                    Some(lbl_c.clone()),
                    fallback_used,
                );
            })
            .await?;

        let resolved_model = detected_model.unwrap_or_else(|| selected.unwrap_or_default());
        let final_label = if !resolved_model.is_empty() {
            format!("{} · {}", resolved_model, cfg.name)
        } else {
            cfg.name.clone()
        };

        let input_tokens = (combined.len() / 4) as i64;
        let output_tokens = (output.len() / 4) as i64;
        return Ok((output, input_tokens, output_tokens, 0.0, final_label, resolved_model));
    }

    let provider = settings
        .api_configs
        .iter()
        .find(|a| a.id == engine_ref.engine_id)
        .ok_or_else(|| ScratError::Ai(format!("Fournisseur API inconnu : {}", engine_ref.engine_id)))?;

    let model_name = resolve_explicit_model(settings, engine_ref)
        .unwrap_or_else(|| provider.default_model.clone());
    let label = format!("{} · {}", model_name, provider.name);

    let messages: Vec<Value> = vec![json!({
        "role": "user",
        "content": user_prompt
    })];

    let req_id = request_id.to_string();
    let mode_str = mode.to_string();
    let app_c = app.clone();
    let lbl_c = label.clone();

    let turn_out = stream_api_completion(
        provider,
        Some(&model_name),
        system_prompt,
        messages,
        images,
        |chunk| {
            emit_stream(&app_c, &req_id, &mode_str, chunk, false, None, Some(lbl_c.clone()), fallback_used);
        },
    )
    .await?;

    Ok((
        turn_out.text,
        turn_out.input_tokens,
        turn_out.output_tokens,
        turn_out.cost_usd,
        label,
        model_name,
    ))
}

pub async fn run_structuring(app: AppHandle, request_id: String) -> ScratResult<String> {
    let db = app
        .try_state::<Database>()
        .ok_or_else(|| ScratError::Message("Base de données indisponible".into()))?;
    let settings = db.get_settings()?;
    check_quota(&db, &settings)?;

    let engine = settings
        .structuring_engine
        .clone()
        .or_else(|| settings.primary_engine.clone())
        .ok_or_else(|| {
            ScratError::Ai("Aucun modèle sélectionné. Veuillez choisir un modèle avant de générer un contexte.".into())
        })?;

    if resolve_explicit_model(&settings, &engine).is_none() {
        return Err(ScratError::Ai(
            "Aucun modèle sélectionné. Veuillez choisir un modèle avant de générer un contexte.".into(),
        ));
    }

    let active = db.get_active_basket()?;
    if active.items.is_empty() && active.basket.prompt.trim().is_empty() {
        return Err(ScratError::Ai("Le contexte actif est vide.".into()));
    }

    let format_label = if settings.output_format.trim().is_empty() {
        "Markdown"
    } else {
        settings.output_format.trim()
    };
    let user_prompt = build_raw_context_text(&active.basket, &active.items, format_label);
    let images = collect_basket_images(&active.items);

    let gen_state = app.try_state::<ActiveGenerationState>();
    let cancel_rx = gen_state.as_ref().map(|s| s.register(&request_id));

    let start = Instant::now();
    let mut fallback_used = false;
    let mut used_engine = engine.clone();

    let exec_future = async {
        let mut res = invoke_single_engine(
            &app,
            &request_id,
            "structure",
            &settings,
            &engine,
            &settings.structuring_system_prompt,
            &user_prompt,
            &images,
            false,
        )
        .await;

        if let Err(ref primary_err) = res {
            if let Some(ref fb) = settings.fallback_engine {
                fallback_used = true;
                used_engine = fb.clone();
                emit_stream(
                    &app,
                    &request_id,
                    "structure",
                    &format!("\n[Fallback: {}]\n\n", primary_err),
                    false,
                    None,
                    None,
                    true,
                );
                res = invoke_single_engine(
                    &app,
                    &request_id,
                    "structure",
                    &settings,
                    fb,
                    &settings.structuring_system_prompt,
                    &user_prompt,
                    &images,
                    true,
                )
                .await;
            }
        }
        (res, fallback_used, used_engine)
    };

    let (result, fb_used, final_engine) = match cancel_rx {
        Some(rx) => {
            tokio::select! {
                _ = rx => {
                    if let Some(ref s) = gen_state {
                        s.clear(&request_id);
                    }
                    emit_stream(&app, &request_id, "structure", "", true, Some("cancelled".into()), None, false);
                    return Ok(String::new());
                }
                out = exec_future => out,
            }
        }
        None => exec_future.await,
    };

    if let Some(ref s) = gen_state {
        s.clear(&request_id);
    }

    let duration_ms = start.elapsed().as_millis() as i64;
    let preview: String = user_prompt.chars().take(180).collect();

    match result {
        Ok((output, input_tokens, output_tokens, cost_usd, label, resolved_model)) => {
            db.update_active_basket_meta(None, Some(Some(output.clone())), Some("structured".into()), None)?;
            let _ = db.record_execution(
                Some(active.basket.id),
                "structure",
                &final_engine.engine_type,
                &final_engine.engine_id,
                if resolved_model.is_empty() { &final_engine.model } else { &resolved_model },
                fb_used,
                &preview,
                &output,
                "success",
                None,
                input_tokens,
                output_tokens,
                cost_usd,
                duration_ms,
            );
            let _ = app.emit("basket-updated", ());
            emit_stream(&app, &request_id, "structure", "", true, None, Some(label), fb_used);
            Ok(output)
        }
        Err(err) => {
            let _ = db.record_execution(
                Some(active.basket.id),
                "structure",
                &final_engine.engine_type,
                &final_engine.engine_id,
                &final_engine.model,
                fb_used,
                &preview,
                "",
                "error",
                Some(err.to_string()),
                0,
                0,
                0.0,
                duration_ms,
            );
            emit_stream(
                &app,
                &request_id,
                "structure",
                "",
                true,
                Some(err.to_string()),
                None,
                fb_used,
            );
            Err(err)
        }
    }
}

pub async fn run_execution(app: AppHandle, request_id: String) -> ScratResult<String> {
    let db = app
        .try_state::<Database>()
        .ok_or_else(|| ScratError::Message("Base de données indisponible".into()))?;

    let settings = db.get_settings()?;
    check_quota(&db, &settings)?;

    let engine = settings
        .primary_engine
        .clone()
        .ok_or_else(|| {
            ScratError::Ai("Aucun modèle sélectionné. Veuillez choisir un modèle avant de lancer l'exécution.".into())
        })?;

    if resolve_explicit_model(&settings, &engine).is_none() {
        return Err(ScratError::Ai(
            "Aucun modèle sélectionné. Veuillez choisir un modèle avant de lancer l'exécution.".into(),
        ));
    }

    let active = db.get_active_basket()?;
    if active.items.is_empty() && active.basket.prompt.trim().is_empty() {
        return Err(ScratError::Ai("Le contexte actif est vide.".into()));
    }

    let format_label = if settings.output_format.trim().is_empty() {
        "Markdown"
    } else {
        settings.output_format.trim()
    };

    let user_prompt = if active.basket.active_view == "structured" {
        active
            .basket
            .structured_content
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .map(|s| s.to_string())
            .unwrap_or_else(|| build_raw_context_text(&active.basket, &active.items, format_label))
    } else {
        build_raw_context_text(&active.basket, &active.items, format_label)
    };

    let images = if settings.include_screenshots {
        collect_basket_images(&active.items)
    } else {
        Vec::new()
    };

    let sys_prompt = "Tu es Scrat, un assistant technique précis. Réponds directement à la demande de l'utilisateur en t'appuyant sur le contexte fourni et les captures d'écran jointes.";

    let gen_state = app.try_state::<ActiveGenerationState>();
    let cancel_rx = gen_state.as_ref().map(|s| s.register(&request_id));

    let start = Instant::now();
    let mut fallback_used = false;
    let mut used_engine = engine.clone();

    let exec_future = async {
        let mut res = invoke_single_engine(
            &app,
            &request_id,
            "execute",
            &settings,
            &engine,
            sys_prompt,
            &user_prompt,
            &images,
            false,
        )
        .await;

        if let Err(ref _primary_err) = res {
            if let Some(ref fb) = settings.fallback_engine {
                fallback_used = true;
                used_engine = fb.clone();
                res = invoke_single_engine(
                    &app,
                    &request_id,
                    "execute",
                    &settings,
                    fb,
                    sys_prompt,
                    &user_prompt,
                    &images,
                    true,
                )
                .await;
            }
        }
        (res, fallback_used, used_engine)
    };

    let (result, fb_used, final_engine) = match cancel_rx {
        Some(rx) => {
            tokio::select! {
                _ = rx => {
                    if let Some(ref s) = gen_state {
                        s.clear(&request_id);
                    }
                    emit_stream(&app, &request_id, "execute", "", true, Some("cancelled".into()), None, false);
                    return Ok(String::new());
                }
                out = exec_future => out,
            }
        }
        None => exec_future.await,
    };

    if let Some(ref s) = gen_state {
        s.clear(&request_id);
    }

    let duration_ms = start.elapsed().as_millis() as i64;
    let preview: String = user_prompt.chars().take(180).collect();

    match result {
        Ok((output, input_tokens, output_tokens, cost_usd, label, resolved_model)) => {
            let _ = db.record_execution(
                Some(active.basket.id),
                "execute",
                &final_engine.engine_type,
                &final_engine.engine_id,
                if resolved_model.is_empty() { &final_engine.model } else { &resolved_model },
                fb_used,
                &preview,
                &output,
                "success",
                None,
                input_tokens,
                output_tokens,
                cost_usd,
                duration_ms,
            );
            emit_stream(&app, &request_id, "execute", "", true, None, Some(label), fb_used);
            Ok(output)
        }
        Err(err) => {
            let _ = db.record_execution(
                Some(active.basket.id),
                "execute",
                &final_engine.engine_type,
                &final_engine.engine_id,
                &final_engine.model,
                fb_used,
                &preview,
                "",
                "error",
                Some(err.to_string()),
                0,
                0,
                0.0,
                duration_ms,
            );
            emit_stream(
                &app,
                &request_id,
                "execute",
                "",
                true,
                Some(err.to_string()),
                None,
                fb_used,
            );
            Err(err)
        }
    }
}
