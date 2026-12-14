// SPDX-License-Identifier: GPL-3.0-or-later
//! The sidecar as the client meets it: a spawned `fpm-downloads`, its `ipc.json`, its pipe, and a
//! real transfer driven by the lab server on loopback. No Internet, no torrent, no real video.

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use fpm_dl_ipc::{
    ClientMessage, Discovery, DownloadKind, DownloadState, ServerMessage, parse_server, to_line,
};
use mdm_labserver::{Config, Faults, LabServer};
use sha2::Digest as _;
use tokio::net::windows::named_pipe::{ClientOptions, NamedPipeClient};

const WAIT: Duration = Duration::from_secs(30);

/// A spawned sidecar, killed when the test ends however it ends.
struct Sidecar {
    child: Child,
    dir: PathBuf,
}

impl Sidecar {
    fn start(dir: &Path) -> Self {
        let child = Command::new(env!("CARGO_BIN_EXE_fpm-downloads"))
            .env("FPM_DOWNLOADS_DIR", dir)
            // The pipe name is derived from the profile path, so two tests running at once would
            // fight over one name and the loser would exit 0 without a discovery file. A unique
            // profile per test gives each its own pipe.
            .env("USERPROFILE", dir)
            // The contract's 60 s would make a test wait a minute for the exit it is checking.
            .env("FPM_DOWNLOADS_IDLE_SECONDS", "3")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("the sidecar binary starts");

        Self {
            child,
            dir: dir.to_owned(),
        }
    }

    async fn discovery(&self) -> Discovery {
        let path = self.dir.join("ipc.json");
        for _ in 0..100 {
            if let Ok(discovery) = Discovery::read_from(&path) {
                return discovery;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        panic!("no discovery file at {}", path.display());
    }

    async fn wait_for_exit(&mut self) -> i32 {
        for _ in 0..200 {
            if let Some(status) = self.child.try_wait().expect("the child is waited on") {
                return status.code().unwrap_or(-1);
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        panic!("the sidecar did not exit");
    }
}

impl Drop for Sidecar {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

async fn read_line(client: &mut NamedPipeClient) -> String {
    use tokio::io::AsyncReadExt as _;

    let mut line = Vec::new();
    let mut byte = [0_u8; 1];
    loop {
        match client.read(&mut byte).await {
            Ok(0) | Err(_) if line.is_empty() => return String::new(),
            Ok(0) | Err(_) => break,
            Ok(_) if byte[0] == b'\n' => break,
            Ok(_) => line.push(byte[0]),
        }
    }

    String::from_utf8_lossy(&line).into_owned()
}

async fn send(client: &mut NamedPipeClient, message: &ClientMessage) {
    use tokio::io::AsyncWriteExt as _;

    client
        .write_all(to_line(message).as_bytes())
        .await
        .expect("the sidecar reads the command");
}

async fn connect(discovery: &Discovery) -> NamedPipeClient {
    for _ in 0..100 {
        if let Ok(client) = ClientOptions::new().open(&discovery.pipe) {
            return client;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("the pipe {} never opened", discovery.pipe);
}

/// `hello` → `init` → `ready`: the client's half of the handshake.
async fn handshake(client: &mut NamedPipeClient, discovery: &Discovery) {
    let hello = read_line(client).await;
    assert!(hello.contains("\"hello\""), "no hello: {hello}");
    send(
        client,
        &ClientMessage::Init {
            protocol: discovery.protocol,
            token: discovery.token.clone(),
        },
    )
    .await;
    let ready = read_line(client).await;
    assert!(ready.contains("\"ready\""), "no ready: {ready}");
}

async fn next(client: &mut NamedPipeClient) -> ServerMessage {
    let line = read_line(client).await;
    parse_server(&line).unwrap_or_else(|error| panic!("{error:?}: {line}"))
}

fn downloads_dir(folder: &Path) -> String {
    folder.to_string_lossy().into_owned()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_download_goes_from_add_to_a_marked_file() {
    let server = LabServer::start(Config {
        faults: Faults::parse("").expect("no faults"),
        ..Config::default()
    })
    .await
    .expect("the lab server starts");
    let workspace = tempfile::tempdir().expect("a temporary folder");
    let target = workspace.path().join("target");
    std::fs::create_dir_all(&target).expect("the download folder");

    let mut sidecar = Sidecar::start(&workspace.path().join("engine"));
    let discovery = sidecar.discovery().await;
    let mut client = connect(&discovery).await;
    handshake(&mut client, &discovery).await;

    let url = server.url("/gen/256K/f.bin?seed=2");
    send(
        &mut client,
        &ClientMessage::Add {
            url: url.clone(),
            dir: downloads_dir(&target),
            name: None,
            checksum: None,
            kind: DownloadKind::Http,
            connections: Some(2),
        },
    )
    .await;

    let id = match next(&mut client).await {
        ServerMessage::Added { id } => id,
        other => panic!("expected added, got {other:?}"),
    };

    // The sidecar's own ticker and engine do the work; the client only listens.
    let completed = tokio::time::timeout(WAIT, async {
        loop {
            if let ServerMessage::Completed {
                id: done,
                path,
                bytes,
                sha256,
            } = next(&mut client).await
                && done == id
            {
                return (path, bytes, sha256);
            }
        }
    })
    .await
    .expect("the download completes");

    let (path, bytes, sha256) = completed;
    let file = PathBuf::from(&path);
    let data = std::fs::read(&file).expect("the finished file is there");
    assert_eq!(bytes, 256 * 1024);
    assert_eq!(bytes, u64::try_from(data.len()).expect("a length"));
    let mut want = vec![0_u8; data.len()];
    mdm_labserver::content::fill(2, 0, &mut want);
    assert!(data == want, "the bytes are the lab server's own");
    assert_eq!(
        sha256,
        hex::encode(sha2::Sha256::digest(&data)),
        "the digest is the file's"
    );

    let mark = fpm_dl_motw::read_mark(&file)
        .expect("the mark is readable")
        .expect("the finished file carries the mark Windows would give a browser's download");
    let rendered = mark.render();
    assert!(rendered.contains("[ZoneTransfer]"), "{rendered}");
    assert!(rendered.contains("ZoneId=3"), "{rendered}");
    assert!(rendered.contains("HostUrl="), "{rendered}");

    send(&mut client, &ClientMessage::List).await;
    match next(&mut client).await {
        ServerMessage::Items { items } => {
            assert_eq!(items.len(), 1);
            assert_eq!(items[0].state, DownloadState::Done);
            assert_eq!(items[0].received, bytes);
        }
        other => panic!("expected items, got {other:?}"),
    }

    assert!(
        server
            .log()
            .iter()
            .any(|entry| entry.path.contains("f.bin")),
        "the file was asked for"
    );

    send(&mut client, &ClientMessage::Shutdown).await;
    assert!(matches!(next(&mut client).await, ServerMessage::Bye));
    drop(client);

    assert_eq!(sidecar.wait_for_exit().await, 0, "shutdown exits 0");
    assert!(
        !workspace.path().join("engine").join("ipc.json").exists(),
        "the discovery file is removed"
    );
}

/// Waits for the next message of one kind, skipping the progress and state chatter about other
/// downloads.
async fn until<F>(client: &mut NamedPipeClient, mut pick: F) -> ServerMessage
where
    F: FnMut(&ServerMessage) -> bool,
{
    tokio::time::timeout(WAIT, async {
        loop {
            let message = next(client).await;
            if pick(&message) {
                return message;
            }
        }
    })
    .await
    .expect("the expected message arrives")
}

/// The queue's one item: its id and its name.
async fn single_item(client: &mut NamedPipeClient) -> (String, Option<String>) {
    send(client, &ClientMessage::List).await;
    match until(client, |m| matches!(m, ServerMessage::Items { .. })).await {
        ServerMessage::Items { items } => {
            assert_eq!(items.len(), 1, "one download, never two: {items:?}");
            (items[0].id.clone(), items[0].name.clone())
        }
        other => panic!("expected items, got {other:?}"),
    }
}

/// A download added without a name keeps its resume state under the *folder* key, because that is
/// its destination until the engine resolves a file name. Resuming used to look the state up by the
/// resolved file name, miss it, and start a second transfer beside the partial file, so the user saw
/// `r (1).bin` and two rows for one download.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_paused_download_resumes_into_the_file_it_started() {
    let server = LabServer::start(Config {
        // 64 KiB/s, so 2 MiB lasts long enough to be paused in the middle.
        faults: Faults::parse("rate=64K").expect("a rate fault"),
        ..Config::default()
    })
    .await
    .expect("the lab server starts");

    let workspace = tempfile::tempdir().expect("a temporary folder");
    let target = workspace.path().join("target");
    std::fs::create_dir_all(&target).expect("the download folder");

    let sidecar = Sidecar::start(&workspace.path().join("engine"));
    let discovery = sidecar.discovery().await;
    let mut client = connect(&discovery).await;
    handshake(&mut client, &discovery).await;

    send(
        &mut client,
        &ClientMessage::Add {
            url: server.url("/gen/2M/r.bin"),
            dir: downloads_dir(&target),
            name: None,
            checksum: None,
            kind: DownloadKind::Http,
            connections: None,
        },
    )
    .await;

    let id = match until(&mut client, |m| matches!(m, ServerMessage::Added { .. })).await {
        ServerMessage::Added { id } => id,
        other => panic!("expected added, got {other:?}"),
    };

    // Only stop it once it is really transferring.
    until(
        &mut client,
        |m| matches!(m, ServerMessage::Progress { received, .. } if *received > 0),
    )
    .await;

    send(&mut client, &ClientMessage::Pause { id: id.clone() }).await;
    until(&mut client, |m| {
        matches!(
            m,
            ServerMessage::State {
                state: DownloadState::Paused,
                ..
            }
        )
    })
    .await;

    let (paused_id, paused_name) = single_item(&mut client).await;
    assert_eq!(paused_id, id);
    assert_eq!(
        paused_name.as_deref(),
        Some("r.bin"),
        "the row keeps the link's own name"
    );

    send(&mut client, &ClientMessage::Resume { id: id.clone() }).await;
    until(&mut client, |m| matches!(m, ServerMessage::State { .. })).await;

    // Let the engine open its next segment, then read the queue again.
    tokio::time::sleep(Duration::from_secs(1)).await;
    let (resumed_id, resumed_name) = single_item(&mut client).await;
    assert_eq!(resumed_id, id, "resume continues the same job");
    assert_eq!(
        resumed_name.as_deref(),
        Some("r.bin"),
        "and writes the file it started, not a numbered copy"
    );
    assert!(
        !target.join("r (1).bin").exists(),
        "nothing is written beside the file it is continuing"
    );

    send(&mut client, &ClientMessage::Shutdown).await;
    assert!(matches!(next(&mut client).await, ServerMessage::Bye));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_wrong_token_is_refused_and_the_engine_stays_up() {
    let workspace = tempfile::tempdir().expect("a temporary folder");
    let sidecar = Sidecar::start(&workspace.path().join("engine"));
    let discovery = sidecar.discovery().await;

    let mut client = connect(&discovery).await;
    let hello = read_line(&mut client).await;
    assert!(hello.contains("\"hello\""), "{hello}");
    send(
        &mut client,
        &ClientMessage::Init {
            protocol: discovery.protocol,
            token: "nope".to_owned(),
        },
    )
    .await;
    assert!(
        read_line(&mut client).await.is_empty(),
        "a refusal is the connection closing"
    );
    drop(client);

    // The sidecar is still serving: a second, honest client gets through.
    let mut client = connect(&discovery).await;
    handshake(&mut client, &discovery).await;
    send(&mut client, &ClientMessage::List).await;
    assert!(matches!(
        next(&mut client).await,
        ServerMessage::Items { .. }
    ));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn another_protocol_number_ends_the_sidecar_with_three() {
    let workspace = tempfile::tempdir().expect("a temporary folder");
    let mut sidecar = Sidecar::start(&workspace.path().join("engine"));
    let discovery = sidecar.discovery().await;

    let mut client = connect(&discovery).await;
    let _hello = read_line(&mut client).await;
    // `parse_client` only reads what the real client sends: the protocol goes as the engine's own
    // number plus one, which is what a half-upgraded install looks like.
    let line = to_line(&serde_json::json!({
        "type": "init",
        "protocol": discovery.protocol + 1,
        "token": discovery.token,
    }));
    {
        use tokio::io::AsyncWriteExt as _;
        client.write_all(line.as_bytes()).await.expect("written");
    }
    drop(client);

    assert_eq!(
        sidecar.wait_for_exit().await,
        3,
        "a protocol mismatch is exit 3"
    );
}
