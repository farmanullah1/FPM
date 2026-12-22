# GitHub settings for `farmanullah1/FPM` (owner clicks these; the agent only prepares them)

The agent cannot change GitHub settings, tags, releases or descriptions. This file is the
owner-facing draft (updated by card V10-04 on 2026-12-22; the last read-only snapshot of the live
repo is in `docs/readiness/V10_REMOTE_CHECK.md`).

## Description (≤ 350 characters) — owner applies

> FPM — a local-first PC manager for Windows 10/11 in solar gold: safe cleanup with approval and
> undo, process and startup tools, Audio Guard, opt-in debloat, and a built-in download manager. No
> telemetry. GPL-3.0-or-later.

Why: the live description (2026-12-21 snapshot) still says ".NET 8 & WPF MVVM" and misses Audio
Guard, Downloads, opt-in debloat, no telemetry, GPL and the Rust port. This draft replaces it.

## Topics (max 20) — owner applies

`windows` `windows-10` `windows-11` `pc-manager` `system-cleaner` `disk-cleaner`
`system-optimization` `debloat` `android-debloater` `download-manager` `audio` `tray-app`
`desktop-app` `privacy` `open-source` `gpl-3` `rust` `wpf` `dotnet` `native-messaging`

That is 20 topics (GitHub's maximum). When the Rust build ships and replaces the C# UI, drop `wpf`
and `dotnet` and update the README `.NET 10` badge. The live topics on 2026-12-21 were 18 older
ones missing `gpl-3`, `privacy`, `debloat`, `download-manager`, `native-messaging`, `rust`,
`audio`, `tray-app`, `system-cleaner`, `android-debloater` and `system-optimization`.

## Command (run it yourself after reading it)

`gh` is not installed on the dev PC; the owner can run this on a machine that has GitHub CLI or
apply the description and topics in the GitHub web UI (repository page → About → gear).

```
gh repo edit farmanullah1/FPM --description "FPM — a local-first PC manager for Windows 10/11 in solar gold: safe cleanup with approval and undo, process and startup tools, Audio Guard, opt-in debloat, and a built-in download manager. No telemetry. GPL-3.0-or-later." --add-topic windows,windows-10,windows-11,pc-manager,system-cleaner,disk-cleaner,system-optimization,debloat,android-debloater,download-manager,audio,tray-app,desktop-app,privacy,open-source,gpl-3,rust,wpf,dotnet,native-messaging
```

## Settings checklist (Settings tab)

- [ ] Code security: secret scanning **and** push protection on
- [ ] Code security: Dependabot alerts and security updates on
- [ ] Code security: private vulnerability reporting on
- [ ] Branches: protect `main` (require PR + status checks); do not allow force-push **after** the history rewrite is done
- [ ] Actions: allow only actions you trust; require approval for first-time contributors
- [ ] General: enable Discussions (optional); upload `docs/images/social-preview.png` as the social preview (1280×640, composed from FPM's own emblem by `tools/make-social-preview.ps1`)

## Release dry run (card V9-26)

1. Set `Version` in `app/Directory.Build.props` to `0.0.0-test` on a scratch branch and tag it `v0.0.0-test`.
2. Run **Actions → Release → Run workflow**, tag `v0.0.0-test`, **draft: true**. The job builds, verifies the
   artifacts, attests provenance and creates a **draft** release; nothing is published.
3. Check the draft has `FPM-Setup-0.0.0-test.exe`, `FPM-portable-0.0.0-test.zip`, `SHA256SUMS.txt`,
   `sbom.cdx.json` and a provenance attestation, and that `sha256sum -c SHA256SUMS.txt` passes on the downloads.
4. Delete the draft and the tag when done. The agent never tags, publishes or changes these settings.
- [ ] Releases: first release is a **draft**; verify assets and checksums before publishing

## Release checklist
1. Owner creates the tag (never the agent). 2. Workflow builds and uploads `FPM-Setup-<ver>.exe`, the portable zip, `sbom.cdx.json`, `SHA256SUMS.txt`, attestation. 3. Owner verifies the checksum locally, then publishes.
