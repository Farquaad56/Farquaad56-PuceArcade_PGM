//! Audio mixing: ICS2115 samples → 33 075 Hz mono output per frame.
//! spec: docs/spec/00-clock-timing.md §Son

use pgm_common::clock::{Tick, TICKS_PER_AUDIO_SAMPLE, TICKS_PER_ICS};

impl super::machine::Machine {
    /// Mix ICS2115 samples into 33 075 Hz mono output for the current frame.
    /// Called at end of run_frame with until = frame_start + TICKS_PER_FRAME.
    pub(crate) fn mix_audio(&mut self, until: Tick) {
        // Get all ICS samples generated during this frame
        let mut ics_samples = self.bus.sound.chip.take_samples();

        // Sort by time (should already be sorted, but be safe)
        ics_samples.sort_by_key(|s| s.0);

        // Separate samples that fall within this frame from those after
        let mut in_frame: Vec<(u64, i32, i32)> = Vec::new();
        let mut post_frame: Vec<(u64, i32, i32)> = Vec::new();

        for s in ics_samples {
            let t = s.0 * TICKS_PER_ICS;
            if t <= until {
                in_frame.push(s);
            } else {
                post_frame.push(s);
            }
        }

        // Put back samples that belong to future frames
        if !post_frame.is_empty() {
            self.bus.sound.chip.samples = post_frame;
        }

        // Mix: for each output sample time, find the latest ICS sample at or before it
        while self.audio_next <= until {
            // Find the most recent ICS sample at or before audio_next
            let mut current_sample = self.audio_last;
            for s in &in_frame {
                let t = s.0 * TICKS_PER_ICS;
                if t <= self.audio_next {
                    current_sample = (s.1, s.2);
                } else {
                    break;
                }
            }

            // Convert to mono f32 in [-1, 1]
            let mono = ((current_sample.0 + current_sample.1) as f32 / 32768.0).clamp(-1.0, 1.0);
            self.audio_out.push(mono);

            // Advance to next output sample time
            self.audio_next += TICKS_PER_AUDIO_SAMPLE;
        }
    }

    /// Take the mixed audio samples for this frame and clear the buffer.
    pub fn take_audio(&mut self) -> Vec<f32> {
        std::mem::take(&mut self.audio_out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::machine::{testutil, Machine};
    use pgm_cart::config::RtcDate;

    fn nop_loop_machine() -> Machine {
        let program: Vec<(u32, &[u8])> = vec![
            (0x000000, &[0x00, 0x82, 0x00, 0x00]), // SSP
            (0x000004, &[0x00, 0x00, 0x04, 0x00]), // PC = 0x400
            (0x400, &[0x60, 0xFE]),                // BRA.S * - infinite loop
        ];

        let game = testutil::synthetic_game(&program);
        Machine::new(game, RtcDate::default()).unwrap()
    }

    #[test]
    fn audio_sample_count_per_frame() {
        let mut m = nop_loop_machine();
        m.run_frame();

        // Expected: 559 samples (instants 0, 3.2M, ..., 558*3.2M <= TICKS_PER_FRAME)
        let samples = m.take_audio();
        assert_eq!(samples.len(), 559);
    }

    #[test]
    fn audio_sample_count_two_frames() {
        let mut m = nop_loop_machine();
        m.run_frame();
        let first = m.take_audio().len();

        m.run_frame();
        let second = m.take_audio().len();

        assert_eq!(first, 559);
        assert_eq!(second, 559);
        assert_eq!(first + second, 1118);
    }

    #[test]
    fn audio_all_zeros_for_silence() {
        let mut m = nop_loop_machine();
        m.run_frame();

        let samples = m.take_audio();
        for s in &samples {
            assert_eq!(*s, 0.0);
        }
    }

    #[test]
    fn mix_audio_unit_test() {
        // Test the mixing logic directly with synthetic ICS samples
        let mut m = nop_loop_machine();

        // Inject synthetic ICS samples: (t_ics, g, d)
        // t=1024 -> 3.2M ticks, value (100, 100) -> mono = 200/32768
        // t=2048 -> 6.4M ticks, value (-200, 0) -> mono = -200/32768
        m.bus.sound.chip.samples = vec![(1024, 100, 100), (2048, -200, 0)];

        // Mix until 3 * 3.2M ticks -> 4 output samples at t=0, 3.2M, 6.4M, 9.6M
        m.mix_audio(3 * TICKS_PER_AUDIO_SAMPLE);

        let out = m.take_audio();
        assert_eq!(out.len(), 4);

        // Sample 0: at t=0, no ICS sample yet -> audio_last=(0,0) -> 0.0
        assert_eq!(out[0], 0.0);

        // Sample 1: at t=3.2M, ICS sample at 3.2M (t_ics=1024) is included -> (100+100)/32768
        let expected1 = ((100 + 100) as f32 / 32768.0).clamp(-1.0, 1.0);
        assert_eq!(out[1], expected1);

        // Sample 2: at t=6.4M, ICS sample at 6.4M (t_ics=2048) is included -> -200/32768
        let expected2 = (-200f32 / 32768.0).clamp(-1.0, 1.0);
        assert_eq!(out[2], expected2);

        // Sample 3: at t=9.6M, still using last ICS sample -> (-200+0)/32768
        assert_eq!(out[3], expected2);
    }

    #[test]
    fn audio_clamp() {
        // Test clamping: (40000, 40000) -> 80000/32768 > 1.0 -> clamp to 1.0
        let mut m = nop_loop_machine();

        m.bus.sound.chip.samples = vec![(1024, 40000, 40000)];
        // Mix until just past the first sample time (3.2M ticks) -> 2 samples at t=0 and t=3.2M
        m.mix_audio(TICKS_PER_AUDIO_SAMPLE);

        let out = m.take_audio();
        assert_eq!(out.len(), 2);
        // First sample is silence, second has the clamped value
        assert_eq!(out[1], 1.0);
    }
}
