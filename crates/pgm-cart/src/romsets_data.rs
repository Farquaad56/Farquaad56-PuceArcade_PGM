// Fichier GÉNÉRÉ par tools/extract_romsets.py depuis ref/mame-pgm/pgm.cpp — NE PAS MODIFIER À LA MAIN.
// license:BSD-3-Clause (données MAME, copyright-holders: David Haywood, ElSemi)
//! Romsets PGM (régions maincpu, igs023, sprcol, sprmask, ics, sram, prot, user1, igs022) et table des jeux. spec: docs/spec/04

use crate::romset::{GameInfo, Load, Op, RegionDef, RomSetDef};

/// Régions ignorées : (aucune)
pub const RS_PGM: RomSetDef = RomSetDef { name: "pgm", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
        ] },
        RegionDef { name: "igs023", size: 0x280000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x200000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x1000000, fill: 0xff, ops: &[
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0xff, ops: &[
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_ORLEGEND: RomSetDef = RomSetDef { name: "orlegend", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "p0103.rom", offset: 0x100000, size: 0x200000, crc: 0xD5E93543, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t0100.u8", offset: 0x180000, size: 0x400000, crc: 0x61425E1E, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a0100.u5", offset: 0x0, size: 0x400000, crc: 0x8B3BD88A, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0101.u6", offset: 0x400000, size: 0x400000, crc: 0x3B9E9644, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0102.u7", offset: 0x800000, size: 0x400000, crc: 0x069E2C38, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0103.u8", offset: 0xc00000, size: 0x400000, crc: 0x4460A3FD, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0104.u11", offset: 0x1000000, size: 0x400000, crc: 0x5F8ABB56, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0105.u12", offset: 0x1400000, size: 0x400000, crc: 0xA17A7147, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b0100.u9", offset: 0x0, size: 0x400000, crc: 0x69D2E48C, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b0101.u10", offset: 0x400000, size: 0x400000, crc: 0x0D587BF3, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b0102.u15", offset: 0x800000, size: 0x400000, crc: 0x43823C1E, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m0100.u1", offset: 0x400000, size: 0x200000, crc: 0xE5C36C83, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_ORLEGENDE: RomSetDef = RomSetDef { name: "orlegende", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p0102.u2", offset: 0x100000, size: 0x200000, crc: 0x4D0F6CC5, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t0100.u8", offset: 0x180000, size: 0x400000, crc: 0x61425E1E, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a0100.u5", offset: 0x0, size: 0x400000, crc: 0x8B3BD88A, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0101.u6", offset: 0x400000, size: 0x400000, crc: 0x3B9E9644, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0102.u7", offset: 0x800000, size: 0x400000, crc: 0x069E2C38, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0103.u8", offset: 0xc00000, size: 0x400000, crc: 0x4460A3FD, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0104.u11", offset: 0x1000000, size: 0x400000, crc: 0x5F8ABB56, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0105.u12", offset: 0x1400000, size: 0x400000, crc: 0xA17A7147, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b0100.u9", offset: 0x0, size: 0x400000, crc: 0x69D2E48C, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b0101.u10", offset: 0x400000, size: 0x400000, crc: 0x0D587BF3, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b0102.u15", offset: 0x800000, size: 0x400000, crc: 0x43823C1E, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m0100.u1", offset: 0x400000, size: 0x200000, crc: 0xE5C36C83, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_ORLEGENDC: RomSetDef = RomSetDef { name: "orlegendc", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p0101.u2", offset: 0x100000, size: 0x200000, crc: 0xB24F0C1E, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t0100.u8", offset: 0x180000, size: 0x400000, crc: 0x61425E1E, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a0100-1.u5", offset: 0x0, size: 0x400000, crc: 0x8B3BD88A, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0101-1.u6", offset: 0x400000, size: 0x400000, crc: 0x3B9E9644, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0102-1.u7", offset: 0x800000, size: 0x400000, crc: 0x069E2C38, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0103-1.u8", offset: 0xc00000, size: 0x400000, crc: 0x4460A3FD, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0104-1.u11", offset: 0x1000000, size: 0x400000, crc: 0x5F8ABB56, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0105-1.u12", offset: 0x1400000, size: 0x400000, crc: 0xA17A7147, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b0100-1.u9", offset: 0x0, size: 0x400000, crc: 0x69D2E48C, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b0101-1.u10", offset: 0x400000, size: 0x400000, crc: 0x0D587BF3, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b0102.u15", offset: 0x800000, size: 0x400000, crc: 0x43823C1E, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m0100.u1", offset: 0x400000, size: 0x200000, crc: 0xE5C36C83, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_ORLEGENDCA: RomSetDef = RomSetDef { name: "orlegendca", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "p0101.102", offset: 0x100000, size: 0x200000, crc: 0x7A22E1CB, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t0100.u8", offset: 0x180000, size: 0x400000, crc: 0x61425E1E, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a0100.u5", offset: 0x0, size: 0x400000, crc: 0x8B3BD88A, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0101.u6", offset: 0x400000, size: 0x400000, crc: 0x3B9E9644, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0102.u7", offset: 0x800000, size: 0x400000, crc: 0x069E2C38, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0103.u8", offset: 0xc00000, size: 0x400000, crc: 0x4460A3FD, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0104.u11", offset: 0x1000000, size: 0x400000, crc: 0x5F8ABB56, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0105.u12", offset: 0x1400000, size: 0x400000, crc: 0xA17A7147, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b0100.u9", offset: 0x0, size: 0x400000, crc: 0x69D2E48C, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b0101.u10", offset: 0x400000, size: 0x400000, crc: 0x0D587BF3, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b0102.u15", offset: 0x800000, size: 0x400000, crc: 0x43823C1E, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m0100.u1", offset: 0x400000, size: 0x200000, crc: 0xE5C36C83, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_ORLEGEND111C: RomSetDef = RomSetDef { name: "orlegend111c", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Byte16, file: "olv_111_china_u6.u6", offset: 0x100001, size: 0x80000, crc: 0x5FB86373, bios: 0xFF },
            Op::Load { kind: Load::Byte16, file: "olv_111_china_u9.u9", offset: 0x100000, size: 0x80000, crc: 0x83CF09C8, bios: 0xFF },
            Op::Load { kind: Load::Byte16, file: "olv_111_china_u7.u7", offset: 0x200001, size: 0x80000, crc: 0x6EE79FAF, bios: 0xFF },
            Op::Load { kind: Load::Byte16, file: "olv_111_china_u11.u11", offset: 0x200000, size: 0x80000, crc: 0xB80DDD3C, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t0100.u8", offset: 0x180000, size: 0x400000, crc: 0x61425E1E, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a0100.u5", offset: 0x0, size: 0x400000, crc: 0x8B3BD88A, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0101.u6", offset: 0x400000, size: 0x400000, crc: 0x3B9E9644, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0102.u7", offset: 0x800000, size: 0x400000, crc: 0x069E2C38, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0103.u8", offset: 0xc00000, size: 0x400000, crc: 0x4460A3FD, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0104.u11", offset: 0x1000000, size: 0x400000, crc: 0x5F8ABB56, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0105.u12", offset: 0x1400000, size: 0x400000, crc: 0xA17A7147, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b0100.u9", offset: 0x0, size: 0x400000, crc: 0x69D2E48C, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b0101.u10", offset: 0x400000, size: 0x400000, crc: 0x0D587BF3, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b0102.u15", offset: 0x800000, size: 0x400000, crc: 0x43823C1E, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m0100.u1", offset: 0x400000, size: 0x200000, crc: 0xE5C36C83, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_ORLEGEND111T: RomSetDef = RomSetDef { name: "orlegend111t", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Byte16, file: "olv_111_taiwan_u6.u6", offset: 0x100001, size: 0x80000, crc: 0xB205A733, bios: 0xFF },
            Op::Load { kind: Load::Byte16, file: "olv_111_taiwan_u9.u9", offset: 0x100000, size: 0x80000, crc: 0x6D9D29B4, bios: 0xFF },
            Op::Load { kind: Load::Byte16, file: "olv_111_taiwan_u7.u7", offset: 0x200001, size: 0x80000, crc: 0x27628E87, bios: 0xFF },
            Op::Load { kind: Load::Byte16, file: "olv_111_taiwan_u11.u11", offset: 0x200000, size: 0x80000, crc: 0x23F33BC9, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t0100.u8", offset: 0x180000, size: 0x400000, crc: 0x61425E1E, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a0100b.u5", offset: 0x0, size: 0x400000, crc: 0x8B3BD88A, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0101b.u8", offset: 0x400000, size: 0x400000, crc: 0x3B9E9644, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0102b.u6", offset: 0x800000, size: 0x400000, crc: 0x069E2C38, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0103b.u9", offset: 0xc00000, size: 0x400000, crc: 0x4460A3FD, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0104b.u7", offset: 0x1000000, size: 0x400000, crc: 0x5F8ABB56, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0105b.u10", offset: 0x1400000, size: 0x400000, crc: 0xA17A7147, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b0100b.u11", offset: 0x0, size: 0x400000, crc: 0x69D2E48C, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b0101b.u12", offset: 0x400000, size: 0x400000, crc: 0x0D587BF3, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b0102.u2", offset: 0x800000, size: 0x400000, crc: 0x43823C1E, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m0100.u1", offset: 0x400000, size: 0x200000, crc: 0xE5C36C83, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_ORLEGEND111K: RomSetDef = RomSetDef { name: "orlegend111k", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Byte16, file: "olv_111_korea_u6.u6", offset: 0x100001, size: 0x80000, crc: 0x1FF35BAA, bios: 0xFF },
            Op::Load { kind: Load::Byte16, file: "olv_111_korea_u9.u9", offset: 0x100000, size: 0x80000, crc: 0x87B6D202, bios: 0xFF },
            Op::Load { kind: Load::Byte16, file: "olv_111_korea_u7.u7", offset: 0x200001, size: 0x80000, crc: 0x27628E87, bios: 0xFF },
            Op::Load { kind: Load::Byte16, file: "olv_111_korea_u11.u11", offset: 0x200000, size: 0x80000, crc: 0x23F33BC9, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t0100.u8", offset: 0x180000, size: 0x400000, crc: 0x61425E1E, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a0100.u5", offset: 0x0, size: 0x400000, crc: 0x8B3BD88A, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0101.u6", offset: 0x400000, size: 0x400000, crc: 0x3B9E9644, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0102.u7", offset: 0x800000, size: 0x400000, crc: 0x069E2C38, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0103.u8", offset: 0xc00000, size: 0x400000, crc: 0x4460A3FD, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0104.u11", offset: 0x1000000, size: 0x400000, crc: 0x5F8ABB56, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0105.u12", offset: 0x1400000, size: 0x400000, crc: 0xA17A7147, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b0100.u9", offset: 0x0, size: 0x400000, crc: 0x69D2E48C, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b0101.u10", offset: 0x400000, size: 0x400000, crc: 0x0D587BF3, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b0102.u15", offset: 0x800000, size: 0x400000, crc: 0x43823C1E, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m0100.u1", offset: 0x400000, size: 0x200000, crc: 0xE5C36C83, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_ORLEGEND105T: RomSetDef = RomSetDef { name: "orlegend105t", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Byte16, file: "olv_105_taiwan_u6.u6", offset: 0x100001, size: 0x80000, crc: 0x2B14331F, bios: 0xFF },
            Op::Load { kind: Load::Byte16, file: "olv_105_taiwan_u9.u9", offset: 0x100000, size: 0x80000, crc: 0xAE9D71E4, bios: 0xFF },
            Op::Load { kind: Load::Byte16, file: "olv_105_taiwan_u7.u7", offset: 0x200001, size: 0x80000, crc: 0x5712FACC, bios: 0xFF },
            Op::Load { kind: Load::Byte16, file: "olv_105_taiwan_u11.u11", offset: 0x200000, size: 0x80000, crc: 0x40AE4D9E, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t0100.u8", offset: 0x180000, size: 0x400000, crc: 0x61425E1E, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a0100.u5", offset: 0x0, size: 0x400000, crc: 0x8B3BD88A, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0101.u6", offset: 0x400000, size: 0x400000, crc: 0x3B9E9644, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0102.u7", offset: 0x800000, size: 0x400000, crc: 0x069E2C38, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0103.u8", offset: 0xc00000, size: 0x400000, crc: 0x4460A3FD, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0104.u11", offset: 0x1000000, size: 0x400000, crc: 0x5F8ABB56, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0105.u12", offset: 0x1400000, size: 0x400000, crc: 0xA17A7147, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b0100.u9", offset: 0x0, size: 0x400000, crc: 0x69D2E48C, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b0101.u10", offset: 0x400000, size: 0x400000, crc: 0x0D587BF3, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b0102.u15", offset: 0x800000, size: 0x400000, crc: 0x43823C1E, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m0100.u1", offset: 0x400000, size: 0x200000, crc: 0xE5C36C83, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_ORLEGEND105K: RomSetDef = RomSetDef { name: "orlegend105k", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Byte16, file: "olv_105_korea_u6.u6", offset: 0x100001, size: 0x80000, crc: 0xB86703FE, bios: 0xFF },
            Op::Load { kind: Load::Byte16, file: "olv_105_korea_u9.u9", offset: 0x100000, size: 0x80000, crc: 0x5A108E39, bios: 0xFF },
            Op::Load { kind: Load::Byte16, file: "olv_105_korea_u7.u7", offset: 0x200001, size: 0x80000, crc: 0x5712FACC, bios: 0xFF },
            Op::Load { kind: Load::Byte16, file: "olv_105_korea_u11.u11", offset: 0x200000, size: 0x80000, crc: 0x40AE4D9E, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t0100.u8", offset: 0x180000, size: 0x400000, crc: 0x61425E1E, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a0100.u5", offset: 0x0, size: 0x400000, crc: 0x8B3BD88A, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0101.u6", offset: 0x400000, size: 0x400000, crc: 0x3B9E9644, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0102.u7", offset: 0x800000, size: 0x400000, crc: 0x069E2C38, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0103.u8", offset: 0xc00000, size: 0x400000, crc: 0x4460A3FD, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0104.u11", offset: 0x1000000, size: 0x400000, crc: 0x5F8ABB56, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0105.u12", offset: 0x1400000, size: 0x400000, crc: 0xA17A7147, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b0100.u9", offset: 0x0, size: 0x400000, crc: 0x69D2E48C, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b0101.u10", offset: 0x400000, size: 0x400000, crc: 0x0D587BF3, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b0102.u15", offset: 0x800000, size: 0x400000, crc: 0x43823C1E, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m0100.u1", offset: 0x400000, size: 0x200000, crc: 0xE5C36C83, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_DRGW2: RomSetDef = RomSetDef { name: "drgw2", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "dragon_ii_v-110x.u2", offset: 0x100000, size: 0x80000, crc: 0x1978106B, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t0200.u7", offset: 0x180000, size: 0x400000, crc: 0xB0F6534D, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x400000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a0200.u5", offset: 0x0, size: 0x400000, crc: 0x13B95069, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x400000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b0200.u9", offset: 0x0, size: 0x400000, crc: 0x932D0F13, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x400000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_DRGW2100X: RomSetDef = RomSetDef { name: "drgw2100x", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "dragon_ii_v-100x.u2", offset: 0x100000, size: 0x80000, crc: 0x5E71851D, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t0200.u7", offset: 0x180000, size: 0x400000, crc: 0xB0F6534D, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x400000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a0200.u5", offset: 0x0, size: 0x400000, crc: 0x13B95069, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x400000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b0200.u9", offset: 0x0, size: 0x400000, crc: 0x932D0F13, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x400000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_DRGW2101C: RomSetDef = RomSetDef { name: "drgw2101c", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "dragon_ii_v-101c.u2", offset: 0x100000, size: 0x80000, crc: 0xB0C592FA, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t0200.u7", offset: 0x180000, size: 0x400000, crc: 0xB0F6534D, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x400000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a0200.u5", offset: 0x0, size: 0x400000, crc: 0x13B95069, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x400000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b0200.u9", offset: 0x0, size: 0x400000, crc: 0x932D0F13, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x400000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_DRGW2100C: RomSetDef = RomSetDef { name: "drgw2100c", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "dragon_ii_v-100c.u2", offset: 0x100000, size: 0x80000, crc: 0x67467981, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t0200.u7", offset: 0x180000, size: 0x400000, crc: 0xB0F6534D, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x400000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a0200.u5", offset: 0x0, size: 0x400000, crc: 0x13B95069, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x400000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b0200.u9", offset: 0x0, size: 0x400000, crc: 0x932D0F13, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x400000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_DRGW2100J: RomSetDef = RomSetDef { name: "drgw2100j", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "dragon_ii_v100j.u2", offset: 0x100000, size: 0x80000, crc: 0xF8F8393E, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t0200.u7", offset: 0x180000, size: 0x400000, crc: 0xB0F6534D, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x400000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a0200.u5", offset: 0x0, size: 0x400000, crc: 0x13B95069, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x400000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b0200.u9", offset: 0x0, size: 0x400000, crc: 0x932D0F13, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x400000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_DRGW2100HK: RomSetDef = RomSetDef { name: "drgw2100hk", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "dragon_ii_v-100-h.u2", offset: 0x100000, size: 0x80000, crc: 0xC6E2E6EC, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t0200.u7", offset: 0x180000, size: 0x400000, crc: 0xB0F6534D, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x400000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a0200.u5", offset: 0x0, size: 0x400000, crc: 0x13B95069, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x400000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b0200.u9", offset: 0x0, size: 0x400000, crc: 0x932D0F13, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x400000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_DRGW3: RomSetDef = RomSetDef { name: "drgw3", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Byte16, file: "dw3_v106_u12.u12", offset: 0x100001, size: 0x80000, crc: 0xC3F6838B, bios: 0xFF },
            Op::Load { kind: Load::Byte16, file: "dw3_v106_u13.u13", offset: 0x100000, size: 0x80000, crc: 0x28284E22, bios: 0xFF },
        ] },
        RegionDef { name: "igs022", size: 0x10000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "dw3_text_u15.u15", offset: 0x0, size: 0x10000, crc: 0x03DC4FDF, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t0400.u18", offset: 0x180000, size: 0x400000, crc: 0xB70F3357, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a0400.u9", offset: 0x0, size: 0x400000, crc: 0xDD7BFD40, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0401.u10", offset: 0x400000, size: 0x400000, crc: 0xCAB6557F, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b0400.u13", offset: 0x0, size: 0x400000, crc: 0x4BB87CC0, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m0400.u1", offset: 0x400000, size: 0x400000, crc: 0x031EB9CE, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_DRGW3105: RomSetDef = RomSetDef { name: "drgw3105", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Byte16, file: "dw3_v105_u12.u12", offset: 0x100001, size: 0x80000, crc: 0xC5E24318, bios: 0xFF },
            Op::Load { kind: Load::Byte16, file: "dw3_v105_u13.u13", offset: 0x100000, size: 0x80000, crc: 0x8D6C9D39, bios: 0xFF },
        ] },
        RegionDef { name: "igs022", size: 0x10000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "dw3_v100_u15.u15", offset: 0x0, size: 0x10000, crc: 0x03DC4FDF, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t0400.u18", offset: 0x180000, size: 0x400000, crc: 0xB70F3357, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a0400.u9", offset: 0x0, size: 0x400000, crc: 0xDD7BFD40, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0401.u10", offset: 0x400000, size: 0x400000, crc: 0xCAB6557F, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b0400.u13", offset: 0x0, size: 0x400000, crc: 0x4BB87CC0, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m0400.u1", offset: 0x400000, size: 0x400000, crc: 0x031EB9CE, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_DRGW3103: RomSetDef = RomSetDef { name: "drgw3103", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Byte16, file: "dragon_iii_v103j_u12.u12", offset: 0x100001, size: 0x80000, crc: 0x275B39A2, bios: 0xFF },
            Op::Load { kind: Load::Byte16, file: "dragon_iii_v103j_u13.u13", offset: 0x100000, size: 0x80000, crc: 0x9AA56E8F, bios: 0xFF },
        ] },
        RegionDef { name: "igs022", size: 0x10000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "dw3_v100_u15.u15", offset: 0x0, size: 0x10000, crc: 0x03DC4FDF, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t0400.u18", offset: 0x180000, size: 0x400000, crc: 0xB70F3357, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a0400.u9", offset: 0x0, size: 0x400000, crc: 0xDD7BFD40, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0401.u10", offset: 0x400000, size: 0x400000, crc: 0xCAB6557F, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b0400.u13", offset: 0x0, size: 0x400000, crc: 0x4BB87CC0, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m0400.u1", offset: 0x400000, size: 0x400000, crc: 0x031EB9CE, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_DRGW3100: RomSetDef = RomSetDef { name: "drgw3100", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Byte16, file: "dw3_v100_u12.u12", offset: 0x100001, size: 0x80000, crc: 0x47243906, bios: 0xFF },
            Op::Load { kind: Load::Byte16, file: "dw3_v100_u13.u13", offset: 0x100000, size: 0x80000, crc: 0xB7CDED21, bios: 0xFF },
        ] },
        RegionDef { name: "igs022", size: 0x10000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "dw3_v100_u15.u15", offset: 0x0, size: 0x10000, crc: 0x03DC4FDF, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t0400.u18", offset: 0x180000, size: 0x400000, crc: 0xB70F3357, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a0400.u9", offset: 0x0, size: 0x400000, crc: 0xDD7BFD40, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0401.u10", offset: 0x400000, size: 0x400000, crc: 0xCAB6557F, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b0400.u13", offset: 0x0, size: 0x400000, crc: 0x4BB87CC0, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m0400.u1", offset: 0x400000, size: 0x400000, crc: 0x031EB9CE, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_DWEX: RomSetDef = RomSetDef { name: "dwex", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Byte16, file: "dwex_v100.u12", offset: 0x100001, size: 0x80000, crc: 0xBC171799, bios: 0xFF },
            Op::Load { kind: Load::Byte16, file: "dwex_v100.u13", offset: 0x100000, size: 0x80000, crc: 0x7AFE6322, bios: 0xFF },
        ] },
        RegionDef { name: "igs022", size: 0x10000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "dwiii_data_u15.u15", offset: 0x0, size: 0x10000, crc: 0x03DC4FDF, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0x500000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t0400.u18", offset: 0x180000, size: 0x200000, crc: 0x9ECC950D, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a0400.u9", offset: 0x0, size: 0x400000, crc: 0xDD7BFD40, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0401.u10", offset: 0x400000, size: 0x200000, crc: 0xD36C06A4, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b0400.u13", offset: 0x0, size: 0x400000, crc: 0x4BB87CC0, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m0400.u1", offset: 0x400000, size: 0x200000, crc: 0x42D54FD5, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_DWEX101CN: RomSetDef = RomSetDef { name: "dwex101cn", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Byte16, file: "dwex_v101cn.u12", offset: 0x100001, size: 0x80000, crc: 0x4F951F42, bios: 0xFF },
            Op::Load { kind: Load::Byte16, file: "dwex_v101cn.u13", offset: 0x100000, size: 0x80000, crc: 0x66172511, bios: 0xFF },
        ] },
        RegionDef { name: "igs022", size: 0x10000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "dwiii_data_u15.u15", offset: 0x0, size: 0x10000, crc: 0x03DC4FDF, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0x500000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t0400.u18", offset: 0x180000, size: 0x200000, crc: 0x9ECC950D, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a0400.u9", offset: 0x0, size: 0x400000, crc: 0xDD7BFD40, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0401.u10", offset: 0x400000, size: 0x200000, crc: 0xD36C06A4, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b0400.u13", offset: 0x0, size: 0x400000, crc: 0x4BB87CC0, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m0400.u1", offset: 0x400000, size: 0x200000, crc: 0x42D54FD5, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_KOV: RomSetDef = RomSetDef { name: "kov", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p0601_v117.u1", offset: 0x100000, size: 0x400000, crc: 0xC4D19FE6, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::NoDump { file: "kov_igs027a.bin" },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t0600.u11", offset: 0x180000, size: 0x800000, crc: 0x4ACC1AD6, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a0600.u2", offset: 0x0, size: 0x800000, crc: 0xD8167834, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0601.u4", offset: 0x800000, size: 0x800000, crc: 0xFF7A4373, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0602.u6", offset: 0x1000000, size: 0x800000, crc: 0xE7A32959, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0603.u9", offset: 0x1800000, size: 0x400000, crc: 0xEC31ABDA, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b0600.u5", offset: 0x0, size: 0x800000, crc: 0x7D3CD059, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b0601.u7", offset: 0x800000, size: 0x400000, crc: 0xA0BB1C2F, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m0600.u3", offset: 0x400000, size: 0x400000, crc: 0x3ADA4FD6, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_KOV115: RomSetDef = RomSetDef { name: "kov115", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "p0600.115", offset: 0x100000, size: 0x400000, crc: 0x527A2924, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::NoDump { file: "kov_igs027a.bin" },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t0600.u11", offset: 0x180000, size: 0x800000, crc: 0x4ACC1AD6, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a0600.u2", offset: 0x0, size: 0x800000, crc: 0xD8167834, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0601.u4", offset: 0x800000, size: 0x800000, crc: 0xFF7A4373, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0602.u6", offset: 0x1000000, size: 0x800000, crc: 0xE7A32959, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0603.u9", offset: 0x1800000, size: 0x400000, crc: 0xEC31ABDA, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b0600.u5", offset: 0x0, size: 0x800000, crc: 0x7D3CD059, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b0601.u7", offset: 0x800000, size: 0x400000, crc: 0xA0BB1C2F, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m0600.u3", offset: 0x400000, size: 0x400000, crc: 0x3ADA4FD6, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_KOV114: RomSetDef = RomSetDef { name: "kov114", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Byte16, file: "sav114_u4.u4", offset: 0x100001, size: 0x80000, crc: 0x4DB3D4D3, bios: 0xFF },
            Op::Load { kind: Load::Byte16, file: "sav114_u7.u7", offset: 0x100000, size: 0x80000, crc: 0xB8D12B0C, bios: 0xFF },
            Op::Load { kind: Load::Byte16, file: "sav114_u5.u5", offset: 0x200001, size: 0x80000, crc: 0x9E586DAB, bios: 0xFF },
            Op::Load { kind: Load::Byte16, file: "sav114_u8.u8", offset: 0x200000, size: 0x80000, crc: 0xAB129997, bios: 0xFF },
            Op::Load { kind: Load::Word16Swap, file: "sav114_u10.u10", offset: 0x300000, size: 0x80000, crc: 0x8F84ECFD, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::NoDump { file: "kov_igs027.bin" },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t0600.u11", offset: 0x180000, size: 0x800000, crc: 0x4ACC1AD6, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a0600.u2", offset: 0x0, size: 0x800000, crc: 0xD8167834, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0601.u4", offset: 0x800000, size: 0x800000, crc: 0xFF7A4373, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0602.u6", offset: 0x1000000, size: 0x800000, crc: 0xE7A32959, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0603.u9", offset: 0x1800000, size: 0x400000, crc: 0xEC31ABDA, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b0600.u5", offset: 0x0, size: 0x800000, crc: 0x7D3CD059, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b0601.u7", offset: 0x800000, size: 0x400000, crc: 0xA0BB1C2F, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m0600.u3", offset: 0x400000, size: 0x400000, crc: 0x3ADA4FD6, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_KOV111: RomSetDef = RomSetDef { name: "kov111", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Byte16, file: "sav111_u4.u4", offset: 0x100001, size: 0x80000, crc: 0xAE2F1B4E, bios: 0xFF },
            Op::Load { kind: Load::Byte16, file: "sav111_u7.u7", offset: 0x100000, size: 0x80000, crc: 0x95EEDF0E, bios: 0xFF },
            Op::Load { kind: Load::Byte16, file: "sav111_u5.u5", offset: 0x200001, size: 0x80000, crc: 0x5FDD4AA8, bios: 0xFF },
            Op::Load { kind: Load::Byte16, file: "sav111_u8.u8", offset: 0x200000, size: 0x80000, crc: 0x003CBF49, bios: 0xFF },
            Op::Load { kind: Load::Word16Swap, file: "sav111_u10.u10", offset: 0x300000, size: 0x80000, crc: 0xD5536107, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::NoDump { file: "kov_igs027a.bin" },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t0600.u11", offset: 0x180000, size: 0x800000, crc: 0x4ACC1AD6, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a0600.u2", offset: 0x0, size: 0x800000, crc: 0xD8167834, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0601.u4", offset: 0x800000, size: 0x800000, crc: 0xFF7A4373, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0602.u6", offset: 0x1000000, size: 0x800000, crc: 0xE7A32959, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0603.u9", offset: 0x1800000, size: 0x400000, crc: 0xEC31ABDA, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b0600.u5", offset: 0x0, size: 0x800000, crc: 0x7D3CD059, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b0601.u7", offset: 0x800000, size: 0x400000, crc: 0xA0BB1C2F, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m0600.u3", offset: 0x400000, size: 0x400000, crc: 0x3ADA4FD6, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_KOVPLUS: RomSetDef = RomSetDef { name: "kovplus", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p0603_v119.u1", offset: 0x100000, size: 0x400000, crc: 0xE4B0875D, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::NoDump { file: "kov_igs027a.bin" },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t0600.u11", offset: 0x180000, size: 0x800000, crc: 0x4ACC1AD6, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a0600.u2", offset: 0x0, size: 0x800000, crc: 0xD8167834, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0601.u4", offset: 0x800000, size: 0x800000, crc: 0xFF7A4373, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0602.u6", offset: 0x1000000, size: 0x800000, crc: 0xE7A32959, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0603.u9", offset: 0x1800000, size: 0x400000, crc: 0xEC31ABDA, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b0600.u5", offset: 0x0, size: 0x800000, crc: 0x7D3CD059, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b0601.u7", offset: 0x800000, size: 0x400000, crc: 0xA0BB1C2F, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m0600.u3", offset: 0x400000, size: 0x400000, crc: 0x3ADA4FD6, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_KOVPLUSA: RomSetDef = RomSetDef { name: "kovplusa", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Byte16, file: "v119.u4", offset: 0x100001, size: 0x80000, crc: 0x6750388F, bios: 0xFF },
            Op::Load { kind: Load::Byte16, file: "v119.u7", offset: 0x100000, size: 0x80000, crc: 0xD4101FFD, bios: 0xFF },
            Op::Load { kind: Load::Byte16, file: "v119.u5", offset: 0x200001, size: 0x80000, crc: 0x8200ECE6, bios: 0xFF },
            Op::Load { kind: Load::Byte16, file: "v119.u8", offset: 0x200000, size: 0x80000, crc: 0x71E28F27, bios: 0xFF },
            Op::Load { kind: Load::Word16Swap, file: "v119.u10", offset: 0x300000, size: 0x80000, crc: 0x29588EF2, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::NoDump { file: "kov_igs027a.bin" },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t0600.u11", offset: 0x180000, size: 0x800000, crc: 0x4ACC1AD6, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a0600.u2", offset: 0x0, size: 0x800000, crc: 0xD8167834, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0601.u4", offset: 0x800000, size: 0x800000, crc: 0xFF7A4373, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0602.u6", offset: 0x1000000, size: 0x800000, crc: 0xE7A32959, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0603.u9", offset: 0x1800000, size: 0x400000, crc: 0xEC31ABDA, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b0600.u5", offset: 0x0, size: 0x800000, crc: 0x7D3CD059, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b0601.u7", offset: 0x800000, size: 0x400000, crc: 0xA0BB1C2F, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m0600.u3", offset: 0x400000, size: 0x400000, crc: 0x3ADA4FD6, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_KOVSGQYZ: RomSetDef = RomSetDef { name: "kovsgqyz", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_sgqyz.rom", offset: 0x100000, size: 0x400000, crc: 0x18E1EED9, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::NoDump { file: "kovsgqyz_igs027a.bin" },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t0600.u11", offset: 0x180000, size: 0x800000, crc: 0x4ACC1AD6, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a0600.u2", offset: 0x0, size: 0x800000, crc: 0xD8167834, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0601.u4", offset: 0x800000, size: 0x800000, crc: 0xFF7A4373, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0602.u6", offset: 0x1000000, size: 0x800000, crc: 0xE7A32959, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "qyza0603.rom", offset: 0x1800000, size: 0x800000, crc: 0xC8B92220, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b0600.u5", offset: 0x0, size: 0x800000, crc: 0x7D3CD059, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "qyzb0601.rom", offset: 0x800000, size: 0x800000, crc: 0x64F55882, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m0600.u3", offset: 0x400000, size: 0x400000, crc: 0x3ADA4FD6, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_KOVSGQYZA: RomSetDef = RomSetDef { name: "kovsgqyza", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_sgqyza.rom", offset: 0x100000, size: 0x400000, crc: 0x5A30DCB7, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::NoDump { file: "kovsgqyza_igs027a.bin" },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t0600.u11", offset: 0x180000, size: 0x800000, crc: 0x4ACC1AD6, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a0600.u2", offset: 0x0, size: 0x800000, crc: 0xD8167834, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0601.u4", offset: 0x800000, size: 0x800000, crc: 0xFF7A4373, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0602.u6", offset: 0x1000000, size: 0x800000, crc: 0xE7A32959, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "qyza0603.rom", offset: 0x1800000, size: 0x800000, crc: 0xC8B92220, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b0600.u5", offset: 0x0, size: 0x800000, crc: 0x7D3CD059, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "qyzb0601.rom", offset: 0x800000, size: 0x800000, crc: 0x64F55882, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m0600.u3", offset: 0x400000, size: 0x400000, crc: 0x3ADA4FD6, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_KOVSGQYZB: RomSetDef = RomSetDef { name: "kovsgqyzb", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_sgqyzb.rom", offset: 0x100000, size: 0x400000, crc: 0x18B8B9C0, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::NoDump { file: "kovsgqyzb_igs027a.bin" },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t0600.u11", offset: 0x180000, size: 0x800000, crc: 0x4ACC1AD6, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a0600.u2", offset: 0x0, size: 0x800000, crc: 0xD8167834, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0601.u4", offset: 0x800000, size: 0x800000, crc: 0xFF7A4373, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0602.u6", offset: 0x1000000, size: 0x800000, crc: 0xE7A32959, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "qyza0603.rom", offset: 0x1800000, size: 0x800000, crc: 0xC8B92220, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b0600.u5", offset: 0x0, size: 0x800000, crc: 0x7D3CD059, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "qyzb0601.rom", offset: 0x800000, size: 0x800000, crc: 0x64F55882, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m0600.u3", offset: 0x400000, size: 0x400000, crc: 0x3ADA4FD6, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_KOVSH: RomSetDef = RomSetDef { name: "kovsh", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p0605_v104.u1", offset: 0x100000, size: 0x400000, crc: 0x7C78E5F3, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "kovsh_v100_china.asic", offset: 0x0, size: 0x4000, crc: 0x0F09A5C1, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t0600.u11", offset: 0x180000, size: 0x800000, crc: 0x4ACC1AD6, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a0600.u1", offset: 0x0, size: 0x800000, crc: 0xD8167834, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0601.u3", offset: 0x800000, size: 0x800000, crc: 0xFF7A4373, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0602.u5", offset: 0x1000000, size: 0x800000, crc: 0xE7A32959, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0613.u7", offset: 0x1800000, size: 0x400000, crc: 0xEC31ABDA, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0604_v200.u9", offset: 0x1a00000, size: 0x400000, crc: 0x26B59FD3, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b0600.u6", offset: 0x0, size: 0x800000, crc: 0x7D3CD059, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b0601.u8", offset: 0x800000, size: 0x400000, crc: 0xA0BB1C2F, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b0602_v200.u10", offset: 0xc00000, size: 0x100000, crc: 0x9DF77934, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m0600.u4", offset: 0x400000, size: 0x400000, crc: 0x3ADA4FD6, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_KOVSH103: RomSetDef = RomSetDef { name: "kovsh103", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p0604_v103.u1", offset: 0x100000, size: 0x400000, crc: 0xF0B3DA82, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "kovsh_v100_china.asic", offset: 0x0, size: 0x4000, crc: 0x0F09A5C1, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t0600.u11", offset: 0x180000, size: 0x800000, crc: 0x4ACC1AD6, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a0600.u1", offset: 0x0, size: 0x800000, crc: 0xD8167834, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0601.u3", offset: 0x800000, size: 0x800000, crc: 0xFF7A4373, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0602.u5", offset: 0x1000000, size: 0x800000, crc: 0xE7A32959, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0613.u7", offset: 0x1800000, size: 0x400000, crc: 0xEC31ABDA, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0604_v200.u9", offset: 0x1a00000, size: 0x400000, crc: 0x26B59FD3, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b0600.u6", offset: 0x0, size: 0x800000, crc: 0x7D3CD059, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b0601.u8", offset: 0x800000, size: 0x400000, crc: 0xA0BB1C2F, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b0602_v200.u10", offset: 0xc00000, size: 0x100000, crc: 0x9DF77934, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m0600.u4", offset: 0x400000, size: 0x400000, crc: 0x3ADA4FD6, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_KOVSH102: RomSetDef = RomSetDef { name: "kovsh102", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "p0600.102", offset: 0x100000, size: 0x400000, crc: 0xFDD4FB0F, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "kovsh_v100_china.asic", offset: 0x0, size: 0x4000, crc: 0x0F09A5C1, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t0600.u11", offset: 0x180000, size: 0x800000, crc: 0x4ACC1AD6, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a0600.u1", offset: 0x0, size: 0x800000, crc: 0xD8167834, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0601.u3", offset: 0x800000, size: 0x800000, crc: 0xFF7A4373, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0602.u5", offset: 0x1000000, size: 0x800000, crc: 0xE7A32959, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0613.u7", offset: 0x1800000, size: 0x400000, crc: 0xEC31ABDA, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0604_v200.u9", offset: 0x1a00000, size: 0x400000, crc: 0x26B59FD3, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b0600.u6", offset: 0x0, size: 0x800000, crc: 0x7D3CD059, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b0601.u8", offset: 0x800000, size: 0x400000, crc: 0xA0BB1C2F, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b0602_v200.u10", offset: 0xc00000, size: 0x100000, crc: 0x9DF77934, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m0600.u4", offset: 0x400000, size: 0x400000, crc: 0x3ADA4FD6, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_KOVSH101: RomSetDef = RomSetDef { name: "kovsh101", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "p0600.101", offset: 0x100000, size: 0x400000, crc: 0x517A9BCF, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "kovsh_v100_china.asic", offset: 0x0, size: 0x4000, crc: 0x0F09A5C1, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t0600.u11", offset: 0x180000, size: 0x800000, crc: 0x4ACC1AD6, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a0600.u1", offset: 0x0, size: 0x800000, crc: 0xD8167834, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0601.u3", offset: 0x800000, size: 0x800000, crc: 0xFF7A4373, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0602.u5", offset: 0x1000000, size: 0x800000, crc: 0xE7A32959, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0613.u7", offset: 0x1800000, size: 0x400000, crc: 0xEC31ABDA, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0604_v200.u9", offset: 0x1a00000, size: 0x400000, crc: 0x26B59FD3, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b0600.u6", offset: 0x0, size: 0x800000, crc: 0x7D3CD059, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b0601.u8", offset: 0x800000, size: 0x400000, crc: 0xA0BB1C2F, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b0602_v200.u10", offset: 0xc00000, size: 0x100000, crc: 0x9DF77934, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m0600.u4", offset: 0x400000, size: 0x400000, crc: 0x3ADA4FD6, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_KOVSH100: RomSetDef = RomSetDef { name: "kovsh100", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "kovsh-v0100-u1.bin", offset: 0x100000, size: 0x400000, crc: 0xD145C1CA, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "kovsh_v100_china.asic", offset: 0x0, size: 0x4000, crc: 0x0F09A5C1, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t0600.u11", offset: 0x180000, size: 0x800000, crc: 0x4ACC1AD6, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a0600.u1", offset: 0x0, size: 0x800000, crc: 0xD8167834, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0601.u3", offset: 0x800000, size: 0x800000, crc: 0xFF7A4373, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0602.u5", offset: 0x1000000, size: 0x800000, crc: 0xE7A32959, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0613.u7", offset: 0x1800000, size: 0x400000, crc: 0xEC31ABDA, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0604_v200.u9", offset: 0x1a00000, size: 0x400000, crc: 0x26B59FD3, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b0600.u6", offset: 0x0, size: 0x800000, crc: 0x7D3CD059, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b0601.u8", offset: 0x800000, size: 0x400000, crc: 0xA0BB1C2F, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b0602_v200.u10", offset: 0xc00000, size: 0x100000, crc: 0x9DF77934, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m0600.u4", offset: 0x400000, size: 0x400000, crc: 0x3ADA4FD6, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_KOVQHSGS: RomSetDef = RomSetDef { name: "kovqhsgs", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "qhsg_c51.rom", offset: 0x100000, size: 0x400000, crc: 0xE5CBAC85, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "qhsg_prot.c51", offset: 0x0, size: 0x4000, crc: 0x0F09A5C1, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "lsqh2_t01.rom", offset: 0x180000, size: 0x800000, crc: 0xD498D97F, bios: 0xFF },
            Op::Ignore { size: 0x800000 },
        ] },
        RegionDef { name: "sprcol", size: 0x4000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "lsqh2_a01.rom", offset: 0x0, size: 0x1000000, crc: 0x25AE3EFD, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "lsqh2_a23.rom", offset: 0x1000000, size: 0x1000000, crc: 0x7A779112, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "lsqh2_a45.rom", offset: 0x2000000, size: 0x1000000, crc: 0x5D7DE052, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "lsqh2_b01.rom", offset: 0x0, size: 0x1000000, crc: 0xDF7CA696, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0xc00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "lsqh2_m01.rom", offset: 0x400000, size: 0x400000, crc: 0x01AF1B65, bios: 0xFF },
            Op::Ignore { size: 0x400000 },
            Op::Continue { offset: 0x800000, size: 0x400000 },
            Op::Ignore { size: 0x400000 },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_KOVGSYX: RomSetDef = RomSetDef { name: "kovgsyx", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "27c322.u3", offset: 0x100000, size: 0x400000, crc: 0x4018559F, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "qhsg_prot.c51", offset: 0x0, size: 0x4000, crc: 0x0F09A5C1, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "t01.u8", offset: 0x180000, size: 0x800000, crc: 0xD498D97F, bios: 0xFF },
            Op::Ignore { size: 0x800000 },
        ] },
        RegionDef { name: "sprcol", size: 0x4000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "a01.u8", offset: 0x0, size: 0x1000000, crc: 0x25AE3EFD, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "a23.u9", offset: 0x1000000, size: 0x1000000, crc: 0x1F51C140, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "a45.u10", offset: 0x2000000, size: 0x1000000, crc: 0x5E44FD82, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "b01.u6", offset: 0x0, size: 0x1000000, crc: 0x779825D3, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0xc00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "m01.u5", offset: 0x400000, size: 0x400000, crc: 0xAF5E9BE0, bios: 0xFF },
            Op::Ignore { size: 0x400000 },
            Op::Continue { offset: 0x800000, size: 0x400000 },
            Op::Ignore { size: 0x400000 },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_PHOTOY2K: RomSetDef = RomSetDef { name: "photoy2k", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p0701_v105.u2", offset: 0x100000, size: 0x200000, crc: 0xFAB142E0, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "igs027a_photoy2k_v100_china.asic", offset: 0x0, size: 0x4000, crc: 0x1A0B68F6, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0x280000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t0700.u11", offset: 0x180000, size: 0x80000, crc: 0x93943B4D, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a0700.u2", offset: 0x0, size: 0x800000, crc: 0x503C855B, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0701.u4", offset: 0x800000, size: 0x800000, crc: 0x845E11A8, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0702.u3", offset: 0x1000000, size: 0x80000, crc: 0x42239E1B, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b0700.u7", offset: 0x0, size: 0x800000, crc: 0x8CD027F6, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "photo_y2k_cg_v101_u6.u6", offset: 0x800000, size: 0x20000, crc: 0xDA02EC3E, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x480000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m0700.u5", offset: 0x400000, size: 0x80000, crc: 0xACC7AFCE, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_PHOTOY2K104: RomSetDef = RomSetDef { name: "photoy2k104", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "v104.16m", offset: 0x100000, size: 0x200000, crc: 0xE051070F, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "igs027a_photoy2k_v100_china_alt.asic", offset: 0x0, size: 0x4000, crc: 0x6DD7F257, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0x280000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t0700.u11", offset: 0x180000, size: 0x80000, crc: 0x93943B4D, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a0700.u2", offset: 0x0, size: 0x800000, crc: 0x503C855B, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0701.u4", offset: 0x800000, size: 0x800000, crc: 0x845E11A8, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0702.u3", offset: 0x1000000, size: 0x80000, crc: 0x42239E1B, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b0700.u7", offset: 0x0, size: 0x800000, crc: 0x8CD027F6, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "photo_y2k_cg_v101_u6.u6", offset: 0x800000, size: 0x20000, crc: 0xDA02EC3E, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x480000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m0700.u5", offset: 0x400000, size: 0x80000, crc: 0xACC7AFCE, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_PHOTOY2K103J: RomSetDef = RomSetDef { name: "photoy2k103j", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Byte16, file: "photo_y2k_v103_u4.u4", offset: 0x100001, size: 0x80000, crc: 0xC16DC699, bios: 0xFF },
            Op::Load { kind: Load::Byte16, file: "photo_y2k_v103_u6.u6", offset: 0x100000, size: 0x80000, crc: 0x2E2671A4, bios: 0xFF },
            Op::Load { kind: Load::Byte16, file: "photo_y2k_v103_u5.u5", offset: 0x200001, size: 0x80000, crc: 0x97839A61, bios: 0xFF },
            Op::Load { kind: Load::Byte16, file: "photo_y2k_v103_u8.u8", offset: 0x200000, size: 0x80000, crc: 0x43AF9664, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "igs027a_photoy2k_v100_china.asic", offset: 0x0, size: 0x4000, crc: 0x1A0B68F6, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0x280000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t0700.u11", offset: 0x180000, size: 0x80000, crc: 0x93943B4D, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a0700.u2", offset: 0x0, size: 0x800000, crc: 0x503C855B, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0701.u4", offset: 0x800000, size: 0x800000, crc: 0x845E11A8, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "photo_yk2_cg_v101_u3.u3", offset: 0x1000000, size: 0x80000, crc: 0x42239E1B, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b0700.u7", offset: 0x0, size: 0x800000, crc: 0x8CD027F6, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "photo_y2k_cg_v101_u6.u6", offset: 0x800000, size: 0x20000, crc: 0xDA02EC3E, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x480000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "photo_y2k_sp_v102_u5.u5", offset: 0x400000, size: 0x80000, crc: 0xACC7AFCE, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_PHOTOY2K102J: RomSetDef = RomSetDef { name: "photoy2k102j", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Byte16, file: "photo_y2k_v102_u4.u4", offset: 0x100001, size: 0x80000, crc: 0xA65EDA9F, bios: 0xFF },
            Op::Load { kind: Load::Byte16, file: "photo_y2k_v102_u6.u6", offset: 0x100000, size: 0x80000, crc: 0xB9CA5504, bios: 0xFF },
            Op::Load { kind: Load::Byte16, file: "photo_y2k_v102_u5.u5", offset: 0x200001, size: 0x80000, crc: 0x9201621B, bios: 0xFF },
            Op::Load { kind: Load::Byte16, file: "photo_y2k_v102_u8.u8", offset: 0x200000, size: 0x80000, crc: 0x3BE22B8F, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "igs027a_photoy2k_v100_china_alt.asic", offset: 0x0, size: 0x4000, crc: 0x6DD7F257, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0x280000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t0700.u11", offset: 0x180000, size: 0x80000, crc: 0x93943B4D, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a0700.u2", offset: 0x0, size: 0x800000, crc: 0x503C855B, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0701.u4", offset: 0x800000, size: 0x800000, crc: 0x845E11A8, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0702.u3", offset: 0x1000000, size: 0x80000, crc: 0x42239E1B, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b0700.u7", offset: 0x0, size: 0x800000, crc: 0x8CD027F6, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "photo_y2k_cg_v101_u6.u6", offset: 0x800000, size: 0x20000, crc: 0xDA02EC3E, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x480000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "photo_y2k_sp_v102_u5.u5", offset: 0x400000, size: 0x80000, crc: 0xACC7AFCE, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_PY2K2: RomSetDef = RomSetDef { name: "py2k2", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "y2k2_m-101xx.u1", offset: 0x100000, size: 0x200000, crc: 0xC47795F1, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::NoDump { file: "igs027a_photoy2k2.asic" },
        ] },
        RegionDef { name: "igs023", size: 0x280000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a1100.u6", offset: 0x0, size: 0x800000, crc: 0xE32CE499, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1101.u7", offset: 0x800000, size: 0x800000, crc: 0x4E7568BC, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1102.u8", offset: 0x1000000, size: 0x800000, crc: 0x6DA7C143, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1103.u9", offset: 0x1800000, size: 0x800000, crc: 0x0EBEBFDC, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b1100.u4", offset: 0x0, size: 0x800000, crc: 0xFA53D6F6, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b1101.u5", offset: 0x800000, size: 0x800000, crc: 0x001E4C81, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x880000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m1100.u3", offset: 0x400000, size: 0x200000, crc: 0xFB1515F8, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_PY2K2100: RomSetDef = RomSetDef { name: "py2k2100", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "y2kii_v100.u1", offset: 0x100000, size: 0x100000, crc: 0x7A1E36AC, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::NoDump { file: "igs027a_photoy2k2.asic" },
        ] },
        RegionDef { name: "igs023", size: 0x280000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a1100.u6", offset: 0x0, size: 0x800000, crc: 0xE32CE499, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1101.u7", offset: 0x800000, size: 0x800000, crc: 0x4E7568BC, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1102.u8", offset: 0x1000000, size: 0x800000, crc: 0x6DA7C143, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1103.u9", offset: 0x1800000, size: 0x800000, crc: 0x0EBEBFDC, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b1100.u4", offset: 0x0, size: 0x800000, crc: 0xFA53D6F6, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b1101.u5", offset: 0x800000, size: 0x800000, crc: 0x001E4C81, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x880000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m1100.u3", offset: 0x400000, size: 0x200000, crc: 0xFB1515F8, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_PGM3IN1: RomSetDef = RomSetDef { name: "pgm3in1", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "v-102cn.u3", offset: 0x100000, size: 0x200000, crc: 0x72E06B2B, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::NoDump { file: "igs027a_pgm3in1.asic" },
        ] },
        RegionDef { name: "igs023", size: 0x500000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "u5.u5", offset: 0x180000, size: 0x200000, crc: 0xDA375A50, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x4000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a1100.u4", offset: 0x0, size: 0x800000, crc: 0xE32CE499, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1101.u5", offset: 0x800000, size: 0x800000, crc: 0x4E7568BC, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1102.u6", offset: 0x1000000, size: 0x800000, crc: 0x6DA7C143, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1103.u7", offset: 0x1800000, size: 0x800000, crc: 0x0EBEBFDC, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "ext_bit_cg.u20", offset: 0x2000000, size: 0x400000, crc: 0xFE314754, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b1100.u8", offset: 0x0, size: 0x800000, crc: 0xFA53D6F6, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b1101.u9", offset: 0x800000, size: 0x800000, crc: 0x001E4C81, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "ext_bit_map.u21", offset: 0xf00000, size: 0x100000, crc: 0xFE31DCA6, bios: 0xFF },
            Op::Ignore { size: 0x100000 },
        ] },
        RegionDef { name: "ics", size: 0xe80000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m1100.u17", offset: 0x400000, size: 0x200000, crc: 0xFB1515F8, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "u16.u16", offset: 0x600000, size: 0x800000, crc: 0x714C33E5, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_PGM3IN1C100: RomSetDef = RomSetDef { name: "pgm3in1c100", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "v-100cn.u3", offset: 0x100000, size: 0x200000, crc: 0xA39F59B4, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::NoDump { file: "igs027a_pgm3in1.asic" },
        ] },
        RegionDef { name: "igs023", size: 0x500000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "u5.u5", offset: 0x180000, size: 0x200000, crc: 0xDA375A50, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x4000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a1100.u4", offset: 0x0, size: 0x800000, crc: 0xE32CE499, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1101.u5", offset: 0x800000, size: 0x800000, crc: 0x4E7568BC, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1102.u6", offset: 0x1000000, size: 0x800000, crc: 0x6DA7C143, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1103.u7", offset: 0x1800000, size: 0x800000, crc: 0x0EBEBFDC, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "ext_bit_cg.u20", offset: 0x2000000, size: 0x400000, crc: 0xFE314754, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b1100.u8", offset: 0x0, size: 0x800000, crc: 0xFA53D6F6, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b1101.u9", offset: 0x800000, size: 0x800000, crc: 0x001E4C81, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "ext_bit_map.u21", offset: 0xf00000, size: 0x100000, crc: 0xFE31DCA6, bios: 0xFF },
            Op::Ignore { size: 0x100000 },
        ] },
        RegionDef { name: "ics", size: 0xe80000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m1100.u17", offset: 0x400000, size: 0x200000, crc: 0xFB1515F8, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "u16.u16", offset: 0x600000, size: 0x800000, crc: 0x714C33E5, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_KILLBLD: RomSetDef = RomSetDef { name: "killbld", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "p0300_v109.u9", offset: 0x100000, size: 0x200000, crc: 0x2FCEE215, bios: 0xFF },
        ] },
        RegionDef { name: "igs022", size: 0x10000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "kb_u2_v109.u2", offset: 0x0, size: 0x10000, crc: 0xDE3EAE63, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t0300.u14", offset: 0x180000, size: 0x400000, crc: 0x0922F7D9, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a0300.u9", offset: 0x0, size: 0x400000, crc: 0x3F9455D3, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0301.u10", offset: 0x400000, size: 0x400000, crc: 0x92776889, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0303.u11", offset: 0x800000, size: 0x400000, crc: 0x33F5CC69, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0306.u12", offset: 0xc00000, size: 0x400000, crc: 0xCC018A8E, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0307.u2", offset: 0x1000000, size: 0x400000, crc: 0xBC772E39, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b0300.u13", offset: 0x0, size: 0x400000, crc: 0x7F876981, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b0302.u14", offset: 0x400000, size: 0x400000, crc: 0xEEA9C502, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b0303.u15", offset: 0x800000, size: 0x200000, crc: 0x77A9652E, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m0300.u1", offset: 0x400000, size: 0x400000, crc: 0x93159695, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_KILLBLD104: RomSetDef = RomSetDef { name: "killbld104", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Byte16, file: "kb_u3_v104.u3", offset: 0x100001, size: 0x80000, crc: 0x6DB1D719, bios: 0xFF },
            Op::Load { kind: Load::Byte16, file: "kb_u6_v104.u6", offset: 0x100000, size: 0x80000, crc: 0x31ECC978, bios: 0xFF },
            Op::Load { kind: Load::Byte16, file: "kb_u4_v104.u4", offset: 0x200001, size: 0x80000, crc: 0x1ED8B2E7, bios: 0xFF },
            Op::Load { kind: Load::Byte16, file: "kb_u5_v104.u5", offset: 0x200000, size: 0x80000, crc: 0xA0BAFC29, bios: 0xFF },
        ] },
        RegionDef { name: "igs022", size: 0x10000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "kb_u2_v104.u2", offset: 0x0, size: 0x10000, crc: 0xC970F6D5, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t0300.u14", offset: 0x180000, size: 0x400000, crc: 0x0922F7D9, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a0300.u9", offset: 0x0, size: 0x400000, crc: 0x3F9455D3, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0301.u10", offset: 0x400000, size: 0x400000, crc: 0x92776889, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0303.u11", offset: 0x800000, size: 0x400000, crc: 0x33F5CC69, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0306.u12", offset: 0xc00000, size: 0x400000, crc: 0xCC018A8E, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0307.u2", offset: 0x1000000, size: 0x400000, crc: 0xBC772E39, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b0300.u13", offset: 0x0, size: 0x400000, crc: 0x7F876981, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b0302.u14", offset: 0x400000, size: 0x400000, crc: 0xEEA9C502, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b0303.u15", offset: 0x800000, size: 0x200000, crc: 0x77A9652E, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m0300.u1", offset: 0x400000, size: 0x400000, crc: 0x93159695, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_KILLBLD106: RomSetDef = RomSetDef { name: "killbld106", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Byte16, file: "kb_u3_v106.u3", offset: 0x100001, size: 0x80000, crc: 0x33B9111A, bios: 0xFF },
            Op::Load { kind: Load::Byte16, file: "kb_u6_v106.u6", offset: 0x100000, size: 0x80000, crc: 0x1C957BD7, bios: 0xFF },
            Op::Load { kind: Load::Byte16, file: "kb_u4_v106.u4", offset: 0x200001, size: 0x80000, crc: 0x169BBAAF, bios: 0xFF },
            Op::Load { kind: Load::Byte16, file: "kb_u5_v106.u5", offset: 0x200000, size: 0x80000, crc: 0xDF85ABD4, bios: 0xFF },
        ] },
        RegionDef { name: "igs022", size: 0x10000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "kb_u2_v106.u2", offset: 0x0, size: 0x10000, crc: 0x5DF8CF51, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t0300.u14", offset: 0x180000, size: 0x400000, crc: 0x0922F7D9, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a0300.u9", offset: 0x0, size: 0x400000, crc: 0x3F9455D3, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0301.u10", offset: 0x400000, size: 0x400000, crc: 0x92776889, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0303.u11", offset: 0x800000, size: 0x400000, crc: 0x33F5CC69, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0306.u12", offset: 0xc00000, size: 0x400000, crc: 0xCC018A8E, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0307.u2", offset: 0x1000000, size: 0x400000, crc: 0xBC772E39, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b0300.u13", offset: 0x0, size: 0x400000, crc: 0x7F876981, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b0302.u14", offset: 0x400000, size: 0x400000, crc: 0xEEA9C502, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b0303.u15", offset: 0x800000, size: 0x200000, crc: 0x77A9652E, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m0300.u1", offset: 0x400000, size: 0x400000, crc: 0x93159695, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_KILLBLD100: RomSetDef = RomSetDef { name: "killbld100", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Byte16, file: "kb_u3_v100.u3", offset: 0x100001, size: 0x80000, crc: 0xBA3233A9, bios: 0xFF },
            Op::Load { kind: Load::Byte16, file: "kb_u6_v100.u6", offset: 0x100000, size: 0x80000, crc: 0x55AE1D39, bios: 0xFF },
            Op::Load { kind: Load::Byte16, file: "kb_u4_v100.u4", offset: 0x200001, size: 0x80000, crc: 0xD56A8407, bios: 0xFF },
            Op::Load { kind: Load::Byte16, file: "kb_u5_v100.u5", offset: 0x200000, size: 0x80000, crc: 0x99AFFF2B, bios: 0xFF },
        ] },
        RegionDef { name: "igs022", size: 0x10000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "kb_u2_v100.u2", offset: 0x0, size: 0x10000, crc: 0x6FBBDCB7, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t0300.u14", offset: 0x180000, size: 0x400000, crc: 0x0922F7D9, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a0300.u9", offset: 0x0, size: 0x400000, crc: 0x3F9455D3, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0301.u10", offset: 0x400000, size: 0x400000, crc: 0x92776889, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0303.u11", offset: 0x800000, size: 0x400000, crc: 0x33F5CC69, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0306.u12", offset: 0xc00000, size: 0x400000, crc: 0xCC018A8E, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0307.u2", offset: 0x1000000, size: 0x400000, crc: 0xBC772E39, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b0300.u13", offset: 0x0, size: 0x400000, crc: 0x7F876981, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b0302.u14", offset: 0x400000, size: 0x400000, crc: 0xEEA9C502, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b0303.u15", offset: 0x800000, size: 0x200000, crc: 0x77A9652E, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m0300.u1", offset: 0x400000, size: 0x400000, crc: 0x93159695, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_PUZLSTAR: RomSetDef = RomSetDef { name: "puzlstar", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Byte16, file: "puzzlestar_u1_v100mg.u1", offset: 0x100000, size: 0x80000, crc: 0xC6EE43D7, bios: 0xFF },
            Op::Load { kind: Load::Byte16, file: "puzzlestar_u2_v100mg.u2", offset: 0x100001, size: 0x80000, crc: 0x42AA03CE, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::NoDump { file: "puzlstar_igs027a.bin" },
        ] },
        RegionDef { name: "igs023", size: 0x500000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t0800.u5", offset: 0x180000, size: 0x200000, crc: 0xF9D84E59, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a0800.u1", offset: 0x0, size: 0x400000, crc: 0xE1E6EC40, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b0800.u3", offset: 0x0, size: 0x200000, crc: 0x52E7BEF5, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m0800.u2", offset: 0x400000, size: 0x400000, crc: 0xE1A46541, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_PUZLSTARA: RomSetDef = RomSetDef { name: "puzlstara", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Byte16, file: "v100mg.u1", offset: 0x100000, size: 0x80000, crc: 0x5788B77D, bios: 0xFF },
            Op::Load { kind: Load::Byte16, file: "v100mg.u2", offset: 0x100001, size: 0x80000, crc: 0x4C79D979, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::NoDump { file: "puzlstar_igs027a.bin" },
        ] },
        RegionDef { name: "igs023", size: 0x500000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t0800.u5", offset: 0x180000, size: 0x200000, crc: 0xF9D84E59, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a0800.u1", offset: 0x0, size: 0x400000, crc: 0xE1E6EC40, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b0800.u3", offset: 0x0, size: 0x200000, crc: 0x52E7BEF5, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m0800.u2", offset: 0x400000, size: 0x400000, crc: 0xE1A46541, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_OLDS103T: RomSetDef = RomSetDef { name: "olds103t", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "p0500.v103", offset: 0x100000, size: 0x400000, crc: 0x17E32E14, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t0500.u18", offset: 0x180000, size: 0x400000, crc: 0xD881726C, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t0501.u19", offset: 0x580000, size: 0x200000, crc: 0xD2106864, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a0500.u5", offset: 0x0, size: 0x400000, crc: 0x80A59197, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0501.u6", offset: 0x400000, size: 0x400000, crc: 0x98C931B1, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0502.u7", offset: 0x800000, size: 0x400000, crc: 0xC3FCDF1D, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0503.u8", offset: 0xc00000, size: 0x400000, crc: 0x066DFFEC, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0504.u11", offset: 0x1000000, size: 0x400000, crc: 0x45337583, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0505.u12", offset: 0x1400000, size: 0x400000, crc: 0x5B8CF3A5, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0506.u13", offset: 0x1800000, size: 0x400000, crc: 0x087AC60C, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b0500.u9", offset: 0x0, size: 0x400000, crc: 0xCDE07F74, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b0501.u10", offset: 0x400000, size: 0x400000, crc: 0x1546C2E9, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b0502.u15", offset: 0x800000, size: 0x400000, crc: 0xE97B31C3, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b0503.u16", offset: 0xc00000, size: 0x400000, crc: 0xE41D98E4, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m0500.u1", offset: 0x400000, size: 0x200000, crc: 0x37928CDD, bios: 0xFF },
        ] },
] };
/// Régions ignorées : user2
pub const RS_OLDS: RomSetDef = RomSetDef { name: "olds", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Byte16, file: "sp_v101_u2.u2", offset: 0x100001, size: 0x80000, crc: 0x08EB9661, bios: 0xFF },
            Op::Load { kind: Load::Byte16, file: "sp_v101_u3.u3", offset: 0x100000, size: 0x80000, crc: 0x0A358C1E, bios: 0xFF },
            Op::Load { kind: Load::Byte16, file: "sp_v101_u4.u4", offset: 0x200001, size: 0x80000, crc: 0x766570E0, bios: 0xFF },
            Op::Load { kind: Load::Byte16, file: "sp_v101_u5.u5", offset: 0x200000, size: 0x80000, crc: 0x58662E12, bios: 0xFF },
            Op::Load { kind: Load::Word16Swap, file: "sp_v101_u1.u1", offset: 0x300000, size: 0x80000, crc: 0x2B2F4F1E, bios: 0xFF },
        ] },
        RegionDef { name: "user1", size: 0x10000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "sp_v101_u6.u6", offset: 0x0, size: 0x10000, crc: 0x097046BC, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t0500.u18", offset: 0x180000, size: 0x400000, crc: 0xD881726C, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t0501.u19", offset: 0x580000, size: 0x200000, crc: 0xD2106864, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a0500.u5", offset: 0x0, size: 0x400000, crc: 0x80A59197, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0501.u6", offset: 0x400000, size: 0x400000, crc: 0x98C931B1, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0502.u7", offset: 0x800000, size: 0x400000, crc: 0xC3FCDF1D, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0503.u8", offset: 0xc00000, size: 0x400000, crc: 0x066DFFEC, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0504.u11", offset: 0x1000000, size: 0x400000, crc: 0x45337583, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0505.u12", offset: 0x1400000, size: 0x400000, crc: 0x5B8CF3A5, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0506.u13", offset: 0x1800000, size: 0x400000, crc: 0x087AC60C, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b0500.u9", offset: 0x0, size: 0x400000, crc: 0xCDE07F74, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b0501.u10", offset: 0x400000, size: 0x400000, crc: 0x1546C2E9, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b0502.u15", offset: 0x800000, size: 0x400000, crc: 0xE97B31C3, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b0503.u16", offset: 0xc00000, size: 0x400000, crc: 0xE41D98E4, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m0500.u1", offset: 0x400000, size: 0x200000, crc: 0x37928CDD, bios: 0xFF },
        ] },
] };
/// Régions ignorées : user2
pub const RS_OLDS100: RomSetDef = RomSetDef { name: "olds100", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Byte16, file: "sp_v100_u2.u2", offset: 0x100001, size: 0x80000, crc: 0x517C2A06, bios: 0xFF },
            Op::Load { kind: Load::Byte16, file: "sp_v100_u3.u3", offset: 0x100000, size: 0x80000, crc: 0xD0E2B741, bios: 0xFF },
            Op::Load { kind: Load::Byte16, file: "sp_v100_u4.u4", offset: 0x200001, size: 0x80000, crc: 0x32A6BDBD, bios: 0xFF },
            Op::Load { kind: Load::Byte16, file: "sp_v100_u5.u5", offset: 0x200000, size: 0x80000, crc: 0xB4A1CAFB, bios: 0xFF },
            Op::Load { kind: Load::Word16Swap, file: "sp_v100_u1.u1", offset: 0x300000, size: 0x80000, crc: 0x37EA4E75, bios: 0xFF },
        ] },
        RegionDef { name: "user1", size: 0x10000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "sp_v100_u6.u6", offset: 0x0, size: 0x10000, crc: 0xE7613DDA, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t0500.u18", offset: 0x180000, size: 0x400000, crc: 0xD881726C, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t0501.u19", offset: 0x580000, size: 0x200000, crc: 0xD2106864, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a0500.u5", offset: 0x0, size: 0x400000, crc: 0x80A59197, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0501.u6", offset: 0x400000, size: 0x400000, crc: 0x98C931B1, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0502.u7", offset: 0x800000, size: 0x400000, crc: 0xC3FCDF1D, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0503.u8", offset: 0xc00000, size: 0x400000, crc: 0x066DFFEC, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0504.u11", offset: 0x1000000, size: 0x400000, crc: 0x45337583, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0505.u12", offset: 0x1400000, size: 0x400000, crc: 0x5B8CF3A5, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0506.u13", offset: 0x1800000, size: 0x400000, crc: 0x087AC60C, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b0500.u9", offset: 0x0, size: 0x400000, crc: 0xCDE07F74, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b0501.u10", offset: 0x400000, size: 0x400000, crc: 0x1546C2E9, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b0502.u15", offset: 0x800000, size: 0x400000, crc: 0xE97B31C3, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b0503.u16", offset: 0xc00000, size: 0x400000, crc: 0xE41D98E4, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m0500.u1", offset: 0x400000, size: 0x200000, crc: 0x37928CDD, bios: 0xFF },
        ] },
] };
/// Régions ignorées : user2
pub const RS_OLDS100A: RomSetDef = RomSetDef { name: "olds100a", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p0500_v100.u24", offset: 0x100000, size: 0x400000, crc: 0x8981FC87, bios: 0xFF },
        ] },
        RegionDef { name: "user1", size: 0x10000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "sp_data.u6", offset: 0x0, size: 0x10000, crc: 0xE7613DDA, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t0500.u18", offset: 0x180000, size: 0x400000, crc: 0xD881726C, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t0501.u19", offset: 0x580000, size: 0x200000, crc: 0xD2106864, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a0500.u5", offset: 0x0, size: 0x400000, crc: 0x80A59197, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0501.u6", offset: 0x400000, size: 0x400000, crc: 0x98C931B1, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0502.u7", offset: 0x800000, size: 0x400000, crc: 0xC3FCDF1D, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0503.u8", offset: 0xc00000, size: 0x400000, crc: 0x066DFFEC, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0504.u11", offset: 0x1000000, size: 0x400000, crc: 0x45337583, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0505.u12", offset: 0x1400000, size: 0x400000, crc: 0x5B8CF3A5, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0506.u13", offset: 0x1800000, size: 0x400000, crc: 0x087AC60C, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b0500.u9", offset: 0x0, size: 0x400000, crc: 0xCDE07F74, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b0501.u10", offset: 0x400000, size: 0x400000, crc: 0x1546C2E9, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b0502.u15", offset: 0x800000, size: 0x400000, crc: 0xE97B31C3, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b0503.u16", offset: 0xc00000, size: 0x400000, crc: 0xE41D98E4, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m0500.u1", offset: 0x400000, size: 0x200000, crc: 0x37928CDD, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_KOV2: RomSetDef = RomSetDef { name: "kov2", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "v107_u18.u18", offset: 0x100000, size: 0x400000, crc: 0x661A5B2C, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "kov2_v100_hongkong.asic", offset: 0x0, size: 0x4000, crc: 0xE0D7679F, bios: 0xFF },
        ] },
        RegionDef { name: "user1", size: 0x400000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "v102_u19.u19", offset: 0x0, size: 0x200000, crc: 0x462E2980, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t1200.u27", offset: 0x180000, size: 0x800000, crc: 0xD7E26609, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x4000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a1200.u1", offset: 0x0, size: 0x800000, crc: 0xCEEB81D8, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1201.u4", offset: 0x800000, size: 0x800000, crc: 0x21063CA7, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1202.u6", offset: 0x1000000, size: 0x800000, crc: 0x4BB92FAE, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1203.u8", offset: 0x1800000, size: 0x800000, crc: 0xE73CB627, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1204.u10", offset: 0x2000000, size: 0x200000, crc: 0x14B4B5BB, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b1200.u5", offset: 0x0, size: 0x800000, crc: 0xBED7D994, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b1201.u7", offset: 0x800000, size: 0x800000, crc: 0xF251EB57, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m1200.u3", offset: 0x800000, size: 0x800000, crc: 0xB0D88720, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_KOV2106: RomSetDef = RomSetDef { name: "kov2106", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "v106_u18.u18", offset: 0x100000, size: 0x400000, crc: 0x40051AD9, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "kov2_v100_hongkong.asic", offset: 0x0, size: 0x4000, crc: 0xE0D7679F, bios: 0xFF },
        ] },
        RegionDef { name: "user1", size: 0x400000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "v102_u19.u19", offset: 0x0, size: 0x200000, crc: 0x462E2980, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t1200.u27", offset: 0x180000, size: 0x800000, crc: 0xD7E26609, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x4000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a1200.u1", offset: 0x0, size: 0x800000, crc: 0xCEEB81D8, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1201.u4", offset: 0x800000, size: 0x800000, crc: 0x21063CA7, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1202.u6", offset: 0x1000000, size: 0x800000, crc: 0x4BB92FAE, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1203.u8", offset: 0x1800000, size: 0x800000, crc: 0xE73CB627, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1204.u10", offset: 0x2000000, size: 0x200000, crc: 0x14B4B5BB, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b1200.u5", offset: 0x0, size: 0x800000, crc: 0xBED7D994, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b1201.u7", offset: 0x800000, size: 0x800000, crc: 0xF251EB57, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m1200.u3", offset: 0x800000, size: 0x800000, crc: 0xB0D88720, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_KOV2104: RomSetDef = RomSetDef { name: "kov2104", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "v104_u18.u18", offset: 0x100000, size: 0x400000, crc: 0x0FDB050B, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "kov2_v100_hongkong.asic", offset: 0x0, size: 0x4000, crc: 0xE0D7679F, bios: 0xFF },
        ] },
        RegionDef { name: "user1", size: 0x400000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "v102_u19.u19", offset: 0x0, size: 0x200000, crc: 0x462E2980, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t1200.u27", offset: 0x180000, size: 0x800000, crc: 0xD7E26609, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x4000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a1200.u1", offset: 0x0, size: 0x800000, crc: 0xCEEB81D8, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1201.u4", offset: 0x800000, size: 0x800000, crc: 0x21063CA7, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1202.u6", offset: 0x1000000, size: 0x800000, crc: 0x4BB92FAE, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1203.u8", offset: 0x1800000, size: 0x800000, crc: 0xE73CB627, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1204.u10", offset: 0x2000000, size: 0x200000, crc: 0x14B4B5BB, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b1200.u5", offset: 0x0, size: 0x800000, crc: 0xBED7D994, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b1201.u7", offset: 0x800000, size: 0x800000, crc: 0xF251EB57, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m1200.u3", offset: 0x800000, size: 0x800000, crc: 0xB0D88720, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_KOV2103: RomSetDef = RomSetDef { name: "kov2103", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "v103_u18.u18", offset: 0x100000, size: 0x400000, crc: 0x98C32F76, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "kov2_v100_hongkong.asic", offset: 0x0, size: 0x4000, crc: 0xE0D7679F, bios: 0xFF },
        ] },
        RegionDef { name: "user1", size: 0x400000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "v101_u19.u19", offset: 0x0, size: 0x200000, crc: 0x8C35F2FE, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t1200.u27", offset: 0x180000, size: 0x800000, crc: 0xD7E26609, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x4000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a1200.u1", offset: 0x0, size: 0x800000, crc: 0xCEEB81D8, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1201.u4", offset: 0x800000, size: 0x800000, crc: 0x21063CA7, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1202.u6", offset: 0x1000000, size: 0x800000, crc: 0x4BB92FAE, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1203.u8", offset: 0x1800000, size: 0x800000, crc: 0xE73CB627, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1204.u10", offset: 0x2000000, size: 0x200000, crc: 0x14B4B5BB, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b1200.u5", offset: 0x0, size: 0x800000, crc: 0xBED7D994, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b1201.u7", offset: 0x800000, size: 0x800000, crc: 0xF251EB57, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m1200.u3", offset: 0x800000, size: 0x800000, crc: 0xB0D88720, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_KOV21022: RomSetDef = RomSetDef { name: "kov21022", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "v102_u18.u18", offset: 0x100000, size: 0x400000, crc: 0xA2489C37, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "kov2_v100_hongkong.asic", offset: 0x0, size: 0x4000, crc: 0xE0D7679F, bios: 0xFF },
        ] },
        RegionDef { name: "user1", size: 0x400000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "v102_u19.u19", offset: 0x0, size: 0x200000, crc: 0x462E2980, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t1200.u27", offset: 0x180000, size: 0x800000, crc: 0xD7E26609, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x4000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a1200.u1", offset: 0x0, size: 0x800000, crc: 0xCEEB81D8, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1201.u4", offset: 0x800000, size: 0x800000, crc: 0x21063CA7, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1202.u6", offset: 0x1000000, size: 0x800000, crc: 0x4BB92FAE, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1203.u8", offset: 0x1800000, size: 0x800000, crc: 0xE73CB627, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1204.u10", offset: 0x2000000, size: 0x200000, crc: 0x14B4B5BB, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b1200.u5", offset: 0x0, size: 0x800000, crc: 0xBED7D994, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b1201.u7", offset: 0x800000, size: 0x800000, crc: 0xF251EB57, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m1200.u3", offset: 0x800000, size: 0x800000, crc: 0xB0D88720, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_KOV2102: RomSetDef = RomSetDef { name: "kov2102", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "v102_u18.u18", offset: 0x100000, size: 0x400000, crc: 0xA2489C37, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "kov2_v100_hongkong.asic", offset: 0x0, size: 0x4000, crc: 0xE0D7679F, bios: 0xFF },
        ] },
        RegionDef { name: "user1", size: 0x400000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "v101_u19.u19", offset: 0x0, size: 0x200000, crc: 0x8C35F2FE, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t1200.u27", offset: 0x180000, size: 0x800000, crc: 0xD7E26609, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x4000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a1200.u1", offset: 0x0, size: 0x800000, crc: 0xCEEB81D8, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1201.u4", offset: 0x800000, size: 0x800000, crc: 0x21063CA7, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1202.u6", offset: 0x1000000, size: 0x800000, crc: 0x4BB92FAE, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1203.u8", offset: 0x1800000, size: 0x800000, crc: 0xE73CB627, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1204.u10", offset: 0x2000000, size: 0x200000, crc: 0x14B4B5BB, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b1200.u5", offset: 0x0, size: 0x800000, crc: 0xBED7D994, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b1201.u7", offset: 0x800000, size: 0x800000, crc: 0xF251EB57, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m1200.u3", offset: 0x800000, size: 0x800000, crc: 0xB0D88720, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_KOV2101: RomSetDef = RomSetDef { name: "kov2101", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "v101_u18.u18", offset: 0x100000, size: 0x400000, crc: 0xC9926F35, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "kov2_v100_hongkong.asic", offset: 0x0, size: 0x4000, crc: 0xE0D7679F, bios: 0xFF },
        ] },
        RegionDef { name: "user1", size: 0x400000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "v101_u19.u19", offset: 0x0, size: 0x200000, crc: 0x8C35F2FE, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t1200.u27", offset: 0x180000, size: 0x800000, crc: 0xD7E26609, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x4000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a1200.u1", offset: 0x0, size: 0x800000, crc: 0xCEEB81D8, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1201.u4", offset: 0x800000, size: 0x800000, crc: 0x21063CA7, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1202.u6", offset: 0x1000000, size: 0x800000, crc: 0x4BB92FAE, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1203.u8", offset: 0x1800000, size: 0x800000, crc: 0xE73CB627, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1204.u10", offset: 0x2000000, size: 0x200000, crc: 0x14B4B5BB, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b1200.u5", offset: 0x0, size: 0x800000, crc: 0xBED7D994, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b1201.u7", offset: 0x800000, size: 0x800000, crc: 0xF251EB57, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m1200.u3", offset: 0x800000, size: 0x800000, crc: 0xB0D88720, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_KOV2100: RomSetDef = RomSetDef { name: "kov2100", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "v100_u18.u18", offset: 0x100000, size: 0x400000, crc: 0x86205879, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "kov2_v100_hongkong.asic", offset: 0x0, size: 0x4000, crc: 0xE0D7679F, bios: 0xFF },
        ] },
        RegionDef { name: "user1", size: 0x400000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "v100_u19.u19", offset: 0x0, size: 0x200000, crc: 0xEDD59922, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t1200.u27", offset: 0x180000, size: 0x800000, crc: 0xD7E26609, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x4000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a1200.u1", offset: 0x0, size: 0x800000, crc: 0xCEEB81D8, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1201.u4", offset: 0x800000, size: 0x800000, crc: 0x21063CA7, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1202.u6", offset: 0x1000000, size: 0x800000, crc: 0x4BB92FAE, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1203.u8", offset: 0x1800000, size: 0x800000, crc: 0xE73CB627, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1204.u10", offset: 0x2000000, size: 0x200000, crc: 0x14B4B5BB, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b1200.u5", offset: 0x0, size: 0x800000, crc: 0xBED7D994, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b1201.u7", offset: 0x800000, size: 0x800000, crc: 0xF251EB57, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m1200.u3", offset: 0x800000, size: 0x800000, crc: 0xB0D88720, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_KOV2P: RomSetDef = RomSetDef { name: "kov2p", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "v205_32m.u8", offset: 0x100000, size: 0x400000, crc: 0x3A2CC0DE, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "kov2p_igs027a_china.bin", offset: 0x0, size: 0x4000, crc: 0x19A0BD95, bios: 0xFF },
        ] },
        RegionDef { name: "user1", size: 0x400000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "v200_16m.u23", offset: 0x0, size: 0x200000, crc: 0x16A0C11F, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t1200.u21", offset: 0x180000, size: 0x800000, crc: 0xD7E26609, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x4000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a1200.u1", offset: 0x0, size: 0x800000, crc: 0xCEEB81D8, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1201.u4", offset: 0x800000, size: 0x800000, crc: 0x21063CA7, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1202.u6", offset: 0x1000000, size: 0x800000, crc: 0x4BB92FAE, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1203.u8", offset: 0x1800000, size: 0x800000, crc: 0xE73CB627, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1204.u10", offset: 0x2000000, size: 0x200000, crc: 0x14B4B5BB, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b1200.u5", offset: 0x0, size: 0x800000, crc: 0xBED7D994, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b1201.u7", offset: 0x800000, size: 0x800000, crc: 0xF251EB57, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m1200.u3", offset: 0x800000, size: 0x800000, crc: 0xB0D88720, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_KOV2P204: RomSetDef = RomSetDef { name: "kov2p204", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "v204_32m.u8", offset: 0x100000, size: 0x400000, crc: 0x583E0650, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "kov2p_igs027a_china.bin", offset: 0x0, size: 0x4000, crc: 0x19A0BD95, bios: 0xFF },
        ] },
        RegionDef { name: "user1", size: 0x400000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "v200_16m.u23", offset: 0x0, size: 0x200000, crc: 0x16A0C11F, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t1200.u21", offset: 0x180000, size: 0x800000, crc: 0xD7E26609, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x4000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a1200.u1", offset: 0x0, size: 0x800000, crc: 0xCEEB81D8, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1201.u4", offset: 0x800000, size: 0x800000, crc: 0x21063CA7, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1202.u6", offset: 0x1000000, size: 0x800000, crc: 0x4BB92FAE, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1203.u8", offset: 0x1800000, size: 0x800000, crc: 0xE73CB627, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1204.u10", offset: 0x2000000, size: 0x200000, crc: 0x14B4B5BB, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b1200.u5", offset: 0x0, size: 0x800000, crc: 0xBED7D994, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b1201.u7", offset: 0x800000, size: 0x800000, crc: 0xF251EB57, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m1200.u3", offset: 0x800000, size: 0x800000, crc: 0xB0D88720, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_KOV2P203: RomSetDef = RomSetDef { name: "kov2p203", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "v203_32m.u8", offset: 0x100000, size: 0x400000, crc: 0x11416886, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "kov2p_igs027a_china.bin", offset: 0x0, size: 0x4000, crc: 0x19A0BD95, bios: 0xFF },
        ] },
        RegionDef { name: "user1", size: 0x400000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "v200_16m.u23", offset: 0x0, size: 0x200000, crc: 0x16A0C11F, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t1200.u21", offset: 0x180000, size: 0x800000, crc: 0xD7E26609, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x4000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a1200.u1", offset: 0x0, size: 0x800000, crc: 0xCEEB81D8, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1201.u4", offset: 0x800000, size: 0x800000, crc: 0x21063CA7, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1202.u6", offset: 0x1000000, size: 0x800000, crc: 0x4BB92FAE, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1203.u8", offset: 0x1800000, size: 0x800000, crc: 0xE73CB627, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1204.u10", offset: 0x2000000, size: 0x200000, crc: 0x14B4B5BB, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b1200.u5", offset: 0x0, size: 0x800000, crc: 0xBED7D994, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b1201.u7", offset: 0x800000, size: 0x800000, crc: 0xF251EB57, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m1200.u3", offset: 0x800000, size: 0x800000, crc: 0xB0D88720, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_KOV2P202: RomSetDef = RomSetDef { name: "kov2p202", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "v202_32m.u8", offset: 0x100000, size: 0x400000, crc: 0xE9B5AA0C, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "kov2p_igs027a_china.bin", offset: 0x0, size: 0x4000, crc: 0x19A0BD95, bios: 0xFF },
        ] },
        RegionDef { name: "user1", size: 0x400000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "v200_16m.u23", offset: 0x0, size: 0x200000, crc: 0x16A0C11F, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t1200.u21", offset: 0x180000, size: 0x800000, crc: 0xD7E26609, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x4000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a1200.u1", offset: 0x0, size: 0x800000, crc: 0xCEEB81D8, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1201.u4", offset: 0x800000, size: 0x800000, crc: 0x21063CA7, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1202.u6", offset: 0x1000000, size: 0x800000, crc: 0x4BB92FAE, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1203.u8", offset: 0x1800000, size: 0x800000, crc: 0xE73CB627, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1204.u10", offset: 0x2000000, size: 0x200000, crc: 0x14B4B5BB, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b1200.u5", offset: 0x0, size: 0x800000, crc: 0xBED7D994, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b1201.u7", offset: 0x800000, size: 0x800000, crc: 0xF251EB57, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m1200.u3", offset: 0x800000, size: 0x800000, crc: 0xB0D88720, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_KOV2P200: RomSetDef = RomSetDef { name: "kov2p200", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "v200_32m.u8", offset: 0x100000, size: 0x400000, crc: 0x9A09FD61, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "kov2p_igs027a_china.bin", offset: 0x0, size: 0x4000, crc: 0x19A0BD95, bios: 0xFF },
        ] },
        RegionDef { name: "user1", size: 0x400000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "v200_16m.u23", offset: 0x0, size: 0x200000, crc: 0x16A0C11F, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t1200.u21", offset: 0x180000, size: 0x800000, crc: 0xD7E26609, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x4000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a1200.u1", offset: 0x0, size: 0x800000, crc: 0xCEEB81D8, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1201.u4", offset: 0x800000, size: 0x800000, crc: 0x21063CA7, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1202.u6", offset: 0x1000000, size: 0x800000, crc: 0x4BB92FAE, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1203.u8", offset: 0x1800000, size: 0x800000, crc: 0xE73CB627, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1204.u10", offset: 0x2000000, size: 0x200000, crc: 0x14B4B5BB, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b1200.u5", offset: 0x0, size: 0x800000, crc: 0xBED7D994, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b1201.u7", offset: 0x800000, size: 0x800000, crc: 0xF251EB57, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m1200.u3", offset: 0x800000, size: 0x800000, crc: 0xB0D88720, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_DDP2: RomSetDef = RomSetDef { name: "ddp2", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "v102.u8", offset: 0x100000, size: 0x200000, crc: 0x5A9EA040, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "ddp2_igs027a_world.bin", offset: 0x0, size: 0x4000, crc: 0x3654E20B, bios: 0xFF },
        ] },
        RegionDef { name: "user1", size: 0x400000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "v100_210.u23", offset: 0x0, size: 0x20000, crc: 0x06C3DD29, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t1300.u21", offset: 0x180000, size: 0x800000, crc: 0xE748F0CB, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a1300.u1", offset: 0x0, size: 0x800000, crc: 0xFC87A405, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1301.u2", offset: 0x800000, size: 0x800000, crc: 0x0C8520DA, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b1300.u7", offset: 0x0, size: 0x800000, crc: 0xEF646604, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m1300.u5", offset: 0x400000, size: 0x400000, crc: 0x82D4015D, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_DDP2101: RomSetDef = RomSetDef { name: "ddp2101", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "v101_16m.u8", offset: 0x100000, size: 0x200000, crc: 0x5E5786FD, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "ddp2_igs027a_world.bin", offset: 0x0, size: 0x4000, crc: 0x3654E20B, bios: 0xFF },
        ] },
        RegionDef { name: "user1", size: 0x400000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "v100_210.u23", offset: 0x0, size: 0x20000, crc: 0x06C3DD29, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t1300.u21", offset: 0x180000, size: 0x800000, crc: 0xE748F0CB, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a1300.u1", offset: 0x0, size: 0x800000, crc: 0xFC87A405, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1301.u2", offset: 0x800000, size: 0x800000, crc: 0x0C8520DA, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b1300.u7", offset: 0x0, size: 0x800000, crc: 0xEF646604, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m1300.u5", offset: 0x400000, size: 0x400000, crc: 0x82D4015D, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_DDP2100: RomSetDef = RomSetDef { name: "ddp2100", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "v100_u8.u8", offset: 0x100000, size: 0x200000, crc: 0x0C8AA8EA, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "ddp2_igs027a_world.bin", offset: 0x0, size: 0x4000, crc: 0x3654E20B, bios: 0xFF },
        ] },
        RegionDef { name: "user1", size: 0x400000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "v100_210.u23", offset: 0x0, size: 0x20000, crc: 0x06C3DD29, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t1300.u21", offset: 0x180000, size: 0x800000, crc: 0xE748F0CB, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a1300.u1", offset: 0x0, size: 0x800000, crc: 0xFC87A405, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1301.u2", offset: 0x800000, size: 0x800000, crc: 0x0C8520DA, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b1300.u7", offset: 0x0, size: 0x800000, crc: 0xEF646604, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m1300.u5", offset: 0x400000, size: 0x400000, crc: 0x82D4015D, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_DDP2HK: RomSetDef = RomSetDef { name: "ddp2hk", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "v102.u8", offset: 0x100000, size: 0x200000, crc: 0x5A9EA040, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "ddp2_igs027a_hong_kong.bin", offset: 0x0, size: 0x4000, crc: 0xA7D1CACE, bios: 0xFF },
        ] },
        RegionDef { name: "user1", size: 0x400000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "v100_210.u23", offset: 0x0, size: 0x20000, crc: 0x06C3DD29, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t1300.u21", offset: 0x180000, size: 0x800000, crc: 0xE748F0CB, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a1300.u1", offset: 0x0, size: 0x800000, crc: 0xFC87A405, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1301.u2", offset: 0x800000, size: 0x800000, crc: 0x0C8520DA, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b1300.u7", offset: 0x0, size: 0x800000, crc: 0xEF646604, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m1300.u5", offset: 0x400000, size: 0x400000, crc: 0x82D4015D, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_DDP2101HK: RomSetDef = RomSetDef { name: "ddp2101hk", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "v101_16m.u8", offset: 0x100000, size: 0x200000, crc: 0x5E5786FD, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "ddp2_igs027a_hong_kong.bin", offset: 0x0, size: 0x4000, crc: 0xA7D1CACE, bios: 0xFF },
        ] },
        RegionDef { name: "user1", size: 0x400000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "v100_210.u23", offset: 0x0, size: 0x20000, crc: 0x06C3DD29, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t1300.u21", offset: 0x180000, size: 0x800000, crc: 0xE748F0CB, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a1300.u1", offset: 0x0, size: 0x800000, crc: 0xFC87A405, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1301.u2", offset: 0x800000, size: 0x800000, crc: 0x0C8520DA, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b1300.u7", offset: 0x0, size: 0x800000, crc: 0xEF646604, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m1300.u5", offset: 0x400000, size: 0x400000, crc: 0x82D4015D, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_DDP2100HK: RomSetDef = RomSetDef { name: "ddp2100hk", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "v100_u8.u8", offset: 0x100000, size: 0x200000, crc: 0x0C8AA8EA, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "ddp2_igs027a_hong_kong.bin", offset: 0x0, size: 0x4000, crc: 0xA7D1CACE, bios: 0xFF },
        ] },
        RegionDef { name: "user1", size: 0x400000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "v100_210.u23", offset: 0x0, size: 0x20000, crc: 0x06C3DD29, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t1300.u21", offset: 0x180000, size: 0x800000, crc: 0xE748F0CB, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a1300.u1", offset: 0x0, size: 0x800000, crc: 0xFC87A405, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1301.u2", offset: 0x800000, size: 0x800000, crc: 0x0C8520DA, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b1300.u7", offset: 0x0, size: 0x800000, crc: 0xEF646604, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m1300.u5", offset: 0x400000, size: 0x400000, crc: 0x82D4015D, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_DDP2K: RomSetDef = RomSetDef { name: "ddp2k", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "v102.u8", offset: 0x100000, size: 0x200000, crc: 0x5A9EA040, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "ddp2_igs027a_korea.bin", offset: 0x0, size: 0x4000, crc: 0xE5A81C17, bios: 0xFF },
        ] },
        RegionDef { name: "user1", size: 0x400000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "v100_210.u23", offset: 0x0, size: 0x20000, crc: 0x06C3DD29, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t1300.u21", offset: 0x180000, size: 0x800000, crc: 0xE748F0CB, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a1300.u1", offset: 0x0, size: 0x800000, crc: 0xFC87A405, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1301.u2", offset: 0x800000, size: 0x800000, crc: 0x0C8520DA, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b1300.u7", offset: 0x0, size: 0x800000, crc: 0xEF646604, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m1300.u5", offset: 0x400000, size: 0x400000, crc: 0x82D4015D, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_DDP2101K: RomSetDef = RomSetDef { name: "ddp2101k", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "v101_16m.u8", offset: 0x100000, size: 0x200000, crc: 0x5E5786FD, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "ddp2_igs027a_korea.bin", offset: 0x0, size: 0x4000, crc: 0xE5A81C17, bios: 0xFF },
        ] },
        RegionDef { name: "user1", size: 0x400000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "v100_210.u23", offset: 0x0, size: 0x20000, crc: 0x06C3DD29, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t1300.u21", offset: 0x180000, size: 0x800000, crc: 0xE748F0CB, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a1300.u1", offset: 0x0, size: 0x800000, crc: 0xFC87A405, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1301.u2", offset: 0x800000, size: 0x800000, crc: 0x0C8520DA, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b1300.u7", offset: 0x0, size: 0x800000, crc: 0xEF646604, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m1300.u5", offset: 0x400000, size: 0x400000, crc: 0x82D4015D, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_DDP2100K: RomSetDef = RomSetDef { name: "ddp2100k", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "v100_u8.u8", offset: 0x100000, size: 0x200000, crc: 0x0C8AA8EA, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "ddp2_igs027a_korea.bin", offset: 0x0, size: 0x4000, crc: 0xE5A81C17, bios: 0xFF },
        ] },
        RegionDef { name: "user1", size: 0x400000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "v100_210.u23", offset: 0x0, size: 0x20000, crc: 0x06C3DD29, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t1300.u21", offset: 0x180000, size: 0x800000, crc: 0xE748F0CB, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a1300.u1", offset: 0x0, size: 0x800000, crc: 0xFC87A405, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1301.u2", offset: 0x800000, size: 0x800000, crc: 0x0C8520DA, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b1300.u7", offset: 0x0, size: 0x800000, crc: 0xEF646604, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m1300.u5", offset: 0x400000, size: 0x400000, crc: 0x82D4015D, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_DDP2J: RomSetDef = RomSetDef { name: "ddp2j", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "v102.u8", offset: 0x100000, size: 0x200000, crc: 0x5A9EA040, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "ddp2_igs027a_japan.bin", offset: 0x0, size: 0x4000, crc: 0x742D34D2, bios: 0xFF },
        ] },
        RegionDef { name: "user1", size: 0x400000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "v100_210.u23", offset: 0x0, size: 0x20000, crc: 0x06C3DD29, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t1300.u21", offset: 0x180000, size: 0x800000, crc: 0xE748F0CB, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a1300.u1", offset: 0x0, size: 0x800000, crc: 0xFC87A405, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1301.u2", offset: 0x800000, size: 0x800000, crc: 0x0C8520DA, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b1300.u7", offset: 0x0, size: 0x800000, crc: 0xEF646604, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m1300.u5", offset: 0x400000, size: 0x400000, crc: 0x82D4015D, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_DDP2101J: RomSetDef = RomSetDef { name: "ddp2101j", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "v101_16m.u8", offset: 0x100000, size: 0x200000, crc: 0x5E5786FD, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "ddp2_igs027a_japan.bin", offset: 0x0, size: 0x4000, crc: 0x742D34D2, bios: 0xFF },
        ] },
        RegionDef { name: "user1", size: 0x400000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "v100_210.u23", offset: 0x0, size: 0x20000, crc: 0x06C3DD29, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t1300.u21", offset: 0x180000, size: 0x800000, crc: 0xE748F0CB, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a1300.u1", offset: 0x0, size: 0x800000, crc: 0xFC87A405, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1301.u2", offset: 0x800000, size: 0x800000, crc: 0x0C8520DA, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b1300.u7", offset: 0x0, size: 0x800000, crc: 0xEF646604, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m1300.u5", offset: 0x400000, size: 0x400000, crc: 0x82D4015D, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_DDP2100J: RomSetDef = RomSetDef { name: "ddp2100j", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "v100_u8.u8", offset: 0x100000, size: 0x200000, crc: 0x0C8AA8EA, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "ddp2_igs027a_japan.bin", offset: 0x0, size: 0x4000, crc: 0x742D34D2, bios: 0xFF },
        ] },
        RegionDef { name: "user1", size: 0x400000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "v100_210.u23", offset: 0x0, size: 0x20000, crc: 0x06C3DD29, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t1300.u21", offset: 0x180000, size: 0x800000, crc: 0xE748F0CB, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a1300.u1", offset: 0x0, size: 0x800000, crc: 0xFC87A405, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1301.u2", offset: 0x800000, size: 0x800000, crc: 0x0C8520DA, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b1300.u7", offset: 0x0, size: 0x800000, crc: 0xEF646604, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m1300.u5", offset: 0x400000, size: 0x400000, crc: 0x82D4015D, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_DDP2T: RomSetDef = RomSetDef { name: "ddp2t", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "v102.u8", offset: 0x100000, size: 0x200000, crc: 0x5A9EA040, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "ddp2_igs027a_taiwan.bin", offset: 0x0, size: 0x4000, crc: 0x1DD34BDC, bios: 0xFF },
        ] },
        RegionDef { name: "user1", size: 0x400000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "v100_210.u23", offset: 0x0, size: 0x20000, crc: 0x06C3DD29, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t1300.u21", offset: 0x180000, size: 0x800000, crc: 0xE748F0CB, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a1300.u1", offset: 0x0, size: 0x800000, crc: 0xFC87A405, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1301.u2", offset: 0x800000, size: 0x800000, crc: 0x0C8520DA, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b1300.u7", offset: 0x0, size: 0x800000, crc: 0xEF646604, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m1300.u5", offset: 0x400000, size: 0x400000, crc: 0x82D4015D, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_DDP2101T: RomSetDef = RomSetDef { name: "ddp2101t", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "v101_16m.u8", offset: 0x100000, size: 0x200000, crc: 0x5E5786FD, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "ddp2_igs027a_taiwan.bin", offset: 0x0, size: 0x4000, crc: 0x1DD34BDC, bios: 0xFF },
        ] },
        RegionDef { name: "user1", size: 0x400000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "v100_210.u23", offset: 0x0, size: 0x20000, crc: 0x06C3DD29, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t1300.u21", offset: 0x180000, size: 0x800000, crc: 0xE748F0CB, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a1300.u1", offset: 0x0, size: 0x800000, crc: 0xFC87A405, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1301.u2", offset: 0x800000, size: 0x800000, crc: 0x0C8520DA, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b1300.u7", offset: 0x0, size: 0x800000, crc: 0xEF646604, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m1300.u5", offset: 0x400000, size: 0x400000, crc: 0x82D4015D, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_DDP2100T: RomSetDef = RomSetDef { name: "ddp2100t", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "v100_u8.u8", offset: 0x100000, size: 0x200000, crc: 0x0C8AA8EA, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "ddp2_igs027a_taiwan.bin", offset: 0x0, size: 0x4000, crc: 0x1DD34BDC, bios: 0xFF },
        ] },
        RegionDef { name: "user1", size: 0x400000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "v100_210.u23", offset: 0x0, size: 0x20000, crc: 0x06C3DD29, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t1300.u21", offset: 0x180000, size: 0x800000, crc: 0xE748F0CB, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a1300.u1", offset: 0x0, size: 0x800000, crc: 0xFC87A405, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1301.u2", offset: 0x800000, size: 0x800000, crc: 0x0C8520DA, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b1300.u7", offset: 0x0, size: 0x800000, crc: 0xEF646604, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m1300.u5", offset: 0x400000, size: 0x400000, crc: 0x82D4015D, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_DDP2C: RomSetDef = RomSetDef { name: "ddp2c", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "v102.u8", offset: 0x100000, size: 0x200000, crc: 0x5A9EA040, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "ddp2_igs027a_china.bin", offset: 0x0, size: 0x4000, crc: 0x8C566319, bios: 0xFF },
        ] },
        RegionDef { name: "user1", size: 0x400000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "v100_210.u23", offset: 0x0, size: 0x20000, crc: 0x06C3DD29, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t1300.u21", offset: 0x180000, size: 0x800000, crc: 0xE748F0CB, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a1300.u1", offset: 0x0, size: 0x800000, crc: 0xFC87A405, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1301.u2", offset: 0x800000, size: 0x800000, crc: 0x0C8520DA, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b1300.u7", offset: 0x0, size: 0x800000, crc: 0xEF646604, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m1300.u5", offset: 0x400000, size: 0x400000, crc: 0x82D4015D, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_DDP2101C: RomSetDef = RomSetDef { name: "ddp2101c", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "v101_16m.u8", offset: 0x100000, size: 0x200000, crc: 0x5E5786FD, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "ddp2_igs027a_china.bin", offset: 0x0, size: 0x4000, crc: 0x8C566319, bios: 0xFF },
        ] },
        RegionDef { name: "user1", size: 0x400000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "v100_210.u23", offset: 0x0, size: 0x20000, crc: 0x06C3DD29, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t1300.u21", offset: 0x180000, size: 0x800000, crc: 0xE748F0CB, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a1300.u1", offset: 0x0, size: 0x800000, crc: 0xFC87A405, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1301.u2", offset: 0x800000, size: 0x800000, crc: 0x0C8520DA, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b1300.u7", offset: 0x0, size: 0x800000, crc: 0xEF646604, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m1300.u5", offset: 0x400000, size: 0x400000, crc: 0x82D4015D, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_DDP2100C: RomSetDef = RomSetDef { name: "ddp2100c", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "v100_u8.u8", offset: 0x100000, size: 0x200000, crc: 0x0C8AA8EA, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "ddp2_igs027a_china.bin", offset: 0x0, size: 0x4000, crc: 0x8C566319, bios: 0xFF },
        ] },
        RegionDef { name: "user1", size: 0x400000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "v100_210.u23", offset: 0x0, size: 0x20000, crc: 0x06C3DD29, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t1300.u21", offset: 0x180000, size: 0x800000, crc: 0xE748F0CB, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a1300.u1", offset: 0x0, size: 0x800000, crc: 0xFC87A405, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1301.u2", offset: 0x800000, size: 0x800000, crc: 0x0C8520DA, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b1300.u7", offset: 0x0, size: 0x800000, crc: 0xEF646604, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m1300.u5", offset: 0x400000, size: 0x400000, crc: 0x82D4015D, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_DW2001: RomSetDef = RomSetDef { name: "dw2001", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "dw2001_u22.u22", offset: 0x100000, size: 0x80000, crc: 0x5CABED92, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0xff, ops: &[
            Op::Load { kind: Load::Byte, file: "dw2001_igs027a_japan.bin", offset: 0x0, size: 0x4000, crc: 0x3A79159B, bios: 0xFF },
        ] },
        RegionDef { name: "user1", size: 0x4000000, fill: 0xff, ops: &[
            Op::Load { kind: Load::Byte, file: "dw2001_u12.u12", offset: 0x0, size: 0x80000, crc: 0x973DB1AB, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0x500000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "dw2001_u11.u11", offset: 0x180000, size: 0x200000, crc: 0xB27CF093, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x400000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "dw2001_u2.u2", offset: 0x0, size: 0x200000, crc: 0xD11C733C, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "dw2001_u3.u3", offset: 0x200000, size: 0x200000, crc: 0x1435AEF2, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x200000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "dw2001_u9.u9", offset: 0x0, size: 0x200000, crc: 0xCCBCA572, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "dw2001_u7.u7", offset: 0x200000, size: 0x200000, crc: 0x4EA62F21, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_DWPC: RomSetDef = RomSetDef { name: "dwpc", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "dwpc_v110cn_u22.u22", offset: 0x100000, size: 0x80000, crc: 0x64F22362, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0xff, ops: &[
            Op::Load { kind: Load::Byte, file: "dw2001_igs027a_japan.bin", offset: 0x0, size: 0x4000, crc: 0x3A79159B, bios: 0xFF },
        ] },
        RegionDef { name: "user1", size: 0x4000000, fill: 0xff, ops: &[
            Op::Load { kind: Load::Byte, file: "dwpc_v110cn_u12.u12", offset: 0x0, size: 0x80000, crc: 0x5BB1EE6A, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "dwpc_v110cn_u11.u11", offset: 0x180000, size: 0x400000, crc: 0xDB219CB8, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x400000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "dwpc_v101xx_u2.u2", offset: 0x0, size: 0x200000, crc: 0x48B2F407, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "dwpc_v101xx_u3.u3", offset: 0x200000, size: 0x200000, crc: 0x3BB45A97, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x200000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "dwpc_v101xx_u9.u9", offset: 0x0, size: 0x200000, crc: 0x481B89B1, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "dwpc_v101xx_u7.u7", offset: 0x200000, size: 0x200000, crc: 0x5CF9BADA, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_DWPC101J: RomSetDef = RomSetDef { name: "dwpc101j", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "dwpc_v101jp_u22.u22", offset: 0x100000, size: 0x80000, crc: 0xB93027C0, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0xff, ops: &[
            Op::Load { kind: Load::Byte, file: "dw2001_igs027a_japan.bin", offset: 0x0, size: 0x4000, crc: 0x3A79159B, bios: 0xFF },
        ] },
        RegionDef { name: "user1", size: 0x4000000, fill: 0xff, ops: &[
            Op::Load { kind: Load::Byte, file: "dwpc_v100jp_u12.u12", offset: 0x0, size: 0x80000, crc: 0x0D112126, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "dwpc_v100jp_u11.u11", offset: 0x180000, size: 0x400000, crc: 0xC29D8831, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x400000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "dwpc_v100jp_u2.u2", offset: 0x0, size: 0x200000, crc: 0xE7115763, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "dwpc_v100jp_u3.u3", offset: 0x200000, size: 0x200000, crc: 0x49C184A4, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x200000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "dwpc_v100jp_u9.u9", offset: 0x0, size: 0x200000, crc: 0x412B9913, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "dwpc_v100jp_u7.u7", offset: 0x200000, size: 0x200000, crc: 0x5CF9BADA, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_PUZZLI2: RomSetDef = RomSetDef { name: "puzzli2", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "v100_u5.u5", offset: 0x100000, size: 0x200000, crc: 0x1ABB4595, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0xff, ops: &[
            Op::NoDump { file: "puzzli2_igs027a.bin" },
        ] },
        RegionDef { name: "igs023", size: 0x500000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t0900.u9", offset: 0x180000, size: 0x200000, crc: 0x70615611, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x400000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a0900.u3", offset: 0x0, size: 0x400000, crc: 0x14911251, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x200000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b0900.u4", offset: 0x0, size: 0x200000, crc: 0x6F0638B6, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m0900.u2", offset: 0x400000, size: 0x400000, crc: 0x9EA7AF2E, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_PUZZLI2S: RomSetDef = RomSetDef { name: "puzzli2s", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Byte16, file: "2sp_v200.u3", offset: 0x100000, size: 0x80000, crc: 0x2A5BA8A6, bios: 0xFF },
            Op::Load { kind: Load::Byte16, file: "2sp_v200.u4", offset: 0x100001, size: 0x80000, crc: 0xFA5C86C1, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0xff, ops: &[
            Op::NoDump { file: "puzzli2_igs027a.bin" },
        ] },
        RegionDef { name: "igs023", size: 0x500000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t0900.u9", offset: 0x180000, size: 0x200000, crc: 0x70615611, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x400000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a0900.u3", offset: 0x0, size: 0x400000, crc: 0x14911251, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x200000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b0900.u4", offset: 0x0, size: 0x200000, crc: 0x6F0638B6, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m0900.u2", offset: 0x400000, size: 0x400000, crc: 0x9EA7AF2E, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_MARTMAST: RomSetDef = RomSetDef { name: "martmast", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "v104_32m.u9", offset: 0x100000, size: 0x400000, crc: 0xCFD9DFF4, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "martial_masters_v102_usa.asic", offset: 0x0, size: 0x4000, crc: 0xA6C0828C, bios: 0xFF },
        ] },
        RegionDef { name: "user1", size: 0x400000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "v102_16m.u10", offset: 0x0, size: 0x200000, crc: 0x18B745E6, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t1000.u3", offset: 0x180000, size: 0x800000, crc: 0xBBF879B5, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x4000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a1000.u3", offset: 0x0, size: 0x800000, crc: 0x43577AC8, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1001.u4", offset: 0x800000, size: 0x800000, crc: 0xFE7A476F, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1002.u6", offset: 0x1000000, size: 0x800000, crc: 0x62E33D38, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1003.u8", offset: 0x1800000, size: 0x800000, crc: 0xB2C4945A, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1004.u10", offset: 0x2000000, size: 0x400000, crc: 0x9FD3F5FD, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b1000.u9", offset: 0x0, size: 0x800000, crc: 0xC5961F6F, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b1001.u11", offset: 0x800000, size: 0x800000, crc: 0x0B7E1C06, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m1000.u5", offset: 0x400000, size: 0x800000, crc: 0xED407AE8, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m1001.u7", offset: 0xc00000, size: 0x400000, crc: 0x662D2D48, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_MARTMAST104C: RomSetDef = RomSetDef { name: "martmast104c", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "v104_32m.u9", offset: 0x100000, size: 0x400000, crc: 0xCFD9DFF4, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "martial_masters_v101_cn.asic", offset: 0x0, size: 0x4000, crc: 0xB3E25B7D, bios: 0xFF },
        ] },
        RegionDef { name: "user1", size: 0x400000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "v102_16m.u10", offset: 0x0, size: 0x200000, crc: 0x18B745E6, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t1000.u3", offset: 0x180000, size: 0x800000, crc: 0xBBF879B5, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x4000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a1000.u3", offset: 0x0, size: 0x800000, crc: 0x43577AC8, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1001.u4", offset: 0x800000, size: 0x800000, crc: 0xFE7A476F, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1002.u6", offset: 0x1000000, size: 0x800000, crc: 0x62E33D38, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1003.u8", offset: 0x1800000, size: 0x800000, crc: 0xB2C4945A, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1004.u10", offset: 0x2000000, size: 0x400000, crc: 0x9FD3F5FD, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b1000.u9", offset: 0x0, size: 0x800000, crc: 0xC5961F6F, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b1001.u11", offset: 0x800000, size: 0x800000, crc: 0x0B7E1C06, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m1000.u5", offset: 0x400000, size: 0x800000, crc: 0xED407AE8, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m1001.u7", offset: 0xc00000, size: 0x400000, crc: 0x662D2D48, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_MARTMAST103C: RomSetDef = RomSetDef { name: "martmast103c", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "v103_32m.u9", offset: 0x100000, size: 0x400000, crc: 0xDF5FFBE9, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "martial_masters_v101_cn.asic", offset: 0x0, size: 0x4000, crc: 0xB3E25B7D, bios: 0xFF },
        ] },
        RegionDef { name: "user1", size: 0x400000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "v102_16m.u10", offset: 0x0, size: 0x200000, crc: 0x18B745E6, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t1000.u3", offset: 0x180000, size: 0x800000, crc: 0xBBF879B5, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x4000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a1000.u3", offset: 0x0, size: 0x800000, crc: 0x43577AC8, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1001.u4", offset: 0x800000, size: 0x800000, crc: 0xFE7A476F, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1002.u6", offset: 0x1000000, size: 0x800000, crc: 0x62E33D38, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1003.u8", offset: 0x1800000, size: 0x800000, crc: 0xB2C4945A, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1004.u10", offset: 0x2000000, size: 0x400000, crc: 0x9FD3F5FD, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b1000.u9", offset: 0x0, size: 0x800000, crc: 0xC5961F6F, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b1001.u11", offset: 0x800000, size: 0x800000, crc: 0x0B7E1C06, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m1000.u5", offset: 0x400000, size: 0x800000, crc: 0xED407AE8, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m1001.u7", offset: 0xc00000, size: 0x400000, crc: 0x662D2D48, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_MARTMAST102C: RomSetDef = RomSetDef { name: "martmast102c", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "mm_v102_u9.u9", offset: 0x100000, size: 0x400000, crc: 0xBB24B92A, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "martial_masters_v101_cn.asic", offset: 0x0, size: 0x4000, crc: 0xB3E25B7D, bios: 0xFF },
        ] },
        RegionDef { name: "user1", size: 0x400000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "mm_v101_u10.u10", offset: 0x0, size: 0x400000, crc: 0x41B9497C, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t1000.u3", offset: 0x180000, size: 0x800000, crc: 0xBBF879B5, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x4000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a1000.u3", offset: 0x0, size: 0x800000, crc: 0x43577AC8, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1001.u4", offset: 0x800000, size: 0x800000, crc: 0xFE7A476F, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1002.u6", offset: 0x1000000, size: 0x800000, crc: 0x62E33D38, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1003.u8", offset: 0x1800000, size: 0x800000, crc: 0xB2C4945A, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a1004.u10", offset: 0x2000000, size: 0x400000, crc: 0x9FD3F5FD, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b1000.u9", offset: 0x0, size: 0x800000, crc: 0xC5961F6F, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b1001.u11", offset: 0x800000, size: 0x800000, crc: 0x0B7E1C06, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m1000.u5", offset: 0x400000, size: 0x800000, crc: 0xED407AE8, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m1001.u7", offset: 0xc00000, size: 0x400000, crc: 0x662D2D48, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_DMNFRNT: RomSetDef = RomSetDef { name: "dmnfrnt", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "v105_16m.u5", offset: 0x100000, size: 0x200000, crc: 0xBDA083BD, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::NoDump { file: "dmnfrnt_igs027a.bin" },
        ] },
        RegionDef { name: "user1", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "v105_32m.u26", offset: 0x0, size: 0x400000, crc: 0xC798C2EF, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_t04501w064.u29", offset: 0x180000, size: 0x800000, crc: 0x900EAAAC, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "igs_a04501w064.u3", offset: 0x0, size: 0x800000, crc: 0x9741BEA6, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_a04502w064.u4", offset: 0x800000, size: 0x800000, crc: 0xE104F405, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_a04503w064.u6", offset: 0x1000000, size: 0x800000, crc: 0xBFD5CFE3, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "igs_b04501w064.u9", offset: 0x0, size: 0x800000, crc: 0x29320B7D, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_b04502w016.u11", offset: 0x800000, size: 0x200000, crc: 0x578C00E9, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_w04501b064.u5", offset: 0x400000, size: 0x800000, crc: 0x3AB58137, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_DMNFRNT103: RomSetDef = RomSetDef { name: "dmnfrnt103", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "v103_16m.u5", offset: 0x100000, size: 0x200000, crc: 0x2DDAFB3D, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::NoDump { file: "dmnfrnt_igs027a.bin" },
        ] },
        RegionDef { name: "user1", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "v103_32m.u26", offset: 0x0, size: 0x400000, crc: 0xE78383A3, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_t04501w064.u29", offset: 0x180000, size: 0x800000, crc: 0x900EAAAC, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "igs_a04501w064.u3", offset: 0x0, size: 0x800000, crc: 0x9741BEA6, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_a04502w064.u4", offset: 0x800000, size: 0x800000, crc: 0xE104F405, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_a04503w064.u6", offset: 0x1000000, size: 0x800000, crc: 0xBFD5CFE3, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "igs_b04501w064.u9", offset: 0x0, size: 0x800000, crc: 0x29320B7D, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_b04502w016.u11", offset: 0x800000, size: 0x200000, crc: 0x578C00E9, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_w04501b064.u5", offset: 0x400000, size: 0x800000, crc: 0x3AB58137, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_DMNFRNT102: RomSetDef = RomSetDef { name: "dmnfrnt102", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "v102_16m.u5", offset: 0x100000, size: 0x200000, crc: 0x3D4D481A, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::NoDump { file: "dmnfrnt_igs027a.bin" },
        ] },
        RegionDef { name: "user1", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "v101_32m.u26", offset: 0x0, size: 0x400000, crc: 0x93965281, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_t04501w064.u29", offset: 0x180000, size: 0x800000, crc: 0x900EAAAC, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "igs_a04501w064.u3", offset: 0x0, size: 0x800000, crc: 0x9741BEA6, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_a04502w064.u4", offset: 0x800000, size: 0x800000, crc: 0xE104F405, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_a04503w064.u6", offset: 0x1000000, size: 0x800000, crc: 0xBFD5CFE3, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "igs_b04501w064.u9", offset: 0x0, size: 0x800000, crc: 0x29320B7D, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_b04502w016.u11", offset: 0x800000, size: 0x200000, crc: 0x578C00E9, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_w04501b064.u5", offset: 0x400000, size: 0x800000, crc: 0x3AB58137, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_DMNFRNTPCB: RomSetDef = RomSetDef { name: "dmnfrntpcb", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u42", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0xFF },
            Op::Load { kind: Load::Word16Swap, file: "demon_front_v107kr_u43.u43", offset: 0x100000, size: 0x200000, crc: 0x671D8A31, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::NoDump { file: "dmnfrnt_igs027a.bin" },
        ] },
        RegionDef { name: "user1", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "demon_front_v107kr_u62.u62", offset: 0x0, size: 0x400000, crc: 0xCB94772E, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_t04501w064.u71", offset: 0x180000, size: 0x800000, crc: 0x900EAAAC, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "igs_a04501w064.u30", offset: 0x0, size: 0x800000, crc: 0x9741BEA6, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_a04502w064.u31", offset: 0x800000, size: 0x800000, crc: 0xE104F405, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_a04503w064.u32", offset: 0x1000000, size: 0x800000, crc: 0xBFD5CFE3, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "igs_b04501w064.u40", offset: 0x0, size: 0x800000, crc: 0x29320B7D, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_b04502w016.u41", offset: 0x800000, size: 0x200000, crc: 0x578C00E9, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_w04501b064.u8", offset: 0x400000, size: 0x800000, crc: 0x3AB58137, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_THEGLAD: RomSetDef = RomSetDef { name: "theglad", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "v101_u6.u6", offset: 0x100000, size: 0x80000, crc: 0xF799E866, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::NoDump { file: "theglad_igs027a_execute_only_area" },
            Op::Load { kind: Load::Byte, file: "theglad_igs027a_v100_overseas.bin", offset: 0x188, size: 0x3e78, crc: 0x02FE6F52, bios: 0xFF },
        ] },
        RegionDef { name: "user1", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "v107_u26.u26", offset: 0x0, size: 0x200000, crc: 0xF7C61357, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_t04601w64m.u33", offset: 0x180000, size: 0x800000, crc: 0xE5DAB371, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "igs_a04601w64m.u2", offset: 0x0, size: 0x800000, crc: 0xD9B2E004, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_a04602w64m.u4", offset: 0x800000, size: 0x800000, crc: 0x14F22308, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_a04603w64m.u6", offset: 0x1000000, size: 0x800000, crc: 0x8F621E17, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "igs_b04601w64m.u11", offset: 0x0, size: 0x800000, crc: 0xEE72BCCF, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_b04602w32m.u12", offset: 0x800000, size: 0x400000, crc: 0x7DBA9C38, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_w04601b64m.u1", offset: 0x400000, size: 0x800000, crc: 0x5F15DDB3, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_THEGLAD100: RomSetDef = RomSetDef { name: "theglad100", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "u6.rom", offset: 0x100000, size: 0x80000, crc: 0x14C85212, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::NoDump { file: "theglad_igs027a_execute_only_area" },
            Op::Load { kind: Load::Byte, file: "theglad_igs027a_older.bin", offset: 0x188, size: 0x3e78, crc: 0x02FE6F52, bios: 0xFF },
        ] },
        RegionDef { name: "user1", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "u2.rom", offset: 0x0, size: 0x200000, crc: 0xC7BCF2AE, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_t04601w64m.u33", offset: 0x180000, size: 0x800000, crc: 0xE5DAB371, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "igs_a04601w64m.u2", offset: 0x0, size: 0x800000, crc: 0xD9B2E004, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_a04602w64m.u4", offset: 0x800000, size: 0x800000, crc: 0x14F22308, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_a04603w64m.u6", offset: 0x1000000, size: 0x800000, crc: 0x8F621E17, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "igs_b04601w64m.u11", offset: 0x0, size: 0x800000, crc: 0xEE72BCCF, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_b04602w32m.u12", offset: 0x800000, size: 0x400000, crc: 0x7DBA9C38, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_w04601b64m.u1", offset: 0x400000, size: 0x800000, crc: 0x5F15DDB3, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_THEGLAD101: RomSetDef = RomSetDef { name: "theglad101", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "v100.u6", offset: 0x100000, size: 0x80000, crc: 0xBCF3B172, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::NoDump { file: "theglad_igs027a_execute_only_area" },
            Op::Load { kind: Load::Byte, file: "theglad_igs027a_v100_overseas.bin", offset: 0x188, size: 0x3e78, crc: 0x02FE6F52, bios: 0xFF },
        ] },
        RegionDef { name: "user1", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "v101.u26", offset: 0x0, size: 0x200000, crc: 0x23FAEC02, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_t04601w64m.u33", offset: 0x180000, size: 0x800000, crc: 0xE5DAB371, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "igs_a04601w64m.u2", offset: 0x0, size: 0x800000, crc: 0xD9B2E004, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_a04602w64m.u4", offset: 0x800000, size: 0x800000, crc: 0x14F22308, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_a04603w64m.u6", offset: 0x1000000, size: 0x800000, crc: 0x8F621E17, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "igs_b04601w64m.u11", offset: 0x0, size: 0x800000, crc: 0xEE72BCCF, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_b04602w32m.u12", offset: 0x800000, size: 0x400000, crc: 0x7DBA9C38, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_w04601b64m.u1", offset: 0x400000, size: 0x800000, crc: 0x5F15DDB3, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_THEGLAD104: RomSetDef = RomSetDef { name: "theglad104", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "v100.u6", offset: 0x100000, size: 0x80000, crc: 0xBCF3B172, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::NoDump { file: "theglad_igs027a_execute_only_area" },
            Op::Load { kind: Load::Byte, file: "theglad_igs027a_v100_overseas.bin", offset: 0x188, size: 0x3e78, crc: 0x02FE6F52, bios: 0xFF },
        ] },
        RegionDef { name: "user1", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "v104_u26.u26", offset: 0x0, size: 0x200000, crc: 0x81B5DF6D, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_t04601w64m.u33", offset: 0x180000, size: 0x800000, crc: 0xE5DAB371, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "igs_a04601w64m.u2", offset: 0x0, size: 0x800000, crc: 0xD9B2E004, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_a04602w64m.u4", offset: 0x800000, size: 0x800000, crc: 0x14F22308, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_a04603w64m.u6", offset: 0x1000000, size: 0x800000, crc: 0x8F621E17, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "igs_b04601w64m.u11", offset: 0x0, size: 0x800000, crc: 0xEE72BCCF, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_b04602w32m.u12", offset: 0x800000, size: 0x400000, crc: 0x7DBA9C38, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_w04601b64m.u1", offset: 0x400000, size: 0x800000, crc: 0x5F15DDB3, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_THEGLADPCB: RomSetDef = RomSetDef { name: "thegladpcb", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "bios.u42", offset: 0x0, size: 0x20000, crc: 0x517CF7A2, bios: 0xFF },
            Op::Load { kind: Load::Word16Swap, file: "v100_u43.u43", offset: 0x100000, size: 0x80000, crc: 0xBCF3B172, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::NoDump { file: "thegladpcb_igs027a_execute_only_area" },
            Op::Load { kind: Load::Byte, file: "thegladpcb_igs027a_v100_japan.bin", offset: 0x188, size: 0x3e78, crc: 0xD7F06E2D, bios: 0xFF },
        ] },
        RegionDef { name: "user1", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "v101_u62.u62", offset: 0x0, size: 0x200000, crc: 0x23FAEC02, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.u72", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_t04601w64m.u71", offset: 0x180000, size: 0x800000, crc: 0xE5DAB371, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "igs_a04601w64m.u30", offset: 0x0, size: 0x800000, crc: 0xD9B2E004, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_a04602w64m.u31", offset: 0x800000, size: 0x800000, crc: 0x14F22308, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_a04603w64m.u32", offset: 0x1000000, size: 0x800000, crc: 0x8F621E17, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "igs_b04601w64m.u40", offset: 0x0, size: 0x800000, crc: 0xEE72BCCF, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_b04602w32m.u41", offset: 0x800000, size: 0x400000, crc: 0x7DBA9C38, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.u4", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_w04601b64m.u8", offset: 0x400000, size: 0x800000, crc: 0x5F15DDB3, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "wave_u29.u29", offset: 0xc00000, size: 0x200000, crc: 0x51ACB395, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_THEGLADPCBA: RomSetDef = RomSetDef { name: "thegladpcba", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "bios.u42", offset: 0x0, size: 0x20000, crc: 0x517CF7A2, bios: 0xFF },
            Op::Load { kind: Load::Word16Swap, file: "v100_u43.u43", offset: 0x100000, size: 0x80000, crc: 0xBCF3B172, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::NoDump { file: "thegladpcb_igs027a_execute_only_area" },
            Op::Load { kind: Load::Byte, file: "thegladpcb_igs027a_v100_japan.bin", offset: 0x188, size: 0x3e78, crc: 0xD7F06E2D, bios: 0xFF },
        ] },
        RegionDef { name: "user1", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "v100_u62.u62", offset: 0x0, size: 0x200000, crc: 0x0F3F511E, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.u72", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_t04601w64m.u71", offset: 0x180000, size: 0x800000, crc: 0xE5DAB371, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "igs_a04601w64m.u30", offset: 0x0, size: 0x800000, crc: 0xD9B2E004, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_a04602w64m.u31", offset: 0x800000, size: 0x800000, crc: 0x14F22308, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_a04603w64m.u32", offset: 0x1000000, size: 0x800000, crc: 0x8F621E17, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "igs_b04601w64m.u40", offset: 0x0, size: 0x800000, crc: 0xEE72BCCF, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_b04602w32m.u41", offset: 0x800000, size: 0x400000, crc: 0x7DBA9C38, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.u4", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_w04601b64m.u8", offset: 0x400000, size: 0x800000, crc: 0x5F15DDB3, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "wave_u29.u29", offset: 0xc00000, size: 0x200000, crc: 0x51ACB395, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_OLDSPLUS: RomSetDef = RomSetDef { name: "oldsplus", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "v-205cn.u10", offset: 0x100000, size: 0x400000, crc: 0x923F7246, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::NoDump { file: "oldsplus_igs027a.bin" },
        ] },
        RegionDef { name: "user1", size: 0x800000, fill: 0x0, ops: &[
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_t05301w064.u2", offset: 0x180000, size: 0x800000, crc: 0x8257BBB0, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "igs_a05301w064.u3", offset: 0x0, size: 0x800000, crc: 0x57946FD2, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_a05302w064.u4", offset: 0x800000, size: 0x800000, crc: 0x3459A0B8, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_a05303w064.u6", offset: 0x1000000, size: 0x800000, crc: 0x13475D85, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_a05304w064.u8", offset: 0x1800000, size: 0x800000, crc: 0xF03EF7A6, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "igs_b05301w064.u9", offset: 0x0, size: 0x800000, crc: 0xFD98F503, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_b05302w064.u11", offset: 0x800000, size: 0x800000, crc: 0x9F6094A8, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_w05301b032.u5", offset: 0x400000, size: 0x400000, crc: 0x86EC83BC, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_OLDSPLUS203: RomSetDef = RomSetDef { name: "oldsplus203", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "v-203cn.u10", offset: 0x100000, size: 0x400000, crc: 0xC728CADC, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::NoDump { file: "oldsplus_igs027a.bin" },
        ] },
        RegionDef { name: "user1", size: 0x800000, fill: 0x0, ops: &[
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_t05301w064.u2", offset: 0x180000, size: 0x800000, crc: 0x8257BBB0, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "igs_a05301w064.u3", offset: 0x0, size: 0x800000, crc: 0x57946FD2, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_a05302w064.u4", offset: 0x800000, size: 0x800000, crc: 0x3459A0B8, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_a05303w064.u6", offset: 0x1000000, size: 0x800000, crc: 0x13475D85, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_a05304w064.u8", offset: 0x1800000, size: 0x800000, crc: 0xF03EF7A6, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "igs_b05301w064.u9", offset: 0x0, size: 0x800000, crc: 0xFD98F503, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_b05302w064.u11", offset: 0x800000, size: 0x800000, crc: 0x9F6094A8, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_w05301b032.u5", offset: 0x400000, size: 0x400000, crc: 0x86EC83BC, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_KOVSHP: RomSetDef = RomSetDef { name: "kovshp", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "p0600h_101.rom", offset: 0x100000, size: 0x400000, crc: 0xE1D89A19, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "kovsh_v100_china.asic", offset: 0x0, size: 0x4000, crc: 0x0F09A5C1, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t0600.u2", offset: 0x180000, size: 0x800000, crc: 0x4ACC1AD6, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a0600.u3", offset: 0x0, size: 0x800000, crc: 0xD8167834, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0601.u4", offset: 0x800000, size: 0x800000, crc: 0xFF7A4373, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0602.u6", offset: 0x1000000, size: 0x800000, crc: 0xE7A32959, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_a05401w064.u8", offset: 0x1800000, size: 0x800000, crc: 0x4FD3413E, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b0600.u9", offset: 0x0, size: 0x800000, crc: 0x7D3CD059, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_b05401w064.u11", offset: 0x800000, size: 0x800000, crc: 0x60999757, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m0600.u5", offset: 0x400000, size: 0x400000, crc: 0x3ADA4FD6, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_KOVSHP100: RomSetDef = RomSetDef { name: "kovshp100", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "s__s_m-100cn.u10", offset: 0x100000, size: 0x400000, crc: 0xE251E8E4, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "kovsh_v100_china.asic", offset: 0x0, size: 0x4000, crc: 0x0F09A5C1, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t0600.u2", offset: 0x180000, size: 0x800000, crc: 0x4ACC1AD6, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a0600.u3", offset: 0x0, size: 0x800000, crc: 0xD8167834, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0601.u4", offset: 0x800000, size: 0x800000, crc: 0xFF7A4373, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0602.u6", offset: 0x1000000, size: 0x800000, crc: 0xE7A32959, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_a05401w064.u8", offset: 0x1800000, size: 0x800000, crc: 0x4FD3413E, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b0600.u9", offset: 0x0, size: 0x800000, crc: 0x7D3CD059, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_b05401w064.u11", offset: 0x800000, size: 0x800000, crc: 0x60999757, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m0600.u5", offset: 0x400000, size: 0x400000, crc: 0x3ADA4FD6, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_KOVYTZY: RomSetDef = RomSetDef { name: "kovytzy", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "ytzy_v201cn.rom", offset: 0x100000, size: 0x400000, crc: 0xF3705EA0, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "kovsh_v100_china.asic", offset: 0x0, size: 0x4000, crc: 0x0F09A5C1, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_t0600.u2", offset: 0x180000, size: 0x800000, crc: 0x4ACC1AD6, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a0600.u3", offset: 0x0, size: 0x800000, crc: 0xD8167834, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0601.u4", offset: 0x800000, size: 0x800000, crc: 0xFF7A4373, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0602.u6", offset: 0x1000000, size: 0x800000, crc: 0xE7A32959, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_a05401w064.u8", offset: 0x1800000, size: 0x800000, crc: 0x4FD3413E, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b0600.u9", offset: 0x0, size: 0x800000, crc: 0x7D3CD059, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_b05401w064.u11", offset: 0x800000, size: 0x800000, crc: 0x60999757, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m0600.u5", offset: 0x400000, size: 0x400000, crc: 0x3ADA4FD6, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_KOVSHXAS: RomSetDef = RomSetDef { name: "kovshxas", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "assg_v202cn.rom", offset: 0x100000, size: 0x400000, crc: 0x3B7B627F, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "kovsh_v100_china.asic", offset: 0x0, size: 0x4000, crc: 0x0F09A5C1, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "t0600.rom", offset: 0x180000, size: 0x800000, crc: 0x4ACC1AD6, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "a0600.rom", offset: 0x0, size: 0x800000, crc: 0xD8167834, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "a0601.rom", offset: 0x800000, size: 0x800000, crc: 0xFF7A4373, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "a0602.rom", offset: 0x1000000, size: 0x800000, crc: 0xE7A32959, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "a0603as.rom", offset: 0x1800000, size: 0x800000, crc: 0x7057B37E, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "b0600.rom", offset: 0x0, size: 0x800000, crc: 0x7D3CD059, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "b0601as.rom", offset: 0x800000, size: 0x800000, crc: 0x3784FB49, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "m0600.rom", offset: 0x400000, size: 0x400000, crc: 0x3ADA4FD6, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_KOVLSQH: RomSetDef = RomSetDef { name: "kovlsqh", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "lsqh_v200cn.rom", offset: 0x100000, size: 0x400000, crc: 0x9935A27A, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "kovsh_v100_china.asic", offset: 0x0, size: 0x4000, crc: 0x0F09A5C1, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "lsqh2_t01.rom", offset: 0x180000, size: 0x800000, crc: 0xD498D97F, bios: 0xFF },
            Op::Ignore { size: 0x800000 },
        ] },
        RegionDef { name: "sprcol", size: 0x4000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "lsqh2_a01.rom", offset: 0x0, size: 0x1000000, crc: 0x25AE3EFD, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "lsqh2_a23.rom", offset: 0x1000000, size: 0x1000000, crc: 0x7A779112, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "lsqh2_a45.rom", offset: 0x2000000, size: 0x1000000, crc: 0x5D7DE052, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "lsqh2_b01.rom", offset: 0x0, size: 0x1000000, crc: 0xDF7CA696, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0xc00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "lsqh2_m01.rom", offset: 0x400000, size: 0x400000, crc: 0x01AF1B65, bios: 0xFF },
            Op::Ignore { size: 0x400000 },
            Op::Continue { offset: 0x800000, size: 0x400000 },
            Op::Ignore { size: 0x400000 },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_KOVLSQH2: RomSetDef = RomSetDef { name: "kovlsqh2", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "lsqh2_prg.rom", offset: 0x100000, size: 0x400000, crc: 0xD71E3D50, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "kovsh_v100_china.asic", offset: 0x0, size: 0x4000, crc: 0x0F09A5C1, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "lsqh2_t01.rom", offset: 0x180000, size: 0x800000, crc: 0xD498D97F, bios: 0xFF },
            Op::Ignore { size: 0x800000 },
        ] },
        RegionDef { name: "sprcol", size: 0x4000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "lsqh2_a01.rom", offset: 0x0, size: 0x1000000, crc: 0x25AE3EFD, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "lsqh2_a23.rom", offset: 0x1000000, size: 0x1000000, crc: 0x7A779112, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "lsqh2_a45.rom", offset: 0x2000000, size: 0x1000000, crc: 0x5D7DE052, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "lsqh2_b01.rom", offset: 0x0, size: 0x1000000, crc: 0xDF7CA696, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0xc00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "lsqh2_m01.rom", offset: 0x400000, size: 0x400000, crc: 0x01AF1B65, bios: 0xFF },
            Op::Ignore { size: 0x400000 },
            Op::Continue { offset: 0x800000, size: 0x400000 },
            Op::Ignore { size: 0x400000 },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_KOVLSJB: RomSetDef = RomSetDef { name: "kovlsjb", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "lsjb_prg.rom", offset: 0x100000, size: 0x400000, crc: 0xADF06B37, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "kovsh_v100_china.asic", offset: 0x0, size: 0x4000, crc: 0x0F09A5C1, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "lsqh2_t01.rom", offset: 0x180000, size: 0x800000, crc: 0xD498D97F, bios: 0xFF },
            Op::Ignore { size: 0x800000 },
        ] },
        RegionDef { name: "sprcol", size: 0x4000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "lsqh2_a01.rom", offset: 0x0, size: 0x1000000, crc: 0x25AE3EFD, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "lsqh2_a23.rom", offset: 0x1000000, size: 0x1000000, crc: 0x7A779112, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "lsqh2_a45.rom", offset: 0x2000000, size: 0x1000000, crc: 0x5D7DE052, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "lsqh2_b01.rom", offset: 0x0, size: 0x1000000, crc: 0xDF7CA696, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0xc00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "lsqh2_m01.rom", offset: 0x400000, size: 0x400000, crc: 0x01AF1B65, bios: 0xFF },
            Op::Ignore { size: 0x400000 },
            Op::Continue { offset: 0x800000, size: 0x400000 },
            Op::Ignore { size: 0x400000 },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_KOVLSJBA: RomSetDef = RomSetDef { name: "kovlsjba", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "lsjba_prg.rom", offset: 0x100000, size: 0x400000, crc: 0x8B42F456, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "kovsh_v100_china.asic", offset: 0x0, size: 0x4000, crc: 0x0F09A5C1, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "lsqh2_t01.rom", offset: 0x180000, size: 0x800000, crc: 0xD498D97F, bios: 0xFF },
            Op::Ignore { size: 0x800000 },
        ] },
        RegionDef { name: "sprcol", size: 0x4000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "lsqh2_a01.rom", offset: 0x0, size: 0x1000000, crc: 0x25AE3EFD, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "lsqh2_a23.rom", offset: 0x1000000, size: 0x1000000, crc: 0x7A779112, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "lsqh2_a45.rom", offset: 0x2000000, size: 0x1000000, crc: 0x5D7DE052, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "lsqh2_b01.rom", offset: 0x0, size: 0x1000000, crc: 0xDF7CA696, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0xc00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "lsqh2_m01.rom", offset: 0x400000, size: 0x400000, crc: 0x01AF1B65, bios: 0xFF },
            Op::Ignore { size: 0x400000 },
            Op::Continue { offset: 0x800000, size: 0x400000 },
            Op::Ignore { size: 0x400000 },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_KILLBLDP: RomSetDef = RomSetDef { name: "killbldp", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "v300xx_u6.u6", offset: 0x100000, size: 0x80000, crc: 0xB7FB8EC9, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "killbldp_igs027a_alt.bin", offset: 0x0, size: 0x4000, crc: 0x98316B06, bios: 0xFF },
        ] },
        RegionDef { name: "user1", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "v300xx_u26.u26", offset: 0x0, size: 0x200000, crc: 0x144388C8, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_t05701w032.u33", offset: 0x180000, size: 0x400000, crc: 0x567C714F, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "igs_a05701w064.u3", offset: 0x0, size: 0x800000, crc: 0x8C0C992C, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_a05702w064.u4", offset: 0x800000, size: 0x800000, crc: 0x7E5B0F27, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_a05703w064.u6", offset: 0x1000000, size: 0x800000, crc: 0xACCBDB44, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "igs_b05701w064.u9", offset: 0x0, size: 0x800000, crc: 0xA20CDCEF, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_b05702w016.u11", offset: 0x800000, size: 0x200000, crc: 0xFE7457DF, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_w05701b032.u5", offset: 0x400000, size: 0x400000, crc: 0x2D3AE593, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_SVG: RomSetDef = RomSetDef { name: "svg", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "svg_v200_u30.u30", offset: 0x100000, size: 0x80000, crc: 0x34C18F3F, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::NoDump { file: "svg_igs027a_execute_only_area" },
            Op::Load { kind: Load::Byte, file: "svg_igs027a_v200_china.bin", offset: 0x188, size: 0x3e78, crc: 0x72B73169, bios: 0xFF },
        ] },
        RegionDef { name: "user1", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "epr.u26", offset: 0x0, size: 0x400000, crc: 0x46826EC8, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "epr.u36", offset: 0x400000, size: 0x400000, crc: 0xFA5F3901, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0x500000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_t05601w016.u29", offset: 0x180000, size: 0x200000, crc: 0x03E110DC, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "igs_a05601w064.u3", offset: 0x0, size: 0x800000, crc: 0xEA6453E4, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_a05602w064.u4", offset: 0x800000, size: 0x800000, crc: 0x6D00621B, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_a05603w064.u6", offset: 0x1000000, size: 0x800000, crc: 0x7B71C64F, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_a05604w032.u8", offset: 0x1800000, size: 0x400000, crc: 0x9452A567, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "igs_b05601w064.u9", offset: 0x0, size: 0x800000, crc: 0x35C0A489, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_b05602w064.u11", offset: 0x800000, size: 0x800000, crc: 0x8AAD3F85, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_w05601b064.u5", offset: 0x400000, size: 0x800000, crc: 0xBFE61A71, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_w05602b032.u7", offset: 0xc00000, size: 0x400000, crc: 0x0685166D, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_SVGTW: RomSetDef = RomSetDef { name: "svgtw", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "v101tw_u30.u30", offset: 0x100000, size: 0x80000, crc: 0x8D0405E4, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::NoDump { file: "svgpcb_igs027a_execute_only_area" },
            Op::Load { kind: Load::Byte, file: "svgcpb_igs027a_v100_japan.bin", offset: 0x188, size: 0x3e78, crc: 0x7A59DA5D, bios: 0xFF },
        ] },
        RegionDef { name: "user1", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "v101tw_u26.u26", offset: 0x0, size: 0x400000, crc: 0xCC24F542, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "v101tw_u36.u36", offset: 0x400000, size: 0x400000, crc: 0xF18283E2, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0x500000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_t05601w016.u29", offset: 0x180000, size: 0x200000, crc: 0x03E110DC, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "igs_a05601w064.u3", offset: 0x0, size: 0x800000, crc: 0xEA6453E4, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_a05602w064.u4", offset: 0x800000, size: 0x800000, crc: 0x6D00621B, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_a05603w064.u6", offset: 0x1000000, size: 0x800000, crc: 0x7B71C64F, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_a05604w032.u8", offset: 0x1800000, size: 0x400000, crc: 0x9452A567, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "igs_b05601w064.u9", offset: 0x0, size: 0x800000, crc: 0x35C0A489, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_b05602w064.u11", offset: 0x800000, size: 0x800000, crc: 0x8AAD3F85, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_w05601b064.u5", offset: 0x400000, size: 0x800000, crc: 0xBFE61A71, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_w05602b032.u7", offset: 0xc00000, size: 0x400000, crc: 0x0685166D, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_SVGHK: RomSetDef = RomSetDef { name: "svghk", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "v101hk_u30.u30", offset: 0x100000, size: 0x80000, crc: 0x8D0405E4, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::NoDump { file: "svgpcb_igs027a_execute_only_area" },
            Op::Load { kind: Load::Byte, file: "svgcpb_igs027a_v100_japan.bin", offset: 0x188, size: 0x3e78, crc: 0x7A59DA5D, bios: 0xFF },
        ] },
        RegionDef { name: "user1", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "v101hk_u26.u26", offset: 0x0, size: 0x400000, crc: 0x42B0D5A9, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "v101hk_u36.u36", offset: 0x400000, size: 0x400000, crc: 0xBF15A47A, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0x500000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_t05601w016.u29", offset: 0x180000, size: 0x200000, crc: 0x03E110DC, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "igs_a05601w064.u3", offset: 0x0, size: 0x800000, crc: 0xEA6453E4, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_a05602w064.u4", offset: 0x800000, size: 0x800000, crc: 0x6D00621B, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_a05603w064.u6", offset: 0x1000000, size: 0x800000, crc: 0x7B71C64F, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_a05604w032.u8", offset: 0x1800000, size: 0x400000, crc: 0x9452A567, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "igs_b05601w064.u9", offset: 0x0, size: 0x800000, crc: 0x35C0A489, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_b05602w064.u11", offset: 0x800000, size: 0x800000, crc: 0x8AAD3F85, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_w05601b064.u5", offset: 0x400000, size: 0x800000, crc: 0xBFE61A71, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_w05602b032.u7", offset: 0xc00000, size: 0x400000, crc: 0x0685166D, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_SVGPCB: RomSetDef = RomSetDef { name: "svgpcb", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "svg_bios.u49", offset: 0x0, size: 0x20000, crc: 0x3346401F, bios: 0xFF },
            Op::Load { kind: Load::Word16Swap, file: "svg_v100jp_u50.u50", offset: 0x100000, size: 0x80000, crc: 0x8D0405E4, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::NoDump { file: "svgpcb_igs027a_execute_only_area" },
            Op::Load { kind: Load::Byte, file: "svgcpb_igs027a_v100_japan.bin", offset: 0x188, size: 0x3e78, crc: 0x7A59DA5D, bios: 0xFF },
        ] },
        RegionDef { name: "user1", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "svg_v100jp_u64.u64", offset: 0x0, size: 0x400000, crc: 0x399D4A8B, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "svg_v100jp_u65.u65", offset: 0x400000, size: 0x400000, crc: 0x6E1C33B1, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0x500000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_t05601w016.u70", offset: 0x180000, size: 0x200000, crc: 0x03E110DC, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "igs_a05601w064.u44", offset: 0x0, size: 0x800000, crc: 0xEA6453E4, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_a05602w064.u45", offset: 0x800000, size: 0x800000, crc: 0x6D00621B, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_a05603w064.u46", offset: 0x1000000, size: 0x800000, crc: 0x7B71C64F, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_a05604w032.u47", offset: 0x1800000, size: 0x400000, crc: 0x9452A567, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "igs_b05601w064.u61", offset: 0x0, size: 0x800000, crc: 0x35C0A489, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_b05602w064.u62", offset: 0x800000, size: 0x800000, crc: 0x8AAD3F85, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_w05601b064.u30", offset: 0x400000, size: 0x800000, crc: 0xBFE61A71, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "igs_w05602b032.u31", offset: 0xc00000, size: 0x400000, crc: 0x0685166D, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_HAPPY6: RomSetDef = RomSetDef { name: "happy6", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "s101xx_u5.u5", offset: 0x100000, size: 0x80000, crc: 0xAA4646E3, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::NoDump { file: "happy6_igs027a_execute_only_area" },
            Op::Load { kind: Load::Byte, file: "happy6_igs027a_v100_china.bin", offset: 0x188, size: 0x3e78, crc: 0xED530445, bios: 0xFF },
        ] },
        RegionDef { name: "user1", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "v-102cn_u26.u26", offset: 0x0, size: 0x400000, crc: 0x310510FB, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "t01w64m_u29.u29", offset: 0x180000, size: 0x800000, crc: 0x2D3FEB8B, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "a01w64m_u5.u5", offset: 0x0, size: 0x800000, crc: 0xBBAA3DF3, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "a02w64m_u6.u6", offset: 0x800000, size: 0x800000, crc: 0xF8C9CD36, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "b01w64m_u19.u19", offset: 0x0, size: 0x800000, crc: 0x73F5F225, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "w01w64m_u17.u17", offset: 0x400000, size: 0x800000, crc: 0x7E23E2BE, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_HAPPY6101: RomSetDef = RomSetDef { name: "happy6101", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "v100cn_u5.u5", offset: 0x100000, size: 0x80000, crc: 0xA25418E8, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::NoDump { file: "happy6_igs027a_execute_only_area" },
            Op::Load { kind: Load::Byte, file: "happy6_igs027a_v100_china.bin", offset: 0x188, size: 0x3e78, crc: 0xED530445, bios: 0xFF },
        ] },
        RegionDef { name: "user1", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "v101cn_u26.u26", offset: 0x0, size: 0x400000, crc: 0x4A48CA1C, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "t01w64m_u29.u29", offset: 0x180000, size: 0x800000, crc: 0x2D3FEB8B, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "a01w64m_u5.u5", offset: 0x0, size: 0x800000, crc: 0xBBAA3DF3, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "a02w64m_u6.u6", offset: 0x800000, size: 0x800000, crc: 0xF8C9CD36, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "b01w64m_u19.u19", offset: 0x0, size: 0x800000, crc: 0x73F5F225, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "w01w64m_u17.u17", offset: 0x400000, size: 0x800000, crc: 0x7E23E2BE, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_HAPPY6100HK: RomSetDef = RomSetDef { name: "happy6100hk", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "v100hk_u5.u5", offset: 0x100000, size: 0x80000, crc: 0xA25418E8, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::NoDump { file: "happy6_igs027a_execute_only_area" },
            Op::Load { kind: Load::Byte, file: "happy6_igs027a_v100_china.bin", offset: 0x188, size: 0x3e78, crc: 0xED530445, bios: 0xFF },
        ] },
        RegionDef { name: "user1", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "v100hk_u26.u26", offset: 0x0, size: 0x400000, crc: 0x8F2FEB1F, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "t01w64m_u29.u29", offset: 0x180000, size: 0x800000, crc: 0x2D3FEB8B, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "a01w64m_u5.u5", offset: 0x0, size: 0x800000, crc: 0xBBAA3DF3, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "a02w64m_u6.u6", offset: 0x800000, size: 0x800000, crc: 0xF8C9CD36, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "b01w64m_u19.u19", offset: 0x0, size: 0x800000, crc: 0x73F5F225, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "w01w64m_u17.u17", offset: 0x400000, size: 0x800000, crc: 0x7E23E2BE, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_HAPPY6100CN: RomSetDef = RomSetDef { name: "happy6100cn", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "v100cn_u5.u5", offset: 0x100000, size: 0x80000, crc: 0xA25418E8, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::NoDump { file: "happy6_igs027a_execute_only_area" },
            Op::Load { kind: Load::Byte, file: "happy6_igs027a_v100_china.bin", offset: 0x188, size: 0x3e78, crc: 0xED530445, bios: 0xFF },
        ] },
        RegionDef { name: "user1", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "v100cn_u26.u26", offset: 0x0, size: 0x400000, crc: 0x9C29E482, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "t01w64m_u29.u29", offset: 0x180000, size: 0x800000, crc: 0x2D3FEB8B, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "a01w64m_u5.u5", offset: 0x0, size: 0x800000, crc: 0xBBAA3DF3, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "a02w64m_u6.u6", offset: 0x800000, size: 0x800000, crc: 0xF8C9CD36, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "b01w64m_u19.u19", offset: 0x0, size: 0x800000, crc: 0x73F5F225, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "w01w64m_u17.u17", offset: 0x400000, size: 0x800000, crc: 0x7E23E2BE, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_KET: RomSetDef = RomSetDef { name: "ket", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "ketsui_v100.u38", offset: 0x0, size: 0x200000, crc: 0xDFE62F3B, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::NoDump { file: "ket_igs027a.bin" },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "cave_t04701w064.u19", offset: 0x180000, size: 0x800000, crc: 0x2665B041, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "cave_a04701w064.u7", offset: 0x0, size: 0x800000, crc: 0x5EF1B94B, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "cave_a04702w064.u8", offset: 0x800000, size: 0x800000, crc: 0x26D6DA7F, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "cave_b04701w064.u1", offset: 0x0, size: 0x800000, crc: 0x1BEC008D, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "cave_m04701b032.u17", offset: 0x400000, size: 0x400000, crc: 0xB46E22D1, bios: 0xFF },
        ] },
        RegionDef { name: "sram", size: 0x20000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "ket_defaults.nv", offset: 0x0, size: 0x20000, crc: 0x3CA892D8, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_KET1: RomSetDef = RomSetDef { name: "ket1", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "ketsui_v100_alt_fill.u38", offset: 0x0, size: 0x200000, crc: 0xE140F8A4, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::NoDump { file: "ket_igs027a.bin" },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "cave_t04701w064.u19", offset: 0x180000, size: 0x800000, crc: 0x2665B041, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "cave_a04701w064.u7", offset: 0x0, size: 0x800000, crc: 0x5EF1B94B, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "cave_a04702w064.u8", offset: 0x800000, size: 0x800000, crc: 0x26D6DA7F, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "cave_b04701w064.u1", offset: 0x0, size: 0x800000, crc: 0x1BEC008D, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "cave_m04701b032.u17", offset: 0x400000, size: 0x400000, crc: 0xB46E22D1, bios: 0xFF },
        ] },
        RegionDef { name: "sram", size: 0x20000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "ket_defaults.nv", offset: 0x0, size: 0x20000, crc: 0x3CA892D8, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_KETA: RomSetDef = RomSetDef { name: "keta", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "ketsui_prg_revised.bin", offset: 0x0, size: 0x200000, crc: 0x69FCF5EB, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::NoDump { file: "ket_igs027a.bin" },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "cave_t04701w064.u19", offset: 0x180000, size: 0x800000, crc: 0x2665B041, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "cave_a04701w064.u7", offset: 0x0, size: 0x800000, crc: 0x5EF1B94B, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "cave_a04702w064.u8", offset: 0x800000, size: 0x800000, crc: 0x26D6DA7F, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "cave_b04701w064.u1", offset: 0x0, size: 0x800000, crc: 0x1BEC008D, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "cave_m04701b032.u17", offset: 0x400000, size: 0x400000, crc: 0xB46E22D1, bios: 0xFF },
        ] },
        RegionDef { name: "sram", size: 0x20000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "ket_defaults.nv", offset: 0x0, size: 0x20000, crc: 0x3CA892D8, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_KETB: RomSetDef = RomSetDef { name: "ketb", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "ketsui_prg_original.bin", offset: 0x0, size: 0x200000, crc: 0xCCA5E153, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::NoDump { file: "ket_igs027a.bin" },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "cave_t04701w064.u19", offset: 0x180000, size: 0x800000, crc: 0x2665B041, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "cave_a04701w064.u7", offset: 0x0, size: 0x800000, crc: 0x5EF1B94B, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "cave_a04702w064.u8", offset: 0x800000, size: 0x800000, crc: 0x26D6DA7F, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "cave_b04701w064.u1", offset: 0x0, size: 0x800000, crc: 0x1BEC008D, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "cave_m04701b032.u17", offset: 0x400000, size: 0x400000, crc: 0xB46E22D1, bios: 0xFF },
        ] },
        RegionDef { name: "sram", size: 0x20000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "ket_defaults.nv", offset: 0x0, size: 0x20000, crc: 0x3CA892D8, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_KETARR10: RomSetDef = RomSetDef { name: "ketarr10", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "ketarr_v100.u38", offset: 0x0, size: 0x200000, crc: 0xD4C7A8AB, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::NoDump { file: "ket_igs027a.bin" },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "cave_t04701w064.u19", offset: 0x180000, size: 0x800000, crc: 0x2665B041, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "cave_a04701w064.u7", offset: 0x0, size: 0x800000, crc: 0x5EF1B94B, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "cave_a04702w064.u8", offset: 0x800000, size: 0x800000, crc: 0x26D6DA7F, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "cave_b04701w064.u1", offset: 0x0, size: 0x800000, crc: 0x1BEC008D, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "cave_m04701b032.u17", offset: 0x400000, size: 0x400000, crc: 0xB46E22D1, bios: 0xFF },
        ] },
        RegionDef { name: "sram", size: 0x20000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "ket_defaults.nv", offset: 0x0, size: 0x20000, crc: 0x3CA892D8, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_KETARRF: RomSetDef = RomSetDef { name: "ketarrf", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "ketarrf_v100.u38", offset: 0x0, size: 0x200000, crc: 0x6AD17AA4, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::NoDump { file: "ket_igs027a.bin" },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "cave_t04701w064.u19", offset: 0x180000, size: 0x800000, crc: 0x2665B041, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "cave_a04701w064.u7", offset: 0x0, size: 0x800000, crc: 0x5EF1B94B, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "cave_a04702w064.u8", offset: 0x800000, size: 0x800000, crc: 0x26D6DA7F, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "cave_b04701w064.u1", offset: 0x0, size: 0x800000, crc: 0x1BEC008D, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "cave_m04701b032.u17", offset: 0x400000, size: 0x400000, crc: 0xB46E22D1, bios: 0xFF },
        ] },
        RegionDef { name: "sram", size: 0x20000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "ket_defaults.nv", offset: 0x0, size: 0x20000, crc: 0x3CA892D8, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_KETARR15: RomSetDef = RomSetDef { name: "ketarr15", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "ketarr15_v100.u38", offset: 0x0, size: 0x200000, crc: 0x552A7D95, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::NoDump { file: "ket_igs027a.bin" },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "cave_t04701w064.u19", offset: 0x180000, size: 0x800000, crc: 0x2665B041, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "cave_a04701w064.u7", offset: 0x0, size: 0x800000, crc: 0x5EF1B94B, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "cave_a04702w064.u8", offset: 0x800000, size: 0x800000, crc: 0x26D6DA7F, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "cave_b04701w064.u1", offset: 0x0, size: 0x800000, crc: 0x1BEC008D, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "cave_m04701b032.u17", offset: 0x400000, size: 0x400000, crc: 0xB46E22D1, bios: 0xFF },
        ] },
        RegionDef { name: "sram", size: 0x20000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "ket_defaults.nv", offset: 0x0, size: 0x20000, crc: 0x3CA892D8, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_KETARRS15: RomSetDef = RomSetDef { name: "ketarrs15", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "ketarrs15_v100.u38", offset: 0x0, size: 0x200000, crc: 0xA95E71E0, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::NoDump { file: "ket_igs027a.bin" },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "cave_t04701w064.u19", offset: 0x180000, size: 0x800000, crc: 0x2665B041, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "cave_a04701w064.u7", offset: 0x0, size: 0x800000, crc: 0x5EF1B94B, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "cave_a04702w064.u8", offset: 0x800000, size: 0x800000, crc: 0x26D6DA7F, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "cave_b04701w064.u1", offset: 0x0, size: 0x800000, crc: 0x1BEC008D, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "cave_m04701b032.u17", offset: 0x400000, size: 0x400000, crc: 0xB46E22D1, bios: 0xFF },
        ] },
        RegionDef { name: "sram", size: 0x20000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "ket_defaults.nv", offset: 0x0, size: 0x20000, crc: 0x3CA892D8, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_KETARR151: RomSetDef = RomSetDef { name: "ketarr151", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "ketarr151_v100.u38", offset: 0x0, size: 0x200000, crc: 0x2B7C030D, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::NoDump { file: "ket_igs027a.bin" },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "cave_t04701w064.u19", offset: 0x180000, size: 0x800000, crc: 0x2665B041, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "cave_a04701w064.u7", offset: 0x0, size: 0x800000, crc: 0x5EF1B94B, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "cave_a04702w064.u8", offset: 0x800000, size: 0x800000, crc: 0x26D6DA7F, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "cave_b04701w064.u1", offset: 0x0, size: 0x800000, crc: 0x1BEC008D, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "cave_m04701b032.u17", offset: 0x400000, size: 0x400000, crc: 0xB46E22D1, bios: 0xFF },
        ] },
        RegionDef { name: "sram", size: 0x20000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "ket_defaults.nv", offset: 0x0, size: 0x20000, crc: 0x3CA892D8, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_KETARRS151: RomSetDef = RomSetDef { name: "ketarrs151", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "ketarrs151_v100.u38", offset: 0x0, size: 0x200000, crc: 0x35C984E4, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::NoDump { file: "ket_igs027a.bin" },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "cave_t04701w064.u19", offset: 0x180000, size: 0x800000, crc: 0x2665B041, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "cave_a04701w064.u7", offset: 0x0, size: 0x800000, crc: 0x5EF1B94B, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "cave_a04702w064.u8", offset: 0x800000, size: 0x800000, crc: 0x26D6DA7F, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "cave_b04701w064.u1", offset: 0x0, size: 0x800000, crc: 0x1BEC008D, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "cave_m04701b032.u17", offset: 0x400000, size: 0x400000, crc: 0xB46E22D1, bios: 0xFF },
        ] },
        RegionDef { name: "sram", size: 0x20000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "ket_defaults.nv", offset: 0x0, size: 0x20000, crc: 0x3CA892D8, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_KETARR: RomSetDef = RomSetDef { name: "ketarr", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "ketarr17_v100.u38", offset: 0x0, size: 0x200000, crc: 0x2CB80B89, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::NoDump { file: "ket_igs027a.bin" },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "cave_t04701w064.u19", offset: 0x180000, size: 0x800000, crc: 0x2665B041, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "cave_a04701w064.u7", offset: 0x0, size: 0x800000, crc: 0x5EF1B94B, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "cave_a04702w064.u8", offset: 0x800000, size: 0x800000, crc: 0x26D6DA7F, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "cave_b04701w064.u1", offset: 0x0, size: 0x800000, crc: 0x1BEC008D, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "cave_m04701b032.u17", offset: 0x400000, size: 0x400000, crc: 0xB46E22D1, bios: 0xFF },
        ] },
        RegionDef { name: "sram", size: 0x20000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "ket_defaults.nv", offset: 0x0, size: 0x20000, crc: 0x3CA892D8, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_KETBL: RomSetDef = RomSetDef { name: "ketbl", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "ketsui_u1.bin", offset: 0x0, size: 0x200000, crc: 0x391767B4, bios: 0xFF },
            Op::Continue { offset: 0x0, size: 0x200000 },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "ddp2_igs027a_japan.bin", offset: 0x0, size: 0x4000, crc: 0x742D34D2, bios: 0xFF },
        ] },
        RegionDef { name: "user1", size: 0x400000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "v100.u23", offset: 0x0, size: 0x20000, crc: 0x06C3DD29, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "t04701w064.u19", offset: 0x180000, size: 0x800000, crc: 0x2665B041, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "a04701w064.u7", offset: 0x0, size: 0x800000, crc: 0x5EF1B94B, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "a04702w064.u8", offset: 0x800000, size: 0x800000, crc: 0x26D6DA7F, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "b04701w064.u1", offset: 0x0, size: 0x800000, crc: 0x1BEC008D, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "m04701b032.u17", offset: 0x400000, size: 0x400000, crc: 0xB46E22D1, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_ESPGAL: RomSetDef = RomSetDef { name: "espgal", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "espgaluda_v100.u38", offset: 0x0, size: 0x200000, crc: 0x08ECEC34, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::NoDump { file: "espgal_igs027a.bin" },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "t01s.u18", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "cave_t04801w064.u19", offset: 0x180000, size: 0x800000, crc: 0x6021C79E, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "cave_a04801w064.u7", offset: 0x0, size: 0x800000, crc: 0x26DD4932, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "cave_a04802w064.u8", offset: 0x800000, size: 0x800000, crc: 0x0E6BF7A9, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "cave_b04801w064.u1", offset: 0x0, size: 0x800000, crc: 0x98DCE13A, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "cave_w04801b032.u17", offset: 0x400000, size: 0x400000, crc: 0x60298536, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_ESPGALBL: RomSetDef = RomSetDef { name: "espgalbl", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "espgaluda_u8.bin", offset: 0x0, size: 0x400000, crc: 0x6A92DD52, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "ddp2_igs027a_japan.bin", offset: 0x0, size: 0x4000, crc: 0x742D34D2, bios: 0xFF },
        ] },
        RegionDef { name: "user1", size: 0x400000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "v100.u23", offset: 0x0, size: 0x20000, crc: 0x06C3DD29, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "t04801w064.u19", offset: 0x180000, size: 0x800000, crc: 0x6021C79E, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "a04801w064.u7", offset: 0x0, size: 0x800000, crc: 0x26DD4932, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "a04802w064.u8", offset: 0x800000, size: 0x800000, crc: 0x0E6BF7A9, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "b04801w064.u1", offset: 0x0, size: 0x800000, crc: 0x98DCE13A, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "w04801b032.u17", offset: 0x400000, size: 0x400000, crc: 0x60298536, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_DDP3: RomSetDef = RomSetDef { name: "ddp3", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "ddp3_bios.u37", offset: 0x0, size: 0x80000, crc: 0xB3CC5C8F, bios: 0xFF },
            Op::Load { kind: Load::Word16Swap, file: "ddp3_v101_16m.u36", offset: 0x100000, size: 0x200000, crc: 0xFBA2180E, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::NoDump { file: "ddp3_igs027a.bin" },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "cave_t04401w064.u19", offset: 0x180000, size: 0x800000, crc: 0x3A95F19C, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "cave_a04401w064.u7", offset: 0x0, size: 0x800000, crc: 0xED229794, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "cave_a04402w064.u8", offset: 0x800000, size: 0x800000, crc: 0x752167B0, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "cave_b04401w064.u1", offset: 0x0, size: 0x800000, crc: 0x17731C9D, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "cave_m04401b032.u17", offset: 0x400000, size: 0x400000, crc: 0x5A0DBD76, bios: 0xFF },
        ] },
        RegionDef { name: "sram", size: 0x20000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "ddp3_defaults.nv", offset: 0x0, size: 0x20000, crc: 0x571E96C0, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_DDPDOJ: RomSetDef = RomSetDef { name: "ddpdoj", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "ddp3_bios.u37", offset: 0x0, size: 0x80000, crc: 0xB3CC5C8F, bios: 0xFF },
            Op::Load { kind: Load::Word16Swap, file: "ddp3_v101.u36", offset: 0x100000, size: 0x200000, crc: 0x195B5C1E, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::NoDump { file: "ddp3_igs027a.bin" },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "cave_t04401w064.u19", offset: 0x180000, size: 0x800000, crc: 0x3A95F19C, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "cave_a04401w064.u7", offset: 0x0, size: 0x800000, crc: 0xED229794, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "cave_a04402w064.u8", offset: 0x800000, size: 0x800000, crc: 0x752167B0, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "cave_b04401w064.u1", offset: 0x0, size: 0x800000, crc: 0x17731C9D, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "cave_m04401b032.u17", offset: 0x400000, size: 0x400000, crc: 0x5A0DBD76, bios: 0xFF },
        ] },
        RegionDef { name: "sram", size: 0x20000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "ddp3_defaults.nv", offset: 0x0, size: 0x20000, crc: 0x571E96C0, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_DDPDOJA: RomSetDef = RomSetDef { name: "ddpdoja", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "ddp3_bios.u37", offset: 0x0, size: 0x80000, crc: 0xB3CC5C8F, bios: 0xFF },
            Op::Load { kind: Load::Word16Swap, file: "ddp3_d_d_1_0.u36", offset: 0x100000, size: 0x200000, crc: 0x5D3F85BA, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::NoDump { file: "ddp3_igs027a.bin" },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "cave_t04401w064.u19", offset: 0x180000, size: 0x800000, crc: 0x3A95F19C, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "cave_a04401w064.u7", offset: 0x0, size: 0x800000, crc: 0xED229794, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "cave_a04402w064.u8", offset: 0x800000, size: 0x800000, crc: 0x752167B0, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "cave_b04401w064.u1", offset: 0x0, size: 0x800000, crc: 0x17731C9D, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "cave_m04401b032.u17", offset: 0x400000, size: 0x400000, crc: 0x5A0DBD76, bios: 0xFF },
        ] },
        RegionDef { name: "sram", size: 0x20000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "ddp3_defaults.nv", offset: 0x0, size: 0x20000, crc: 0x571E96C0, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_DDPDOJB: RomSetDef = RomSetDef { name: "ddpdojb", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "ddp3_bios.u37", offset: 0x0, size: 0x80000, crc: 0xB3CC5C8F, bios: 0xFF },
            Op::Load { kind: Load::Word16Swap, file: "dd_v100.u36", offset: 0x100000, size: 0x200000, crc: 0x7DA0C1E4, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::NoDump { file: "ddp3_igs027a.bin" },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "cave_t04401w064.u19", offset: 0x180000, size: 0x800000, crc: 0x3A95F19C, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "cave_a04401w064.u7", offset: 0x0, size: 0x800000, crc: 0xED229794, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "cave_a04402w064.u8", offset: 0x800000, size: 0x800000, crc: 0x752167B0, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "cave_b04401w064.u1", offset: 0x0, size: 0x800000, crc: 0x17731C9D, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "cave_m04401b032.u17", offset: 0x400000, size: 0x400000, crc: 0x5A0DBD76, bios: 0xFF },
        ] },
        RegionDef { name: "sram", size: 0x20000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "ddp3_defaults.nv", offset: 0x0, size: 0x20000, crc: 0x571E96C0, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_DDPDOJP: RomSetDef = RomSetDef { name: "ddpdojp", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgmbios.u20.27c210", offset: 0x0, size: 0x20000, crc: 0x1D2A7C15, bios: 0xFF },
            Op::Load { kind: Load::Word16Swap, file: "ca008.cod_prom.u13.27c322", offset: 0x100000, size: 0x400000, crc: 0x2BA7FA3B, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "fnt_cg.0_cgrom0.u8.27c322", offset: 0x180000, size: 0x400000, crc: 0x1805E198, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "fnt_cg.1_cgrom1.u10.27c322", offset: 0x580000, size: 0x400000, crc: 0xF06CE99C, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "sp_cg.0_imcs0.u11.27c322", offset: 0x0, size: 0x400000, crc: 0xC66BDD8E, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "sp_cg.1_imcs1.u13.27c322", offset: 0x400000, size: 0x400000, crc: 0xD30EAC89, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "sp_cg.2_imcs2.u15.27c322", offset: 0x800000, size: 0x400000, crc: 0xF31B010E, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "sp_cg.3_imcs3.u17.27c322", offset: 0xc00000, size: 0x400000, crc: 0x01EC23F5, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "sp_mp.0_bitcs0.u5.27c322", offset: 0x0, size: 0x400000, crc: 0xE30494A4, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "sp_mp.1_bitcs1.u6.27c322", offset: 0x400000, size: 0x400000, crc: 0x0239DAEC, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "sndmask.rom_mcs1.u3.27c322", offset: 0x400000, size: 0x400000, crc: 0x5A0DBD76, bios: 0xFF },
        ] },
        RegionDef { name: "sram", size: 0x20000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "ddp3_defaults.nv", offset: 0x0, size: 0x20000, crc: 0x571E96C0, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_DDPDOJBLK: RomSetDef = RomSetDef { name: "ddpdojblk", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "ddp3_bios.u37", offset: 0x0, size: 0x80000, crc: 0xB3CC5C8F, bios: 0xFF },
            Op::Load { kind: Load::Word16Swap, file: "ddb10_10_8_434f.u45", offset: 0x100000, size: 0x200000, crc: 0xD21561DB, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::NoDump { file: "ddp3_igs027a.bin" },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "cave_t04401w064.u19", offset: 0x180000, size: 0x800000, crc: 0x3A95F19C, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "cave_a04401w064.u7", offset: 0x0, size: 0x800000, crc: 0xED229794, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "cave_a04402w064.u8", offset: 0x800000, size: 0x800000, crc: 0x752167B0, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "cave_b04401w064.u1", offset: 0x0, size: 0x800000, crc: 0x17731C9D, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "cave_m04401b032.u17", offset: 0x400000, size: 0x400000, crc: 0x5A0DBD76, bios: 0xFF },
        ] },
        RegionDef { name: "sram", size: 0x20000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "ddp3blk_defaults.nv", offset: 0x0, size: 0x20000, crc: 0xC2282720, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_DDPDOJBLKA: RomSetDef = RomSetDef { name: "ddpdojblka", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "ddp3_bios.u37", offset: 0x0, size: 0x80000, crc: 0xB3CC5C8F, bios: 0xFF },
            Op::Load { kind: Load::Word16Swap, file: "ddb_1dot.u45", offset: 0x100000, size: 0x200000, crc: 0x265F26CD, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::NoDump { file: "ddp3_igs027a.bin" },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "cave_t04401w064.u19", offset: 0x180000, size: 0x800000, crc: 0x3A95F19C, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "cave_a04401w064.u7", offset: 0x0, size: 0x800000, crc: 0xED229794, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "cave_a04402w064.u8", offset: 0x800000, size: 0x800000, crc: 0x752167B0, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "cave_b04401w064.u1", offset: 0x0, size: 0x800000, crc: 0x17731C9D, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "cave_m04401b032.u17", offset: 0x400000, size: 0x400000, crc: 0x5A0DBD76, bios: 0xFF },
        ] },
        RegionDef { name: "sram", size: 0x20000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "ddp3blk_defaults.nv", offset: 0x0, size: 0x20000, crc: 0xA1651904, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_DDPDOJBLKB: RomSetDef = RomSetDef { name: "ddpdojblkb", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "ddp3_bios.u37", offset: 0x0, size: 0x80000, crc: 0xB3CC5C8F, bios: 0xFF },
            Op::Load { kind: Load::Word16Swap, file: "ddb10.u45", offset: 0x100000, size: 0x200000, crc: 0x72B35510, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::NoDump { file: "ddp3_igs027a.bin" },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "cave_t04401w064.u19", offset: 0x180000, size: 0x800000, crc: 0x3A95F19C, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "cave_a04401w064.u7", offset: 0x0, size: 0x800000, crc: 0xED229794, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "cave_a04402w064.u8", offset: 0x800000, size: 0x800000, crc: 0x752167B0, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "cave_b04401w064.u1", offset: 0x0, size: 0x800000, crc: 0x17731C9D, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "cave_m04401b032.u17", offset: 0x400000, size: 0x400000, crc: 0x5A0DBD76, bios: 0xFF },
        ] },
        RegionDef { name: "sram", size: 0x20000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "ddp3blk_defaults.nv", offset: 0x0, size: 0x20000, crc: 0xA1651904, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_DDPDOJBLKBL: RomSetDef = RomSetDef { name: "ddpdojblkbl", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "ddp_doj_u1.bin", offset: 0x100000, size: 0x400000, crc: 0xEB4AB06A, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "kovsh_v100_china.asic", offset: 0x0, size: 0x4000, crc: 0x0F09A5C1, bios: 0xFF },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "t04401w064.u19", offset: 0x180000, size: 0x800000, crc: 0x3A95F19C, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "a04401w064.u7", offset: 0x0, size: 0x800000, crc: 0xED229794, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "a04402w064.u8", offset: 0x800000, size: 0x800000, crc: 0x752167B0, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "b04401w064_corrupt.u1", offset: 0x0, size: 0x800000, crc: 0x8CBFF066, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "m04401b032.u17", offset: 0x400000, size: 0x400000, crc: 0x5A0DBD76, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_KOVBL: RomSetDef = RomSetDef { name: "kovbl", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "prg1.29f1610ml", offset: 0x100000, size: 0x200000, crc: 0xE74FCC47, bios: 0xFF },
            Op::Load { kind: Load::Word16Swap, file: "prg2.am27c4096", offset: 0x300000, size: 0x80000, crc: 0x7B3577DC, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::NoDump { file: "kov_igs027a.bin" },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "t0600a 1610", offset: 0x180000, size: 0x200000, crc: 0x64E406A1, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "t0600b 1610", offset: 0x380000, size: 0x200000, crc: 0x26591209, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "t0600c 1610", offset: 0x580000, size: 0x200000, crc: 0x461DC80C, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "t0600d 1610", offset: 0x780000, size: 0x200000, crc: 0xF7E6B529, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a0600.u2", offset: 0x0, size: 0x800000, crc: 0xD8167834, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0601.u4", offset: 0x800000, size: 0x800000, crc: 0xFF7A4373, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0602.u6", offset: 0x1000000, size: 0x800000, crc: 0xE7A32959, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0603.u9", offset: 0x1800000, size: 0x400000, crc: 0xEC31ABDA, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b0600.u5", offset: 0x0, size: 0x800000, crc: 0x7D3CD059, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b0601.u7", offset: 0x800000, size: 0x400000, crc: 0xA0BB1C2F, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m0600.u3", offset: 0x400000, size: 0x400000, crc: 0x3ADA4FD6, bios: 0xFF },
        ] },
] };
/// Régions ignorées : (aucune)
pub const RS_KOVPLUSBL: RomSetDef = RomSetDef { name: "kovplusbl", regions: &[
        RegionDef { name: "maincpu", size: 0x600000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Word16Swap, file: "pgm_p02s.u20", offset: 0x0, size: 0x20000, crc: 0x78C15FA2, bios: 0 },
            Op::Load { kind: Load::Word16Swap, file: "pgm_p01s.u20", offset: 0x0, size: 0x20000, crc: 0xE42B166E, bios: 1 },
            Op::Load { kind: Load::Word16Swap, file: "prg1.29f1610ml", offset: 0x100000, size: 0x200000, crc: 0x35806D1B, bios: 0xFF },
            Op::Load { kind: Load::Word16Swap, file: "prg2.am27c4096", offset: 0x300000, size: 0x80000, crc: 0x7B3577DC, bios: 0xFF },
        ] },
        RegionDef { name: "prot", size: 0x4000, fill: 0x0, ops: &[
            Op::NoDump { file: "kov_igs027a.bin" },
        ] },
        RegionDef { name: "igs023", size: 0xa00000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_t01s.rom", offset: 0x0, size: 0x200000, crc: 0x1A7123A0, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "t0600a 1610", offset: 0x180000, size: 0x200000, crc: 0x64E406A1, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "t0600b 1610", offset: 0x380000, size: 0x200000, crc: 0x26591209, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "t0600c 1610", offset: 0x580000, size: 0x200000, crc: 0x461DC80C, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "t0600d 1610", offset: 0x780000, size: 0x200000, crc: 0xF7E6B529, bios: 0xFF },
        ] },
        RegionDef { name: "sprcol", size: 0x2000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_a0600.u2", offset: 0x0, size: 0x800000, crc: 0xD8167834, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0601.u4", offset: 0x800000, size: 0x800000, crc: 0xFF7A4373, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0602.u6", offset: 0x1000000, size: 0x800000, crc: 0xE7A32959, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_a0603.u9", offset: 0x1800000, size: 0x400000, crc: 0xEC31ABDA, bios: 0xFF },
        ] },
        RegionDef { name: "sprmask", size: 0x1000000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_b0600.u5", offset: 0x0, size: 0x800000, crc: 0x7D3CD059, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_b0601.u7", offset: 0x800000, size: 0x400000, crc: 0xA0BB1C2F, bios: 0xFF },
        ] },
        RegionDef { name: "ics", size: 0x800000, fill: 0x0, ops: &[
            Op::Load { kind: Load::Byte, file: "pgm_m01s.rom", offset: 0x0, size: 0x200000, crc: 0x45AE7159, bios: 0xFF },
            Op::Load { kind: Load::Byte, file: "pgm_m0600.u3", offset: 0x400000, size: 0x400000, crc: 0x3ADA4FD6, bios: 0xFF },
        ] },
] };

/// Lignes GAME de pgm.cpp, dans l'ordre : (nom, parent, config machine, ports d'entrée, init, rotation, constructeur, titre, drapeaux).
pub static GAMES: &[GameInfo] = &[
    GameInfo { name: "pgm", parent: "", machine: "pgm", input: "pgm", init: "init_pgm", rotation: 0, maker: "IGS", title: "PGM (Polygame Master) System BIOS", not_working: false, romset: &RS_PGM },
    GameInfo { name: "orlegend", parent: "pgm", machine: "pgm_asic3", input: "orlegend", init: "init_orlegend", rotation: 0, maker: "IGS", title: "Oriental Legend / Xiyou Shi E Zhuan (ver. 126)", not_working: false, romset: &RS_ORLEGEND },
    GameInfo { name: "orlegende", parent: "orlegend", machine: "pgm_asic3", input: "orlegend", init: "init_orlegend", rotation: 0, maker: "IGS", title: "Oriental Legend / Xiyou Shi E Zhuan (ver. 112)", not_working: false, romset: &RS_ORLEGENDE },
    GameInfo { name: "orlegendc", parent: "orlegend", machine: "pgm_asic3", input: "orlegend", init: "init_orlegend", rotation: 0, maker: "IGS", title: "Oriental Legend / Xiyou Shi E Zhuan (ver. 112, Chinese Board)", not_working: false, romset: &RS_ORLEGENDC },
    GameInfo { name: "orlegendca", parent: "orlegend", machine: "pgm_asic3", input: "orlegend", init: "init_orlegend", rotation: 0, maker: "IGS", title: "Oriental Legend / Xiyou Shi E Zhuan (ver. ???, Chinese Board)", not_working: false, romset: &RS_ORLEGENDCA },
    GameInfo { name: "orlegend111c", parent: "orlegend", machine: "pgm_asic3", input: "orlegend", init: "init_orlegend", rotation: 0, maker: "IGS", title: "Oriental Legend / Xiyou Shi E Zhuan (ver. 111, Chinese Board)", not_working: false, romset: &RS_ORLEGEND111C },
    GameInfo { name: "orlegend111t", parent: "orlegend", machine: "pgm_asic3", input: "orlegendt", init: "init_orlegend", rotation: 0, maker: "IGS", title: "Oriental Legend / Xiyou Shi E Zhuan (ver. 111, Taiwanese Board)", not_working: false, romset: &RS_ORLEGEND111T },
    GameInfo { name: "orlegend111k", parent: "orlegend", machine: "pgm_asic3", input: "orlegendk", init: "init_orlegend", rotation: 0, maker: "IGS", title: "Oriental Legend / Xiyou Shi E Zhuan (ver. 111, Korean Board)", not_working: false, romset: &RS_ORLEGEND111K },
    GameInfo { name: "orlegend105t", parent: "orlegend", machine: "pgm_asic3", input: "orlegendt", init: "init_orlegend", rotation: 0, maker: "IGS", title: "Oriental Legend / Xiyou Shi E Zhuan (ver. 105, Taiwanese Board)", not_working: false, romset: &RS_ORLEGEND105T },
    GameInfo { name: "orlegend105k", parent: "orlegend", machine: "pgm_asic3", input: "orlegendk", init: "init_orlegend", rotation: 0, maker: "IGS", title: "Oriental Legend / Xiyou Shi E Zhuan (ver. 105, Korean Board)", not_working: false, romset: &RS_ORLEGEND105K },
    GameInfo { name: "drgw2", parent: "pgm", machine: "pgm_012_025_drgw2", input: "pgm", init: "init_drgw2", rotation: 0, maker: "IGS", title: "Dragon World II (ver. 110X, Export)", not_working: false, romset: &RS_DRGW2 },
    GameInfo { name: "drgw2100x", parent: "drgw2", machine: "pgm_012_025_drgw2", input: "pgm", init: "init_dw2v100x", rotation: 0, maker: "IGS", title: "Dragon World II (ver. 100X, Export)", not_working: false, romset: &RS_DRGW2100X },
    GameInfo { name: "drgw2100j", parent: "drgw2", machine: "pgm_012_025_drgw2", input: "pgm", init: "init_drgw2j", rotation: 0, maker: "IGS (Alta license)", title: "Chuugokuryuu II (ver. 100J, Japan)", not_working: false, romset: &RS_DRGW2100J },
    GameInfo { name: "drgw2101c", parent: "drgw2", machine: "pgm_012_025_drgw2", input: "pgm", init: "init_drgw2c101", rotation: 0, maker: "IGS", title: "Zhongguo Long II (ver. 101C, China)", not_working: false, romset: &RS_DRGW2101C },
    GameInfo { name: "drgw2100c", parent: "drgw2", machine: "pgm_012_025_drgw2", input: "pgm", init: "init_drgw2c", rotation: 0, maker: "IGS", title: "Zhongguo Long II (ver. 100C, China)", not_working: false, romset: &RS_DRGW2100C },
    GameInfo { name: "drgw2100hk", parent: "drgw2", machine: "pgm_012_025_drgw2", input: "pgm", init: "init_drgw2hk", rotation: 0, maker: "IGS", title: "Dungfong Zi Zyu II (ver. 100H, Hong Kong)", not_working: true, romset: &RS_DRGW2100HK },
    GameInfo { name: "killbld", parent: "pgm", machine: "pgm_022_025_killbld", input: "killbld", init: "init_killbld", rotation: 0, maker: "IGS", title: "The Killing Blade / Ao Jian Kuang Dao (ver. 109, Chinese Board)", not_working: false, romset: &RS_KILLBLD },
    GameInfo { name: "killbld104", parent: "killbld", machine: "pgm_022_025_killbld", input: "killbld", init: "init_killbld", rotation: 0, maker: "IGS", title: "The Killing Blade / Ao Jian Kuang Dao (ver. 104)", not_working: false, romset: &RS_KILLBLD104 },
    GameInfo { name: "killbld106", parent: "killbld", machine: "pgm_022_025_killbld", input: "killbld", init: "init_killbld", rotation: 0, maker: "IGS", title: "The Killing Blade / Ao Jian Kuang Dao (ver. 106)", not_working: false, romset: &RS_KILLBLD106 },
    GameInfo { name: "killbld100", parent: "killbld", machine: "pgm_022_025_killbld", input: "killbld", init: "init_killbld", rotation: 0, maker: "IGS", title: "The Killing Blade / Ao Jian Kuang Dao (ver. 100)", not_working: false, romset: &RS_KILLBLD100 },
    GameInfo { name: "drgw3", parent: "pgm", machine: "pgm_022_025_dw3", input: "dw3", init: "init_drgw3", rotation: 0, maker: "IGS", title: "Dragon World 3 / Zhongguo Long 3 / Dungfong Zi Zyu 3 / Chuugokuryuu 3 Special (ver. 106)", not_working: false, romset: &RS_DRGW3 },
    GameInfo { name: "drgw3105", parent: "drgw3", machine: "pgm_022_025_dw3", input: "dw3", init: "init_drgw3", rotation: 0, maker: "IGS", title: "Dragon World 3 / Zhongguo Long 3 / Dungfong Zi Zyu 3 / Chuugokuryuu 3 Special (ver. 105)", not_working: false, romset: &RS_DRGW3105 },
    GameInfo { name: "drgw3103", parent: "drgw3", machine: "pgm_022_025_dw3", input: "dw3", init: "init_drgw3", rotation: 0, maker: "IGS", title: "Chuugokuryuu 3 Special (Japan, ver. 103)", not_working: false, romset: &RS_DRGW3103 },
    GameInfo { name: "drgw3100", parent: "drgw3", machine: "pgm_022_025_dw3", input: "dw3j", init: "init_drgw3", rotation: 0, maker: "IGS", title: "Chuugokuryuu 3 Special (Japan, ver. 100)", not_working: false, romset: &RS_DRGW3100 },
    GameInfo { name: "dwex", parent: "pgm", machine: "pgm_022_025_dw3", input: "dw3", init: "init_drgw3", rotation: 0, maker: "IGS", title: "Dragon World 3 EX / Zhongguo Long 3 EX / Dungfong Zi Zyu 3 EX / Chuugokuryuu 3 EX (ver. 100)", not_working: false, romset: &RS_DWEX },
    GameInfo { name: "dwex101cn", parent: "dwex", machine: "pgm_022_025_dw3", input: "dw3", init: "init_drgw3", rotation: 0, maker: "IGS", title: "Dragon World 3 EX / Zhongguo Long 3 EX / Dungfong Zi Zyu 3 EX / Chuugokuryuu 3 EX (ver. 101CN)", not_working: false, romset: &RS_DWEX101CN },
    GameInfo { name: "photoy2k", parent: "pgm", machine: "pgm_arm_type1", input: "photoy2k", init: "init_photoy2k", rotation: 0, maker: "IGS", title: "Photo Y2K / Chaoji Bi Yi Bi / Dajia Lai Zhao Cha / Real and Fake (ver. 105)", not_working: false, romset: &RS_PHOTOY2K },
    GameInfo { name: "photoy2k104", parent: "photoy2k", machine: "pgm_arm_type1", input: "photoy2k", init: "init_photoy2k", rotation: 0, maker: "IGS", title: "Photo Y2K / Chaoji Bi Yi Bi / Dajia Lai Zhao Cha / Real and Fake (ver. 104)", not_working: false, romset: &RS_PHOTOY2K104 },
    GameInfo { name: "photoy2k103j", parent: "photoy2k", machine: "pgm_arm_type1", input: "photoy2kj", init: "init_photoy2k", rotation: 0, maker: "IGS", title: "Photo Y2K / Chaoji Bi Yi Bi / Dajia Lai Zhao Cha / Real and Fake (ver. 103, Japanese Board)", not_working: false, romset: &RS_PHOTOY2K103J },
    GameInfo { name: "photoy2k102j", parent: "photoy2k", machine: "pgm_arm_type1", input: "photoy2k", init: "init_photoy2k", rotation: 0, maker: "IGS", title: "Photo Y2K / Chaoji Bi Yi Bi / Dajia Lai Zhao Cha / Real and Fake (ver. 102, Japanese Board)", not_working: false, romset: &RS_PHOTOY2K102J },
    GameInfo { name: "kovsh", parent: "pgm", machine: "pgm_arm_type1", input: "kovsh", init: "init_kovsh", rotation: 0, maker: "IGS", title: "Knights of Valour Super Heroes / Sanguo Zhan Ji Fengyun Zaiqi / Sangoku Senki Super Heroes (ver. 104, CN)", not_working: false, romset: &RS_KOVSH },
    GameInfo { name: "kovsh103", parent: "kovsh", machine: "pgm_arm_type1", input: "kovsh", init: "init_kovsh", rotation: 0, maker: "IGS", title: "Knights of Valour Super Heroes / Sanguo Zhan Ji Fengyun Zaiqi / Sangoku Senki Super Heroes (ver. 103, CN)", not_working: false, romset: &RS_KOVSH103 },
    GameInfo { name: "kovsh102", parent: "kovsh", machine: "pgm_arm_type1", input: "kovsh", init: "init_kovsh", rotation: 0, maker: "IGS", title: "Knights of Valour Super Heroes / Sanguo Zhan Ji Fengyun Zaiqi / Sangoku Senki Super Heroes (ver. 102, CN)", not_working: false, romset: &RS_KOVSH102 },
    GameInfo { name: "kovsh101", parent: "kovsh", machine: "pgm_arm_type1", input: "kovsh", init: "init_kovsh", rotation: 0, maker: "IGS", title: "Knights of Valour Super Heroes / Sanguo Zhan Ji Fengyun Zaiqi / Sangoku Senki Super Heroes (ver. 101, CN)", not_working: false, romset: &RS_KOVSH101 },
    GameInfo { name: "kovsh100", parent: "kovsh", machine: "pgm_arm_type1", input: "kovsh", init: "init_kovsh", rotation: 0, maker: "IGS", title: "Knights of Valour Super Heroes / Sanguo Zhan Ji Fengyun Zaiqi / Sangoku Senki Super Heroes (ver. 100, CN)", not_working: false, romset: &RS_KOVSH100 },
    GameInfo { name: "kovqhsgs", parent: "kovsh", machine: "pgm_arm_type1", input: "kovsh", init: "init_kovqhsgs", rotation: 0, maker: "bootleg (WDF)", title: "Quanhuang Sanguo Tebie Ban (bootleg of Knights of Valour Super Heroes, V303CN, Nov 21 2008 19:03:49)", not_working: false, romset: &RS_KOVQHSGS },
    GameInfo { name: "kov2", parent: "pgm", machine: "pgm_arm_type2", input: "kov2", init: "init_kov2", rotation: 0, maker: "IGS", title: "Knights of Valour 2 / Sanguo Zhan Ji 2 / Sangoku Senki 2 (ver. 107, 102, 100HK)", not_working: false, romset: &RS_KOV2 },
    GameInfo { name: "kov2106", parent: "kov2", machine: "pgm_arm_type2", input: "kov2", init: "init_kov2", rotation: 0, maker: "IGS", title: "Knights of Valour 2 / Sanguo Zhan Ji 2 / Sangoku Senki 2 (ver. 106, 102, 100HK)", not_working: false, romset: &RS_KOV2106 },
    GameInfo { name: "kov2104", parent: "kov2", machine: "pgm_arm_type2", input: "kov2", init: "init_kov2", rotation: 0, maker: "IGS", title: "Knights of Valour 2 / Sanguo Zhan Ji 2 / Sangoku Senki 2 (ver. 104, 102, 100HK)", not_working: false, romset: &RS_KOV2104 },
    GameInfo { name: "kov2103", parent: "kov2", machine: "pgm_arm_type2", input: "kov2", init: "init_kov2", rotation: 0, maker: "IGS", title: "Knights of Valour 2 / Sanguo Zhan Ji 2 / Sangoku Senki 2 (ver. 103, 101, 100HK)", not_working: false, romset: &RS_KOV2103 },
    GameInfo { name: "kov21022", parent: "kov2", machine: "pgm_arm_type2", input: "kov2", init: "init_kov2", rotation: 0, maker: "IGS", title: "Knights of Valour 2 / Sanguo Zhan Ji 2 / Sangoku Senki 2 (ver. 102, 102, 100HK)", not_working: false, romset: &RS_KOV21022 },
    GameInfo { name: "kov2102", parent: "kov2", machine: "pgm_arm_type2", input: "kov2", init: "init_kov2", rotation: 0, maker: "IGS", title: "Knights of Valour 2 / Sanguo Zhan Ji 2 / Sangoku Senki 2 (ver. 102, 101, 100HK)", not_working: false, romset: &RS_KOV2102 },
    GameInfo { name: "kov2101", parent: "kov2", machine: "pgm_arm_type2", input: "kov2", init: "init_kov2", rotation: 0, maker: "IGS", title: "Knights of Valour 2 / Sanguo Zhan Ji 2 / Sangoku Senki 2 (ver. 101, 101, 100HK)", not_working: false, romset: &RS_KOV2101 },
    GameInfo { name: "kov2100", parent: "kov2", machine: "pgm_arm_type2", input: "kov2", init: "init_kov2", rotation: 0, maker: "IGS", title: "Knights of Valour 2 / Sanguo Zhan Ji 2 / Sangoku Senki 2 (ver. 100, 100, 100HK)", not_working: false, romset: &RS_KOV2100 },
    GameInfo { name: "kov2p", parent: "pgm", machine: "pgm_arm_type2", input: "kov2", init: "init_kov2p", rotation: 0, maker: "IGS", title: "Knights of Valour 2 Plus - Nine Dragons / Sanguo Zhan Ji 2 Qunxiong Zhengba / Sanguo Zhan Ji 2 Feilong Zai Tian / Sangoku Senki Busyou Souha (ver. M205XX, 200, 100CN)", not_working: false, romset: &RS_KOV2P },
    GameInfo { name: "kov2p204", parent: "kov2p", machine: "pgm_arm_type2", input: "kov2", init: "init_kov2p", rotation: 0, maker: "IGS", title: "Knights of Valour 2 Plus - Nine Dragons / Sanguo Zhan Ji 2 Qunxiong Zhengba / Sanguo Zhan Ji 2 Feilong Zai Tian / Sangoku Senki Busyou Souha (ver. M204XX, 200, 100CN)", not_working: false, romset: &RS_KOV2P204 },
    GameInfo { name: "kov2p203", parent: "kov2p", machine: "pgm_arm_type2", input: "kov2", init: "init_kov2p", rotation: 0, maker: "IGS", title: "Knights of Valour 2 Plus - Nine Dragons / Sanguo Zhan Ji 2 Qunxiong Zhengba / Sanguo Zhan Ji 2 Feilong Zai Tian / Sangoku Senki Busyou Souha (ver. M203XX, 200, 100CN)", not_working: false, romset: &RS_KOV2P203 },
    GameInfo { name: "kov2p202", parent: "kov2p", machine: "pgm_arm_type2", input: "kov2", init: "init_kov2p", rotation: 0, maker: "IGS", title: "Knights of Valour 2 Plus - Nine Dragons / Sanguo Zhan Ji 2 Qunxiong Zhengba / Sanguo Zhan Ji 2 Feilong Zai Tian / Sangoku Senki Busyou Souha (ver. M202XX, 200, 100CN)", not_working: false, romset: &RS_KOV2P202 },
    GameInfo { name: "kov2p200", parent: "kov2p", machine: "pgm_arm_type2", input: "kov2", init: "init_kov2p", rotation: 0, maker: "IGS", title: "Knights of Valour 2 Plus - Nine Dragons / Sanguo Zhan Ji 2 Qunxiong Zhengba / Sanguo Zhan Ji 2 Feilong Zai Tian / Sangoku Senki Busyou Souha (ver. M200XX, 200, 100CN)", not_working: false, romset: &RS_KOV2P200 },
    GameInfo { name: "martmast", parent: "pgm", machine: "pgm_arm_type2_22m", input: "martmast", init: "init_martmast", rotation: 0, maker: "IGS", title: "Martial Masters / Xing Yi Quan (ver. 104, 102, 102US)", not_working: false, romset: &RS_MARTMAST },
    GameInfo { name: "martmast104c", parent: "martmast", machine: "pgm_arm_type2_22m", input: "martmast", init: "init_martmast", rotation: 0, maker: "IGS", title: "Martial Masters / Xing Yi Quan (ver. 104, 102, 101CN)", not_working: false, romset: &RS_MARTMAST104C },
    GameInfo { name: "martmast103c", parent: "martmast", machine: "pgm_arm_type2_22m", input: "martmast", init: "init_martmast", rotation: 0, maker: "IGS", title: "Martial Masters / Xing Yi Quan (ver. 103, 102, 101CN)", not_working: false, romset: &RS_MARTMAST103C },
    GameInfo { name: "martmast102c", parent: "martmast", machine: "pgm_arm_type2_22m", input: "martmast", init: "init_martmast", rotation: 0, maker: "IGS", title: "Martial Masters / Xing Yi Quan (ver. 102, 101, 101CN)", not_working: false, romset: &RS_MARTMAST102C },
    GameInfo { name: "ddp2", parent: "pgm", machine: "pgm_arm_type2", input: "pgm", init: "init_ddp2", rotation: 270, maker: "IGS", title: "DoDonPachi II - Bee Storm (World, ver. 102)", not_working: false, romset: &RS_DDP2 },
    GameInfo { name: "ddp2101", parent: "ddp2", machine: "pgm_arm_type2", input: "pgm", init: "init_ddp2", rotation: 270, maker: "IGS", title: "DoDonPachi II - Bee Storm (World, ver. 101)", not_working: false, romset: &RS_DDP2101 },
    GameInfo { name: "ddp2100", parent: "ddp2", machine: "pgm_arm_type2", input: "pgm", init: "init_ddp2", rotation: 270, maker: "IGS", title: "DoDonPachi II - Bee Storm (World, ver. 100)", not_working: false, romset: &RS_DDP2100 },
    GameInfo { name: "ddp2hk", parent: "ddp2", machine: "pgm_arm_type2", input: "pgm", init: "init_ddp2", rotation: 270, maker: "IGS", title: "DoDonPachi II - Fung Bou (Hong Kong, ver. 102)", not_working: false, romset: &RS_DDP2HK },
    GameInfo { name: "ddp2101hk", parent: "ddp2", machine: "pgm_arm_type2", input: "pgm", init: "init_ddp2", rotation: 270, maker: "IGS", title: "DoDonPachi II - Fung Bou (Hong Kong, ver. 101)", not_working: false, romset: &RS_DDP2101HK },
    GameInfo { name: "ddp2100hk", parent: "ddp2", machine: "pgm_arm_type2", input: "pgm", init: "init_ddp2", rotation: 270, maker: "IGS", title: "DoDonPachi II - Fung Bou (Hong Kong, ver. 100)", not_working: false, romset: &RS_DDP2100HK },
    GameInfo { name: "ddp2k", parent: "ddp2", machine: "pgm_arm_type2", input: "pgm", init: "init_ddp2", rotation: 270, maker: "IGS", title: "DoDonPachi II - Bee Storm (Korea, ver. 102)", not_working: false, romset: &RS_DDP2K },
    GameInfo { name: "ddp2101k", parent: "ddp2", machine: "pgm_arm_type2", input: "pgm", init: "init_ddp2", rotation: 270, maker: "IGS", title: "DoDonPachi II - Bee Storm (Korea, ver. 101)", not_working: false, romset: &RS_DDP2101K },
    GameInfo { name: "ddp2100k", parent: "ddp2", machine: "pgm_arm_type2", input: "pgm", init: "init_ddp2", rotation: 270, maker: "IGS", title: "DoDonPachi II - Bee Storm (Korea, ver. 100)", not_working: false, romset: &RS_DDP2100K },
    GameInfo { name: "ddp2j", parent: "ddp2", machine: "pgm_arm_type2", input: "pgm", init: "init_ddp2", rotation: 270, maker: "IGS (Cave license)", title: "DoDonPachi II (Japan, ver. 102)", not_working: false, romset: &RS_DDP2J },
    GameInfo { name: "ddp2101j", parent: "ddp2", machine: "pgm_arm_type2", input: "pgm", init: "init_ddp2", rotation: 270, maker: "IGS (Cave license)", title: "DoDonPachi II (Japan, ver. 101)", not_working: false, romset: &RS_DDP2101J },
    GameInfo { name: "ddp2100j", parent: "ddp2", machine: "pgm_arm_type2", input: "pgm", init: "init_ddp2", rotation: 270, maker: "IGS (Cave license)", title: "DoDonPachi II (Japan, ver. 100)", not_working: false, romset: &RS_DDP2100J },
    GameInfo { name: "ddp2t", parent: "ddp2", machine: "pgm_arm_type2", input: "pgm", init: "init_ddp2", rotation: 270, maker: "IGS", title: "DoDonPachi - Feng Bao (Taiwan, ver. 102)", not_working: false, romset: &RS_DDP2T },
    GameInfo { name: "ddp2101t", parent: "ddp2", machine: "pgm_arm_type2", input: "pgm", init: "init_ddp2", rotation: 270, maker: "IGS", title: "DoDonPachi - Feng Bao (Taiwan, ver. 101)", not_working: false, romset: &RS_DDP2101T },
    GameInfo { name: "ddp2100t", parent: "ddp2", machine: "pgm_arm_type2", input: "pgm", init: "init_ddp2", rotation: 270, maker: "IGS", title: "DoDonPachi - Feng Bao (Taiwan, ver. 100)", not_working: false, romset: &RS_DDP2100T },
    GameInfo { name: "ddp2c", parent: "ddp2", machine: "pgm_arm_type2", input: "pgm", init: "init_ddp2", rotation: 270, maker: "IGS", title: "DoDonPachi - Feng Bao (China, ver. 102)", not_working: false, romset: &RS_DDP2C },
    GameInfo { name: "ddp2101c", parent: "ddp2", machine: "pgm_arm_type2", input: "pgm", init: "init_ddp2", rotation: 270, maker: "IGS", title: "DoDonPachi - Feng Bao (China, ver. 101)", not_working: false, romset: &RS_DDP2101C },
    GameInfo { name: "ddp2100c", parent: "ddp2", machine: "pgm_arm_type2", input: "pgm", init: "init_ddp2", rotation: 270, maker: "IGS", title: "DoDonPachi - Feng Bao (China, ver. 100)", not_working: false, romset: &RS_DDP2100C },
    GameInfo { name: "dw2001", parent: "pgm", machine: "pgm_arm_type2_22m", input: "dw2001", init: "init_dw2001", rotation: 0, maker: "IGS", title: "Chuugokuryuu 2001 [Dragon World 2001] (V100 02/21/01 16:05:16, Japan)", not_working: false, romset: &RS_DW2001 },
    GameInfo { name: "dwpc", parent: "pgm", machine: "pgm_arm_type2_22m", input: "dw2001", init: "init_dwpc", rotation: 0, maker: "IGS", title: "Zhongguo Long Pretty Chance [Dragon World Pretty Chance] (V110 03/19/02 11:13:16, China)", not_working: false, romset: &RS_DWPC },
    GameInfo { name: "dwpc101j", parent: "dwpc", machine: "pgm_arm_type2_22m", input: "dw2001", init: "init_dwpc101j", rotation: 0, maker: "IGS", title: "Chuugokuryuu Pretty Chance [Dragon World Pretty Chance] (V101 09/26/01 10:23:26, Japan)", not_working: false, romset: &RS_DWPC101J },
    GameInfo { name: "dmnfrnt", parent: "pgm", machine: "pgm_arm_type3_22m", input: "pgm", init: "init_dmnfrnt", rotation: 0, maker: "IGS", title: "Demon Front / Moyu Zhanxian (68k label V105, ROM M105XX 08/05/02) (ARM label V105, ROM 08/05/02 S105XX)", not_working: false, romset: &RS_DMNFRNT },
    GameInfo { name: "dmnfrnt103", parent: "dmnfrnt", machine: "pgm_arm_type3_22m", input: "pgm", init: "init_dmnfrnt", rotation: 0, maker: "IGS", title: "Demon Front / Moyu Zhanxian (68k label V103, ROM M103XX 07/05/02) (ARM label V103, ROM 07/05/02 S103XX)", not_working: false, romset: &RS_DMNFRNT103 },
    GameInfo { name: "dmnfrnt102", parent: "dmnfrnt", machine: "pgm_arm_type3_22m", input: "pgm", init: "init_dmnfrnt", rotation: 0, maker: "IGS", title: "Demon Front / Moyu Zhanxian (68k label V102, ROM M102XX 06/19/02) (ARM label V102, ROM 05/24/02 S101XX)", not_working: false, romset: &RS_DMNFRNT102 },
    GameInfo { name: "dmnfrntpcb", parent: "dmnfrnt", machine: "pgm_arm_type3_24m", input: "pgm", init: "init_dmnfrnt", rotation: 0, maker: "IGS", title: "Demon Front V1.1 / Moyu Zhanxian V1.1 (68k label V107KR, ROM M107KR 11/03/03) (ARM label V106KR, ROM 10/16/03 S106KR) (JAMMA PCB)", not_working: true, romset: &RS_DMNFRNTPCB },
    GameInfo { name: "ddp3", parent: "", machine: "pgm_arm_type1_cave", input: "ddp3", init: "init_ddp3", rotation: 270, maker: "Cave (AMI license)", title: "DoDonPachi III (World, 2002.05.15 Master Ver)", not_working: false, romset: &RS_DDP3 },
    GameInfo { name: "ddpdoj", parent: "ddp3", machine: "pgm_arm_type1_cave", input: "ddp3", init: "init_ddp3", rotation: 270, maker: "Cave (AMI license)", title: "DoDonPachi Dai-Ou-Jou (Japan, 2002.04.05.Master Ver, 68k Label V101)", not_working: false, romset: &RS_DDPDOJ },
    GameInfo { name: "ddpdoja", parent: "ddp3", machine: "pgm_arm_type1_cave", input: "ddp3", init: "init_ddp3", rotation: 270, maker: "Cave (AMI license)", title: "DoDonPachi Dai-Ou-Jou (Japan, 2002.04.05.Master Ver, 68k Label V100)", not_working: false, romset: &RS_DDPDOJA },
    GameInfo { name: "ddpdojb", parent: "ddp3", machine: "pgm_arm_type1_cave", input: "ddp3", init: "init_ddp3", rotation: 270, maker: "Cave (AMI license)", title: "DoDonPachi Dai-Ou-Jou (Japan, 2002.04.05 Master Ver)", not_working: false, romset: &RS_DDPDOJB },
    GameInfo { name: "ddpdojp", parent: "ddp3", machine: "pgm", input: "ddp3", init: "init_pgm", rotation: 270, maker: "Cave (AMI license)", title: "DoDonPachi Dai-Ou-Jou (Japan, 2002.04.05 Master Ver, location test)", not_working: false, romset: &RS_DDPDOJP },
    GameInfo { name: "ddpdojblk", parent: "ddp3", machine: "pgm_arm_type1_cave", input: "ddp3", init: "init_ddp3", rotation: 270, maker: "Cave (AMI license)", title: "DoDonPachi Dai-Ou-Jou Black Label (Japan, 2002.10.07.Black Ver, newer)", not_working: false, romset: &RS_DDPDOJBLK },
    GameInfo { name: "ddpdojblka", parent: "ddp3", machine: "pgm_arm_type1_cave", input: "ddp3", init: "init_ddp3", rotation: 270, maker: "Cave (AMI license)", title: "DoDonPachi Dai-Ou-Jou Black Label (Japan, 2002.10.07.Black Ver, older)", not_working: false, romset: &RS_DDPDOJBLKA },
    GameInfo { name: "ddpdojblkb", parent: "ddp3", machine: "pgm_arm_type1_cave", input: "ddp3", init: "init_ddp3", rotation: 270, maker: "Cave (AMI license)", title: "DoDonPachi Dai-Ou-Jou Black Label (Japan, 2002.10.07 Black Ver)", not_working: false, romset: &RS_DDPDOJBLKB },
    GameInfo { name: "ddpdojblkbl", parent: "ddp3", machine: "pgm_arm_type1", input: "pgm", init: "init_kovsh", rotation: 270, maker: "bootleg", title: "DoDonPachi Dai-Ou-Jou Black Label (Japan, 2002.10.07 Black Ver., bootleg Knights of Valour Super Heroes conversion)", not_working: false, romset: &RS_DDPDOJBLKBL },
    GameInfo { name: "ket", parent: "", machine: "pgm_arm_type1_cave", input: "ddp3", init: "init_ket", rotation: 270, maker: "Cave (AMI license)", title: "Ketsui: Kizuna Jigoku Tachi (2003/01/01. Master Ver.)", not_working: false, romset: &RS_KET },
    GameInfo { name: "ket1", parent: "ket", machine: "pgm_arm_type1_cave", input: "ddp3", init: "init_ket", rotation: 270, maker: "Cave (AMI license)", title: "Ketsui: Kizuna Jigoku Tachi (2003/01/01. Master Ver.) (alt rom fill)", not_working: false, romset: &RS_KET1 },
    GameInfo { name: "keta", parent: "ket", machine: "pgm_arm_type1_cave", input: "ddp3", init: "init_ket", rotation: 270, maker: "Cave (AMI license)", title: "Ketsui: Kizuna Jigoku Tachi (2003/01/01 Master Ver.)", not_working: false, romset: &RS_KETA },
    GameInfo { name: "ketb", parent: "ket", machine: "pgm_arm_type1_cave", input: "ddp3", init: "init_ket", rotation: 270, maker: "Cave (AMI license)", title: "Ketsui: Kizuna Jigoku Tachi (2003/01/01 Master Ver)", not_working: false, romset: &RS_KETB },
    GameInfo { name: "ketbl", parent: "ket", machine: "pgm_arm_type2", input: "pgm", init: "init_ddp2", rotation: 270, maker: "bootleg", title: "Ketsui: Kizuna Jigoku Tachi (2003/01/01. Master Ver., bootleg cartridge conversion)", not_working: false, romset: &RS_KETBL },
    GameInfo { name: "ketarr", parent: "ket", machine: "pgm_arm_type1_cave", input: "espgal", init: "init_ket", rotation: 270, maker: "hack (trap15)", title: "Ketsui: Kizuna Jigoku Tachi (2014/07/16 ARRANGE 1.7 VER) (hack)", not_working: false, romset: &RS_KETARR },
    GameInfo { name: "ketarr151", parent: "ket", machine: "pgm_arm_type1_cave", input: "espgal", init: "init_ket", rotation: 270, maker: "hack (trap15)", title: "Ketsui: Kizuna Jigoku Tachi (2012/06/26 ARRANGE 1.51 VER) (hack)", not_working: false, romset: &RS_KETARR151 },
    GameInfo { name: "ketarr15", parent: "ket", machine: "pgm_arm_type1_cave", input: "espgal", init: "init_ket", rotation: 270, maker: "hack (trap15)", title: "Ketsui: Kizuna Jigoku Tachi (2012/06/26 ARRANGE 1.5 VER) (hack)", not_working: false, romset: &RS_KETARR15 },
    GameInfo { name: "ketarr10", parent: "ket", machine: "pgm_arm_type1_cave", input: "espgal", init: "init_ket", rotation: 270, maker: "hack (trap15)", title: "Ketsui: Kizuna Jigoku Tachi (2012/04/17 ARRANGE VER) (hack)", not_working: false, romset: &RS_KETARR10 },
    GameInfo { name: "ketarrs151", parent: "ket", machine: "pgm_arm_type1_cave", input: "ddp3", init: "init_ket", rotation: 270, maker: "hack (trap15)", title: "Ketsui: Kizuna Jigoku Tachi (2012/06/27 MR.STOIC 1.51 VER) (hack)", not_working: false, romset: &RS_KETARRS151 },
    GameInfo { name: "ketarrs15", parent: "ket", machine: "pgm_arm_type1_cave", input: "ddp3", init: "init_ket", rotation: 270, maker: "hack (trap15)", title: "Ketsui: Kizuna Jigoku Tachi (2012/06/27 MR.STOIC 1.5 VER) (hack)", not_working: false, romset: &RS_KETARRS15 },
    GameInfo { name: "ketarrf", parent: "ket", machine: "pgm_arm_type1_cave", input: "ddp3", init: "init_ket", rotation: 270, maker: "hack (trap15)", title: "Ketsui: Kizuna Jigoku Tachi (2012/04/17 FAST. VER) (hack)", not_working: false, romset: &RS_KETARRF },
    GameInfo { name: "espgal", parent: "", machine: "pgm_arm_type1_cave", input: "espgal", init: "init_espgal", rotation: 270, maker: "Cave (AMI license)", title: "Espgaluda (2003/10/15 Master Ver)", not_working: false, romset: &RS_ESPGAL },
    GameInfo { name: "espgalbl", parent: "espgal", machine: "pgm_arm_type2", input: "pgm", init: "init_ddp2", rotation: 270, maker: "bootleg", title: "Espgaluda (2003/10/15 Master Ver, bootleg cartridge conversion)", not_working: false, romset: &RS_ESPGALBL },
    GameInfo { name: "puzzli2", parent: "pgm", machine: "pgm_arm_type1_sim", input: "puzzli2", init: "init_puzzli2", rotation: 0, maker: "IGS (Metro license)", title: "Puzzli 2 / Pao Pao Yu (ver. 100)", not_working: false, romset: &RS_PUZZLI2 },
    GameInfo { name: "puzzli2s", parent: "puzzli2", machine: "pgm_arm_type1_sim", input: "puzzli2", init: "init_puzzli2", rotation: 0, maker: "IGS (Metro license)", title: "Puzzli 2 Super / Pao Pao Yu Super (ver. 200)", not_working: false, romset: &RS_PUZZLI2S },
    GameInfo { name: "killbldp", parent: "pgm", machine: "pgm_arm_type3_33_8688m", input: "pgm", init: "init_killbldp", rotation: 0, maker: "IGS", title: "The Killing Blade Plus / Ao Jian Kuang Dao Jiaqiang Ban (China, ver. 300)", not_working: false, romset: &RS_KILLBLDP },
    GameInfo { name: "theglad", parent: "pgm", machine: "pgm_arm_type3_22m", input: "theglad", init: "init_theglad", rotation: 0, maker: "IGS", title: "The Gladiator / Shen Jian Fu Mo Lu / Shen Jian Fengyun (M68k label V101) (ARM label V107, ROM 06/06/03 SHEN JIAN V107)", not_working: false, romset: &RS_THEGLAD },
    GameInfo { name: "theglad104", parent: "theglad", machine: "pgm_arm_type3_22m", input: "theglad", init: "init_theglad", rotation: 0, maker: "IGS", title: "The Gladiator / Shen Jian Fu Mo Lu / Shen Jian Fengyun (M68k label V100) (ARM label V104, ROM 04/02/03 SHEN JIAN V104)", not_working: false, romset: &RS_THEGLAD104 },
    GameInfo { name: "theglad101", parent: "theglad", machine: "pgm_arm_type3_22m", input: "theglad", init: "init_theglad", rotation: 0, maker: "IGS", title: "The Gladiator / Shen Jian Fu Mo Lu / Shen Jian Fengyun (M68k label V100) (ARM label V101, ROM 03/13/03 SHEN JIAN)", not_working: false, romset: &RS_THEGLAD101 },
    GameInfo { name: "theglad100", parent: "theglad", machine: "pgm_arm_type3_22m", input: "theglad", init: "init_theglada", rotation: 0, maker: "IGS", title: "The Gladiator / Shen Jian Fu Mo Lu / Shen Jian Fengyun (M68k label V100) (ARM label V100, ROM 01/16/03 SHEN JIAN)", not_working: false, romset: &RS_THEGLAD100 },
    GameInfo { name: "thegladpcb", parent: "theglad", machine: "pgm_arm_type3_33m", input: "pgm", init: "init_theglad", rotation: 0, maker: "IGS (Alta/AMI license)", title: "Tougenkyou - Road of the Sword (M68k label V100) (ARM label V101, ROM 03/13/03 SHEN JIAN) (Japan, JAMMA PCB)", not_working: false, romset: &RS_THEGLADPCB },
    GameInfo { name: "thegladpcba", parent: "theglad", machine: "pgm_arm_type3_33m", input: "pgm", init: "init_theglad", rotation: 0, maker: "IGS (Alta/AMI license)", title: "Tougenkyou - Road of the Sword (M68k label V100) (ARM label V100, ROM 02/25/03 SHEN JIAN) (Japan, JAMMA PCB)", not_working: false, romset: &RS_THEGLADPCBA },
    GameInfo { name: "svg", parent: "pgm", machine: "pgm_arm_type3_33m", input: "svg", init: "init_svg", rotation: 0, maker: "IGS / Idea Factory", title: "S.V.G. - Spectral vs Generation / Sheng Mo Shiji (M68k label V200) (ARM label V200, ROM 10/11/05 S.V.G V201)", not_working: false, romset: &RS_SVG },
    GameInfo { name: "svghk", parent: "svg", machine: "pgm_arm_type3_33m", input: "svghk", init: "init_svgpcb", rotation: 0, maker: "IGS / Idea Factory", title: "S.V.G. - Spectral vs Generation / Sheng Mo Shiji (M68k label V101HK) (ARM label V101HK, ROM 06/20/05 S.V.G V100)", not_working: false, romset: &RS_SVGHK },
    GameInfo { name: "svgtw", parent: "svg", machine: "pgm_arm_type3_33m", input: "svgtw", init: "init_svgpcb", rotation: 0, maker: "IGS / Idea Factory", title: "S.V.G. - Spectral vs Generation / Sheng Mo Shiji (M68k label V101TW) (ARM label V101TW, ROM 06/20/05 S.V.G V100)", not_working: true, romset: &RS_SVGTW },
    GameInfo { name: "svgpcb", parent: "svg", machine: "pgm_arm_type3_33m", input: "svgpcb", init: "init_svgpcb", rotation: 0, maker: "IGS / Idea Factory (AMI license)", title: "S.V.G. - Spectral vs Generation / Sheng Mo Shiji (M68k label V100JP) (ARM label V100JP, ROM 05/12/05 S.V.G V100) (Japan, JAMMA PCB)", not_working: false, romset: &RS_SVGPCB },
    GameInfo { name: "happy6", parent: "pgm", machine: "pgm_arm_type3_24m", input: "happy6", init: "init_happy6", rotation: 0, maker: "IGS", title: "Huanle Liuhe Yi (Happy 6-in-1) (M68K ver. V101, ARM ver. V102CN)", not_working: false, romset: &RS_HAPPY6 },
    GameInfo { name: "happy6101", parent: "happy6", machine: "pgm_arm_type3_24m", input: "happy6", init: "init_happy6", rotation: 0, maker: "IGS", title: "Huanle Liuhe Yi (Happy 6-in-1) (M68K ver. V100, ARM ver. V101CN)", not_working: false, romset: &RS_HAPPY6101 },
    GameInfo { name: "happy6100hk", parent: "happy6", machine: "pgm_arm_type3_24m", input: "happy6hk", init: "init_happy6", rotation: 0, maker: "IGS", title: "Huanle Liuhe Yi (Happy 6-in-1) (M68K ver. V100HK, ARM ver. V100HK)", not_working: false, romset: &RS_HAPPY6100HK },
    GameInfo { name: "happy6100cn", parent: "happy6", machine: "pgm_arm_type3_24m", input: "happy6", init: "init_happy6", rotation: 0, maker: "IGS", title: "Huanle Liuhe Yi (Happy 6-in-1) (M68K ver. V100, ARM ver. V100CN)", not_working: false, romset: &RS_HAPPY6100CN },
    GameInfo { name: "py2k2", parent: "pgm", machine: "pgm_arm_type1_sim", input: "py2k2", init: "init_py2k2", rotation: 0, maker: "IGS", title: "Photo Y2K 2 / Chaoji Bi Yi Bi 2 / Dajia Lai Zhao Cha 2 / Real and Fake 2 Photo Y2K (M101XX 05/25/01 11:02:54)", not_working: false, romset: &RS_PY2K2 },
    GameInfo { name: "py2k2100", parent: "py2k2", machine: "pgm_arm_type1_sim", input: "py2k2", init: "init_py2k2", rotation: 0, maker: "IGS", title: "Photo Y2K 2 / Chaoji Bi Yi Bi 2 / Dajia Lai Zhao Cha 2 / Real and Fake 2 Photo Y2K (ver. 100, Japanese Board)", not_working: false, romset: &RS_PY2K2100 },
    GameInfo { name: "olds", parent: "pgm", machine: "pgm_028_025_ol", input: "olds", init: "init_olds", rotation: 0, maker: "IGS", title: "Oriental Legend Super / Xiyou Shi E Zhuan Super (ver. 101, Korean Board)", not_working: false, romset: &RS_OLDS },
    GameInfo { name: "olds100", parent: "olds", machine: "pgm_028_025_ol", input: "olds", init: "init_olds", rotation: 0, maker: "IGS", title: "Oriental Legend Special / Xiyou Shi E Zhuan Super (ver. 100, set 1)", not_working: false, romset: &RS_OLDS100 },
    GameInfo { name: "olds100a", parent: "olds", machine: "pgm_028_025_ol", input: "olds", init: "init_olds", rotation: 0, maker: "IGS", title: "Oriental Legend Special / Xiyou Shi E Zhuan Super (ver. 100, set 2)", not_working: true, romset: &RS_OLDS100A },
    GameInfo { name: "olds103t", parent: "olds", machine: "pgm", input: "pgm", init: "init_pgm", rotation: 0, maker: "bootleg", title: "Xiyou Shi E Zhuan Super (ver. 103, China, Tencent) (unprotected)", not_working: false, romset: &RS_OLDS103T },
    GameInfo { name: "kov", parent: "pgm", machine: "pgm_arm_type1_sim", input: "sango", init: "init_kov", rotation: 0, maker: "IGS", title: "Knights of Valour / Sanguo Zhan Ji / Sangoku Senki (ver. 117, Hong Kong)", not_working: false, romset: &RS_KOV },
    GameInfo { name: "kov115", parent: "kov", machine: "pgm_arm_type1_sim", input: "sango", init: "init_kov", rotation: 0, maker: "IGS", title: "Knights of Valour / Sanguo Zhan Ji / Sangoku Senki (ver. 115)", not_working: false, romset: &RS_KOV115 },
    GameInfo { name: "kov114", parent: "kov", machine: "pgm_arm_type1_sim", input: "sango", init: "init_kov", rotation: 0, maker: "IGS", title: "Knights of Valour / Sanguo Zhan Ji / Sangoku Senki (ver. 114, Hong Kong)", not_working: false, romset: &RS_KOV114 },
    GameInfo { name: "kov111", parent: "kov", machine: "pgm_arm_type1_sim", input: "sango", init: "init_kov", rotation: 0, maker: "IGS", title: "Knights of Valour / Sanguo Zhan Ji / Sangoku Senki (ver. 111, Japanese Board)", not_working: false, romset: &RS_KOV111 },
    GameInfo { name: "kovplus", parent: "pgm", machine: "pgm_arm_type1_sim", input: "sango", init: "init_kov", rotation: 0, maker: "IGS", title: "Knights of Valour Plus / Sanguo Zhan Ji Zhengzong Plus / Sangoku Senki Masamune Plus (ver. 119, set 1)", not_working: false, romset: &RS_KOVPLUS },
    GameInfo { name: "kovplusa", parent: "kovplus", machine: "pgm_arm_type1_sim", input: "sango", init: "init_kov", rotation: 0, maker: "IGS", title: "Knights of Valour Plus / Sanguo Zhan Ji Zhengzong Plus / Sangoku Senki Masamune Plus (ver. 119, set 2)", not_working: false, romset: &RS_KOVPLUSA },
    GameInfo { name: "kovsgqyz", parent: "kovplus", machine: "pgm_arm_type1_sim", input: "sango_ch", init: "init_kovboot", rotation: 0, maker: "bootleg", title: "Sanguo Qunying Zhuan Zhengzong Plus (bootleg of Knights of Valour Plus, set 1)", not_working: false, romset: &RS_KOVSGQYZ },
    GameInfo { name: "kovsgqyza", parent: "kovplus", machine: "pgm_arm_type1_sim", input: "sango_ch", init: "init_kovboot", rotation: 0, maker: "bootleg", title: "Sanguo Qunying Zhuan Zhengzong Plus (bootleg of Knights of Valour Plus, set 2)", not_working: false, romset: &RS_KOVSGQYZA },
    GameInfo { name: "kovsgqyzb", parent: "kovplus", machine: "pgm_arm_type1_sim", input: "sango_ch", init: "init_kovboot", rotation: 0, maker: "bootleg", title: "Sanguo Qunying Zhuan Zhengzong Plus (bootleg of Knights of Valour Plus, set 3)", not_working: false, romset: &RS_KOVSGQYZB },
    GameInfo { name: "puzlstar", parent: "pgm", machine: "pgm_arm_type1_sim", input: "pstar", init: "init_pstar", rotation: 0, maker: "IGS (Metro license)", title: "Puzzle Star / Mohuan Xingzuo (ver. 100MG, 09/30/99 build)", not_working: true, romset: &RS_PUZLSTAR },
    GameInfo { name: "puzlstara", parent: "puzlstar", machine: "pgm_arm_type1_sim", input: "pstar", init: "init_pstar", rotation: 0, maker: "IGS (Metro license)", title: "Puzzle Star / Mohuan Xingzuo (ver. 100MG, 09/20/99 build)", not_working: true, romset: &RS_PUZLSTARA },
    GameInfo { name: "pgm3in1", parent: "pgm", machine: "pgm_arm_type1_sim", input: "pgm3in1", init: "init_pgm3in1", rotation: 0, maker: "IGS", title: "Shan Liang San He Yi (Flash 3-in-1) (V102 08/23/04 13:03:26)", not_working: true, romset: &RS_PGM3IN1 },
    GameInfo { name: "pgm3in1c100", parent: "pgm3in1", machine: "pgm_arm_type1_sim", input: "pgm3in1", init: "init_pgm3in1", rotation: 0, maker: "IGS", title: "Shan Liang San He Yi (Flash 3-in-1) (V100 07/13/04 12:09:20)", not_working: true, romset: &RS_PGM3IN1C100 },
    GameInfo { name: "oldsplus", parent: "pgm", machine: "pgm_arm_type1_sim", input: "oldsplus", init: "init_oldsplus", rotation: 0, maker: "IGS", title: "Oriental Legend 2 (Korea) / Xiyou Shi E Zhuan Qunmoluanwu (World, China, Japan, Hong Kong, Taiwan) (ver. 205) [Oriental Ex]", not_working: true, romset: &RS_OLDSPLUS },
    GameInfo { name: "oldsplus203", parent: "oldsplus", machine: "pgm_arm_type1_sim", input: "oldsplus", init: "init_oldsplus", rotation: 0, maker: "IGS", title: "Oriental Legend 2 (Korea) / Xiyou Shi E Zhuan Qunmoluanwu (World, China, Japan, Hong Kong, Taiwan) (ver. 203) [Oriental Ex]", not_working: true, romset: &RS_OLDSPLUS203 },
    GameInfo { name: "kovshp", parent: "pgm", machine: "pgm_arm_type1", input: "kovsh", init: "init_kovshp", rotation: 0, maker: "IGS", title: "Knights of Valour Super Heroes Plus / Sanguo Zhan Ji Luanshi Xiaoxiong (ver. 101)", not_working: true, romset: &RS_KOVSHP },
    GameInfo { name: "kovshp100", parent: "kovshp", machine: "pgm_arm_type1", input: "kovsh", init: "init_kovshp", rotation: 0, maker: "IGS", title: "Knights of Valour Super Heroes Plus / Sanguo Zhan Ji Luanshi Xiaoxiong (ver. 100)", not_working: true, romset: &RS_KOVSHP100 },
    GameInfo { name: "kovytzy", parent: "pgm", machine: "pgm_arm_type1", input: "kovsh", init: "init_kovshp", rotation: 0, maker: "IGS", title: "Knights of Valour Super Heroes / Sanguo Zhan Ji Fengyun Zaiqi / Sangoku Senki Super Heroes (SANGO EX+) (ver. 201 'Yitong Zhongyuan', China)", not_working: true, romset: &RS_KOVYTZY },
    GameInfo { name: "kovshxas", parent: "kovshp", machine: "pgm_arm_type1", input: "kovsh", init: "init_kovshxas", rotation: 0, maker: "bootleg", title: "Aoshi Sanguo (bootleg of Knights of Valour Super Heroes Plus, V202CN, Oct 6 2008 09:59:26)", not_working: true, romset: &RS_KOVSHXAS },
    GameInfo { name: "kovlsqh", parent: "kovshp", machine: "pgm_arm_type1", input: "kovsh", init: "init_kovlsqh2", rotation: 0, maker: "bootleg", title: "Luanshi Quanhuang (bootleg of Knights of Valour Super Heroes Plus, ver. 200CN)", not_working: true, romset: &RS_KOVLSQH },
    GameInfo { name: "kovlsqh2", parent: "kovshp", machine: "pgm_arm_type1", input: "kovsh", init: "init_kovlsqh2", rotation: 0, maker: "bootleg", title: "Luanshi Quanhuang 2 (bootleg of Knights of Valour Super Heroes Plus, ver. 200CN)", not_working: true, romset: &RS_KOVLSQH2 },
    GameInfo { name: "kovlsjb", parent: "kovshp", machine: "pgm_arm_type1", input: "kovsh", init: "init_kovlsqh2", rotation: 0, maker: "bootleg", title: "Luanshi Jie Ba (bootleg of Knights of Valour Super Heroes Plus, ver. 200CN, set 1)", not_working: true, romset: &RS_KOVLSJB },
    GameInfo { name: "kovlsjba", parent: "kovshp", machine: "pgm_arm_type1", input: "kovsh", init: "init_kovlsqh2", rotation: 0, maker: "bootleg", title: "Luanshi Jie Ba (bootleg of Knights of Valour Super Heroes Plus, ver. 200CN, set 2)", not_working: true, romset: &RS_KOVLSJBA },
    GameInfo { name: "kovgsyx", parent: "kovshp", machine: "pgm_arm_type1", input: "kovsh", init: "init_kovqhsgs", rotation: 0, maker: "bootleg (WDF)", title: "Gaishi Xingxiong Tebie Ban (bootleg of Knights of Valour Super Heroes Plus, V302CN, Dec 29 2010 16:31:32)", not_working: true, romset: &RS_KOVGSYX },
    GameInfo { name: "kovbl", parent: "kov", machine: "pgm_arm_type1_sim", input: "sango", init: "init_kov", rotation: 0, maker: "bootleg", title: "Knights of Valour / Sanguo Zhan Ji / Sangoku Senki (bootleg, ver. 112CN?)", not_working: true, romset: &RS_KOVBL },
    GameInfo { name: "kovplusbl", parent: "kovplus", machine: "pgm_arm_type1_sim", input: "sango", init: "init_kov", rotation: 0, maker: "bootleg", title: "Knights of Valour Plus / Sanguo Zhan Ji Zhengzong Plus / Sangoku Senki Masamune Plus (bootleg, ver. 117CN?)", not_working: true, romset: &RS_KOVPLUSBL },
];
