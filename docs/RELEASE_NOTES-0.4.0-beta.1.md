# Release notes — 0.4.0-beta.1

Pre-release build for maintainer acceptance before public **1.0.0**.

## Highlights

- Offline Bible Explorer with people, places, events, cross-references, timeline, and Natural Earth map
- Reference database built separately from Scripture corpus
- Workspace captures for explorer entities (schema v5)

## Upgrade notes

- Reference DB copies from bundle to app data on first launch
- Workspace migrates v4 → v5 automatically with backup on major steps

## Verification

- `cargo test`, `npm test`, `npm run verify:corpus`, `npm run verify:reference`
- Manual checklist: `docs/MANUAL-ACCEPTANCE-0.4.md`

## Not included

- LSG Strong’s redistribution bundle
- Cloud sync, AI, illustrated Scripture

## Publication status

See `docs/PUBLICATION_BLOCKERS.md` before creating a public GitHub release.