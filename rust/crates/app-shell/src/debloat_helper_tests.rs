// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests for the debloat helper backend seam (card V10-R4-06).

use crate::debloat_helper::{HelperBackend, HelperExchange, HelperExchangeError, next_request_id};
use fpm_debloat_win::engine::{DebloatEngine, DebloatExecutor, RestorePointService};
use fpm_debloat_win::journal::DebloatJournalStore;
use fpm_debloat_win::model::{DebloatTweak, RegistryValueState};
use fpm_helper::protocol::{HelperRequest, HelperResponse};
use serde_json::json;
use std::cell::RefCell;
use std::rc::Rc;

struct FakeExchange {
    responses: Vec<Result<HelperResponse, HelperExchangeError>>,
    requests: Vec<HelperRequest>,
}

impl FakeExchange {
    fn new(responses: Vec<Result<HelperResponse, HelperExchangeError>>) -> Self {
        Self {
            responses,
            requests: Vec::new(),
        }
    }
}

impl HelperExchange for FakeExchange {
    fn exchange(&mut self, request: &HelperRequest) -> Result<HelperResponse, HelperExchangeError> {
        self.requests.push(request.clone());
        self.responses.remove(0)
    }
}

#[test]
fn cancelled_exchange_maps_to_declined_outcome_and_restore_result() {
    let fake = FakeExchange::new(vec![
        Err(HelperExchangeError::Cancelled),
        Err(HelperExchangeError::Cancelled),
    ]);
    let shared: Rc<RefCell<dyn HelperExchange>> = Rc::new(RefCell::new(fake));
    let mut executor = HelperBackend::from_exchange(shared.clone());
    let mut restore = HelperBackend::from_exchange(shared);
    let tweak = DebloatTweak {
        id: "win11debloat.DisableStartRecommended".to_owned(),
        ..DebloatTweak::default()
    };
    let outcome = executor.detect(&tweak, "current");
    assert!(!outcome.success);
    assert!(outcome.cancelled);
    assert_eq!(outcome.message, "Administrator permission was declined.");
    let point = restore.create().expect("cancelled restore result");
    assert!(!point.success);
    assert_eq!(point.message, "Administrator permission was declined.");
}

#[test]
fn success_response_carries_values_and_restore_success() {
    let response = HelperResponse {
        success: true,
        request_id: String::new(),
        detected: Some(true),
        message: "ok".to_owned(),
        values: vec![RegistryValueState {
            hive: "HKCU".to_owned(),
            path: "Software\\Test".to_owned(),
            name: "Value".to_owned(),
            existed: true,
            value_type: "DWord".to_owned(),
            value: Some(json!(1)),
        }],
        ..HelperResponse::default()
    };
    let fake = FakeExchange::new(vec![
        Ok(HelperResponse {
            request_id: "echo".to_owned(),
            ..response.clone()
        }),
        Ok(HelperResponse {
            success: true,
            request_id: "echo".to_owned(),
            message: "Restore point created".to_owned(),
            ..HelperResponse::default()
        }),
    ]);
    let shared: Rc<RefCell<dyn HelperExchange>> = Rc::new(RefCell::new(fake));
    let mut executor = HelperBackend::from_exchange(shared.clone());
    let mut restore = HelperBackend::from_exchange(shared.clone());
    let tweak = DebloatTweak {
        id: "win11debloat.DisableStartRecommended".to_owned(),
        ..DebloatTweak::default()
    };
    let outcome = executor.detect(&tweak, "current");
    assert!(outcome.success);
    assert_eq!(outcome.detected, Some(true));
    assert_eq!(outcome.values.len(), 1);
    let point = restore.create().expect("restore result");
    assert!(point.success);
    assert_eq!(point.message, "Restore point created");
}

#[test]
fn engine_uses_helper_backend_for_apply_and_undo() {
    let detect = HelperResponse {
        success: true,
        request_id: "echo".to_owned(),
        detected: Some(false),
        values: vec![RegistryValueState {
            existed: true,
            hive: "HKCU".to_owned(),
            path: "Software\\Test".to_owned(),
            name: "Value".to_owned(),
            value_type: "DWord".to_owned(),
            value: Some(json!(0)),
        }],
        ..HelperResponse::default()
    };
    let apply = HelperResponse {
        success: true,
        request_id: "echo".to_owned(),
        message: "applied".to_owned(),
        ..HelperResponse::default()
    };
    let revert = HelperResponse {
        success: true,
        request_id: "echo".to_owned(),
        message: "reverted".to_owned(),
        ..HelperResponse::default()
    };
    let fake = FakeExchange::new(vec![Ok(detect), Ok(apply), Ok(revert)]);
    let shared: Rc<RefCell<dyn HelperExchange>> = Rc::new(RefCell::new(fake));
    let mut executor = HelperBackend::from_exchange(shared.clone());
    let mut restore = HelperBackend::from_exchange(shared.clone());
    let mut logger = fpm_debloat_win::engine::NullLogger;
    let root = std::env::temp_dir().join(format!("fpm-r406-{}", next_request_id()));
    let mut engine = DebloatEngine::new(
        &mut executor,
        &mut restore,
        &mut logger,
        DebloatJournalStore::new(root.join("journal")),
        root.join("backups"),
    );
    let record = engine.apply(
        &["win11debloat.DisableStartRecommended".to_owned()],
        22631,
        true,
        true,
        "current",
    );
    assert!(record.completed, "{}", record.failure_message);
    assert_eq!(record.entries.len(), 1);
    assert_eq!(record.restore_point_status, "Skipped: low-risk plan");
    let undone = engine.undo();
    assert!(undone.success, "{}", undone.message);
    let _ = std::fs::remove_dir_all(root);
}
