// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 zickrian

use std::ffi::c_void;
use std::sync::atomic::{AtomicIsize, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
use windows::Win32::Graphics::Gdi::{
    AC_SRC_ALPHA, AC_SRC_OVER, BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION,
    CLEARTYPE_QUALITY, CLIP_DEFAULT_PRECIS, CreateCompatibleDC, CreateDIBSection, CreateFontW,
    DEFAULT_CHARSET, DEFAULT_PITCH, DIB_RGB_COLORS, DT_CENTER, DT_LEFT, DT_NOPREFIX, DT_SINGLELINE,
    DT_VCENTER, DT_WORDBREAK, DeleteDC, DeleteObject, DrawTextW, FF_SWISS, FW_BOLD, FW_NORMAL,
    FW_SEMIBOLD, GetDC, OUT_DEFAULT_PRECIS, ReleaseDC, SelectObject, SetBkMode, SetTextColor,
    TRANSPARENT,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, GetMessageW, GetSystemMetrics, KillTimer,
    MSG, PostMessageW, RegisterClassW, SM_CXSCREEN, SM_CYSCREEN, SW_HIDE, SW_SHOWNOACTIVATE,
    SetTimer, SetWindowDisplayAffinity, SetWindowPos, ShowWindow, SWP_NOACTIVATE, SWP_NOMOVE,
    SWP_NOSIZE, TranslateMessage, ULW_ALPHA, UpdateLayeredWindow,
    WDA_EXCLUDEFROMCAPTURE, WM_APP, WM_TIMER, WNDCLASSW, WS_EX_LAYERED, WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};
use windows::core::w;

use super::desk::{ThreadDpiGuard, norm_to_phys};

const WM_REFRESH: u32 = WM_APP + 41;
const TIMER_ID: usize = 77;
const DEFAULT_DURATION_SECS: u64 = 12;

#[derive(Clone)]
enum OverlayItem {
    Highlight {
        x1: i32,
        y1: i32,
        x2: i32,
        y2: i32,
        label: String,
    },
    Point {
        x: i32,
        y: i32,
        color: [u8; 3],
        label: String,
    },
    Box {
        x1: i32,
        y1: i32,
        x2: i32,
        y2: i32,
        color: [u8; 3],
        label: String,
    },
    Arrow {
        x1: i32,
        y1: i32,
        x2: i32,
        y2: i32,
        color: [u8; 3],
        label: String,
    },
    Circle {
        cx: i32,
        cy: i32,
        r: i32,
        color: [u8; 3],
        label: String,
    },
    Explain {
        ax: i32,
        ay: i32,
        x1: i32,
        y1: i32,
        x2: i32,
        y2: i32,
        title: String,
        body: String,
    },
    Diagram {
        cx: i32,
        cy: i32,
        title: String,
        steps: Vec<String>,
        horizontal: bool,
    },
    Chart {
        cx: i32,
        cy: i32,
        title: String,
        is_line: bool,
        points: Vec<(String, f64)>,
    },
}

struct GuidanceState {
    items: Vec<OverlayItem>,
    started_at: Option<Instant>,
    expires_at: Option<Instant>,
}

static STATE: OnceLock<Mutex<GuidanceState>> = OnceLock::new();
static OVERLAY_HWND: AtomicIsize = AtomicIsize::new(0);
static ISLAND_HWND: AtomicIsize = AtomicIsize::new(0);
static THREAD_STARTED: OnceLock<()> = OnceLock::new();

pub fn set_island_hwnd(hwnd: HWND) {
    ISLAND_HWND.store(hwnd.0 as isize, Ordering::Release);
}

fn state() -> &'static Mutex<GuidanceState> {
    STATE.get_or_init(|| {
        Mutex::new(GuidanceState {
            items: Vec::new(),
            started_at: None,
            expires_at: None,
        })
    })
}

fn ensure_overlay_thread() {
    THREAD_STARTED.get_or_init(|| {
        std::thread::spawn(overlay_thread_main);
    });
}

fn post_refresh() {
    ensure_overlay_thread();
    for _ in 0..30 {
        let raw = OVERLAY_HWND.load(Ordering::Acquire);
        if raw != 0 {
            unsafe {
                let _ = PostMessageW(Some(HWND(raw as *mut c_void)), WM_REFRESH, WPARAM(0), LPARAM(0));
            }
            return;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

pub(super) fn show_highlight(
    nx1: i32,
    ny1: i32,
    nx2: i32,
    ny2: i32,
    label: &str,
    duration_s: u64,
) -> Result<String, String> {
    let (ax, ay) = norm_to_phys(nx1.min(nx2), ny1.min(ny2));
    let (bx, by) = norm_to_phys(nx1.max(nx2), ny1.max(ny2));
    let x1 = ax.min(bx);
    let y1 = ay.min(by);
    let x2 = ax.max(bx).max(x1 + 24);
    let y2 = ay.max(by).max(y1 + 24);
    {
        let mut st = state().lock().map_err(|_| "Guidance lock error".to_string())?;
        st.items.clear();
        st.items.push(OverlayItem::Highlight {
            x1,
            y1,
            x2,
            y2,
            label: label.trim().to_owned(),
        });
        st.started_at = Some(Instant::now());
        st.expires_at = Some(Instant::now() + Duration::from_secs(duration_s.clamp(2, 60)));
    }
    post_refresh();
    Ok(format!(
        "Visual Guidance menyorot area ({nx1},{ny1})..({nx2},{ny2}) selama {duration_s}s."
    ))
}

pub(super) fn show_point(
    nx: i32,
    ny: i32,
    color_name: &str,
    label: &str,
    duration_s: u64,
) -> Result<String, String> {
    let (x, y) = norm_to_phys(nx, ny);
    let color = parse_color(color_name);
    {
        let mut st = state().lock().map_err(|_| "Guidance lock error".to_string())?;
        st.items.push(OverlayItem::Point {
            x,
            y,
            color,
            label: label.trim().to_owned(),
        });
        if st.items.len() > 8 {
            st.items.remove(0);
        }
        st.started_at = Some(Instant::now());
        st.expires_at = Some(Instant::now() + Duration::from_secs(duration_s.clamp(2, 60)));
    }
    post_refresh();
    Ok(format!("Menunjuk titik ({nx},{ny}) di layar."))
}

pub(super) fn show_draw(
    shape: &str,
    nx1: i32,
    ny1: i32,
    nx2: i32,
    ny2: i32,
    color_name: &str,
    label: &str,
    duration_s: u64,
) -> Result<String, String> {
    let (px1, py1) = norm_to_phys(nx1, ny1);
    let (px2, py2) = norm_to_phys(nx2, ny2);
    let color = parse_color(color_name);
    let item = match shape.trim().to_ascii_lowercase().as_str() {
        "arrow" | "panah" => OverlayItem::Arrow {
            x1: px1,
            y1: py1,
            x2: px2,
            y2: py2,
            color,
            label: label.trim().to_owned(),
        },
        "circle" | "lingkaran" => {
            let r = (((px2 - px1) as f64).hypot((py2 - py1) as f64)).round() as i32;
            OverlayItem::Circle {
                cx: px1,
                cy: py1,
                r: r.clamp(16, 400),
                color,
                label: label.trim().to_owned(),
            }
        }
        _ => OverlayItem::Box {
            x1: px1.min(px2),
            y1: py1.min(py2),
            x2: px1.max(px2).max(px1.min(px2) + 16),
            y2: py1.max(py2).max(py1.min(py2) + 16),
            color,
            label: label.trim().to_owned(),
        },
    };
    {
        let mut st = state().lock().map_err(|_| "Guidance lock error".to_string())?;
        st.items.push(item);
        if st.items.len() > 8 {
            st.items.remove(0);
        }
        st.started_at = Some(Instant::now());
        st.expires_at = Some(Instant::now() + Duration::from_secs(duration_s.clamp(2, 60)));
    }
    post_refresh();
    Ok(format!("Menggambar {shape} di ({nx1},{ny1})..({nx2},{ny2})."))
}

pub(super) fn show_explain(
    nx: i32,
    ny: i32,
    nx1: i32,
    ny1: i32,
    nx2: i32,
    ny2: i32,
    title: &str,
    body: &str,
    duration_s: u64,
) -> Result<String, String> {
    let (ax, ay) = norm_to_phys(nx, ny);
    let (px1, py1) = norm_to_phys(nx1.min(nx2), ny1.min(ny2));
    let (px2, py2) = norm_to_phys(nx1.max(nx2), ny1.max(ny2));
    {
        let mut st = state().lock().map_err(|_| "Guidance lock error".to_string())?;
        st.items.clear();
        st.items.push(OverlayItem::Explain {
            ax,
            ay,
            x1: px1.min(px2),
            y1: py1.min(py2),
            x2: px1.max(px2).max(px1.min(px2) + 18),
            y2: py1.max(py2).max(py1.min(py2) + 18),
            title: title.trim().to_owned(),
            body: body.trim().to_owned(),
        });
        st.started_at = Some(Instant::now());
        st.expires_at = Some(Instant::now() + Duration::from_secs(duration_s.clamp(3, 60)));
    }
    post_refresh();
    Ok(format!("Menampilkan penjelasan '{}' di samping ({nx},{ny}).", title.trim()))
}

pub(super) fn show_diagram(
    title: &str,
    steps_raw: &str,
    direction: &str,
    nx: i32,
    ny: i32,
    duration_s: u64,
) -> Result<String, String> {
    let steps: Vec<String> = steps_raw
        .replace("->", "\n")
        .replace('→', "\n")
        .replace('|', "\n")
        .replace(';', "\n")
        .lines()
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
        .take(7)
        .collect();
    if steps.is_empty() {
        return Err("Daftar langkah diagram kosong.".into());
    }
    let (cx, cy) = norm_to_phys(nx, ny);
    let horizontal = direction.trim().eq_ignore_ascii_case("horizontal")
        || direction.trim().eq_ignore_ascii_case("h");
    let count = steps.len();
    {
        let mut st = state().lock().map_err(|_| "Guidance lock error".to_string())?;
        st.items.clear();
        st.items.push(OverlayItem::Diagram {
            cx,
            cy,
            title: title.trim().to_owned(),
            steps,
            horizontal,
        });
        st.started_at = Some(Instant::now());
        st.expires_at = Some(Instant::now() + Duration::from_secs(duration_s.clamp(4, 60)));
    }
    post_refresh();
    Ok(format!("Menampilkan diagram '{}' ({count} node) di layar.", title.trim()))
}

pub(super) fn show_chart(
    title: &str,
    chart_type: &str,
    data_raw: &str,
    nx: i32,
    ny: i32,
    duration_s: u64,
) -> Result<String, String> {
    let mut points: Vec<(String, f64)> = Vec::new();
    for entry in data_raw.split([',', ';', '\n']) {
        let e = entry.trim();
        if e.is_empty() {
            continue;
        }
        if let Some((k, v)) = e.split_once(':').or_else(|| e.split_once('='))
            && let Ok(num) = v.trim().replace('%', "").parse::<f64>()
        {
            points.push((k.trim().to_owned(), num));
        }
        if points.len() >= 10 {
            break;
        }
    }
    if points.is_empty() {
        return Err("Format data chart tidak valid. Gunakan contoh: 'Sen:40, Sel:65, Rab:85'.".into());
    }
    let (cx, cy) = norm_to_phys(nx, ny);
    let is_line = chart_type.trim().eq_ignore_ascii_case("line")
        || chart_type.trim().eq_ignore_ascii_case("garis");
    let count = points.len();
    {
        let mut st = state().lock().map_err(|_| "Guidance lock error".to_string())?;
        st.items.clear();
        st.items.push(OverlayItem::Chart {
            cx,
            cy,
            title: title.trim().to_owned(),
            is_line,
            points,
        });
        st.started_at = Some(Instant::now());
        st.expires_at = Some(Instant::now() + Duration::from_secs(duration_s.clamp(4, 60)));
    }
    post_refresh();
    Ok(format!("Menampilkan grafik '{}' ({count} data) di layar.", title.trim()))
}

pub fn clear() {
    if let Ok(mut st) = state().lock() {
        if st.items.is_empty() {
            return;
        }
        st.items.clear();
        st.started_at = None;
        st.expires_at = None;
    }
    let raw = OVERLAY_HWND.load(Ordering::Acquire);
    if raw != 0 {
        unsafe {
            let _ = PostMessageW(Some(HWND(raw as *mut c_void)), WM_REFRESH, WPARAM(0), LPARAM(0));
        }
    }
}

fn parse_color(name: &str) -> [u8; 3] {
    match name.trim().to_ascii_lowercase().as_str() {
        "red" | "merah" => [255, 75, 75],
        "green" | "hijau" => [74, 222, 128],
        "yellow" | "kuning" => [250, 204, 21],
        "white" | "putih" => [255, 255, 255],
        _ => [56, 189, 248], // cyan default
    }
}

fn overlay_thread_main() {
    let _dpi = ThreadDpiGuard::enter();
    unsafe {
        let hinst = GetModuleHandleW(None).unwrap_or_default();
        let cls = w!("LiviGuidanceOverlay");
        let wc = WNDCLASSW {
            lpfnWndProc: Some(wnd_proc),
            hInstance: hinst.into(),
            lpszClassName: cls,
            ..Default::default()
        };
        let _ = RegisterClassW(&wc);
        let sw = GetSystemMetrics(SM_CXSCREEN).max(1);
        let sh = GetSystemMetrics(SM_CYSCREEN).max(1);
        let hwnd = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            cls,
            w!("Livi Guidance"),
            WS_POPUP,
            0,
            0,
            sw,
            sh,
            None,
            None,
            Some(hinst.into()),
            None,
        )
        .unwrap_or_default();
        if hwnd.is_invalid() {
            return;
        }
        let _ = SetWindowDisplayAffinity(hwnd, WDA_EXCLUDEFROMCAPTURE);
        OVERLAY_HWND.store(hwnd.0 as isize, Ordering::Release);
        render_overlay(hwnd);

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_REFRESH => {
            render_overlay(hwnd);
            LRESULT(0)
        }
        WM_TIMER => {
            render_overlay(hwnd);
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

fn render_overlay(hwnd: HWND) {
    let _dpi = ThreadDpiGuard::enter();
    let (items, anim, drag_ease, content_vis, pulse, keep_60fps): (
        Vec<OverlayItem>,
        f32,
        f32,
        f32,
        f32,
        bool,
    ) = match state().lock() {
        Ok(mut st) => {
            let now = Instant::now();
            if st.expires_at.is_some_and(|t| now >= t) {
                st.items.clear();
                st.started_at = None;
                st.expires_at = None;
            }
            let elapsed = st.started_at.map(|s| s.elapsed().as_secs_f32()).unwrap_or(1.0);
            let fade_in = (elapsed / 0.30).clamp(0.0, 1.0);
            let ease_in = 1.0 - (1.0 - fade_in).powi(3);
            let drag_t = (elapsed / 0.38).clamp(0.0, 1.0);
            let drag_ease = 1.0 - (1.0 - drag_t).powi(3);
            let fade_out = st
                .expires_at
                .map(|exp| {
                    let rem = exp.saturating_duration_since(now).as_secs_f32();
                    (rem / 0.30).clamp(0.0, 1.0)
                })
                .unwrap_or(1.0);
            let alpha_anim = ease_in * fade_out;
            let content_vis = ((elapsed - 0.28) / 0.18).clamp(0.0, 1.0) * fade_out;
            let pulse = 0.85 + 0.15 * (elapsed * 3.2).sin();
            let animating = drag_t < 0.999 || elapsed < 0.50 || fade_out < 0.999;
            (st.items.clone(), alpha_anim, drag_ease, content_vis, pulse, animating)
        }
        Err(_) => (Vec::new(), 1.0, 1.0, 1.0, 1.0, false),
    };

    unsafe {
        if items.is_empty() {
            let _ = KillTimer(Some(hwnd), TIMER_ID);
            let _ = ShowWindow(hwnd, SW_HIDE);
            return;
        }
        let timer_ms = if keep_60fps { 16 } else { 40 };
        let _ = SetTimer(Some(hwnd), TIMER_ID, timer_ms, None);

        let sw = GetSystemMetrics(SM_CXSCREEN).max(1);
        let sh = GetSystemMetrics(SM_CYSCREEN).max(1);
        let sdc = GetDC(None);
        if sdc.is_invalid() {
            return;
        }
        let mdc = CreateCompatibleDC(Some(sdc));
        let bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: sw,
                biHeight: -sh,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits_ptr: *mut c_void = std::ptr::null_mut();
        let Ok(bmp) = CreateDIBSection(Some(sdc), &bmi, DIB_RGB_COLORS, &mut bits_ptr, None, 0)
        else {
            let _ = DeleteDC(mdc);
            ReleaseDC(None, sdc);
            return;
        };
        if bits_ptr.is_null() {
            let _ = DeleteObject(bmp.into());
            let _ = DeleteDC(mdc);
            ReleaseDC(None, sdc);
            return;
        }
        let old_bmp = SelectObject(mdc, bmp.into());
        let len = (sw as usize) * (sh as usize) * 4;
        let buf = std::slice::from_raw_parts_mut(bits_ptr as *mut u8, len);
        buf.fill(0);

        let mut labels: Vec<(i32, i32, String)> = Vec::new();
        let mut cards: Vec<(i32, i32, i32, i32, String, String)> = Vec::new();
        let mut centered_texts: Vec<(i32, i32, i32, i32, String, u32, bool)> = Vec::new();
        for item in &items {
            match item {
                OverlayItem::Highlight {
                    x1,
                    y1,
                    x2,
                    y2,
                    label,
                } => {
                    draw_highlight_scrim(buf, sw, sh, *x1, *y1, *x2, *y2, anim, pulse);
                    if !label.is_empty() && anim > 0.25 {
                        labels.push((*x1, (*y1 - 32).max(8), label.clone()));
                    }
                }
                OverlayItem::Point {
                    x,
                    y,
                    color,
                    label,
                } => {
                    let r_main = (12.0 + 8.0 * anim).round() as i32;
                    let r_glow = (18.0 + 9.0 * anim * pulse).round() as i32;
                    draw_ring(buf, sw, sh, *x, *y, r_main, 3, *color, (240.0 * anim) as u8);
                    draw_ring(buf, sw, sh, *x, *y, r_glow, 2, *color, (110.0 * anim * pulse) as u8);
                    draw_filled_circle(buf, sw, sh, *x, *y, 5, *color, (255.0 * anim) as u8);
                    if !label.is_empty() && anim > 0.25 {
                        labels.push(((*x + 26).min(sw - 220), (*y - 14).max(8), label.clone()));
                    }
                }
                OverlayItem::Box {
                    x1,
                    y1,
                    x2,
                    y2,
                    color,
                    label,
                } => {
                    let cur_x2 = *x1 + (((*x2 - *x1) as f32) * drag_ease).round().max(12.0) as i32;
                    let cur_y2 = *y1 + (((*y2 - *y1) as f32) * drag_ease).round().max(12.0) as i32;
                    draw_rect_outline(buf, sw, sh, *x1, *y1, cur_x2, cur_y2, 3, *color, (245.0 * anim) as u8);
                    if drag_ease < 0.98 {
                        draw_drag_cursor(buf, sw, sh, cur_x2, cur_y2, *color);
                    }
                    if !label.is_empty() && content_vis > 0.25 {
                        labels.push((*x1, (*y1 - 30).max(8), label.clone()));
                    }
                }
                OverlayItem::Arrow {
                    x1,
                    y1,
                    x2,
                    y2,
                    color,
                    label,
                } => {
                    let cur_x2 = (*x1 as f32 + (*x2 - *x1) as f32 * anim).round() as i32;
                    let cur_y2 = (*y1 as f32 + (*y2 - *y1) as f32 * anim).round() as i32;
                    draw_arrow(buf, sw, sh, *x1, *y1, cur_x2, cur_y2, *color);
                    if !label.is_empty() && anim > 0.25 {
                        labels.push(((*x1 + 8).min(sw - 220), (*y1 - 28).max(8), label.clone()));
                    }
                }
                OverlayItem::Circle {
                    cx,
                    cy,
                    r,
                    color,
                    label,
                } => {
                    let cur_r = ((*r as f32) * (0.65 + 0.35 * anim)).round() as i32;
                    draw_ring(buf, sw, sh, *cx, *cy, cur_r, 3, *color, (245.0 * anim) as u8);
                    if !label.is_empty() && anim > 0.25 {
                        labels.push(((*cx - *r).max(8), (*cy - *r - 30).max(8), label.clone()));
                    }
                }
                OverlayItem::Explain {
                    ax,
                    ay,
                    x1,
                    y1,
                    x2,
                    y2,
                    title,
                    body,
                } => {
                    let accent = [56, 189, 248];
                    draw_rect_outline(buf, sw, sh, *x1 - 3, *y1 - 3, *x2 + 3, *y2 + 3, 2, accent, (235.0 * anim * pulse) as u8);
                    draw_filled_circle(buf, sw, sh, *ax, *ay, 4, accent, (240.0 * anim) as u8);
                    let card_w = 320;
                    let est_lines = ((body.chars().count() as i32) / 38 + 1).clamp(1, 6);
                    let card_h = 44 + est_lines * 20;
                    let place_right = *x2 + 28 + card_w < sw - 12;
                    let cx1 = if place_right {
                        *x2 + 24
                    } else {
                        (*x1 - 24 - card_w).max(12)
                    };
                    let cy1 = (*ay - card_h / 2).clamp(48, (sh - card_h - 16).max(48));
                    let cx2 = (cx1 + card_w).min(sw - 12);
                    let cy2 = (cy1 + card_h).min(sh - 12);
                    // Drag-to-stretch box animation from (cx1, cy1) to (cx2, cy2)!
                    let cur_cx2 = cx1 + (((cx2 - cx1) as f32) * drag_ease).round().max(18.0) as i32;
                    let cur_cy2 = cy1 + (((cy2 - cy1) as f32) * drag_ease).round().max(18.0) as i32;
                    let lx1 = if place_right { *x2 + 4 } else { *x1 - 4 };
                    let lx2 = if place_right { cx1 } else { cur_cx2 };
                    let ly = (cy1 + cur_cy2) / 2;
                    draw_aa_segment(buf, sw, sh, lx1, *ay, lx2, ly, 1.5, accent);
                    fill_rounded_rect(buf, sw, sh, cx1, cy1, cur_cx2, cur_cy2, 12.0, [16, 20, 30], (235.0 * anim) as u8);
                    draw_rect_outline(buf, sw, sh, cx1, cy1, cur_cx2, cur_cy2, 2, accent, (205.0 * anim * pulse) as u8);
                    if drag_ease < 0.98 {
                        draw_drag_cursor(buf, sw, sh, cur_cx2, cur_cy2, accent);
                    }
                    if content_vis > 0.20 {
                        cards.push((cx1, cy1, cx2, cy2, title.clone(), body.clone()));
                    }
                }
                OverlayItem::Diagram {
                    cx,
                    cy,
                    title,
                    steps,
                    horizontal,
                } => {
                    let accent = [56, 189, 248];
                    let n = steps.len() as i32;
                    let (box_w, box_h) = if *horizontal {
                        ((n * 150 + 48).clamp(320, sw - 80), 156)
                    } else {
                        (300, (56 + n * 62).clamp(150, sh - 100))
                    };
                    let bx1 = (*cx - box_w / 2).clamp(16, (sw - box_w - 16).max(16));
                    let by1 = (*cy - box_h / 2).clamp(52, (sh - box_h - 16).max(52));
                    let bx2 = bx1 + box_w;
                    let by2 = by1 + box_h;
                    let cur_x2 = bx1 + (((bx2 - bx1) as f32) * drag_ease).round().max(24.0) as i32;
                    let cur_y2 = by1 + (((by2 - by1) as f32) * drag_ease).round().max(24.0) as i32;
                    fill_rounded_rect(buf, sw, sh, bx1, by1, cur_x2, cur_y2, 14.0, [14, 18, 28], (238.0 * anim) as u8);
                    draw_rect_outline(buf, sw, sh, bx1, by1, cur_x2, cur_y2, 2, accent, (205.0 * anim * pulse) as u8);
                    if drag_ease < 0.98 {
                        draw_drag_cursor(buf, sw, sh, cur_x2, cur_y2, accent);
                    }
                    if content_vis > 0.20 {
                        centered_texts.push((bx1 + 12, by1 + 10, bx2 - 12, by1 + 36, title.clone(), 0x00F8_BD38, true));
                        let palette: [[u8; 3]; 4] = [
                            [56, 189, 248],
                            [167, 139, 250],
                            [74, 222, 128],
                            [250, 204, 21],
                        ];
                        for (idx, step) in steps.iter().enumerate() {
                            let col = palette[idx % palette.len()];
                            let (nx1, ny1, nx2, ny2) = if *horizontal {
                                let step_w = (box_w - 40) / n;
                                let x1 = bx1 + 20 + (idx as i32) * step_w;
                                (x1, by1 + 58, x1 + step_w - 28, by1 + 118)
                            } else {
                                let y1 = by1 + 48 + (idx as i32) * 60;
                                (bx1 + 24, y1, bx2 - 24, y1 + 38)
                            };
                            fill_rounded_rect(buf, sw, sh, nx1, ny1, nx2, ny2, 9.0, [26, 33, 48], (235.0 * content_vis) as u8);
                            draw_rect_outline(buf, sw, sh, nx1, ny1, nx2, ny2, 2, col, (220.0 * content_vis) as u8);
                            centered_texts.push((nx1 + 6, ny1 + 2, nx2 - 6, ny2 - 2, step.clone(), 0x00F4_F7FA, false));
                            if idx + 1 < steps.len() {
                                if *horizontal {
                                    let ay = (ny1 + ny2) / 2;
                                    draw_arrow(buf, sw, sh, nx2 + 3, ay, nx2 + 25, ay, col);
                                } else {
                                    let ax = (nx1 + nx2) / 2;
                                    draw_arrow(buf, sw, sh, ax, ny2 + 2, ax, ny2 + 20, col);
                                }
                            }
                        }
                    }
                }
                OverlayItem::Chart {
                    cx,
                    cy,
                    title,
                    is_line,
                    points,
                } => {
                    let accent = [74, 222, 128];
                    let box_w = 420.min(sw - 60);
                    let box_h = 260;
                    let bx1 = (*cx - box_w / 2).clamp(16, (sw - box_w - 16).max(16));
                    let by1 = (*cy - box_h / 2).clamp(52, (sh - box_h - 16).max(52));
                    let bx2 = bx1 + box_w;
                    let by2 = by1 + box_h;
                    let cur_x2 = bx1 + (((bx2 - bx1) as f32) * drag_ease).round().max(24.0) as i32;
                    let cur_y2 = by1 + (((by2 - by1) as f32) * drag_ease).round().max(24.0) as i32;
                    fill_rounded_rect(buf, sw, sh, bx1, by1, cur_x2, cur_y2, 14.0, [14, 18, 28], (238.0 * anim) as u8);
                    draw_rect_outline(buf, sw, sh, bx1, by1, cur_x2, cur_y2, 2, accent, (205.0 * anim * pulse) as u8);
                    if drag_ease < 0.98 {
                        draw_drag_cursor(buf, sw, sh, cur_x2, cur_y2, accent);
                    }
                    if content_vis > 0.20 {
                        centered_texts.push((bx1 + 12, by1 + 10, bx2 - 12, by1 + 36, title.clone(), 0x0080_DE4A, true));
                        let px1 = bx1 + 34;
                        let py1 = by1 + 52;
                        let px2 = bx2 - 22;
                        let py2 = by2 - 42;
                        // Axes
                        draw_aa_segment(buf, sw, sh, px1, py1, px1, py2, 1.0, [120, 130, 150]);
                        draw_aa_segment(buf, sw, sh, px1, py2, px2, py2, 1.0, [120, 130, 150]);
                        let max_v = points
                            .iter()
                            .map(|(_, v)| v.abs())
                            .fold(1.0_f64, f64::max);
                        let n = points.len() as i32;
                        let slot = ((px2 - px1) / n.max(1)).max(20);
                        let mut prev_pt: Option<(i32, i32)> = None;
                        for (idx, (lbl, val)) in points.iter().enumerate() {
                            let ratio = (val.max(0.0) / max_v) as f32 * content_vis;
                            let h = ((py2 - py1 - 12) as f32 * ratio).round() as i32;
                            let mx = px1 + (idx as i32) * slot + slot / 2;
                            let top_y = py2 - h;
                            if *is_line {
                                if let Some((lx, ly)) = prev_pt {
                                    draw_aa_segment(buf, sw, sh, lx, ly, mx, top_y, 2.0, [56, 189, 248]);
                                }
                                draw_filled_circle(buf, sw, sh, mx, top_y, 5, [74, 222, 128], 250);
                                prev_pt = Some((mx, top_y));
                            } else {
                                let bw = (slot - 14).clamp(12, 42);
                                fill_rounded_rect(buf, sw, sh, mx - bw / 2, top_y, mx + bw / 2, py2 - 1, 5.0, [56, 189, 248], (235.0 * content_vis) as u8);
                            }
                            centered_texts.push((mx - slot / 2, top_y - 20, mx + slot / 2, top_y - 2, format!("{val:.0}"), 0x00F4_F7FA, false));
                            centered_texts.push((mx - slot / 2, py2 + 4, mx + slot / 2, py2 + 26, lbl.clone(), 0x00C8_D2DC, false));
                        }
                    }
                }
            }
        }

        // Draw centered texts for Diagram nodes & Chart axes/values.
        if !centered_texts.is_empty() {
            let bold_f = CreateFontW(
                18,
                0,
                0,
                0,
                FW_BOLD.0 as i32,
                0,
                0,
                0,
                DEFAULT_CHARSET,
                OUT_DEFAULT_PRECIS,
                CLIP_DEFAULT_PRECIS,
                CLEARTYPE_QUALITY,
                u32::from(DEFAULT_PITCH.0 | FF_SWISS.0),
                w!("Segoe UI"),
            );
            let norm_f = CreateFontW(
                15,
                0,
                0,
                0,
                FW_SEMIBOLD.0 as i32,
                0,
                0,
                0,
                DEFAULT_CHARSET,
                OUT_DEFAULT_PRECIS,
                CLIP_DEFAULT_PRECIS,
                CLEARTYPE_QUALITY,
                u32::from(DEFAULT_PITCH.0 | FF_SWISS.0),
                w!("Segoe UI"),
            );
            let _ = SetBkMode(mdc, TRANSPARENT);
            for (x1, y1, x2, y2, text, bgr, is_bold) in centered_texts {
                let old_f = SelectObject(mdc, if is_bold { bold_f.into() } else { norm_f.into() });
                let _ = SetTextColor(mdc, COLORREF(bgr));
                let mut wide: Vec<u16> = text.encode_utf16().collect();
                let mut rc = RECT {
                    left: x1,
                    top: y1,
                    right: x2,
                    bottom: y2,
                };
                let _ = DrawTextW(
                    mdc,
                    &mut wide,
                    &mut rc,
                    DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                );
                SelectObject(mdc, old_f);
                for py in y1.max(0)..y2.min(sh) {
                    for px in x1.max(0)..x2.min(sw) {
                        let i = ((py * sw + px) * 4) as usize;
                        if i + 3 < buf.len() && buf[i + 3] == 0 {
                            buf[i + 3] = 255;
                        }
                    }
                }
            }
            let _ = DeleteObject(bold_f.into());
            let _ = DeleteObject(norm_f.into());
        }

        // Draw Jarvis-style explanation cards (title + wrapped body).
        if !cards.is_empty() {
            let title_font = CreateFontW(
                18,
                0,
                0,
                0,
                FW_BOLD.0 as i32,
                0,
                0,
                0,
                DEFAULT_CHARSET,
                OUT_DEFAULT_PRECIS,
                CLIP_DEFAULT_PRECIS,
                CLEARTYPE_QUALITY,
                u32::from(DEFAULT_PITCH.0 | FF_SWISS.0),
                w!("Segoe UI"),
            );
            let body_font = CreateFontW(
                16,
                0,
                0,
                0,
                FW_NORMAL.0 as i32,
                0,
                0,
                0,
                DEFAULT_CHARSET,
                OUT_DEFAULT_PRECIS,
                CLIP_DEFAULT_PRECIS,
                CLEARTYPE_QUALITY,
                u32::from(DEFAULT_PITCH.0 | FF_SWISS.0),
                w!("Segoe UI"),
            );
            let _ = SetBkMode(mdc, TRANSPARENT);
            for (cx1, cy1, cx2, cy2, title, body) in cards {
                let old_f = SelectObject(mdc, title_font.into());
                let _ = SetTextColor(mdc, COLORREF(0x00F8_BD38)); // cyan BGR
                let mut t_wide: Vec<u16> = title.encode_utf16().collect();
                let mut trc = RECT {
                    left: cx1 + 14,
                    top: cy1 + 10,
                    right: cx2 - 12,
                    bottom: cy1 + 34,
                };
                let _ = DrawTextW(mdc, &mut t_wide, &mut trc, DT_LEFT | DT_SINGLELINE | DT_NOPREFIX);

                SelectObject(mdc, body_font.into());
                let _ = SetTextColor(mdc, COLORREF(0x00F0_F4F8));
                let mut b_wide: Vec<u16> = body.encode_utf16().collect();
                let mut brc = RECT {
                    left: cx1 + 14,
                    top: cy1 + 36,
                    right: cx2 - 12,
                    bottom: cy2 - 10,
                };
                let _ = DrawTextW(mdc, &mut b_wide, &mut brc, DT_LEFT | DT_WORDBREAK | DT_NOPREFIX);
                SelectObject(mdc, old_f);
                for py in (cy1 + 8).max(0)..(cy2 - 6).min(sh) {
                    for px in (cx1 + 10).max(0)..(cx2 - 8).min(sw) {
                        let i = ((py * sw + px) * 4) as usize;
                        if i + 3 < buf.len() && buf[i + 3] == 0 {
                            buf[i + 3] = 255;
                        }
                    }
                }
            }
            let _ = DeleteObject(title_font.into());
            let _ = DeleteObject(body_font.into());
        }

        // Draw crisp label pills using GDI ClearType + alpha fixup.
        if !labels.is_empty() {
            let font = CreateFontW(
                18,
                0,
                0,
                0,
                FW_SEMIBOLD.0 as i32,
                0,
                0,
                0,
                DEFAULT_CHARSET,
                OUT_DEFAULT_PRECIS,
                CLIP_DEFAULT_PRECIS,
                CLEARTYPE_QUALITY,
                u32::from(DEFAULT_PITCH.0 | FF_SWISS.0),
                w!("Segoe UI"),
            );
            let old_font = SelectObject(mdc, font.into());
            let _ = SetBkMode(mdc, TRANSPARENT);
            let _ = SetTextColor(mdc, COLORREF(0x00FF_FFFF));
            for (lx, ly, text) in labels {
                let w = ((text.chars().count() as i32) * 9 + 20).clamp(64, 380);
                let h = 26;
                let rx1 = lx.clamp(4, (sw - w - 4).max(4));
                let ry1 = ly.clamp(4, (sh - h - 4).max(4));
                let rx2 = (rx1 + w).min(sw - 2);
                let ry2 = (ry1 + h).min(sh - 2);
                fill_rect(buf, sw, sh, rx1, ry1, rx2, ry2, [18, 22, 32], 225);
                draw_rect_outline(buf, sw, sh, rx1, ry1, rx2, ry2, 1, [255, 255, 255], 160);
                let mut wide: Vec<u16> = text.encode_utf16().collect();
                let mut rc = RECT {
                    left: rx1 + 9,
                    top: ry1 + 3,
                    right: rx2 - 6,
                    bottom: ry2 - 2,
                };
                let _ = DrawTextW(mdc, &mut wide, &mut rc, DT_LEFT | DT_SINGLELINE | DT_NOPREFIX);
                // Ensure GDI-painted text pixels have full alpha=255.
                for py in rc.top..rc.bottom {
                    for px in rc.left..rc.right {
                        let i = ((py * sw + px) * 4) as usize;
                        if i + 3 < buf.len() && buf[i + 3] == 0 {
                            buf[i + 3] = 255;
                        }
                    }
                }
            }
            SelectObject(mdc, old_font);
            let _ = DeleteObject(font.into());
        }

        let pt_dst = POINT { x: 0, y: 0 };
        let pt_src = POINT { x: 0, y: 0 };
        let size = SIZE { cx: sw, cy: sh };
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        let _ = UpdateLayeredWindow(
            hwnd,
            Some(sdc),
            Some(&pt_dst),
            Some(&size),
            Some(mdc),
            Some(&pt_src),
            COLORREF(0),
            Some(&blend),
            ULW_ALPHA,
        );
        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        let island_raw = ISLAND_HWND.load(Ordering::Acquire);
        if island_raw != 0 {
            let _ = SetWindowPos(
                hwnd,
                Some(HWND(island_raw as *mut c_void)),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }

        SelectObject(mdc, old_bmp);
        let _ = DeleteObject(bmp.into());
        let _ = DeleteDC(mdc);
        ReleaseDC(None, sdc);
    }
}

#[inline]
fn blend_premul(buf: &mut [u8], sw: i32, sh: i32, x: i32, y: i32, rgb: [u8; 3], a: u8) {
    if a == 0 || x < 0 || y < 0 || x >= sw || y >= sh {
        return;
    }
    let idx = ((y * sw + x) * 4) as usize;
    let sa = f32::from(a) / 255.0;
    let inv = 1.0 - sa;
    let sr = f32::from(rgb[0]) * sa;
    let sg = f32::from(rgb[1]) * sa;
    let sb = f32::from(rgb[2]) * sa;
    let db = f32::from(buf[idx]);
    let dg = f32::from(buf[idx + 1]);
    let dr = f32::from(buf[idx + 2]);
    let da = f32::from(buf[idx + 3]) / 255.0;
    buf[idx] = (sb + db * inv).clamp(0.0, 255.0) as u8;
    buf[idx + 1] = (sg + dg * inv).clamp(0.0, 255.0) as u8;
    buf[idx + 2] = (sr + dr * inv).clamp(0.0, 255.0) as u8;
    buf[idx + 3] = ((sa + da * inv) * 255.0).clamp(0.0, 255.0) as u8;
}

fn fill_rect(buf: &mut [u8], sw: i32, sh: i32, x1: i32, y1: i32, x2: i32, y2: i32, rgb: [u8; 3], a: u8) {
    let sx = x1.max(0);
    let sy = y1.max(0);
    let ex = x2.min(sw);
    let ey = y2.min(sh);
    for y in sy..ey {
        for x in sx..ex {
            blend_premul(buf, sw, sh, x, y, rgb, a);
        }
    }
}

/// Signed distance to a rounded rectangle centered at (cx, cy) with half-extents (hx, hy) and corner radius r.
#[inline]
fn sdf_rounded_rect(px: f32, py: f32, cx: f32, cy: f32, hx: f32, hy: f32, r: f32) -> f32 {
    let qx = (px - cx).abs() - (hx - r).max(0.0);
    let qy = (py - cy).abs() - (hy - r).max(0.0);
    let ox = qx.max(0.0);
    let oy = qy.max(0.0);
    (ox * ox + oy * oy).sqrt() + qx.max(qy).min(0.0) - r
}

fn fill_rounded_rect(
    buf: &mut [u8],
    sw: i32,
    sh: i32,
    x1: i32,
    y1: i32,
    x2: i32,
    y2: i32,
    r: f32,
    rgb: [u8; 3],
    a: u8,
) {
    let cx = (x1 + x2) as f32 * 0.5;
    let cy = (y1 + y2) as f32 * 0.5;
    let hx = ((x2 - x1).max(6) as f32) * 0.5;
    let hy = ((y2 - y1).max(6) as f32) * 0.5;
    let rad = r.min(hx * 0.45).min(hy * 0.45);
    for y in y1.max(0)..y2.min(sh) {
        let fy = y as f32 + 0.5;
        for x in x1.max(0)..x2.min(sw) {
            let fx = x as f32 + 0.5;
            let d = sdf_rounded_rect(fx, fy, cx, cy, hx, hy, rad);
            if d <= 1.0 {
                let cov = (1.0 - d.max(0.0)).clamp(0.0, 1.0);
                blend_premul(buf, sw, sh, x, y, rgb, (f32::from(a) * cov) as u8);
            }
        }
    }
}

fn draw_highlight_scrim(
    buf: &mut [u8],
    sw: i32,
    sh: i32,
    x1: i32,
    y1: i32,
    x2: i32,
    y2: i32,
    anim: f32,
    pulse: f32,
) {
    let cx = (x1 + x2) as f32 * 0.5;
    let cy = (y1 + y2) as f32 * 0.5;
    let scale = 1.0 + (1.0 - anim) * 0.05;
    let hx = ((x2 - x1).max(16) as f32) * 0.5 * scale;
    let hy = ((y2 - y1).max(16) as f32) * 0.5 * scale;
    let r = 16.0_f32.min(hx * 0.45).min(hy * 0.45);
    let scrim_a = (115.0 * anim).clamp(0.0, 255.0) as u8;
    let scrim_px: [u8; 4] = [
        ((18u16 * u16::from(scrim_a)) / 255) as u8,
        ((10u16 * u16::from(scrim_a)) / 255) as u8,
        ((8u16 * u16::from(scrim_a)) / 255) as u8,
        scrim_a,
    ];
    // Fast-path: fill entire screen with flat scrim in < 1ms, then only run SDF in the cutout bounding box!
    for chunk in buf.chunks_exact_mut(4) {
        chunk.copy_from_slice(&scrim_px);
    }
    let bx1 = ((cx - hx - 10.0).floor() as i32).max(0);
    let by1 = ((cy - hy - 10.0).floor() as i32).max(0);
    let bx2 = ((cx + hx + 10.0).ceil() as i32).min(sw - 1);
    let by2 = ((cy + hy + 10.0).ceil() as i32).min(sh - 1);
    for y in by1..=by2 {
        let fy = y as f32 + 0.5;
        for x in bx1..=bx2 {
            let fx = x as f32 + 0.5;
            let d = sdf_rounded_rect(fx, fy, cx, cy, hx, hy, r);
            let idx = ((y * sw + x) * 4) as usize;
            if d <= 0.0 {
                buf[idx..idx + 4].fill(0);
            } else if d < 1.5 {
                let cov = d / 1.5;
                let a = (f32::from(scrim_a) * cov) as u8;
                buf[idx] = ((18u16 * u16::from(a)) / 255) as u8;
                buf[idx + 1] = ((10u16 * u16::from(a)) / 255) as u8;
                buf[idx + 2] = ((8u16 * u16::from(a)) / 255) as u8;
                buf[idx + 3] = a;
            }
            if d > 0.0 && d <= 8.0 {
                let glow = ((8.0 - d) / 8.0).powi(2) * anim * pulse;
                blend_premul(buf, sw, sh, x, y, [255, 255, 255], (105.0 * glow) as u8);
            }
            let bd = d.abs();
            if bd <= 2.3 {
                let cov = (1.0 - ((bd - 1.3).max(0.0) / 1.0)).clamp(0.0, 1.0) * anim;
                blend_premul(buf, sw, sh, x, y, [255, 255, 255], (252.0 * cov) as u8);
            }
        }
    }
}

fn draw_rect_outline(
    buf: &mut [u8],
    sw: i32,
    sh: i32,
    x1: i32,
    y1: i32,
    x2: i32,
    y2: i32,
    t: i32,
    rgb: [u8; 3],
    a: u8,
) {
    let cx = (x1 + x2) as f32 * 0.5;
    let cy = (y1 + y2) as f32 * 0.5;
    let hx = ((x2 - x1).max(6) as f32) * 0.5;
    let hy = ((y2 - y1).max(6) as f32) * 0.5;
    let r = 8.0_f32.min(hx * 0.4).min(hy * 0.4);
    let half_t = (t as f32) * 0.5;
    let pad = t + 4;
    for y in (y1 - pad).max(0)..=(y2 + pad).min(sh - 1) {
        let fy = y as f32 + 0.5;
        for x in (x1 - pad).max(0)..=(x2 + pad).min(sw - 1) {
            let fx = x as f32 + 0.5;
            let bd = sdf_rounded_rect(fx, fy, cx, cy, hx, hy, r).abs();
            if bd <= half_t + 1.0 {
                let cov = (1.0 - ((bd - half_t).max(0.0))).clamp(0.0, 1.0);
                blend_premul(buf, sw, sh, x, y, rgb, (f32::from(a) * cov) as u8);
            }
        }
    }
}

fn draw_ring(
    buf: &mut [u8],
    sw: i32,
    sh: i32,
    cx: i32,
    cy: i32,
    r: i32,
    thickness: i32,
    rgb: [u8; 3],
    a: u8,
) {
    let rf = r as f32;
    let half_t = (thickness as f32) * 0.5;
    let pad = r + thickness + 3;
    for y in (cy - pad).max(0)..=(cy + pad).min(sh - 1) {
        let dy = (y - cy) as f32;
        for x in (cx - pad).max(0)..=(cx + pad).min(sw - 1) {
            let dx = (x - cx) as f32;
            let bd = ((dx * dx + dy * dy).sqrt() - rf).abs();
            if bd <= half_t + 1.0 {
                let cov = (1.0 - (bd - half_t).max(0.0)).clamp(0.0, 1.0);
                blend_premul(buf, sw, sh, x, y, rgb, (f32::from(a) * cov) as u8);
            }
        }
    }
}

fn draw_filled_circle(
    buf: &mut [u8],
    sw: i32,
    sh: i32,
    cx: i32,
    cy: i32,
    r: i32,
    rgb: [u8; 3],
    a: u8,
) {
    let rf = r as f32;
    let pad = r + 2;
    for y in (cy - pad).max(0)..=(cy + pad).min(sh - 1) {
        let dy = (y - cy) as f32;
        for x in (cx - pad).max(0)..=(cx + pad).min(sw - 1) {
            let dx = (x - cx) as f32;
            let d = (dx * dx + dy * dy).sqrt() - rf;
            if d <= 1.0 {
                let cov = (1.0 - d.max(0.0)).clamp(0.0, 1.0);
                blend_premul(buf, sw, sh, x, y, rgb, (f32::from(a) * cov) as u8);
            }
        }
    }
}

#[inline]
fn dist_to_segment(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    let vx = bx - ax;
    let vy = by - ay;
    let wx = px - ax;
    let wy = py - ay;
    let len2 = (vx * vx + vy * vy).max(1e-4);
    let t = ((wx * vx + wy * vy) / len2).clamp(0.0, 1.0);
    let cx = ax + vx * t;
    let cy = ay + vy * t;
    (px - cx).hypot(py - cy)
}

fn draw_aa_segment(buf: &mut [u8], sw: i32, sh: i32, x1: i32, y1: i32, x2: i32, y2: i32, half_w: f32, rgb: [u8; 3]) {
    let pad = (half_w + 5.0) as i32;
    let min_x = x1.min(x2) - pad;
    let max_x = x1.max(x2) + pad;
    let min_y = y1.min(y2) - pad;
    let max_y = y1.max(y2) + pad;
    for y in min_y.max(0)..=max_y.min(sh - 1) {
        let fy = y as f32 + 0.5;
        for x in min_x.max(0)..=max_x.min(sw - 1) {
            let fx = x as f32 + 0.5;
            let d = dist_to_segment(fx, fy, x1 as f32, y1 as f32, x2 as f32, y2 as f32);
            if d <= half_w + 4.0 {
                if d <= half_w + 1.0 {
                    let cov = (1.0 - (d - half_w).max(0.0)).clamp(0.0, 1.0);
                    blend_premul(buf, sw, sh, x, y, rgb, (248.0 * cov) as u8);
                } else {
                    let glow = ((half_w + 4.0 - d) / 3.0).clamp(0.0, 1.0).powi(2);
                    blend_premul(buf, sw, sh, x, y, rgb, (80.0 * glow) as u8);
                }
            }
        }
    }
}

fn draw_arrow(
    buf: &mut [u8],
    sw: i32,
    sh: i32,
    x1: i32,
    y1: i32,
    x2: i32,
    y2: i32,
    rgb: [u8; 3],
) {
    draw_aa_segment(buf, sw, sh, x1, y1, x2, y2, 2.5, rgb);
    let dx = (x2 - x1) as f64;
    let dy = (y2 - y1) as f64;
    let dist = dx.hypot(dy).max(1.0);
    let ux = dx / dist;
    let uy = dy / dist;
    let head_len = 22.0;
    let wing = 12.0;
    for side in [-1.0_f64, 1.0_f64] {
        let wx = (x2 as f64 - ux * head_len - uy * wing * side).round() as i32;
        let wy = (y2 as f64 - uy * head_len + ux * wing * side).round() as i32;
        draw_aa_segment(buf, sw, sh, x2, y2, wx, wy, 2.5, rgb);
    }
}

fn draw_drag_cursor(buf: &mut [u8], sw: i32, sh: i32, x: i32, y: i32, rgb: [u8; 3]) {
    draw_ring(buf, sw, sh, x, y, 11, 2, rgb, 140);
    draw_filled_circle(buf, sw, sh, x, y, 5, [255, 255, 255], 250);
    draw_filled_circle(buf, sw, sh, x, y, 3, rgb, 255);
}

pub(super) fn default_duration() -> u64 {
    DEFAULT_DURATION_SECS
}
