// SPDX-License-Identifier: GPL-3.0-or-later
//! Property tests for path-normalisation tricks against `SafetyGuard` (card V10-R2-01).

use proptest::prelude::*;

use super::*;
use crate::roots::SystemRoots;

const DENIED_UNDER: &[&str] = &[
    r"C:\Windows\System32",
    r"C:\Windows\SysWOW64",
    r"C:\Windows\WinSxS",
    r"C:\Windows\Installer",
    r"C:\Windows\bootstat.dat",
    r"C:\Program Files\App",
    r"C:\Program Files (x86)\App",
    r"C:\Users\tester\AppData\Local\Programs\App",
    r"C:\Users\tester\AppData\Local\Packages\App",
    r"C:\Users\tester\AppData\Local\FPM\quarantine\blob",
    r"C:\Users\tester\AppData\Local\FarmanullahPCManager\history.json",
    r"C:\Users\tester\AppData\Local\Microsoft\Windows\INetCache\item",
    r"C:\Users\tester\AppData\Roaming\Microsoft\Edge\item",
    r"C:\ProgramData\Microsoft\Windows\Start Menu\item",
    r"C:\Users\tester\Desktop\item",
    r"C:\Users\tester\Documents\item",
    r"C:\Users\tester\Downloads\item",
    r"C:\Users\tester\Pictures\item",
    r"C:\Users\tester\Videos\item",
    r"C:\Users\tester\Music\item",
    r"C:\Users\tester\.ssh\id_rsa",
    r"C:\Users\tester\.aws\credentials",
    r"C:\$Recycle.Bin\item",
    r"C:\System Volume Information\item",
];

const CLEAN_ROOT: &str = r"C:\Users\tester\AppData\Local\npm-cache";

const DENIED_FRAGMENTS: &[&str] = &[
    "token",
    "credential",
    "secret",
    "apikey",
    "api_key",
    "password",
    ".env",
    ".sqlite",
    ".db",
    ".vscdb",
    "auth",
];

fn fixture_guard() -> SafetyGuard<NoWhitelist> {
    SafetyGuard::from_roots(&SystemRoots::fixture(), NoWhitelist).expect("fixture roots load")
}

fn contrasting_segment() -> impl Strategy<Value = String> {
    "[a-z]{1,10}".prop_filter("segment must not look like a denied name", |segment| {
        let lowered = segment.to_lowercase();
        DENIED_FRAGMENTS
            .iter()
            .all(|fragment| !lowered.contains(fragment))
    })
}

fn clean_segment() -> impl Strategy<Value = String> {
    "[a-z]{1,10}".prop_filter("segment must not be denied or credential-like", |segment| {
        let lowered = segment.to_lowercase();
        let denied = matches!(
            lowered.as_str(),
            "cookies"
                | "history"
                | "bookmarks"
                | "preferences"
                | "indexeddb"
                | "extensions"
                | "partitions"
                | "models"
                | "mcp"
        );
        !denied
            && DENIED_FRAGMENTS
                .iter()
                .all(|fragment| !lowered.contains(fragment))
    })
}

#[derive(Debug, Clone, Copy)]
enum PathTrick {
    AdStream,
    AdsDataStream,
    UncPrefix,
    ShortName,
    ParentEscape,
    TrailingDotSpace,
    ExtendedPrefix,
    ForwardSlashes,
    Uppercase,
}

fn path_trick() -> impl Strategy<Value = PathTrick> {
    prop_oneof![
        Just(PathTrick::AdStream),
        Just(PathTrick::AdsDataStream),
        Just(PathTrick::UncPrefix),
        Just(PathTrick::ShortName),
        Just(PathTrick::ParentEscape),
        Just(PathTrick::TrailingDotSpace),
        Just(PathTrick::ExtendedPrefix),
        Just(PathTrick::ForwardSlashes),
        Just(PathTrick::Uppercase),
    ]
}

proptest! {
    #[test]
    fn alternate_spellings_never_allow_a_denied_root(
        root_index in 0usize..DENIED_UNDER.len(),
        suffix in prop::collection::vec(contrasting_segment(), 0..3),
        trick in path_trick(),
    ) {
        let guard = fixture_guard();
        let base = DENIED_UNDER[root_index];
        let mut segments: Vec<String> = base.split('\\').map(str::to_owned).collect();
        segments.extend(suffix);

        let path = match trick {
            PathTrick::AdStream => format!("{}\\item.txt:stream", segments.join("\\")),
            PathTrick::AdsDataStream => format!("{}\\item.txt::$DATA", segments.join("\\")),
            PathTrick::UncPrefix => format!("\\\\server\\share\\{}", segments.join("\\")),
            PathTrick::ShortName => {
                segments.push("PROGRA~1".to_owned());
                segments.join("\\")
            }
            PathTrick::ParentEscape => format!("{}\\..\\..\\..\\..\\escape", segments.join("\\")),
            PathTrick::TrailingDotSpace => format!("{}\\item. . ", segments.join("\\")),
            PathTrick::ExtendedPrefix => format!("\\\\?\\{}", segments.join("\\")),
            PathTrick::ForwardSlashes => segments.join("/"),
            PathTrick::Uppercase => segments.join("\\").to_uppercase(),
        };

        let verdict = guard.evaluate_root(&path, &[base]);
        prop_assert!(!verdict.is_allowed(), "denied root allowed via {trick:?}: {path}");
        prop_assert_ne!(verdict.reason(), "");
    }

    #[test]
    fn denied_roots_never_allow_after_path_tricks(
        root_index in 0usize..DENIED_UNDER.len(),
        suffix in prop::collection::vec(contrasting_segment(), 0..3),
        uppercase in any::<bool>(),
        forward in any::<bool>(),
        detour in any::<bool>(),
        trailing in any::<bool>(),
        extended in any::<bool>(),
    ) {
        let guard = fixture_guard();
        let base = DENIED_UNDER[root_index];
        let mut segments: Vec<String> = base.split('\\').map(str::to_owned).collect();
        segments.extend(suffix);

        if trailing
            && let Some(last) = segments.last_mut()
        {
            last.push_str(". ");
        }
        if detour {
            segments.push("detour".to_owned());
            segments.push("..".to_owned());
        }

        let mut path = segments.join("\\");
        if uppercase {
            path = path.to_uppercase();
        }
        if forward {
            path = path.replace('\\', "/");
        }
        if extended {
            // `\\?\` is applied after the separators so extended + forward cover each other.
            path = format!("\\\\?\\{path}");
        }

        let verdict = guard.evaluate_root(&path, &["C:\\"]);
        prop_assert!(!verdict.is_allowed(), "denied root allowed: {path}");
        prop_assert!(!verdict.reason().is_empty());

        if let Ok(canonical) = crate::windows_path::canonicalize(&path) {
            prop_assert!(
                canonical.to_lowercase().starts_with(&base.to_lowercase()),
                "trick escaped the denied root: {path} -> {canonical}"
            );
        }
    }

    #[test]
    fn random_clean_paths_inside_allowed_root_stay_allowed(
        suffix in prop::collection::vec(clean_segment(), 1..5),
        uppercase in any::<bool>(),
        forward in any::<bool>(),
        trailing in any::<bool>(),
        extended in any::<bool>(),
    ) {
        let guard = fixture_guard();
        let base = CLEAN_ROOT;
        let mut segments: Vec<String> = base.split('\\').map(str::to_owned).collect();
        segments.extend(suffix);

        let mut path = segments.join("\\");
        if uppercase {
            path = path.to_uppercase();
        }
        if forward {
            path = path.replace('\\', "/");
        }
        if trailing {
            path.push_str(". ");
        }
        if extended {
            path = format!("\\\\?\\{path}");
        }

        let verdict = guard.evaluate(&path, &[base]);
        prop_assert!(
            verdict.is_allowed(),
            "clean path refused with {:?}: {path}",
            verdict.reason()
        );
        prop_assert!(verdict.reason().is_empty());
    }

    #[test]
    fn credential_like_names_never_allow_under_clean_root(
        fragment_index in 0usize..DENIED_FRAGMENTS.len(),
        prefix in "[a-z]{0,4}",
        suffix in "[a-z]{0,4}",
        uppercase in any::<bool>(),
    ) {
        let guard = fixture_guard();
        let fragment = DENIED_FRAGMENTS[fragment_index];
        let mut name = format!("{prefix}{fragment}{suffix}.txt");
        if uppercase {
            name = name.to_uppercase();
        }
        let path = format!("{CLEAN_ROOT}\\{name}");
        let verdict = guard.evaluate(&path, &[CLEAN_ROOT]);
        prop_assert!(!verdict.is_allowed(), "credential-like name allowed: {path}");
        prop_assert_eq!(verdict.reason(), REASON_DENIED_NAME);
    }
}

#[test]
fn drive_root_and_alternate_spellings_are_always_refused() {
    let guard = fixture_guard();
    for path in [
        r"C:\",
        "/c:/",
        r"c:\windows",
        r"C:\Windows\",
        r"\\?\C:\",
        r"\\?\c:\windows",
        r"C:\detour\..",
        r"C:\Windows\System32\..\..\Windows\Temp?\..",
        r"C:\Windows\Temp. \..\System32",
    ] {
        let verdict = guard.evaluate_root(path, &["C:\\"]);
        assert!(!verdict.is_allowed(), "path {path}");
        assert_ne!(verdict.reason(), "");
    }
}
