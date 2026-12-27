// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 zickrian

use std::time::Duration;

use serde_json::{Value, json};

use super::desk::{
    self, SomMark, capture_som_jpeg_and_marks, execute_tool, frame_hash, log_line,
};
use super::qwen::env_key;
use crate::win::http;

const PLANNER_MODEL: &str = "gemini-3.8-flash";
const TIMEOUT: Duration = Duration::from_secs(45);
const MAX_STEPS: usize = 6;

const PLANNER_SYSTEM: &str = "Kamu adalah Desk Planner (gemini-3.8-flash) yang teliti, logis, dan akurat. \
Tugasmu: menyelesaikan goal user di layar Windows dengan memanggil tool secara presisi.\n\
ATURAN:\n\
1) Pada gambar, setiap elemen UI interaktif diberi kotak & angka [1], [2], ... (Set-of-Mark). \
   Untuk mengklik tombol/menu/chat/link, PRIORITASKAN `click_mark(id)` sesuai nomornya!\n\
2) Jika sedang bermain catur: perhatikan posisi semua bidak, pikirkan taktik & keamanan raja, lalu gunakan `chess_move(from, to)` atau `chess_point(square)`.\n\
3) Jika tool mengembalikan `screen_changed: false`, berarti klik belum berdampak — koreksi pilihanmu di langkah berikutnya.\n\
4) Jika goal sudah selesai (atau menunggu giliran lawan di catur), jawab teks ringkas tanpa memanggil tool lagi.";

pub fn run_goal(goal: &str) -> Result<String, String> {
    let api_key = env_key("GEMINI_API_KEY");
    if api_key.is_empty() {
        return Err("GEMINI_API_KEY belum ada di .env.".into());
    }
    let client = http::client().ok_or_else(|| "Gagal membuat HTTP client.".to_string())?;
    let url = format!(
        "https://generativelanguage.googleapis.com/v1beta/models/{PLANNER_MODEL}:generateContent?key={api_key}"
    );

    let mut action_memory: Vec<String> = Vec::new();
    let mut last_summary = String::new();

    for step in 1..=MAX_STEPS {
        desk::check_takeover_pub()?;
        // Context compaction: capture ONLY the fresh current screenshot with Set-of-Mark badges.
        let (jpeg_b64, marks) = capture_som_jpeg_and_marks()?;
        let marks_text = format_marks(&marks);
        let mem_text = if action_memory.is_empty() {
            "Belum ada aksi sebelumnya.".to_owned()
        } else {
            action_memory.join("\n")
        };

        let prompt = format!(
            "GOAL USER: {goal}\n\
            LANGKAH KE: {step}/{MAX_STEPS}\n\
            RIWAYAT AKSI SEBELUMNYA:\n{mem_text}\n\n\
            DAFTAR SET-OF-MARK DI LAYAR SAAT INI:\n{marks_text}\n\n\
            Pilih 1 tool terbaik berikutnya, atau berikan ringkasan jika goal sudah selesai."
        );

        let mut tools = desk::gemini_tools();
        // Add click_mark to planner's tool declarations.
        if let Some(arr) = tools[0]["functionDeclarations"].as_array_mut() {
            arr.insert(
                0,
                json!({
                    "name": "click_mark",
                    "description": "Mengklik elemen Set-of-Mark bernomor [id] pada gambar secara 100% akurat.",
                    "parameters": {
                        "type": "OBJECT",
                        "properties": {
                            "id": { "type": "STRING", "description": "Nomor ID elemen pada kotak [id]" },
                            "double_click": { "type": "STRING", "description": "true atau false" }
                        },
                        "required": ["id"]
                    }
                }),
            );
        }

        let payload = json!({
            "systemInstruction": { "parts": [{ "text": PLANNER_SYSTEM }] },
            "contents": [{
                "role": "user",
                "parts": [
                    { "inlineData": { "mimeType": "image/jpeg", "data": jpeg_b64 } },
                    { "text": prompt }
                ]
            }],
            "tools": tools,
            "generationConfig": {
                "temperature": 0.2,
                "thinkingConfig": { "thinkingBudget": 1024 }
            }
        })
        .to_string();

        let reply = http::post_json(&client, &url, &[], &payload, TIMEOUT)
            .map_err(|()| "Timeout menghubungi Planner gemini-3.8-flash.".to_string())?;

        if !reply.ok() {
            log_line(&format!("PLANNER HTTP {}: {}", reply.status, reply.body));
            return Err(format!("Planner error HTTP {}", reply.status));
        }

        let val: Value = serde_json::from_str(&reply.body)
            .map_err(|_| "JSON tidak valid dari Planner.".to_string())?;
        let parts = val["candidates"][0]["content"]["parts"]
            .as_array()
            .cloned()
            .unwrap_or_default();

        let mut called_any = false;
        for part in &parts {
            if let Some(fc) = part.get("functionCall") {
                called_any = true;
                let name = fc["name"].as_str().unwrap_or("");
                let args = &fc["args"];
                let hash_before = frame_hash();
                let res = if name == "click_mark" {
                    let id = args["id"]
                        .as_str()
                        .and_then(|s| s.trim().parse::<usize>().ok())
                        .or_else(|| args["id"].as_u64().map(|n| n as usize))
                        .unwrap_or(0);
                    let dbl = args["double_click"]
                        .as_str()
                        .is_some_and(|s| s.eq_ignore_ascii_case("true"));
                    desk::click_som_mark(id, &marks, dbl)
                } else {
                    execute_tool(name, args)
                };
                std::thread::sleep(Duration::from_millis(160));
                let hash_after = frame_hash();
                let changed = hash_before != hash_after;
                let note = format!(
                    "Step {step}: {name}({args}) -> {} (screen_changed={changed})",
                    res["message"]
                        .as_str()
                        .or_else(|| res["error"].as_str())
                        .unwrap_or("ok")
                );
                log_line(&format!("PLANNER {note}"));
                action_memory.push(note.clone());
                last_summary = note;
            } else if let Some(txt) = part["text"].as_str() {
                if !txt.trim().is_empty() {
                    last_summary = txt.trim().to_owned();
                }
            }
        }

        if !called_any {
            break;
        }
    }

    Ok(if last_summary.is_empty() {
        "Selesai.".into()
    } else {
        last_summary
    })
}

fn format_marks(marks: &[SomMark]) -> String {
    if marks.is_empty() {
        return "(tidak ada mark terdeteksi)".into();
    }
    marks
        .iter()
        .take(45)
        .map(|m| format!("[{}] {} ({}) @ ({},{})", m.id, m.name, m.kind, m.nx, m.ny))
        .collect::<Vec<_>>()
        .join("\n")
}
