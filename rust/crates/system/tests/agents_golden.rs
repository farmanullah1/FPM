// SPDX-License-Identifier: GPL-3.0-or-later
//! Replays the Agents golden vector from C# (card V10-R3-08).

use std::path::{Path, PathBuf};

use fpm_golden::load_golden_dir;
use fpm_system::{
    AgentCategory, AgentDiscoveryResult, AgentFolderFootprint, AgentFootprintReport,
    AgentPortFootprint, AgentStartupFootprint, AiAgentInfo, RedactionRoots, SandboxMappedFolder,
    SandboxOptions, agent_catalog, agent_for_startup, build_markdown, build_sandbox_configuration,
    evaluate_sandbox, find_agent, footprint_summary, is_over_budget, matches_startup,
    parse_listening_ports, parse_utc_seconds, redact_path, summary_text,
};
use serde_json::Value;

fn golden_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
        .join("contracts")
        .join("golden")
}

fn expected() -> Value {
    let files = load_golden_dir(golden_root()).expect("golden load");
    let mut merged = serde_json::Map::new();
    let mut count = 0_usize;
    for file in files
        .into_iter()
        .filter(|file| file.component == "fpm-system" && file.behaviour.starts_with("agents-"))
    {
        count += 1;
        assert_eq!(file.vectors.len(), 1);
        if let Some(object) = file.vectors[0].expected.as_object() {
            for (key, value) in object {
                merged.insert(key.clone(), value.clone());
            }
        }
    }
    assert_eq!(count, 4, "agents golden files");
    Value::Object(merged)
}

fn text(value: &Value, key: &str) -> String {
    value
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

fn number(value: &Value, key: &str) -> i64 {
    value.get(key).and_then(Value::as_i64).unwrap_or_default()
}

fn string_list(value: &Value, key: &str) -> Vec<String> {
    value
        .get(key)
        .and_then(Value::as_array)
        .map_or_else(Vec::new, |items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
}

fn test_roots() -> RedactionRoots {
    RedactionRoots {
        user_profile: r"C:\Users\tester".to_owned(),
        local_app_data: r"C:\Users\tester\AppData\Local".to_owned(),
        roaming_app_data: r"C:\Users\tester\AppData\Roaming".to_owned(),
        program_files: r"C:\Program Files".to_owned(),
    }
}

#[test]
fn agents_catalog_startup_budget_and_policy_match_the_oracle() {
    let exp = expected();
    let catalog = agent_catalog();
    let expected_catalog = exp["catalog"].as_array().expect("catalog");
    assert_eq!(catalog.len(), expected_catalog.len());
    for (definition, want) in catalog.iter().zip(expected_catalog) {
        assert_eq!(text(want, "Id"), definition.id);
        assert_eq!(text(want, "Name"), definition.name);
        assert_eq!(text(want, "Category"), definition.category.as_str());
        assert_eq!(text(want, "CacheRuleId"), definition.cache_rule_id);
        assert_eq!(
            string_list(want, "ExecutablePaths"),
            definition.executable_paths
        );
        assert_eq!(string_list(want, "ProcessNames"), definition.process_names);
        assert_eq!(string_list(want, "DataRoots"), definition.data_roots);
        assert_eq!(string_list(want, "CacheRoots"), definition.cache_roots);
    }
    for case in exp["matchesStartup"].as_array().expect("matchesStartup") {
        let definition = find_agent(&text(case, "agentId")).expect("agent for matchesStartup case");
        let got = matches_startup(
            &definition,
            &text(case, "startupName"),
            &text(case, "startupCommand"),
        );
        assert_eq!(got, case["matches"].as_bool().unwrap_or(false));
        assert_eq!(got, case["expected"].as_bool().unwrap_or(false));
    }
    for case in exp["agentForStartup"].as_array().expect("agentForStartup") {
        let got = agent_for_startup(&text(case, "startupName"), &text(case, "startupCommand"))
            .map_or_else(String::new, |definition| definition.id);
        assert_eq!(got, text(case, "agentId"));
        assert_eq!(got, text(case, "expected"));
    }
    for case in exp["isOverBudget"].as_array().expect("isOverBudget") {
        let got = is_over_budget(number(case, "cacheBytes"), number(case, "budgetBytes"));
        assert_eq!(got, case["expected"].as_bool().unwrap_or(false));
    }
    for case in exp["sandboxPolicy"].as_array().expect("sandboxPolicy") {
        let got = evaluate_sandbox(
            &text(case, "edition"),
            case["sandboxExecutableExists"].as_bool().unwrap_or(false),
        );
        assert_eq!(got.state.as_str(), text(case, "state"));
        assert_eq!(
            got.is_available(),
            case["isAvailable"].as_bool().unwrap_or(false)
        );
        assert_eq!(got.status_text(), text(case, "statusText"));
        assert_eq!(got.reason, text(case, "reason"));
        assert_eq!(got.guidance, text(case, "guidance"));
    }
    let objects = &exp["agentForStartup"];
    assert_eq!(objects.as_array().map(Vec::len), Some(2));
}

#[test]
fn agents_sandbox_xml_and_redaction_match_the_oracle() {
    let exp = expected();
    for case in exp["buildSandboxConfiguration"]
        .as_array()
        .expect("buildSandboxConfiguration")
    {
        let options = &case["options"];
        let folders = options["folders"]
            .as_array()
            .map_or_else(Vec::new, |items| {
                items
                    .iter()
                    .map(|folder| SandboxMappedFolder {
                        host_folder: text(folder, "hostFolder"),
                        sandbox_folder: text(folder, "sandboxFolder"),
                        read_only: folder["readOnly"].as_bool().unwrap_or(false),
                    })
                    .collect()
            });
        let resolved = SandboxOptions {
            read_only_folders: options["readOnlyFolders"].as_bool().unwrap_or(true),
            networking: options["networking"].as_bool().unwrap_or(false),
            clipboard: options["clipboard"].as_bool().unwrap_or(false),
            video_gpu: options["videoGpu"].as_bool().unwrap_or(false),
            folders,
            launch_command: Some(text(options, "launchCommand")),
        };
        assert_eq!(
            build_sandbox_configuration(&resolved),
            text(case, "result"),
            "sandbox xml"
        );
    }
    let roots = test_roots();
    for case in exp["redactPath"].as_array().expect("redactPath") {
        assert_eq!(
            redact_path(&text(case, "path"), &roots),
            text(case, "redacted")
        );
    }
}

fn info_from(want: &Value) -> AiAgentInfo {
    AiAgentInfo {
        id: text(want, "id"),
        name: text(want, "name"),
        category: match text(want, "category").as_str() {
            "Ide" => AgentCategory::Ide,
            "DesktopAssistant" => AgentCategory::DesktopAssistant,
            "LocalModel" => AgentCategory::LocalModel,
            _ => AgentCategory::Agent,
        },
        is_installed: want["isInstalled"].as_bool().unwrap_or(false),
        executable_path: r"C:\Apps\Cursor.exe".to_owned(),
        version_text: text(want, "versionText"),
        is_running: want["isRunning"].as_bool().unwrap_or(false),
        process_count: u32::try_from(number(want, "processCount")).unwrap_or_default(),
        cache_bytes: number(want, "cacheBytes"),
        cache_rule_id: text(want, "cacheRuleId"),
        startup_count: u32::try_from(number(want, "startupCount")).unwrap_or_default(),
        data_root_count: 1,
    }
}

#[test]
fn agents_models_footprints_and_report_match_the_oracle() {
    let exp = expected();
    for want in exp["aiAgentInfo"].as_array().expect("aiAgentInfo") {
        let info = info_from(want);
        assert_eq!(info.category_text(), text(want, "categoryText"));
        assert_eq!(info.version_display(), text(want, "versionDisplay"));
        assert_eq!(info.running_text(), text(want, "runningText"));
        assert_eq!(info.cache_text(), text(want, "cacheText"));
        assert_eq!(info.startup_text(), text(want, "startupText"));
        assert_eq!(info.status_text(), text(want, "statusText"));
        assert_eq!(
            info.can_clean_cache(),
            want["canCleanCache"].as_bool().unwrap_or(false)
        );
    }
    for want in exp["agentStartupFootprint"]
        .as_array()
        .expect("agentStartupFootprint")
    {
        let row = AgentStartupFootprint {
            agent: text(want, "agent"),
            name: text(want, "name"),
            kind: text(want, "kind"),
            is_enabled: want["isEnabled"].as_bool().unwrap_or(false),
            source: text(want, "source"),
        };
        assert_eq!(row.display_text(), text(want, "displayText"));
    }
    let roots = test_roots();
    for want in exp["agentFolderFootprint"]
        .as_array()
        .expect("agentFolderFootprint")
    {
        let row = AgentFolderFootprint {
            agent: text(want, "agent"),
            path: text(want, "path"),
            bytes: number(want, "bytes"),
            is_cache: want["isCache"].as_bool().unwrap_or(false),
        };
        assert_eq!(row.size_text(), text(want, "sizeText"));
        assert_eq!(row.kind_text(), text(want, "kindText"));
        assert_eq!(row.redacted_path(&roots), text(want, "redactedPath"));
        assert_eq!(row.automation_name(&roots), text(want, "automationName"));
    }
    for want in exp["agentPortFootprint"]
        .as_array()
        .expect("agentPortFootprint")
    {
        let row = AgentPortFootprint {
            port: i32::try_from(number(want, "port")).unwrap_or_default(),
            protocol: text(want, "protocol"),
            process_name: text(want, "processName"),
            process_id: i32::try_from(number(want, "processId")).unwrap_or_default(),
        };
        assert_eq!(row.display_text(), text(want, "displayText"));
    }
    for want in exp["agentFootprintReport"]
        .as_array()
        .expect("agentFootprintReport")
    {
        let stamp = text(want, "measuredUtc");
        let report = AgentFootprintReport {
            measured_unix: parse_utc_seconds(&stamp),
            edition: text(want, "edition"),
            ..AgentFootprintReport::default()
        };
        assert_eq!(report.total_bytes(), number(want, "totalBytes"));
        assert_eq!(report.total_text(), text(want, "totalText"));
        assert_eq!(report.measured_text(), text(want, "measuredText"));
    }
}

#[test]
fn agents_discovery_texts_and_netstat_parser_match_the_oracle() {
    let exp = expected();
    for want in exp["agentDiscoveryResult"]
        .as_array()
        .expect("agentDiscoveryResult")
    {
        let installed = number(want, "installedCount");
        let running = number(want, "runningCount");
        let cache = number(want, "cacheBytes");
        let mut agents = Vec::new();
        for index in 0..installed {
            agents.push(AiAgentInfo {
                id: format!("agent-{index}"),
                name: format!("Agent {index}"),
                category: AgentCategory::Agent,
                is_installed: true,
                executable_path: String::new(),
                version_text: "Unavailable".to_owned(),
                is_running: index < running,
                process_count: u32::from(index < running),
                cache_bytes: if index == 0 { cache } else { 0 },
                cache_rule_id: String::new(),
                startup_count: 0,
                data_root_count: 0,
            });
        }
        let result = AgentDiscoveryResult {
            agents,
            footprint: AgentFootprintReport::default(),
            sandbox: None,
        };
        assert_eq!(
            i64::try_from(result.installed_count()).unwrap_or_default(),
            installed
        );
        assert_eq!(
            i64::try_from(result.running_count()).unwrap_or_default(),
            running
        );
        assert_eq!(result.cache_bytes(), cache);
    }
    let output = "  TCP    0.0.0.0:11434      0.0.0.0:0      LISTENING       1234\n  TCP    127.0.0.1:5173     0.0.0.0:0      ESTABLISHED     5678\n  TCP    [::]:8080            [::]:0         LISTENING       9999\n";
    let ports = parse_listening_ports(output);
    assert_eq!(ports.len(), 2);
    assert!(
        ports
            .iter()
            .any(|row| row.port == 11434 && row.process_id == 1234)
    );
    assert!(
        ports
            .iter()
            .any(|row| row.port == 8080 && row.process_id == 9999)
    );
    assert!(!ports.iter().any(|row| row.port == 5173));
    assert_eq!(
        summary_text(1, 0, 512 * 1024 * 1024),
        "1 installed · 0 running · 512 MB in supported caches"
    );
    assert_eq!(
        footprint_summary(1, 1, 1, 0, 1024),
        "1 startup item(s) · 1 folder(s) · 0 listening port(s) · 1 KB"
    );
    let report = AgentFootprintReport {
        measured_unix: parse_utc_seconds("2026-01-15T09:30:00Z"),
        edition: "Core".to_owned(),
        agents: vec![info_from(&exp["aiAgentInfo"][0])],
        folders: vec![AgentFolderFootprint {
            agent: "Cursor".to_owned(),
            path: r"C:\Users\tester\agent-config".to_owned(),
            bytes: 4096,
            is_cache: false,
        }],
        notes: vec!["No file contents were read.".to_owned()],
        ..AgentFootprintReport::default()
    };
    let markdown = build_markdown(&report, &evaluate_sandbox("Core", false), &test_roots());
    assert!(markdown.contains("Agent footprint report"));
    assert!(markdown.contains("%USERPROFILE%"));
    assert!(markdown.contains("never reads configuration files, tokens"));
    assert!(!markdown.contains("sk-live-secret"));
}
