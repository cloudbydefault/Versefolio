# Greek alignment audit (SBLGNT ← STEP-GNT-SBL)

## Algorithm (0.2.2)

- **Needleman–Wunsch** with gap penalty; exact/normalized match scores.
- **Ambiguous** optimal-path ties do not receive Strong (`AlignKind::Ambiguous`).
- Insertions/deletions recover alignment after local mismatches (no whole-verse halt).

## Measuring coverage

```bash
cargo run --release --bin run_greek_overlay -- src-tauri/resources/scripture.sqlite
cargo run --release --bin audit_greek_align -- src-tauri/resources/scripture.sqlite
```

Report: total tokens, exact / normalized / unmatched, ambiguous count (must stay 0 with propagated Strong).

## 0.2.1 baseline (for comparison)

| Metric | Count |
|--------|------:|
| exact | 73,780 |
| normalized | 44,152 |
| unmatched | 19,809 |
| annotated | 117,932 / 137,741 (~85.6%) |

Re-run `audit_greek_align` after overlay completes on your corpus to capture 0.2.2 figures.

## Spot verses

John 1:1, John 3:16 (tail may remain unmatched on span mismatch), Rom 8:1, Rev 22:1 — see `audit_greek_align` output.