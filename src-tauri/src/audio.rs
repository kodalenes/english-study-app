use base64::{engine::general_purpose::STANDARD, Engine as _};
use serde::Deserialize;
use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use crate::db::app_data_dir;
use crate::models::AudioPayload;

#[derive(Deserialize)]
struct DictEntry {
    phonetics: Option<Vec<DictPhonetic>>,
}

#[derive(Deserialize)]
struct DictPhonetic {
    audio: Option<String>,
}

fn cache_file_path(word: &str, accent: &str) -> PathBuf {
    let cache_dir = app_data_dir().join("audio_cache");
    let _ = fs::create_dir_all(&cache_dir);
    let slug: String = word
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect();
    cache_dir.join(format!("{}_{}.mp3", slug, accent.to_lowercase()))
}

/// Hybrid pronunciation loader:
/// 1. Checks local disk cache first (instant, offline)
/// 2. Fetches human MP3 from Free Dictionary API and caches to disk
/// 3. Falls back cleanly to `tts_fallback` so the frontend uses Windows offline TTS
pub async fn get_pronunciation_audio(word: &str, accent: &str) -> AudioPayload {
    let path = cache_file_path(word, accent);
    if let Ok(bytes) = fs::read(&path) {
        if !bytes.is_empty() {
            return AudioPayload {
                source: "cache".into(),
                data_url: Some(format!("data:audio/mpeg;base64,{}", STANDARD.encode(bytes))),
            };
        }
    }

    // Multi-word phrasal verbs / conjunctions rarely have single MP3 files on Free Dictionary API
    let lookup_term = word.trim();
    if lookup_term.is_empty() || lookup_term.contains(' ') {
        return AudioPayload {
            source: "tts_fallback".into(),
            data_url: None,
        };
    }

    let client = match reqwest::Client::builder()
        .timeout(Duration::from_secs(4))
        .build()
    {
        Ok(c) => c,
        Err(_) => {
            return AudioPayload {
                source: "tts_fallback".into(),
                data_url: None,
            }
        }
    };

    let url = format!(
        "https://api.dictionaryapi.dev/api/v2/entries/en/{}",
        lookup_term.to_lowercase()
    );

    let entries = match client.get(&url).send().await {
        Ok(resp) if resp.status().is_success() => resp.json::<Vec<DictEntry>>().await.ok(),
        _ => None,
    };

    let preferred_tag = if accent.eq_ignore_ascii_case("uk") {
        "-uk.mp3"
    } else {
        "-us.mp3"
    };

    let mut chosen_audio_url: Option<String> = None;
    if let Some(list) = entries {
        let mut fallback_url: Option<String> = None;
        for entry in list {
            if let Some(phonetics) = entry.phonetics {
                for p in phonetics {
                    if let Some(a) = p.audio {
                        let trimmed = a.trim();
                        if trimmed.starts_with("http") {
                            if trimmed.ends_with(preferred_tag) {
                                chosen_audio_url = Some(trimmed.to_string());
                                break;
                            } else if fallback_url.is_none() {
                                fallback_url = Some(trimmed.to_string());
                            }
                        }
                    }
                }
            }
            if chosen_audio_url.is_some() {
                break;
            }
        }
        if chosen_audio_url.is_none() {
            chosen_audio_url = fallback_url;
        }
    }

    if let Some(audio_url) = chosen_audio_url {
        if let Ok(resp) = client.get(&audio_url).send().await {
            if resp.status().is_success() {
                if let Ok(bytes) = resp.bytes().await {
                    if !bytes.is_empty() {
                        let _ = fs::write(&path, &bytes);
                        return AudioPayload {
                            source: "fetched".into(),
                            data_url: Some(format!(
                                "data:audio/mpeg;base64,{}",
                                STANDARD.encode(&bytes)
                            )),
                        };
                    }
                }
            }
        }
    }

    AudioPayload {
        source: "tts_fallback".into(),
        data_url: None,
    }
}
