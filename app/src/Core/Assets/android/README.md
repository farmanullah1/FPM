# Android package list assets

`fpm_packages.json` is FPM's own first-party starter package list. It is built from Android public
documentation, embedded in `PCManager.Core` and loaded automatically by `FpmPackageCatalogLoader`.
Entries without a description show `No description yet` in the UI.

- A user may import a JSON package list they obtained themselves (FPM format or a UAD-format
  `uad_lists.json` array) from Debloat -> Android -> **Import a UAD list file**. FPM validates the
  file before use and stores a copy in the user's FPM data folder at
  `%LOCALAPPDATA%\FPM\android\lists\imported-uad-list.json`.
- FPM never downloads a package list and bundles no UAD data. Card V10-LIC-01 removed the old
  `uad_lists.json` and `UAD_NOTICE.txt` files; see `docs/legal/UAD_LICENCE_CHECK.md`.
