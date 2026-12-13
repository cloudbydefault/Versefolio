# Greek alignment audit (SBLGNT ← STEP-GNT-SBL)

Measured from `src-tauri/resources/scripture.sqlite` after Milestone **0.2.1** rebuild (`audit_greek_align`).

## Global (SBLGNT display tokens)

| Metric | Count |
|--------|------:|
| Total tokens | 137,741 |
| With `strong_extended` | 117,932 |
| With morphology | 117,932 |
| `alignment_status=exact` | 73,780 |
| `alignment_status=normalized` | 44,152 |
| Unmatched (empty status, no new Strong) | 19,809 |
| **Ambiguous** (must not receive Strong) | **0** |

Alignment is **sequence-aware** (`greek_align.rs`) per verse; only `exact` and `normalized` pairs copy STEP lexical fields.

## Representative verses

- **John 1:1** — all tokens aligned; G3056 on λόγος (normalized).
- **John 3:16** — v.16 body aligned through μὴ ἀπόληται; trailing clause tokens **unmatched** (SBLGNT verse boundary vs STEP witness span) — no incorrect Strong injected.
- **Rom 8:1** — aligned through Ἰησοῦ·
- **Revelation 22:1** — aligned through ἀρνίου

## Per-book coverage (with Strong)

All **27** NT OSIS books present. Full per-book table: run  
`cargo run --release --bin audit_greek_align -- src-tauri/resources/scripture.sqlite`.

## Policy

Accuracy over coverage: unmatched SBLGNT surface tokens keep empty Strong/morphology rather than positional guess.