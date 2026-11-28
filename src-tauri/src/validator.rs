use regex::Regex;
use std::collections::HashSet;
use crate::models::{LocalCheckItem, LocalValidationResult, Word};

/// Deterministic, consistent local sentence validator.
/// Verifies morphological target-word usage (including separable phrasal verbs),
/// structural completeness, originality vs. reference example, and basic English mechanics.
pub fn validate_sentence_locally(word: &Word, raw_sentence: &str) -> LocalValidationResult {
    let sentence = raw_sentence.trim();
    let lower = sentence.to_lowercase();
    let mut checks: Vec<LocalCheckItem> = Vec::new();
    let mut score: i32 = 0;

    // 1. Target word / inflection presence
    let matched_form = find_matching_form(word, &lower);
    let has_target = matched_form.is_some();
    if has_target {
        score += 45;
        checks.push(LocalCheckItem {
            id: "target_word".into(),
            label: "Hedef Kelime Kullanımı".into(),
            passed: true,
            severity: "pass".into(),
            detail: format!(
                "\"{}\" formu cümlede doğru şekilde kullanıldı.",
                matched_form.as_deref().unwrap_or(&word.lemma)
            ),
        });
    } else {
        checks.push(LocalCheckItem {
            id: "target_word".into(),
            label: "Hedef Kelime Kullanımı".into(),
            passed: false,
            severity: "fail".into(),
            detail: format!(
                "\"{}\" (veya geçerli bir çekimi) cümlede bulunamadı.",
                word.lemma
            ),
        });
    }

    // 2. Token count & meaningful length
    let tokens: Vec<String> = extract_words(&lower);
    let unique_tokens: HashSet<&String> = tokens.iter().collect();
    let word_count = tokens.len();

    if word_count >= 6 && unique_tokens.len() >= 5 {
        score += 20;
        checks.push(LocalCheckItem {
            id: "length".into(),
            label: "Anlamlı Cümle Uzunluğu".into(),
            passed: true,
            severity: "pass".into(),
            detail: format!("{} kelimelik yeterli bağlam içeriyor.", word_count),
        });
    } else if word_count >= 4 && unique_tokens.len() >= 4 {
        score += 12;
        checks.push(LocalCheckItem {
            id: "length".into(),
            label: "Anlamlı Cümle Uzunluğu".into(),
            passed: true,
            severity: "warn".into(),
            detail: format!(
                "{} kelime kullanıldı; akademik bağlam için en az 6 kelime önerilir.",
                word_count
            ),
        });
    } else {
        checks.push(LocalCheckItem {
            id: "length".into(),
            label: "Anlamlı Cümle Uzunluğu".into(),
            passed: false,
            severity: "fail".into(),
            detail: "Cümle çok kısa. Kelimeyi bağlam içinde gösteren tam bir cümle kurun (en az 5–6 kelime).".into(),
        });
    }

    // 3. Originality (not copied verbatim from the card's example sentence)
    let example_tokens: HashSet<String> = extract_words(&word.example_en.to_lowercase())
        .into_iter()
        .collect();
    let overlap = if tokens.is_empty() {
        0.0
    } else {
        let common = unique_tokens
            .iter()
            .filter(|t| example_tokens.contains(t.as_str()))
            .count();
        common as f64 / unique_tokens.len().max(1) as f64
    };

    if overlap <= 0.80 || word_count < 4 {
        score += 20;
        checks.push(LocalCheckItem {
            id: "originality".into(),
            label: "Özgünlük Kontrolü".into(),
            passed: true,
            severity: "pass".into(),
            detail: "Örnek cümleden farklı, özgün bir cümle kuruldu.".into(),
        });
    } else {
        checks.push(LocalCheckItem {
            id: "originality".into(),
            label: "Özgünlük Kontrolü".into(),
            passed: false,
            severity: "fail".into(),
            detail: "Karttaki örnek cümleye çok benziyor; kendi bağlamınızla yeni bir cümle yazın.".into(),
        });
    }

    // 4. Mechanics (Capitalization & Terminal Punctuation)
    let starts_upper = sentence
        .chars()
        .next()
        .map(|c| c.is_uppercase())
        .unwrap_or(false);
    let ends_punct = sentence.ends_with('.') || sentence.ends_with('?') || sentence.ends_with('!');
    if starts_upper && ends_punct {
        score += 15;
        checks.push(LocalCheckItem {
            id: "mechanics".into(),
            label: "Yazım ve Noktalama".into(),
            passed: true,
            severity: "pass".into(),
            detail: "Büyük harf ve noktalama kurallarına uygun.".into(),
        });
    } else {
        score += 5;
        checks.push(LocalCheckItem {
            id: "mechanics".into(),
            label: "Yazım ve Noktalama".into(),
            passed: false,
            severity: "warn".into(),
            detail: "Cümleye büyük harfle başlayıp nokta/soru işareti ile bitirin.".into(),
        });
    }

    let passed = has_target && word_count >= 4 && overlap <= 0.80;
    LocalValidationResult {
        score: score.clamp(0, 100),
        passed,
        matched_form,
        checks,
    }
}

fn find_matching_form(word: &Word, lower_sentence: &str) -> Option<String> {
    let mut forms: Vec<String> = Vec::new();
    forms.push(word.lemma.to_lowercase());
    for inf in &word.inflections {
        let cleaned = inf.trim().to_lowercase();
        if !cleaned.is_empty() && !forms.contains(&cleaned) {
            forms.push(cleaned);
        }
    }

    // Generate regular morphological fallback forms if single word
    let base = word.lemma.trim().to_lowercase();
    if !base.contains(' ') {
        let auto_forms = generate_regular_forms(&base);
        for f in auto_forms {
            if !forms.contains(&f) {
                forms.push(f);
            }
        }
    }

    // Direct word-boundary match
    for form in &forms {
        let pattern = format!(r"\b{}\b", regex::escape(form));
        if let Ok(re) = Regex::new(&pattern) {
            if re.is_match(lower_sentence) {
                return Some(form.clone());
            }
        }
    }

    // Separable phrasal verb match (e.g., "carry the experiment out" for "carry out")
    if word.pos == "phrasal_verb" || base.contains(' ') {
        for form in &forms {
            let parts: Vec<&str> = form.split_whitespace().collect();
            if parts.len() == 2 {
                let pattern = format!(
                    r"\b{}\b(?:\s+\w+){{1,4}}\s+\b{}\b",
                    regex::escape(parts[0]),
                    regex::escape(parts[1])
                );
                if let Ok(re) = Regex::new(&pattern) {
                    if re.is_match(lower_sentence) {
                        return Some(format!("{} ... {}", parts[0], parts[1]));
                    }
                }
            }
        }
    }

    None
}

fn generate_regular_forms(base: &str) -> Vec<String> {
    let mut out = vec![
        format!("{}s", base),
        format!("{}es", base),
        format!("{}ed", base),
        format!("{}d", base),
        format!("{}ing", base),
        format!("{}ly", base),
    ];
    if let Some(stem) = base.strip_suffix('e') {
        out.push(format!("{}ing", stem));
        out.push(format!("{}ed", stem));
    }
    if let Some(stem) = base.strip_suffix('y') {
        out.push(format!("{}ies", stem));
        out.push(format!("{}ied", stem));
        out.push(format!("{}ily", stem));
    }
    out
}

fn extract_words(text: &str) -> Vec<String> {
    let re = Regex::new(r"[a-z']+").unwrap();
    re.find_iter(text).map(|m| m.as_str().to_string()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_word(lemma: &str, pos: &str, inflections: &[&str], example: &str) -> Word {
        Word {
            id: 1,
            lemma: lemma.into(),
            pos: pos.into(),
            ipa: "".into(),
            en_definition: "".into(),
            en_synonyms: vec![],
            tr_meaning: "".into(),
            example_en: example.into(),
            example_tr: "".into(),
            collocations: vec![],
            inflections: inflections.iter().map(|s| s.to_string()).collect(),
            frequency_tier: 1,
            audio_url: None,
            is_custom: false,
        }
    }

    #[test]
    fn matches_irregular_verb_inflection() {
        let w = sample_word(
            "undergo",
            "verb",
            &["undergo", "undergoes", "underwent", "undergone", "undergoing"],
            "The alloy must undergo thermal stress testing.",
        );
        let res = validate_sentence_locally(
            &w,
            "Several coastal ecosystems underwent rapid warming over the last decade.",
        );
        assert!(res.passed);
        assert_eq!(res.matched_form.as_deref(), Some("underwent"));
        assert_eq!(res.score, 100);
    }

    #[test]
    fn matches_separable_phrasal_verb() {
        let w = sample_word(
            "carry out",
            "phrasal_verb",
            &["carry out", "carries out", "carried out", "carrying out"],
            "Scientists carried out a controlled study.",
        );
        let res = validate_sentence_locally(
            &w,
            "The engineering team carried the durability test out yesterday.",
        );
        assert!(res.passed);
        assert!(res.matched_form.is_some());
    }

    #[test]
    fn rejects_copied_example_sentence() {
        let w = sample_word(
            "absorb",
            "verb",
            &["absorb", "absorbs", "absorbed", "absorbing"],
            "Dark surfaces absorb more solar radiation than white ones.",
        );
        let res = validate_sentence_locally(
            &w,
            "Dark surfaces absorb more solar radiation than white ones.",
        );
        assert!(!res.passed);
    }
}
