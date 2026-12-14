use crate::import::lexical_extract::LexicalSpan;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DisplaySegment {
    Word {
        text: String,
        word_index: u32,
    },
    Text(String),
}

#[derive(Debug, Clone, Default)]
pub struct AlignStats {
    pub source_spans: u64,
    pub matched: u64,
    pub unmatched: u64,
    pub ambiguous: u64,
}

#[derive(Debug, Clone)]
pub struct AlignedSpan {
    pub word_index: u32,
    pub surface: String,
    pub strong_ids: String,
}

fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '\'' || c == '’' || c == '_' || c == '\u{00df}'
}

pub fn segment_display_text(text: &str) -> Vec<DisplaySegment> {
    let mut out = Vec::new();
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0usize;
    let mut word_index = 0u32;
    while i < chars.len() {
        if is_word_char(chars[i]) {
            let start = i;
            i += 1;
            while i < chars.len() && is_word_char(chars[i]) {
                i += 1;
            }
            let text: String = chars[start..i].iter().collect();
            out.push(DisplaySegment::Word { text, word_index });
            word_index += 1;
        } else {
            let start = i;
            i += 1;
            while i < chars.len() && !is_word_char(chars[i]) {
                i += 1;
            }
            out.push(DisplaySegment::Text(chars[start..i].iter().collect()));
        }
    }
    out
}

pub fn display_text_from_segments(segments: &[DisplaySegment]) -> String {
    segments
        .iter()
        .map(|s| match s {
            DisplaySegment::Word { text, .. } => text.as_str(),
            DisplaySegment::Text(t) => t.as_str(),
        })
        .collect()
}

fn normalize_word(s: &str) -> String {
    s.trim()
        .trim_matches(|c: char| !c.is_alphanumeric() && c != '\'' && c != '’')
        .to_lowercase()
}

pub fn words_match(display_word: &str, span_surface: &str) -> bool {
    if span_surface.contains('\\') || span_surface.contains('|') {
        return false;
    }
    let a = normalize_word(display_word);
    let b = normalize_word(span_surface);
    if a.is_empty() || b.is_empty() {
        return false;
    }
    a == b || a.contains(&b) || b.contains(&a)
}

pub fn align_spans_to_display(display: &str, spans: &[LexicalSpan]) -> (Vec<AlignedSpan>, AlignStats) {
    let segments = segment_display_text(display);
    let words: Vec<(u32, String)> = segments
        .iter()
        .filter_map(|s| match s {
            DisplaySegment::Word { text, word_index } => Some((*word_index, text.clone())),
            _ => None,
        })
        .collect();

    let mut stats = AlignStats {
        source_spans: spans.len() as u64,
        ..Default::default()
    };
    let mut aligned: Vec<AlignedSpan> = Vec::new();
    let mut cursor = 0usize;
    let mut by_index: std::collections::HashMap<u32, usize> = std::collections::HashMap::new();

    for span in spans {
        if span.strong_id.is_empty() || span.surface.is_empty() {
            stats.unmatched += 1;
            continue;
        }
        let mut hit: Option<(u32, String)> = None;
        for (j, (idx, w)) in words.iter().enumerate().skip(cursor) {
            if words_match(w, &span.surface) {
                hit = Some((*idx, w.clone()));
                cursor = j + 1;
                break;
            }
        }
        let Some((word_index, display_word)) = hit else {
            stats.unmatched += 1;
            continue;
        };
        if let Some(existing) = by_index.get(&word_index) {
            let prev = &mut aligned[*existing];
            if prev.strong_ids != span.strong_id && !prev.strong_ids.contains(&span.strong_id) {
                prev.strong_ids = format!("{},{}", prev.strong_ids, span.strong_id);
            }
            stats.ambiguous += 1;
            stats.matched += 1;
            continue;
        }
        by_index.insert(word_index, aligned.len());
        aligned.push(AlignedSpan {
            word_index,
            surface: display_word,
            strong_ids: span.strong_id.clone(),
        });
        stats.matched += 1;
    }

    (aligned, stats)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::import::usfm_strip::extract_lexical_spans;

    #[test]
    fn segments_reconstruct_display_text() {
        let t = "Au commencement, Dieu créa les cieux et la terre.";
        let segs = segment_display_text(t);
        assert_eq!(display_text_from_segments(&segs), t);
    }

    #[test]
    fn genesis_1_1_john_3_16_extraction_and_alignment() {
        let raw_gen = r#"\v 1 Au \w commencement|strong="H7225"\w* Dieu \w créa|strong="H1254"\w* les \w cieux|strong="H8064"\w* et la \w terre|strong="H8064"\w*."#;
        let display_gen = "Au commencement, Dieu créa les cieux et la terre.";
        let spans: Vec<LexicalSpan> = extract_lexical_spans(raw_gen)
            .into_iter()
            .map(|s| LexicalSpan {
                surface: s.surface,
                strong_id: s.strong_id,
            })
            .collect();
        assert!(spans.iter().all(|s| !s.surface.contains("\\w")));
        let (aligned, st) = align_spans_to_display(display_gen, &spans);
        assert_eq!(st.unmatched, 0);
        assert!(st.matched >= 4);
        for a in &aligned {
            assert!(!a.surface.contains('\\'));
            assert!(!a.strong_ids.is_empty());
        }
    }

    #[test]
    fn john_3_16_nested_word_markers_align() {
        let raw = r#"\wj \+w Car|strong="G1063"\+w* \+w Dieu|strong="G2316"\+w* \+w a|strong="G1519"\+w* \+w tant|strong="G3779"\+w* \+w aimé|strong="G3588"\+w* \+w le|strong="G1519"\+w* \+w monde|strong="G2889"\+w* \+w qu|strong="G2443"\+w*’\+w il|strong="G1063"\+w* \+w a|strong="G1519"\+w* \+w donné|strong="G1325"\+w* \+w son|strong="G1519"\+w* \+w Fils|strong="G5207"\+w* \+w unique|strong="G3439"\+w*,\wj*"#;
        let display = "Car Dieu a tant aimé le monde qu’il a donné son Fils unique,";
        let spans: Vec<LexicalSpan> = extract_lexical_spans(raw)
            .into_iter()
            .map(|s| LexicalSpan {
                surface: s.surface,
                strong_id: s.strong_id,
            })
            .collect();
        assert!(spans.len() >= 10);
        assert!(spans.iter().all(|s| !s.surface.contains('\\')));
        let (_, st) = align_spans_to_display(display, &spans);
        assert!(st.matched >= 8, "matched {} unmatched {}", st.matched, st.unmatched);
    }
}