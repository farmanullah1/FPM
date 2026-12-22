# Font provenance

Wave-1 language fonts for the Rust shell (card V10-R1-10). All three files are the official
Google Fonts variable builds, licensed under the SIL Open Font License 1.1. The shell loads them
from `rust/crates/app-shell/ui/fonts/` (the Tauri frontend folder). Licences are kept in
`assets/fonts/licenses/`.

Downloaded on 2026-12-22 from the Google Fonts repository, then hashed locally with
`sha256sum`. Nothing was edited or subset; Latin digits stay Western.

| File | Family and use | Source URL | Licence | SHA-256 |
|---|---|---|---|---|
| `rust/crates/app-shell/ui/fonts/NotoNastaliqUrdu.ttf` | Noto Nastaliq Urdu, variable weight; Urdu (`ur`) body text | https://github.com/google/fonts/raw/main/ofl/notonastaliqurdu/NotoNastaliqUrdu%5Bwght%5D.ttf | SIL OFL 1.1 (`assets/fonts/licenses/OFL-notonastaliqurdu.txt`) | `98a4787f34eb6fde57fb9a1121a8f216301196ab0da98ea110cad581be8abbcd` |
| `rust/crates/app-shell/ui/fonts/NotoNaskhArabic.ttf` | Noto Naskh Arabic, variable weight; Sindhi (`sd`) body text and Urdu fallback | https://github.com/google/fonts/raw/main/ofl/notonaskharabic/NotoNaskhArabic%5Bwght%5D.ttf | SIL OFL 1.1 (`assets/fonts/licenses/OFL-notonaskharabic.txt`) | `67b5a525a661b607971fbd3f96a81b89d3a768e74534fca84f18ac97e6fab72f` |
| `rust/crates/app-shell/ui/fonts/NotoSansDevanagari.ttf` | Noto Sans Devanagari, variable width and weight; Hindi (`hi`) body text | https://github.com/google/fonts/raw/main/ofl/notosansdevanagari/NotoSansDevanagari%5Bwdth%2Cwght%5D.ttf | SIL OFL 1.1 (`assets/fonts/licenses/OFL-notosansdevanagari.txt`) | `14ec4af41f27482216d1c2229f417ff9b1425e1babb014e57d1d40d03229853e` |

OFL obligations: the fonts may be bundled and redistributed with the app, including commercially,
but may not be sold on their own; modified versions must not use the reserved font names. The
licence text is included beside the app assets as listed above. No attribution is required in the
UI, but this provenance file is the attribution record.

`Segoe UI` is not used for Urdu, Sindhi or Hindi text. The English UI keeps the existing Windows
system UI font; `css` fallbacks for the new scripts are the bundled Noto families and generic
`sans-serif`.
