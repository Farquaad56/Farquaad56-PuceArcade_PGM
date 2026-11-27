// license:BSD-3-Clause
// copyright-holders:Alex Marshall, nimitz, austere
// Ported from MAME 0.287 sound/ics2115.cpp (update_volume_envelope l.233-291,
// update_oscillator l.308-359, get_sample l.362-406, playing l.408-411,
// update_ramp l.413-429)

use crate::ics2115::{Ics2115, Voice};

impl Voice {
    /// Update volume envelope (port of ics2115_voice::update_volume_envelope)
    pub fn update_volume_envelope(&mut self) -> i32 {
        // test for boundary cross
        let bc = self.vol.acc >= self.vol.end || self.vol.acc <= self.vol.end;

        let mut ret = 0;
        if self.vol_ctrl.bit(0) || self.vol_ctrl.bit(1) {
            return ret;
        }

        if self.vol_ctrl.bit(6) {
            // invert: subtract
            self.vol.acc = self.vol.acc.wrapping_sub(self.vol.add);
            self.vol.left = (self.vol.acc as i32).wrapping_sub(self.vol.start as i32);
        } else {
            // forward: add
            self.vol.acc = self.vol.acc.wrapping_add(self.vol.add);
            self.vol.left = (self.vol.end as i32).wrapping_sub(self.vol.acc as i32);
        }

        if self.vol.left > 0 {
            return ret;
        }

        if self.vol_ctrl.bit(5) {
            self.vol_ctrl.set_bit(7, true);
            ret = 1;
        }

        if self.osc_conf.bit(2) {
            // eightbit mode: no further processing
            return ret;
        }

        if self.vol_ctrl.bit(3) {
            // loop enabled
            if bc {
                if !self.vol_ctrl.bit(4) {
                    // not bidirectional
                    if !self.vol_ctrl.bit(6) {
                        // forward direction: start - (end - (acc + incr))
                        let tmp = self.vol.acc.wrapping_add(self.vol.incr as u32);
                        let diff = self.vol.end.wrapping_sub(tmp);
                        self.vol.acc = self.vol.start.wrapping_sub(diff);
                    } else {
                        // invert direction: end + ((acc - incr) - start)
                        let tmp = self.vol.acc.wrapping_sub(self.vol.incr as u32);
                        let diff = (tmp as i32).wrapping_sub(self.vol.start as i32);
                        self.vol.acc = (self.vol.end as i32).wrapping_add(diff) as u32;
                    }
                } else {
                    // bidirectional loop
                    if !self.vol_ctrl.bit(6) {
                        // forward: end + (end - (acc + incr))
                        let tmp = self.vol.acc.wrapping_add(self.vol.incr as u32);
                        let diff = self.vol.end.wrapping_sub(tmp);
                        self.vol.acc = self.vol.end.wrapping_add(diff);
                    } else {
                        // invert: start - ((acc - incr) - start)
                        let tmp = self.vol.acc.wrapping_sub(self.vol.incr as u32);
                        let diff = (tmp as i32).wrapping_sub(self.vol.start as i32);
                        self.vol.acc = (self.vol.start as i32).wrapping_sub(diff) as u32;
                    }
                }
            }
        } else {
            // no loop: mark done
            self.vol_ctrl.set_bit(0, true);
        }

        ret
    }

    /// Update oscillator position (port of ics2115_voice::update_oscillator)
    pub fn update_oscillator(&mut self) -> i32 {
        let mut ret = 0;
        if self.osc_conf.bit(1) {
            // stop bit set
            return ret;
        }

        let step: u32 = (self.osc.fc as u32) << 2;

        if self.osc_conf.bit(6) {
            // invert direction
            self.osc.acc = self.osc.acc.wrapping_sub(step);
            self.osc.left = (self.osc.acc as i32).wrapping_sub(self.osc.start as i32);
        } else {
            // forward direction
            self.osc.acc = self.osc.acc.wrapping_add(step);
            self.osc.left = (self.osc.end as i32).wrapping_sub(self.osc.acc as i32);
        }

        if self.osc.left > 0 {
            return ret;
        }

        // reached end of sample range
        if self.osc_conf.bit(5) {
            self.osc_conf.set_bit(7, true);
            ret = 1;
        }

        if self.osc_conf.bit(3) {
            // loop enabled
            if self.osc_conf.bit(4) {
                // bidirectional: toggle direction
                let invert = !self.osc_conf.bit(6);
                self.osc_conf.set_bit(6, invert);
            }

            if self.osc_conf.bit(6) {
                // now going backward
                self.osc.acc = (self.osc.end as i32).wrapping_add(self.osc.left) as u32;
                self.osc.left = (self.osc.acc as i32).wrapping_sub(self.osc.start as i32);
            } else {
                // going forward again
                self.osc.acc = (self.osc.start as i32).wrapping_sub(self.osc.left) as u32;
                self.osc.left = (self.osc.end as i32).wrapping_sub(self.osc.acc as i32);
            }
        } else {
            // no loop: stop voice
            self.on = false;
            self.osc_conf.set_bit(1, true);
            if !self.osc_conf.bit(6) {
                self.osc.acc = self.osc.end;
            } else {
                self.osc.acc = self.osc.start;
            }
        }

        ret
    }

    /// Check if voice is playing (port of ics2115_voice::playing)
    pub fn playing(&self) -> bool {
        self.on && !self.osc_conf.bit(1)
    }

    /// Update attack/release ramp (port of ics2115_voice::update_ramp)
    pub fn update_ramp(&mut self) {
        if self.on && !self.osc_conf.bit(1) {
            // slow attack
            if self.ramp < 0x40 {
                self.ramp += 1;
            } else {
                self.ramp = 0x40;
            }
        } else {
            // slow release
            if self.ramp > 0 {
                self.ramp -= 1;
            }
        }
    }
}

impl Ics2115 {
    /// Get interpolated sample from voice (port of get_sample)
    pub fn get_sample(&self, v: &Voice) -> i32 {
        let curaddr = v.osc.acc >> 12;
        let mut nextaddr = curaddr + 2;

        // Check for loop wrap-around interpolation point
        if v.on
            && v.osc_conf.bit(3)
            && !v.osc_conf.bit(4)
            && (v.osc.left < ((v.osc.fc as i32) << 2))
        {
            nextaddr = v.osc.start >> 12;
        }

        let sample1: i32;
        let sample2: i32;

        if v.osc_conf.bit(0) {
            // u-law format
            let s1 = self.read_sample(v, curaddr);
            let s2 = self.read_sample(v, curaddr + 1);
            sample1 = self.tables().ulaw[s1 as usize] as i32;
            sample2 = self.tables().ulaw[s2 as usize] as i32;
        } else if v.osc_conf.bit(2) {
            // 8-bit format
            let s1 = self.read_sample(v, curaddr);
            let s2 = self.read_sample(v, curaddr + 1);
            sample1 = ((s1 as i8) as i32) << 8;
            sample2 = ((s2 as i8) as i32) << 8;
        } else {
            // 16-bit format
            let s1_lo = self.read_sample(v, curaddr);
            let s1_hi = self.read_sample(v, curaddr + 1);
            sample1 = (s1_lo as i32) | (((s1_hi as i8) as i32) << 8);

            let s2_lo = self.read_sample(v, nextaddr);
            let s2_hi = self.read_sample(v, nextaddr + 1);
            sample2 = (s2_lo as i32) | (((s2_hi as i8) as i32) << 8);
        }

        // Linear interpolation
        let diff = sample2 - sample1;
        let fract = ((v.osc.acc & 0xff8) >> 3) as i32;
        ((sample1 << 9) + (diff * fract)) >> 9
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ics2115::Flags;
    use std::sync::Arc;

    fn make_test_rom() -> Arc<Vec<u8>> {
        // Build ROM with known pattern: byte at addr a = (a & 0xFF)
        let mut rom_data = vec![0u8; 0x200000];
        for (i, slot) in rom_data.iter_mut().enumerate() {
            *slot = i as u8;
        }
        Arc::new(rom_data)
    }

    fn make_voice(saddr: u8) -> Voice {
        Voice {
            osc: crate::ics2115::Osc {
                left: 0,
                acc: 0,
                start: 0,
                end: 0,
                fc: 0,
                ctl: 0,
                saddr,
            },
            vol: crate::ics2115::Vol {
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
    fn test_oscillator_no_loop() {
        let rom = make_test_rom();
        let _chip = Ics2115::new(rom);

        // Oscillator without loop: start 0x1000<<12, end 0x1010<<12, fc=0x0400 (step=1 byte)
        let mut v = make_voice(0);
        v.osc.start = 0x1000 << 12;
        v.osc.end = 0x1010 << 12;
        v.osc.acc = v.osc.start;
        v.osc.fc = 0x0400;
        v.on = true;

        // First 15 calls: acc advances, no loop reached
        for _ in 0..15 {
            let ret = v.update_oscillator();
            assert_eq!(ret, 0);
        }
        assert_eq!(v.osc.acc, (0x100F << 12));

        // 16th call: reaches end, no loop -> stop
        let ret = v.update_oscillator();
        assert_eq!(ret, 0);
        assert!(!v.on);
        assert!(v.osc_conf.bit(1)); // stop bit set
        assert_eq!(v.osc.acc, v.osc.end);

        // With IRQ enabled (bit 5)
        let mut v2 = make_voice(0);
        v2.osc.start = 0x1000 << 12;
        v2.osc.end = 0x1010 << 12;
        v2.osc.acc = v2.osc.start;
        v2.osc.fc = 0x0400;
        v2.on = true;
        v2.osc_conf.set_bit(5, true); // irq

        for _ in 0..15 {
            v2.update_oscillator();
        }
        let ret = v2.update_oscillator();
        assert_eq!(ret, 1);
        assert!(v2.osc_conf.bit(7)); // irq_pending set
    }

    #[test]
    fn test_oscillator_loop_forward() {
        let rom = make_test_rom();
        let _chip = Ics2115::new(rom);

        // Same setup but with loop bit (bit 3)
        let mut v = make_voice(0);
        v.osc.start = 0x1000 << 12;
        v.osc.end = 0x1010 << 12;
        v.osc.acc = v.osc.start;
        v.osc.fc = 0x0400;
        v.on = true;
        v.osc_conf.set_bit(3, true); // loop

        for _ in 0..15 {
            v.update_oscillator();
        }
        // At end: acc wraps back to start (left=0)
        let ret = v.update_oscillator();
        assert_eq!(ret, 0);
        assert!(v.on);
        assert_eq!(v.osc.acc, v.osc.start);
    }

    #[test]
    fn test_oscillator_loop_bidirectional() {
        let rom = make_test_rom();
        let _chip = Ics2115::new(rom);

        // Bidirectional loop (bits 3 + 4)
        let mut v = make_voice(0);
        v.osc.start = 0x1000 << 12;
        v.osc.end = 0x1010 << 12;
        v.osc.acc = v.osc.start;
        v.osc.fc = 0x0400;
        v.on = true;
        v.osc_conf.set_bit(3, true); // loop
        v.osc_conf.set_bit(4, true); // bidirectional

        for _ in 0..15 {
            v.update_oscillator();
        }
        // At end: invert direction, acc = end + left (left=0) -> acc=end
        let ret = v.update_oscillator();
        assert_eq!(ret, 0);
        assert!(v.on);
        assert!(v.osc_conf.bit(6)); // invert now true
        assert_eq!(v.osc.acc, v.osc.end);
    }

    #[test]
    fn test_get_sample_8bit() {
        let rom = make_test_rom();
        let chip = Ics2115::new(rom);

        // 8-bit mode (bit 2), acc at 0x1000<<12, fc=0x400
        let mut v = make_voice(0);
        v.osc_conf.set_bit(2, true); // eightbit
        v.osc.acc = 0x1000 << 12;
        v.osc.fc = 0x400;
        v.on = true;

        // fract=0 -> sample1 only (rom[0]=0)
        let sample = chip.get_sample(&v);
        assert_eq!(sample, 0);

        // fract=0x100 (acc has fractional part)
        v.osc.acc = (0x1000 << 12) | 0x800;
        let sample = chip.get_sample(&v);
        assert_eq!(sample, 128);
    }

    #[test]
    fn test_get_sample_16bit() {
        let rom = make_test_rom();
        let chip = Ics2115::new(rom);

        // 16-bit mode (no bit 0 or 2), acc at 0x1002<<12
        let mut v = make_voice(0);
        v.osc.acc = 0x1002 << 12;
        v.on = true;

        // sample1 = rom[0x1002] | (rom[0x1003]<<8) = 0x02 | (0x03<<8) = 0x0302
        let sample = chip.get_sample(&v);
        assert_eq!(sample, 0x0302);
    }

    #[test]
    fn test_get_sample_ulaw() {
        let rom = make_test_rom();
        let chip = Ics2115::new(rom);

        // u-law mode (bit 0), acc at 0x1000<<12
        let mut v = make_voice(0);
        v.osc_conf.set_bit(0, true); // ulaw
        v.osc.acc = 0x1000 << 12;
        v.on = true;

        // rom[0]=0 -> ulaw[0] = 32124
        let sample = chip.get_sample(&v);
        assert_eq!(sample, 32124);
    }

    #[test]
    fn test_volume_envelope() {
        let rom = make_test_rom();
        let _chip = Ics2115::new(rom);

        // Volume envelope: vol_ctrl=0 (not done/stop), acc advancing toward end
        let mut v = make_voice(0);
        v.vol.acc = 0x100 << 10;
        v.vol.add = 0x10;
        v.vol.end = 0x200 << 10;
        v.osc_conf.set_bit(2, true); // eightbit (simplifies envelope logic)

        let ret = v.update_volume_envelope();
        assert_eq!(ret, 0);
        assert!(v.vol.left > 0);

        // With done bit set: nothing changes
        v.vol_ctrl.set_bit(0, true);
        let old_acc = v.vol.acc;
        let ret = v.update_volume_envelope();
        assert_eq!(ret, 0);
        assert_eq!(v.vol.acc, old_acc);
    }

    #[test]
    fn test_update_ramp() {
        let rom = make_test_rom();
        let _chip = Ics2115::new(rom);

        // Attack: on=true, not stopped -> ramp increases to 0x40
        let mut v = make_voice(0);
        v.on = true;
        assert!(!v.osc_conf.bit(1)); // not stopped

        for _ in 0..64 {
            v.update_ramp();
        }
        assert_eq!(v.ramp, 0x40);

        // Release: on=false -> ramp decreases to 0
        v.on = false;
        for _ in 0..100 {
            v.update_ramp();
        }
        assert_eq!(v.ramp, 0);
    }

    #[test]
    fn test_playing() {
        let rom = make_test_rom();
        let _chip = Ics2115::new(rom);

        let mut v = make_voice(0);
        v.on = true;
        assert!(v.playing());

        // Stop bit set -> not playing
        v.osc_conf.set_bit(1, true);
        assert!(!v.playing());

        // on=false -> not playing
        v.on = false;
        v.osc_conf.set_bit(1, false);
        assert!(!v.playing());
    }
}
