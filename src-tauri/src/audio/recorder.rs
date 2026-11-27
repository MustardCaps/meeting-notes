//! Microphone capture, optionally mixed with system audio, on a dedicated thread.
//!
//! cpal streams are not `Send` on macOS, so the thread that builds the stream also owns it.
//! The audio callback forwards mono f32 chunks over a channel. The thread resamples them, mixes
//! in system audio when it is on (see `audio::system` and `audio::mix`), and appends i16 PCM to
//! `temp/`, so the audio so far survives a crash.

use crate::audio::{
    mix::Mixer,
    resample::{Resampler, TARGET_RATE},
    system::{self, SystemStream},
    wav,
};
use crate::error::AppError;
use crate::paths::DataPaths;
use crate::storage::{new_id, now};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{
    FromSample, InputCallbackInfo, Sample, SampleFormat, SizedSample, Stream, StreamConfig,
};
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::JoinHandle;

/// Prefix of the marker files in `temp/` that describe an in-progress recording.
pub const MARKER_PREFIX: &str = "recording-";

/// Written to `temp/` when a recording starts and removed once its audio is safely in `audio/`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Marker {
    pub meeting_id: String,
    pub started_at: String,
    /// File name of the PCM inside `temp/`.
    pub pcm: String,
    /// Set once the PCM is saved to the library as a WAV (path relative to the data dir), so a
    /// recording whose meeting link failed can be linked again from the WAV.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wav: Option<String>,
    /// Sample count of the saved WAV. Set together with `wav`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub samples: Option<u64>,
}

/// Writes a marker through a temporary file and a rename, so a crash never leaves half of one.
pub fn write_marker(marker_path: &Path, marker: &Marker) -> Result<(), AppError> {
    let bytes = serde_json::to_vec(marker).map_err(|e| AppError::Invalid(e.to_string()))?;
    let partial = marker_path.with_extension("json.partial");
    std::fs::write(&partial, bytes)?;
    std::fs::rename(&partial, marker_path)?;
    Ok(())
}

/// Whether system audio is part of a recording.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SystemAudio {
    /// The user turned it off for this recording.
    Off,
    /// Captured and mixed in.
    On,
    /// Wanted but could not start. The reason is in `ActiveRecording::system_note`.
    Unavailable,
}

/// The microphone-only and system-only audio of a recording, kept as separate PCM files while
/// recording so each can be transcribed and labelled "Me" or "Other".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tracks {
    pub mic: PathBuf,
    pub system: PathBuf,
}

/// What the capture thread reports when it stops.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Finished {
    pub samples: u64,
    /// Loudest absolute sample value. Zero means the microphone delivered only silence.
    pub peak: f32,
    /// Loudest absolute system-audio sample. Zero while system audio was on means none arrived.
    pub system_peak: f32,
}

/// Messages to the capture thread. `Audio` is microphone audio at the device rate. `System` is
/// system audio already resampled to 16 kHz i16.
pub(crate) enum Msg {
    Audio(Vec<f32>),
    System(Vec<i16>),
    Stop(Sender<Result<Finished, String>>),
}

/// What the capture thread reports once the microphone (and system audio, if asked) is running.
struct Startup {
    system: SystemAudio,
    system_note: Option<String>,
    /// The separate track files, when they were asked for and system audio is running.
    tracks: Option<Tracks>,
}

pub struct ActiveRecording {
    pub meeting_id: String,
    pub started_at: String,
    pub pcm_path: PathBuf,
    pub system_audio: SystemAudio,
    /// Why system audio is unavailable, when it is.
    pub system_note: Option<String>,
    /// The separate track files, when speaker labels were asked for and system audio is on.
    pub tracks: Option<Tracks>,
    marker_path: PathBuf,
    marker: Marker,
    tx: Sender<Msg>,
    thread: Option<JoinHandle<()>>,
}

/// Starts recording into `temp/`. Returns once the microphone is open, or the reason it is not.
///
/// `system_helper` is the path to the system audio helper, or `None` to record the microphone
/// only. If the helper cannot start, recording continues with the microphone alone and the
/// reason is returned in `system_note`.
pub fn start(
    paths: &DataPaths,
    meeting_id: &str,
    system_helper: Option<PathBuf>,
    labels: bool,
) -> Result<ActiveRecording, AppError> {
    let uuid = new_id();
    let track_pcm = labels.then(|| Tracks {
        mic: paths.temp.join(format!("{uuid}-mic.pcm")),
        system: paths.temp.join(format!("{uuid}-system.pcm")),
    });
    let pcm_name = format!("{uuid}.pcm");
    let pcm_path = paths.temp.join(&pcm_name);
    let marker_path = paths.temp.join(format!("{MARKER_PREFIX}{uuid}.json"));
    let started_at = now();

    let marker = Marker {
        meeting_id: meeting_id.to_string(),
        started_at: started_at.clone(),
        pcm: pcm_name,
        wav: None,
        samples: None,
    };
    write_marker(&marker_path, &marker)?;

    let (tx, rx) = mpsc::channel::<Msg>();
    let (ready_tx, ready_rx) = mpsc::channel::<Result<Startup, String>>();
    let thread_pcm = pcm_path.clone();
    let thread_tx = tx.clone();
    let handle = std::thread::Builder::new()
        .name("mic-capture".into())
        .spawn(move || {
            capture_thread(
                thread_pcm,
                thread_tx,
                rx,
                ready_tx,
                system_helper,
                track_pcm,
            )
        })?;

    let ready = ready_rx
        .recv()
        .unwrap_or_else(|_| Err("the capture thread stopped during startup".into()));
    let startup = match ready {
        Ok(startup) => startup,
        Err(message) => {
            let _ = handle.join();
            let _ = std::fs::remove_file(&marker_path);
            let _ = std::fs::remove_file(&pcm_path);
            return Err(AppError::Invalid(message));
        }
    };

    Ok(ActiveRecording {
        meeting_id: meeting_id.to_string(),
        started_at,
        pcm_path,
        system_audio: startup.system,
        system_note: startup.system_note,
        tracks: startup.tracks,
        marker_path,
        marker,
        tx,
        thread: Some(handle),
    })
}

impl ActiveRecording {
    /// Stops capture, flushes the PCM file, and returns the totals. The marker is left in place
    /// so the caller can remove it only after the audio has been moved into the library.
    pub fn stop(mut self) -> Result<Finished, String> {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.tx
            .send(Msg::Stop(reply_tx))
            .map_err(|_| "the recording thread is no longer running".to_string())?;
        let result = reply_rx
            .recv()
            .map_err(|_| "the recording thread stopped without a result".to_string())?;
        if let Some(handle) = self.thread.take() {
            let _ = handle.join();
        }
        result
    }

    pub fn marker_path(&self) -> &Path {
        &self.marker_path
    }

    pub fn marker(&self) -> &Marker {
        &self.marker
    }
}

/// Mixes both sources and appends the result to the temp file.
struct Sink {
    writer: BufWriter<File>,
    mic: Resampler,
    mix: Mixer,
    samples: u64,
    peak: f32,
    system_peak: f32,
    error: Option<String>,
    /// Microphone-only and system-only tracks, when they are being kept.
    mic_track: Option<BufWriter<File>>,
    sys_track: Option<BufWriter<File>>,
    /// Samples written so far to each track. The system track is padded with silence to stay on
    /// the microphone's clock, because system audio can pause during quiet passages.
    mic_written: u64,
    sys_written: u64,
}

/// Writes samples to a track file, if there is one. The first write error is kept.
fn write_track(track: &mut Option<BufWriter<File>>, error: &mut Option<String>, samples: &[i16]) {
    let Some(writer) = track else { return };
    for s in samples {
        if let Err(e) = writer.write_all(&s.to_le_bytes()) {
            error.get_or_insert(e.to_string());
            return;
        }
    }
}

impl Sink {
    fn feed_mic(&mut self, chunk: &[f32]) {
        let resampled = self.mic.push(chunk);
        write_track(&mut self.mic_track, &mut self.error, &resampled);
        self.mic_written += resampled.len() as u64;
        self.mix.push_mic(&resampled);
        self.write_ready(false);
    }

    /// Pads the system track with silence up to the microphone's position.
    fn pad_system_track(&mut self) {
        let gap = self.mic_written.saturating_sub(self.sys_written) as usize;
        if gap > 0 && self.sys_track.is_some() {
            write_track(&mut self.sys_track, &mut self.error, &vec![0i16; gap]);
            self.sys_written += gap as u64;
        }
    }

    fn feed_system(&mut self, chunk: &[i16]) {
        for s in chunk {
            self.system_peak = self.system_peak.max(f32::from(s.unsigned_abs()) / 32_768.0);
        }
        self.pad_system_track();
        write_track(&mut self.sys_track, &mut self.error, chunk);
        self.sys_written += chunk.len() as u64;
        self.mix.push_system(chunk);
        self.write_ready(false);
    }

    fn write_ready(&mut self, flush: bool) {
        for s in self.mix.drain(flush) {
            if let Err(e) = self.writer.write_all(&s.to_le_bytes()) {
                self.error.get_or_insert(e.to_string());
            }
            self.samples += 1;
            self.peak = self.peak.max(f32::from(s.unsigned_abs()) / 32_768.0);
        }
    }

    fn handle(&mut self, msg: Msg) {
        match msg {
            Msg::Audio(chunk) => self.feed_mic(&chunk),
            Msg::System(chunk) => self.feed_system(&chunk),
            Msg::Stop(_) => {}
        }
    }

    fn finish(mut self) -> Result<Finished, String> {
        self.write_ready(true);
        self.pad_system_track();
        if let Some(e) = self.error.take() {
            return Err(format!("could not write the recording: {e}"));
        }
        for track in [&mut self.mic_track, &mut self.sys_track]
            .into_iter()
            .flatten()
        {
            track
                .flush()
                .map_err(|e| format!("could not save the recording: {e}"))?;
        }
        self.writer
            .flush()
            .and_then(|_| self.writer.get_ref().sync_all())
            .map_err(|e| format!("could not save the recording: {e}"))?;
        Ok(Finished {
            samples: self.samples,
            peak: self.peak,
            system_peak: self.system_peak,
        })
    }
}

fn capture_thread(
    pcm_path: PathBuf,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
    ready: Sender<Result<Startup, String>>,
    system_helper: Option<PathBuf>,
    track_pcm: Option<Tracks>,
) {
    let (stream, device_rate) = match open_microphone(tx.clone()) {
        Ok(v) => v,
        Err(e) => {
            let _ = ready.send(Err(e));
            return;
        }
    };
    let file = match File::create(&pcm_path) {
        Ok(f) => f,
        Err(e) => {
            let _ = ready.send(Err(format!("could not create the recording file: {e}")));
            return;
        }
    };

    let (system_stream, startup) = match system_helper {
        None => (
            None,
            Startup {
                system: SystemAudio::Off,
                system_note: None,
                tracks: None,
            },
        ),
        Some(helper) => match system::start(&helper, tx.clone()) {
            Ok(stream) => (
                Some(stream),
                Startup {
                    system: SystemAudio::On,
                    system_note: None,
                    tracks: None,
                },
            ),
            Err(note) => (
                None,
                Startup {
                    system: SystemAudio::Unavailable,
                    system_note: Some(note),
                    tracks: None,
                },
            ),
        },
    };

    // The separate tracks are kept only when system audio is running; otherwise there is nothing
    // to label "Other".
    let mut kept_tracks = None;
    let (mic_track, sys_track) = match (startup.system, track_pcm) {
        (SystemAudio::On, Some(t)) => match (File::create(&t.mic), File::create(&t.system)) {
            (Ok(m), Ok(s)) => {
                kept_tracks = Some(t);
                (Some(BufWriter::new(m)), Some(BufWriter::new(s)))
            }
            _ => (None, None),
        },
        _ => (None, None),
    };
    let startup = Startup {
        tracks: kept_tracks,
        ..startup
    };

    let mut sink = Sink {
        writer: BufWriter::new(file),
        mic: Resampler::new(device_rate, TARGET_RATE),
        mix: Mixer::new(startup.system == SystemAudio::On),
        samples: 0,
        peak: 0.0,
        system_peak: 0.0,
        error: None,
        mic_track,
        sys_track,
        mic_written: 0,
        sys_written: 0,
    };
    let _ = ready.send(Ok(startup));

    let mut system_stream: Option<SystemStream> = system_stream;
    while let Ok(msg) = rx.recv() {
        match msg {
            Msg::Stop(reply) => {
                drop(stream); // no more microphone callbacks after this
                if let Some(s) = system_stream.take() {
                    s.stop(); // sends the last system samples before returning
                }
                while let Ok(queued) = rx.try_recv() {
                    sink.handle(queued);
                }
                let _ = reply.send(sink.finish());
                return;
            }
            other => sink.handle(other),
        }
    }
}

fn open_microphone(tx: Sender<Msg>) -> Result<(Stream, u32), String> {
    let host = cpal::default_host();
    let device = host
        .default_input_device()
        .ok_or_else(|| "No microphone was found.".to_string())?;
    let supported = device
        .default_input_config()
        .map_err(|e| format!("The microphone is not available: {e}"))?;
    let rate = supported.sample_rate();
    let channels = usize::from(supported.channels());
    let config: StreamConfig = supported.config();
    let stream = match supported.sample_format() {
        SampleFormat::F32 => build::<f32>(&device, &config, channels, tx)?,
        SampleFormat::I16 => build::<i16>(&device, &config, channels, tx)?,
        SampleFormat::U16 => build::<u16>(&device, &config, channels, tx)?,
        other => return Err(format!("Unsupported microphone sample format: {other:?}")),
    };
    stream
        .play()
        .map_err(|e| format!("Could not start the microphone: {e}"))?;
    Ok((stream, rate))
}

fn build<T>(
    device: &cpal::Device,
    config: &StreamConfig,
    channels: usize,
    tx: Sender<Msg>,
) -> Result<Stream, String>
where
    T: SizedSample,
    f32: FromSample<T>,
{
    let channels = channels.max(1);
    device
        .build_input_stream(
            *config,
            move |data: &[T], _: &InputCallbackInfo| {
                let mono: Vec<f32> = data
                    .chunks(channels)
                    .map(|frame| {
                        let sum: f32 = frame.iter().map(|s| f32::from_sample(*s)).sum();
                        sum / frame.len() as f32
                    })
                    .collect();
                let _ = tx.send(Msg::Audio(mono));
            },
            |e| eprintln!("meeting-notes: microphone stream error: {e}"),
            None,
        )
        .map_err(|e| format!("Could not open the microphone: {e}"))
}

/// Saves the two track files as WAVs beside the mixed recording, named `<name>.mic.wav` and
/// `<name>.system.wav`. The PCM files are deleted on success.
pub fn save_tracks(
    paths: &DataPaths,
    tracks: &Tracks,
    mixed_relative: &str,
) -> Result<(), AppError> {
    let base = mixed_relative
        .strip_suffix(".wav")
        .unwrap_or(mixed_relative);
    wav::finalize_pcm(
        &tracks.mic,
        &paths.root.join(format!("{base}.mic.wav")),
        TARGET_RATE,
    )?;
    wav::finalize_pcm(
        &tracks.system,
        &paths.root.join(format!("{base}.system.wav")),
        TARGET_RATE,
    )?;
    let _ = std::fs::remove_file(&tracks.mic);
    let _ = std::fs::remove_file(&tracks.system);
    Ok(())
}

/// Wraps a recording's finished PCM as a WAV in `audio/YYYY/MM/` and records the WAV in its
/// marker, then deletes the PCM. The marker stays until the WAV is linked to its meeting, so a
/// failed link can be retried. Returns the path relative to the data dir, which is what the
/// `attachments` table stores.
pub fn save_to_library(
    paths: &DataPaths,
    marker_path: &Path,
    marker: &Marker,
    samples: u64,
) -> Result<String, AppError> {
    let pcm_path = paths.temp.join(&marker.pcm);
    let (year, month) = year_month(&marker.started_at);
    let dir = paths.audio.join(&year).join(&month);
    std::fs::create_dir_all(&dir)?;
    let file_name = format!("{}.wav", new_id());
    let wav_path = dir.join(&file_name);
    wav::finalize_pcm(&pcm_path, &wav_path, TARGET_RATE)?;
    let relative = format!("audio/{year}/{month}/{file_name}");
    let saved = Marker {
        wav: Some(relative.clone()),
        samples: Some(samples),
        ..marker.clone()
    };
    if let Err(e) = write_marker(marker_path, &saved) {
        // Keep the PCM and the old marker, which still describe the recording.
        let _ = std::fs::remove_file(&wav_path);
        return Err(e);
    }
    let _ = std::fs::remove_file(&pcm_path);
    Ok(relative)
}

fn year_month(started_at: &str) -> (String, String) {
    let parsed = chrono::DateTime::parse_from_rfc3339(started_at)
        .map(|d| d.with_timezone(&chrono::Utc))
        .unwrap_or_else(|_| chrono::Utc::now());
    (
        parsed.format("%Y").to_string(),
        parsed.format("%m").to_string(),
    )
}

/// The end time of a recording: its start plus its length at the target sample rate.
pub fn ended_at(started_at: &str, samples: u64) -> String {
    let start = chrono::DateTime::parse_from_rfc3339(started_at)
        .map(|d| d.with_timezone(&chrono::Utc))
        .unwrap_or_else(|_| chrono::Utc::now());
    let millis = (samples * 1000 / u64::from(TARGET_RATE)) as i64;
    (start + chrono::Duration::milliseconds(millis))
        .to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn year_month_from_timestamp() {
        assert_eq!(
            year_month("2026-03-09T10:00:00.000Z"),
            ("2026".to_string(), "03".to_string())
        );
    }

    #[test]
    fn ended_at_adds_duration() {
        assert_eq!(
            ended_at("2026-03-09T10:00:00.000Z", 16_000 * 90),
            "2026-03-09T10:01:30.000Z"
        );
    }

    /// Manual check: needs a microphone and macOS microphone permission for the test runner.
    /// Run with: cargo test captures_from_default_microphone -- --ignored --nocapture
    #[test]
    #[ignore = "needs a microphone and microphone permission"]
    fn captures_from_default_microphone() {
        let dir = tempfile::tempdir().unwrap();
        let paths = DataPaths::from_root(dir.path().join("data"));
        paths.ensure_dirs().unwrap();
        let rec = start(&paths, "manual-check", None, false).expect("microphone should open");
        std::thread::sleep(std::time::Duration::from_secs(3));
        let finished = rec.stop().expect("stop should succeed");
        eprintln!("samples={} peak={}", finished.samples, finished.peak);
        assert!(finished.samples > 40_000, "expected about 3 s of audio");
    }

    /// Manual check: needs Screen & System Audio Recording for the test runner, and some sound
    /// playing during the 3 seconds. Run with:
    /// cargo test captures_system_audio -- --ignored --nocapture
    #[test]
    #[ignore = "needs Screen & System Audio Recording permission and a microphone"]
    fn captures_system_audio() {
        let dir = tempfile::tempdir().unwrap();
        let paths = DataPaths::from_root(dir.path().join("data"));
        paths.ensure_dirs().unwrap();
        let helper = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("resources")
            .join(crate::audio::system::HELPER_NAME);
        let rec =
            start(&paths, "manual-check", Some(helper), false).expect("recording should start");
        eprintln!("system audio: {:?} {:?}", rec.system_audio, rec.system_note);
        assert_eq!(rec.system_audio, SystemAudio::On);
        std::thread::sleep(std::time::Duration::from_secs(3));
        let finished = rec.stop().expect("stop should succeed");
        eprintln!("samples={} peak={}", finished.samples, finished.peak);
        assert!(finished.samples > 40_000, "expected about 3 s of audio");
    }
}
