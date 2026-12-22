# Contributing to FPM

Thanks for helping. FPM is a safety-first Windows utility; contributions are judged on correctness
and safety before features.

## Licence and sign-off

FPM is licensed **GPL-3.0-or-later**. By contributing you agree your work can be distributed under
that licence. Sign off every commit (`git commit -s`): the `Signed-off-by` line states that you
wrote the change or have the right to submit it
(<https://developercertificate.org>).

## Ground rules

1. **Safety before features.** Read `docs/readiness/skills/fpm-safety-contract.md`. Anything that
   deletes, uninstalls or changes system state must follow scan → review → explicit approval →
   typed action → verify → log → undo.
2. **No new dependencies without a licence review.** Update `THIRD_PARTY_NOTICES.md` in the same PR.
3. **No stubs, `TODO`s or fake data.** Unavailable data shows "Unavailable" and the reason.
4. **No Microsoft, Google or vendor assets.** Original artwork and text only.
5. **One concern per PR**, with a conventional commit message (`fix(cleanup): …`).

## Prerequisites

- **Windows 10/11 x64** for the C# app, the Rust workspace and the installer.
- **.NET SDK 10** for the C# solution and tests.
- **Rust toolchain** pinned in `rust/rust-toolchain.toml` (1.100.0, with `rustfmt` and `clippy`) plus
  the MSVC C++ build tools and Windows SDK needed by the vendored engine's C dependencies
  (`rquickjs`, `aws-lc-sys`). Details: [`docs/dev/BUILD_RUST.md`](docs/dev/BUILD_RUST.md).
- **Inno Setup 6** (`ISCC.exe`) only when building the installer (`build-installer.ps1`).
- **Python 3** for the repository gates and tool tests.
- `cargo-deny` and `cargo-audit` for the supply-chain checks (CI installs pinned versions).

## Build and test

C# app and tests:

```
cd app
dotnet restore PCManager.sln
dotnet build PCManager.sln -nodeReuse:false -m:1 --no-restore
dotnet test tests/PCManager.Tests/PCManager.Tests.csproj --no-build -nodeReuse:false
```

Rust workspace (from `rust/`):

```
cargo fmt --check
cargo clippy --workspace --exclude mdm-engine --exclude mdm-labserver --all-targets --locked -- -D warnings
cargo clippy -p mdm-engine -p mdm-labserver --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo deny check
cargo audit
```

The golden vectors shared with the C# oracle are checked by `cargo test -p fpm-golden --locked`; keep
`contracts/golden/**` LF (`.gitattributes` handles it) and regenerate them from C# only when a
behaviour change is intended.

Repository gates (from the repo root):

```
powershell -NoProfile -ExecutionPolicy Bypass -File tools/lint-xaml.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools/contrast-check.ps1
dotnet run --project tools/IconGen -- --check
python tools/repo-audit.py
python tools/ignore-check.py
python -m unittest discover -s tools/tests
python tools/unsafe-check.py --root .
cd rust && python ../tools/rust-no-network-test.py
```

Installer (needs Inno Setup 6; runs the C# and Rust tests, publishes and writes the setup, portable
zip, checksums and SBOM to `installer-output\`):

```
powershell -NoProfile -ExecutionPolicy Bypass -File .\build-installer.ps1 -Portable
```

All of these must pass with **0 warnings and 0 errors**. The XAML lint is a ratchet: never raise
`tools/xaml-lint-baseline.json` to make a change pass. Never weaken a test or gate to make a change
pass.

## Code style

- C# 12, nullable enabled, files under ~400 lines; split partials instead of growing one file.
- New source files start with `// SPDX-License-Identifier: GPL-3.0-or-later`.
- UI text goes through the localization resources once the `.resx` foundation lands; until then keep
  strings in the view models/views where they already live.
- UI: tokens only (`Styles/Spacing.xaml`, theme dictionaries), `Icon3D` for icons, motion through
  `Motion`/`IMotionPolicy`, Light and Dark, 360/560/1280 px.
- Rust: edition 2024, files under ~400 lines, `// SPDX-License-Identifier: GPL-3.0-or-later`, and the
  workspace lints (`unsafe_code = "forbid"`, `missing_docs = "warn"`, clippy `all`/`pedantic` as
  warnings, CI runs `-D warnings`). `fpm-win` is the only crate allowed `unsafe`, with a `// SAFETY:`
  comment on every block. No crate outside the network allow-list (`docs/legal/NETWORK_ALLOWLIST.md`)
  may depend on a networking crate. The C# app is the oracle; keep shared contracts, data files and
  golden vectors compatible.
- Tests: no real registry, real device or real user files. Use the existing fakes/abstractions.

## Reporting bugs and security issues

- Functional bugs: GitHub issue with steps, expected/actual, version, Windows build and theme.
- Security issues: **do not open a public issue**; follow `SECURITY.md`.

By contributing you agree your work is licensed under GPL-3.0-or-later.
