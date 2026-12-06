# Versefolio — product and architecture brief
Version target: 0.1.0; working name, not trademark-cleared. Bundle ID proposal: com.cloudbydefault.versefolio.

## Product workflow
Search a term, typo, name, fragment, phrase, reference or Strong number; navigate to chapter; select one, a contiguous range or noncontiguous verses; drag the selection from reader or results to a Space; add notes/tags; retrieve by verse, note text, tag or space; click back to Scripture. A Space is a persistent research collection, not a single bookmark or an exclusive folder. A verse can appear in many spaces. Support study-wide and passage-level notes, manual ordering and reversible removal. Preserve selected edition on capture; allow other editions when mapped reliably.

## Interface
Three resizable panels: left navigation (Search, Bible, Spaces, Tags); central results/reader/workspace; right contextual inspector (notes or lexicon). Keyboard focus search Cmd+K, click verse number to select, Shift-click range, Cmd-click toggle, visible drag handle and multi-selection count, drop targets with preview, accessible Add to Space action, status toast and undo. Never hijack normal text selection. Dark/light/system; readable serif for Scripture, sans-serif UI, Hebrew RTL. No dashboard-first interface or decorative gamification.

## Search
Reference parser accepts English and French book aliases, accents and ranges. FTS5 unicode61 for words, phrase and prefix; trigram index for >=3-character infix; explicit bounded fallback or prompt for 1–2 chars. Vocabulary-based suggestions using edit distance (including names and aliases); no silent query rewrite. Keep exact, prefix, substring and fuzzy suggestion modes distinguishable; filter edition, book, testament; highlight actual matches safely. Normalize accents for Latin search, vowel/cantillation marks for Hebrew search and accents for Greek search while keeping source display untouched. Support Strong IDs with zero padding and base/extended variants explicitly distinguished. Later add lemma, morphology, transliteration, proper-name disambiguation, multi-edition search. Benchmark on complete local corpus, target p95 <150ms for common warmed queries, not a measured result.

## Data sources and ingestion
- French: Louis Segond 1910, https://ebible.org/Scriptures/details.php?id=fraLSG (public-domain text; verify separate tagging rights before adding tags).
- English: Berean Standard Bible, https://berean.bible/downloads.htm and https://berean.bible/terms.htm (public-domain text; inspect translation tables/USFM for actual token alignment and provenance; do not assume tags).
- Original languages, lexicons, morphology and proper names: https://github.com/STEPBible/STEPBible-Data (CC BY 4.0, record file-specific credits and conditions). TAHOT, TAGNT, TBESH, TBESG, TEHMC and Greek morphology data; TIPNR later. Choose one explicit coherent Greek edition from TAGNT, not a concatenation of witnesses. Hebrew OT includes Aramaic sections. Preserve source references and morphology.
- All importers are deterministic, pin source revision and SHA-256, store metadata/license/attribution, validate completeness and sample verses, report missing/ambiguous mappings, and fail loudly rather than fabricate data. Document sources in docs/SOURCES.md. Do not scrape proprietary sites. Translation Strong overlays require real verified word alignment, not a verse-level join masquerading as token mapping.

## Schema (conceptual)
Corpus: editions, books, verses (edition + source reference + canonical mapping), verse_tokens, lexicon_entries, token_lexicon_links, morphology_codes, reference_mappings, import_manifest; search indexes and vocabulary.
Workspace: spaces, space_items (ordered passage collections), space_item_verses (ordered edition-qualified references), notes (space or item), tags, tag associations, settings, schema migrations. Stable IDs independent of corpus row IDs. Store timestamps; support many-to-many tags and membership; transaction-safe changes. Future export Markdown/JSON with portable references, backup and restore, cross-references, parallel translations and illustrated passage study.

## Milestones
0.1A Foundation: scaffold, schema migrations, fixture corpus, working reader/navigation/search and persistent Space capture, keyboard and drag-and-drop, notes/tags, tests.
0.1B Full corpus: reproducible LSG/BSB import, FTS/prefix/substring plus suggestions, source manifest, coverage checks, performance benchmark.
0.2 Original languages: TAHOT/TAGNT, Strong lexicon lookup, occurrences, morphology, RTL, tagged translation where verified, parallel edition mapping.
0.3 Research: note/tag search, richer study tools, Markdown/JSON export, backup/restore and packaging.
0.4+ optional: cross-references, timelines/maps, illustrations linked to passages, sync only after explicit design approval.

The first usable release must not be presented as complete until full corpus, Strong's and original languages are available and verified. Milestones can be combined into releases after validation.
