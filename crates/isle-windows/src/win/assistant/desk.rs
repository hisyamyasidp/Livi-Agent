// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 zickrian

use serde_json::{Value, json};
use windows::Win32::Foundation::POINT;
use windows::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
    SetThreadDpiAwarenessContext,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBDINPUT, KEYEVENTF_KEYUP,
    KEYEVENTF_UNICODE, MOUSE_EVENT_FLAGS, MOUSEEVENTF_ABSOLUTE, MOUSEEVENTF_LEFTDOWN,
    MOUSEEVENTF_LEFTUP, MOUSEEVENTF_MOVE, MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP,
    MOUSEEVENTF_WHEEL, MOUSEINPUT, SendInput, VIRTUAL_KEY, VK_BACK, VK_CONTROL, VK_DELETE,
    VK_DOWN, VK_ESCAPE, VK_LEFT, VK_MEDIA_NEXT_TRACK, VK_MEDIA_PLAY_PAUSE, VK_MEDIA_PREV_TRACK,
    VK_MEDIA_STOP, VK_MENU, VK_RETURN, VK_RIGHT, VK_SHIFT, VK_SPACE, VK_TAB, VK_UP,
    VK_VOLUME_DOWN, VK_VOLUME_MUTE, VK_VOLUME_UP,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetCursorPos, GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN,
};

pub struct ThreadDpiGuard(DPI_AWARENESS_CONTEXT);
impl ThreadDpiGuard {
    pub fn enter() -> Self {
        unsafe { Self(SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2)) }
    }
}
impl Drop for ThreadDpiGuard {
    fn drop(&mut self) {
        if !self.0.0.is_null() {
            unsafe {
                let _ = SetThreadDpiAwarenessContext(self.0);
            }
        }
    }
}

pub fn gemini_tools() -> Value {
    json!([{
        "functionDeclarations": [
            {
                "name": "screen_move",
                "description": "Desk: Menggerakkan kursor mouse ke koordinat ternormalisasi (x, y) skala 0..1000 (0=kiri/atas, 1000=kanan/bawah).",
                "parameters": {
                    "type": "OBJECT",
                    "properties": {
                        "x": { "type": "STRING", "description": "Koordinat X 0..1000" },
                        "y": { "type": "STRING", "description": "Koordinat Y 0..1000" }
                    },
                    "required": ["x", "y"]
                }
            },
            {
                "name": "screen_click",
                "description": "FALLBACK TERAKHIR: Klik koordinat mentah (x, y) skala 0..1000. JANGAN pakai ini jika elemen punya nama/ikon — WAJIB coba `screen_click_element(name)` dulu!",
                "parameters": {
                    "type": "OBJECT",
                    "properties": {
                        "x": { "type": "STRING", "description": "Koordinat X 0..1000" },
                        "y": { "type": "STRING", "description": "Koordinat Y 0..1000" },
                        "button": { "type": "STRING", "description": "left atau right" },
                        "double_click": { "type": "STRING", "description": "true atau false" }
                    },
                    "required": ["x", "y"]
                }
            },
            {
                "name": "screen_type",
                "description": "Desk: Mengetik teks ke elemen yang sedang fokus di layar.",
                "parameters": {
                    "type": "OBJECT",
                    "properties": {
                        "text": { "type": "STRING", "description": "Teks yang akan diketik" }
                    },
                    "required": ["text"]
                }
            },
            {
                "name": "screen_key",
                "description": "Desk: Menekan tombol atau shortcut keyboard (misal: enter, esc, tab, ctrl+c, ctrl+v, alt+tab).",
                "parameters": {
                    "type": "OBJECT",
                    "properties": {
                        "combo": { "type": "STRING", "description": "Tombol atau kombinasi shortcut" }
                    },
                    "required": ["combo"]
                }
            },
            {
                "name": "screen_elements",
                "description": "Desk UIA: Membaca daftar tombol, tab, input, dan link dari jendela aktif beserta koordinat eksak (x, y) skala 0..1000. Panggil ini sebelum klik agar 100% akurat.",
                "parameters": {
                    "type": "OBJECT",
                    "properties": {
                        "query": { "type": "STRING", "description": "Opsional filter nama elemen (kosongkan untuk semua elemen utama)" }
                    }
                }
            },
            {
                "name": "desk_plan",
                "description": "DUAL-MODEL PLANNER (gemini-3.8-flash + Set-of-Mark + Verifikasi): Gunakan ini untuk tugas kompleks, multi-langkah, navigasi web/Instagram/WhatsApp yang sulit, atau bermain catur dengan berpikir mendalam.",
                "parameters": {
                    "type": "OBJECT",
                    "properties": {
                        "goal": { "type": "STRING", "description": "Tujuan lengkap yang ingin diselesaikan di layar" }
                    },
                    "required": ["goal"]
                }
            },
            {
                "name": "screen_click_element",
                "description": "Desk UIA: Langsung mencari elemen UI berdasarkan nama/teks di jendela aktif dan mengklik tepat di tengahnya secara eksak.",
                "parameters": {
                    "type": "OBJECT",
                    "properties": {
                        "name": { "type": "STRING", "description": "Nama/label tombol, tab, atau input yang ingin diklik" },
                        "double_click": { "type": "STRING", "description": "true atau false" }
                    },
                    "required": ["name"]
                }
            },
            {
                "name": "open_app",
                "description": "Membuka aplikasi Windows (misal: whatsapp, chrome, edge, vscode, notepad, explorer, calculator, spotify, discord, ytmusic).",
                "parameters": {
                    "type": "OBJECT",
                    "properties": {
                        "app_name": { "type": "STRING", "description": "Nama aplikasi yang ingin dibuka" }
                    },
                    "required": ["app_name"]
                }
            },
            {
                "name": "open_url",
                "description": "Membuka website atau URL di browser default (misal: https://music.youtube.com, https://instagram.com).",
                "parameters": {
                    "type": "OBJECT",
                    "properties": {
                        "url": { "type": "STRING", "description": "URL lengkap atau nama domain" }
                    },
                    "required": ["url"]
                }
            },
            {
                "name": "switch_app",
                "description": "Berpindah/memfokuskan jendela aplikasi yang sudah terbuka (misal: WhatsApp, Chrome, Instagram, VS Code).",
                "parameters": {
                    "type": "OBJECT",
                    "properties": {
                        "app_name": { "type": "STRING", "description": "Nama jendela atau aplikasi tujuan" }
                    },
                    "required": ["app_name"]
                }
            },
            {
                "name": "switch_tab",
                "description": "Berpindah ke tab browser yang SUDAH TERBUKA (misal: Instagram, Threads, Chess, GitHub, YouTube, next, prev, atau angka 1..8) TANPA membuka tab baru.",
                "parameters": {
                    "type": "OBJECT",
                    "properties": {
                        "name": { "type": "STRING", "description": "Judul/nama tab yang sudah terbuka, atau 'next', 'prev', atau nomor tab '1'..'8'" }
                    },
                    "required": ["name"]
                }
            },
            {
                "name": "list_tabs",
                "description": "Membaca daftar dan JUMLAH EKSAK semua tab browser yang sedang terbuka di jendela browser aktif (via Windows UIA). WAJIB panggil ini jika user bertanya berapa tab yang terbuka atau tab apa saja.",
                "parameters": { "type": "OBJECT", "properties": {} }
            },
            {
                "name": "close_tab",
                "description": "Menutup 1 tab browser saja (Ctrl+W) TANPA menutup aplikasi browser-nya. Bisa kosong (menutup tab aktif) atau isi nama tab tertentu.",
                "parameters": {
                    "type": "OBJECT",
                    "properties": {
                        "name": { "type": "STRING", "description": "Opsional: judul tab yang ingin ditutup (kosongkan untuk menutup tab yang sedang aktif)" }
                    }
                }
            },
            {
                "name": "screen_ocr",
                "description": "Desk OCR: Membaca semua teks yang terlihat di layar beserta koordinat eksak (x, y) skala 0..1000 menggunakan Windows OCR (berguna untuk web/Instagram/canvas yang tidak terbaca UIA).",
                "parameters": {
                    "type": "OBJECT",
                    "properties": {
                        "query": { "type": "STRING", "description": "Opsional filter kata/teks yang dicari" }
                    }
                }
            },
            {
                "name": "screen_paste",
                "description": "Desk: Menempelkan teks dengan cepat via clipboard (Ctrl+V), cocok untuk teks panjang atau emoji.",
                "parameters": {
                    "type": "OBJECT",
                    "properties": {
                        "text": { "type": "STRING", "description": "Teks yang akan di-paste" }
                    },
                    "required": ["text"]
                }
            },
            {
                "name": "screen_wait",
                "description": "Desk: Menunggu sebentar (maks 3000 ms) setelah membuka aplikasi/URL sebelum klik.",
                "parameters": {
                    "type": "OBJECT",
                    "properties": {
                        "ms": { "type": "STRING", "description": "Durasi tunggu dalam milidetik (misal 1000)" }
                    },
                    "required": ["ms"]
                }
            },
            {
                "name": "screen_scroll",
                "description": "Desk: Scroll mouse wheel di area konten tengah. WAJIB: angka NEGATIF (misal -5) = layar turun / lanjut ke Reels/video berikutnya (seperti jari usap naik di HP); angka POSITIF (misal 5) = layar naik / kembali ke atas.",
                "parameters": {
                    "type": "OBJECT",
                    "properties": {
                        "lines": { "type": "STRING", "description": "Negatif (misal -5) untuk turun/next Reels, positif (misal 5) untuk naik/sebelumnya" }
                    },
                    "required": ["lines"]
                }
            },
            {
                "name": "screen_drag",
                "description": "Desk: Drag mouse dari (x1, y1) ke (x2, y2) skala 0..1000 untuk geser slider, seleksi teks, atau drag file.",
                "parameters": {
                    "type": "OBJECT",
                    "properties": {
                        "x1": { "type": "STRING", "description": "X awal 0..1000" },
                        "y1": { "type": "STRING", "description": "Y awal 0..1000" },
                        "x2": { "type": "STRING", "description": "X tujuan 0..1000" },
                        "y2": { "type": "STRING", "description": "Y tujuan 0..1000" }
                    },
                    "required": ["x1", "y1", "x2", "y2"]
                }
            },
            {
                "name": "control_media",
                "description": "Mengontrol pemutaran musik/video & volume sistem Windows (play_pause, next, prev, stop, mute, volume_up, volume_down).",
                "parameters": {
                    "type": "OBJECT",
                    "properties": {
                        "action": { "type": "STRING", "description": "play_pause, next, prev, stop, mute, volume_up, atau volume_down" }
                    },
                    "required": ["action"]
                }
            },
            {
                "name": "screen_window_list",
                "description": "Melihat daftar jendela aplikasi yang sedang terbuka di Windows.",
                "parameters": { "type": "OBJECT", "properties": {} }
            },
            {
                "name": "window_control",
                "description": "Mengatur jendela aplikasi yang sedang aktif di depan (minimize, maximize, restore, close).",
                "parameters": {
                    "type": "OBJECT",
                    "properties": {
                        "action": { "type": "STRING", "description": "minimize, maximize, restore, atau close" }
                    },
                    "required": ["action"]
                }
            },
            {
                "name": "clipboard_read",
                "description": "Membaca teks yang sedang tersalin di clipboard Windows.",
                "parameters": { "type": "OBJECT", "properties": {} }
            },
            {
                "name": "screen_crop_zoom",
                "description": "Memeriksa teks OCR di sekitar area (x, y) radius +/-150 skala 0..1000 untuk membaca teks/ikon kecil.",
                "parameters": {
                    "type": "OBJECT",
                    "properties": {
                        "x": { "type": "STRING", "description": "Pusat X 0..1000" },
                        "y": { "type": "STRING", "description": "Pusat Y 0..1000" }
                    },
                    "required": ["x", "y"]
                }
            },
            {
                "name": "screen_highlight_element",
                "description": "Visual Guidance EKSAK (UIA+OCR): Mencari tombol/teks/chat/ikon berdasarkan nama di layar lalu langsung menyorot bounding-box eksaknya dengan kotak putih terang + meredupkan area luar (tanpa klik). WAJIB pakai ini untuk menyorot elemen bernama agar 100% presisi!",
                "parameters": {
                    "type": "OBJECT",
                    "properties": {
                        "name": { "type": "STRING", "description": "Nama/teks tombol, chat, menu, atau elemen yang ingin disorot" },
                        "label": { "type": "STRING", "description": "Opsional teks label penjelasan" },
                        "duration_s": { "type": "STRING", "description": "Durasi tampil dalam detik (default 12)" }
                    },
                    "required": ["name"]
                }
            },
            {
                "name": "screen_point_element",
                "description": "Point & Draw EKSAK (UIA+OCR): Mencari tombol/teks/chat/ikon berdasarkan nama lalu langsung menunjuk titik tengah eksaknya dengan lingkaran target bercahaya (tanpa klik). WAJIB pakai ini untuk menunjuk elemen bernama!",
                "parameters": {
                    "type": "OBJECT",
                    "properties": {
                        "name": { "type": "STRING", "description": "Nama/teks elemen yang ingin ditunjuk" },
                        "label": { "type": "STRING", "description": "Opsional teks label" },
                        "color": { "type": "STRING", "description": "Opsional warna: cyan, yellow, red, green, white" },
                        "duration_s": { "type": "STRING", "description": "Durasi tampil dalam detik (default 12)" }
                    },
                    "required": ["name"]
                }
            },
            {
                "name": "screen_highlight",
                "description": "FALLBACK TERAKHIR Visual Guidance: Menyorot area (x1, y1)..(x2, y2) skala 0..1000. WAJIB coba `screen_highlight_element(name)` dulu untuk teks/tombol/ikon; jika `label` diisi, sistem juga akan otomatis menyocokkan ke UIA/OCR.",
                "parameters": {
                    "type": "OBJECT",
                    "properties": {
                        "x1": { "type": "STRING", "description": "X kiri 0..1000" },
                        "y1": { "type": "STRING", "description": "Y atas 0..1000" },
                        "x2": { "type": "STRING", "description": "X kanan 0..1000" },
                        "y2": { "type": "STRING", "description": "Y bawah 0..1000" },
                        "label": { "type": "STRING", "description": "Opsional teks label penjelasan" },
                        "duration_s": { "type": "STRING", "description": "Durasi tampil dalam detik (default 12)" }
                    },
                    "required": ["x1", "y1", "x2", "y2"]
                }
            },
            {
                "name": "screen_point",
                "description": "Point & Draw: Menunjuk titik (x, y) skala 0..1000 di layar dengan lingkaran target bercahaya + label (tanpa mengklik).",
                "parameters": {
                    "type": "OBJECT",
                    "properties": {
                        "x": { "type": "STRING", "description": "Koordinat X 0..1000" },
                        "y": { "type": "STRING", "description": "Koordinat Y 0..1000" },
                        "label": { "type": "STRING", "description": "Opsional teks label" },
                        "color": { "type": "STRING", "description": "Opsional warna: cyan, yellow, red, green, white" },
                        "duration_s": { "type": "STRING", "description": "Durasi tampil dalam detik (default 12)" }
                    },
                    "required": ["x", "y"]
                }
            },
            {
                "name": "screen_draw",
                "description": "Point & Draw: Menggambar anotasi (arrow/panah, box/kotak, atau circle/lingkaran) di layar skala 0..1000 tanpa menghalangi klik.",
                "parameters": {
                    "type": "OBJECT",
                    "properties": {
                        "shape": { "type": "STRING", "description": "arrow, box, atau circle" },
                        "x1": { "type": "STRING", "description": "X awal/pusat 0..1000" },
                        "y1": { "type": "STRING", "description": "Y awal/pusat 0..1000" },
                        "x2": { "type": "STRING", "description": "X akhir/radius 0..1000" },
                        "y2": { "type": "STRING", "description": "Y akhir/radius 0..1000" },
                        "color": { "type": "STRING", "description": "Opsional warna: cyan, yellow, red, green, white" },
                        "label": { "type": "STRING", "description": "Opsional teks label" },
                        "duration_s": { "type": "STRING", "description": "Durasi tampil dalam detik (default 12)" }
                    },
                    "required": ["shape", "x1", "y1", "x2", "y2"]
                }
            },
            {
                "name": "screen_explain_element",
                "description": "Jarvis-style Callout EKSAK (UIA+OCR): Menyorot elemen/teks bernama di layar lalu menampilkan KARTU PENJELASAN melayang tepat di sampingnya (tembus klik). WAJIB pakai ini jika user minta dijelaskan suatu teks/tombol/bagian di layar!",
                "parameters": {
                    "type": "OBJECT",
                    "properties": {
                        "name": { "type": "STRING", "description": "Nama/teks elemen di layar yang ingin dijelaskan" },
                        "title": { "type": "STRING", "description": "Judul singkat kartu penjelasan" },
                        "explanation": { "type": "STRING", "description": "Isi penjelasan ringkas (1-3 kalimat)" },
                        "duration_s": { "type": "STRING", "description": "Durasi tampil dalam detik (default 14)" }
                    },
                    "required": ["name", "explanation"]
                }
            },
            {
                "name": "screen_explain",
                "description": "Jarvis-style Callout: Menampilkan kartu penjelasan melayang di samping koordinat (x, y) skala 0..1000 (untuk area gambar/non-teks).",
                "parameters": {
                    "type": "OBJECT",
                    "properties": {
                        "x": { "type": "STRING", "description": "Koordinat X 0..1000" },
                        "y": { "type": "STRING", "description": "Koordinat Y 0..1000" },
                        "title": { "type": "STRING", "description": "Judul singkat kartu penjelasan" },
                        "explanation": { "type": "STRING", "description": "Isi penjelasan ringkas (1-3 kalimat)" },
                        "duration_s": { "type": "STRING", "description": "Durasi tampil dalam detik (default 14)" }
                    },
                    "required": ["x", "y", "explanation"]
                }
            },
            {
                "name": "screen_diagram",
                "description": "Menggambar DIAGRAM / FLOWCHART melayang di layar (Rust native dengan efek tarik box). Contoh steps: 'Input -> Proses -> Validasi -> Output'.",
                "parameters": {
                    "type": "OBJECT",
                    "properties": {
                        "title": { "type": "STRING", "description": "Judul diagram" },
                        "steps": { "type": "STRING", "description": "Langkah/node dipisah dengan '->' (maks 7 node)" },
                        "direction": { "type": "STRING", "description": "vertical (default) atau horizontal" },
                        "x": { "type": "STRING", "description": "Opsional pusat X 0..1000 (default 500)" },
                        "y": { "type": "STRING", "description": "Opsional pusat Y 0..1000 (default 500)" },
                        "duration_s": { "type": "STRING", "description": "Durasi tampil dalam detik (default 16)" }
                    },
                    "required": ["title", "steps"]
                }
            },
            {
                "name": "screen_chart",
                "description": "Menggambar GRAFIK (bar atau line chart) melayang di layar dengan efek tarik box. Contoh data: 'Sen:40, Sel:65, Rab:85, Kam:55'.",
                "parameters": {
                    "type": "OBJECT",
                    "properties": {
                        "title": { "type": "STRING", "description": "Judul grafik" },
                        "chart_type": { "type": "STRING", "description": "bar atau line" },
                        "data": { "type": "STRING", "description": "Pasangan Label:Nilai dipisah koma, misal 'A:20, B:50, C:80'" },
                        "x": { "type": "STRING", "description": "Opsional pusat X 0..1000 (default 500)" },
                        "y": { "type": "STRING", "description": "Opsional pusat Y 0..1000 (default 500)" },
                        "duration_s": { "type": "STRING", "description": "Durasi tampil dalam detik (default 16)" }
                    },
                    "required": ["title", "data"]
                }
            },
            {
                "name": "screen_clear_guidance",
                "description": "Menghapus semua sorotan Visual Guidance dan gambar Point & Draw di layar.",
                "parameters": { "type": "OBJECT", "properties": {} }
            },
            {
                "name": "system_info",
                "description": "Membaca info singkat PC saat ini: baterai, jendela aktif, dan waktu lokal.",
                "parameters": { "type": "OBJECT", "properties": {} }
            }
        ]
    }])
}

pub fn draw_crosshair_bgra(bgra: &mut [u8], dst_w: i32, dst_h: i32) {
    let _dpi = ThreadDpiGuard::enter();
    let mut pt = POINT::default();
    let (rx, ry, rw, rh) = unsafe {
        if GetCursorPos(&mut pt).is_err() {
            return;
        }
        if let Some([x1, y1, x2, y2]) = get_crop() {
            (x1, y1, (x2 - x1).max(1), (y2 - y1).max(1))
        } else {
            (
                0,
                0,
                GetSystemMetrics(SM_CXSCREEN).max(1),
                GetSystemMetrics(SM_CYSCREEN).max(1),
            )
        }
    };
    let cx = (((pt.x - rx) as i64 * dst_w as i64) / rw as i64).clamp(0, dst_w as i64 - 1) as i32;
    let cy = (((pt.y - ry) as i64 * dst_h as i64) / rh as i64).clamp(0, dst_h as i64 - 1) as i32;
    let put = |buf: &mut [u8], x: i32, y: i32, r: u8, g: u8, b: u8| {
        if x >= 0 && x < dst_w && y >= 0 && y < dst_h {
            let idx = ((y * dst_w + x) * 4) as usize;
            if idx + 3 < buf.len() {
                buf[idx] = b;
                buf[idx + 1] = g;
                buf[idx + 2] = r;
                buf[idx + 3] = 255;
            }
        }
    };
    for d in -10i32..=10 {
        put(bgra, cx + d, cy, 56, 189, 248);
        put(bgra, cx, cy + d, 56, 189, 248);
    }
    for dy in -3i32..=3 {
        for dx in -3i32..=3 {
            if dx * dx + dy * dy <= 9 {
                put(bgra, cx + dx, cy + dy, 255, 80, 110);
            }
        }
    }
}

/// Draws a subtle normalized 0..1000 coordinate grid (every 100 units) on the screenshot sent to Gemini 4 Live
/// so visual grounding never drifts horizontally or vertically.
pub fn draw_grid_bgra(bgra: &mut [u8], w: i32, h: i32) {
    let blend = |buf: &mut [u8], x: i32, y: i32, r: u8, g: u8, b: u8, a: u32| {
        if x >= 0 && x < w && y >= 0 && y < h {
            let idx = ((y * w + x) * 4) as usize;
            if idx + 3 < buf.len() {
                let inv = 255 - a;
                buf[idx] = ((u32::from(buf[idx]) * inv + u32::from(b) * a) / 255) as u8;
                buf[idx + 1] = ((u32::from(buf[idx + 1]) * inv + u32::from(g) * a) / 255) as u8;
                buf[idx + 2] = ((u32::from(buf[idx + 2]) * inv + u32::from(r) * a) / 255) as u8;
            }
        }
    };
    // Subtle cyan gridlines at 100, 200, ..., 900.
    for step in 1..=9 {
        let gx = (w * step) / 10;
        let gy = (h * step) / 10;
        for y in (0..h).step_by(2) {
            blend(bgra, gx, y, 56, 189, 248, 55);
        }
        for x in (0..w).step_by(2) {
            blend(bgra, x, gy, 56, 189, 248, 55);
        }
        // Small 3x5 digit label (1..9 = 100..900) near top, middle, & left edge.
        draw_digit(bgra, w, h, step as u8, gx + 4, 110);
        draw_digit(bgra, w, h, step as u8, gx + 4, h / 2 + 4);
        draw_digit(bgra, w, h, step as u8, 6, gy + 4);
    }
}

fn draw_digit(bgra: &mut [u8], w: i32, h: i32, d: u8, ox: i32, oy: i32) {
    const FONT: [[u8; 5]; 10] = [
        [0b111, 0b101, 0b101, 0b101, 0b111], // 0
        [0b010, 0b110, 0b010, 0b010, 0b111], // 1
        [0b111, 0b001, 0b111, 0b100, 0b111], // 2
        [0b111, 0b001, 0b111, 0b001, 0b111], // 3
        [0b101, 0b101, 0b111, 0b001, 0b001], // 4
        [0b111, 0b100, 0b111, 0b001, 0b111], // 5
        [0b111, 0b100, 0b111, 0b101, 0b111], // 6
        [0b111, 0b001, 0b001, 0b010, 0b010], // 7
        [0b111, 0b101, 0b111, 0b101, 0b111], // 8
        [0b111, 0b101, 0b111, 0b001, 0b111], // 9
    ];
    let glyph = FONT[(d as usize).min(9)];
    for (row, bits) in glyph.iter().enumerate() {
        for col in 0..3 {
            if (bits >> (2 - col)) & 1 == 1 {
                for sy in 0..2 {
                    for sx in 0..2 {
                        let px = ox + col * 2 + sx;
                        let py = oy + row as i32 * 2 + sy;
                        if px >= 0 && px < w && py >= 0 && py < h {
                            let idx = ((py * w + px) * 4) as usize;
                            if idx + 3 < bgra.len() {
                                bgra[idx] = 248;
                                bgra[idx + 1] = 210;
                                bgra[idx + 2] = 90;
                                bgra[idx + 3] = 255;
                            }
                        }
                    }
                }
            }
        }
    }
}

fn check_takeover() -> Result<(), String> {
    unsafe {
        if (GetAsyncKeyState(i32::from(VK_ESCAPE.0)) as u16 & 0x8000) != 0 {
            return Err("Desk dihentikan oleh user (Esc).".into());
        }
    }
    Ok(())
}

fn parse_i32(val: &Value) -> Option<i32> {
    val.as_i64()
        .map(|n| n as i32)
        .or_else(|| val.as_f64().map(|n| n.round() as i32))
        .or_else(|| val.as_str().and_then(|s| s.trim().parse::<f64>().ok()).map(|n| n.round() as i32))
}

fn parse_bool(val: &Value) -> bool {
    val.as_bool()
        .unwrap_or_else(|| val.as_str().is_some_and(|s| s.eq_ignore_ascii_case("true")))
}

pub(super) fn check_takeover_pub() -> Result<(), String> {
    check_takeover()
}

pub(super) fn log_line(msg: &str) {
    use std::io::Write;
    const MAX_LOG_BYTES: u64 = 512 * 1024; // Auto-rotate at 512 KB so desk.log never bloats disk.
    let path = crate::win::paths::local().join("desk.log");
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let truncate = std::fs::metadata(&path).is_ok_and(|m| m.len() >= MAX_LOG_BYTES);
    let mut opts = std::fs::OpenOptions::new();
    opts.create(true).write(true);
    if truncate {
        opts.truncate(true);
    } else {
        opts.append(true);
    }
    if let Ok(mut f) = opts.open(path) {
        let secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let _ = writeln!(f, "[{secs}] {msg}");
    }
}

pub fn execute_tool(name: &str, args: &Value) -> Value {
    log_line(&format!("CALL {name} args={args}"));
    let res = match name {
        "screen_move" => {
            let x = parse_i32(&args["x"]).unwrap_or(500);
            let y = parse_i32(&args["y"]).unwrap_or(500);
            smooth_move_to(x, y)
        }
        "screen_click" => {
            let x = parse_i32(&args["x"]).unwrap_or(500);
            let y = parse_i32(&args["y"]).unwrap_or(500);
            let btn = args["button"].as_str().unwrap_or("left");
            let dbl = parse_bool(&args["double_click"]);
            mouse_click(x, y, btn, dbl)
        }
        "screen_type" => {
            let text = args["text"].as_str().unwrap_or("");
            type_text(text)
        }
        "screen_key" => {
            let combo = args["combo"].as_str().unwrap_or("");
            key_combo(combo)
        }
        "screen_scroll" => {
            let lines = parse_i32(&args["lines"]).unwrap_or(-3);
            scroll(lines)
        }
        "screen_drag" => {
            let x1 = parse_i32(&args["x1"]).unwrap_or(500);
            let y1 = parse_i32(&args["y1"]).unwrap_or(500);
            let x2 = parse_i32(&args["x2"]).unwrap_or(500);
            let y2 = parse_i32(&args["y2"]).unwrap_or(500);
            drag_mouse(x1, y1, x2, y2)
        }
        "control_media" => {
            let action = args["action"].as_str().unwrap_or("");
            control_media(action)
        }
        "screen_window_list" => return window_list_json(),
        "window_control" => {
            let action = args["action"].as_str().unwrap_or("");
            window_control(action)
        }
        "clipboard_read" => clipboard_read(),
        "screen_crop_zoom" => {
            let x = parse_i32(&args["x"]).unwrap_or(500);
            let y = parse_i32(&args["y"]).unwrap_or(500);
            return crop_zoom_json(x, y);
        }
        "system_info" => system_info(),
        "chess_calibrate" => {
            let x1 = parse_i32(&args["x1"]).unwrap_or(0);
            let y1 = parse_i32(&args["y1"]).unwrap_or(0);
            let x2 = parse_i32(&args["x2"]).unwrap_or(0);
            let y2 = parse_i32(&args["y2"]).unwrap_or(0);
            let white = args["white_at_bottom"].as_str().is_none_or(|s| !s.eq_ignore_ascii_case("false"));
            chess_calibrate(x1, y1, x2, y2, white)
        }
        "chess_point" => {
            let sq = args["square"].as_str().unwrap_or("e1");
            let white = args["white_at_bottom"].as_str().is_none_or(|s| !s.eq_ignore_ascii_case("false"));
            chess_point(sq, white)
        }
        "chess_move" => {
            let from = args["from"].as_str().unwrap_or("");
            let to = args["to"].as_str().unwrap_or("");
            // Only accept AI-supplied x1..y2 when Region Crop is NOT active; when Crop is active,
            // the cropped box itself (0..1000) is locked as the chessboard.
            if get_crop().is_none()
                && let (Some(x1), Some(y1), Some(x2), Some(y2)) = (
                    parse_i32(&args["x1"]),
                    parse_i32(&args["y1"]),
                    parse_i32(&args["x2"]),
                    parse_i32(&args["y2"]),
                )
            {
                let white = args["white_at_bottom"].as_str().is_none_or(|s| !s.eq_ignore_ascii_case("false"));
                let _ = chess_calibrate(x1, y1, x2, y2, white);
            }
            chess_move(from, to)
        }
        "screen_ocr" => {
            let query = args["query"].as_str().unwrap_or("");
            return ocr_elements_json(query);
        }
        "screen_paste" => {
            let text = args["text"].as_str().unwrap_or("");
            paste_text(text)
        }
        "screen_wait" => {
            let ms = parse_i32(&args["ms"]).unwrap_or(800).clamp(50, 3000) as u64;
            std::thread::sleep(std::time::Duration::from_millis(ms));
            Ok(format!("Menunggu {ms} ms."))
        }
        "open_app" => {
            let app = args["app_name"].as_str().unwrap_or("");
            open_app(app)
        }
        "open_url" => {
            let url = args["url"].as_str().unwrap_or("");
            open_url(url)
        }
        "switch_app" => {
            let app = args["app_name"].as_str().unwrap_or("");
            switch_app(app)
        }
        "switch_tab" => {
            let tab = args["name"].as_str().unwrap_or("");
            switch_tab(tab)
        }
        "list_tabs" => return list_tabs_json(),
        "close_tab" => {
            let tab = args["name"].as_str().unwrap_or("");
            close_tab(tab)
        }
        "screen_elements" => {
            let query = args["query"].as_str().unwrap_or("");
            return uia_elements_json(query);
        }
        "desk_plan" => {
            let goal = args["goal"].as_str().unwrap_or("");
            super::planner::run_goal(goal)
        }
        "screen_click_element" => {
            let name = args["name"].as_str().unwrap_or("");
            let dbl = parse_bool(&args["double_click"]);
            uia_click_element(name, dbl)
        }
        "screen_highlight_element" => {
            let target = args["name"].as_str().unwrap_or("");
            let label = args["label"].as_str().unwrap_or(target);
            let dur = parse_i32(&args["duration_s"])
                .map(|d| d.max(2) as u64)
                .unwrap_or_else(super::guidance::default_duration);
            let t_lc = target.to_ascii_lowercase();
            if t_lc.contains("catur") || t_lc.contains("chess") || t_lc.contains("sudoku") || t_lc.contains("papan") {
                let grid_n = if t_lc.contains("sudoku") { 9 } else { 8 };
                if let Some([x1, y1, x2, y2]) = detect_grid_board(grid_n) {
                    return json!({
                        "ok": true,
                        "message": super::guidance::show_highlight(x1, y1, x2, y2, label, dur).unwrap_or_default()
                    });
                }
            }
            find_best_element(target).and_then(|hit| {
                let pad_x = 6;
                let pad_y = 6;
                let x1 = (hit.nx1 - pad_x).clamp(0, 1000);
                let y1 = (hit.ny1 - pad_y).clamp(0, 1000);
                let x2 = (hit.nx2 + pad_x).clamp(0, 1000);
                let y2 = (hit.ny2 + pad_y).clamp(0, 1000);
                super::guidance::show_highlight(x1, y1, x2, y2, label, dur)
            })
        }
        "screen_point_element" => {
            let target = args["name"].as_str().unwrap_or("");
            let label = args["label"].as_str().unwrap_or(target);
            let color = args["color"].as_str().unwrap_or("cyan");
            let dur = parse_i32(&args["duration_s"])
                .map(|d| d.max(2) as u64)
                .unwrap_or_else(super::guidance::default_duration);
            find_best_element(target)
                .and_then(|hit| super::guidance::show_point(hit.nx, hit.ny, color, label, dur))
        }
        "screen_highlight" => {
            let x1 = parse_i32(&args["x1"]).unwrap_or(200);
            let y1 = parse_i32(&args["y1"]).unwrap_or(200);
            let x2 = parse_i32(&args["x2"]).unwrap_or(800);
            let y2 = parse_i32(&args["y2"]).unwrap_or(800);
            let label = args["label"].as_str().unwrap_or("");
            let dur = parse_i32(&args["duration_s"])
                .map(|d| d.max(2) as u64)
                .unwrap_or_else(super::guidance::default_duration);
            // Auto-ground via UIA/OCR whenever a label is provided so guessed raw pixels never miss text/buttons!
            if !label.trim().is_empty()
                && let Ok(hit) = find_best_element(label)
            {
                let gx1 = (hit.nx1 - 8).clamp(0, 1000);
                let gy1 = (hit.ny1 - 8).clamp(0, 1000);
                let gx2 = (hit.nx2 + 8).clamp(0, 1000);
                let gy2 = (hit.ny2 + 8).clamp(0, 1000);
                super::guidance::show_highlight(gx1, gy1, gx2, gy2, label, dur)
            } else {
                super::guidance::show_highlight(x1, y1, x2, y2, label, dur)
            }
        }
        "screen_point" => {
            let x = parse_i32(&args["x"]).unwrap_or(500);
            let y = parse_i32(&args["y"]).unwrap_or(500);
            let label = args["label"].as_str().unwrap_or("");
            let color = args["color"].as_str().unwrap_or("cyan");
            let dur = parse_i32(&args["duration_s"])
                .map(|d| d.max(2) as u64)
                .unwrap_or_else(super::guidance::default_duration);
            if !label.trim().is_empty()
                && let Ok(hit) = find_best_element(label)
            {
                super::guidance::show_point(hit.nx, hit.ny, color, label, dur)
            } else {
                super::guidance::show_point(x, y, color, label, dur)
            }
        }
        "screen_draw" => {
            let shape = args["shape"].as_str().unwrap_or("box");
            let x1 = parse_i32(&args["x1"]).unwrap_or(300);
            let y1 = parse_i32(&args["y1"]).unwrap_or(300);
            let x2 = parse_i32(&args["x2"]).unwrap_or(600);
            let y2 = parse_i32(&args["y2"]).unwrap_or(600);
            let color = args["color"].as_str().unwrap_or("cyan");
            let label = args["label"].as_str().unwrap_or("");
            let dur = parse_i32(&args["duration_s"])
                .map(|d| d.max(2) as u64)
                .unwrap_or_else(super::guidance::default_duration);
            super::guidance::show_draw(shape, x1, y1, x2, y2, color, label, dur)
        }
        "screen_explain_element" => {
            let target = args["name"].as_str().unwrap_or("");
            let title = args["title"].as_str().unwrap_or(target);
            let body = args["explanation"].as_str().unwrap_or("");
            let dur = parse_i32(&args["duration_s"])
                .map(|d| d.max(3) as u64)
                .unwrap_or(14);
            find_best_element(target).and_then(|hit| {
                super::guidance::show_explain(
                    hit.nx, hit.ny, hit.nx1, hit.ny1, hit.nx2, hit.ny2, title, body, dur,
                )
            })
        }
        "screen_explain" => {
            let x = parse_i32(&args["x"]).unwrap_or(500);
            let y = parse_i32(&args["y"]).unwrap_or(500);
            let title = args["title"].as_str().unwrap_or("Penjelasan");
            let body = args["explanation"].as_str().unwrap_or("");
            let dur = parse_i32(&args["duration_s"])
                .map(|d| d.max(3) as u64)
                .unwrap_or(14);
            super::guidance::show_explain(
                x,
                y,
                (x - 18).clamp(0, 1000),
                (y - 18).clamp(0, 1000),
                (x + 18).clamp(0, 1000),
                (y + 18).clamp(0, 1000),
                title,
                body,
                dur,
            )
        }
        "screen_diagram" => {
            let title = args["title"].as_str().unwrap_or("Diagram");
            let steps = args["steps"].as_str().unwrap_or("");
            let dir = args["direction"].as_str().unwrap_or("vertical");
            let x = parse_i32(&args["x"]).unwrap_or(500);
            let y = parse_i32(&args["y"]).unwrap_or(500);
            let dur = parse_i32(&args["duration_s"])
                .map(|d| d.max(4) as u64)
                .unwrap_or(16);
            super::guidance::show_diagram(title, steps, dir, x, y, dur)
        }
        "screen_chart" => {
            let title = args["title"].as_str().unwrap_or("Grafik");
            let kind = args["chart_type"].as_str().unwrap_or("bar");
            let data = args["data"].as_str().unwrap_or("");
            let x = parse_i32(&args["x"]).unwrap_or(500);
            let y = parse_i32(&args["y"]).unwrap_or(500);
            let dur = parse_i32(&args["duration_s"])
                .map(|d| d.max(4) as u64)
                .unwrap_or(16);
            super::guidance::show_chart(title, kind, data, x, y, dur)
        }
        "screen_clear_guidance" => {
            super::guidance::clear();
            Ok("Visual Guidance dibersihkan.".into())
        }
        other => Err(format!("Unknown Desk tool: {other}")),
    };
    match res {
        Ok(msg) => {
            log_line(&format!("OK {name}: {msg}"));
            json!({ "ok": true, "message": msg })
        }
        Err(err) => {
            log_line(&format!("ERR {name}: {err}"));
            json!({ "ok": false, "error": err })
        }
    }
}

static CROP_RECT: std::sync::Mutex<Option<[i32; 4]>> = std::sync::Mutex::new(None);

pub fn get_crop() -> Option<[i32; 4]> {
    CROP_RECT.lock().ok().and_then(|g| *g)
}

pub fn set_crop(rect: Option<[i32; 4]>) {
    if let Ok(mut g) = CROP_RECT.lock() {
        *g = rect;
    }
    if let Ok(mut cb) = CHESS_BOARD.lock() {
        *cb = None;
    }
}

pub(super) fn norm_to_phys(nx: i32, ny: i32) -> (i32, i32) {
    let _dpi = ThreadDpiGuard::enter();
    unsafe {
        let (rx, ry, rw, rh) = if let Some([x1, y1, x2, y2]) = get_crop() {
            (x1, y1, (x2 - x1).max(1), (y2 - y1).max(1))
        } else {
            (
                0,
                0,
                GetSystemMetrics(SM_CXSCREEN).max(1),
                GetSystemMetrics(SM_CYSCREEN).max(1),
            )
        };
        let px = rx + ((nx.clamp(0, 1000) as f64 / 1000.0) * rw as f64).round() as i32;
        let py = ry + ((ny.clamp(0, 1000) as f64 / 1000.0) * rh as f64).round() as i32;
        (px, py)
    }
}

fn norm_to_abs(nx: i32, ny: i32) -> (i32, i32) {
    let (px, py) = norm_to_phys(nx, ny);
    unsafe {
        let w = GetSystemMetrics(SM_CXSCREEN).max(1);
        let h = GetSystemMetrics(SM_CYSCREEN).max(1);
        let ax = ((px as f64 / w as f64) * 65535.0).round() as i32;
        let ay = ((py as f64 / h as f64) * 65535.0).round() as i32;
        (ax.clamp(0, 65535), ay.clamp(0, 65535))
    }
}

fn send_mouse(flags: u32, dx: i32, dy: i32, data: i32) {
    let input = INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dx,
                dy,
                mouseData: data as u32,
                dwFlags: MOUSE_EVENT_FLAGS(flags),
                time: 0,
                dwExtraInfo: 0x4444_5645,
            },
        },
    };
    unsafe {
        SendInput(&[input], std::mem::size_of::<INPUT>() as i32);
    }
}

fn smooth_move_to(nx: i32, ny: i32) -> Result<String, String> {
    let _dpi = ThreadDpiGuard::enter();
    check_takeover()?;
    let mut pt = POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut pt);
    }
    let (tx, ty) = norm_to_phys(nx, ny);
    let w = unsafe { GetSystemMetrics(SM_CXSCREEN).max(1) };
    let h = unsafe { GetSystemMetrics(SM_CYSCREEN).max(1) };
    let move_flags = (MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE).0;
    let dx = (tx - pt.x) as f64;
    let dy = (ty - pt.y) as f64;
    let dist = dx.hypot(dy);
    let steps = ((dist / 22.0).round() as i32).clamp(24, 44);
    // Gentle perpendicular Bezier arc for natural, silky human-like cursor glide.
    let arc = (dist * 0.08).clamp(8.0, 56.0);
    let inv_d = if dist > 1.0 { 1.0 / dist } else { 0.0 };
    let cx = (pt.x as f64 + tx as f64) * 0.5 - dy * inv_d * arc;
    let cy = (pt.y as f64 + ty as f64) * 0.5 + dx * inv_d * arc;
    for i in 1..=steps {
        check_takeover()?;
        let t = i as f64 / steps as f64;
        // Quintic smootherstep (zero velocity & zero acceleration at start and end).
        let s = t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
        let u = 1.0 - s;
        let ix = (u * u * pt.x as f64 + 2.0 * u * s * cx + s * s * tx as f64).round() as i32;
        let iy = (u * u * pt.y as f64 + 2.0 * u * s * cy + s * s * ty as f64).round() as i32;
        let ax = ((ix as f64 / w as f64) * 65535.0).round() as i32;
        let ay = ((iy as f64 / h as f64) * 65535.0).round() as i32;
        send_mouse(move_flags, ax.clamp(0, 65535), ay.clamp(0, 65535), 0);
        std::thread::sleep(std::time::Duration::from_millis(8));
    }
    let (ax, ay) = norm_to_abs(nx, ny);
    send_mouse(move_flags, ax, ay, 0);
    let mut after = POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut after);
    }
    log_line(&format!(
        "DPI phys={w}x{h} norm=({nx},{ny}) target_px=({tx},{ty}) actual_cursor=({},{})",
        after.x, after.y
    ));
    Ok(format!("Kursor digerakkan ke ({nx}, {ny})."))
}

fn mouse_click(x: i32, y: i32, button: &str, double_click: bool) -> Result<String, String> {
    smooth_move_to(x, y)?;
    std::thread::sleep(std::time::Duration::from_millis(30));
    let (down, up) = if button.eq_ignore_ascii_case("right") {
        (MOUSEEVENTF_RIGHTDOWN.0, MOUSEEVENTF_RIGHTUP.0)
    } else {
        (MOUSEEVENTF_LEFTDOWN.0, MOUSEEVENTF_LEFTUP.0)
    };
    let count = if double_click { 2 } else { 1 };
    for _ in 0..count {
        check_takeover()?;
        send_mouse(down, 0, 0, 0);
        std::thread::sleep(std::time::Duration::from_millis(20));
        send_mouse(up, 0, 0, 0);
        std::thread::sleep(std::time::Duration::from_millis(40));
    }
    Ok(format!("Klik {button} di ({x}, {y})."))
}

fn guard_text_risk(text: &str) -> Result<(), String> {
    let lc = text.to_ascii_lowercase();
    for bad in ["rm -rf", "format c:", "del /s /q", "rd /s /q"] {
        if lc.contains(bad) {
            return Err(format!("Safety gate: teks berisiko '{bad}' diblokir."));
        }
    }
    Ok(())
}

fn ensure_non_isle_focus() {
    use windows::Win32::UI::WindowsAndMessaging::{GetClassNameW, GetForegroundWindow, SetForegroundWindow};
    unsafe {
        let fg = GetForegroundWindow();
        let mut cls = [0u16; 64];
        let len = GetClassNameW(fg, &mut cls);
        let name = String::from_utf16_lossy(&cls[..len as usize]);
        if name.starts_with("Isle")
            && let Some(target) = target_windows().into_iter().next()
        {
            let _ = SetForegroundWindow(target);
            std::thread::sleep(std::time::Duration::from_millis(40));
        }
    }
}

fn type_text(text: &str) -> Result<String, String> {
    check_takeover()?;
    guard_text_risk(text)?;
    ensure_non_isle_focus();
    for unit in text.encode_utf16() {
        check_takeover()?;
        let down = INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VIRTUAL_KEY(0),
                    wScan: unit,
                    dwFlags: KEYEVENTF_UNICODE,
                    time: 0,
                    dwExtraInfo: 0x4444_5645,
                },
            },
        };
        let up = INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VIRTUAL_KEY(0),
                    wScan: unit,
                    dwFlags: KEYEVENTF_UNICODE | KEYEVENTF_KEYUP,
                    time: 0,
                    dwExtraInfo: 0x4444_5645,
                },
            },
        };
        unsafe {
            SendInput(&[down, up], std::mem::size_of::<INPUT>() as i32);
        }
        std::thread::sleep(std::time::Duration::from_millis(6));
    }
    Ok("Teks diketik.".into())
}

fn parse_vk(token: &str) -> Option<VIRTUAL_KEY> {
    let t = token.trim().to_ascii_lowercase();
    Some(match t.as_str() {
        "ctrl" | "control" => VK_CONTROL,
        "alt" => VK_MENU,
        "shift" => VK_SHIFT,
        "enter" | "return" => VK_RETURN,
        "esc" | "escape" => VK_ESCAPE,
        "tab" => VK_TAB,
        "space" => VK_SPACE,
        "backspace" | "back" => VK_BACK,
        "delete" | "del" => VK_DELETE,
        "up" => VK_UP,
        "down" => VK_DOWN,
        "left" => VK_LEFT,
        "right" => VK_RIGHT,
        s if s.len() == 1 => {
            let b = s.as_bytes()[0].to_ascii_uppercase();
            if b.is_ascii_alphanumeric() {
                VIRTUAL_KEY(u16::from(b))
            } else {
                return None;
            }
        }
        _ => return None,
    })
}

fn key_combo(combo: &str) -> Result<String, String> {
    check_takeover()?;
    let keys: Vec<VIRTUAL_KEY> = combo.split('+').filter_map(parse_vk).collect();
    if keys.is_empty() {
        return Err(format!("Shortcut tidak dikenali: {combo}"));
    }
    for &vk in &keys {
        let down = INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: vk,
                    wScan: 0,
                    dwFlags: Default::default(),
                    time: 0,
                    dwExtraInfo: 0x4444_5645,
                },
            },
        };
        unsafe {
            SendInput(&[down], std::mem::size_of::<INPUT>() as i32);
        }
    }
    std::thread::sleep(std::time::Duration::from_millis(25));
    for &vk in keys.iter().rev() {
        let up = INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: vk,
                    wScan: 0,
                    dwFlags: KEYEVENTF_KEYUP,
                    time: 0,
                    dwExtraInfo: 0x4444_5645,
                },
            },
        };
        unsafe {
            SendInput(&[up], std::mem::size_of::<INPUT>() as i32);
        }
    }
    Ok(format!("Tombol {combo} ditekan."))
}

fn scroll(lines: i32) -> Result<String, String> {
    check_takeover()?;
    ensure_non_isle_focus();
    let _dpi = ThreadDpiGuard::enter();
    let mut pt = POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut pt);
        let sw = GetSystemMetrics(SM_CXSCREEN).max(1);
        let sh = GetSystemMetrics(SM_CYSCREEN).max(1);
        let nx = (pt.x * 1000) / sw;
        let ny = (pt.y * 1000) / sh;
        // Move cursor off sidebars / top bar so scroll hits the actual main content (e.g. Reels video).
        if nx < 170 || nx > 880 || ny < 100 {
            let _ = smooth_move_to(500, 500);
        }
    }
    send_mouse(MOUSEEVENTF_WHEEL.0, 0, 0, lines * 120);
    Ok(format!("Scroll {lines} baris."))
}

fn open_url(raw: &str) -> Result<String, String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let url = raw.trim();
    if url.is_empty() {
        return Err("URL tidak boleh kosong.".into());
    }
    let full = if url.starts_with("http://") || url.starts_with("https://") {
        url.to_owned()
    } else {
        format!("https://{url}")
    };
    std::process::Command::new("cmd")
        .args(["/c", "start", "", &full])
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map_err(|e| format!("Gagal membuka URL: {e}"))?;
    Ok(format!("Membuka {full}"))
}

fn open_app(raw: &str) -> Result<String, String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let name = raw.trim();
    let lc = name.to_ascii_lowercase();
    if lc.is_empty() {
        return Err("Nama aplikasi tidak boleh kosong.".into());
    }
    if lc.contains("ytmusic") || lc.contains("youtube music") || lc == "yt music" {
        return open_url("https://music.youtube.com");
    }
    if lc == "youtube" || lc == "yt" {
        return open_url("https://www.youtube.com");
    }
    if lc == "instagram" || lc == "ig" {
        return open_url("https://www.instagram.com");
    }
    let target = match lc.as_str() {
        "chrome" | "google chrome" => "chrome",
        "edge" | "microsoft edge" => "msedge",
        "vscode" | "vs code" | "code" => "code",
        "notepad" | "catatan" => "notepad",
        "explorer" | "file explorer" | "files" => "explorer",
        "calculator" | "kalkulator" | "calc" => "calc",
        "whatsapp" | "wa" => "whatsapp:",
        "spotify" => "spotify:",
        "discord" => "discord:",
        "terminal" | "cmd" | "powershell" => "wt",
        _ => name,
    };
    std::process::Command::new("cmd")
        .args(["/c", "start", "", target])
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map_err(|e| format!("Gagal membuka {name}: {e}"))?;
    Ok(format!("Membuka {name}."))
}

fn switch_app(raw: &str) -> Result<String, String> {
    use windows::Win32::UI::WindowsAndMessaging::{
        GetWindowTextW, SW_RESTORE, SetForegroundWindow, ShowWindow,
    };
    let q = raw.trim().to_ascii_lowercase();
    if q.is_empty() {
        return Err("Nama aplikasi tidak boleh kosong.".into());
    }
    for hwnd in target_windows() {
        let mut buf = [0u16; 256];
        let len = unsafe { GetWindowTextW(hwnd, &mut buf) };
        if len > 0 {
            let title = String::from_utf16_lossy(&buf[..len as usize]);
            if title.to_ascii_lowercase().contains(&q) {
                unsafe {
                    let _ = ShowWindow(hwnd, SW_RESTORE);
                    let _ = SetForegroundWindow(hwnd);
                }
                return Ok(format!("Berpindah ke jendela '{title}'."));
            }
        }
    }
    Err(format!("Jendela '{raw}' tidak ditemukan yang sedang terbuka."))
}

fn paste_text(text: &str) -> Result<String, String> {
    use windows::Win32::System::DataExchange::{
        CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData,
    };
    use windows::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock};
    const CF_UNICODETEXT: u32 = 13;
    check_takeover()?;
    guard_text_risk(text)?;
    ensure_non_isle_focus();
    let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
    let bytes = wide.len() * 2;
    unsafe {
        let hmem = GlobalAlloc(GMEM_MOVEABLE, bytes).map_err(|e| format!("GlobalAlloc: {e}"))?;
        let ptr = GlobalLock(hmem) as *mut u16;
        if ptr.is_null() {
            return Err("GlobalLock failed".into());
        }
        std::ptr::copy_nonoverlapping(wide.as_ptr(), ptr, wide.len());
        let _ = GlobalUnlock(hmem);
        OpenClipboard(None).map_err(|e| format!("OpenClipboard: {e}"))?;
        let _ = EmptyClipboard();
        let res = SetClipboardData(CF_UNICODETEXT, Some(windows::Win32::Foundation::HANDLE(hmem.0)));
        let _ = CloseClipboard();
        res.map_err(|e| format!("SetClipboardData: {e}"))?;
    }
    key_combo("ctrl+v")?;
    Ok("Teks ditempel via clipboard.".into())
}

// --- Windows Built-in OCR (zero extra RAM when idle, physical pixel accurate) ---

fn ocr_find_elements(query: &str) -> Result<Vec<UiaElement>, String> {
    use std::ffi::c_void;
    use windows::Graphics::Imaging::{BitmapPixelFormat, SoftwareBitmap};
    use windows::Media::Ocr::OcrEngine;
    use windows::Storage::Streams::{DataWriter, InMemoryRandomAccessStream};
    use windows::Win32::Graphics::Gdi::{
        BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BitBlt, CreateCompatibleBitmap, CreateCompatibleDC,
        DIB_RGB_COLORS, DeleteDC, DeleteObject, GetDC, GetDIBits, ReleaseDC, SRCCOPY, SelectObject,
    };

    let _dpi = ThreadDpiGuard::enter();
    let (w, h, bgra) = unsafe {
        let w = GetSystemMetrics(SM_CXSCREEN);
        let h = GetSystemMetrics(SM_CYSCREEN);
        if w <= 0 || h <= 0 {
            return Err("Resolusi layar tidak valid.".into());
        }
        let sdc = GetDC(None);
        if sdc.is_invalid() {
            return Err("GetDC gagal.".into());
        }
        let mdc = CreateCompatibleDC(Some(sdc));
        let bmp = CreateCompatibleBitmap(sdc, w, h);
        let old = SelectObject(mdc, bmp.into());
        let ok = BitBlt(mdc, 0, 0, w, h, Some(sdc), 0, 0, SRCCOPY).is_ok();
        let mut bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                biHeight: -h,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bgra = vec![0u8; (w as usize) * (h as usize) * 4];
        let lines = if ok {
            GetDIBits(
                mdc,
                bmp,
                0,
                h as u32,
                Some(bgra.as_mut_ptr() as *mut c_void),
                &mut bmi,
                DIB_RGB_COLORS,
            )
        } else {
            0
        };
        SelectObject(mdc, old);
        let _ = DeleteObject(bmp.into());
        let _ = DeleteDC(mdc);
        ReleaseDC(None, sdc);
        if lines == 0 {
            return Err("Screen capture OCR gagal.".into());
        }
        (w, h, bgra)
    };

    let engine = OcrEngine::TryCreateFromUserProfileLanguages()
        .map_err(|e| format!("OcrEngine init gagal: {e}"))?;
    let stream = InMemoryRandomAccessStream::new().map_err(|e| e.to_string())?;
    let writer = DataWriter::CreateDataWriter(&stream).map_err(|e| e.to_string())?;
    writer.WriteBytes(&bgra).map_err(|e| e.to_string())?;
    let buf = writer.DetachBuffer().map_err(|e| e.to_string())?;
    let sb = SoftwareBitmap::CreateCopyFromBuffer(&buf, BitmapPixelFormat::Bgra8, w, h)
        .map_err(|e| format!("SoftwareBitmap: {e}"))?;
    let op = engine.RecognizeAsync(&sb).map_err(|e| e.to_string())?;
    let (tx, rx) = std::sync::mpsc::channel();
    let _ = op.SetCompleted(&windows_future::AsyncOperationCompletedHandler::new(move |_, _| {
        let _ = tx.send(());
        Ok(())
    }));
    let _ = rx.recv_timeout(std::time::Duration::from_secs(5));
    let result = op.GetResults().map_err(|e| format!("OCR gagal: {e}"))?;

    let q = query.trim().to_ascii_lowercase();
    let sw = f64::from(w.max(1));
    let sh = f64::from(h.max(1));
    let mut out = Vec::new();
    let lines = result.Lines().map_err(|e| e.to_string())?;
    for i in 0..lines.Size().unwrap_or(0) {
        let Ok(line) = lines.GetAt(i) else { continue };
        let Ok(words) = line.Words() else { continue };
        let line_text = line
            .Text()
            .map(|s| String::from_utf16_lossy(&s))
            .unwrap_or_default();
        // Check individual words first for precise click on multi-column rows.
        for j in 0..words.Size().unwrap_or(0) {
            let Ok(word) = words.GetAt(j) else { continue };
            let text = word
                .Text()
                .map(|s| String::from_utf16_lossy(&s))
                .unwrap_or_default();
            let text_t = text.trim();
            if text_t.is_empty() {
                continue;
            }
            if !q.is_empty() && !text_t.to_ascii_lowercase().contains(&q) {
                continue;
            }
            if let Ok(r) = word.BoundingRect() {
                let cx = f64::from(r.X) + f64::from(r.Width) / 2.0;
                let cy = f64::from(r.Y) + f64::from(r.Height) / 2.0;
                let nx = ((cx / sw) * 1000.0).round() as i32;
                let ny = ((cy / sh) * 1000.0).round() as i32;
                let nx1 = ((f64::from(r.X) / sw) * 1000.0).floor() as i32;
                let ny1 = ((f64::from(r.Y) / sh) * 1000.0).floor() as i32;
                let nx2 = (((f64::from(r.X) + f64::from(r.Width)) / sw) * 1000.0).ceil() as i32;
                let ny2 = (((f64::from(r.Y) + f64::from(r.Height)) / sh) * 1000.0).ceil() as i32;
                let area = (f64::from(r.Width) * f64::from(r.Height)) as i64;
                if (0..=1000).contains(&nx) && (0..=1000).contains(&ny) {
                    out.push(UiaElement {
                        name: text_t.to_owned(),
                        kind: "OCR-Word",
                        nx,
                        ny,
                        nx1: nx1.clamp(0, 1000),
                        ny1: ny1.clamp(0, 1000),
                        nx2: nx2.clamp(0, 1000),
                        ny2: ny2.clamp(0, 1000),
                        area,
                    });
                }
            }
        }
        // Also match full line if query spans multiple words (e.g. "Tri Wahyu Abh", "Gaya Aerodinamika").
        if !q.is_empty()
            && q.contains(' ')
            && line_text.to_ascii_lowercase().contains(&q)
        {
            let mut min_x = f64::MAX;
            let mut min_y = f64::MAX;
            let mut max_x = f64::MIN;
            let mut max_y = f64::MIN;
            for j in 0..words.Size().unwrap_or(0) {
                if let Ok(w_item) = words.GetAt(j)
                    && let Ok(r) = w_item.BoundingRect()
                {
                    min_x = min_x.min(f64::from(r.X));
                    min_y = min_y.min(f64::from(r.Y));
                    max_x = max_x.max(f64::from(r.X) + f64::from(r.Width));
                    max_y = max_y.max(f64::from(r.Y) + f64::from(r.Height));
                }
            }
            if min_x < max_x && min_y < max_y {
                let cx = (min_x + max_x) / 2.0;
                let cy = (min_y + max_y) / 2.0;
                let nx = ((cx / sw) * 1000.0).round() as i32;
                let ny = ((cy / sh) * 1000.0).round() as i32;
                let nx1 = ((min_x / sw) * 1000.0).floor() as i32;
                let ny1 = ((min_y / sh) * 1000.0).floor() as i32;
                let nx2 = ((max_x / sw) * 1000.0).ceil() as i32;
                let ny2 = ((max_y / sh) * 1000.0).ceil() as i32;
                if (0..=1000).contains(&nx) && (0..=1000).contains(&ny) {
                    out.push(UiaElement {
                        name: line_text.trim().to_owned(),
                        kind: "OCR-Line",
                        nx,
                        ny,
                        nx1: nx1.clamp(0, 1000),
                        ny1: ny1.clamp(0, 1000),
                        nx2: nx2.clamp(0, 1000),
                        ny2: ny2.clamp(0, 1000),
                        area: ((max_x - min_x) * (max_y - min_y)) as i64,
                    });
                }
            }
        }
        if out.len() >= 100 {
            break;
        }
    }
    Ok(out)
}

fn ocr_elements_json(query: &str) -> Value {
    match ocr_find_elements(query) {
        Ok(items) => {
            let list: Vec<Value> = items
                .into_iter()
                .map(|e| {
                    json!({
                        "name": e.name,
                        "type": e.kind,
                        "x": e.nx,
                        "y": e.ny,
                        "x1": e.nx1,
                        "y1": e.ny1,
                        "x2": e.nx2,
                        "y2": e.ny2
                    })
                })
                .collect();
            json!({ "ok": true, "elements": list })
        }
        Err(err) => json!({ "ok": false, "error": err }),
    }
}

fn drag_mouse(x1: i32, y1: i32, x2: i32, y2: i32) -> Result<String, String> {
    smooth_move_to(x1, y1)?;
    std::thread::sleep(std::time::Duration::from_millis(30));
    send_mouse(MOUSEEVENTF_LEFTDOWN.0, 0, 0, 0);
    std::thread::sleep(std::time::Duration::from_millis(40));
    smooth_move_to(x2, y2)?;
    std::thread::sleep(std::time::Duration::from_millis(30));
    send_mouse(MOUSEEVENTF_LEFTUP.0, 0, 0, 0);
    Ok(format!("Drag dari ({x1}, {y1}) ke ({x2}, {y2})."))
}

fn tap_vk(vk: VIRTUAL_KEY) {
    let down = INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: 0,
                dwFlags: Default::default(),
                time: 0,
                dwExtraInfo: 0x4444_5645,
            },
        },
    };
    let up = INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: 0,
                dwFlags: KEYEVENTF_KEYUP,
                time: 0,
                dwExtraInfo: 0x4444_5645,
            },
        },
    };
    unsafe {
        SendInput(&[down, up], std::mem::size_of::<INPUT>() as i32);
    }
}

fn control_media(action: &str) -> Result<String, String> {
    let a = action.trim().to_ascii_lowercase();
    let vk = match a.as_str() {
        "play_pause" | "play" | "pause" | "resume" => VK_MEDIA_PLAY_PAUSE,
        "next" | "skip" => VK_MEDIA_NEXT_TRACK,
        "prev" | "previous" | "back" => VK_MEDIA_PREV_TRACK,
        "stop" => VK_MEDIA_STOP,
        "mute" => VK_VOLUME_MUTE,
        "volume_up" | "vol_up" | "louder" => VK_VOLUME_UP,
        "volume_down" | "vol_down" | "quieter" => VK_VOLUME_DOWN,
        _ => return Err(format!("Aksi media tidak dikenal: {action}")),
    };
    tap_vk(vk);
    Ok(format!("Media: {a}"))
}

fn window_list_json() -> Value {
    use windows::Win32::UI::WindowsAndMessaging::GetWindowTextW;
    let mut titles = Vec::new();
    for hwnd in target_windows() {
        let mut buf = [0u16; 256];
        let len = unsafe { GetWindowTextW(hwnd, &mut buf) };
        if len > 0 {
            let t = String::from_utf16_lossy(&buf[..len as usize]);
            if !t.trim().is_empty() {
                titles.push(t);
            }
        }
    }
    json!({ "ok": true, "windows": titles })
}

fn window_control(action: &str) -> Result<String, String> {
    use windows::Win32::Foundation::{LPARAM, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{
        PostMessageW, SW_MAXIMIZE, SW_MINIMIZE, SW_RESTORE, ShowWindow, WM_CLOSE,
    };
    let Some(hwnd) = target_windows().into_iter().next() else {
        return Err("Tidak ada jendela aplikasi aktif.".into());
    };
    let a = action.trim().to_ascii_lowercase();
    unsafe {
        match a.as_str() {
            "minimize" | "min" => {
                let _ = ShowWindow(hwnd, SW_MINIMIZE);
            }
            "maximize" | "max" => {
                let _ = ShowWindow(hwnd, SW_MAXIMIZE);
            }
            "restore" => {
                let _ = ShowWindow(hwnd, SW_RESTORE);
            }
            "close" => {
                let _ = PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0));
            }
            _ => return Err(format!("Aksi jendela tidak dikenal: {action}")),
        }
    }
    Ok(format!("Jendela aktif: {a}"))
}

fn clipboard_read() -> Result<String, String> {
    use windows::Win32::System::DataExchange::{CloseClipboard, GetClipboardData, OpenClipboard};
    use windows::Win32::System::Memory::{GlobalLock, GlobalUnlock};
    const CF_UNICODETEXT: u32 = 13;
    unsafe {
        OpenClipboard(None).map_err(|e| format!("OpenClipboard: {e}"))?;
        let out = (|| {
            let handle = GetClipboardData(CF_UNICODETEXT).ok()?;
            let ptr = GlobalLock(windows::Win32::Foundation::HGLOBAL(handle.0)) as *const u16;
            if ptr.is_null() {
                return None;
            }
            let mut len = 0usize;
            while *ptr.add(len) != 0 && len < 8192 {
                len += 1;
            }
            let text = String::from_utf16_lossy(std::slice::from_raw_parts(ptr, len));
            let _ = GlobalUnlock(windows::Win32::Foundation::HGLOBAL(handle.0));
            Some(text)
        })();
        let _ = CloseClipboard();
        Ok(out.unwrap_or_default())
    }
}

fn crop_zoom_json(cx: i32, cy: i32) -> Value {
    match ocr_find_elements("") {
        Ok(items) => {
            let near: Vec<Value> = items
                .into_iter()
                .filter(|e| (e.nx - cx).abs() <= 160 && (e.ny - cy).abs() <= 160)
                .map(|e| json!({ "name": e.name, "x": e.nx, "y": e.ny }))
                .collect();
            json!({ "ok": true, "center": [cx, cy], "elements": near })
        }
        Err(err) => json!({ "ok": false, "error": err }),
    }
}

fn system_info() -> Result<String, String> {
    use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
    use windows::Win32::UI::WindowsAndMessaging::GetWindowTextW;
    let mut sps = SYSTEM_POWER_STATUS::default();
    let battery = unsafe {
        if GetSystemPowerStatus(&mut sps).is_ok() && sps.BatteryLifePercent <= 100 {
            format!("{}%", sps.BatteryLifePercent)
        } else {
            "unknown".into()
        }
    };
    let active = target_windows()
        .into_iter()
        .next()
        .map(|hwnd| {
            let mut buf = [0u16; 256];
            let len = unsafe { GetWindowTextW(hwnd, &mut buf) };
            String::from_utf16_lossy(&buf[..len as usize])
        })
        .unwrap_or_default();
    Ok(format!("Baterai: {battery} | Jendela aktif: {active}"))
}

// --- 8x8 Chess Board Calibration & Exact Square Move ---

#[derive(Clone, Copy)]
struct ChessBoard {
    x1: i32,
    y1: i32,
    x2: i32,
    y2: i32,
    white_at_bottom: bool,
}

static CHESS_BOARD: std::sync::Mutex<Option<ChessBoard>> = std::sync::Mutex::new(None);

fn chess_calibrate(x1: i32, y1: i32, x2: i32, y2: i32, white_at_bottom: bool) -> Result<String, String> {
    if x2 <= x1 + 40 || y2 <= y1 + 40 {
        return Err("Koordinat papan catur tidak valid (pastikan x1<x2 dan y1<y2).".into());
    }
    let board = ChessBoard {
        x1: x1.clamp(0, 1000),
        y1: y1.clamp(0, 1000),
        x2: x2.clamp(0, 1000),
        y2: y2.clamp(0, 1000),
        white_at_bottom,
    };
    if let Ok(mut g) = CHESS_BOARD.lock() {
        *g = Some(board);
    }
    Ok(format!(
        "Papan catur dikalibrasi: ({x1},{y1})-({x2},{y2}), white_at_bottom={white_at_bottom}."
    ))
}

fn parse_square(sq: &str, white_at_bottom: bool, b: ChessBoard) -> Result<(i32, i32), String> {
    let s = sq.trim().to_ascii_lowercase();
    let bytes = s.as_bytes();
    if bytes.len() != 2 || !(b'a'..=b'h').contains(&bytes[0]) || !(b'1'..=b'8').contains(&bytes[1]) {
        return Err(format!("Petak catur tidak valid: '{sq}' (harus a1..h8)."));
    }
    let file = (bytes[0] - b'a') as f64; // 0..7
    let rank = (bytes[1] - b'1') as f64; // 0..7
    let col = if white_at_bottom { file } else { 7.0 - file };
    let row = if white_at_bottom { 7.0 - rank } else { rank };
    let cx = b.x1 as f64 + ((col + 0.5) / 8.0) * (b.x2 - b.x1) as f64;
    let cy = b.y1 as f64 + ((row + 0.5) / 8.0) * (b.y2 - b.y1) as f64;
    Ok((cx.round() as i32, cy.round() as i32))
}

fn auto_detect_chessboard(white_at_bottom: bool) -> Option<ChessBoard> {
    use std::ffi::c_void;
    use windows::Win32::Graphics::Gdi::{
        BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BitBlt, CreateCompatibleBitmap, CreateCompatibleDC,
        DIB_RGB_COLORS, DeleteDC, DeleteObject, GetDC, GetDIBits, ReleaseDC, SRCCOPY, SelectObject,
    };
    let _dpi = ThreadDpiGuard::enter();
    let (w, h, bgra) = unsafe {
        let w = GetSystemMetrics(SM_CXSCREEN);
        let h = GetSystemMetrics(SM_CYSCREEN);
        if w <= 0 || h <= 0 {
            return None;
        }
        let sdc = GetDC(None);
        if sdc.is_invalid() {
            return None;
        }
        let mdc = CreateCompatibleDC(Some(sdc));
        let bmp = CreateCompatibleBitmap(sdc, w, h);
        let old = SelectObject(mdc, bmp.into());
        let ok = BitBlt(mdc, 0, 0, w, h, Some(sdc), 0, 0, SRCCOPY).is_ok();
        let mut bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                biHeight: -h,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bgra = vec![0u8; (w as usize) * (h as usize) * 4];
        let lines = if ok {
            GetDIBits(
                mdc,
                bmp,
                0,
                h as u32,
                Some(bgra.as_mut_ptr() as *mut c_void),
                &mut bmi,
                DIB_RGB_COLORS,
            )
        } else {
            0
        };
        SelectObject(mdc, old);
        let _ = DeleteObject(bmp.into());
        let _ = DeleteDC(mdc);
        ReleaseDC(None, sdc);
        if lines == 0 {
            return None;
        }
        (w, h, bgra)
    };

    // Column & row edge-projection detector: works for both 8x8 Chessboards and 9x9 Sudoku boards
    // even when chess pieces or digits sit inside the squares!
    if let Some([nx1, ny1, nx2, ny2]) = detect_grid_board_from_bgra(&bgra, w, h, 8) {
        let board = ChessBoard {
            x1: nx1,
            y1: ny1,
            x2: nx2,
            y2: ny2,
            white_at_bottom,
        };
        if let Ok(mut g) = CHESS_BOARD.lock() {
            *g = Some(board);
        }
        log_line(&format!("Auto-detected 8x8 chessboard: ({nx1},{ny1})-({nx2},{ny2})"));
        return Some(board);
    }
    None
}

fn detect_grid_board(grid_n: usize) -> Option<[i32; 4]> {
    use std::ffi::c_void;
    use windows::Win32::Graphics::Gdi::{
        BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BitBlt, CreateCompatibleBitmap, CreateCompatibleDC,
        DIB_RGB_COLORS, DeleteDC, DeleteObject, GetDC, GetDIBits, ReleaseDC, SRCCOPY, SelectObject,
    };
    let _dpi = ThreadDpiGuard::enter();
    let (w, h, bgra) = unsafe {
        let w = GetSystemMetrics(SM_CXSCREEN);
        let h = GetSystemMetrics(SM_CYSCREEN);
        if w <= 200 || h <= 200 {
            return None;
        }
        let sdc = GetDC(None);
        if sdc.is_invalid() {
            return None;
        }
        let mdc = CreateCompatibleDC(Some(sdc));
        let bmp = CreateCompatibleBitmap(sdc, w, h);
        let old = SelectObject(mdc, bmp.into());
        let ok = BitBlt(mdc, 0, 0, w, h, Some(sdc), 0, 0, SRCCOPY).is_ok();
        let mut bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                biHeight: -h,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bgra = vec![0u8; (w as usize) * (h as usize) * 4];
        let lines = if ok {
            GetDIBits(
                mdc,
                bmp,
                0,
                h as u32,
                Some(bgra.as_mut_ptr() as *mut c_void),
                &mut bmi,
                DIB_RGB_COLORS,
            )
        } else {
            0
        };
        SelectObject(mdc, old);
        let _ = DeleteObject(bmp.into());
        let _ = DeleteDC(mdc);
        ReleaseDC(None, sdc);
        if lines == 0 {
            return None;
        }
        (w, h, bgra)
    };
    detect_grid_board_from_bgra(&bgra, w, h, grid_n)
}

fn detect_grid_board_from_bgra(bgra: &[u8], w: i32, h: i32, grid_n: usize) -> Option<[i32; 4]> {
    let inner = grid_n.saturating_sub(1); // 7 inner lines for 8x8 chess, 8 for 9x9 sudoku
    if inner < 6 {
        return None;
    }
    // 1. Project vertical edge energy onto X (every 4th row for speed).
    let mut col_e = vec![0u32; w as usize];
    for y in (80..(h - 30)).step_by(4) {
        let row = (y * w) as usize;
        for x in 10..(w - 10) {
            let i1 = (row + x as usize) * 4;
            let i2 = i1 + 4;
            let d = (i32::from(bgra[i1]) - i32::from(bgra[i2])).abs()
                + (i32::from(bgra[i1 + 1]) - i32::from(bgra[i2 + 1])).abs()
                + (i32::from(bgra[i1 + 2]) - i32::from(bgra[i2 + 2])).abs();
            if d > 36 {
                col_e[x as usize] += 1;
            }
        }
    }
    let min_col_hits = ((h as u32) / 14).max(16);
    let mut x_peaks = Vec::new();
    for x in 12..(w - 12) {
        let v = col_e[x as usize];
        if v >= min_col_hits && v >= col_e[(x - 1) as usize] && v >= col_e[(x + 1) as usize] {
            if x_peaks.last().is_none_or(|&p: &i32| x - p > 20) {
                x_peaks.push(x);
            }
        }
    }
    let mut best_x: Option<(i32, i32, i32)> = None;
    for win in x_peaks.windows(inner) {
        let steps: Vec<i32> = win.windows(2).map(|p| p[1] - p[0]).collect();
        let avg = steps.iter().sum::<i32>() / (inner as i32 - 1);
        if (36..=150).contains(&avg) && steps.iter().all(|&s| (s - avg).abs() <= 5) {
            let x1 = (win[0] - avg).max(0);
            let x2 = (win[inner - 1] + avg).min(w);
            best_x = Some((x1, x2, avg));
            break;
        }
    }
    let (px1, px2, sq) = best_x?;

    // 2. Project horizontal edge energy onto Y strictly inside [px1..px2].
    let mut row_e = vec![0u32; h as usize];
    for y in 40..(h - 10) {
        let r1 = (y * w) as usize;
        let r2 = ((y + 1) * w) as usize;
        for x in ((px1 + 4)..(px2 - 4)).step_by(4) {
            let i1 = (r1 + x as usize) * 4;
            let i2 = (r2 + x as usize) * 4;
            let d = (i32::from(bgra[i1]) - i32::from(bgra[i2])).abs()
                + (i32::from(bgra[i1 + 1]) - i32::from(bgra[i2 + 1])).abs()
                + (i32::from(bgra[i1 + 2]) - i32::from(bgra[i2 + 2])).abs();
            if d > 36 {
                row_e[y as usize] += 1;
            }
        }
    }
    let min_row_hits = (((px2 - px1) as u32) / 14).max(16);
    let mut y_peaks = Vec::new();
    for y in 42..(h - 12) {
        let v = row_e[y as usize];
        if v >= min_row_hits && v >= row_e[(y - 1) as usize] && v >= row_e[(y + 1) as usize] {
            if y_peaks.last().is_none_or(|&p: &i32| y - p > 20) {
                y_peaks.push(y);
            }
        }
    }
    let mut best_y: Option<i32> = None;
    for win in y_peaks.windows(inner) {
        let steps: Vec<i32> = win.windows(2).map(|p| p[1] - p[0]).collect();
        if steps.iter().all(|&s| (s - sq).abs() <= 6) {
            best_y = Some((win[0] - sq).max(0));
            break;
        }
    }
    let py1 = best_y?;
    let py2 = (py1 + sq * grid_n as i32).min(h);
    let nx1 = ((f64::from(px1) / f64::from(w)) * 1000.0).round() as i32;
    let ny1 = ((f64::from(py1) / f64::from(h)) * 1000.0).round() as i32;
    let nx2 = ((f64::from(px2) / f64::from(w)) * 1000.0).round() as i32;
    let ny2 = ((f64::from(py2) / f64::from(h)) * 1000.0).round() as i32;
    log_line(&format!(
        "detect_grid_board({grid_n}x{grid_n}): ({nx1},{ny1})..({nx2},{ny2}) sq={sq}px"
    ));
    Some([nx1, ny1, nx2, ny2])
}

fn ensure_chessboard(white_at_bottom: bool) -> Result<ChessBoard, String> {
    if let Some(b) = CHESS_BOARD.lock().ok().and_then(|g| *g) {
        return Ok(b);
    }
    if get_crop().is_some() {
        // When user cropped the chessboard, the crop region itself (0..1000) is the 8x8 board!
        let b = ChessBoard {
            x1: 0,
            y1: 0,
            x2: 1000,
            y2: 1000,
            white_at_bottom,
        };
        if let Ok(mut g) = CHESS_BOARD.lock() {
            *g = Some(b);
        }
        return Ok(b);
    }
    auto_detect_chessboard(white_at_bottom).ok_or_else(|| {
        "Papan catur belum terdeteksi otomatis. Gunakan tombol Crop pada papan catur atau chess_calibrate.".into()
    })
}

fn chess_point(square: &str, white_at_bottom: bool) -> Result<String, String> {
    let board = ensure_chessboard(white_at_bottom)?;
    let (x, y) = parse_square(square, white_at_bottom, board)?;
    smooth_move_to(x, y)?;
    Ok(format!("Kursor tepat di petak {square} ({x}, {y})."))
}

fn chess_move(from: &str, to: &str) -> Result<String, String> {
    let board = ensure_chessboard(true)?;
    let (fx, fy) = parse_square(from, board.white_at_bottom, board)?;
    let (tx, ty) = parse_square(to, board.white_at_bottom, board)?;
    drag_mouse(fx, fy, tx, ty)?;
    Ok(format!("Langkah catur (drag): {from} ({fx},{fy}) -> {to} ({tx},{ty})."))
}

// --- Interactive Win32 Drag-to-Crop Overlay ---

pub fn pick_crop_region() -> Option<[i32; 4]> {
    use std::ffi::c_void;
    use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, RECT, WPARAM};
    use windows::Win32::Graphics::Gdi::{
        BeginPaint, CreateSolidBrush, DeleteObject, EndPaint, FillRect, FrameRect, HBRUSH,
        InvalidateRect, PAINTSTRUCT,
    };
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::Input::KeyboardAndMouse::SetCapture;
    use windows::Win32::UI::WindowsAndMessaging::{
        CS_HREDRAW, CS_VREDRAW, CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW,
        GetMessageW, IDC_CROSS, LWA_ALPHA, LoadCursorW, MSG, PostQuitMessage, RegisterClassW,
        SW_SHOW, SetLayeredWindowAttributes, ShowWindow, TranslateMessage, WM_DESTROY, WM_KEYDOWN,
        WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_PAINT, WM_RBUTTONDOWN, WNDCLASSW,
        WS_EX_LAYERED, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
    };
    use windows::core::w;

    #[derive(Default)]
    struct Drag {
        down: bool,
        start: (i32, i32),
        cur: (i32, i32),
        result: Option<[i32; 4]>,
    }

    unsafe extern "system" fn wnd_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        unsafe {
            let ptr = windows::Win32::UI::WindowsAndMessaging::GetWindowLongPtrW(
                hwnd,
                windows::Win32::UI::WindowsAndMessaging::GWLP_USERDATA,
            ) as *mut Drag;
            match msg {
                WM_LBUTTONDOWN if !ptr.is_null() => {
                    let st = &mut *ptr;
                    let x = (lparam.0 & 0xFFFF) as i16 as i32;
                    let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
                    st.down = true;
                    st.start = (x, y);
                    st.cur = (x, y);
                    SetCapture(hwnd);
                    let _ = InvalidateRect(Some(hwnd), None, true);
                    LRESULT(0)
                }
                WM_MOUSEMOVE if !ptr.is_null() => {
                    let st = &mut *ptr;
                    if st.down {
                        st.cur = (
                            (lparam.0 & 0xFFFF) as i16 as i32,
                            ((lparam.0 >> 16) & 0xFFFF) as i16 as i32,
                        );
                        let _ = InvalidateRect(Some(hwnd), None, true);
                    }
                    LRESULT(0)
                }
                WM_LBUTTONUP if !ptr.is_null() => {
                    let st = &mut *ptr;
                    if st.down {
                        st.down = false;
                        let x = (lparam.0 & 0xFFFF) as i16 as i32;
                        let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
                        let x1 = st.start.0.min(x);
                        let y1 = st.start.1.min(y);
                        let x2 = st.start.0.max(x);
                        let y2 = st.start.1.max(y);
                        if x2 - x1 >= 30 && y2 - y1 >= 30 {
                            st.result = Some([x1, y1, x2, y2]);
                        }
                        let _ = DestroyWindow(hwnd);
                    }
                    LRESULT(0)
                }
                WM_RBUTTONDOWN => {
                    let _ = DestroyWindow(hwnd);
                    LRESULT(0)
                }
                WM_KEYDOWN if wparam.0 == usize::from(VK_ESCAPE.0) => {
                    let _ = DestroyWindow(hwnd);
                    LRESULT(0)
                }
                WM_PAINT if !ptr.is_null() => {
                    let st = &*ptr;
                    let mut ps = PAINTSTRUCT::default();
                    let hdc = BeginPaint(hwnd, &mut ps);
                    let bg = CreateSolidBrush(COLORREF(0x0000_0000));
                    let _ = FillRect(hdc, &ps.rcPaint, bg);
                    let _ = DeleteObject(bg.into());
                    if st.down {
                        let r = RECT {
                            left: st.start.0.min(st.cur.0),
                            top: st.start.1.min(st.cur.1),
                            right: st.start.0.max(st.cur.0),
                            bottom: st.start.1.max(st.cur.1),
                        };
                        let sel = CreateSolidBrush(COLORREF(0x00F8_BD38));
                        let _ = FillRect(hdc, &r, sel);
                        let _ = DeleteObject(sel.into());
                        let border = CreateSolidBrush(COLORREF(0x00FF_FFFF));
                        let _ = FrameRect(hdc, &r, HBRUSH(border.0));
                        let _ = DeleteObject(border.into());
                    }
                    let _ = EndPaint(hwnd, &ps);
                    LRESULT(0)
                }
                WM_DESTROY => {
                    PostQuitMessage(0);
                    LRESULT(0)
                }
                _ => DefWindowProcW(hwnd, msg, wparam, lparam),
            }
        }
    }

    let _dpi = ThreadDpiGuard::enter();
    unsafe {
        let hinst = GetModuleHandleW(None).ok()?;
        let cls_name = w!("IsleCropOverlay");
        let wc = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(wnd_proc),
            hInstance: hinst.into(),
            hCursor: LoadCursorW(None, IDC_CROSS).unwrap_or_default(),
            lpszClassName: cls_name,
            ..Default::default()
        };
        let _ = RegisterClassW(&wc);
        let sw = GetSystemMetrics(SM_CXSCREEN).max(1);
        let sh = GetSystemMetrics(SM_CYSCREEN).max(1);
        let mut drag = Box::new(Drag::default());
        let hwnd = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_LAYERED | WS_EX_TOOLWINDOW,
            cls_name,
            w!(""),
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
        .ok()?;
        windows::Win32::UI::WindowsAndMessaging::SetWindowLongPtrW(
            hwnd,
            windows::Win32::UI::WindowsAndMessaging::GWLP_USERDATA,
            (&mut *drag as *mut Drag) as isize,
        );
        let _ = SetLayeredWindowAttributes(hwnd, COLORREF(0), 95, LWA_ALPHA);
        let _ = ShowWindow(hwnd, SW_SHOW);
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        let _ = c_void::from; // keep import clean if needed
        drag.result
    }
}

// --- Set-of-Mark (SoM) & Event-Driven Frame Diff ---

#[derive(Clone)]
pub(super) struct SomMark {
    pub id: usize,
    pub name: String,
    pub kind: &'static str,
    pub nx: i32,
    pub ny: i32,
}

pub(super) fn frame_hash() -> u64 {
    use std::ffi::c_void;
    use windows::Win32::Graphics::Gdi::{
        BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BitBlt, CreateCompatibleBitmap, CreateCompatibleDC,
        DIB_RGB_COLORS, DeleteDC, DeleteObject, GetDC, GetDIBits, HALFTONE, ReleaseDC, SRCCOPY,
        SelectObject, SetStretchBltMode, StretchBlt,
    };
    let _dpi = ThreadDpiGuard::enter();
    unsafe {
        let (sx, sy, sw, sh) = if let Some([x1, y1, x2, y2]) = get_crop() {
            (x1, y1, (x2 - x1).max(32), (y2 - y1).max(32))
        } else {
            (
                0,
                0,
                GetSystemMetrics(SM_CXSCREEN),
                GetSystemMetrics(SM_CYSCREEN),
            )
        };
        if sw <= 0 || sh <= 0 {
            return 0;
        }
        let dw = 64i32;
        let dh = 36i32;
        let sdc = GetDC(None);
        if sdc.is_invalid() {
            return 0;
        }
        let mdc = CreateCompatibleDC(Some(sdc));
        let bmp = CreateCompatibleBitmap(sdc, dw, dh);
        let old = SelectObject(mdc, bmp.into());
        let _ = SetStretchBltMode(mdc, HALFTONE);
        let _ = StretchBlt(mdc, 0, 0, dw, dh, Some(sdc), sx, sy, sw, sh, SRCCOPY);
        let mut bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: dw,
                biHeight: -dh,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bgra = vec![0u8; (dw * dh * 4) as usize];
        let _ = GetDIBits(
            mdc,
            bmp,
            0,
            dh as u32,
            Some(bgra.as_mut_ptr() as *mut c_void),
            &mut bmi,
            DIB_RGB_COLORS,
        );
        SelectObject(mdc, old);
        let _ = DeleteObject(bmp.into());
        let _ = DeleteDC(mdc);
        ReleaseDC(None, sdc);
        let mut h = 0xcbf2_9ce4_8422_2325u64;
        for &b in bgra.iter().step_by(3) {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x1000_0000_01b3);
        }
        h
    }
}

pub(super) fn capture_som_jpeg_and_marks() -> Result<(String, Vec<SomMark>), String> {
    use std::ffi::c_void;
    use windows::Win32::Graphics::Gdi::{
        BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleBitmap, CreateCompatibleDC,
        DIB_RGB_COLORS, DeleteDC, DeleteObject, GetDC, GetDIBits, HALFTONE, ReleaseDC, SRCCOPY,
        SelectObject, SetStretchBltMode, StretchBlt,
    };
    use windows::Win32::Graphics::Imaging::{CLSID_WICImagingFactory, IWICImagingFactory};
    use windows::Win32::System::Com::{
        CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx,
        CoUninitialize,
    };

    let _dpi = ThreadDpiGuard::enter();
    let (dw, dh, mut bgra) = unsafe {
        let (sx, sy, sw, sh) = if let Some([x1, y1, x2, y2]) = get_crop() {
            (x1, y1, (x2 - x1).max(32), (y2 - y1).max(32))
        } else {
            (
                0,
                0,
                GetSystemMetrics(SM_CXSCREEN),
                GetSystemMetrics(SM_CYSCREEN),
            )
        };
        if sw <= 0 || sh <= 0 {
            return Err("Resolusi layar tidak valid.".into());
        }
        let dw = sw.min(1280);
        let dh = ((sh as i64 * dw as i64) / sw as i64).max(1) as i32;
        let sdc = GetDC(None);
        if sdc.is_invalid() {
            return Err("GetDC gagal.".into());
        }
        let mdc = CreateCompatibleDC(Some(sdc));
        let bmp = CreateCompatibleBitmap(sdc, dw, dh);
        let old = SelectObject(mdc, bmp.into());
        let _ = SetStretchBltMode(mdc, HALFTONE);
        let _ = StretchBlt(mdc, 0, 0, dw, dh, Some(sdc), sx, sy, sw, sh, SRCCOPY);
        let mut bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: dw,
                biHeight: -dh,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bgra = vec![0u8; (dw as usize) * (dh as usize) * 4];
        let lines = GetDIBits(
            mdc,
            bmp,
            0,
            dh as u32,
            Some(bgra.as_mut_ptr() as *mut c_void),
            &mut bmi,
            DIB_RGB_COLORS,
        );
        SelectObject(mdc, old);
        let _ = DeleteObject(bmp.into());
        let _ = DeleteDC(mdc);
        ReleaseDC(None, sdc);
        if lines == 0 {
            return Err("Capture SoM gagal.".into());
        }
        (dw, dh, bgra)
    };

    // Collect UIA elements (fast 500ms native filter) + OCR fallback if few UIA elements.
    let mut raw = collect_uia_elements("").unwrap_or_default();
    if raw.len() < 8 {
        if let Ok(ocr) = ocr_find_elements("") {
            raw.extend(ocr);
        }
    }
    let mut marks = Vec::new();
    for (idx, el) in raw.into_iter().take(45).enumerate() {
        let id = idx + 1;
        // Draw numbered yellow-black badge on the image at (nx, ny).
        let px = ((el.nx as i64 * dw as i64) / 1000).clamp(0, dw as i64 - 1) as i32;
        let py = ((el.ny as i64 * dh as i64) / 1000).clamp(0, dh as i64 - 1) as i32;
        let digits = id.to_string();
        let bw = (digits.len() as i32 * 8) + 6;
        let bh = 14;
        for yy in (py - bh / 2).max(0)..(py + bh / 2).min(dh) {
            for xx in (px - bw / 2).max(0)..(px + bw / 2).min(dw) {
                let i = ((yy * dw + xx) * 4) as usize;
                bgra[i] = 20;
                bgra[i + 1] = 20;
                bgra[i + 2] = 20;
                bgra[i + 3] = 255;
            }
        }
        for (ci, ch) in digits.bytes().enumerate() {
            if let Some(d) = (ch as char).to_digit(10) {
                draw_digit(&mut bgra, dw, dh, d as u8, px - bw / 2 + 3 + ci as i32 * 8, py - 5);
            }
        }
        marks.push(SomMark {
            id,
            name: el.name,
            kind: el.kind,
            nx: el.nx,
            ny: el.ny,
        });
    }

    draw_grid_bgra(&mut bgra, dw, dh);
    draw_crosshair_bgra(&mut bgra, dw, dh);

    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }
    let factory: IWICImagingFactory = unsafe {
        CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)
            .map_err(|e| format!("WIC init: {e}"))?
    };
    let jpeg = super::live::encode_bgra_jpeg_pub(&factory, dw as u32, dh as u32, &bgra)
        .ok_or_else(|| "Encode SoM JPEG gagal.".to_string())?;
    unsafe {
        CoUninitialize();
    }
    Ok((super::live::b64_encode_pub(&jpeg), marks))
}

pub(super) fn click_som_mark(id: usize, marks: &[SomMark], double_click: bool) -> Value {
    let Some(m) = marks.iter().find(|m| m.id == id) else {
        return json!({ "ok": false, "error": format!("Mark [{id}] tidak ditemukan.") });
    };
    match mouse_click(m.nx, m.ny, "left", double_click) {
        Ok(_) => json!({ "ok": true, "message": format!("Klik mark [{id}] '{}' di ({},{})", m.name, m.nx, m.ny) }),
        Err(e) => json!({ "ok": false, "error": e }),
    }
}

// --- Windows UI Automation (exact element bounding-box coordinates) ---

#[derive(Clone)]
struct UiaElement {
    name: String,
    kind: &'static str,
    nx: i32,
    ny: i32,
    nx1: i32,
    ny1: i32,
    nx2: i32,
    ny2: i32,
    area: i64,
}

fn control_type_label(ct: u32) -> Option<&'static str> {
    Some(match ct {
        50000 => "Button",
        50002 => "CheckBox",
        50003 => "ComboBox",
        50004 => "Edit",
        50005 => "Hyperlink",
        50006 => "Image",
        50007 => "ListItem",
        50011 => "MenuItem",
        50013 => "RadioButton",
        50018 => "Tab",
        50019 => "TabItem",
        50020 => "Text",
        50021 => "ToolBar",
        50024 => "TreeItem",
        50025 => "Custom",
        50026 => "Group",
        50033 => "SplitButton",
        _ => return None,
    })
}

fn target_windows() -> Vec<windows::Win32::Foundation::HWND> {
    use windows::Win32::Foundation::{HWND, LPARAM};
    use windows_core::BOOL;
    use windows::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetClassNameW, GetWindowTextLengthW, GetWindowThreadProcessId, IsIconic,
        IsWindowVisible,
    };

    unsafe extern "system" fn enum_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
        unsafe {
            if !IsWindowVisible(hwnd).as_bool() || IsIconic(hwnd).as_bool() {
                return BOOL(1);
            }
            let mut pid = 0u32;
            let _ = GetWindowThreadProcessId(hwnd, Some(&mut pid));
            if pid == std::process::id() {
                return BOOL(1);
            }
            let mut cls = [0u16; 64];
            let len = GetClassNameW(hwnd, &mut cls);
            let class_name = String::from_utf16_lossy(&cls[..len as usize]);
            if class_name.starts_with("Isle")
                || class_name.starts_with("Livi")
                || class_name == "Shell_TrayWnd"
                || class_name == "Progman"
                || class_name == "WorkerW"
            {
                return BOOL(1);
            }
            if GetWindowTextLengthW(hwnd) == 0 {
                return BOOL(1);
            }
            let list = &mut *(lparam.0 as *mut Vec<HWND>);
            list.push(hwnd);
            BOOL(1)
        }
    }

    let mut list: Vec<HWND> = Vec::new();
    unsafe {
        let _ = EnumWindows(Some(enum_proc), LPARAM(&mut list as *mut _ as isize));
    }
    list
}

fn collect_uia_elements(query: &str) -> Result<Vec<UiaElement>, String> {
    use windows::Win32::System::Com::{
        CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx,
        CoUninitialize,
    };
    use windows::Win32::System::Variant::VARIANT;
    use windows::Win32::UI::Accessibility::{
        CUIAutomation, IUIAutomation, TreeScope_Descendants, UIA_IsControlElementPropertyId,
        UIA_IsOffscreenPropertyId,
    };

    let _dpi = ThreadDpiGuard::enter();
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let res = (|| -> Result<Vec<UiaElement>, String> {
            let uia: IUIAutomation =
                CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER)
                    .map_err(|e| format!("UIA init failed: {e}"))?;
            // Native COM-level filter: only visible control elements, skipping empty wrapper panes.
            let cond = match (
                uia.CreatePropertyCondition(UIA_IsControlElementPropertyId, &VARIANT::from(true)),
                uia.CreatePropertyCondition(UIA_IsOffscreenPropertyId, &VARIANT::from(false)),
            ) {
                (Ok(c1), Ok(c2)) => uia.CreateAndCondition(&c1, &c2).unwrap_or(c1),
                _ => uia
                    .CreateTrueCondition()
                    .map_err(|e| format!("UIA cond failed: {e}"))?,
            };
            let sw = GetSystemMetrics(SM_CXSCREEN).max(1) as f64;
            let sh = GetSystemMetrics(SM_CYSCREEN).max(1) as f64;
            let q = query.trim().to_ascii_lowercase();
            let mut out = Vec::new();
            let deadline = std::time::Instant::now() + std::time::Duration::from_millis(500);

            // Search only the frontmost visible non-Isle window so we never waste time or click hidden background windows.
            for hwnd in target_windows().into_iter().take(1) {
                let Ok(root) = uia.ElementFromHandle(hwnd) else {
                    continue;
                };
                let Ok(arr) = root.FindAll(TreeScope_Descendants, &cond) else {
                    continue;
                };
                let max_scan = if q.is_empty() { 1500 } else { 4000 };
                let len = arr.Length().unwrap_or(0).min(max_scan);
                for i in 0..len {
                    if i % 64 == 0 && std::time::Instant::now() >= deadline {
                        break;
                    }
                    let Ok(el) = arr.GetElement(i) else { continue };
                    if el.CurrentIsOffscreen().map(|b| b.as_bool()).unwrap_or(false) {
                        continue;
                    }
                    let ct = el.CurrentControlType().map(|c| c.0 as u32).unwrap_or(0);
                    let Some(kind) = control_type_label(ct) else {
                        continue;
                    };
                    let name = el
                        .CurrentName()
                        .map(|b| String::from_utf16_lossy(&b))
                        .unwrap_or_default();
                    let name = name.trim().to_owned();
                    if name.is_empty() {
                        continue;
                    }
                    if !q.is_empty() && !name.to_ascii_lowercase().contains(&q) {
                        continue;
                    }
                    let Ok(rect) = el.CurrentBoundingRectangle() else {
                        continue;
                    };
                    let w = rect.right - rect.left;
                    let h = rect.bottom - rect.top;
                    if w <= 2 || h <= 2 {
                        continue;
                    }
                    let area = i64::from(w) * i64::from(h);
                    // Skip giant container panes covering > 60% of the screen.
                    if area > ((sw * sh * 0.6) as i64) {
                        continue;
                    }
                    let cx = (rect.left + rect.right) as f64 / 2.0;
                    let cy = (rect.top + rect.bottom) as f64 / 2.0;
                    let nx = ((cx / sw) * 1000.0).round() as i32;
                    let ny = ((cy / sh) * 1000.0).round() as i32;
                    let nx1 = ((rect.left as f64 / sw) * 1000.0).floor() as i32;
                    let ny1 = ((rect.top as f64 / sh) * 1000.0).floor() as i32;
                    let nx2 = ((rect.right as f64 / sw) * 1000.0).ceil() as i32;
                    let ny2 = ((rect.bottom as f64 / sh) * 1000.0).ceil() as i32;
                    if (0..=1000).contains(&nx) && (0..=1000).contains(&ny) {
                        out.push(UiaElement {
                            name,
                            kind,
                            nx,
                            ny,
                            nx1: nx1.clamp(0, 1000),
                            ny1: ny1.clamp(0, 1000),
                            nx2: nx2.clamp(0, 1000),
                            ny2: ny2.clamp(0, 1000),
                            area,
                        });
                        if out.len() >= 120 {
                            break;
                        }
                    }
                }
                if !out.is_empty() && !q.is_empty() {
                    break;
                }
                if out.len() >= 120 {
                    break;
                }
            }
            Ok(out)
        })();
        CoUninitialize();
        res
    }
}

fn uia_elements_json(query: &str) -> Value {
    match collect_uia_elements(query) {
        Ok(items) => {
            let list: Vec<Value> = items
                .into_iter()
                .map(|e| {
                    json!({
                        "name": e.name,
                        "type": e.kind,
                        "x": e.nx,
                        "y": e.ny,
                        "x1": e.nx1,
                        "y1": e.ny1,
                        "x2": e.nx2,
                        "y2": e.ny2
                    })
                })
                .collect();
            json!({ "ok": true, "elements": list })
        }
        Err(err) => json!({ "ok": false, "error": err }),
    }
}

fn clean_query(raw: &str) -> String {
    raw.chars()
        .map(|c| if c.is_alphanumeric() || c.is_whitespace() { c } else { ' ' })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_ascii_lowercase()
}

fn levenshtein(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    if a.is_empty() {
        return b.len();
    }
    if b.is_empty() {
        return a.len();
    }
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    let mut curr = vec![0usize; b.len() + 1];
    for (i, &ca) in a.iter().enumerate() {
        curr[0] = i + 1;
        for (j, &cb) in b.iter().enumerate() {
            let cost = usize::from(ca != cb);
            curr[j + 1] = (prev[j + 1] + 1).min(curr[j] + 1).min(prev[j] + cost);
        }
        std::mem::swap(&mut prev, &mut curr);
    }
    prev[b.len()]
}

fn score_element_against_tokens(name: &str, full_q: &str, tokens: &[String]) -> Option<(usize, usize, usize)> {
    let name_lc = clean_query(name);
    if name_lc.is_empty() {
        return None;
    }
    // Penalize secondary/overflow controls ("more actions", "rename", "delete") unless user asked for them.
    let secondary_words = ["more actions", "rename", "delete", "remove", "settings", "edit"];
    let secondary_penalty = usize::from(
        secondary_words
            .iter()
            .any(|w| name_lc.contains(w) && !full_q.contains(w)),
    );

    if name_lc == full_q {
        return Some((0, secondary_penalty, 0));
    }
    if name_lc.contains(full_q) {
        return Some((0, secondary_penalty, 1));
    }

    let words: Vec<&str> = name_lc.split_whitespace().collect();
    let mut matched = 0usize;
    let mut total_dist = 0usize;

    for tok in tokens {
        if words.iter().any(|w| *w == tok.as_str()) {
            matched += 1;
            continue;
        }
        if name_lc.contains(tok.as_str()) {
            matched += 1;
            total_dist += 1;
            continue;
        }
        if tok.len() >= 4 {
            let max_dist = if tok.len() >= 6 { 2 } else { 1 };
            let mut best_d: Option<usize> = None;
            for w in &words {
                if w.len() < 3 || w.len().abs_diff(tok.len()) > max_dist {
                    continue;
                }
                let d = levenshtein(w, tok);
                if d <= max_dist {
                    best_d = Some(best_d.map_or(d, |b| b.min(d)));
                }
            }
            if let Some(d) = best_d {
                matched += 1;
                total_dist += 1 + d;
            }
        }
    }

    if matched == 0 {
        return None;
    }
    // Lower tuple is better: fewer unmatched tokens first, then no secondary penalty, then smaller edit distance.
    let unmatched = tokens.len().saturating_sub(matched);
    Some((unmatched, secondary_penalty, total_dist + 2))
}

fn find_best_element(target: &str) -> Result<UiaElement, String> {
    let cleaned = clean_query(target);
    let target_lc = if cleaned.is_empty() {
        target.trim().to_ascii_lowercase()
    } else {
        cleaned
    };
    if target_lc.is_empty() {
        return Err("Nama elemen tidak boleh kosong.".into());
    }
    let full_q = match target_lc.as_str() {
        "silang" | "tutup" | "x" | "close" => "close".to_owned(),
        "minimize" | "perkecil" => "minimize".to_owned(),
        "maximize" | "perbesar" => "maximize".to_owned(),
        _ => target_lc.clone(),
    };
    let mut tokens: Vec<String> = full_q
        .split_whitespace()
        .filter(|t| t.len() >= 3)
        .map(str::to_owned)
        .collect();
    if tokens.is_empty() {
        tokens.push(full_q.clone());
    }
    // Expand common UI/icon synonyms (Instagram/YouTube/Windows apps) so voice queries hit UIA accurately.
    let mut extra_aliases: Vec<&'static str> = Vec::new();
    for tok in &tokens {
        match tok.as_str() {
            "speaker" | "mute" | "unmute" | "suara" | "volume" | "audio" => {
                extra_aliases.extend(["audio", "mute", "unmute", "sound"]);
            }
            "like" | "suka" | "hati" | "love" => {
                extra_aliases.extend(["like", "unlike", "suka"]);
            }
            "comment" | "komentar" | "komen" => {
                extra_aliases.extend(["comment", "komentar"]);
            }
            "share" | "bagikan" | "kirim" => {
                extra_aliases.extend(["share", "send", "bagikan"]);
            }
            "save" | "simpan" | "bookmark" => {
                extra_aliases.extend(["save", "bookmark", "simpan"]);
            }
            "search" | "cari" => {
                extra_aliases.extend(["search", "cari"]);
            }
            "play" | "pause" | "putar" | "jeda" => {
                extra_aliases.extend(["play", "pause"]);
            }
            _ => {}
        }
    }
    // Build synonym token sets so matching ANY synonym counts as a full match.
    let mut token_groups: Vec<Vec<String>> = vec![tokens.clone()];
    for alias in extra_aliases {
        let a = alias.to_owned();
        if !tokens.iter().any(|t| t == &a) {
            token_groups.push(vec![a]);
        }
    }

    // Score ALL visible UIA elements jointly (exact + fuzzy + synonyms across all tokens).
    let all_uia = collect_uia_elements("").unwrap_or_default();
    let mut scored_uia: Vec<((usize, usize, usize), i64, UiaElement)> = all_uia
        .iter()
        .filter_map(|e| {
            token_groups
                .iter()
                .filter_map(|grp| score_element_against_tokens(&e.name, &full_q, grp))
                .min()
                .map(|s| (s, e.area, e.clone()))
        })
        .collect();
    scored_uia.sort_by_key(|(s, area, _)| (*s, *area));
    if let Some((score, _, hit)) = scored_uia.into_iter().next() {
        log_line(&format!(
            "UIA scored {score:?} matched '{}' ({}) for '{target}' at ({}, {}) box=({},{})..({},{}) area={}",
            hit.name, hit.kind, hit.nx, hit.ny, hit.nx1, hit.ny1, hit.nx2, hit.ny2, hit.area
        ));
        return Ok(hit);
    }

    // Fallback to Windows OCR with the same multi-token fuzzy scoring.
    let all_ocr = ocr_find_elements("").unwrap_or_default();
    let mut scored_ocr: Vec<((usize, usize, usize), i64, UiaElement)> = all_ocr
        .iter()
        .filter_map(|e| {
            token_groups
                .iter()
                .filter_map(|grp| score_element_against_tokens(&e.name, &full_q, grp))
                .min()
                .map(|s| (s, e.area, e.clone()))
        })
        .collect();
    scored_ocr.sort_by_key(|(s, area, _)| (*s, *area));
    if let Some((score, _, hit)) = scored_ocr.into_iter().next() {
        log_line(&format!(
            "OCR scored {score:?} matched '{}' ({}) for '{target}' at ({}, {}) box=({},{})..({},{})",
            hit.name, hit.kind, hit.nx, hit.ny, hit.nx1, hit.ny1, hit.nx2, hit.ny2
        ));
        return Ok(hit);
    }

    let uia_hints = all_uia
        .into_iter()
        .take(15)
        .map(|e| format!("'{}'({})@({},{})", e.name, e.kind, e.nx, e.ny))
        .collect::<Vec<_>>()
        .join(", ");
    let ocr_hints = all_ocr
        .into_iter()
        .take(12)
        .map(|e| format!("{}@({},{})", e.name, e.nx, e.ny))
        .collect::<Vec<_>>()
        .join(", ");
    Err(format!(
        "Elemen '{target}' tidak ditemukan. Tombol UIA: [{uia_hints}] | Teks OCR: [{ocr_hints}]"
    ))
}

fn list_tabs_json() -> Value {
    let tabs: Vec<UiaElement> = collect_uia_elements("")
        .unwrap_or_default()
        .into_iter()
        .filter(|e| e.kind == "TabItem" && !e.name.trim().is_empty())
        .collect();
    let names: Vec<String> = tabs.iter().map(|t| t.name.clone()).collect();
    log_line(&format!("list_tabs found {} tabs: {:?}", names.len(), names));
    json!({
        "ok": true,
        "count": names.len(),
        "tabs": names
    })
}

fn close_tab(name: &str) -> Result<String, String> {
    let target = name.trim();
    if !target.is_empty() {
        let _ = switch_tab(target)?;
        std::thread::sleep(std::time::Duration::from_millis(120));
    }
    ensure_non_isle_focus();
    key_combo("ctrl+w")?;
    if target.is_empty() {
        Ok("Menutup tab browser yang aktif (Ctrl+W).".into())
    } else {
        Ok(format!("Menutup tab '{target}' (Ctrl+W)."))
    }
}

fn switch_tab(name: &str) -> Result<String, String> {
    let q = name.trim().to_ascii_lowercase();
    if q.is_empty() {
        return Err("Nama tab tidak boleh kosong.".into());
    }
    match q.as_str() {
        "next" | "berikutnya" | "kanan" => {
            key_combo("ctrl+tab")?;
            return Ok("Berpindah ke tab berikutnya.".into());
        }
        "prev" | "previous" | "sebelumnya" | "kiri" => {
            key_combo("ctrl+shift+tab")?;
            return Ok("Berpindah ke tab sebelumnya.".into());
        }
        "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" => {
            key_combo(&format!("ctrl+{q}"))?;
            return Ok(format!("Berpindah ke tab nomor {q}."));
        }
        _ => {}
    }
    // Cari TabItem pada jendela browser aktif via Windows UIA.
    let tabs: Vec<UiaElement> = collect_uia_elements(&q)
        .unwrap_or_default()
        .into_iter()
        .filter(|e| e.kind == "TabItem" || e.kind == "Tab")
        .collect();
    if let Some(tab) = tabs.first() {
        log_line(&format!(
            "switch_tab matched TabItem '{}' at ({}, {})",
            tab.name, tab.nx, tab.ny
        ));
        mouse_click(tab.nx, tab.ny, "left", false)?;
        return Ok(format!("Berpindah ke tab '{}'.", tab.name));
    }
    // Fallback ke pencarian elemen standar (termasuk OCR di strip tab atas).
    uia_click_element(name, false)
}

fn uia_click_element(target: &str, double_click: bool) -> Result<String, String> {
    let found = find_best_element(target)?;
    mouse_click(found.nx, found.ny, "left", double_click)?;
    Ok(format!(
        "Klik eksak elemen '{}' ({}) di ({}, {}).",
        found.name, found.kind, found.nx, found.ny
    ))
}
