//! `PgmDriver` : catalogue et chargement des jeux PGM pour le frontal JAMMA (T502).

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use pgm_cart::config::Config;
use pgm_cart::game::load_game;
use pgm_cart::romset::GameInfo;
use pgm_cart::source::FileSource;
use puce_jamma::board::JammaBoard;
use puce_jamma::driver::{BoardDriver, GameEntry, GameKind};

use crate::board::PgmBoard;

/// Jeux prioritaires, affichés en tête de liste.
const FIRST: [&str; 3] = ["espgal", "ddp3", "ddpdojblk"];

/// Age au-dela duquel la liste des jeux est relue en arriere-plan (le frontal la demande a chaque
/// image : un scan des zips sur son fil coupe le son).
const GAMES_TTL: Duration = Duration::from_secs(5);

/// Derniere liste des jeux et etat du rafraichissement.
struct GamesCache {
    list: Vec<GameEntry>,
    at: Instant,
    scanning: bool,
}

pub struct PgmDriver {
    pub cfg: Config,
    cache: Arc<Mutex<Option<GamesCache>>>,
}

impl PgmDriver {
    pub fn new(cfg: Config) -> Self {
        Self {
            cfg,
            cache: Arc::new(Mutex::new(None)),
        }
    }

    /// Analyse les ROM présentes (ouvre les zips) : coûteux, à ne pas faire à chaque image.
    fn scan_games(&self) -> Vec<GameEntry> {
        supported_games()
            .into_iter()
            .map(|g| GameEntry {
                name: g.name.into(),
                title: g.title.into(),
                parent: g.parent.into(),
                available: self.available(g),
                supported: true,
                kind: GameKind::from_mame(g.parent, g.maker, g.title),
                system: "PGM".to_string(),
            })
            .collect()
    }

    /// ROM présentes : tous les fichiers du romset (Load ops avec bios 0xFF ou égal à cfg.bios)
    /// doivent être trouvés dans sources_for(cfg, info).
    fn available(&self, g: &'static GameInfo) -> bool {
        let src = pgm_cart::source::sources_for(&self.cfg, g);
        for region in g.romset.regions {
            for op in region.ops {
                match op {
                    pgm_cart::romset::Op::Load {
                        file, crc, bios, ..
                    } => {
                        // Skip NoDump files and BIOS-specific loads that don't match our config
                        if *bios != 0xFF && *bios != self.cfg.bios {
                            continue;
                        }
                        if !src.contains(file, *crc) {
                            return false;
                        }
                    }
                    pgm_cart::romset::Op::NoDump { .. } => {
                        // NoDump files are not required to be present
                    }
                    _ => {}
                }
            }
        }
        true
    }
}

/// Jeux pris en charge : machine "pgm_arm_type1_cave" uniquement (ADR-006 §5).
pub fn supported_games() -> Vec<&'static GameInfo> {
    let all = pgm_cart::romsets_data::GAMES;
    let mut out: Vec<&GameInfo> = FIRST
        .iter()
        .filter_map(|n| all.iter().find(|g| g.name == *n))
        .collect();
    out.extend(
        all.iter()
            .filter(|g| !FIRST.contains(&g.name) && pgm_core::machine_cfg::is_supported(g)),
    );
    out
}

impl BoardDriver for PgmDriver {
    fn system_name(&self) -> &str {
        "IGS PGM"
    }

    /// Jeux PGM (prioritaires en tête) dans l'ordre de la table GAMES.
    fn games(&self) -> Vec<GameEntry> {
        let mut guard = self.cache.lock().unwrap_or_else(|e| e.into_inner());
        let Some(c) = guard.as_mut() else {
            // premier appel (démarrage) : scan synchrone
            let list = self.scan_games();
            *guard = Some(GamesCache {
                list: list.clone(),
                at: Instant::now(),
                scanning: false,
            });
            return list;
        };
        if c.at.elapsed() >= GAMES_TTL && !c.scanning {
            c.scanning = true;
            let cfg = self.cfg.clone();
            let cache = Arc::clone(&self.cache);
            std::thread::spawn(move || {
                let list = PgmDriver::new(cfg).scan_games();
                let mut g = cache.lock().unwrap_or_else(|e| e.into_inner());
                *g = Some(GamesCache {
                    list,
                    at: Instant::now(),
                    scanning: false,
                });
            });
        }
        c.list.clone()
    }

    fn default_game(&self) -> Option<String> {
        Some(self.cfg.game.clone()).filter(|g| !g.is_empty())
    }

    fn load(&self, name: &str) -> Result<Box<dyn JammaBoard>, String> {
        let game = load_game(&self.cfg, name).map_err(|e| format!("{name} : {e}"))?;
        let nv = self.cfg.saves_dir.join(format!("{name}.nv"));
        Ok(Box::new(PgmBoard::new(game, self.cfg.rtc)?.with_nvram(nv)))
    }

    fn saves_dir(&self) -> PathBuf {
        self.cfg.saves_dir.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pgm_cart::romset::find_game;
    use std::fs;
    use std::io::Write;
    use tempfile::TempDir;

    fn make_config(roms_dir: PathBuf) -> Config {
        Config {
            roms_dir,
            saves_dir: PathBuf::from("saves"),
            mame: None,
            game: "espgal".to_string(),
            bios: 0,
            allow_bad_crc: false,
            rtc: pgm_cart::config::RtcDate::default(),
            dips: std::collections::BTreeMap::new(),
        }
    }

    #[test]
    fn supported_games_contains_targets() {
        let games = supported_games();
        let names: Vec<&str> = games.iter().map(|g| g.name).collect();

        // Les 3 cibles doivent être en tête
        assert_eq!(names[0], "espgal");
        assert_eq!(names[1], "ddp3");
        assert_eq!(names[2], "ddpdojblk");

        // Tous les jeux de la liste sont émulables (P6 : jeux PGM standard compris)
        for g in &games {
            assert!(pgm_core::machine_cfg::is_supported(g), "{}", g.name);
        }
        for n in [
            "orlegend", "drgw2", "killbld", "drgw3", "kov", "kovplus", "puzlstar", "py2k2",
        ] {
            assert!(names.contains(&n), "{n}");
        }
        // ARM7 réel (T702) et BIOS seul : absents
        assert!(!names.contains(&"ddp2"));
        assert!(!names.contains(&"pgm"));
    }

    #[test]
    fn espgal_not_available_without_roms() {
        let tmp = TempDir::new().unwrap();
        let cfg = make_config(tmp.path().to_path_buf());
        // Zip vide -> fichiers absents
        fs::write(tmp.path().join("espgal.zip"), []).unwrap();

        let driver = PgmDriver::new(cfg);
        let info = find_game("espgal").unwrap();
        assert!(!driver.available(info));
    }

    #[test]
    fn merged_romsets_make_clone_available() {
        let tmp = TempDir::new().unwrap();
        let cfg = make_config(tmp.path().to_path_buf());

        // Créer un zip fusionné avec les fichiers de ddp3 et le dossier ddpdojblk/
        let zip_path = tmp.path().join("ddp3.zip");
        {
            let file = fs::File::create(&zip_path).unwrap();
            let mut writer = zip::ZipWriter::new(file);

            // Fichiers de ddp3 (contenu factice) - noms réels du romset
            let ddp3_files = [
                "ddp3_bios.u37",
                "ddp3_v101_16m.u36",
                "pgm_t01s.rom",
                "cave_t04401w064.u19",
                "cave_a04401w064.u7",
                "cave_a04402w064.u8",
                "cave_b04401w064.u1",
                "pgm_m01s.rom",
                "cave_m04401b032.u17",
                "ddp3_defaults.nv",
            ];
            for name in &ddp3_files {
                writer
                    .start_file::<&str, ()>(
                        name,
                        zip::write::FileOptions::default()
                            .compression_method(zip::CompressionMethod::Stored),
                    )
                    .unwrap();
                writer.write_all(&[0]).unwrap();
            }

            // Fichiers de ddpdojblk dans un sous-dossier (clone) - noms réels du romset
            let ddpdojblk_files = [
                "ddpdojblk/ddb10_10_8_434f.u45",
                "ddpdojblk/ddp3blk_defaults.nv",
            ];
            for name in &ddpdojblk_files {
                writer
                    .start_file::<&str, ()>(
                        name,
                        zip::write::FileOptions::default()
                            .compression_method(zip::CompressionMethod::Stored),
                    )
                    .unwrap();
                writer.write_all(&[0]).unwrap();
            }

            writer.finish().unwrap();
        }

        let driver = PgmDriver::new(cfg);

        // ddp3 doit être disponible (ses fichiers sont dans le zip)
        let ddp3_info = find_game("ddp3").unwrap();
        assert!(driver.available(ddp3_info));

        // ddpdojblk doit être disponible via le zip fusionné (clone sans zip propre)
        let ddpdojblk_info = find_game("ddpdojblk").unwrap();
        assert!(driver.available(ddpdojblk_info));
    }

    #[test]
    fn clone_without_parent_not_available() {
        let tmp = TempDir::new().unwrap();
        let cfg = make_config(tmp.path().to_path_buf());

        // Zip ddpdojblk seul, sans le parent ddp3
        fs::write(tmp.path().join("ddpdojblk.zip"), []).unwrap();

        let driver = PgmDriver::new(cfg);
        let info = find_game("ddpdojblk").unwrap();
        assert!(!driver.available(info));
    }

    #[test]
    fn driver_is_send_and_sync() {
        fn check<T: Send + Sync>() {}
        check::<PgmDriver>();
    }
}
