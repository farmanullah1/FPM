// SPDX-License-Identifier: GPL-3.0-or-later
//! Replays `fpm-debloat-win` engine golden vectors exported from the C# oracle (V10-R4-05).

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use fpm_debloat_win::engine::{
    DebloatEngine, DebloatExecutor, NullLogger, RestorePointResult, RestorePointService,
};
use fpm_debloat_win::journal::DebloatJournalStore;
use fpm_debloat_win::model::{DebloatHelperOutcome, DebloatTweak, RegistryValueState};
use fpm_golden::load_golden_dir;
use serde_json::{Value, json};

static ROOT_COUNTER: AtomicU64 = AtomicU64::new(1);

fn golden_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
        .join("contracts")
        .join("golden")
}

fn strings(value: &Value) -> Vec<String> {
    value
        .as_array()
        .expect("array")
        .iter()
        .map(|item| item.as_str().expect("string").to_owned())
        .collect()
}

fn outcome_from_json(value: &Value) -> DebloatHelperOutcome {
    let values: Vec<RegistryValueState> =
        serde_json::from_value(value["values"].clone()).unwrap_or_default();
    DebloatHelperOutcome {
        success: value["success"].as_bool().expect("success"),
        cancelled: value["cancelled"].as_bool().expect("cancelled"),
        rolled_back: value["rolledBack"].as_bool().expect("rolledBack"),
        detected: value["detected"].as_bool(),
        message: value["message"].as_str().expect("message").to_owned(),
        values,
        target_user: String::new(),
    }
}

fn outcome_map(value: &Value) -> HashMap<String, DebloatHelperOutcome> {
    value
        .as_object()
        .expect("outcome map")
        .iter()
        .map(|(key, item)| (key.clone(), outcome_from_json(item)))
        .collect()
}

struct ScriptExecutor {
    detect: HashMap<String, DebloatHelperOutcome>,
    apply: HashMap<String, DebloatHelperOutcome>,
    revert: HashMap<String, DebloatHelperOutcome>,
    detect_calls: Vec<String>,
    apply_calls: Vec<String>,
    revert_calls: Vec<(String, Vec<RegistryValueState>, String)>,
}

impl DebloatExecutor for ScriptExecutor {
    fn detect(&mut self, tweak: &DebloatTweak, _target_user: &str) -> DebloatHelperOutcome {
        self.detect_calls.push(tweak.id.clone());
        self.detect
            .get(&tweak.id)
            .cloned()
            .unwrap_or_else(|| panic!("no detect script for {}", tweak.id))
    }

    fn apply(&mut self, tweak: &DebloatTweak, _target_user: &str) -> DebloatHelperOutcome {
        self.apply_calls.push(tweak.id.clone());
        self.apply
            .get(&tweak.id)
            .cloned()
            .unwrap_or_else(|| panic!("no apply script for {}", tweak.id))
    }

    fn revert(
        &mut self,
        tweak: &DebloatTweak,
        before: &[RegistryValueState],
        target_user: &str,
    ) -> DebloatHelperOutcome {
        self.revert_calls
            .push((tweak.id.clone(), before.to_vec(), target_user.to_owned()));
        self.revert
            .get(&tweak.id)
            .cloned()
            .unwrap_or_else(|| panic!("no revert script for {}", tweak.id))
    }
}

struct ScriptRestorePoint {
    result: Option<DebloatHelperOutcome>,
    calls: usize,
}

impl RestorePointService for ScriptRestorePoint {
    fn create(&mut self) -> Result<RestorePointResult, String> {
        self.calls += 1;
        let result = self.result.as_ref().map_or_else(
            || RestorePointResult {
                success: false,
                message: "not scripted".to_owned(),
            },
            |value| RestorePointResult {
                success: value.success,
                message: value.message.clone(),
            },
        );
        Ok(result)
    }
}

fn record_node(record: &fpm_debloat_win::model::DebloatRunRecord) -> Value {
    let entries: Vec<Value> = record
        .entries
        .iter()
        .map(|entry| {
            json!({
                "tweakId": entry.tweak_id,
                "title": entry.title,
                "before": serde_json::to_value(&entry.before).expect("before json"),
            })
        })
        .collect();
    json!({
        "completed": record.completed,
        "rolledBack": record.rolled_back,
        "undone": record.undone,
        "failureMessage": record.failure_message,
        "restorePointStatus": record.restore_point_status,
        "targetUser": record.target_user,
        "requiresReboot": record.requires_reboot,
        "requiresExplorerRestart": record.requires_explorer_restart,
        "entries": entries,
        "backupPathEmpty": record.backup_path.is_empty(),
    })
}

fn outcome_node(outcome: &DebloatHelperOutcome, run_id: &str) -> Value {
    json!({
        "success": outcome.success,
        "cancelled": outcome.cancelled,
        "rolledBack": outcome.rolled_back,
        "message": outcome.message.replace(run_id, "<runId>"),
    })
}

#[test]
fn engine_vectors_match_oracle() {
    let files = load_golden_dir(golden_root()).expect("golden load");
    let mut tested = 0;
    for file in files {
        if file.component != "fpm-debloat-win" || !file.behaviour.starts_with("debloat-engine-") {
            continue;
        }
        let expected = &file.vectors[0].expected;
        for case in expected["cases"].as_array().expect("cases") {
            replay_case(case);
            tested += 1;
        }
    }
    assert_eq!(tested, 9, "all engine golden cases replay");
}

#[allow(clippy::too_many_lines)]
fn replay_case(case: &Value) {
    let name = case["name"].as_str().expect("name");
    let input = &case["input"];
    let expected = &case["expected"];
    let tweak_ids = strings(&input["tweakIds"]);
    let create_restore_point = input["createRestorePoint"]
        .as_bool()
        .expect("createRestorePoint");
    let target_user = input["targetUser"].as_str().expect("targetUser").to_owned();
    let undo = input["undo"].as_bool().expect("undo");
    let restore_point = input["restorePoint"]
        .as_object()
        .map(|_| outcome_from_json(&input["restorePoint"]));

    let mut executor = ScriptExecutor {
        detect: outcome_map(&input["script"]["detect"]),
        apply: outcome_map(&input["script"]["apply"]),
        revert: outcome_map(&input["script"]["revert"]),
        detect_calls: Vec::new(),
        apply_calls: Vec::new(),
        revert_calls: Vec::new(),
    };
    let mut restore = ScriptRestorePoint {
        result: restore_point,
        calls: 0,
    };
    let mut logger = NullLogger;
    let root = std::env::temp_dir().join(format!(
        "fpm-debloat-golden-{}-{}",
        std::process::id(),
        ROOT_COUNTER.fetch_add(1, Ordering::Relaxed)
    ));
    let journal = DebloatJournalStore::new(root.join("journal"));
    let backup_dir = root.join("backups");

    let returned;
    let undo_outcome;
    let undo_again;
    let latest_exists;
    let latest_after;
    {
        let mut engine = DebloatEngine::new(
            &mut executor,
            &mut restore,
            &mut logger,
            journal,
            &backup_dir,
        );
        returned = engine.apply(&tweak_ids, 22631, true, create_restore_point, &target_user);
        latest_exists = engine.latest_run().is_some();
        (undo_outcome, undo_again) = if undo {
            let first = engine.undo();
            let second = engine.undo();
            (Some(first), Some(second))
        } else {
            (None, None)
        };
        latest_after = engine.latest_run();
    }
    let backup_exists =
        !returned.backup_path.is_empty() && Path::new(&returned.backup_path).is_file();
    assert_eq!(
        record_node(&returned),
        expected["returned"],
        "{name}: returned record"
    );
    assert_eq!(
        latest_exists,
        expected["latestExists"].as_bool().expect("latestExists"),
        "{name}"
    );
    assert_eq!(
        backup_exists,
        expected["backupFileExists"]
            .as_bool()
            .expect("backupFileExists"),
        "{name}: backup"
    );
    assert_eq!(
        restore.calls,
        usize::try_from(
            expected["restorePointCalls"]
                .as_u64()
                .expect("restorePointCalls")
        )
        .expect("usize"),
        "{name}: restore point calls"
    );
    assert_eq!(
        executor.detect_calls,
        strings(&expected["detectCalls"]),
        "{name}: detect calls"
    );
    assert_eq!(
        executor.apply_calls,
        strings(&expected["applyCalls"]),
        "{name}: apply calls"
    );
    let revert_calls: Vec<Value> = executor
        .revert_calls
        .iter()
        .map(|(tweak_id, before, target)| {
            json!({
                "tweakId": tweak_id,
                "before": serde_json::to_value(before).expect("before json"),
                "targetUser": target,
            })
        })
        .collect();
    assert_eq!(
        Value::Array(revert_calls),
        expected["revertCalls"],
        "{name}: revert calls"
    );
    assert_eq!(
        undo_outcome
            .as_ref()
            .map_or(Value::Null, |o| outcome_node(o, &returned.run_id)),
        expected["undo"],
        "{name}: undo"
    );
    assert_eq!(
        undo_again
            .as_ref()
            .map_or(Value::Null, |o| outcome_node(o, &returned.run_id)),
        expected["undoAgain"],
        "{name}: undo again"
    );
    let actual_latest = latest_after.as_ref().map_or(Value::Null, record_node);
    assert_eq!(
        actual_latest, expected["latestAfterUndo"],
        "{name}: latest after undo"
    );
    let _ = fs::remove_dir_all(root);
}
