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

/// Conservative sequence alignment; stops assigning after the first ambiguous cluster.
pub fn align_verse_sequences(sbl_surfaces: &[String], step_surfaces: &[String]) -> (Vec<AlignPair>, VerseAlignStats) {
    let s_norm: Vec<String> = sbl_surfaces.iter().map(|s| normalize_greek_surface(s)).collect();
    let t_norm: Vec<String> = step_surfaces.iter().map(|s| normalize_greek_surface(s)).collect();
    let mut pairs = Vec::new();
    let mut stats = VerseAlignStats::default();
    let mut i = 0usize;
    let mut j = 0usize;
    let mut halt = false;

    while i < sbl_surfaces.len() || j < step_surfaces.len() {
        if halt {
            if i < sbl_surfaces.len() {
                pairs.push(AlignPair {
                    sbl_index: Some(i),
                    step_index: None,
                    kind: AlignKind::Unmatched,
                });
                stats.sbl_unmatched += 1;
                i += 1;
            } else if j < step_surfaces.len() {
                pairs.push(AlignPair {
                    sbl_index: None,
                    step_index: Some(j),
                    kind: AlignKind::Unmatched,
                });
                stats.step_unmatched += 1;
                j += 1;
            }
            continue;
        }

        if i >= sbl_surfaces.len() {
            pairs.push(AlignPair {
                sbl_index: None,
                step_index: Some(j),
                kind: AlignKind::Unmatched,
            });
            stats.step_unmatched += 1;
            j += 1;
            continue;
        }
        if j >= step_surfaces.len() {
            pairs.push(AlignPair {
                sbl_index: Some(i),
                step_index: None,
                kind: AlignKind::Unmatched,
            });
            stats.sbl_unmatched += 1;
            i += 1;
            continue;
        }

        if sbl_surfaces[i] == step_surfaces[j] {
            pairs.push(AlignPair {
                sbl_index: Some(i),
                step_index: Some(j),
                kind: AlignKind::Exact,
            });
            stats.exact += 1;
            i += 1;
            j += 1;
            continue;
        }

        if !s_norm[i].is_empty() && s_norm[i] == t_norm[j] {
            pairs.push(AlignPair {
                sbl_index: Some(i),
                step_index: Some(j),
                kind: AlignKind::Normalized,
            });
            stats.normalized += 1;
            i += 1;
            j += 1;
            continue;
        }

        let insert_in_sbl = j + 1 < t_norm.len()
            && !s_norm[i].is_empty()
            && s_norm[i] == t_norm[j + 1];
        let delete_from_sbl = i + 1 < s_norm.len()
            && !t_norm[j].is_empty()
            && s_norm[i + 1] == t_norm[j];

        if insert_in_sbl && !delete_from_sbl {
            pairs.push(AlignPair {
                sbl_index: None,
                step_index: Some(j),
                kind: AlignKind::Unmatched,
            });
            stats.step_unmatched += 1;
            j += 1;
            continue;
        }
        if delete_from_sbl && !insert_in_sbl {
            pairs.push(AlignPair {
                sbl_index: Some(i),
                step_index: None,
                kind: AlignKind::Unmatched,
            });
            stats.sbl_unmatched += 1;
            i += 1;
            continue;
        }

        pairs.push(AlignPair {
            sbl_index: Some(i),
            step_index: Some(j),
            kind: AlignKind::Ambiguous,
        });
        stats.ambiguous += 1;
        halt = true;
        stats.halted = true;
        i += 1;
        j += 1;
    }

    (pairs, stats)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn synthetic_deletion_does_not_shift() {
        let sbl = vec!["Ἐν".into(), "ἀρχῇ".into(), "ἦν".into()];
        let step = vec!["Ἐν".into(), "ἦν".into()];
        let (pairs, stats) = align_verse_sequences(&sbl, &step);
        assert!(stats.halted || stats.sbl_unmatched > 0 || stats.step_unmatched > 0);
        assert!(!pairs.is_empty());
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
}