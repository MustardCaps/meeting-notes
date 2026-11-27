//! Streaming conversion from the device rate to 16 kHz mono i16.
//!
//! Each output sample is the average of the input samples it covers (a box filter). That acts as
//! a basic anti-alias filter, which matters for speech recognition, and works for any rate pair.

pub const TARGET_RATE: u32 = 16_000;

pub struct Resampler {
    step: f64,
    /// Input samples not yet discarded. `pending[0]` has absolute index `base`.
    pending: Vec<f32>,
    base: u64,
    /// Absolute input position where the next output sample starts.
    next_start: f64,
}

impl Resampler {
    pub fn new(in_rate: u32, out_rate: u32) -> Self {
        Self {
            step: f64::from(in_rate) / f64::from(out_rate),
            pending: Vec::new(),
            base: 0,
            next_start: 0.0,
        }
    }

    /// Feeds mono input samples and returns every output sample that is now complete.
    pub fn push(&mut self, input: &[f32]) -> Vec<i16> {
        self.pending.extend_from_slice(input);
        let mut out = Vec::new();
        loop {
            let start = self.next_start;
            let end = start + self.step;
            let available_end = self.base as f64 + self.pending.len() as f64;
            if end > available_end {
                break;
            }
            let mut sum = 0.0_f64;
            let mut i = start.floor() as u64;
            while (i as f64) < end {
                let lo = (i as f64).max(start);
                let hi = ((i + 1) as f64).min(end);
                let sample = f64::from(self.pending[(i - self.base) as usize]);
                sum += sample * (hi - lo);
                i += 1;
            }
            out.push(to_i16((sum / self.step) as f32));
            self.next_start = end;
        }

        // Drop samples that no future window can touch.
        let keep_from = self.next_start.floor() as u64;
        let drop = (keep_from.saturating_sub(self.base) as usize).min(self.pending.len());
        self.pending.drain(..drop);
        self.base += drop as u64;
        out
    }
}

fn to_i16(x: f32) -> i16 {
    (x.clamp(-1.0, 1.0) * f32::from(i16::MAX)).round() as i16
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn downsamples_48k_to_16k_by_three() {
        let mut r = Resampler::new(48_000, 16_000);
        let mut out = Vec::new();
        for _ in 0..10 {
            out.extend(r.push(&vec![0.5_f32; 4_800]));
        }
        // 48,000 input samples at 3:1 should give 16,000 output samples. The first window
        // needs its full span, so allow one sample of slack.
        assert!((out.len() as i64 - 16_000).abs() <= 1, "got {}", out.len());
        let expected = to_i16(0.5);
        assert!(out.iter().skip(1).all(|&s| (s - expected).abs() <= 1));
    }

    #[test]
    fn chunked_input_matches_single_push() {
        let signal: Vec<f32> = (0..9_000).map(|i| ((i % 50) as f32 / 50.0) - 0.5).collect();

        let mut whole = Resampler::new(44_100, 16_000);
        let expected = whole.push(&signal);

        let mut chunked = Resampler::new(44_100, 16_000);
        let mut got = Vec::new();
        for chunk in signal.chunks(333) {
            got.extend(chunked.push(chunk));
        }
        assert_eq!(got, expected);
    }

    #[test]
    fn clamps_out_of_range_values() {
        assert_eq!(to_i16(2.0), i16::MAX);
        assert_eq!(to_i16(-2.0), -i16::MAX);
        assert_eq!(to_i16(0.0), 0);
    }
}
