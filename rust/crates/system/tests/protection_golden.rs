// SPDX-License-Identifier: GPL-3.0-or-later
//! Replays the `protection` golden vector exported from the C# oracle (L31, L36).

use std::path::{Path, PathBuf};

use fpm_golden::load_golden_dir;
use fpm_system::{
    DefenderStatus, UpdateStatus, friendly_browser_name, parse_hosts_domains, protection_banner,
    validate_speed_endpoint,
};
use serde_json::{Value, json};

fn golden_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
        .join("contracts")
        .join("golden")
}

fn vector(behaviour: &str) -> (Value, Value) {
    let file = load_golden_dir(golden_root())
        .expect("golden load")
        .into_iter()
        .find(|file| file.component == "fpm-system" && file.behaviour == behaviour)
        .unwrap_or_else(|| panic!("{behaviour} golden file"));
    assert_eq!(file.vectors.len(), 1);
    (
        file.vectors[0].input.clone(),
        file.vectors[0].expected.clone(),
    )
}

fn defender_status(name: &str) -> DefenderStatus {
    match name {
        "healthy" | "updateStopped" | "updatePending" => {
            DefenderStatus::from_provider(true, true, "1.415.232.0")
        }
        "defenderOff" | "bothUnhealthy" => DefenderStatus::from_provider(true, false, "Up to date"),
        other => panic!("unknown defender case {other}"),
    }
}

fn update_status(name: &str) -> UpdateStatus {
    match name {
        "healthy" | "defenderOff" => UpdateStatus::new(true, false),
        "updateStopped" | "bothUnhealthy" => UpdateStatus::new(false, false),
        "updatePending" => UpdateStatus::new(true, true),
        other => panic!("unknown update case {other}"),
    }
}

fn browser_name(case_name: &str) -> &'static str {
    match case_name {
        "healthy" => "Microsoft Edge",
        "defenderOff" => "Google Chrome",
        "updateStopped" => "Mozilla Firefox",
        "updatePending" => "",
        _ => "Not configured",
    }
}

#[test]
fn protection_vector_matches_the_oracle() {
    let (input, expected) = vector("protection");

    let hosts_inputs = input["hostsInputs"].as_array().expect("hostsInputs");
    let hosts_expected = expected["hosts"].as_array().expect("hosts");
    assert_eq!(hosts_inputs.len(), hosts_expected.len());
    for (given, want) in hosts_inputs.iter().zip(hosts_expected) {
        let text = given.as_str().expect("host input");
        let actual = match parse_hosts_domains(text) {
            Ok(domains) => json!({ "ok": true, "domains": domains, "error": "" }),
            Err(error) => json!({ "ok": false, "domains": [], "error": error }),
        };
        assert_eq!(&actual, want, "hosts input {text:?}");
    }

    let endpoints = input["endpoints"].as_array().expect("endpoints");
    let speed_expected = expected["speedEndpoints"]
        .as_array()
        .expect("speedEndpoints");
    assert_eq!(endpoints.len(), speed_expected.len());
    for (given, want) in endpoints.iter().zip(speed_expected) {
        let text = given.as_str().expect("endpoint");
        let actual = match validate_speed_endpoint(text) {
            Ok(uri) => json!({ "ok": true, "uri": uri, "error": "" }),
            Err(error) => json!({ "ok": false, "uri": "", "error": error }),
        };
        assert_eq!(&actual, want, "endpoint {text:?}");
    }

    let cases = input["bannerCases"].as_array().expect("bannerCases");
    let banners = expected["banners"].as_array().expect("banners");
    assert_eq!(cases.len(), banners.len());
    for (case, want) in cases.iter().zip(banners) {
        let name = case.as_str().expect("case name");
        let defender = defender_status(name);
        let update = update_status(name);
        let banner = protection_banner(&defender, &update);
        let browser = browser_name(name);
        let actual = json!({
            "name": name,
            "bannerHealthy": banner.healthy,
            "bannerTitle": banner.title,
            "bannerDetail": banner.detail,
            "bannerActionText": banner.action_text,
            "defenderDetail": defender.detail(),
            "updateDetail": update.status_text,
            "browserName": if browser.trim().is_empty() { "Not detected".to_owned() } else { browser.to_owned() },
        });
        assert_eq!(&actual, want, "banner case {name}");
    }

    assert_eq!(
        friendly_browser_name("MSEdgeHTM", "msedge.exe"),
        "Microsoft Edge"
    );
    assert_eq!(
        friendly_browser_name("ChromeHTML", "chrome.exe"),
        "Google Chrome"
    );
    assert_eq!(friendly_browser_name("", ""), "Not detected");
}
