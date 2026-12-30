// SPDX-License-Identifier: GPL-3.0-or-later
//! Audio Guard opt-in sign-in entry (card V10-R4-03).
//!
//! Ports C# `AudioGuardAutoStart`: writes `HKCU\...\Run\FPM-AudioGuard` as `"<exe>" --background`
//! only when the user enables it, removes it when unticked or when the feature is off, and
//! refuses portable mode. The raw registry access sits behind [`RunValueStore`]; tests never
//! touch the real registry.

/// Name of the per-user Run value owned by Audio Guard.
pub const RUN_VALUE_NAME: &str = "FPM-AudioGuard";

/// Raw Run-key access behind a trait so tests use an in-memory fake.
pub trait RunValueStore {
    /// Reads a string value; `None` when absent or unreadable.
    fn get(&self, name: &str) -> Option<String>;

    /// Writes a string value; false when Windows refused the write.
    fn set(&self, name: &str, value: &str) -> bool;

    /// Deletes a value; true when the key was opened and the delete succeeded.
    fn delete(&self, name: &str) -> bool;
}

/// Outcome of one sign-in sync; messages match the C# oracle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AutoStartOutcome {
    /// True when the requested Run value state was applied.
    pub success: bool,
    /// User-facing result message.
    pub message: String,
}

impl AutoStartOutcome {
    fn ok(message: &str) -> Self {
        Self {
            success: true,
            message: message.to_owned(),
        }
    }

    fn fail(message: &str) -> Self {
        Self {
            success: false,
            message: message.to_owned(),
        }
    }
}

/// True when the Audio Guard Run value holds any non-blank text.
#[must_use]
pub fn is_registered(store: &dyn RunValueStore) -> bool {
    store
        .get(RUN_VALUE_NAME)
        .is_some_and(|value| !value.trim().is_empty())
}

/// Applies the opt-in sign-in entry. When disabled, removes any FPM-owned value.
#[must_use]
pub fn sync_auto_start(
    store: &dyn RunValueStore,
    portable_blocked: bool,
    portable_reason: &str,
    executable: Option<&str>,
    enabled: bool,
) -> AutoStartOutcome {
    if !enabled {
        return if store.delete(RUN_VALUE_NAME) {
            AutoStartOutcome::ok("Audio Guard will not start at sign-in.")
        } else {
            AutoStartOutcome::fail("The Audio Guard sign-in entry could not be removed.")
        };
    }
    if portable_blocked {
        return AutoStartOutcome::fail(portable_reason);
    }
    let Some(executable) = executable.filter(|path| !path.trim().is_empty()) else {
        return AutoStartOutcome::fail("The executable path could not be resolved.");
    };
    let command = format!("\"{executable}\" --background");
    if store.set(RUN_VALUE_NAME, &command) {
        AutoStartOutcome::ok("Audio Guard will start in the background at sign-in.")
    } else {
        AutoStartOutcome::fail("The Audio Guard sign-in entry could not be written.")
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::sync::Mutex;

    use super::*;

    #[derive(Default)]
    struct FakeStore {
        values: Mutex<BTreeMap<String, String>>,
        set_result: bool,
        delete_result: bool,
    }

    impl RunValueStore for FakeStore {
        fn get(&self, name: &str) -> Option<String> {
            self.values.lock().expect("lock").get(name).cloned()
        }

        fn set(&self, name: &str, value: &str) -> bool {
            if self.set_result {
                self.values
                    .lock()
                    .expect("lock")
                    .insert(name.to_owned(), value.to_owned());
            }
            self.set_result
        }

        fn delete(&self, name: &str) -> bool {
            if self.delete_result {
                self.values.lock().expect("lock").remove(name);
            }
            self.delete_result
        }
    }

    #[test]
    fn enable_writes_quoted_executable_and_disable_removes_it() {
        let store = FakeStore {
            set_result: true,
            delete_result: true,
            ..FakeStore::default()
        };
        let enabled = sync_auto_start(&store, false, "portable", Some(r"C:\Apps\FPM.exe"), true);
        assert!(enabled.success);
        assert!(is_registered(&store));
        assert_eq!(
            store.get(RUN_VALUE_NAME).as_deref(),
            Some(r#""C:\Apps\FPM.exe" --background"#)
        );

        let disabled = sync_auto_start(&store, false, "portable", None, false);
        assert!(disabled.success);
        assert!(!is_registered(&store));
    }
}
