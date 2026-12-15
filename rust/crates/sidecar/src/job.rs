// SPDX-License-Identifier: GPL-3.0-or-later
//! One queued download: what the client asked for, what the engine says, and the messages the
//! contract lets us send about it.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use fpm_dl_ipc::{DownloadItem, DownloadKind, DownloadState, ErrorCode, ServerMessage};
use mdm_engine::Download;
use mdm_engine::download::{ConnStatus, Error as EngineError, State as EngineState};

/// The contract's coalescing rule: at most one `progress` per download per 500 ms, plus one on
/// every state change.
pub const PROGRESS_EVERY: Duration = Duration::from_millis(500);

/// A download the sidecar knows about.
pub struct Job {
    pub id: String,
    pub url: String,
    pub dir: PathBuf,
    /// The file it is being written to. The engine numbers a taken name, so this is where the
    /// finished file goes.
    pub dest: PathBuf,
    /// The engine's resume state for this job. It is keyed by the destination the job started
    /// with, which is the folder while a download has no name yet, so it cannot be recomputed
    /// from `dest` later: `resume` must reuse this exact path or the engine starts again.
    pub resume_state: PathBuf,
    pub kind: DownloadKind,
    pub state: DownloadState,
    pub received: u64,
    pub total: Option<u64>,
    /// The running transfer, absent while paused, done, failed or cancelled.
    pub run: Option<Download>,
    /// When the last `progress` about it was sent.
    pub last_progress: Option<Instant>,
    /// A stop the user asked for: the engine reports `cancelled`, the client was told `paused`.
    pub paused: bool,
    /// `done`, `failed` or `cancelled` with its messages sent: nothing more to say about it.
    pub finished: bool,
}

/// What one look at a job produced.
#[derive(Debug, Default)]
pub struct Observed {
    /// The messages to send, in order.
    pub messages: Vec<ServerMessage>,
    /// The file to hash and mark: the transfer finished.
    pub completed: Option<PathBuf>,
    /// The transfer gave up.
    pub failed: Option<(ErrorCode, String)>,
}

impl Job {
    /// A job for a download that has been started.
    #[must_use]
    pub fn new(
        id: String,
        url: String,
        dir: PathBuf,
        dest: PathBuf,
        resume_state: PathBuf,
        kind: DownloadKind,
        run: Download,
    ) -> Self {
        Self {
            id,
            url,
            dir,
            dest,
            resume_state,
            kind,
            state: DownloadState::Queued,
            received: 0,
            total: None,
            run: Some(run),
            last_progress: None,
            paused: false,
            finished: false,
        }
    }

    /// As `list` reports it.
    #[must_use]
    pub fn item(&self) -> DownloadItem {
        DownloadItem {
            id: self.id.clone(),
            url: self.url.clone(),
            dir: self.dir.to_string_lossy().into_owned(),
            // While the engine has only a folder (no name and no resolved file yet), the destination
            // *is* the folder: reporting its last segment would name the download after the folder.
            name: if self.dest == self.dir {
                None
            } else {
                self.dest
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
            },
            kind: self.kind,
            state: self.state,
            received: self.received,
            total: self.total,
        }
    }

    /// Looks at the transfer and turns what it sees into at most one state message and one progress
    /// message. A finished or failed transfer is reported once, then left alone.
    pub fn observe(&mut self, now: Instant) -> Observed {
        let mut observed = Observed::default();

        if self.finished {
            return observed;
        }

        let Some(run) = &self.run else {
            return observed;
        };
        let snapshot = run.snapshot();

        self.received = snapshot.downloaded;
        self.total = snapshot.size;
        // The engine numbers a taken name itself: its file is the one this job writes, and the
        // one a pause, a resume or a cancel has to name.
        if let Some(file) = &snapshot.file {
            self.dest.clone_from(file);
        }

        let mapped = map_state(snapshot.state, self.paused);
        let changed = mapped != self.state;
        if changed {
            self.state = mapped;
            observed.messages.push(ServerMessage::State {
                id: self.id.clone(),
                state: mapped,
            });
        }

        match mapped {
            DownloadState::Done => {
                self.finished = true;
                self.run = None;
                observed.completed =
                    Some(snapshot.file.clone().unwrap_or_else(|| self.dest.clone()));
                return observed;
            }
            DownloadState::Failed => {
                self.finished = true;
                self.run = None;
                observed.failed = Some((
                    error_code(snapshot.failure.as_ref()),
                    redact(snapshot.error.as_deref().unwrap_or("the download failed")),
                ));
                return observed;
            }
            _ => {}
        }

        let due = changed
            || self
                .last_progress
                .is_none_or(|last| now.saturating_duration_since(last) >= PROGRESS_EVERY);
        if due {
            self.last_progress = Some(now);
            observed.messages.push(ServerMessage::Progress {
                id: self.id.clone(),
                received: self.received,
                total: self.total,
                bytes_per_second: snapshot.connections.iter().map(|c| c.speed).sum(),
                connections: u32::try_from(
                    snapshot
                        .connections
                        .iter()
                        .filter(|c| {
                            matches!(c.status, ConnStatus::Connecting | ConnStatus::Receiving)
                        })
                        .count(),
                )
                .unwrap_or(u32::MAX),
                state: self.state,
            });
        }

        observed
    }
}

/// The client's five states from the engine's nine. `paused` is the user's own word for a stop:
/// the engine reports such a download `cancelled` when it has saved what it received.
#[must_use]
pub fn map_state(engine: EngineState, paused: bool) -> DownloadState {
    match engine {
        EngineState::Probing
        | EngineState::Downloading
        | EngineState::Verifying
        | EngineState::Merging
        | EngineState::Completing => DownloadState::Running,
        EngineState::Stopping | EngineState::Cancelled if paused => DownloadState::Paused,
        EngineState::Stopping | EngineState::Cancelled => DownloadState::Cancelled,
        EngineState::Done => DownloadState::Done,
        EngineState::Failed => DownloadState::Failed,
    }
}

/// The contract's closed list for a failure the engine reported.
#[must_use]
pub fn error_code(failure: Option<&EngineError>) -> ErrorCode {
    match failure {
        Some(EngineError::DiskFull | EngineError::NoSpace { .. }) => ErrorCode::DiskFull,
        Some(EngineError::Cancelled) => ErrorCode::Cancelled,
        Some(EngineError::DestinationUnavailable(_)) => ErrorCode::BadPath,
        Some(_) => ErrorCode::Network,
        None => ErrorCode::Internal,
    }
}

/// The engine's error text with every address taken out: the contract says a `failed` message
/// carries no URL, and an engine error often names the one it was asking.
#[must_use]
pub fn redact(text: &str) -> String {
    let kept: Vec<&str> = text
        .split_whitespace()
        .filter(|word| !word.contains("://") && !word.starts_with("magnet:"))
        .collect();

    if kept.is_empty() {
        "the download failed".to_owned()
    } else {
        kept.join(" ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_engine_states_become_the_five_the_contract_has() {
        for state in [
            EngineState::Probing,
            EngineState::Downloading,
            EngineState::Verifying,
            EngineState::Merging,
            EngineState::Completing,
        ] {
            assert_eq!(map_state(state, false), DownloadState::Running, "{state:?}");
        }
        assert_eq!(map_state(EngineState::Done, false), DownloadState::Done);
        assert_eq!(map_state(EngineState::Failed, false), DownloadState::Failed);
        assert_eq!(
            map_state(EngineState::Cancelled, false),
            DownloadState::Cancelled
        );
    }

    #[test]
    fn a_stop_the_user_asked_for_is_paused_not_cancelled() {
        assert_eq!(
            map_state(EngineState::Stopping, true),
            DownloadState::Paused
        );
        assert_eq!(
            map_state(EngineState::Cancelled, true),
            DownloadState::Paused
        );
    }

    #[test]
    fn disk_and_network_failures_keep_their_own_codes() {
        assert_eq!(
            error_code(Some(&EngineError::DiskFull)),
            ErrorCode::DiskFull
        );
        assert_eq!(
            error_code(Some(&EngineError::NoSpace { needed: 9, free: 1 })),
            ErrorCode::DiskFull
        );
        assert_eq!(
            error_code(Some(&EngineError::DestinationUnavailable(PathBuf::from(
                "E:\\"
            )))),
            ErrorCode::BadPath
        );
        assert_eq!(
            error_code(Some(&EngineError::Cancelled)),
            ErrorCode::Cancelled
        );
        assert_eq!(
            error_code(Some(&EngineError::ShortBody)),
            ErrorCode::Network
        );
        assert_eq!(error_code(None), ErrorCode::Internal);
    }

    #[test]
    fn a_failure_text_carries_no_address() {
        assert_eq!(
            redact("server answered 404 for https://example.com/a.iso"),
            "server answered 404 for"
        );
        assert_eq!(redact("magnet:?xt=urn:btih:abc refused"), "refused");
        assert_eq!(redact("   "), "the download failed");
        assert_eq!(
            redact("the server sent no length"),
            "the server sent no length"
        );
    }

    #[test]
    fn a_queued_item_with_only_a_folder_has_no_name() {
        // `add` without a name leaves the destination as the folder until the file is resolved;
        // the folder's own segment must not become the download's name.
        let job = Job {
            id: "a".to_owned(),
            url: "https://example.com/a.iso".to_owned(),
            dir: PathBuf::from(r"C:\Users\me\Downloads\FPM"),
            dest: PathBuf::from(r"C:\Users\me\Downloads\FPM"),
            resume_state: PathBuf::from(r"C:\resume\FPM"),
            kind: DownloadKind::Http,
            state: DownloadState::Queued,
            received: 0,
            total: None,
            run: None,
            last_progress: None,
            paused: false,
            finished: false,
        };

        assert_eq!(job.item().name, None);
    }

    #[test]
    fn an_item_names_the_file_it_will_write() {
        let job = Job {
            id: "a".to_owned(),
            url: "https://example.com/a.iso".to_owned(),
            dir: PathBuf::from(r"C:\Downloads"),
            dest: PathBuf::from(r"C:\Downloads\a.iso"),
            resume_state: PathBuf::from(r"C:\resume\a.iso"),
            kind: DownloadKind::Http,
            state: DownloadState::Running,
            received: 5,
            total: None,
            run: None,
            last_progress: None,
            paused: false,
            finished: false,
        };
        let item = job.item();
        assert_eq!(item.name.as_deref(), Some("a.iso"));
        assert_eq!(item.dir, r"C:\Downloads");
        assert_eq!(item.received, 5);
        assert_eq!(item.total, None, "an unknown size is absent, never 0");
    }
}
