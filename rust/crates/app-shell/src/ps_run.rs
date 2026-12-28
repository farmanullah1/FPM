// SPDX-License-Identifier: GPL-3.0-or-later
//! Fixed-script PowerShell runner used by Toolbox launches, Capture & Act and notification
//! helpers (card V10-R3-12). No user text is inserted into a script; values travel as arguments.

use std::fs::File;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// Runs a fixed script through `powershell.exe -File` with a timeout. The script is written to a
/// temp file so arguments reach `$args` unchanged and never become part of the command text.
///
/// # Errors
///
/// Returns stderr, the timeout message, or the write/spawn error when the command fails.
pub(crate) fn run_powershell(
    script: &str,
    args: &[&str],
    timeout_secs: u64,
) -> Result<String, String> {
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_millis());
    let path = std::env::temp_dir().join(format!("fpm-script-{}-{millis}.ps1", std::process::id()));
    std::fs::write(&path, script).map_err(|error| error.to_string())?;
    let result = run_script_file(&path, args, timeout_secs);
    let _ = std::fs::remove_file(&path);
    result
}

fn run_script_file(
    path: &std::path::Path,
    args: &[&str],
    timeout_secs: u64,
) -> Result<String, String> {
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_millis());
    let stdout_path =
        std::env::temp_dir().join(format!("fpm-stdout-{}-{millis}.txt", std::process::id()));
    let stderr_path =
        std::env::temp_dir().join(format!("fpm-stderr-{}-{millis}.txt", std::process::id()));
    let stdout_file = File::create(&stdout_path).map_err(|error| error.to_string())?;
    let stderr_file = File::create(&stderr_path).map_err(|error| error.to_string())?;
    let mut command = Command::new("powershell.exe");
    command
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-File",
        ])
        .arg(path)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::from(stdout_file))
        .stderr(Stdio::from(stderr_file));
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    let mut child = command.spawn().map_err(|error| error.to_string())?;
    let deadline = Instant::now() + Duration::from_secs(timeout_secs);
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if Instant::now() >= deadline => {
                let _ = child.kill();
                let _ = std::fs::remove_file(&stdout_path);
                let _ = std::fs::remove_file(&stderr_path);
                return Err("powershell.exe timed out.".to_owned());
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(25)),
            Err(error) => return Err(error.to_string()),
        }
    }
    let status = child.wait().map_err(|error| error.to_string())?;
    let stdout = std::fs::read_to_string(&stdout_path).unwrap_or_default();
    let stderr = std::fs::read_to_string(&stderr_path).unwrap_or_default();
    let _ = std::fs::remove_file(&stdout_path);
    let _ = std::fs::remove_file(&stderr_path);
    let stdout = stdout.trim().to_owned();
    let stderr = stderr.trim().to_owned();
    if status.success() {
        Ok(stdout)
    } else if stderr.is_empty() {
        Err("The command failed.".to_owned())
    } else {
        Err(stderr)
    }
}

/// Starts a program or URI through the shell (`Start-Process`) with no window wait.
///
/// # Errors
///
/// Returns the PowerShell error text when the start fails.
pub(crate) fn start_process(target: &str) -> Result<(), String> {
    run_powershell("Start-Process -FilePath $args[0]", &[target], 20).map(|_| ())
}
