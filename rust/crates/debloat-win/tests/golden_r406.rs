// SPDX-License-Identifier: GPL-3.0-or-later
//! Replays the V10-R4-06 debloat view and CLI formatting golden vectors.

use std::path::{Path, PathBuf};

use fpm_debloat_win::catalog::load_embedded;
use fpm_debloat_win::cli_text::{self, CliResult};
use fpm_debloat_win::model::{
    DebloatJournalEntry, DebloatRunRecord, DebloatTarget, DebloatTargetKind, DebloatUserProfile,
};
use fpm_debloat_win::planner::plan;
use fpm_debloat_win::presets;
use fpm_debloat_win::view;
use fpm_golden::load_golden_dir;
use serde_json::Value;

fn golden_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../contracts/golden")
}

fn vector_expected(behaviour: &str) -> Value {
    let files = load_golden_dir(golden_root()).expect("golden load");
    let file = files
        .into_iter()
        .find(|file| file.component == "fpm-debloat-win" && file.behaviour == behaviour)
        .unwrap_or_else(|| panic!("missing golden behaviour {behaviour}"));
    file.vectors[0].expected.clone()
}

fn strings(value: &Value) -> Vec<String> {
    value
        .as_array()
        .expect("array")
        .iter()
        .map(|item| item.as_str().expect("string").to_owned())
        .collect()
}

fn profiles() -> Vec<DebloatUserProfile> {
    vec![
        DebloatUserProfile {
            name: "Alice".to_owned(),
            sid: "S-1-5-21-100-100".to_owned(),
            profile_path: r"C:\Users\Alice".to_owned(),
            is_loaded: false,
            is_current_user: true,
        },
        DebloatUserProfile {
            name: "Bob".to_owned(),
            sid: "S-1-5-21-100-200".to_owned(),
            profile_path: r"C:\Users\Bob".to_owned(),
            is_loaded: true,
            is_current_user: false,
        },
        DebloatUserProfile {
            name: "Carol".to_owned(),
            sid: "S-1-5-21-100-300".to_owned(),
            profile_path: r"C:\Users\Carol".to_owned(),
            is_loaded: false,
            is_current_user: false,
        },
    ]
}

fn assert_result(actual: &CliResult, expected: &Value, name: &str) {
    assert_eq!(
        strings(&expected["stdout"]),
        actual.stdout,
        "{name}: stdout"
    );
    assert_eq!(
        strings(&expected["stderr"]),
        actual.stderr,
        "{name}: stderr"
    );
    assert_eq!(
        expected["exitCode"].as_i64().expect("exitCode"),
        i64::from(actual.exit_code),
        "{name}: exitCode"
    );
    assert_eq!(
        expected["prompt"].as_str().map(str::to_owned),
        actual.prompt,
        "{name}: prompt"
    );
}

#[test]
#[allow(clippy::too_many_lines)]
fn view_and_cli_text_match_oracle() {
    let catalog = load_embedded().expect("catalog");
    let view_expected = vector_expected("debloat-view");

    let presets_expected = view_expected["presets"].as_array().expect("presets");
    let presets_actual = presets::all();
    assert_eq!(presets_expected.len(), presets_actual.len());
    for (expected, actual) in presets_expected.iter().zip(presets_actual) {
        assert_eq!(expected["id"].as_str(), Some(actual.id));
        assert_eq!(expected["name"].as_str(), Some(actual.name));
        assert_eq!(expected["description"].as_str(), Some(actual.description));
    }

    let options_expected = view_expected["targetOptions"].as_array().expect("targets");
    let options_actual = view::target_options(&profiles());
    assert_eq!(options_expected.len(), options_actual.len());
    for (expected, actual) in options_expected.iter().zip(&options_actual) {
        assert_eq!(expected["token"].as_str(), Some(actual.token.as_str()));
        assert_eq!(
            expected["displayName"].as_str(),
            Some(actual.display_name.as_str())
        );
        assert_eq!(expected["warning"].as_str(), Some(actual.warning.as_str()));
    }

    for entry in view_expected["targetLabels"].as_array().expect("labels") {
        let token = entry["token"].as_str().expect("token");
        assert_eq!(
            entry["label"].as_str(),
            Some(view::target_label(token).as_str())
        );
    }

    let first = catalog
        .tweaks
        .iter()
        .find(|tweak| tweak.id == "win11debloat.DisableStartRecommended")
        .expect("tweak");
    let row_expected = view_expected["tweakRows"].as_array().expect("tweakRows");
    assert_eq!(
        row_expected[0]["title"].as_str(),
        Some(first.title.as_str())
    );
    assert_eq!(
        row_expected[0]["iconKey"].as_str(),
        Some(view::icon_key(&first.category))
    );
    assert_eq!(
        row_expected[0]["riskText"].as_str(),
        Some(view::risk_text(&first.risk).as_str())
    );
    assert_eq!(
        row_expected[0]["impactText"].as_str(),
        Some(view::impact_text(&first.risk))
    );
    assert_eq!(
        row_expected[0]["stateText"].as_str(),
        Some(view::state_text(true, &first.risk, "").as_str())
    );
    assert_eq!(
        row_expected[0]["automationName"].as_str(),
        Some(view::automation_name(&first.title, &first.risk).as_str())
    );
    assert_eq!(
        row_expected[1]["stateText"].as_str(),
        Some(
            view::state_text(
                false,
                &first.risk,
                "Key deletion needs a typed key snapshot."
            )
            .as_str()
        )
    );

    let second = catalog
        .tweaks
        .iter()
        .find(|tweak| tweak.id == "win11debloat.CombineTaskbarAlways")
        .expect("second tweak");
    assert_eq!(
        view::review_lines(&[first, second]),
        strings(&view_expected["reviewItems"])
    );

    let ids = vec![
        "win11debloat.DisableStartRecommended".to_owned(),
        "win11debloat.CombineTaskbarAlways".to_owned(),
        "missing.id".to_owned(),
    ];
    let planned = plan(&catalog, &ids, 22631, true);
    let plan_expected = view_expected["planRows"].as_array().expect("planRows");
    let plan_actual = view::plan_rows(&planned);
    assert_eq!(plan_expected.len(), plan_actual.len());
    for (expected, actual) in plan_expected.iter().zip(&plan_actual) {
        assert_eq!(expected["title"].as_str(), Some(actual.title.as_str()));
        assert_eq!(
            expected["statusText"].as_str(),
            Some(actual.status_text.as_str())
        );
        assert_eq!(
            expected["riskText"].as_str(),
            Some(actual.risk_text.as_str())
        );
        assert_eq!(expected["isReady"].as_bool(), Some(actual.is_ready));
    }

    let app = catalog
        .apps
        .iter()
        .min_by(|left, right| left.title.cmp(&right.title))
        .expect("app");
    assert_eq!(
        view_expected["appRow"]["title"].as_str(),
        Some(app.title.as_str())
    );
    assert_eq!(
        view_expected["appRow"]["recommendation"].as_str(),
        Some(app.recommendation.as_str())
    );
    assert_eq!(
        view_expected["appRow"]["packagesText"].as_str(),
        Some(app.package_ids.join(", ").as_str())
    );
    assert_eq!(
        view_expected["appRow"]["removalText"].as_str(),
        Some(view::removal_label(&app.removal_method).as_str())
    );
    assert_eq!(
        view_expected["appsSummary"].as_str(),
        Some(view::apps_summary(&catalog).as_str())
    );

    let latest = DebloatRunRecord {
        schema_version: 1,
        run_id: "run-1".to_owned(),
        started_at_utc: "2026-12-30 01:02:03".to_owned(),
        completed: true,
        restore_point_status: "Created".to_owned(),
        target_user: "sid:S-1-5-21-100-200".to_owned(),
        entries: vec![DebloatJournalEntry {
            tweak_id: "win11debloat.DisableStartRecommended".to_owned(),
            title: "Disable Start Recommended".to_owned(),
            ..DebloatJournalEntry::default()
        }],
        ..DebloatRunRecord::default()
    };
    assert_eq!(
        view_expected["latestHistoryText"].as_str(),
        Some(view::latest_history_text(Some(&latest)).as_str())
    );
    assert_eq!(
        view_expected["noHistoryText"].as_str(),
        Some(view::latest_history_text(None).as_str())
    );
    assert!(view::history_can_undo(Some(&latest)));

    let cli_expected = vector_expected("debloat-cli-output");
    assert_eq!(
        cli_expected["product"].as_str(),
        Some(cli_text::PRODUCT_NAME)
    );
    assert_eq!(
        cli_expected["banner"].as_str(),
        Some(cli_text::banner(cli_text::PRODUCT_NAME).as_str())
    );
    assert_eq!(strings(&cli_expected["usage"]), cli_text::usage());
    assert_eq!(
        strings(&cli_expected["presetIds"]),
        presets::select(&catalog, "minimal")
    );
    let target = DebloatTarget {
        token: "current".to_owned(),
        kind: DebloatTargetKind::CurrentUser,
        display_name: cli_expected["target"]["displayName"]
            .as_str()
            .expect("displayName")
            .to_owned(),
        mount_root: "HKCU".to_owned(),
        needs_load: false,
        hive_file: None,
        warning: cli_expected["target"]["warning"]
            .as_str()
            .expect("warning")
            .to_owned(),
    };
    let confirm_plan = plan(&catalog, &presets::select(&catalog, "minimal"), 22631, true);
    let skipped_plan = plan(&catalog, &["missing.id".to_owned()], 22631, true);
    let journal = r"C:\Data\debloat\journal";

    assert_result(
        &cli_text::feature_off(cli_text::PRODUCT_NAME),
        &cli_expected["featureOff"],
        "featureOff",
    );
    assert_result(
        &cli_text::parse_refusal(cli_text::PRODUCT_NAME, "Unknown debloat option '--force'."),
        &cli_expected["parseRefusal"],
        "parseRefusal",
    );
    assert_result(
        &cli_text::apps_refusal(cli_text::PRODUCT_NAME),
        &cli_expected["appsRefusal"],
        "appsRefusal",
    );
    assert_result(
        &cli_text::target_refusal(
            cli_text::PRODUCT_NAME,
            "No local profile matches 'nobody'. Refresh the profile list and try again.",
        ),
        &cli_expected["targetRefusal"],
        "targetRefusal",
    );
    assert_result(
        &cli_text::unknown_tweaks(
            cli_text::PRODUCT_NAME,
            &["bad.one".to_owned(), "bad.two".to_owned()],
        ),
        &cli_expected["unknownTweaks"],
        "unknownTweaks",
    );
    assert_result(
        &cli_text::custom_needs_tweaks(cli_text::PRODUCT_NAME),
        &cli_expected["customNeedsTweaks"],
        "customNeedsTweaks",
    );
    assert_eq!(
        strings(&cli_expected["planLines"]),
        cli_text::plan_lines(&target, &confirm_plan)
    );
    assert_result(
        &cli_text::dry_run(cli_text::PRODUCT_NAME, &target, &confirm_plan),
        &cli_expected["dryRun"],
        "dryRun",
    );
    assert_result(
        &cli_text::nothing_to_apply(cli_text::PRODUCT_NAME, &target, &skipped_plan),
        &cli_expected["nothingToApply"],
        "nothingToApply",
    );
    assert_eq!(
        cli_expected["prompt"].as_str(),
        Some(
            cli_text::prompt(
                confirm_plan
                    .items
                    .iter()
                    .filter(|item| item.is_runnable())
                    .count(),
                &target.display_name,
            )
            .as_str()
        )
    );
    assert_result(
        &cli_text::declined(cli_text::PRODUCT_NAME, &target, &confirm_plan),
        &cli_expected["declined"],
        "declined",
    );
    assert_eq!(
        cli_expected["appliedLine"].as_str(),
        Some(cli_text::applied_line("Taskbar search").as_str())
    );
    assert_result(
        &cli_text::apply_completed(
            cli_text::PRODUCT_NAME,
            &target,
            &confirm_plan,
            &["Taskbar search".to_owned()],
            1,
            "Skipped: low-risk plan",
            journal,
        ),
        &cli_expected["completed"],
        "completed",
    );
    assert_result(
        &cli_text::apply_rolled_back(
            cli_text::PRODUCT_NAME,
            &target,
            &confirm_plan,
            &["Taskbar search".to_owned()],
            "boom",
            journal,
        ),
        &cli_expected["rolledBack"],
        "rolledBack",
    );
    assert_result(
        &cli_text::apply_stopped(
            cli_text::PRODUCT_NAME,
            &target,
            &confirm_plan,
            &[],
            "Administrator permission was declined before anything changed.",
        ),
        &cli_expected["stoppedDeclined"],
        "stoppedDeclined",
    );
    assert_result(
        &cli_text::apply_stopped(
            cli_text::PRODUCT_NAME,
            &target,
            &confirm_plan,
            &[],
            "Detection failed for 'X': boom",
        ),
        &cli_expected["stoppedFailed"],
        "stoppedFailed",
    );
}
