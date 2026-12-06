use mixteco_dictionary::{
    dictionary, mixtec_frequencies, spanish_word_frequencies, translation_candidates,
};
use std::collections::HashMap;
use std::path::PathBuf;

fn fixture_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../test-fixtures/minimal_parallel.csv")
}

#[test]
fn spanish_word_frequencies_counts_normalized_target_tokens() {
    let path = fixture_path();
    let frequencies = spanish_word_frequencies(path.to_str().unwrap()).unwrap();

    assert_eq!(frequencies.get("pueblo"), Some(&6));
    assert_eq!(frequencies.get("gente"), Some(&3));
    assert_eq!(frequencies.get("hombre"), Some(&3));
    assert_eq!(frequencies.get("de"), Some(&3));
}

#[test]
fn mixtec_frequencies_uses_the_current_search_form() {
    let path = fixture_path();
    let frequencies = mixtec_frequencies(path.to_str().unwrap()).unwrap();

    assert_eq!(frequencies.get("ñayiu"), Some(&15));
    assert_eq!(frequencies.get("ka"), Some(&3));
    assert_eq!(frequencies.len(), 2);
}

#[test]
fn translation_candidates_returns_multiple_candidates_and_filters_stopwords() {
    let path = fixture_path();
    let candidates = translation_candidates(path.to_str().unwrap(), "ñayiu").unwrap();
    let by_word: HashMap<_, _> = candidates
        .iter()
        .map(|candidate| (candidate.spanish.as_str(), candidate))
        .collect();

    assert_eq!(by_word.len(), 3);
    assert_eq!(by_word["pueblo"].cooccurrences, 6);
    assert_eq!(by_word["pueblo"].global_frequency, 6);
    assert_eq!(by_word["gente"].cooccurrences, 3);
    assert_eq!(by_word["hombre"].cooccurrences, 3);
    assert!(!by_word.contains_key("de"));

    let pueblo_score = 6.0 / (6.0_f64).sqrt();
    assert!((by_word["pueblo"].score - pueblo_score).abs() < 1e-12);
}

#[test]
fn dictionary_applies_mixtec_frequency_threshold() {
    let path = fixture_path();
    let entries = dictionary(path.to_str().unwrap(), 15).unwrap();

    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].lemma, "ñayiu");
    assert_eq!(entries[0].frequency, 15);

    let candidates: HashMap<_, _> = entries[0]
        .translations
        .iter()
        .map(|candidate| (candidate.spanish.as_str(), candidate.cooccurrences))
        .collect();
    assert_eq!(candidates.len(), 3);
    assert_eq!(candidates["pueblo"], 6);
    assert_eq!(candidates["gente"], 3);
    assert_eq!(candidates["hombre"], 3);
}
