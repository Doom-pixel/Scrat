use crate::capture;
use crate::constants::DEFAULT_LONG_PRESS_MS;
use crate::models::ToastPayload;
use crate::paste;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, RwLock};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition};

pub const SCRAT_INJECTED_MARKER: usize = 0x5343_5241;

static TOAST_GEN: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone)]
pub struct ShortcutRuntimeConfig {
    pub long_press_threshold_ms: u64,
    pub overlay_shortcut: String,
}

impl Default for ShortcutRuntimeConfig {
    fn default() -> Self {
        Self {
            long_press_threshold_ms: DEFAULT_LONG_PRESS_MS,
            overlay_shortcut: "Alt+Space".into(),
        }
    }
}

pub struct ShortcutState {
    pub config: Arc<RwLock<ShortcutRuntimeConfig>>,
}

impl ShortcutState {
    pub fn new(long_press_threshold_ms: u64, overlay_shortcut: String) -> Self {
        Self {
            config: Arc::new(RwLock::new(ShortcutRuntimeConfig {
                long_press_threshold_ms,
                overlay_shortcut,
            })),
        }
    }

    pub fn update(&self, long_press_threshold_ms: u64, overlay_shortcut: String) {
        let mut cfg = self.config.write().unwrap();
        cfg.long_press_threshold_ms = long_press_threshold_ms.clamp(300, 2000);
        cfg.overlay_shortcut = overlay_shortcut;
    }
}

#[derive(Debug)]
enum HookAction {
    StartLongPressTimer { gen: u64, threshold_ms: u64 },
    ShortPressCopy,
    SmartPaste,
    ToggleOverlay,
    CancelCapture,
}

pub fn toggle_overlay_window(app: &AppHandle) {
    let app_handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        if let Some(win) = app_handle.get_webview_window("overlay") {
            let is_visible = win.is_visible().unwrap_or(false);
            if is_visible {
                let _ = win.hide();
            } else {
                let _ = win.unminimize();
                let _ = win.center();
                let _ = win.set_always_on_top(true);
                let _ = win.show();
                let _ = win.set_focus();
                let _ = app_handle.emit("overlay-opened", ());
            }
        }
    });
}

pub fn show_toast(app: &AppHandle, payload: ToastPayload) {
    let app_clone = app.clone();
    let my_gen = TOAST_GEN.fetch_add(1, Ordering::SeqCst) + 1;
    tauri::async_runtime::spawn(async move {
        if let Some(toast) = app_clone.get_webview_window("toast") {
            if let Ok(Some(monitor)) = toast.primary_monitor() {
                let size = monitor.size();
                let pos = monitor.position();
                let scale = monitor.scale_factor();
                let outer = toast.outer_size().ok();
                let toast_w = outer
                    .map(|s| s.width as i32)
                    .unwrap_or_else(|| (340.0 * scale) as i32);
                let toast_h = outer
                    .map(|s| s.height as i32)
                    .unwrap_or_else(|| (76.0 * scale) as i32);
                let margin_x = (20.0 * scale) as i32;
                let margin_y = (64.0 * scale) as i32;
                let x = pos.x + (size.width as i32) - toast_w - margin_x;
                let y = pos.y + (size.height as i32) - toast_h - margin_y;
                let _ = toast.set_position(PhysicalPosition::new(x, y));
            }
            let _ = toast.emit("toast-show", payload);
            let _ = toast.show();
            tokio::time::sleep(Duration::from_millis(2400)).await;
            if TOAST_GEN.load(Ordering::SeqCst) == my_gen {
                let _ = toast.hide();
            }
        }
    });
}

pub fn token_to_vk(tok: &str) -> Option<u32> {
    match tok.to_lowercase().as_str() {
        "space" | "espace" => Some(0x20),
        "tab" => Some(0x09),
        "enter" | "return" => Some(0x0D),
        "escape" | "esc" => Some(0x1B),
        "backquote" | "`" => Some(0xC0),
        "minus" | "-" => Some(0xBD),
        "equal" | "=" => Some(0xBB),
        "bracketleft" | "[" => Some(0xDB),
        "bracketright" | "]" => Some(0xDD),
        "slash" | "/" => Some(0xBF),
        "backslash" | "\\" => Some(0xDC),
        "semicolon" | ";" => Some(0xBA),
        "quote" | "'" => Some(0xDE),
        "comma" | "," => Some(0xBC),
        "period" | "." => Some(0xBE),
        "a" => Some(0x41),
        "b" => Some(0x42),
        "c" => Some(0x43),
        "d" => Some(0x44),
        "e" => Some(0x45),
        "f" => Some(0x46),
        "g" => Some(0x47),
        "h" => Some(0x48),
        "i" => Some(0x49),
        "j" => Some(0x4A),
        "k" => Some(0x4B),
        "l" => Some(0x4C),
        "m" => Some(0x4D),
        "n" => Some(0x4E),
        "o" => Some(0x4F),
        "p" => Some(0x50),
        "q" => Some(0x51),
        "r" => Some(0x52),
        "s" => Some(0x53),
        "t" => Some(0x54),
        "u" => Some(0x55),
        "v" => Some(0x56),
        "w" => Some(0x57),
        "x" => Some(0x58),
        "y" => Some(0x59),
        "z" => Some(0x5A),
        "0" => Some(0x30),
        "1" => Some(0x31),
        "2" => Some(0x32),
        "3" => Some(0x33),
        "4" => Some(0x34),
        "5" => Some(0x35),
        "6" => Some(0x36),
        "7" => Some(0x37),
        "8" => Some(0x38),
        "9" => Some(0x39),
        "f1" => Some(0x70),
        "f2" => Some(0x71),
        "f3" => Some(0x72),
        "f4" => Some(0x73),
        "f5" => Some(0x74),
        "f6" => Some(0x75),
        "f7" => Some(0x76),
        "f8" => Some(0x77),
        "f9" => Some(0x78),
        "f10" => Some(0x79),
        "f11" => Some(0x7A),
        "f12" => Some(0x7B),
        _ => None,
    }
}

pub fn matches_vk_shortcut(
    shortcut: &str,
    vk: u32,
    ctrl: bool,
    shift: bool,
    alt: bool,
    meta: bool,
) -> bool {
    let parts: Vec<String> = shortcut
        .split('+')
        .map(|s| s.trim().to_lowercase())
        .filter(|s| !s.is_empty())
        .collect();
    if parts.is_empty() {
        return false;
    }

    let mut need_ctrl = false;
    let mut need_shift = false;
    let mut need_alt = false;
    let mut need_meta = false;
    let mut trigger: Option<u32> = None;

    for p in parts {
        match p.as_str() {
            "ctrl" | "control" => need_ctrl = true,
            "shift" | "maj" => need_shift = true,
            "alt" | "option" => need_alt = true,
            "meta" | "win" | "cmd" | "super" => need_meta = true,
            other => {
                trigger = token_to_vk(other);
            }
        }
    }

    trigger == Some(vk)
        && ctrl == need_ctrl
        && shift == need_shift
        && alt == need_alt
        && meta == need_meta
}

pub fn start_global_shortcut_listener(
    app: AppHandle,
    config: Arc<RwLock<ShortcutRuntimeConfig>>,
    capture_active: Arc<AtomicBool>,
) {
    let c_generation = Arc::new(AtomicU64::new(0));
    let c_long_triggered = Arc::new(AtomicBool::new(false));
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<HookAction>();

    let app_exec = app.clone();
    let gen_exec = c_generation.clone();
    let long_exec = c_long_triggered.clone();
    tauri::async_runtime::spawn(async move {
        while let Some(action) = rx.recv().await {
            match action {
                HookAction::StartLongPressTimer { gen, threshold_ms } => {
                    let app_t = app_exec.clone();
                    let gen_t = gen_exec.clone();
                    let long_t = long_exec.clone();
                    tauri::async_runtime::spawn(async move {
                        tokio::time::sleep(Duration::from_millis(threshold_ms)).await;
                        if gen_t.load(Ordering::SeqCst) == gen
                            && long_t
                                .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
                                .is_ok()
                        {
                            let _ = capture::start_screen_capture(&app_t).await;
                        }
                    });
                }
                HookAction::ShortPressCopy => {
                    let app_c = app_exec.clone();
                    tauri::async_runtime::spawn(async move {
                        if let Err(err) = paste::handle_short_press_capture(app_c.clone()).await {
                            show_toast(
                                &app_c,
                                ToastPayload {
                                    title: "Erreur de copie Scrat".into(),
                                    subtitle: Some(err.to_string()),
                                    kind: "error".into(),
                                },
                            );
                        }
                    });
                }
                HookAction::SmartPaste => {
                    let app_p = app_exec.clone();
                    tauri::async_runtime::spawn(async move {
                        if let Err(err) = paste::execute_smart_paste(app_p.clone(), false).await {
                            show_toast(
                                &app_p,
                                ToastPayload {
                                    title: "Erreur de collage Scrat".into(),
                                    subtitle: Some(err.to_string()),
                                    kind: "error".into(),
                                },
                            );
                        }
                    });
                }
                HookAction::ToggleOverlay => {
                    toggle_overlay_window(&app_exec);
                }
                HookAction::CancelCapture => {
                    capture::cancel_region_capture(&app_exec);
                }
            }
        }
    });

    #[cfg(target_os = "windows")]
    {
        windows_hook::spawn_hook_thread(
            tx,
            config,
            capture_active,
            c_generation,
            c_long_triggered,
        );
    }

    #[cfg(not(target_os = "windows"))]
    {
        non_windows_hook::spawn_hook_thread(
            tx,
            config,
            capture_active,
            c_generation,
            c_long_triggered,
        );
    }
}

#[cfg(target_os = "windows")]
mod windows_hook {
    use super::{matches_vk_shortcut, HookAction, ShortcutRuntimeConfig, SCRAT_INJECTED_MARKER};
    use std::cell::RefCell;
    use std::ptr::null_mut;
    use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
    use std::sync::{Arc, RwLock};
    use tokio::sync::mpsc::UnboundedSender;
    use winapi::shared::minwindef::{LPARAM, LRESULT, WPARAM};
    use winapi::um::errhandlingapi::GetLastError;
    use winapi::um::winuser::{
        CallNextHookEx, DispatchMessageW, GetAsyncKeyState, GetMessageW, SetWindowsHookExW,
        TranslateMessage, UnhookWindowsHookEx, HC_ACTION, KBDLLHOOKSTRUCT, LLKHF_ALTDOWN,
        LLKHF_INJECTED, MSG, VK_CONTROL, VK_ESCAPE, VK_LCONTROL, VK_LSHIFT, VK_LWIN, VK_MENU,
        VK_RCONTROL, VK_RSHIFT, VK_RWIN, VK_SHIFT, WH_KEYBOARD_LL, WM_KEYDOWN, WM_KEYUP,
        WM_SYSKEYDOWN, WM_SYSKEYUP,
    };

    const VK_C: u32 = 0x43;
    const VK_V: u32 = 0x56;

    struct WinHookCtx {
        tx: UnboundedSender<HookAction>,
        config: Arc<RwLock<ShortcutRuntimeConfig>>,
        capture_active: Arc<AtomicBool>,
        c_gen: Arc<AtomicU64>,
        c_long_triggered: Arc<AtomicBool>,
        c_pressed: bool,
        c_swallowed: bool,
        v_pressed: bool,
        v_swallowed: bool,
        overlay_swallowed_vk: Option<u32>,
    }

    thread_local! {
        static HOOK_CTX: RefCell<Option<WinHookCtx>> = const { RefCell::new(None) };
    }

    #[inline]
    unsafe fn is_vk_down(vk: i32) -> bool {
        (GetAsyncKeyState(vk) as u16 & 0x8000) != 0
    }

    #[inline]
    fn is_ctrl_or_shift_vk(vk: u32) -> bool {
        matches!(
            vk as i32,
            VK_CONTROL | VK_LCONTROL | VK_RCONTROL | VK_SHIFT | VK_LSHIFT | VK_RSHIFT
        )
    }

    unsafe extern "system" fn win_keyboard_proc(
        code: i32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        if code != HC_ACTION || lparam == 0 {
            return CallNextHookEx(null_mut(), code, wparam, lparam);
        }

        let kb = *(lparam as *const KBDLLHOOKSTRUCT);
        if (kb.flags & LLKHF_INJECTED) != 0 || kb.dwExtraInfo == SCRAT_INJECTED_MARKER {
            return CallNextHookEx(null_mut(), code, wparam, lparam);
        }

        let msg = wparam as u32;
        let is_down = msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN;
        let is_up = msg == WM_KEYUP || msg == WM_SYSKEYUP;
        if !is_down && !is_up {
            return CallNextHookEx(null_mut(), code, wparam, lparam);
        }

        let ctrl = is_vk_down(VK_CONTROL);
        let shift = is_vk_down(VK_SHIFT);
        let alt = is_vk_down(VK_MENU) || ((kb.flags & LLKHF_ALTDOWN) != 0);
        let meta = is_vk_down(VK_LWIN) || is_vk_down(VK_RWIN);
        let vk = kb.vkCode;

        let swallow = HOOK_CTX.with(|cell| {
            let Ok(mut guard) = cell.try_borrow_mut() else {
                return false;
            };
            let Some(ctx) = guard.as_mut() else {
                return false;
            };

            if is_down {
                if vk == VK_ESCAPE as u32 && ctx.capture_active.load(Ordering::Relaxed) {
                    let _ = ctx.tx.send(HookAction::CancelCapture);
                    return true;
                }

                if vk == VK_C {
                    if ctx.c_pressed {
                        if !ctrl || !shift {
                            ctx.c_pressed = false;
                            ctx.c_swallowed = false;
                        } else {
                            return true;
                        }
                    }
                    if ctrl && shift && !alt && !meta {
                        ctx.c_pressed = true;
                        ctx.c_swallowed = true;
                        ctx.c_long_triggered.store(false, Ordering::SeqCst);
                        let gen = ctx.c_gen.fetch_add(1, Ordering::SeqCst) + 1;
                        let threshold_ms = ctx
                            .config
                            .try_read()
                            .map(|c| c.long_press_threshold_ms)
                            .unwrap_or(1000);
                        let _ = ctx.tx.send(HookAction::StartLongPressTimer { gen, threshold_ms });
                        return true;
                    }
                }

                if vk == VK_V {
                    if ctx.v_pressed {
                        if !ctrl || !shift {
                            ctx.v_pressed = false;
                            ctx.v_swallowed = false;
                        } else {
                            return true;
                        }
                    }
                    if ctrl && shift && !alt && !meta {
                        ctx.v_pressed = true;
                        ctx.v_swallowed = true;
                        let _ = ctx.tx.send(HookAction::SmartPaste);
                        return true;
                    }
                }

                if let Ok(cfg) = ctx.config.try_read() {
                    if matches_vk_shortcut(&cfg.overlay_shortcut, vk, ctrl, shift, alt, meta) {
                        if ctx.overlay_swallowed_vk != Some(vk) {
                            ctx.overlay_swallowed_vk = Some(vk);
                            let _ = ctx.tx.send(HookAction::ToggleOverlay);
                        }
                        return true;
                    }
                }

                false
            } else {
                if vk == VK_C && (ctx.c_pressed || ctx.c_swallowed) {
                    if ctx.c_pressed {
                        ctx.c_pressed = false;
                        ctx.c_gen.fetch_add(1, Ordering::SeqCst);
                        if !ctx.c_long_triggered.load(Ordering::SeqCst) {
                            let _ = ctx.tx.send(HookAction::ShortPressCopy);
                        }
                    }
                    let was_swallowed = ctx.c_swallowed;
                    ctx.c_swallowed = false;
                    return was_swallowed;
                }

                if ctx.c_pressed && is_ctrl_or_shift_vk(vk) {
                    ctx.c_pressed = false;
                    ctx.c_gen.fetch_add(1, Ordering::SeqCst);
                    if !ctx.c_long_triggered.load(Ordering::SeqCst) {
                        let _ = ctx.tx.send(HookAction::ShortPressCopy);
                    }
                    return false;
                }

                if vk == VK_V && (ctx.v_pressed || ctx.v_swallowed) {
                    ctx.v_pressed = false;
                    let was_swallowed = ctx.v_swallowed;
                    ctx.v_swallowed = false;
                    return was_swallowed;
                }

                if ctx.overlay_swallowed_vk == Some(vk) {
                    ctx.overlay_swallowed_vk = None;
                    return true;
                }

                false
            }
        });

        if swallow {
            1
        } else {
            CallNextHookEx(null_mut(), code, wparam, lparam)
        }
    }

    pub fn spawn_hook_thread(
        tx: UnboundedSender<HookAction>,
        config: Arc<RwLock<ShortcutRuntimeConfig>>,
        capture_active: Arc<AtomicBool>,
        c_gen: Arc<AtomicU64>,
        c_long_triggered: Arc<AtomicBool>,
    ) {
        std::thread::Builder::new()
            .name("scrat-win-kb-hook".into())
            .spawn(move || {
                HOOK_CTX.with(|cell| {
                    *cell.borrow_mut() = Some(WinHookCtx {
                        tx,
                        config,
                        capture_active,
                        c_gen,
                        c_long_triggered,
                        c_pressed: false,
                        c_swallowed: false,
                        v_pressed: false,
                        v_swallowed: false,
                        overlay_swallowed_vk: None,
                    });
                });

                unsafe {
                    let hook = SetWindowsHookExW(
                        WH_KEYBOARD_LL,
                        Some(win_keyboard_proc),
                        null_mut(),
                        0,
                    );
                    if hook.is_null() {
                        eprintln!(
                            "Scrat SetWindowsHookExW(WH_KEYBOARD_LL) failed: {}",
                            GetLastError()
                        );
                        return;
                    }

                    let mut msg: MSG = std::mem::zeroed();
                    while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
                        TranslateMessage(&msg);
                        DispatchMessageW(&msg);
                    }
                    UnhookWindowsHookEx(hook);
                }
            })
            .expect("Failed to spawn Scrat keyboard hook thread");
    }
}

#[cfg(not(target_os = "windows"))]
mod non_windows_hook {
    use super::{matches_vk_shortcut, HookAction, ShortcutRuntimeConfig};
    use rdev::{listen, Event, EventType, Key};
    use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
    use std::sync::{Arc, Mutex, RwLock};
    use tokio::sync::mpsc::UnboundedSender;

    #[derive(Default)]
    struct HookFlags {
        ctrl: bool,
        shift: bool,
        alt: bool,
        meta: bool,
        c_pressed: bool,
        v_pressed: bool,
        overlay_key_held: Option<Key>,
    }

    fn rdev_key_to_vk(key: Key) -> Option<u32> {
        match key {
            Key::Space => Some(0x20),
            Key::Tab => Some(0x09),
            Key::Return => Some(0x0D),
            Key::Escape => Some(0x1B),
            Key::BackQuote => Some(0xC0),
            Key::Minus => Some(0xBD),
            Key::Equal => Some(0xBB),
            Key::LeftBracket => Some(0xDB),
            Key::RightBracket => Some(0xDD),
            Key::Slash => Some(0xBF),
            Key::BackSlash => Some(0xDC),
            Key::SemiColon => Some(0xBA),
            Key::Quote => Some(0xDE),
            Key::Comma => Some(0xBC),
            Key::Dot => Some(0xBE),
            Key::KeyA => Some(0x41),
            Key::KeyB => Some(0x42),
            Key::KeyC => Some(0x43),
            Key::KeyD => Some(0x44),
            Key::KeyE => Some(0x45),
            Key::KeyF => Some(0x46),
            Key::KeyG => Some(0x47),
            Key::KeyH => Some(0x48),
            Key::KeyI => Some(0x49),
            Key::KeyJ => Some(0x4A),
            Key::KeyK => Some(0x4B),
            Key::KeyL => Some(0x4C),
            Key::KeyM => Some(0x4D),
            Key::KeyN => Some(0x4E),
            Key::KeyO => Some(0x4F),
            Key::KeyP => Some(0x50),
            Key::KeyQ => Some(0x51),
            Key::KeyR => Some(0x52),
            Key::KeyS => Some(0x53),
            Key::KeyT => Some(0x54),
            Key::KeyU => Some(0x55),
            Key::KeyV => Some(0x56),
            Key::KeyW => Some(0x57),
            Key::KeyX => Some(0x58),
            Key::KeyY => Some(0x59),
            Key::KeyZ => Some(0x5A),
            Key::Num0 => Some(0x30),
            Key::Num1 => Some(0x31),
            Key::Num2 => Some(0x32),
            Key::Num3 => Some(0x33),
            Key::Num4 => Some(0x34),
            Key::Num5 => Some(0x35),
            Key::Num6 => Some(0x36),
            Key::Num7 => Some(0x37),
            Key::Num8 => Some(0x38),
            Key::Num9 => Some(0x39),
            Key::F1 => Some(0x70),
            Key::F2 => Some(0x71),
            Key::F3 => Some(0x72),
            Key::F4 => Some(0x73),
            Key::F5 => Some(0x74),
            Key::F6 => Some(0x75),
            Key::F7 => Some(0x76),
            Key::F8 => Some(0x77),
            Key::F9 => Some(0x78),
            Key::F10 => Some(0x79),
            Key::F11 => Some(0x7A),
            Key::F12 => Some(0x7B),
            _ => None,
        }
    }

    pub fn spawn_hook_thread(
        tx: UnboundedSender<HookAction>,
        config: Arc<RwLock<ShortcutRuntimeConfig>>,
        capture_active: Arc<AtomicBool>,
        c_gen: Arc<AtomicU64>,
        c_long_triggered: Arc<AtomicBool>,
    ) {
        let flags = Arc::new(Mutex::new(HookFlags::default()));
        std::thread::spawn(move || {
            let callback = move |event: Event| match event.event_type {
                EventType::KeyPress(key) => {
                    let mut st = flags.lock().unwrap();
                    match key {
                        Key::ControlLeft | Key::ControlRight => st.ctrl = true,
                        Key::ShiftLeft | Key::ShiftRight => st.shift = true,
                        Key::Alt | Key::AltGr => st.alt = true,
                        Key::MetaLeft | Key::MetaRight => st.meta = true,
                        Key::Escape => {
                            if capture_active.load(Ordering::Relaxed) {
                                let _ = tx.send(HookAction::CancelCapture);
                            }
                        }
                        _ => {
                            let primary_mod = if cfg!(target_os = "macos") {
                                st.meta || st.ctrl
                            } else {
                                st.ctrl
                            };

                            if key == Key::KeyC && primary_mod && st.shift {
                                if st.c_pressed {
                                    return;
                                }
                                st.c_pressed = true;
                                c_long_triggered.store(false, Ordering::SeqCst);
                                let gen = c_gen.fetch_add(1, Ordering::SeqCst) + 1;
                                let threshold_ms = config
                                    .try_read()
                                    .map(|c| c.long_press_threshold_ms)
                                    .unwrap_or(1000);
                                let _ = tx.send(HookAction::StartLongPressTimer { gen, threshold_ms });
                                return;
                            }

                            if key == Key::KeyV && primary_mod && st.shift && !st.v_pressed {
                                st.v_pressed = true;
                                let _ = tx.send(HookAction::SmartPaste);
                                return;
                            }

                            if st.overlay_key_held != Some(key) {
                                if let (Some(vk), Ok(cfg)) = (rdev_key_to_vk(key), config.try_read())
                                {
                                    if matches_vk_shortcut(
                                        &cfg.overlay_shortcut,
                                        vk,
                                        st.ctrl,
                                        st.shift,
                                        st.alt,
                                        st.meta,
                                    ) {
                                        st.overlay_key_held = Some(key);
                                        let _ = tx.send(HookAction::ToggleOverlay);
                                    }
                                }
                            }
                        }
                    }
                }
                EventType::KeyRelease(key) => {
                    let mut st = flags.lock().unwrap();
                    match key {
                        Key::ControlLeft | Key::ControlRight => st.ctrl = false,
                        Key::ShiftLeft | Key::ShiftRight => st.shift = false,
                        Key::Alt | Key::AltGr => st.alt = false,
                        Key::MetaLeft | Key::MetaRight => st.meta = false,
                        Key::KeyC => {
                            if st.c_pressed {
                                st.c_pressed = false;
                                c_gen.fetch_add(1, Ordering::SeqCst);
                                if !c_long_triggered.load(Ordering::SeqCst) {
                                    let _ = tx.send(HookAction::ShortPressCopy);
                                }
                            }
                        }
                        Key::KeyV => {
                            st.v_pressed = false;
                        }
                        _ => {}
                    }
                    if st.overlay_key_held == Some(key) {
                        st.overlay_key_held = None;
                    }
                }
                _ => {}
            };

            if let Err(err) = listen(callback) {
                eprintln!("Scrat global shortcut listener error: {:?}", err);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::{matches_vk_shortcut, token_to_vk};

    #[test]
    fn token_mapping_handles_letters_digits_fn_and_french_space() {
        assert_eq!(token_to_vk("Space"), Some(0x20));
        assert_eq!(token_to_vk("Espace"), Some(0x20));
        assert_eq!(token_to_vk("a"), Some(0x41));
        assert_eq!(token_to_vk("Z"), Some(0x5A));
        assert_eq!(token_to_vk("0"), Some(0x30));
        assert_eq!(token_to_vk("f8"), Some(0x77));
        assert_eq!(token_to_vk("F12"), Some(0x7B));
        assert_eq!(token_to_vk("unknown_key"), None);
    }

    #[test]
    fn matches_default_and_custom_shortcuts() {
        assert!(matches_vk_shortcut("Alt+Space", 0x20, false, false, true, false));
        assert!(!matches_vk_shortcut("Alt+Space", 0x20, true, false, true, false)); // AltGr must not match Alt+Space
        assert!(matches_vk_shortcut("Maj+Espace", 0x20, false, true, false, false));
        assert!(matches_vk_shortcut("Alt+A", 0x41, false, false, true, false));
        assert!(matches_vk_shortcut("Ctrl+Shift+K", 0x4B, true, true, false, false));
        assert!(matches_vk_shortcut("F8", 0x77, false, false, false, false));
        assert!(!matches_vk_shortcut("", 0x20, false, false, false, false));
    }
}
