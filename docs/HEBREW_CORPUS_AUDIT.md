# Hebrew / Aramaic corpus audit (TAHOT)

Policy: **Leningrad-family base readings** (`=L` and `L…` variant notations per STEPBible TAHOT docs). Excluded by policy: `Q`/`K` Ketiv-Qere rows, `X` LXX reconstructions, `R` restorations.

## Executive summary

- Source (L-family): **282,364** tokens, **3,964** distinct `(book, chapter, verse)` references, **39** OSIS books when `Jol`/`Nam` codes mapped.
- Imported `TAHOT`: **281,082** tokens, **21,089** verses (pre-0.2.1 rebuild may omit Joel/Nahum until `Jol`/`Nam` map fix).
- **Verse-count note:** TAHOT verse keys follow STEPBible/MT chaptering (e.g. Psalms superscriptions, combined verses). This is **not** comparable to modern English verse totals (~23k OT); 21k–21.2k MT verse references is expected for this source.

## Per-book inventory

| OSIS | Src chapters | Src verses | Src tokens | DB verses | DB tokens | Δ verses |
|------|-------------:|-----------:|-----------:|----------:|----------:|---------:|
| 1Chr | 28 | 825 | 9506 | 825 | 9502 | 0 |
| 1Kgs | 21 | 774 | 12437 | 774 | 12436 | 0 |
| 1Sam | 29 | 772 | 12539 | 772 | 12535 | 0 |
| 2Chr | 34 | 789 | 12702 | 789 | 12699 | 0 |
| 2Kgs | 24 | 697 | 11846 | 697 | 11842 | 0 |
| 2Sam | 23 | 651 | 10135 | 651 | 10130 | 0 |
| Amos | 9 | 146 | 2039 | 146 | 2033 | 0 |
| Dan | 10 | 291 | 4645 | 291 | 4644 | 0 |
| Deut | 31 | 885 | 13144 | 881 | 13064 | -4 |
| Eccl | 11 | 202 | 2696 | 202 | 2693 | 0 |
| Esth | 10 | 167 | 3032 | 167 | 3031 | 0 |
| Exod | 38 | 1150 | 15852 | 1147 | 15794 | -3 |
| Ezek | 47 | 1236 | 18058 | 1236 | 18053 | 0 |
| Ezra | 10 | 280 | 3715 | 280 | 3711 | 0 |
| Gen | 49 | 1500 | 20139 | 1500 | 20115 | 0 |
| Hab | 3 | 56 | 669 | 56 | 668 | 0 |
| Hag | 2 | 38 | 599 | 38 | 598 | 0 |
| Hos | 11 | 147 | 1762 | 147 | 1761 | 0 |
| Isa | 64 | 1259 | 16455 | 1259 | 16449 | 0 |
| Jer | 51 | 1338 | 21302 | 1338 | 21299 | 0 |
| Job | 41 | 1036 | 8062 | 1036 | 8061 | 0 |
| Joel | 2 | 47 | 620 | 0 | 0 | -47 |
| Jonah | 3 | 37 | 576 | 37 | 576 | 0 |
| Josh | 24 | 656 | 9999 | 656 | 9996 | 0 |
| Judg | 21 | 618 | 9862 | 618 | 9847 | 0 |
| Lam | 5 | 154 | 1517 | 154 | 1512 | 0 |
| Lev | 26 | 829 | 11533 | 829 | 11532 | 0 |
| Mal | 3 | 49 | 782 | 49 | 782 | 0 |
| Mic | 6 | 90 | 1206 | 90 | 1204 | 0 |
| Nahum | 2 | 33 | 383 | 0 | 0 | -33 |
| Neh | 11 | 337 | 4536 | 337 | 4535 | 0 |
| Num | 34 | 1243 | 15741 | 1243 | 15737 | 0 |
| Obad | 1 | 21 | 290 | 21 | 289 | 0 |
| Prov | 31 | 915 | 6843 | 915 | 6838 | 0 |
| Ps | 88 | 1473 | 11088 | 1473 | 11077 | 0 |
| Ruth | 4 | 85 | 1281 | 85 | 1275 | 0 |
| Song | 7 | 103 | 1106 | 103 | 1101 | 0 |
| Zech | 13 | 194 | 2902 | 194 | 2900 | 0 |
| Zeph | 3 | 53 | 765 | 53 | 763 | 0 |

## Known importer fixes (0.2.1)

- Map STEP book codes **`Jol` → Joel** and **`Nam` → Nahum** (were missing under `Joe`/`Nah` only).
- Accept **Leningrad-family** flags beyond bare `=L` (289 additional tokens).

## Exclusions (documented)

| Reason | Skipped rows (all files) |
|--------|-------------------------:|
| bad_ref | 21782 |
| flag_Q(K) | 1013 |
| flag_Q(k) | 310 |
| flag_X | 152 |
| flag_R | 27 |
| flag_ | 16 |
| flag_ restored text based on Leningrad parallels - ie Jos.21.36-37 from 1Ch.6.63-64 and Neh.7.67b from Ezr.2.66 | 4 |
| flag_ "based on Greek sources" - ie extra words based on LXX, expressed in Hebrew as in the apparatus of BHS pr BHK - eg 1Sa.13.1 Saul was שְׁלֹשִׁים שָׁנָ֖ה ('a thirty year-old') not שָׁנָ֖ה ('a year-old')  | 4 |
| flag_ "a Scribal corrections" ie the Qere ('spoken') corrections by scribes. This is made up of the letters in the margin and the pointing in the text. | 4 |
| flag_ "the uncorrected text" - ie the Ketiv  ('written') is noted as a variant. This is made up of the letters in the text, pointed by Tyndale scholars.  | 4 |
| flag_ צָיִד ('wild game') | 4 |
| flag_ "in the Aleppo manuscript" - eg Isa.27.2 חֶ֖מֶר ('wine') for חֶ֖מֶד ('delight') | 4 |
| flag_ "in the Biblia Hebraica Stuttgartensia" - ie BHS edition when it deviates from MT - eg Num.7.59 פְּדָה־צֽוּר (Pedah-zur') for פְּדָהצֽוּר ('Pedahzur') | 4 |
| flag_ "in the Cairensis manuscript" - eg 2Sa.11.1 הַמְּלָכִ֗ים ('kings') for הַמַּלְאֿכִ֗ים ('messengers') | 4 |
| flag_ "in a Dead Sea or Judean Desert manuscript"  - eg Psa.22.16(17) כָּ֝אֲרוּ ('they dug') for כָּ֝אֲרִ֗י ('like a lion') | 4 |
| flag_  "an emendation of ancient sources" - ie a scholarly guess at the original when the Hebrew looks garbled  - eg Gen.37.36 וְהַמִדְיָנִים (and the Midianites) for וְהַמְּדָנִים ('and the Medanites) | 4 |
| flag_ "formatting the text differently" - ie changing  pointing or word divisions without changing any letters - eg 1Ch.24.26,27 בְנוֹ ('his son') for בְנוֹ ('Beno') | 4 |
| flag_ "in the Ben Chaim edtion" - ie the Second Rabbinic Bible - eg Gen.25.15 חֲדַ֣ר ('Hadar') for חֲדַ֣ד ('Hadad') | 4 |
| flag_ "with alternate punctuation" - as marked in major manuscripts  - eg in Gen.35.22  "Israel heard of it; and Jacob had 12 son" for "the concubine of his father; and Israel heard of it. And Jacob had 12 sons.  | 4 |
| flag_ "in Scribal traditions" - ie  in Itture Sopherim, Tiqqune Sopherim, Masora etc based on On the correction of the text of the Hebrew Scriptures by Heimann Jolowicz at https://www.google.co.uk/books/edition/On_the_Correction_of_the_Text_of_the_Heb/fmfE-R0b2UgC - eg Gen.18.22 "Yahweh.. before Abraham" for "Abraham... before Yahweh".  | 4 |
| flag_ "a variant in some manuscripts" - ie variants in Hebrew manuscripts other than those above - eg Zep.3.15 תִרְאִי ('you will see') for תִירְאִי ('you will fear') | 4 |
| flag_V | 4 |

