PRAGMA journal_mode = WAL;
PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS words (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    lemma TEXT NOT NULL UNIQUE,
    pos TEXT NOT NULL,
    ipa TEXT NOT NULL DEFAULT '',
    en_definition TEXT NOT NULL,
    en_synonyms_json TEXT NOT NULL DEFAULT '[]',
    tr_meaning TEXT NOT NULL,
    example_en TEXT NOT NULL,
    example_tr TEXT NOT NULL DEFAULT '',
    collocations_json TEXT NOT NULL DEFAULT '[]',
    inflections_json TEXT NOT NULL DEFAULT '[]',
    frequency_tier INTEGER NOT NULL DEFAULT 2,
    audio_url TEXT,
    is_custom INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS word_progress (
    word_id INTEGER PRIMARY KEY,
    state TEXT NOT NULL DEFAULT 'new',
    stability REAL NOT NULL DEFAULT 0.0,
    difficulty REAL NOT NULL DEFAULT 5.0,
    elapsed_days REAL NOT NULL DEFAULT 0.0,
    scheduled_days REAL NOT NULL DEFAULT 0.0,
    reps INTEGER NOT NULL DEFAULT 0,
    lapses INTEGER NOT NULL DEFAULT 0,
    due_at TEXT NOT NULL DEFAULT (datetime('now')),
    last_review_at TEXT,
    FOREIGN KEY (word_id) REFERENCES words(id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS review_logs (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    word_id INTEGER NOT NULL,
    rating INTEGER NOT NULL,
    reviewed_at TEXT NOT NULL DEFAULT (datetime('now')),
    FOREIGN KEY (word_id) REFERENCES words(id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS sentence_entries (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    word_id INTEGER NOT NULL,
    user_sentence TEXT NOT NULL,
    local_score INTEGER NOT NULL DEFAULT 0,
    local_checks_json TEXT NOT NULL DEFAULT '[]',
    ai_status TEXT NOT NULL DEFAULT 'none',
    ai_feedback_json TEXT,
    ai_error TEXT,
    is_read INTEGER NOT NULL DEFAULT 1,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    reviewed_at TEXT,
    FOREIGN KEY (word_id) REFERENCES words(id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS curriculum_topics (
    id TEXT PRIMARY KEY,
    category TEXT NOT NULL,
    title TEXT NOT NULL,
    description TEXT NOT NULL,
    exam_question_note TEXT NOT NULL DEFAULT '',
    exam_weight REAL NOT NULL DEFAULT 1.0,
    mastery_score INTEGER NOT NULL DEFAULT 30,
    completed_units INTEGER NOT NULL DEFAULT 0,
    total_units INTEGER NOT NULL DEFAULT 5,
    subtopics_json TEXT NOT NULL DEFAULT '[]',
    last_studied_at TEXT
);

CREATE TABLE IF NOT EXISTS daily_tasks (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    task_date TEXT NOT NULL,
    topic_id TEXT,
    title TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    task_type TEXT NOT NULL DEFAULT 'custom',
    estimated_minutes INTEGER NOT NULL DEFAULT 15,
    is_default_generated INTEGER NOT NULL DEFAULT 1,
    is_completed INTEGER NOT NULL DEFAULT 0,
    sort_order INTEGER NOT NULL DEFAULT 0,
    user_notes TEXT NOT NULL DEFAULT '',
    FOREIGN KEY (topic_id) REFERENCES curriculum_topics(id) ON DELETE SET NULL
);

CREATE TABLE IF NOT EXISTS diagnostic_runs (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    taken_at TEXT NOT NULL DEFAULT (datetime('now')),
    overall_score INTEGER NOT NULL,
    estimated_band TEXT NOT NULL,
    recommended_daily_words INTEGER NOT NULL,
    vocab_tier_scores_json TEXT NOT NULL,
    topic_scores_json TEXT NOT NULL,
    priority_topics_json TEXT NOT NULL,
    words_marked_known INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS app_settings (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_word_progress_due ON word_progress(state, due_at);
CREATE INDEX IF NOT EXISTS idx_daily_tasks_date ON daily_tasks(task_date, sort_order);
CREATE INDEX IF NOT EXISTS idx_sentence_ai_status ON sentence_entries(ai_status, created_at);
