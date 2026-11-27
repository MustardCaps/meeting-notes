//! Minimal WAV writer and reader for 16-bit mono PCM at 16 kHz.

use std::fs::File;
use std::io::{self, BufWriter, Read, Seek, SeekFrom, Write};
use std::path::Path;

pub const HEADER_LEN: u64 = 44;

/// Canonical 44-byte RIFF header for 16-bit mono PCM.
pub fn header(sample_rate: u32, data_bytes: u32) -> [u8; 44] {
    let channels: u16 = 1;
    let bits: u16 = 16;
    let block_align = channels * bits / 8;
    let byte_rate = sample_rate * u32::from(block_align);
    let mut h = [0u8; 44];
    h[0..4].copy_from_slice(b"RIFF");
    h[4..8].copy_from_slice(&(36 + data_bytes).to_le_bytes());
    h[8..12].copy_from_slice(b"WAVE");
    h[12..16].copy_from_slice(b"fmt ");
    h[16..20].copy_from_slice(&16u32.to_le_bytes());
    h[20..22].copy_from_slice(&1u16.to_le_bytes()); // PCM
    h[22..24].copy_from_slice(&channels.to_le_bytes());
    h[24..28].copy_from_slice(&sample_rate.to_le_bytes());
    h[28..32].copy_from_slice(&byte_rate.to_le_bytes());
    h[32..34].copy_from_slice(&block_align.to_le_bytes());
    h[34..36].copy_from_slice(&bits.to_le_bytes());
    h[36..40].copy_from_slice(b"data");
    h[40..44].copy_from_slice(&data_bytes.to_le_bytes());
    h
}

/// Wraps raw little-endian i16 PCM in a WAV header. Returns the number of samples written.
pub fn finalize_pcm(pcm: &Path, wav: &Path, sample_rate: u32) -> io::Result<u64> {
    let data_bytes = std::fs::metadata(pcm)?.len();
    let data_bytes_u32 = u32::try_from(data_bytes)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "recording too large for WAV"))?;
    let mut out = BufWriter::new(File::create(wav)?);
    out.write_all(&header(sample_rate, data_bytes_u32))?;
    let mut input = File::open(pcm)?;
    io::copy(&mut input, &mut out)?;
    out.flush()?;
    out.get_ref().sync_all()?;
    Ok(data_bytes / 2)
}

/// Reads a WAV written by [`finalize_pcm`] and returns its samples scaled to -1.0..1.0.
pub fn read_samples_f32(wav: &Path) -> io::Result<Vec<f32>> {
    let mut file = File::open(wav)?;
    file.seek(SeekFrom::Start(HEADER_LEN))?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;
    let (pairs, _) = bytes.as_chunks::<2>();
    Ok(pairs
        .iter()
        .map(|b| f32::from(i16::from_le_bytes(*b)) / 32_768.0)
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_fields_are_correct() {
        let h = header(16_000, 320);
        assert_eq!(&h[0..4], b"RIFF");
        assert_eq!(u32::from_le_bytes(h[4..8].try_into().unwrap()), 356);
        assert_eq!(&h[8..16], b"WAVEfmt ");
        assert_eq!(u16::from_le_bytes(h[22..24].try_into().unwrap()), 1);
        assert_eq!(u32::from_le_bytes(h[24..28].try_into().unwrap()), 16_000);
        assert_eq!(u32::from_le_bytes(h[28..32].try_into().unwrap()), 32_000);
        assert_eq!(&h[36..40], b"data");
        assert_eq!(u32::from_le_bytes(h[40..44].try_into().unwrap()), 320);
    }

    #[test]
    fn pcm_round_trips_through_wav() {
        let dir = tempfile::tempdir().unwrap();
        let pcm = dir.path().join("a.pcm");
        let wav = dir.path().join("a.wav");
        let samples: Vec<i16> = vec![0, 16_384, -16_384, i16::MAX];
        let bytes: Vec<u8> = samples.iter().flat_map(|s| s.to_le_bytes()).collect();
        std::fs::write(&pcm, bytes).unwrap();

        assert_eq!(finalize_pcm(&pcm, &wav, 16_000).unwrap(), 4);
        let back = read_samples_f32(&wav).unwrap();
        assert_eq!(back.len(), 4);
        assert!((back[1] - 0.5).abs() < 1e-3);
        assert!((back[2] + 0.5).abs() < 1e-3);
    }
}

/// Converts raw little-endian 16-bit PCM bytes to samples scaled to -1.0..1.0.
pub fn pcm_bytes_to_f32(bytes: &[u8]) -> Vec<f32> {
    let (pairs, _) = bytes.as_chunks::<2>();
    pairs
        .iter()
        .map(|b| f32::from(i16::from_le_bytes(*b)) / 32_768.0)
        .collect()
}

#[cfg(test)]
mod pcm_tests {
    use super::pcm_bytes_to_f32;

    #[test]
    fn little_endian_pairs_scale_to_unit_range() {
        let samples = pcm_bytes_to_f32(&[0, 0, 0xff, 0x7f, 0, 0x80]);
        assert_eq!(samples.len(), 3);
        assert_eq!(samples[0], 0.0);
        assert!((samples[1] - 32_767.0 / 32_768.0).abs() < 1e-6);
        assert_eq!(samples[2], -1.0);
    }
}
