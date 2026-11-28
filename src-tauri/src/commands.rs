use chrono::{Duration, Local, NaiveDate, Utc};
use rusqlite::params;
use serde::{Deserialize, Serialize};

use crate::audio;
use crate::db::{
    get_settings, get_word_by_id, get_word_progress, insert_custom_word, list_curriculum_topics,
    list_sentences, list_tasks_for_date, load_diagnostic_questions, open_connection, row_to_word,
    save_settings,
};
use crate::diagnostic::evaluate_diagnostic;
use crate::fsrs::schedule_review;
use crate::models::{
    AppSettings, AudioPayload, CurriculumTopic, DailyTask, DashboardSummary, DiagnosticQuestion,
    DiagnosticResult, DiagnosticSubmission, LocalValidationResult, NewWordInput, SentenceEntry,
    StudyCard, Word, WordProgress,
};
use crate::planner::{compute_topic_priority, generate_default_daily_tasks};
use crate::validator::validate_sentence_locally;

fn today_iso() -> String {
    Local::now().format("%Y-%m-%d").to_string()
}

fn ensure_today_tasks(conn: &rusqlite::Connection) -> Result<Vec<DailyTask>, String> {
    let today = today_iso();
    let existing = list_tasks_for_date(conn, &today)?;
    if !existing.is_empty() {
        return Ok(existing);
    }

    let topics = list_curriculum_topics(conn)?;
    let settings = get_settings(conn)?;
    let now_utc = Utc::now();
    let now_str = now_utc.to_rfc3339();
    let due_words: i32 = conn
        .query_row(
            "SELECT COUNT(*) FROM word_progress WHERE state IN ('learning','review','relearning') AND due_at <= ?1",
            params![now_str],
            |r| r.get(0),
        )
        .unwrap_or(0);

    let generated = generate_default_daily_tasks(&today, &topics, &settings, due_words, now_utc);
    for t in generated {
        conn.execute(
            "INSERT INTO daily_tasks (task_date, topic_id, title, description, task_type, estimated_minutes, is_default_generated, is_completed, sort_order, user_notes)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, 1, 0, ?7, '')",
            params![
                t.task_date,
                t.topic_id,
                t.title,
                t.description,
                t.task_type,
                t.estimated_minutes,
                t.sort_order
            ],
        )
        .map_err(|e| e.to_string())?;
    }

    list_tasks_for_date(conn, &today)
}

#[tauri::command]
pub fn get_dashboard_summary() -> Result<DashboardSummary, String> {
    let conn = open_connection()?;
    let settings = get_settings(&conn)?;
    let tasks_today = ensure_today_tasks(&conn)?;
    let now = Utc::now();
    let now_str = now.to_rfc3339();
    let today_prefix = today_iso();

    let due_words_count: i32 = conn
        .query_row(
            "SELECT COUNT(*) FROM word_progress WHERE state IN ('learning','review','relearning') AND due_at <= ?1",
            params![now_str],
            |r| r.get(0),
        )
        .unwrap_or(0);

    let new_words_available: i32 = conn
        .query_row(
            "SELECT COUNT(*) FROM word_progress WHERE state = 'new'",
            [],
            |r| r.get(0),
        )
        .unwrap_or(0);

    let reviewed_today: i32 = conn
        .query_row(
            "SELECT COUNT(*) FROM review_logs WHERE substr(reviewed_at, 1, 10) = ?1",
            params![today_prefix],
            |r| r.get(0),
        )
        .unwrap_or(0);

    let total_words: i32 = conn
        .query_row("SELECT COUNT(*) FROM words", [], |r| r.get(0))
        .unwrap_or(0);

    let mastered_words: i32 = conn
        .query_row(
            "SELECT COUNT(*) FROM word_progress WHERE state = 'known' OR (state = 'review' AND stability >= 14.0)",
            [],
            |r| r.get(0),
        )
        .unwrap_or(0);

    let unread_ai_feedback: i32 = conn
        .query_row(
            "SELECT COUNT(*) FROM sentence_entries WHERE ai_status IN ('done','failed') AND is_read = 0",
            [],
            |r| r.get(0),
        )
        .unwrap_or(0);

    let pending_ai_queue: i32 = conn
        .query_row(
            "SELECT COUNT(*) FROM sentence_entries WHERE ai_status IN ('queued','processing')",
            [],
            |r| r.get(0),
        )
        .unwrap_or(0);

    let has_taken_diagnostic: bool = conn
        .query_row("SELECT COUNT(*) FROM diagnostic_runs", [], |r| r.get::<_, i64>(0))
        .unwrap_or(0)
        > 0;

    let streak_days = compute_streak_days(&conn);

    let days_until_exam = settings
        .exam_date
        .as_deref()
        .and_then(|d| NaiveDate::parse_from_str(d, "%Y-%m-%d").ok())
        .map(|exam_d| (exam_d - Local::now().date_naive()).num_days());

    let mut topics = list_curriculum_topics(&conn)?;
    topics.sort_by(|a, b| {
        compute_topic_priority(b, now)
            .partial_cmp(&compute_topic_priority(a, now))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let top_priority_topics = topics.into_iter().take(3).collect();

    Ok(DashboardSummary {
        due_words_count,
        new_words_available,
        reviewed_today,
        total_words,
        mastered_words,
        streak_days,
        unread_ai_feedback,
        pending_ai_queue,
        days_until_exam,
        tasks_today,
        top_priority_topics,
        has_taken_diagnostic,
    })
}

fn compute_streak_days(conn: &rusqlite::Connection) -> i32 {
    let mut stmt = match conn.prepare(
        "SELECT DISTINCT substr(reviewed_at, 1, 10) AS d FROM review_logs ORDER BY d DESC LIMIT 60",
    ) {
        Ok(s) => s,
        Err(_) => return 0,
    };

    let dates: Vec<String> = stmt
        .query_map([], |r| r.get::<_, String>(0))
        .map(|iter| iter.flatten().collect())
        .unwrap_or_default();

    if dates.is_empty() {
        return 0;
    }

    let today = Local::now().date_naive();
    let mut streak = 0;
    let mut cursor = today;

    if dates[0] != today.format("%Y-%m-%d").to_string() {
        let yesterday = today - Duration::days(1);
        if dates[0] != yesterday.format("%Y-%m-%d").to_string() {
            return 0;
        }
        cursor = yesterday;
    }

    for d_str in dates {
        if d_str == cursor.format("%Y-%m-%d").to_string() {
            streak += 1;
            cursor -= Duration::days(1);
        } else {
            break;
        }
    }
    streak
}

#[tauri::command]
pub fn get_study_queue(limit: Option<i32>) -> Result<Vec<StudyCard>, String> {
    let conn = open_connection()?;
    let settings = get_settings(&conn)?;
    let max_cards = limit.unwrap_or(20).clamp(1, 50);
    let now_str = Utc::now().to_rfc3339();

    let mut word_ids: Vec<i64> = Vec::new();

    // 1. Due review/learning words first
    {
        let mut stmt = conn
            .prepare(
                "SELECT wp.word_id FROM word_progress wp
                 JOIN words w ON w.id = wp.word_id
                 WHERE wp.state IN ('relearning','learning','review') AND wp.due_at <= ?1
                 ORDER BY wp.due_at ASC LIMIT ?2",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![now_str, max_cards], |r| r.get::<_, i64>(0))
            .map_err(|e| e.to_string())?;
        for id in rows.flatten() {
            word_ids.push(id);
        }
    }

    // 2. Fill remaining quota with high-frequency new words (Tier 1 -> Tier 2 -> Tier 3)
    let remaining_slots = (max_cards - word_ids.len() as i32).max(0);
    let new_limit = remaining_slots.min(settings.daily_new_words);
    if new_limit > 0 {
        let mut stmt = conn
            .prepare(
                "SELECT wp.word_id FROM word_progress wp
                 JOIN words w ON w.id = wp.word_id
                 WHERE wp.state = 'new'
                 ORDER BY w.frequency_tier ASC, w.id ASC LIMIT ?1",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![new_limit], |r| r.get::<_, i64>(0))
            .map_err(|e| e.to_string())?;
        for id in rows.flatten() {
            if !word_ids.contains(&id) {
                word_ids.push(id);
            }
        }
    }

    let mut cards = Vec::new();
    for wid in word_ids {
        let word = get_word_by_id(&conn, wid)?;
        let progress = get_word_progress(&conn, wid)?;
        let recent_sentences = list_sentences(&conn, Some(wid), 3)?;
        cards.push(StudyCard {
            word,
            progress,
            recent_sentences,
        });
    }
    Ok(cards)
}

#[tauri::command]
pub fn submit_word_review(word_id: i64, rating: i32) -> Result<WordProgress, String> {
    let conn = open_connection()?;
    let current = get_word_progress(&conn, word_id)?;
    let now = Utc::now();
    let updated = schedule_review(&current, rating, now);

    conn.execute(
        "UPDATE word_progress
         SET state = ?1, stability = ?2, difficulty = ?3, elapsed_days = ?4,
             scheduled_days = ?5, reps = ?6, lapses = ?7, due_at = ?8, last_review_at = ?9
         WHERE word_id = ?10",
        params![
            updated.state,
            updated.stability,
            updated.difficulty,
            updated.elapsed_days,
            updated.scheduled_days,
            updated.reps,
            updated.lapses,
            updated.due_at,
            updated.last_review_at,
            word_id
        ],
    )
    .map_err(|e| e.to_string())?;

    conn.execute(
        "INSERT INTO review_logs (word_id, rating, reviewed_at) VALUES (?1, ?2, ?3)",
        params![word_id, rating.clamp(1, 4), Local::now().to_rfc3339()],
    )
    .map_err(|e| e.to_string())?;

    Ok(updated)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SentenceSubmitResponse {
    pub entry: SentenceEntry,
    pub validation: LocalValidationResult,
    pub queued_for_ai: bool,
}

#[tauri::command]
pub fn validate_sentence_preview(word_id: i64, sentence: String) -> Result<LocalValidationResult, String> {
    let conn = open_connection()?;
    let word = get_word_by_id(&conn, word_id)?;
    Ok(validate_sentence_locally(&word, &sentence))
}

#[tauri::command]
pub fn submit_user_sentence(
    word_id: i64,
    sentence: String,
    request_ai_feedback: bool,
) -> Result<SentenceSubmitResponse, String> {
    let conn = open_connection()?;
    let word = get_word_by_id(&conn, word_id)?;
    let settings = get_settings(&conn)?;

    let validation = validate_sentence_locally(&word, &sentence);
    let checks_json = serde_json::to_string(&validation.checks).unwrap_or_else(|_| "[]".into());

    let can_queue_ai = request_ai_feedback
        && settings.ai_feedback_enabled
        && !settings.gemini_api_key.trim().is_empty()
        && !sentence.trim().is_empty();

    let ai_status = if can_queue_ai { "queued" } else { "none" };
    let now = Utc::now().to_rfc3339();

    conn.execute(
        "INSERT INTO sentence_entries (word_id, user_sentence, local_score, local_checks_json, ai_status, is_read, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, 1, ?6)",
        params![
            word_id,
            sentence.trim(),
            validation.score,
            checks_json,
            ai_status,
            now
        ],
    )
    .map_err(|e| e.to_string())?;

    let entry_id = conn.last_insert_rowid();
    let entry = SentenceEntry {
        id: entry_id,
        word_id,
        word_lemma: word.lemma,
        user_sentence: sentence.trim().to_string(),
        local_score: validation.score,
        local_checks: validation.checks.clone(),
        ai_status: ai_status.to_string(),
        ai_feedback: None,
        ai_error: None,
        is_read: true,
        created_at: now,
        reviewed_at: None,
    };

    Ok(SentenceSubmitResponse {
        entry,
        validation,
        queued_for_ai: can_queue_ai,
    })
}

#[tauri::command]
pub fn get_sentence_history(limit: Option<i32>) -> Result<Vec<SentenceEntry>, String> {
    let conn = open_connection()?;
    list_sentences(&conn, None, limit.unwrap_or(100).clamp(1, 500))
}

#[tauri::command]
pub fn mark_all_ai_feedback_read() -> Result<(), String> {
    let conn = open_connection()?;
    conn.execute("UPDATE sentence_entries SET is_read = 1 WHERE is_read = 0", [])
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub async fn get_word_pronunciation(word: String) -> Result<AudioPayload, String> {
    let accent = {
        let conn = open_connection()?;
        get_settings(&conn)?.audio_accent
    };
    Ok(audio::get_pronunciation_audio(&word, &accent).await)
}

#[tauri::command]
pub fn get_curriculum() -> Result<Vec<CurriculumTopic>, String> {
    let conn = open_connection()?;
    list_curriculum_topics(&conn)
}

#[tauri::command]
pub fn toggle_curriculum_subtopic(topic_id: String, subtopic_id: String) -> Result<CurriculumTopic, String> {
    let conn = open_connection()?;
    let topics = list_curriculum_topics(&conn)?;
    let mut target = topics
        .into_iter()
        .find(|t| t.id == topic_id)
        .ok_or_else(|| "Konu bulunamadı.".to_string())?;

    for s in &mut target.subtopics {
        if s.id == subtopic_id {
            s.done = !s.done;
        }
    }
    let done_count = target.subtopics.iter().filter(|s| s.done).count() as i32;
    let total = target.subtopics.len().max(1) as i32;
    let completion_pct = ((done_count as f64 / total as f64) * 100.0).round() as i32;
    let new_mastery = target.mastery_score.max(completion_pct);
    let now = Utc::now().to_rfc3339();

    conn.execute(
        "UPDATE curriculum_topics
         SET subtopics_json = ?1, completed_units = ?2, mastery_score = ?3, last_studied_at = ?4
         WHERE id = ?5",
        params![
            serde_json::to_string(&target.subtopics).unwrap_or_else(|_| "[]".into()),
            done_count,
            new_mastery,
            now,
            topic_id
        ],
    )
    .map_err(|e| e.to_string())?;

    target.completed_units = done_count;
    target.mastery_score = new_mastery;
    target.last_studied_at = Some(now);
    Ok(target)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskInput {
    pub id: Option<i64>,
    pub task_date: Option<String>,
    pub topic_id: Option<String>,
    pub title: String,
    pub description: String,
    pub task_type: String,
    pub estimated_minutes: i32,
    pub user_notes: Option<String>,
}

#[tauri::command]
pub fn get_daily_tasks(date: Option<String>) -> Result<Vec<DailyTask>, String> {
    let conn = open_connection()?;
    let d = date.unwrap_or_else(today_iso);
    if d == today_iso() {
        ensure_today_tasks(&conn)
    } else {
        list_tasks_for_date(&conn, &d)
    }
}

#[tauri::command]
pub fn save_daily_task(input: TaskInput) -> Result<Vec<DailyTask>, String> {
    let conn = open_connection()?;
    let task_date = input.task_date.unwrap_or_else(today_iso);
    let mins = input.estimated_minutes.clamp(5, 180);

    if let Some(id) = input.id {
        conn.execute(
            "UPDATE daily_tasks
             SET title = ?1, description = ?2, topic_id = ?3, task_type = ?4,
                 estimated_minutes = ?5, user_notes = ?6, is_default_generated = 0
             WHERE id = ?7",
            params![
                input.title.trim(),
                input.description.trim(),
                input.topic_id,
                input.task_type,
                mins,
                input.user_notes.unwrap_or_default(),
                id
            ],
        )
        .map_err(|e| e.to_string())?;
    } else {
        let next_order: i32 = conn
            .query_row(
                "SELECT COALESCE(MAX(sort_order), 0) + 1 FROM daily_tasks WHERE task_date = ?1",
                params![task_date],
                |r| r.get(0),
            )
            .unwrap_or(1);

        conn.execute(
            "INSERT INTO daily_tasks (task_date, topic_id, title, description, task_type, estimated_minutes, is_default_generated, is_completed, sort_order, user_notes)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, 0, 0, ?7, ?8)",
            params![
                task_date,
                input.topic_id,
                input.title.trim(),
                input.description.trim(),
                input.task_type,
                mins,
                next_order,
                input.user_notes.unwrap_or_default()
            ],
        )
        .map_err(|e| e.to_string())?;
    }

    list_tasks_for_date(&conn, &task_date)
}

#[tauri::command]
pub fn toggle_daily_task(task_id: i64) -> Result<Vec<DailyTask>, String> {
    let conn = open_connection()?;
    let task_date: String = conn
        .query_row(
            "SELECT task_date FROM daily_tasks WHERE id = ?1",
            params![task_id],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;

    conn.execute(
        "UPDATE daily_tasks SET is_completed = CASE WHEN is_completed = 1 THEN 0 ELSE 1 END WHERE id = ?1",
        params![task_id],
    )
    .map_err(|e| e.to_string())?;

    list_tasks_for_date(&conn, &task_date)
}

#[tauri::command]
pub fn delete_daily_task(task_id: i64) -> Result<Vec<DailyTask>, String> {
    let conn = open_connection()?;
    let task_date: String = conn
        .query_row(
            "SELECT task_date FROM daily_tasks WHERE id = ?1",
            params![task_id],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;

    conn.execute("DELETE FROM daily_tasks WHERE id = ?1", params![task_id])
        .map_err(|e| e.to_string())?;

    list_tasks_for_date(&conn, &task_date)
}

#[tauri::command]
pub fn regenerate_today_tasks() -> Result<Vec<DailyTask>, String> {
    let conn = open_connection()?;
    let today = today_iso();
    conn.execute(
        "DELETE FROM daily_tasks WHERE task_date = ?1 AND is_default_generated = 1",
        params![today],
    )
    .map_err(|e| e.to_string())?;

    let topics = list_curriculum_topics(&conn)?;
    let settings = get_settings(&conn)?;
    let now_utc = Utc::now();
    let due_words: i32 = conn
        .query_row(
            "SELECT COUNT(*) FROM word_progress WHERE state IN ('learning','review','relearning') AND due_at <= ?1",
            params![now_utc.to_rfc3339()],
            |r| r.get(0),
        )
        .unwrap_or(0);

    let generated = generate_default_daily_tasks(&today, &topics, &settings, due_words, now_utc);
    for t in generated {
        conn.execute(
            "INSERT INTO daily_tasks (task_date, topic_id, title, description, task_type, estimated_minutes, is_default_generated, is_completed, sort_order, user_notes)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, 1, 0, ?7, '')",
            params![
                t.task_date,
                t.topic_id,
                t.title,
                t.description,
                t.task_type,
                t.estimated_minutes,
                t.sort_order
            ],
        )
        .map_err(|e| e.to_string())?;
    }

    list_tasks_for_date(&conn, &today)
}

#[tauri::command]
pub fn get_diagnostic_questions() -> Result<Vec<DiagnosticQuestion>, String> {
    load_diagnostic_questions()
}

#[tauri::command]
pub fn submit_diagnostic_test(submission: DiagnosticSubmission) -> Result<DiagnosticResult, String> {
    let conn = open_connection()?;
    let questions = load_diagnostic_questions()?;
    let topics = list_curriculum_topics(&conn)?;
    let eval = evaluate_diagnostic(&questions, &submission, &topics);

    // 1. Calibrate curriculum topic mastery scores
    for ts in &eval.topic_scores {
        let calibrated = ts.score.clamp(15, 95);
        conn.execute(
            "UPDATE curriculum_topics SET mastery_score = ?1 WHERE id = ?2",
            params![calibrated, ts.topic_id],
        )
        .map_err(|e| e.to_string())?;
    }

    // 2. Calibrate already-mastered vocabulary tiers (push to longer review interval)
    let mut words_marked_known = 0;
    let future_due = (Utc::now() + Duration::days(21)).to_rfc3339();
    for tier in &eval.mastered_vocab_tiers {
        let affected = conn
            .execute(
                "UPDATE word_progress
                 SET state = 'known', stability = 21.0, scheduled_days = 21.0, due_at = ?1
                 WHERE state = 'new' AND word_id IN (SELECT id FROM words WHERE frequency_tier = ?2)",
                params![future_due, tier],
            )
            .unwrap_or(0);
        words_marked_known += affected as i32;
    }

    // 3. Update recommended daily new words in settings
    let mut settings = get_settings(&conn)?;
    settings.daily_new_words = eval.recommended_daily_words;
    save_settings(&conn, &settings)?;

    // 4. Record diagnostic run
    let now = Utc::now().to_rfc3339();
    conn.execute(
        "INSERT INTO diagnostic_runs (taken_at, overall_score, estimated_band, recommended_daily_words, vocab_tier_scores_json, topic_scores_json, priority_topics_json, words_marked_known)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            now,
            eval.overall_score,
            eval.estimated_band,
            eval.recommended_daily_words,
            serde_json::to_string(&eval.vocab_tier_scores).unwrap_or_else(|_| "[]".into()),
            serde_json::to_string(&eval.topic_scores).unwrap_or_else(|_| "[]".into()),
            serde_json::to_string(&eval.priority_topics).unwrap_or_else(|_| "[]".into()),
            words_marked_known
        ],
    )
    .map_err(|e| e.to_string())?;
    let run_id = conn.last_insert_rowid();

    // 5. Refresh default today tasks with newly calibrated priorities
    let _ = regenerate_today_tasks();

    Ok(DiagnosticResult {
        id: run_id,
        taken_at: now,
        overall_score: eval.overall_score,
        estimated_band: eval.estimated_band,
        recommended_daily_words: eval.recommended_daily_words,
        vocab_tier_scores: eval.vocab_tier_scores,
        topic_scores: eval.topic_scores,
        priority_topics: eval.priority_topics,
        words_marked_known,
    })
}

#[tauri::command]
pub fn get_latest_diagnostic_result() -> Result<Option<DiagnosticResult>, String> {
    let conn = open_connection()?;
    let mut stmt = conn
        .prepare(
            "SELECT id, taken_at, overall_score, estimated_band, recommended_daily_words,
                    vocab_tier_scores_json, topic_scores_json, priority_topics_json, words_marked_known
             FROM diagnostic_runs ORDER BY id DESC LIMIT 1",
        )
        .map_err(|e| e.to_string())?;

    let found = stmt
        .query_row([], |r| {
            let vt: String = r.get(5)?;
            let ts: String = r.get(6)?;
            let pt: String = r.get(7)?;
            Ok(DiagnosticResult {
                id: r.get(0)?,
                taken_at: r.get(1)?,
                overall_score: r.get(2)?,
                estimated_band: r.get(3)?,
                recommended_daily_words: r.get(4)?,
                vocab_tier_scores: serde_json::from_str(&vt).unwrap_or_default(),
                topic_scores: serde_json::from_str(&ts).unwrap_or_default(),
                priority_topics: serde_json::from_str(&pt).unwrap_or_default(),
                words_marked_known: r.get(8)?,
            })
        })
        .ok();
    Ok(found)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WordWithProgress {
    pub word: Word,
    pub progress: WordProgress,
}

#[tauri::command]
pub fn list_all_words(search: Option<String>, pos_filter: Option<String>) -> Result<Vec<WordWithProgress>, String> {
    let conn = open_connection()?;
    let mut stmt = conn
        .prepare(
            "SELECT id, lemma, pos, ipa, en_definition, en_synonyms_json, tr_meaning, example_en, example_tr,
                    collocations_json, inflections_json, frequency_tier, audio_url, is_custom
             FROM words ORDER BY frequency_tier ASC, lemma ASC",
        )
        .map_err(|e| e.to_string())?;

    let q = search.unwrap_or_default().trim().to_lowercase();
    let pos = pos_filter.unwrap_or_default().trim().to_lowercase();

    let words: Vec<Word> = stmt
        .query_map([], row_to_word)
        .map_err(|e| e.to_string())?
        .flatten()
        .filter(|w| {
            let match_pos = pos.is_empty() || pos == "all" || w.pos.to_lowercase() == pos;
            let match_q = q.is_empty()
                || w.lemma.to_lowercase().contains(&q)
                || w.en_definition.to_lowercase().contains(&q)
                || w.tr_meaning.to_lowercase().contains(&q);
            match_pos && match_q
        })
        .collect();

    let mut out = Vec::with_capacity(words.len());
    for word in words {
        let progress = get_word_progress(&conn, word.id)?;
        out.push(WordWithProgress { word, progress });
    }
    Ok(out)
}

#[tauri::command]
pub fn add_custom_word(input: NewWordInput) -> Result<Word, String> {
    let conn = open_connection()?;
    insert_custom_word(&conn, &input)
}

#[tauri::command]
pub fn export_words_json() -> Result<String, String> {
    let conn = open_connection()?;
    let mut stmt = conn
        .prepare(
            "SELECT id, lemma, pos, ipa, en_definition, en_synonyms_json, tr_meaning, example_en, example_tr,
                    collocations_json, inflections_json, frequency_tier, audio_url, is_custom
             FROM words ORDER BY id ASC",
        )
        .map_err(|e| e.to_string())?;
    let words: Vec<Word> = stmt
        .query_map([], row_to_word)
        .map_err(|e| e.to_string())?
        .flatten()
        .collect();
    serde_json::to_string_pretty(&words).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn import_words_payload(format: String, content: String) -> Result<i32, String> {
    let conn = open_connection()?;
    let mut imported = 0;

    if format.eq_ignore_ascii_case("json") {
        let items: Vec<NewWordInput> = serde_json::from_str(&content)
            .map_err(|e| format!("JSON biçimi geçersiz: {}", e))?;
        for item in items {
            if insert_custom_word(&conn, &item).is_ok() {
                imported += 1;
            }
        }
    } else {
        // CSV format: lemma,pos,ipa,enDefinition,trMeaning,exampleEn,frequencyTier
        for (idx, line) in content.lines().enumerate() {
            let trimmed = line.trim();
            if trimmed.is_empty() || (idx == 0 && trimmed.to_lowercase().starts_with("lemma,")) {
                continue;
            }
            let cols: Vec<String> = split_csv_line(trimmed);
            if cols.len() < 5 {
                continue;
            }
            let input = NewWordInput {
                lemma: cols[0].clone(),
                pos: cols.get(1).cloned().unwrap_or_else(|| "verb".into()),
                ipa: cols.get(2).cloned().unwrap_or_default(),
                en_definition: cols.get(3).cloned().unwrap_or_default(),
                en_synonyms: vec![],
                tr_meaning: cols.get(4).cloned().unwrap_or_default(),
                example_en: cols.get(5).cloned().unwrap_or_default(),
                example_tr: String::new(),
                collocations: vec![],
                inflections: vec![cols[0].to_lowercase()],
                frequency_tier: cols.get(6).and_then(|s| s.parse().ok()).unwrap_or(2),
            };
            if insert_custom_word(&conn, &input).is_ok() {
                imported += 1;
            }
        }
    }

    Ok(imported)
}

fn split_csv_line(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;
    for ch in line.chars() {
        match ch {
            '"' => in_quotes = !in_quotes,
            ',' if !in_quotes => {
                fields.push(current.trim().to_string());
                current.clear();
            }
            _ => current.push(ch),
        }
    }
    fields.push(current.trim().to_string());
    fields
}

#[tauri::command]
pub fn get_app_settings() -> Result<AppSettings, String> {
    let conn = open_connection()?;
    get_settings(&conn)
}

#[tauri::command]
pub fn update_app_settings(settings: AppSettings) -> Result<AppSettings, String> {
    let conn = open_connection()?;
    save_settings(&conn, &settings)?;
    Ok(settings)
}
