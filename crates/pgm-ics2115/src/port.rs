// license:BSD-3-Clause
// copyright-holders:Alex Marshall, nimitz, austere
// Ported from MAME 0.287 sound/ics2115.cpp (read l.931-971, write l.973-990, timer_cb l.1083-1091)

use crate::ics2115::Ics2115;

impl Ics2115 {
    /// Read from port (port of read() l.931-971)
    pub fn read(&mut self, offset: u8) -> u8 {
        match offset {
            0 => {
                // IRQ status register
                let mut val = 0u8;
                if self.irq_on {
                    val |= 0x80;
                    if (self.irq_enabled & 3) != 0 && (self.irq_pending & 3) != 0 {
                        val |= 1;
                    }
                    for i in 0..=self.active_osc as usize {
                        if self.voice[i].osc_conf.bit(7) {
                            val |= 2;
                            break;
                        }
                    }
                }
                val
            }
            1 => self.reg_select,
            2 => (self.reg_read() & 0xff) as u8,
            3 => ((self.reg_read() >> 8) & 0xff) as u8,
            _ => {
                // LOGUNK skipped per spec
                0
            }
        }
    }

    /// Write to port (port of write() l.973-990)
    pub fn write(&mut self, offset: u8, data: u8) {
        match offset {
            1 => {
                self.reg_select = data;
            }
            2 => {
                self.reg_write(data as u16, 0x00ff);
            }
            3 => {
                self.reg_write((data as u16) << 8, 0xff00);
            }
            _ => {
                // LOGUNK skipped per spec
            }
        }
    }

    /// Timer callback (port of timer_cb l.1083-1091)
    pub fn timer_cb(&mut self, i: usize) {
        let timer_bit = i & 1;
        if ((self.irq_pending >> timer_bit) & 1) == 0 {
            self.irq_pending |= 1 << timer_bit;
            self.recalc_irq();
        }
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
    fn test_read_revision() {
        let mut chip = make_chip();
        // Select revision register (0x4C) and read high byte
        chip.write(1, 0x4C);
        let low = chip.read(2);
        let high = chip.read(3);
        assert_eq!(low, 0x01);
        assert_eq!(high, 0x00);
    }

    #[test]
    fn test_write_reg_select() {
        let mut chip = make_chip();
        chip.write(1, 0xAB);
        assert_eq!(chip.reg_select, 0xAB);
    }

    #[test]
    fn test_timer_cb_sets_irq_pending() {
        let mut chip = make_chip();
        // Enable timer IRQs
        chip.irq_enabled = 3;

        // Trigger timer 0 callback
        chip.timer_cb(0);
        assert_eq!(chip.irq_pending, 1);
        assert!(chip.irq_on);

        // Trigger timer 1 callback
        chip.timer_cb(1);
        assert_eq!(chip.irq_pending, 3);
    }

    #[test]
    fn test_timer_cb_no_duplicate() {
        let mut chip = make_chip();
        chip.irq_enabled = 3;

        // Trigger timer 0 twice - should only set bit once
        chip.timer_cb(0);
        assert_eq!(chip.irq_pending, 1);
        chip.timer_cb(0);
        assert_eq!(chip.irq_pending, 1);
    }

    #[test]
    fn test_read_irq_status() {
        let mut chip = make_chip();

        // No IRQ -> read(0) returns 0
        assert_eq!(chip.read(0), 0);

        // Set irq_on manually and check bit 7
        chip.irq_on = true;
        assert_eq!(chip.read(0), 0x80);
    }
}
