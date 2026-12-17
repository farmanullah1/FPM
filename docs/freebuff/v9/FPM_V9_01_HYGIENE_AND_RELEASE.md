# FPM v9 — Hygiene And Release

> Agent file `FPM_V9_01_HYGIENE_AND_RELEASE.md` (git-ignored). Slice of `FPM_Master_Plan_v9.md`, which holds the full text. Start at `FPM_V9_00_START_HERE.md`. Laws, decisions and card order live there. Section numbers (§) refer to the full plan.

### Phase 1 — Organization, repo hygiene, GitHub readiness

**Goal:** nearly all source on GitHub for recovery and version control; nothing copyrighted, secret, personal or generated.

**Before → Now**
- Before: `.gitignore` audited in V8 (§19.3), but history still holds a Microsoft installer; tracked/ignored status of agent docs, REA output and reference folders has never been proven against `git ls-files`.
- Now: a verified, documented split — **tracked** (all source, tests, tools, installer script, docs for contributors, CI), **ignored** (build output, installer output, reference, agent-only files, local data), with a script that proves it.

**Design**
1. `tools/repo-audit.ps1` (new, read-only). Prints: tracked files > 5 MB; tracked binaries (`.exe .dll .msi .zip .pdb .nupkg`); tracked files matching secret patterns; tracked files whose path or first 200 lines contain `Microsoft`/`Windows` trademarks in marketing context; anything under `reference/`, `rea/`, `installer-output/`, `bin/`, `obj/`; tracked images (each must be listed in ASSET_PROVENANCE). Exit 1 on any finding outside an allow-list file `tools/repo-audit.allow.json`.
2. `.gitignore` rewritten in labelled sections: build output · IDE · installer output · agent-only (`AGENT_STATE.md`, `FPM_Master_Plan_*.md`, `docs/freebuff/`) · reference (`reference/`) · REA output · screenshots from reference app · local data/logs · secrets (`*.pfx`, `*.snk`, `.env*`, `*.key`). Do **not** ignore source, tests, `docs/`, `tools/`, `installer.iss`, `build-installer.ps1`, `.github/`.
3. Repo layout audit: confirm the real tree first, then only move what is clearly misplaced. Target shape (adapt names to what exists):
   - `app/` (solution + six projects) · `tools/` (scripts + IconGen) · `docs/` (`readiness/`, `legal/`, `dev/`, `images/` for **own** screenshots only) · `installer.iss`, `build-installer.ps1` at root · `.github/workflows/` · `LICENSE`, `README.md`, `CHANGELOG.md`, `SECURITY.md`, `CONTRIBUTING.md`, `THIRD_PARTY_NOTICES.md`.
   - Files ≤ 400 lines (existing law); split the offenders found by the audit script.
4. `docs/legal/ASSET_PROVENANCE.md` — one row per non-original asset: path, source, licence, attribution, date checked. Includes: icon glyph sources used by IconGen, fonts, sounds, third-party NuGet packages (mirrors `sbom.cdx.json`).
5. Microsoft-material audit: search `docs/`, `docs/dev/POPUP_SPECS.md`, `docs/images`, README, strings (`Strings*.resx`), XAML and C# for Microsoft logos, quoted marketing sentences, screenshots, product art, and trademarks used as FPM branding. Allowed: the factual compatibility sentence "FPM is not affiliated with Microsoft" and nominative references in `AGENTS.md` (git-ignored anyway). Fix or remove everything else.
6. History purge (needs Q-A approval): make a full backup clone, run `git filter-repo --path "<path of Microsoft PC Manager Installer.exe>" --invert-paths` (path from `git log --all --name-only`), re-run `git count-objects -vH`, expire reflog, `git gc --prune=now --aggressive`, then re-run the audit. Never force-push; the owner pushes.
7. Recovery: a documented `docs/dev/RECOVERY.md` — clone, restore tools, build, restore user data from `%LOCALAPPDATA%\FPM` (user data is **not** in git by design).
8. gitleaks: add `.gitleaks.toml` and a CI job (AR-27); until gitleaks exists locally, `repo-audit.ps1` runs a regex fallback and says so.

**Safety:** audit scripts are read-only. History rewrite only after Q-A. Never print a secret value; print path + pattern name.

**Tests:** a Pester or xUnit test that runs the audit against a fixture repo with one planted fake secret and one planted `.exe`; both are caught.

**Done when:** `repo-audit.ps1` exits 0; `git rev-list --objects --all` shows no Microsoft installer; ASSET_PROVENANCE covers every tracked image/font; a fresh clone builds with the documented commands.

---

## 12. Change of order: the push has happened

The first push may already have put `Microsoft PC Manager Installer.exe` (blob `b2b6cc9…`, commits `91c5f14`, `6d211f3`) on GitHub.

**V9-00a — Urgent check (read-only, first thing):**
1. `git rev-list --objects --all | findstr b2b6cc9` locally; `git ls-remote origin`; `git count-objects -vH`.
2. On GitHub: search the repo for the installer file name, check Releases/Tags, branches, and any open PRs.
3. If the blob **is** on the remote: tell the owner. The fix is `git filter-repo` locally (backup clone first), then **the owner** force-pushes all refs and tags. Rewriting a pushed history is destructive, so it needs the owner's explicit yes. Afterwards GitHub may still serve cached objects by commit SHA; the owner can ask GitHub Support to run garbage collection and purge cached views. Forks or clones made in the meantime keep the old data.
4. If it is **not** on the remote: record that and skip the rewrite. Q-A becomes "close".

This replaces the v9 default "do not push until answered".

## 13. `.gitignore` and `.gitattributes` review (your two files)

Proposed replacements are in `gitignore.v9.proposed` and `gitattributes.v9.proposed`. Apply them in V9-01 only after `tools/ignore-check.ps1` passes.

**Real bugs found**
| # | Line | Problem | Fix |
|---|---|---|---|
| G1 | `capture/`, `inbox/` | Unanchored. Windows git runs with `core.ignorecase=true`, so this also hides a **source** folder `Capture/` — and Phase 10 adds a Capture & Act tool. It would never be committed, silently. | `/capture/`, `/inbox/` |
| G2 | `packages/` | Hides any `Packages/` source folder (Android debloat package logic is a likely name). | `/packages/`, `/app/packages/` |
| G3 | `publish/`, `artifacts/`, `coverage/` | Same risk for a namespace folder of that name. | anchor at root and `/app/` |
| G4 | `reference/` | Matches any folder called `reference` anywhere in the tree. | `/reference/` |

**Gaps (add):** `*.pdb *.dmp *.etl .idea/ *.rsuser *.token *.orig *.rej *.bak Desktop.ini *:Zone.Identifier gitleaks-report*`. In `.gitattributes`: `*.iss` (CRLF), `*.svg` (LF), more binaries (`*.7z *.pdf *.nupkg *.wav *.mp3 *.mp4 *.db *.dat`), `docs/** linguist-documentation`. The odd `*.gitignore text` line is removed (`.gitignore` already covers it).

**Good as is:** secrets patterns, runtime-data patterns, agent/planning files (`FPM_Master_*.md` also covers `FPM_Master_Plan_v9.md`), `*.exe` ignore (installers belong on the Release page), CRLF policy.

**New tool `tools/ignore-check.ps1` (part of V9-01):** for every tracked-looking source file under `app/`, `tools/`, `docs/`, `.github/` (`*.cs *.xaml *.resx *.csproj *.ps1 *.json *.md *.iss`) run `git check-ignore -v`; any hit fails. Also fails if a file under `reference/`, `rea/`, `installer-output/` or named like an agent file shows up in `git ls-files`. Prints path and pattern only.

**PowerShell note:** with CRLF checkout, Windows PowerShell 5.1 reads non-ASCII `.ps1` files as ANSI unless they have a UTF-8 BOM. The audit checks every `.ps1` with non-ASCII characters has a BOM.

## 14. Reference folders now in the repo (all git-ignored)

| Folder | Licence | How it is used |
|---|---|---|
| `reference/Audio Guardian Python` | the owner's own code | **Read in V9-00**, port rules and defaults into Audio Guard (Phase 2). Replaces every "[VERIFY]" about the Python app. The Rust app is **not** in `reference/`; the plan used its public page only. Add it too if you want a line-by-line check. |
| `reference/win11debloat` | MIT | data port only; attribution in THIRD_PARTY_NOTICES |
| `reference/universal-android-debloater` | **GPL-3.0** (verify the exact text) | data/logic port. **Licence check (V9-03):** if the text says "GPL-3.0-only", FPM must be **GPL-3.0-only** or the UAD-derived lists must be dropped; "-or-later" is not available for derived code. Q-D is therefore re-opened. |
| `reference/rea-rea-agents-6.10.1` | read its own README | observation tooling only; output never committed |

Rules unchanged: never execute their scripts, never copy their binaries into the repo, never bundle platform-tools. Also: the folder name with spaces (`Audio Guardian Python`) must be quoted in every script.

**`farmanullah-readme/` folder (your logo):** decide in V9-01 where it lives. It is a profile-README asset, so it should not sit at the FPM repo root. Copy the logo to `app/PCManager/Assets/Brand/author-logo.png` (About page) and `docs/branding/author-logo.png` (README footer), list it in ASSET_PROVENANCE as "original, © owner", and keep `farmanullah-readme/` out of the FPM repo (git-ignore it or move it to your profile repo).

## 15. GitHub: releases, installer, README, description, topics

**Release pipeline (card V9-26).** `release.yml` exists but has never run. On tag `v*` (the owner creates the tag):
1. `windows-latest`: install Inno Setup (pinned version via choco; verify the package and its checksum), restore, build 0/0, test, gates, `build-installer.ps1 -Portable`.
2. Upload to the Release: `FPM-Setup-<ver>.exe`, `FPM-Portable-<ver>.zip`, `sbom.cdx.json`, `SHA256SUMS.txt`.
3. Build provenance attestation for the artifacts (`actions/attest-build-provenance`, pinned by commit SHA) so users can verify the installer came from this repo's CI.
4. Release notes generated from the matching `CHANGELOG.md` section; a fixed "Install / Verify checksum / SmartScreen" footer.
5. Pin every Action by full commit SHA; `permissions:` minimal; no secrets in logs; a dry-run on a `v0.0.0-test` **draft** release before the real one.
6. **Unsigned installer:** Windows SmartScreen will warn. Say so in the README. Options for later (AR-35, owner decision): SignPath Foundation (free for open-source projects, requires an application — verify current terms) or a paid certificate. Never invent a signature.
7. After v1.0.0: a winget manifest (separate PR to the community repo, owner-approved).

**Repo health files (card V9-27):** `SECURITY.md` (how to report, no telemetry statement), `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, issue forms (bug, feature, cleaner false-positive, debloat tweak), PR template with the safety checklist, `dependabot.yml` (NuGet + Actions), `CODEOWNERS`, labels, a `docs/` index, branch protection suggestion (owner sets it).

**README rewrite (card V9-23, expanded).**
Hero with **own** screenshots only (Light + Dark), badges (build, release, licence, downloads), one-sentence pitch, feature grid, **"Safety model"** section (scan → review → approve → quarantine → log → undo; what FPM will never touch), **"What FPM never does"** (no telemetry, no registry cleaners, no RAM tricks, no Microsoft files), Install (installer, portable, checksum verification), Build from source, Architecture (Mermaid diagram of the six projects), Roadmap (this plan), FAQ ("Will it conflict with Microsoft PC Manager?", "Is it safe?", "Why unsigned?"), Credits and third-party notices, Author section with the logo, "Not affiliated with Microsoft".

**Suggested GitHub description (≤ 350 chars):**
`FPM — a free, open-source, privacy-first Windows PC manager: safe cleanup with review & undo, boost, startup and process manager, optional debloat and audio guard. WPF/.NET 8, GPL-3.0. No telemetry.`

**Suggested topics (max 20):** `windows` `windows-11` `windows-10` `pc-manager` `system-optimizer` `pc-cleaner` `disk-cleanup` `debloat` `startup-manager` `process-manager` `wpf` `dotnet` `csharp` `fluent-design` `desktop-app` `open-source` `privacy` `inno-setup` `gpl3` `audio-control`.
Setting them is a repository change: the agent prepares the exact `gh repo edit` command and the owner runs or approves it.

Also: a **social preview image** (1280×640) made from FPM's own art (no Microsoft elements), a `docs/images/` set of real screenshots, and a short demo GIF.

## 21. Owner decisions (2026-12-10 17:49) — these close §5 and §20 and win over every default above

| ID | Decision | What the agent does |
|---|---|---|
| Q-A | **Approved:** rewrite git history to remove the Microsoft installer. **No push until the rewrite is complete and verified.** | V9-01b runs as below. The agent never pushes or force-pushes; the owner does that after reading the verification report. |
| Q-G | Assume the first push **included** the installer until V9-00a proves otherwise. | If V9-00a shows it never reached the remote, record that and skip the force-push steps; the local rewrite is still done. |
| Q-B | **Yes**: the owner's email may appear in the About page and README. | Take the address from the owner's own profile README or ask once; never guess it. Put it in `AuthorInfo.cs` only, shown as a `mailto:` link. |
| Q-C | **Coexist.** Audio Guard and Audio Guardian both stay. | Coexistence check and one-line warning (Phase 2); never kill or modify Audio Guardian; no shared files or registry keys. |
| Q-D | Keep **GPL-3.0-or-later**; the owner's MIT audio code may be ported in. | Credit the MIT origin in `THIRD_PARTY_NOTICES.md`. |
| Q-I | Verify the UAD licence. **"GPL-3.0-only" → drop UAD-derived data. "GPL-3.0-or-later" → keep it.** | See V9-03 steps below. |
| Q-E / Q-K | Python audio repo is in `reference/`. **The Rust repo is not to be added** (Q-K is the more specific answer and overrides "both" in Q-E). | Port from the Python reference plus the Rust public page already summarised in Phase 2; do not ask for the Rust folder again. |
| Q-F | **"Both"** — read as: rules/score engine **and** an optional local-LLM explainer. | Build both; the LLM part is **off by default** and bound by the limits below. |
| Q-H | Name it **"Capture & Act"**. | Rename everywhere (strings, palette, docs, tests). |
| Q-J | **Do not sign** v1.x installers; warn in the README. | No signing step in CI; README "Unsigned installer" section with checksum verification and SmartScreen steps. |

### 21.1 V9-01b — history rewrite, exact procedure
1. **Backup first:** `git clone --mirror <repo> ..\FPM-backup-<date>.git` (outside the working tree, never committed). Record its path in `AGENT_STATE.md`.
2. Work in a **fresh clone**, not the owner's working folder. Find every path the blob had: `git log --all --name-only --format= | findstr /i "PC Manager Installer"` and `git rev-list --objects --all | findstr b2b6cc9`.
3. Run `git filter-repo --invert-paths --path "<exact path>"` (add `--path` per path found). Also scan for other Microsoft binaries or screenshots (`.exe .msi .msix .png .jpg` over 100 KB in history) and list them for the owner **before** removing anything beyond the installer.
4. Verify: blob absent from `git rev-list --objects --all`; `git fsck --full`; `git count-objects -vH` smaller; build and tests still pass from the rewritten clone; tags and branch names preserved; commit count unchanged unless the commits only touched the blob (report any dropped commit).
5. Write `docs/readiness/HISTORY_REWRITE.md` (old/new HEAD, removed paths, verification output, backup location). **Stop.** The owner reviews and runs the force-push (`git push --force-with-lease --all` and `--tags`). Then: ask GitHub Support to purge cached objects and PR refs; check forks/clones; delete and recreate any Release that referenced the old tags.
6. After the force-push, collaborators (none expected) must re-clone.

### 21.2 V9-03 — UAD licence gate
Open `reference/universal-android-debloater/LICENSE` and the `Cargo.toml` `license` field, plus any per-file headers on the package lists. Record the exact wording in `docs/legal/UAD_LICENCE_CHECK.md`.
- **"GPL-3.0-only"** (or any text without "or later"): **remove UAD-derived data and logic** from the repo (package lists, descriptions, ladder labels, categories) and from history if it was committed, and rebuild the Android debloat from first-party sources only: the owner's own curated list of widely-documented protected packages, plus the device's own `pm list packages` output and Android's public package documentation. Keep the feature **off by default**; record the change in CHANGELOG.
- **"GPL-3.0-or-later":** keep the data, add attribution and the licence text to `THIRD_PARTY_NOTICES.md`.
- Ambiguous or missing: treat as "only" and ask the owner.

### 21.3 Optional local-LLM explainer (Q-F), hard limits
Off by default; enabled in Settings → Features → "Local AI explainer", with a one-time disclosure sheet. Talks only to a model server **already running on this PC** (`127.0.0.1`, e.g. Ollama) — FPM never downloads models and never calls the internet. Sends **metadata only** (rule id, size, age, folder name class, evidence list), never file contents, paths of personal files, or names of documents. Output is **explanation text only**; it cannot add, tick or approve anything and cannot change SafetyGuard (L17). If no local server is found: "Unavailable — no local model server detected". A test proves the HTTP client is bound to loopback and that no request body contains a file path outside the redacted form. This is the one allowed exception to the "no network code" decision in §4.3; it lives in its own assembly namespace so the no-network test still covers every other part.

### 21.4 What this changes elsewhere
- Phase 5 About page: email link now included; README author section too.
- Phase 3: the "local explainer" is no longer out of scope.
- §15 release notes: add the "Unsigned installer" README section and no signing job.
- Cards: V9-01b is **owner-approved**; V9-03 gains the UAD gate; V9-06 gains the email link; V9-30 gains the explainer; no other card changes.

---
