//! Strong identifier classification (classical vs STEP extended).

pub const CLASSICAL_GREEK_MAX: u32 = 5624;
pub const CLASSICAL_HEBREW_MAX: u32 = 8674;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StrongClassification {
    pub extended: String,
    /// Traditional four-digit Strong number when in classical range (e.g. G0026, H7225).
    pub classical: String,
    pub language: char,
    pub numeric: u32,
    pub suffix: String,
    pub is_classical_range: bool,
}

/// Normalize user input to a classified Strong id (case-insensitive `g`/`h`, optional braces).
pub fn classify_strong_id(raw: &str) -> Option<StrongClassification> {
    let s = raw
        .trim()
        .trim_matches(|c| c == '{' || c == '}')
        .to_uppercase();
    if s.is_empty() {
        return None;
    }
    let lang = s.chars().next()?;
    if lang != 'G' && lang != 'H' {
        return None;
    }
    let tail: String = s.chars().skip(1).collect();
    let mut digits = String::new();
    let mut suffix = String::new();
    for ch in tail.chars() {
        if ch.is_ascii_digit() {
            if suffix.is_empty() {
                digits.push(ch);
            } else {
                suffix.push(ch);
            }
        } else {
            suffix.push(ch);
        }
    }
    if digits.is_empty() {
        return None;
    }
    let numeric: u32 = digits.parse().ok()?;
    let max = if lang == 'G' {
        CLASSICAL_GREEK_MAX
    } else {
        CLASSICAL_HEBREW_MAX
    };
    let is_classical_range = numeric <= max;
    let classical = if is_classical_range {
        format!("{lang}{numeric:04}")
    } else {
        String::new()
    };
    let extended = if suffix.is_empty() {
        format!("{lang}{numeric:04}")
    } else {
        format!("{lang}{numeric:04}{suffix}")
    };
    Some(StrongClassification {
        extended,
        classical,
        language: lang,
        numeric,
        suffix,
        is_classical_range,
    })
}

pub fn classical_from_field(field: &str) -> (String, String) {
    let mut extended = String::new();
    let mut classical = String::new();
    for part in field.split(|c| c == '/' || c == '{' || c == '}' || c == ',') {
        let p = part.trim();
        if p.is_empty() {
            continue;
        }
        if let Some(c) = classify_strong_id(p) {
            if extended.is_empty() {
                extended = c.extended.clone();
            }
            if classical.is_empty() && !c.classical.is_empty() {
                classical = c.classical.clone();
            } else if classical.is_empty() && c.is_classical_range {
                classical = format!("{}:{:04}", c.language, c.numeric);
            }
        }
    }
    if classical.is_empty() && !extended.is_empty() {
        if let Some(c) = classify_strong_id(&extended) {
            classical = c.classical;
        }
    }
    (classical, extended)
}

pub fn greek_strong_from_tagnt(field: &str) -> (String, String) {
    let id = field.split('=').next().unwrap_or("").trim();
    if id.is_empty() {
        return (String::new(), String::new());
    }
    if let Some(c) = classify_strong_id(id) {
        return (c.classical, c.extended);
    }
    (String::new(), id.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn g26_classical() {
        let c = classify_strong_id("G0026").unwrap();
        assert_eq!(c.classical, "G0026");
        assert!(c.is_classical_range);
    }

    #[test]
    fn extended_greek_beyond_classical() {
        let c = classify_strong_id("G5625").unwrap();
        assert!(!c.is_classical_range);
        assert!(c.classical.is_empty());
        assert_eq!(c.extended, "G5625");
    }

    #[test]
    fn hebrew_h7225() {
        let (_, ext) = classical_from_field("{H7225G}");
        assert!(!ext.is_empty());
    }

    #[test]
    fn greek_field_with_equals() {
        let (c, e) = greek_strong_from_tagnt("G26=N-ASF");
        assert_eq!(c, "G0026");
        assert!(!e.is_empty());
    }

    #[test]
    fn lowercase_and_short_form_normalize_to_classical() {
        let c = classify_strong_id("g25").unwrap();
        assert_eq!(c.classical, "G0025");
        assert_eq!(c.extended, "G0025");
        let c2 = classify_strong_id("G25").unwrap();
        assert_eq!(c2.classical, "G0025");
    }

    #[test]
    fn hebrew_short_form() {
        let c = classify_strong_id("h7225").unwrap();
        assert_eq!(c.classical, "H7225");
    }
}