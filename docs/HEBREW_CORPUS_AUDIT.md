# Hebrew / Aramaic corpus audit (TAHOT)

Policy: **Leningrad-family base readings** (`=L` and `L…` variant notations per STEPBible TAHOT docs). Excluded by policy: `Q`/`K` Ketiv-Qere rows, `X` LXX reconstructions, `R` restorations.

## Executive summary

- Source (L-family): **304,142** tokens, **23,270** distinct `(chapter, verse_label)` keys, **39** OSIS books.
- Imported `TAHOT`: **303,666** tokens, **23,150** verse labels (Δ -120 vs source keys; see per-book table).
- **0.2.1 parsing:** composite `verse_label` strings (e.g. `31.2`, `7(9.6)`) are retained; legacy integer-only parsing dropped ~2k keys and inflated the ~21k figure.

## Per-book inventory

| OSIS | Src chapters | Src verses | Src tokens | DB verses | DB tokens | Δ verses |
|------|-------------:|-----------:|-----------:|----------:|----------:|---------:|
| 1Chr | 29 | 943 | 10704 | 943 | 10704 | 0 |
| 1Kgs | 22 | 820 | 13094 | 820 | 13094 | 0 |
| 1Sam | 31 | 811 | 13188 | 811 | 13188 | 0 |
| 2Chr | 36 | 822 | 13271 | 822 | 13271 | 0 |
| 2Kgs | 25 | 719 | 12205 | 719 | 12205 | 0 |
| 2Sam | 24 | 695 | 10948 | 695 | 10948 | 0 |
| Amos | 9 | 146 | 2039 | 146 | 2039 | 0 |
| Dan | 12 | 357 | 5796 | 357 | 5796 | 0 |
| Deut | 34 | 959 | 14268 | 959 | 14268 | 0 |
| Eccl | 12 | 222 | 2975 | 222 | 2975 | 0 |
| Esth | 10 | 167 | 3032 | 167 | 3032 | 0 |
| Exod | 40 | 1213 | 16699 | 1213 | 16699 | 0 |
| Ezek | 48 | 1273 | 18587 | 1273 | 18587 | 0 |
| Ezra | 10 | 280 | 3715 | 280 | 3715 | 0 |
| Gen | 50 | 1533 | 20592 | 1533 | 20592 | 0 |
| Hab | 3 | 56 | 669 | 56 | 669 | 0 |
| Hag | 2 | 38 | 599 | 38 | 599 | 0 |
| Hos | 14 | 197 | 2376 | 197 | 2376 | 0 |
| Isa | 66 | 1292 | 16875 | 1292 | 16875 | 0 |
| Jer | 52 | 1364 | 21690 | 1364 | 21690 | 0 |
| Job | 42 | 1070 | 8287 | 1070 | 8287 | 0 |
| Joel | 3 | 73 | 956 | 73 | 956 | 0 |
| Jonah | 4 | 48 | 688 | 48 | 688 | 0 |
| Josh | 24 | 656 | 9999 | 656 | 9999 | 0 |
| Judg | 21 | 618 | 9862 | 618 | 9862 | 0 |
| Lam | 5 | 154 | 1517 | 154 | 1517 | 0 |
| Lev | 27 | 859 | 11944 | 859 | 11944 | 0 |
| Mal | 4 | 55 | 876 | 55 | 876 | 0 |
| Mic | 7 | 105 | 1392 | 105 | 1392 | 0 |
| Nah | 3 | 47 | 554 | 47 | 554 | 0 |
| Neh | 13 | 406 | 5289 | 406 | 5289 | 0 |
| Num | 36 | 1289 | 16402 | 1289 | 16402 | 0 |
| Obad | 1 | 21 | 290 | 21 | 290 | 0 |
| Prov | 31 | 915 | 6843 | 915 | 6843 | 0 |
| Ps | 150 | 2581 | 19509 | 2461 | 19033 | -120 |
| Ruth | 4 | 85 | 1281 | 85 | 1281 | 0 |
| Song | 8 | 117 | 1245 | 117 | 1245 | 0 |
| Zech | 14 | 211 | 3121 | 211 | 3121 | 0 |
| Zeph | 3 | 53 | 765 | 53 | 765 | 0 |

## Known importer fixes (0.2.1)

- Map STEP **`Jol` → Joel**, **`Nam` → Nah** (canonical OSIS; was incorrectly `Nahum`).
- Store **`verse_label`** on `ol_tokens` (schema v5); sort key from leading digits only.
- Accept **Leningrad-family** flags beyond bare `=L`.

## Exclusions (documented)

| Reason | Skipped rows (all files) |
|--------|-------------------------:|
| bad_ref | 70057 |
| flag_Q(K) | 1013 |
| flag_Q(k) | 310 |
| flag_X | 152 |
| flag_R | 27 |
| flag_V | 4 |

