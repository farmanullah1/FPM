# V9 baseline (card V9-00)

Every row below was opened in the real tree on 2026-12-11; nothing is inferred. The plan's file-map
guess (`FPM_V9_00_START_HERE.md` §6) differs in almost every row because the v8 build split into
`app/src/*` projects, not `app/PCManager.*`.

## Verified file map

| Concern | Real path | Differs from the plan's guess? |
|---|---|---|
| Solution | `app/PCManager.sln` | no |
| Models, constants, `AuthorInfo` | `app/src/Core/` (`AuthorInfo.cs` now here, namespace `PCManager.Core`) | **yes** — plan said `app/PCManager.Core/` |
| Services (cleanup, audio, process, rules, protection) | `app/src/Services/` (subfolders `Cleanup`, `Protection`, `Toolbox`, `Apps`, `Windows`→ none, `Desktop`, `Install`, …) | **yes** — plan said `app/PCManager.Services/` |
| View-models | `app/src/ViewModels/` | **yes** — plan said `app/PCManager.ViewModels/` |
| Views, styles, motion kit, Icon3D | `app/src/PCManager/Views`, `Styles` (**not** `Themes`), `Motion`, `Controls`, `Accessibility`, `Assets/Icons3D` | **yes** on `Themes/` |
| Elevated typed commands | `app/src/Helper/` (`DebloatCommands.cs`, `HelperHive.cs`, `PipeEndpoint.cs`, `Program.cs`) | **yes** — plan said `app/PCManager.Helper/` |
| Tests | `app/tests/PCManager.Tests/` | no |
| Rule data | `app/src/PCManager/Assets/rules/` (`rules.schema.json`, `starter.rules.json`) | no |
| Scripts and gates | `tools/` — `lint-xaml.ps1`, `contrast-check.ps1`, `lint-i18n.ps1`, `secret-scan.ps1`, `capture-matrix.ps1`, new `repo-audit.py`, `ignore-check.py`, `tests/test_audit_tools.py`; **no** `motion-audit.ps1` yet | partly |
| Installer | `installer.iss` + `build-installer.ps1` at the repo root | no |
| Evidence | `docs/readiness/PROGRESS_LOG.md`, `V9_BASELINE.md`, `V9_REMOTE_CHECK.md`; **no** `SCROLL_AUDIT.md` yet | partly |
| Legal | `docs/legal/ASSET_PROVENANCE.md`, `THIRD_PARTY_NOTICES.md`, `NETWORK_ALLOWLIST.md`, `UAD_LICENCE_CHECK.md`, `MDM_LICENCE_CHECK.md`, `DOC_LIBS.md`, `DOWNLOADS_TOOLS.md` | no |
| Agent files | `AGENTS.md` (v9), `FPM_Master_Plan_v9.md`, `docs/freebuff/v9/**` — all git-ignored | no |

## Existing Rust in the repo

**No first-party Rust.** `find . -name "*.rs" -not -path "./.git/*"` returns only files under
`reference/misterdownloadmanager/crates/**`, which is a read-only reference checkout (GPL-3.0-or-later,
`version 0.6.0-pre.1`), never built or committed. There is no `rust/` workspace, no `Cargo.lock`, and
no Rust in CI; only the manifest files laid in by the v9 package (`rust/deny.toml`,
`rust/rust-toolchain.toml`, `rust/UPSTREAM.md`).

Consequence: V9-49b starts from an empty workspace, and the "vendor chosen crates from MDM" work is
new code, not a merge of existing crates.

## Reference reads

- **Audio Guardian Python** (`reference/Audio Guardian Python`): **MIT**, "Copyright (c) 2026
  Farmanullah Ansari" (`LICENSE` line 1). Layout: `audio_auto_mute/{main.py 502, config.py 318,
  notifications.py 63, logger.py 37, cli.py 8}` plus `audio_auto_mute.py`, `AudioAutoMute.spec`,
  `installer/AudioAutoMute.nsi`, `build.ps1`. It polls (default **1.0 s**) the default playback
  endpoint, mutes non-earphone outputs when the earphone is present (`MUTE_NEW_DEFAULT_ONLY=True`,
  `MUTE_ALL_NON_EARPHONE_OUTPUTS=False`), optional restore on reconnect, pause media on disconnect,
  notify on disconnect, an optional safe-volume cap, and battery monitoring every **30 s** with a low
  battery warning at **20 %**. Settings persist to the registry, falling back to JSON. It ships one
  product default *device name* and one endpoint GUID — **personal data; not copied into this repo**.
- **UAD licence**: see `docs/legal/UAD_LICENCE_CHECK.md` (GPL-3.0, no "or later" wording).
- **Microsoft-wording findings**: 214 hits of "Microsoft PC Manager" across repo text. All of them are
  either (a) the safety/protect lists that must name it (`Core/AppInfo.cs` process names,
  `Core/Models/AppxPackage.cs` filter, `Core/Processes/CoexistenceMatch.cs`), (b) docs that describe
  *not copying* it, or (c) the agent/plan files. No Microsoft marketing sentence, icon or artwork is
  shipped; the app's own strings are FPM-worded.
- **IconGen glyph source**: `tools/IconGen/Program.cs` reads hand-drawn SVGs in `tools/icons/`
  (**13 files**: `ai, apps, brand, cleanup, debloat, …`) on a 24×24 grid and emits
  `Assets/Icons3D/*.xaml` + `Icons3D.g.cs`. They are owner-drawn originals, not traced from Microsoft.
- **Snap Layouts hover on Windows 11**: **not checked** — it needs a live pointer hover over the
  maximise button, which no command-line probe can produce reliably here; recorded as unknown rather
  than guessed (and it is informational only, per the card).

## Still unknown

| Item | Why unknown | How it will be settled |
|---|---|---|
| ~~Whether the installed .NET 10 SDK builds this solution unchanged~~ | **settled by V9-49 (2026-12-11):** SDK 10.0.405 builds all six projects at 0/0 with 856/856 tests. It did **not** build unchanged — see the V9-49 entry in `PROGRESS_LOG.md` for the helper-copy path, the `System.Text.Json` reference and the two signature readers that had to change | card V9-49 |
| Installer behaviour under .NET 10 on a clean VM | no VM available on this Windows Home PC | card V9-49 (owner VM) |
| Elevated helper pipe ACL and replay protection (AR-43) | not inspected in code yet | card V9-73 |
| `gh` code-search for the installer file name | API scope not confirmed | owner/GitHub support during V9-01b |
| Snap Layouts hover result | needs a live pointer hover | owner, or a manual capture |
| Microsoft-installer blob removal from forks | forks are outside this repo's control | V9-01b runbook |

_Checked with `git ls-files`, `find`, `ls`, `grep` and by opening each file named above._
