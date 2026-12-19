pub mod ai;
pub mod capture;
pub mod commands;
pub mod constants;
pub mod db;
pub mod icon_gen;
pub mod keyring_store;
pub mod models;
pub mod paste;
pub mod shortcuts;

use capture::PendingCaptureState;
use constants::APP_NAME;
use db::Database;
use shortcuts::ShortcutState;
use tauri::{
    image::Image,
    menu::{MenuBuilder, MenuItemBuilder},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    Manager, WindowEvent,
};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let app_data_dir = app
                .path()
                .app_data_dir()
                .expect("Impossible de résoudre app_data_dir");
            let db_path = app_data_dir.join("scrat.db");
            let database = Database::open(db_path).expect("Échec ouverture SQLite Scrat");
            let settings = database.get_settings().unwrap_or_else(|_| db::default_settings());

            let shortcut_state = ShortcutState::new(
                settings.long_press_threshold_ms,
                settings.overlay_shortcut.clone(),
            );
            let shortcut_cfg_arc = shortcut_state.config.clone();

            let pending_capture = PendingCaptureState::new(app_data_dir)
                .expect("Impossible d'initialiser le dossier captures");
            let capture_active_arc = pending_capture.capture_active.clone();

            app.manage(database);
            app.manage(shortcut_state);
            app.manage(pending_capture);
            app.manage(ai::router::ActiveGenerationState::default());

            // System Tray with Acorn icon
            let open_item = MenuItemBuilder::with_id("open", format!("Ouvrir {}", APP_NAME)).build(app)?;
            let overlay_item = MenuItemBuilder::with_id("overlay", "Overlay rapide").build(app)?;
            let capture_item = MenuItemBuilder::with_id("capture", "Capture d'écran").build(app)?;
            let quit_item = MenuItemBuilder::with_id("quit", format!("Quitter {}", APP_NAME)).build(app)?;

            let tray_menu = MenuBuilder::new(app)
                .items(&[&open_item, &overlay_item, &capture_item, &quit_item])
                .build()?;

            let tray_icon = Image::from_bytes(include_bytes!("../icons/tray.png"))
                .unwrap_or_else(|_| app.default_window_icon().unwrap().clone());

            let _tray = TrayIconBuilder::with_id("main-tray")
                .icon(tray_icon)
                .tooltip(APP_NAME)
                .menu(&tray_menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app_handle, event| match event.id.as_ref() {
                    "open" => commands::open_main_window(app_handle.clone()),
                    "overlay" => shortcuts::toggle_overlay_window(app_handle),
                    "capture" => {
                        let ah = app_handle.clone();
                        tauri::async_runtime::spawn(async move {
                            let _ = capture::start_screen_capture(&ah).await;
                        });
                    }
                    "quit" => app_handle.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        commands::open_main_window(tray.app_handle().clone());
                    }
                })
                .build(app)?;

            icon_gen::apply_app_icons(app.handle(), &settings);

            // Intercept main window close to keep Scrat running in tray for global shortcuts
            if let Some(main_win) = app.get_webview_window("main") {
                let win_clone = main_win.clone();
                main_win.on_window_event(move |event| {
                    if let WindowEvent::CloseRequested { api, .. } = event {
                        api.prevent_close();
                        let _ = win_clone.hide();
                    }
                });
            }

            // Start low-level global keyboard hook
            shortcuts::start_global_shortcut_listener(
                app.handle().clone(),
                shortcut_cfg_arc,
                capture_active_arc,
            );

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_active_basket,
            commands::start_new_chat,
            commands::update_active_basket_meta,
            commands::add_basket_item,
            commands::update_basket_item,
            commands::delete_basket_item,
            commands::reorder_basket_items,
            commands::clear_active_basket,
            commands::save_active_basket_snapshot,
            commands::list_saved_baskets,
            commands::restore_saved_basket,
            commands::rename_saved_basket,
            commands::delete_saved_basket,
            commands::list_execution_history,
            commands::get_usage_summary,
            commands::reset_usage_stats,
            commands::list_templates,
            commands::upsert_template,
            commands::delete_template,
            commands::trigger_screen_capture,
            commands::get_pending_capture,
            commands::confirm_region_capture,
            commands::cancel_region_capture,
            commands::save_annotated_capture,
            commands::read_image_data_url,
            commands::copy_compiled_context,
            commands::trigger_smart_paste,
            commands::get_default_structuring_prompt,
            commands::get_settings,
            commands::save_settings,
            commands::list_api_provider_statuses,
            commands::set_provider_api_key,
            commands::delete_provider_api_key,
            commands::detect_cli_engines,
            commands::discover_cli_models,
            commands::test_cli_engine,
            commands::discover_api_models,
            commands::test_api_provider,
            commands::structure_active_basket,
            commands::execute_active_basket,
            commands::cancel_generation,
            commands::open_main_window,
            commands::hide_overlay_window,
            commands::toggle_overlay_window,
        ])
        .run(tauri::generate_context!())
        .expect("Erreur lors de l'exécution de Scrat");
}
