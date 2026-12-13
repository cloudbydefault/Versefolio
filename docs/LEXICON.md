# Lexicon workspace

## Source

- **TBESH** — Hebrew extended Strong’s (brief BDB-based entries).
- **TBESG** — Greek extended Strong’s (Abbott-Smith–based brief entries).

Imported into `lexicon_senses` at corpus build time. English definitions only (no invented French glosses).

## UI

Sidebar **Lexicon** opens search/lookup:

- Strong identifiers: `H7225`, `H7225G`, `G26`, `G0026`
- Lemma / transliteration text (accent-insensitive Latin search key for Greek; Hebrew optional vowel stripping in search keys)

IPC: `lexicon_entry_lookup`, `lexicon_entries_search`, `lexicon_entry_occurrences`, `search_strong_occurrences`.

## Occurrence counts

`lexicon_occurrences` stores **word** counts and **verse** counts separately per original-language edition. Counts are not mixed across `TAHOT` and `TAGNT-NA28` without edition labels.