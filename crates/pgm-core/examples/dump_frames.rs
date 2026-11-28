//! Écrit des trames PNG d'un jeu dans target/frames.
//! `cargo run --release -p pgm-core --example dump_frames -- <jeu> <trame> [<trame>...]`
use pgm_cart::config::Config;
use pgm_cart::game::load_game;
use pgm_core::Machine;
use std::path::Path;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let game = &args[0];
    let mut frames: Vec<u64> = args[1..].iter().map(|a| a.parse().unwrap()).collect();
    frames.sort();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let config = Config::load(&root.join("pgm.toml")).unwrap();
    let mut m = Machine::new(load_game(&config, game).unwrap(), config.rtc).unwrap();
    std::fs::create_dir_all(root.join("target/frames")).unwrap();
    // PGM_LAYERS : masque des couches (bit 0 fond, bit 1 sprites, bit 2 texte) pour le diagnostic.
    let tag = std::env::var("PGM_LAYERS").ok();
    if let Some(l) = &tag {
        m.bus.video.layer_mask = l.parse().unwrap();
    }
    let tag = tag.map(|l| format!("_l{l}")).unwrap_or_default();
    let last = *frames.last().unwrap();
    for f in 1..=last {
        m.run_frame();
        if frames.contains(&f) {
            let p = root.join(format!("target/frames/{game}_f{f:06}{tag}.png"));
            let file = std::io::BufWriter::new(std::fs::File::create(&p).unwrap());
            let mut enc = png::Encoder::new(file, 448, 224);
            enc.set_color(png::ColorType::Rgb);
            enc.set_depth(png::BitDepth::Eight);
            let mut w = enc.write_header().unwrap();
            let data: Vec<u8> = m
                .framebuffer()
                .pixels
                .iter()
                .flat_map(|&p| [(p >> 16) as u8, (p >> 8) as u8, p as u8])
                .collect();
            w.write_image_data(&data).unwrap();
            println!("{}", p.display());
        }
    }
}
