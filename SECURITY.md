# Security policy

## Supported versions

| Version | Supported |
|---------|-----------|
| 0.4.0-beta.1 | Pre-release maintenance |
| &lt; 0.4 | No |

## Reporting a vulnerability

Email the maintainer through your agreed private channel (public security contact will be added before GitHub publication).

Please include:

- Description and impact
- Steps to reproduce
- Affected version and platform
- Whether workspace or corpus data is exposed

Do not open public issues for undisclosed vulnerabilities.

## Scope

- Local SQLite handling, file paths, and Tauri IPC surface
- Backup/restore and import paths (workspace, annotations)
- Supply chain: pinned sources and checksums in manifests

Out of scope: third-party Scripture publisher infrastructure; issues requiring physical access to an unlocked machine with an already-open app.