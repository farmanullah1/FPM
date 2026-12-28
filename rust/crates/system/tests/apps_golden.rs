// SPDX-License-Identifier: GPL-3.0-or-later
//! Replays the C#-exported Apps card golden vectors (`fpm-system/apps-hub.json`,
//! `app-updates.json`, `deep-uninstall.json`, `appx.json`, `app-leftovers.json`,
//! `app-usage.json`) against the pure `fpm-system` logic (card V10-R3-10).

use std::path::Path;

use fpm_golden::load_golden_dir;
use fpm_system::{
    AppLeftoverItem, AppLeftoverKind, AppUpdateScanResult, AppxPackage, HUB_MAX_ROWS,
    HUB_SORT_OPTIONS, InstalledApp, InstalledAppSort, LIST_UPGRADES, ProcessInfo, STARTUP_FILTERS,
    STORE_URI, UsageStore, WINGET_NOT_FOUND, build_key, filter_and_sort_processes, format_day,
    install_location_text, installed_read_failed, installed_summary, is_rarely_used,
    last_used_text, parse_appx_packages, parse_install_date, parse_upgrade_output,
    rarely_used_reason, running_summary, sort_from_label, sort_installed_apps, store_summary,
    upgrade_args, version_text,
};
use serde_json::Value;

fn golden(behaviour: &str) -> Value {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
        .join("contracts")
        .join("golden");
    let files = load_golden_dir(root).expect("golden load");
    let file = files
        .into_iter()
        .find(|file| file.component == "fpm-system" && file.behaviour == behaviour)
        .unwrap_or_else(|| panic!("missing golden behaviour {behaviour}"));
    file.vectors.first().expect("vector").expected.clone()
}

fn text(value: &Value, key: &str) -> String {
    value[key]
        .as_str()
        .unwrap_or_else(|| panic!("{key}"))
        .to_owned()
}

fn strings(value: &Value) -> Vec<String> {
    value
        .as_array()
        .expect("array")
        .iter()
        .map(|item| item.as_str().expect("string").to_owned())
        .collect()
}

#[test]
fn apps_hub_golden_is_replayed() {
    let expected = golden("apps-hub");
    assert_eq!(
        HUB_MAX_ROWS as u64,
        expected["maxRows"].as_u64().expect("maxRows")
    );
    assert_eq!(HUB_SORT_OPTIONS.to_vec(), strings(&expected["sortOptions"]));
    assert_eq!(
        STARTUP_FILTERS.to_vec(),
        strings(&expected["startupFilters"])
    );
    assert_eq!(STORE_URI, text(&expected, "storeUri"));
    assert_eq!(running_summary(4), text(&expected, "runningSummary"));

    let apps: Vec<ProcessInfo> = [
        ("alpha", 2.5, 100_i64),
        ("Beta", 10.0, 300),
        ("gamma", 10.0, 300),
        ("delta", 0.5, 50),
    ]
    .iter()
    .map(|(name, cpu, memory)| ProcessInfo::new(1, (*name).to_owned(), *cpu, *memory, false, true))
    .collect();

    for case in expected["filterAndSort"].as_array().expect("cases") {
        let (search, sort) = match text(case, "case").as_str() {
            "memory" => (None, Some("Memory")),
            "cpu" => (None, Some("CPU")),
            "name" => (None, Some("Name")),
            "unknown-sort" => (None, Some("Other")),
            "search" => (Some("ET"), Some("Memory")),
            _ => (Some("   "), Some("Name")),
        };
        let got: Vec<String> = filter_and_sort_processes(&apps, search, sort)
            .into_iter()
            .map(|row| row.name)
            .collect();
        assert_eq!(got, strings(&case["names"]), "case {}", text(case, "case"));
    }
}

#[test]
fn app_updates_golden_is_replayed() {
    let expected = golden("app-updates");
    assert_eq!(LIST_UPGRADES.to_vec(), strings(&expected["listUpgrades"]));
    assert_eq!(
        upgrade_args("Vendor.App & Tool"),
        strings(&expected["upgradeArgs"])
    );
    for case in expected["parse"].as_array().expect("cases") {
        let input = match text(case, "case").as_str() {
            "table" => Some(
                "Name                                             Id                                 Version        Available       Source\r\n\
                 -------------------------------------------------------------------------------------------------------------------------\r\n\
                 Amazon Corretto JRE 8 (x86)                      Amazon.Corretto.8.JRE              1.8.0.492      1.8.0.514       winget\r\n\
                 Antigravity 2.33.0                               Google.Antigravity                 2.33.0         2.38.0          winget\r\n\
                 19 upgrades available.\r\n",
            ),
            "no-header" => Some("Installing package...\r\nSuccessfully installed\r\n"),
            "empty" => Some(""),
            "null" => None,
            _ => Some(
                "Name  Id  Version  Available  Source\r\n----- ---- ------- --------- ------\r\n\
                 No installed package found matching input criteria.\r\n",
            ),
        };
        let got = parse_upgrade_output(input);
        match case["updates"].as_array() {
            None => assert!(got.is_none(), "case {}", text(case, "case")),
            Some(rows) => {
                let got = got.unwrap_or_else(|| panic!("case {} parsed", text(case, "case")));
                assert_eq!(got.len(), rows.len());
                for (update, row) in got.iter().zip(rows) {
                    assert_eq!(update.name, text(row, "name"));
                    assert_eq!(update.id, text(row, "id"));
                    assert_eq!(update.installed_version, text(row, "installedVersion"));
                    assert_eq!(update.available_version, text(row, "availableVersion"));
                    assert_eq!(update.source, text(row, "source"));
                }
            }
        }
    }
    assert_eq!(
        AppUpdateScanResult::available(Vec::new()).message,
        text(&expected, "availableEmpty")
    );
    assert_eq!(
        AppUpdateScanResult::available(vec![
            fpm_system::AppUpdateInfo {
                name: "A".into(),
                id: "Vendor.A".into(),
                installed_version: "1.0".into(),
                available_version: "2.0".into(),
                source: "winget".into(),
            },
            fpm_system::AppUpdateInfo {
                name: "B".into(),
                id: "Vendor.B".into(),
                installed_version: "1.0".into(),
                available_version: "1.1".into(),
                source: "winget".into(),
            },
        ])
        .message,
        text(&expected, "availableTwo")
    );
    assert_eq!(
        AppUpdateScanResult::unavailable(WINGET_NOT_FOUND).message,
        text(&expected, "unavailable")
    );
}

fn installed(
    name: &str,
    version: &str,
    publisher: &str,
    location: &str,
    size: i64,
    date: Option<i64>,
) -> InstalledApp {
    InstalledApp {
        name: name.to_owned(),
        version: version.to_owned(),
        publisher: publisher.to_owned(),
        install_location: location.to_owned(),
        uninstall_command: String::new(),
        is_store_app: false,
        size_bytes: size,
        install_date: date,
        display_icon: String::new(),
    }
}

#[test]
fn deep_uninstall_golden_is_replayed() {
    let expected = golden("deep-uninstall");
    assert_eq!(
        fpm_system::UNINSTALL_SORT_OPTIONS.to_vec(),
        strings(&expected["sortOptions"])
    );
    let apps = vec![
        installed(
            "OldTool",
            "1.0",
            "Contoso",
            "C:\\Apps\\Old",
            500,
            parse_install_date(Some("20230501")),
        ),
        installed("ActiveEditor", "", "", "", 100, None),
        installed(
            "beta",
            "2.1",
            "Fabrikam",
            "C:\\Apps\\Beta",
            500,
            parse_install_date(Some("20240131")),
        ),
    ];
    let now = fpm_system::parse_usage_timestamp("2026-12-09T12:00:00Z").expect("now");
    let last_used = |app: &InstalledApp| -> Option<i64> {
        match app.name.as_str() {
            "ActiveEditor" => Some(now),
            "OldTool" => Some(now - 40 * 86_400),
            _ => None,
        }
    };
    let confirmations: [(&str, InstalledAppSort); 4] = [
        ("size", InstalledAppSort::Size),
        ("installDate", InstalledAppSort::InstallDate),
        ("lastUsed", InstalledAppSort::LastUsed),
        ("name", InstalledAppSort::Name),
    ];
    for (key, sort) in confirmations {
        let got: Vec<String> = sort_installed_apps(&apps, sort, &last_used)
            .into_iter()
            .map(|app| app.name)
            .collect();
        assert_eq!(got, strings(&expected["sort"][key]), "sort {key}");
    }
    assert_eq!(sort_from_label(Some("Size")), InstalledAppSort::Size);

    for case in expected["parseInstallDate"].as_array().expect("dates") {
        let input = case["input"].as_str().expect("input");
        let got = parse_install_date(Some(input)).map(format_day);
        assert_eq!(
            got,
            case["date"].as_str().map(str::to_owned),
            "date {input}"
        );
    }

    for row in expected["rows"].as_array().expect("rows") {
        let day = |days: i64| Some(now - days);
        let (app, seen, reason, tracker) = match text(row, "name").as_str() {
            "old" => (
                &apps[0],
                day(40 * 86_400),
                "Last observed 40 day(s) ago.",
                true,
            ),
            "active" => (&apps[1], Some(now), "   ", true),
            _ => (&apps[2], None, "", false),
        };
        assert_eq!(version_text(&app.version), text(row, "versionText"));
        assert_eq!(app.size_text(), text(row, "sizeText"));
        assert_eq!(app.install_date_text(), text(row, "installDateText"));
        assert_eq!(app.subtitle(), text(row, "subtitle"));
        assert_eq!(
            install_location_text(&app.install_location),
            text(row, "installLocation")
        );
        assert_eq!(last_used_text(seen, tracker), text(row, "lastUsedText"));
        assert_eq!(
            rarely_used_reason((!reason.is_empty()).then_some(reason)),
            text(row, "rarelyUsedReason")
        );
    }
    assert_eq!(
        installed_read_failed("boom"),
        "Could not read installed apps: boom"
    );
    assert_eq!(
        installed_summary(3, 2, false),
        "3 installed · showing 2 · last used unavailable"
    );
    assert_eq!(store_summary(4, 4), "4 Store/MSIX package(s) · showing 4");
}

#[test]
fn appx_golden_is_replayed() {
    let expected = golden("appx");
    let array = r#"[{"Name":"Contoso.Notes","PackageFullName":"Contoso.Notes_1.0_x64__abc","Version":"1.2.3","Publisher":"Contoso","InstallLocation":"C:\\Apps\\Notes","SignatureKind":"Store","IsFramework":false,"IsResourcePackage":false},
        {"Name":"Framework.X","PackageFullName":"Framework.X_1.0_x64__abc","Version":"1.0","Publisher":"Contoso","SignatureKind":"Store","IsFramework":true,"IsResourcePackage":false},
        {"Name":"Resource.Y","PackageFullName":"Resource.Y_1.0_x64__abc","Version":"1.0","Publisher":"Contoso","SignatureKind":"Store","IsFramework":false,"IsResourcePackage":true},
        {"Name":"System.Z","PackageFullName":"System.Z_1.0_x64__abc","Version":"1.0","Publisher":"Microsoft","SignatureKind":4,"IsFramework":false,"IsResourcePackage":false},
        {"Name":"Microsoft.MicrosoftPCManager","PackageFullName":"Microsoft.MicrosoftPCManager_1.0_x64__abc","Version":"1.0","Publisher":"Microsoft","SignatureKind":"Store","IsFramework":false,"IsResourcePackage":false},
        {"Name":"","PackageFullName":"","Version":"","Publisher":"","SignatureKind":"None","IsFramework":false,"IsResourcePackage":false},
        {"PackageFullName":"Only.Full_1.0_x64__abc","Version":"2.0","Publisher":"","SignatureKind":3,"IsFramework":false,"IsResourcePackage":false}]"#;
    for case in expected["parse"].as_array().expect("cases") {
        let input = match text(case, "case").as_str() {
            "array" => Some(array),
            "single-object" => Some(
                r#"{"Name":"Solo.App","PackageFullName":"Solo.App_1_x64__x","Version":"1.0","SignatureKind":"Store"}"#,
            ),
            "invalid" => Some("{not json"),
            _ => Some("   "),
        };
        let got: Vec<AppxPackage> = parse_appx_packages(input);
        let rows = case["packages"].as_array().expect("packages");
        assert_eq!(got.len(), rows.len(), "case {}", text(case, "case"));
        for (package, row) in got.iter().zip(rows) {
            assert_eq!(package.name, text(row, "name"));
            assert_eq!(package.package_full_name, text(row, "packageFullName"));
            assert_eq!(package.version, text(row, "version"));
            assert_eq!(package.publisher, text(row, "publisher"));
            assert_eq!(package.signature_kind, text(row, "signatureKind"));
            assert_eq!(package.subtitle(), text(row, "subtitle"));
            assert_eq!(
                package.can_uninstall(),
                row["canUninstall"].as_bool().expect("canUninstall")
            );
            assert_eq!(
                package.is_system(),
                row["isSystem"].as_bool().expect("isSystem")
            );
            assert_eq!(
                package.is_microsoft_pc_manager(),
                row["isMicrosoftPcManager"]
                    .as_bool()
                    .expect("isMicrosoftPcManager")
            );
        }
    }
}

#[test]
fn app_leftovers_golden_is_replayed() {
    let expected = golden("app-leftovers");
    let kinds = [
        AppLeftoverKind::Directory,
        AppLeftoverKind::RegistryKey,
        AppLeftoverKind::File,
    ];
    let got: Vec<&str> = kinds.iter().map(|kind| kind.kind_text()).collect();
    assert_eq!(
        got,
        strings(&expected["kindText"])
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>()
    );
    let rows = expected["items"].as_array().expect("items");
    let specs = [
        ("dir", kinds[0], true, "-", "Safe"),
        ("key", kinds[1], true, "0 value(s), 0 subkey(s)", "Safe"),
        ("file", kinds[2], false, "-", "Refused"),
    ];
    for (row, (name, kind, safe, size, reason)) in rows.iter().zip(specs) {
        let item = AppLeftoverItem::new(name, "x", kind, 0, size, safe, reason);
        assert_eq!(item.kind_text(), text(row, "kindText"));
        assert_eq!(
            item.is_safe_to_remove,
            row["isSafeToRemove"].as_bool().expect("safe")
        );
        assert_eq!(
            item.is_selected,
            row["isSelected"].as_bool().expect("selected")
        );
        assert_eq!(item.formatted_size, text(row, "formattedSize"));
        assert_eq!(item.safety_reason, text(row, "safetyReason"));
    }
    assert_eq!(
        fpm_system::NOTHING_SELECTED,
        expected["cleanEmpty"]["message"]
            .as_str()
            .expect("cleanEmpty")
    );
    assert_eq!(
        fpm_system::NO_KEYS_SUPPLIED,
        expected["exportNone"]["message"]
            .as_str()
            .expect("exportNone")
    );
    assert_eq!(
        fpm_system::NO_BACKUP_FOLDER,
        expected["exportNoFolder"]["message"]
            .as_str()
            .expect("exportNoFolder")
    );
}

#[test]
fn app_usage_golden_is_replayed() {
    let expected = golden("app-usage");
    let mut code = installed("Visual Studio Code", "", "", "C:\\Apps\\VSCode", 0, None);
    code.display_icon = "C:\\Apps\\VSCode\\Code.exe,0".to_owned();
    let unseen = installed("RarelyOpenedTool", "", "", "C:\\Apps\\Rare", 0, None);
    let keys = expected["buildKey"].as_array().expect("keys");
    assert_eq!(
        build_key(&text(&keys[0], "name"), &text(&keys[0], "location")),
        text(&keys[0], "key")
    );
    assert_eq!(
        build_key("RarelyOpenedTool", &unseen.install_location),
        text(&keys[1], "key")
    );

    let now = fpm_system::parse_usage_timestamp("2026-12-09T12:00:00Z").expect("now");
    let started = fpm_system::parse_usage_timestamp("2026-11-01T00:00:00Z").expect("started");
    let mut store = UsageStore {
        tracking_started_utc: started,
        last_seen_utc_by_key: std::collections::BTreeMap::new(),
    };
    store
        .last_seen_utc_by_key
        .insert(build_key(&code.name, &code.install_location), now);
    for case in expected["verdicts"].as_array().expect("verdicts") {
        let (app, at) = match text(case, "case").as_str() {
            "recent" => (&code, now + 5 * 86_400),
            "stale" => (&code, now + 31 * 86_400),
            "unseen-early" => (&unseen, now + 5 * 86_400),
            _ => (&unseen, now + 36 * 86_400),
        };
        let (rarely, reason) = is_rarely_used(&store, app, at);
        assert_eq!(rarely, case["rarely"].as_bool().expect("rarely"));
        assert_eq!(reason, text(case, "reason"));
    }
    let mut fresh = UsageStore {
        tracking_started_utc: now,
        last_seen_utc_by_key: std::collections::BTreeMap::new(),
    };
    let changed = fpm_system::record_observed_running(
        &mut fresh,
        &[code.clone(), unseen.clone()],
        &["Code".to_owned()],
        now,
    );
    assert!(changed);
    assert_eq!(fpm_system::last_used(&fresh, &code), Some(now));
    assert_eq!(fpm_system::last_used(&fresh, &unseen), None);
}
