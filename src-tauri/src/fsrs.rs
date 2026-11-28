use chrono::{DateTime, Duration, Utc};
use crate::models::WordProgress;

/// Simplified FSRS-5 inspired spaced repetition scheduler.
/// Ratings: 1 = Again, 2 = Hard, 3 = Good, 4 = Easy.
const DESIRED_RETENTION: f64 = 0.90;
const INITIAL_STABILITY: [f64; 4] = [0.4, 1.2, 3.0, 7.5];
const INITIAL_DIFFICULTY: [f64; 4] = [7.2, 5.8, 4.6, 3.2];

pub fn schedule_review(current: &WordProgress, rating: i32, now: DateTime<Utc>) -> WordProgress {
    let r = rating.clamp(1, 4) as usize;
    let idx = r - 1;

    let elapsed_days = current
        .last_review_at
        .as_deref()
        .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
        .map(|dt| (now - dt.with_timezone(&Utc)).num_seconds().max(0) as f64 / 86_400.0)
        .unwrap_or(0.0);

    let (new_state, new_stability, new_difficulty, new_lapses, scheduled_days) =
        if current.reps == 0 || current.state == "new" {
            let s = INITIAL_STABILITY[idx];
            let d = INITIAL_DIFFICULTY[idx];
            let (st, days) = match r {
                1 => ("learning".to_string(), 0.01), // ~15 minutes
                2 => ("learning".to_string(), 0.5),  // 12 hours
                3 => ("review".to_string(), next_interval(s)),
                _ => ("review".to_string(), next_interval(s)),
            };
            (st, s, d, current.lapses + if r == 1 { 1 } else { 0 }, days)
        } else {
            let s_prev = current.stability.max(0.4);
            let d_prev = current.difficulty.clamp(1.0, 10.0);
            let retrievability = (1.0 + elapsed_days / (9.0 * s_prev)).powf(-1.0);

            // Update difficulty with mean reversion toward 5.0
            let delta_d = -0.65 * (r as f64 - 3.0);
            let d_next = (d_prev + delta_d).clamp(1.0, 10.0);
            let d_reverted = (0.9 * d_next + 0.1 * 5.0).clamp(1.0, 10.0);

            if r == 1 {
                // Lapse / Forgot
                let s_fail = (s_prev * 0.35).max(0.4);
                ("relearning".to_string(), s_fail, d_reverted, current.lapses + 1, 0.01)
            } else {
                // Recall growth
                let hard_penalty = if r == 2 { 0.8 } else { 1.0 };
                let easy_bonus = if r == 4 { 1.35 } else { 1.0 };
                let gain = 1.0
                    + (11.0 - d_reverted)
                        * s_prev.powf(-0.15)
                        * ((1.0 - retrievability).exp() - 1.0).max(0.15)
                        * hard_penalty
                        * easy_bonus;
                let s_next = (s_prev * gain).clamp(0.5, 365.0);
                let days = next_interval(s_next);
                ("review".to_string(), s_next, d_reverted, current.lapses, days)
            }
        };

    let due_dt = if scheduled_days < 0.05 {
        now + Duration::minutes(15)
    } else if scheduled_days < 1.0 {
        now + Duration::hours((scheduled_days * 24.0).round() as i64)
    } else {
        now + Duration::days(scheduled_days.round().max(1.0) as i64)
    };

    WordProgress {
        word_id: current.word_id,
        state: new_state,
        stability: (new_stability * 100.0).round() / 100.0,
        difficulty: (new_difficulty * 100.0).round() / 100.0,
        elapsed_days: (elapsed_days * 100.0).round() / 100.0,
        scheduled_days: (scheduled_days * 100.0).round() / 100.0,
        reps: current.reps + 1,
        lapses: new_lapses,
        due_at: due_dt.to_rfc3339(),
        last_review_at: Some(now.to_rfc3339()),
    }
}

fn next_interval(stability: f64) -> f64 {
    let factor = 9.0 * (1.0 / DESIRED_RETENTION - 1.0);
    (stability * factor).clamp(1.0, 365.0).round()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fresh_progress() -> WordProgress {
        WordProgress {
            word_id: 1,
            state: "new".to_string(),
            stability: 0.0,
            difficulty: 5.0,
            elapsed_days: 0.0,
            scheduled_days: 0.0,
            reps: 0,
            lapses: 0,
            due_at: Utc::now().to_rfc3339(),
            last_review_at: None,
        }
    }

    #[test]
    fn good_and_easy_schedule_longer_than_again() {
        let now = Utc::now();
        let base = fresh_progress();
        let p_again = schedule_review(&base, 1, now);
        let p_good = schedule_review(&base, 3, now);
        let p_easy = schedule_review(&base, 4, now);

        assert_eq!(p_again.state, "learning");
        assert_eq!(p_again.lapses, 1);
        assert!(p_good.scheduled_days >= 1.0);
        assert!(p_easy.scheduled_days > p_good.scheduled_days);
    }

    #[test]
    fn repeated_good_reviews_grow_stability() {
        let now = Utc::now();
        let p1 = schedule_review(&fresh_progress(), 3, now);
        let p2 = schedule_review(&p1, 3, now + Duration::days(3));
        assert!(p2.stability > p1.stability);
        assert!(p2.scheduled_days >= p1.scheduled_days);
    }
}
