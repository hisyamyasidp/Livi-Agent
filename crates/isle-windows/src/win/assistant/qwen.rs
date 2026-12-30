// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 zickrian

use std::path::PathBuf;
use std::time::Duration;

use serde_json::{Value, json};

use crate::win::http;

const GROQ_ENDPOINT: &str = "https://api.groq.com/openai/v1/chat/completions";
const QWEN_MODEL: &str = "qwen/qwen3.8-27b";
const TIMEOUT: Duration = Duration::from_secs(30);

const SYSTEM_PROMPT: &str = "You are Livi, a smart, responsive, warm, and cheerful personal desktop AI assistant. \
Always reply in the exact same language the user uses (e.g. English, Indonesian, Japanese, Spanish, etc.). \
Be direct, natural, and concise (1-3 sentences), without complex markdown. \
You share conversation memory with the live voice and video modes.";

#[derive(Debug, Clone)]
pub struct Turn {
    pub is_user: bool,
    pub text: String,
}

/// Reads an env var from the process environment or a `.env` file next to `isle.exe` / current dir.
pub fn env_key(name: &str) -> String {
    if let Ok(val) = std::env::var(name) {
        let clean = clean_env(&val);
        if !clean.is_empty() {
            return clean;
        }
    }
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        candidates.push(dir.join(".env"));
        // Also check repo root when running from target\release or target\debug.
        if let Some(p1) = dir.parent().and_then(|p| p.parent()) {
            candidates.push(p1.join(".env"));
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd.join(".env"));
        candidates.push(cwd.join("isle").join(".env"));
    }
    for path in candidates {
        if let Ok(content) = std::fs::read_to_string(&path) {
            for line in content.lines() {
                let line = line.trim();
                if line.is_empty() || line.starts_with('#') {
                    continue;
                }
                if let Some((k, v)) = line.split_once('=')
                    && k.trim() == name
                {
                    let clean = clean_env(v);
                    if !clean.is_empty() {
                        return clean;
                    }
                }
            }
        }
    }
    String::new()
}

fn clean_env(val: &str) -> String {
    val.trim()
        .trim_matches('"')
        .trim_matches('\'')
        .trim()
        .to_owned()
}

fn strip_think(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut rest = raw;
    while let Some(start) = rest.find("<think>") {
        out.push_str(&rest[..start]);
        if let Some(end) = rest[start..].find("</think>") {
            rest = &rest[start + end + "</think>".len()..];
        } else {
            rest = "";
            break;
        }
    }
    out.push_str(rest);
    out.trim().to_owned()
}

pub fn ask(history: &[Turn], prompt: &str) -> Result<String, String> {
    let key = env_key("GROQ_API_KEY");
    if key.is_empty() {
        return Err("GROQ_API_KEY belum ada di .env.".into());
    }
    let mut messages = vec![json!({ "role": "system", "content": SYSTEM_PROMPT })];
    let start = history.len().saturating_sub(24);
    for turn in &history[start..] {
        if turn.text.trim().is_empty() {
            continue;
        }
        messages.push(json!({
            "role": if turn.is_user { "user" } else { "assistant" },
            "content": turn.text,
        }));
    }
    messages.push(json!({ "role": "user", "content": prompt }));

    let payload = json!({
        "model": QWEN_MODEL,
        "messages": messages,
        "temperature": 0.7,
        "max_tokens": 1024,
    })
    .to_string();

    let client = http::client().ok_or_else(|| "Could not create HTTP client.".to_string())?;
    let auth = format!("Bearer {key}");
    let reply = http::post_json(
        &client,
        GROQ_ENDPOINT,
        &[("Authorization", auth.as_str())],
        &payload,
        TIMEOUT,
    )
    .map_err(|()| "Gagal menghubungi Groq API (timeout atau offline).".to_string())?;

    if !reply.ok() {
        let msg = serde_json::from_str::<Value>(&reply.body)
            .ok()
            .and_then(|v| v["error"]["message"].as_str().map(str::to_owned))
            .unwrap_or_else(|| format!("Groq API error HTTP {}", reply.status));
        return Err(msg);
    }

    let parsed: Value = serde_json::from_str(&reply.body)
        .map_err(|_| "Invalid JSON from Groq API.".to_string())?;
    let raw = parsed["choices"][0]["message"]["content"]
        .as_str()
        .unwrap_or("");
    let content = strip_think(raw);
    if content.is_empty() {
        return Err("Groq mengembalikan respons kosong.".into());
    }
    Ok(content)
}
