use crate::models::{AppSettings, PaletteId, ThemeMode};
use tauri::{image::Image, AppHandle, Manager};

fn palette_rgb(id: &PaletteId, is_dark: bool) -> (f32, f32, f32) {
    match (id, is_dark) {
        (PaletteId::Rose, false) => (219.0, 39.0, 119.0),
        (PaletteId::Rose, true) => (244.0, 114.0, 182.0),
        (PaletteId::Violet, false) => (124.0, 58.0, 237.0),
        (PaletteId::Violet, true) => (167.0, 139.0, 250.0),
        (PaletteId::Blue, false) => (37.0, 99.0, 235.0),
        (PaletteId::Blue, true) => (96.0, 165.0, 250.0),
        (PaletteId::Green, false) => (5.0, 150.0, 105.0),
        (PaletteId::Green, true) => (52.0, 211.0, 153.0),
        (PaletteId::Orange, false) => (234.0, 88.0, 12.0),
        (PaletteId::Orange, true) => (251.0, 146.0, 60.0),
        (PaletteId::Slate, false) => (39.0, 39.0, 42.0),
        (PaletteId::Slate, true) => (161.0, 161.0, 170.0),
    }
}

fn point_in_poly(x: f32, y: f32, poly: &[(f32, f32)]) -> bool {
    let mut inside = false;
    let n = poly.len();
    let mut j = n - 1;
    for i in 0..n {
        let (xi, yi) = poly[i];
        let (xj, yj) = poly[j];
        if ((yi > y) != (yj > y)) && (x < (xj - xi) * (y - yi) / (yj - yi + 1e-6) + xi) {
            inside = !inside;
        }
        j = i;
    }
    inside
}

const STEM_POLY: &[(f32, f32)] = &[(39.5, 19.5), (41.8, 14.2), (44.8, 15.1), (42.2, 20.8)];
const CAP_BASE_POLY: &[(f32, f32)] = &[
    (19.0, 26.0),
    (24.0, 20.0),
    (35.0, 16.0),
    (42.0, 19.0),
    (47.0, 26.0),
    (44.0, 31.0),
    (20.0, 28.0),
];
const CAP_LIGHT_POLY: &[(f32, f32)] = &[(24.0, 20.0), (35.0, 16.0), (37.0, 24.0), (27.0, 24.0)];
const CAP_DARK_POLY: &[(f32, f32)] = &[
    (37.0, 24.0),
    (42.0, 19.0),
    (47.0, 26.0),
    (44.0, 31.0),
    (33.0, 29.0),
];
const NUT_LEFT_POLY: &[(f32, f32)] = &[(21.0, 29.0), (33.0, 31.0), (26.0, 48.0), (18.0, 41.0)];
const NUT_RIGHT_POLY: &[(f32, f32)] = &[(33.0, 31.0), (44.0, 32.0), (39.0, 46.0), (26.0, 48.0)];

pub fn render_scrat_icon(size: u32, primary: (f32, f32, f32)) -> Image<'static> {
    let mut buf = vec![0u8; (size * size * 4) as usize];
    let samples = 4u32;
    let inv_s = 1.0f32 / (samples * samples) as f32;
    let sz_f = size as f32;

    let cap_light = (
        primary.0 + (255.0 - primary.0) * 0.28,
        primary.1 + (255.0 - primary.1) * 0.28,
        primary.2 + (255.0 - primary.2) * 0.28,
    );
    let cap_dark = (primary.0 * 0.70, primary.1 * 0.70, primary.2 * 0.70);

    for py in 0..size {
        for px in 0..size {
            let mut r_acc = 0.0f32;
            let mut g_acc = 0.0f32;
            let mut b_acc = 0.0f32;
            let mut a_acc = 0.0f32;

            for sy in 0..samples {
                for sx in 0..samples {
                    let u = (px as f32 + (sx as f32 + 0.5) / samples as f32) / sz_f * 64.0;
                    let v = (py as f32 + (sy as f32 + 0.5) / samples as f32) / sz_f * 64.0;

                    let dx = ((u - 32.0).abs() - 22.0).max(0.0);
                    let dy = ((v - 32.0).abs() - 22.0).max(0.0);
                    let dist_bg = dx.hypot(dy) - 8.0;
                    if dist_bg > 0.0 {
                        continue;
                    }

                    let (bg_r, bg_g, bg_b) = if dist_bg > -1.4 {
                        (58.0, 62.0, 66.0)
                    } else {
                        (27.0, 30.0, 32.0)
                    };

                    if point_in_poly(u, v, STEM_POLY) || point_in_poly(u, v, NUT_LEFT_POLY) {
                        r_acc += 255.0;
                        g_acc += 255.0;
                        b_acc += 255.0;
                    } else if point_in_poly(u, v, NUT_RIGHT_POLY) {
                        r_acc += 212.0;
                        g_acc += 212.0;
                        b_acc += 216.0;
                    } else if point_in_poly(u, v, CAP_LIGHT_POLY) {
                        r_acc += cap_light.0;
                        g_acc += cap_light.1;
                        b_acc += cap_light.2;
                    } else if point_in_poly(u, v, CAP_DARK_POLY) {
                        r_acc += cap_dark.0;
                        g_acc += cap_dark.1;
                        b_acc += cap_dark.2;
                    } else if point_in_poly(u, v, CAP_BASE_POLY) {
                        r_acc += primary.0;
                        g_acc += primary.1;
                        b_acc += primary.2;
                    } else {
                        r_acc += bg_r;
                        g_acc += bg_g;
                        b_acc += bg_b;
                    }
                    a_acc += 1.0;
                }
            }

            let idx = ((py * size + px) * 4) as usize;
            if a_acc > 0.0 {
                buf[idx] = (r_acc / a_acc).min(255.0) as u8;
                buf[idx + 1] = (g_acc / a_acc).min(255.0) as u8;
                buf[idx + 2] = (b_acc / a_acc).min(255.0) as u8;
                buf[idx + 3] = (a_acc * inv_s * 255.0).min(255.0) as u8;
            }
        }
    }

    Image::new_owned(buf, size, size)
}

pub fn apply_app_icons(app: &AppHandle, settings: &AppSettings) {
    let is_dark = matches!(settings.theme_mode, ThemeMode::Dark | ThemeMode::System);
    let primary = palette_rgb(&settings.primary_color, is_dark);

    let win_icon = render_scrat_icon(64, primary);
    let tray_icon = render_scrat_icon(32, primary);

    for label in ["main", "overlay"] {
        if let Some(win) = app.get_webview_window(label) {
            let _ = win.set_icon(win_icon.clone());
        }
    }

    if let Some(tray) = app.tray_by_id("main-tray") {
        let _ = tray.set_icon(Some(tray_icon));
    }
}
