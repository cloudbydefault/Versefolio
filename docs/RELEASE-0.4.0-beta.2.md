# Versefolio 0.4.0-beta.2

Packaging-only pre-release correcting macOS Gatekeeper “damaged” installation failure on **v0.4.0-beta.1** downloads.

## Assets

| File | Purpose |
|------|---------|
| `Versefolio_0.4.0-beta.2_macos_aarch64.app.zip` | Signed `.app` (adhoc, not notarized) |
| `SHA256SUMS.txt` | ZIP checksum |

Build locally: `npm run package:macos:release` (requires bundled `src-tauri/resources/*.sqlite`).

## Acceptance (2025-12-27)

| Check | beta.1 | beta.2 |
|-------|--------|--------|
| `codesign --verify --deep --strict` on downloaded extract | **Fail** (resources not sealed) | **Pass** |
| Quarantined extract launch | “Damaged” | Opens (adhoc / unidentified developer path) |
| Resource SQLite SHA unchanged zip round-trip | — | Verified |

Notes: `spctl --assess` still **rejects** adhoc unsigned-notarized builds; **Developer ID + notarization + stapling** required for silent first-open. See `docs/RELEASE_NOTES-0.4.0-beta.2.md`.