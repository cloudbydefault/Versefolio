//! Nesting-aware USFM inline stripping for verse display text.
//!
//! Cross-references (`\x … \x*`), footnotes (`\f … \f*`), and nested character markers
//! (`\xo`, `\xt`, etc.) must not be confused with opening `\x` / `\f` blocks.

const DROP_BLOCKS: &[&str] = &["x", "f", "fe", "fig"];
const KEEP_BLOCKS: &[&str] = &["wj", "add", "nd", "it", "bd", "em", "sc", "qt", "bk", "tl", "k"];

/// Remove USFM inline markers, footnotes, and cross-references from readable verse text.
pub fn strip_inline_usfm(input: &str) -> String {
    let parsed = render_inline(input);
    collapse_spaces(&strip_pipe_markers(&parsed))
}

fn render_inline(input: &str) -> String {
    let mut out = String::new();
    let mut i = 0;
    let bytes = input.as_bytes();
    while i < bytes.len() {
        if bytes[i] == b'\\' {
            if let Some((name, len)) = read_marker(input, i) {
                i += len;
                if is_word_marker(&name) {
                    if let Some((word, consumed)) = take_word_marker_body(input, i) {
                        out.push_str(&word);
                        i += consumed;
                    }
                    continue;
                }
                if is_drop_block(&name) {
                    if let Some(consumed) = skip_balanced_block(input, i, &name) {
                        i += consumed;
                    }
                    continue;
                }
                if is_keep_block(&name) {
                    if let Some((inner, consumed)) = take_balanced_block_body(input, i, &name) {
                        out.push_str(&render_inline(&inner));
                        i += consumed;
                    }
                    continue;
                }
                // Unknown marker: drop the marker token only (content stays — safer than deleting Scripture).
                continue;
            }
        }
        let ch = input[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

fn read_marker(s: &str, at: usize) -> Option<(String, usize)> {
    if !s[at..].starts_with('\\') {
        return None;
    }
    let mut i = at + 1;
    let mut name = String::new();
    if let Some(ch) = s[i..].chars().next() {
        if ch == '+' || ch == '-' {
            name.push(ch);
            i += ch.len_utf8();
        }
    }
    for ch in s[i..].chars() {
        if ch.is_ascii_alphanumeric() || ch == '*' {
            name.push(ch);
            i += ch.len_utf8();
        } else {
            break;
        }
    }
    if name.is_empty() {
        return None;
    }
    Some((name, i - at))
}

fn close_name(open: &str) -> String {
    format!("{open}*")
}

fn is_drop_block(name: &str) -> bool {
    DROP_BLOCKS.contains(&name)
}

fn is_keep_block(name: &str) -> bool {
    KEEP_BLOCKS.contains(&name)
}

fn is_word_marker(name: &str) -> bool {
    name == "w" || name == "+w" || name == "-w"
}

fn is_block_open(name: &str, open: &str) -> bool {
    name == open
}

fn is_block_close(name: &str, open: &str) -> bool {
    name == close_name(open)
}

fn skip_balanced_block(s: &str, start: usize, open: &str) -> Option<usize> {
    take_balanced_block_body(s, start, open).map(|(_, n)| n)
}

fn take_balanced_block_body(s: &str, start: usize, open: &str) -> Option<(String, usize)> {
    let mut depth = 1usize;
    let mut i = start;
    let mut inner = String::new();
    let bytes = s.as_bytes();
    while i < bytes.len() && depth > 0 {
        if bytes[i] == b'\\' {
            if let Some((name, len)) = read_marker(s, i) {
                if is_block_open(&name, open) {
                    depth += 1;
                } else if is_block_close(&name, open) {
                    depth -= 1;
                    if depth == 0 {
                        return Some((inner, i + len - start));
                    }
                }
                inner.push_str(&s[i..i + len]);
                i += len;
                continue;
            }
        }
        let ch = s[i..].chars().next().unwrap();
        inner.push(ch);
        i += ch.len_utf8();
    }
    None
}

fn take_word_marker_body(s: &str, start: usize) -> Option<(String, usize)> {
    let mut i = start;
    let bytes = s.as_bytes();
    let body_start = i;
    while i < bytes.len() {
        if bytes[i] == b'\\' {
            if let Some((name, len)) = read_marker(s, i) {
                if name == "w*" || name == "+w*" || name == "-w*" {
                    let body = &s[body_start..i];
                    let word = body
                        .split("|strong=\"")
                        .next()
                        .unwrap_or(body)
                        .trim();
                    return Some((word.to_string(), i + len - start));
                }
            }
        }
        i += 1;
    }
    None
}

/// Removes WordProject/USFX inline markers such as `|strong="G1063"*`.
fn strip_pipe_markers(s: &str) -> String {
    let mut out = String::new();
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '|' {
            while let Some(&n) = chars.peek() {
                chars.next();
                if n == '*' {
                    break;
                }
            }
            continue;
        }
        out.push(c);
    }
    out
}

fn collapse_spaces(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsfmLexicalSpan {
    pub surface: String,
    pub strong_id: String,
}

/// Extract word-level Strong markers using the same nesting rules as [strip_inline_usfm].
pub fn extract_lexical_spans(input: &str) -> Vec<UsfmLexicalSpan> {
    extract_lexical_spans_inner(input)
}

fn extract_lexical_spans_inner(input: &str) -> Vec<UsfmLexicalSpan> {
    let mut spans = Vec::new();
    let mut i = 0;
    let bytes = input.as_bytes();
    while i < bytes.len() {
        if bytes[i] == b'\\' {
            if let Some((name, len)) = read_marker(input, i) {
                i += len;
                if is_word_marker(&name) {
                    if let Some((body, consumed)) = take_word_marker_raw_body(input, i) {
                        if let Some(span) = parse_word_strong(&body) {
                            spans.push(span);
                        }
                        i += consumed;
                    }
                    continue;
                }
                if is_drop_block(&name) {
                    if let Some(consumed) = skip_balanced_block(input, i, &name) {
                        i += consumed;
                    }
                    continue;
                }
                if is_keep_block(&name) {
                    if let Some((inner, consumed)) = take_balanced_block_body(input, i, &name) {
                        spans.extend(extract_lexical_spans_inner(&inner));
                        i += consumed;
                    }
                    continue;
                }
                continue;
            }
        }
        let ch = input[i..].chars().next().unwrap();
        i += ch.len_utf8();
    }
    spans
}

fn take_word_marker_raw_body(s: &str, start: usize) -> Option<(String, usize)> {
    let mut i = start;
    let bytes = s.as_bytes();
    let body_start = i;
    while i < bytes.len() {
        if bytes[i] == b'\\' {
            if let Some((name, len)) = read_marker(s, i) {
                if name == "w*" || name == "+w*" || name == "-w*" {
                    let body = s[body_start..i].to_string();
                    return Some((body, i + len - start));
                }
            }
        }
        i += 1;
    }
    None
}

fn parse_word_strong(body: &str) -> Option<UsfmLexicalSpan> {
    let pipe = body.find("|strong=\"")?;
    let surface = body[..pipe].trim().to_string();
    let after = &body[pipe + 9..];
    let end = after.find('"')?;
    let strong_id = after[..end].trim().to_string();
    if surface.is_empty() || strong_id.is_empty() {
        return None;
    }
    Some(UsfmLexicalSpan { surface, strong_id })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removes_footnotes_and_add() {
        let raw = r"For God \add His\add* Son\f + \fr 3:16 \ft Or unique\f* text";
        let t = strip_inline_usfm(raw);
        assert!(!t.contains("\\f"));
        assert!(t.contains("For God"));
        assert!(t.contains("His"));
        assert!(!t.contains("unique"));
    }

    #[test]
    fn xo_is_not_x_block_start() {
        let raw = r"hello \x o \xo 3.16 \xt Lu 19:10. Jn 3:36.\x* world";
        let t = strip_inline_usfm(raw);
        assert_eq!(t, "hello world");
    }

    #[test]
    fn john_3_16_lsg_fragment() {
        let raw = r#"\x n \xo 3.16 \xt Ro 5:8; 8:31. 1 Jn 4:9.\x*\wj \+w Car|strong="G1063"\+w* \+w Dieu|strong="G2316"\+w* \+w a|strong="G1519"\+w* \+w tant|strong="G3779"\+w* \+w aimé|strong="G3588"\+w* \+w le|strong="G1519"\+w* \+w monde|strong="G2889"\+w* \+w qu|strong="G2443"\+w*’\+w il|strong="G1063"\+w* \+w a|strong="G1519"\+w* \+w donné|strong="G1325"\+w* \+w son|strong="G1519"\+w* \+w Fils|strong="G5207"\+w* \+w unique|strong="G3439"\+w*,\wj* \x o \xo 3.16 \xt Lu 19:10. Jn 3:36. 1 Jn 5:10.\x*\wj \+w afin|strong="G2443"\+w* \+w que|strong="G2443"\+w* \+w quiconque|strong="G3956"\+w* \+w croit|strong="G4100"\+w* \+w en|strong="G1519"\+w* \+w lui|strong="G1519"\+w* \+w ne|strong="G3361"\+w* \+w périsse|strong="G3361"\+w* \+w point|strong="G3361"\+w*, \+w mais|strong="G1063"\+w* \+w qu|strong="G2443"\+w*’\+w il|strong="G1063"\+w* \+w ait|strong="G2192"\+w* \+w la|strong="G1519"\+w* \+w vie|strong="G2222"\+w* \+w éternelle|strong="G2222"\+w*.\wj*"#;
        let t = strip_inline_usfm(raw);
        assert!(!t.contains("Lu 19:10"), "cross-ref leaked: {t}");
        assert!(!t.contains("Ro 5:8"), "cross-ref leaked: {t}");
        assert!(!t.contains("o 3.16"));
        assert!(t.contains("Car Dieu"));
        assert!(t.contains("vie éternelle"));
    }

    #[test]
    fn extracts_lexical_spans_without_usfm_leakage() {
        let raw = r#"\v 1 Au \w commencement|strong="H7225"\w* Dieu \w créa|strong="H1254"\w* les \w cieux|strong="H8064"\w* et la \w terre|strong="H8064"\w*."#;
        let spans = extract_lexical_spans(raw);
        assert!(spans.iter().all(|s| !s.surface.contains("\\w")));
        assert_eq!(spans[0].surface, "commencement");
        assert_eq!(spans[0].strong_id, "H7225");
    }

    #[test]
    fn nested_x_inside_wj_still_drops_x() {
        let raw = r"\wj before \x o \xo 1.1 \xt Gen.\x* after\wj*";
        let t = strip_inline_usfm(raw);
        assert_eq!(t, "before after");
    }

}