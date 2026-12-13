# Milestone 0.2.1 — Original-language integrity & research accuracy

**Branch:** `feature/full-corpus-search` (local, not pushed)  
**Base:** `d1a88ce` (0.2 delivery)  
**Manual GUI acceptance:** **not performed** in this checkpoint

## Summary of changes

1. **Hebrew corpus** — Joel/Nahum book-code fix (`Jol`/`Nam`); Leningrad-family flag policy; inventory script → `docs/HEBREW_CORPUS_AUDIT.md`.
2. **Greek alignment** — Sequence-aware SBLGNT overlay; `alignment_status` / `alignment_source_key`; `docs/GREEK_ALIGNMENT_AUDIT.md`.
3. **Strong ids** — `import/strong_ids.rs`; classical vs extended; `docs/STRONG_IDENTIFIERS.md`.
4. **TVTMS** — Import to `versification_mappings`; versification-aware `read_ol_chapter` with translation edition; updated `docs/VERSIFICATION.md`.
5. **Typography** — Noto Serif Hebrew + Noto Serif Greek subsets; `olFontSize`; `docs/FONTS.md`.
6. **LSG Strong** — `docs/LSG_STRONGS_ANNOTATIONS.md` (still excluded from bundle).

## Validation status

**Blocked:** Host disk **~100% full** during checkpoint — `cargo test`, `npm run build:corpus`, and `tauri build` could not be re-run. After freeing disk:

```bash
npm install   # new @fontsource/noto-* packages
cd src-tauri && cargo test
npm test && npm run build
npm run build:corpus
cargo run --release --bin audit_corpus -- src-tauri/resources/scripture.sqlite
npm run tauri build
python3 scripts/generate-hebrew-corpus-audit.py
```

## Expected post-rebuild metrics (from source inventory)

| Metric | Expected |
|--------|----------|
| TAHOT verses (L-family, 39 books) | ~21,169 |
| TAHOT tokens | ~282,374 (incl. L-family flags + Joel/Nahum) |
| TVTMS mapping rows | >0 (run SQL `SELECT COUNT(*) FROM versification_mappings`) |
| SBLGNT alignment_status | `exact` / `normalized` / empty only — no silent positional-only |

## Regression checklist (automated when disk available)

- [ ] `import::strong_ids` + `import::greek_align` unit tests
- [ ] `import::stepbible::versification` parse tests (Mal 4:1 bridge)
- [ ] `corpus_integration`, `corpus_full_upgrade`, `tagnt_import`
- [ ] Vitest frontend suite

## Remaining limitations

- TVTMS parser imports `OneToOne` and two-column bridges only (not full jsword mapping expression parser).
- Greek alignment halts per verse after ambiguity — some later tokens in dense apparatus verses may lack Strong.
- LSG word-level Strong still not shipped.
- Performance benchmarks not re-measured in this checkpoint (disk).

## Manual acceptance (user)

- [ ] Mal 3–4 parallel Hebrew/French with mapped verse numbers
- [ ] John 3:16 Greek token Strong with alignment note in inspector
- [ ] Search G26, H7225; lexicon classical vs extended labels
- [ ] RTL Hebrew fonts and separate OL font size