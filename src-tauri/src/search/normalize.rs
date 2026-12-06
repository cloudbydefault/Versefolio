use unicode_normalization::UnicodeNormalization;

/// Latin-script search normalization: lowercase + strip combining marks.
pub fn normalize_latin(input: &str) -> String {
    input
        .nfkd()
        .filter(|c| !unicode_normalization::char::is_combining_mark(*c))
        .collect::<String>()
        .to_lowercase()
}

pub fn search_key_from_display(display: &str) -> String {
    normalize_latin(display)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_french_accents_for_search() {
        assert_eq!(
            normalize_latin("créé"),
            normalize_latin("cree")
        );
        assert!(normalize_latin("Genèse").contains('g'));
    }
}