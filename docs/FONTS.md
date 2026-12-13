# Bundled fonts (frontend)

Versefolio ships fonts locally via npm packages (no runtime CDN):

| Family | Package | License | Use |
|--------|---------|---------|-----|
| Inter | `@fontsource/inter` | [SIL OFL 1.1](https://scripts.sil.org/OFL) | UI controls, navigation |
| Source Serif 4 | `@fontsource/source-serif-4` | [SIL OFL 1.1](https://scripts.sil.org/OFL) | Latin scripture display |
| Noto Serif Hebrew | `@fontsource/noto-serif-hebrew` | [SIL OFL 1.1](https://fonts.google.com/noto/specimen/Noto+Serif+Hebrew/about) | Hebrew / Aramaic OL |
| Noto Serif (Greek) | `@fontsource/noto-serif` (greek subset) | [SIL OFL 1.1](https://fonts.google.com/noto/specimen/Noto+Serif/about) | Polytonic Greek OL |

Weights loaded in `src/main.tsx`: Inter 400/500/600; Source Serif 4 400/600; Noto Serif Hebrew 400/700; Noto Serif Greek 400/700.

Reading settings include separate **original text size** (`olFontSize`) for Hebrew/Greek modes.

No remote font loading — all `@fontsource/*` assets are bundled at build time.