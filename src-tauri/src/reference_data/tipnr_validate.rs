//! TIPNR master-record validation (source-structure guards).

/// Reject documentation rows, regex extractors, and `@Brief*` header lines mistaken as entities.
pub fn looks_like_tipnr_master_record(line: &str) -> bool {
    let line = line.trim();
    if line.len() < 4 || line.len() > 240 {
        return false;
    }
    if line.starts_with('–')
        || line.starts_with('-')
        || line.starts_with('‖')
        || line.starts_with('*')
        || line.starts_with('^')
    {
        return false;
    }
    let lower = line.to_ascii_lowercase();
    if lower.starts_with("@brief")
        || lower.starts_with("@article")
        || lower.starts_with("@short")
        || line.starts_with("@Brief")
    {
        return false;
    }
    if line.contains("(PERSON|PLACE")
        || line.contains("EXTRACT data")
        || line.contains("\\r\\n")
        || line.contains("FIELD DESCRIPTIONS")
        || line.contains("UnifiedName=uStrong")
        || line.contains("Records are separated")
    {
        return false;
    }
    let at = match line.find('@') {
        Some(i) if i > 0 => i,
        _ => return false,
    };
    let tail = &line[at..];
    let has_eq = tail.contains('=') || tail.contains('═');
    if !has_eq {
        return false;
    }
    let name = line[..at].trim();
    if name.is_empty() || name.len() > 120 {
        return false;
    }
    if name == "Total" || name.eq_ignore_ascii_case("All names") {
        return false;
    }
    true
}

/// Human-facing display name; keep `tipnr_key` / `source_person_id` as the authoritative id string.
pub fn normalize_tipnr_display_name(raw_before_at: &str) -> String {
    let raw = raw_before_at.trim();
    let leaf = raw.rsplit('|').next().unwrap_or(raw).trim();
    if let Some(rest) = leaf.strip_prefix("a_wife_of_") {
        return format!("Wife of {}", humanize_snake_identifier(rest));
    }
    if let Some(rest) = leaf.strip_prefix("a_husband_of_") {
        return format!("Husband of {}", humanize_snake_identifier(rest));
    }
    if let Some(rest) = leaf.strip_prefix("daughter1_of_") {
        return format!("Daughter of {}", humanize_snake_identifier(rest));
    }
    if let Some(rest) = leaf.strip_prefix("daughter2_of_") {
        return format!("Daughter of {}", humanize_snake_identifier(rest));
    }
    if let Some(rest) = leaf.strip_prefix("son_of_") {
        return format!("Son of {}", humanize_snake_identifier(rest));
    }
    if leaf.contains('_') && !leaf.contains(' ') && leaf.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return humanize_snake_identifier(leaf);
    }
    leaf.to_string()
}

fn humanize_snake_identifier(s: &str) -> String {
    s.split('_')
        .filter(|p| !p.is_empty())
        .map(|p| {
            let mut c = p.chars();
            match c.next() {
                None => String::new(),
                Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_documentation_and_regex_rows() {
        assert!(!looks_like_tipnr_master_record("* Include any part of this data"));
        assert!(!looks_like_tipnr_master_record(
            r"EXTRACT data for Lexicon:^\$=+ (PERSON|PLACE|OTHER).*@Briefest= x"
        ));
        assert!(!looks_like_tipnr_master_record("@Briefest= From Tribe"));
        assert!(!looks_like_tipnr_master_record("– Total\tAll names"));
    }

    #[test]
    fn accepts_real_master_line_shape() {
        assert!(looks_like_tipnr_master_record(
            "Aaron@Exo.4.14-Heb=H0175"
        ));
        assert!(looks_like_tipnr_master_record(
            "a_wife_of_Ezekiel@Ezk.24.18=H3168I"
        ));
    }

    #[test]
    fn normalizes_unnamed_spouse_keys() {
        assert_eq!(
            normalize_tipnr_display_name("a_wife_of_Ezekiel"),
            "Wife of Ezekiel"
        );
        assert_eq!(
            normalize_tipnr_display_name("a_wife_of_Lot"),
            "Wife of Lot"
        );
    }
}