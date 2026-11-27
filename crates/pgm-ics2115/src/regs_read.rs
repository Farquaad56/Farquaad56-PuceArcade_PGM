// license:BSD-3-Clause
// copyright-holders:Alex Marshall, nimitz, austere
// Ported from MAME 0.287 sound/ics2115.cpp (reg_read l.523-709)

use crate::ics2115::Ics2115;

/// Chip revision constant (from ics2115.h)
const REVISION: u16 = 0x0001;

impl Ics2115 {
    /// Read a register selected by reg_select.
    /// Some reads have side effects (clearing IRQ flags).
    /// Port of ics2115_device::reg_read() l.523-709.
    pub fn reg_read(&mut self) -> u16 {
        // m_stream->update() skipped per spec (T305 handles sample generation timing)

        let ret: u16;
        let voice = &self.voice[self.osc_select as usize];

        match self.reg_select {
            0x00 => {
                // Oscillator Configuration
                let mut val = voice.osc_conf.value() as u16;
                if voice.on {
                    val |= 8;
                } else {
                    val &= !8;
                }
                ret = val << 8;
            }

            0x01 => {
                // Wavesample frequency
                ret = voice.osc.fc;
            }

            0x02 => {
                // Wavesample loop start high
                ret = ((voice.osc.start >> 16) & 0xffff) as u16;
            }

            0x03 => {
                // Wavesample loop start low
                ret = (voice.osc.start & 0xff00) as u16;
            }

            0x04 => {
                // Wavesample loop end high
                ret = ((voice.osc.end >> 16) & 0xffff) as u16;
            }

            0x05 => {
                // Wavesample loop end low
                ret = (voice.osc.end & 0xff00) as u16;
            }

            0x06 => {
                // Volume Increment
                ret = voice.vol.incr as u16;
            }

            0x07 => {
                // Volume Start
                ret = (voice.vol.start >> 18) as u16;
            }

            0x08 => {
                // Volume End
                ret = (voice.vol.end >> 18) as u16;
            }

            0x09 => {
                // Volume accumulator
                ret = (voice.vol.acc >> 10) as u16;
            }

            0x0a => {
                // Wavesample address high
                ret = ((voice.osc.acc >> 16) & 0xffff) as u16;
            }

            0x0b => {
                // Wavesample address low
                ret = (voice.osc.acc & 0xfff8) as u16;
            }

            0x0c => {
                // Pan
                ret = (voice.vol.pan as u16) << 8;
            }

            0x0d => {
                // Volume Envelope Control
                let val: u16;
                if self.vmode == 0 {
                    if voice.vol_ctrl.bit(7) {
                        val = 0x81;
                    } else {
                        val = 0x01;
                    }
                } else {
                    val = 0x01;
                }
                ret = val << 8;
            }

            0x0e => {
                // Active Voices
                ret = self.active_osc as u16;
            }

            0x0f => {
                // Interrupt source/oscillator
                let mut result: u16 = 0xff;
                for i in 0..=(self.active_osc as usize) {
                    let osc_irq = self.voice[i].osc_conf.bit(7);
                    let vol_irq = self.voice[i].vol_ctrl.bit(7);
                    if osc_irq || vol_irq {
                        result = (i | 0xe0) as u16;
                        // Clear osc irq_pending bit (bit 7)
                        if osc_irq {
                            self.voice[i].osc_conf.set_bit(7, false);
                            result &= !0x80;
                        }
                        // Clear vol irq_pending bit (bit 7)
                        if vol_irq {
                            self.voice[i].vol_ctrl.set_bit(7, false);
                            result &= !0x40;
                        }
                        // recalc_irq() - side effect always applied per spec
                        self.recalc_irq();
                        break;
                    }
                }
                ret = result << 8;
            }

            0x10 => {
                // Oscillator Control
                ret = (voice.osc.ctl as u16) << 8;
            }

            0x11 => {
                // Wavesample static address 27-20
                ret = (voice.osc.saddr as u16) << 8;
            }

            0x40 | 0x41 => {
                // Timer clear irq
                let timer_idx = (self.reg_select & 0x1) as usize;
                ret = self.timer[timer_idx].preset as u16;
                // Clear IRQ bit (side effect always applied per spec)
                self.irq_pending &= !(1 << timer_idx);
                self.recalc_irq();
            }

            0x43 => {
                // Timer status
                ret = (self.irq_pending & 3) as u16;
            }

            0x4a => {
                // IRQ Pending
                ret = self.irq_pending as u16;
            }

            0x4b => {
                // Address of Interrupting Oscillator
                ret = 0x80;
            }

            0x4c => {
                // Chip Revision
                ret = REVISION;
            }

            _ => {
                // Unhandled read - return 0 (logging skipped per spec)
                ret = 0;
            }
        }

        ret
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    fn make_chip() -> Ics2115 {
        let rom = Arc::new(vec![0u8; 0x200000]);
        let mut chip = Ics2115::new(rom);
        chip.reset();
        chip
    }

    #[test]
    fn test_reg_read_osc_conf_on() {
        let mut chip = make_chip();
        // Set osc_conf bit 2 (eightbit) and turn voice on
        chip.voice[0].osc_conf.set_value(4);
        chip.voice[0].on = true;
        chip.osc_select = 0;
        chip.reg_select = 0x00;

        let val = chip.reg_read();
        // osc_conf=4, on=true -> bit 3 set -> 12 (0xC), shifted left 8 -> 0x0C00
        assert_eq!(val, 0x0C00);
    }

    #[test]
    fn test_reg_read_osc_conf_off() {
        let mut chip = make_chip();
        // Set osc_conf bit 2 (eightbit), voice off
        chip.voice[0].osc_conf.set_value(4);
        chip.voice[0].on = false;
        chip.osc_select = 0;
        chip.reg_select = 0x00;

        let val = chip.reg_read();
        // osc_conf=4, on=false -> bit 3 cleared -> 4 (0x4), shifted left 8 -> 0x0400
        assert_eq!(val, 0x0400);
    }

    #[test]
    fn test_reg_read_fc() {
        let mut chip = make_chip();
        chip.voice[0].osc.fc = 0x1234;
        chip.osc_select = 0;
        chip.reg_select = 0x01;

        let val = chip.reg_read();
        assert_eq!(val, 0x1234);
    }

    #[test]
    fn test_reg_read_start_high() {
        let mut chip = make_chip();
        chip.voice[0].osc.start = 0x12345678;
        chip.osc_select = 0;
        chip.reg_select = 0x02;

        let val = chip.reg_read();
        assert_eq!(val, 0x1234);
    }

    #[test]
    fn test_reg_read_start_low() {
        let mut chip = make_chip();
        chip.voice[0].osc.start = 0x12345678;
        chip.osc_select = 0;
        chip.reg_select = 0x03;

        let val = chip.reg_read();
        assert_eq!(val, 0x5600);
    }

    #[test]
    fn test_reg_read_revision() {
        let mut chip = make_chip();
        chip.osc_select = 0;
        chip.reg_select = 0x4C;

        let val = chip.reg_read();
        assert_eq!(val, 0x0001);
    }

    #[test]
    fn test_reg_read_irq_pending_status() {
        let mut chip = make_chip();
        chip.irq_pending = 3;
        chip.osc_select = 0;
        chip.reg_select = 0x43;

        let val = chip.reg_read();
        assert_eq!(val, 3);
    }

    #[test]
    fn test_reg_read_irq_pending_raw() {
        let mut chip = make_chip();
        chip.irq_pending = 5;
        chip.osc_select = 0;
        chip.reg_select = 0x4A;

        let val = chip.reg_read();
        assert_eq!(val, 5);
    }

    #[test]
    fn test_reg_read_timer_clear_irq_bit0() {
        let mut chip = make_chip();
        chip.irq_pending = 3; // both bits set
        chip.timer[0].preset = 42;
        chip.osc_select = 0;
        chip.reg_select = 0x40;

        let val = chip.reg_read();
        assert_eq!(val, 42);
        // Bit 0 should be cleared
        assert_eq!(chip.irq_pending, 2);
    }

    #[test]
    fn test_reg_read_timer_clear_irq_bit1() {
        let mut chip = make_chip();
        chip.irq_pending = 3; // both bits set
        chip.timer[1].preset = 99;
        chip.osc_select = 0;
        chip.reg_select = 0x41;

        let val = chip.reg_read();
        assert_eq!(val, 99);
        // Bit 1 should be cleared
        assert_eq!(chip.irq_pending, 1);
    }

    #[test]
    fn test_reg_read_irq_source_voice2() {
        let mut chip = make_chip();
        // Set osc_conf irq_pending bit (bit 7) on voice 2 only
        chip.voice[2].osc_conf.set_bit(7, true);
        chip.active_osc = 3;
        chip.osc_select = 0;
        chip.reg_select = 0x0F;

        let val = chip.reg_read();
        // Voice 2 has osc irq -> result = 2 | 0xE0 = 0xE2, bit 7 cleared (osc) -> 0x62
        // Shifted left 8 -> 0x6200
        assert_eq!(val, 0x6200);
        // Bit 7 of voice[2].osc_conf should be cleared
        assert!(!chip.voice[2].osc_conf.bit(7));
    }

    #[test]
    fn test_reg_read_irq_source_none() {
        let mut chip = make_chip();
        // No voices have irq_pending set
        chip.active_osc = 3;
        chip.osc_select = 0;
        chip.reg_select = 0x0F;

        let val = chip.reg_read();
        // No IRQ source found -> 0xFF, shifted left 8 -> 0xFF00
        assert_eq!(val, 0xFF00);
    }

    #[test]
    fn test_reg_read_irq_source_vol_only() {
        let mut chip = make_chip();
        // Set vol_ctrl irq_pending bit (bit 7) on voice 4 only
        chip.voice[4].vol_ctrl.set_bit(7, true);
        chip.active_osc = 5;
        chip.osc_select = 0;
        chip.reg_select = 0x0F;

        let val = chip.reg_read();
        // Voice 4 has vol irq -> result = 4 | 0xE0 = 0xE4, bit 6 cleared (vol) -> 0xA4
        // Shifted left 8 -> 0xA400
        assert_eq!(val, 0xA400);
        // Bit 7 of voice[4].vol_ctrl should be cleared
        assert!(!chip.voice[4].vol_ctrl.bit(7));
    }

    #[test]
    fn test_reg_read_pan() {
        let mut chip = make_chip();
        chip.voice[0].vol.pan = 0x80;
        chip.osc_select = 0;
        chip.reg_select = 0x0C;

        let val = chip.reg_read();
        assert_eq!(val, 0x8000);
    }

    #[test]
    fn test_reg_read_active_osc() {
        let mut chip = make_chip();
        chip.active_osc = 15;
        chip.osc_select = 0;
        chip.reg_select = 0x0E;

        let val = chip.reg_read();
        assert_eq!(val, 15);
    }

    #[test]
    fn test_reg_read_interrupting_osc_address() {
        let mut chip = make_chip();
        chip.osc_select = 0;
        chip.reg_select = 0x4B;

        let val = chip.reg_read();
        assert_eq!(val, 0x80);
    }
}
