//! PGM 68000 bus: ROM, RAM (mirrored), NVRAM, palette, video port, inputs.
//! spec: docs/spec/01 §68000

use crate::rtc::V3021;
use crate::sound::{SoundBoard, SoundChip};
use pgm_common::bits::combine_data;
use pgm_prot::Protection;

/// Video port interface (implemented by pgm-gfx later).
pub trait VideoPort {
    fn vram_read(&mut self, w: usize) -> u16;
    fn vram_write(&mut self, w: usize, data: u16, uds: bool, lds: bool);
    fn regs_read(&mut self, w: usize) -> u16;
    fn regs_write(&mut self, w: usize, data: u16, uds: bool, lds: bool);
    fn latch_sprites(&mut self, ram: &[u16]);
}

/// ROM mapping kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum MapKind {
    Cave,
    Pgm,
}

/// Input state for the 4-player cabinet.
#[derive(Clone, Copy, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PgmInputs {
    pub p1p2: u16,
    pub p3p4: u16,
    pub service: u16,
    pub dsw: u16,
}

impl Default for PgmInputs {
    /// spec: docs/spec/01 §Entrées — Valeurs au repos : P1P2 = P3P4 = Service = 0xFFFF.
    /// DIP par défaut : 0xFF (bits 0-7 actifs bas).
    fn default() -> Self {
        Self {
            p1p2: 0xFFFF,
            p3p4: 0xFFFF,
            service: 0xFFFF,
            dsw: 0x00FF,
        }
    }
}

/// 68000 bus for PGM boards.
#[derive(Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PgmBus<V: VideoPort, C: SoundChip> {
    pub map: MapKind,
    /// ROM 68000 : non sauvegardée (rechargée depuis le jeu, T407).
    #[cfg_attr(feature = "serde", serde(skip))]
    pub rom: Vec<u8>,
    /// Last visible ROM byte address (Cave/PGM: 0x3FFFFF; drgw2: 0x1FFFFF; killbld/drgw3: 0x2FFFFF).
    pub rom_end: u32,
    /// Read-0/write-ignore range (e.g. drgw2 protection at 0xD00000-0xD00FFF).
    pub nop_range: Option<(u32, u32)>,
    /// Shared protection RAM (base address, word count); killbld/drgw3: 0x300000, 0x2000 words.
    pub shared_ram: Option<(u32, Vec<u16>)>,
    /// ROM de la protection (région igs022) : non sauvegardée, fournie par la machine.
    #[cfg_attr(feature = "serde", serde(skip))]
    pub prot_rom: Vec<u8>,
    /// Main RAM (128 Kio = 0x20000 words). Mirrored at 0x800000-0x8FFFFF.
    pub ram: Vec<u16>,
    /// Palette RAM (0x900 words).
    pub palette: Vec<u16>,
    pub video: V,
    pub inputs: PgmInputs,
    pub prot: Protection,
    pub rtc: V3021,
    pub sound: SoundBoard<C>,
    pub irq4: bool,
    pub irq6: bool,
}

impl<V: VideoPort, C: SoundChip> PgmBus<V, C> {
    /// Construct the bus with ROM and peripherals.
    pub fn new(
        map: MapKind,
        rom: Vec<u8>,
        video: V,
        prot: Protection,
        rtc: V3021,
        sound: SoundBoard<C>,
    ) -> Self {
        // spec: docs/spec/01 §68000 — RAM principale 128 Kio (0x20000 mots)
        let ram = vec![0; 0x20000];
        // Palette: 0x900 words
        let palette = vec![0; 0x900];

        Self {
            map,
            rom,
            rom_end: 0x3FFFFF,
            nop_range: None,
            shared_ram: None,
            prot_rom: Vec::new(),
            ram,
            palette,
            video,
            inputs: PgmInputs::default(),
            prot,
            rtc,
            sound,
            irq4: false,
            irq6: false,
        }
    }

    /// Configure ROM end address, nop range, and shared protection RAM for PGM standard games.
    pub fn configure(
        &mut self,
        rom_end: u32,
        nop: Option<(u32, u32)>,
        shared: Option<(u32, usize)>,
    ) {
        self.rom_end = rom_end;
        self.nop_range = nop;
        if let Some((base, word_count)) = shared {
            self.shared_ram = Some((base, vec![0; word_count]));
        } else {
            self.shared_ram = None;
        }
    }

    /// Reset de la protection (IGS022 : remplit la RAM partagée et lance le DMA automatique).
    pub fn reset_prot(&mut self) {
        let shared: &mut [u16] = match self.shared_ram {
            Some((_, ref mut ram)) => &mut ram[..],
            None => &mut [],
        };
        self.prot.reset_ext(shared, &self.prot_rom);
    }

    /// Load NVRAM from a byte slice (little-endian word pairs).
    /// spec: docs/spec/01 §NVRAM — mot k = b[2k] | b[2k+1] << 8
    pub fn load_nvram(&mut self, sram: Option<&[u8]>) {
        if let Some(bytes) = sram {
            // Copy bytes into RAM as little-endian words
            for (i, word_bytes) in bytes.chunks(2).enumerate() {
                if i >= self.ram.len() {
                    break;
                }
                let lo = word_bytes[0];
                let hi = if word_bytes.len() > 1 {
                    word_bytes[1]
                } else {
                    0
                };
                self.ram[i] = if pgm_common::experiment::experiment("NVRAM_BE") {
                    ((lo as u16) << 8) | (hi as u16) // variante Q-NVRAM (T701)
                } else {
                    (lo as u16) | ((hi as u16) << 8)
                };
            }
        } else {
            // No NVRAM: RAM stays at 0
            self.ram.fill(0);
        }
    }

    /// Read a word from the bus.
    pub fn read16(&mut self, addr: u32, uds: bool, lds: bool) -> u16 {
        let addr = addr & 0xFF_FFFF;

        // (1) Protection chip first
        if let Some(val) = self.prot.read(addr) {
            return val;
        }

        // (2) nop_range: read returns 0 (e.g. drgw2 protection at 0xD00000-0xD00FFF)
        if let Some((start, end)) = self.nop_range {
            if (start..=end).contains(&addr) {
                return 0;
            }
        }

        // (3) Shared protection RAM (e.g. killbld/drgw3 at 0x300000, 0x2000 words)
        if let Some((base, ref ram)) = self.shared_ram {
            if addr >= base && addr < base + (ram.len() as u32) * 2 {
                let word = ((addr - base) >> 1) as usize;
                return ram[word];
            }
        }

        // (4) ROM: up to rom_end (Cave/PGM: 0x3FFFFF; drgw2: 0x1FFFFF; killbld/drgw3: 0x2FFFFF)
        if addr <= self.rom_end {
            let word_addr = addr as usize;
            if word_addr + 1 < self.rom.len() {
                return (self.rom[word_addr] as u16) << 8 | (self.rom[word_addr + 1] as u16);
            }
            // Beyond ROM: read 0
            return 0;
        }

        // (5) RAM: 0x800000-0x8FFFFF, mirrored at 0x20000 words
        if (0x800000..=0x8FFFFF).contains(&addr) {
            let word = ((addr & 0x1FFFF) >> 1) as usize;
            return self.ram[word];
        }

        // (4) Video VRAM: 0x900000-0x9FFFFF
        if (0x900000..=0x9FFFFF).contains(&addr) {
            let word = ((addr & 0x7FFF) >> 1) as usize;
            return self.video.vram_read(word);
        }

        // (5) Palette: 0xA00000-0xA011FF
        if (0xA00000..=0xA011FF).contains(&addr) {
            let word = ((addr - 0xA00000) >> 1) as usize;
            return self.palette[word];
        }

        // (6) Video registers: 0xB00000-0xB0FFFF
        if (0xB00000..=0xB0FFFF).contains(&addr) {
            let word = ((addr & 0xFFFF) >> 1) as usize;
            return self.video.regs_read(word);
        }

        // (7) Inputs: 0xC08000/2/4/6
        match addr {
            0xC08000 => return self.inputs.p1p2,
            0xC08002 => return self.inputs.p3p4,
            0xC08004 => return self.inputs.service,
            0xC08006 => {
                if pgm_common::experiment::experiment("DSW_FF") {
                    return self.inputs.dsw | 0xFF00; // variante Q-DSW (T701)
                }
                return self.inputs.dsw;
            }
            _ => {}
        }

        // (8) IO space: latches, RTC, Z80 window
        if let Some(val) = self.io_read(addr, uds, lds) {
            return val;
        }

        // (9) Unmapped: read 0 (Q-UNMAP ; variante T701 : 0xFFFF)
        if pgm_common::experiment::experiment("UNMAP_FFFF") {
            0xFFFF
        } else {
            0
        }
    }

    /// Write a word to the bus.
    pub fn write16(&mut self, addr: u32, data: u16, uds: bool, lds: bool) {
        let addr = addr & 0xFF_FFFF;

        // (1) Protection chip first (avec la RAM partagée et la ROM igs022 pour l'IGS022)
        let shared: &mut [u16] = match self.shared_ram {
            Some((_, ref mut ram)) => &mut ram[..],
            None => &mut [],
        };
        if self
            .prot
            .write_ext(addr, data, uds, lds, shared, &self.prot_rom)
        {
            return;
        }

        // (2) nop_range: write ignored (e.g. drgw2 protection at 0xD00000-0xD00FFF)
        if let Some((start, end)) = self.nop_range {
            if (start..=end).contains(&addr) {
                return;
            }
        }

        // (3) Shared protection RAM (e.g. killbld/drgw3 at 0x300000, 0x2000 words)
        if let Some((base, ref mut ram)) = self.shared_ram {
            if addr >= base && addr < base + (ram.len() as u32) * 2 {
                let word = ((addr - base) >> 1) as usize;
                ram[word] = combine_data(ram[word], data, uds, lds);
                return;
            }
        }

        // (4) ROM writes ignored (up to rom_end)
        if addr <= self.rom_end {
            return;
        }

        // (5) RAM: 0x800000-0x8FFFFF, mirrored at 0x20000 words
        if (0x800000..=0x8FFFFF).contains(&addr) {
            let word = ((addr & 0x1FFFF) >> 1) as usize;
            self.ram[word] = combine_data(self.ram[word], data, uds, lds);
            return;
        }

        // (4) Video VRAM: 0x900000-0x9FFFFF
        if (0x900000..=0x9FFFFF).contains(&addr) {
            let word = ((addr & 0x7FFF) >> 1) as usize;
            self.video.vram_write(word, data, uds, lds);
            return;
        }

        // (5) Palette: 0xA00000-0xA011FF
        if (0xA00000..=0xA011FF).contains(&addr) {
            let word = ((addr - 0xA00000) >> 1) as usize;
            self.palette[word] = combine_data(self.palette[word], data, uds, lds);
            return;
        }

        // (6) Video registers: 0xB00000-0xB0FFFF
        if (0xB00000..=0xB0FFFF).contains(&addr) {
            let word = ((addr & 0xFFFF) >> 1) as usize;
            self.video.regs_write(word, data, uds, lds);
            return;
        }

        // (7) Inputs: write to 0xC08006 ignored (coin counters not emulated)
        if addr == 0xC08006 {
            return;
        }

        // (8) IO space: latches, RTC, Z80 control/window
        if self.io_write(addr, data, uds, lds) {
            return;
        }

        // (9) Watchdog: 0x700006 write ignored
        if addr == 0x700006 {
            // Ignored
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chip_stub::NullChip;
    use crate::video_stub::NullVideo;

    fn make_bus() -> PgmBus<NullVideo, NullChip> {
        // ROM: 0x400000 bytes with rom[0..4] = [0x00, 0x82, 0x00, 0x00]
        let mut rom = vec![0u8; 0x400000];
        rom[0] = 0x00;
        rom[1] = 0x82;
        rom[2] = 0x00;
        rom[3] = 0x00;

        let video = NullVideo::new();
        let prot = Protection::for_init("init_espgal");
        let rtc = V3021::new(2000, 1, 1, 0, 0, 0);
        let sound = SoundBoard::new(NullChip::default());

        PgmBus::new(MapKind::Cave, rom, video, prot, rtc, sound)
    }

    #[test]
    fn test_rom_read() {
        let mut bus = make_bus();
        // read16(0x000000) == 0x0082 (big-endian word from bytes [0x00, 0x82])
        assert_eq!(bus.read16(0x000000, true, true), 0x0082);
    }

    #[test]
    fn test_rom_write_ignored() {
        let mut bus = make_bus();
        bus.write16(0x000000, 0xFFFF, true, true);
        // ROM unchanged: still reads 0x0082
        assert_eq!(bus.read16(0x000000, true, true), 0x0082);
    }

    #[test]
    fn test_rom_beyond_len() {
        let mut bus = make_bus();
        // ROM is 0x400000 bytes; read beyond that returns 0
        assert_eq!(bus.read16(0x3FFFFE, true, true), 0);
    }

    #[test]
    fn test_ram_rw() {
        let mut bus = make_bus();
        // write16(0x800010, 0xBEEF) -> read16(0x800010) == 0xBEEF
        bus.write16(0x800010, 0xBEEF, true, true);
        assert_eq!(bus.read16(0x800010, true, true), 0xBEEF);
    }

    #[test]
    fn test_ram_mirror() {
        let mut bus = make_bus();
        // write at 0x800010, read at mirrored address 0x8E0010 (differs by 0xE0000)
        bus.write16(0x800010, 0xBEEF, true, true);
        assert_eq!(bus.read16(0x8E0010, true, true), 0xBEEF);
    }

    #[test]
    fn test_ram_combine_data() {
        let mut bus = make_bus();
        // Write full word
        bus.write16(0x800010, 0xBEEF, true, true);
        assert_eq!(bus.read16(0x800010, true, true), 0xBEEF);

        // Write only low byte (lds=true, uds=false)
        bus.write16(0x800011, 0x0012, false, true);
        assert_eq!(bus.read16(0x800010, true, true), 0xBE12);
    }

    #[test]
    fn test_nvram_load() {
        let mut bus = make_bus();
        // NVRAM: bytes [0x01, 0x00] at offset 0x3800 -> word at 0x803800 == 0x0001
        let mut sram = vec![0u8; 0x4000];
        sram[0x3800] = 0x01;
        sram[0x3801] = 0x00;
        bus.load_nvram(Some(&sram));
        assert_eq!(bus.read16(0x803800, true, true), 0x0001);
    }

    #[test]
    fn test_nvram_byte_order() {
        let mut bus = make_bus();
        // Bytes [0x98, 0x36] -> word 0x3698 (little-endian)
        let mut sram = vec![0u8; 0x4000];
        sram[0x3800] = 0x98;
        sram[0x3801] = 0x36;
        bus.load_nvram(Some(&sram));
        assert_eq!(bus.read16(0x803800, true, true), 0x3698);
    }

    #[test]
    fn test_nvram_none() {
        let mut bus = make_bus();
        // Write something to RAM first
        bus.write16(0x800010, 0xBEEF, true, true);
        // load_nvram(None) clears RAM
        bus.load_nvram(None);
        assert_eq!(bus.read16(0x800010, true, true), 0);
    }

    #[test]
    fn test_palette_rw() {
        let mut bus = make_bus();
        // write16(0xA011FE, 0x7FFF) -> palette[0x8FF] == 0x7FFF
        bus.write16(0xA011FE, 0x7FFF, true, true);
        assert_eq!(bus.palette[0x8FF], 0x7FFF);

        // read16(0xA01200) == 0 (beyond palette range)
        assert_eq!(bus.read16(0xA01200, true, true), 0);
    }

    #[test]
    fn test_video_vram_rw() {
        let mut bus = make_bus();
        // write16(0x904000, 0x1234) -> NullVideo.vram[0x2000] == 0x1234
        bus.write16(0x904000, 0x1234, true, true);
        assert_eq!(bus.video.vram[0x2000], 0x1234);

        // write16(0x9F8000, 0x5555) -> vram[0x0000] (0x9F8000 & 0x7FFF = 0)
        bus.write16(0x9F8000, 0x5555, true, true);
        assert_eq!(bus.video.vram[0x0000], 0x5555);
    }

    #[test]
    fn test_video_regs_rw() {
        let mut bus = make_bus();
        // write16(0xB02000, 7) -> regs[0x1000] == 7
        bus.write16(0xB02000, 7, true, true);
        assert_eq!(bus.video.regs[0x1000], 7);
    }

    #[test]
    fn test_inputs_read() {
        let mut bus = make_bus();
        // inputs.p1p2 = 0xFFFE -> read16(0xC08000) == 0xFFFE
        bus.inputs.p1p2 = 0xFFFE;
        assert_eq!(bus.read16(0xC08000, true, true), 0xFFFE);

        // Default DSW: 0x00FF (bits 0-7 = DIP SW1 active low)
        assert_eq!(bus.read16(0xC08006, true, true), 0x00FF);
    }

    #[test]
    fn test_inputs_write_ignored() {
        let mut bus = make_bus();
        // Write to coin counter address ignored
        bus.write16(0xC08006, 0x0001, true, true);
        assert_eq!(bus.read16(0xC08006, true, true), 0x00FF);
    }

    #[test]
    fn test_watchdog_write_ignored() {
        let mut bus = make_bus();
        // Write to watchdog address ignored (no crash)
        bus.write16(0x700006, 0xFFFF, true, true);
    }

    #[test]
    fn test_unmapped_read_zero() {
        let mut bus = make_bus();
        assert_eq!(bus.read16(0x123456, true, true), 0);
    }

    #[test]
    fn test_protection_espgal_s2() {
        let mut bus = make_bus();
        // Protection espgal: write16(0x400000, 0) ; write16(0x400002, 0x0099) -> read16(0x400000) == 0x0101
        bus.write16(0x400000, 0, true, true);
        bus.write16(0x400002, 0x0099, true, true);
        assert_eq!(bus.read16(0x400000, true, true), 0x0101);
    }

    #[test]
    fn test_protection_read_unmapped() {
        let mut bus = make_bus();
        // read16(0x123456) == 0 (not in protection range)
        assert_eq!(bus.read16(0x123456, true, true), 0);
    }
}
