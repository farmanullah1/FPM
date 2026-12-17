# Recovery guide

Goal: rebuild FPM from GitHub on a fresh PC.

1. Install Git, the .NET SDK pinned in `global.json`, Rust (toolchain from `rust/rust-toolchain.toml`), Inno Setup 6, Python 3.
2. `git clone https://github.com/farmanullah1/FPM.git` then `cd FPM`.
3. `dotnet restore app/PCManager.sln`
4. `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore` → expect 0 warnings, 0 errors.
5. `cd app && dotnet test tests/PCManager.Tests/PCManager.Tests.csproj --no-build -nodeReuse:false`
6. `cd rust && cargo test` (after the Rust workspace exists).
7. `powershell -NoProfile -ExecutionPolicy Bypass -File .\build-installer.ps1 [-Portable]` → `installer-output\`.

## What is not in Git (on purpose)
- Your data: `%LOCALAPPDATA%\FPM` (settings, rules overrides, quarantine, journals, download history). Back it up with Settings → Backup.
- Agent-only files (`AGENT_STATE.md`, `FPM_Master_Plan_*.md`, `docs/freebuff/`) and the `reference/` folders — keep your own copies.
- Installers: they live on the GitHub Releases page.

## Verify a downloaded installer
Compare its SHA-256 with `SHA256SUMS.txt` on the release page (`Get-FileHash .\FPM-Setup-<ver>.exe -Algorithm SHA256`).
