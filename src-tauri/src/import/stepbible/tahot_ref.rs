/// TAHOT reference parsing independent of OSIS/edition policy.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TahotRef {
    pub step_book: String,
    pub chapter: u32,
    pub verse_label: String,
    pub position: String,
    pub reading_flag: String,
}

pub fn parse_tahot_line_ref(ref_part: &str) -> Option<TahotRef> {
    let (ref_core, reading_flag) = ref_part.rsplit_once('=').unwrap_or((ref_part, "L"));
    let hash = ref_core.find('#')?;
    let before_hash = &ref_core[..hash];
    let after_hash = &ref_core[hash + 1..];
    let (book_part, tail) = before_hash.split_once('.')?;
    let (ch_str, verse_label) = tail.split_once('.')?;
    let chapter: u32 = ch_str.trim().parse().ok()?;
    if chapter == 0 || verse_label.is_empty() {
        return None;
    }
    let position = after_hash.split('=').next().unwrap_or(after_hash).to_string();
    Some(TahotRef {
        step_book: book_part.to_string(),
        chapter,
        verse_label: verse_label.to_string(),
        position,
        reading_flag: reading_flag.to_string(),
    })
}

/// Leading verse number from STEPBible `verse_label` (e.g. `0(3.1)` → 0, `7(9.6)` → 7).
/// Returns `None` when the label has no leading digits (invalid for import).
pub fn verse_sort_key(verse_label: &str) -> Option<u32> {
    let digits: String = verse_label
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect();
    if digits.is_empty() {
        return None;
    }
    digits.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_verse_label() {
        let r = parse_tahot_line_ref("Gen.5.31.2#01=L").unwrap();
        assert_eq!(r.chapter, 5);
        assert_eq!(r.verse_label, "31.2");
        assert_eq!(verse_sort_key(&r.verse_label), Some(31));
    }

    #[test]
    fn parenthetical_label() {
        let r = parse_tahot_line_ref("Isa.9.7(9.6)#01=L").unwrap();
        assert_eq!(r.verse_label, "7(9.6)");
        assert_eq!(verse_sort_key(&r.verse_label), Some(7));
    }

    #[test]
    fn simple_verse() {
        let r = parse_tahot_line_ref("Gen.1.1#07=L").unwrap();
        assert_eq!(r.verse_label, "1");
    }

    #[test]
    fn psalm_superscription_zero() {
        let r = parse_tahot_line_ref("Psa.3.0(3.1)#01=L").unwrap();
        assert_eq!(r.verse_label, "0(3.1)");
        assert_eq!(verse_sort_key(&r.verse_label), Some(0));
    }

    #[test]
    fn no_leading_digit_is_none() {
        assert_eq!(verse_sort_key("title"), None);
    }
}