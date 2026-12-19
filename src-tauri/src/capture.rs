use crate::db::Database;
use crate::models::{CaptureRegion, PendingCaptureInfo, ScratError, ScratResult, ToastPayload};
use base64::Engine as _;
use image::{imageops, DynamicImage, ImageFormat, RgbaImage};
use std::io::Cursor;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize};
use tokio::sync::oneshot;
use uuid::Uuid;
use xcap::Monitor;

pub struct PendingCaptureState {
    pub image: Mutex<Option<RgbaImage>>,
    pub latest_info: Mutex<Option<PendingCaptureInfo>>,
    pub windows_to_restore: Mutex<Vec<String>>,
    pub captures_dir: PathBuf,
    pub capture_active: Arc<AtomicBool>,
    pub capture_in_progress: AtomicBool,
}

impl PendingCaptureState {
    pub fn new(app_data_dir: PathBuf) -> ScratResult<Self> {
        let captures_dir = app_data_dir.join("captures");
        std::fs::create_dir_all(&captures_dir)?;
        Ok(Self {
            image: Mutex::new(None),
            latest_info: Mutex::new(None),
            windows_to_restore: Mutex::new(Vec::new()),
            captures_dir,
            capture_active: Arc::new(AtomicBool::new(false)),
            capture_in_progress: AtomicBool::new(false),
        })
    }
}

fn set_capture_flags(app: &AppHandle, active: bool, in_progress: bool) {
    if let Some(pending) = app.try_state::<PendingCaptureState>() {
        pending.capture_active.store(active, Ordering::SeqCst);
        pending
            .capture_in_progress
            .store(in_progress, Ordering::SeqCst);
    }
}

pub fn get_pending_capture(app: &AppHandle) -> Option<PendingCaptureInfo> {
    app.try_state::<PendingCaptureState>()
        .and_then(|s| s.latest_info.lock().unwrap().clone())
}

fn restore_hidden_windows(app: &AppHandle) {
    let labels: Vec<String> = app
        .try_state::<PendingCaptureState>()
        .map(|pending| pending.windows_to_restore.lock().unwrap().drain(..).collect())
        .unwrap_or_default();
    if labels.is_empty() {
        return;
    }
    let app_handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        for label in labels {
            if let Some(win) = app_handle.get_webview_window(&label) {
                let _ = win.unminimize();
                let _ = win.show();
                let _ = win.set_focus();
            }
        }
    });
}

fn fail_capture(app: &AppHandle, msg: String) -> ScratError {
    if let Some(pending) = app.try_state::<PendingCaptureState>() {
        *pending.image.lock().unwrap() = None;
        *pending.latest_info.lock().unwrap() = None;
    }
    set_capture_flags(app, false, false);
    restore_hidden_windows(app);
    crate::shortcuts::show_toast(
        app,
        ToastPayload {
            title: "Erreur de capture".into(),
            subtitle: Some(msg.clone()),
            kind: "error".into(),
        },
    );
    ScratError::Capture(msg)
}

pub async fn start_screen_capture(app: &AppHandle) -> ScratResult<()> {
    if let Some(pending) = app.try_state::<PendingCaptureState>() {
        if pending
            .capture_in_progress
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .is_err()
        {
            return Ok(());
        }
        pending.capture_active.store(true, Ordering::SeqCst);
    }

    // Hide main & overlay on UI thread cleanly before taking screenshot
    let (hide_tx, hide_rx) = oneshot::channel::<Vec<String>>();
    let app_hide = app.clone();
    if app
        .run_on_main_thread(move || {
            let mut hidden_labels = Vec::new();
            for label in ["main", "overlay"] {
                if let Some(win) = app_hide.get_webview_window(label) {
                    if win.is_visible().unwrap_or(false) && !win.is_minimized().unwrap_or(false) {
                        let _ = win.hide();
                        hidden_labels.push(label.to_string());
                    }
                }
            }
            let _ = hide_tx.send(hidden_labels);
        })
        .is_err()
    {
        return Err(fail_capture(app, "Impossible de masquer Scrat".into()));
    }

    let hidden_labels = hide_rx.await.unwrap_or_default();
    if let Some(pending) = app.try_state::<PendingCaptureState>() {
        *pending.windows_to_restore.lock().unwrap() = hidden_labels.clone();
    }

    if !hidden_labels.is_empty() {
        // Allow DWM / compositor to finish hiding Scrat before capturing the screen
        tokio::time::sleep(Duration::from_millis(220)).await;
    }

    let capture_res = tokio::task::spawn_blocking(|| -> Result<(RgbaImage, PendingCaptureInfo, i32, i32, u32, u32), String> {
        let monitors = Monitor::all().map_err(|e| e.to_string())?;
        let monitor = monitors
            .into_iter()
            .find(|m| m.is_primary().unwrap_or(false))
            .or_else(|| Monitor::all().ok()?.into_iter().next())
            .ok_or_else(|| "Aucun écran détecté".to_string())?;

        let rgba: RgbaImage = monitor.capture_image().map_err(|e| e.to_string())?;
        let width = rgba.width();
        let height = rgba.height();
        let mon_x = monitor.x().unwrap_or(0);
        let mon_y = monitor.y().unwrap_or(0);
        let mon_w = monitor.width().unwrap_or(width);
        let mon_h = monitor.height().unwrap_or(height);

        let mut png_bytes = Vec::new();
        DynamicImage::ImageRgba8(rgba.clone())
            .write_to(&mut Cursor::new(&mut png_bytes), ImageFormat::Png)
            .map_err(|e| e.to_string())?;

        let b64 = base64::engine::general_purpose::STANDARD.encode(&png_bytes);
        let data_url = format!("data:image/png;base64,{}", b64);

        Ok((
            rgba,
            PendingCaptureInfo {
                image_data_url: data_url,
                width,
                height,
            },
            mon_x,
            mon_y,
            mon_w,
            mon_h,
        ))
    })
    .await
    .map_err(|e| fail_capture(app, e.to_string()))?;

    let (rgba, info, mon_x, mon_y, mon_w, mon_h) = match capture_res {
        Ok(val) => val,
        Err(msg) => return Err(fail_capture(app, msg)),
    };

    if let Some(pending) = app.try_state::<PendingCaptureState>() {
        *pending.image.lock().unwrap() = Some(rgba);
        *pending.latest_info.lock().unwrap() = Some(info.clone());
    }

    // Show & raise capture overlay sized to exact monitor bounds on the UI thread
    let (show_tx, show_rx) = oneshot::channel::<()>();
    let app_show = app.clone();
    let _ = app.run_on_main_thread(move || {
        if let Some(win) = app_show.get_webview_window("capture") {
            let _ = win.unminimize();
            let _ = win.set_position(PhysicalPosition::new(mon_x, mon_y));
            let _ = win.set_size(PhysicalSize::new(mon_w, mon_h));
            let _ = win.set_always_on_top(true);
            let _ = win.show();
            let _ = win.set_focus();
            #[cfg(target_os = "windows")]
            if let Ok(hwnd) = win.hwnd() {
                unsafe {
                    use std::ptr::null_mut;
                    use winapi::shared::windef::HWND;
                    use winapi::um::processthreadsapi::GetCurrentThreadId;
                    use winapi::um::winuser::{
                        AttachThreadInput, BringWindowToTop, GetForegroundWindow,
                        GetWindowThreadProcessId, SetForegroundWindow, SetWindowPos,
                        HWND_TOPMOST, SWP_SHOWWINDOW,
                    };
                    let target = hwnd.0 as HWND;
                    let fg = GetForegroundWindow();
                    let fg_thread = if !fg.is_null() {
                        GetWindowThreadProcessId(fg, null_mut())
                    } else {
                        0
                    };
                    let cur_thread = GetCurrentThreadId();
                    let attached = fg_thread != 0 && fg_thread != cur_thread
                        && AttachThreadInput(cur_thread, fg_thread, 1) != 0;
                    SetWindowPos(
                        target,
                        HWND_TOPMOST,
                        mon_x,
                        mon_y,
                        mon_w as i32,
                        mon_h as i32,
                        SWP_SHOWWINDOW,
                    );
                    BringWindowToTop(target);
                    SetForegroundWindow(target);
                    if attached {
                        AttachThreadInput(cur_thread, fg_thread, 0);
                    }
                }
            }
        }
        let _ = show_tx.send(());
    });
    let _ = show_rx.await;

    let _ = app.emit("capture-ready", info.clone());
    let app_reemit = app.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(Duration::from_millis(80)).await;
        if let Some(pending) = app_reemit.try_state::<PendingCaptureState>() {
            if pending.capture_active.load(Ordering::Relaxed) {
                let _ = app_reemit.emit("capture-ready", info);
            }
        }
    });

    Ok(())
}

pub fn confirm_region_capture(app: &AppHandle, region: CaptureRegion) -> ScratResult<()> {
    let pending = app
        .try_state::<PendingCaptureState>()
        .ok_or_else(|| ScratError::Capture("État de capture indisponible".into()))?;
    let db = app
        .try_state::<Database>()
        .ok_or_else(|| ScratError::Capture("Base de données indisponible".into()))?;

    pending.capture_active.store(false, Ordering::SeqCst);
    pending.capture_in_progress.store(false, Ordering::SeqCst);
    *pending.latest_info.lock().unwrap() = None;
    let maybe_img = pending.image.lock().unwrap().take();

    let app_hide = app.clone();
    let _ = app.run_on_main_thread(move || {
        if let Some(win) = app_hide.get_webview_window("capture") {
            let _ = win.hide();
        }
    });

    let full_img = match maybe_img {
        Some(img) => img,
        None => {
            restore_hidden_windows(app);
            return Err(ScratError::Capture("Aucune capture en cours".into()));
        }
    };

    let max_w = full_img.width();
    let max_h = full_img.height();

    let x = region.x.min(max_w.saturating_sub(1));
    let y = region.y.min(max_h.saturating_sub(1));
    let w = region.width.max(4).min(max_w - x);
    let h = region.height.max(4).min(max_h - y);

    let cropped = imageops::crop_imm(&full_img, x, y, w, h).to_image();
    let file_id = Uuid::new_v4().to_string();
    let orig_path = pending.captures_dir.join(format!("{}_orig.png", file_id));
    cropped
        .save(&orig_path)
        .map_err(|e| ScratError::Capture(e.to_string()))?;

    let orig_str = orig_path.to_string_lossy().to_string();
    let title = format!("Capture ({}x{})", w, h);
    let item = db.add_basket_item(
        "screenshot".into(),
        title,
        String::new(),
        None,
        None,
        Some(orig_str),
        None,
    )?;

    restore_hidden_windows(app);

    let _ = app.emit("basket-updated", ());
    crate::shortcuts::show_toast(
        app,
        ToastPayload {
            title: "Capture ajoutée".into(),
            subtitle: Some(format!("Zone {}x{} px", w, h)),
            kind: "success".into(),
        },
    );

    if let Ok(settings) = db.get_settings() {
        if settings.auto_open_annotation_editor {
            let app_ed = app.clone();
            let item_id = item.id.clone();
            let _ = app.run_on_main_thread(move || {
                if let Some(win) = app_ed.get_webview_window("main") {
                    let _ = win.show();
                    let _ = win.set_focus();
                }
                let _ = app_ed.emit("open-annotation-editor", item_id);
            });
        }
    }

    Ok(())
}

pub fn cancel_region_capture(app: &AppHandle) {
    if let Some(pending) = app.try_state::<PendingCaptureState>() {
        pending.capture_active.store(false, Ordering::SeqCst);
        pending.capture_in_progress.store(false, Ordering::SeqCst);
        *pending.latest_info.lock().unwrap() = None;
        *pending.image.lock().unwrap() = None;
    }
    let app_hide = app.clone();
    let _ = app.run_on_main_thread(move || {
        if let Some(win) = app_hide.get_webview_window("capture") {
            let _ = win.hide();
        }
    });
    restore_hidden_windows(app);
}

pub fn save_annotated_capture(
    app: &AppHandle,
    item_id: &str,
    annotations_json: String,
    flattened_png_base64: String,
    caption: Option<String>,
) -> ScratResult<()> {
    let pending = app
        .try_state::<PendingCaptureState>()
        .ok_or_else(|| ScratError::Capture("État de capture indisponible".into()))?;
    let db = app
        .try_state::<Database>()
        .ok_or_else(|| ScratError::Capture("Base de données indisponible".into()))?;

    let clean_b64 = flattened_png_base64
        .strip_prefix("data:image/png;base64,")
        .unwrap_or(&flattened_png_base64);
    let png_bytes = base64::engine::general_purpose::STANDARD
        .decode(clean_b64)
        .map_err(|e| ScratError::Capture(format!("Base64 invalide : {}", e)))?;

    let annotated_path = pending
        .captures_dir
        .join(format!("{}_annotated.png", item_id));
    std::fs::write(&annotated_path, &png_bytes)?;

    let path_str = annotated_path.to_string_lossy().to_string();
    db.update_item_annotations(item_id, path_str, annotations_json, caption)?;
    let _ = app.emit("basket-updated", ());
    Ok(())
}

pub fn read_image_data_url(path: &str) -> ScratResult<String> {
    let bytes = std::fs::read(path)?;
    let b64 = base64::engine::general_purpose::STANDARD.encode(bytes);
    Ok(format!("data:image/png;base64,{}", b64))
}
