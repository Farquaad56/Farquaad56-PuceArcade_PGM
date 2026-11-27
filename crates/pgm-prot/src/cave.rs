// license:BSD-3-Clause
// copyright-holders:David Haywood, ElSemi, Xing Xing
// Ported from ref/mame-pgm/pgmprot_igs027a_type1.cpp (lines 469-532, 1762-1803) and pgmprot_igs027a_type1.h (lines 43-49, 102)

/// Simulation of the IGS027A "type 1 Cave" protection chip.
/// Used by ddp3, ddpdoj*, espgal, ket. The internal ARM ROM is not dumped (NO_DUMP);
/// MAME simulates the command interface instead.
#[derive(Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CaveSim {
    pub base: u32,
    pub value0: u16,
    pub value1: u16,
    pub valuekey: u16,
    pub valueresponse: u32,
    pub curslots: i32,
    pub slots: Vec<u32>, // 0x100 entries
    pub simregion: i32,
    pub lastcommand: u32,
}

impl CaveSim {
    /// Create a new CaveSim with the given base address.
    pub fn new(base: u32) -> Self {
        Self {
            base,
            value0: 0,
            value1: 0,
            valuekey: 0,
            valueresponse: 0,
            curslots: 0,
            slots: vec![0; 0x100],
            simregion: 0,
            lastcommand: 0,
        }
    }

    /// Reset the simulation state to initial values (all zeros except base).
    pub fn reset(&mut self) {
        self.value0 = 0;
        self.value1 = 0;
        self.valuekey = 0;
        self.valueresponse = 0;
        self.curslots = 0;
        self.slots.fill(0);
        self.simregion = 0;
        self.lastcommand = 0;
    }

    /// Read handler (port of arm7_type1_sim_r).
    pub fn read(&self, offset: u32) -> u16 {
        if offset == 0 {
            let d = (self.valueresponse & 0xFFFF) as u16;
            let realkey = (self.valuekey >> 8) | self.valuekey;
            d ^ realkey
        } else if offset == 1 {
            let d = ((self.valueresponse >> 16) & 0xFFFF) as u16;
            let realkey = (self.valuekey >> 8) | self.valuekey;
            d ^ realkey
        } else {
            0xFFFF
        }
    }

    /// Write handler (port of arm7_type1_sim_w).
    pub fn write(&mut self, offset: u32, data: u16) {
        if offset == 0 {
            self.value0 = data;
        } else if offset == 1 {
            let mut realkey = (self.valuekey >> 8) | self.valuekey;
            if (data >> 8) == 0xFF {
                self.valuekey = 0xFF00;
                realkey = (self.valuekey >> 8) | self.valuekey;
            }
            // Advance valuekey (wrapping add, then mask)
            let new_key = self.valuekey.wrapping_add(0x100);
            let masked = new_key & 0xFF00;
            if masked == 0xFF00 {
                self.valuekey = 0x100;
            } else {
                self.valuekey = masked;
            }

            let data_xored = data ^ realkey;
            self.value1 = data_xored;
            self.value0 ^= realkey;

            self.lastcommand = (data_xored & 0xFF) as u32;
            self.command_handler_ddp3();
        } else if offset == 2 {
            // No-op for offset 2
        }
    }

    /// Command handler for ddp3 games (port of command_handler_ddp3).
    fn command_handler_ddp3(&mut self) {
        match self.lastcommand {
            0x40 => {
                self.valueresponse = 0x880000;
                let idx1 = ((self.value0 >> 10) & 0x1F) as usize;
                let idx2 = ((self.value0 >> 5) & 0x1F) as usize;
                let idx3 = (self.value0 & 0x1F) as usize;
                self.slots[idx1] = (self.slots[idx2] + self.slots[idx3]) & 0xFFFFFF;
            }
            0x67 => {
                // Set high bits
                self.valueresponse = 0x880000;
                let slot_idx = ((self.value0 & 0xFF00) >> 8) as usize;
                self.curslots = slot_idx as i32;
                self.slots[slot_idx] = ((self.value0 & 0xFF) as u32) << 16;
            }
            0xE5 => {
                // Set low bits for operation
                self.valueresponse = 0x880000;
                let slot_idx = self.curslots as usize;
                self.slots[slot_idx] |= self.value0 as u32;
            }
            0x8E => {
                // Read back result of operations
                let slot_idx = (self.value0 & 0xFF) as usize;
                self.valueresponse = self.slots[slot_idx];
            }
            0x99 => {
                // Reset?
                self.simregion = 0;
                self.valuekey = 0x100;
                self.valueresponse = 0x00880000 | ((self.simregion as u32) << 8);
            }
            _ => {
                // Unknown command - MAME prints via printf, we just set response
                self.valueresponse = 0x880000;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_s1_sequence() {
        let mut sim = CaveSim::new(0x400000);

        // w0=0000
        sim.write(0, 0x0000);
        // w1=FF99
        sim.write(1, 0xFF99);

        assert_eq!(sim.valuekey, 0x0000);
        assert_eq!(sim.value1, 0x0066);
        assert_eq!(sim.value0, 0xFFFF);
        assert_eq!(sim.valueresponse, 0x880000);

        // r0 -> 0x0000
        let r0 = sim.read(0);
        assert_eq!(r0, 0x0000);

        // r1 -> 0x0088
        let r1 = sim.read(1);
        assert_eq!(r1, 0x0088);
    }

    #[test]
    fn test_s2_sequence() {
        let mut sim = CaveSim::new(0x400000);

        // w0=0000, w1=0099 -> valuekey = 0x0100
        sim.write(0, 0x0000);
        sim.write(1, 0x0099);
        assert_eq!(sim.valuekey, 0x0100);

        // r0 -> 0x0101 ; r1 -> 0x0189
        let r0 = sim.read(0);
        assert_eq!(r0, 0x0101);
        let r1 = sim.read(1);
        assert_eq!(r1, 0x0189);

        // Then a series of writes to set up slots
        sim.write(0, 0x0213);
        sim.write(1, 0x0166);
        sim.write(0, 0x3654);
        sim.write(1, 0x02E7);
        sim.write(0, 0x0702);
        sim.write(1, 0x0364);
        sim.write(0, 0x0405);
        sim.write(1, 0x04E1);
        sim.write(0, 0x1161);
        sim.write(1, 0x0545);
        sim.write(0, 0x0603);
        sim.write(1, 0x0688);

        // slots[3] = 0x123456, slots[4] = 0x010001, slots[5] = 0x133457
        assert_eq!(sim.slots[3], 0x123456);
        assert_eq!(sim.slots[4], 0x010001);
        assert_eq!(sim.slots[5], 0x133457);

        // valuekey = 0x0700
        assert_eq!(sim.valuekey, 0x0700);

        // r0 -> 0x3350 ; r1 -> 0x0714
        let r0 = sim.read(0);
        assert_eq!(r0, 0x3350);
        let r1 = sim.read(1);
        assert_eq!(r1, 0x0714);
    }

    #[test]
    fn test_r2_always_ffff() {
        let mut sim = CaveSim::new(0x400000);
        // Write something to set valueresponse
        sim.write(0, 0x0000);
        sim.write(1, 0xFF99);

        // r2 -> 0xFFFF always
        let r2 = sim.read(2);
        assert_eq!(r2, 0xFFFF);
    }

    #[test]
    fn test_reset() {
        let mut sim = CaveSim::new(0x400000);
        // Write something to change state
        sim.write(0, 0x1234);
        sim.write(1, 0xFF99);

        assert_ne!(sim.value0, 0);
        assert_ne!(sim.valueresponse, 0);

        sim.reset();

        assert_eq!(sim.value0, 0);
        assert_eq!(sim.value1, 0);
        assert_eq!(sim.valuekey, 0);
        assert_eq!(sim.valueresponse, 0);
        assert_eq!(sim.curslots, 0);
        for slot in &sim.slots {
            assert_eq!(*slot, 0);
        }
        assert_eq!(sim.simregion, 0);
        assert_eq!(sim.lastcommand, 0);
    }
}
