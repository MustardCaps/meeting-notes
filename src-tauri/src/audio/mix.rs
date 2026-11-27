//! Mixes the microphone and system audio into one 16 kHz mono stream.
//!
//! The two sources arrive at different times, so each keeps its own queue. Samples are paired by
//! position: the nth microphone sample is added to the nth system sample. When one source runs
//! ahead by more than `MAX_LAG` samples, that side is written alone with silence for the other.
//! This keeps the stream moving when one source stalls, at the cost of a small offset.

use std::collections::VecDeque;

/// Half a second at 16 kHz. Longer waits would make the recording lag visibly.
pub const MAX_LAG: usize = 8_000;

pub struct Mixer {
    system_enabled: bool,
    mic: VecDeque<i16>,
    system: VecDeque<i16>,
}

impl Mixer {
    /// With `system_enabled` false, microphone samples pass straight through.
    pub fn new(system_enabled: bool) -> Self {
        Self {
            system_enabled,
            mic: VecDeque::new(),
            system: VecDeque::new(),
        }
    }

    pub fn push_mic(&mut self, samples: &[i16]) {
        self.mic.extend(samples.iter().copied());
    }

    pub fn push_system(&mut self, samples: &[i16]) {
        if self.system_enabled {
            self.system.extend(samples.iter().copied());
        }
    }

    /// Returns every mixed sample that is ready. With `flush`, everything queued is returned.
    pub fn drain(&mut self, flush: bool) -> Vec<i16> {
        if !self.system_enabled {
            return self.mic.drain(..).collect();
        }
        let mut out = Vec::new();
        while let (Some(&m), Some(&s)) = (self.mic.front(), self.system.front()) {
            self.mic.pop_front();
            self.system.pop_front();
            out.push(add(m, s));
        }
        while (flush && (!self.mic.is_empty() || !self.system.is_empty()))
            || self.mic.len() > MAX_LAG
            || self.system.len() > MAX_LAG
        {
            let m = self.mic.pop_front().unwrap_or(0);
            let s = self.system.pop_front().unwrap_or(0);
            out.push(add(m, s));
        }
        out
    }
}

/// Sums two samples and clamps. Both sources speaking at once can clip, which is acceptable here.
fn add(a: i16, b: i16) -> i16 {
    (i32::from(a) + i32::from(b)).clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pairs_samples_by_position() {
        let mut m = Mixer::new(true);
        m.push_mic(&[100, 200, 300]);
        m.push_system(&[1, 2]);
        assert_eq!(m.drain(false), vec![101, 202]);
        // The third microphone sample waits for its system partner.
        m.push_system(&[3]);
        assert_eq!(m.drain(false), vec![303]);
    }

    #[test]
    fn clamps_when_both_sources_are_loud() {
        let mut m = Mixer::new(true);
        m.push_mic(&[30_000]);
        m.push_system(&[30_000]);
        assert_eq!(m.drain(false), vec![i16::MAX]);
        m.push_mic(&[-30_000]);
        m.push_system(&[-30_000]);
        assert_eq!(m.drain(false), vec![i16::MIN]);
    }

    #[test]
    fn passes_microphone_through_when_system_is_off() {
        let mut m = Mixer::new(false);
        m.push_mic(&[5, 6]);
        m.push_system(&[9, 9]);
        assert_eq!(m.drain(false), vec![5, 6]);
        assert!(m.drain(true).is_empty());
    }

    #[test]
    fn waits_for_a_silent_system_source_only_up_to_the_lag_limit() {
        let mut m = Mixer::new(true);
        m.push_mic(&vec![7; MAX_LAG]);
        assert!(
            m.drain(false).is_empty(),
            "within the lag limit nothing is written yet"
        );
        m.push_mic(&[7; 10]);
        let out = m.drain(false);
        assert_eq!(out.len(), 10, "the excess is written alone");
        assert!(out.iter().all(|&s| s == 7));
    }

    #[test]
    fn flush_writes_everything_left() {
        let mut m = Mixer::new(true);
        m.push_mic(&[1, 1, 1]);
        m.push_system(&[2]);
        let out = m.drain(true);
        assert_eq!(out, vec![3, 1, 1]);
        assert!(m.drain(true).is_empty());
    }
}
