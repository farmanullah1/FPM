// SPDX-License-Identifier: GPL-3.0-or-later
//! Shared in-memory fakes for helper debloat behaviour tests.
#![allow(dead_code)]
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use fpm_debloat_win::helper::{HelperDebloatCommand, HelperDebloatRequest, handle_debloat};
use fpm_debloat_win::helper_registry::{FeatureBackend, RegData, RegRoot, RegistryBackend};
use fpm_debloat_win::model::{
    DebloatCatalog, DebloatTarget, DebloatUserProfile, RegistryValueState,
};
use fpm_debloat_win::targets::{DebloatHiveApi, resolve};

static ROOT_COUNTER: AtomicU64 = AtomicU64::new(1);

#[derive(Default)]
pub(crate) struct FakeRegistry {
    pub(crate) values: BTreeMap<String, RegData>,
    write_calls: usize,
    pub(crate) fail_on_write_call: Option<usize>,
}

impl FakeRegistry {
    fn key(root: RegRoot, subkey: &str, name: &str) -> String {
        format!(
            "{root:?}\0{}\0{}",
            subkey.to_lowercase(),
            name.to_lowercase()
        )
    }

    pub(crate) fn seed(&mut self, root: RegRoot, subkey: &str, name: &str, data: RegData) {
        self.values.insert(Self::key(root, subkey, name), data);
    }

    pub(crate) fn get(&self, root: RegRoot, subkey: &str, name: &str) -> Option<RegData> {
        self.values.get(&Self::key(root, subkey, name)).cloned()
    }
}

impl RegistryBackend for FakeRegistry {
    fn read(&mut self, root: RegRoot, subkey: &str, name: &str) -> Result<Option<RegData>, String> {
        Ok(self.get(root, subkey, name))
    }

    fn write(
        &mut self,
        root: RegRoot,
        subkey: &str,
        name: &str,
        data: &RegData,
    ) -> Result<(), String> {
        self.write_calls += 1;
        if self.fail_on_write_call == Some(self.write_calls) {
            return Err("write denied".to_owned());
        }
        self.seed(root, subkey, name, data.clone());
        Ok(())
    }

    fn delete_value(&mut self, root: RegRoot, subkey: &str, name: &str) -> Result<(), String> {
        self.values.remove(&Self::key(root, subkey, name));
        Ok(())
    }
}

#[derive(Default)]
pub(crate) struct FakeFeatures {
    pub(crate) enabled: BTreeMap<String, bool>,
    pub(crate) set_calls: Vec<(String, bool)>,
}

impl FeatureBackend for FakeFeatures {
    fn is_enabled(&mut self, name: &str) -> Result<bool, String> {
        Ok(self.enabled.get(name).copied().unwrap_or(false))
    }

    fn set_enabled(&mut self, name: &str, enable: bool) -> Result<(), String> {
        self.set_calls.push((name.to_owned(), enable));
        self.enabled.insert(name.to_owned(), enable);
        Ok(())
    }
}

#[derive(Default)]
pub(crate) struct FakeHive {
    pub(crate) loaded: BTreeSet<String>,
    pub(crate) calls: Vec<String>,
    pub(crate) load_error: Option<String>,
    pub(crate) unload_error: Option<String>,
}

impl DebloatHiveApi for FakeHive {
    fn is_loaded(&mut self, mount_key: &str) -> bool {
        self.loaded.contains(mount_key)
    }

    fn load(&mut self, mount_key: &str, hive_file: &str) -> Result<(), String> {
        self.calls.push(format!("load:{mount_key}:{hive_file}"));
        if let Some(error) = &self.load_error {
            return Err(error.clone());
        }
        self.loaded.insert(mount_key.to_owned());
        Ok(())
    }

    fn unload(&mut self, mount_key: &str) -> Result<(), String> {
        self.calls.push(format!("unload:{mount_key}"));
        if let Some(error) = &self.unload_error {
            return Err(error.clone());
        }
        self.loaded.remove(mount_key);
        Ok(())
    }
}

pub(crate) struct TempHive {
    pub(crate) root: PathBuf,
}

impl TempHive {
    pub(crate) fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "fpm-debloat-helper-{}-{}",
            std::process::id(),
            ROOT_COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&root).expect("temp root");
        let path = root.join("NTUSER.DAT");
        fs::write(&path, b"fake").expect("hive file");
        Self { root }
    }
}

impl Drop for TempHive {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

pub(crate) fn current_target() -> DebloatTarget {
    resolve(None, &[], "S-1-5-21-999", 22631, None)
        .target
        .expect("current target")
}

pub(crate) fn offline_target(profile_path: &str) -> DebloatTarget {
    let profiles = vec![DebloatUserProfile {
        name: "Carol".to_owned(),
        sid: "S-1-5-21-100-300".to_owned(),
        profile_path: profile_path.to_owned(),
        is_loaded: false,
        is_current_user: false,
    }];
    resolve(
        Some("sid:S-1-5-21-100-300"),
        &profiles,
        "S-1-5-21-100-100",
        22631,
        None,
    )
    .target
    .expect("offline target")
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn call(
    catalog: &DebloatCatalog,
    command: HelperDebloatCommand,
    tweak_id: &str,
    restore: &[RegistryValueState],
    target: DebloatTarget,
    registry: &mut FakeRegistry,
    features: &mut FakeFeatures,
    hive: &mut FakeHive,
) -> fpm_debloat_win::model::DebloatHelperOutcome {
    let request = HelperDebloatRequest {
        command,
        tweak_id,
        restore,
    };
    let mut log = |_: &str| {};
    handle_debloat(
        catalog,
        &request,
        || Ok(target),
        registry,
        features,
        hive,
        &mut log,
    )
}
