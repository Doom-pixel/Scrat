use crate::ai::pricing;
use crate::ai::ImageAttachment;
use crate::keyring_store;
use crate::models::{ApiProviderConfig, EngineTestResult, ScratError, ScratResult};
use futures_util::StreamExt;
use reqwest::{Client, RequestBuilder};
use serde_json::{json, Value};
use std::time::{Duration, Instant};

#[derive(Debug, Clone)]
pub struct ApiTurnOutput {
    pub text: String,
    pub input_tokens: i64,
    pub output_tokens: i64,
    pub estimated_tokens: i64,
    pub cost_usd: f64,
}

fn build_client() -> ScratResult<Client> {
    Client::builder()
        .timeout(Duration::from_secs(120))
        .build()
        .map_err(|e| ScratError::Ai(e.to_string()))
}

fn resolve_key(provider: &ApiProviderConfig) -> ScratResult<Option<String>> {
    let key = keyring_store::get_api_key(&provider.id)?;
    if provider.requires_key && key.is_none() {
        return Err(ScratError::Ai(format!(
            "Aucune clé API configurée pour {} dans le trousseau système.",
            provider.name
        )));
    }
    Ok(key)
}

fn is_openrouter(provider: &ApiProviderConfig, base: &str) -> bool {
    provider.id == "openrouter" || base.contains("openrouter.ai")
}

fn supports_stream_options(provider: &ApiProviderConfig) -> bool {
    matches!(
        provider.id.as_str(),
        "openai" | "openrouter" | "deepseek" | "xai" | "groq" | "together" | "fireworks" | "mistral"
    )
}

fn is_stream_options_rejection(status: u16, body: &str) -> bool {
    if status != 400 && status != 422 {
        return false;
    }
    let lower = body.to_lowercase();
    lower.contains("stream_options") || lower.contains("include_usage")
}

fn apply_openrouter_headers(
    req: RequestBuilder,
    provider: &ApiProviderConfig,
    base: &str,
) -> RequestBuilder {
    if is_openrouter(provider, base) {
        req.header("HTTP-Referer", "https://github.com/scrat-app/scrat")
            .header("X-Title", "Scrat")
    } else {
        req
    }
}

pub(crate) fn parse_sse_data(line: &str) -> Option<&str> {
    line.trim().strip_prefix("data:").map(str::trim)
}

pub(crate) fn is_vision_rejection_error(status: u16, body: &str) -> bool {
    if status != 400 && status != 422 {
        return false;
    }
    let lower = body.to_lowercase();
    const NEEDLES: &[&str] = &[
        "image_url",
        "vision",
        "multimodal",
        "unknown variant",
        "does not support image",
        "cannot read image",
        "images are not supported",
        "content must be a string",
        "invalid content type",
    ];
    NEEDLES.iter().any(|n| lower.contains(n))
}

fn extract_stream_error(ev: &Value) -> Option<String> {
    if let Some(msg) = ev["error"]["message"].as_str() {
        if !msg.trim().is_empty() {
            return Some(msg.to_string());
        }
    }
    if let Some(msg) = ev["error"].as_str() {
        if !msg.trim().is_empty() {
            return Some(msg.to_string());
        }
    }
    None
}

fn estimate_messages_chars(system_prompt: &str, messages: &[Value]) -> usize {
    let mut total = system_prompt.len();
    for m in messages {
        if let Some(s) = m["content"].as_str() {
            total += s.len();
        } else if let Some(arr) = m["content"].as_array() {
            for p in arr {
                if let Some(t) = p["text"].as_str() {
                    total += t.len();
                }
            }
        }
    }
    total
}

pub async fn discover_provider_models(provider: &ApiProviderConfig) -> ScratResult<Vec<String>> {
    let client = build_client()?;
    let key = resolve_key(provider)?;
    let base = provider.base_url.trim_end_matches('/');

    match provider.adapter.as_str() {
        "ollama" => {
            let url = format!("{}/api/tags", base);
            let resp = client
                .get(&url)
                .send()
                .await
                .map_err(|e| ScratError::Ai(format!("Ollama inaccessible ({}) : {}", url, e)))?;
            if !resp.status().is_success() {
                let txt = resp.text().await.unwrap_or_default();
                return Err(ScratError::Ai(format!("Ollama /api/tags : {}", txt)));
            }
            let json: Value = resp.json().await.map_err(|e| ScratError::Ai(e.to_string()))?;
            let models = json["models"]
                .as_array()
                .map(|arr| {
                    arr.iter()
                        .filter_map(|m| m["name"].as_str().map(|s| s.to_string()))
                        .collect()
                })
                .unwrap_or_default();
            Ok(models)
        }
        "google_gemini" => {
            let k = key.ok_or_else(|| ScratError::Ai("Clé API Google Gemini manquante".into()))?;
            let url = format!("{}/models", base);
            let resp = client
                .get(&url)
                .header("x-goog-api-key", k)
                .send()
                .await
                .map_err(|e| ScratError::Ai(e.to_string()))?;
            if !resp.status().is_success() {
                let txt = resp.text().await.unwrap_or_default();
                return Err(ScratError::Ai(format!("Gemini /models : {}", txt)));
            }
            let json: Value = resp.json().await.map_err(|e| ScratError::Ai(e.to_string()))?;
            let models = json["models"]
                .as_array()
                .map(|arr| {
                    arr.iter()
                        .filter(|m| {
                            m["supportedGenerationMethods"]
                                .as_array()
                                .map(|methods| methods.iter().any(|x| x == "generateContent"))
                                .unwrap_or(true)
                        })
                        .filter_map(|m| {
                            m["name"]
                                .as_str()
                                .map(|s| s.strip_prefix("models/").unwrap_or(s).to_string())
                        })
                        .collect()
                })
                .unwrap_or_default();
            Ok(models)
        }
        "anthropic" => {
            let k = key.ok_or_else(|| ScratError::Ai("Clé API Anthropic manquante".into()))?;
            let url = format!("{}/models", base);
            let resp = client
                .get(&url)
                .header("x-api-key", k)
                .header("anthropic-version", "2023-06-01")
                .send()
                .await
                .map_err(|e| ScratError::Ai(e.to_string()))?;
            if !resp.status().is_success() {
                let txt = resp.text().await.unwrap_or_default();
                return Err(ScratError::Ai(format!("Anthropic /models : {}", txt)));
            }
            let json: Value = resp.json().await.map_err(|e| ScratError::Ai(e.to_string()))?;
            let models = json["data"]
                .as_array()
                .map(|arr| {
                    arr.iter()
                        .filter_map(|m| m["id"].as_str().map(|s| s.to_string()))
                        .collect()
                })
                .unwrap_or_default();
            Ok(models)
        }
        _ => {
            let url = format!("{}/models", base);
            let mut req = apply_openrouter_headers(client.get(&url), provider, base);
            if let Some(k) = key {
                req = req.bearer_auth(k);
            }
            let resp = req.send().await.map_err(|e| ScratError::Ai(e.to_string()))?;
            if !resp.status().is_success() {
                let txt = resp.text().await.unwrap_or_default();
                return Err(ScratError::Ai(format!("{} /models : {}", provider.name, txt)));
            }
            let json: Value = resp.json().await.map_err(|e| ScratError::Ai(e.to_string()))?;
            let mut models: Vec<String> = json["data"]
                .as_array()
                .map(|arr| {
                    arr.iter()
                        .filter_map(|m| m["id"].as_str().map(|s| s.to_string()))
                        .collect()
                })
                .unwrap_or_default();
            models.sort();
            Ok(models)
        }
    }
}

pub async fn test_api_provider(provider: &ApiProviderConfig) -> EngineTestResult {
    let start = Instant::now();
    let key = match resolve_key(provider) {
        Ok(k) => k,
        Err(e) => {
            return EngineTestResult {
                ok: false,
                message: e.to_string(),
                latency_ms: start.elapsed().as_millis() as u64,
            };
        }
    };

    let base = provider.base_url.trim_end_matches('/');
    if is_openrouter(provider, base) {
        if let Some(k) = key {
            match build_client() {
                Ok(client) => {
                    let req = apply_openrouter_headers(
                        client.get(format!("{}/key", base)).bearer_auth(k),
                        provider,
                        base,
                    );
                    match req.send().await {
                        Ok(resp) if !resp.status().is_success() => {
                            let status = resp.status();
                            let txt = resp.text().await.unwrap_or_default();
                            return EngineTestResult {
                                ok: false,
                                message: format!("OpenRouter auth ({}) : {}", status, txt),
                                latency_ms: start.elapsed().as_millis() as u64,
                            };
                        }
                        Err(e) => {
                            return EngineTestResult {
                                ok: false,
                                message: format!("OpenRouter inaccessible : {}", e),
                                latency_ms: start.elapsed().as_millis() as u64,
                            };
                        }
                        Ok(_) => {}
                    }
                }
                Err(e) => {
                    return EngineTestResult {
                        ok: false,
                        message: e.to_string(),
                        latency_ms: start.elapsed().as_millis() as u64,
                    };
                }
            }
        }
    }

    match discover_provider_models(provider).await {
        Ok(models) => EngineTestResult {
            ok: true,
            message: format!("Connecté ({} modèle(s) détecté(s))", models.len()),
            latency_ms: start.elapsed().as_millis() as u64,
        },
        Err(e) => EngineTestResult {
            ok: false,
            message: e.to_string(),
            latency_ms: start.elapsed().as_millis() as u64,
        },
    }
}

#[allow(clippy::too_many_arguments)]
async fn send_openai_compat_request(
    client: &Client,
    provider: &ApiProviderConfig,
    base: &str,
    key: Option<&str>,
    model: &str,
    system_prompt: &str,
    messages: &[Value],
    images: &[ImageAttachment],
    attach_images: bool,
    include_usage: bool,
) -> Result<reqwest::Response, (Option<u16>, ScratError)> {
    let url = format!("{}/chat/completions", base);
    let mut oai_msgs = Vec::with_capacity(messages.len() + 1);
    if !system_prompt.trim().is_empty() {
        oai_msgs.push(json!({ "role": "system", "content": system_prompt }));
    }
    let msg_len = messages.len();
    for (idx, m) in messages.iter().enumerate() {
        let mut obj = m.clone();
        if attach_images
            && idx + 1 == msg_len
            && obj["role"] == "user"
            && !images.is_empty()
        {
            let text_part = obj["content"].as_str().unwrap_or("").to_string();
            let mut parts = vec![json!({ "type": "text", "text": text_part })];
            for img in images {
                parts.push(json!({
                    "type": "image_url",
                    "image_url": {
                        "url": format!("data:image/png;base64,{}", img.base64_png)
                    }
                }));
            }
            obj["content"] = Value::Array(parts);
        }
        oai_msgs.push(obj);
    }

    let mut body = json!({
        "model": model,
        "messages": oai_msgs,
        "stream": true
    });
    if include_usage {
        body["stream_options"] = json!({ "include_usage": true });
    }

    let mut req = apply_openrouter_headers(client.post(&url).json(&body), provider, base);
    if let Some(k) = key {
        req = req.bearer_auth(k);
    }

    req.send()
        .await
        .map_err(|e| (None, ScratError::Ai(e.to_string())))
}

pub async fn stream_api_completion<F>(
    provider: &ApiProviderConfig,
    model_override: Option<&str>,
    system_prompt: &str,
    mut messages: Vec<Value>,
    images: &[ImageAttachment],
    mut on_chunk: F,
) -> ScratResult<ApiTurnOutput>
where
    F: FnMut(&str) + Send,
{
    let client = build_client()?;
    let key = resolve_key(provider)?;
    let model = model_override
        .filter(|m| !m.trim().is_empty())
        .unwrap_or_else(|| {
            if provider.selected_model.trim().is_empty() {
                &provider.default_model
            } else {
                &provider.selected_model
            }
        });
    let base = provider.base_url.trim_end_matches('/');
    let prompt_chars = estimate_messages_chars(system_prompt, &messages);

    let mut reported_input: Option<i64> = None;
    let mut reported_output: Option<i64> = None;
    let mut reported_cost: Option<f64> = None;

    let text_out = match provider.adapter.as_str() {
        "anthropic" => {
            let api_key = key.ok_or_else(|| ScratError::Ai("Clé Anthropic manquante".into()))?;
            if provider.supports_vision && !images.is_empty() {
                if let Some(last) = messages.last_mut() {
                    if last["role"] == "user" {
                        let text_part = last["content"].as_str().unwrap_or("").to_string();
                        let mut parts = vec![json!({"type": "text", "text": text_part})];
                        for img in images {
                            parts.push(json!({
                                "type": "image",
                                "source": {
                                    "type": "base64",
                                    "media_type": "image/png",
                                    "data": img.base64_png
                                }
                            }));
                        }
                        last["content"] = Value::Array(parts);
                    }
                }
            }

            let mut body = json!({
                "model": model,
                "max_tokens": 4096,
                "stream": true,
                "messages": messages,
            });
            if !system_prompt.trim().is_empty() {
                body["system"] = json!(system_prompt);
            }

            let resp = client
                .post(format!("{}/messages", base))
                .header("x-api-key", api_key)
                .header("anthropic-version", "2023-06-01")
                .json(&body)
                .send()
                .await
                .map_err(|e| ScratError::Ai(e.to_string()))?;

            if !resp.status().is_success() {
                let err_txt = resp.text().await.unwrap_or_default();
                return Err(ScratError::Ai(format!("Anthropic API : {}", err_txt)));
            }

            let mut acc = String::new();
            let mut buffer = String::new();
            let mut stream = resp.bytes_stream();

            let mut handle_line = |line: &str| -> ScratResult<()> {
                if let Some(data) = parse_sse_data(line) {
                    if data.is_empty() || data == "[DONE]" {
                        return Ok(());
                    }
                    if let Ok(ev) = serde_json::from_str::<Value>(data) {
                        if let Some(msg) = extract_stream_error(&ev) {
                            return Err(ScratError::Ai(format!("Anthropic API : {}", msg)));
                        }
                        match ev["type"].as_str() {
                            Some("message_start") => {
                                if let Some(n) = ev["message"]["usage"]["input_tokens"].as_i64() {
                                    reported_input = Some(n);
                                }
                            }
                            Some("message_delta") => {
                                if let Some(n) = ev["usage"]["output_tokens"].as_i64() {
                                    reported_output = Some(n);
                                }
                            }
                            Some("content_block_delta")
                                if ev["delta"]["type"].as_str() == Some("text_delta") =>
                            {
                                if let Some(t) = ev["delta"]["text"].as_str() {
                                    acc.push_str(t);
                                    on_chunk(t);
                                }
                            }
                            _ => {}
                        }
                    }
                }
                Ok(())
            };

            while let Some(item) = stream.next().await {
                let bytes = item.map_err(|e| ScratError::Ai(e.to_string()))?;
                buffer.push_str(&String::from_utf8_lossy(&bytes));
                while let Some(pos) = buffer.find('\n') {
                    let line = buffer[..pos].trim().to_string();
                    buffer.drain(..=pos);
                    handle_line(&line)?;
                }
            }
            if !buffer.trim().is_empty() {
                handle_line(&buffer)?;
            }
            acc
        }
        "google_gemini" => {
            let api_key = key.ok_or_else(|| ScratError::Ai("Clé Google Gemini manquante".into()))?;
            let clean_model = model.trim().strip_prefix("models/").unwrap_or(model.trim());
            let url = format!("{}/models/{}:streamGenerateContent?alt=sse", base, clean_model);

            let mut contents = Vec::new();
            for (idx, msg) in messages.iter().enumerate() {
                let role = if msg["role"] == "assistant" { "model" } else { "user" };
                let mut parts = vec![json!({ "text": msg["content"].as_str().unwrap_or("") })];
                if idx + 1 == messages.len() && role == "user" && provider.supports_vision {
                    for img in images {
                        parts.push(json!({
                            "inlineData": {
                                "mimeType": "image/png",
                                "data": img.base64_png
                            }
                        }));
                    }
                }
                contents.push(json!({ "role": role, "parts": parts }));
            }

            let mut body = json!({
                "contents": contents
            });
            if !system_prompt.trim().is_empty() {
                body["systemInstruction"] = json!({
                    "parts": [{ "text": system_prompt }]
                });
            }

            let resp = client
                .post(&url)
                .header("x-goog-api-key", api_key)
                .json(&body)
                .send()
                .await
                .map_err(|e| ScratError::Ai(e.to_string()))?;

            if !resp.status().is_success() {
                let err_txt = resp.text().await.unwrap_or_default();
                return Err(ScratError::Ai(format!("Gemini API : {}", err_txt)));
            }

            let mut acc = String::new();
            let mut buffer = String::new();
            let mut stream = resp.bytes_stream();

            let mut handle_line = |line: &str| -> ScratResult<()> {
                if let Some(data) = parse_sse_data(line) {
                    if data.is_empty() || data == "[DONE]" {
                        return Ok(());
                    }
                    if let Ok(ev) = serde_json::from_str::<Value>(data) {
                        if let Some(msg) = extract_stream_error(&ev) {
                            return Err(ScratError::Ai(format!("Gemini API : {}", msg)));
                        }
                        if let Some(meta) = ev.get("usageMetadata") {
                            if let Some(p) = meta["promptTokenCount"].as_i64() {
                                reported_input = Some(p);
                            }
                            if let Some(c) = meta["candidatesTokenCount"].as_i64() {
                                reported_output = Some(c);
                            } else if let (Some(total), Some(p)) = (
                                meta["totalTokenCount"].as_i64(),
                                meta["promptTokenCount"].as_i64(),
                            ) {
                                reported_output = Some((total - p).max(0));
                            }
                        }
                        if let Some(parts) = ev["candidates"][0]["content"]["parts"].as_array() {
                            for p in parts {
                                if let Some(t) = p["text"].as_str() {
                                    acc.push_str(t);
                                    on_chunk(t);
                                }
                            }
                        }
                    }
                }
                Ok(())
            };

            while let Some(item) = stream.next().await {
                let bytes = item.map_err(|e| ScratError::Ai(e.to_string()))?;
                buffer.push_str(&String::from_utf8_lossy(&bytes));
                while let Some(pos) = buffer.find('\n') {
                    let line = buffer[..pos].trim().to_string();
                    buffer.drain(..=pos);
                    handle_line(&line)?;
                }
            }
            if !buffer.trim().is_empty() {
                handle_line(&buffer)?;
            }
            acc
        }
        "ollama" => {
            let url = format!("{}/api/chat", base);
            let mut ollama_msgs = Vec::with_capacity(messages.len() + 1);
            if !system_prompt.trim().is_empty() {
                ollama_msgs.push(json!({ "role": "system", "content": system_prompt }));
            }
            for (idx, m) in messages.iter().enumerate() {
                let mut obj = m.clone();
                if idx + 1 == messages.len()
                    && obj["role"] == "user"
                    && provider.supports_vision
                    && !images.is_empty()
                {
                    let imgs: Vec<String> = images.iter().map(|i| i.base64_png.clone()).collect();
                    obj["images"] = json!(imgs);
                }
                ollama_msgs.push(obj);
            }

            let body = json!({
                "model": model,
                "messages": ollama_msgs,
                "stream": true
            });

            let resp = client
                .post(&url)
                .json(&body)
                .send()
                .await
                .map_err(|e| ScratError::Ai(e.to_string()))?;

            if !resp.status().is_success() {
                let err_txt = resp.text().await.unwrap_or_default();
                return Err(ScratError::Ai(format!("Ollama API : {}", err_txt)));
            }

            let mut acc = String::new();
            let mut buffer = String::new();
            let mut stream = resp.bytes_stream();

            let mut handle_line = |line: &str| -> ScratResult<()> {
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    return Ok(());
                }
                if let Ok(ev) = serde_json::from_str::<Value>(trimmed) {
                    if let Some(msg) = extract_stream_error(&ev) {
                        return Err(ScratError::Ai(format!("Ollama API : {}", msg)));
                    }
                    if let Some(p) = ev["prompt_eval_count"].as_i64() {
                        reported_input = Some(p);
                    }
                    if let Some(c) = ev["eval_count"].as_i64() {
                        reported_output = Some(c);
                    }
                    if let Some(t) = ev["message"]["content"].as_str() {
                        acc.push_str(t);
                        on_chunk(t);
                    }
                }
                Ok(())
            };

            while let Some(item) = stream.next().await {
                let bytes = item.map_err(|e| ScratError::Ai(e.to_string()))?;
                buffer.push_str(&String::from_utf8_lossy(&bytes));
                while let Some(pos) = buffer.find('\n') {
                    let line = buffer[..pos].to_string();
                    buffer.drain(..=pos);
                    handle_line(&line)?;
                }
            }
            if !buffer.trim().is_empty() {
                handle_line(&buffer)?;
            }
            acc
        }
        _ => {
            let mut want_images = provider.supports_vision && !images.is_empty();
            let mut want_usage = supports_stream_options(provider);

            let mut resp = send_openai_compat_request(
                &client,
                provider,
                base,
                key.as_deref(),
                model,
                system_prompt,
                &messages,
                images,
                want_images,
                want_usage,
            )
            .await
            .map_err(|(_, e)| e)?;

            for _ in 0..2 {
                if resp.status().is_success() {
                    break;
                }
                let status_code = resp.status().as_u16();
                let err_txt = resp.text().await.unwrap_or_default();
                if want_usage && is_stream_options_rejection(status_code, &err_txt) {
                    want_usage = false;
                } else if want_images && is_vision_rejection_error(status_code, &err_txt) {
                    want_images = false;
                } else {
                    return Err(ScratError::Ai(format!("{} API : {}", provider.name, err_txt)));
                }
                resp = send_openai_compat_request(
                    &client,
                    provider,
                    base,
                    key.as_deref(),
                    model,
                    system_prompt,
                    &messages,
                    images,
                    want_images,
                    want_usage,
                )
                .await
                .map_err(|(_, e)| e)?;
            }

            if !resp.status().is_success() {
                let retry_err = resp.text().await.unwrap_or_default();
                return Err(ScratError::Ai(format!("{} API : {}", provider.name, retry_err)));
            }

            let mut acc = String::new();
            let mut buffer = String::new();
            let mut stream = resp.bytes_stream();

            let mut handle_line = |line: &str| -> ScratResult<()> {
                if let Some(data) = parse_sse_data(line) {
                    if data.is_empty() || data == "[DONE]" {
                        return Ok(());
                    }
                    if let Ok(ev) = serde_json::from_str::<Value>(data) {
                        if let Some(msg) = extract_stream_error(&ev) {
                            return Err(ScratError::Ai(format!("{} API : {}", provider.name, msg)));
                        }
                        if let Some(usage) = ev.get("usage").filter(|u| u.is_object()) {
                            if let Some(p) = usage["prompt_tokens"].as_i64() {
                                reported_input = Some(p);
                            }
                            if let Some(c) = usage["completion_tokens"].as_i64() {
                                reported_output = Some(c);
                            }
                            if let Some(cost) = usage["cost"].as_f64() {
                                if cost.is_finite() && cost >= 0.0 {
                                    reported_cost = Some(cost);
                                }
                            }
                        }
                        let delta = &ev["choices"][0]["delta"];
                        if let Some(t) = delta["content"].as_str() {
                            acc.push_str(t);
                            on_chunk(t);
                        }
                    }
                }
                Ok(())
            };

            while let Some(item) = stream.next().await {
                let bytes = item.map_err(|e| ScratError::Ai(e.to_string()))?;
                buffer.push_str(&String::from_utf8_lossy(&bytes));
                while let Some(pos) = buffer.find('\n') {
                    let line = buffer[..pos].trim().to_string();
                    buffer.drain(..=pos);
                    handle_line(&line)?;
                }
            }
            if !buffer.trim().is_empty() {
                handle_line(&buffer)?;
            }
            acc
        }
    };

    if text_out.trim().is_empty() {
        return Err(ScratError::Ai(format!(
            "{} a renvoyé une réponse vide pour le modèle {}.",
            provider.name, model
        )));
    }

    let input_tokens = reported_input
        .unwrap_or_else(|| (prompt_chars / 4) as i64)
        .max(0);
    let output_tokens = reported_output
        .unwrap_or_else(|| (text_out.len() / 4) as i64)
        .max(0);
    let estimated_tokens = input_tokens + output_tokens;
    let cost_usd = reported_cost.unwrap_or_else(|| {
        pricing::estimate_cost_usd("api", &provider.id, model, input_tokens, output_tokens)
    });

    Ok(ApiTurnOutput {
        text: text_out,
        input_tokens,
        output_tokens,
        estimated_tokens,
        cost_usd,
    })
}

#[cfg(test)]
mod tests {
    use super::{is_vision_rejection_error, parse_sse_data};

    #[test]
    fn parse_sse_data_handles_with_and_without_space() {
        assert_eq!(parse_sse_data("data: {\"ok\":true}"), Some("{\"ok\":true}"));
        assert_eq!(parse_sse_data("data:{\"ok\":true}"), Some("{\"ok\":true}"));
        assert_eq!(parse_sse_data("  data:   [DONE]  "), Some("[DONE]"));
        assert_eq!(parse_sse_data("event: message"), None);
        assert_eq!(parse_sse_data(""), None);
    }

    #[test]
    fn detects_vision_rejection_errors() {
        assert!(is_vision_rejection_error(
            400,
            r#"{"error":{"message":"unknown variant `image_url`, expected `text`"}}"#
        ));
        assert!(is_vision_rejection_error(
            422,
            "This model does not support image inputs"
        ));
        assert!(!is_vision_rejection_error(401, "Invalid API key"));
        assert!(!is_vision_rejection_error(
            400,
            "rate limit exceeded or invalid model"
        ));
    }
}
