use crate::import::usfm_strip::{extract_lexical_spans, UsfmLexicalSpan};
use serde::Serialize;
use std::io::Write;

#[derive(Debug, Clone, Serialize, serde::Deserialize)]
pub struct LexicalSpan {
    pub surface: String,
    pub strong_id: String,
}

impl From<UsfmLexicalSpan> for LexicalSpan {
    fn from(s: UsfmLexicalSpan) -> Self {
        Self {
            surface: s.surface,
            strong_id: s.strong_id,
        }
    }
}

#[derive(Debug, Clone, Serialize, serde::Deserialize)]
pub struct VerseLexicalRecord {
    pub edition_id: String,
    pub osis_id: String,
    pub chapter: u32,
    pub verse_label: String,
    pub spans: Vec<LexicalSpan>,
    pub raw_segment_len: usize,
}

/// Extract USFM `\w` / `\+w` markers with nesting-aware parsing (see [crate::import::usfm_strip]).
pub fn extract_lexical_spans_from_usfm(text_part: &str) -> Vec<LexicalSpan> {
    extract_lexical_spans(text_part)
        .into_iter()
        .map(LexicalSpan::from)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lsg_usfm_word_marker() {
        let raw = r#"\v 1 \w La|strong="H3068"\w* parole"#;
        let spans = extract_lexical_spans_from_usfm(raw);
        assert_eq!(spans.len(), 1);
        assert_eq!(spans[0].surface, "La");
        assert_eq!(spans[0].strong_id, "H3068");
    }
}

pub fn write_lexical_jsonl(path: &std::path::Path, records: &[VerseLexicalRecord]) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let mut f = std::fs::File::create(path)?;
    for rec in records {
        let line = serde_json::to_string(rec).map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
        writeln!(f, "{line}")?;
    }
    Ok(())
}