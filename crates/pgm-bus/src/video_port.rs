//! Branchement de la vidéo : impl VideoPort pour pgm_gfx::Video.
//! spec: docs/spec/01 §68000

use crate::map68k::VideoPort;
use pgm_gfx::video::Video;

impl VideoPort for Video {
    fn vram_read(&mut self, w: usize) -> u16 {
        Video::videoram_r(self, w)
    }

    fn vram_write(&mut self, w: usize, data: u16, uds: bool, lds: bool) {
        Video::videoram_w(self, w, data, uds, lds);
    }

    fn regs_read(&mut self, w: usize) -> u16 {
        Video::videoregs_r(self, w)
    }

    fn regs_write(&mut self, w: usize, data: u16, uds: bool, lds: bool) {
        Video::videoregs_w(self, w, data, uds, lds);
    }

    fn latch_sprites(&mut self, ram: &[u16]) {
        Video::latch_sprites(self, ram);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map68k::{MapKind, PgmBus};
    use crate::rtc::V3021;
    use crate::sound::SoundBoard;
    use pgm_gfx::video::GfxRoms;
    use std::sync::Arc;

    fn make_bus() -> PgmBus<Video, crate::chip_stub::NullChip> {
        let rom = vec![0u8; 0x400000];
        let video = Video::new(Arc::new(GfxRoms::default()));
        let prot = pgm_prot::Protection::for_init("init_espgal");
        let rtc = V3021::new(2000, 1, 1, 0, 0, 0);
        let sound = SoundBoard::new(crate::chip_stub::NullChip::default());

        PgmBus {
            map: MapKind::Cave,
            rom,
            rom_end: 0x3FFFFF,
            nop_range: None,
            shared_ram: None,
            prot_rom: Vec::new(),
            ram: vec![0; 0x20000],
            palette: vec![0; 0x900],
            video,
            inputs: Default::default(),
            prot,
            rtc,
            sound,
            irq4: false,
            irq6: false,
        }
    }

    #[test]
    fn vram_bg_write_read_via_bus() {
        let mut bus = make_bus();
        // write16(0x900000, 0x0001) -> bg(0) == 1
        bus.write16(0x900000, 0x0001, true, true);
        assert_eq!(bus.video.bg(0), 1);

        // write16(0x900002, 0x0002) -> bg(1) == 2
        bus.write16(0x900002, 0x0002, true, true);
        assert_eq!(bus.video.bg(1), 2);

        // read16(0x904000 + 2*5) lit tx(5) (tx region starts at word offset 0x2000 = addr 0x904000)
        bus.write16(0x90400A, 0xAAAA, true, true); // tx(5) at word offset 0x2005
        assert_eq!(bus.read16(0x90400A, true, true), 0xAAAA);
    }

    #[test]
    fn video_regs_write_read_via_bus() {
        let mut bus = make_bus();
        // write16(0xB02000, 0x0010) -> videoregs[0x1000] == 0x10
        bus.write16(0xB02000, 0x0010, true, true);
        assert_eq!(bus.video.videoregs[0x1000], 0x10);

        // read16(0xB02000) == 0x10
        assert_eq!(bus.read16(0xB02000, true, true), 0x10);
    }

    #[test]
    fn latch_sprites_via_bus() {
        let mut bus = make_bus();
        // Write a valid sprite entry to main RAM at 0x800000 (word offset 0)
        // Entry: spr4 != 0 means valid sprite
        bus.write16(0x800000, 0x8805, true, true); // x=5, xgrow=1, idx=1
        bus.write16(0x800002, 0x07FF, true, true); // y=-1, ygrow=0, idx=0
        bus.write16(0x800004, 0x6A85, true, true); // flip=3, color=0x0A, pri=1, offs_hi=0x05
        bus.write16(0x800006, 0x1234, true, true); // offs_lo=0x1234
        bus.write16(0x800008, 0x0610, true, true); // width=3 (×16=48px), height=0x10 (16px)

        assert!(bus.video.sprites.is_empty());

        // Latch sprites from main RAM
        bus.video.latch_sprites(&bus.ram);

        assert_eq!(bus.video.sprites.len(), 1);
    }
}
