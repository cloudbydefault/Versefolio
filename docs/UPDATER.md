# Versefolio automatic updates (Tauri 2)

## Overview

- **Plugin:** `tauri-plugin-updater` + `@tauri-apps/plugin-updater`
- **Distribution:** Public GitHub release assets (no paid update server)
- **Pre-releases:** Manifest URL is pinned to a dedicated channel asset, not GitHub’s “latest release” API
- **Signing:** Minisign-compatible keypair; **public key** embedded in `src-tauri/tauri.conf.json`; **private key** on the maintainer machine only (`~/.versefolio-updater/private.key`)

## Update manifest

Host `updater-manifest.json` as a release asset on tag **`updater-channel-beta`** (or bump the tag when publishing a new manifest). Endpoint in config:

`https://github.com/cloudbydefault/Versefolio/releases/download/updater-channel-beta/updater-manifest.json`

Example shape:

```json
{
  "version": "0.5.0",
  "notes": "Prayer Journal and automatic updates.",
  "pub_date": "2026-01-01T00:00:00Z",
  "platforms": {
    "darwin-aarch64": {
      "url": "https://github.com/cloudbydefault/Versefolio/releases/download/v0.5.0/Versefolio_0.5.0_aarch64.app.tar.gz",
      "signature": "<contents of Versefolio_0.5.0_aarch64.app.tar.gz.sig>"
    }
  }
}
```

The `signature` field is the full text file produced by `tauri signer sign` (not just a hex digest).

## Release packaging order

1. `npm run package:app:bundle` (unsigned linker-signed binary inside bundle)
2. **Post-build `codesign`** on the finished `.app` (`scripts/package-macos-release.sh`)
3. Create **`.tar.gz`** from the sealed `.app` via `scripts/pack-macos-updater-tar.sh` and **`tauri signer sign`** the archive. Bundled databases must be sidecar-free before signing.
4. Publish the **ZIP**, **updater tar.gz**, **`.sig`**, and **`SHA256SUMS.txt`** as flat assets on the versioned release.
5. Verify the downloadable assets and signature against the embedded key. Only then publish the generated `release/<version>/updater-manifest.json` on `updater-channel-beta`. The tracked manifest is a template, not a signed channel asset.

Never upload updater archives built before the final bundle `codesign` step.

## Environment

| Variable | Purpose |
|----------|---------|
| `TAURI_SIGNING_PRIVATE_KEY_PATH` | Path to private key for `tauri signer sign` (default `~/.versefolio-updater/private.key`) |
| `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` | Only if the key was encrypted; Versefolio’s key uses **no password** (see below) |

**This repo’s signing setup:** `~/.versefolio-updater/private.key` was created with CI / empty password.
`package-macos-release.sh` and acceptance scripts source `scripts/tauri-updater-signing-env.sh`, which sets `TAURI_SIGNING_PRIVATE_KEY_PASSWORD=""` so non-interactive runs match production (`tauri signer sign` then logs *assuming an empty password*). There is no separate keychain entry unless you set `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` yourself.

Generate keys (CI mode, no password):

```bash
CI=1 npx tauri signer generate --ci -w ~/.versefolio-updater/private.key
```

## Local acceptance (`http://127.0.0.1`)

The isolated test client uses `src-tauri/tauri.updater-local-test.conf.json`. **Release** builds reject plain `http` updater endpoints unless `plugins.updater.dangerousInsecureTransportProtocol` is `true` (debug builds only warn). Production `tauri.conf.json` stays HTTPS-only.

## Client behavior

- Background check ~4s after launch (non-blocking)
- **Library & diagnostics → Check for updates**
- Invalid signatures and downgrades are rejected by the plugin
- Offline / network errors fail gracefully
- Before install: flush pending saves, `updater_prepare_workspace_backup` → `workspace.sqlite.backup-*`

## macOS Gatekeeper

The updater replaces the signed app bundle. The distribution ZIP is **ad hoc signed** and **not Apple-notarized**. See [0.5.0 release notes](RELEASE_NOTES-0.5.0.md) for the normal **Open Anyway** procedure.