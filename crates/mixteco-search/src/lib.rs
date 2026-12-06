use mixteco_orthography::normalize;

pub fn search_form(input: &str) -> String {
    normalize(input).replace('ꞌ', "")
}

#[cfg(test)]
mod tests {
    use super::search_form;

    #[test]
    fn search_form_normalizes_apostrophes_then_removes_glottal_marker() {
        assert_eq!(search_form("Ña'yiu"), "ñayiu");
        assert_eq!(search_form("Ña’yiu"), "ñayiu");
        assert_eq!(search_form("Ñaꞌyiu"), "ñayiu");
    }
}
