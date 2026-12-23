# Plain-language review — card V10-R1-11

**Status: approved by the owner on 2026-12-23 and applied.** All 65 proposed English changes (30 Group A + 35 Group B) are in `data/i18n/en.json` (64 values) and `data/i18n/shell/en.json` (1 value, `Page_debloat`). The three affected `data/features/registry.json` titles and the Rust navigation/help labels use the new wording. Because the English meaning of `Debloat` changed, the old approved Urdu label was removed and a replacement draft was added to `data/i18n/drafts/ur.json`; the `Page_debloat` draft in `ur`, `hi` and `sd` was updated. Drafts remain labelled as drafts, not approved translations.

## Scope and method

- Reviewed the **1,353 English values** used by the Rust port: 1,270 keys in
  `data/i18n/en.json` (C# oracle copy) and 83 shell keys in `data/i18n/shell/en.json`.
- Scanned every value for the glossary terms in `docs/PLAIN_LANGUAGE_STYLE.md` and for
  developer words (`helper`, `journal`, `sheet`, `typed`, `commit`, `drift`) and sentences
  longer than 27 words. I read each flagged value in its source screen before proposing a
  change.
- **65 values need a change**: 30 in Group A (plain wording, recommended) and 35 in Group B
  (the Debloat name). The other 1,288 values pass, or are exact product names, file paths,
  protocol names or licence names that must stay.
- English keys and internal IDs do not change. Where an English meaning changed, affected approved Urdu text was removed rather than left with the old meaning; replacement translations live in the draft side files until native-speaker review.

## Group A — plain wording (recommended)

| Key | Current English | Proposed English | Rule |
|---|---|---|---|
| `CrashDialog_Title` | FPM ran into an unexpected error | FPM has a problem | Error says what happened |
| `Rules_Intro` | Each rule watches one measurement and speaks only when it holds long enough. A rule can suggest an action; it can never perform one on its own. | Each rule watches one measurement and acts only when the value stays at the set level long enough. A rule can suggest an action. It cannot take the action by itself. | Short sentences; no "perform" |
| `A11y_UndoCenter_Quarantine` | Quarantined files | Files in the safe holding place | Glossary: quarantine |
| `Ui_0207db328c` | Quarantine limits, protected paths and recovery. | Safe holding place limits, protected paths and recovery. | Glossary: quarantine |
| `Ui_04cb7be502` | Search every setting — Smart Boost, quiet hours, quarantine, commit… | Search every setting — Smart Boost, quiet hours, safe holding place, Windows extras, theme or save… | Glossary terms; "commit" is developer wording |
| `Ui_1fd20d849a` | Selected files move to the local quarantine first, so Undo & recovery can restore them. The confirm sheet still shows the exact plan. | Selected files move to the safe holding place first, so Undo & recovery can restore them. The confirmation still shows the exact plan. | Glossary terms |
| `Ui_2800eac163` | No quarantined files are waiting to be restored. | No files are waiting in the safe holding place. | Glossary: quarantine |
| `Ui_3017fb8df2` | Move eligible files to quarantine instead of deleting them | Move files you can restore to a safe holding place instead of deleting them | Glossary: quarantine |
| `Ui_71e2139f4f` | Keep a restorable copy (quarantine) | Keep a restorable copy (safe holding place) | Glossary: quarantine |
| `Ui_7e7f2140bb` | Restore this quarantined file | Restore this file from the safe holding place | Glossary: quarantine |
| `Ui_7f983c163b` | Quarantine | Safe holding place | Glossary: quarantine |
| `Ui_a3de582a7c` | Restore quarantined files | Restore files from the safe holding place | Glossary: quarantine |
| `Ui_ad798bd54f` | Try Smart Boost, quiet hours, quarantine, debloat, theme or commit. | Try Smart Boost, quiet hours, safe holding place, Windows extras, theme or save. | Glossary terms; "commit" is developer wording |
| `Ui_bba5250d5a` | Delete quarantined files | Delete files in the safe holding place | Glossary: quarantine; button is a verb |
| `Ui_cc2a839af6` | Quarantine instead of delete | Keep a restorable copy instead of deleting | Glossary: quarantine |
| `Ui_eb725d0485` | Restore refuses to overwrite: if the original path is occupied it does nothing. The quarantine lives in this app's own data folder and is not a backup. | Restore does not overwrite. If the original place is taken, it does nothing. The safe holding place is in this app's own data folder. It is not a backup. | Glossary: quarantine; short sentences |
| `Ui_62cf78f494` | FPM has no telemetry. Settings, logs and history stay in the folders above. Nothing is uploaded unless you choose to share a report yourself. | FPM sends no usage reports. Your settings, logs and history stay in the folders above. Nothing is uploaded unless you share a report yourself. | Glossary: telemetry |
| `Ui_3165cc8051` | Version, running state, supported cache and startup state come from this PC. Nothing is started, stopped or removed here. | Version, running state, supported temporary files and startup state come from this PC. Nothing is started, stopped or removed here. | Glossary: cache |
| `Ui_4e50c2b76d` | Clean cache | Clean temporary files | Glossary: cache; button is a verb |
| `Ui_543c9fb3c5` | Agent cache budget in gigabytes | Space for agent temporary files in gigabytes | Glossary: cache |
| `Ui_54ff4956bd` | Cache budget (GB) | Temporary files budget (GB) | Glossary: cache |
| `Ui_731765c6bd` | Cache: | Temporary files: | Glossary: cache |
| `Ui_b249e75275` | Cache & Temp Data: | Temporary files and data: | Glossary: cache |
| `Ui_35bf8ddb98` | Selection is turned into an ordered, OS-gated plan. Unsupported or protected tweaks are refused before elevation. | Selected changes become a plan checked against Windows rules. Unsupported or protected changes are refused before FPM asks for administrator permission. | Glossary: elevation; no "OS-gated" |
| `Ui_f15d975867` | Hardware sensors stay Off until the owner approves a driver-backed probe (D-043). ACPI zone readings remain available in Appearance without elevation, and FPM never labels one as a CPU temperature. | Hardware sensors stay Off until you approve a driver-backed probe (D-043). ACPI zone readings remain available in Appearance without administrator permission, and FPM never labels one as a CPU temperature. | Glossary: elevation; speak to the user |
| `Ui_439ec797a3` | Apply to this account, an offline profile hive, or the Default user hive. The helper loads only a typed profile target and always unloads it. | Apply to this account, an offline user profile, or the Default user profile. FPM loads only the selected profile and always unloads it. | Glossary: hive; no "helper"/"typed target" |
| `Ui_a7def814cb` | Local tools run on this PC; no upload is performed. | Local tools run on this PC. Nothing is uploaded. | No "perform"; short sentences |
| `Ui_2df6933170` | The helper requests the restore point; if Windows refuses, the report says so and the cleanup still follows the confirmed plan. | FPM asks for the restore point. If Windows refuses, the report says so, and the cleanup still follows the plan you confirmed. | No "helper"; short sentences |
| `Ui_ed676b76c5` | Every run is journaled under %LOCALAPPDATA%\FPM\debloat. | Every run is logged under %LOCALAPPDATA%\FPM\debloat. | No "journal" as a verb; the path stays |
| `Ui_0b24ded0a6` | It applies typed registry, service and optional-feature tweaks from the embedded Win11Debloat catalog. Medium and High risk tweaks can change Windows behavior and some need a restart. FPM previews every change, asks once before applying, journals the exact previous values, offers a System Restore point, and can undo the run. App removal is not enabled in this build. | It applies Windows settings, service and optional-feature changes from the built-in Win11Debloat catalog. Medium and High risk changes can change how Windows works, and some need a restart. FPM shows every change first, asks once before applying, saves the old values, offers a System Restore point and can undo the run. App removal is not enabled in this build. | No "typed"/"journal"; short sentences |

**Group A count: 30 changes.**

## Group B — the Debloat name (owner decision)

The glossary says “Debloat → Remove Windows extras”. These strings use the current page,
feature or action name. Renaming them changes the rail, page title, search text and audits.

| Key | Current English | Proposed English |
|---|---|---|
| `Debloat` | Debloat | Windows extras |
| `Page_debloat` (Rust shell) | Debloat | Windows extras |
| `A11y_Debloat_History` | Debloat history | Windows extras history |
| `A11y_Debloat_PlanRows` | Debloat plan lines | Windows extras plan lines |
| `A11y_Debloat_ReviewItems` | Debloat review notes | Windows extras review notes |
| `Ui_003fb8148f` | Debloat tweaks | Windows extras changes |
| `Ui_0278ee61fe` | Search debloat apps | Search apps to remove |
| `Ui_0b0fd665bb` | Shows the Debloat nav item between Apps and AI Tools, the Apps hub row and the palette entries. Journals and history stay readable in Restore when off. | Shows the Windows extras item between Apps and AI Tools, the Apps hub row and the palette entries. Logs and history stay readable in Restore when off. |
| `Ui_19f9c5c737` | Turn on Windows debloat | Turn on Windows extras removal |
| `Ui_25e87704ad` | Before you turn on Windows debloat | Before you turn on Windows extras removal |
| `Ui_3142fab7f0` | Debloat app filter | Windows extras app filter |
| `Ui_3d4ac5e1d0` | Debloat | Windows extras |
| `Ui_3da942ee53` | Debloat drift result | Windows extras change check result |
| `Ui_402bb377d8` | Windows Debloat | Windows extras |
| `Ui_4b15f48240` | Cancel Android debloat | Cancel Android extras removal |
| `Ui_505ee96bf1` | Debloat categories | Windows extras categories |
| `Ui_5fc06691b8` | Android debloat | Android extras removal |
| `Ui_63477f6b2c` | Debloat is turned off | Windows extras removal is off |
| `Ui_67f50ae53a` | Turn on Android debloat | Turn on Android extras removal |
| `Ui_6d961594a7` | Debloat preset | Windows extras preset |
| `Ui_6f522a7f0a` | Export debloat preset | Export Windows extras preset |
| `Ui_7511b7b8b8` | Cancel Windows debloat | Cancel Windows extras removal |
| `Ui_792a4fe938` | Windows debloat | Windows extras removal |
| `Ui_9fd012f836` | Before you turn on Android debloat | Before you turn on Android extras removal |
| `Ui_a582f4d4f7` | Check debloat drift | Check for Windows extras changes |
| `Ui_af1cc7ce53` | Review debloat changes | Review Windows extras changes |
| `Ui_af4d00457a` | Turn Windows or Android debloat on in Settings → Features. Existing debloat journals and history stay readable in Restore → Undo. | Turn Windows or Android extras removal on in Settings → Features. Existing logs and history stay readable in Restore → Undo. |
| `Ui_b4d6768cd0` | Undo debloat run | Undo Windows extras run |
| `Ui_bbfedee28e` | FPM is a local-first Windows PC manager: Boost, Health check, review-first cleanup, storage and memory insight, an optional desktop toolbar, Troubleshoot, and opt-in Windows and Android debloat. It is independent of Microsoft PC Manager and never edits its files, registry entries or startup task. | FPM is a local Windows PC manager: Boost, Health check, review-first cleanup, storage and memory insight, an optional desktop toolbar, Troubleshoot, and opt-in Windows and Android extras removal. It is independent of Microsoft PC Manager and never edits its files, Windows settings or startup task. |
| `Ui_c5cfdf298e` | Debloat modules | Windows extras modules |
| `Ui_c84ae9cbbc` | Optional debloat modules stay off and hidden until you enable them. The explainer shows what changes, the risks, how undo works and that FPM offers a restore point before applying. | Optional Windows extras modules stay off and hidden until you enable them. The explainer shows what changes, the risks, how undo works and that FPM offers a restore point before applying. |
| `Ui_d4763a07f3` | Debloat user target | Windows extras user target |
| `Ui_d77401413b` | Debloat app catalog | Windows extras app catalog |
| `Ui_d91a4b3405` | Shows the Android tab on the Debloat page. It still requires adb, a connected device and the device safety acknowledgement. | Shows the Android tab on the Windows extras page. It still requires adb, a connected device and the device safety acknowledgement. |
| `Ui_de4617cd6d` | Import debloat preset | Import Windows extras preset |

**Group B count: 35 changes.**

## Kept on purpose

- Product and licence names: **Win11Debloat**, **Universal Android Debloater**, **Microsoft PC
  Manager**, ADB, ACPI and the D-043 reference.
- Exact paths, tokens, registry paths and error codes: they are needed for support; FPM shows
  them under details or as fixed data.
- “Cancel” on actions that do not delete anything. A destructive action uses a clear verb
  (for example “Keep files” or “Delete files in the safe holding place”).
- “Unavailable”: it is plain and the screen always gives the reason.

## After approval

1. Applied Group A values in `data/i18n/en.json` and updated the tests that hold English copy.
2. Applied the 35 Group B names, including `data/i18n/shell/en.json`, `data/features/registry.json` and the affected Rust-shell UIA probes.
3. Re-checked the changed Urdu/draft strings for meaning; the old approved Urdu `Debloat` label was removed and replacement labels remain drafts, never approved.
4. Ran the full gates and all five shell probes, and updated `CHANGELOG.md`, `AGENT_STATE.md` and `docs/readiness/PROGRESS_LOG.md`.
