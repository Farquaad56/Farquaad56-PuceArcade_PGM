//! Diagnostic : écrit la RAM vidéo (0x900000-0x907FFF, mots grand-boutistes) et les registres à la trame N.
//! `cargo run --release -p pgm-core --example dump_vram -- <jeu> <trame>`
use pgm_cart::config::Config;
use pgm_cart::game::load_game;
use pgm_core::Machine;
use std::path::Path;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (game, frame): (&str, u64) = (&args[0], args[1].parse().unwrap());
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let config = Config::load(&root.join("pgm.toml")).unwrap();
    let mut m = Machine::new(load_game(&config, game).unwrap(), config.rtc).unwrap();
    for _ in 0..frame {
        m.run_frame();
    }
    // PGM_RANGE (défaut 900000-907FFF) : plage 68000 lue par le bus sans effet de bord attendu (RAM / vidéo).
    let range = std::env::var("PGM_RANGE").unwrap_or_else(|_| "900000-907FFF".into());
    let (lo, hi) = range.split_once('-').unwrap();
    let (lo, hi) = (
        u32::from_str_radix(lo, 16).unwrap(),
        u32::from_str_radix(hi, 16).unwrap(),
    );
    let mut out = Vec::new();
    for a in (lo..hi).step_by(2) {
        out.extend_from_slice(&m.bus.read16(a, true, true).to_be_bytes());
    }
    let p = root.join(format!("target/{game}_{lo:06X}_{frame}.bin"));
    std::fs::write(&p, out).unwrap();
    let r = &m.bus.video.videoregs;
    println!(
        "bg scroll y={:04X} x={:04X} tx y={:04X} x={:04X}",
        r[0x1000], r[0x1800], r[0x2800], r[0x3000]
    );
    println!("{}", p.display());
}
