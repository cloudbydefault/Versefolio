# Corpus audit — Milestone 0.1B.2 (USFM parser v2)

**Parser version:** `0.1.2-usfm-2` (`CORPUS_PARSER_VERSION`)  
**Corpus generation:** `3`  
**Content fingerprint:** SHA-256 over sorted `source_files.sha256` rows (canonical USFM only).

## Root cause (0.1B.1 defect)

LSG John 3:16 (and similar verses) leaked cross-reference text (`o 3.16 Lu 19:10…`) because inline stripping treated any `\x` substring as opening a cross-reference block. Markers such as **`\xo`** and **`\xt`** were mis-read as **`\x`** + `o`, leaving annotation bodies in `display_text`.

## Correction

`import/usfm_strip.rs` now uses **whole-marker tokenization** and **balanced block scanning**:

- Opening `\x` / closing `\x*` only when the marker name is exactly `x` / `x*` (not `xo`, `xt`, `\+w`, etc.).
- Footnotes `\f … \f*` dropped entirely; words-of-Jesus `\wj … \wj*` keep inner Scripture after recursive clean.
- `\w` / `\+w` word markers keep surface text before `|strong="…"`.

## Representative before / after

| Reference | Before (0.1B.1) | After (0.1.2) |
| --- | --- | --- |
| LSG John 3:16 | …`unique, o 3.16 Lu 19:10. Jn 3:36. 1 Jn 5:10.* afin que`… | `Car Dieu a tant aimé le monde qu'il a donné son Fils unique, afin que quiconque croit en lui ne périsse point, mais qu'il ait la vie éternelle.` |

No other verses required ad hoc patches; the fix is global across **62 256** imported rows (BSB + LSG1910).

## Automated verification (post-rebuild)

| Check | Result |
| --- | ---: |
| Residual markup scan (`display_text_has_residual`) | **0** |
| Duplicate verse keys | **0** |
| LSG John 3:16 spot assertion | **pass** |
| Edition counts (BSB / LSG1910) | 31 086 / 31 170 verses, 66 books each |

## Rebuild

```bash
npm run build:corpus
```

Fails the build if integrity checks fail (`import/validate.rs`).