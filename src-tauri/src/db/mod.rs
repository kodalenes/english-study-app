use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension};
use serde::Deserialize;
use std::fs;
use std::path::PathBuf;

use crate::models::{
    AiFeedback, AppSettings, CurriculumTopic, DailyTask, DiagnosticQuestion, LocalCheckItem,
    NewWordInput, SentenceEntry, Subtopic, Word, WordProgress,
};

const SCHEMA_SQL: &str = include_str!("schema.sql");
const SEED_WORDS_JSON: &str = include_str!("../data/seed_words.json");
const SEED_CURRICULUM_JSON: &str = include_str!("../data/seed_curriculum.json");
const DIAGNOSTIC_QUESTIONS_JSON: &str = include_str!("../data/diagnostic_questions.json");

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SeedWord {
    lemma: String,
    pos: String,
    ipa: String,
    en_definition: String,
    en_synonyms: Vec<String>,
    tr_meaning: String,
    example_en: String,
    example_tr: String,
    collocations: Vec<String>,
    inflections: Vec<String>,
    frequency_tier: i32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SeedCurriculum {
    id: String,
    category: String,
    title: String,
    description: String,
    exam_question_note: String,
    exam_weight: f64,
    total_units: i32,
    subtopics: Vec<Subtopic>,
}

pub fn app_data_dir() -> PathBuf {
    let base = dirs::data_dir().unwrap_or_else(|| PathBuf::from("."));
    let dir = base.join("yokdil-fen-studio");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn db_path() -> PathBuf {
    app_data_dir().join("study.db")
}

pub fn open_connection() -> Result<Connection, String> {
    let conn = Connection::open(db_path()).map_err(|e| format!("DB open error: {}", e))?;
    conn.execute_batch("PRAGMA journal_mode = WAL; PRAGMA foreign_keys = ON;")
        .map_err(|e| format!("DB pragma error: {}", e))?;
    Ok(conn)
}

pub fn init_database() -> Result<(), String> {
    let conn = open_connection()?;
    conn.execute_batch(SCHEMA_SQL)
        .map_err(|e| format!("Schema init error: {}", e))?;

    seed_default_settings(&conn)?;
    seed_words_if_empty(&conn)?;
    seed_curriculum_if_empty(&conn)?;
    Ok(())
}

fn seed_default_settings(conn: &Connection) -> Result<(), String> {
    let defaults = [
        ("exam_date", ""),
        ("daily_study_minutes", "45"),
        ("daily_new_words", "10"),
        ("theme", "light"),
        ("audio_accent", "us"),
        ("gemini_api_key", ""),
        ("ai_feedback_enabled", "false"),
    ];
    for (k, v) in defaults {
        conn.execute(
            "INSERT OR IGNORE INTO app_settings (key, value) VALUES (?1, ?2)",
            params![k, v],
        )
        .map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn seed_words_if_empty(conn: &Connection) -> Result<(), String> {
    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM words", [], |r| r.get(0))
        .map_err(|e| e.to_string())?;
    if count > 0 {
        return Ok(());
    }

    let seed_words: Vec<SeedWord> =
        serde_json::from_str(SEED_WORDS_JSON).map_err(|e| format!("Seed words parse: {}", e))?;
    let now = Utc::now().to_rfc3339();

    for w in seed_words {
        conn.execute(
            "INSERT OR IGNORE INTO words
            (lemma, pos, ipa, en_definition, en_synonyms_json, tr_meaning, example_en, example_tr, collocations_json, inflections_json, frequency_tier, is_custom)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, 0)",
            params![
                w.lemma,
                w.pos,
                w.ipa,
                w.en_definition,
                serde_json::to_string(&w.en_synonyms).unwrap_or_else(|_| "[]".into()),
                w.tr_meaning,
                w.example_en,
                w.example_tr,
                serde_json::to_string(&w.collocations).unwrap_or_else(|_| "[]".into()),
                serde_json::to_string(&w.inflections).unwrap_or_else(|_| "[]".into()),
                w.frequency_tier,
            ],
        )
        .map_err(|e| e.to_string())?;

        let word_id = conn.last_insert_rowid();
        if word_id > 0 {
            conn.execute(
                "INSERT OR IGNORE INTO word_progress (word_id, state, due_at) VALUES (?1, 'new', ?2)",
                params![word_id, now],
            )
            .map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

fn seed_curriculum_if_empty(conn: &Connection) -> Result<(), String> {
    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM curriculum_topics", [], |r| r.get(0))
        .map_err(|e| e.to_string())?;
    if count > 0 {
        return Ok(());
    }

    let items: Vec<SeedCurriculum> = serde_json::from_str(SEED_CURRICULUM_JSON)
        .map_err(|e| format!("Seed curriculum parse: {}", e))?;

    for c in items {
        conn.execute(
            "INSERT OR IGNORE INTO curriculum_topics
            (id, category, title, description, exam_question_note, exam_weight, mastery_score, completed_units, total_units, subtopics_json)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, 30, 0, ?7, ?8)",
            params![
                c.id,
                c.category,
                c.title,
                c.description,
                c.exam_question_note,
                c.exam_weight,
                c.total_units,
                serde_json::to_string(&c.subtopics).unwrap_or_else(|_| "[]".into()),
            ],
        )
        .map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub fn load_diagnostic_questions() -> Result<Vec<DiagnosticQuestion>, String> {
    serde_json::from_str(DIAGNOSTIC_QUESTIONS_JSON)
        .map_err(|e| format!("Diagnostic questions parse error: {}", e))
}

pub fn get_settings(conn: &Connection) -> Result<AppSettings, String> {
    let mut stmt = conn
        .prepare("SELECT key, value FROM app_settings")
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))
        .map_err(|e| e.to_string())?;

    let mut s = AppSettings {
        exam_date: None,
        daily_study_minutes: 45,
        daily_new_words: 10,
        theme: "light".into(),
        audio_accent: "us".into(),
        gemini_api_key: String::new(),
        ai_feedback_enabled: false,
    };

    for row in rows.flatten() {
        match row.0.as_str() {
            "exam_date" => {
                if !row.1.trim().is_empty() {
                    s.exam_date = Some(row.1);
                }
            }
            "daily_study_minutes" => {
                if let Ok(v) = row.1.parse::<i32>() {
                    s.daily_study_minutes = v.clamp(15, 240);
                }
            }
            "daily_new_words" => {
                if let Ok(v) = row.1.parse::<i32>() {
                    s.daily_new_words = v.clamp(3, 50);
                }
            }
            "theme" => s.theme = row.1,
            "audio_accent" => s.audio_accent = row.1,
            "gemini_api_key" => s.gemini_api_key = row.1,
            "ai_feedback_enabled" => s.ai_feedback_enabled = row.1 == "true",
            _ => {}
        }
    }
    Ok(s)
}

pub fn save_settings(conn: &Connection, settings: &AppSettings) -> Result<(), String> {
    let pairs = [
        ("exam_date", settings.exam_date.clone().unwrap_or_default()),
        ("daily_study_minutes", settings.daily_study_minutes.to_string()),
        ("daily_new_words", settings.daily_new_words.to_string()),
        ("theme", settings.theme.clone()),
        ("audio_accent", settings.audio_accent.clone()),
        ("gemini_api_key", settings.gemini_api_key.clone()),
        (
            "ai_feedback_enabled",
            if settings.ai_feedback_enabled { "true" } else { "false" }.to_string(),
        ),
    ];
    for (k, v) in pairs {
        conn.execute(
            "INSERT INTO app_settings (key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![k, v],
        )
        .map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub fn row_to_word(r: &rusqlite::Row) -> rusqlite::Result<Word> {
    let syn_str: String = r.get(5)?;
    let col_str: String = r.get(9)?;
    let inf_str: String = r.get(10)?;
    Ok(Word {
        id: r.get(0)?,
        lemma: r.get(1)?,
        pos: r.get(2)?,
        ipa: r.get(3)?,
        en_definition: r.get(4)?,
        en_synonyms: serde_json::from_str(&syn_str).unwrap_or_default(),
        tr_meaning: r.get(6)?,
        example_en: r.get(7)?,
        example_tr: r.get(8)?,
        collocations: serde_json::from_str(&col_str).unwrap_or_default(),
        inflections: serde_json::from_str(&inf_str).unwrap_or_default(),
        frequency_tier: r.get(11)?,
        audio_url: r.get(12)?,
        is_custom: r.get::<_, i32>(13)? != 0,
    })
}

pub fn get_word_by_id(conn: &Connection, word_id: i64) -> Result<Word, String> {
    conn.query_row(
        "SELECT id, lemma, pos, ipa, en_definition, en_synonyms_json, tr_meaning, example_en, example_tr,
                collocations_json, inflections_json, frequency_tier, audio_url, is_custom
         FROM words WHERE id = ?1",
        params![word_id],
        row_to_word,
    )
    .map_err(|e| format!("Word not found: {}", e))
}

pub fn get_word_progress(conn: &Connection, word_id: i64) -> Result<WordProgress, String> {
    let found = conn
        .query_row(
            "SELECT word_id, state, stability, difficulty, elapsed_days, scheduled_days, reps, lapses, due_at, last_review_at
             FROM word_progress WHERE word_id = ?1",
            params![word_id],
            |r| {
                Ok(WordProgress {
                    word_id: r.get(0)?,
                    state: r.get(1)?,
                    stability: r.get(2)?,
                    difficulty: r.get(3)?,
                    elapsed_days: r.get(4)?,
                    scheduled_days: r.get(5)?,
                    reps: r.get(6)?,
                    lapses: r.get(7)?,
                    due_at: r.get(8)?,
                    last_review_at: r.get(9)?,
                })
            },
        )
        .optional()
        .map_err(|e| e.to_string())?;

    if let Some(p) = found {
        Ok(p)
    } else {
        let now = Utc::now().to_rfc3339();
        conn.execute(
            "INSERT OR IGNORE INTO word_progress (word_id, state, due_at) VALUES (?1, 'new', ?2)",
            params![word_id, now],
        )
        .map_err(|e| e.to_string())?;
        Ok(WordProgress {
            word_id,
            state: "new".into(),
            stability: 0.0,
            difficulty: 5.0,
            elapsed_days: 0.0,
            scheduled_days: 0.0,
            reps: 0,
            lapses: 0,
            due_at: now,
            last_review_at: None,
        })
    }
}

pub fn list_curriculum_topics(conn: &Connection) -> Result<Vec<CurriculumTopic>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT id, category, title, description, exam_question_note, exam_weight,
                    mastery_score, completed_units, total_units, subtopics_json, last_studied_at
             FROM curriculum_topics
             ORDER BY exam_weight DESC, title ASC",
        )
        .map_err(|e| e.to_string())?;

    let rows = stmt
        .query_map([], |r| {
            let sub_str: String = r.get(9)?;
            Ok(CurriculumTopic {
                id: r.get(0)?,
                category: r.get(1)?,
                title: r.get(2)?,
                description: r.get(3)?,
                exam_question_note: r.get(4)?,
                exam_weight: r.get(5)?,
                mastery_score: r.get(6)?,
                completed_units: r.get(7)?,
                total_units: r.get(8)?,
                subtopics: serde_json::from_str(&sub_str).unwrap_or_default(),
                last_studied_at: r.get(10)?,
            })
        })
        .map_err(|e| e.to_string())?;

    let mut out = Vec::new();
    for item in rows.flatten() {
        out.push(item);
    }
    Ok(out)
}

pub fn list_tasks_for_date(conn: &Connection, task_date: &str) -> Result<Vec<DailyTask>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT id, task_date, topic_id, title, description, task_type, estimated_minutes,
                    is_default_generated, is_completed, sort_order, user_notes
             FROM daily_tasks WHERE task_date = ?1 ORDER BY sort_order ASC, id ASC",
        )
        .map_err(|e| e.to_string())?;

    let rows = stmt
        .query_map(params![task_date], |r| {
            Ok(DailyTask {
                id: r.get(0)?,
                task_date: r.get(1)?,
                topic_id: r.get(2)?,
                title: r.get(3)?,
                description: r.get(4)?,
                task_type: r.get(5)?,
                estimated_minutes: r.get(6)?,
                is_default_generated: r.get::<_, i32>(7)? != 0,
                is_completed: r.get::<_, i32>(8)? != 0,
                sort_order: r.get(9)?,
                user_notes: r.get(10)?,
            })
        })
        .map_err(|e| e.to_string())?;

    let mut out = Vec::new();
    for item in rows.flatten() {
        out.push(item);
    }
    Ok(out)
}

pub fn list_sentences(
    conn: &Connection,
    word_id_filter: Option<i64>,
    limit: i32,
) -> Result<Vec<SentenceEntry>, String> {
    let sql = if word_id_filter.is_some() {
        "SELECT s.id, s.word_id, w.lemma, s.user_sentence, s.local_score, s.local_checks_json,
                s.ai_status, s.ai_feedback_json, s.ai_error, s.is_read, s.created_at, s.reviewed_at
         FROM sentence_entries s
         JOIN words w ON w.id = s.word_id
         WHERE s.word_id = ?1
         ORDER BY s.id DESC LIMIT ?2"
    } else {
        "SELECT s.id, s.word_id, w.lemma, s.user_sentence, s.local_score, s.local_checks_json,
                s.ai_status, s.ai_feedback_json, s.ai_error, s.is_read, s.created_at, s.reviewed_at
         FROM sentence_entries s
         JOIN words w ON w.id = s.word_id
         ORDER BY s.id DESC LIMIT ?1"
    };

    let mut stmt = conn.prepare(sql).map_err(|e| e.to_string())?;
    let map_row = |r: &rusqlite::Row| -> rusqlite::Result<SentenceEntry> {
        let checks_str: String = r.get(5)?;
        let fb_str: Option<String> = r.get(7)?;
        let local_checks: Vec<LocalCheckItem> =
            serde_json::from_str(&checks_str).unwrap_or_default();
        let ai_feedback: Option<AiFeedback> = fb_str
            .as_deref()
            .and_then(|s| serde_json::from_str(s).ok());
        Ok(SentenceEntry {
            id: r.get(0)?,
            word_id: r.get(1)?,
            word_lemma: r.get(2)?,
            user_sentence: r.get(3)?,
            local_score: r.get(4)?,
            local_checks,
            ai_status: r.get(6)?,
            ai_feedback,
            ai_error: r.get(8)?,
            is_read: r.get::<_, i32>(9)? != 0,
            created_at: r.get(10)?,
            reviewed_at: r.get(11)?,
        })
    };

    let mut out = Vec::new();
    if let Some(wid) = word_id_filter {
        let rows = stmt
            .query_map(params![wid, limit], map_row)
            .map_err(|e| e.to_string())?;
        for item in rows.flatten() {
            out.push(item);
        }
    } else {
        let rows = stmt
            .query_map(params![limit], map_row)
            .map_err(|e| e.to_string())?;
        for item in rows.flatten() {
            out.push(item);
        }
    }
    Ok(out)
}

pub fn insert_custom_word(conn: &Connection, input: &NewWordInput) -> Result<Word, String> {
    let lemma = input.lemma.trim().to_string();
    if lemma.is_empty() {
        return Err("Kelime boş olamaz.".into());
    }
    let inflections = if input.inflections.is_empty() {
        vec![lemma.to_lowercase()]
    } else {
        input.inflections.clone()
    };

    conn.execute(
        "INSERT INTO words
        (lemma, pos, ipa, en_definition, en_synonyms_json, tr_meaning, example_en, example_tr,
         collocations_json, inflections_json, frequency_tier, is_custom)
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, 1)",
        params![
            lemma,
            input.pos.trim(),
            input.ipa.trim(),
            input.en_definition.trim(),
            serde_json::to_string(&input.en_synonyms).unwrap_or_else(|_| "[]".into()),
            input.tr_meaning.trim(),
            input.example_en.trim(),
            input.example_tr.trim(),
            serde_json::to_string(&input.collocations).unwrap_or_else(|_| "[]".into()),
            serde_json::to_string(&inflections).unwrap_or_else(|_| "[]".into()),
            input.frequency_tier.clamp(1, 3),
        ],
    )
    .map_err(|e| format!("Kelime eklenemedi (zaten mevcut olabilir): {}", e))?;

    let word_id = conn.last_insert_rowid();
    let now = Utc::now().to_rfc3339();
    conn.execute(
        "INSERT OR IGNORE INTO word_progress (word_id, state, due_at) VALUES (?1, 'new', ?2)",
        params![word_id, now],
    )
    .map_err(|e| e.to_string())?;

    get_word_by_id(conn, word_id)
}
