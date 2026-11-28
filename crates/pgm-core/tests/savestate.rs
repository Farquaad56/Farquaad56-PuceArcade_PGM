//! Savestates : tests d'intégration avec jeux réels (espgal, ddp3).
//! #[ignore] car nécessitent les ROMs.

use pgm_cart::config::Config;
use pgm_cart::game::load_game;
use pgm_core::Machine;
use std::path::Path;

fn run_frames(m: &mut Machine, n: usize) {
    for _ in 0..n {
        m.run_frame();
    }
}

#[test]
#[ignore] // Requires ROM files
fn espgal_savestate_determinism() {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let config_path = manifest_dir.join("../../pgm.toml");
    let config = Config::load(&config_path).expect("Failed to load pgm.toml");

    let game = load_game(&config, "espgal").expect("Failed to load espgal game");
    let mut m = Machine::new(game, config.rtc).expect("Machine espgal");

    // Exécuter 1000 trames puis sauvegarder
    run_frames(&mut m, 1000);
    let _drain = m.take_audio(); // Drain accumulated audio before save
    let saved = m.save_state();

    // Continuer 300 trames -> état A
    run_frames(&mut m, 300);
    let fb_a = m.framebuffer().crc32();
    let audio_a = m.take_audio();
    let state_a = m.save_state();

    // Recharger le savestate et continuer 300 trames -> état B
    m.load_state(&saved).expect("load_state");
    let _drain2 = m.take_audio(); // Drain audio that was in buffer at save time
    run_frames(&mut m, 300);
    let fb_b = m.framebuffer().crc32();
    let audio_b = m.take_audio();
    let state_b = m.save_state();

    // Comparer : même image, même son, même état final
    assert_eq!(fb_a, fb_b, "framebuffer CRC differs after savestate reload");
    assert_eq!(audio_a.len(), audio_b.len(), "audio length differs");
    for (a, b) in audio_a.iter().zip(audio_b.iter()) {
        let diff = (a - b).abs();
        assert!(diff < 1e-6, "audio sample differs: {} vs {}", a, b);
    }
    assert_eq!(state_a, state_b, "final machine states differ");
}

#[test]
#[ignore] // Requires ROM files
fn ddp3_savestate_determinism() {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let config_path = manifest_dir.join("../../pgm.toml");
    let config = Config::load(&config_path).expect("Failed to load pgm.toml");

    let game = load_game(&config, "ddp3").expect("Failed to load ddp3 game");
    let mut m = Machine::new(game, config.rtc).expect("Machine ddp3");

    // Exécuter 1000 trames puis sauvegarder
    run_frames(&mut m, 1000);
    let _drain = m.take_audio(); // Drain accumulated audio before save
    let saved = m.save_state();

    // Continuer 300 trames -> état A
    run_frames(&mut m, 300);
    let fb_a = m.framebuffer().crc32();
    let audio_a = m.take_audio();
    let state_a = m.save_state();

    // Recharger le savestate et continuer 300 trames -> état B
    m.load_state(&saved).expect("load_state");
    let _drain2 = m.take_audio(); // Drain audio that was in buffer at save time
    run_frames(&mut m, 300);
    let fb_b = m.framebuffer().crc32();
    let audio_b = m.take_audio();
    let state_b = m.save_state();

    // Comparer : même image, même son, même état final
    assert_eq!(fb_a, fb_b, "framebuffer CRC differs after savestate reload");
    assert_eq!(audio_a.len(), audio_b.len(), "audio length differs");
    for (a, b) in audio_a.iter().zip(audio_b.iter()) {
        let diff = (a - b).abs();
        assert!(diff < 1e-6, "audio sample differs: {} vs {}", a, b);
    }
    assert_eq!(state_a, state_b, "final machine states differ");
}
