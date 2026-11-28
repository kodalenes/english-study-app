use std::collections::HashMap;
use crate::models::{
    CurriculumTopic, DiagnosticQuestion, DiagnosticSubmission, TopicDiagnosticScore,
};

pub struct DiagnosticEvaluation {
    pub overall_score: i32,
    pub estimated_band: String,
    pub recommended_daily_words: i32,
    pub vocab_tier_scores: Vec<i32>, // [tier1%, tier2%, tier3%]
    pub topic_scores: Vec<TopicDiagnosticScore>,
    pub priority_topics: Vec<String>,
    pub mastered_vocab_tiers: Vec<i32>,
}

pub fn evaluate_diagnostic(
    questions: &[DiagnosticQuestion],
    submission: &DiagnosticSubmission,
    topics: &[CurriculumTopic],
) -> DiagnosticEvaluation {
    let answer_map: HashMap<&str, Option<usize>> = submission
        .answers
        .iter()
        .map(|a| (a.question_id.as_str(), a.selected_index))
        .collect();

    let mut total_correct = 0;
    let total_q = questions.len().max(1) as i32;

    let mut tier_correct = [0i32; 3];
    let mut tier_total = [0i32; 3];
    let mut topic_counts: HashMap<String, (i32, i32)> = HashMap::new();

    for q in questions {
        let is_correct = answer_map
            .get(q.id.as_str())
            .copied()
            .flatten()
            .map(|sel| sel == q.correct_index)
            .unwrap_or(false);

        if is_correct {
            total_correct += 1;
        }

        if q.section == "vocab" && (1..=3).contains(&q.tier) {
            let idx = (q.tier - 1) as usize;
            tier_total[idx] += 1;
            if is_correct {
                tier_correct[idx] += 1;
            }
        }

        let entry = topic_counts.entry(q.topic_id.clone()).or_insert((0, 0));
        entry.1 += 1;
        if is_correct {
            entry.0 += 1;
        }
    }

    let overall_score = ((total_correct as f64 / total_q as f64) * 100.0).round() as i32;

    let (estimated_band, recommended_daily_words) = if overall_score >= 85 {
        ("75 – 90+ (İleri Akademik)".to_string(), 8)
    } else if overall_score >= 68 {
        ("60 – 75 (Orta-Üstü)".to_string(), 10)
    } else if overall_score >= 48 {
        ("45 – 60 (Orta Seviye)".to_string(), 12)
    } else {
        ("30 – 45 (Temel Hazırlık)".to_string(), 15)
    };

    let mut vocab_tier_scores = Vec::with_capacity(3);
    let mut mastered_vocab_tiers = Vec::new();
    for idx in 0..3 {
        let pct = if tier_total[idx] > 0 {
            ((tier_correct[idx] as f64 / tier_total[idx] as f64) * 100.0).round() as i32
        } else {
            0
        };
        vocab_tier_scores.push(pct);
        if pct >= 85 {
            mastered_vocab_tiers.push((idx + 1) as i32);
        }
    }

    let title_map: HashMap<&str, &str> = topics
        .iter()
        .map(|t| (t.id.as_str(), t.title.as_str()))
        .collect();

    let mut topic_scores: Vec<TopicDiagnosticScore> = topic_counts
        .into_iter()
        .map(|(tid, (c, t))| {
            let pct = ((c as f64 / t.max(1) as f64) * 100.0).round() as i32;
            TopicDiagnosticScore {
                title: title_map
                    .get(tid.as_str())
                    .copied()
                    .unwrap_or(tid.as_str())
                    .to_string(),
                topic_id: tid,
                score: pct,
                correct: c,
                total: t,
            }
        })
        .collect();

    topic_scores.sort_by_key(|ts| ts.score);

    let priority_topics: Vec<String> = topic_scores
        .iter()
        .take(3)
        .map(|ts| ts.title.clone())
        .collect();

    DiagnosticEvaluation {
        overall_score,
        estimated_band,
        recommended_daily_words,
        vocab_tier_scores,
        topic_scores,
        priority_topics,
        mastered_vocab_tiers,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::DiagnosticAnswer;

    #[test]
    fn evaluates_scores_and_identifies_weakest_topics() {
        let qs = vec![
            DiagnosticQuestion {
                id: "q1".into(),
                section: "vocab".into(),
                topic_id: "vocab_phrasal".into(),
                tier: 1,
                prompt: "".into(),
                options: vec!["a".into(), "b".into()],
                correct_index: 0,
                explanation_tr: "".into(),
            },
            DiagnosticQuestion {
                id: "q2".into(),
                section: "grammar".into(),
                topic_id: "conjunctions".into(),
                tier: 2,
                prompt: "".into(),
                options: vec!["a".into(), "b".into()],
                correct_index: 1,
                explanation_tr: "".into(),
            },
        ];
        let sub = DiagnosticSubmission {
            answers: vec![
                DiagnosticAnswer {
                    question_id: "q1".into(),
                    selected_index: Some(0),
                },
                DiagnosticAnswer {
                    question_id: "q2".into(),
                    selected_index: Some(0),
                },
            ],
        };
        let eval = evaluate_diagnostic(&qs, &sub, &[]);
        assert_eq!(eval.overall_score, 50);
        assert_eq!(eval.vocab_tier_scores[0], 100);
        assert_eq!(eval.topic_scores[0].topic_id, "conjunctions");
    }
}
