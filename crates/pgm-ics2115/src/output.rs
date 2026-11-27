// license:BSD-3-Clause
// copyright-holders:Alex Marshall, nimitz, austere
// Ported from MAME 0.287 sound/ics2115.cpp (fill_output l.431-472,
// sound_stream_update l.474-520, keyon l.1041-1068, recalc_irq l.1070-1081)

use crate::ics2115::Ics2115;

impl Ics2115 {
    /// Generate one sample (port of sound_stream_update with samples() == 1)
    pub fn generate(&mut self) -> (i32, i32) {
        let mut irq_invalid = false;
        let mut left: i32 = 0;
        let mut right: i32 = 0;

        for osc in 0..=self.active_osc as usize {
            let (irq, l, r) = self.fill_output(osc);
            irq_invalid |= irq;
            left += l;
            right += r;
        }

        if irq_invalid {
            self.recalc_irq();
        }

        (left, right)
    }

    /// Fill output for one voice, one sample (port of fill_output)
    fn fill_output(&mut self, osc: usize) -> (bool, i32, i32) {
        let mut irq_invalid = false;

        // Compute volume add from incr (l.434-435)
        let voice_incr = self.voice[osc].vol.incr;
        let fine = (1u16) << (3 * (voice_incr >> 6));
        let add_shift: i32 = 10 - fine as i32;
        if add_shift >= 0 {
            self.voice[osc].vol.add = ((voice_incr & 0x3f) as u32) << add_shift;
        } else {
            // Large incr values shouldn't occur in practice
            self.voice[osc].vol.add = ((voice_incr & 0x3f) as u32).wrapping_shr(-add_shift as u32);
        }

        // Volume calculation for this sample (l.439-445)
        let voice_acc = self.voice[osc].vol.acc;
        let voice_pan = self.voice[osc].vol.pan;
        let voice_ramp = self.voice[osc].ramp;
        let volacc = (voice_acc >> 14) & 0xfff;
        let pan_idx_left: usize = 255 - voice_pan as usize;
        let vlefti: i16 = (volacc as i16).wrapping_sub(self.tables().panlaw[pan_idx_left] as i16);
        let vrighti: i16 =
            (volacc as i16).wrapping_sub(self.tables().panlaw[voice_pan as usize] as i16);

        let vleft: u32 = if vlefti > 0 {
            ((self.tables().volume[vlefti as usize] as u32) * (voice_ramp as u32)) >> 6
        } else {
            0
        };

        let vright: u32 = if vrighti > 0 {
            ((self.tables().volume[vrighti as usize] as u32) * (voice_ramp as u32)) >> 6
        } else {
            0
        };

        // Get sample and apply volume (l.452-460)
        let voice_ref = &self.voice[osc];
        let sample = self.get_sample(voice_ref);
        let mut left: i32 = 0;
        let mut right: i32 = 0;

        if self.vmode == 0 || voice_ref.playing() {
            left = (sample * vleft as i32) >> 20;
            right = (sample * vright as i32) >> 20;
        }

        // Update ramp and oscillator/envelope (l.462-469)
        self.voice[osc].update_ramp();
        if self.voice[osc].playing() {
            if self.voice[osc].update_oscillator() != 0 {
                irq_invalid = true;
            }
            if self.voice[osc].update_volume_envelope() != 0 {
                irq_invalid = true;
            }
        }

        (irq_invalid, left, right)
    }

    /// Key-on: set ramp to attack level (port of keyon l.1041-1068)
    pub fn keyon(&mut self) {
        let voice = &mut self.voice[self.osc_select as usize];
        voice.ramp = 0x40;
    }

    /// Recalculate IRQ state (port of recalc_irq l.1070-1081)
    pub fn recalc_irq(&mut self) {
        let mut irq = (self.irq_pending & self.irq_enabled) != 0;
        if !irq {
            for i in 0..32 {
                let voice = &self.voice[i];
                if voice.osc_conf.bit(5) && voice.osc_conf.bit(7) {
                    irq = true;
                    break;
                }
                if voice.vol_ctrl.bit(5) && voice.vol_ctrl.bit(7) {
                    irq = true;
                    break;
                }
            }
        }
        self.irq_on = irq;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ics2115::{Flags, Osc, Voice, Vol};
    use std::sync::Arc;

    fn make_test_rom() -> Arc<Vec<u8>> {
        let mut rom_data = vec![0u8; 0x200000];
        for (i, slot) in rom_data.iter_mut().enumerate() {
            *slot = i as u8;
        }
        Arc::new(rom_data)
    }

    #[allow(dead_code)]
    fn make_voice(saddr: u8) -> Voice {
        Voice {
            osc: Osc {
                left: 0,
                acc: 0,
                start: 0,
                end: 0,
                fc: 0,
                ctl: 0,
                saddr,
            },
            vol: Vol {
                left: 0,
                add: 0,
                start: 0,
                end: 0,
                acc: 0,
                regacc: 0,
                incr: 0,
                pan: 0,
                mode: 0,
            },
            osc_conf: Flags(0),
            vol_ctrl: Flags(0),
            on: false,
            ramp: 0,
            regs: [0; 0x20],
        }
    }

    #[test]
    fn test_generate_reset() {
        let rom = make_test_rom();
        let mut chip = Ics2115::new(rom);
        chip.reset();

        // Fresh chip: all voices off, should produce silence
        for _ in 0..1000 {
            let (l, r) = chip.generate();
            assert_eq!(l, 0);
            assert_eq!(r, 0);
        }
        assert!(!chip.irq_on);
    }

    #[test]
    fn test_fill_output_single_voice() {
        let rom = make_test_rom();
        let mut chip = Ics2115::new(rom);
        chip.reset();

        // Voice 0: osc_conf = 0x04 (8 bits), on = true, ramp = 0x40
        let v = &mut chip.voice[0];
        v.osc_conf.set_value(0x04); // eightbit mode
        v.on = true;
        v.ramp = 0x40;
        v.osc.acc = 0x1000 << 12;
        v.osc.start = 0x1000 << 12;
        v.osc.end = 0x2000 << 12;
        v.osc.fc = 0x400;
        v.vol.acc = 0xF000 << 10; // volacc = 0xF00
        v.vol.pan = 0x7F;
        v.vol_ctrl.set_value(1);

        // First sample: acc at start, fract=0 -> sample = rom[0] = 0
        let (irq, l, r) = chip.fill_output(0);
        assert!(!irq);
        assert_eq!(l, 0);
        assert_eq!(r, 0);

        // Second sample: acc advanced by fc<<2 = 0x1000 -> acc = 0x1001 << 12
        // fract=0 -> sample = rom[1] & 0xFF = 1, shifted to 8-bit signed: 1 << 8 = 256
        let (irq, l, r) = chip.fill_output(0);
        assert!(!irq);
        // vlefti = 0xF00 - panlaw[128] = 0xF00 - 9 = 0xEF7
        // volume[0xEF7] = 0x3EE0 (from formula)
        // gauche = (256 * 0x3EE0) >> 20 = 3
        assert_eq!(l, 3);
        assert_eq!(r, 3);
    }

    #[test]
    fn test_recalc_irq() {
        let rom = make_test_rom();
        let mut chip = Ics2115::new(rom);
        chip.reset();

        // No IRQ sources -> irq_on false
        chip.recalc_irq();
        assert!(!chip.irq_on);

        // Voice 3: osc_conf bits 5 (irq) and 7 (irq_pending) set
        {
            let v = &mut chip.voice[3];
            v.osc_conf.set_bit(5, true);
            v.osc_conf.set_bit(7, true);
        }
        chip.recalc_irq();
        assert!(chip.irq_on);

        // Clear voice IRQ, set timer IRQ (irq_pending=1, irq_enabled=1)
        {
            let v = &mut chip.voice[3];
            v.osc_conf.set_bit(5, false);
            v.osc_conf.set_bit(7, false);
        }
        chip.irq_pending = 1;
        chip.irq_enabled = 1;
        chip.recalc_irq();
        assert!(chip.irq_on);

        // Clear all -> irq_on false
        chip.irq_pending = 0;
        chip.irq_enabled = 0;
        chip.recalc_irq();
        assert!(!chip.irq_on);
    }

    #[test]
    fn test_keyon() {
        let rom = make_test_rom();
        let mut chip = Ics2115::new(rom);
        chip.reset();

        // osc_select defaults to 0 after reset
        assert_eq!(chip.osc_select, 0);
        assert_eq!(chip.voice[0].ramp, 0);

        chip.keyon();
        assert_eq!(chip.voice[0].ramp, 0x40);
    }
}
