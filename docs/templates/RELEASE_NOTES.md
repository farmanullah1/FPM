# FPM vX.Y.Z

<!--
Release notes template (card V10-04). Replace every placeholder and delete these instructions.
The Release workflow (`release.yml`) extracts the matching `CHANGELOG.md` section and appends the
install, checksum and SmartScreen lines; use this template for a hand-written draft or when editing
a release before publishing. Keep it plain: short sentences, no marketing claims, no numbers that
were not measured.
-->

**Release date:** YYYY-MM-DD
**Channel:** stable v1.x (C# / .NET 10) · *or* pre-release `v2.0.0-alpha.N` (Rust port, marked
"pre-release" on GitHub; never offered to v1.0.x users)
**Requirements:** Windows 10 or 11, x64

## What is new

- Plain-language summary of the user-visible changes in this release, one line each.
- Say what it does, what it saves or fixes, and whether it can be undone.

## Fixed

- Bugs fixed, with the symptom a user saw before.

## Known problems

- Anything not finished or not verified in this release, stated plainly (for example: "The installer
  is not code-signed", "A clean-machine install test is still pending", "Some live destructive
  paths are covered by unit tests only").
- Unavailable readings show `Unavailable` with a reason; no value is invented.

## Install

Download `FPM-Setup-X.Y.Z.exe` from the release page and verify it against `SHA256SUMS.txt`:

```powershell
Get-FileHash .\FPM-Setup-X.Y.Z.exe -Algorithm SHA256
```

The hash must equal the line for that file in `SHA256SUMS.txt`. On Linux or macOS run
`sha256sum -c SHA256SUMS.txt`.

This build is **not code-signed**, so Windows SmartScreen may warn: choose **More info** →
**Run anyway** only if the SHA-256 matches `SHA256SUMS.txt`.

- Install for all users (elevation, `C:\Program Files\FPM`) or only for me
  (`%LOCALAPPDATA%\Programs\FPM`).
- Silent: `FPM-Setup-X.Y.Z.exe /VERYSILENT /SUPPRESSMSGBOXES /NORESTART /CURRENTUSER`
- Provenance attestation: `gh attestation verify FPM-Setup-X.Y.Z.exe --repo farmanullah1/FPM`
- SBOM: `sbom.cdx.json` (CycloneDX 1.5) is on the same release page.

## Portable

`FPM-portable-X.Y.Z.zip` contains `portable.flag`; unpack it anywhere and run `FPM.exe`. Every write
stays under `.\Data` and leaves the registry and `%LOCALAPPDATA%\FPM` untouched.

## Upgrade / uninstall

- Upgrading over an earlier version keeps your settings and logs in `%LOCALAPPDATA%\FPM`; there is
  one uninstall entry per install.
- Uninstall from **Settings → Apps → Installed apps** or `unins000.exe /VERYSILENT` in the install
  folder. Settings and logs under `%LOCALAPPDATA%\FPM` are kept; delete that folder yourself if you
  want a clean slate.
- Alpha pre-releases (`v2.0.0-alpha.N`) use their own AppId, folder `FPM Alpha` and data folder
  `%LOCALAPPDATA%\FPM Alpha`. They never modify `%LOCALAPPDATA%\FPM`; the optional first-run import
  copies v1 data one way (see `docs/dev/ALPHA_POLICY.md`).

## Licences and thanks

GPL-3.0-or-later (see `LICENSE`). Third-party notices, including the vendored Mister Download
Manager engine, Win11Debloat catalog attribution and Rust crates, are in `THIRD_PARTY_NOTICES.md`.
