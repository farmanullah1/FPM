# FPM v9 — Questions

> Agent file `FPM_V9_08_QUESTIONS.md` (git-ignored). Slice of `FPM_Master_Plan_v9.md`, which holds the full text. Start at `FPM_V9_00_START_HERE.md`. Laws, decisions and card order live there. Section numbers (§) refer to the full plan.

## 41. CONSOLIDATED QUESTIONS — answer these and §36/§29 are closed

Defaults apply if you skip a question. Answered earlier and closed: Q-A, Q-B, Q-C, Q-D, Q-E, Q-F, Q-G, Q-H, Q-I, Q-J, Q-K.

**A. Platform and Rust**
1. **Q-Q** Retarget to .NET 10 before v1.0.0, keeping a `net8` rollback branch? *Default: yes.*
2. **Q-AI** Confirm the hybrid (WPF + Rust sidecar + optional native scan kernel) and **no full Rust rewrite**? *Default: yes.*
3. **Q-AJ** Which Rust code does FPM already contain (names/folders)? *Default: V9-00 finds it.*
4. **Q-R** Minimum OS: Windows 10 22H2 and Windows 11, **x64 only**? ARM64 later? *Default: x64 only.*
5. **Q-AL** Your weakest PC FPM must run well on (RAM/CPU/disk)? *Default: 8 GB RAM, 4 cores, HDD.* (Installer size limits are dropped.)

**B. Downloads (MDM)**
6. **Q-AM** Bundle pinned **yt-dlp and ffmpeg** inside the installer (hash-verified, manual updates)? *Default: yes.*
7. **Q-AN** ffmpeg: allow only an **LGPL build** (safer licence) or a GPL build with source-offer compliance? *Default: LGPL.*
8. **Q-AK** Browser extension: sideload/unpacked only for now, or publish to Chrome/Edge/Firefox stores (needs developer accounts, possibly fees)? *Default: sideload only.*
9. **Q-AO** Torrents: ship **disabled** until enabled in Settings? *Default: yes.*
10. **Q-AP** Local API and MCP server: ship **disabled**, loopback only? *Default: yes.* Do you actually want MCP (AI assistants controlling downloads)?
11. **Q-AQ** Keep MDM's own egui app out of the product (only engine, CLI, host, MCP reused)? *Default: yes.*
12. **Q-AR** Default download folder and categories as in §39.4? *Default: yes.*
13. **Q-AS** Track upstream MDM changes (re-sync notes in `UPSTREAM.md`) or freeze at the vendored commit? *Default: freeze, re-sync manually.*
14. **Q-AT** Allow "open URL in Documents" through the Downloads engine (explicit action)? *Default: yes.*
15. **Q-AU** First-use legal notice for video/torrent downloads — keep? *Default: yes.*

**C. Documents suite (carried from §36)**
16. **Q-L** "Organization features" = file/folder organizing **and** app-side favorites/modes? *Default: both.*
17. **Q-M** Accept Open XML SDK and Microsoft.Data.Sqlite as licence-clean dependencies? *Default: yes.*
18. **Q-N** Allow the WebView2 runtime (network blocked, scripts off) for saved HTML/SVG? *Default: no, pure WPF reader.*
19. **Q-O** File-size cap for documents 500 MB (raise with confirm)? *Default: yes.*
20. **Q-P** "Open with FPM" as an unchecked installer task? *Default: yes.*
21. **Q-AV** Where does Documents live: inside FPM as a normal part, or an optional installer component? *Default: normal part (size no longer matters).*
22. **Q-AW** Priority for v1.x: rank your top daily needs among Documents, Downloads, Audio Guard, Cleaner v2, Organizer, Process v2, Toolbar v2, Toolbox v2. *Default order: Hygiene → Downloads → Audio Guard → Cleaner v2 → Process → Toolbar/Popups → Organizer → Documents → Toolbox.*

**D. Release, repo, and owner info**
23. **Q-AH** Ship v1.0.0 with Windows/Android debloat labelled **Experimental** until the owner-run tests pass? *Default: yes.*
24. **Q-AX** Your email address to show in About/README, and the 2–3 sentence bio you want (or let the agent write a neutral one)? *Default: neutral bio; email needed from you.*
25. **Q-AY** Contributions: accept outside pull requests with DCO sign-off? *Default: yes.*
26. **Q-AZ** Are you willing to run the VirusTotal/Windows Security false-positive checks on each installer yourself? *Default: yes.*
27. **Q-BA** Enable these GitHub settings (secret scanning + push protection, Dependabot, private vulnerability reporting, branch protection, Discussions)? *Default: all yes; you click them.*
28. **Q-T** Where did IconGen's glyph shapes come from (own drawing, Fluent UI System Icons, other)? The agent will check, but you know. *Default: agent audits.*
29. **Q-BB** Languages: English first with RTL-ready layout; add Urdu (and import MDM's translations for Downloads) in v1.3? *Default: yes.*
30. **Q-BC** Local AI: which loopback server do you have (Ollama, LM Studio, llama.cpp, none), and may Documents send text to it **only with per-document consent**? *Default: any OpenAI-compatible loopback endpoint; consent per document.*
31. **Q-BD** Audio Guard: which wireless earphones do you use (model)? It tells us whether Windows exposes their battery. *Default: unknown → "Unavailable" path tested.*
32. **Q-BE** Do you want a project website (GitHub Pages) or just the README? *Default: README only.*
