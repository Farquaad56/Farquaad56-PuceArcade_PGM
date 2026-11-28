//! T505 — bout en bout par le contrat JAMMA uniquement (`Box<dyn JammaBoard>`), comme le frontal.

use pgm_cart::config::{Config, RtcDate};
use pgm_cart::game::load_game;
use pgm_gui::board::PgmBoard;
use puce_jamma::board::JammaBoard;
use puce_jamma::driver::BoardDriver;

/// Même crc que `Framebuffer::crc32` (pixels en petit-boutiste).
fn crc(b: &dyn JammaBoard) -> u32 {
    let bytes: Vec<u8> = b
        .video()
        .pixels
        .iter()
        .flat_map(|p| p.to_le_bytes())
        .collect();
    pgm_common::crc::crc32_bytes(&bytes)
}

/// Jeu synthétique : boucle BRA.S * (aucune instruction, juste le temps qui passe).
fn synthetic_board() -> Box<dyn JammaBoard> {
    let program: Vec<(u32, &[u8])> = vec![
        (0x000000, &[0x00, 0x82, 0x00, 0x00]), // SSP = 0x820000
        (0x000004, &[0x00, 0x00, 0x04, 0x00]), // PC = 0x400
        (0x400, &[0x60, 0xFE]),                // BRA.S * - boucle infinie
    ];

    let info = pgm_cart::romset::find_game("espgal").unwrap();

    // ROM maincpu : 0x600000 octets à zéro + programme
    let mut rom_data = vec![0u8; 0x600000];
    for (addr, bytes) in program {
        let start = addr as usize;
        rom_data[start..start + bytes.len()].copy_from_slice(bytes);
    }

    // Vecteurs du 68000 : SSP en 0x000000, PC en 0x000004
    rom_data[0] = 0x00;
    rom_data[1] = 0x82;
    rom_data[2] = 0x00;
    rom_data[3] = 0x00;
    // PC = 0x400 (programme principal)
    rom_data[4] = 0x00;
    rom_data[5] = 0x00;
    rom_data[6] = 0x04;
    rom_data[7] = 0x00;

    let regions = pgm_cart::regions::Regions {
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

    let game = pgm_cart::game::Game {
        info,
        regions,
        dsw: 0xFF,
    };

    Box::new(PgmBoard::new(game, RtcDate::default()).unwrap())
}

#[test]
fn ten_frames_cadence() {
    let mut b = synthetic_board();
    // Vérification par trame : 559 la première, puis 558 ou 559
    for i in 0..10 {
        b.run_frame();
        let mut frame_audio = Vec::new();
        b.take_audio(&mut frame_audio);
        if i == 0 {
            assert_eq!(frame_audio.len(), 559, "trame 0");
        } else {
            assert!(
                frame_audio.len() == 558 || frame_audio.len() == 559,
                "trame {} : {}",
                i,
                frame_audio.len()
            );
        }
    }
    assert_eq!(b.frame_count(), 10);

    // Vérification séparée des 2 premières trames = 1118 échantillons
    let mut b2 = synthetic_board();
    for _ in 0..2 {
        b2.run_frame();
    }
    let mut audio2 = Vec::new();
    b2.take_audio(&mut audio2);
    assert_eq!(audio2.len(), 1118, "premières 2 trames");
}

#[test]
fn savestate_through_the_contract() {
    let mut b = synthetic_board();
    for _ in 0..300 {
        b.run_frame();
    }
    let s = b.save_state();
    for _ in 0..100 {
        b.run_frame();
    }
    let expected = crc(b.as_ref());

    b.load_state(&s).unwrap();
    for _ in 0..100 {
        b.run_frame();
    }
    assert_eq!(crc(b.as_ref()), expected);
}

/// ROM réelles : l'adaptateur ne change rien aux images (600 trames).
#[test]
#[ignore = "ROM commerciales (pgm.toml)"]
fn real_games_match_the_machine() {
    let cfg_path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../pgm.toml");
    let cfg = Config::load(&cfg_path).expect("pgm.toml");

    for name in ["espgal", "ddp3"] {
        // Via PgmDriver (adaptateur JAMMA)
        let driver = pgm_gui::driver::PgmDriver { cfg: cfg.clone() };
        let mut b = driver.load(name).unwrap();

        // Via Machine directement
        let game = load_game(&cfg, name).expect("load");
        let mut m = pgm_core::Machine::new(game, RtcDate::default()).expect("machine");

        for _ in 0..600 {
            b.run_frame();
            m.run_frame();
        }

        // Même framebuffer
        assert_eq!(crc(b.as_ref()), m.framebuffer().crc32(), "{name} fb");

        // Même audio (échantillons identiques)
        let mut audio_b = Vec::new();
        b.take_audio(&mut audio_b);
        let audio_m = m.take_audio();
        assert_eq!(audio_b.len(), audio_m.len(), "{name} audio len");
        for (i, (&ab, &am)) in audio_b.iter().zip(audio_m.iter()).enumerate() {
            assert!((ab - am).abs() < 1e-6, "{name} audio sample {}", i);
        }
    }
}
