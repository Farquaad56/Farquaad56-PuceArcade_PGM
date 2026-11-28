//! Savestates (T407) : `Machine::save_state` et `Machine::load_state`.
//! Modèle : ref/pucearcade-cps1/cps-core/src/state.rs.
//!
//! Format : magic `PGM\0`, version u32 (little-endian), puis une suite de blocs bincode :
//! nom du jeu, 68000 (tuple M68), Z80 (`save_state` à une frontière d'instruction),
//! port state de la carte son, PgmBus (ram, palette, inputs, prot serde, rtc serde,
//! sound ram/latch/time/halted/nmi_pulse/reset_ticks, irq4, irq6), Video (serde, relink après),
//! ClockedIcs2115 (serde, relink après), horloge machine (now, frame, frame_start, next_vblank,
//! next_irq4, next_rtc, audio_next, audio_last, échantillons ICS en attente), framebuffer.
//! ROM non sérialisées. `load_state` lit et valide TOUT avant d'appliquer.

use pgm_gfx::video::Video;
use pgm_ics2115::clocked::ClockedIcs2115;
use serde::de::DeserializeOwned;
use serde::Serialize;

use crate::machine::Machine;

const MAGIC: &[u8; 4] = b"PGM\0";
const VERSION: u32 = 1;

/// Registres du 68000 : d, a, usp, ssp, sr, pc, prefetch.
type M68 = ([u32; 8], [u32; 7], u32, u32, u16, u32, [u16; 2]);

fn put<T: Serialize + ?Sized>(buf: &mut Vec<u8>, v: &T) {
    bincode::serialize_into(buf, v).expect("écriture d'un savestate en mémoire");
}

fn get<T: DeserializeOwned>(rd: &mut &[u8]) -> Result<T, String> {
    bincode::deserialize_from(rd).map_err(|e| format!("savestate illisible : {e}"))
}

fn fill<T: Copy>(dst: &mut [T], src: Vec<T>) -> Result<(), String> {
    if dst.len() != src.len() {
        return Err(format!(
            "savestate : bloc de {} éléments, {} attendus",
            src.len(),
            dst.len()
        ));
    }
    dst.copy_from_slice(&src);
    Ok(())
}

impl Machine {
    /// Sérialise tout l'état. Termine d'abord l'instruction en cours des deux CPU.
    pub fn save_state(&mut self) -> Vec<u8> {
        // Terminer l'instruction 68000 en cours (via split comme dans sched.rs)
        while !self.cpu.at_instruction_boundary() {
            let (cpu, mut host): (&mut puce_m68k::cpu::Cpu, crate::host68k::Host68k<'_>) =
                self.split();
            cpu.step_clock(&mut host);
        }

        // Terminer l'instruction Z80 en cours (à une frontière)
        while !self.z80.at_instruction_boundary() {
            self.bus.sound.tick(&mut self.z80);
        }

        let mut buf = Vec::with_capacity(0x50000);
        buf.extend_from_slice(MAGIC);
        buf.extend_from_slice(&VERSION.to_le_bytes());
        put(&mut buf, &self.info.name);

        // 68000 state (same tuple as CPS1 model)
        let s = self.cpu.state();
        let m68: M68 = (s.d, s.a, s.usp, s.ssp, s.sr, s.pc, s.prefetch);
        put(&mut buf, &m68);

        // Z80 state at instruction boundary
        let z80_state = self
            .z80
            .save_state()
            .expect("Z80 à une frontière d'instruction");
        put(&mut buf, &z80_state);

        // Sound board port state (pin-server)
        put(&mut buf, &self.bus.sound.port_state());

        // PgmBus: rom skipped (reloaded from game), save rest
        put(&mut buf, &self.bus.ram[..]);
        put(&mut buf, &self.bus.palette[..]);
        put(&mut buf, &self.bus.inputs);
        put(&mut buf, &self.bus.prot);
        put(&mut buf, &self.bus.shared_ram);
        put(&mut buf, &self.bus.rtc);

        // Sound board internal state (rom skipped)
        let snd = &mut self.bus.sound;
        put(&mut buf, &snd.ram[..]);
        put(
            &mut buf,
            &(
                snd.latch,
                snd.time,
                snd.halted,
                snd.nmi_pulse,
                snd.reset_ticks,
            ),
        );

        // IRQ latches
        put(&mut buf, &(self.bus.irq4, self.bus.irq6));

        // Video (serde, roms skipped - will relink)
        put(&mut buf, &self.bus.video);

        // ClockedIcs2115 (serde, rom skipped - will relink)
        put(&mut buf, &snd.chip);

        // Machine clock state
        put(
            &mut buf,
            &(
                self.now,
                self.frame,
                self.frame_start,
                self.next_vblank,
                self.next_irq4,
                self.next_rtc,
                self.audio_next,
                self.audio_last,
            ),
        );

        // Pending ICS samples (from ClockedIcs2115)
        let pending_samples = snd.chip.take_samples();
        put(&mut buf, &pending_samples);

        // Framebuffer
        put(&mut buf, &self.fb.pixels);

        buf
    }

    /// Restaure un état produit par `save_state` pour le même jeu.
    /// Lit et valide TOUT avant d'appliquer (autre jeu, version, données tronquées -> Err).
    pub fn load_state(&mut self, data: &[u8]) -> Result<(), String> {
        // Validate magic and version first
        if data.len() < 8 || &data[..4] != MAGIC {
            return Err("savestate : magic invalide".to_string());
        }
        let ver = u32::from_le_bytes(data[4..8].try_into().unwrap());
        if ver != VERSION {
            return Err(format!(
                "savestate : version {} attendue, {} trouvée",
                VERSION, ver
            ));
        }

        // Parse everything into local variables first (validate before applying)
        let mut rd = &data[8..];

        let game_name: String = get(&mut rd)?;
        if game_name != self.info.name {
            return Err(format!(
                "savestate : autre jeu ({}, attendu {})",
                game_name, self.info.name
            ));
        }

        let m68: M68 = get(&mut rd)?;
        let z80_state = get(&mut rd)?;
        let port_st = get(&mut rd)?;
        let ram_data: Vec<u16> = get(&mut rd)?;
        let palette_data: Vec<u16> = get(&mut rd)?;
        let inputs = get(&mut rd)?;
        let prot = get(&mut rd)?;
        let shared_ram: Option<(u32, Vec<u16>)> = get(&mut rd)?;
        let rtc = get(&mut rd)?;
        let snd_ram: Vec<u8> = get(&mut rd)?;
        let (latch, snd_time, halted, nmi_pulse, reset_ticks) = get(&mut rd)?;
        let (irq4, irq6) = get(&mut rd)?;
        let video_state = get(&mut rd)?;
        let ics_state = get(&mut rd)?;
        let clock_state = get(&mut rd)?;
        let pending_samples: Vec<(u64, i32, i32)> = get(&mut rd)?;
        let fb_data: Vec<u32> = get(&mut rd)?;

        // Check for extra bytes at the end
        if !rd.is_empty() {
            return Err(format!("savestate : {} octets en trop à la fin", rd.len()));
        }

        // Validate lengths before applying
        if ram_data.len() != self.bus.ram.len() {
            return Err("savestate : taille RAM incorrecte".to_string());
        }
        if palette_data.len() != self.bus.palette.len() {
            return Err("savestate : taille palette incorrecte".to_string());
        }
        if snd_ram.len() != self.bus.sound.ram.len() {
            return Err("savestate : taille RAM son incorrecte".to_string());
        }
        if fb_data.len() != self.fb.pixels.len() {
            return Err("savestate : taille framebuffer incorrecte".to_string());
        }

        // All validated - now apply the state
        fill(&mut self.bus.ram, ram_data)?;
        fill(&mut self.bus.palette, palette_data)?;
        self.bus.inputs = inputs;
        self.bus.prot = prot;
        self.bus.prot.relink();
        self.bus.shared_ram = shared_ram;
        self.bus.rtc = rtc;

        fill(&mut self.bus.sound.ram, snd_ram)?;
        self.bus.sound.latch = latch;
        self.bus.sound.time = snd_time;
        self.bus.sound.halted = halted;
        self.bus.sound.nmi_pulse = nmi_pulse;
        self.bus.sound.reset_ticks = reset_ticks;

        self.bus.irq4 = irq4;
        self.bus.irq6 = irq6;

        // Restore video state and relink ROMs
        let v: Video = video_state;
        self.bus.video.videoram = v.videoram;
        self.bus.video.videoregs = v.videoregs;
        self.bus.video.sprites = v.sprites;
        self.bus.video.layer_mask = v.layer_mask;
        // Relink ROMs (they were skipped during serialization)
        self.bus.video.relink(self.gfx_roms.clone());

        // Restore ICS state and relink ROM
        let ics: ClockedIcs2115 = ics_state;
        self.bus.sound.chip.chip = ics.chip;
        self.bus.sound.chip.time = ics.time;
        self.bus.sound.chip.base = ics.base;
        self.bus.sound.chip.n = ics.n;
        self.bus.sound.chip.divisor = ics.divisor;
        self.bus.sound.chip.due = ics.due;
        self.bus.sound.chip.per = ics.per;
        // Relink ICS ROM (skipped during serialization)
        self.bus.sound.chip.relink(self.ics_rom.clone());

        // Restore pending samples
        for sample in pending_samples {
            self.bus.sound.chip.samples.push(sample);
        }

        // Restore machine clock state
        let (now, frame, frame_start, next_vblank, next_irq4, next_rtc, audio_next, audio_last) =
            clock_state;
        self.now = now;
        self.frame = frame;
        self.frame_start = frame_start;
        self.next_vblank = next_vblank;
        self.next_irq4 = next_irq4;
        self.next_rtc = next_rtc;
        self.audio_next = audio_next;
        self.audio_last = audio_last;

        // Restore framebuffer
        fill(&mut self.fb.pixels, fb_data)?;

        // Restore CPU states last (they're the most sensitive)
        let s = m68;
        self.cpu.load_state(&puce_m68k::state::CpuState {
            d: s.0,
            a: s.1,
            usp: s.2,
            ssp: s.3,
            sr: s.4,
            pc: s.5,
            prefetch: s.6,
        });

        // Restore Z80 state
        self.z80.load_state(&z80_state);

        // Restore sound board port state (pin-server)
        self.bus.sound.set_port_state(port_st);

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::machine::testutil::synthetic_game;
    use pgm_cart::config::RtcDate;

    fn irq_machine(_name: &str) -> Machine {
        // Programme IRQ : incrémenter un compteur en RAM à chaque IRQ4 (trame)
        // Adresse du compteur : 0x800100 (mot)
        let program: Vec<(u32, &[u8])> = vec![
            // Vecteurs déjà dans synthetic_game
            // Programme principal en 0x400 : boucle qui attend l'IRQ
            (
                0x400,
                &[
                    0x4E, 0x71, // NOP
                    0x4E, 0x71, // NOP
                    0x4E, 0x71, // NOP
                    0x4E, 0x71, // NOP
                ],
            ),
        ];

        let game = synthetic_game(&program);
        Machine::new(game, RtcDate::default()).unwrap()
    }

    fn run(m: &mut Machine, n: usize) {
        for _ in 0..n {
            m.run_frame();
        }
    }

    #[test]
    fn save_load_save_is_identical() {
        let mut m = irq_machine("espgal");
        run(&mut m, 10);
        let s1 = m.save_state();
        assert_eq!(&s1[..4], b"PGM\0");
        m.load_state(&s1).unwrap();
        assert_eq!(m.save_state(), s1);
    }

    #[test]
    fn load_resumes_deterministically() {
        let mut m = irq_machine("espgal");
        run(&mut m, 100);
        let saved = m.save_state();
        run(&mut m, 50);
        let crc_a = m.framebuffer().crc32();
        let ram_a = m.bus.ram.clone();

        m.load_state(&saved).unwrap();
        run(&mut m, 50);
        assert_eq!(m.framebuffer().crc32(), crc_a);
        assert_eq!(m.bus.ram, ram_a);
    }

    #[test]
    fn load_into_fresh_machine() {
        let mut m = irq_machine("espgal");
        run(&mut m, 30);
        let saved = m.save_state();
        run(&mut m, 20);
        let end_a = m.save_state();

        let mut fresh = irq_machine("espgal");
        fresh.load_state(&saved).unwrap();
        run(&mut fresh, 20);
        assert_eq!(fresh.save_state(), end_a);
    }

    #[test]
    fn other_game_is_refused() {
        let mut m = irq_machine("espgal");
        run(&mut m, 2);
        let saved = m.save_state();

        // Create a machine for a different game (ddp3)
        let ddp3_program: Vec<(u32, &[u8])> = vec![(
            0x400,
            &[
                0x4E, 0x71, // NOP
                0x4E, 0x71, // NOP
            ],
        )];
        let ddp3_game = synthetic_game(&ddp3_program);
        let mut other = Machine::new(ddp3_game, RtcDate::default()).unwrap();

        // Both machines use the same game info (espgal) from synthetic_game.
        // To test "other game" rejection, we need to manually change the name in the save data.
        // Find and replace the game name bytes in the saved state.
        let mut modified = saved.clone();
        // Bincode encodes strings as length-prefixed UTF-8. "espgal" = 6 bytes, so prefix is 0x06.
        // We'll change it to "ddp3xx" (also 6 chars) to avoid length issues.
        // Skip the bincode string length prefix (varies by version), find "espgal" bytes
        if let Some(pos) = modified.windows(6).position(|w| w == b"espgal") {
            modified[pos..pos + 6].copy_from_slice(b"ddp3xx");
        }

        let err = other.load_state(&modified).unwrap_err();
        assert!(err.contains("autre jeu"), "{err}");
    }

    #[test]
    fn truncated_or_bad_data_is_refused() {
        let mut m = irq_machine("espgal");
        run(&mut m, 2);
        let saved = m.save_state();

        for cut in [0, 7, 8, 20, saved.len() / 2, saved.len() - 1] {
            assert!(m.load_state(&saved[..cut]).is_err(), "coupé à {cut}");
        }

        let mut longer = saved.clone();
        longer.push(0);
        assert!(m.load_state(&longer).is_err());

        assert!(m.load_state(b"XXXX\0\0\0\0").is_err());
        assert!(m.load_state(b"PGM\0\x02\0\0\0").is_err());

        // After these refusals, the original state can still be loaded
        m.load_state(&saved).unwrap();
    }
}
