# Unresolved OpenBible cross-references (0.4.0-beta.1)

OpenBible cross-reference file import resolves OSIS endpoints with `parse_openbible_ref`. **18** of **343,628** edges are marked `resolve_status=unresolved` (target or range could not be anchored in a single OSIS book).

Versefolio does **not** silently remap these; UI should treat them as unresolved.

## Causes (all 18)

| From | To (source string) | Votes | Cause |
|------|-------------------|------:|-------|
| Num.3.1 | Lev.27.34-Num.1.1 | 2 | **Cross-book range** in `to_ref`; parser requires same OSIS book for ranges |
| Ezra.4.3 | 2Chr.36.22-Ezra.1.3 | 3 | Cross-book range (Chronicles → Ezra) |
| Ezra.6.3 | 2Chr.36.22-Ezra.1.4 | 4 | Cross-book range |
| Isa.44.28 | 2Chr.36.22-Ezra.1.3 | 13 | Cross-book range |
| Jer.27.22 | 2Chr.36.21-Ezra.1.5 | 2 | Cross-book range |
| Jer.29.10 | 2Chr.36.21-Ezra.1.2 | 8 | Cross-book range |
| Ezek.36.3 | Jer.52.1-Lam.1.5 | 2 | Cross-book range (Jeremiah → Lamentations) |
| Dan.6.28 | 2Chr.36.22-Ezra.1.2 | 3 | Cross-book range |
| Dan.10.1 | 2Chr.36.22-Ezra.1.2 | 3 | Cross-book range |
| Hag.1.1 | Hag.2.20-Zech.1.1 | 2 | Cross-book range (Haggai → Zechariah) |
| Acts.1.13 | 2John.1.1-3John.1.14 | 1 | Cross-book range (Acts → Johannine epistles) |
| Acts.9.15 | Acts.28.17-Rom.1.1 | 0 | Cross-book range (Acts → Romans) |
| Acts.11.30 | 2John.1.1-3John.1.15 | 2 | Cross-book range |
| Rom.1.7 | 1Thess.5.28-2Thess.1.2 | 3 | Cross-book range |
| Rom.1.7 | Eph.6.23-Phil.1.2 | 3 | Cross-book range |
| 1Pet.5.1 | 2John.1.1-3John.1.15 | 8 | Cross-book range |
| 1John.3.18 | 2John.1.1-3John.1.15 | 11 | Cross-book range |
| 2John.1.1 | 2John.1.13-3John.1.15 | 7 | **Same epistle cluster** but range spans 2–3 John as one OpenBible string; end book differs from start |

## Policy

- Do not force 100% resolution by guessing versification or collapsing multi-book strings to one book.  
- Future improvement: store composite targets as opaque `to_ref` with partial resolution metadata, without inventing verse spans.