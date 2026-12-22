# Alpha side-by-side policy (card V10-R0-09, plan G1)

The Rust port ships as pre-release builds `v2.0.0-alpha.N` while C# `v1.0.x` stays the stable
line (Q-V10-03). Risk **G1**: an alpha build could overwrite or corrupt the stable v1 install or
its data. This policy makes the two installs fully separate and imports a **copy** of v1 data,
never a move and never a write-back.

## Identity

| Item | Stable v1 (`main`) | Alpha (Rust port) |
|---|---|---|
| Inno Setup `AppId` | `{{8A4F2C1E-74B2-4E8F-96E8-9F2B0F1C3A5D}}` (`installer.iss`) | `{{B7E4D2A9-3C61-4F58-A1D0-6E2F9C4B7A83}}` (`installer-alpha.iss` when written) |
| Install folder | `{autopf}\FPM` | `{autopf}\FPM Alpha` |
| Data folder | `%LOCALAPPDATA%\FPM` | `%LOCALAPPDATA%\FPM Alpha` |
| Version line | `v1.0.x` stable releases | `v2.0.0-alpha.N` GitHub pre-releases |

The stable `AppId` never changes. The alpha `AppId` is distinct and must never change once an
alpha has been published. The constants live in `rust/crates/alpha` (`fpm-alpha`):
`STABLE_APP_ID`, `ALPHA_APP_ID`, `ALPHA_INSTALL_FOLDER`, `STABLE_DATA_FOLDER_NAME`,
`ALPHA_DATA_FOLDER_NAME`, `stable_data_dir()`, `alpha_data_dir()`.

The alpha build also needs its own single-instance mutex, AppUserModelID, Start-menu shortcut
name, startup value and native-messaging host name; none of those may reuse the v1 names. Those
surfaces do not exist in Rust yet and are required work for R1/R7 before an alpha is published.

## One-way import of v1 data

`fpm_alpha::import_v1_data(v1_root, alpha_root)` copies v1 data into the alpha folder:

- **Copy only.** The v1 folder is opened read-only; no file, directory, timestamp or attribute
  under it is changed. The tests hash every v1 file before and after the import and require
  identical trees.
- **New or empty alpha folder only.** If the alpha folder already contains any entry, the import
  is refused (`DestinationNotEmpty`); existing alpha data is never overwritten or merged.
- **No overlap.** The import is refused (`OverlappingPaths`) when the alpha folder is the v1
  folder, inside it, or contains it. Comparison is case-insensitive for Windows paths.
- **Hash verified.** Every copied file is compared against the SHA-256 of its v1 source; a
  mismatch fails the import (`HashMismatch`).
- **No links.** Symbolic links are skipped and counted (`links_skipped`), so the import cannot
  leave the v1 folder.
- **Missing v1 folder.** The import is refused (`MissingSource`) and the alpha folder is not
  created.
- **No write-back.** Alpha never saves into `%LOCALAPPDATA%\FPM`; the v1 app keeps reading only
  its own data. There is no reverse import. Only the final `v2.0.0` replaces the stable install.

Suggested user flow (to implement with the first alpha UI): on first run of an alpha with an
empty alpha data folder, if `%LOCALAPPDATA%\FPM` exists, offer "Copy my settings and history
from FPM" with the file count; run the import once; show the report. Decline leaves both folders
untouched. Nothing is imported silently.

## What exists today (2026-12-22)

- `rust/crates/alpha` (`fpm-alpha`): constants, path helpers, `import_v1_data`, 6 tests in
  `tests/import.rs` (copy + before/after SHA-256 check, missing source, overlap, non-empty
  destination, empty destination, identity distinctness).
- This policy.

## Not yet done

- `installer-alpha.iss`: written with the first Rust binary in R7 (V10-R7-03); Inno Setup is not
  installed on the dev PC (`ISCC.exe` absent, V10-03), so it cannot be compiled or tested here.
- First-run import prompt and report in the Rust UI (`fpm-app`, R1/R6).
- Separate alpha mutex, AppUserModelID, shortcut name, startup value and native-messaging host.
- Alpha uninstaller must leave `%LOCALAPPDATA%\FPM` untouched and ask before deleting
  `%LOCALAPPDATA%\FPM Alpha`.
- Alpha updater/channel checks (V10-R7-05) and the `v2.0.0-alpha.N` release workflow.

## Verification

```
cd rust
cargo fmt --check -p fpm-alpha
cargo clippy -p fpm-alpha --all-targets --locked -- -D warnings
cargo test -p fpm-alpha --locked
```
