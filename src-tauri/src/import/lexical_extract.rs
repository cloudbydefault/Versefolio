use serde::Serialize;
use std::io::Write;

#[derive(Debug, Clone, Serialize)]
pub struct LexicalSpan {
    pub surface: String,
    pub strong_id: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct VerseLexicalRecord {
    pub edition_id: String,
    pub osis_id: String,
    pub chapter: u32,
    pub verse_label: String,
    pub spans: Vec<LexicalSpan>,
    pub raw_segment_len: usize,
}

/// Extract USFX-style `\w text|strong="H1234"\w*` markers from a verse text segment (pre-strip).
pub fn extract_lexical_spans(text_part: &str) -> Vec<LexicalSpan> {
    let mut spans = Vec::new();
    let mut rest = text_part;
    while let Some(i) = rest.find("\\w ") {
        rest = &rest[i + 3..];
        let Some(pipe) = rest.find("|strong=\"") else { break };
        let surface = rest[..pipe].trim().to_string();
        rest = &rest[pipe + 9..];
        let Some(end) = rest.find('"') else { break };
        let strong_id = rest[..end].to_string();
        rest = &rest[end..];
        if !surface.is_empty() && !strong_id.is_empty() {
            spans.push(LexicalSpan { surface, strong_id });
        }
    }
    spans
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