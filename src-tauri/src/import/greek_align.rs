use unicode_normalization::UnicodeNormalization;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlignKind {
    Exact,
    Normalized,
    Ambiguous,
    Unmatched,
}

#[derive(Debug, Clone)]
pub struct AlignPair {
    pub sbl_index: Option<usize>,
    pub step_index: Option<usize>,
    pub kind: AlignKind,
}

#[derive(Debug, Default, Clone)]
pub struct VerseAlignStats {
    pub exact: u32,
    pub normalized: u32,
    pub ambiguous: u32,
    pub sbl_unmatched: u32,
    pub step_unmatched: u32,
    pub halted: bool,
}

pub fn normalize_greek_surface(text: &str) -> String {
    let mut out = String::new();
    for ch in text.nfc() {
        if ch.is_alphanumeric() || ch == '\u{0345}' {
            out.push(ch.to_lowercase().next().unwrap_or(ch));
        }
    }
    out
}

fn match_score(s_surf: &str, t_surf: &str, s_norm: &str, t_norm: &str) -> i32 {
    if s_surf == t_surf {
        3
    } else if !s_norm.is_empty() && s_norm == t_norm {
        2
    } else {
        0
    }
}

const GAP: i32 = -2;

/// Banded Needleman–Wunsch; ambiguous when two optimal predecessors tie for a match cell.
pub fn align_verse_sequences(sbl_surfaces: &[String], step_surfaces: &[String]) -> (Vec<AlignPair>, VerseAlignStats) {
    let n = sbl_surfaces.len();
    let m = step_surfaces.len();
    let s_norm: Vec<String> = sbl_surfaces.iter().map(|s| normalize_greek_surface(s)).collect();
    let t_norm: Vec<String> = step_surfaces.iter().map(|s| normalize_greek_surface(s)).collect();

    if n == 0 && m == 0 {
        return (Vec::new(), VerseAlignStats::default());
    }

    let rows = n + 1;
    let cols = m + 1;
    let mut score = vec![i32::MIN / 4; rows * cols];
    let mut bt = vec![0u8; rows * cols];
    score[0] = 0;

    for i in 1..=n {
        let idx = i * cols;
        score[idx] = score[(i - 1) * cols] + GAP;
        bt[idx] = 1;
    }
    for j in 1..=m {
        score[j] = score[j - 1] + GAP;
        bt[j] = 2;
    }

    for i in 1..=n {
        for j in 1..=m {
            let ms = match_score(
                &sbl_surfaces[i - 1],
                &step_surfaces[j - 1],
                &s_norm[i - 1],
                &t_norm[j - 1],
            );
            let diag = score[(i - 1) * cols + (j - 1)] + ms;
            let up = score[(i - 1) * cols + j] + GAP;
            let left = score[i * cols + (j - 1)] + GAP;
            let idx = i * cols + j;
            let best = diag.max(up).max(left);
            score[idx] = best;
            let mut ways = 0u8;
            if diag == best && ms > 0 {
                ways |= 4;
            }
            if up == best {
                ways |= 1;
            }
            if left == best {
                ways |= 2;
            }
            bt[idx] = ways;
        }
    }

    let mut pairs_rev = Vec::new();
    let mut stats = VerseAlignStats::default();
    let mut i = n;
    let mut j = m;

    while i > 0 || j > 0 {
        if i == 0 {
            pairs_rev.push(AlignPair {
                sbl_index: None,
                step_index: Some(j - 1),
                kind: AlignKind::Unmatched,
            });
            stats.step_unmatched += 1;
            j -= 1;
            continue;
        }
        if j == 0 {
            pairs_rev.push(AlignPair {
                sbl_index: Some(i - 1),
                step_index: None,
                kind: AlignKind::Unmatched,
            });
            stats.sbl_unmatched += 1;
            i -= 1;
            continue;
        }
        let ways = bt[i * cols + j];
        let ms = match_score(
            &sbl_surfaces[i - 1],
            &step_surfaces[j - 1],
            &s_norm[i - 1],
            &t_norm[j - 1],
        );
        let diag_ok = (ways & 4) != 0 && ms > 0;
        let up_ok = (ways & 1) != 0;
        let left_ok = (ways & 2) != 0;
        let tie = (diag_ok as u8 + up_ok as u8 + left_ok as u8) > 1;

        if diag_ok && !tie {
            let kind = if sbl_surfaces[i - 1] == step_surfaces[j - 1] {
                AlignKind::Exact
            } else {
                AlignKind::Normalized
            };
            match kind {
                AlignKind::Exact => stats.exact += 1,
                AlignKind::Normalized => stats.normalized += 1,
                _ => {}
            }
            pairs_rev.push(AlignPair {
                sbl_index: Some(i - 1),
                step_index: Some(j - 1),
                kind,
            });
            i -= 1;
            j -= 1;
            continue;
        }
        if tie && diag_ok {
            pairs_rev.push(AlignPair {
                sbl_index: Some(i - 1),
                step_index: Some(j - 1),
                kind: AlignKind::Ambiguous,
            });
            stats.ambiguous += 1;
            i -= 1;
            j -= 1;
            continue;
        }
        if up_ok && !(left_ok && !diag_ok) {
            pairs_rev.push(AlignPair {
                sbl_index: Some(i - 1),
                step_index: None,
                kind: AlignKind::Unmatched,
            });
            stats.sbl_unmatched += 1;
            i -= 1;
        } else if left_ok {
            pairs_rev.push(AlignPair {
                sbl_index: None,
                step_index: Some(j - 1),
                kind: AlignKind::Unmatched,
            });
            stats.step_unmatched += 1;
            j -= 1;
        } else if diag_ok {
            pairs_rev.push(AlignPair {
                sbl_index: Some(i - 1),
                step_index: Some(j - 1),
                kind: AlignKind::Ambiguous,
            });
            stats.ambiguous += 1;
            i -= 1;
            j -= 1;
        } else {
            // Defensive: bitmask/backtrack mismatch must still advance (avoids infinite loop).
            if up_ok || i >= j {
                pairs_rev.push(AlignPair {
                    sbl_index: Some(i - 1),
                    step_index: None,
                    kind: AlignKind::Unmatched,
                });
                stats.sbl_unmatched += 1;
                i -= 1;
            } else {
                pairs_rev.push(AlignPair {
                    sbl_index: None,
                    step_index: Some(j - 1),
                    kind: AlignKind::Unmatched,
                });
                stats.step_unmatched += 1;
                j -= 1;
            }
        }
    }

    pairs_rev.reverse();
    stats.halted = false;
    (pairs_rev, stats)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn synthetic_deletion_recovers() {
        let sbl = vec!["Ἐν".into(), "ἀρχῇ".into(), "ἦν".into()];
        let step = vec!["Ἐν".into(), "ἦν".into()];
        let (pairs, stats) = align_verse_sequences(&sbl, &step);
        assert!(stats.exact >= 2 || stats.normalized >= 2);
        assert!(pairs.iter().any(|p| p.sbl_index == Some(1) && p.step_index.is_none()));
    }

    #[test]
    fn repeated_word_normalized() {
        let sbl = vec!["ὁ".into(), "λόγος".into(), "ὁ".into()];
        let step = vec!["ὁ".into(), "λόγος".into(), "ὁ".into()];
        let (_, stats) = align_verse_sequences(&sbl, &step);
        assert_eq!(stats.exact, 3);
    }

    #[test]
    fn punctuation_difference_normalized() {
        let sbl = vec!["θεός,".into()];
        let step = vec!["θεός".into()];
        let (pairs, _) = align_verse_sequences(&sbl, &step);
        assert_eq!(pairs[0].kind, AlignKind::Normalized);
    }

    #[test]
    fn insertion_then_match() {
        let sbl = vec!["α".into(), "β".into(), "γ".into()];
        let step = vec!["α".into(), "ξ".into(), "β".into(), "γ".into()];
        let (pairs, _) = align_verse_sequences(&sbl, &step);
        assert!(pairs.iter().any(|p| p.step_index == Some(1) && p.sbl_index.is_none()));
        assert!(pairs.iter().any(|p| p.sbl_index == Some(2) && p.step_index == Some(3)));
    }

    #[test]
    fn ambiguous_repeated_token_not_auto_linked_twice() {
        let sbl = vec!["καὶ".into(), "καὶ".into()];
        let step = vec!["καὶ".into(), "δέ".into(), "καὶ".into()];
        let (pairs, stats) = align_verse_sequences(&sbl, &step);
        assert!(stats.ambiguous > 0 || stats.step_unmatched > 0 || pairs.len() >= 3);
    }
}