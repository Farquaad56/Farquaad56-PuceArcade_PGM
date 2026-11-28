//! PGM standard memory mapping (BIOS + game bank).
//! spec: docs/spec/01 §68000 — ROM selon la machine

use super::map68k::{MapKind, PgmBus};
use crate::chip_stub::NullChip;
use crate::video_stub::NullVideo;

fn make_pgm_bus() -> PgmBus<NullVideo, NullChip> {
    // 4 MiB ROM region (BIOS + game)
    let rom = vec![0u8; 0x400000];
    let video = NullVideo::new();
    let prot = pgm_prot::Protection::for_init("init_espgal");
    let rtc = crate::rtc::V3021::new(2000, 1, 1, 0, 0, 0);
    let sound = crate::sound::SoundBoard::new(NullChip::default());

    PgmBus::new(MapKind::Pgm, rom, video, prot, rtc, sound)
}

#[test]
fn test_pgm_rom_end_default() {
    // Cave default: full 4 MiB ROM visible
    let bus = make_pgm_bus();
    assert_eq!(bus.rom_end, 0x3FFFFF);
}

#[test]
fn test_drgw2_rom_end_and_nop_range() {
    // drgw2: ROM ends at 0x1FFFFF, nop range at 0xD00000-0xD00FFF
    let mut bus = make_pgm_bus();
    bus.configure(0x1FFFFF, Some((0xD00000, 0xD00FFF)), None);

    // ROM still readable up to rom_end
    assert_eq!(bus.read16(0x1FFFFE, true, true), 0);

    // Beyond rom_end: unmapped (read 0)
    assert_eq!(bus.read16(0x200000, true, true), 0);

    // nop_range: read returns 0
    assert_eq!(bus.read16(0xD00010, true, true), 0);

    // nop_range write ignored (no crash)
    bus.write16(0xD00010, 0x1234, true, true);
}

#[test]
fn test_killbld_shared_ram() {
    // killbld/drgw3: ROM ends at 0x2FFFFF, shared RAM at 0x300000 (0x2000 words)
    let mut bus = make_pgm_bus();
    bus.configure(0x2FFFFF, None, Some((0x300000, 0x2000)));

    // Write to shared RAM via 68000
    bus.write16(0x300004, 0x1234, true, true);
    assert_eq!(bus.shared_ram.as_ref().unwrap().1[2], 0x1234);

    // Read back from shared RAM
    assert_eq!(bus.read16(0x300004, true, true), 0x1234);

    // Last word of shared RAM (0x2000 words = 0x4000 bytes)
    bus.write16(0x303FFE, 0xABCD, true, true);
    assert_eq!(bus.read16(0x303FFE, true, true), 0xABCD);

    // Beyond shared RAM: unmapped (read 0)
    assert_eq!(bus.read16(0x304000, true, true), 0);
}

#[test]
fn test_shared_ram_before_rom_decoding() {
    // Shared RAM and nop_range must be decoded BEFORE ROM
    let mut bus = make_pgm_bus();
    bus.configure(
        0x2FFFFF,
        Some((0xD00000, 0xD00FFF)),
        Some((0x300000, 0x2000)),
    );

    // Write to shared RAM (overlaps where ROM would be if rom_end were higher)
    bus.write16(0x300000, 0xFFFF, true, true);
    assert_eq!(bus.read16(0x300000, true, true), 0xFFFF);

    // nop_range takes precedence over ROM
    assert_eq!(bus.read16(0xD00000, true, true), 0);
}
