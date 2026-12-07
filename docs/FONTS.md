# Bundled fonts (frontend)

Versefolio ships fonts locally via npm packages (no runtime CDN):

| Family | Package | License | Use |
|--------|---------|---------|-----|
| Inter | `@fontsource/inter` | [SIL OFL 1.1](https://scripts.sil.org/OFL) | UI controls, navigation |
| Source Serif 4 | `@fontsource/source-serif-4` | [SIL OFL 1.1](https://scripts.sil.org/OFL) | Scripture display |

Weights loaded in `src/main.tsx`: Inter 400/500/600, Source Serif 4 400/600.

Hebrew and Greek in the fixture or future corpora render with system fallback faces while respecting RTL/LTR direction classes in the reader layout.