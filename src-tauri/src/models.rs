use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Word {
    pub id: i64,
    pub lemma: String,
    pub pos: String,
    pub ipa: String,
    pub en_definition: String,
    pub en_synonyms: Vec<String>,
    pub tr_meaning: String,
    pub example_en: String,
    pub example_tr: String,
    pub collocations: Vec<String>,
    pub inflections: Vec<String>,
    pub frequency_tier: i32,
    pub audio_url: Option<String>,
    pub is_custom: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WordProgress {
    pub word_id: i64,
    pub state: String, // new | learning | review | relearning | known
    pub stability: f64,
    pub difficulty: f64,
    pub elapsed_days: f64,
    pub scheduled_days: f64,
    pub reps: i32,
    pub lapses: i32,
    pub due_at: String,
    pub last_review_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StudyCard {
    pub word: Word,
    pub progress: WordProgress,
    pub recent_sentences: Vec<SentenceEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalCheckItem {
    pub id: String,
    pub label: String,
    pub passed: bool,
    pub severity: String, // pass | warn | fail
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalValidationResult {
    pub score: i32,
    pub passed: bool,
    pub matched_form: Option<String>,
    pub checks: Vec<LocalCheckItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiFeedback {
    pub grammar_score: i32,
    pub naturalness_score: i32,
    pub is_usage_correct: bool,
    pub corrected_sentence: String,
    pub explanation_tr: String,
    pub academic_tip: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SentenceEntry {
    pub id: i64,
    pub word_id: i64,
    pub word_lemma: String,
    pub user_sentence: String,
    pub local_score: i32,
    pub local_checks: Vec<LocalCheckItem>,
    pub ai_status: String, // none | queued | processing | done | failed
    pub ai_feedback: Option<AiFeedback>,
    pub ai_error: Option<String>,
    pub is_read: bool,
    pub created_at: String,
    pub reviewed_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Subtopic {
    pub id: String,
    pub title: String,
    pub done: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CurriculumTopic {
    pub id: String,
    pub category: String,
    pub title: String,
    pub description: String,
    pub exam_question_note: String,
    pub exam_weight: f64,
    pub mastery_score: i32,
    pub completed_units: i32,
    pub total_units: i32,
    pub subtopics: Vec<Subtopic>,
    pub last_studied_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DailyTask {
    pub id: i64,
    pub task_date: String,
    pub topic_id: Option<String>,
    pub title: String,
    pub description: String,
    pub task_type: String,
    pub estimated_minutes: i32,
    pub is_default_generated: bool,
    pub is_completed: bool,
    pub sort_order: i32,
    pub user_notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub exam_date: Option<String>,
    pub daily_study_minutes: i32,
    pub daily_new_words: i32,
    pub theme: String,
    pub audio_accent: String,
    pub gemini_api_key: String,
    pub ai_feedback_enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiagnosticQuestion {
    pub id: String,
    pub section: String, // vocab | grammar
    pub topic_id: String,
    pub tier: i32,
    pub prompt: String,
    pub options: Vec<String>,
    pub correct_index: usize,
    pub explanation_tr: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiagnosticSubmission {
    pub answers: Vec<DiagnosticAnswer>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiagnosticAnswer {
    pub question_id: String,
    pub selected_index: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TopicDiagnosticScore {
    pub topic_id: String,
    pub title: String,
    pub score: i32,
    pub correct: i32,
    pub total: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiagnosticResult {
    pub id: i64,
    pub taken_at: String,
    pub overall_score: i32,
    pub estimated_band: String,
    pub recommended_daily_words: i32,
    pub vocab_tier_scores: Vec<i32>,
    pub topic_scores: Vec<TopicDiagnosticScore>,
    pub priority_topics: Vec<String>,
    pub words_marked_known: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardSummary {
    pub due_words_count: i32,
    pub new_words_available: i32,
    pub reviewed_today: i32,
    pub total_words: i32,
    pub mastered_words: i32,
    pub streak_days: i32,
    pub unread_ai_feedback: i32,
    pub pending_ai_queue: i32,
    pub days_until_exam: Option<i64>,
    pub tasks_today: Vec<DailyTask>,
    pub top_priority_topics: Vec<CurriculumTopic>,
    pub has_taken_diagnostic: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewWordInput {
    pub lemma: String,
    pub pos: String,
    pub ipa: String,
    pub en_definition: String,
    pub en_synonyms: Vec<String>,
    pub tr_meaning: String,
    pub example_en: String,
    pub example_tr: String,
    pub collocations: Vec<String>,
    pub inflections: Vec<String>,
    pub frequency_tier: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioPayload {
    pub source: String, // cache | fetched | tts_fallback
    pub data_url: Option<String>,
}
