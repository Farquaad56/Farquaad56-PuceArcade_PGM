//! T612 — validation du catalogue : chaque jeu émulable présent dans roms_dir, trames 600 et 1500 comparées
//! aux golden MAME (`tools/mame_golden_batch.ps1`), seuil 2 %, un résultat par jeu dans metrics/games.json.
//! Jeux non comparables (golden absents : romset refusé par MAME 0.287 ou CRC différents) : target/catalogue.txt.
mod common;

use pgm_cart::config::Config;
use pgm_cart::game::load_game;
use pgm_core::machine_cfg::is_supported;
use pgm_core::Machine;
use pgm_testkit::golden::{diff_frame_rot, golden_dir, Rot};
use std::path::Path;

fn root() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Jeux émulables dont le romset (et ses parents) se charge.
fn present_games(config: &Config) -> Vec<&'static str> {
    pgm_cart::romsets_data::GAMES
        .iter()
        .filter(|g| is_supported(g) && load_game(config, g.name).is_ok())
        .map(|g| g.name)
        .collect()
}

fn rot_of(game: &str) -> Rot {
    let info = pgm_cart::romset::find_game(game).unwrap();
    if info.rotation == 270 {
        Rot::Rot270
    } else {
        Rot::Rot0
    }
}

#[test]
#[ignore] // ROM requises : écrit target/games.txt pour tools/mame_golden_batch.ps1
fn list_games() {
    let Ok(config) = Config::load(&root().join("pgm.toml")) else {
        println!("pgm.toml absent : ignoré");
        return;
    };
    let games = present_games(&config);
    std::fs::create_dir_all(root().join("target")).unwrap();
    std::fs::write(root().join("target/games.txt"), games.join("\n") + "\n").unwrap();
    println!("{} jeux présents", games.len());
}

#[test]
#[ignore] // ROM + golden requis : --include-ignored
fn catalogue() {
    let Ok(config) = Config::load(&root().join("pgm.toml")) else {
        println!("pgm.toml absent : ignoré");
        return;
    };
    let mut report = Vec::new();
    let mut failures = Vec::new();
    for game in present_games(&config) {
        let dir = golden_dir(game);
        let goldens: Vec<u64> = [600u64, 1500]
            .into_iter()
            .filter(|f| dir.join(format!("f{f:06}.png")).exists())
            .collect();
        if goldens.is_empty() {
            report.push(format!("{game} : non comparable (golden absents)"));
            continue;
        }
        let mut m = Machine::new(load_game(&config, game).unwrap(), config.rtc).unwrap();
        let mut ok = true;
        let mut line = format!("{game} :");
        for frame in 1..=1500u64 {
            m.run_frame();
            if m.cpu.is_stopped() {
                ok = false;
                line += &format!(" double faute trame {frame}");
                break;
            }
            if goldens.contains(&frame) {
                let d = diff_frame_rot(
                    m.framebuffer(),
                    &dir.join(format!("f{frame:06}.png")),
                    rot_of(game),
                )
                .unwrap_or_else(|e| panic!("{game} trame {frame} : {e}"));
                line += &format!(" {frame}={:.2}%", d.ratio() * 100.0);
                if d.ratio() > 0.02 {
                    ok = false;
                    common::write_png(
                        m.framebuffer(),
                        &root().join(format!("target/frames/{game}_f{frame:06}.png")),
                    );
                }
            }
        }
        println!("{line}");
        report.push(line.clone());
        common::update_game_metrics(game, ok);
        if !ok {
            failures.push(line);
        }
    }
    std::fs::write(
        root().join("target/catalogue.txt"),
        report.join("\n") + "\n",
    )
    .unwrap();
    assert!(failures.is_empty(), "catalogue en échec : {failures:#?}");
}
