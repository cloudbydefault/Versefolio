# Fictional demo workspace

Content for public screenshots and GUI acceptance — **not** real personal study data.

## Quick start

```bash
npm run demo
```

Seeded structure (idempotent; version `2026.4-demo-1`):

- **Biblical Studies**
  - **Faith and Trust** — Hebrews 11:1–6, Romans 8:31–39, markdown note with `vf:` links
  - **Elisha at Dothan** — 2 Kings 6:8–23, Elisha & Dothan entity captures, note on spiritual sight
  - **Original Language Studies** — H7225, G0026 (agape), Genesis 1:1, John 1:1
  - **Journeys of Paul** — Acts 17:15–34, Paul & Athens entity captures

Also includes tags, highlights, and knowledge-indexed notes. Entity IDs are validated against the bundled `reference.sqlite`; verses against `scripture.sqlite`. No LSG Strong's JSONL overlay.

## Isolation

App data directory: `fixtures/demo-workspace/.app-data/` (gitignored). Marker file `.versefolio-demo-root` must be present for seed/reset operations. The seed tool **refuses** the default `~/Library/Application Support/com.cloudbydefault.versefolio` path.

Reset demo files only:

```bash
npm run demo:reset
```