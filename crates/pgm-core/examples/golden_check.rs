//! T701 — mesure rapide contre les golden MAME (trames 120, 1500, 3000 ; la trame 600 montre l'horloge RTC,
//! qui diffère toujours de MAME, réglé sur l'heure de la machine). Un fil par jeu.
//! `PGM_EXPERIMENT=IRQ4_T0 cargo run --release -p pgm-core --example golden_check [-- jeu ...]`
use std::path::Path;

use pgm_cart::config::Config;
use pgm_cart::game::load_game;
use pgm_core::Machine;
use pgm_testkit::golden::{diff_frame_rot, golden_dir, Rot};

const DEFAULT: [&str; 12] = [
    "espgal",
    "ddp3",
    "ddpdojblk",
    "ket",
    "orlegend",
    "drgw2",
    "killbld",
    "drgw3",
    "kov",
    "kovplus",
    "puzlstar",
    "py2k2",
];
const FRAMES: [u64; 3] = [120, 1500, 3000];

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let games: Vec<String> = if args.is_empty() {
        DEFAULT.iter().map(|s| s.to_string()).collect()
    } else {
        args
    };
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let cfg = Config::load(&root.join("pgm.toml")).expect("pgm.toml");
    let handles: Vec<_> = games
        .into_iter()
        .map(|g| {
            let cfg = cfg.clone();
            std::thread::spawn(move || {
                let info = pgm_cart::romset::find_game(&g).expect("jeu inconnu");
                let rot = if info.rotation == 270 {
                    Rot::Rot270
                } else {
                    Rot::Rot0
                };
                let mut m = Machine::new(load_game(&cfg, &g).expect("chargement"), cfg.rtc)
                    .expect("machine");
                let mut res = Vec::new();
                for f in 1..=*FRAMES.last().unwrap() {
                    m.run_frame();
                    if FRAMES.contains(&f) {
                        let p = golden_dir(&g).join(format!("f{f:06}.png"));
                        let r = diff_frame_rot(m.framebuffer(), &p, rot)
                            .map(|d| d.ratio())
                            .unwrap_or(f64::NAN);
                        res.push(r);
                    }
                }
                (g, res)
            })
        })
        .collect();
    let mut identical = 0;
    let mut total = 0.0;
    let mut n = 0;
    for h in handles {
        let (g, res) = h.join().unwrap();
        let line: Vec<String> = res.iter().map(|r| format!("{:.4}%", r * 100.0)).collect();
        println!("{g:10} {}", line.join(" "));
        for r in res {
            if r == 0.0 {
                identical += 1;
            }
            total += r;
            n += 1;
        }
    }
    println!(
        "EXPERIMENT={} identiques={identical}/{n} moyenne={:.4}%",
        std::env::var("PGM_EXPERIMENT").unwrap_or_else(|_| "(aucune)".into()),
        100.0 * total / n as f64
    );
}
