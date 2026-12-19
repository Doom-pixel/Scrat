use crate::capture::PendingCaptureState;
use crate::db::Database;
use crate::models::{Basket, BasketItem, ScratError, ScratResult, ToastPayload};
use arboard::{Clipboard, ImageData};
#[cfg(not(target_os = "windows"))]
use enigo::{
    Direction::{Click, Press, Release},
    Enigo, Key, Keyboard, Settings,
};
use image::{DynamicImage, ImageFormat, RgbaImage};
use serde_json::json;
use std::borrow::Cow;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};
use uuid::Uuid;

#[cfg(target_os = "windows")]
mod win_input {
    use crate::models::{ScratError, ScratResult};
    use crate::shortcuts::SCRAT_INJECTED_MARKER;
    use std::mem::size_of;
    use std::time::{Duration, Instant};
    use winapi::um::winuser::{
        GetAsyncKeyState, GetClipboardSequenceNumber, SendInput, INPUT, INPUT_KEYBOARD,
        KEYBDINPUT, KEYEVENTF_KEYUP, VK_CONTROL, VK_LCONTROL, VK_LMENU, VK_LSHIFT, VK_LWIN,
        VK_MENU, VK_RCONTROL, VK_RMENU, VK_RSHIFT, VK_RWIN, VK_SHIFT,
    };

    #[inline]
    pub fn is_vk_down(vk: i32) -> bool {
        unsafe { (GetAsyncKeyState(vk) as u16 & 0x8000) != 0 }
    }

    pub fn wait_for_modifiers_release(max_wait_ms: u64) {
        let keys = [
            VK_LSHIFT,
            VK_RSHIFT,
            VK_SHIFT,
            VK_LCONTROL,
            VK_RCONTROL,
            VK_CONTROL,
            VK_LMENU,
            VK_RMENU,
            VK_MENU,
            VK_LWIN,
            VK_RWIN,
            0x43, // C
            0x56, // V
        ];
        let deadline = Instant::now() + Duration::from_millis(max_wait_ms);
        while Instant::now() < deadline {
            if !keys.iter().any(|&vk| is_vk_down(vk)) {
                break;
            }
            std::thread::sleep(Duration::from_millis(15));
        }
    }

    pub fn clipboard_sequence() -> u32 {
        unsafe { GetClipboardSequenceNumber() }
    }

    fn send_key_event(vk: u16, key_up: bool) -> ScratResult<()> {
        let mut input = INPUT {
            type_: INPUT_KEYBOARD,
            ..unsafe { std::mem::zeroed() }
        };
        unsafe {
            *input.u.ki_mut() = KEYBDINPUT {
                wVk: vk,
                wScan: 0,
                dwFlags: if key_up { KEYEVENTF_KEYUP } else { 0 },
                time: 0,
                dwExtraInfo: SCRAT_INJECTED_MARKER,
            };
        }
        let sent = unsafe { SendInput(1, &mut input, size_of::<INPUT>() as i32) };
        if sent == 1 {
            Ok(())
        } else {
            Err(ScratError::Input(format!(
                "SendInput échoué ({})",
                std::io::Error::last_os_error()
            )))
        }
    }

    pub fn send_ctrl_vk(vk: u16) -> ScratResult<()> {
        for mod_vk in [VK_LSHIFT, VK_RSHIFT, VK_LMENU, VK_RMENU] {
            if is_vk_down(mod_vk) {
                let _ = send_key_event(mod_vk as u16, true);
            }
        }
        std::thread::sleep(Duration::from_millis(15));
        send_key_event(VK_CONTROL as u16, false)?;
        std::thread::sleep(Duration::from_millis(15));
        send_key_event(vk, false)?;
        std::thread::sleep(Duration::from_millis(15));
        send_key_event(vk, true)?;
        std::thread::sleep(Duration::from_millis(15));
        send_key_event(VK_CONTROL as u16, true)?;
        Ok(())
    }
}

#[cfg(not(target_os = "windows"))]
fn modifier_key() -> Key {
    #[cfg(target_os = "macos")]
    {
        Key::Meta
    }
    #[cfg(not(target_os = "macos"))]
    {
        Key::Control
    }
}

pub fn simulate_copy() -> ScratResult<()> {
    #[cfg(target_os = "windows")]
    {
        win_input::send_ctrl_vk(0x43)
    }
    #[cfg(not(target_os = "windows"))]
    {
        let mut enigo =
            Enigo::new(&Settings::default()).map_err(|e| ScratError::Input(e.to_string()))?;
        let _ = enigo.key(Key::Shift, Release);
        let mod_key = modifier_key();
        enigo
            .key(mod_key, Press)
            .map_err(|e| ScratError::Input(e.to_string()))?;
        enigo
            .key(Key::Unicode('c'), Click)
            .map_err(|e| ScratError::Input(e.to_string()))?;
        enigo
            .key(mod_key, Release)
            .map_err(|e| ScratError::Input(e.to_string()))?;
        Ok(())
    }
}

pub fn simulate_paste() -> ScratResult<()> {
    #[cfg(target_os = "windows")]
    {
        win_input::send_ctrl_vk(0x56)
    }
    #[cfg(not(target_os = "windows"))]
    {
        let mut enigo =
            Enigo::new(&Settings::default()).map_err(|e| ScratError::Input(e.to_string()))?;
        let _ = enigo.key(Key::Shift, Release);
        let mod_key = modifier_key();
        enigo
            .key(mod_key, Press)
            .map_err(|e| ScratError::Input(e.to_string()))?;
        enigo
            .key(Key::Unicode('v'), Click)
            .map_err(|e| ScratError::Input(e.to_string()))?;
        enigo
            .key(mod_key, Release)
            .map_err(|e| ScratError::Input(e.to_string()))?;
        Ok(())
    }
}

fn looks_like_code(text: &str) -> bool {
    let lines = text.lines().count();
    let indicators = [
        "fn ", "pub ", "const ", "let ", "function ", "import ", "export ", "class ", "def ",
        "return ", "=>", "{", "}", "</", "SELECT ", "CREATE TABLE",
    ];
    lines >= 2 && indicators.iter().any(|ind| text.contains(ind))
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

pub fn compile_basket_text(basket: &Basket, items: &[BasketItem], format: &str) -> String {
    let norm = format.trim().to_lowercase();
    if norm == "xml" {
        let mut out = String::from("<scrat_context>\n");
        if !basket.prompt.trim().is_empty() {
            out.push_str(&format!(
                "  <prompt>{}</prompt>\n",
                xml_escape(basket.prompt.trim())
            ));
        }
        out.push_str("  <items>\n");
        let mut shot_idx = 0usize;
        for item in items {
            match item.item_type.as_str() {
                "screenshot" => {
                    shot_idx += 1;
                    let cap = item
                        .caption
                        .as_deref()
                        .filter(|c| !c.trim().is_empty())
                        .unwrap_or(&item.title);
                    out.push_str(&format!(
                        "    <screenshot index=\"{}\" caption=\"{}\" />\n",
                        shot_idx,
                        xml_escape(cap)
                    ));
                }
                "file" => {
                    let fp = item.file_path.as_deref().unwrap_or(&item.content);
                    out.push_str(&format!(
                        "    <file path=\"{}\" title=\"{}\">{}</file>\n",
                        xml_escape(fp),
                        xml_escape(&item.title),
                        xml_escape(item.content.trim())
                    ));
                }
                "ai_analysis" => {
                    let tag = item.source_tag.as_deref().unwrap_or("IA externe");
                    out.push_str(&format!(
                        "    <ai_analysis source=\"{}\" title=\"{}\">{}</ai_analysis>\n",
                        xml_escape(tag),
                        xml_escape(&item.title),
                        xml_escape(item.content.trim())
                    ));
                }
                other => {
                    out.push_str(&format!(
                        "    <item type=\"{}\" title=\"{}\">{}</item>\n",
                        xml_escape(other),
                        xml_escape(&item.title),
                        xml_escape(item.content.trim())
                    ));
                }
            }
        }
        out.push_str("  </items>\n</scrat_context>");
        return out;
    }

    if norm == "json" {
        let mut shot_idx = 0usize;
        let json_items: Vec<serde_json::Value> = items
            .iter()
            .map(|item| {
                if item.item_type == "screenshot" {
                    shot_idx += 1;
                    json!({
                        "type": "screenshot",
                        "index": shot_idx,
                        "caption": item.caption.as_deref().filter(|c| !c.trim().is_empty()).unwrap_or(&item.title)
                    })
                } else {
                    json!({
                        "type": item.item_type,
                        "title": item.title,
                        "content": item.content,
                        "filePath": item.file_path,
                        "sourceTag": item.source_tag,
                    })
                }
            })
            .collect();
        return serde_json::to_string_pretty(&json!({
            "prompt": basket.prompt.trim(),
            "items": json_items
        }))
        .unwrap_or_default();
    }

    if norm == "plain" || norm == "text" || norm == "texte brut" {
        let mut out = String::new();
        if !basket.prompt.trim().is_empty() {
            out.push_str(basket.prompt.trim());
            out.push_str("\n\n");
        }
        let mut shot_idx = 0usize;
        for item in items {
            if item.item_type == "screenshot" {
                shot_idx += 1;
                let cap = item
                    .caption
                    .as_deref()
                    .filter(|c| !c.trim().is_empty())
                    .unwrap_or(&item.title);
                out.push_str(&format!("[Capture #{} : {}]\n\n", shot_idx, cap));
            } else {
                out.push_str(&format!("{} :\n{}\n\n", item.title, item.content.trim()));
            }
        }
        return out.trim().to_string();
    }

    // Default Markdown
    let mut out = String::new();
    if !basket.prompt.trim().is_empty() {
        out.push_str(basket.prompt.trim());
        out.push_str("\n\n");
    }
    if !items.is_empty() {
        out.push_str("---\n\n");
    }
    let mut shot_idx = 0usize;
    for item in items {
        match item.item_type.as_str() {
            "screenshot" => {
                shot_idx += 1;
                let cap = item
                    .caption
                    .as_deref()
                    .filter(|c| !c.trim().is_empty())
                    .unwrap_or(&item.title);
                out.push_str(&format!("[Capture #{} — {}]\n\n", shot_idx, cap));
            }
            "code" => {
                out.push_str(&format!(
                    "### {}\n```\n{}\n```\n\n",
                    item.title,
                    item.content.trim()
                ));
            }
            "ai_analysis" => {
                let tag = item
                    .source_tag
                    .as_deref()
                    .filter(|t| !t.trim().is_empty())
                    .unwrap_or("IA externe");
                out.push_str(&format!(
                    "### {} (Source : {})\n{}\n\n",
                    item.title,
                    tag,
                    item.content.trim()
                ));
            }
            "file" => {
                let fp = item.file_path.as_deref().unwrap_or(&item.content);
                out.push_str(&format!("### Fichier : `{}`\n", fp));
                if !item.content.trim().is_empty() && item.content.trim() != fp.trim() {
                    out.push_str(item.content.trim());
                    out.push('\n');
                }
                out.push('\n');
            }
            _ => {
                out.push_str(&format!("### {}\n{}\n\n", item.title, item.content.trim()));
            }
        }
    }
    out.trim().to_string()
}

enum ClipboardSnapshot {
    Files(Vec<PathBuf>),
    Text(String),
    Image { width: usize, height: usize, bytes: Vec<u8> },
    Empty,
}

pub async fn handle_short_press_capture(app: AppHandle) -> ScratResult<()> {
    #[cfg(target_os = "windows")]
    {
        let before_seq = tokio::task::spawn_blocking(|| {
            win_input::wait_for_modifiers_release(420);
            win_input::clipboard_sequence()
        })
        .await
        .map_err(|e| ScratError::Message(e.to_string()))?;

        simulate_copy()?;

        let mut changed = false;
        for _ in 0..23 {
            tokio::time::sleep(Duration::from_millis(20)).await;
            if win_input::clipboard_sequence() != before_seq {
                changed = true;
                tokio::time::sleep(Duration::from_millis(30)).await;
                break;
            }
        }
        if !changed {
            crate::shortcuts::show_toast(
                &app,
                ToastPayload {
                    title: "Aucune sélection copiée".into(),
                    subtitle: Some("Sélectionnez du texte ou un fichier avant Ctrl+Shift+C".into()),
                    kind: "warning".into(),
                },
            );
            return Ok(());
        }
    }

    #[cfg(not(target_os = "windows"))]
    {
        simulate_copy()?;
        tokio::time::sleep(Duration::from_millis(120)).await;
    }

    let snapshot = tokio::task::spawn_blocking(|| -> ScratResult<ClipboardSnapshot> {
        let mut cb = Clipboard::new().map_err(|e| ScratError::Clipboard(e.to_string()))?;
        if let Ok(files) = cb.get().file_list() {
            let valid: Vec<PathBuf> = files.into_iter().filter(|p| p.exists()).collect();
            if !valid.is_empty() {
                return Ok(ClipboardSnapshot::Files(valid));
            }
        }
        if let Ok(text) = cb.get_text() {
            if !text.trim().is_empty() {
                return Ok(ClipboardSnapshot::Text(text));
            }
        }
        if let Ok(img) = cb.get_image() {
            return Ok(ClipboardSnapshot::Image {
                width: img.width,
                height: img.height,
                bytes: img.bytes.into_owned(),
            });
        }
        Ok(ClipboardSnapshot::Empty)
    })
    .await
    .map_err(|e| ScratError::Message(e.to_string()))??;

    let db = app
        .try_state::<Database>()
        .ok_or_else(|| ScratError::Message("Base de données indisponible".into()))?;

    match snapshot {
        ClipboardSnapshot::Empty => {
            return Ok(());
        }
        ClipboardSnapshot::Files(files) => {
            let count = files.len().min(10);
            let mut last_title = String::new();
            for path in files.into_iter().take(10) {
                let path_str = path.to_string_lossy().to_string();
                let fname = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("Fichier")
                    .to_string();
                last_title = fname.clone();
                db.add_basket_item(
                    "file".into(),
                    fname,
                    path_str.clone(),
                    None,
                    Some(path_str),
                    None,
                    None,
                )?;
            }
            let _ = app.emit("basket-updated", ());
            crate::shortcuts::show_toast(
                &app,
                ToastPayload {
                    title: "Ajouté au contexte Scrat".into(),
                    subtitle: Some(if count > 1 {
                        format!("{} fichiers ajoutés", count)
                    } else {
                        last_title
                    }),
                    kind: "success".into(),
                },
            );
            return Ok(());
        }
        ClipboardSnapshot::Image {
            width,
            height,
            bytes,
        } => {
            let pending = app
                .try_state::<PendingCaptureState>()
                .ok_or_else(|| ScratError::Capture("État de capture indisponible".into()))?;
            let rgba = RgbaImage::from_raw(width as u32, height as u32, bytes)
                .ok_or_else(|| ScratError::Capture("Données image invalides".into()))?;
            let file_id = Uuid::new_v4().to_string();
            let orig_path = pending.captures_dir.join(format!("{}_orig.png", file_id));
            let mut png_bytes = Vec::new();
            DynamicImage::ImageRgba8(rgba)
                .write_to(&mut Cursor::new(&mut png_bytes), ImageFormat::Png)
                .map_err(|e| ScratError::Capture(e.to_string()))?;
            std::fs::write(&orig_path, &png_bytes)?;

            let orig_str = orig_path.to_string_lossy().to_string();
            let title = format!("Image ({}x{})", width, height);
            db.add_basket_item(
                "screenshot".into(),
                title.clone(),
                String::new(),
                None,
                None,
                Some(orig_str),
                None,
            )?;
            let _ = app.emit("basket-updated", ());
            crate::shortcuts::show_toast(
                &app,
                ToastPayload {
                    title: "Image ajoutée au contexte Scrat".into(),
                    subtitle: Some(title),
                    kind: "success".into(),
                },
            );
            return Ok(());
        }
        ClipboardSnapshot::Text(text) => {
            let trimmed = text.trim().to_string();
            if trimmed.is_empty() {
                return Ok(());
            }

            let cleaned_path = trimmed.trim_matches('"').trim_matches('\'');
            let (item_type, title, file_path) =
                if !cleaned_path.contains('\n') && Path::new(cleaned_path).exists() {
                    let fname = Path::new(cleaned_path)
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("Fichier")
                        .to_string();
                    ("file".to_string(), fname, Some(cleaned_path.to_string()))
                } else if looks_like_code(&trimmed) {
                    let first_line = trimmed
                        .lines()
                        .next()
                        .unwrap_or("Extrait de code")
                        .chars()
                        .take(42)
                        .collect::<String>();
                    ("code".to_string(), first_line, None)
                } else {
                    let first_line = trimmed
                        .lines()
                        .next()
                        .unwrap_or("Note")
                        .chars()
                        .take(42)
                        .collect::<String>();
                    ("note".to_string(), first_line, None)
                };

            db.add_basket_item(item_type, title.clone(), trimmed, None, file_path, None, None)?;
            let _ = app.emit("basket-updated", ());

            crate::shortcuts::show_toast(
                &app,
                ToastPayload {
                    title: "Ajouté au contexte Scrat".into(),
                    subtitle: Some(title),
                    kind: "success".into(),
                },
            );

            Ok(())
        }
    }
}

pub fn copy_compiled_text_to_clipboard(app: &AppHandle) -> ScratResult<String> {
    let db = app
        .try_state::<Database>()
        .ok_or_else(|| ScratError::Message("Base de données indisponible".into()))?;
    let active = db.get_active_basket()?;
    let settings = db.get_settings()?;

    let text = if active.basket.active_view == "structured" {
        active
            .basket
            .structured_content
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .map(|s| s.to_string())
            .unwrap_or_else(|| compile_basket_text(&active.basket, &active.items, &settings.output_format))
    } else {
        compile_basket_text(&active.basket, &active.items, &settings.output_format)
    };

    let mut cb = Clipboard::new().map_err(|e| ScratError::Clipboard(e.to_string()))?;
    cb.set_text(text.clone())
        .map_err(|e| ScratError::Clipboard(e.to_string()))?;
    Ok(text)
}

pub async fn execute_smart_paste(app: AppHandle, from_ui: bool) -> ScratResult<()> {
    let db = app
        .try_state::<Database>()
        .ok_or_else(|| ScratError::Message("Base de données indisponible".into()))?;

    let mut active = db.get_active_basket()?;
    let settings = db.get_settings()?;

    if active.items.is_empty() && active.basket.prompt.trim().is_empty() {
        crate::shortcuts::show_toast(
            &app,
            ToastPayload {
                title: "Contexte vide".into(),
                subtitle: Some("Rien à coller pour le moment".into()),
                kind: "warning".into(),
            },
        );
        return Ok(());
    }

    if settings.auto_structure_before_paste
        && active.basket.structured_content.as_deref().unwrap_or("").trim().is_empty()
        && (settings.structuring_engine.is_some() || settings.primary_engine.is_some())
    {
        let _ = crate::ai::router::run_structuring(app.clone(), "auto-paste".into()).await;
        if let Ok(updated) = db.get_active_basket() {
            active = updated;
        }
    }

    let overlay_visible = app
        .get_webview_window("overlay")
        .and_then(|w| w.is_visible().ok())
        .unwrap_or(false);

    if overlay_visible {
        let app_hide = app.clone();
        let _ = app.run_on_main_thread(move || {
            if let Some(win) = app_hide.get_webview_window("overlay") {
                let _ = win.hide();
            }
        });
        tokio::time::sleep(Duration::from_millis(150)).await;
    } else if from_ui {
        let main_visible = app
            .get_webview_window("main")
            .and_then(|w| w.is_visible().ok())
            .unwrap_or(false);
        if main_visible {
            let app_min = app.clone();
            let _ = app.run_on_main_thread(move || {
                if let Some(win) = app_min.get_webview_window("main") {
                    let _ = win.minimize();
                }
            });
            tokio::time::sleep(Duration::from_millis(220)).await;
        }
    }

    #[cfg(target_os = "windows")]
    if !from_ui {
        let _ = tokio::task::spawn_blocking(|| {
            win_input::wait_for_modifiers_release(420);
        })
        .await;
    }

    let text_to_paste = if active.basket.active_view == "structured" {
        active
            .basket
            .structured_content
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .map(|s| s.to_string())
            .unwrap_or_else(|| compile_basket_text(&active.basket, &active.items, &settings.output_format))
    } else {
        compile_basket_text(&active.basket, &active.items, &settings.output_format)
    };

    let delay_ms = settings.paste_delay_ms.clamp(50, 600);
    let mut pasted_images = 0usize;

    if settings.include_screenshots {
        for item in &active.items {
            if item.item_type == "screenshot" {
                let img_path = item
                    .annotated_image_path
                    .as_deref()
                    .filter(|p| !p.is_empty())
                    .or(item.original_image_path.as_deref());

                if let Some(path) = img_path {
                    let path_owned = path.to_string();
                    let paste_res = tokio::task::spawn_blocking(move || -> ScratResult<()> {
                        let dyn_img = image::open(&path_owned)
                            .map_err(|e| ScratError::Capture(e.to_string()))?;
                        let rgba = dyn_img.to_rgba8();
                        let (w, h) = rgba.dimensions();
                        let mut cb =
                            Clipboard::new().map_err(|e| ScratError::Clipboard(e.to_string()))?;
                        cb.set_image(ImageData {
                            width: w as usize,
                            height: h as usize,
                            bytes: Cow::Owned(rgba.into_raw()),
                        })
                        .map_err(|e| ScratError::Clipboard(e.to_string()))?;
                        simulate_paste()?;
                        Ok(())
                    })
                    .await
                    .map_err(|e| ScratError::Message(e.to_string()))?;

                    if paste_res.is_ok() {
                        pasted_images += 1;
                        tokio::time::sleep(Duration::from_millis(delay_ms)).await;
                    }
                }
            }
        }
    }

    if !text_to_paste.trim().is_empty() {
        let text_clone = text_to_paste.clone();
        tokio::task::spawn_blocking(move || -> ScratResult<()> {
            let mut cb = Clipboard::new().map_err(|e| ScratError::Clipboard(e.to_string()))?;
            cb.set_text(text_clone)
                .map_err(|e| ScratError::Clipboard(e.to_string()))?;
            simulate_paste()?;
            Ok(())
        })
        .await
        .map_err(|e| ScratError::Message(e.to_string()))??;
    }

    crate::shortcuts::show_toast(
        &app,
        ToastPayload {
            title: "Contexte collé".into(),
            subtitle: if pasted_images > 0 {
                Some(format!("{} capture(s) + texte", pasted_images))
            } else {
                Some("Texte collé".into())
            },
            kind: "success".into(),
        },
    );

    Ok(())
}
