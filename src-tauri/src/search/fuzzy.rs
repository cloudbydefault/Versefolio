/// Bounded Damerau-Levenshtein distance (adjacent transpositions count as 1).
pub fn damerau_levenshtein(a: &str, b: &str, max: u8) -> Option<u8> {
    if a == b {
        return Some(0);
    }
    let a_len = a.chars().count();
    let b_len = b.chars().count();
    if a_len == 0 || b_len == 0 {
        let d = a_len.max(b_len) as u8;
        return if d <= max { Some(d) } else { None };
    }
    if (a_len as i32 - b_len as i32).unsigned_abs() > max as u32 {
        return None;
    }

    let a_chars: Vec<char> = a.chars().collect();
    let b_chars: Vec<char> = b.chars().collect();
    let mut prev_prev = vec![0u8; b_len + 1];
    let mut prev = (0..=b_len).map(|i| i as u8).collect::<Vec<_>>();
    let mut curr = vec![0u8; b_len + 1];

    for (i, &ca) in a_chars.iter().enumerate() {
        curr[0] = (i + 1) as u8;
        let mut row_min = curr[0];
        for (j, &cb) in b_chars.iter().enumerate() {
            let cost = if ca == cb { 0 } else { 1 };
            let mut val = (prev[j + 1] + 1).min(prev[j] + cost).min(curr[j] + 1);
            if i > 0
                && j > 0
                && ca == b_chars[j - 1]
                && a_chars[i - 1] == cb
            {
                val = val.min(prev_prev[j - 1] + 1);
            }
            curr[j + 1] = val;
            row_min = row_min.min(val);
        }
        if row_min > max {
            return None;
        }
        std::mem::swap(&mut prev_prev, &mut prev);
        prev.clone_from_slice(&curr);
    }
    let d = prev[b_len];
    if d <= max { Some(d) } else { None }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transposition() {
        assert_eq!(damerau_levenshtein("melchi", "meclhi", 2), Some(1));
    }

    #[test]
    fn bounded_reject() {
        assert_eq!(damerau_levenshtein("abc", "xyz", 1), None);
    }
}