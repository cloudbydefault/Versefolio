use crate::models::SpaceItemVerse;
use std::collections::BTreeMap;

/// Compact passage label for knowledge index (e.g. `Hebrews 11:1–6`).
pub fn compact_passage_ref_label(verses: &[SpaceItemVerse]) -> String {
    if verses.is_empty() {
        return String::new();
    }
    let mut groups: BTreeMap<(String, String), BTreeMap<u32, Vec<u32>>> = BTreeMap::new();
    for v in verses {
        groups
            .entry((v.osis_id.clone(), v.book_name.clone()))
            .or_default()
            .entry(v.chapter)
            .or_default()
            .push(v.verse);
    }
    let mut parts = Vec::new();
    for ((_, book_name), chapters) in groups {
        for (chapter, mut verse_list) in chapters {
            verse_list.sort_unstable();
            verse_list.dedup();
            let segs = verse_ranges(&verse_list);
            parts.push(format!("{book_name} {chapter}:{segs}"));
        }
    }
    parts.join("; ")
}

fn verse_ranges(verses: &[u32]) -> String {
    if verses.is_empty() {
        return String::new();
    }
    let mut segs = Vec::new();
    let mut start = verses[0];
    let mut prev = verses[0];
    for &v in &verses[1..] {
        if v == prev + 1 {
            prev = v;
            continue;
        }
        segs.push(format_range(start, prev));
        start = v;
        prev = v;
    }
    segs.push(format_range(start, prev));
    segs.join(", ")
}

fn format_range(start: u32, end: u32) -> String {
    if start == end {
        start.to_string()
    } else {
        format!("{start}–{end}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(book: &str, osis: &str, ch: u32, verse: u32) -> SpaceItemVerse {
        SpaceItemVerse {
            edition_id: "BSB".into(),
            osis_id: osis.into(),
            book_name: book.into(),
            chapter: ch,
            verse,
            display_text: String::new(),
            text_unresolved: false,
        }
    }

    #[test]
    fn compact_consecutive_and_gapped_verses() {
        let verses: Vec<_> = (1..=6)
            .map(|n| v("Hebrews", "Heb", 11, n))
            .chain((31..=39).map(|n| v("Romans", "Rom", 8, n)))
            .collect();
        let label = compact_passage_ref_label(&verses);
        assert!(label.contains("Hebrews 11:1–6"));
        assert!(label.contains("Romans 8:31–39"));
    }

    #[test]
    fn does_not_merge_nonconsecutive() {
        let verses = vec![v("2 Kings", "2Kgs", 6, 8), v("2 Kings", "2Kgs", 6, 16)];
        let label = compact_passage_ref_label(&verses);
        assert_eq!(label, "2 Kings 6:8, 16");
    }
}