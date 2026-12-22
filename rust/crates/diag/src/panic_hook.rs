// SPDX-License-Identifier: GPL-3.0-or-later
//! Panic hook that writes a local redacted crash report (port of the C# unhandled-exception
//! handlers, which call `CrashReportFormatter.WriteCrashFile`).

use std::panic;
use std::path::PathBuf;
use std::sync::{Mutex, Once, OnceLock};

use crate::report::{CrashReport, write_report};

type PreviousHook = Box<dyn for<'a, 'b> Fn(&'a panic::PanicHookInfo<'b>) + Send + Sync>;

static FOLDER: OnceLock<Mutex<Option<PathBuf>>> = OnceLock::new();
static PREVIOUS: OnceLock<PreviousHook> = OnceLock::new();
static INSTALL: Once = Once::new();

/// Sets the folder that receives crash reports without installing the hook.
///
/// The app calls this once its log folder exists; tests use it to redirect reports.
pub fn set_report_folder(folder: impl Into<PathBuf>) {
    let slot = FOLDER.get_or_init(|| Mutex::new(None));
    if let Ok(mut guard) = slot.lock() {
        *guard = Some(folder.into());
    }
}

/// Folder that receives crash reports, when one is set.
#[must_use]
pub fn report_folder() -> Option<PathBuf> {
    FOLDER
        .get()
        .and_then(|slot| slot.lock().ok().and_then(|guard| guard.clone()))
}

/// Writes a redacted report for every later panic, then runs the previous hook.
///
/// Safe to call more than once: the hook is installed only the first time, and later calls only
/// change the folder. Nothing is uploaded and no network is used.
pub fn install_panic_hook(folder: impl Into<PathBuf>) {
    set_report_folder(folder);
    INSTALL.call_once(|| {
        PREVIOUS.get_or_init(panic::take_hook);
        panic::set_hook(Box::new(|info| {
            write_panic_report(info);
            if let Some(previous) = PREVIOUS.get() {
                previous(info);
            }
        }));
    });
}

fn write_panic_report(info: &panic::PanicHookInfo<'_>) {
    let Some(folder) = report_folder() else {
        return;
    };

    let message = payload_message(info.payload());
    let location = info.location().map(|location| {
        format!(
            "{}:{}:{}",
            location.file(),
            location.line(),
            location.column()
        )
    });
    let backtrace = std::backtrace::Backtrace::force_capture().to_string();

    let report = CrashReport {
        source: "panic",
        message: &message,
        location: location.as_deref(),
        backtrace: Some(&backtrace),
        causes: Vec::new(),
    };

    // A failing report write must never start a second panic inside the hook.
    let _ = write_report(&folder, &report);
}

fn payload_message(payload: &(dyn std::any::Any + Send)) -> String {
    if let Some(text) = payload.downcast_ref::<&str>() {
        return (*text).to_owned();
    }
    if let Some(text) = payload.downcast_ref::<String>() {
        return text.clone();
    }
    "panic with a non-text payload".to_owned()
}
