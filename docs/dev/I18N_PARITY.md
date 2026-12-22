# I18N key parity (card V10-R1-04)

`fpm-i18n` loads `data/i18n/<tag>.json` (made by `tools/resx-to-json.py` from
`app/src/PCManager/Properties/Strings*.resx`), keeps English as the fallback, and reports the gap
between English and every other catalog through `Catalog::parity()`.

## How to get the report

```bash
cd rust
cargo test -p fpm-i18n --test parity -- --nocapture
```

The test prints one line per language, for example:

```
ur: 26/1270 strings (2%), 0 keys not in English
```

It also fails when a language adds a key that English does not have, because such a key has no
fallback.

## Report at 2026-12-22 (checked by the parity test)

| Language | Direction | Keys translated | English keys | Missing | Extra |
|---|---|---:|---:|---:|---:|
| `en` | LTR | 1270 | 1270 | 0 | 0 |
| `ur` | RTL | 26 | 1270 | 1244 | 0 |

Notes:

- The English catalog holds 1270 keys; `Strings.resx` has 1272 `data` entries, and two of them are
  not emitted as plain strings by `tools/resx-to-json.py` (typed or metadata entries, which the
  converter skips by design).
- Urdu is the only translated catalog, as in the C# build. The 26 translated keys are the
  navigation labels, the Rules page and the toast templates; every other key falls back to English
  until a translator adds it.
- Machine drafts are not added to `data/i18n/`. Per
  `docs/readiness/skills/fpm-i18n-rtl-fonts.md`, drafts are tagged `"review": "draft"` in a side
  file until a native reader approves them.
- Right-to-left comes from `direction_for(tag)`: Urdu, Sindhi, Arabic, Persian, Pashto, Uyghur,
  Hebrew, and any tag with an `Arab`/`Hebr`/`Thaa`/`Nkoo` script subtag (for example `pa-Arab`).
- The language can change at runtime through `Catalog::set_language`; already-open UI must re-read
  every key. There is no Rust UI yet, so the live switch is proven by tests only.
