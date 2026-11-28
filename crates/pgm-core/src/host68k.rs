//! Hôte du 68000 : bus cadencé à l'horloge et rattrapage (catch-up) de la carte son.
//! spec: docs/ARCHITECTURE.md §Ordonnanceur, docs/spec/03-audio-z80-ics2115.md §Ordonnancement

use pgm_common::clock::{Tick, TICKS_PER_68K};
use puce_m68k::bus::Bus;
use puce_m68k::cpu::Cpu as Cpu68k;
use puce_m68k::pins::Pins;

/// Références disjointes vers les champs de `Machine` autres que `cpu`.
pub struct Host68k<'a> {
    pub bus: &'a mut pgm_bus::map68k::PgmBus<
        pgm_gfx::video::Video,
        pgm_ics2115::clocked::ClockedIcs2115,
    >,
    pub z80: &'a mut puce_z80::Cpu,
    pub now: &'a mut Tick,
    pub frame_done: &'a mut bool,
    pub frame_start: Tick,
}

impl super::machine::Machine {
    /// Sépare le CPU de l'hôte (qui emprunte tout le reste).
    pub fn split(&mut self) -> (&mut Cpu68k, Host68k<'_>) {
        (
            &mut self.cpu,
            Host68k {
                bus: &mut self.bus,
                z80: &mut self.z80,
                now: &mut self.now,
                frame_done: &mut self.frame_done,
                frame_start: self.frame_start,
            },
        )
    }
}

impl Bus for Host68k<'_> {
    fn read(&mut self, addr: u32, _fc: u8, uds: bool, lds: bool) -> u16 {
        self.bus.read16(addr, uds, lds)
    }

    fn write(&mut self, addr: u32, _fc: u8, uds: bool, lds: bool, data: u16) {
        self.bus.write16(addr, data, uds, lds);
    }

    fn wait_clocks(&mut self, _addr: u32, _write: bool) -> u8 {
        // Q-WAIT : 0 partout (ADR-001)
        0
    }

    fn ipl(&mut self) -> u8 {
        self.bus.ipl()
    }

    fn int_ack(&mut self, level: u8) -> Option<u8> {
        // Autovecteur : effacer les drapeaux IPL, pas de vecteur retourné
        self.bus.int_ack(level);
        None
    }

    fn on_tick(&mut self, _pins: Pins) {
        // Avancer l'horloge du 68000 (ticks entiers, pas de fraction)
        *self.now += TICKS_PER_68K;

        // Catch-up de la carte son (Z80 + ICS2115)
        self.bus.sound.advance_to(*self.now, self.z80);

        // Événements vidéo et RTC (T402 : module events.rs avec fonction vide pour l'instant)
        crate::events::run_events(self);

        // Fin de trame : TICKS_PER_FRAME ticks après le début de cette trame
        let frame_end = self.frame_start + pgm_common::clock::TICKS_PER_FRAME;
        if *self.now >= frame_end {
            *self.frame_done = true;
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
        assert_eq!(
            m.bus.sound.latch[1], 0xAB,
            "latch[1] should be 0xAB after CPU write"
        );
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
}
