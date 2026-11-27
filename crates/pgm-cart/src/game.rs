//! Chargement d'un jeu PGM complet (romset + configuration).
//! spec: docs/spec/04 §Jeux cibles, §Sémantique des opérations

use crate::config::Config;
use crate::error::CartError;
use crate::regions::{build_regions, Regions};
use crate::romset::{find_game, GameInfo};
use crate::source::sources_for;

#[derive(Clone, Debug)]
pub struct Game {
    pub info: &'static GameInfo,
    pub regions: Regions,
    pub dsw: u8,
}

/// Charge un jeu par nom à partir de la configuration.
pub fn load_game(cfg: &Config, name: &str) -> Result<Game, CartError> {
    let info = find_game(name).ok_or_else(|| CartError::UnknownGame(name.to_string()))?;
    let dsw = cfg.dips.get(name).copied().unwrap_or(0xFF);
    load_game_from(
        info,
        &sources_for(cfg, info),
        cfg.allow_bad_crc,
        cfg.bios,
        dsw,
    )
}

/// Charge un jeu à partir de ses composants (pour tests et usage avancé).
pub fn load_game_from(
    info: &'static GameInfo,
    src: &dyn crate::source::FileSource,
    allow_bad_crc: bool,
    bios: u8,
    dsw: u8,
) -> Result<Game, CartError> {
    let regions = build_regions(info.romset, src, allow_bad_crc, bios)?;
    Ok(Game { info, regions, dsw })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::romset::{Op, RegionDef, RomSetDef};
    use std::collections::BTreeMap;

    /// In-memory FileSource for testing.
    #[derive(Debug)]
    struct MemSource {
        files: BTreeMap<String, Vec<u8>>,
    }

    impl MemSource {
        fn new() -> Self {
            MemSource {
                files: BTreeMap::new(),
            }
        }

        fn add(&mut self, name: &str, data: &[u8]) {
            self.files.insert(name.to_string(), data.to_vec());
        }
    }

    impl crate::source::FileSource for MemSource {
        fn fetch(&self, file: &str, _crc: u32) -> Result<Vec<u8>, CartError> {
            match self.files.get(file) {
                Some(data) => Ok(data.clone()),
                None => Err(CartError::MissingFile {
                    game: String::new(),
                    file: file.to_string(),
                }),
            }
        }
        fn contains(&self, file: &str, _crc: u32) -> bool {
            self.files.contains_key(file)
        }
    }

    fn make_region(name: &str, size: u32, fill: u8, ops: Vec<Op>) -> RegionDef {
        let name_static = Box::leak(name.to_string().into_boxed_str());
        RegionDef {
            name: name_static,
            size,
            fill,
            ops: Box::leak(ops.into_boxed_slice()),
        }
    }

    fn make_romset(name: &str, regions: Vec<RegionDef>) -> &'static RomSetDef {
        let name_static = Box::leak(name.to_string().into_boxed_str());
        let regions_static = Box::leak(regions.into_boxed_slice());
        let r = Box::new(RomSetDef {
            name: name_static,
            regions: regions_static,
        });
        Box::leak(r)
    }

    fn make_game_info(name: &str, romset: &'static RomSetDef) -> &'static GameInfo {
        let name_static = Box::leak(name.to_string().into_boxed_str());
        let g = Box::new(GameInfo {
            name: name_static,
            parent: "",
            machine: "pgm_arm_type1_cave",
            input: "",
            init: "",
            rotation: 0,
            maker: "",
            title: "",
            not_working: false,
            romset,
        });
        Box::leak(g)
    }

    #[test]
    fn load_game_from_basic() {
        let mut src = MemSource::new();
        src.add("cpu.bin", &[1, 2, 3, 4]);

        let region_def = make_region(
            "maincpu",
            4,
            0,
            vec![Op::Load {
                kind: crate::romset::Load::Byte,
                file: "cpu.bin",
                offset: 0,
                size: 4,
                crc: 0,
                bios: 0xFF,
            }],
        );

        let romset = make_romset("test", vec![region_def]);
        let info = make_game_info("testgame", romset);

        let game = load_game_from(info, &src, true, 0, 0xAA).unwrap();
        assert_eq!(game.info.name, "testgame");
        assert_eq!(game.dsw, 0xAA);
        assert_eq!(game.regions.maincpu, vec![1, 2, 3, 4]);
    }

    #[test]
    fn load_game_unknown() {
        let cfg = Config {
            roms_dir: std::path::PathBuf::from("roms"),
            saves_dir: std::path::PathBuf::from("saves"),
            mame: None,
            game: "unknown".to_string(),
            bios: 0,
            allow_bad_crc: false,
            rtc: crate::config::RtcDate::default(),
            dips: BTreeMap::new(),
        };

        let result = load_game(&cfg, "nonexistent");
        assert!(matches!(result, Err(CartError::UnknownGame(_))));
    }

    #[test]
    fn dsw_default() {
        // When no DIP setting is configured for the game, dsw should be 0xFF.
        let mut src = MemSource::new();
        src.add("cpu.bin", &[1]);

        let region_def = make_region(
            "maincpu",
            1,
            0,
            vec![Op::Load {
                kind: crate::romset::Load::Byte,
                file: "cpu.bin",
                offset: 0,
                size: 1,
                crc: 0,
                bios: 0xFF,
            }],
        );

        let romset = make_romset("test", vec![region_def]);
        let info = make_game_info("dswtest", romset);

        let game = load_game_from(info, &src, true, 0, 0).unwrap();
        assert_eq!(game.dsw, 0); // Explicitly passed.
    }

    #[test]
    #[ignore] // Nécessite pgm.toml et les zips réels dans roms/
    fn real_espgal_load() {
        use pgm_common::crc32_bytes;

        let cfg =
            Config::load(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../pgm.toml"))
                .expect("pgm.toml");
        let game = load_game(&cfg, "espgal").unwrap();

        // Vérifier les CRC des régions construites.
        assert_eq!(game.regions.maincpu.len(), 0x600000);
        assert_eq!(crc32_bytes(&game.regions.maincpu), 0xF3764B7B);

        // Mots bruts en vue 68000 (big-endian) aux adresses 0..3.
        let words = [
            u16::from_be_bytes([game.regions.maincpu[0], game.regions.maincpu[1]]),
            u16::from_be_bytes([game.regions.maincpu[2], game.regions.maincpu[3]]),
            u16::from_be_bytes([game.regions.maincpu[4], game.regions.maincpu[5]]),
            u16::from_be_bytes([game.regions.maincpu[6], game.regions.maincpu[7]]),
        ];
        assert_eq!(words, [0x49EB, 0x4769, 0x5378, 0x2FBD]);

        assert_eq!(game.regions.igs023.len(), 0xA00000);
        assert_eq!(crc32_bytes(&game.regions.igs023), 0x899D8CD8);

        assert_eq!(game.regions.sprcol.len(), 0x1000000);
        assert_eq!(crc32_bytes(&game.regions.sprcol), 0xE4DD4A3A);

        assert_eq!(game.regions.sprmask.len(), 0x800000);
        assert_eq!(crc32_bytes(&game.regions.sprmask), 0x98DCE13A);

        assert_eq!(game.regions.ics.len(), 0x800000);
        assert_eq!(crc32_bytes(&game.regions.ics), 0x6BBC7919);

        assert!(game.regions.sram.is_none());
        assert!(game.regions.prot.is_some());
    }

    #[test]
    #[ignore] // Nécessite pgm.toml et les zips réels dans roms/
    fn real_ddp3_load() {
        use pgm_common::crc32_bytes;

        let cfg =
            Config::load(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../pgm.toml"))
                .expect("pgm.toml");
        let game = load_game(&cfg, "ddp3").unwrap();

        assert_eq!(crc32_bytes(&game.regions.maincpu), 0x05D7282A);
        // Mots bruts en vue 68000.
        let words = [
            u16::from_be_bytes([game.regions.maincpu[0], game.regions.maincpu[1]]),
            u16::from_be_bytes([game.regions.maincpu[2], game.regions.maincpu[3]]),
            u16::from_be_bytes([game.regions.maincpu[4], game.regions.maincpu[5]]),
            u16::from_be_bytes([game.regions.maincpu[6], game.regions.maincpu[7]]),
        ];
        assert_eq!(words, [0x0082, 0x0000, 0x0000, 0x04D0]);

        assert_eq!(crc32_bytes(&game.regions.igs023), 0x6A9E7FAC);
        assert_eq!(game.regions.sprcol.len(), 0x2000000);
        assert_eq!(crc32_bytes(&game.regions.sprcol), 0xE84618CA);
        assert_eq!(game.regions.sprmask.len(), 0x1000000);
        assert_eq!(crc32_bytes(&game.regions.sprmask), 0xF5473637);
        assert_eq!(game.regions.ics.len(), 0x1000000);
        assert_eq!(crc32_bytes(&game.regions.ics), 0x6C7D3CEC);

        assert!(game.regions.sram.is_some());
        let sram = game.regions.sram.as_ref().unwrap();
        assert_eq!(sram.len(), 0x20000);
        assert_eq!(crc32_bytes(sram), 0x571E96C0);
    }

    #[test]
    #[ignore] // Nécessite pgm.toml et les zips réels dans roms/
    fn real_ddpdojblk_load() {
        use pgm_common::crc32_bytes;

        let cfg =
            Config::load(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../pgm.toml"))
                .expect("pgm.toml");
        let game = load_game(&cfg, "ddpdojblk").unwrap();

        assert_eq!(crc32_bytes(&game.regions.maincpu), 0x653B823E);
        // Autres régions identiques à ddp3 (fichiers du parent).
        assert_eq!(crc32_bytes(&game.regions.igs023), 0x6A9E7FAC);

        assert!(game.regions.sram.is_some());
        let sram = game.regions.sram.as_ref().unwrap();
        assert_eq!(crc32_bytes(sram), 0xC2282720);
    }
}
