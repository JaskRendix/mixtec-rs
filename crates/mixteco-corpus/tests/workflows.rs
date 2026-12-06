use mixteco_corpus::{
    concordance, contexts, export_contexts, export_kwic, export_vocab, kwic, load_csv, stats,
    top_words, vocabulary_stats, word_frequencies,
};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_TEMP_FILE: AtomicUsize = AtomicUsize::new(0);

fn fixture_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../test-fixtures/minimal_parallel.csv")
}

struct TempCsv(PathBuf);

impl TempCsv {
    fn new() -> Self {
        let id = NEXT_TEMP_FILE.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "mixteco-corpus-test-{}-{id}.csv",
            std::process::id()
        ));
        Self(path)
    }

    fn path(&self) -> &PathBuf {
        &self.0
    }
}

impl Drop for TempCsv {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

fn read_csv(path: &TempCsv) -> (Vec<String>, Vec<Vec<String>>) {
    let mut reader = csv::Reader::from_path(path.path()).unwrap();
    let headers = reader
        .headers()
        .unwrap()
        .iter()
        .map(str::to_owned)
        .collect();
    let rows = reader
        .records()
        .map(|record| {
            record
                .unwrap()
                .iter()
                .map(str::to_owned)
                .collect::<Vec<_>>()
        })
        .collect();
    (headers, rows)
}

#[test]
fn load_csv_preserves_unicode_quoted_commas_order_and_duplicates() {
    let pairs = load_csv(fixture_path()).unwrap();

    assert_eq!(pairs.len(), 3);
    assert_eq!(
        pairs[0].source_sentence,
        "Ñayiu ñayiu, ka ña'yiu ña’yiu ñaꞌyiu."
    );
    assert_eq!(pairs[0].target_sentence, "pueblo, pueblo gente hombre de.");
    assert_eq!(pairs[0].source_sentence, pairs[1].source_sentence);
    assert_eq!(pairs[1].target_sentence, pairs[2].target_sentence);
}

#[test]
fn load_csv_returns_an_error_when_a_required_column_is_missing() {
    let input = TempCsv::new();
    fs::write(input.path(), "source_sentence\nMixtec text\n").unwrap();

    assert!(load_csv(input.path()).is_err());
}

#[test]
fn stats_counts_pairs_and_current_whitespace_tokens() {
    let result = stats(fixture_path()).unwrap();

    assert_eq!(result.pairs, 3);
    assert_eq!(result.source_words, 18);
    assert_eq!(result.target_words, 15);
}

#[test]
fn word_frequencies_counts_current_source_tokens() {
    let frequencies = word_frequencies(fixture_path()).unwrap();

    assert_eq!(frequencies.get("ñayiu"), Some(&6));
    assert_eq!(frequencies.get("ka"), Some(&3));
    assert_eq!(frequencies.get("ña'yiu"), Some(&3));
    assert_eq!(frequencies.get("ña’yiu"), Some(&3));
    assert_eq!(frequencies.get("ñaꞌyiu"), Some(&3));
    assert_eq!(frequencies.len(), 5);
}

#[test]
fn vocabulary_stats_reports_hapax_and_most_common_word() {
    let result = vocabulary_stats(fixture_path()).unwrap();

    assert_eq!(result.unique_words, 5);
    assert_eq!(result.hapax_words, 0);
    assert_eq!(result.hapax_rate, 0.0);
    assert_eq!(result.most_common_word, "ñayiu");
    assert_eq!(result.most_common_count, 6);
}

#[test]
fn top_words_respects_limit_without_asserting_tied_order() {
    let result = top_words(fixture_path(), 1).unwrap();

    assert_eq!(result, [("ñayiu".to_owned(), 6)]);
    assert!(top_words(fixture_path(), 0).unwrap().is_empty());
}

#[test]
fn concordance_returns_one_hit_per_matching_pair() {
    let hits = concordance(fixture_path(), "ñayiu").unwrap();

    assert_eq!(hits.len(), 3);
    assert!(hits.iter().all(|hit| hit.source.contains("Ñayiu")));
    assert!(hits.iter().all(|hit| hit.target.contains("pueblo")));
}

#[test]
fn kwic_returns_each_matching_occurrence_and_handles_sentence_edges() {
    let hits = kwic(fixture_path(), "ñayiu", 1).unwrap();

    assert_eq!(hits.len(), 15);
    assert_eq!(hits[0].left, "");
    assert_eq!(hits[0].keyword, "ñayiu");
    assert_eq!(hits[0].right, "ñayiu");
    assert_eq!(hits[0].translation, "pueblo, pueblo gente hombre de.");

    assert_eq!(hits[14].left, "ña’yiu");
    assert_eq!(hits[14].keyword, "ñaꞌyiu");
    assert_eq!(hits[14].right, "");
}

#[test]
fn contexts_counts_each_matching_occurrence() {
    let result = contexts(fixture_path(), "ñayiu").unwrap();
    let left: HashMap<_, _> = result.left.into_iter().collect();
    let right: HashMap<_, _> = result.right.into_iter().collect();

    assert_eq!(
        left,
        HashMap::from([
            ("ñayiu".to_owned(), 3),
            ("ka".to_owned(), 3),
            ("ña'yiu".to_owned(), 3),
            ("ña’yiu".to_owned(), 3),
        ])
    );
    assert_eq!(
        right,
        HashMap::from([
            ("ñayiu".to_owned(), 3),
            ("ka".to_owned(), 3),
            ("ña’yiu".to_owned(), 3),
            ("ñaꞌyiu".to_owned(), 3),
        ])
    );
}

#[test]
fn export_vocab_writes_header_and_expected_counts() {
    let output = TempCsv::new();
    export_vocab(fixture_path(), output.path()).unwrap();

    let (headers, rows) = read_csv(&output);
    assert_eq!(headers, ["word", "count"]);

    let frequencies: HashMap<_, _> = rows
        .into_iter()
        .map(|row| (row[0].clone(), row[1].parse::<usize>().unwrap()))
        .collect();
    assert_eq!(frequencies.get("ñayiu"), Some(&6));
    assert_eq!(frequencies.get("ñaꞌyiu"), Some(&3));
    assert_eq!(frequencies.len(), 5);
}

#[test]
fn export_contexts_writes_expected_records_without_requiring_tie_order() {
    let output = TempCsv::new();
    export_contexts(fixture_path(), "ñayiu", output.path()).unwrap();

    let (headers, rows) = read_csv(&output);
    assert_eq!(headers, ["direction", "word", "count"]);

    let records: HashSet<_> = rows
        .into_iter()
        .map(|row| {
            (
                row[0].clone(),
                row[1].clone(),
                row[2].parse::<usize>().unwrap(),
            )
        })
        .collect();
    assert!(records.contains(&("left".into(), "ñayiu".into(), 3)));
    assert!(records.contains(&("right".into(), "ñaꞌyiu".into(), 3)));
    assert_eq!(records.len(), 8);
}

#[test]
fn export_kwic_writes_all_hits_and_boundary_contexts() {
    let output = TempCsv::new();
    export_kwic(fixture_path(), "ñayiu", output.path(), 1).unwrap();

    let (headers, rows) = read_csv(&output);
    assert_eq!(headers, ["left", "keyword", "right", "translation"]);
    assert_eq!(rows.len(), 15);
    assert_eq!(rows[0][0], "");
    assert_eq!(rows[0][1], "ñayiu");
    assert_eq!(rows[0][2], "ñayiu");
    assert_eq!(rows[14][0], "ña’yiu");
    assert_eq!(rows[14][1], "ñaꞌyiu");
    assert_eq!(rows[14][2], "");
}
