// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 zickrian

use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleBitmap, CreateCompatibleDC,
    DIB_RGB_COLORS, DeleteDC, DeleteObject, GetDC, GetDIBits, HALFTONE, ReleaseDC, SRCCOPY,
    SelectObject, SetStretchBltMode, StretchBlt,
};
use windows::Win32::Graphics::Imaging::{
    CLSID_WICImagingFactory, GUID_ContainerFormatJpeg, GUID_WICPixelFormat24bppBGR,
    GUID_WICPixelFormat32bppBGRA, IWICImagingFactory, WICBitmapEncoderNoCache,
};
use windows::Win32::Media::Audio::{
    CALLBACK_NULL, HWAVEIN, HWAVEOUT, WAVE_FORMAT_PCM, WAVE_MAPPER, WAVEFORMATEX, WAVEHDR,
    WHDR_DONE, waveInAddBuffer, waveInClose, waveInOpen, waveInPrepareHeader, waveInReset,
    waveInStart, waveInStop, waveInUnprepareHeader, waveOutClose, waveOutOpen,
    waveOutPrepareHeader, waveOutReset, waveOutUnprepareHeader, waveOutWrite,
};
use windows::Win32::Media::MediaFoundation::{
    IMFActivate, IMFMediaBuffer, IMFSample, IMFSourceReader, MF_API_VERSION,
    MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE, MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_GUID,
    MF_MT_FRAME_SIZE, MF_MT_MAJOR_TYPE, MF_MT_SUBTYPE, MF_SOURCE_READER_FIRST_VIDEO_STREAM,
    MF_VERSION, MFCreateAttributes, MFCreateMediaType, MFCreateSourceReaderFromMediaSource,
    MFEnumDeviceSources, MFMediaType_Video, MFShutdown, MFStartup, MFVideoFormat_RGB32,
    MFVideoFormat_YUY2,
};
use windows::Win32::Networking::WinHttp::{
    WINHTTP_ACCESS_TYPE_DEFAULT_PROXY, WINHTTP_FLAG_SECURE, WINHTTP_OPTION_UPGRADE_TO_WEB_SOCKET,
    WINHTTP_WEB_SOCKET_BINARY_FRAGMENT_BUFFER_TYPE, WINHTTP_WEB_SOCKET_BINARY_MESSAGE_BUFFER_TYPE,
    WINHTTP_WEB_SOCKET_CLOSE_BUFFER_TYPE, WINHTTP_WEB_SOCKET_UTF8_FRAGMENT_BUFFER_TYPE,
    WINHTTP_WEB_SOCKET_UTF8_MESSAGE_BUFFER_TYPE, WinHttpCloseHandle, WinHttpConnect, WinHttpOpen,
    WinHttpOpenRequest, WinHttpReceiveResponse, WinHttpSendRequest, WinHttpSetOption,
    WinHttpWebSocketClose, WinHttpWebSocketCompleteUpgrade, WinHttpWebSocketReceive,
    WinHttpWebSocketSend,
};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree,
    CoUninitialize, STATFLAG_NONAME,
};
use windows::Win32::System::Com::StructuredStorage::CreateStreamOnHGlobal;
use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, PostMessageW, SM_CXSCREEN, SM_CYSCREEN};
use windows::core::{HSTRING, PCWSTR};

use super::qwen::{Turn, env_key};

const VOICE_MODEL: &str = "models/gemini-2.5-flash-native-audio-preview-09-2025";
const VIDEO_MODEL: &str = "models/gemini-4-live";
const VOICE_PRESET: &str = "Zephyr";

const LIVI_PROMPT: &str = "You are Livi, a smart, responsive, and cheerful personal AI assistant. \
Always speak and reply in the exact same language the user speaks (e.g. English, Indonesian, etc.) in a warm, natural, concise style.";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mode {
    #[default]
    Text,
    Mic,
    Video,
    Desk,
}

pub enum Event {
    Connected,
    Status(String),
    UserTranscript(String),
    ModelTranscript(String),
    TurnDone,
    Error(String),
    Closed,
}

#[derive(Default)]
pub struct LiveLevels {
    mic: AtomicU32,
    ai: AtomicU32,
}

impl LiveLevels {
    pub fn set_mic(&self, v: f32) {
        self.mic.store(v.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
    }
    pub fn set_ai(&self, v: f32) {
        self.ai.store(v.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
    }
    pub fn mic(&self) -> f32 {
        f32::from_bits(self.mic.load(Ordering::Relaxed))
    }
    pub fn ai(&self) -> f32 {
        f32::from_bits(self.ai.load(Ordering::Relaxed))
    }
}

fn pcm16_rms(bytes: &[u8]) -> f32 {
    if bytes.len() < 2 {
        return 0.0;
    }
    let mut sum = 0.0f64;
    let mut count = 0usize;
    for chunk in bytes.chunks_exact(2) {
        let s = i16::from_le_bytes([chunk[0], chunk[1]]) as f64 / 32768.0;
        sum += s * s;
        count += 1;
    }
    if count == 0 {
        return 0.0;
    }
    let rms = (sum / count as f64).sqrt() as f32;
    (rms * 4.5).clamp(0.0, 1.0)
}

pub type LiveFrame = Arc<Mutex<Option<(u32, u32, Vec<u8>)>>>;

pub struct Session {
    stop: Arc<AtomicBool>,
    cam_index: Arc<AtomicUsize>,
    cam_reload: Arc<AtomicBool>,
    auto_loop: Arc<AtomicBool>,
}

impl Session {
    pub fn start(
        hwnd: HWND,
        message: u32,
        history: Vec<Turn>,
        mode: Mode,
        events: Arc<Mutex<Vec<Event>>>,
        levels: Arc<LiveLevels>,
        frame: LiveFrame,
        auto_loop_init: bool,
    ) -> Result<Self, String> {
        let key = env_key("GEMINI_API_KEY");
        if key.is_empty() {
            return Err("GEMINI_API_KEY belum ada di .env.".into());
        }
        let stop = Arc::new(AtomicBool::new(false));
        let cam_index = Arc::new(AtomicUsize::new(0));
        let cam_reload = Arc::new(AtomicBool::new(false));
        let auto_loop = Arc::new(AtomicBool::new(auto_loop_init));
        let stop_flag = stop.clone();
        let cam_idx_thread = cam_index.clone();
        let cam_rel_thread = cam_reload.clone();
        let auto_loop_thread = auto_loop.clone();
        let hwnd_raw = hwnd.0 as isize;
        std::thread::spawn(move || {
            let push = |ev: Event| {
                if let Ok(mut list) = events.lock() {
                    list.push(ev);
                }
                unsafe {
                    let _ = PostMessageW(Some(HWND(hwnd_raw as *mut c_void)), message, WPARAM(10), LPARAM(0));
                }
            };
            if let Err(err) = run_session(
                &stop_flag,
                &key,
                &history,
                mode,
                &levels,
                &frame,
                &cam_idx_thread,
                &cam_rel_thread,
                &auto_loop_thread,
                &push,
            ) {
                push(Event::Error(err));
            }
            levels.set_mic(0.0);
            levels.set_ai(0.0);
            if let Ok(mut f) = frame.lock() {
                *f = None;
            }
            push(Event::Closed);
        });
        Ok(Self {
            stop,
            cam_index,
            cam_reload,
            auto_loop,
        })
    }

    pub fn set_auto_loop(&self, on: bool) {
        self.auto_loop.store(on, Ordering::Relaxed);
    }

    pub fn cycle_camera(&self) {
        self.cam_index.fetch_add(1, Ordering::Relaxed);
        self.cam_reload.store(true, Ordering::Relaxed);
    }

    pub fn stop(&self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        self.stop();
    }
}

fn run_session(
    stop: &AtomicBool,
    api_key: &str,
    history: &[Turn],
    mode: Mode,
    levels: &Arc<LiveLevels>,
    frame: &LiveFrame,
    cam_index: &Arc<AtomicUsize>,
    cam_reload: &Arc<AtomicBool>,
    auto_loop: &Arc<AtomicBool>,
    push: &impl Fn(Event),
) -> Result<(), String> {
    let is_desk = mode == Mode::Desk;
    let is_video = mode == Mode::Video;
    let use_gemini4 = is_video || is_desk;
    let model = if use_gemini4 { VIDEO_MODEL } else { VOICE_MODEL };
    let model_short = if use_gemini4 { "gemini-4-live" } else { "gemini-2.5-flash" };

    push(Event::Status(format!("Connecting \u{2022} {model_short}\u{2026}")));

    let ws = WinHttpWs::connect(
        "generativelanguage.googleapis.com",
        &format!(
            "/ws/google.ai.generativelanguage.v1alpha.GenerativeService.BidiGenerateContent?key={api_key}"
        ),
    )?;
    let ws = Arc::new(ws);

    let mut sys = LIVI_PROMPT.to_owned();
    if is_desk {
        sys.push_str(
            "\n\nDesk Dual-Model mode is active (Voice = gemini-4-live, Planner = gemini-3.5-flash-lite + Set-of-Mark). MANDATORY RULES: \
            1) NEVER write or speak function calls as plain text! \
            2) NEVER guess raw pixel coordinates (`screen_click(x,y)` or `screen_highlight(x1..y2)`)! For ALL clicks, highlights, points, or explanations on buttons, text, or icons (Like, Speaker/Mute, Comment, Share, Search, Profile, Chat), ALWAYS call `screen_click_element(name)`, `screen_highlight_element(name)`, `screen_point_element(name)`, or `screen_explain_element(name, title, explanation)`! \
            3) For complex multi-step tasks, delegate to `desk_plan(goal)`. \
            4) For browser tabs: ALWAYS use `list_tabs()` to count/list open tabs, `switch_tab(name)` to switch to an existing tab, and `close_tab(name?)` to close a single tab (NEVER call `window_control('close')` when the user only asked to close a tab!). \
            5) For on-screen visuals: use `screen_diagram(title, steps, direction)` for flowcharts and `screen_chart(title, chart_type, data)` for bar/line charts. For scrolling to the next Reel/feed item, use `screen_scroll(lines='-5')` (NEGATIVE = scroll down/next). After 1 tool succeeds, do NOT repeat highlight/point calls and reply with ONE short sentence! \
            6) Never click the top bar at y=0..30.",
        );
    }
    if !history.is_empty() {
        sys.push_str("\n\nKonteks percakapan terakhir (shared dengan chat teks):\n");
        let start = history.len().saturating_sub(16);
        for turn in &history[start..] {
            if !turn.text.trim().is_empty() {
                let who = if turn.is_user { "User" } else { "Livi" };
                sys.push_str(&format!("{who}: {}\n", turn.text.trim()));
            }
        }
    }

    let mut setup_obj = json!({
        "model": model,
        "generationConfig": {
            "responseModalities": ["AUDIO"],
            "speechConfig": {
                "voiceConfig": {
                    "prebuiltVoiceConfig": {
                        "voiceName": VOICE_PRESET
                    }
                }
            }
        },
        "inputAudioTranscription": {},
        "outputAudioTranscription": {},
        "systemInstruction": {
            "parts": [{ "text": sys }]
        }
    });
    if is_desk {
        setup_obj["tools"] = super::desk::gemini_tools();
    }
    let setup = json!({ "setup": setup_obj }).to_string();

    ws.send_text(&setup)?;
    push(Event::Status(format!("Handshaking \u{2022} {model_short}\u{2026}")));

    let ai_speaking = Arc::new(AtomicBool::new(false));
    let ai_quiet_until: Arc<Mutex<Option<Instant>>> = Arc::default();

    // Audio playback channel (24kHz mono 16-bit PCM).
    let (play_tx, play_rx) = channel::<AudioCmd>();
    let play_stop = Arc::new(AtomicBool::new(false));
    let play_stop_thread = play_stop.clone();
    let play_levels = levels.clone();
    let play_speaking = ai_speaking.clone();
    let play_quiet = ai_quiet_until.clone();
    std::thread::spawn(move || {
        audio_out_loop(play_rx, play_stop_thread, play_levels, play_speaking, play_quiet)
    });

    let setup_done = Arc::new(AtomicBool::new(false));

    // Microphone capture thread (16kHz mono 16-bit PCM).
    let ws_mic = ws.clone();
    let mic_stop = Arc::new(AtomicBool::new(false));
    let mic_stop_thread = mic_stop.clone();
    let mic_ready = setup_done.clone();
    let mic_levels = levels.clone();
    let mic_ai_speaking = ai_speaking.clone();
    let mic_ai_quiet = ai_quiet_until.clone();
    std::thread::spawn(move || {
        audio_in_loop(
            ws_mic,
            mic_stop_thread,
            mic_ready,
            use_gemini4,
            mic_levels,
            mic_ai_speaking,
            mic_ai_quiet,
        )
    });

    // Optional 1 FPS camera (Video) or 1 FPS screen+crosshair (DeskDive).
    let vid_stop = Arc::new(AtomicBool::new(false));
    if is_video {
        let ws_vid = ws.clone();
        let vid_stop_thread = vid_stop.clone();
        let vid_ready = setup_done.clone();
        let vid_frame = frame.clone();
        let vid_cam_idx = cam_index.clone();
        let vid_cam_rel = cam_reload.clone();
        std::thread::spawn(move || {
            video_1fps_loop(
                ws_vid,
                vid_stop_thread,
                vid_ready,
                use_gemini4,
                vid_frame,
                vid_cam_idx,
                vid_cam_rel,
            )
        });
    } else if is_desk {
        let ws_scr = ws.clone();
        let scr_stop_thread = vid_stop.clone();
        let scr_ready = setup_done.clone();
        std::thread::spawn(move || desk_screen_1fps_loop(ws_scr, scr_stop_thread, scr_ready));

        // Autonomous Auto-Loop thread: when enabled by the Desk toggle, nudges Gemini 4 Live every 4s
        // while idle so it plays chess or continues tasks without waiting for user voice cues.
        let ws_loop = ws.clone();
        let loop_stop = vid_stop.clone();
        let loop_ready = setup_done.clone();
        let loop_flag = auto_loop.clone();
        let loop_speaking = ai_speaking.clone();
        std::thread::spawn(move || {
            while !loop_stop.load(Ordering::Relaxed) {
                std::thread::sleep(Duration::from_secs(4));
                if loop_stop.load(Ordering::Relaxed) {
                    break;
                }
                if loop_flag.load(Ordering::Relaxed)
                    && loop_ready.load(Ordering::Relaxed)
                    && !loop_speaking.load(Ordering::Relaxed)
                {
                    let nudge = json!({
                        "clientContent": {
                            "turns": [{
                                "role": "user",
                                "parts": [{
                                    "text": "[Auto-Loop] Cek layar terbaru sekarang. Jika giliranmu atau ada langkah lanjutan, langsung panggil tool yang sesuai (jangan tulis nama tool sebagai teks). Jika masih menunggu lawan, jawab singkat 'Menunggu.' atau diam."
                                }]
                            }],
                            "turnComplete": true
                        }
                    })
                    .to_string();
                    let _ = ws_loop.send_text(&nudge);
                }
            }
        });
    }

    let mut user_buf = String::new();
    let mut model_buf = String::new();
    let mut last_model_sent = String::new();
    let mut last_model_at = Instant::now() - Duration::from_secs(60);

    while !stop.load(Ordering::Relaxed) {
        match ws.recv_text(stop) {
            Ok(Some(msg)) => {
                if let Ok(val) = serde_json::from_str::<Value>(&msg) {
                    if val.get("setupComplete").is_some() {
                        setup_done.store(true, Ordering::Relaxed);
                        push(Event::Connected);
                        push(Event::Status(if is_desk {
                            format!("Connected \u{2022} {model_short} (Desk)")
                        } else if is_video {
                            format!("Connected \u{2022} {model_short} ({VOICE_PRESET}, 1 FPS)")
                        } else {
                            format!("Connected \u{2022} {model_short} ({VOICE_PRESET})")
                        }));
                    }
                    if is_desk && let Some(calls) = val["toolCall"]["functionCalls"].as_array() {
                        let mut responses = Vec::new();
                        for call in calls {
                            let id = call["id"].as_str().unwrap_or("").to_owned();
                            let name = call["name"].as_str().unwrap_or("");
                            let args = &call["args"];
                            let result = super::desk::execute_tool(name, args);
                            responses.push(json!({
                                "id": id,
                                "name": name,
                                "response": result
                            }));
                        }
                        if !responses.is_empty() {
                            let resp = json!({
                                "toolResponse": {
                                    "functionResponses": responses
                                }
                            })
                            .to_string();
                            let _ = ws.send_text(&resp);
                        }
                    }
                    if let Some(sc) = val.get("serverContent") {
                        // Do NOT interrupt AI playback when `interrupted` arrives: user requested non-interruptible AI.
                        if let Some(parts) = sc["modelTurn"]["parts"].as_array() {
                            for part in parts {
                                if let Some(b64) = part["inlineData"]["data"].as_str() {
                                    if let Ok(pcm) = b64_decode(b64) {
                                        let _ = play_tx.send(AudioCmd::Pcm(pcm));
                                    }
                                }
                            }
                        }
                        if let Some(t) = sc["inputTranscription"]["text"].as_str() {
                            user_buf.push_str(t);
                        }
                        if let Some(t) = sc["outputTranscription"]["text"].as_str() {
                            model_buf.push_str(t);
                            push(Event::ModelTranscript(model_buf.clone()));
                        }
                        if sc.get("turnComplete").and_then(Value::as_bool) == Some(true) {
                            if !user_buf.trim().is_empty() {
                                push(Event::UserTranscript(user_buf.trim().to_owned()));
                                user_buf.clear();
                            }
                            let trimmed = model_buf.trim().to_owned();
                            if !trimmed.is_empty() {
                                let is_dup = trimmed == last_model_sent
                                    && last_model_at.elapsed() < Duration::from_secs(12);
                                if !is_dup {
                                    push(Event::TurnDone);
                                    last_model_sent = trimmed;
                                    last_model_at = Instant::now();
                                }
                                model_buf.clear();
                            }
                        }
                    }
                }
            }
            Ok(None) => break,
            Err(e) => {
                mic_stop.store(true, Ordering::Relaxed);
                vid_stop.store(true, Ordering::Relaxed);
                play_stop.store(true, Ordering::Relaxed);
                let _ = play_tx.send(AudioCmd::Quit);
                return Err(e);
            }
        }
    }

    mic_stop.store(true, Ordering::Relaxed);
    vid_stop.store(true, Ordering::Relaxed);
    play_stop.store(true, Ordering::Relaxed);
    let _ = play_tx.send(AudioCmd::Quit);
    ws.close();
    Ok(())
}

// --- WinHTTP WebSocket wrapper ---

struct WinHttpWs {
    session: *mut c_void,
    connect: *mut c_void,
    request: *mut c_void,
    ws: *mut c_void,
    send_lock: Mutex<()>,
}

unsafe impl Send for WinHttpWs {}
unsafe impl Sync for WinHttpWs {}

impl WinHttpWs {
    fn connect(host: &str, path: &str) -> Result<Self, String> {
        unsafe {
            let agent = HSTRING::from("Isle/1.0");
            let session = WinHttpOpen(
                PCWSTR(agent.as_ptr()),
                WINHTTP_ACCESS_TYPE_DEFAULT_PROXY,
                PCWSTR::null(),
                PCWSTR::null(),
                0,
            );
            if session.is_null() {
                return Err("WinHttpOpen failed".into());
            }
            let h_host = HSTRING::from(host);
            let connect = WinHttpConnect(session, PCWSTR(h_host.as_ptr()), 443, 0);
            if connect.is_null() {
                let _ = WinHttpCloseHandle(session);
                return Err("WinHttpConnect failed".into());
            }
            let verb = HSTRING::from("GET");
            let h_path = HSTRING::from(path);
            let request = WinHttpOpenRequest(
                connect,
                PCWSTR(verb.as_ptr()),
                PCWSTR(h_path.as_ptr()),
                PCWSTR::null(),
                PCWSTR::null(),
                std::ptr::null(),
                WINHTTP_FLAG_SECURE,
            );
            if request.is_null() {
                let _ = WinHttpCloseHandle(connect);
                let _ = WinHttpCloseHandle(session);
                return Err("WinHttpOpenRequest failed".into());
            }
            if WinHttpSetOption(Some(request), WINHTTP_OPTION_UPGRADE_TO_WEB_SOCKET, None).is_err() {
                let _ = WinHttpCloseHandle(request);
                let _ = WinHttpCloseHandle(connect);
                let _ = WinHttpCloseHandle(session);
                return Err("WebSocket upgrade option failed".into());
            }
            if WinHttpSendRequest(request, None, None, 0, 0, 0).is_err()
                || WinHttpReceiveResponse(request, std::ptr::null_mut()).is_err()
            {
                let _ = WinHttpCloseHandle(request);
                let _ = WinHttpCloseHandle(connect);
                let _ = WinHttpCloseHandle(session);
                return Err("Could not reach Gemini Live API (check API key & internet)".into());
            }
            let ws = WinHttpWebSocketCompleteUpgrade(request, Some(0));
            if ws.is_null() {
                let _ = WinHttpCloseHandle(request);
                let _ = WinHttpCloseHandle(connect);
                let _ = WinHttpCloseHandle(session);
                return Err("Gemini Live WebSocket upgrade rejected (check API key / model)".into());
            }
            Ok(Self {
                session,
                connect,
                request,
                ws,
                send_lock: Mutex::new(()),
            })
        }
    }

    fn send_text(&self, text: &str) -> Result<(), String> {
        let _guard = self.send_lock.lock().map_err(|_| "lock poisoned")?;
        let err = unsafe {
            WinHttpWebSocketSend(
                self.ws,
                WINHTTP_WEB_SOCKET_UTF8_MESSAGE_BUFFER_TYPE,
                Some(text.as_bytes()),
            )
        };
        if err == 0 {
            Ok(())
        } else {
            Err(format!("WebSocket send failed: {err}"))
        }
    }

    fn recv_text(&self, stop: &AtomicBool) -> Result<Option<String>, String> {
        let mut msg = Vec::new();
        let mut buf = vec![0u8; 64 * 1024];
        loop {
            if stop.load(Ordering::Relaxed) {
                return Ok(None);
            }
            let mut read = 0u32;
            let mut kind = WINHTTP_WEB_SOCKET_BINARY_MESSAGE_BUFFER_TYPE;
            let err = unsafe {
                WinHttpWebSocketReceive(
                    self.ws,
                    buf.as_mut_ptr() as *mut c_void,
                    buf.len() as u32,
                    &mut read,
                    &mut kind,
                )
            };
            if err != 0 {
                return Err(format!("WebSocket receive error {err}"));
            }
            if kind == WINHTTP_WEB_SOCKET_CLOSE_BUFFER_TYPE {
                return Ok(None);
            }
            msg.extend_from_slice(&buf[..read as usize]);
            if kind == WINHTTP_WEB_SOCKET_UTF8_MESSAGE_BUFFER_TYPE
                || kind == WINHTTP_WEB_SOCKET_BINARY_MESSAGE_BUFFER_TYPE
            {
                return Ok(Some(String::from_utf8_lossy(&msg).into_owned()));
            }
            if kind != WINHTTP_WEB_SOCKET_UTF8_FRAGMENT_BUFFER_TYPE
                && kind != WINHTTP_WEB_SOCKET_BINARY_FRAGMENT_BUFFER_TYPE
                && read == 0
            {
                return Ok(None);
            }
        }
    }

    fn close(&self) {
        unsafe {
            let _ = WinHttpWebSocketClose(self.ws, 1000, None, 0);
        }
    }
}

impl Drop for WinHttpWs {
    fn drop(&mut self) {
        unsafe {
            let _ = WinHttpCloseHandle(self.ws);
            let _ = WinHttpCloseHandle(self.request);
            let _ = WinHttpCloseHandle(self.connect);
            let _ = WinHttpCloseHandle(self.session);
        }
    }
}

// --- Microphone (16kHz mono 16-bit PCM) ---

fn audio_in_loop(
    ws: Arc<WinHttpWs>,
    stop: Arc<AtomicBool>,
    ready: Arc<AtomicBool>,
    use_gemini4: bool,
    levels: Arc<LiveLevels>,
    ai_speaking: Arc<AtomicBool>,
    ai_quiet_until: Arc<Mutex<Option<Instant>>>,
) {
    let format = WAVEFORMATEX {
        wFormatTag: WAVE_FORMAT_PCM as u16,
        nChannels: 1,
        nSamplesPerSec: 16_000,
        nAvgBytesPerSec: 32_000,
        nBlockAlign: 2,
        wBitsPerSample: 16,
        cbSize: 0,
    };
    let mut hwi = HWAVEIN::default();
    let res = unsafe {
        waveInOpen(
            Some(&mut hwi),
            WAVE_MAPPER,
            &format,
            Some(0),
            Some(0),
            CALLBACK_NULL,
        )
    };
    if res != 0 {
        return;
    }
    const BUF_BYTES: usize = 3200; // 100ms at 16kHz mono 16-bit
    const COUNT: usize = 4;
    let mut bufs: Vec<Vec<u8>> = (0..COUNT).map(|_| vec![0u8; BUF_BYTES]).collect();
    let mut hdrs: Vec<WAVEHDR> = bufs
        .iter_mut()
        .map(|b| WAVEHDR {
            lpData: windows::core::PSTR(b.as_mut_ptr()),
            dwBufferLength: b.len() as u32,
            ..Default::default()
        })
        .collect();
    unsafe {
        for hdr in &mut hdrs {
            let _ = waveInPrepareHeader(hwi, hdr, std::mem::size_of::<WAVEHDR>() as u32);
            let _ = waveInAddBuffer(hwi, hdr, std::mem::size_of::<WAVEHDR>() as u32);
        }
        let _ = waveInStart(hwi);
    }
    while !stop.load(Ordering::Relaxed) {
        let mut any = false;
        for (i, hdr) in hdrs.iter_mut().enumerate() {
            if (hdr.dwFlags & WHDR_DONE) != 0 {
                any = true;
                let recorded = hdr.dwBytesRecorded as usize;
                if recorded > 0 {
                    let rms = pcm16_rms(&bufs[i][..recorded]);
                    levels.set_mic(rms);
                    // Gate mic transmission while AI is speaking (+300ms tail) so AI never hears itself or gets interrupted.
                    let in_tail = ai_quiet_until
                        .lock()
                        .ok()
                        .and_then(|g| *g)
                        .is_some_and(|until| Instant::now() < until);
                    let gated = ai_speaking.load(Ordering::Relaxed) || in_tail;
                    if !gated && ready.load(Ordering::Relaxed) {
                        let b64 = b64_encode(&bufs[i][..recorded]);
                        let msg = if use_gemini4 {
                            json!({
                                "realtimeInput": {
                                    "audio": {
                                        "mimeType": "audio/pcm;rate=16000",
                                        "data": b64
                                    }
                                }
                            })
                        } else {
                            json!({
                                "realtimeInput": {
                                    "mediaChunks": [{
                                        "mimeType": "audio/pcm;rate=16000",
                                        "data": b64
                                    }]
                                }
                            })
                        }
                        .to_string();
                        if ws.send_text(&msg).is_err() {
                            stop.store(true, Ordering::Relaxed);
                            break;
                        }
                    }
                }
                hdr.dwFlags &= !WHDR_DONE;
                hdr.dwBytesRecorded = 0;
                unsafe {
                    let _ = waveInAddBuffer(hwi, hdr, std::mem::size_of::<WAVEHDR>() as u32);
                }
            }
        }
        if !any {
            std::thread::sleep(Duration::from_millis(15));
        }
    }
    unsafe {
        let _ = waveInStop(hwi);
        let _ = waveInReset(hwi);
        for hdr in &mut hdrs {
            let _ = waveInUnprepareHeader(hwi, hdr, std::mem::size_of::<WAVEHDR>() as u32);
        }
        let _ = waveInClose(hwi);
    }
}

// --- Speaker Playback (24kHz mono 16-bit PCM) ---

enum AudioCmd {
    Pcm(Vec<u8>),
    Clear,
    Quit,
}

fn audio_out_loop(
    rx: Receiver<AudioCmd>,
    stop: Arc<AtomicBool>,
    levels: Arc<LiveLevels>,
    ai_speaking: Arc<AtomicBool>,
    ai_quiet_until: Arc<Mutex<Option<Instant>>>,
) {
    let format = WAVEFORMATEX {
        wFormatTag: WAVE_FORMAT_PCM as u16,
        nChannels: 1,
        nSamplesPerSec: 24_000,
        nAvgBytesPerSec: 48_000,
        nBlockAlign: 2,
        wBitsPerSample: 16,
        cbSize: 0,
    };
    let mut hwo = HWAVEOUT::default();
    let res = unsafe {
        waveOutOpen(
            Some(&mut hwo),
            WAVE_MAPPER,
            &format,
            Some(0),
            Some(0),
            CALLBACK_NULL,
        )
    };
    if res != 0 {
        return;
    }
    let mut playing: Vec<(Vec<u8>, Box<WAVEHDR>)> = Vec::new();
    while !stop.load(Ordering::Relaxed) {
        // Reclaim finished buffers.
        let before = playing.len();
        playing.retain_mut(|(_, hdr)| {
            if (hdr.dwFlags & WHDR_DONE) != 0 {
                unsafe {
                    let _ = waveOutUnprepareHeader(
                        hwo,
                        hdr.as_mut(),
                        std::mem::size_of::<WAVEHDR>() as u32,
                    );
                }
                false
            } else {
                true
            }
        });
        if before > 0 && playing.is_empty() {
            ai_speaking.store(false, Ordering::Relaxed);
            levels.set_ai(0.0);
            if let Ok(mut g) = ai_quiet_until.lock() {
                *g = Some(Instant::now() + Duration::from_millis(300));
            }
        }
        match rx.recv_timeout(Duration::from_millis(20)) {
            Ok(AudioCmd::Pcm(mut bytes)) => {
                if bytes.is_empty() {
                    continue;
                }
                let rms = pcm16_rms(&bytes);
                levels.set_ai(rms);
                ai_speaking.store(true, Ordering::Relaxed);
                let mut hdr = Box::new(WAVEHDR {
                    lpData: windows::core::PSTR(bytes.as_mut_ptr()),
                    dwBufferLength: bytes.len() as u32,
                    ..Default::default()
                });
                unsafe {
                    if waveOutPrepareHeader(hwo, hdr.as_mut(), std::mem::size_of::<WAVEHDR>() as u32) == 0
                    {
                        let _ = waveOutWrite(hwo, hdr.as_mut(), std::mem::size_of::<WAVEHDR>() as u32);
                        playing.push((bytes, hdr));
                    }
                }
            }
            Ok(AudioCmd::Clear) => {
                unsafe {
                    let _ = waveOutReset(hwo);
                }
                for (_, mut hdr) in playing.drain(..) {
                    unsafe {
                        let _ = waveOutUnprepareHeader(
                            hwo,
                            hdr.as_mut(),
                            std::mem::size_of::<WAVEHDR>() as u32,
                        );
                    }
                }
                ai_speaking.store(false, Ordering::Relaxed);
                levels.set_ai(0.0);
            }
            Ok(AudioCmd::Quit) => break,
            Err(_) => {}
        }
    }
    unsafe {
        let _ = waveOutReset(hwo);
        for (_, mut hdr) in playing.drain(..) {
            let _ = waveOutUnprepareHeader(hwo, hdr.as_mut(), std::mem::size_of::<WAVEHDR>() as u32);
        }
        let _ = waveOutClose(hwo);
    }
}

fn desk_screen_1fps_loop(
    ws: Arc<WinHttpWs>,
    stop: Arc<AtomicBool>,
    ready: Arc<AtomicBool>,
) {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }
    let factory: Option<IWICImagingFactory> = unsafe {
        CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER).ok()
    };
    let mut last_hash = 0u64;
    let mut last_sent = Instant::now() - Duration::from_secs(10);
    while !stop.load(Ordering::Relaxed) {
        let started = Instant::now();
        if ready.load(Ordering::Relaxed) {
            let h = super::desk::frame_hash();
            // Event-driven frame diff: only stream when screen changed or every 5s heartbeat.
            if (h != last_hash || last_sent.elapsed() >= Duration::from_secs(5))
                && let Some(ref fac) = factory
                && let Some(jpeg) = capture_desk_screen_jpeg(fac)
            {
                last_hash = h;
                last_sent = Instant::now();
                let b64 = b64_encode(&jpeg);
                let msg = json!({
                    "realtimeInput": {
                        "video": {
                            "mimeType": "image/jpeg",
                            "data": b64
                        }
                    }
                })
                .to_string();
                if ws.send_text(&msg).is_err() {
                    break;
                }
            }
        }
        while !stop.load(Ordering::Relaxed) && started.elapsed() < Duration::from_secs(1) {
            std::thread::sleep(Duration::from_millis(50));
        }
    }
    unsafe {
        CoUninitialize();
    }
}

fn capture_desk_screen_jpeg(factory: &IWICImagingFactory) -> Option<Vec<u8>> {
    let _dpi = super::desk::ThreadDpiGuard::enter();
    unsafe {
        let (sx, sy, sw, sh) = if let Some([x1, y1, x2, y2]) = super::desk::get_crop() {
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
            return None;
        }
        let dw = sw.min(1280);
        let dh = ((sh as i64 * dw as i64) / sw as i64).max(1) as i32;
        let screen_dc = GetDC(None);
        if screen_dc.is_invalid() {
            return None;
        }
        let mem_dc = CreateCompatibleDC(Some(screen_dc));
        let bmp = CreateCompatibleBitmap(screen_dc, dw, dh);
        let old = SelectObject(mem_dc, bmp.into());
        let _ = SetStretchBltMode(mem_dc, HALFTONE);
        let _ = StretchBlt(mem_dc, 0, 0, dw, dh, Some(screen_dc), sx, sy, sw, sh, SRCCOPY);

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
            mem_dc,
            bmp,
            0,
            dh as u32,
            Some(bgra.as_mut_ptr() as *mut c_void),
            &mut bmi,
            DIB_RGB_COLORS,
        );
        SelectObject(mem_dc, old);
        let _ = DeleteObject(bmp.into());
        let _ = DeleteDC(mem_dc);
        ReleaseDC(None, screen_dc);
        if lines == 0 {
            return None;
        }
        super::desk::draw_grid_bgra(&mut bgra, dw, dh);
        super::desk::draw_crosshair_bgra(&mut bgra, dw, dh);
        encode_bgra_jpeg(factory, dw as u32, dh as u32, &bgra)
    }
}

// --- 1 FPS Camera (MediaFoundation, with screen fallback) + Live Preview ---

fn video_1fps_loop(
    ws: Arc<WinHttpWs>,
    stop: Arc<AtomicBool>,
    ready: Arc<AtomicBool>,
    use_gemini4: bool,
    live_frame: LiveFrame,
    cam_index: Arc<AtomicUsize>,
    cam_reload: Arc<AtomicBool>,
) {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let _ = MFStartup(MF_VERSION, MF_API_VERSION);
    }
    let factory: Option<IWICImagingFactory> = unsafe {
        CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER).ok()
    };

    while !stop.load(Ordering::Relaxed) {
        cam_reload.store(false, Ordering::Relaxed);
        let idx = cam_index.load(Ordering::Relaxed);
        if let Some((reader, w, h, is_rgb32)) = open_camera(idx) {
            let mut last_sent = Instant::now() - Duration::from_secs(2);
            while !stop.load(Ordering::Relaxed) && !cam_reload.load(Ordering::Relaxed) {
                if let Some(bgra) = read_camera_bgra(&reader, w, h, is_rgb32) {
                    if let Ok(mut g) = live_frame.lock() {
                        *g = Some((w, h, bgra.clone()));
                    }
                    if ready.load(Ordering::Relaxed)
                        && last_sent.elapsed() >= Duration::from_secs(1)
                        && let Some(ref fac) = factory
                        && let Some(jpeg) = encode_bgra_jpeg(fac, w, h, &bgra)
                    {
                        last_sent = Instant::now();
                        let b64 = b64_encode(&jpeg);
                        let msg = if use_gemini4 {
                            json!({
                                "realtimeInput": {
                                    "video": {
                                        "mimeType": "image/jpeg",
                                        "data": b64
                                    }
                                }
                            })
                        } else {
                            json!({
                                "realtimeInput": {
                                    "mediaChunks": [{
                                        "mimeType": "image/jpeg",
                                        "data": b64
                                    }]
                                }
                            })
                        }
                        .to_string();
                        if ws.send_text(&msg).is_err() {
                            stop.store(true, Ordering::Relaxed);
                            break;
                        }
                    }
                }
                std::thread::sleep(Duration::from_millis(45));
            }
        } else {
            // Fallback to 1 FPS screen capture if no camera is available.
            let started = Instant::now();
            if ready.load(Ordering::Relaxed)
                && let Some(ref fac) = factory
                && let Some(jpeg) = capture_screen_jpeg(fac)
            {
                let b64 = b64_encode(&jpeg);
                let msg = if use_gemini4 {
                    json!({
                        "realtimeInput": {
                            "video": {
                                "mimeType": "image/jpeg",
                                "data": b64
                            }
                        }
                    })
                } else {
                    json!({
                        "realtimeInput": {
                            "mediaChunks": [{
                                "mimeType": "image/jpeg",
                                "data": b64
                            }]
                        }
                    })
                }
                .to_string();
                if ws.send_text(&msg).is_err() {
                    break;
                }
            }
            while !stop.load(Ordering::Relaxed)
                && !cam_reload.load(Ordering::Relaxed)
                && started.elapsed() < Duration::from_secs(1)
            {
                std::thread::sleep(Duration::from_millis(50));
            }
        }
    }
    unsafe {
        let _ = MFShutdown();
        CoUninitialize();
    }
}

fn open_camera(cam_index: usize) -> Option<(IMFSourceReader, u32, u32, bool)> {
    unsafe {
        let mut attrs = None;
        MFCreateAttributes(&mut attrs, 1).ok()?;
        let attrs = attrs?;
        attrs
            .SetGUID(
                &MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE,
                &MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_GUID,
            )
            .ok()?;
        let mut devices: *mut Option<IMFActivate> = std::ptr::null_mut();
        let mut count: u32 = 0;
        MFEnumDeviceSources(&attrs, &mut devices, &mut count).ok()?;
        if count == 0 || devices.is_null() {
            return None;
        }
        let slice = std::slice::from_raw_parts(devices, count as usize);
        let chosen = slice[cam_index % count as usize].as_ref()?;
        let source: windows::Win32::Media::MediaFoundation::IMFMediaSource =
            chosen.ActivateObject().ok()?;
        CoTaskMemFree(Some(devices as *const _));

        let reader = MFCreateSourceReaderFromMediaSource(&source, None).ok()?;
        let media_type = MFCreateMediaType().ok()?;
        let _ = media_type.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video);
        let _ = media_type.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_RGB32);
        let mut is_rgb32 = reader
            .SetCurrentMediaType(MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32, None, &media_type)
            .is_ok();
        if !is_rgb32 {
            let _ = media_type.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_YUY2);
            let _ = reader.SetCurrentMediaType(
                MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32,
                None,
                &media_type,
            );
        }
        let cur_type = reader
            .GetCurrentMediaType(MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32)
            .ok()?;
        let frame_size = cur_type
            .GetUINT64(&MF_MT_FRAME_SIZE)
            .unwrap_or((640 << 32) | 480);
        let width = ((frame_size >> 32) as u32).max(160);
        let height = ((frame_size & 0xFFFF_FFFF) as u32).max(120);
        if let Ok(sub) = cur_type.GetGUID(&MF_MT_SUBTYPE) {
            is_rgb32 = sub == MFVideoFormat_RGB32;
        }
        Some((reader, width, height, is_rgb32))
    }
}

fn read_camera_bgra(
    reader: &IMFSourceReader,
    width: u32,
    height: u32,
    is_rgb32: bool,
) -> Option<Vec<u8>> {
    unsafe {
        let mut flags = 0u32;
        let mut sample: Option<IMFSample> = None;
        reader
            .ReadSample(
                MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32,
                0,
                None,
                Some(&mut flags),
                None,
                Some(&mut sample),
            )
            .ok()?;
        let sample = sample?;
        let buffer: IMFMediaBuffer = sample.ConvertToContiguousBuffer().ok()?;
        let mut ptr: *mut u8 = std::ptr::null_mut();
        let mut len: u32 = 0;
        buffer.Lock(&mut ptr, None, Some(&mut len)).ok()?;
        let slice = std::slice::from_raw_parts(ptr, len as usize);
        let total = (width * height) as usize;
        let mut out = vec![255u8; total * 4];
        if is_rgb32 {
            let copy = out.len().min(slice.len());
            out[..copy].copy_from_slice(&slice[..copy]);
            for px in out.chunks_exact_mut(4) {
                px[3] = 255;
            }
        } else {
            // YUY2 -> BGRA
            let pairs = (total / 2).min(slice.len() / 4);
            for p in 0..pairs {
                let y0 = slice[p * 4] as f32;
                let u = slice[p * 4 + 1] as f32 - 128.0;
                let y1 = slice[p * 4 + 2] as f32;
                let v = slice[p * 4 + 3] as f32 - 128.0;
                for (k, y) in [y0, y1].into_iter().enumerate() {
                    let r = (y + 1.402 * v).clamp(0.0, 255.0) as u8;
                    let g = (y - 0.344136 * u - 0.714136 * v).clamp(0.0, 255.0) as u8;
                    let b = (y + 1.772 * u).clamp(0.0, 255.0) as u8;
                    let idx = (p * 2 + k) * 4;
                    out[idx] = b;
                    out[idx + 1] = g;
                    out[idx + 2] = r;
                    out[idx + 3] = 255;
                }
            }
        }
        let _ = buffer.Unlock();
        Some(out)
    }
}

pub(super) fn encode_bgra_jpeg_pub(
    factory: &IWICImagingFactory,
    width: u32,
    height: u32,
    bgra: &[u8],
) -> Option<Vec<u8>> {
    encode_bgra_jpeg(factory, width, height, bgra)
}

pub(super) fn b64_encode_pub(data: &[u8]) -> String {
    b64_encode(data)
}

fn encode_bgra_jpeg(
    factory: &IWICImagingFactory,
    width: u32,
    height: u32,
    bgra: &[u8],
) -> Option<Vec<u8>> {
    unsafe {
        let stream = CreateStreamOnHGlobal(Default::default(), true).ok()?;
        let encoder = factory
            .CreateEncoder(&GUID_ContainerFormatJpeg, std::ptr::null())
            .ok()?;
        encoder.Initialize(&stream, WICBitmapEncoderNoCache).ok()?;
        let mut frame = None;
        encoder.CreateNewFrame(&mut frame, std::ptr::null_mut()).ok()?;
        let frame = frame?;
        frame.Initialize(None).ok()?;
        frame.SetSize(width, height).ok()?;
        let mut fmt = GUID_WICPixelFormat32bppBGRA;
        frame.SetPixelFormat(&mut fmt).ok()?;
        frame.WritePixels(height, width * 4, bgra).ok()?;
        frame.Commit().ok()?;
        encoder.Commit().ok()?;

        let mut stat = Default::default();
        stream.Stat(&mut stat, STATFLAG_NONAME).ok()?;
        let size = stat.cbSize as usize;
        let mut out = vec![0u8; size];
        let mut pos = 0u64;
        stream
            .Seek(0, windows::Win32::System::Com::STREAM_SEEK_SET, Some(&mut pos))
            .ok()?;
        let mut read = 0u32;
        let _ = stream.Read(out.as_mut_ptr() as *mut c_void, size as u32, Some(&mut read));
        out.truncate(read as usize);
        Some(out)
    }
}

fn capture_screen_jpeg(factory: &IWICImagingFactory) -> Option<Vec<u8>> {
    unsafe {
        let sw = GetSystemMetrics(SM_CXSCREEN);
        let sh = GetSystemMetrics(SM_CYSCREEN);
        if sw <= 0 || sh <= 0 {
            return None;
        }
        let dw = sw.min(768);
        let dh = ((sh as i64 * dw as i64) / sw as i64).max(1) as i32;
        let screen_dc = GetDC(None);
        if screen_dc.is_invalid() {
            return None;
        }
        let mem_dc = CreateCompatibleDC(Some(screen_dc));
        let bmp = CreateCompatibleBitmap(screen_dc, dw, dh);
        let old = SelectObject(mem_dc, bmp.into());
        let _ = SetStretchBltMode(mem_dc, HALFTONE);
        let _ = StretchBlt(mem_dc, 0, 0, dw, dh, Some(screen_dc), 0, 0, sw, sh, SRCCOPY);

        let mut bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: dw,
                biHeight: -dh,
                biPlanes: 1,
                biBitCount: 24,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let stride = ((dw * 3 + 3) & !3) as usize;
        let mut pixels = vec![0u8; stride * dh as usize];
        let lines = GetDIBits(
            mem_dc,
            bmp,
            0,
            dh as u32,
            Some(pixels.as_mut_ptr() as *mut c_void),
            &mut bmi,
            DIB_RGB_COLORS,
        );
        SelectObject(mem_dc, old);
        let _ = DeleteObject(bmp.into());
        let _ = DeleteDC(mem_dc);
        ReleaseDC(None, screen_dc);
        if lines == 0 {
            return None;
        }

        let stream = CreateStreamOnHGlobal(Default::default(), true).ok()?;
        let encoder = factory
            .CreateEncoder(&GUID_ContainerFormatJpeg, std::ptr::null())
            .ok()?;
        encoder.Initialize(&stream, WICBitmapEncoderNoCache).ok()?;
        let mut frame = None;
        encoder.CreateNewFrame(&mut frame, std::ptr::null_mut()).ok()?;
        let frame = frame?;
        frame.Initialize(None).ok()?;
        frame.SetSize(dw as u32, dh as u32).ok()?;
        let mut fmt = GUID_WICPixelFormat24bppBGR;
        frame.SetPixelFormat(&mut fmt).ok()?;
        frame
            .WritePixels(dh as u32, stride as u32, &pixels)
            .ok()?;
        frame.Commit().ok()?;
        encoder.Commit().ok()?;

        let mut stat = Default::default();
        stream.Stat(&mut stat, STATFLAG_NONAME).ok()?;
        let size = stat.cbSize as usize;
        let mut out = vec![0u8; size];
        let mut pos = 0u64;
        stream
            .Seek(0, windows::Win32::System::Com::STREAM_SEEK_SET, Some(&mut pos))
            .ok()?;
        let mut read = 0u32;
        let _ = stream.Read(out.as_mut_ptr() as *mut c_void, size as u32, Some(&mut read));
        out.truncate(read as usize);
        Some(out)
    }
}

// --- Minimal Base64 encode/decode ---

const B64_TBL: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn b64_encode(data: &[u8]) -> String {
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = chunk.get(1).copied().unwrap_or(0) as u32;
        let b2 = chunk.get(2).copied().unwrap_or(0) as u32;
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(B64_TBL[((n >> 18) & 63) as usize] as char);
        out.push(B64_TBL[((n >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 {
            B64_TBL[((n >> 6) & 63) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            B64_TBL[(n & 63) as usize] as char
        } else {
            '='
        });
    }
    out
}

fn b64_decode(input: &str) -> Result<Vec<u8>, ()> {
    let mut out = Vec::with_capacity(input.len() * 3 / 4);
    let mut buf = 0u32;
    let mut bits = 0u8;
    for b in input.bytes() {
        let val = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            b'=' | b'\n' | b'\r' | b' ' => continue,
            _ => return Err(()),
        };
        buf = (buf << 6) | u32::from(val);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(((buf >> bits) & 0xFF) as u8);
        }
    }
    Ok(out)
}
