# Branding (audit)

## Current identity

- **Product name:** Versefolio
- **Bundle ID:** `com.cloudbydefault.versefolio` (pre-release; trademark not cleared — see `docs/PROJECT.md`)
- **Version:** `0.4.0-beta.1` (public target `1.0.0` pending acceptance)
- **Icons:** `src-tauri/icons/` — charcoal/gold motif on macOS `.icns`; no third-party imagery detected
- **UI:** Restrained charcoal canvas, muted gold accent (`--color-accent`), serif Scripture typography, sans UI (Inter)

## DMG / packaging

- Default Tauri DMG layout; no custom background art committed
- **Recommendation:** keep DMG minimal (app + Applications symlink); optional short subtitle: “Offline Bible research workspace” — avoid scripture quotation on artwork to reduce licensing noise

## Direction (no full redesign)

1. Keep charcoal + muted gold; ensure map and Explorer panels use shared CSS variables in light/dark themes
2. Align window title and About panel version string on release
3. Add `THIRD_PARTY_NOTICES.md` to bundle resources before public download
4. Replace adhoc signing with Apple Developer ID + notarization for public macOS distribution
5. Do **not** use stock Bible photos or publisher logos without permission

## Screenshots

Use fictional demo content only (`fixtures/demo-workspace/`). No personal Spaces or filesystem paths in captures.