use crate::ai::router::ActiveGenerationState;
use crate::ai::{api, cli, router};
use crate::capture;
use crate::db::Database;
use crate::keyring_store;
use crate::models::{
    ApiProviderStatus, AppSettings, Basket, BasketItem, BasketWithItems, CaptureRegion,
    CliEngineStatus, EngineTestResult, ExecutionRecord, ScratError, ScratResult, Template,
    ToastPayload, UsageSummary,
};
use crate::paste;
use crate::shortcuts::{self, ShortcutState};
use tauri::{AppHandle, Emitter, Manager, State};

// --- Basket & Items ---

#[tauri::command]
pub fn get_active_basket(db: State<'_, Database>) -> ScratResult<BasketWithItems> {
    db.get_active_basket()
}

#[tauri::command]
pub fn start_new_chat(app: AppHandle, db: State<'_, Database>) -> ScratResult<BasketWithItems> {
    let res = db.start_new_chat()?;
    let _ = app.emit("basket-updated", ());
    Ok(res)
}

#[tauri::command]
pub fn update_active_basket_meta(
    app: AppHandle,
    db: State<'_, Database>,
    prompt: Option<String>,
    structured_content: Option<Option<String>>,
    active_view: Option<String>,
    title: Option<String>,
) -> ScratResult<BasketWithItems> {
    let res = db.update_active_basket_meta(prompt, structured_content, active_view, title)?;
    let _ = app.emit("basket-updated", ());
    Ok(res)
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub fn add_basket_item(
    app: AppHandle,
    db: State<'_, Database>,
    item_type: String,
    title: String,
    content: String,
    source_tag: Option<String>,
    file_path: Option<String>,
    caption: Option<String>,
) -> ScratResult<BasketItem> {
    let item = db.add_basket_item(item_type, title, content, source_tag, file_path, None, caption)?;
    let _ = app.emit("basket-updated", ());
    Ok(item)
}

#[tauri::command]
pub fn update_basket_item(
    app: AppHandle,
    db: State<'_, Database>,
    item_id: String,
    title: Option<String>,
    content: Option<String>,
    source_tag: Option<Option<String>>,
    caption: Option<Option<String>>,
) -> ScratResult<()> {
    db.update_basket_item(&item_id, title, content, source_tag, caption)?;
    let _ = app.emit("basket-updated", ());
    Ok(())
}

#[tauri::command]
pub fn delete_basket_item(
    app: AppHandle,
    db: State<'_, Database>,
    item_id: String,
) -> ScratResult<()> {
    db.delete_basket_item(&item_id)?;
    let _ = app.emit("basket-updated", ());
    Ok(())
}

#[tauri::command]
pub fn reorder_basket_items(
    app: AppHandle,
    db: State<'_, Database>,
    ordered_ids: Vec<String>,
) -> ScratResult<()> {
    db.reorder_basket_items(&ordered_ids)?;
    let _ = app.emit("basket-updated", ());
    Ok(())
}

#[tauri::command]
pub fn clear_active_basket(
    app: AppHandle,
    db: State<'_, Database>,
) -> ScratResult<BasketWithItems> {
    let res = db.clear_active_basket()?;
    let _ = app.emit("basket-updated", ());
    Ok(res)
}

// --- History ---

#[tauri::command]
pub fn save_active_basket_snapshot(
    db: State<'_, Database>,
    title: String,
) -> ScratResult<Basket> {
    db.save_active_basket_snapshot(title)
}

#[tauri::command]
pub fn list_saved_baskets(db: State<'_, Database>) -> ScratResult<Vec<BasketWithItems>> {
    db.list_saved_baskets()
}

#[tauri::command]
pub fn restore_saved_basket(
    app: AppHandle,
    db: State<'_, Database>,
    saved_basket_id: String,
) -> ScratResult<BasketWithItems> {
    let res = db.restore_saved_basket(&saved_basket_id)?;
    let _ = app.emit("basket-updated", ());
    Ok(res)
}

#[tauri::command]
pub fn rename_saved_basket(
    app: AppHandle,
    db: State<'_, Database>,
    basket_id: String,
    title: String,
) -> ScratResult<()> {
    db.rename_saved_basket(&basket_id, &title)?;
    let _ = app.emit("basket-updated", ());
    Ok(())
}

#[tauri::command]
pub fn delete_saved_basket(
    app: AppHandle,
    db: State<'_, Database>,
    basket_id: String,
) -> ScratResult<()> {
    db.delete_saved_basket(&basket_id)?;
    let _ = app.emit("basket-updated", ());
    Ok(())
}

#[tauri::command]
pub fn list_execution_history(
    db: State<'_, Database>,
    limit: Option<i64>,
) -> ScratResult<Vec<ExecutionRecord>> {
    db.list_execution_history(limit.unwrap_or(100))
}

#[tauri::command]
pub fn get_usage_summary(db: State<'_, Database>) -> ScratResult<UsageSummary> {
    db.get_usage_summary()
}

#[tauri::command]
pub fn reset_usage_stats(db: State<'_, Database>) -> ScratResult<()> {
    db.reset_usage_logs()
}

// --- Templates ---

#[tauri::command]
pub fn list_templates(db: State<'_, Database>) -> ScratResult<Vec<Template>> {
    db.list_templates()
}

#[tauri::command]
pub fn upsert_template(
    db: State<'_, Database>,
    id: Option<String>,
    name: String,
    category: String,
    content: String,
) -> ScratResult<Template> {
    db.upsert_template(id, name, category, content)
}

#[tauri::command]
pub fn delete_template(db: State<'_, Database>, id: String) -> ScratResult<()> {
    db.delete_template(&id)
}

// --- Capture & Annotations ---

#[tauri::command]
pub async fn trigger_screen_capture(app: AppHandle) -> ScratResult<()> {
    capture::start_screen_capture(&app).await
}

#[tauri::command]
pub fn get_pending_capture(app: AppHandle) -> Option<crate::models::PendingCaptureInfo> {
    capture::get_pending_capture(&app)
}

#[tauri::command]
pub fn confirm_region_capture(app: AppHandle, region: CaptureRegion) -> ScratResult<()> {
    capture::confirm_region_capture(&app, region)
}

#[tauri::command]
pub fn cancel_region_capture(app: AppHandle) {
    capture::cancel_region_capture(&app);
}

#[tauri::command]
pub fn save_annotated_capture(
    app: AppHandle,
    item_id: String,
    annotations_json: String,
    flattened_png_base64: String,
    caption: Option<String>,
) -> ScratResult<()> {
    capture::save_annotated_capture(&app, &item_id, annotations_json, flattened_png_base64, caption)
}

#[tauri::command]
pub fn read_image_data_url(path: String) -> ScratResult<String> {
    capture::read_image_data_url(&path)
}

// --- Clipboard & Smart Paste ---

#[tauri::command]
pub fn copy_compiled_context(app: AppHandle) -> ScratResult<String> {
    let txt = paste::copy_compiled_text_to_clipboard(&app)?;
    shortcuts::show_toast(
        &app,
        ToastPayload {
            title: "Texte copié".into(),
            subtitle: Some("Ctrl+Shift+V colle aussi les captures".into()),
            kind: "info".into(),
        },
    );
    Ok(txt)
}

#[tauri::command]
pub async fn trigger_smart_paste(app: AppHandle) -> ScratResult<()> {
    paste::execute_smart_paste(app, true).await
}

// --- Settings & Keyring ---

#[tauri::command]
pub fn get_default_structuring_prompt() -> String {
    crate::constants::DEFAULT_STRUCTURING_SYSTEM_PROMPT.to_string()
}

#[tauri::command]
pub fn get_settings(db: State<'_, Database>) -> ScratResult<AppSettings> {
    db.get_settings()
}

#[tauri::command]
pub fn save_settings(
    app: AppHandle,
    db: State<'_, Database>,
    shortcut_state: State<'_, ShortcutState>,
    settings: AppSettings,
) -> ScratResult<AppSettings> {
    db.save_settings(&settings)?;
    shortcut_state.update(settings.long_press_threshold_ms, settings.overlay_shortcut.clone());
    crate::icon_gen::apply_app_icons(&app, &settings);
    let _ = app.emit("settings-updated", &settings);
    Ok(settings)
}

#[tauri::command]
pub fn list_api_provider_statuses(db: State<'_, Database>) -> ScratResult<Vec<ApiProviderStatus>> {
    let settings = db.get_settings()?;
    Ok(settings
        .api_configs
        .into_iter()
        .map(|cfg| {
            let has_key = keyring_store::has_api_key(&cfg.id);
            ApiProviderStatus {
                config: cfg,
                has_key,
            }
        })
        .collect())
}

#[tauri::command]
pub fn set_provider_api_key(provider_id: String, api_key: String) -> ScratResult<()> {
    keyring_store::set_api_key(&provider_id, &api_key)
}

#[tauri::command]
pub fn delete_provider_api_key(provider_id: String) -> ScratResult<()> {
    keyring_store::delete_api_key(&provider_id)
}

// --- AI Engines (CLI & BYOK) ---

#[tauri::command]
pub fn detect_cli_engines(db: State<'_, Database>) -> ScratResult<Vec<CliEngineStatus>> {
    let settings = db.get_settings()?;
    Ok(cli::detect_cli_engines(&settings.cli_configs))
}

#[tauri::command]
pub async fn discover_cli_models(
    db: State<'_, Database>,
    engine_id: String,
) -> ScratResult<Vec<String>> {
    let settings = db.get_settings()?;
    let cfg = settings
        .cli_configs
        .into_iter()
        .find(|c| c.id == engine_id)
        .ok_or_else(|| ScratError::Ai("CLI introuvable".into()))?;
    cli::discover_cli_models(&cfg).await
}

#[tauri::command]
pub async fn test_cli_engine(
    db: State<'_, Database>,
    engine_id: String,
) -> ScratResult<EngineTestResult> {
    let settings = db.get_settings()?;
    let cfg = settings
        .cli_configs
        .into_iter()
        .find(|c| c.id == engine_id)
        .ok_or_else(|| ScratError::Ai("CLI introuvable".into()))?;
    Ok(cli::test_cli_engine(&cfg).await)
}

#[tauri::command]
pub async fn discover_api_models(
    db: State<'_, Database>,
    provider_id: String,
) -> ScratResult<Vec<String>> {
    let settings = db.get_settings()?;
    let cfg = settings
        .api_configs
        .into_iter()
        .find(|a| a.id == provider_id)
        .ok_or_else(|| ScratError::Ai("Fournisseur API introuvable".into()))?;
    api::discover_provider_models(&cfg).await
}

#[tauri::command]
pub async fn test_api_provider(
    db: State<'_, Database>,
    provider_id: String,
) -> ScratResult<EngineTestResult> {
    let settings = db.get_settings()?;
    let cfg = settings
        .api_configs
        .into_iter()
        .find(|a| a.id == provider_id)
        .ok_or_else(|| ScratError::Ai("Fournisseur API introuvable".into()))?;
    Ok(api::test_api_provider(&cfg).await)
}

#[tauri::command]
pub async fn structure_active_basket(app: AppHandle, request_id: String) -> ScratResult<String> {
    router::run_structuring(app, request_id).await
}

#[tauri::command]
pub async fn execute_active_basket(app: AppHandle, request_id: String) -> ScratResult<String> {
    router::run_execution(app, request_id).await
}

#[tauri::command]
pub fn cancel_generation(gen_state: State<'_, ActiveGenerationState>, request_id: String) -> bool {
    gen_state.cancel(&request_id)
}

// --- Windows ---

#[tauri::command]
pub fn open_main_window(app: AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.show();
        let _ = win.unminimize();
        let _ = win.set_focus();
    }
}

#[tauri::command]
pub fn hide_overlay_window(app: AppHandle) {
    if let Some(win) = app.get_webview_window("overlay") {
        let _ = win.hide();
    }
}

#[tauri::command]
pub fn toggle_overlay_window(app: AppHandle) {
    shortcuts::toggle_overlay_window(&app);
}
