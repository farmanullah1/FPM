# GitHub settings for `farmanullah1/FPM` (owner clicks these; the agent only prepares them)

## Description (≤ 350 characters)
FPM — a free, open-source, privacy-first Windows PC manager: safe cleanup with review & undo, boost, startup and process manager, optional debloat and audio guard. WPF/.NET, GPL-3.0. No telemetry.

## Topics (max 20)
windows, windows-11, windows-10, pc-manager, system-optimizer, pc-cleaner, disk-cleanup, debloat, startup-manager, process-manager, wpf, dotnet, csharp, fluent-design, desktop-app, open-source, privacy, inno-setup, gpl3, audio-control

## Command (run it yourself after reading it)
```
gh repo edit farmanullah1/FPM --description "FPM — a free, open-source, privacy-first Windows PC manager: safe cleanup with review & undo, boost, startup and process manager, optional debloat and audio guard. WPF/.NET, GPL-3.0. No telemetry." --add-topic windows --add-topic windows-11 --add-topic windows-10 --add-topic pc-manager --add-topic system-optimizer --add-topic pc-cleaner --add-topic disk-cleanup --add-topic debloat --add-topic startup-manager --add-topic process-manager --add-topic wpf --add-topic dotnet --add-topic csharp --add-topic fluent-design --add-topic desktop-app --add-topic open-source --add-topic privacy --add-topic inno-setup --add-topic gpl3 --add-topic audio-control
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
