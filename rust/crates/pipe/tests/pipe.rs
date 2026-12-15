// SPDX-License-Identifier: GPL-3.0-or-later
//! The contract's transport, exercised over a real Windows named pipe: the handshake, its refusals,
//! the 1 MiB line cap and the end of a connection.

#![cfg(windows)]

use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use fpm_dl_framing::MAX_MESSAGE;
use fpm_dl_pipe::{
    EXIT_PROTOCOL_MISMATCH, HandshakeError, PipeError, PipeServer, greet, greet_with,
};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::windows::named_pipe::ClientOptions;

static NEXT: AtomicU32 = AtomicU32::new(0);

fn unique_name() -> String {
    format!(
        r"\\.\pipe\fpm-dl-test-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    )
}

async fn read_line(client: &mut tokio::net::windows::named_pipe::NamedPipeClient) -> String {
    let mut line = Vec::new();
    let mut byte = [0_u8; 1];

    loop {
        let read = client.read(&mut byte).await.expect("readable");
        if read == 0 || byte[0] == b'\n' {
            break;
        }
        line.push(byte[0]);
    }

    String::from_utf8(line).expect("valid UTF-8")
}

/// Like [`read_line`], but a closed pipe is an empty line instead of a panic: a refusal is the
/// server hanging up, which is exactly what some tests expect to see.
async fn read_line_lenient(
    client: &mut tokio::net::windows::named_pipe::NamedPipeClient,
) -> String {
    let mut line = Vec::new();
    let mut byte = [0_u8; 1];

    loop {
        match client.read(&mut byte).await {
            Ok(0) | Err(_) => break,
            Ok(_) if byte[0] == b'\n' => break,
            Ok(_) => line.push(byte[0]),
        }
    }

    String::from_utf8_lossy(&line).into_owned()
}

async fn send(client: &mut tokio::net::windows::named_pipe::NamedPipeClient, line: &str) {
    client.write_all(line.as_bytes()).await.expect("written");
    client.write_all(b"\n").await.expect("written");
    client.flush().await.expect("flushed");
}

#[tokio::test]
async fn the_handshake_completes_with_the_right_token() {
    let name = unique_name();
    let mut server = PipeServer::bind(&name).expect("bound");
    let client = tokio::spawn(async move {
        let mut client = ClientOptions::new().open(&name).expect("connected");
        let hello = read_line(&mut client).await;
        send(
            &mut client,
            r#"{"type":"init","protocol":1,"token":"9f2c"}"#,
        )
        .await;
        let ready = read_line(&mut client).await;
        (hello, ready)
    });

    let mut connection = server.accept().await.expect("accepted");
    greet(&mut connection, "9f2c", "0.1.0", Duration::from_secs(5))
        .await
        .expect("greeted");

    let (hello, ready) = client.await.expect("client finished");
    assert!(hello.contains(r#""type":"hello""#), "{hello}");
    assert!(hello.contains(r#""protocol":1"#), "{hello}");
    assert!(hello.contains(r#""version":"0.1.0""#), "{hello}");
    assert!(ready.contains(r#""type":"ready""#), "{ready}");
}

#[tokio::test]
async fn a_wrong_token_ends_the_connection_without_ready() {
    let name = unique_name();
    let mut server = PipeServer::bind(&name).expect("bound");
    let client = tokio::spawn(async move {
        let mut client = ClientOptions::new().open(&name).expect("connected");
        let _ = read_line(&mut client).await;
        send(
            &mut client,
            r#"{"type":"init","protocol":1,"token":"guess"}"#,
        )
        .await;
        read_line_lenient(&mut client).await
    });

    let mut connection = server.accept().await.expect("accepted");
    let error = greet(&mut connection, "9f2c", "0.1.0", Duration::from_secs(5))
        .await
        .expect_err("refused");

    assert!(matches!(error, HandshakeError::Unauthorized), "{error}");
    assert_eq!(
        error.exit_code(),
        0,
        "a wrong token keeps the engine running"
    );

    // The engine closes the connection after a refusal, so the client sees the end of the pipe and
    // never a `ready`.
    drop(connection);

    let after = client.await.expect("client finished");
    assert!(!after.contains("ready"), "nothing is confirmed: {after}");
}

#[tokio::test]
async fn another_protocol_is_reported_and_exits_three() {
    let name = unique_name();
    let mut server = PipeServer::bind(&name).expect("bound");
    let client = tokio::spawn(async move {
        let mut client = ClientOptions::new().open(&name).expect("connected");
        let _ = read_line(&mut client).await;
        send(
            &mut client,
            r#"{"type":"init","protocol":2,"token":"9f2c"}"#,
        )
        .await;
    });

    let mut connection = server.accept().await.expect("accepted");
    let error = greet(&mut connection, "9f2c", "0.1.0", Duration::from_secs(5))
        .await
        .expect_err("refused");

    match error {
        HandshakeError::Protocol { client, ours } => {
            assert_eq!((client, ours), (2, 1));
        }
        other => panic!("expected a protocol refusal, got {other}"),
    }
    assert_eq!(error.exit_code(), EXIT_PROTOCOL_MISMATCH);
    assert_eq!(EXIT_PROTOCOL_MISMATCH, 3);

    client.await.expect("client finished");
}

#[tokio::test]
async fn silence_is_a_timeout() {
    let name = unique_name();
    let mut server = PipeServer::bind(&name).expect("bound");
    let client = tokio::spawn(async move {
        let _client = ClientOptions::new().open(&name).expect("connected");
        tokio::time::sleep(Duration::from_millis(600)).await;
    });

    let mut connection = server.accept().await.expect("accepted");
    let error = greet(&mut connection, "9f2c", "0.1.0", Duration::from_millis(100))
        .await
        .expect_err("refused");

    assert!(matches!(error, HandshakeError::Timeout), "{error}");
    client.await.expect("client finished");
}

#[tokio::test]
async fn a_command_instead_of_init_is_refused() {
    let name = unique_name();
    let mut server = PipeServer::bind(&name).expect("bound");
    let client = tokio::spawn(async move {
        let mut client = ClientOptions::new().open(&name).expect("connected");
        let _ = read_line(&mut client).await;
        send(&mut client, r#"{"type":"list"}"#).await;
    });

    let mut connection = server.accept().await.expect("accepted");
    let error = greet(&mut connection, "9f2c", "0.1.0", Duration::from_secs(5))
        .await
        .expect_err("refused");

    assert!(matches!(error, HandshakeError::BadInit), "{error}");
    client.await.expect("client finished");
}

#[tokio::test]
async fn greet_with_our_own_number_can_be_asked_for_explicitly() {
    let name = unique_name();
    let mut server = PipeServer::bind(&name).expect("bound");
    let client = tokio::spawn(async move {
        let mut client = ClientOptions::new().open(&name).expect("connected");
        let hello = read_line(&mut client).await;
        send(&mut client, r#"{"type":"init","protocol":7,"token":"t"}"#).await;
        let ready = read_line(&mut client).await;
        (hello, ready)
    });

    let mut connection = server.accept().await.expect("accepted");
    greet_with(&mut connection, "t", "0.1.0", 7, Duration::from_secs(5))
        .await
        .expect("greeted with protocol 7");

    let (hello, ready) = client.await.expect("client finished");
    assert!(hello.contains(r#""protocol":7"#), "{hello}");
    assert!(ready.contains(r#""type":"ready""#), "{ready}");
}

#[tokio::test]
async fn a_line_over_the_cap_is_refused_and_the_buffer_dropped() {
    let name = unique_name();
    let mut server = PipeServer::bind(&name).expect("bound");
    let client = tokio::spawn(async move {
        let mut client = ClientOptions::new().open(&name).expect("connected");
        client
            .write_all(&vec![b'a'; MAX_MESSAGE + 2])
            .await
            .expect("written");
        client.flush().await.expect("flushed");
    });

    let mut connection = server.accept().await.expect("accepted");
    let error = connection.next_line().await.expect_err("too long");

    assert!(matches!(error, PipeError::TooLong), "{error}");
    client.await.expect("client finished");
}

#[tokio::test]
async fn the_end_of_the_connection_is_not_an_error() {
    let name = unique_name();
    let mut server = PipeServer::bind(&name).expect("bound");
    let client = tokio::spawn(async move {
        let client = ClientOptions::new().open(&name).expect("connected");
        drop(client);
    });

    let mut connection = server.accept().await.expect("accepted");

    assert_eq!(connection.next_line().await.expect("no error"), None);
    client.await.expect("client finished");
}

#[tokio::test]
async fn crlf_is_accepted_and_stripped() {
    let name = unique_name();
    let mut server = PipeServer::bind(&name).expect("bound");
    let client = tokio::spawn(async move {
        let mut client = ClientOptions::new().open(&name).expect("connected");
        client
            .write_all(b"{\"type\":\"list\"}\r\n")
            .await
            .expect("written");
        client.flush().await.expect("flushed");
    });

    let mut connection = server.accept().await.expect("accepted");

    assert_eq!(
        connection.next_line().await.expect("readable"),
        Some("{\"type\":\"list\"}".to_owned())
    );
    client.await.expect("client finished");
}

#[tokio::test]
async fn a_name_another_process_already_owns_is_refused() {
    let name = unique_name();
    let _first = PipeServer::bind(&name).expect("first bound");
    let second = PipeServer::bind(&name);

    let error = second.expect_err("a squatted pipe must not be joined");
    assert!(
        error.raw_os_error().is_some(),
        "the Windows error is kept: {error}"
    );
}

#[tokio::test]
async fn two_writes_in_a_row_reach_the_client() {
    let name = unique_name();
    let mut server = PipeServer::bind(&name).expect("bound");
    let client = tokio::spawn(async move {
        let mut client = ClientOptions::new().open(&name).expect("connected");
        let first = read_line(&mut client).await;
        let second = read_line(&mut client).await;
        (first, second)
    });

    let mut connection = server.accept().await.expect("accepted");
    connection.send_line("one").await.expect("first write");
    connection.send_line("two").await.expect("second write");

    assert_eq!(
        client.await.expect("client finished"),
        ("one".to_owned(), "two".to_owned())
    );
}

#[tokio::test]
async fn a_write_after_a_read_reaches_the_client() {
    let name = unique_name();
    let mut server = PipeServer::bind(&name).expect("bound");
    let client = tokio::spawn(async move {
        let mut client = ClientOptions::new().open(&name).expect("connected");
        send(&mut client, "ping").await;
        read_line(&mut client).await
    });

    let mut connection = server.accept().await.expect("accepted");
    let line = connection.next_line().await.expect("readable");
    assert_eq!(line.as_deref(), Some("ping"));
    connection.send_line("pong").await.expect("reply");

    assert_eq!(client.await.expect("client finished"), "pong");
}
