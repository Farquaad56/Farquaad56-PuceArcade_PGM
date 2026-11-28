//! Boucle de trame : le 68000 avance une horloge à la fois, le reste suit par catch-up.
//! spec: docs/ARCHITECTURE.md §Ordonnanceur

use crate::host68k::Host68k;
use pgm_common::clock::{Tick, TICKS_PER_FRAME};
use puce_m68k::cpu::Cpu as Cpu68k;

impl super::machine::Machine {
    /// Exécute une trame complète (jusqu'au prochain VBLANK).
    pub fn run_frame(&mut self) {
        self.frame_done = false;
        // Frontière absolue (multiple de TICKS_PER_FRAME) : le dépassement de finish_instruction
        // ne doit pas s'accumuler d'une trame à l'autre (sinon ~7 000 ticks de dérive par trame).
        self.frame_start = self.now - self.now % TICKS_PER_FRAME;

        loop {
            let (cpu, mut host): (&mut Cpu68k, Host68k<'_>) = self.split();
            cpu.step_clock(&mut host);
            if *host.frame_done {
                break;
            }
        }
        self.finish_instruction();

        // Mix audio for this frame (until = end of frame boundary)
        let until: Tick = self.frame_start + TICKS_PER_FRAME;
        self.mix_audio(until);
    }

    /// Termine l'instruction en cours (avant un savestate ou un instantané de débogueur).
    pub fn finish_instruction(&mut self) {
        while !self.cpu.at_instruction_boundary() {
            let (cpu, mut host): (&mut Cpu68k, Host68k<'_>) = self.split();
            cpu.step_clock(&mut host);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::machine::{testutil, Machine};
    use pgm_cart::config::RtcDate;

    /// Programme NOP infini : vecteurs SSP/PC puis BRA.S * (boucle sur place).
    fn nop_loop_machine() -> Machine {
        // Vecteurs de reset en 0x000000 (SSP = 0x820000) et 0x000004 (PC = 0x400)
        let program: Vec<(u32, &[u8])> = vec![
            (0x000000, &[0x00, 0x82, 0x00, 0x00]), // SSP
            (0x000004, &[0x00, 0x00, 0x04, 0x00]), // PC = 0x400
            (0x400, &[0x60, 0xFE]),                // BRA.S * - boucle infinie sur place
        ];

        let game = testutil::synthetic_game(&program);
        Machine::new(game, RtcDate::default()).unwrap()
    }

    #[test]
    fn nop_loop_runs_full_frame() {
        let mut m = nop_loop_machine();
        m.run_frame();

        // now >= TICKS_PER_FRAME (frame complète terminée)
        assert!(
            m.now >= pgm_common::clock::TICKS_PER_FRAME,
            "now={} < {}",
            m.now,
            pgm_common::clock::TICKS_PER_FRAME
        );

        // now < TICKS_PER_FRAME + marge (200 cycles 68k) - pas trop au-delà
        let margin = 200 * 5292;
        assert!(
            m.now < pgm_common::clock::TICKS_PER_FRAME + margin,
            "now={} >= {}",
            m.now,
            pgm_common::clock::TICKS_PER_FRAME + margin
        );

        // Carte son synchronisée : sound.time dans ]now-12500, now]
        assert!(
            m.bus.sound.time <= m.now,
            "sound.time={} > now={}",
            m.bus.sound.time,
            m.now
        );
        assert!(
            m.bus.sound.time + 12500 > m.now,
            "sound.time+12500={} <= now={}",
            m.bus.sound.time + 12500,
            m.now
        );
    }

    #[test]
    fn second_frame_advances_time() {
        let mut m = nop_loop_machine();
        m.run_frame();

        m.run_frame();

        // Deuxième trame : now >= TICKS_PER_FRAME * 2
        assert!(
            m.now >= pgm_common::clock::TICKS_PER_FRAME * 2,
            "now={} < {}",
            m.now,
            pgm_common::clock::TICKS_PER_FRAME * 2
        );
    }

    #[test]
    fn frame_boundaries_do_not_drift() {
        let mut m = nop_loop_machine();
        for _ in 0..50 {
            m.run_frame();
        }
        // Fin de la trame 50 : juste après 50 × TICKS_PER_FRAME (au plus une instruction de plus)
        let end = pgm_common::clock::TICKS_PER_FRAME * 50;
        assert!(
            m.now >= end && m.now - end < 100_000,
            "now={} end={}",
            m.now,
            end
        );
    }

    #[test]
    fn sound_latch_write_visible() {
        // Programme : écrit $AB dans le latch1 (0xC00004) puis boucle
        let program: Vec<(u32, &[u8])> = vec![
            (0x000000, &[0x00, 0x82, 0x00, 0x00]), // SSP
            (0x000004, &[0x00, 0x00, 0x04, 0x00]), // PC = 0x400
            // MOVE.W #$AB,($C00004).L : 33FC 00AB 00C0 0004
            (0x400, &[0x33, 0xFC, 0x00, 0xAB, 0x00, 0xC0, 0x00, 0x04]),
            // BRA.S * à 0x408
            (0x408, &[0x60, 0xFE]),
        ];

        let game = testutil::synthetic_game(&program);
        let mut m = Machine::new(game, RtcDate::default()).unwrap();
        m.run_frame();

        // Le latch doit avoir reçu la valeur
        assert_eq!(m.bus.sound.latch[1], 0xAB, "latch[1] should be 0xAB");
    }

    #[test]
    fn deterministic_execution() {
        let mut m1 = nop_loop_machine();
        let mut m2 = nop_loop_machine();

        for _ in 0..3 {
            m1.run_frame();
            m2.run_frame();
        }

        // Même temps écoulé
        assert_eq!(m1.now, m2.now, "now differs");

        // Même état CPU complet
        assert_eq!(
            format!("{:?}", m1.cpu.state()),
            format!("{:?}", m2.cpu.state()),
            "CPU state differs"
        );
        // Boucle BRA.S en 0x400 : avec la prélecture de deux mots, le PC visible vaut 0x404.
        assert_eq!(
            m1.cpu.state().pc,
            0x404,
            "le programme doit boucler en 0x400"
        );

        // Même état Z80
        assert_eq!(m1.z80.regs.pc, m2.z80.regs.pc, "Z80 PC differs");
    }

    #[test]
    fn latch_68k_to_z80() {
        // Programme : le 68000 copie dans la RAM du Z80 un programme qui lit le latch 1
        // et l'écrit en 0x9000, puis libère le Z80 et écrit 0xA5 dans le latch 1.
        let program: Vec<(u32, &[u8])> = vec![
            (0x000000, &[0x00, 0x82, 0x00, 0x00]), // SSP
            (0x000004, &[0x00, 0x00, 0x04, 0x00]), // PC = 0x400
            // Z80 code: LD BC,8400h ; IN A,(C) ; LD (9000h),A ; JR -7
            (0x400, &[0x33, 0xFC, 0x01, 0x00, 0x00, 0xC1, 0x00, 0x00]), // MOVE.W #0x0100,($C10000).L
            (0x408, &[0x33, 0xFC, 0x84, 0xED, 0x00, 0xC1, 0x00, 0x02]), // MOVE.W #0x84ED,($C10002).L
            (0x410, &[0x33, 0xFC, 0x78, 0x32, 0x00, 0xC1, 0x00, 0x04]), // MOVE.W #0x7832,($C10004).L
            (0x418, &[0x33, 0xFC, 0x00, 0x90, 0x00, 0xC1, 0x00, 0x06]), // MOVE.W #0x0090,($C10006).L
            (0x420, &[0x33, 0xFC, 0x18, 0xF9, 0x00, 0xC1, 0x00, 0x08]), // MOVE.W #0x18F9,($C10008).L
            (0x428, &[0x33, 0xFC, 0x50, 0x50, 0x00, 0xC0, 0x00, 0x08]), // MOVE.W #0x5050,($C00008).L (release Z80)
            (0x430, &[0x33, 0xFC, 0x00, 0xA5, 0x00, 0xC0, 0x00, 0x04]), // MOVE.W #0x00A5,($C00004).L (latch 1)
            (0x438, &[0x60, 0xFE]),                                     // BRA.S *
        ];

        let game = testutil::synthetic_game(&program);
        let mut m = Machine::new(game, RtcDate::default()).unwrap();
        m.run_frame();

        // Le Z80 a lu le latch et écrit la valeur en 0x9000
        assert_eq!(
            m.bus.sound.ram[0x9000], 0xA5,
            "Z80 should have written 0xA5 to RAM"
        );
        assert!(!m.bus.sound.halted, "Z80 should be running");
    }
}
