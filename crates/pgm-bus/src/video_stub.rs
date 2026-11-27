//! Null video port stub for testing (no actual rendering).
//! spec: docs/spec/01 §68000 — VideoPort trait

use crate::map68k::VideoPort;

/// Stub video port that stores VRAM and registers in memory.
#[derive(Clone, Debug)]
pub struct NullVideo {
    pub vram: Vec<u16>,
    pub regs: Vec<u16>,
    pub sprite_latches: Vec<Vec<u16>>,
}

impl NullVideo {
    /// Create a new NullVideo with 0x4000 words of VRAM and 0x8000 words of registers.
    pub fn new() -> Self {
        Self {
            vram: vec![0; 0x4000],
            regs: vec![0; 0x8000],
            sprite_latches: Vec::new(),
        }
    }
}

impl VideoPort for NullVideo {
    fn vram_read(&mut self, w: usize) -> u16 {
        if w < self.vram.len() {
            self.vram[w]
        } else {
            0
        }
    }

    fn vram_write(&mut self, w: usize, data: u16, _uds: bool, _lds: bool) {
        if w < self.vram.len() {
            self.vram[w] = data;
        }
    }

    fn regs_read(&mut self, w: usize) -> u16 {
        if w < self.regs.len() {
            self.regs[w]
        } else {
            0
        }
    }

    fn regs_write(&mut self, w: usize, data: u16, _uds: bool, _lds: bool) {
        if w < self.regs.len() {
            self.regs[w] = data;
        }
    }

    fn latch_sprites(&mut self, ram: &[u16]) {
        self.sprite_latches.push(ram.to_vec());
    }
}
