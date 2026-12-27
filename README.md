<div align="center">

# Livi

**Windows Dynamic Island AI Assistant — Modified Fork of `zickrian/isle` with Dual-Model `Desk` Desktop Automation.**

Asisten AI bergaya Dynamic Island di bagian atas layar Windows dengan chat teks **Qwen**, voice/video call **Gemini Live**, dan kontrol layar otomatis **Dual-Model `Desk`** (Voice + Thinking Planner + Set-of-Mark).

[![License: GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-blue.svg)](LICENSE)
![Windows 10/11](https://img.shields.io/badge/Windows-10%20%2F%2011%20(64--bit)-0078d4.svg)
![Rust](https://img.shields.io/badge/Rust-1.88%2B-orange.svg)

</div>

---

## Daftar Isi
- [Bisa Dipakai Di Mana Saja?](#bisa-dipakai-di-mana-saja)
- [Lokasi File `.exe` & Cara Menjalankan](#lokasi-file-exe--cara-menjalankan)
- [Konfigurasi `.env` (Wajib untuk AI)](#konfigurasi-env-wajib-untuk-ai)
- [Pembaruan dari `isle` Asli](#pembaruan-dari-isle-asli)
- [Yang Dihapus / Disederhanakan](#yang-dihapus--disederhanakan)
- [Fitur Lengkap](#fitur-lengkap)
- [Arsitektur 12-Layer Mode `Desk` (Dual-Model)](#arsitektur-12-layer-mode-desk-dual-model)
- [Cara Build Ulang dari Source](#cara-build-ulang-dari-source)
- [Credits & License](#credits--license)

---

## Bisa Dipakai Di Mana Saja?
* **Windows 10 (versi 2004 atau lebih baru) & Windows 11 (64-bit):** Target utama yang sudah dikustomisasi penuh (`livi.exe`, portable single executable, langsung jalan tanpa installer).
* **Linux (GNOME Shell 46–51):** Kode dasar dari `zickrian/isle` masih ada di repository ini (`crates/isle-shelf`, `gnome-extension`, dll.), tetapi seluruh pembaruan Livi (Qwen, Gemini Live, dan mode `Desk`) difokuskan untuk **Windows**.

---

## Lokasi File `.exe` & Cara Menjalankan
File executable hasil build release berada di:

```text
target/release/livi.exe
```

Cukup jalankan `livi.exe` langsung (seperti aplikasi portable — saat di-close, proses langsung berhenti bersih). Pastikan file `.env` berada di folder yang sama dengan `livi.exe` (atau di root folder `livi/`).

---

## Konfigurasi `.env` (Wajib untuk AI)
Tidak perlu input API key lewat UI Settings. Buat file `.env` di sebelah `livi.exe` (atau di root repo):

```env
GROQ_API_KEY="isi_groq_api_key_kamu"
GEMINI_API_KEY="isi_gemini_api_key_kamu"
```

> **Catatan Keamanan:** File `.env` sudah masuk ke `.gitignore` agar API key tidak ikut ter-upload ke GitHub.

---

## Pembaruan dari `isle` Asli
1. **Asisten AI Baru (`.env` Presets):**
   * **Text Chat:** `qwen/qwen3.8-27b` via Groq API, berbagi memori percakapan dengan mode suara/video.
   * **Mic Mode:** `gemini-2.5-flash-native-audio-preview-09-2025` dengan preset suara **Zephyr (24 kHz PCM)**.
   * **Video Mode (1 FPS):** `gemini-4-live` dengan live preview kamera Windows (MediaFoundation) + tombol ganti kamera (`SwitchCamera`), tampilan proporsional (tanpa mirror/stretch).
   * **Desk Mode:** `gemini-4-live` (Voice) + `gemini-3.8-flash` (Planner) untuk mengendalikan mouse, keyboard, aplikasi, dan bermain catur di layar.
2. **Kontrol Audio & Status Live:**
   * Indikator status koneksi real-time (`Connecting`, `Handshaking`, `Connected • model`).
   * **1 Equalizer terpadu** untuk suara masuk (mic) dan suara keluar (AI).
   * **Echo-gate & Anti-interrupt:** AI tidak mendengar suaranya sendiri dan tidak terpotong saat sedang berbicara.
3. **UI & Pengalaman Pakai:**
   * Tombol **Close (`×`)** langsung di samping ikon Settings pada header.
   * **Ambient Glow** dinamis di main menu yang mengikuti warna default AI atau warna cover musik yang sedang diputar.
   * 4 tombol mode berbasis ikon di kotak input (`Text`, `Mic`, `Video`, `Desk`) ditambah toggle **Auto-Loop** dan **Region Crop** saat mode `Desk` aktif.
   * Saat tab AI ditutup, sesi live/proses AI otomatis berhenti.

---

## Yang Dihapus / Disederhanakan
* **Integrasi AI eksternal di Assistant dihapus:** koneksi ke Claude Code, Codex, Grok, OpenCode, Pi, dan LLM lokal dihapus dari panel Assistant agar fokus hanya ke **Qwen + Gemini Live (`gemini-4-live` & `gemini-3.8-flash`)**.
* **Input API key manual di Settings dihapus:** diganti pembacaan otomatis dari `.env`.
* **Agy:** hanya dipertahankan untuk panel **AI Usage**.
* **Binary lama `isle.exe`:** diganti menjadi `livi.exe` dan modul `deskdive` diganti menjadi `desk`.

---

## Fitur Lengkap
* **AI Assistant (`Livi`):**
  * Chat teks cepat (`qwen/qwen3.8-27b`), Voice call (`Zephyr` 24 kHz), Video call 1 FPS dengan preview & pilih kamera, dan kontrol desktop (`Desk`).
* **Island & Media:**
  * Music player dengan cover art, kontrol play/pause/next/prev, lirik tersinkronisasi, dan ambient glow mengikuti warna musik.
* **Produktivitas & Sistem:**
  * Focus Timer, Reminders, Calendar, Notifications, Clipboard & Files Shelf, System Monitor (CPU, RAM, GPU, Disk, Network), dan AI Usage (Agy).
* **Top Bar & Tampilan:**
  * Tampilan notch / floating pill (Black / Glass), status volume, jaringan, baterai, mikrofon, dan tanggal.

---

## Arsitektur 12-Layer Mode `Desk` (Dual-Model)
Mode `Desk` dirancang menggunakan 12 lapisan agar akurat, cepat, dan aman saat mengendalikan layar Windows:

1. **Dual-Model Split (Voice + Planner):** `gemini-4-live` fokus pada komunikasi suara real-time dan mendelegasikan tugas kompleks/multi-langkah/catur ke `desk_plan(goal)` yang dijalankan oleh `gemini-3.8-flash`.
2. **Thinking Mode:** Planner `gemini-3.8-flash` menggunakan `thinkingBudget: 1024` untuk bernalar sebelum memilih aksi (maksimal `MAX_STEPS = 6` per goal).
3. **Set-of-Mark (SoM) Visual Grounding:** `capture_som_jpeg_and_marks()` menempelkan badge angka `[1]`, `[2]`, dst. pada elemen layar sehingga Planner mengklik lewat `click_mark(id)` / `click_som_mark()`, bukan menebak koordinat mentah.
4. **Windows UI Automation (UIA):** `screen_elements` dan `screen_click_element` membaca struktur tombol, tab, dan input asli Windows beserta koordinat eksaknya (skala `0..1000`).
5. **Windows OCR:** `screen_ocr` membaca teks di area yang tidak terbaca UIA (seperti web canvas, Instagram, atau gambar) lengkap dengan posisi `(x, y)`.
6. **DPI Scaling Awareness:** `ThreadDpiGuard` memastikan koordinat tangkapan layar dan gerakan mouse sinkron pada layar dengan scaling Windows (100%, 125%, 150%, dst.).
7. **Post-Action Verification (Self-Correction):** Setiap eksekusi tool membandingkan `hash_before` vs `hash_after` (`screen_changed`) agar Planner tahu apakah klik berhasil mengubah layar dan bisa mengoreksi diri jika gagal.
8. **Action Memory & Context Compaction:** Planner hanya mengirim 1 screenshot terbaru pada setiap langkah, sementara riwayat langkah sebelumnya diringkas sebagai teks di `action_memory`.
9. **Event-Driven Frame Diff Streaming:** `desk_screen_1fps_loop` mengecek `frame_hash()` dan hanya mengirim frame baru ke `gemini-4-live` ketika layar berubah (atau setiap 5 detik sebagai heartbeat).
10. **OS Window Exclusion:** Selama `Mode::Desk` aktif, jendela Livi disembunyikan dari tangkapan layar menggunakan `SetWindowDisplayAffinity(..., WDA_EXCLUDEFROMCAPTURE)` agar tidak menutupi target klik, lalu dikembalikan saat `stop_live()`.
11. **Safety & Control Guards:**
    * **Focus Guard (`ensure_non_isle_focus`):** mencegah `type_text` / `paste_text` mengetik ke jendela Livi sendiri.
    * **Risk Gate (`guard_text_risk`):** memblokir input perintah berbahaya (`rm -rf`, `format c:`, `del /s /q`, `rd /s /q`).
    * **Esc Takeover (`check_takeover`):** tekan `Esc` kapan saja untuk menghentikan aksi `Desk` seketika.
12. **Precision Tools, Region Crop & Auto-Loop:**
    * **Region Crop & Crop Lock:** pengguna bisa membatasi area baca layar (misalnya papan catur saja), dan `chess_move` mengunci area crop `(0,0)-(1000,1000)` agar tidak tertimpa koordinat tebakan AI.
    * **Auto-Loop:** mode otonom opsional yang memberi nudge berkala ke `gemini-4-live` agar terus bermain/melanjutkan tugas tanpa aba-aba suara terus-menerus.
    * **App & Input Tools:** `open_app`, `open_url`, `switch_app`, `screen_drag`, `screen_scroll`, `screen_paste`, `screen_key`, `screen_wait`.

---

## Cara Build Ulang dari Source
Pastikan Rust toolchain (`1.88+`) sudah terpasang, lalu jalankan dari root folder `livi`:

```powershell
cargo build --release -p isle-windows --offline
```

Output executable akan dihasilkan di `target\release\livi.exe`.

---

## Credits & License
* Modified fork of [zickrian/isle](https://github.com/zickrian/isle), licensed under **GPL-3.0-or-later** (lihat [LICENSE](LICENSE)).
* Desktop automation (`Desk` mode) inspired by [lymvista/deskdive](https://github.com/lymvista/deskdive) (MIT / Apache-2.0).
