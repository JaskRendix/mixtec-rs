pub fn tokenize(text: &str) -> Vec<String> {
    text.split_whitespace()
        .map(|w| {
            w.trim_matches(|c: char| c.is_ascii_punctuation() || matches!(c, '"' | '«' | '»'))
                .to_lowercase()
        })
        .filter(|w| !w.is_empty())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::tokenize;

    #[test]
    fn tokenize_lowercases_and_trims_current_boundary_punctuation() {
        assert_eq!(
            tokenize(" Ñayiu, \"KA.\" ña'yiu "),
            ["ñayiu", "ka", "ña'yiu"]
        );
    }

    #[test]
    fn tokenize_preserves_internal_apostrophes() {
        assert_eq!(
            tokenize("ña'yiu ña’yiu ñaꞌyiu"),
            ["ña'yiu", "ña’yiu", "ñaꞌyiu"]
        );
    }
}
