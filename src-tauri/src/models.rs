use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ScratError {
    #[error("Erreur base de données : {0}")]
    Database(#[from] rusqlite::Error),
    #[error("Erreur trousseau système : {0}")]
    Keyring(String),
    #[error("Erreur presse-papiers : {0}")]
    Clipboard(String),
    #[error("Erreur capture d'écran : {0}")]
    Capture(String),
    #[error("Erreur simulation clavier : {0}")]
    Input(String),
    #[error("Erreur moteur IA : {0}")]
    Ai(String),
    #[error("Erreur E/S : {0}")]
    Io(#[from] std::io::Error),
    #[error("Erreur sérialisation : {0}")]
    Serde(#[from] serde_json::Error),
    #[error("{0}")]
    Message(String),
}

impl Serialize for ScratError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

pub type ScratResult<T> = Result<T, ScratError>;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    Light,
    Dark,
    System,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum PaletteId {
    Rose,
    Violet,
    Blue,
    Green,
    Orange,
    Slate,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EngineRef {
    pub engine_type: String, // "cli" | "api"
    pub engine_id: String,
    pub model: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CliEngineConfig {
    pub id: String,
    pub name: String,
    pub command: String,
    pub args_template: Vec<String>,
    pub use_stdin: bool,
    #[serde(default)]
    pub selected_model: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CliEngineStatus {
    pub id: String,
    pub name: String,
    pub command: String,
    pub installed: bool,
    pub resolved_path: Option<String>,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApiProviderConfig {
    pub id: String,
    pub name: String,
    pub category: String, // "cloud" | "aggregator" | "local"
    pub adapter: String,  // "openai_compat" | "anthropic" | "google_gemini" | "ollama"
    pub base_url: String,
    pub default_model: String,
    pub selected_model: String,
    pub supports_vision: bool,
    pub requires_key: bool,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApiProviderStatus {
    pub config: ApiProviderConfig,
    pub has_key: bool,
}

fn default_language() -> String {
    "fr".into()
}

fn default_output_format() -> String {
    "Markdown".into()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    #[serde(default = "default_language")]
    pub language: String,
    #[serde(default)]
    pub onboarding_completed: bool,
    pub theme_mode: ThemeMode,
    pub primary_color: PaletteId,
    pub secondary_color: PaletteId,
    pub long_press_threshold_ms: u64,
    pub paste_delay_ms: u64,
    pub overlay_shortcut: String,
    pub include_screenshots: bool,
    pub auto_open_annotation_editor: bool,
    pub auto_structure_before_paste: bool,
    #[serde(default = "default_output_format")]
    pub output_format: String,
    pub structuring_system_prompt: String,
    pub primary_engine: Option<EngineRef>,
    pub structuring_engine: Option<EngineRef>,
    pub fallback_engine: Option<EngineRef>,
    pub monthly_token_quota: u64,
    pub cli_configs: Vec<CliEngineConfig>,
    pub api_configs: Vec<ApiProviderConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Basket {
    pub id: String,
    pub title: String,
    pub prompt: String,
    pub structured_content: Option<String>,
    pub active_view: String, // "raw" | "structured"
    pub is_active: bool,
    pub created_at: String,
    pub updated_at: String,
    pub sync_version: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BasketItem {
    pub id: String,
    pub basket_id: String,
    pub item_type: String, // "note" | "code" | "ai_analysis" | "file" | "screenshot"
    pub title: String,
    pub content: String,
    pub source_tag: Option<String>,
    pub file_path: Option<String>,
    pub original_image_path: Option<String>,
    pub annotated_image_path: Option<String>,
    pub annotations_json: Option<String>,
    pub caption: Option<String>,
    pub sort_order: i64,
    pub created_at: String,
    pub updated_at: String,
    pub sync_version: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BasketWithItems {
    pub basket: Basket,
    pub items: Vec<BasketItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Template {
    pub id: String,
    pub name: String,
    pub category: String, // "prompt" | "structuring"
    pub content: String,
    pub created_at: String,
    pub updated_at: String,
    pub sync_version: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExecutionRecord {
    pub id: String,
    pub basket_id: Option<String>,
    pub mode: String, // "structure" | "execute"
    pub engine_type: String,
    pub engine_id: String,
    pub model: String,
    pub fallback_used: bool,
    pub prompt_preview: String,
    pub output_content: String,
    pub status: String, // "success" | "error"
    pub error_message: Option<String>,
    pub estimated_tokens: i64,
    pub input_tokens: i64,
    pub output_tokens: i64,
    pub cost_usd: f64,
    pub duration_ms: i64,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderCostBreakdown {
    pub engine_type: String,
    pub engine_id: String,
    pub provider_name: String,
    pub requests: i64,
    pub input_tokens: i64,
    pub output_tokens: i64,
    pub total_tokens: i64,
    pub total_cost_usd: f64,
    pub month_cost_usd: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelCostBreakdown {
    pub engine_type: String,
    pub engine_id: String,
    pub provider_name: String,
    pub model: String,
    pub requests: i64,
    pub input_tokens: i64,
    pub output_tokens: i64,
    pub total_tokens: i64,
    pub total_cost_usd: f64,
    pub month_cost_usd: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageSummary {
    pub today_requests: i64,
    pub today_tokens: i64,
    pub today_cost_usd: f64,
    pub month_requests: i64,
    pub month_tokens: i64,
    pub month_cost_usd: f64,
    pub total_requests: i64,
    pub total_tokens: i64,
    pub total_cost_usd: f64,
    pub monthly_quota: u64,
    pub by_provider: Vec<ProviderCostBreakdown>,
    pub by_model: Vec<ModelCostBreakdown>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CaptureRegion {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PendingCaptureInfo {
    pub image_data_url: String,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToastPayload {
    pub title: String,
    pub subtitle: Option<String>,
    pub kind: String, // "info" | "success" | "warning" | "error"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiStreamEvent {
    pub request_id: String,
    pub mode: String, // "structure" | "execute"
    pub chunk: String,
    pub done: bool,
    pub error: Option<String>,
    pub engine_label: Option<String>,
    pub fallback_used: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EngineTestResult {
    pub ok: bool,
    pub message: String,
    pub latency_ms: u64,
}
