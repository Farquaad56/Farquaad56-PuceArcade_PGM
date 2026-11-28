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
    // T402 : champs pour les événements de trame
    pub fb: &'a mut pgm_common::Framebuffer,
    pub frame: &'a mut u64,
    pub next_irq4: &'a mut Tick,
    pub next_vblank: &'a mut Tick,
    pub next_rtc: &'a mut Tick,
    pub irq4_disabled: bool,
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
                // T402 : champs pour les événements de trame
                fb: &mut self.fb,
                frame: &mut self.frame,
                next_irq4: &mut self.next_irq4,
                next_vblank: &mut self.next_vblank,
                next_rtc: &mut self.next_rtc,
                irq4_disabled: self.irq4_disabled,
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

    /// Programme IRQ : vecteurs niveau 4 (0x600) et 6 (0x500), compteurs en RAM.
    fn irq_counter_machine() -> Machine {
        // Vecteurs de reset + IRQ
        let program: Vec<(u32, &[u8])> = vec![
            (0x000000, &[0x00, 0x82, 0x00, 0x00]), // SSP
            (0x000004, &[0x00, 0x00, 0x04, 0x00]), // PC = 0x400
            (0x000070, &[0x00, 0x00, 0x06, 0x00]), // IRQ niveau 4 -> 0x600
            (0x000078, &[0x00, 0x00, 0x05, 0x00]), // IRQ niveau 6 -> 0x500
            // Programme principal : masque IRQ, boucle
            (0x400, &[0x46, 0xFC, 0x20, 0x00, 0x60, 0xFE]),
            // IRQ6 handler : inc compteur en 0x801000, RTE
            (0x500, &[0x52, 0xB9, 0x00, 0x80, 0x10, 0x00, 0x4E, 0x73]),
            // IRQ4 handler : inc compteur en 0x801004, RTE
            (0x600, &[0x52, 0xB9, 0x00, 0x80, 0x10, 0x04, 0x4E, 0x73]),
        ];

        let game = testutil::synthetic_game(&program);
        Machine::new(game, RtcDate::default()).unwrap()
    }

    fn read_irq6_counter(m: &mut Machine) -> u32 {
        // Long at byte address 0x801000 (from ADDQ.L #1,$801000 in IRQ6 handler)
        let hi = m.bus.read16(0x801000, true, true);
        let lo = m.bus.read16(0x801002, true, true);
        ((hi as u32) << 16) | (lo as u32)
    }

    fn read_irq4_counter(m: &mut Machine) -> u32 {
        // Long at byte address 0x801004 (from ADDQ.L #1,$801004 in IRQ4 handler)
        let hi = m.bus.read16(0x801004, true, true);
        let lo = m.bus.read16(0x801006, true, true);
        ((hi as u32) << 16) | (lo as u32)
    }

    #[test]
    fn irq4_irq6_counters() {
        let mut m = irq_counter_machine();

        // Après 1 trame : IRQ6=1, IRQ4=0 (Q-IRQ4 : pas d'IRQ4 à la trame 0)
        m.run_frame();
        assert_eq!(read_irq6_counter(&mut m), 1, "IRQ6 counter after 1 frame");
        assert_eq!(read_irq4_counter(&mut m), 0, "IRQ4 counter after 1 frame");

        // Après 10 trames : IRQ6=10, IRQ4=9 (IRQ4 commence à la trame 2)
        for _ in 1..10 {
            m.run_frame();
        }
        assert_eq!(
            read_irq6_counter(&mut m),
            10,
            "IRQ6 counter after 10 frames"
        );
        assert_eq!(read_irq4_counter(&mut m), 9, "IRQ4 counter after 10 frames");
    }

    #[test]
    fn irq4_disabled() {
        let mut m = irq_counter_machine();
        m.irq4_disabled = true;

        for _ in 0..10 {
            m.run_frame();
        }

        assert_eq!(read_irq6_counter(&mut m), 10, "IRQ6 still fires");
        assert_eq!(read_irq4_counter(&mut m), 0, "IRQ4 disabled - no count");
    }

    #[test]
    fn render_palette_color() {
        // Programme : palette[0x3FF] = rouge (0xFF0000), boucle
        let program: Vec<(u32, &[u8])> = vec![
            (0x000000, &[0x00, 0x82, 0x00, 0x00]), // SSP
            (0x000004, &[0x00, 0x00, 0x04, 0x00]), // PC = 0x400
            // MOVE.W #$7C00,($A007FE).L -> palette[0x3FF] = rouge (offset 0x7FE = 0x3FF*2)
            (0x400, &[0x33, 0xFC, 0x7C, 0x00, 0x00, 0xA0, 0x07, 0xFE]),
            // Boucle
            (0x408, &[0x60, 0xFE]),
        ];

        let game = testutil::synthetic_game(&program);
        let mut m = Machine::new(game, RtcDate::default()).unwrap();

        m.run_frame();

        // Pixel (0,0) doit être rouge après rendu
        assert_eq!(m.fb.pixels[0], 0xFF0000, "pixel(0,0) should be red");
    }

    #[test]
    fn vblank_sprite_latch_order() {
        // ADR-004 : sprite écrit en trame N apparaît en trame N+1
        // Programme exact de la carte T402
        let program: Vec<(u32, &[u8])> = vec![
            (0x000000, &[0x00, 0x82, 0x00, 0x00]), // SSP
            (0x000004, &[0x00, 0x00, 0x04, 0x00]), // PC = 0x400
            // MOVE.W #$000A,($800000).L -> sprmask[0] = $000A (sprite actif)
            (0x400, &[0x33, 0xFC, 0x00, 0x0A, 0x00, 0x80, 0x00, 0x00]),
            // MOVE.W #$0014,($800004).L -> sprmask[2] = $0014 (y=20)
            (0x408, &[0x33, 0xFC, 0x00, 0x14, 0x00, 0x80, 0x00, 0x02]),
            // MOVE.W #$0100,($800008).L -> sprmask[4] = $0100 (width=3)
            (0x410, &[0x33, 0xFC, 0x01, 0x00, 0x00, 0x80, 0x00, 0x04]),
            // MOVE.W #$0000,($80000C).L -> sprmask[6] = $0000 (end of list)
            (0x418, &[0x33, 0xFC, 0x00, 0x00, 0x00, 0x80, 0x00, 0x06]),
            // MOVE.W #$0201,($800010).L -> sprcol[0] = $0201 (palette 1)
            (0x420, &[0x33, 0xFC, 0x02, 0x01, 0x00, 0x80, 0x00, 0x08]),
            // MOVE.W #$03E0,($A00084).L -> palette[0x42] = vert (RGB565)
            (0x428, &[0x33, 0xFC, 0x03, 0xE0, 0x00, 0xA0, 0x00, 0x42]),
            // Boucle
            (0x430, &[0x60, 0xFE]),
        ];

        let game = testutil::synthetic_game(&program);
        let mut m = Machine::new(game, RtcDate::default()).unwrap();

        // Trame 1 : sprite écrit mais pas encore latché -> pixel noir
        m.run_frame();
        let pixel_after_1 = m.fb.pixels[20 * 448 + 10];
        assert_eq!(pixel_after_1, 0x000000, "frame 1: sprite not yet visible");

        // Trame 2 : sprite latché au VBLANK précédent -> pixel vert
        m.run_frame();
        let pixel_after_2 = m.fb.pixels[20 * 448 + 10];
        assert_eq!(pixel_after_2, 0x00FF00, "frame 2: sprite visible (green)");
    }

    #[test]
    fn rtc_advances_one_second() {
        let mut m = nop_loop_machine();

        // 60 trames ≈ 1.0137s -> RTC doit avancer d'une seconde
        for _ in 0..60 {
            m.run_frame();
        }

        assert_eq!(m.bus.rtc.date.6, 1, "RTC should advance by 1 second");
    }
}
