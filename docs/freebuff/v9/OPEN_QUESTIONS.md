# Open questions and defaults (v9; source: plan §41, §53)

Rule: if a question is **open**, apply the **default** and record "applied default Q-xx" in PROGRESS_LOG. Never wait on the owner for a question marked "default OK". If the owner answers, move the row to Closed and update the plan.

## Closed (owner answered)
| ID | Answer |
|---|---|
| Q-A | Approve history rewrite; **do not push until the rewrite is complete and verified** |
| Q-B | Show owner email (value still needed — see Q-AX) |
| Q-C | Audio Guard and the owner's Audio Guardian coexist |
| Q-D | Keep GPL-3.0-or-later; MIT audio code may be ported with attribution |
| Q-E | Copy both audio repos into `reference/` read-only, git-ignored |
| Q-F | Both (as stated in the 2026-12-10 answers) |
| Q-G | Assume the first push included the installer (V9-00a verifies) |
| Q-H | Rename to "Capture & Act" |
| Q-I | UAD: if GPL-3.0-**only** or unclear → no UAD-derived data; if "or later" → keep with attribution |
| Q-J | Do not sign v1.x installers; README warns about SmartScreen |
| Q-K | Do not add the Rust Audio Guardian to `reference/` |
| Q-BF | Branch is `net10` |
| Q-BG | Defer mdm-debrid/aria2/gallery-dl; exclude mdm-remote and mdm-geo |
| Q-BH | Never bundle Google platform-tools; the user picks the folder |
| Q-BI | Brave, Opera, Vivaldi included as Chromium-family targets (each must be tested before it is claimed) |
| Q-BJ | Agent model: DeepSeek V4.1 Flash Efficient (free preset, big context, low reasoning effort, maybe Q8_0) → short cards, explicit steps |
| Q-BK | Agent may write release runbook and PR body (no pushing) |

## Open (defaults apply)
| ID | Question | Default |
|---|---|---|
| Q-Q | Retarget to .NET 10 before v1.0.0 | yes (owner already uses net10) |
| Q-AI | Hybrid WPF + Rust sidecar, no full rewrite | yes |
| Q-AJ | What Rust does FPM already contain | V9-00 finds it |
| Q-R | Min OS / arch | Windows 10 22H2 + 11, x64 only |
| Q-AL | Weakest target PC | 8 GB RAM, 4 cores, HDD |
| Q-AM | Bundle yt-dlp + ffmpeg (hash-verified, manual updates) | yes |
| Q-AN | ffmpeg licence | LGPL build only |
| Q-AK | Extension stores vs sideload | sideload only |
| Q-AO | Torrents | disabled until enabled in Settings |
| Q-AP | Local API / MCP | disabled, loopback, token, confirm-every-action |
| Q-AQ | MDM's egui app inside FPM | no |
| Q-AR | Default download folder and categories | as plan §39.4 |
| Q-AS | Track upstream MDM | freeze; manual re-sync in `rust/UPSTREAM.md` |
| Q-AT | "Open URL in Documents" via Downloads | yes (explicit action) |
| Q-AU | First-use legal notice for video/torrent | keep |
| Q-L | Organization = files/folders and app favorites/modes | both |
| Q-M | Open XML SDK + Microsoft.Data.Sqlite acceptable | yes (licence check in V9-03) |
| Q-N | WebView2 for saved HTML/SVG | no — pure WPF reader |
| Q-O | Document size cap | 500 MB, raise with confirm |
| Q-P | "Open with FPM" installer task | yes, unchecked by default |
| Q-AV | Documents placement | normal part of FPM |
| Q-AW | Priority order | Hygiene → Downloads → Audio Guard → Cleaner v2 → Process → Toolbar/Popups → Organizer → Documents → Toolbox |
| Q-AH | v1.0.0 with debloat labelled Experimental | yes |
| Q-AX | Owner email value and bio | email **needed from owner** (`AuthorInfo.Email = null` until then); neutral bio |
| Q-AY | Outside PRs with DCO | yes |
| Q-AZ | Owner runs VirusTotal/Windows Security checks | yes |
| Q-BA | GitHub settings (secret scanning, Dependabot, private reporting, branch protection, Discussions) | all yes; owner clicks (`docs/GITHUB_SETTINGS.md`) |
| Q-T | IconGen glyph provenance | agent audits; owner confirms |
| Q-BB | Urdu + RTL-ready layout | v1.3 |
| Q-BC | Local AI server and per-document consent | any OpenAI-compatible loopback endpoint; consent per document |
| Q-BD | Earphone model(s) | unknown → "Unavailable" path tested |
| Q-BE | Project website | README only |

## Facts the agent cannot resolve alone
- Real contents of `reference/misterdownloadmanager` (the plan's fetched copy and the owner's summary disagree on stars, language count and toolchain) → V9-80 reads the real code.
- Real UAD `LICENSE` text and file headers → V9-03.
- Live state of `github.com/farmanullah1/FPM` (history, release assets) → V9-00a. Until then, assume nothing.
