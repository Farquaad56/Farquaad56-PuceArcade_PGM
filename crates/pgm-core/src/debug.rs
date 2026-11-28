//! Débogage (T503) : pas à pas du 68000 et lectures mémoire SANS effet de bord.
//! spec: docs/spec/01 §68000 et §Z80 (cartes mémoire)

use crate::host68k::Host68k;
use crate::machine::Machine;
use puce_m68k::cpu::Cpu as Cpu68k;

impl Machine {
    /// Exécute une instruction du 68000 (le Z80 et la vidéo suivent par catch-up).
    pub fn step_instruction(&mut self) {
        // Exécuter exactement une instruction, quelle que soit l'état actuel.
        loop {
            let (cpu, mut host): (&mut Cpu68k, Host68k<'_>) = self.split();
            cpu.step_clock(&mut host);
            if self.cpu.at_instruction_boundary() {
                break;
            }
        }
    }

    /// Octet de l'espace 68000 : ROM, RAM, vidéo, palette, registres, fenêtre Z80.
    /// E/S, protection et zones non mappées -> 0xFF (pas d'effet de bord).
    pub fn peek68k(&self, addr: u32) -> u8 {
        let a = (addr & 0xFF_FFFF) as usize;
        let hi = a & 1 == 0; // octet pair = poids fort
        let byte = |w: u16| if hi { (w >> 8) as u8 } else { w as u8 };

        match a {
            // spec: docs/spec/01 §68000 — ROM programme 000000-3FFFFF
            0..=0x3F_FFFF => self.bus.rom.get(a).copied().unwrap_or(0),
            // spec: docs/spec/01 §68000 — RAM principale 800000-8FFFFF (miroir 0x20000)
            0x80_0000..=0x8F_FFFF => {
                let word = (a & 0x1FFFF) >> 1;
                byte(self.bus.ram[word])
            }
            // spec: docs/spec/01 §68000 — RAM vidéo IGS023 900000-9FFFFF (décalage mot)
            0x90_0000..=0x9F_FFFF => {
                let word = (a & 0x7FFF) >> 1;
                byte(self.bus.video.videoram_r(word))
            }
            // spec: docs/spec/01 §68000 — RAM palette A00000-A011FF (0x900 mots)
            0xA0_0000..=0xA0_11FF => {
                let word = (a & 0xFFF) >> 1;
                byte(self.bus.palette[word])
            }
            // spec: docs/spec/01 §68000 — registres vidéo B00000-B0FFFF (lecture directe)
            0xB0_0000..=0xB0_FFFF => {
                let word = (a & 0x7FFF) >> 1;
                byte(self.bus.video.videoregs[word])
            }
            // spec: docs/spec/01 §68000 — fenêtre Z80 C10000-C1FFFF (octet direct)
            0xC1_0000..=0xC1_FFFF => self.bus.sound.ram[a - 0xC1_0000],
            // E/S, protection, RTC et zones non mappées -> 0xFF (pas d'effet de bord)
            _ => 0xFF,
        }
    }

    /// Octet de l'espace Z80 : RAM 64 Kio uniquement.
    pub fn peek_z80(&self, addr: u16) -> u8 {
        self.bus.sound.ram[addr as usize]
    }
}

#[cfg(test)]
mod tests {
    use crate::machine::{testutil, Machine};
    use pgm_cart::config::RtcDate;

    fn nop_machine() -> Machine {
        let program: Vec<(u32, &[u8])> = vec![
            (0x000000, &[0x00, 0xFF, 0x80, 0x00]),          // SSP vector
            (0x000004, &[0x00, 0x00, 0x04, 0x00]),          // PC = 0x400
            (0x400, &[0x4E, 0x71, 0x4E, 0x71, 0x60, 0xFE]), // NOP, NOP, BRA.S *
        ];
        let mut m = Machine::new(testutil::synthetic_game(&program), RtcDate::default()).unwrap();
        // CPU n'a pas lu les vecteurs lors du reset ; forcer PC au début du programme.
        m.cpu.regs.pc = 0x400;
        m
    }

    #[test]
    fn step_advances_one_instruction() {
        let mut m = nop_machine();
        // PC initial : 0x400 (début du programme)
        assert_eq!(m.cpu.state().pc, 0x400);
        m.step_instruction(); // premier NOP
                              // Avec prélecture de deux mots, le PC visible est en avance.
                              // Après un NOP à 0x400, PC visible = 0x404 (prélecture du NOP suivant + BRA.S).
        assert_eq!(m.cpu.state().pc, 0x404);
        m.step_instruction(); // deuxième NOP
                              // Après le second NOP à 0x402, PC visible = 0x406 (prélecture de BRA.S + mot suivant).
        assert_eq!(m.cpu.state().pc, 0x406);
        assert!(m.cpu.at_instruction_boundary());
    }

    #[test]
    fn peek_rom_vectors() {
        let m = nop_machine();
        // SSP vector high byte at address 1
        assert_eq!(m.peek68k(0x000001), 0x82);
        // PC vector bytes at addresses 4-7
        assert_eq!(m.peek68k(0x000004), 0x00);
        assert_eq!(m.peek68k(0x000005), 0x00);
        assert_eq!(m.peek68k(0x000006), 0x04);
        assert_eq!(m.peek68k(0x000007), 0x00);
    }

    #[test]
    fn peek_ram_with_mirroring() {
        let mut m = nop_machine();
        // Write a word to RAM at base address
        m.bus.write16(0x800000, 0xBEEF, true, true);
        // Read back high byte at base
        assert_eq!(m.peek68k(0x800000), 0xBE);
        // Read low byte at mirrored address (0x8E0001 = 0x800000 + 0xE0001, word offset 0)
        assert_eq!(m.peek68k(0x8E0001), 0xEF);
    }

    #[test]
    fn peek_unmapped_returns_ff() {
        let m = nop_machine();
        // Protection area not read (would have side effect)
        assert_eq!(m.peek68k(0x400000), 0xFF);
        // RTC area not read (would have side effect)
        assert_eq!(m.peek68k(0xC00006), 0xFF);
    }

    #[test]
    fn peek_z80_and_window() {
        let mut m = nop_machine();
        // Write to Z80 RAM directly
        m.bus.sound.ram[0x1234] = 0x56;
        // Read via peek_z80
        assert_eq!(m.peek_z80(0x1234), 0x56);
        // Read via 68000 Z80 window at C10000+addr
        assert_eq!(m.peek68k(0xC11234), 0x56);
    }

    #[test]
    fn peeks_have_no_side_effect() {
        let mut m = nop_machine();
        m.run_frame();
        // Écrire un mot complet (0x12 en octet pair, 0x34 en octet impair)
        m.bus.ram[0] = 0x1234;
        let before = m.save_state();
        assert_eq!(m.peek68k(0x800000), 0x12); // octet pair = poids fort
        assert_eq!(m.peek68k(0x800001), 0x34); // octet impair = poids faible
        assert_eq!(m.peek68k(0x900000), 0x00); // videoram vierge (pas d'écriture)
        assert_eq!(m.peek68k(0xA00000), 0x00);
        assert_eq!(m.peek68k(0xB00000), 0x00);
        assert_eq!(m.peek_z80(0x0000), 0x00);
        assert_eq!(m.save_state(), before);
    }
}
