// SPDX-License-Identifier: GPL-3.0-or-later
//! Unit tests for identity, paths, redaction, hosts content and errors (card V10-R1-01).

use std::error::Error;
use std::io;
use std::path::{Path, PathBuf};

use fpm_core::{
    AppInfo, AppPaths, AuthorInfo, CoreError, DevInstanceOptions, HostsDomainValidator,
    HostsFileContent, RedactionContext, ThemeOption, normalize_path, redact_path, redact_text,
};

#[test]
fn app_info_exposes_the_canonical_identity_and_protected_processes() {
    assert_eq!(AppInfo::PRODUCT_NAME, "FPM");
    assert_eq!(AppInfo::product_name(false), "FPM");
    assert_eq!(AppInfo::product_name(true), "FPM DEV");
    assert_eq!(AppInfo::APP_USER_MODEL_ID, "FPM.Desktop.8A4F2C1E");
    assert_eq!(AppInfo::app_user_model_id(true), "FPM.Dev.Desktop.8A4F2C1E");
    assert_eq!(
        AppInfo::SINGLE_INSTANCE_MUTEX_NAME,
        "Global\\FPM_SingleInstance_8A4F2C1E"
    );
    assert_eq!(
        AppInfo::single_instance_mutex_name(true),
        "FPM_SingleInstance_DEV_8A4F2C1E"
    );
    assert_eq!(AppInfo::DATA_FOLDER_NAME, "FPM");
    assert_eq!(AppInfo::RUN_VALUE_NAME, "FPM");
    assert_eq!(AppInfo::REGISTRY_ROOT_KEY, "Software\\FPM");
    assert_eq!(AppInfo::PROTECTED_PROCESS_NAMES.len(), 23);

    for protected in [
        "FPM",
        "FPM.Helper",
        "FPM.Custom",
        "fpm",
        "MSPCManager",
        "mspcmanagerExtra",
        "explorer",
        "services",
    ] {
        assert!(
            AppInfo::is_protected_process_name(Some(protected)),
            "{protected} must be protected"
        );
    }
    for allowed in ["notepad", "", "   "] {
        assert!(
            !AppInfo::is_protected_process_name(Some(allowed)),
            "{allowed:?} must not be protected"
        );
    }
    assert!(!AppInfo::is_protected_process_name(None));
}

#[test]
fn author_info_exposes_the_owner_email_and_visibility_rule() {
    assert_eq!(AuthorInfo::NAME, "Farmanullah A.");
    assert_eq!(
        AuthorInfo::REPOSITORY,
        "https://github.com/farmanullah1/FPM"
    );
    assert_eq!(AuthorInfo::EMAIL, Some("farmanullahansari999@gmail.com"));
    assert!(AuthorInfo::is_email_visible(AuthorInfo::EMAIL));
    assert!(!AuthorInfo::is_email_visible(None));
    assert!(!AuthorInfo::is_email_visible(Some("")));
    assert!(!AuthorInfo::is_email_visible(Some("   ")));
    assert!(AuthorInfo::is_email_visible(Some("owner@example.com")));
}

#[test]
fn dev_instance_parsing_matches_the_csharp_oracle() {
    let root = Path::new("C:\\Users\\owner\\AppData\\Local\\FPM");
    let production = DevInstanceOptions::parse(&[], root);
    assert!(!production.is_dev);
    assert_eq!(production.data_root, root);
    assert_eq!(production.mutex_name, AppInfo::SINGLE_INSTANCE_MUTEX_NAME);
    assert_eq!(production.pipe_suffix, "");
    assert_eq!(production.product_name, "FPM");
    assert_eq!(production.theme_override, None);

    let dev_args = vec!["--DEV".to_owned()];
    let dev = DevInstanceOptions::parse(&dev_args, root);
    assert!(dev.is_dev);
    assert_eq!(
        dev.data_root,
        PathBuf::from("C:\\Users\\owner\\AppData\\Local\\FPM-dev")
    );
    assert_eq!(dev.mutex_name, "FPM_SingleInstance_DEV_8A4F2C1E");
    assert_eq!(dev.pipe_suffix, ".Dev");
    assert_eq!(dev.app_user_model_id, "FPM.Dev.Desktop.8A4F2C1E");
    assert_eq!(dev.product_name, "FPM DEV");

    let trailing = DevInstanceOptions::parse(&dev_args, Path::new("C:\\FPM\\"));
    assert_eq!(trailing.data_root, PathBuf::from("C:\\FPM-dev"));

    let light = DevInstanceOptions::parse(
        &["--dev".to_owned(), "--theme".to_owned(), "LIGHT".to_owned()],
        root,
    );
    assert_eq!(light.theme_override, Some(ThemeOption::Light));
    let dark = DevInstanceOptions::parse(
        &["--dev".to_owned(), "--theme".to_owned(), "dark".to_owned()],
        root,
    );
    assert_eq!(dark.theme_override, Some(ThemeOption::Dark));
    let unknown = DevInstanceOptions::parse(
        &["--dev".to_owned(), "--theme".to_owned(), "sepia".to_owned()],
        root,
    );
    assert_eq!(unknown.theme_override, None);
    let ignored_theme = DevInstanceOptions::parse(&["--theme".to_owned(), "dark".to_owned()], root);
    assert!(!ignored_theme.is_dev);
    assert_eq!(ignored_theme.theme_override, None);
    let trailing_switch =
        DevInstanceOptions::parse(&["--dev".to_owned(), "--theme".to_owned()], root);
    assert_eq!(trailing_switch.theme_override, None);
}

#[test]
fn app_paths_build_settings_and_log_paths_from_one_root() {
    let paths = AppPaths::new("C:\\Users\\alice\\AppData\\Local\\FPM");
    assert_eq!(
        paths.root(),
        Path::new("C:\\Users\\alice\\AppData\\Local\\FPM")
    );
    assert_eq!(
        paths.settings_file(),
        PathBuf::from("C:\\Users\\alice\\AppData\\Local\\FPM\\settings.json")
    );
    assert_eq!(
        paths.log_folder(),
        PathBuf::from("C:\\Users\\alice\\AppData\\Local\\FPM\\logs")
    );
}

#[test]
fn normalize_path_handles_separators_dot_segments_and_long_paths() {
    let cases = [
        (
            "C:\\Users\\Alice\\..\\Bob\\.\\file.txt",
            "C:\\Users\\Bob\\file.txt",
        ),
        ("C:\\", "C:\\"),
        ("\\\\?\\C:\\very\\long\\path", "\\\\?\\C:\\very\\long\\path"),
        (
            "\\\\?\\UNC\\server\\share\\dir",
            "\\\\?\\UNC\\server\\share\\dir",
        ),
        ("//server/share/dir/", "\\\\server\\share\\dir"),
        ("a/./b/../c", "a\\c"),
        ("../../a/b", "..\\..\\a\\b"),
        ("", ""),
    ];
    for (input, expected) in cases {
        assert_eq!(
            normalize_path(Path::new(input)),
            PathBuf::from(expected),
            "input {input:?}"
        );
    }
}

#[test]
fn redaction_replaces_known_prefixes_and_user_folders() {
    let context = RedactionContext::new(
        "C:\\Users\\alice",
        "D:\\LocalData",
        "D:\\Roaming",
        "D:\\Program Files",
    );
    assert_eq!(
        redact_path("C:\\Users\\alice\\Documents\\a.txt", &context),
        "%USERPROFILE%\\Documents\\a.txt"
    );
    assert_eq!(
        redact_path("c:\\users\\ALICE\\Documents\\a.txt", &context),
        "%USERPROFILE%\\Documents\\a.txt"
    );
    assert_eq!(
        redact_path("D:\\LocalData\\FPM", &context),
        "%LOCALAPPDATA%\\FPM"
    );
    assert_eq!(redact_path("D:\\Roaming\\FPM", &context), "%APPDATA%\\FPM");
    assert_eq!(
        redact_path("D:\\Program Files\\FPM", &context),
        "%PROGRAMFILES%\\FPM"
    );
    assert_eq!(redact_path("  ", &context), "Unavailable");
    assert_eq!(
        redact_text(
            "Failed at C:\\Users\\alice\\a.txt and /home/bob/b.txt",
            &context
        ),
        "Failed at %USERPROFILE%\\a.txt and $HOME/b.txt"
    );
    assert_eq!(redact_text("", &context), "");
    assert_eq!(redact_text("   ", &context), "Unavailable");
}

#[test]
fn hosts_domain_validator_matches_the_oracle_edge_cases() {
    for valid in [
        "ads.example.com",
        "UPPER.EXAMPLE.COM",
        "a-b.example.co",
        "example.12",
    ] {
        assert!(HostsDomainValidator::is_valid(Some(valid)), "{valid}");
    }
    for invalid in [
        "localhost",
        "*.example.com",
        "https://example.com",
        "-bad.example.com",
        "bad-.example.com",
        "a..com",
        "a.c",
        "toolong.com ",
    ] {
        assert!(!HostsDomainValidator::is_valid(Some(invalid)), "{invalid}");
    }
    assert!(!HostsDomainValidator::is_valid(None));
    assert!(!HostsDomainValidator::is_valid(Some(&format!(
        "{}.com",
        "a".repeat(64)
    ))));
    assert!(!HostsDomainValidator::is_valid(Some(&format!(
        "{}.com",
        "a".repeat(250)
    ))));
    assert_eq!(HostsDomainValidator::MAX_DOMAINS_PER_REQUEST, 100);
}

#[test]
fn hosts_content_handles_crlf_and_case_insensitive_markers() {
    let original = "# header\r\n127.0.0.1 localhost\r\n";
    let applied = HostsFileContent::apply_block(original, &["ads.example.com"]);
    assert!(applied.contains("# BEGIN FPM\r\n0.0.0.0 ads.example.com\r\n# END FPM\r\n"));
    assert_eq!(HostsFileContent::count_blocked_domains(&applied), 1);
    assert!(HostsFileContent::has_block(&applied));
    assert!(HostsFileContent::has_block("  # begin fpm  \n# end fpm"));
    assert_eq!(HostsFileContent::remove_block(&applied), original);
}

#[test]
fn core_error_displays_and_chains_sources() {
    let missing = CoreError::EnvironmentMissing {
        name: "LOCALAPPDATA",
    };
    assert!(missing.to_string().contains("LOCALAPPDATA"));
    assert!(missing.source().is_none());

    let invalid = CoreError::InvalidPath {
        path: "bad".to_owned(),
        reason: "test",
    };
    assert!(invalid.to_string().contains("bad"));
    assert!(invalid.source().is_none());

    let io = CoreError::Io {
        path: PathBuf::from("C:\\tmp\\file"),
        source: io::Error::new(io::ErrorKind::NotFound, "missing"),
    };
    assert!(io.to_string().contains("file"));
    assert!(io.source().is_some());
}
