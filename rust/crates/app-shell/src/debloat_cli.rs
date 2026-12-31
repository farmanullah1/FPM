// SPDX-License-Identifier: GPL-3.0-or-later
//! Live `--debloat` CLI wrapper (card V10-R4-06): wires the real helper backend, local profile
//! resolver and settings feature gate into `debloat_cli_core::run_core`.

use std::io::Write;

use crate::debloat_cli_core::{CliDeps, run_core};
use crate::debloat_helper::HelperBackend;

/// Runs the `--debloat` CLI and returns the process exit code.
#[must_use]
pub fn run_live(args: &[String]) -> i32 {
    #[cfg(windows)]
    fpm_win::attach_parent_console();

    let settings = crate::shell::settings_store().load().settings;
    let enabled = settings.windows_debloat_enabled;
    let data_dir = crate::shell::data_dir();
    let (os_build, is_windows11) = crate::debloat_profiles::os_info();
    let backend = HelperBackend::live();
    let mut executor = backend.clone();
    let mut restore_point = backend;
    let mut resolve = |token: &str| crate::debloat_profiles::resolve_target(token);
    let deps = CliDeps {
        executor: &mut executor,
        restore_point: &mut restore_point,
        resolve_target: &mut resolve,
        data_dir: &data_dir,
        os_build,
        is_windows11,
    };
    let stdin = std::io::stdin();
    let mut input = stdin.lock();
    let stdout = std::io::stdout();
    let mut out = stdout.lock();
    let stderr = std::io::stderr();
    let mut err = stderr.lock();
    let cli_args = args.get(1..).unwrap_or(&[]);
    let code = match run_core(cli_args, enabled, deps, &mut out, &mut err, &mut input) {
        Ok(code) => code,
        Err(error) => {
            let _ = writeln!(err, "The debloat command could not write output: {error}");
            1
        }
    };
    let _ = out.flush();
    let _ = err.flush();
    code
}

#[cfg(test)]
mod tests {
    use super::*;
    use fpm_debloat_win::engine::{
        DebloatEngine, NullLogger, RestorePointResult, RestorePointService,
    };
    use fpm_debloat_win::journal::DebloatJournalStore;
    use fpm_debloat_win::model::{
        DebloatHelperOutcome, DebloatTarget, DebloatTargetKind, DebloatTargetResolution,
        DebloatTweak, RegistryValueState,
    };
    use std::io::Cursor;
    use std::path::PathBuf;

    struct FakeExecutor {
        detected: bool,
        apply_failure: Option<String>,
        reverts: usize,
    }

    impl fpm_debloat_win::engine::DebloatExecutor for FakeExecutor {
        fn detect(&mut self, _tweak: &DebloatTweak, _target: &str) -> DebloatHelperOutcome {
            DebloatHelperOutcome {
                success: true,
                detected: Some(self.detected),
                values: vec![RegistryValueState {
                    existed: true,
                    hive: "HKCU".to_owned(),
                    path: "Software\\Test".to_owned(),
                    name: "Value".to_owned(),
                    value_type: "DWord".to_owned(),
                    value: Some(serde_json::json!(0)),
                }],
                ..DebloatHelperOutcome::default()
            }
        }

        fn apply(&mut self, _tweak: &DebloatTweak, _target: &str) -> DebloatHelperOutcome {
            if let Some(message) = &self.apply_failure {
                DebloatHelperOutcome::failed(message.clone())
            } else {
                DebloatHelperOutcome {
                    success: true,
                    message: "applied".to_owned(),
                    ..DebloatHelperOutcome::default()
                }
            }
        }

        fn revert(
            &mut self,
            _tweak: &DebloatTweak,
            _before: &[RegistryValueState],
            _target: &str,
        ) -> DebloatHelperOutcome {
            self.reverts += 1;
            DebloatHelperOutcome {
                success: true,
                message: "reverted".to_owned(),
                ..DebloatHelperOutcome::default()
            }
        }
    }

    struct OkRestore;

    impl RestorePointService for OkRestore {
        fn create(&mut self) -> Result<RestorePointResult, String> {
            Ok(RestorePointResult {
                success: true,
                message: "ok".to_owned(),
            })
        }
    }

    fn current_target(token: &str) -> DebloatTargetResolution {
        if token == "current" || token.is_empty() {
            DebloatTargetResolution {
                target: Some(DebloatTarget {
                    token: "current".to_owned(),
                    kind: DebloatTargetKind::CurrentUser,
                    display_name: "This account".to_owned(),
                    mount_root: "HKCU".to_owned(),
                    needs_load: false,
                    hive_file: None,
                    warning: "Changes apply to your signed-in account.".to_owned(),
                }),
                message: String::new(),
            }
        } else {
            DebloatTargetResolution {
                target: None,
                message: format!(
                    "No local profile matches '{token}'. Refresh the profile list and try again."
                ),
            }
        }
    }

    fn temp_data_dir(name: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("fpm-r406-cli-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("temp dir");
        root
    }

    fn run(
        args: &[&str],
        enabled: bool,
        input: &str,
        fake: &mut FakeExecutor,
        restore: &mut OkRestore,
        dir: &PathBuf,
    ) -> (i32, String, String) {
        let args: Vec<String> = args.iter().map(|arg| (*arg).to_owned()).collect();
        let mut resolve = current_target;
        let deps = CliDeps {
            executor: fake,
            restore_point: restore,
            resolve_target: &mut resolve,
            data_dir: dir,
            os_build: 22631,
            is_windows11: true,
        };
        let mut out = Vec::new();
        let mut err = Vec::new();
        let mut reader = Cursor::new(input.as_bytes());
        let code = run_core(&args, enabled, deps, &mut out, &mut err, &mut reader).expect("run");
        (
            code,
            String::from_utf8(out).expect("utf8"),
            String::from_utf8(err).expect("utf8"),
        )
    }

    #[test]
    fn feature_off_cli_refuses_with_exit_three() {
        let dir = temp_data_dir("off");
        let mut fake = FakeExecutor {
            detected: false,
            apply_failure: None,
            reverts: 0,
        };
        let mut restore = OkRestore;
        let (code, out, err) = run(
            &[
                "--debloat",
                "--tweaks",
                "win11debloat.DisableStartRecommended",
                "--dry-run",
            ],
            false,
            "",
            &mut fake,
            &mut restore,
            &dir,
        );
        assert_eq!(code, 3);
        assert_eq!(out, "FPM debloat engine\n");
        assert_eq!(
            err,
            "Refused: Windows debloat is turned off in Settings → Features.\n"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn dry_run_reports_plan_and_refusals_without_elevation() {
        let dir = temp_data_dir("dry");
        let mut fake = FakeExecutor {
            detected: false,
            apply_failure: None,
            reverts: 0,
        };
        let mut restore = OkRestore;
        let args = [
            "--debloat",
            "--tweaks",
            "win11debloat.DisableStartRecommended",
            "--dry-run",
        ];
        let (code, out, err) = run(&args, true, "", &mut fake, &mut restore, &dir);
        assert_eq!(code, 0, "{out} {err}");
        assert!(out.contains("Target: This account\n"));
        assert!(out.contains("Plan: 1 selected, 1 ready, 0 skipped."));
        assert!(out.contains("win11debloat.DisableStartRecommended"));
        // unknown ids are tested separately below
        assert!(
            out.ends_with("Dry run: no elevation, no registry write, no journal or backup file.\n")
        );

        let (code, out, err) = run(
            &[
                "--debloat",
                "--tweaks",
                "win11debloat.DisableStartAllApps",
                "--dry-run",
            ],
            true,
            "",
            &mut fake,
            &mut restore,
            &dir,
        );
        assert_eq!(code, 4);
        assert!(
            out.contains("Plan: 1 selected, 0 ready, 1 skipped."),
            "out={out:?} err={err:?}"
        );
        assert!(out.contains("skipped: Needs build 26200 or newer."));
        assert!(
            out.contains("Dry run: no elevation, no registry write, no journal or backup file.")
        );
        assert_eq!(err, "");

        let (code, out, err) = run(
            &[
                "--debloat",
                "--tweaks",
                "win11debloat.DisableStartAllApps",
                "--silent",
                "--accept-risk",
            ],
            true,
            "",
            &mut fake,
            &mut restore,
            &dir,
        );
        assert_eq!(code, 4);
        assert!(out.contains("Nothing to apply."), "out={out:?} err={err:?}");
        assert_eq!(err, "");

        let (code, _, err) = run(
            &["--debloat", "--tweaks", "bad.one,bad.two", "--dry-run"],
            true,
            "",
            &mut fake,
            &mut restore,
            &dir,
        );
        assert_eq!(code, 2);
        assert_eq!(err, "Refused: unknown tweak id(s): bad.one, bad.two\n");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn prompt_decline_and_silent_apply_journal_and_undo() {
        let dir = temp_data_dir("apply");
        let mut fake = FakeExecutor {
            detected: false,
            apply_failure: None,
            reverts: 0,
        };
        let mut restore = OkRestore;
        let args = [
            "--debloat",
            "--tweaks",
            "win11debloat.DisableStartRecommended",
        ];
        let (code, out, err) = run(&args, true, "n\n", &mut fake, &mut restore, &dir);
        assert_eq!(code, 2);
        assert!(
            out.contains("Apply 1 tweak(s) to This account? [y/N] Cancelled; nothing was changed.")
        );
        assert_eq!(err, "");
        assert_eq!(fake.reverts, 0);

        let silent = [
            "--debloat",
            "--tweaks",
            "win11debloat.DisableStartRecommended",
            "--silent",
            "--accept-risk",
        ];
        let (code, out, err) = run(&silent, true, "", &mut fake, &mut restore, &dir);
        assert_eq!(code, 0, "{out} {err}");
        assert!(out.contains("  applied  Disable Start Recommended\n"));
        assert!(out.contains("Completed: 1 applied. Restore point: Skipped: low-risk plan.\n"));
        assert!(out.contains("Journal: "));

        let mut undo_executor = FakeExecutor {
            detected: false,
            apply_failure: None,
            reverts: 0,
        };
        let mut undo_restore = OkRestore;
        let journal = DebloatJournalStore::new(dir.join("debloat").join("journal"));
        let mut logger = NullLogger;
        let mut engine = DebloatEngine::new(
            &mut undo_executor,
            &mut undo_restore,
            &mut logger,
            journal,
            dir.join("debloat").join("backups"),
        );
        let undone = engine.undo();
        assert!(undone.success, "{}", undone.message);
        assert_eq!(undo_executor.reverts, 1);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn stopped_run_keeps_exit_codes_for_declined_permission() {
        let dir = temp_data_dir("stop");
        let mut fake = FakeExecutor {
            detected: false,
            apply_failure: None,
            reverts: 0,
        };
        let mut restore = OkRestore;
        let silent = [
            "--debloat",
            "--tweaks",
            "win11debloat.DisableStartRecommended",
            "--silent",
            "--accept-risk",
        ];
        fake.apply_failure = Some("Administrator permission was declined.".to_owned());
        let (code, _out, err) = run(&silent, true, "", &mut fake, &mut restore, &dir);
        assert_eq!(code, 1, "failed apply rolls back and exits 1");
        assert!(
            err.contains("Failed and partially rolled back"),
            "stderr was: {err}"
        );
        assert_eq!(fake.reverts, 0, "no entry was applied before the failure");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
