// license:BSD-3-Clause
// copyright-holders:David Haywood, ElSemi, Xing Xing
// Ported from ref/mame-pgm/pgmprot_igs027a_type1.cpp (lines 469-532, 993-1588, 1762-1822, 2253-2331)
// and pgmprot_igs027a_type1.h (lines 43-58, 102, 128-131)

/// Gestionnaire de commandes (`arm_sim_handler` de MAME).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Handler {
    Ddp3,
    Py2k2,
    Pstars,
    Kov,
}

/// Lecteur installé en 0x4F0000-0x4F003F (aucun pour les jeux Cave).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ProtRam {
    None,
    /// arm7_type1_sim_protram_r
    Std,
    /// pstars_arm7_type1_sim_protram_r
    Pstars,
}

/// Ancien nom (P4) : la simulation Cave est un Type1Sim avec Handler::Ddp3.
pub type CaveSim = Type1Sim;

/// Simulation of the IGS027A "type 1" protection chip (ARM interne non dumpé ou non émulé :
/// MAME simule l'interface de commandes). Cave : ddp3, ddpdoj*, espgal, ket ; sim : py2k2, puzlstar, kov, kovplus.
#[derive(Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Type1Sim {
    pub handler: Handler,
    pub protram: ProtRam,
    /// Valeur du port « Region » (m_region->read()).
    pub region: u16,
    pub pstar_e7_value: u16,
    pub pstar_b1_value: u16,
    pub pstar_ce_value: u16,
    pub kov_c0_value: u16,
    pub kov_cb_value: u16,
    pub kov_fe_value: u16,
    pub extra_ram: Vec<u16>, // 0x100
    pub py2k2_sprite_pos: u16,
    pub py2k2_sprite_base: u16,
    pub py2k2_prev_base: u16,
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

impl Type1Sim {
    /// Simulation Cave (Handler::Ddp3) à l'adresse donnée.
    pub fn new(base: u32) -> Self {
        Self::with_handler(base, Handler::Ddp3, ProtRam::None, 0)
    }

    /// init_py2k2 / init_pstar / init_kov / init_kovboot : 0x500000-0x500005 + protram 0x4F0000-0x4F003F.
    pub fn for_init(init: &str, input: &str) -> Option<Self> {
        // Région : défaut du port « Region » de chaque INPUT_PORTS (sango 5, sango_ch 0, pstar 5, py2k2 3).
        let region = match input {
            "sango_ch" => 0,
            "py2k2" | "pgm3in1" => 3,
            _ => 5,
        };
        match init {
            "init_py2k2" => Some(Self::with_handler(
                0x500000,
                Handler::Py2k2,
                ProtRam::Std,
                region,
            )),
            "init_pstar" => Some(Self::with_handler(
                0x500000,
                Handler::Pstars,
                ProtRam::Pstars,
                region,
            )),
            "init_kov" | "init_kovboot" => Some(Self::with_handler(
                0x500000,
                Handler::Kov,
                ProtRam::Std,
                region,
            )),
            _ => None,
        }
    }

    pub fn with_handler(base: u32, handler: Handler, protram: ProtRam, region: u16) -> Self {
        Self {
            handler,
            protram,
            region,
            pstar_e7_value: 0,
            pstar_b1_value: 0,
            pstar_ce_value: 0,
            kov_c0_value: 0,
            kov_cb_value: 0,
            kov_fe_value: 0,
            extra_ram: vec![0; 0x100],
            py2k2_sprite_pos: 0,
            py2k2_sprite_base: 0,
            py2k2_prev_base: 0,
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
        self.pstar_e7_value = 0;
        self.pstar_b1_value = 0;
        self.pstar_ce_value = 0;
        self.kov_c0_value = 0;
        self.kov_cb_value = 0;
        self.kov_fe_value = 0;
        self.extra_ram.fill(0);
        self.py2k2_sprite_pos = 0;
        self.py2k2_sprite_base = 0;
        self.py2k2_prev_base = 0;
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
            match self.handler {
                Handler::Ddp3 => self.command_handler_ddp3(),
                Handler::Py2k2 => self.command_handler_py2k2(),
                Handler::Pstars => self.command_handler_pstars(),
                Handler::Kov => self.command_handler_kov(),
            }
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

/// bitswap<16>(v, b15..b0) : le premier bit cité devient le bit 15.
fn bitswap16(v: u16, bits: [u8; 16]) -> u16 {
    let mut r = 0u16;
    for (i, b) in bits.iter().enumerate() {
        r |= ((v >> b) & 1) << (15 - i);
    }
    r
}

/// py2k2_sprite_offset (l.993-1033).
fn py2k2_sprite_offset(base: u16, pos: u16) -> u32 {
    let mut ret: u16 = 0;
    let offset: u16 = base.wrapping_mul(16).wrapping_add(pos & 0xf);
    const H: [u8; 6] = [15, 14, 13, 12, 11, 10];
    let bs = |x: u16, lo: [u8; 10]| {
        let mut b = [0u8; 16];
        b[..6].copy_from_slice(&H);
        b[6..].copy_from_slice(&lo);
        bitswap16(offset ^ x, b)
    };

    match base & !0x3f {
        0x000 => ret = bs(0x0030, [0, 2, 3, 9, 5, 4, 8, 7, 6, 1]),
        0x040 => ret = bs(0x03c0, [9, 8, 7, 6, 1, 2, 0, 5, 3, 4]),
        0x080 => ret = bs(0x0000, [0, 3, 4, 6, 8, 7, 5, 9, 2, 1]),
        0x0c0 => ret = bs(0x0001, [6, 5, 4, 3, 2, 1, 9, 8, 7, 0]),
        0x100 => ret = bs(0x0030, [0, 2, 3, 9, 5, 4, 8, 7, 6, 1]),
        0x140 => ret = bs(0x01c0, [2, 8, 7, 6, 4, 3, 5, 9, 0, 1]),
        0x180 => ret = bs(0x0141, [4, 8, 2, 6, 1, 7, 9, 5, 3, 0]),
        0x1c0 => ret = bs(0x0090, [5, 3, 7, 2, 1, 4, 0, 9, 8, 6]),
        0x200 => ret = bs(0x02a1, [9, 1, 7, 8, 5, 6, 2, 4, 3, 0]),
        0x240 => ret = bs(0x0000, [3, 2, 1, 0, 9, 8, 7, 6, 5, 4]),
        0x280 => ret = bs(0x02a1, [9, 1, 7, 8, 5, 6, 2, 4, 3, 0]),
        0x2c0 => ret = bs(0x0000, [0, 3, 4, 6, 8, 7, 5, 9, 2, 1]),
        0x300 => ret = bs(0x03c0, [9, 8, 7, 6, 1, 2, 0, 5, 3, 4]),
        0x340 => ret = bs(0x0030, [0, 2, 3, 9, 5, 4, 8, 7, 6, 1]),
        0x380 => ret = bs(0x0001, [6, 5, 4, 3, 2, 1, 9, 8, 7, 0]),
        0x3c0 => ret = bs(0x0090, [5, 3, 7, 2, 1, 4, 0, 9, 8, 6]),
        0x400 => ret = bs(0x02a1, [9, 1, 7, 8, 5, 6, 2, 4, 3, 0]),
        0x440 => ret = bs(0x03c0, [9, 8, 7, 6, 1, 2, 0, 5, 3, 4]),
        0x480 => ret = bs(0x0141, [4, 8, 2, 6, 1, 7, 9, 5, 3, 0]),
        0x4c0 => ret = bs(0x01c0, [2, 8, 7, 6, 4, 3, 5, 9, 0, 1]),
        0x500 => ret = bs(0x0141, [4, 8, 2, 6, 1, 7, 9, 5, 3, 0]),
        0x540 => ret = bs(0x0030, [0, 2, 3, 9, 5, 4, 8, 7, 6, 1]),
        0x580 => ret = bs(0x03c0, [9, 8, 7, 6, 1, 2, 0, 5, 3, 4]),
        0x5c0 => ret = bs(0x0090, [5, 3, 7, 2, 1, 4, 0, 9, 8, 6]),
        0x600 => ret = bs(0x0000, [0, 3, 4, 6, 8, 7, 5, 9, 2, 1]),
        0x640 => ret = bs(0x0000, [6, 7, 8, 9, 0, 1, 2, 3, 4, 5]),
        _ => {}
    }

    if (0xce80 / 2..=0xceff / 2).contains(&offset) {
        ret = ret.wrapping_sub(0x0100);
    }
    if (0xcf00 / 2..=0xcf7f / 2).contains(&offset) {
        ret = ret.wrapping_add(0x0100);
    }

    ret as u32
}

#[rustfmt::skip]
const PSTAR_BA: [u32; 0x1E] = [
    0x02,0x00,0x00,0x01,0x00,0x03,0x00,0x00,
    0x02,0x00,0x06,0x00,0x22,0x04,0x00,0x03,
    0x00,0x00,0x06,0x00,0x20,0x07,0x00,0x03,
    0x00,0x21,0x01,0x00,0x00,0x63,
];
#[rustfmt::skip]
const PSTAR_B0: [u32; 0x10] = [0x09,0x0A,0x0B,0x00,0x01,0x02,0x03,0x04, 0x05,0x06,0x07,0x08,0x00,0x00,0x00,0x00];
#[rustfmt::skip]
const PSTAR_AE: [u32; 0x10] = [0x5D,0x86,0x8C,0x8B,0xE0,0x8B,0x62,0xAF, 0xB6,0xAF,0x10A,0xAF,0x00,0x00,0x00,0x00];
#[rustfmt::skip]
const PSTAR_A0: [u32; 0x10] = [0x02,0x03,0x04,0x05,0x06,0x01,0x0A,0x0B, 0x0C,0x0D,0x0E,0x09,0x00,0x00,0x00,0x00];
#[rustfmt::skip]
const PSTAR_9D: [u32; 0x10] = [0x05,0x03,0,0,0,0,0,0, 0,0,0,0,0,0,0,0];
#[rustfmt::skip]
const PSTAR_90: [u32; 0x10] = [0x0C,0x10,0x0E,0x0C,0,0,0,0, 0,0,0,0,0,0,0,0];
#[rustfmt::skip]
const PSTAR_8C: [u32; 0x23] = [
    0x00,0x00,0x00,0x00,0x00,0x00,0x00,0x00,
    0x00,0x00,0x00,0x00,0x00,0x01,0x01,0x01,
    0x01,0x01,0x01,0x01,0x02,0x02,0x02,0x02,
    0x02,0x02,0x03,0x03,0x03,0x04,0x04,0x04,
    0x03,0x03,0x03,
];
#[rustfmt::skip]
const PSTAR_80: [u32; 0x1a3] = [
    0x03,0x03,0x04,0x04,0x04,0x04,0x05,0x05,
    0x05,0x05,0x06,0x06,0x03,0x03,0x04,0x04,
    0x05,0x05,0x05,0x05,0x06,0x06,0x07,0x07,
    0x03,0x03,0x04,0x04,0x05,0x05,0x05,0x05,
    0x06,0x06,0x07,0x07,0x06,0x06,0x06,0x06,
    0x06,0x06,0x06,0x07,0x07,0x07,0x07,0x07,
    0x06,0x06,0x06,0x06,0x06,0x06,0x07,0x07,
    0x07,0x07,0x08,0x08,0x05,0x05,0x05,0x05,
    0x05,0x05,0x05,0x06,0x06,0x06,0x07,0x07,
    0x06,0x06,0x06,0x07,0x07,0x07,0x08,0x08,
    0x09,0x09,0x09,0x09,0x07,0x07,0x07,0x07,
    0x07,0x08,0x08,0x08,0x08,0x09,0x09,0x09,
    0x06,0x06,0x07,0x07,0x07,0x08,0x08,0x08,
    0x08,0x08,0x09,0x09,0x05,0x05,0x06,0x06,
    0x06,0x07,0x07,0x08,0x08,0x08,0x08,0x09,
    0x07,0x07,0x07,0x07,0x07,0x08,0x08,0x08,
    0x08,0x09,0x09,0x09,0x06,0x06,0x07,0x03,
    0x07,0x06,0x07,0x07,0x08,0x07,0x05,0x04,
    0x03,0x03,0x04,0x04,0x05,0x05,0x06,0x06,
    0x06,0x06,0x06,0x06,0x03,0x04,0x04,0x04,
    0x04,0x05,0x05,0x06,0x06,0x06,0x06,0x07,
    0x04,0x04,0x05,0x05,0x06,0x06,0x06,0x06,
    0x06,0x07,0x07,0x08,0x05,0x05,0x06,0x07,
    0x07,0x08,0x08,0x08,0x08,0x08,0x08,0x08,
    0x05,0x05,0x05,0x07,0x07,0x07,0x07,0x07,
    0x07,0x08,0x08,0x08,0x08,0x08,0x09,0x09,
    0x09,0x09,0x03,0x04,0x04,0x05,0x05,0x05,
    0x06,0x06,0x07,0x07,0x07,0x07,0x08,0x08,
    0x08,0x09,0x09,0x09,0x03,0x04,0x05,0x05,
    0x04,0x03,0x04,0x04,0x04,0x05,0x05,0x04,
    0x03,0x03,0x03,0x03,0x03,0x03,0x03,0x03,
    0x03,0x03,0x03,0x04,0x04,0x04,0x04,0x04,
    0x04,0x04,0x04,0x04,0x04,0x03,0x03,0x03,
    0x03,0x03,0x03,0x00,0x00,0x00,0x00,0x00,
    0x00,0x00,0x00,0x00,0x00,0x00,0x00,0x00,
    0x00,0x00,0x00,0x00,0x00,0x00,0x00,0x00,
    0x00,0x00,0x00,0x00,0x00,0x00,0x00,0x00,
    0x00,0x00,0x00,0x00,0x00,0x00,0x00,0x00,
    0x00,0x00,0x00,0x00,0x00,0x00,0x00,0x00,
    0x00,0x00,0x00,0x00,0x00,0x00,0x00,0x00,
    0x00,0x00,0x00,0x00,0x00,0x00,0x00,0x00,
    0x00,0x00,0x00,0x00,0x00,0x00,0x00,0x00,
    0x00,0x00,0x00,0x00,0x00,0x00,0x00,0x00,
    0x00,0x00,0x00,0x00,0x00,0x00,0x00,0x00,
    0x00,0x00,0x00,0x00,0x00,0x00,0x00,0x00,
    0x00,0x00,0x00,0x00,0x00,0x00,0x00,0x00,
    0x00,0x00,0x00,0x00,0x00,0x00,0x00,0x00,
    0x00,0x00,0x00,0x00,0x00,0x00,0x00,0x00,
    0x00,0x00,0x00,0x00,0x00,0x00,0x00,0x00,
    0x00,0x00,0x00,0x00,0xFF,0x00,0x00,0x00,
    0x00,0xFF,0x00,0x00,0x00,0x00,0x00,0x00,
    0x00,0x00,0x00,0x00,0x00,0x00,0x00,0x00,
    0x00,0x00,0x00,
];

#[rustfmt::skip]
const KOV_BATABLE: [u8; 0x40] = [
    0x00,0x29,0x2c,0x35,0x3a,0x41,0x4a,0x4e,0x57,0x5e,0x77,0x79,0x7a,0x7b,0x7c,0x7d,
    0x7e,0x7f,0x80,0x81,0x82,0x85,0x86,0x87,0x88,0x89,0x8a,0x8b,0x8c,0x8d,0x8e,0x90,
    0x95,0x96,0x97,0x98,0x99,0x9a,0x9b,0x9c,0x9e,0xa3,0xd4,0xa9,0xaf,0xb5,0xbb,0xc1,
    0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,
];

const KOV_B0TABLE: [u8; 16] = [2, 0, 1, 4, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]; // portraits -> tables

/// PORT-NOTE: index hors table -> 0 (UB en C++).
fn tab(t: &[u32], i: u16) -> u32 {
    t.get(i as usize).copied().unwrap_or(0)
}

impl Type1Sim {
    /// command_handler_py2k2 (l.1036-1092).
    fn command_handler_py2k2(&mut self) {
        match self.lastcommand {
            0x30 => {
                self.valueresponse =
                    py2k2_sprite_offset(self.py2k2_sprite_base, self.py2k2_sprite_pos);
                self.py2k2_sprite_pos = self.py2k2_sprite_pos.wrapping_add(1);
            }
            0x32 => {
                self.py2k2_sprite_base = self.value0;
                self.py2k2_sprite_pos = 0;
                self.valueresponse =
                    py2k2_sprite_offset(self.py2k2_sprite_base, self.py2k2_sprite_pos);
                self.py2k2_sprite_pos = self.py2k2_sprite_pos.wrapping_add(1);
            }
            0xba => {
                self.valueresponse = self.py2k2_prev_base as u32;
                self.py2k2_prev_base = self.value0;
            }
            0x99 => {
                // reset?
                self.py2k2_prev_base = self.value0;
                self.simregion = self.region as i32;
                self.valuekey = 0x100;
                self.valueresponse = 0x00880000 | ((self.simregion as u32) << 8);
            }
            0xc0 => self.valueresponse = 0x880000,
            0xc3 => {
                self.valueresponse = (0x904000i32
                    + ((self.extra_ram[0xc0] as i32 + (self.value0 as i32 * 0x40)) * 4))
                    as u32;
            }
            0xd0 => self.valueresponse = 0xa01000 + (self.value0 as u32 * 0x20),
            0xdc => self.valueresponse = 0xa00800 + (self.value0 as u32 * 0x40),
            0xe0 => self.valueresponse = 0xa00000 + ((self.value0 as u32 & 0x1f) * 0x40),
            0xcb => self.valueresponse = 0x880000, // pgm3in1, comme kov
            0xcc => {
                let mut y = self.value0 as i32;
                if y & 0x400 != 0 {
                    y = -(0x400 - (y & 0x3ff));
                }
                self.valueresponse =
                    (0x900000i32 + ((self.extra_ram[0xcb] as i32 + (y * 0x40)) * 4)) as u32;
            }
            _ => self.valueresponse = 0x880000, // 0x33-0x38 et inconnues
        }
    }

    /// command_handler_pstars (l.1194-1303).
    fn command_handler_pstars(&mut self) {
        let v0 = self.value0;
        match self.lastcommand {
            0x99 => {
                self.simregion = self.region as i32;
                self.valuekey = 0x100;
                self.valueresponse = 0x00880000 | ((self.simregion as u32) << 8);
            }
            0xe0 => self.valueresponse = 0xa00000 + ((v0 as u32) << 6),
            0xdc => self.valueresponse = 0xa00800 + ((v0 as u32) << 6),
            0xd0 => self.valueresponse = 0xa01000 + ((v0 as u32) << 5),
            0xb1 => {
                self.pstar_b1_value = v0;
                self.valueresponse = 0x890000;
            }
            // PORT-NOTE: produit int en C++ (débordement possible) -> multiplication u32 modulo 2^32.
            0xbf => self.valueresponse = (self.pstar_b1_value as u32).wrapping_mul(v0 as u32),
            0xc1 => self.valueresponse = 0,
            0xce => {
                self.pstar_ce_value = v0;
                self.valueresponse = 0x890000;
            }
            0xcf => {
                // PORT-NOTE: index u16 sur extra_ram[0x100] : hors limites ignoré (UB en C++).
                if let Some(e) = self.extra_ram.get_mut(self.pstar_ce_value as usize) {
                    *e = v0;
                }
                self.valueresponse = 0x890000;
            }
            0xe7 => {
                self.pstar_e7_value = (v0 >> 12) & 0xf;
                let i = self.pstar_e7_value as usize;
                self.slots[i] &= 0xffff;
                self.slots[i] |= ((v0 & 0xff) as u32) << 16;
                self.valueresponse = 0x890000;
            }
            0xe5 => {
                let i = self.pstar_e7_value as usize;
                self.slots[i] &= 0xff0000;
                self.slots[i] |= v0 as u32;
                self.valueresponse = 0x890000;
            }
            0xf8 => self.valueresponse = self.slots[(v0 & 0xf) as usize] & 0xffffff,
            0xba => self.valueresponse = tab(&PSTAR_BA, v0),
            0xb0 => self.valueresponse = tab(&PSTAR_B0, v0),
            0xae => self.valueresponse = tab(&PSTAR_AE, v0),
            0xa0 => self.valueresponse = tab(&PSTAR_A0, v0),
            0x9d => self.valueresponse = tab(&PSTAR_9D, v0),
            0x90 => self.valueresponse = tab(&PSTAR_90, v0),
            0x8c => self.valueresponse = tab(&PSTAR_8C, v0),
            0x80 => self.valueresponse = tab(&PSTAR_80, v0),
            _ => self.valueresponse = 0x890000,
        }
    }

    /// command_handler_kov (l.1305-1442).
    fn command_handler_kov(&mut self) {
        match self.lastcommand {
            0x67 | 0x8e | 0xa3 | 0x33 | 0x3a | 0xc5 => self.valueresponse = 0x880000,
            0x99 => {
                // Reset
                self.simregion = self.region as i32;
                self.valueresponse = 0x880000 | ((self.simregion as u32) << 8);
                self.valuekey = 0x100;
            }
            0x9d => self.valueresponse = 0xa00000 + ((self.value0 as u32 & 0x1f) * 0x40),
            0xb0 => self.valueresponse = KOV_B0TABLE[(self.value0 & 0x0f) as usize] as u32,
            0xb4 | 0xb7 => {
                self.valueresponse = 0x880000;

                if self.value0 == 0x0102 {
                    self.value0 = 0x0100; // why? (MAME)
                }

                self.slots[((self.value0 >> 8) & 0x0f) as usize] =
                    self.slots[(self.value0 & 0x0f) as usize];
            }
            0xba => self.valueresponse = KOV_BATABLE[(self.value0 & 0x3f) as usize] as u32,
            0xc0 => {
                self.valueresponse = 0x880000;
                self.kov_c0_value = self.value0;
            }
            0xc3 => {
                self.valueresponse = (0x904000i32
                    + ((self.kov_c0_value as i32 + (self.value0 as i32 * 0x40)) * 4))
                    as u32;
            }
            0xcb => {
                self.valueresponse = 0x880000;
                self.kov_cb_value = self.value0;
            }
            0xcc => {
                let mut y = self.value0 as i32;
                if y & 0x400 != 0 {
                    y = -(0x400 - (y & 0x3ff));
                }
                self.valueresponse =
                    (0x900000i32 + ((self.kov_cb_value as i32 + (y * 0x40)) * 4)) as u32;
            }
            0xd0 | 0xcd => self.valueresponse = 0xa01000 + (self.value0 as u32 * 0x20),
            0xd6 => {
                self.valueresponse = 0x880000;
                self.slots[0] = self.slots[(self.value0 & 0x0f) as usize];
            }
            0xdc | 0x11 => self.valueresponse = 0xa00800 + (self.value0 as u32 * 0x40),
            0xe0 | 0x9e => self.valueresponse = 0xa00000 + ((self.value0 as u32 & 0x1f) * 0x40),
            0xe5 => {
                self.valueresponse = 0x880000;
                let sel = ((self.curslots >> 12) & 0x0f) as usize;
                self.slots[sel] = (self.slots[sel] & 0x00ff0000) | (self.value0 as u32 & 0xffff);
            }
            0xe7 => {
                self.valueresponse = 0x880000;
                self.curslots = self.value0 as i32;
                let sel = ((self.curslots >> 12) & 0x0f) as usize;
                self.slots[sel] =
                    (self.slots[sel] & 0x0000ffff) | ((self.value0 as u32 & 0x00ff) << 16);
            }
            0xf0 => self.valueresponse = 0x00c000,
            0xf8 | 0xab => {
                self.valueresponse = self.slots[(self.value0 & 0x0f) as usize] & 0x00ffffff
            }
            // PORT-NOTE: produit int en C++ -> u32 modulo 2^32.
            0xfc => {
                self.valueresponse =
                    (self.value0 as u32).wrapping_mul(self.kov_fe_value as u32) >> 6
            }
            0xfe => {
                self.valueresponse = 0x880000;
                self.kov_fe_value = self.value0;
            }
            _ => self.valueresponse = 0x880000,
        }
    }

    /// arm7_type1_sim_protram_r / pstars_arm7_type1_sim_protram_r (offset en mots dans 0x4F0000-0x4F003F).
    pub fn protram_r(&mut self, offset: u32) -> u16 {
        match self.protram {
            ProtRam::None => 0,
            ProtRam::Std => {
                if offset == 4 {
                    self.simregion as u16
                } else {
                    0x0000
                }
            }
            ProtRam::Pstars => {
                if offset == 4 {
                    self.region
                } else if offset >= 0x10 {
                    let i = (offset - 0x10) as usize;
                    let val = self.extra_ram[i];
                    self.extra_ram[i] = val.wrapping_sub(1);
                    val
                } else {
                    0x0000
                }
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

    /// Envoie une commande comme le 68000 : w0 = valeur ^ clé, w1 = commande ^ clé (clé courante).
    fn cmd(sim: &mut Type1Sim, c: u16, v: u16) -> u32 {
        let realkey = (sim.valuekey >> 8) | sim.valuekey;
        sim.write(0, v ^ realkey);
        sim.write(1, c ^ realkey);
        sim.valueresponse
    }

    #[test]
    fn kov_handler() {
        let mut s = Type1Sim::for_init("init_kov", "sango").unwrap();
        // reset 0x99 (clé initiale 0) -> valueresponse = 0x880000 | région << 8
        assert_eq!(cmd(&mut s, 0x99, 0), 0x880500);
        assert_eq!(s.valuekey, 0x100);
        assert_eq!(s.protram_r(4), 5);
        // 0xe7 / 0xe5 / 0xf8 : écriture puis lecture d'un slot
        assert_eq!(cmd(&mut s, 0xe7, 0x3012), 0x880000);
        assert_eq!(cmd(&mut s, 0xe5, 0xABCD), 0x880000);
        assert_eq!(cmd(&mut s, 0xf8, 0x0003), 0x12ABCD);
        // 0xfe puis 0xfc : (v0 * fe) >> 6
        cmd(&mut s, 0xfe, 0x0080);
        assert_eq!(cmd(&mut s, 0xfc, 0x0100), 0x200);
        // 0xcc : y négatif
        cmd(&mut s, 0xcb, 0x10);
        assert_eq!(
            cmd(&mut s, 0xcc, 0x0401),
            (0x900000i32 + ((0x10 + (-0x3ff * 0x40)) * 4)) as u32
        );
        assert_eq!(cmd(&mut s, 0xba, 0x41), 0x29);
        assert_eq!(cmd(&mut s, 0xb0, 3), 4);
    }

    #[test]
    fn pstars_handler() {
        let mut s = Type1Sim::for_init("init_pstar", "pstar").unwrap();
        assert_eq!(cmd(&mut s, 0x99, 0), 0x880500);
        cmd(&mut s, 0xb1, 0x0003);
        assert_eq!(cmd(&mut s, 0xbf, 0x0007), 21);
        assert_eq!(cmd(&mut s, 0xae, 0x0A), 0x10A);
        assert_eq!(cmd(&mut s, 0x80, 0x1a2), 0x00);
        assert_eq!(cmd(&mut s, 0x80, 0x5000), 0); // hors table
                                                  // compteur : 0xce / 0xcf puis lecture protram 0x10 -> décrémente
        cmd(&mut s, 0xce, 0x0002);
        cmd(&mut s, 0xcf, 0x0010);
        assert_eq!(s.protram_r(0x12), 0x10);
        assert_eq!(s.protram_r(0x12), 0x0F);
        assert_eq!(s.protram_r(4), 5);
    }

    #[test]
    fn py2k2_handler() {
        let mut s = Type1Sim::for_init("init_py2k2", "py2k2").unwrap();
        assert_eq!(cmd(&mut s, 0x99, 0x1234), 0x880300);
        assert_eq!(cmd(&mut s, 0xba, 0x0042), 0x1234);
        assert_eq!(s.py2k2_prev_base, 0x42);
        assert_eq!(cmd(&mut s, 0xd0, 2), 0xa01040);
        // 0x32 base 0x240 (bitswap 3,2,1,0,9..4 sur offset 0x2400) puis 0x30
        let r0 = cmd(&mut s, 0x32, 0x0240);
        assert_eq!(
            r0,
            bitswap16(
                0x2400,
                [15, 14, 13, 12, 11, 10, 3, 2, 1, 0, 9, 8, 7, 6, 5, 4]
            ) as u32
        );
        assert_eq!(r0, 0x2400);
        let r1 = cmd(&mut s, 0x30, 0);
        assert_eq!(r1, 0x2440);
        assert_eq!(s.py2k2_sprite_pos, 2);
    }
}
