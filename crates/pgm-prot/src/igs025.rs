// license:BSD-3-Clause
// copyright-holders:David Haywood, ElSemi
// Ported from ref/mame-pgm/igs025.cpp (lines 19-137, 234-339) and igs025.h

/// IGS025 protection chip state.
#[derive(Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Igs025 {
    pub kb_prot_hold: u16,
    pub kb_prot_hilo: u16,
    pub kb_prot_hilo_select: u16,
    pub kb_cmd: i32,
    pub kb_reg: i32,
    pub kb_ptr: i32,
    pub kb_swap: u8,
    pub olds_bs: u16,
    pub kb_cmd3: u16,

    // Public fields (set by caller)
    pub external_pending: bool,
    #[cfg_attr(feature = "serde", serde(skip))]
    pub kb_source_data: Option<&'static [[u8; 0xEC]]>,
    pub kb_game_id: u32,
    pub kb_region: u32,
}

impl Default for Igs025 {
    fn default() -> Self {
        Self::new()
    }
}

impl Igs025 {
    /// Create a new IGS025 instance (device_start).
    pub fn new() -> Self {
        Igs025 {
            kb_prot_hold: 0,
            kb_prot_hilo: 0,
            kb_prot_hilo_select: 0,
            kb_cmd: 0,
            kb_reg: 0,
            kb_ptr: 0,
            kb_swap: 0,
            olds_bs: 0,
            kb_cmd3: 0,
            external_pending: false,
            kb_source_data: None,
            kb_game_id: 0,
            kb_region: 0,
        }
    }

    /// Reset the IGS025 state (device_reset).
    pub fn reset(&mut self) {
        self.kb_prot_hold = 0;
        self.kb_prot_hilo = 0;
        self.kb_prot_hilo_select = 0;
        self.kb_cmd = 0;
        self.kb_reg = 0;
        self.kb_ptr = 0;
        self.kb_swap = 0;
        self.olds_bs = 0;
        self.kb_cmd3 = 0;
        // PORT-NOTE: m_execute_external est un appel immédiat dans MAME ; ici un drapeau consommé par l'appelant, effacé au reset.
        self.external_pending = false;
    }

    /// Write to IGS025 (killbld_igs025_prot_w from MAME).
    pub fn killbld_igs025_prot_w(&mut self, offset: u8, data: u16) {
        if offset == 0 {
            self.kb_cmd = data as i32;
        } else {
            match self.kb_cmd {
                0x00 => {
                    self.kb_reg = data as i32;
                }
                0x01 => {
                    // drgw3
                    if data == 0x0002 {
                        // Execute command - trigger external callback
                        self.external_pending = true;
                    }
                }
                0x02 => {
                    // killbld
                    if data == 0x0001 {
                        // Execute command - trigger external callback
                        self.external_pending = true;
                        self.kb_reg += 1;
                    }
                }
                0x03 => {
                    self.kb_swap = data as u8;
                }
                0x04 => {
                    // m_kb_ptr = data; // Suspect. Not good for drgw3
                }
                0x20..=0x27 => {
                    self.kb_ptr += 1;
                    self.killbld_protection_calculate_hold((self.kb_cmd & 0x0f) as u8, data & 0xff);
                }
                _ => {}
            }
        }
    }

    /// drgw2_d80000_protection_w (igs025.cpp l.191-232).
    pub fn drgw2_d80000_protection_w(&mut self, offset: u8, data: u16) {
        if offset == 0 {
            self.kb_cmd = data as i32;
            return;
        }

        // 0x08-0x0c, 0x15, 0x17, 0xf2 : ignorés (MAME : logerror)
        if let 0x20..=0x27 = self.kb_cmd {
            self.kb_ptr += 1;
            self.killbld_protection_calculate_hold((self.kb_cmd & 0x0f) as u8, data & 0xff);
        }
    }

    /// Read from IGS025 (killbld_igs025_prot_r from MAME).
    pub fn killbld_igs025_prot_r(&mut self, offset: u8) -> u16 {
        if offset != 0 {
            match self.kb_cmd {
                0x00 => {
                    // drgw3 - bitswap<8>(v, 0,1,2,3,4,5,6,7) : inversion des 8 bits (bit 7 <- bit 0)
                    (((self.kb_swap as u16 + 1) & 0x7f) as u8).reverse_bits() as u16
                }
                0x01 => (self.kb_reg & 0x7f) as u16,
                0x02 => self.olds_bs | 0x80,
                0x03 => self.kb_cmd3,
                0x05 => {
                    match self.kb_ptr {
                        1 => (0x3f00 | (self.kb_game_id & 0xff)) as u16,
                        2 => (0x3f00 | ((self.kb_game_id >> 8) & 0xff)) as u16,
                        3 => (0x3f00 | ((self.kb_game_id >> 16) & 0xff)) as u16,
                        4 => (0x3f00 | ((self.kb_game_id >> 24) & 0xff)) as u16,
                        _ => {
                            // >= 5: bitswap<8>(hold, 5,2,9,7,10,13,12,15)
                            const SRC: [u16; 8] = [5, 2, 9, 7, 10, 13, 12, 15];
                            let mut result: u16 = 0;
                            for (i, b) in SRC.iter().enumerate() {
                                result |= ((self.kb_prot_hold >> b) & 1) << (7 - i);
                            }
                            0x3f00 | result
                        }
                    }
                }
                0x40 => {
                    self.killbld_protection_calculate_hilo();
                    0 // Read and then discarded
                }
                _ => 0,
            }
        } else {
            0
        }
    }

    /// Protection hold calculation (killbld_protection_calculate_hold from MAME).
    fn killbld_protection_calculate_hold(&mut self, y: u8, z: u16) {
        let old = self.kb_prot_hold;

        // Rotate left by 1
        self.kb_prot_hold = old.rotate_left(1);

        // XOR with constants and bit tests
        self.kb_prot_hold ^= 0x2bad;
        self.kb_prot_hold ^= if (z >> y) & 1 != 0 { 1 } else { 0 };
        self.kb_prot_hold ^= if (old >> 7) & 1 != 0 { 1 << 0 } else { 0 };
        self.kb_prot_hold ^= if ((!old) >> 13) & 1 != 0 { 1 << 4 } else { 0 };
        self.kb_prot_hold ^= if (old >> 3) & 1 != 0 { 1 << 11 } else { 0 };

        // XOR with shifted hilo value
        self.kb_prot_hold ^= (self.kb_prot_hilo & !0x0408) << 1;
    }

    /// Protection hilo calculation (killbld_protection_calculate_hilo from MAME).
    fn killbld_protection_calculate_hilo(&mut self) {
        self.kb_prot_hilo_select += 1;

        if self.kb_prot_hilo_select > 0xeb {
            self.kb_prot_hilo_select = 0;
        }

        // Source data lookup (requires kb_source_data to be set by caller)
        let source = match self.kb_source_data {
            Some(data) => data[self.kb_region as usize][self.kb_prot_hilo_select as usize],
            None => 0,
        };

        if self.kb_prot_hilo_select & 1 != 0 {
            // Odd: update high byte
            self.kb_prot_hilo = (self.kb_prot_hilo & 0x00ff) | ((source as u16) << 8);
        } else {
            // Even: update low byte
            self.kb_prot_hilo = (self.kb_prot_hilo & 0xff00) | (source as u16);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_drgw2_d80000_w() {
        let mut chip = Igs025::new();
        chip.drgw2_d80000_protection_w(0, 0x00);
        chip.drgw2_d80000_protection_w(1, 0x1234); // cmd 0 : ignoré (pas de kb_reg pour drgw2)
        assert_eq!(chip.kb_reg, 0);
        chip.drgw2_d80000_protection_w(0, 0x21);
        chip.drgw2_d80000_protection_w(1, 0x02); // bit 1 de 0x02 = 1
        assert_eq!(chip.kb_ptr, 1);
        // old = 0 : rotate 0, ^0x2bad, ^1 (bit z,y), ^ (~0 bit13)<<4 = 0x10 -> 0x2bbc
        assert_eq!(chip.kb_prot_hold, 0x2bbc);
        chip.drgw2_d80000_protection_w(0, 0x05);
        assert_eq!(chip.killbld_igs025_prot_r(1), 0x3f00);
    }

    #[test]
    fn test_igs025_reset_state() {
        let mut chip = Igs025::new();

        // Modify some state
        chip.kb_cmd = 42;
        chip.kb_reg = 100;
        chip.kb_prot_hold = 0x1234;

        // Reset should clear everything
        chip.reset();

        assert_eq!(chip.kb_cmd, 0);
        assert_eq!(chip.kb_reg, 0);
        assert_eq!(chip.kb_ptr, 0);
        assert_eq!(chip.kb_swap, 0);
        assert_eq!(chip.kb_prot_hold, 0);
        assert_eq!(chip.kb_prot_hilo, 0);
        assert_eq!(chip.kb_prot_hilo_select, 0);
        assert_eq!(chip.olds_bs, 0);
        assert_eq!(chip.kb_cmd3, 0);
    }

    #[test]
    fn test_igs025_write_command() {
        let mut chip = Igs025::new();

        // Write command at offset 0
        chip.killbld_igs025_prot_w(0, 0x01);
        assert_eq!(chip.kb_cmd, 1);
    }

    #[test]
    fn test_igs025_write_reg() {
        let mut chip = Igs025::new();

        // Set command to 0x00 (reg write)
        chip.killbld_igs025_prot_w(0, 0x00);
        // Write value at offset 1
        chip.killbld_igs025_prot_w(1, 0xABCD);
        assert_eq!(chip.kb_reg, 0xABCD_i32);
    }

    #[test]
    fn test_igs025_write_swap() {
        let mut chip = Igs025::new();

        // Set command to 0x03 (swap write)
        chip.killbld_igs025_prot_w(0, 0x03);
        // Write value at offset 1
        chip.killbld_igs025_prot_w(1, 0xFF);
        assert_eq!(chip.kb_swap, 0xFF);
    }

    #[test]
    fn test_igs025_read_cmd0() {
        let mut chip = Igs025::new();

        // Set command to 0x00 (reg read)
        chip.killbld_igs025_prot_w(0, 0x00);
        chip.kb_swap = 0x3F;

        // bitswap<8>((0x3F+1) & 0x7f, 0..7) = inversion des bits de 0x40 = 0x02
        let result = chip.killbld_igs025_prot_r(1);
        assert_eq!(result, 0x02);
        chip.kb_swap = 0xFF; // (0xFF + 1) & 0x7f = 0 (promotion int en C++)
        assert_eq!(chip.killbld_igs025_prot_r(1), 0);
        chip.kb_swap = 0x00; // 1 -> 0x80
        assert_eq!(chip.killbld_igs025_prot_r(1), 0x80);
    }

    #[test]
    fn test_igs025_read_cmd1() {
        let mut chip = Igs025::new();

        // Set command to 0x01 (reg read)
        chip.killbld_igs025_prot_w(0, 0x01);
        chip.kb_reg = 0xFF;

        // Read at offset 1 should return reg & 0x7f
        let result = chip.killbld_igs025_prot_r(1);
        assert_eq!(result, 0x7F);
    }

    #[test]
    fn test_igs025_read_cmd2() {
        let mut chip = Igs025::new();

        // Set command to 0x02 (olds read)
        chip.killbld_igs025_prot_w(0, 0x02);
        chip.olds_bs = 0;

        // Read at offset 1 should return olds_bs | 0x80
        let result = chip.killbld_igs025_prot_r(1);
        assert_eq!(result, 0x80);
    }

    #[test]
    fn test_igs025_read_cmd3() {
        let mut chip = Igs025::new();

        // Set command to 0x03 (cmd3 read)
        chip.killbld_igs025_prot_w(0, 0x03);
        chip.kb_cmd3 = 0x1234;

        // Read at offset 1 should return kb_cmd3
        let result = chip.killbld_igs025_prot_r(1);
        assert_eq!(result, 0x1234);
    }

    #[test]
    fn test_igs025_read_cmd5_game_id() {
        let mut chip = Igs025::new();

        // Set command to 0x05 (game id read)
        chip.killbld_igs025_prot_w(0, 0x05);
        chip.kb_ptr = 1;
        chip.kb_game_id = 0xDEADBEEF;

        // Read at offset 1 should return game_id byte 0 with 0x3f00 prefix
        let result = chip.killbld_igs025_prot_r(1);
        assert_eq!(result, 0x3fef); // 0x3f00 | (0xDEADBEEF & 0xff)

        chip.kb_ptr = 2;
        let result = chip.killbld_igs025_prot_r(1);
        assert_eq!(result, 0x3fbe); // 0x3f00 | ((0xDEADBEEF >> 8) & 0xff)

        chip.kb_ptr = 3;
        let result = chip.killbld_igs025_prot_r(1);
        assert_eq!(result, 0x3fad); // 0x3f00 | ((0xDEADBEEF >> 16) & 0xff)

        chip.kb_ptr = 4;
        let result = chip.killbld_igs025_prot_r(1);
        assert_eq!(result, 0x3fde); // 0x3f00 | ((0xDEADBEEF >> 24) & 0xff)
    }

    #[test]
    fn test_igs025_write_cmd1_external() {
        let mut chip = Igs025::new();

        // Set command to 0x01 (drgw3 execute)
        chip.killbld_igs025_prot_w(0, 0x01);

        // Write 0x0002 at offset 1 should trigger external callback
        assert!(!chip.external_pending);
        chip.killbld_igs025_prot_w(1, 0x0002);
        assert!(chip.external_pending);
    }

    #[test]
    fn test_igs025_write_cmd2_external() {
        let mut chip = Igs025::new();

        // Set command to 0x02 (killbld execute)
        chip.killbld_igs025_prot_w(0, 0x02);

        // Write 0x0001 at offset 1 should trigger external callback and increment reg
        assert!(!chip.external_pending);
        let old_reg = chip.kb_reg;
        chip.killbld_igs025_prot_w(1, 0x0001);
        assert!(chip.external_pending);
        assert_eq!(chip.kb_reg, old_reg + 1);
    }

    #[test]
    fn test_igs025_write_cmd20_series() {
        let mut chip = Igs025::new();

        // Set command to 0x20 (hold calculation)
        chip.killbld_igs025_prot_w(0, 0x20);

        // Write at offset 1 should increment ptr and calculate hold
        let old_ptr = chip.kb_ptr;
        let old_hold = chip.kb_prot_hold;
        chip.killbld_igs025_prot_w(1, 0x55);
        assert_eq!(chip.kb_ptr, old_ptr + 1);
        // Hold should have changed (calculated)
        assert_ne!(chip.kb_prot_hold, old_hold);
    }

    #[test]
    fn test_igs025_read_cmd40_hilo() {
        let mut chip = Igs025::new();

        // Set command to 0x40 (hilo calculation)
        chip.killbld_igs025_prot_w(0, 0x40);

        // Read at offset 1 should calculate hilo and return 0
        let old_select = chip.kb_prot_hilo_select;
        let result = chip.killbld_igs025_prot_r(1);
        assert_eq!(result, 0);
        assert_eq!(chip.kb_prot_hilo_select, old_select + 1);
    }

    #[test]
    fn test_igs025_determinism() {
        // Same sequence of writes should produce same reads on two instances
        let mut chip1 = Igs025::new();
        let mut chip2 = Igs025::new();

        for i in 0..100 {
            let data = (i * 7 + 3) as u16;

            // Write command and data to both chips
            chip1.killbld_igs025_prot_w(0, 0x20);
            chip1.killbld_igs025_prot_w(1, data);

            chip2.killbld_igs025_prot_w(0, 0x20);
            chip2.killbld_igs025_prot_w(1, data);

            // Hold values should be identical
            assert_eq!(chip1.kb_prot_hold, chip2.kb_prot_hold);
        }
    }

    #[test]
    fn test_igs025_bitswap_read() {
        let mut chip = Igs025::new();

        // Set command to 0x05 with ptr >= 5 (bitswap read)
        chip.killbld_igs025_prot_w(0, 0x05);
        chip.kb_ptr = 10;

        // Test bitswap<8>(hold, 5,2,9,7,10,13,12,15) with known values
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
        ] {
            chip.kb_prot_hold = hold;
            let result = chip.killbld_igs025_prot_r(1);
            assert_eq!(result & 0xff, want, "hold={:04X}", hold);
        }
    }

    #[test]
    fn test_igs025_sequence_external_pending() {
        // Test that external_pending is raised exactly when MAME calls m_execute_external
        let mut chip = Igs025::new();

        // Command 0x01 (drgw3): write 0x0002 triggers external
        chip.killbld_igs025_prot_w(0, 0x01);
        assert!(!chip.external_pending);
        chip.killbld_igs025_prot_w(1, 0x0001); // Not the trigger value
        assert!(!chip.external_pending);
        chip.killbld_igs025_prot_w(1, 0x0002); // Trigger value
        assert!(chip.external_pending);

        // Reset and test command 0x02 (killbld): write 0x0001 triggers external + reg increment
        chip.reset();
        chip.killbld_igs025_prot_w(0, 0x02);
        assert!(!chip.external_pending);
        let old_reg = chip.kb_reg;
        chip.killbld_igs025_prot_w(1, 0x0001); // Trigger value
        assert!(chip.external_pending);
        assert_eq!(chip.kb_reg, old_reg + 1);

        // Other commands should not trigger external
        chip.reset();
        for cmd in [0x00, 0x03, 0x04] {
            chip.killbld_igs025_prot_w(0, cmd as u16);
            chip.killbld_igs025_prot_w(1, 0xFFFF);
            assert!(
                !chip.external_pending,
                "cmd 0x{:X} should not trigger external",
                cmd
            );
        }

        // Command 0x20 series: no external trigger
        chip.reset();
        for cmd in [0x20, 0x21, 0x27] {
            chip.killbld_igs025_prot_w(0, cmd as u16);
            chip.killbld_igs025_prot_w(1, 0xFFFF);
            assert!(
                !chip.external_pending,
                "cmd 0x{:X} should not trigger external",
                cmd
            );
        }
    }

    #[test]
    fn test_igs025_read_offset_zero() {
        // Reading at offset 0 always returns 0 regardless of command
        let mut chip = Igs025::new();
        for cmd in [0x00, 0x01, 0x02, 0x03, 0x05] {
            chip.killbld_igs025_prot_w(0, cmd as u16);
            assert_eq!(
                chip.killbld_igs025_prot_r(0),
                0,
                "offset 0 should return 0 for cmd 0x{:X}",
                cmd
            );
        }
    }

    #[test]
    fn test_igs025_hilo_select_wrap() {
        // kb_prot_hilo_select wraps at 0xeb
        let mut chip = Igs025::new();

        // Create a static source data table (one region, all zeros)
        const SOURCE: [[u8; 0xEC]; 1] = [[0u8; 0xEC]];
        chip.kb_source_data = Some(&SOURCE);

        // Set select to 0xea, trigger calculate_hilo -> should wrap to 0
        chip.kb_prot_hilo_select = 0xea;
        chip.killbld_igs025_prot_w(0, 0x40);
        let _ = chip.killbld_igs025_prot_r(1);
        assert_eq!(chip.kb_prot_hilo_select, 0xeb);

        // Trigger again -> should wrap to 0
        let _ = chip.killbld_igs025_prot_r(1);
        assert_eq!(chip.kb_prot_hilo_select, 0);
    }
}
