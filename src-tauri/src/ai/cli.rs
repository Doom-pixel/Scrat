use crate::models::{CliEngineConfig, CliEngineStatus, EngineTestResult, ScratError, ScratResult};
use std::process::Stdio;
use std::time::Instant;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::Command;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x08000000;

fn resolve_command_path(cmd: &str) -> Option<String> {
    let trimmed = cmd.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Ok(p) = which::which(trimmed) {
        return Some(p.to_string_lossy().to_string());
    }
    #[cfg(target_os = "windows")]
    {
        for ext in [".cmd", ".exe", ".bat"] {
            let candidate = format!("{}{}", trimmed, ext);
            if let Ok(p) = which::which(&candidate) {
                return Some(p.to_string_lossy().to_string());
            }
        }
    }
    None
}

pub fn detect_cli_engines(configs: &[CliEngineConfig]) -> Vec<CliEngineStatus> {
    configs
        .iter()
        .map(|cfg| {
            let resolved = resolve_command_path(&cfg.command);
            CliEngineStatus {
                id: cfg.id.clone(),
                name: cfg.name.clone(),
                command: cfg.command.clone(),
                installed: resolved.is_some(),
                resolved_path: resolved,
                enabled: cfg.enabled,
            }
        })
        .collect()
}

fn build_tokio_command(program: &str, args: &[String]) -> Command {
    #[cfg(target_os = "windows")]
    {
        let lower = program.to_lowercase();
        if lower.ends_with(".cmd") || lower.ends_with(".bat") {
            let mut cmd = Command::new("cmd");
            cmd.arg("/C").arg(program).args(args);
            cmd.creation_flags(CREATE_NO_WINDOW);
            return cmd;
        }
        let mut cmd = Command::new(program);
        cmd.args(args);
        cmd.creation_flags(CREATE_NO_WINDOW);
        cmd
    }
    #[cfg(not(target_os = "windows"))]
    {
        let mut cmd = Command::new(program);
        cmd.args(args);
        cmd
    }
}

fn strip_ansi(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            if chars.peek() == Some(&'[') {
                chars.next();
                while let Some(&nc) = chars.peek() {
                    chars.next();
                    if ('@'..='~').contains(&nc) {
                        break;
                    }
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

pub async fn discover_cli_models(config: &CliEngineConfig) -> ScratResult<Vec<String>> {
    match config.id.as_str() {
        "opencode" => {
            let resolved = resolve_command_path(&config.command).ok_or_else(|| {
                ScratError::Ai(format!("CLI '{}' introuvable ({})", config.name, config.command))
            })?;
            let mut cmd = build_tokio_command(&resolved, &["models".to_string()]);
            cmd.stdout(Stdio::piped()).stderr(Stdio::piped()).stdin(Stdio::null());
            let out = cmd.output().await.map_err(|e| ScratError::Ai(e.to_string()))?;
            if !out.status.success() {
                let err = strip_ansi(&String::from_utf8_lossy(&out.stderr));
                return Err(ScratError::Ai(format!("opencode models : {}", err.trim())));
            }
            let stdout = strip_ansi(&String::from_utf8_lossy(&out.stdout));
            let mut models: Vec<String> = stdout
                .lines()
                .map(|l| l.trim().to_string())
                .filter(|l| !l.is_empty() && l.contains('/') && !l.contains(' '))
                .collect();
            models.sort();
            models.dedup();
            Ok(models)
        }
        "claude_code" => Ok(vec![
            "sonnet".into(),
            "opus".into(),
            "haiku".into(),
            "claude-sonnet-4-6".into(),
            "claude-opus-4-6".into(),
            "claude-haiku-4-5".into(),
        ]),
        "codex" => Ok(vec![
            "gpt-5.3-codex".into(),
            "gpt-5.2-codex".into(),
            "o4-mini".into(),
            "o3".into(),
        ]),
        "gemini_cli" => Ok(vec![
            "gemini-2.5-pro".into(),
            "gemini-2.5-flash".into(),
            "gemini-3-flash-preview".into(),
        ]),
        _ => Ok(Vec::new()),
    }
}

pub async fn run_cli_streaming<F>(
    config: &CliEngineConfig,
    model_override: Option<&str>,
    full_prompt: &str,
    mut on_chunk: F,
) -> ScratResult<(String, Option<String>)>
where
    F: FnMut(&str) + Send,
{
    let resolved = resolve_command_path(&config.command).ok_or_else(|| {
        ScratError::Ai(format!(
            "CLI '{}' introuvable sur le système (commande : {})",
            config.name, config.command
        ))
    })?;

    let effective_model = model_override
        .map(str::trim)
        .filter(|m| !m.is_empty() && *m != config.command && *m != config.name)
        .or_else(|| {
            let sm = config.selected_model.trim();
            if !sm.is_empty() && sm != config.command && sm != config.name {
                Some(sm)
            } else {
                None
            }
        });

    let send_via_stdin = config.use_stdin || full_prompt.contains('\n') || full_prompt.len() > 250;

    let mut args = Vec::new();
    let mut prompt_passed_in_args = false;
    let mut model_injected = false;

    for arg in &config.args_template {
        if arg.contains("{model}") {
            if let Some(m) = effective_model {
                args.push(arg.replace("{model}", m));
                model_injected = true;
            }
            continue;
        }
        if arg.contains("{prompt}") {
            if send_via_stdin {
                let cleaned = arg.replace("{prompt}", "").trim().to_string();
                if !cleaned.is_empty() {
                    args.push(cleaned);
                }
            } else {
                args.push(arg.replace("{prompt}", full_prompt));
                prompt_passed_in_args = true;
            }
        } else {
            args.push(arg.clone());
        }
    }

    let already_has_model_flag = args.iter().any(|a| a == "-m" || a == "--model");
    if !model_injected && !already_has_model_flag {
        if let Some(m) = effective_model {
            match config.id.as_str() {
                "opencode" | "gemini_cli" => {
                    args.push("-m".to_string());
                    args.push(m.to_string());
                }
                "claude_code" | "meta_muse" => {
                    args.push("--model".to_string());
                    args.push(m.to_string());
                }
                "codex" => {
                    if let Some(pos) = args.iter().position(|a| a == "-") {
                        args.insert(pos, m.to_string());
                        args.insert(pos, "-m".to_string());
                    } else {
                        args.push("-m".to_string());
                        args.push(m.to_string());
                    }
                }
                _ => {}
            }
        }
    }

    let use_stdin = send_via_stdin || !prompt_passed_in_args;
    let mut cmd = build_tokio_command(&resolved, &args);
    cmd.kill_on_drop(true);
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
    if use_stdin {
        cmd.stdin(Stdio::piped());
    } else {
        cmd.stdin(Stdio::null());
    }

    let mut child = cmd
        .spawn()
        .map_err(|e| ScratError::Ai(format!("Impossible de lancer {} : {}", config.name, e)))?;

    if use_stdin {
        if let Some(mut stdin) = child.stdin.take() {
            stdin.write_all(full_prompt.as_bytes()).await?;
            stdin.shutdown().await?;
        }
    }

    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| ScratError::Ai("Flux stdout indisponible".into()))?;
    let stderr = child.stderr.take();

    let mut reader = BufReader::new(stdout).lines();
    let mut full_output = String::new();
    let mut skipped_opencode_banner = false;
    let mut detected_model: Option<String> = effective_model.map(|s| s.to_string());

    while let Some(raw_line) = reader.next_line().await? {
        let line = strip_ansi(&raw_line);
        let trimmed = line.trim();
        if !skipped_opencode_banner
            && full_output.is_empty()
            && config.id == "opencode"
            && (trimmed.is_empty() || trimmed.starts_with("> build"))
        {
            if trimmed.starts_with("> build") {
                skipped_opencode_banner = true;
                if let Some((_, rest)) = trimmed.split_once('·') {
                    let parsed_model = rest.trim();
                    if !parsed_model.is_empty() && detected_model.is_none() {
                        detected_model = Some(parsed_model.to_string());
                    }
                }
            }
            continue;
        }
        if !full_output.is_empty() {
            full_output.push('\n');
            on_chunk("\n");
        }
        full_output.push_str(&line);
        on_chunk(&line);
    }

    let status = child.wait().await?;
    if !status.success() {
        let mut err_msg = String::new();
        if let Some(se) = stderr {
            let mut err_lines = BufReader::new(se).lines();
            while let Ok(Some(l)) = err_lines.next_line().await {
                err_msg.push_str(&strip_ansi(&l));
                err_msg.push('\n');
            }
        }
        return Err(ScratError::Ai(format!(
            "{} a retourné le code {} : {}",
            config.name,
            status.code().unwrap_or(-1),
            err_msg.trim()
        )));
    }

    Ok((full_output, detected_model))
}

pub async fn test_cli_engine(config: &CliEngineConfig) -> EngineTestResult {
    let start = Instant::now();
    let Some(resolved) = resolve_command_path(&config.command) else {
        return EngineTestResult {
            ok: false,
            message: format!("Commande '{}' introuvable dans le PATH.", config.command),
            latency_ms: start.elapsed().as_millis() as u64,
        };
    };

    let mut cmd = build_tokio_command(&resolved, &["--version".to_string()]);
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped()).stdin(Stdio::null());
    match cmd.output().await {
        Ok(out) => {
            let stdout_str = strip_ansi(&String::from_utf8_lossy(&out.stdout)).trim().to_string();
            let stderr_str = strip_ansi(&String::from_utf8_lossy(&out.stderr)).trim().to_string();
            let info = if !stdout_str.is_empty() {
                stdout_str
            } else if !stderr_str.is_empty() {
                stderr_str
            } else {
                format!("Binaire détecté : {}", resolved)
            };
            EngineTestResult {
                ok: true,
                message: info,
                latency_ms: start.elapsed().as_millis() as u64,
            }
        }
        Err(e) => EngineTestResult {
            ok: false,
            message: format!("Échec exécution : {}", e),
            latency_ms: start.elapsed().as_millis() as u64,
        },
    }
}
