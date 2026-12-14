// SPDX-License-Identifier: GPL-3.0-or-later
//! The sidecar's queue: what is downloading, what is waiting, and how the engine is driven.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use fpm_dl_ipc::{
    DownloadItem, DownloadKind, DownloadState, ErrorCode, ServerMessage, check_checksum, check_dir,
    check_url,
};
use fpm_dl_store::Store;
use http::HeaderMap;
use mdm_engine::limiter::Limiter;
use mdm_engine::state::{self, keep_states_in};
use mdm_engine::{Destination, Download, Options, Request};
use sha2::Digest as _;
use url::Url;

use crate::job::Job;

/// What the client keeps in force for the whole engine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// Connections per download.
    pub max_connections: u32,
    /// Bytes per second for everything, zero meaning no limit.
    pub max_bytes_per_second: u64,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_connections: 8,
            max_bytes_per_second: 0,
        }
    }
}

/// A command the sidecar will not accept, worded as the contract's `error` line.
#[derive(Debug)]
pub struct Refusal {
    pub code: ErrorCode,
    pub message: String,
}

impl Refusal {
    fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}

/// Everything the sidecar is doing.
pub struct Queue {
    store: Mutex<Store>,
    jobs: Mutex<Vec<Job>>,
    limits: Mutex<Limits>,
    global: Arc<Limiter>,
    resume_dir: PathBuf,
}

impl Queue {
    /// Opens the queue file and makes the engine keep its resume states in `resume_dir`.
    ///
    /// # Errors
    ///
    /// When the resume folder cannot be made, or another folder already holds the engine's states.
    pub fn open(state_path: &Path, resume_dir: &Path) -> Result<Self, String> {
        keep_states_in(resume_dir.to_owned())
            .map_err(|error| format!("{}: {error}", resume_dir.display()))?;

        let store = Store::open(state_path.to_owned());
        // A download that was running when the last sidecar exited is not running now: it is
        // paused, and its resume state is what continues it. One that never learned a name never
        // started writing either, so there is nothing to continue.
        let jobs = store
            .items()
            .iter()
            .filter(|item| item.name.is_some())
            .map(|item| {
                let dir = PathBuf::from(&item.dir);
                let dest = dir.join(item.name.clone().unwrap_or_default());
                // Restored jobs report the resolved file name, so their resume key is the file's.
                let resume_state = state::state_path_in(Some(resume_dir), &dest);
                let state = match item.state {
                    DownloadState::Done | DownloadState::Failed | DownloadState::Cancelled => {
                        item.state
                    }
                    _ => DownloadState::Paused,
                };

                Job {
                    id: item.id.clone(),
                    url: item.url.clone(),
                    dir,
                    dest,
                    resume_state,
                    kind: item.kind,
                    state,
                    received: item.received,
                    total: item.total,
                    run: None,
                    last_progress: None,
                    paused: state == DownloadState::Paused,
                    finished: matches!(
                        state,
                        DownloadState::Done | DownloadState::Failed | DownloadState::Cancelled
                    ),
                }
            })
            .collect();

        Ok(Self {
            store: Mutex::new(store),
            jobs: Mutex::new(jobs),
            limits: Mutex::new(Limits::default()),
            global: Arc::new(Limiter::new(None)),
            resume_dir: resume_dir.to_owned(),
        })
    }

    /// Queues a download the client asked for.
    ///
    /// # Errors
    ///
    /// [`Refusal`] with the contract's code for a URL, folder, checksum, name or kind it will not
    /// take, or a duplicate.
    pub fn add(
        &self,
        url: &str,
        dir: &str,
        name: Option<&str>,
        checksum: Option<&str>,
        kind: DownloadKind,
        connections: Option<u32>,
    ) -> Result<ServerMessage, Refusal> {
        check_url(url)
            .map_err(|code| Refusal::new(code, "the link is not one this engine downloads"))?;
        check_dir(dir)
            .map_err(|code| Refusal::new(code, "the folder is missing or not writable"))?;
        if let Some(checksum) = checksum {
            check_checksum(checksum).map_err(|code| {
                Refusal::new(
                    code,
                    "the checksum is neither sha256:<hex> nor 64 hex digits",
                )
            })?;
        }
        if kind != DownloadKind::Http {
            return Err(Refusal::new(
                ErrorCode::Internal,
                "this engine handles http and https links; torrent, video and gallery downloads are not part of it",
            ));
        }

        let parsed = Url::parse(url).map_err(|_| {
            Refusal::new(ErrorCode::BadUrl, "the link is not a URL this engine reads")
        })?;
        let directory = PathBuf::from(dir);

        let (dest, destination) = match name {
            Some(name) => {
                check_name(name)?;
                let dest = directory.join(name);
                (dest.clone(), Destination::Free(dest))
            }
            None => (directory.clone(), Destination::Dir(directory.clone())),
        };

        let limits = *self.limits.lock().unwrap();
        let mut jobs = self.jobs.lock().unwrap();
        if jobs.iter().any(|job| {
            job.url == url
                && job.dir == directory
                && !matches!(
                    job.state,
                    DownloadState::Done | DownloadState::Failed | DownloadState::Cancelled
                )
        }) {
            return Err(Refusal::new(
                ErrorCode::Duplicate,
                "that link is already queued for this folder",
            ));
        }

        let options = self.options(&limits, checksum, connections);
        // Kept on the job: while the destination is still the folder (no name yet) the key cannot be
        // recomputed from `dest` after the engine has resolved a file name.
        let resume_state = state::state_path_in(Some(&self.resume_dir), &dest);
        let download = Download::start_or_resume_own(
            resume_state.clone(),
            Request {
                url: parsed,
                headers: HeaderMap::new(),
                dest: destination,
            },
            options,
            None,
        );

        let id = new_id();
        jobs.insert(
            0,
            Job::new(
                id.clone(),
                url.to_owned(),
                directory,
                dest,
                resume_state,
                kind,
                download,
            ),
        );
        drop(jobs);
        self.save();

        Ok(ServerMessage::Added { id })
    }

    /// Stops a download, keeping what it received.
    ///
    /// # Errors
    ///
    /// [`Refusal`] with `not-found` when no live download carries the id.
    pub fn pause(&self, id: &str) -> Result<ServerMessage, Refusal> {
        let mut jobs = self.jobs.lock().unwrap();
        let job = find(&mut jobs, id)?;

        if let Some(run) = &job.run {
            run.cancel();
        }
        job.run = None;
        job.paused = true;
        job.state = DownloadState::Paused;
        let answer = ServerMessage::State {
            id: job.id.clone(),
            state: DownloadState::Paused,
        };
        drop(jobs);
        self.save();

        Ok(answer)
    }

    /// Continues a paused download from what it received.
    ///
    /// # Errors
    ///
    /// [`Refusal`] with `not-found` when no paused download carries the id.
    pub fn resume(&self, id: &str) -> Result<ServerMessage, Refusal> {
        let limits = *self.limits.lock().unwrap();
        let mut jobs = self.jobs.lock().unwrap();
        let job = find(&mut jobs, id)?;

        if job.state != DownloadState::Paused {
            return Err(Refusal::new(
                ErrorCode::NotFound,
                "only a paused download can be continued",
            ));
        }

        let options = self.options(&limits, None, None);
        // The job's own key first: a download that started with a folder destination keeps its
        // resume state under the folder, and looking it up by the resolved file name afterwards
        // would miss it and start a second transfer beside the partial file.
        if !job.resume_state.is_file() {
            job.resume_state = state::state_path_in(Some(&self.resume_dir), &job.dest);
        }

        let state_file = job.resume_state.clone();

        if !state_file.is_file() {
            return Err(Refusal::new(
                ErrorCode::Internal,
                "the resume state was not kept, so this download cannot continue where it stopped",
            ));
        }

        let download =
            Download::resume(state_file, HeaderMap::new(), options).map_err(|error| {
                Refusal::new(
                    ErrorCode::Internal,
                    format!("the resume state could not be read: {error}"),
                )
            })?;

        job.run = Some(download);
        job.paused = false;
        job.state = DownloadState::Queued;
        job.finished = false;
        let answer = ServerMessage::State {
            id: job.id.clone(),
            state: DownloadState::Queued,
        };
        drop(jobs);
        self.save();

        Ok(answer)
    }

    /// Removes a download and its partial data.
    ///
    /// # Errors
    ///
    /// [`Refusal`] with `not-found` when no download carries the id.
    pub fn cancel(&self, id: &str) -> Result<ServerMessage, Refusal> {
        let mut jobs = self.jobs.lock().unwrap();
        let index = jobs
            .iter()
            .position(|job| job.id == id)
            .ok_or_else(|| Refusal::new(ErrorCode::NotFound, "no download carries that id"))?;

        let job = &jobs[index];
        if let Some(run) = &job.run {
            run.cancel();
        }
        let state_file = state::state_path_in(Some(&self.resume_dir), &job.dest);
        let part = mdm_engine::naming::part_path(&job.dest);
        let id = job.id.clone();
        drop(jobs.remove(index));

        // The partial data goes with the entry: a removed download leaves nothing behind.
        let _ = std::fs::remove_file(state_file);
        let _ = std::fs::remove_file(part);
        drop(jobs);
        self.save();

        Ok(ServerMessage::State {
            id,
            state: DownloadState::Cancelled,
        })
    }

    /// Every download the sidecar knows, newest first.
    #[must_use]
    pub fn list(&self) -> Vec<DownloadItem> {
        self.jobs.lock().unwrap().iter().map(Job::item).collect()
    }

    /// Applies the limits and answers them.
    pub fn set_limits(
        &self,
        max_connections: Option<u32>,
        max_bytes_per_second: Option<u64>,
    ) -> ServerMessage {
        let mut limits = self.limits.lock().unwrap();
        if let Some(connections) = max_connections {
            limits.max_connections =
                connections.clamp(1, mdm_engine::download::MAX_CONNECTIONS_UNLOCKED);
        }
        if let Some(rate) = max_bytes_per_second {
            limits.max_bytes_per_second = rate;
            self.global.set((rate > 0).then_some(rate));
        }

        ServerMessage::Limits {
            max_connections: limits.max_connections,
            max_bytes_per_second: limits.max_bytes_per_second,
        }
    }

    /// True while at least one transfer is running: the idle timer's condition.
    #[must_use]
    pub fn has_active(&self) -> bool {
        self.jobs
            .lock()
            .unwrap()
            .iter()
            .any(|job| job.run.is_some())
    }

    /// Looks at every transfer: the state changes, progress and finished files the contract has
    /// the sidecar send. A finished download is hashed and marked with the Mark of the Web here.
    pub async fn tick(&self, now: Instant) -> Vec<ServerMessage> {
        let mut messages = Vec::new();
        let mut finished = Vec::new();

        {
            let mut jobs = self.jobs.lock().unwrap();
            for job in jobs.iter_mut() {
                let observed = job.observe(now);
                messages.extend(observed.messages);
                if let Some(path) = observed.completed {
                    finished.push((job.id.clone(), job.url.clone(), path, job.received));
                }
                if let Some((code, message)) = observed.failed {
                    messages.push(ServerMessage::Failed {
                        id: job.id.clone(),
                        code,
                        message,
                    });
                }
            }
        }

        for (id, url, path, bytes) in finished {
            let digest = sha256_of(path.clone()).await.unwrap_or_default();
            if let Ok(zone) = fpm_dl_motw::ZoneTransfer::internet(&url)
                && let Err(error) = fpm_dl_motw::mark(&path, &zone)
            {
                eprintln!("fpm-downloads: could not mark {}: {error}", path.display());
            }
            messages.push(ServerMessage::Completed {
                id,
                path: path.to_string_lossy().into_owned(),
                bytes: std::fs::metadata(&path).map_or(bytes, |m| m.len()),
                sha256: digest,
            });
        }

        if messages.is_empty() {
            return messages;
        }
        self.save();

        messages
    }

    /// Writes the queue file, if it said anything new.
    fn save(&self) {
        let items = self.list();
        let mut store = self.store.lock().unwrap();
        if store.items() == items.as_slice() {
            return;
        }
        store.replace_items(items);
        if let Err(error) = store.save() {
            eprintln!("fpm-downloads: the queue was not saved: {error}");
        }
    }

    fn options(
        &self,
        limits: &Limits,
        checksum: Option<&str>,
        connections: Option<u32>,
    ) -> Options {
        Options {
            max_connections: connections
                .unwrap_or(limits.max_connections)
                .clamp(1, mdm_engine::download::MAX_CONNECTIONS_UNLOCKED),
            speed_limit: None,
            global: Some(self.global.clone()),
            checksum: checksum.and_then(mdm_engine::verify::Hash::parse),
            ..Options::default()
        }
    }
}

fn find<'a>(jobs: &'a mut [Job], id: &str) -> Result<&'a mut Job, Refusal> {
    jobs.iter_mut()
        .find(|job| job.id == id)
        .ok_or_else(|| Refusal::new(ErrorCode::NotFound, "no download carries that id"))
}

/// A file name the client asked for: a plain name inside the folder, never a path.
fn check_name(name: &str) -> Result<(), Refusal> {
    let refused = name.is_empty()
        || name.len() > 255
        || name.chars().any(char::is_control)
        || name.contains(['/', '\\'])
        || name == "."
        || name == "..";

    if refused {
        return Err(Refusal::new(
            ErrorCode::BadPath,
            "the name is not a plain file name inside the folder",
        ));
    }

    Ok(())
}

fn new_id() -> String {
    let mut bytes = [0_u8; 8];
    if getrandom::fill(&mut bytes).is_err() {
        return format!("{:016x}", std::process::id());
    }

    hex::encode(bytes)
}

/// The finished file's SHA-256, read off the task pool so a large file does not stall the queue.
async fn sha256_of(path: PathBuf) -> Option<String> {
    tokio::task::spawn_blocking(move || {
        use std::io::Read as _;

        let mut file = std::fs::File::open(&path).ok()?;
        let mut hasher = sha2::Sha256::new();
        let mut buffer = vec![0_u8; 64 * 1024];
        loop {
            let read = file.read(&mut buffer).ok()?;
            if read == 0 {
                break;
            }
            hasher.update(&buffer[..read]);
        }
        Some(hex::encode(hasher.finalize()))
    })
    .await
    .ok()
    .flatten()
}
