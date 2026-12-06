pub fn to_ipa(word: &str) -> String {
    word.replace("ꞌ", "ʔ")
}

#[cfg(test)]
mod tests {
    use super::to_ipa;

    #[test]
    fn to_ipa_replaces_the_glottal_marker() {
        assert_eq!(to_ipa("ñaꞌyiu"), "ñaʔyiu");
        assert_eq!(to_ipa("ñayiu"), "ñayiu");
    }
}
