use chrono::{DateTime, NaiveDate, Utc};
use crate::models::{AppSettings, CurriculumTopic, DailyTask};

/// Computes dynamic priority score for a curriculum topic based on:
/// - Official YÖKDİL Fen exam question weight
/// - Current mastery gap (calibrated by Diagnostic Test and user progress)
/// - Recency boost if not studied recently
pub fn compute_topic_priority(topic: &CurriculumTopic, now: DateTime<Utc>) -> f64 {
    let mastery_gap = (100 - topic.mastery_score.clamp(0, 100)) as f64 / 100.0;
    let recency_boost = match topic.last_studied_at.as_deref() {
        None => 1.25,
        Some(ts) => {
            let days = DateTime::parse_from_rfc3339(ts)
                .map(|dt| (now - dt.with_timezone(&Utc)).num_days().max(0))
                .unwrap_or(7);
            if days >= 7 {
                1.30
            } else if days >= 3 {
                1.15
            } else {
                0.90
            }
        }
    };
    let completion_factor = if topic.total_units > 0 && topic.completed_units >= topic.total_units {
        0.45 // maintenance mode
    } else {
        1.0
    };
    topic.exam_weight * (0.25 + mastery_gap) * recency_boost * completion_factor
}

/// Generates default daily study tasks tailored to:
/// - Available daily study minutes (or scaled if an optional exam_date is set)
/// - Top priority curriculum topics
/// - Daily FSRS vocabulary session + academic reading/translation practice
pub fn generate_default_daily_tasks(
    task_date: &str,
    topics: &[CurriculumTopic],
    settings: &AppSettings,
    due_words_count: i32,
    now: DateTime<Utc>,
) -> Vec<DailyTask> {
    let mut ranked: Vec<(&CurriculumTopic, f64)> = topics
        .iter()
        .map(|t| (t, compute_topic_priority(t, now)))
        .collect();
    ranked.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

    // Optional exam-date intensity multiplier
    let intensity = settings
        .exam_date
        .as_deref()
        .and_then(|d| NaiveDate::parse_from_str(d, "%Y-%m-%d").ok())
        .map(|exam_d| {
            let today = now.date_naive();
            let days_left = (exam_d - today).num_days();
            if days_left <= 30 {
                1.35
            } else if days_left <= 60 {
                1.15
            } else {
                1.0
            }
        })
        .unwrap_or(1.0);

    let budget = ((settings.daily_study_minutes.max(20) as f64) * intensity).round() as i32;
    let vocab_mins = (budget as f64 * 0.35).round().clamp(10.0, 25.0) as i32;
    let primary_mins = (budget as f64 * 0.40).round().clamp(15.0, 35.0) as i32;
    let drill_mins = (budget - vocab_mins - primary_mins).max(10);

    let mut tasks: Vec<DailyTask> = Vec::new();

    // Task 1: Daily FSRS Vocabulary + Sentence Production
    let vocab_desc = if due_words_count > 0 {
        format!(
            "{} tekrar bekleyen kelime + {} yeni YÖKDİL Fen kelimesi çalış ve her biriyle özgün cümle kur.",
            due_words_count, settings.daily_new_words
        )
    } else {
        format!(
            "{} yeni yüksek frekanslı YÖKDİL Fen kelimesi öğren (EN-EN tanım, telaffuz ve cümle kurma).",
            settings.daily_new_words
        )
    };
    tasks.push(DailyTask {
        id: 0,
        task_date: task_date.to_string(),
        topic_id: Some("vocab_phrasal".to_string()),
        title: "Günlük YÖKDİL Fen Kelime & Cümle Oturumu".to_string(),
        description: vocab_desc,
        task_type: "vocab_session".to_string(),
        estimated_minutes: vocab_mins,
        is_default_generated: true,
        is_completed: false,
        sort_order: 1,
        user_notes: String::new(),
    });

    // Task 2: Highest priority grammar / exam skill topic
    if let Some((top1, _)) = ranked.iter().find(|(t, _)| t.id != "vocab_phrasal") {
        let next_subtopic = top1
            .subtopics
            .iter()
            .find(|s| !s.done)
            .map(|s| s.title.clone())
            .unwrap_or_else(|| "Genel Tekrar ve Soru Analizi".to_string());
        tasks.push(DailyTask {
            id: 0,
            task_date: task_date.to_string(),
            topic_id: Some(top1.id.clone()),
            title: format!("Odak Konu: {}", top1.title),
            description: format!(
                "Öncelikli alt başlık: {} ({}). Yetkinlik: %{}.",
                next_subtopic, top1.exam_question_note, top1.mastery_score
            ),
            task_type: "topic_study".to_string(),
            estimated_minutes: primary_mins,
            is_default_generated: true,
            is_completed: false,
            sort_order: 2,
            user_notes: String::new(),
        });
    }

    // Task 3: Second priority topic (Reading / Translation / Cloze balance)
    if let Some((top2, _)) = ranked
        .iter()
        .filter(|(t, _)| t.id != "vocab_phrasal")
        .nth(1)
    {
        tasks.push(DailyTask {
            id: 0,
            task_date: task_date.to_string(),
            topic_id: Some(top2.id.clone()),
            title: format!("Pratik & Pekiştirme: {}", top2.title),
            description: format!(
                "{} — çıkmış YÖKDİL Fen soru kalıplarıyla uygulamalı pratik.",
                top2.exam_question_note
            ),
            task_type: if top2.category == "reading_skills" {
                "reading".to_string()
            } else if top2.category == "translation" {
                "translation".to_string()
            } else {
                "grammar_drill".to_string()
            },
            estimated_minutes: drill_mins,
            is_default_generated: true,
            is_completed: false,
            sort_order: 3,
            user_notes: String::new(),
        });
    }

    tasks
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::Subtopic;

    fn sample_topics() -> Vec<CurriculumTopic> {
        vec![
            CurriculumTopic {
                id: "conjunctions".into(),
                category: "grammar".into(),
                title: "Bağlaçlar ve Geçiş İfadeleri".into(),
                description: "".into(),
                exam_question_note: "Çok Yüksek Ağırlık".into(),
                exam_weight: 2.0,
                mastery_score: 25,
                completed_units: 0,
                total_units: 5,
                subtopics: vec![Subtopic {
                    id: "c1".into(),
                    title: "Zıtlık Bağlaçları".into(),
                    done: false,
                }],
                last_studied_at: None,
            },
            CurriculumTopic {
                id: "reading".into(),
                category: "reading_skills".into(),
                title: "Fen Okuma Parçaları".into(),
                description: "".into(),
                exam_question_note: "15/80 Soru".into(),
                exam_weight: 1.8,
                mastery_score: 70,
                completed_units: 2,
                total_units: 5,
                subtopics: vec![],
                last_studied_at: None,
            },
        ]
    }

    #[test]
    fn prioritizes_high_weight_low_mastery_topic() {
        let topics = sample_topics();
        let settings = AppSettings {
            exam_date: None,
            daily_study_minutes: 45,
            daily_new_words: 10,
            theme: "light".into(),
            audio_accent: "us".into(),
            gemini_api_key: String::new(),
            ai_feedback_enabled: false,
        };
        let tasks = generate_default_daily_tasks("2026-11-28", &topics, &settings, 5, Utc::now());
        assert_eq!(tasks.len(), 3);
        assert_eq!(tasks[0].task_type, "vocab_session");
        assert_eq!(tasks[1].topic_id.as_deref(), Some("conjunctions"));
        assert_eq!(tasks[2].topic_id.as_deref(), Some("reading"));
    }
}
