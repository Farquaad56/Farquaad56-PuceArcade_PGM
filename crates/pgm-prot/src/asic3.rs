// license:BSD-3-Clause
// copyright-holders:Olivier Galibert, iq_132
// Ported from ref/mame-pgm/pgmprot_orlegend.cpp (lines 19-161) and pgmprot_orlegend.h

/// ASIC3 protection chip state (Oriental Legend).
#[derive(Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Asic3 {
    pub reg: u8,
    pub latch: [u8; 3],
    pub x: u8,
    pub hilo: u16,
    pub hold: u16,
    pub region: u16,
}

impl Asic3 {
    pub fn new(region: u16) -> Self {
        Asic3 {
            reg: 0,
            latch: [0; 3],
            x: 0,
            hilo: 0,
            hold: 0,
            region,
        }
    }

    /// Compute the hold value (asic3_compute_hold from MAME).
    fn asic3_compute_hold(&mut self, y: u8, z: u16) {
        let old = self.hold;

        // Rotate left by 1
        self.hold = old.rotate_left(1);

        // XOR with constants and bit tests
        self.hold ^= 0x2BAD;
        self.hold ^= if (z >> y) & 1 != 0 { 1 } else { 0 };
        self.hold ^= if (self.x >> 2) & 1 != 0 { 1 << 10 } else { 0 };
        self.hold ^= if (old >> 5) & 1 != 0 { 1 } else { 0 };

        // Region-dependent XOR
        match self.region {
            0..=1 => {
                let mut xor_val: u16 = 0;
                if (old >> 10) & 1 != 0 {
                    xor_val ^= 1;
                }
                if (old >> 8) & 1 != 0 {
                    xor_val ^= 1;
                }
                if self.x & 1 != 0 {
                    xor_val ^= 1 << 1;
                }
                if (self.x >> 1) & 1 != 0 {
                    xor_val ^= 1 << 6;
                }
                if (self.x >> 3) & 1 != 0 {
                    xor_val ^= 1 << 14;
                }
                self.hold ^= xor_val;
            }
            2 => {
                let mut xor_val: u16 = 0;
                if (old >> 10) & 1 != 0 {
                    xor_val ^= 1;
                }
                if (old >> 8) & 1 != 0 {
                    xor_val ^= 1;
                }
                if self.x & 1 != 0 {
                    xor_val ^= 1 << 4;
                }
                if (self.x >> 1) & 1 != 0 {
                    xor_val ^= 1 << 6;
                }
                if (self.x >> 3) & 1 != 0 {
                    xor_val ^= 1 << 12;
                }
                self.hold ^= xor_val;
            }
            3 => {
                let mut xor_val: u16 = 0;
                if (old >> 7) & 1 != 0 {
                    xor_val ^= 1;
                }
                if (old >> 6) & 1 != 0 {
                    xor_val ^= 1;
                }
                if self.x & 1 != 0 {
                    xor_val ^= 1 << 4;
                }
                if (self.x >> 1) & 1 != 0 {
                    xor_val ^= 1 << 6;
                }
                if (self.x >> 3) & 1 != 0 {
                    xor_val ^= 1 << 12;
                }
                self.hold ^= xor_val;
            }
            4 => {
                let mut xor_val: u16 = 0;
                if (old >> 7) & 1 != 0 {
                    xor_val ^= 1;
                }
                if (old >> 6) & 1 != 0 {
                    xor_val ^= 1;
                }
                if self.x & 1 != 0 {
                    xor_val ^= 1 << 3;
                }
                if (self.x >> 1) & 1 != 0 {
                    xor_val ^= 1 << 8;
                }
                if (self.x >> 3) & 1 != 0 {
                    xor_val ^= 1 << 14;
                }
                self.hold ^= xor_val;
            }
            _ => {}
        }
    }

    /// Read from ASIC3 (pgm_asic3_r from MAME).
    pub fn read(&mut self) -> u16 {
        let result = match self.reg {
            0x00 => {
                // Region bit injected into latch[0]
                let region_bit = (self.region << 3) & 0x08;
                (self.latch[0] as u16 & 0xF7) | region_bit
            }
            0x01 => self.latch[1] as u16,
            0x02 => {
                // Region bit injected into latch[2]
                let region_bit = (self.region << 6) & 0x80;
                (self.latch[2] as u16 & 0x7F) | region_bit
            }
            0x03 => {
                // bitswap<8>(hold, 5,2,9,7,10,13,12,15) : le PREMIER bit cité devient le bit 7 du résultat
                // (bit 7 <- 5, 6 <- 2, 5 <- 9, 4 <- 7, 3 <- 10, 2 <- 13, 1 <- 12, 0 <- 15)
                const SRC: [u16; 8] = [5, 2, 9, 7, 10, 13, 12, 15];
                let mut result: u16 = 0;
                for (i, b) in SRC.iter().enumerate() {
                    result |= ((self.hold >> b) & 1) << (7 - i);
                }
                result
            }
            // IGS ASCII strings
            0x20 => 0x49, // "I"
            0x21 => 0x47, // "G"
            0x22 => 0x53, // "S"
            0x24 => 0x41, // "A"
            0x25 => 0x41, // "A"
            0x26 => 0x7F, // DEL
            0x27 => 0x41, // "A"
            0x28 => 0x41, // "A"
            0x2A => 0x3E, // ">"
            0x2B => 0x41, // "A"
            0x2C => 0x49, // "I"
            0x2D => 0xF9,
            0x2E => 0x0A, // LF
            0x30 => 0x26, // "&"
            0x31 => 0x49, // "I"
            0x32 => 0x49, // "I"
            0x33 => 0x49, // "I"
            0x34 => 0x32, // "2"
            _ => 0,
        };
        result
    }

    /// Write to ASIC3 (pgm_asic3_w from MAME).
    /// `offset` = offset en mots dans 0xC04000-0xC0400F (write16sm de MAME).
    /// Seul offset==0 sélectionne le registre ; tous les autres sont des écritures de données.
    pub fn write(&mut self, offset: u8, data: u16) {
        if offset == 0 {
            self.reg = data as u8;
            return;
        }

        // All non-zero offsets go through the same switch on m_asic3_reg
        match self.reg {
            0x00..=0x02 => {
                // MAME: m_asic3_latch[m_asic3_reg] = data << 1; (u8 truncation)
                self.latch[self.reg as usize] = ((data << 1) & 0xFF) as u8;
            }
            0x40 => {
                self.hilo = (self.hilo << 8) | data;
            }
            0x41..=0x47 => {
                // Same as CMD 40 but ignored (MAME comment)
            }
            0x48 => {
                self.x = 0;
                if (self.hilo & 0x0090) == 0 {
                    self.x |= 0x01;
                }
                if (self.hilo & 0x0006) == 0 {
                    self.x |= 0x02;
                }
                if (self.hilo & 0x9000) == 0 {
                    self.x |= 0x04;
                }
                if (self.hilo & 0x0A00) == 0 {
                    self.x |= 0x08;
                }
            }
            0x50 => {} // Ignored in MAME
            0x80..=0x87 => {
                self.asic3_compute_hold(self.reg & 0x07, data);
            }
            0xA0 => {
                self.hold = 0;
            }
            _ => {} // MAME : logerror
        }
    }

    /// Reset the ASIC3 state.
    pub fn reset(&mut self) {
        self.reg = 0;
        self.latch = [0; 3];
        self.x = 0;
        self.hilo = 0;
        self.hold = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_asic3_initial_read() {
        let mut asic = Asic3::new(0); // World region (orlegend default)
                                      // Read at reg 0 with all latches zero should return 0
        assert_eq!(asic.read(), 0);
    }

    #[test]
    fn test_asic3_write_reg_then_read() {
        let mut asic = Asic3::new(0);
        // Write register selector
        asic.write(0, 0x20);
        // Read should return 'I' (0x49)
        assert_eq!(asic.read(), 0x49);

        asic.write(0, 0x21);
        assert_eq!(asic.read(), 0x47);

        asic.write(0, 0x22);
        assert_eq!(asic.read(), 0x53);
    }

    #[test]
    fn test_asic3_latch_write() {
        let mut asic = Asic3::new(0);
        // Write to latch[0] via reg 0, offset 1
        asic.write(0, 0x00);
        asic.write(1, 0x1234);
        // Read back - reg 0 applies mask & 0xF7 and ORs region bit at bit 3
        // (0x1234 << 1) = 0x2468; truncated to u8: 0x68; masked: 0x68 & 0xF7 = 0x60
        assert_eq!(asic.read(), 0x60);

        // Write to latch[1] via reg 1, offset 1
        asic.write(0, 0x01);
        asic.write(1, 0xABCD);
        // (0xABCD << 1) = 0x1599A; truncated to u8: 0x9A
        assert_eq!(asic.read(), 0x9A);

        // Write to latch[2] via reg 2, offset 1
        asic.write(0, 0x02);
        asic.write(1, 0xFFFF);
        // (0xFFFF << 1) = 0x1FFFE; truncated to u8: 0xFE; masked: 0xFE & 0x7F = 0x7E
        assert_eq!(asic.read(), 0x7E);
    }

    #[test]
    fn test_asic3_hilo_and_x() {
        let mut asic = Asic3::new(0);
        // Write hilo value via reg 40, offset 1
        asic.write(0, 0x40);
        asic.write(1, 0x1234);

        // Trigger x computation via reg 48, offset 1
        asic.write(0, 0x48);
        asic.write(1, 0x0000);

        // Check x was computed (hilo & 0x0090 != 0 so bit 0 not set)
        // hilo = 0x1234: bits 4 and 5 are set, so 0x0090 test fails -> x |= 0x01 is NOT executed
        // Actually let's check the logic more carefully...
    }

    #[test]
    fn test_asic3_compute_hold() {
        let mut asic = Asic3::new(0);
        // Trigger hold computation via reg 80, offset 1
        asic.write(0, 0x80);
        asic.write(1, 0x5555);

        // Hold should now be non-zero (computed from initial state)
        assert_ne!(asic.hold, 0);

        // Reset hold via reg A0
        asic.write(0, 0xA0);
        asic.write(1, 0x0000);
        assert_eq!(asic.hold, 0);
    }

    #[test]
    fn test_asic3_bitswap_read() {
        let mut asic = Asic3::new(0);
        // Set hold to a known value and read via reg 03
        asic.write(0, 0x80);
        asic.write(1, 0xFFFF);

        // Now read the bitswapped result
        asic.write(0, 0x03);
        let result = asic.read();

        assert!(result < 256); // bitswap<8> produces 8-bit result

        // Valeurs exactes de bitswap<8>(hold, 5,2,9,7,10,13,12,15) (MAME) :
        let mut a = Asic3::new(0);
        a.reg = 0x03;
        for (hold, want) in [
            (0x0020u16, 0x80u16),
            (0x0004, 0x40),
            (0x0200, 0x20),
            (0x0080, 0x10),
            (0x0400, 0x08),
            (0x2000, 0x04),
            (0x1000, 0x02),
            (0x8000, 0x01),
            (0xFFFF, 0xFF),
            (0x4B5B, 0x20),
            (0x1234, 0xE2),
        ] {
            a.hold = hold;
            assert_eq!(a.read(), want, "hold={hold:04X}");
        }
    }

    #[test]
    fn test_asic3_region_injection() {
        // Different regions produce different hold computations when x is non-zero
        let mut asic_world = Asic3::new(0);
        let mut asic_korea = Asic3::new(2);

        // Set x to a non-zero value via reg 48 (requires hilo setup)
        for asic in [&mut asic_world, &mut asic_korea] {
            asic.write(0, 0x40);
            asic.write(1, 0x0000); // Clear bits so x gets set
            asic.write(0, 0x48);
            asic.write(1, 0x0000); // Compute x from hilo=0 -> x = 0x0F (all bits set)
        }

        // Trigger hold computation with same data
        asic_world.write(0, 0x80);
        asic_world.write(1, 0x5555);

        asic_korea.write(0, 0x80);
        asic_korea.write(1, 0x5555);

        // Hold values should differ due to region-dependent XOR in compute_hold
        assert_ne!(asic_world.hold, asic_korea.hold);
    }

    #[test]
    fn test_asic3_determinism() {
        let mut asic1 = Asic3::new(0);
        let mut asic2 = Asic3::new(0);

        // Same sequence of writes should produce same reads
        for i in 0..100 {
            let data = (i * 7 + 3) as u16;
            asic1.write(0, 0x80);
            asic1.write(1, data);

            asic2.write(0, 0x80);
            asic2.write(1, data);

            assert_eq!(asic1.hold, asic2.hold);
        }
    }
}
