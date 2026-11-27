//! Stub sound chip for testing (no actual audio).
//! spec: docs/spec/01 §Z80

use crate::sound::SoundChip;

/// Null sound chip that records writes and provides configurable IRQ.
#[derive(Clone, Debug)]
pub struct NullChip {
    pub irq: bool,
    pub log: Vec<(u8, u8)>,
    pub regs: [u8; 4],
}

impl NullChip {
    pub fn new() -> Self {
        Self {
            irq: false,
            log: Vec::new(),
            regs: [0; 4],
        }
    }
}

impl Default for NullChip {
    fn default() -> Self {
        Self::new()
    }
}

impl SoundChip for NullChip {
    fn reset(&mut self) {
        self.irq = false;
        self.log.clear();
        self.regs = [0; 4];
    }

    fn read(&mut self, offset: u8) -> u8 {
        if offset == 0 {
            0
        } else if offset <= 3 {
            self.regs[offset as usize]
        } else {
            0
        }
    }

    fn write(&mut self, offset: u8, data: u8) {
        self.log.push((offset, data));
        if (1..=3).contains(&offset) {
            self.regs[offset as usize] = data;
        }
    }

    fn irq(&self) -> bool {
        self.irq
    }

    fn advance_to(&mut self, _ics_time: u64) {}
}
