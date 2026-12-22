# Skill: fpm-i18n-rtl-fonts — languages, RTL and fonts

- **Default:** English. **Wave 1 (v2.0.0):** Urdu, Hindi, Sindhi. **Wave 2:** Arabic, Persian, Pashto, Punjabi (Shahmukhi). **Wave 3:** Spanish, French, German, Portuguese, Russian, Chinese (Simplified), Turkish. Urdu, Sindhi, Arabic, Persian, Pashto and Punjabi-Shahmukhi are RTL; Hindi is LTR.
- **Sindhi** default script is Perso-Arabic. Do not mix Devanagari Sindhi into the same locale; a second locale `sd-Deva` may come later.
- **Existing state:** 1,270 English strings in `Strings.resx`; `Strings.ur.resx` has 26. Convert with `tools/resx-to-json.py`; do not redraft the existing ones.
- **Strings:** one catalog per locale in `data/i18n/<tag>.json` (flat key → text, plus plural forms). No string in code. Missing key → English, and a CI report lists the gaps. The language can change live without a restart.
- **Never machine-translate silently.** Machine drafts are tagged `"review": "draft"` in a side file and shown as "Draft translation" in Settings → Language until a native reader approves them (the owner for Urdu; volunteers for others).
- **RTL:** mirror layout, icons that imply direction (arrows, back/forward, progress), scroll bars and sliders; do not mirror logos, media controls or numbers. Test every page in LTR and RTL at 360, 640 and 1280 px.
- **Numbers and dates:** use locale formatting; allow the owner to choose Western digits (0-9) or Eastern/Urdu digits.
- **Fonts:** bundle only open fonts (SIL OFL): Noto Naskh Arabic, Noto Nastaliq Urdu, Noto Sans Devanagari, Noto Sans SC (subset). Record file hash, source and licence in `assets/fonts/PROVENANCE.md`. **Do not bundle Segoe UI.** Nastaliq needs generous line height; test clipping.
- **Shaping:** the UI toolkit must pass the Urdu shaping spike (joining, ligatures, mark positioning, mixed English/Urdu runs, bidi punctuation). If it fails, the toolkit fails the spike.
- **Plain language:** follow `docs/PLAIN_LANGUAGE_STYLE.md`; translate meaning, not words.
- Evidence: key-parity test, plural test, RTL screenshot set, shaping test strings committed in `tests/i18n/`.
