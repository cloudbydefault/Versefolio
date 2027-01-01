# Versefolio 0.5.0

**Platform:** macOS Apple Silicon (`aarch64`).

**Previous release:** [v0.4.0-beta.2](https://github.com/cloudbydefault/Versefolio/releases/tag/v0.4.0-beta.2)

## Highlights

- **Prayer Journal** — Dashboard of prayer cards, per-card requests and journal entries, Scripture links, search/filters, archive, custom reusable themes (workspace schema **v7**).
- **Edition-aware navigation** — Journal and `vf:scripture/…` links open the **saved translation** (e.g. LSG1910 vs BSB).
- **Automatic updates** — Tauri 2 updater with signed archives, workspace backup before install, manual check in **Library → diagnostics**.
- **Bundle integrity** — Bundled Scripture and reference databases stay immutable; runtime database writes go to application data.

## Upgrade from 0.4.0-beta.2

1. Download **`Versefolio_0.5.0_macos_aarch64.app.zip`** and verify SHA-256 (`SHA256SUMS.txt`).
2. Quit Versefolio. Replace `Versefolio.app` in `/Applications` (or your install location).
3. Open the new app — workspace migrations run automatically (schema **v5/v6 → v7**). A verified `workspace.sqlite.backup-*` is written before destructive migrations.
Your workspace (Spaces, notes, highlights, tags, preferences) is preserved; Prayer Journal tables are added. The maintainer verified installation using macOS **Open Anyway**, including preservation of an existing workspace and annotations for a locally imported LSG edition.

## Installation (first-time / ZIP)

1. Verify checksum (see release assets `SHA256SUMS.txt`).
2. Expand ZIP → move `Versefolio.app` to Applications.
3. Try opening the app. It is **ad hoc signed and not Apple-notarized**. If macOS blocks first launch, go to **System Settings → Privacy & Security → Open Anyway** and confirm. Do not disable Gatekeeper or remove quarantine. If macOS reports **“damaged”**, verify the ZIP checksum and download a fresh copy.

## Automatic updates

Manifest URL (production):

`https://github.com/cloudbydefault/Versefolio/releases/download/updater-channel-beta/updater-manifest.json`

Updater archive (per release tag):

`https://github.com/cloudbydefault/Versefolio/releases/download/v0.5.0/Versefolio_0.5.0_aarch64.app.tar.gz`

Public signing key is embedded in the app (`src-tauri/tauri.conf.json` → `plugins.updater.pubkey`).

## Data & licensing

- Personal data stays in `~/Library/Application Support/com.cloudbydefault.versefolio/` (not in the app bundle).
- Scripture, reference, and map datasets: [Data licensing](https://github.com/cloudbydefault/Versefolio/blob/v0.5.0/docs/DATA_LICENSING.md), [Third-party notices](https://github.com/cloudbydefault/Versefolio/blob/v0.5.0/THIRD_PARTY_NOTICES.md).

## Known limitations

- macOS **not notarized** — expect **Open Anyway** on first install.
- Illustrated Scripture, cloud sync, and AI features remain out of scope.