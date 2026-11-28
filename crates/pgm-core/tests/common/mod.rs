//! Common helpers for PGM integration tests (golden comparison, PNG writing).

use pgm_common::Framebuffer;
use std::path::Path;

/// Write a framebuffer as an RGB8 PNG file.
pub fn write_png(fb: &Framebuffer, path: &Path) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let file = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut enc = png::Encoder::new(file, 448, 224);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    let mut writer = enc.write_header().unwrap();
    let mut data = Vec::with_capacity(448 * 224 * 3);
    for &p in &fb.pixels {
        data.extend_from_slice(&[(p >> 16) as u8, (p >> 8) as u8, p as u8]);
    }
    writer.write_image_data(&data).unwrap();
}

/// Enregistre le résultat d'un jeu dans metrics/games.json (un résultat par jeu : relancer un test
/// remplace la valeur du jeu au lieu de l'ajouter ; pass/fail/total sont recalculés à partir de la liste).
pub fn update_game_metrics(game: &str, pass: bool) {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let metrics_path = manifest_dir.join("../../metrics/games.json");
    let mut games = std::fs::read_to_string(&metrics_path)
        .map(|c| parse_games(&c))
        .unwrap_or_default();
    games.insert(game.to_string(), pass);
    let pass_count = games.values().filter(|&&p| p).count();
    let fail_count = games.len() - pass_count;
    let list: Vec<String> = games
        .iter()
        .map(|(g, p)| format!("    \"{g}\": {p}"))
        .collect();
    let json = format!(
        "{{\n  \"pass\": {pass_count},\n  \"fail\": {fail_count},\n  \"total\": {},\n  \"games\": {{\n{}\n  }}\n}}\n",
        games.len(),
        list.join(",\n")
    );
    std::fs::create_dir_all(metrics_path.parent().unwrap()).unwrap();
    std::fs::write(&metrics_path, json).unwrap();
}

/// Lit la liste `"games": { "nom": true|false, ... }` (format écrit par update_game_metrics).
fn parse_games(content: &str) -> std::collections::BTreeMap<String, bool> {
    let mut games = std::collections::BTreeMap::new();
    let Some(pos) = content.find("\"games\"") else {
        return games;
    };
    let body = &content[pos..];
    let body = &body[body.find('{').map_or(0, |i| i + 1)..body.find('}').unwrap_or(body.len())];
    for item in body.split(',') {
        let mut kv = item.splitn(2, ':');
        if let (Some(k), Some(v)) = (kv.next(), kv.next()) {
            let k = k.trim().trim_matches('"');
            if !k.is_empty() {
                games.insert(k.to_string(), v.trim() == "true");
            }
        }
    }
    games
}

/// Charge un jeu depuis pgm.toml ; None (test « ignoré ») si le romset est absent.
#[allow(dead_code)]
pub fn try_machine(game: &str) -> Option<pgm_core::Machine> {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let config = pgm_cart::config::Config::load(&manifest_dir.join("../../pgm.toml")).ok()?;
    match pgm_cart::game::load_game(&config, game) {
        Ok(g) => Some(pgm_core::Machine::new(g, config.rtc).expect("Machine::new")),
        Err(e) => {
            println!("{game} : ignoré ({e})");
            None
        }
    }
}

/// Compare les trames 120/600/1500/3000 aux golden MAME (seuil 2 %), met à jour metrics/games.json.
/// Golden absents : le jeu est seulement exécuté (pas de double faute) et les trames sont écrites dans target/frames.
#[allow(dead_code)]
pub fn golden_run(game: &str, rot: pgm_testkit::golden::Rot) {
    let Some(mut m) = try_machine(game) else {
        return;
    };
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut failures = Vec::new();
    let mut compared = 0;
    for frame in 1..=3000u64 {
        m.run_frame();
        assert!(
            !m.cpu.is_stopped(),
            "{game} : double faute à la trame {frame}"
        );
        if ![120, 600, 1500, 3000].contains(&frame) {
            continue;
        }
        write_png(
            m.framebuffer(),
            &manifest_dir.join(format!("../../target/frames/{game}_f{frame:06}.png")),
        );
        let golden = pgm_testkit::golden::golden_dir(game).join(format!("f{frame:06}.png"));
        if !golden.exists() {
            println!(
                "{game} trame {frame} : golden absent ({})",
                golden.display()
            );
            continue;
        }
        compared += 1;
        let d = pgm_testkit::golden::diff_frame_rot(m.framebuffer(), &golden, rot)
            .unwrap_or_else(|e| panic!("{game} trame {frame} : {e}"));
        println!(
            "{game} trame {frame} : {:.4} % différents",
            d.ratio() * 100.0
        );
        if d.ratio() > 0.02 {
            failures.push(format!("trame {frame} : {:.2} %", d.ratio() * 100.0));
        }
    }
    if compared > 0 {
        update_game_metrics(game, failures.is_empty());
    }
    assert!(
        failures.is_empty(),
        "{game} : golden en échec : {failures:?}"
    );
}

/// Deux machines neuves, 600 trames : framebuffers identiques.
#[allow(dead_code)]
pub fn determinism_run(game: &str) {
    let (Some(mut a), Some(mut b)) = (try_machine(game), try_machine(game)) else {
        return;
    };
    for _ in 0..600 {
        a.run_frame();
        b.run_frame();
    }
    assert_eq!(
        a.framebuffer().crc32(),
        b.framebuffer().crc32(),
        "{game} : non déterministe"
    );
}
