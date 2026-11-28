//! T700 — banc de performance : `cargo run --release -p pgm-core --example bench -- espgal 3000`
//! Exécute N trames, affiche trames/s, rapport au temps réel (59,1856 Hz), part du rendu et crc final.
use std::path::Path;
use std::time::{Duration, Instant};

use pgm_cart::config::Config;
use pgm_cart::game::load_game;
use pgm_common::Framebuffer;
use pgm_core::Machine;

/// Fréquence de trame PGM : 105,84 GHz / 1 788 272 640 ticks.
const FRAME_HZ: f64 = 105_840_000_000.0 / 1_788_272_640.0;

fn main() {
    let mut args = std::env::args().skip(1);
    let game = args.next().unwrap_or_else(|| "espgal".into());
    let frames: u64 = args.next().and_then(|n| n.parse().ok()).unwrap_or(3000);
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let cfg = Config::load(&root.join("pgm.toml")).expect("pgm.toml introuvable");
    let mut m =
        Machine::new(load_game(&cfg, &game).expect("chargement du jeu"), cfg.rtc).expect("machine");

    let start = Instant::now();
    for _ in 0..frames {
        m.run_frame();
        let _ = m.take_audio();
    }
    let total = start.elapsed();

    // Part du rendu : rendu répété d'une copie de l'état vidéo final.
    let mut video = m.bus.video.clone();
    let mut fb = Framebuffer::default();
    let reps = 200;
    let t = Instant::now();
    for _ in 0..reps {
        video.render(&m.bus.palette, &mut fb);
    }
    let render = t.elapsed() / reps;

    let per_frame = total / frames as u32;
    let fps = frames as f64 / total.as_secs_f64();
    println!("jeu            : {game}");
    println!("trames         : {frames}");
    println!("durée          : {:.2} s", total.as_secs_f64());
    println!(
        "trames/s       : {fps:.1} ({:.2}× le temps réel)",
        fps / FRAME_HZ
    );
    println!("temps / trame  : {:.3} ms", ms(per_frame));
    println!(
        "rendu / trame  : {:.3} ms ({:.0} %)",
        ms(render),
        100.0 * render.as_secs_f64() / per_frame.as_secs_f64()
    );
    println!("crc final      : {:08X}", m.framebuffer().crc32());
}

fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1000.0
}
