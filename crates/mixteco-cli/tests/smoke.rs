use std::path::PathBuf;
use std::process::Command;

#[test]
fn stats_command_reports_fixture_counts() {
    let corpus =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../test-fixtures/minimal_parallel.csv");
    let output = Command::new(env!("CARGO_BIN_EXE_mixteco-cli"))
        .arg("stats")
        .arg(corpus)
        .output()
        .unwrap();

    assert!(
        output.status.success(),
        "command failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("Sentence pairs: 3"));
    assert!(stdout.contains("Source words : 18"));
    assert!(stdout.contains("Target words : 15"));
}

#[test]
fn search_command_normalizes_apostrophe_variants_and_glottal_markers() {
    let output = Command::new(env!("CARGO_BIN_EXE_mixteco-cli"))
        .args(["search", "ÑA’yiu"])
        .output()
        .unwrap();

    assert!(
        output.status.success(),
        "command failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8(output.stdout).unwrap().trim(), "ñayiu");
}
