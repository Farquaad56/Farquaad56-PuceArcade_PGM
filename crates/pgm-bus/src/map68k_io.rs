//! PGM 68000 bus IO handling: latches, Z80 control, RTC, IRQ.
//! spec: docs/spec/01 §68000 — carte de base (lignes 0xC00002 à 0xC1FFFF)

use crate::map68k::{PgmBus, VideoPort};
use crate::sound::SoundChip;

impl<V: VideoPort, C: SoundChip> PgmBus<V, C> {
    /// Read from IO space (latches, RTC, Z80 window).
    pub(crate) fn io_read(&mut self, a: u32, uds: bool, lds: bool) -> Option<u16> {
        let addr = a & !1; // word-aligned address

        match addr {
            0xC00002 => {
                if lds {
                    Some(self.sound.m68k_latch_read(0) as u16)
                } else {
                    None // even byte only: read 0
                }
            }
            0xC00004 => {
                if lds {
                    Some(self.sound.m68k_latch_read(1) as u16)
                } else {
                    None
                }
            }
            0xC00006 => {
                if lds {
                    let bit = self.rtc.read();
                    Some(bit as u16)
                } else {
                    None
                }
            }
            0xC0000C => {
                if lds {
                    Some(self.sound.m68k_latch_read(2) as u16)
                } else {
                    None
                }
            }
            // Z80 RAM window: 0xC10000-0xC1FFFF
            a if (0xC10000..=0xC1FFFF).contains(&a) => {
                let offset = (a - 0xC10000) as usize;
                if uds && lds {
                    // Full word: ram[o] << 8 | ram[o+1]
                    Some((self.sound.ram[offset] as u16) << 8 | (self.sound.ram[offset + 1] as u16))
                } else if uds {
                    Some((self.sound.ram[offset] as u16) << 8)
                } else if lds {
                    Some(self.sound.ram[offset + 1] as u16)
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    /// Write to IO space (latches, RTC, Z80 control, window).
    pub(crate) fn io_write(&mut self, a: u32, data: u16, uds: bool, lds: bool) -> bool {
        let addr = a & !1; // word-aligned address

        match addr {
            0xC00002 => {
                if lds {
                    self.sound.m68k_latch_write(0, data as u8);
                    true
                } else {
                    false // even byte only: ignored
                }
            }
            0xC00004 => {
                if lds {
                    self.sound.m68k_latch_write(1, data as u8);
                    true
                } else {
                    false
                }
            }
            0xC00006 => {
                if lds {
                    self.rtc.write(data as u8);
                    true
                } else {
                    false
                }
            }
            0xC00008 => {
                // Z80 control: full word, strobes ignored
                self.sound.control(data);
                true
            }
            0xC0000A => {
                // Ignored per spec
                true
            }
            0xC0000C => {
                if lds {
                    self.sound.m68k_latch_write(2, data as u8);
                    true
                } else {
                    false
                }
            }
            // Z80 RAM window: 0xC10000-0xC1FFFF
            a if (0xC10000..=0xC1FFFF).contains(&a) => {
                let offset = (a - 0xC10000) as usize;
                if uds {
                    self.sound.ram[offset] = ((data >> 8) & 0xFF) as u8;
                }
                if lds {
                    self.sound.ram[offset + 1] = (data & 0xFF) as u8;
                }
                true
            }
            _ => false,
        }
    }

    /// Get current IPL level.
    pub fn ipl(&self) -> u8 {
        if self.irq6 {
            6
        } else if self.irq4 {
            4
        } else {
            0
        }
    }

    /// Acknowledge interrupt (autovector).
    pub fn int_ack(&mut self, level: u8) {
        match level {
            6 => self.irq6 = false,
            4 => self.irq4 = false,
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chip_stub::NullChip;
    use crate::map68k::MapKind;
    use crate::rtc::V3021;
    use crate::sound::SoundBoard;
    use crate::video_stub::NullVideo;
    use pgm_prot::Protection;

    fn make_bus() -> PgmBus<NullVideo, NullChip> {
        let rom = vec![0u8; 0x400000];
        let video = NullVideo::new();
        let prot = Protection::for_init("init_espgal");
        let rtc = V3021::new(2000, 1, 1, 0, 0, 0);
        let sound = SoundBoard::new(NullChip::default());

        PgmBus::new(MapKind::Cave, rom, video, prot, rtc, sound)
    }

    #[test]
    fn test_latch0_write_nmi() {
        let mut bus = make_bus();
        // write16(0xC00002, 0x00A5, false, true) -> latch[0] == 0xA5 and nmi_pulse
        bus.write16(0xC00002, 0x00A5, false, true);
        assert_eq!(bus.sound.latch[0], 0xA5);
        assert!(bus.sound.nmi_pulse);

        // read16(0xC00002) == 0x00A5
        let val = bus.read16(0xC00002, true, true);
        assert_eq!(val, 0x00A5);

        // write16(0xC00002, 0xA500, true, false) -> ignored (even byte only)
        bus.write16(0xC00002, 0xA500, true, false);
        assert_eq!(bus.sound.latch[0], 0xA5); // unchanged
    }

    #[test]
    fn test_latch1_write_read() {
        let mut bus = make_bus();
        // write16(0xC00004, 0x00FF, false, true) -> latch[1] == 0xFF
        bus.write16(0xC00004, 0x00FF, false, true);
        assert_eq!(bus.sound.latch[1], 0xFF);

        // read16(0xC00004) == 0x00FF
        let val = bus.read16(0xC00004, true, true);
        assert_eq!(val, 0x00FF);
    }

    #[test]
    fn test_latch2_write_read() {
        let mut bus = make_bus();
        // write16(0xC0000C, 0x0042, false, true) -> latch[2] == 0x42
        bus.write16(0xC0000C, 0x0042, false, true);
        assert_eq!(bus.sound.latch[2], 0x42);

        // read16(0xC0000C) == 0x0042
        let val = bus.read16(0xC0000C, true, true);
        assert_eq!(val, 0x0042);
    }

    #[test]
    fn test_z80_control_halt_release() {
        let mut bus = make_bus();
        // write16(0xC00008, 0x5050) -> halted == false
        bus.write16(0xC00008, 0x5050, true, true);
        assert!(!bus.sound.halted);

        // write16(0xC00008, 0x0000) -> halted == true
        bus.write16(0xC00008, 0x0000, true, true);
        assert!(bus.sound.halted);
    }

    #[test]
    fn test_z80_ram_window_write() {
        let mut bus = make_bus();
        // write16(0xC10000, 0x3E11) -> ram[0] == 0x3E, ram[1] == 0x11
        bus.write16(0xC10000, 0x3E11, true, true);
        assert_eq!(bus.sound.ram[0], 0x3E);
        assert_eq!(bus.sound.ram[1], 0x11);

        // write16(0xC1FFFE, 0x00C9) -> ram[0xFFFF] == 0xC9
        bus.write16(0xC1FFFE, 0x00C9, false, true);
        assert_eq!(bus.sound.ram[0xFFFF], 0xC9);

        // read16(0xC10000) == 0x3E11
        let val = bus.read16(0xC10000, true, true);
        assert_eq!(val, 0x3E11);
    }

    #[test]
    fn test_rtc_serial_protocol() {
        let mut bus = make_bus();
        // Write address bits for addr 0xF (copy clock to RAM), LSB first
        for b in 0..4 {
            let bit = ((0xF >> b) & 1) as u16;
            bus.write16(0xC00006, bit, false, true);
        }

        // Write address bits for addr 5 (day), LSB first
        for b in 0..4 {
            let bit = ((5 >> b) & 1) as u16;
            bus.write16(0xC00006, bit, false, true);
        }

        // Read 8 bits (LSB first) -> should be day value 0x01 for 2000-01-01
        let mut result = 0u8;
        for i in 0..8 {
            let bit = bus.read16(0xC00006, true, true) & 1;
            if bit != 0 {
                result |= 1 << i;
            }
        }
        assert_eq!(result, 0x01);
    }

    #[test]
    fn test_irq_ipl_int_ack() {
        let mut bus = make_bus();
        // Both IRQs set -> IPL 6
        bus.irq4 = true;
        bus.irq6 = true;
        assert_eq!(bus.ipl(), 6);

        // Ack level 6 -> IPL 4
        bus.int_ack(6);
        assert_eq!(bus.ipl(), 4);

        // Ack level 4 -> IPL 0
        bus.int_ack(4);
        assert_eq!(bus.ipl(), 0);
    }
}
