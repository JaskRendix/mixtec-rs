pub fn normalize(input: &str) -> String {
    input.to_lowercase().replace(['\'', '’'], "ꞌ")
}

#[cfg(test)]
mod tests {
    use super::normalize;

    #[test]
    fn normalize_lowercases_and_converts_apostrophe_variants() {
        assert_eq!(normalize("Ña'yiu ña’yiu ñaꞌyiu"), "ñaꞌyiu ñaꞌyiu ñaꞌyiu");
    }

    #[test]
    fn normalize_is_idempotent_for_current_rules() {
        let normalized = normalize("Ña'yiu ña’yiu ñaꞌyiu");
        assert_eq!(normalize(&normalized), normalized);
    }
}
