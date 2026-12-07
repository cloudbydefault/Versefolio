use crate::search::normalize::normalize_latin;

#[derive(Debug, Clone)]
pub enum Term {
    Word(String),
    Phrase(String),
}

#[derive(Debug, Clone)]
pub enum Clause {
    Must(Term),
    Should(Term),
    Not(Term),
}

#[derive(Debug, Clone, Default)]
pub struct ParsedSearch {
    pub clauses: Vec<Clause>,
    pub testament: Option<String>,
    pub book_osis: Option<String>,
}

pub fn parse_search_query(raw: &str) -> ParsedSearch {
    let trimmed = raw.trim();
    let mut out = ParsedSearch::default();
    if trimmed.is_empty() {
        return out;
    }

    let mut i = 0;
    let mut pending_op = "AND".to_string();

    while i < trimmed.len() {
        while i < trimmed.len() && trimmed.as_bytes()[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= trimmed.len() {
            break;
        }
        if trimmed[i..].starts_with('"') {
            if let Some((phrase, next)) = read_quoted(&trimmed[i..]) {
                push_clause(&mut out, &pending_op, Term::Phrase(normalize_latin(&phrase)));
                pending_op = "AND".into();
                i += next;
                continue;
            }
        }
        let start = i;
        while i < trimmed.len() && !trimmed.as_bytes()[i].is_ascii_whitespace() {
            i += 1;
        }
        let token = &trimmed[start..i];
        let upper = token.to_ascii_uppercase();
        if upper == "AND" || upper == "OR" || upper == "NOT" {
            pending_op = upper;
            continue;
        }
        if let Some(rest) = token.strip_prefix("testament:") {
            out.testament = Some(rest.to_ascii_uppercase());
            pending_op = "AND".into();
            continue;
        }
        if let Some(rest) = token.strip_prefix("book:") {
            out.book_osis = Some(rest.to_string());
            pending_op = "AND".into();
            continue;
        }
        push_clause(
            &mut out,
            &pending_op,
            Term::Word(normalize_latin(token)),
        );
        pending_op = "AND".into();
    }
    out
}

fn read_quoted(s: &str) -> Option<(String, usize)> {
    if !s.starts_with('"') {
        return None;
    }
    let mut end = 1;
    let chars: Vec<char> = s.chars().collect();
    while end < chars.len() {
        if chars[end] == '"' && chars.get(end.saturating_sub(1)) != Some(&'\\') {
            let phrase: String = chars[1..end].iter().collect();
            return Some((phrase, end + 1));
        }
        end += 1;
    }
    None
}

fn push_clause(out: &mut ParsedSearch, op: &str, term: Term) {
    let clause = match op {
        "OR" => Clause::Should(term),
        "NOT" => Clause::Not(term),
        _ => Clause::Must(term),
    };
    out.clauses.push(clause);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_boolean_terms() {
        let q = parse_search_query("foi AND amour");
        assert_eq!(q.clauses.len(), 2);
    }

    #[test]
    fn parses_phrase() {
        let q = parse_search_query("\"ne crains point\"");
        assert!(matches!(&q.clauses[0], Clause::Must(Term::Phrase(p)) if p.contains("crains")));
    }
}