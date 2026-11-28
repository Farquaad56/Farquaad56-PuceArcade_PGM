//! DoDonPachi Dai-Ou-Jou Black Label (ddpdojblk) integration test: 3000 frames with golden MAME comparison (ROT270).
//! Requires ROM files and golden captures (not in repo). Run with --include-ignored.

mod common;

use pgm_cart::config::Config;
use pgm_cart::game::load_game;
use pgm_core::Machine;
use pgm_testkit::golden::{diff_frame_rot, golden_dir, Rot};
use std::io::Write;
use std::path::Path;

/// Golden comparison frames: 120 (self-test), 600, 1500, 3000.
const GOLDEN_FRAMES: [u64; 4] = [120, 600, 1500, 3000];

/// Maximum allowed pixel difference ratio (2%).
const MAX_DIFF_RATIO: f64 = 0.02;

#[test]
#[ignore] // Requires ROM files and golden captures
fn ddpdojblk_golden_comparison() {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let config_path = manifest_dir.join("../../pgm.toml");
    let config = Config::load(&config_path).expect("Failed to load pgm.toml");
    let game = load_game(&config, "ddpdojblk").expect("Failed to load ddpdojblk game");
    let mut machine = Machine::new(game, config.rtc).expect("Failed to create machine");

    // NVRAM « needed to boot » : bus.ram[0x1C00] == 0x3698
    assert_eq!(
        machine.bus.ram[0x1C00], 0x3698,
        "NVRAM default value incorrect at offset 0x1C00"
    );

    println!("Running DoDonPachi Dai-Ou-Jou Black Label for 3000 frames...");

    // Run 3000 frames, comparing at golden points
    for frame in 1..=3000 {
        machine.run_frame();

        // Check for double fault (CPU halted)
        if machine.cpu.is_stopped() {
            panic!("Double fault detected at frame {}", frame);
        }

        // Golden comparison at specific frames
        if GOLDEN_FRAMES.contains(&frame) {
            let golden_path = golden_dir("ddpdojblk").join(format!("f{:06}.png", frame));
            println!(
                "Frame {}: comparing against golden {}",
                frame,
                golden_path.display()
            );

            // Write visible frame for inspection (always, success or failure)
            let output_path =
                manifest_dir.join(format!("../../target/frames/ddpdojblk_f{:06}.png", frame));
            common::write_png(machine.framebuffer(), &output_path);

            // Load golden and compare with ROT270 rotation
            let diff = match diff_frame_rot(machine.framebuffer(), &golden_path, Rot::Rot270) {
                Ok(d) => d,
                Err(e) => panic!("Frame {} comparison error: {}", frame, e),
            };

            if diff.ratio() > MAX_DIFF_RATIO {
                // Write diff image for debugging
                let diff_dir = manifest_dir.join("../../target/diff");
                std::fs::create_dir_all(&diff_dir).unwrap();
                let diff_path = diff_dir.join(format!("ddpdojblk_f{:06}.ppm", frame));

                // For ROT270, we need to write the rotated framebuffer for visual comparison
                // Write a simple PPM showing which pixels differ
                let fb = machine.framebuffer();
                let mut f = std::fs::File::create(&diff_path).unwrap();
                writeln!(f, "P6").unwrap();
                writeln!(f, "{} {}", 448, 224).unwrap();
                writeln!(f, "255").unwrap();
                for y in 0..224 {
                    for x in 0..448 {
                        let idx = y * 448 + x;
                        if fb.pixels[idx] != 0x00000000 {
                            // Different: red
                            f.write_all(&[255u8, 0, 0]).unwrap();
                        } else {
                            // Same: gray
                            f.write_all(&[128u8, 128, 128]).unwrap();
                        }
                    }
                }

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
    common::update_game_metrics("ddpdojblk", true);
}

#[test]
#[ignore] // Requires ROM files
fn ddpdojblk_determinism() {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let config_path = manifest_dir.join("../../pgm.toml");
    let config = Config::load(&config_path).expect("Failed to load pgm.toml");

    // Run two fresh machines for 600 frames each
    let game1 = load_game(&config, "ddpdojblk").expect("Failed to load ddpdojblk (run 1)");
    let mut machine1 = Machine::new(game1, config.rtc).expect("Failed to create machine 1");

    let game2 = load_game(&config, "ddpdojblk").expect("Failed to load ddpdojblk (run 2)");
    let mut machine2 = Machine::new(game2, config.rtc).expect("Failed to create machine 2");

    for _ in 0..600 {
        machine1.run_frame();
        machine2.run_frame();
    }

    // Compare framebuffer CRC32
    let fb1_crc = machine1.framebuffer().crc32();
    let fb2_crc = machine2.framebuffer().crc32();
    assert_eq!(
        fb1_crc, fb2_crc,
        "Framebuffer CRC mismatch after 600 frames"
    );

    println!("Determinism test passed: identical state after 600 frames");
}
