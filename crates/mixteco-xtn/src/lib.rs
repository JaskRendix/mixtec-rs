use mixteco_core::LanguageProfile;

pub struct XtnProfile;

impl LanguageProfile for XtnProfile {
    fn normalize(&self, text: &str) -> String {
        mixteco_orthography::normalize(text)
    }

    fn search_form(&self, text: &str) -> String {
        mixteco_search::search_form(text)
    }

    fn ipa(&self, text: &str) -> String {
        mixteco_phonology::to_ipa(text)
    }

    fn tokenize(&self, text: &str) -> Vec<String> {
        mixteco_core::tokenize(text)
    }
}

#[cfg(test)]
mod tests {
    use super::XtnProfile;
    use mixteco_core::LanguageProfile;

    #[test]
    fn profile_methods_capture_current_behavior_independently() {
        let profile = XtnProfile;

        assert_eq!(profile.normalize("Ña'yiu"), "ñaꞌyiu");
        assert_eq!(profile.search_form("ÑA'yiu"), "ñayiu");
        assert_eq!(profile.search_form("ÑA’yiu"), "ñayiu");
        assert_eq!(profile.ipa("ñaꞌyiu"), "ñaʔyiu");
        assert_eq!(profile.tokenize("Ñayiu, ka"), ["ñayiu", "ka"]);
    }
}
