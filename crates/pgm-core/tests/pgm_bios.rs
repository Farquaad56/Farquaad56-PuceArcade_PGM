//! PGM BIOS standalone test: run BIOS alone (game "pgm") for 600 frames,
//! compare against golden MAME captures at frames 120 and 600 (ROT0).
//! Requires pgm.zip ROM. Run with --include-ignored.

mod common;

use pgm_cart::config::Config;
use pgm_cart::game::load_game;
use pgm_core::Machine;
use pgm_testkit::golden::{diff_frame_rot, golden_dir, Rot};
use std::path::Path;

/// Golden comparison frames: 120 (self-test), 600.
const GOLDEN_FRAMES: [u64; 2] = [120, 600];

/// Maximum allowed pixel difference ratio (2%).
const MAX_DIFF_RATIO: f64 = 0.02;

#[test]
#[ignore] // Requires pgm.zip ROM and golden captures
fn pgm_bios_golden_comparison() {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let config_path = manifest_dir.join("../../pgm.toml");
    let config = Config::load(&config_path).expect("Failed to load pgm.toml");

    // Load the "pgm" game (BIOS only)
    let game = load_game(&config, "pgm").expect("Failed to load pgm BIOS game");
    let mut machine = Machine::new(game, config.rtc).expect("Failed to create machine");

    println!("Running PGM BIOS for 600 frames...");

    // Run 600 frames, comparing at golden points
    for frame in 1..=600 {
        machine.run_frame();

        // Check for double fault (CPU halted)
        if machine.cpu.is_stopped() {
            panic!("Double fault detected at frame {}", frame);
        }

        // Golden comparison at specific frames
        if GOLDEN_FRAMES.contains(&frame) {
            let golden_path = golden_dir("pgm").join(format!("f{:06}.png", frame));
            println!(
                "Frame {}: comparing against golden {}",
                frame,
                golden_path.display()
            );

            // Write visible frame for inspection
            let output_path =
                manifest_dir.join(format!("../../target/frames/pgm_f{:06}.png", frame));
            common::write_png(machine.framebuffer(), &output_path);

            // Load golden and compare with ROT0 (no rotation)
            let diff = match diff_frame_rot(machine.framebuffer(), &golden_path, Rot::Rot0) {
                Ok(d) => d,
                Err(e) => panic!("Frame {} comparison error: {}", frame, e),
            };

            if diff.ratio() > MAX_DIFF_RATIO {
                panic!(
                    "Frame {} golden comparison failed: {:.4}% pixels differ (max {:.2}%)",
                    frame,
                    diff.ratio() * 100.0,
                    MAX_DIFF_RATIO * 100.0
                );
            } else {
                println!(
                    "Frame {}: OK ({:.4}% pixels differ)",
                    frame,
                    diff.ratio() * 100.0
                );
            }
        }
    }

    println!("All golden comparisons passed!");

    // Update metrics
    common::update_game_metrics("pgm", true);
}
