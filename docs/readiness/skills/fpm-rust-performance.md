# Skill: fpm-rust-performance — fast on an 8 GB / HDD PC

- **Baselines first:** `docs/PERF_BASELINE.md` records the C# app's cold start, idle RAM, idle CPU, scan time, and 10k-row scroll. The Rust app must be equal or better; a regression needs the owner's written exception.
- **Budgets (targets, to be confirmed by the spike):** cold start < 1.5 s on SSD, < 4 s on HDD; idle RAM < 120 MB; idle CPU < 1 %; toolbar-only < 40 MB; scroll 40+ Hz on 10k rows.
- **Idle means idle:** no polling loops under 1 s; timers stop when the window is hidden; sensors poll only while a page shows them.
- **IO:** walk directories with bounded parallelism (default 4 on HDD, 8 on SSD, detected), never hash before size-match, never read file contents to classify by name or extension.
- **UI thread:** nothing blocking; all work goes through the job system with cancellation.
- **Weak GPU:** a renderer fallback (software) must exist and be selectable in Settings → Performance; auto-select it if GPU init fails.
- **Binary size:** `opt-level = "z"` only if the benchmark shows no slowdown; `lto = "thin"`, `codegen-units = 1` for release; `panic = "abort"` is **not** allowed in the main app (panic hook needs unwinding to write the local report).
- **`+crt-static`** for MSVC builds so no VC++ runtime install is needed.
- Evidence: `criterion` results before/after, `PERF_BASELINE.md` updated with numbers and machine description.
