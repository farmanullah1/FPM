# Skill: Scripts, registry and process safety (debloat, tweaks, helper, build tools)

**Dev/build scripts:** `Set-StrictMode -Version Latest`; `$ErrorActionPreference = 'Stop'`; validate parameters; UTF-8 **with BOM** if the file has non-ASCII; no `Invoke-Expression`; never download-and-run; never change the machine outside a documented switch.

**Runtime changes are typed C# actions** driven by catalog ids (`data/debloat/...`). The elevated helper accepts catalog ids only — never paths, commands or script text. Never execute `Win11Debloat.ps1` or any downloaded script.

**Registry contract (6 steps):** 1 read current value + type → 2 write it to the run journal → 3 apply in the correct hive and WOW64 view → 4 read back and verify → 5 log → 6 undo from the journal. Never delete keys outside the catalog.

**Appx/apps:** use the package-management API; current user by default; all-users/provisioned is Advanced with typed confirmation; show what will be removed and how to reinstall.

**Guardrails:** restore point + registry export before Apply; Windows build-number guard (skip with reason); dry-run diff; per-tweak result table (Applied/Skipped/Failed + reason); one-click Undo this run.

**Processes (adb, tools):** arguments as an array, no shell, timeouts, output size caps, handle exit codes. For Android: the user's `adb.exe` only; closed operation set (list, uninstall -k --user N, disable-user, enable/install-existing, backup list); protected packages unselectable.
