# FPM v9 — Owner Tests Acceptance

> Agent file `FPM_V9_07_OWNER_TESTS_ACCEPTANCE.md` (git-ignored). Slice of `FPM_Master_Plan_v9.md`, which holds the full text. Start at `FPM_V9_00_START_HERE.md`. Laws, decisions and card order live there. Section numbers (§) refer to the full plan.

## 9. Acceptance checklist (v1.1.0)

- [ ] `repo-audit.ps1` exit 0; no Microsoft installer in history; fresh clone builds.
- [ ] Build 0 warnings / 0 errors; all tests green; lint ratchet not raised; contrast, IconGen, i18n gates pass.
- [ ] Audio Guard: Off by default, no timers when off, journal restore proven, passes the IL-level no-network test (C10), coexists with Audio Guardian.
- [ ] Cleaner: orphan scoring works on the fixture, nothing user-data-like pre-ticked, Tier 3/4 gated, dry-run writes nothing, quarantine restore works.
- [ ] Process: icons, grouping, detail drawer, insights, Eco mode (reversible), redacted export.
- [ ] About page with logo, links open in the browser, no email unless Q-B = yes.
- [ ] Debloat: three-step flow, nothing applies before Review, undo works on fakes; live run recorded by the owner.
- [ ] Rules page works; scrolling audit has no FAIL; motion audit passes; reduced motion verified.
- [ ] Maximize flyout works and Snap Layouts state is documented honestly.
- [ ] Toolbar motion and snapping verified; Toolbox v2 complete with palette routes.
- [ ] Idle CPU < 1 %; RAM budget met; evidence includes **what was not checked**.

---

## 10. Owner hardware test matrix (the agent cannot do these)

| # | Test | Pass condition |
|---|---|---|
| 1 | Pair wireless earphones, play audio through them, switch them off | Speakers stay silent within 3 s; status shows "Muted by FPM" |
| 2 | Switch earphones on again with restore enabled | Sound returns only on the endpoint FPM muted |
| 3 | Mute speakers manually, then disconnect/reconnect earphones | FPM does **not** unmute what you muted |
| 4 | Kill `FPM.exe` while muted by FPM, restart | Journal recovery restores the sound |
| 5 | Sign out / shut down while muted | Next login: sound is restored |
| 6 | Battery-saver on/off; low-battery threshold | Rule fires once, restores on exit of condition |
| 7 | Run Audio Guardian and FPM Audio Guard together | Warning shown; no double-mute loop |
| 8 | Windows 11: hover Maximize | FPM flyout (or native Snap Layouts, per setting) appears and works |
| 9 | DPI 150 % / 200 %, Narrator/NVDA | Layout intact; every new control announced |
| 10 | Live Windows debloat apply on a restore-pointed VM | Applies, results table correct, Undo restores |
| 11 | Android: real device, one disable and one re-enable | Works; protected packages unselectable |
| 12 | Tier 3 cleanup on a deliberately orphaned Program Files folder you create | Quarantined, restorable, typed confirm required |

---

## 11. Known gaps in this plan (stated, not hidden)

- The `audio-auto-mute-Python` repo and both repos' source were **not read**; Audio Guard rules for battery-power muting are designed from your profile's description. V9-00 and V9-10 must compare against the code once it is in `reference/` (Q-E).
- File paths and project folder names are inferred; card V9-00 verifies them.
- Bluetooth headset battery depends on the headset exposing it to Windows; the plan requires "Unavailable" otherwise.
- Snap Layouts availability varies by Windows build; the FPM flyout is the dependable path.

---

## 28. Acceptance additions
- [ ] Organizer: dry-run default, nothing moved without preview approval, journal undo works, project folders untouched, partial downloads ignored.
- [ ] Every popup comes from the five kinds; PopupManager prevents duplicates; Esc/focus/UIA verified; destructive dialogs show counts and undo path.
- [ ] Toolbar: all widgets add/remove/reorder, snaps correctly on two monitors and mixed DPI, hides in full-screen, survives explorer restart, idle cost shown and < 1 % CPU.
- [ ] Each new cleaner rule has a fixture test, a false-positive test and a protected-path refusal test.
- [ ] Safe Mode disables all writes and automations (test proves it).

## 43. Acceptance additions
- [ ] Solution builds on .NET 10 with 0/0 and all tests; Rust `cargo test/clippy/deny/audit` green; installer builds with the Rust stage.
- [ ] Downloads: pause/resume/crash-recovery proven against `mdm-labserver` faults; scheduler and shutdown countdown work; Mark of the Web set on every file; nothing auto-runs.
- [ ] Network allow-list test passes (only Downloads + manual updates + loopback AI use the network).
- [ ] Browser integration installs and **removes cleanly** (registry entries listed and verified gone).
- [ ] API and MCP are off by default; enabling them shows a clear explanation; every MCP action is logged.
- [ ] Downloads list scrolls smoothly with 10 000 rows (perf trace: no frame over 33 ms on the owner's PC).
- [ ] MDM licence check and `UPSTREAM.md` exist; every vendored file keeps its header and attribution.
