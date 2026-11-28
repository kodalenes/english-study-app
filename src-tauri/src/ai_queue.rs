use chrono::Utc;
use rusqlite::params;
use serde_json::json;
use std::time::Duration;
use tauri::{AppHandle, Emitter};

use crate::db::{get_settings, open_connection};
use crate::models::AiFeedback;

/// Spawns a lightweight background worker that processes queued sentences
/// asynchronously without ever blocking the user's vocabulary study session.
pub fn spawn_ai_worker(app_handle: AppHandle) {
    tauri::async_runtime::spawn(async move {
        loop {
            if let Err(err) = process_next_queued_sentence(&app_handle).await {
                eprintln!("[ai_queue] worker tick error: {}", err);
            }
            tokio::time::sleep(Duration::from_secs(3)).await;
        }
    });
}

async fn process_next_queued_sentence(app_handle: &AppHandle) -> Result<(), String> {
    let job: Option<(i64, String, String, String, String)> = {
        let conn = open_connection()?;
        let settings = get_settings(&conn)?;
        if !settings.ai_feedback_enabled || settings.gemini_api_key.trim().is_empty() {
            return Ok(());
        }

        let mut stmt = conn
            .prepare(
                "SELECT s.id, w.lemma, w.pos, w.en_definition, s.user_sentence
                 FROM sentence_entries s
                 JOIN words w ON w.id = s.word_id
                 WHERE s.ai_status = 'queued'
                 ORDER BY s.id ASC
                 LIMIT 1",
            )
            .map_err(|e| e.to_string())?;

        let found = stmt
            .query_row([], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, String>(4)?,
                ))
            })
            .ok();

        if let Some((id, _, _, _, _)) = &found {
            let _ = conn.execute(
                "UPDATE sentence_entries SET ai_status = 'processing' WHERE id = ?1",
                params![id],
            );
        }
        found
    };

    let Some((entry_id, lemma, pos, en_def, user_sentence)) = job else {
        return Ok(());
    };

    let api_key = {
        let conn = open_connection()?;
        get_settings(&conn)?.gemini_api_key
    };

    match call_gemini_feedback(&api_key, &lemma, &pos, &en_def, &user_sentence).await {
        Ok(feedback) => {
            let conn = open_connection()?;
            let now = Utc::now().to_rfc3339();
            let fb_json = serde_json::to_string(&feedback).unwrap_or_default();
            conn.execute(
                "UPDATE sentence_entries
                 SET ai_status = 'done', ai_feedback_json = ?1, ai_error = NULL, is_read = 0, reviewed_at = ?2
                 WHERE id = ?3",
                params![fb_json, now, entry_id],
            )
            .map_err(|e| e.to_string())?;

            let _ = app_handle.emit(
                "ai-feedback-ready",
                json!({ "entryId": entry_id, "wordLemma": lemma, "status": "done" }),
            );
        }
        Err(err) => {
            let conn = open_connection()?;
            conn.execute(
                "UPDATE sentence_entries
                 SET ai_status = 'failed', ai_error = ?1, is_read = 0
                 WHERE id = ?2",
                params![err, entry_id],
            )
            .map_err(|e| e.to_string())?;

            let _ = app_handle.emit(
                "ai-feedback-ready",
                json!({ "entryId": entry_id, "wordLemma": lemma, "status": "failed" }),
            );
        }
    }

    Ok(())
}

async fn call_gemini_feedback(
    api_key: &str,
    lemma: &str,
    pos: &str,
    en_def: &str,
    user_sentence: &str,
) -> Result<AiFeedback, String> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(20))
        .build()
        .map_err(|e| e.to_string())?;

    let prompt = format!(
        "You are an expert English academic writing tutor for the Turkish YÖKDİL Fen Bilimleri (Science & Engineering) exam.\n\
        Target word: \"{}\" ({})\n\
        English definition: {}\n\
        Student's sentence: \"{}\"\n\n\
        Evaluate the student's sentence strictly and return ONLY valid JSON matching this schema:\n\
        {{\n\
          \"grammarScore\": <integer 0-100>,\n\
          \"naturalnessScore\": <integer 0-100>,\n\
          \"isUsageCorrect\": <boolean>,\n\
          \"correctedSentence\": \"<improved or corrected academic English sentence>\",\n\
          \"explanationTr\": \"<concise 1-2 sentence explanation in Turkish about grammar and word usage>\",\n\
          \"academicTip\": \"<short 1-sentence YÖKDİL Fen academic collocation or structure tip in Turkish>\"\n\
        }}",
        lemma, pos, en_def, user_sentence
    );

    let url = format!(
        "https://generativelanguage.googleapis.com/v1beta/models/gemini-2.5-flash:generateContent?key={}",
        api_key.trim()
    );

    let body = json!({
        "contents": [{ "parts": [{ "text": prompt }] }],
        "generationConfig": {
            "responseMimeType": "application/json",
            "temperature": 0.2
        }
    });

    let resp = client
        .post(&url)
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("Ağ hatası: {}", e))?;

    if !resp.status().is_success() {
        let code = resp.status();
        let text = resp.text().await.unwrap_or_default();
        return Err(format!("Gemini API hatası ({}): {}", code, text.chars().take(180).collect::<String>()));
    }

    let payload: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
    let raw_text = payload["candidates"][0]["content"]["parts"][0]["text"]
        .as_str()
        .ok_or_else(|| "Gemini yanıtı boş döndü.".to_string())?;

    let cleaned = raw_text
        .trim()
        .trim_start_matches("```json")
        .trim_start_matches("```")
        .trim_end_matches("```")
        .trim();

    serde_json::from_str::<AiFeedback>(cleaned)
        .map_err(|e| format!("AI JSON ayrıştırma hatası: {}", e))
}
