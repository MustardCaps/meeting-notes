//! System audio through the bundled ScreenCaptureKit helper (see `helpers/system-audio/main.swift`).
//!
//! The helper runs as a child process. It writes mono 48 kHz float32 to its stdout. A reader
//! thread converts that to 16 kHz i16 and sends it to the recording thread, which mixes it with
//! the microphone. Closing the helper's stdin tells it to stop.

use crate::audio::recorder::Msg;
use crate::audio::resample::{Resampler, TARGET_RATE};
use std::io::{BufRead, BufReader, Read};
use std::path::Path;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Sender};
use std::thread::JoinHandle;
use std::time::Duration;

/// File name of the helper inside the app's resource directory.
pub const HELPER_NAME: &str = "system-audio-capture";
/// Sample rate the helper writes.
const HELPER_RATE: u32 = 48_000;
/// Exit status the helper uses when Screen & System Audio Recording is not allowed.
const PERMISSION_EXIT: i32 = 3;
const STARTUP_TIMEOUT: Duration = Duration::from_secs(8);
const PERMISSION_MESSAGE: &str = "Meeting Notes needs Screen & System Audio Recording access to capture other people's audio. Allow it in System Settings → Privacy & Security → Screen & System Audio Recording, then quit and reopen Meeting Notes.";

/// Whether the helper can capture right now. Runs `--check`, which captures nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Access {
    Granted,
    Denied,
    Unavailable,
}

pub fn access(helper: &Path) -> Access {
    if !helper.is_file() {
        return Access::Unavailable;
    }
    match Command::new(helper)
        .arg("--check")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .ok()
        .and_then(|s| s.code())
    {
        Some(0) => Access::Granted,
        Some(PERMISSION_EXIT) => Access::Denied,
        _ => Access::Unavailable,
    }
}

/// A running helper. Dropping it without calling `stop` kills the helper.
pub struct SystemStream {
    child: Child,
    stdin: Option<ChildStdin>,
    reader: Option<JoinHandle<()>>,
}

/// Starts the helper and waits until it reports `ready`. Samples go to `tx` as `Msg::System`.
pub fn start(helper: &Path, tx: Sender<Msg>) -> Result<SystemStream, String> {
    if !helper.is_file() {
        return Err("System audio is not available in this build.".into());
    }
    let mut child = Command::new(helper)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Could not start system audio capture: {e}"))?;

    let stdin = child.stdin.take();
    let stdout = child
        .stdout
        .take()
        .ok_or("system audio output is missing")?;
    let stderr = child
        .stderr
        .take()
        .ok_or("system audio errors are missing")?;

    // Status lines from the helper. The first one decides whether startup succeeded.
    let (ready_tx, ready_rx) = mpsc::channel::<Result<(), String>>();
    std::thread::Builder::new()
        .name("system-audio-status".into())
        .spawn(move || {
            let mut sent = false;
            for line in BufReader::new(stderr).lines().map_while(Result::ok) {
                if !sent {
                    sent = true;
                    let outcome = if line == "ready" {
                        Ok(())
                    } else if line.starts_with("permission:") {
                        Err(PERMISSION_MESSAGE.to_string())
                    } else {
                        Err(line.trim_start_matches("error: ").to_string())
                    };
                    let _ = ready_tx.send(outcome);
                } else {
                    eprintln!("meeting-notes: system audio: {line}");
                }
            }
            if !sent {
                let _ = ready_tx.send(Err("System audio stopped before it started.".into()));
            }
        })
        .map_err(|e| e.to_string())?;

    match ready_rx.recv_timeout(STARTUP_TIMEOUT) {
        Ok(Ok(())) => {}
        Ok(Err(message)) => {
            let _ = child.kill();
            let _ = child.wait();
            return Err(message);
        }
        Err(_) => {
            let _ = child.kill();
            let _ = child.wait();
            return Err("System audio did not start in time.".into());
        }
    }

    let reader = std::thread::Builder::new()
        .name("system-audio-reader".into())
        .spawn(move || read_samples(stdout, &tx))
        .map_err(|e| e.to_string())?;

    Ok(SystemStream {
        child,
        stdin,
        reader: Some(reader),
    })
}

/// Reads float32 samples until the helper closes stdout, resampling them to 16 kHz.
fn read_samples(mut stdout: impl Read, tx: &Sender<Msg>) {
    let mut resampler = Resampler::new(HELPER_RATE, TARGET_RATE);
    let mut buf = vec![0u8; 16 * 1024];
    // A read can end in the middle of a 4-byte sample. Keep the leftover bytes for the next read.
    let mut carry: Vec<u8> = Vec::new();
    loop {
        let n = match stdout.read(&mut buf) {
            Ok(0) | Err(_) => break,
            Ok(n) => n,
        };
        carry.extend_from_slice(&buf[..n]);
        let whole = carry.len() / 4 * 4;
        let floats: Vec<f32> = carry[..whole]
            .as_chunks::<4>()
            .0
            .iter()
            .map(|b| f32::from_le_bytes(*b))
            .collect();
        carry.drain(..whole);
        let out = resampler.push(&floats);
        if !out.is_empty() && tx.send(Msg::System(out)).is_err() {
            break;
        }
    }
}

impl SystemStream {
    /// Closes the helper's input so it stops, then waits for every sample to reach the channel.
    pub fn stop(mut self) {
        drop(self.stdin.take());
        let _ = self.child.wait();
        if let Some(reader) = self.reader.take() {
            let _ = reader.join();
        }
    }
}

impl Drop for SystemStream {
    fn drop(&mut self) {
        if matches!(self.child.try_wait(), Ok(None)) {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_helper_is_unavailable() {
        let dir = tempfile::tempdir().unwrap();
        let missing = dir.path().join("nope");
        assert_eq!(access(&missing), Access::Unavailable);
        let (tx, _rx) = mpsc::channel();
        assert!(start(&missing, tx).is_err());
    }

    #[test]
    fn reader_converts_float_bytes_to_16k_samples() {
        // One second of 48 kHz constant 0.5 as float32 LE, in a cursor.
        let mut bytes = Vec::new();
        for _ in 0..48_000 {
            bytes.extend_from_slice(&0.5_f32.to_le_bytes());
        }
        let (tx, rx) = mpsc::channel();
        read_samples(std::io::Cursor::new(bytes), &tx);
        drop(tx);
        let total: usize = rx
            .iter()
            .map(|m| match m {
                Msg::System(s) => s.len(),
                _ => 0,
            })
            .sum();
        assert!((15_990..=16_010).contains(&total), "got {total} samples");
    }
}
