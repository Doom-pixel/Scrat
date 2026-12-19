pub mod api;
pub mod cli;
pub mod pricing;
pub mod router;

use crate::models::{ApiProviderConfig, Basket, BasketItem, CliEngineConfig};
use base64::Engine as _;

pub fn default_cli_configs() -> Vec<CliEngineConfig> {
    vec![
        CliEngineConfig {
            id: "claude_code".into(),
            name: "Claude Code CLI".into(),
            command: "claude".into(),
            args_template: vec!["-p".into(), "--output-format".into(), "text".into()],
            use_stdin: true,
            selected_model: String::new(),
            enabled: true,
        },
        CliEngineConfig {
            id: "codex".into(),
            name: "OpenAI Codex CLI".into(),
            command: "codex".into(),
            args_template: vec!["exec".into(), "-".into()],
            use_stdin: true,
            selected_model: String::new(),
            enabled: true,
        },
        CliEngineConfig {
            id: "gemini_cli".into(),
            name: "Gemini CLI".into(),
            command: "gemini".into(),
            args_template: vec![],
            use_stdin: true,
            selected_model: String::new(),
            enabled: true,
        },
        CliEngineConfig {
            id: "meta_muse".into(),
            name: "Meta Muse / Muse Code CLI".into(),
            command: "muse".into(),
            args_template: vec!["run".into(), "-".into()],
            use_stdin: true,
            selected_model: String::new(),
            enabled: true,
        },
        CliEngineConfig {
            id: "opencode".into(),
            name: "OpenCode CLI".into(),
            command: "opencode".into(),
            args_template: vec!["run".into()],
            use_stdin: true,
            selected_model: String::new(),
            enabled: true,
        },
        CliEngineConfig {
            id: "custom_cli".into(),
            name: "CLI personnalisé".into(),
            command: String::new(),
            args_template: vec!["{prompt}".into()],
            use_stdin: true,
            selected_model: String::new(),
            enabled: false,
        },
    ]
}

pub fn default_api_configs() -> Vec<ApiProviderConfig> {
    vec![
        // Cloud majeurs
        ApiProviderConfig {
            id: "openai".into(),
            name: "OpenAI".into(),
            category: "cloud".into(),
            adapter: "openai_compat".into(),
            base_url: "https://api.openai.com/v1".into(),
            default_model: "gpt-4o-mini".into(),
            selected_model: "gpt-4o-mini".into(),
            supports_vision: true,
            requires_key: true,
            enabled: true,
        },
        ApiProviderConfig {
            id: "anthropic".into(),
            name: "Anthropic".into(),
            category: "cloud".into(),
            adapter: "anthropic".into(),
            base_url: "https://api.anthropic.com/v1".into(),
            default_model: "claude-sonnet-4-20250514".into(),
            selected_model: "claude-sonnet-4-20250514".into(),
            supports_vision: true,
            requires_key: true,
            enabled: true,
        },
        ApiProviderConfig {
            id: "google_gemini".into(),
            name: "Google Gemini".into(),
            category: "cloud".into(),
            adapter: "google_gemini".into(),
            base_url: "https://generativelanguage.googleapis.com/v1beta".into(),
            default_model: "gemini-2.5-flash".into(),
            selected_model: "gemini-2.5-flash".into(),
            supports_vision: true,
            requires_key: true,
            enabled: true,
        },
        ApiProviderConfig {
            id: "meta_llama".into(),
            name: "Meta (Llama API)".into(),
            category: "cloud".into(),
            adapter: "openai_compat".into(),
            base_url: "https://api.llama.com/compat/v1".into(),
            default_model: "Llama-4-Scout-17B-16E-Instruct-FP8".into(),
            selected_model: "Llama-4-Scout-17B-16E-Instruct-FP8".into(),
            supports_vision: true,
            requires_key: true,
            enabled: true,
        },
        ApiProviderConfig {
            id: "mistral".into(),
            name: "Mistral AI".into(),
            category: "cloud".into(),
            adapter: "openai_compat".into(),
            base_url: "https://api.mistral.ai/v1".into(),
            default_model: "mistral-small-latest".into(),
            selected_model: "mistral-small-latest".into(),
            supports_vision: true,
            requires_key: true,
            enabled: true,
        },
        ApiProviderConfig {
            id: "xai".into(),
            name: "xAI (Grok)".into(),
            category: "cloud".into(),
            adapter: "openai_compat".into(),
            base_url: "https://api.x.ai/v1".into(),
            default_model: "grok-3-mini".into(),
            selected_model: "grok-3-mini".into(),
            supports_vision: true,
            requires_key: true,
            enabled: true,
        },
        ApiProviderConfig {
            id: "deepseek".into(),
            name: "DeepSeek".into(),
            category: "cloud".into(),
            adapter: "openai_compat".into(),
            base_url: "https://api.deepseek.com/v1".into(),
            default_model: "deepseek-chat".into(),
            selected_model: "deepseek-chat".into(),
            supports_vision: true,
            requires_key: true,
            enabled: true,
        },
        // Agrégateurs & Inférence rapide
        ApiProviderConfig {
            id: "openrouter".into(),
            name: "OpenRouter".into(),
            category: "aggregator".into(),
            adapter: "openai_compat".into(),
            base_url: "https://openrouter.ai/api/v1".into(),
            default_model: "anthropic/claude-sonnet-4".into(),
            selected_model: "anthropic/claude-sonnet-4".into(),
            supports_vision: true,
            requires_key: true,
            enabled: true,
        },
        ApiProviderConfig {
            id: "groq".into(),
            name: "Groq".into(),
            category: "aggregator".into(),
            adapter: "openai_compat".into(),
            base_url: "https://api.groq.com/openai/v1".into(),
            default_model: "llama-3.3-70b-versatile".into(),
            selected_model: "llama-3.3-70b-versatile".into(),
            supports_vision: false,
            requires_key: true,
            enabled: true,
        },
        ApiProviderConfig {
            id: "cerebras".into(),
            name: "Cerebras".into(),
            category: "aggregator".into(),
            adapter: "openai_compat".into(),
            base_url: "https://api.cerebras.ai/v1".into(),
            default_model: "llama-3.3-70b".into(),
            selected_model: "llama-3.3-70b".into(),
            supports_vision: false,
            requires_key: true,
            enabled: true,
        },
        ApiProviderConfig {
            id: "together".into(),
            name: "Together AI".into(),
            category: "aggregator".into(),
            adapter: "openai_compat".into(),
            base_url: "https://api.together.xyz/v1".into(),
            default_model: "meta-llama/Llama-3.3-70B-Instruct-Turbo".into(),
            selected_model: "meta-llama/Llama-3.3-70B-Instruct-Turbo".into(),
            supports_vision: true,
            requires_key: true,
            enabled: true,
        },
        ApiProviderConfig {
            id: "fireworks".into(),
            name: "Fireworks AI".into(),
            category: "aggregator".into(),
            adapter: "openai_compat".into(),
            base_url: "https://api.fireworks.ai/inference/v1".into(),
            default_model: "accounts/fireworks/models/llama-v3p3-70b-instruct".into(),
            selected_model: "accounts/fireworks/models/llama-v3p3-70b-instruct".into(),
            supports_vision: true,
            requires_key: true,
            enabled: true,
        },
        // 100 % Local
        ApiProviderConfig {
            id: "ollama".into(),
            name: "Ollama (Local)".into(),
            category: "local".into(),
            adapter: "ollama".into(),
            base_url: "http://localhost:11434".into(),
            default_model: "qwen2.5-coder:7b".into(),
            selected_model: "qwen2.5-coder:7b".into(),
            supports_vision: true,
            requires_key: false,
            enabled: true,
        },
        ApiProviderConfig {
            id: "lmstudio".into(),
            name: "LM Studio (Local)".into(),
            category: "local".into(),
            adapter: "openai_compat".into(),
            base_url: "http://localhost:1234/v1".into(),
            default_model: "local-model".into(),
            selected_model: "local-model".into(),
            supports_vision: true,
            requires_key: false,
            enabled: true,
        },
        ApiProviderConfig {
            id: "custom_openai".into(),
            name: "Endpoint OpenAI-compatible personnalisé".into(),
            category: "local".into(),
            adapter: "openai_compat".into(),
            base_url: "http://localhost:8000/v1".into(),
            default_model: "default".into(),
            selected_model: "default".into(),
            supports_vision: true,
            requires_key: false,
            enabled: false,
        },
    ]
}

#[derive(Debug, Clone)]
pub struct ImageAttachment {
    pub index: usize,
    pub caption: String,
    pub base64_png: String,
}

pub fn collect_basket_images(items: &[BasketItem]) -> Vec<ImageAttachment> {
    let mut out = Vec::new();
    let mut idx = 0usize;
    for item in items {
        if item.item_type == "screenshot" {
            idx += 1;
            let path = item
                .annotated_image_path
                .as_deref()
                .filter(|p| !p.is_empty())
                .or(item.original_image_path.as_deref());
            if let Some(p) = path {
                if let Ok(bytes) = std::fs::read(p) {
                    let b64 = base64::engine::general_purpose::STANDARD.encode(bytes);
                    let cap = item
                        .caption
                        .as_deref()
                        .filter(|c| !c.trim().is_empty())
                        .unwrap_or(&item.title)
                        .to_string();
                    out.push(ImageAttachment {
                        index: idx,
                        caption: cap,
                        base64_png: b64,
                    });
                }
            }
        }
    }
    out
}

pub fn build_raw_context_text(basket: &Basket, items: &[BasketItem], format_label: &str) -> String {
    let mut out = format!("<target_format>{}</target_format>\n", format_label);
    if !basket.prompt.trim().is_empty() {
        out.push_str("<user_instruction>\n");
        out.push_str(basket.prompt.trim());
        out.push_str("\n</user_instruction>\n");
    }
    out.push_str("<context_items>\n");

    let mut shot_idx = 0usize;
    for (i, item) in items.iter().enumerate() {
        match item.item_type.as_str() {
            "screenshot" => {
                shot_idx += 1;
                let cap = item
                    .caption
                    .as_deref()
                    .filter(|c| !c.trim().is_empty())
                    .unwrap_or("");
                if cap.is_empty() {
                    out.push_str(&format!("<item index=\"{}\" type=\"screenshot\" ref=\"Capture #{}\" />\n", i + 1, shot_idx));
                } else {
                    out.push_str(&format!(
                        "<item index=\"{}\" type=\"screenshot\" ref=\"Capture #{}\">{}</item>\n",
                        i + 1,
                        shot_idx,
                        cap
                    ));
                }
            }
            "code" => {
                out.push_str(&format!(
                    "<item index=\"{}\" type=\"code\" title=\"{}\">\n{}\n</item>\n",
                    i + 1,
                    item.title,
                    item.content.trim()
                ));
            }
            "ai_analysis" => {
                let src = item
                    .source_tag
                    .as_deref()
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or("External AI");
                out.push_str(&format!(
                    "<item index=\"{}\" type=\"ai_analysis\" source=\"{}\" title=\"{}\">\n{}\n</item>\n",
                    i + 1,
                    src,
                    item.title,
                    item.content.trim()
                ));
            }
            "file" => {
                let path = item.file_path.as_deref().unwrap_or(&item.content);
                out.push_str(&format!(
                    "<item index=\"{}\" type=\"file\" path=\"{}\" title=\"{}\">\n{}\n</item>\n",
                    i + 1,
                    path,
                    item.title,
                    if item.content.trim() != path.trim() { item.content.trim() } else { "" }
                ));
            }
            _ => {
                out.push_str(&format!(
                    "<item index=\"{}\" type=\"note\" title=\"{}\">\n{}\n</item>\n",
                    i + 1,
                    item.title,
                    item.content.trim()
                ));
            }
        }
    }
    out.push_str("</context_items>");
    out
}
