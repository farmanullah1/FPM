// SPDX-License-Identifier: GPL-3.0-or-later
//! Validation tests for `data/cleanup/rules.json` schema and cross-field rules.

use serde_json::{Value, json};

use crate::catalog::{RULES_JSON, RulesDocument};
use crate::validate::validate_document;

fn base_value() -> Value {
    serde_json::from_str(RULES_JSON).expect("embedded rules are JSON")
}

fn check(value: &Value) -> Result<(), String> {
    let document: RulesDocument =
        serde_json::from_value(value.clone()).expect("mutated document keeps its shape");
    validate_document(&document)
}

fn rule_index(value: &Value, id: &str) -> usize {
    value["rules"]
        .as_array()
        .expect("rules array")
        .iter()
        .position(|rule| rule["id"] == id)
        .expect("rule exists")
}

#[test]
fn embedded_document_is_valid() {
    let document: RulesDocument = serde_json::from_str(RULES_JSON).expect("embedded rules parse");
    assert_eq!(validate_document(&document), Ok(()));
}

#[test]
fn schema_version_and_unique_ids_are_enforced() {
    let mut value = base_value();
    value["schemaVersion"] = json!(2);
    assert!(
        check(&value)
            .expect_err("schema version")
            .contains("schemaVersion")
    );

    let mut value = base_value();
    let first = value["rules"][0]["id"].clone();
    value["rules"][1]["id"] = first;
    assert!(
        check(&value)
            .expect_err("duplicate id")
            .contains("duplicate rule id")
    );
}

#[test]
fn required_text_fields_ids_and_extensions_are_validated() {
    let mut value = base_value();
    value["rules"][0]["name"] = json!("  ");
    assert!(
        check(&value)
            .expect_err("empty name")
            .contains("empty name")
    );

    let mut value = base_value();
    value["rules"][0]["id"] = json!("Windows.Temp");
    assert!(
        check(&value)
            .expect_err("bad id")
            .contains("lowercase words")
    );

    let mut value = base_value();
    value["rules"][0]["extensions"] = json!([".tmp", "bad ext"]);
    assert!(
        check(&value)
            .expect_err("bad extension")
            .contains("invalid extension")
    );

    let mut value = base_value();
    value["rules"][0]["minimumAgeMinutes"] = json!(525_601);
    assert!(check(&value).expect_err("age cap").contains("525600"));

    let mut value = base_value();
    value["rules"][0]["processName"] = json!("bad process");
    assert!(
        check(&value)
            .expect_err("process name")
            .contains("invalid processName")
    );
}

#[test]
fn templates_must_use_supported_tokens_and_safe_segments() {
    for bad in [
        "C:\\Temp",
        "{UNKNOWN}\\Cache",
        "{WINDOWS}Temp",
        "{WINDOWS}\\Temp\\",
        "{TEMP}\\NuGetScratch",
        "{TEMP}Other",
        "{LOCAL_APPDATA}\\..\\Windows",
    ] {
        let mut value = base_value();
        let index = rule_index(&value, "windows.user-temp");
        value["rules"][index]["roots"] = json!([bad]);
        assert!(check(&value).is_err(), "template {bad} must be rejected");
    }

    let mut value = base_value();
    let index = rule_index(&value, "windows.user-temp");
    value["rules"][index]["roots"] = json!(["{TEMP}NuGetScratch", "{LOCAL_APPDATA}\\Cache"]);
    assert_eq!(check(&value), Ok(()));
}

#[test]
fn discovery_specific_requirements_are_enforced() {
    let mut value = base_value();
    let recycle = rule_index(&value, "windows.recycle-bin");
    value["rules"][recycle]["roots"] = json!(["{TEMP}"]);
    assert!(
        check(&value)
            .expect_err("recycle roots")
            .contains("recycleBin rule")
    );

    let mut value = base_value();
    let recycle = rule_index(&value, "windows.recycle-bin");
    value["rules"][recycle]["action"] = json!("DeleteContents");
    assert!(
        check(&value)
            .expect_err("recycle action")
            .contains("recycleBin rule")
    );

    let mut value = base_value();
    let npm = rule_index(&value, "dev.npm");
    value["rules"][npm]["confidence"] = json!("Verified");
    assert!(
        check(&value)
            .expect_err("derived confidence")
            .contains("derived at runtime")
    );

    let mut value = base_value();
    let npm = rule_index(&value, "dev.npm");
    value["rules"][npm]
        .as_object_mut()
        .expect("rule")
        .remove("marker");
    assert!(
        check(&value)
            .expect_err("missing marker")
            .contains("needs a marker")
    );

    let mut value = base_value();
    let npm = rule_index(&value, "dev.npm");
    value["rules"][npm]["marker"] = json!("..");
    assert!(
        check(&value)
            .expect_err("bad marker")
            .contains("not allowed")
    );

    let mut value = base_value();
    let temp = rule_index(&value, "windows.user-temp");
    value["rules"][temp]["marker"] = json!("_cacache");
    assert!(
        check(&value)
            .expect_err("static marker")
            .contains("only valid for existingRoots")
    );

    let mut value = base_value();
    let edge = rule_index(&value, "browser.edge");
    value["rules"][edge]["action"] = json!("EmptyRecycleBin");
    assert!(
        check(&value)
            .expect_err("browser action")
            .contains("DeleteContents")
    );
}

#[test]
fn shared_discovery_lists_are_validated() {
    let mut value = base_value();
    value["aiJunkFolders"] = json!([]);
    assert!(
        check(&value)
            .expect_err("empty folders")
            .contains("aiJunkFolders")
    );

    let mut value = base_value();
    value["chromiumCacheFolders"] = json!(["Cache", "cache"]);
    assert_eq!(check(&value), Ok(()), "duplicate check is case-sensitive");

    let mut value = base_value();
    value["chromiumCacheFolders"] = json!(["Cache", "Cache"]);
    assert!(
        check(&value)
            .expect_err("duplicate folder")
            .contains("duplicate entry")
    );

    let mut value = base_value();
    value["omnirushRoots"] = json!(["{UNKNOWN}\\Omnirush"]);
    assert!(
        check(&value)
            .expect_err("unknown root token")
            .contains("omnirushRoots")
    );

    let mut value = base_value();
    value["debugNote"] = json!(" ");
    assert!(
        check(&value)
            .expect_err("empty debug note")
            .contains("debugNote")
    );
}
