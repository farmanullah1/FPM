# Contributing to FPM

Thanks for helping. FPM is licensed **GPL-3.0-or-later**. By contributing you agree your work can be distributed under that licence.

## Developer Certificate of Origin
Sign off every commit (`git commit -s`). The sign-off line states you wrote the change or have the right to submit it
(https://developercertificate.org).

## Ground rules
- **Safety first:** anything that deletes, disables or changes system state must follow scan → review → approval → typed action → verify → log → undo.
- **No Microsoft material:** no Microsoft code, icons, text, screenshots or trademarks. Original art only; list non-original assets in `docs/legal/ASSET_PROVENANCE.md`.
- **No telemetry**, and no network code outside the allow-list in `docs/legal/NETWORK_ALLOWLIST.md`.
- **No stubs, TODOs or sample data.** If data is unavailable, the UI says "Unavailable" and why.
- Files under 400 lines; theme tokens only; Light and Dark; 360/460/640/1280 widths; reduced motion; keyboard and screen-reader names.

## Build and test
```
dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore
cd app && dotnet test tests/PCManager.Tests/PCManager.Tests.csproj --no-build -nodeReuse:false
python tools/repo-audit.py && python tools/ignore-check.py
```
Stop `FPM.exe` before building. Rust components: `cd rust && cargo test`.

## Pull requests
Small, focused, with tests. Describe what you checked and what you could not check. Do not include screenshots of other companies' products.
