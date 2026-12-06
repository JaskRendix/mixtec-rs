use mixteco_corpus::load_csv;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_TEMP_FILE: AtomicUsize = AtomicUsize::new(0);

fn fixture_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../test-fixtures")
        .join(name)
}

fn bundled_corpus_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../Spanish-Mazatec and Spanish-Mixtec")
        .join(name)
}

fn temporary_path() -> PathBuf {
    let id = NEXT_TEMP_FILE.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!(
        "mixteco-loader-test-{}-{id}.csv",
        std::process::id()
    ))
}

struct TempCsv(PathBuf);

impl TempCsv {
    fn from_bytes(bytes: &[u8]) -> Self {
        let path = temporary_path();
        fs::write(&path, bytes).unwrap();
        Self(path)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempCsv {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

fn assert_diagnostic_contains(error: anyhow::Error, expected_fragments: &[&str]) {
    let diagnostic = format!("{error:#}");

    for fragment in expected_fragments {
        assert!(
            diagnostic.contains(fragment),
            "expected diagnostic to contain {fragment:?}, got: {diagnostic}"
        );
    }
}

#[test]
fn load_csv_reports_missing_file_path() {
    let path = temporary_path();
    assert!(!path.exists());

    let error = load_csv(&path).expect_err("missing input should fail");

    assert_diagnostic_contains(
        error,
        &["cannot open corpus CSV", &path.display().to_string()],
    );
}

#[test]
fn load_csv_rejects_zero_byte_file_with_header_diagnostic() {
    let input = TempCsv::from_bytes(b"");
    let error = load_csv(input.path()).expect_err("empty file should fail");

    assert_diagnostic_contains(error, &["corpus CSV", "empty", "header"]);
}

#[test]
fn load_csv_accepts_header_only_file_as_empty_corpus() {
    let input = TempCsv::from_bytes(b"source_sentence,target_sentence\n");

    let pairs = load_csv(input.path()).unwrap();

    assert!(pairs.is_empty());
}

#[test]
fn load_csv_reports_missing_required_columns_for_headerless_input() {
    let input = TempCsv::from_bytes(b"Mixtec text,Spanish text\nTnoo,palabra\n");
    let error = load_csv(input.path()).expect_err("headerless input should fail");

    assert_diagnostic_contains(
        error,
        &[
            "missing required column",
            "source_sentence",
            "target_sentence",
        ],
    );
}

#[test]
fn load_csv_reports_exact_required_name_when_header_is_misspelled() {
    let input = TempCsv::from_bytes(b"source_sentence ,target_sentence\nMixtec,Spanish\n");
    let error = load_csv(input.path()).expect_err("misspelled header should fail");

    assert_diagnostic_contains(error, &["missing required column", "source_sentence"]);
}

#[test]
fn load_csv_accepts_extra_columns_with_empty_header_names() {
    let pairs = load_csv(fixture_path("extra-columns.csv")).unwrap();

    assert_eq!(pairs.len(), 1);
    assert_eq!(pairs[0].source_sentence, "Mixtec text");
    assert_eq!(pairs[0].target_sentence, "Spanish text");
}

#[test]
fn load_csv_keeps_currently_supported_bundled_corpora_loadable() {
    let corpus_files = [
        "xtnNT-es(mextec).csv",
        "xtn-new-testament.csv",
        "xtn-constitution.csv",
        "maqNT-es(Mazatec).csv",
    ];

    for file in corpus_files {
        let path = bundled_corpus_path(file);
        let pairs = load_csv(&path)
            .unwrap_or_else(|error| panic!("failed to load {}: {error:#}", path.display()));
        assert!(
            !pairs.is_empty(),
            "{} should contain sentence pairs",
            path.display()
        );
    }
}

#[test]
fn load_csv_preserves_empty_source_sentence() {
    let input = TempCsv::from_bytes(b"source_sentence,target_sentence\n,Spanish text\n");
    let pairs = load_csv(input.path()).unwrap();

    assert_eq!(pairs.len(), 1);
    assert_eq!(pairs[0].source_sentence, "");
    assert_eq!(pairs[0].target_sentence, "Spanish text");
}

#[test]
fn load_csv_preserves_empty_target_sentence() {
    let input = TempCsv::from_bytes(b"source_sentence,target_sentence\nMixtec text,\n");
    let pairs = load_csv(input.path()).unwrap();

    assert_eq!(pairs.len(), 1);
    assert_eq!(pairs[0].source_sentence, "Mixtec text");
    assert_eq!(pairs[0].target_sentence, "");
}

#[test]
fn load_csv_preserves_rows_with_both_sentence_fields_empty() {
    let input = TempCsv::from_bytes(b"source_sentence,target_sentence\n,\n");
    let pairs = load_csv(input.path()).unwrap();

    assert_eq!(pairs.len(), 1);
    assert_eq!(pairs[0].source_sentence, "");
    assert_eq!(pairs[0].target_sentence, "");
}

#[test]
fn load_csv_reports_malformed_quote_with_record_context() {
    let error = load_csv(fixture_path("malformed-quote.csv"))
        .expect_err("unterminated quoted field should fail");

    assert_diagnostic_contains(error, &["cannot parse corpus CSV", "record 1"]);
}

#[test]
fn load_csv_reports_malformed_record_width_with_record_context() {
    let input = TempCsv::from_bytes(b"source_sentence,target_sentence\nMixtec text\n");
    let error = load_csv(input.path()).expect_err("short record should fail");

    assert_diagnostic_contains(error, &["cannot parse corpus CSV", "record 1"]);
}

#[test]
fn load_csv_reports_invalid_utf8() {
    let input = TempCsv::from_bytes(b"source_sentence,target_sentence\n\xff,Spanish text\n");
    let error = load_csv(input.path()).expect_err("invalid UTF-8 should fail");

    assert_diagnostic_contains(
        error,
        &[
            "corpus CSV",
            &input.path().display().to_string(),
            "invalid UTF-8",
        ],
    );
}
