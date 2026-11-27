// license:BSD-3-Clause
// copyright-holders:Alex Marshall, nimitz, austere
// Ported from MAME 0.287 sound/ics2115.cpp (reg_write l.711-929)

use crate::ics2115::Ics2115;
use pgm_common::bits::combine_data;

impl Ics2115 {
    /// Write to a register (port of reg_write l.711-929)
    pub fn reg_write(&mut self, data: u16, mem_mask: u16) {
        let accessing_bits_0_7 = mem_mask & 0x00FF != 0;
        let accessing_bits_8_15 = mem_mask & 0xFF00 != 0;

        // COMBINE_DATA on voice.regs or global regs (l.715-719)
        if self.reg_select < 0x20 {
            let idx = self.osc_select as usize;
            let reg_idx = self.reg_select as usize;
            let old = self.voice[idx].regs[reg_idx];
            self.voice[idx].regs[reg_idx] =
                combine_data(old, data, accessing_bits_8_15, accessing_bits_0_7);
        } else if self.reg_select >= 0x40 && self.reg_select < 0x80 {
            let reg_idx = (self.reg_select - 0x40) as usize;
            let old = self.regs[reg_idx];
            self.regs[reg_idx] = combine_data(old, data, accessing_bits_8_15, accessing_bits_0_7);
        }

        match self.reg_select {
            // [osc] Oscillator Configuration (l.723-730)
            0x00 => {
                if accessing_bits_8_15 {
                    let v = &mut self.voice[self.osc_select as usize];
                    v.osc_conf
                        .set_value((v.osc_conf.value() & 0x80) | ((data >> 8) as u8 & 0x7f));
                    self.recalc_irq();
                }
            }

            // [osc] Wavesample frequency (l.732-739)
            0x01 => {
                let v = &mut self.voice[self.osc_select as usize];
                if accessing_bits_8_15 {
                    v.osc.fc = (v.osc.fc & 0x00fe) | (data & 0xff00);
                }
                if accessing_bits_0_7 {
                    // last bit not used!
                    v.osc.fc = (v.osc.fc & 0xff00) | (data & 0x00fe);
                }
            }

            // [osc] Wavesample loop start high (l.741-746)
            0x02 => {
                let v = &mut self.voice[self.osc_select as usize];
                if accessing_bits_8_15 {
                    v.osc.start = (v.osc.start & 0x00ffffff) | ((data as u32 & 0xff00) << 16);
                }
                if accessing_bits_0_7 {
                    v.osc.start = (v.osc.start & 0xff00ffff) | (((data & 0x00ff) as u32) << 16);
                }
            }

            // [osc] Wavesample loop start low (l.748-754)
            0x03 => {
                let v = &mut self.voice[self.osc_select as usize];
                if accessing_bits_8_15 {
                    v.osc.start = (v.osc.start & 0xffff00ff) | (data as u32 & 0xff00);
                }
            }

            // [osc] Wavesample loop end high (l.756-761)
            0x04 => {
                let v = &mut self.voice[self.osc_select as usize];
                if accessing_bits_8_15 {
                    v.osc.end = (v.osc.end & 0x00ffffff) | ((data as u32 & 0xff00) << 16);
                }
                if accessing_bits_0_7 {
                    v.osc.end = (v.osc.end & 0xff00ffff) | (((data & 0x00ff) as u32) << 16);
                }
            }

            // [osc] Wavesample loop end low (l.763-767)
            0x05 => {
                let v = &mut self.voice[self.osc_select as usize];
                if accessing_bits_8_15 {
                    v.osc.end = (v.osc.end & 0xffff00ff) | (data as u32 & 0xff00);
                }
            }

            // [osc] Volume Increment (l.769-772)
            0x06 => {
                if accessing_bits_8_15 {
                    let v = &mut self.voice[self.osc_select as usize];
                    v.vol.incr = ((data >> 8) & 0xff) as u8;
                }
            }

            // [osc] Volume Start (l.774-777)
            0x07 => {
                if accessing_bits_0_7 {
                    let v = &mut self.voice[self.osc_select as usize];
                    v.vol.start = ((data & 0xff) as u32) << (10 + 8);
                }
            }

            // [osc] Volume End (l.779-782)
            0x08 => {
                if accessing_bits_0_7 {
                    let v = &mut self.voice[self.osc_select as usize];
                    v.vol.end = ((data & 0xff) as u32) << (10 + 8);
                }
            }

            // [osc] Volume accumulator (l.784-790)
            0x09 => {
                let v = &mut self.voice[self.osc_select as usize];
                if accessing_bits_8_15 {
                    v.vol.regacc = (v.vol.regacc & 0x00ff) | (data & 0xff00);
                }
                if accessing_bits_0_7 {
                    v.vol.regacc = (v.vol.regacc & 0xff00) | (data & 0x00ff);
                }
                v.vol.acc = (v.vol.regacc as u32) << 10;
            }

            // [osc] Wavesample address high (l.792-801)
            0x0a => {
                let v = &mut self.voice[self.osc_select as usize];
                if accessing_bits_8_15 {
                    v.osc.acc = (v.osc.acc & 0x00ffffff) | ((data as u32 & 0xff00) << 16);
                }
                if accessing_bits_0_7 {
                    v.osc.acc = (v.osc.acc & 0xff00ffff) | (((data & 0x00ff) as u32) << 16);
                }
            }

            // [osc] Wavesample address low (l.803-812)
            0x0b => {
                let v = &mut self.voice[self.osc_select as usize];
                if accessing_bits_8_15 {
                    v.osc.acc = (v.osc.acc & 0xffff00ff) | (data as u32 & 0xff00);
                }
                if accessing_bits_0_7 {
                    v.osc.acc = (v.osc.acc & 0xffffff00) | ((data & 0x00f8) as u32);
                }
            }

            // [osc] Pan (l.814-817)
            0x0c => {
                if accessing_bits_8_15 {
                    let v = &mut self.voice[self.osc_select as usize];
                    v.vol.pan = ((data >> 8) & 0xff) as u8;
                }
            }

            // [osc] Volume Envelope Control (l.819-826)
            0x0d => {
                if accessing_bits_8_15 {
                    let v = &mut self.voice[self.osc_select as usize];
                    v.vol_ctrl
                        .set_value((v.vol_ctrl.value() & 0x80) | ((data >> 8) as u8 & 0x7f));
                    self.recalc_irq();
                }
            }

            // Active Voices (l.828-835)
            0x0e => {
                if accessing_bits_8_15 {
                    self.active_osc = ((data >> 8) & 0x1f) as u8;
                    // m_stream->set_sample_rate(clock() / ((m_active_osc + 1) * 32));
                    // In Rust, sample rate is computed via sample_divisor() by the adapter
                }
            }

            // [osc] Oscillator Control (l.837-866)
            0x10 => {
                if accessing_bits_8_15 {
                    let data_byte = ((data >> 8) & 0xff) as u8;
                    let v = &mut self.voice[self.osc_select as usize];
                    v.osc.ctl = data_byte;
                    // voice.state.on = !voice.osc.ctl; (some early PGM games need this)
                    if data_byte == 0 {
                        v.on = true;
                        self.keyon();
                    } else if data_byte == 0xf {
                        // Stop: set stop bits on osc_conf and vol_ctrl
                        v.osc_conf.set_bit(1, true);
                        v.vol_ctrl.set_bit(1, true);
                    }
                }
            }

            // [osc] Wavesample static address 27-20 (l.868-872)
            0x11 => {
                if accessing_bits_8_15 {
                    let v = &mut self.voice[self.osc_select as usize];
                    v.osc.saddr = ((data >> 8) & 0xff) as u8;
                }
            }

            // Volume mode (l.873-877)
            0x12 => {
                if accessing_bits_8_15 {
                    self.vmode = ((data >> 8) & 0xff) as u8;
                }
            }

            // Timer 1/2 Preset (l.878-885)
            0x40 | 0x41 => {
                if accessing_bits_0_7 {
                    let timer_idx = self.reg_select & 0x1;
                    self.timer[timer_idx as usize].preset = (data & 0xff) as u8;
                    self.recalc_timer(timer_idx as usize);
                }
            }

            // Timer 1/2 Prescale (l.887-894)
            0x42 | 0x43 => {
                if accessing_bits_0_7 {
                    let timer_idx = self.reg_select & 0x1;
                    self.timer[timer_idx as usize].scale = (data & 0xff) as u8;
                    self.recalc_timer(timer_idx as usize);
                }
            }

            // IRQ Enable (l.901-907)
            0x4a => {
                if accessing_bits_0_7 {
                    self.irq_enabled = (data & 0xff) as u8;
                    self.recalc_irq();
                }
            }

            // Oscillator Address being Programmed (l.912-915)
            0x4f if accessing_bits_0_7 => {
                let active = self.active_osc + 1;
                self.osc_select = ((data & 0xff) as u8) % active;
            }

            _ => {} // Unhandled registers (l.925-927)
        }
    }

    /// Recalculate timer period (port of recalc_timer formula from l.1034-1040)
    pub fn recalc_timer(&mut self, i: usize) {
        let scale = self.timer[i].scale;
        let preset = self.timer[i].preset;
        // period = ((scale & 0x1F) + 1) * (preset + 1) << (4 + (scale >> 5))
        let s = (scale & 0x1f) as u64 + 1;
        let p = (preset + 1) as u64;
        let shift = 4 + ((scale >> 5) & 0x3);
        self.timer[i].period = (s * p) << shift;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    fn make_test_rom() -> Arc<Vec<u8>> {
        let mut rom_data = vec![0u8; 0x200000];
        for (i, slot) in rom_data.iter_mut().enumerate() {
            *slot = i as u8;
        }
        Arc::new(rom_data)
    }

    #[test]
    fn test_reg_write_fc_bit0_ignored() {
        let rom = make_test_rom();
        let mut chip = Ics2115::new(rom);
        chip.reset();

        // reg 0x01: write full word, bit 0 should be ignored
        chip.reg_select = 0x01;
        chip.osc_select = 0;
        chip.reg_write(0x12FF, 0xFFFF);
        assert_eq!(chip.voice[0].osc.fc, 0x12FE); // bit 0 cleared
    }

    #[test]
    fn test_reg_write_start_high_low() {
        let rom = make_test_rom();
        let mut chip = Ics2115::new(rom);
        chip.reset();

        chip.osc_select = 0;
        // Write start high (reg 0x02) with full word
        chip.reg_select = 0x02;
        chip.reg_write(0x1234, 0xFFFF);
        assert_eq!(chip.voice[0].osc.start, 0x12340000);

        // Write start low (reg 0x03) high byte only
        chip.reg_select = 0x03;
        chip.reg_write(0x5600, 0xFF00);
        assert_eq!(chip.voice[0].osc.start, 0x12345600);
    }

    #[test]
    fn test_reg_write_volume_acc() {
        let rom = make_test_rom();
        let mut chip = Ics2115::new(rom);
        chip.reset();

        chip.osc_select = 0;
        chip.reg_select = 0x09;
        chip.reg_write(0xF000, 0xFFFF);
        assert_eq!(chip.voice[0].vol.regacc, 0xF000);
        assert_eq!(chip.voice[0].vol.acc, 0xF000 << 10);
    }

    #[test]
    fn test_reg_write_active_osc() {
        let rom = make_test_rom();
        let mut chip = Ics2115::new(rom);
        chip.reset();

        // reg 0x0E: set active voices to 23 (high byte)
        chip.reg_select = 0x0e;
        chip.reg_write(23 << 8, 0xFF00);
        assert_eq!(chip.active_osc, 23);
        // sample_divisor = 32 * (active_osc + 1) = 32 * 24 = 768
        assert_eq!(chip.sample_divisor(), 768);
    }

    #[test]
    fn test_reg_write_osc_select() {
        let rom = make_test_rom();
        let mut chip = Ics2115::new(rom);
        chip.reset();

        // active_osc is 31 after reset, so modulo 32
        chip.reg_select = 0x4f;
        chip.reg_write(33, 0x00FF);
        assert_eq!(chip.osc_select, 1); // 33 % 32 = 1
    }

    #[test]
    fn test_reg_write_osc_control_keyon() {
        let rom = make_test_rom();
        let mut chip = Ics2115::new(rom);
        chip.reset();

        chip.osc_select = 0;
        // reg 0x10: write 0 -> keyon (ramp = 0x40)
        chip.reg_select = 0x10;
        chip.reg_write(0x0000, 0xFF00);
        assert!(chip.voice[0].on);
        assert_eq!(chip.voice[0].ramp, 0x40);

        // reg 0x10: write 0x0F -> set stop bits on osc_conf and vol_ctrl
        chip.reg_write(0x0F00, 0xFF00);
        assert!(chip.voice[0].osc_conf.bit(1));
        assert!(chip.voice[0].vol_ctrl.bit(1));
    }

    #[test]
    fn test_reg_write_timer_preset_scale() {
        let rom = make_test_rom();
        let mut chip = Ics2115::new(rom);
        chip.reset();

        // Timer 0: preset = 0x40, scale = 3
        chip.reg_select = 0x40;
        chip.reg_write(0x40, 0x00FF);
        assert_eq!(chip.timer[0].preset, 0x40);

        chip.reg_select = 0x42;
        chip.reg_write(3, 0x00FF);
        // period = ((3 & 0x1F) + 1) * (0x40 + 1) << (4 + (3 >> 5))
        //       = 4 * 65 << 4 = 260 << 4 = 4160
        assert_eq!(chip.timer[0].period, 4160);

        // Now scale = 0x23 -> shift = 4 + (0x23 >> 5) = 4 + 0 = 4... wait
        // 0x23 = 35 decimal, 35 >> 5 = 1, so shift = 5
        chip.reg_select = 0x42;
        chip.reg_write(0x23, 0x00FF);
        // period = ((0x23 & 0x1F) + 1) * (0x40 + 1) << (4 + (0x23 >> 5))
        //       = (3 + 1) * 65 << 5 = 260 << 5 = 8320
        assert_eq!(chip.timer[0].period, 8320);
    }

    #[test]
    fn test_reg_write_osc_conf_preserve_bit7() {
        let rom = make_test_rom();
        let mut chip = Ics2115::new(rom);
        chip.reset();

        // Set osc_conf bit 7 (irq_pending) first
        chip.osc_select = 0;
        chip.voice[0].osc_conf.set_bit(7, true);
        assert_eq!(chip.voice[0].osc_conf.value(), 0x82); // reset sets value=2

        // Write to reg 0x00 (oscillator config) - should preserve bit 7
        chip.reg_select = 0x00;
        chip.reg_write(0x2400, 0xFF00);
        // Bit 7 preserved, bits 0-6 from data >> 8 & 0x7f = 0x24
        assert_eq!(chip.voice[0].osc_conf.value(), 0xA4);
    }
}
