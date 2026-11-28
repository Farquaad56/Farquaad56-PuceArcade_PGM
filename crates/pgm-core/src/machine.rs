//! pgm-core — Machine: construction, reset, accesseurs.
//! spec: docs/ARCHITECTURE.md §Ordonnanceur, docs/spec/00-clock-timing.md, docs/spec/01-memory-map-io.md

use std::sync::Arc;

use crate::machine_cfg;
use pgm_bus::map68k::PgmBus;
use pgm_bus::rtc::V3021;
use pgm_bus::sound::SoundBoard;
use pgm_cart::config::RtcDate;
use pgm_cart::game::Game;
use pgm_cart::romset::GameInfo;
use pgm_common::clock::{Tick, TICKS_PER_FRAME, TICKS_PER_RTC_SECOND};
use pgm_common::Framebuffer;
use pgm_gfx::video::{GfxRoms, Video};
use pgm_ics2115::clocked::ClockedIcs2115;
use pgm_prot::Protection;

/// Machine PGM complète (CPU 68000 + Z80 son + bus + vidéo).
pub struct Machine {
    pub cpu: puce_m68k::cpu::Cpu,
    pub z80: puce_z80::Cpu,
    pub bus: PgmBus<Video, ClockedIcs2115>,
    pub fb: Framebuffer,
    pub now: Tick,
    pub frame: u64,
    pub frame_start: Tick,
    pub frame_done: bool,
    pub next_vblank: Tick,
    pub next_irq4: Tick,
    pub next_rtc: Tick,
    pub irq4_disabled: bool,
    pub audio_next: Tick,
    pub audio_last: (i32, i32),
    pub audio_out: Vec<f32>,
    pub info: &'static GameInfo,
    pub gfx_roms: Arc<GfxRoms>,
    pub ics_rom: Arc<Vec<u8>>,
    pub sram_default: Option<Vec<u8>>,
    pub rtc_start: RtcDate,
}

impl Machine {
    /// Construit une machine à partir d'un jeu chargé.
    /// Charge la NVRAM UNE fois (à la construction), pas au reset.
    pub fn new(game: Game, rtc: RtcDate) -> Result<Self, String> {
        let info = game.info;

        // Détection du type de machine via la table de configuration
        let cfg = match machine_cfg::machine_config(info) {
            Some(cfg) => cfg,
            None => return Err(format!("machine non supportée : {}", info.machine)),
        };

        // ROMs graphiques
        let gfx_roms = Arc::new(GfxRoms::from_regions(
            game.regions.igs023.clone(),
            &game.regions.sprcol,
            &game.regions.sprmask,
        ));

        // Protection chip (détectée par init + input pour la région ASIC3)
        let prot = Protection::for_game(info.init, info.input);

        // RTC V3021
        let rtc_chip = V3021::new(rtc.year, rtc.month, rtc.day, rtc.hour, rtc.min, rtc.sec);

        // ICS2115 sound chip
        let ics_rom = Arc::new(game.regions.ics.clone());
        let ics = ClockedIcs2115::new(ics_rom.clone());

        // Sound board (Z80 + ICS)
        let sound = SoundBoard::new(ics);

        // Video
        let video = Video::new(gfx_roms.clone());

        // Bus principal
        let mut bus = PgmBus::new(
            cfg.map_kind,
            game.regions.maincpu.clone(),
            video,
            prot,
            rtc_chip,
            sound,
        );

        // Configurer la carte mémoire selon le type de machine
        bus.configure(cfg.rom_end, cfg.nop_range, cfg.shared_ram);
        bus.prot_rom = game.regions.igs022.clone().unwrap_or_default();

        // Charger la NVRAM UNE fois à la construction (pas au reset)
        if let Some(sram) = &game.regions.sram {
            bus.load_nvram(Some(&sram[..]));
        } else {
            bus.load_nvram(None);
        }

        // DSW initial
        bus.inputs.dsw = game.dsw as u16;

        // Construire la machine et appeler reset()
        let mut m = Machine {
            cpu: puce_m68k::cpu::Cpu::new(),
            z80: puce_z80::Cpu::new(),
            bus,
            fb: Framebuffer::default(),
            now: 0,
            frame: 0,
            frame_start: 0,
            frame_done: false,
            next_vblank: pgm_common::clock::TICKS_VBLANK_START,
            next_irq4: TICKS_PER_FRAME,
            next_rtc: TICKS_PER_RTC_SECOND,
            irq4_disabled: false,
            audio_next: 0,
            audio_last: (0, 0),
            audio_out: Vec::new(),
            info,
            gfx_roms,
            ics_rom,
            sram_default: game.regions.sram.clone(),
            rtc_start: rtc,
        };

        m.reset();
        Ok(m)
    }

    /// Reset matériel (touche reset). NE recharge PAS la NVRAM.
    pub fn reset(&mut self) {
        // Sound board : Z80 en HALT, ICS remis à zéro
        self.bus.sound.reset();

        // Video
        self.bus.video.reset();

        // Protection chip (IGS022 : remplissage de la RAM partagée + DMA automatique)
        self.bus.reset_prot();

        // RTC (préserve la date)
        self.bus.rtc.reset();

        // Latches et IRQs
        self.bus.irq4 = false;
        self.bus.irq6 = false;

        // CPU 68000 : reset lit SSP/PC depuis les vecteurs
        self.cpu.reset();

        // Z80 : nouveau CPU (état propre)
        self.z80 = puce_z80::Cpu::new();

        // Horloge et trame
        self.now = 0;
        self.frame = 0;
        self.frame_start = 0;
        self.frame_done = false;
        self.next_vblank = pgm_common::clock::TICKS_VBLANK_START;
        self.next_irq4 = TICKS_PER_FRAME; // Q-IRQ4 : pas d'IRQ4 à la trame 0
        if pgm_common::experiment::experiment("IRQ4_T0") {
            self.next_irq4 = 0; // variante Q-IRQ4 (T701)
        }
        self.next_rtc = TICKS_PER_RTC_SECOND;

        // Audio
        self.audio_next = 0;
        self.audio_last = (0, 0);
        self.audio_out.clear();

        // Framebuffer à zéro
        for pixel in self.fb.pixels.iter_mut() {
            *pixel = 0x00000000;
        }
    }

    /// Accès au framebuffer.
    pub fn framebuffer(&self) -> &Framebuffer {
        &self.fb
    }

    /// Nombre de trames émulees.
    pub fn frame_count(&self) -> u64 {
        self.frame
    }

    /// Définir les entrées (conserve le DSW).
    pub fn set_inputs(&mut self, i: pgm_bus::map68k::PgmInputs) {
        let dsw = self.bus.inputs.dsw;
        self.bus.inputs = i;
        self.bus.inputs.dsw = dsw;
    }

    /// Définir le DSW.
    pub fn set_dsw(&mut self, dsw: u8) {
        self.bus.inputs.dsw = dsw as u16;
    }
}

#[cfg(test)]
pub mod testutil {
    use super::*;
    use pgm_cart::regions::Regions;
    use pgm_cart::romset::find_game;

    /// Construit un jeu synthétique pour les tests.
    /// `program` : liste de (adresse, octets) à écrire dans maincpu.
    pub fn synthetic_game(program: &[(u32, &[u8])]) -> Game {
        let info = find_game("espgal").unwrap();

        // ROM maincpu : 0x600000 octets à zéro + programme
        let mut rom_data = vec![0u8; 0x600000];
        for (addr, bytes) in program {
            let start = *addr as usize;
            rom_data[start..start + bytes.len()].copy_from_slice(bytes);
        }

        // Vecteurs du 68000 : SSP en 0x000000, PC en 0x000004
        // SSP = 0x820000 (top of stack in RAM)
        rom_data[0] = 0x00;
        rom_data[1] = 0x82;
        rom_data[2] = 0x00;
        rom_data[3] = 0x00;
        // PC = 0x400 (programme principal)
        rom_data[4] = 0x00;
        rom_data[5] = 0x00;
        rom_data[6] = 0x04;
        rom_data[7] = 0x00;

        let regions = Regions {
            maincpu: rom_data,
            igs023: vec![0xFFu8; 0x20000], // tout transparent
            sprcol: {
                let mut v = vec![0u8; 0x100];
                v[8] = 0x01;
                v
            }, // pixel 0 valeur 1 (test T402)
            sprmask: {
                let mut v = vec![0xFFu8; 0x100];
                v[0] = 0x10;
                v[1] = 0x00;
                v[2] = 0x00;
                v[3] = 0x00;
                v[4] = 0xFE;
                v
            }, // test T402
            ics: vec![0u8; 0x1000],
            sram: None,
            prot: None,
            user1: None,
            igs022: None,
        };

        Game {
            info,
            regions,
            dsw: 0xFF,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::synthetic_game;
    use pgm_cart::regions::Regions;
    use pgm_cart::romset::find_game;

    #[test]
    fn machine_new_espgal_ok() {
        // Programme : RTS (retour) en 0x400
        let game = synthetic_game(&[(0x400, &[0x60, 0xFE])]);
        let m = Machine::new(game, RtcDate::default()).unwrap();

        // PC après reset : le crate puce-m68k initialise à 0 (pas de lecture vecteurs ici)
        // La liaison CPU-bus se fait dans une tâche ultérieure (T401+)
        assert_eq!(m.cpu.state().pc, 0);

        // Z80 en HALT après reset
        assert!(m.bus.sound.halted);

        // Pas de trame émulee encore
        assert_eq!(m.frame_count(), 0);
    }

    #[test]
    fn machine_new_orlegend_ok() {
        // Programme : RTS (retour) en 0x400
        let info = find_game("orlegend").unwrap();
        assert_eq!(info.machine, "pgm_asic3");

        let mut rom_data = vec![0u8; 0x600000];
        // Vecteurs : SSP en 0x000000, PC en 0x000004 (programme à 0x400)
        rom_data[0] = 0x00;
        rom_data[1] = 0x82;
        rom_data[2] = 0x00;
        rom_data[3] = 0x00;
        rom_data[4] = 0x00;
        rom_data[5] = 0x00;
        rom_data[6] = 0x04;
        rom_data[7] = 0x00;
        // Programme : RTS en 0x400
        rom_data[0x400] = 0x60;
        rom_data[0x401] = 0xFE;

        let regions = Regions {
            maincpu: rom_data,
            igs023: vec![0xFFu8; 0x20000],
            sprcol: vec![0u8; 0x100],
            sprmask: vec![0xFFu8; 0x100],
            ics: vec![0u8; 0x1000],
            sram: None,
            prot: None,
            user1: None,
            igs022: None,
        };

        let game = Game {
            info,
            regions,
            dsw: 0xFF,
        };
        let m = Machine::new(game, RtcDate::default()).unwrap();

        // Protection doit être Asic3 (détectée par init_orlegend + input orlegend)
        match &m.bus.prot {
            Protection::Asic3(_) => {}
            _ => panic!("expected Asic3 protection for orlegend"),
        }

        assert_eq!(m.cpu.state().pc, 0);
        assert!(m.bus.sound.halted);
        assert_eq!(m.frame_count(), 0);
    }

    #[test]
    fn nvram_loaded_once_at_construction() {
        // Jeu avec SRAM : b[0x3800] = 0x01 -> bus.ram[0x1C00] == 0x0001
        let mut rom_data = vec![0u8; 0x600000];
        // Vecteurs
        rom_data[4] = 0x00;
        rom_data[5] = 0x00;
        rom_data[6] = 0x04;
        rom_data[7] = 0x00;

        let mut sram = vec![0u8; 0x20000];
        sram[0x3800] = 0x01;

        let regions = Regions {
            maincpu: rom_data,
            igs023: vec![0xFFu8; 0x20000],
            sprcol: vec![0u8; 0x100],
            sprmask: vec![0xFFu8; 0x100],
            ics: vec![0u8; 0x1000],
            sram: Some(sram),
            prot: None,
            user1: None,
            igs022: None,
        };

        let info = find_game("espgal").unwrap();
        let game = Game {
            info,
            regions,
            dsw: 0xFF,
        };
        let mut m = Machine::new(game, RtcDate::default()).unwrap();

        // NVRAM chargée : bus.ram[0x1C00] == 0x0001 (mot à l'offset 0x3800)
        assert_eq!(m.bus.read16(0x803800, true, true), 0x0001);

        // Modifier la RAM puis reset : doit rester modifiée (pas de rechargement NVRAM)
        m.bus.write16(0x803800, 7, true, true);
        assert_eq!(m.bus.read16(0x803800, true, true), 7);

        m.reset();
        // Après reset, la valeur doit être conservée (pas rechargée depuis sram)
        assert_eq!(m.bus.read16(0x803800, true, true), 7);
    }

    #[test]
    fn set_inputs_preserves_dsw() {
        let game = synthetic_game(&[(0x400, &[0x60, 0xFE])]);
        let mut m = Machine::new(game, RtcDate::default()).unwrap();

        // DSW initial : game.dsw = 0xFF (u8) -> bus.inputs.dsw = 0x00FF (u16)
        assert_eq!(m.bus.inputs.dsw, 0x00FF);

        // set_inputs avec p1p2=0xFFFE
        let inputs = pgm_bus::map68k::PgmInputs {
            p1p2: 0xFFFE,
            p3p4: 0xFFFF,
            service: 0xFFFF,
            dsw: 0x0000, // sera ignoré
        };
        m.set_inputs(inputs);

        assert_eq!(m.bus.inputs.p1p2, 0xFFFE);
        assert_eq!(m.bus.inputs.dsw, 0x00FF); // conservé (valeur initiale)

        // set_dsw(0xFE) -> bus.read16(0xC08006) == 0x00FE
        m.set_dsw(0xFE);
        assert_eq!(m.bus.inputs.dsw, 0x00FE);
    }

    #[test]
    fn framebuffer_and_frame_count() {
        let game = synthetic_game(&[(0x400, &[0x60, 0xFE])]);
        let m = Machine::new(game, RtcDate::default()).unwrap();

        // Framebuffer est un Vec<u32> plat de 448*224 pixels (pas de width/height fields)
        assert_eq!(m.framebuffer().pixels.len(), 448 * 224);
        assert_eq!(m.frame_count(), 0);
    }
}
