// SPDX-License-Identifier: GPL-3.0-or-later
//! The server side of the pipe: one instance, one connection, one JSON object per line.

use std::io;

use fpm_dl_framing::MAX_MESSAGE;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::windows::named_pipe::{NamedPipeServer, ServerOptions};

/// The largest chunk read from the pipe at a time; a line may span several of them.
const READ_CHUNK: usize = 8 * 1024;

/// Why a connection stopped being readable.
#[derive(Debug)]
pub enum PipeError {
    /// The line passed [`MAX_MESSAGE`]; the contract closes the connection instead of buffering it.
    TooLong,
    /// The bytes are not valid UTF-8.
    NotUtf8,
    /// The operating system reported an error.
    Io(io::Error),
}

impl std::fmt::Display for PipeError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TooLong => formatter.write_str("the message is longer than 1 MiB"),
            Self::NotUtf8 => formatter.write_str("the message is not valid UTF-8"),
            Self::Io(error) => write!(formatter, "the pipe failed: {error}"),
        }
    }
}

impl std::error::Error for PipeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            _ => None,
        }
    }
}

impl From<io::Error> for PipeError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

/// The listening end of `\\.\pipe\fpm-downloads-<sid-hash>`.
///
/// Exactly one instance exists at a time, as the contract requires; the instance for the next
/// client is created by the next [`PipeServer::accept`], so a second client waits rather than being
/// served in parallel.
#[derive(Debug)]
pub struct PipeServer {
    name: String,
    /// The instance the first client attaches to. It is created by [`PipeServer::bind`] and kept,
    /// because a dropped instance releases the name and lets a second process claim it.
    current: Option<NamedPipeServer>,
}

impl PipeServer {
    /// Claims `name` for this process.
    ///
    /// # Errors
    ///
    /// The operating system's error, including the case where another process already owns the
    /// name — which is how a squatted pipe is refused instead of joined.
    pub fn bind(name: impl Into<String>) -> io::Result<Self> {
        let name = name.into();

        // `first_pipe_instance` claims the name: a second sidecar, or another process squatting on
        // it, gets an error instead of a share of the connections. The instance is kept, because
        // dropping it would release the name again.
        let instance = ServerOptions::new()
            .first_pipe_instance(true)
            .create(&name)?;

        Ok(Self {
            name,
            current: Some(instance),
        })
    }

    /// The pipe name, for the discovery file.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Waits for the next client and returns the connection once it is attached.
    ///
    /// # Errors
    ///
    /// The operating system's error from creating the instance or accepting the client.
    pub async fn accept(&mut self) -> io::Result<PipeConnection> {
        let instance = match self.current.take() {
            Some(instance) => instance,
            None => ServerOptions::new().create(&self.name)?,
        };

        instance.connect().await?;

        Ok(PipeConnection {
            stream: instance,
            buffer: Vec::new(),
        })
    }
}

/// One attached client.
#[derive(Debug)]
pub struct PipeConnection {
    stream: NamedPipeServer,
    buffer: Vec<u8>,
}

impl PipeConnection {
    /// The next complete line, without its `\n`.
    ///
    /// # Errors
    ///
    /// [`PipeError::TooLong`] when a line grows past 1 MiB, [`PipeError::NotUtf8`] when the bytes are
    /// not UTF-8, and [`PipeError::Io`] when the pipe reports a read error. End of input is
    /// `Ok(None)`, which the caller treats as "the client left".
    pub async fn next_line(&mut self) -> Result<Option<String>, PipeError> {
        loop {
            if let Some(position) = self.buffer.iter().position(|byte| *byte == b'\n') {
                let mut line: Vec<u8> = self.buffer.drain(..=position).collect();
                line.pop();

                if line.last() == Some(&b'\r') {
                    line.pop();
                }

                if line.len() > MAX_MESSAGE {
                    self.buffer.clear();
                    return Err(PipeError::TooLong);
                }

                return String::from_utf8(line)
                    .map(Some)
                    .map_err(|_| PipeError::NotUtf8);
            }

            if self.buffer.len() > MAX_MESSAGE {
                self.buffer.clear();
                return Err(PipeError::TooLong);
            }

            let mut chunk = [0_u8; READ_CHUNK];

            let read = self.stream.read(&mut chunk).await?;

            if read == 0 {
                return Ok(None);
            }

            self.buffer.extend_from_slice(&chunk[..read]);
        }
    }

    /// Writes a message that already ends with the contract's newline, as `fpm_dl_ipc::to_line`
    /// produces. Use this rather than [`PipeConnection::send_line`] for protocol messages: adding a
    //// line to an already-terminated message would send an empty line, which a client reads as an
    /// empty answer.
    ///
    /// # Errors
    ///
    /// The operating system's error from writing.
    pub async fn send_message(&mut self, message: &str) -> io::Result<()> {
        self.stream.write_all(message.as_bytes()).await
    }

    /// Writes one line, adding the contract's newline and flushing it.
    ///
    /// # Errors
    ///
    /// The operating system's error from writing or flushing.
    pub async fn send_line(&mut self, text: &str) -> io::Result<()> {
        // One write for the whole line: a separate write of the newline can reach the client as its
        // own read, and `write_all` already hands the bytes to the pipe.
        let mut line = Vec::with_capacity(text.len() + 1);
        line.extend_from_slice(text.as_bytes());
        line.push(b'\n');
        self.stream.write_all(&line).await
    }
}
