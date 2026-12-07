const PAIRED: &[(&str, &str)] = &[
    ("add", "add*"),
    ("wj", "wj*"),
    ("nd", "nd*"),
    ("it", "it*"),
    ("bd", "bd*"),
    ("f", "f*"),
    ("x", "x*"),
    ("ref", "ref*"),
];

/// Remove USFM inline markers, footnotes, and cross-references from readable verse text.
pub fn strip_inline_usfm(input: &str) -> String {
    let mut s = input.to_string();
    for _ in 0..32 {
        let mut changed = false;
        for (open, close) in PAIRED {
            if let Some(start) = find_marker(&s, open) {
                if let Some(end_rel) = s[start..].find(&format!("\\{close}")) {
                    let end = start + end_rel + close.len() + 1;
                    let inner = &s[start..end];
                    let kept = extract_non_marker_text(inner, open);
                    s = format!("{}{}{}", &s[..start], kept, &s[end..]);
                    changed = true;
                }
            }
        }
        s = remove_loose_markers(&s);
        if !changed {
            break;
        }
    }
    collapse_spaces(&strip_pipe_markers(&s))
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

fn find_marker(s: &str, marker: &str) -> Option<usize> {
    let needle = format!("\\{marker}");
    s.find(&needle)
}

fn extract_non_marker_text(block: &str, open: &str) -> String {
    let after = block
        .strip_prefix(&format!("\\{open}"))
        .unwrap_or(block)
        .trim_start();
    let close_pat = format!("\\{open}*");
    let body = after.split(&close_pat).next().unwrap_or(after);
    // footnote bodies: drop fr/ft/fqa segments heuristically
    if open == "f" || open == "x" {
        return String::new();
    }
    collapse_spaces(body)
}

fn remove_loose_markers(s: &str) -> String {
    let mut out = String::new();
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\\' {
            let mut marker = String::new();
            while let Some(&n) = chars.peek() {
                if n.is_ascii_alphanumeric() || n == '+' || n == '-' {
                    marker.push(n);
                    chars.next();
                } else {
                    break;
                }
            }
            if marker.is_empty() {
                out.push(c);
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
}