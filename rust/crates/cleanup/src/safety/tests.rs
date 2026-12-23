// SPDX-License-Identifier: GPL-3.0-or-later
//! Unit tests for `SafetyGuard` parity with the C# oracle (card V10-R2-01).

use super::*;
use crate::roots::SystemRoots;

const NPM_CACHE: &str = r"C:\Users\tester\AppData\Local\npm-cache";
const NPM_FILE: &str = r"C:\Users\tester\AppData\Local\npm-cache\_cacache\content-v2\sha512\abcd";

fn fixture_guard<W: Whitelist>(whitelist: W) -> SafetyGuard<W> {
    SafetyGuard::from_roots(&SystemRoots::fixture(), whitelist).expect("fixture roots load")
}

struct PrefixWhitelist {
    entries: Vec<String>,
}

impl Whitelist for PrefixWhitelist {
    fn is_whitelisted(&self, full_path: &str) -> bool {
        let candidate = full_path.to_lowercase();
        self.entries.iter().any(|entry| {
            let root = entry.trim_end_matches('\\');
            let prefix = if is_drive_root(root) {
                root.to_owned()
            } else {
                format!("{root}\\")
            };
            candidate.starts_with(&prefix.to_lowercase())
        })
    }
}

#[test]
fn empty_invalid_and_long_paths_use_exact_oracle_reasons() {
    let guard = fixture_guard(NoWhitelist);
    for blank in ["", "   ", "\t\r\n"] {
        let verdict = guard.evaluate(blank, &[NPM_CACHE]);
        assert!(!verdict.is_allowed());
        assert_eq!(verdict.reason(), REASON_EMPTY);
    }

    for invalid in [
        "C:\\Users\\tester\\npm-cache\\file.txt:stream",
        "C:\\Users\\tester\\npm-cache\\file.txt::$DATA",
        "\\\\server\\share\\npm-cache\\file",
        "\\\\?\\UNC\\server\\share\\npm-cache\\file",
        "\\\\?\\Volume{00000000-0000-0000-0000-000000000000}\\file",
        "C:\\Users\\tester\\PROGRA~1\\file",
        "C:\\Users\\tester\\npm-cache\\bad\0name",
        "C:\\Users\\tester\\npm-cache\\wild*card",
    ] {
        let verdict = guard.evaluate(invalid, &[NPM_CACHE]);
        assert!(!verdict.is_allowed(), "path {invalid}");
        assert_eq!(verdict.reason(), REASON_INVALID, "path {invalid}");
    }

    let too_long = format!("C:\\{}", "a".repeat(32_001));
    let verdict = guard.evaluate(&too_long, &[NPM_CACHE]);
    assert!(!verdict.is_allowed());
    assert_eq!(verdict.reason(), REASON_TOO_LONG);
}

#[test]
fn allows_clean_nested_path_inside_rule_root() {
    let guard = fixture_guard(NoWhitelist);
    let verdict = guard.evaluate(NPM_FILE, &[NPM_CACHE]);
    assert!(verdict.is_allowed());
    assert_eq!(verdict.reason(), "");
}

#[test]
fn refuses_paths_outside_rule_root() {
    let guard = fixture_guard(NoWhitelist);
    let verdict = guard.evaluate(r"C:\Windows\System32\kernel32.dll", &[NPM_CACHE]);
    assert!(!verdict.is_allowed());
    assert_eq!(verdict.reason(), REASON_OUTSIDE_ROOT);

    // A sibling prefix is not "under" the root.
    let sibling = guard.evaluate(
        r"C:\Users\tester\AppData\Local\npm-cache-old\item",
        &[NPM_CACHE],
    );
    assert!(!sibling.is_allowed());
    assert_eq!(sibling.reason(), REASON_OUTSIDE_ROOT);
}

#[test]
fn traversal_outside_root_is_refused_after_normalisation() {
    let guard = fixture_guard(NoWhitelist);
    let sneaky = r"C:\Users\tester\AppData\Local\npm-cache\..\..\..\Windows\System32\kernel32.dll";
    let verdict = guard.evaluate(sneaky, &[NPM_CACHE]);
    assert!(!verdict.is_allowed());
    assert_eq!(verdict.reason(), REASON_OUTSIDE_ROOT);
}

#[test]
fn credential_and_database_like_names_are_refused() {
    let guard = fixture_guard(NoWhitelist);
    for file in [
        r"C:\Users\tester\AppData\Local\npm-cache\auth-token.json",
        r"C:\Users\tester\AppData\Local\npm-cache\state.sqlite",
        r"C:\Users\tester\AppData\Local\npm-cache\login data\file",
        r"C:\Users\tester\AppData\Local\npm-cache\.git\config",
    ] {
        let verdict = guard.evaluate(file, &[NPM_CACHE]);
        assert!(!verdict.is_allowed(), "file {file}");
        assert_eq!(verdict.reason(), REASON_DENIED_NAME, "file {file}");
    }
}

#[test]
fn every_denied_segment_name_and_fragment_is_refused() {
    let guard = fixture_guard(NoWhitelist);
    for name in &guard.tables.denied_segment_names {
        let path = format!("{NPM_CACHE}\\{name}\\file");
        let verdict = guard.evaluate(&path, &[NPM_CACHE]);
        assert!(!verdict.is_allowed(), "segment {name}");
        assert_eq!(verdict.reason(), REASON_DENIED_NAME, "segment {name}");
    }
    for fragment in &guard.tables.denied_name_fragments {
        let path = format!("{NPM_CACHE}\\file{fragment}.txt");
        let verdict = guard.evaluate(&path, &[NPM_CACHE]);
        assert!(!verdict.is_allowed(), "fragment {fragment}");
        assert_eq!(verdict.reason(), REASON_DENIED_NAME, "fragment {fragment}");
    }
}

#[test]
fn whitelist_wins_even_inside_allowed_root_and_sees_canonical_path() {
    let guard = fixture_guard(PrefixWhitelist {
        entries: vec![NPM_CACHE.to_owned()],
    });
    // Forward slashes, `.` and a trailing space/dot resolve before the whitelist query.
    let input = "C:/Users/tester/AppData/Local/npm-cache/./auth-token. ";
    let verdict = guard.evaluate(input, &[NPM_CACHE]);
    assert!(!verdict.is_allowed());
    assert_eq!(verdict.reason(), REASON_WHITELIST);
}

#[test]
fn drive_root_and_windows_are_refused_but_named_trees_are_allowed() {
    let guard = fixture_guard(NoWhitelist);

    assert!(!guard.evaluate_root(r"C:\", &[r"C:\"]).is_allowed());
    assert!(
        !guard
            .evaluate_root(r"C:\Windows", &[r"C:\Windows"])
            .is_allowed()
    );
    assert_eq!(
        guard
            .evaluate_root(r"C:\Windows", &[r"C:\Windows"])
            .reason(),
        REASON_PROTECTED
    );
    assert!(
        guard
            .evaluate_root(r"C:\Windows\Temp", &[r"C:\Windows\Temp"])
            .is_allowed()
    );
    assert!(
        guard
            .evaluate_root(
                r"C:\Users\tester\AppData\Local\Microsoft\Edge\User Data",
                &[r"C:\Users\tester\AppData\Local\Microsoft\Edge\User Data"],
            )
            .is_allowed()
    );
}

#[test]
fn every_table_entry_matches_csharp_deny_and_named_target_behaviour() {
    let guard = fixture_guard(NoWhitelist);

    for exact in &guard.tables.denied_exact_paths {
        let verdict = guard.evaluate_root(exact, &[r"C:\"]);
        assert!(!verdict.is_allowed(), "exact {exact}");
        assert_eq!(verdict.reason(), REASON_PROTECTED, "exact {exact}");
    }
    for subtree in &guard.tables.denied_subtrees {
        let verdict = guard.evaluate_root(subtree, &[r"C:\"]);
        assert!(!verdict.is_allowed(), "subtree {subtree}");
        let expected = if guard.tables.has_denied_name(subtree) {
            REASON_DENIED_NAME
        } else {
            REASON_PROTECTED
        };
        assert_eq!(verdict.reason(), expected, "subtree {subtree}");
    }
    for target in &guard.tables.named_allowed_targets {
        let verdict = guard.evaluate_root(target, &[target]);
        assert!(
            verdict.is_allowed(),
            "named target {target}: {}",
            verdict.reason()
        );
    }
}

#[test]
fn rule_root_is_refused_as_deletion_target_but_accepted_for_enumeration() {
    let guard = fixture_guard(NoWhitelist);
    let deletion = guard.evaluate(NPM_CACHE, &[NPM_CACHE]);
    assert!(!deletion.is_allowed());
    assert_eq!(deletion.reason(), REASON_ROOT_ITSELF);

    let enumeration = guard.evaluate_root(NPM_CACHE, &[NPM_CACHE]);
    assert!(enumeration.is_allowed());
    assert_eq!(enumeration.reason(), "");
}

#[test]
fn apps_own_data_and_legacy_folders_are_refused() {
    let guard = fixture_guard(NoWhitelist);
    let current = r"C:\Users\tester\AppData\Local\FPM\quarantine\item.bin";
    let legacy = r"C:\Users\tester\AppData\Local\FarmanullahPCManager\cleanup_history.json";

    let current_verdict = guard.evaluate(current, &[r"C:\Users\tester\AppData\Local\FPM"]);
    assert!(!current_verdict.is_allowed());
    assert_eq!(current_verdict.reason(), REASON_PROTECTED);

    let legacy_verdict = guard.evaluate(
        legacy,
        &[r"C:\Users\tester\AppData\Local\FarmanullahPCManager"],
    );
    assert!(!legacy_verdict.is_allowed());
    assert_eq!(legacy_verdict.reason(), REASON_PROTECTED);
}

#[test]
fn path_length_uses_utf16_code_units() {
    let guard = fixture_guard(NoWhitelist);
    let path = format!("C:\\{}", "a".repeat(32_000));
    let verdict = guard.evaluate(&path, &[r"C:\"]);
    assert!(!verdict.is_allowed());
    assert_eq!(verdict.reason(), REASON_TOO_LONG);
}

#[cfg(windows)]
#[test]
fn parent_junction_is_refused() {
    use std::fs;
    use std::process::Command;

    let temp = tempfile::tempdir().expect("temp dir");
    let allowed = temp.path().join("allowed");
    let target = temp.path().join("outside");
    fs::create_dir_all(&allowed).expect("allowed dir");
    fs::create_dir_all(&target).expect("target dir");
    fs::write(target.join("item.txt"), b"x").expect("target file");
    fs::write(allowed.join("plain.txt"), b"x").expect("plain file");

    let link = allowed.join("junction");
    let output = Command::new("cmd")
        .args(["/C", "mklink", "/J"])
        .arg(&link)
        .arg(&target)
        .output()
        .expect("run mklink");
    assert!(
        output.status.success(),
        "mklink /J failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let guard = fixture_guard(NoWhitelist);
    let allowed_text = allowed.to_str().expect("utf-8 allowed path");
    let plain = guard.evaluate(
        allowed
            .join("plain.txt")
            .to_str()
            .expect("utf-8 plain path"),
        &[allowed_text],
    );
    assert!(plain.is_allowed(), "plain path refused: {}", plain.reason());

    let through_junction = guard.evaluate(
        link.join("item.txt").to_str().expect("utf-8 junction path"),
        &[allowed_text],
    );
    assert!(!through_junction.is_allowed());
    assert_eq!(through_junction.reason(), REASON_REPARSE);

    fs::remove_dir(&link).expect("remove junction");
}
