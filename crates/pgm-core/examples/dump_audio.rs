//! Enregistre le son d'un jeu en WAV 16 bits mono à 33 075 Hz :
//! `cargo run --release -p pgm-core --example dump_audio -- espgal 1800 target/espgal.wav [trame_pièce]`
//! Avec `trame_pièce` : pièce 1 pendant 10 trames à partir de cette trame, puis Start 1 pendant
//! 10 trames 120 trames plus tard.
use std::io::Write;
use std::path::Path;

use pgm_cart::config::Config;
use pgm_cart::game::load_game;
use pgm_core::Machine;

const RATE: u32 = 33_075;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let game = a.first().cloned().unwrap_or_else(|| "espgal".into());
    let frames: u64 = a.get(1).and_then(|v| v.parse().ok()).unwrap_or(1800);
    let out = a
        .get(2)
        .cloned()
        .unwrap_or_else(|| format!("target/{game}.wav"));
    let coin: Option<u64> = a.get(3).and_then(|v| v.parse().ok());
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let cfg = Config::load(&root.join("pgm.toml")).expect("pgm.toml");
    let mut m = Machine::new(load_game(&cfg, &game).expect("jeu"), cfg.rtc).expect("machine");
    let mut pcm: Vec<i16> = Vec::new();
    for k in 1..=frames {
        if let Some(c) = coin {
            let mut i = pgm_bus::map68k::PgmInputs::default();
            if (c..c + 10).contains(&k) {
                i.service &= !0x01; // pièce 1 (actif bas)
            }
            if (c + 120..c + 130).contains(&k) {
                i.p1p2 &= !0x01; // start 1 (actif bas)
            }
            m.set_inputs(i);
        }
        m.run_frame();
        for s in m.take_audio() {
            pcm.push((s * 32768.0).clamp(-32768.0, 32767.0) as i16);
        }
    }
    let data_len = (pcm.len() * 2) as u32;
    let mut f = std::io::BufWriter::new(std::fs::File::create(&out).unwrap());
    f.write_all(b"RIFF").unwrap();
    f.write_all(&(36 + data_len).to_le_bytes()).unwrap();
    f.write_all(b"WAVEfmt ").unwrap();
    f.write_all(&16u32.to_le_bytes()).unwrap();
    f.write_all(&1u16.to_le_bytes()).unwrap(); // PCM
    f.write_all(&1u16.to_le_bytes()).unwrap(); // mono
    f.write_all(&RATE.to_le_bytes()).unwrap();
    f.write_all(&(RATE * 2).to_le_bytes()).unwrap();
    f.write_all(&2u16.to_le_bytes()).unwrap();
    f.write_all(&16u16.to_le_bytes()).unwrap();
    f.write_all(b"data").unwrap();
    f.write_all(&data_len.to_le_bytes()).unwrap();
    for s in pcm {
        f.write_all(&s.to_le_bytes()).unwrap();
    }
    println!("{} échantillons à {RATE} Hz -> {out}", pcm_len(data_len));
}

fn pcm_len(data_len: u32) -> u32 {
    data_len / 2
}
