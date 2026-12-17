# Security Policy

FPM (Farmanullah PC Manager) is a Windows utility that can delete files, change settings and run an elevated helper.
Security reports are taken seriously.

## Reporting a vulnerability
Please **do not open a public issue** for security problems. Use GitHub's **Private vulnerability reporting**
(Security tab → "Report a vulnerability") on `github.com/farmanullah1/FPM`. Include the FPM version (About page),
Windows version, steps to reproduce, and what you expected. Do not attach personal files.

You can expect an acknowledgement within 7 days. Fixes ship in the next release; critical issues get an out-of-band release.

## Scope
In scope: the elevated helper and its named pipe, the cleanup engine and SafetyGuard, debloat actions, the download engine and
browser native-messaging host, the document host, installer/uninstaller behaviour, update/checksum handling.
Out of scope: issues that need an already-compromised administrator account; third-party tools bundled unmodified (report those upstream).

## What FPM promises
- No telemetry, no accounts, no background phone-home. Network use is limited to the Downloads feature and manual update actions (see `PRIVACY.md`).
- Destructive actions go through review, approval, logging and undo where the operating system allows it.
- Releases are **not code-signed**. Verify the SHA-256 checksum published with each release.
