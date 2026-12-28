# Release notes — 0.4.0-beta.2

Packaging-only pre-release. **No application feature changes** from 0.4.0-beta.1.

## Why this release exists

Downloads of **v0.4.0-beta.1** could fail on macOS with:

> Versefolio is damaged and can't be opened.

The published `.app` was **linker-signed** (adhoc) on the main binary only, without sealing bundle resources. On a **quarantined** copy, `codesign --verify` reported *code has no resources but signature indicates they must be present*, which macOS surfaces as “damaged” instead of the normal unidentified-developer / **Open Anyway** path.

**v0.4.0-beta.2** runs a post-build `codesign` on the finished `Versefolio.app` (executable, then bundle) **after** all Tauri resources are embedded, then zips with `ditto`. Signature is re-verified on a fresh extraction before upload.

## Installation (macOS Apple Silicon)

1. Download `Versefolio_0.4.0-beta.2_macos_aarch64.app.zip` from [Releases](https://github.com/cloudbydefault/Versefolio/releases).
2. Verify SHA-256 against `SHA256SUMS.txt` in the release assets.
3. Double-click the ZIP to expand, then open `Versefolio.app`.

### Gatekeeper (adhoc, not notarized)

This build remains **adhoc-signed** and **not notarized**. You do **not** need to disable Gatekeeper or remove quarantine (`xattr`).

- If macOS shows an **unidentified developer** warning, use **Open** from the context menu on first launch, or **System Settings → Privacy & Security → Open Anyway** when macOS offers it.
- If you still see **“damaged”**, the download may be corrupt or truncated — re-check the SHA-256 and re-download.

### Developer ID and notarization (future)

For first-open without extra steps, Apple requires a **Developer ID Application** certificate, **notarization**, and **stapling**. Ad hoc signing cannot satisfy `spctl` for quarantined apps the way a notarized Developer ID build can.

## Verification (maintainers)

```bash
npm run package:macos:release
shasum -a 256 -c release/0.4.0-beta.2/SHA256SUMS.txt
```

## Upgrade from beta.1

Replace the app in `/Applications` (or your install location). Personal data in the application data directory (`workspace.sqlite`) is unchanged.