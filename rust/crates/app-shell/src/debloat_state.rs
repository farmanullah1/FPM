// SPDX-License-Identifier: GPL-3.0-or-later
//! In-memory state for the Debloat page (card V10-R4-06).

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::{Mutex, MutexGuard};

use fpm_debloat_win::catalog::load_embedded;
use fpm_debloat_win::journal::DebloatJournalStore;
use fpm_debloat_win::model::{DebloatApp, DebloatCatalog, DebloatPlan, DebloatRunRecord};
use fpm_debloat_win::page::filter;
use fpm_debloat_win::planner::plan;
use fpm_debloat_win::preset_file::FILE_NAME;
use fpm_debloat_win::presets::select;
use fpm_debloat_win::view::{self, TargetOption};

use crate::debloat_profiles::{os_info, read_profiles};

/// One catalog tweak row with user selection and applied flag.
#[derive(Clone, Debug, Default)]
pub(crate) struct TweakRow {
    pub(crate) tweak_id: String,
    pub(crate) selectable: bool,
    pub(crate) reason: String,
    pub(crate) selected: bool,
    pub(crate) applied: bool,
}

/// Report card shown after apply, detect or undo.
#[derive(Clone, Debug, Default)]
pub(crate) struct ReportState {
    pub(crate) headline: String,
    pub(crate) detail: String,
    pub(crate) is_failure: bool,
    pub(crate) rolled_back: bool,
    pub(crate) can_undo: bool,
}

/// Per-process Debloat page session state.
#[derive(Default)]
#[allow(clippy::struct_excessive_bools)]
pub(crate) struct Session {
    pub(crate) catalog: DebloatCatalog,
    pub(crate) loaded: bool,
    pub(crate) os_build: i64,
    pub(crate) is_windows11: bool,
    pub(crate) rows: Vec<TweakRow>,
    pub(crate) selected_category: Option<String>,
    pub(crate) search: String,
    pub(crate) selected_preset: String,
    pub(crate) create_restore_point: bool,
    pub(crate) targets: Vec<TargetOption>,
    pub(crate) selected_target: String,
    pub(crate) target_warning: String,
    pub(crate) apps: Vec<DebloatApp>,
    pub(crate) selected_apps: BTreeSet<String>,
    pub(crate) status_message: String,
    pub(crate) has_error: bool,
    pub(crate) error_text: String,
    pub(crate) report: Option<ReportState>,
    pub(crate) review_open: bool,
    pub(crate) review_items: Vec<String>,
    pub(crate) history: Vec<DebloatRunRecord>,
    pub(crate) drift_text: String,
    pub(crate) preset_file_text: String,
    pub(crate) preset_file_path: String,
}

/// Shell state shared by the Debloat Tauri commands.
pub struct DebloatState {
    inner: Mutex<Session>,
}

impl Default for DebloatState {
    fn default() -> Self {
        Self {
            inner: Mutex::new(Session {
                selected_preset: "recommended".to_owned(),
                create_restore_point: true,
                selected_target: "current".to_owned(),
                target_warning: view::DEFAULT_TARGET_WARNING.to_owned(),
                drift_text: view::DEFAULT_DRIFT_TEXT.to_owned(),
                preset_file_text: view::DEFAULT_PRESET_FILE_TEXT.to_owned(),
                ..Session::default()
            }),
        }
    }
}

impl DebloatState {
    pub(crate) fn lock(&self) -> Result<MutexGuard<'_, Session>, String> {
        self.inner
            .lock()
            .map_err(|_| "The debloat state is unavailable. Restart the app.".to_owned())
    }
}

/// Loads the catalog, rows, default preset, targets and journal on first use.
pub(crate) fn initialize(session: &mut Session, data_dir: &Path) {
    if session.loaded {
        return;
    }
    match load_embedded() {
        Ok(catalog) => {
            let (os_build, is_windows11) = os_info();
            session.os_build = os_build;
            session.is_windows11 = is_windows11;
            session.rows = build_rows(&catalog, os_build, is_windows11);
            session.apps = catalog.apps.clone();
            session
                .apps
                .sort_by(|left, right| left.title.cmp(&right.title));
            session.catalog = catalog;
            session.selected_category = None;
            session.search.clear();
            "recommended".clone_into(&mut session.selected_preset);
            session.create_restore_point = true;
            apply_preset_selection(session, "recommended");
            refresh_targets(session);
            refresh_history(session, data_dir);
            session.preset_file_path = data_dir
                .join("debloat")
                .join(FILE_NAME)
                .to_string_lossy()
                .into_owned();
            session.loaded = true;
            session.status_message = if session.selected_ids().is_empty() {
                "Select at least one tweak, or choose a preset.".to_owned()
            } else {
                format!("{} tweak(s) selected.", session.selected_ids().len())
            };
        }
        Err(error) => {
            session.loaded = true;
            session.has_error = true;
            session.error_text =
                format!("The embedded debloat catalog could not be loaded: {error}");
            session.status_message = session.error_text.clone();
        }
    }
}

fn build_rows(catalog: &DebloatCatalog, os_build: i64, is_windows11: bool) -> Vec<TweakRow> {
    filter(catalog, None, Some(""))
        .into_iter()
        .map(|tweak| {
            let planned = plan(
                catalog,
                std::slice::from_ref(&tweak.id),
                os_build,
                is_windows11,
            );
            let (selectable, reason) = planned
                .items
                .first()
                .map_or((false, "Unknown tweak id.".to_owned()), |item| {
                    (item.is_runnable(), item.reason.clone())
                });
            TweakRow {
                tweak_id: tweak.id,
                selectable,
                reason,
                ..TweakRow::default()
            }
        })
        .collect()
}

pub(crate) fn apply_preset_selection(session: &mut Session, preset_id: &str) {
    let selected: BTreeSet<String> = select(&session.catalog, preset_id).into_iter().collect();
    for row in &mut session.rows {
        row.selected = selected.contains(&row.tweak_id);
    }
    preset_id.clone_into(&mut session.selected_preset);
    let count = session.selected_ids().len();
    session.status_message = if count == 0 {
        "Select at least one tweak, or choose a preset.".to_owned()
    } else {
        format!("{count} tweak(s) selected.")
    };
    if count == 0 {
        session.review_open = false;
    }
}

pub(crate) fn refresh_targets(session: &mut Session) {
    session.targets = view::target_options(&read_profiles());
    "current".clone_into(&mut session.selected_target);
    session.target_warning = session.targets.first().map_or_else(
        || view::DEFAULT_TARGET_WARNING.to_owned(),
        |option| option.warning.clone(),
    );
}

pub(crate) fn refresh_history(session: &mut Session, data_dir: &Path) {
    let mut store = journal_store(data_dir);
    session.history = store.load_all(10);
}

pub(crate) fn journal_path(data_dir: &Path) -> std::path::PathBuf {
    data_dir.join("debloat").join("journal")
}

pub(crate) fn backup_path(data_dir: &Path) -> std::path::PathBuf {
    data_dir.join("debloat").join("backups")
}

pub(crate) fn journal_store(data_dir: &Path) -> DebloatJournalStore {
    DebloatJournalStore::new(journal_path(data_dir))
}

impl Session {
    pub(crate) fn selected_ids(&self) -> Vec<String> {
        self.rows
            .iter()
            .filter(|row| row.selected && row.selectable)
            .map(|row| row.tweak_id.clone())
            .collect()
    }

    pub(crate) fn plan(&self) -> DebloatPlan {
        plan(
            &self.catalog,
            &self.selected_ids(),
            self.os_build,
            self.is_windows11,
        )
    }

    pub(crate) fn visible_ids(&self) -> BTreeSet<String> {
        filter(
            &self.catalog,
            self.selected_category.as_deref(),
            Some(&self.search),
        )
        .into_iter()
        .map(|tweak| tweak.id)
        .collect()
    }

    pub(crate) fn visible_selectable_ids(&self) -> BTreeSet<String> {
        let visible = self.visible_ids();
        self.rows
            .iter()
            .filter(|row| row.selectable && visible.contains(&row.tweak_id))
            .map(|row| row.tweak_id.clone())
            .collect()
    }

    pub(crate) fn selected_tweaks(&self) -> Vec<&fpm_debloat_win::model::DebloatTweak> {
        let selected: BTreeSet<&str> = self
            .rows
            .iter()
            .filter(|row| row.selected && row.selectable)
            .map(|row| row.tweak_id.as_str())
            .collect();
        self.rows
            .iter()
            .filter(|row| selected.contains(row.tweak_id.as_str()))
            .filter_map(|row| {
                self.catalog
                    .tweaks
                    .iter()
                    .find(|tweak| tweak.id == row.tweak_id)
            })
            .collect()
    }
}
