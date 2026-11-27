//! Microphone and system audio capture, mixing, WAV finalization, and crash recovery.
//!
//! While recording, samples stream as raw 16-bit mono 16 kHz PCM into `temp/`, next to a small
//! marker file. On stop the PCM is wrapped in a WAV header and moved to `audio/YYYY/MM/`.
//! If the app dies mid-recording, the marker and PCM survive and are recovered at next launch.

pub mod mix;
pub mod recorder;
pub mod recovery;
pub mod resample;
pub mod system;
pub mod wav;
