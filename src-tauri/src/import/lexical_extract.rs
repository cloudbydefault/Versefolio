use serde::Serialize;
use std::io::Write;

#[derive(Debug, Clone, Serialize, serde::Deserialize)]
pub struct LexicalSpan {
    pub surface: String,
    pub strong_id: String,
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

/// Extract USFM `\w …|strong="H1234"\w*` markers from a verse segment (pre-strip).
pub fn extract_lexical_spans(text_part: &str) -> Vec<LexicalSpan> {
    let mut spans = Vec::new();
    let mut rest = text_part;
    while let Some(i) = rest.find("\\w") {
        let start = &rest[i + 2..];
        let start = start.strip_prefix(' ').unwrap_or(start);
        let Some(pipe) = start.find("|strong=\"") else {
            rest = start;
            continue;
        };
        let surface = start[..pipe].trim().to_string();
        let after = &start[pipe + 9..];
        let Some(end) = after.find('"') else {
            rest = after;
            continue;
        };
        let strong_id = after[..end].to_string();
        rest = &after[end..];
        if !surface.is_empty() && !strong_id.is_empty() {
            spans.push(LexicalSpan { surface, strong_id });
        }
    }
    spans
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lsg_usfm_word_marker() {
        let raw = r#"\v 1 \w La|strong="H3068"\w* parole"#;
        let spans = extract_lexical_spans(raw);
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