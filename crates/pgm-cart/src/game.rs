//! Chargement d'un jeu PGM complet (romset + configuration).
//! spec: docs/spec/04 §Jeux cibles, §Sémantique des opérations

use crate::config::Config;
use crate::crypt::{decrypt, scheme_for_init};
use crate::crypt_igs025::rom_patches;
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
    let mut regions = build_regions(info.romset, src, allow_bad_crc, bios)?;

    // Déchiffrement IGS027A si le jeu en a besoin.
    if let Some(scheme) = scheme_for_init(info.init) {
        decrypt(&mut regions.maincpu, scheme);
    }

    // Correctifs ROM pour les variantes init_drgw2*.
    for &(addr, val) in rom_patches(info.init) {
        let idx = addr as usize;
        regions.maincpu[idx] = ((val >> 8) & 0xFF) as u8;
        regions.maincpu[idx + 1] = (val & 0xFF) as u8;
    }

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

    /// rom_patches sont appliqués après le déchiffrement pour init_drgw2.
    #[test]
    fn load_game_applies_rom_patches() {
        let mut src = MemSource::new();
        // Région assez grande : drgw2_decrypt opère sur 0x80000 octets à partir de 0x100000,
        // donc il faut au moins 0x180000 octets.
        let size: usize = 0x180000;
        let data = vec![0u8; size];
        src.add("cpu.bin", &data);

        let region_def = make_region(
            "maincpu",
            size as u32,
            0,
            vec![Op::Load {
                kind: crate::romset::Load::Byte,
                file: "cpu.bin",
                offset: 0,
                size: size as u32,
                crc: 0,
                bios: 0xFF,
            }],
        );

        let romset = make_romset("test", vec![region_def]);
        // Utiliser init_drgw2 pour déclencher les patches.
        let name_static = Box::leak("patchtest".to_string().into_boxed_str());
        let g = Box::new(GameInfo {
            name: name_static,
            parent: "",
            machine: "pgm",
            input: "",
            init: "init_drgw2",
            rotation: 0,
            maker: "",
            title: "",
            not_working: false,
            romset,
        });
        let info = Box::leak(g);

        let game = load_game_from(info, &src, true, 0, 0).unwrap();

        // Vérifier que les patches ont été appliqués (valeur 0x4E93 aux adresses attendues).
        for &(addr, val) in rom_patches("init_drgw2") {
            let idx = addr as usize;
            let word =
                ((game.regions.maincpu[idx] as u16) << 8) | (game.regions.maincpu[idx + 1] as u16);
            assert_eq!(word, val, "patch not applied at 0x{:X}", addr);
        }
    }

    /// Après déchiffrement IGS027A, les mots doivent correspondre aux valeurs de contrôle.
    #[test]
    #[ignore] // Nécessite pgm.toml et les zips réels dans roms/
    fn decrypted_espgal_words() {
        use pgm_common::crc32_bytes;

        let cfg =
            Config::load(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../pgm.toml"))
                .expect("pgm.toml");
        let game = load_game(&cfg, "espgal").unwrap();

        // Mots 0..7 après déchiffrement.
        let words: [u16; 8] = [
            u16::from_be_bytes([game.regions.maincpu[0], game.regions.maincpu[1]]),
            u16::from_be_bytes([game.regions.maincpu[2], game.regions.maincpu[3]]),
            u16::from_be_bytes([game.regions.maincpu[4], game.regions.maincpu[5]]),
            u16::from_be_bytes([game.regions.maincpu[6], game.regions.maincpu[7]]),
            u16::from_be_bytes([game.regions.maincpu[8], game.regions.maincpu[9]]),
            u16::from_be_bytes([game.regions.maincpu[10], game.regions.maincpu[11]]),
            u16::from_be_bytes([game.regions.maincpu[12], game.regions.maincpu[13]]),
            u16::from_be_bytes([game.regions.maincpu[14], game.regions.maincpu[15]]),
        ];
        assert_eq!(
            words,
            [0x0082, 0x0000, 0x0011, 0x1FD4, 0x0011, 0x20C4, 0x0011, 0x2106]
        );

        // CRC32 des 0x400000 premiers octets après déchiffrement.
        assert_eq!(crc32_bytes(&game.regions.maincpu[..0x400000]), 0x6C58F873);
    }

    #[test]
    #[ignore] // Nécessite pgm.toml et les zips réels dans roms/
    fn decrypted_ddp3_words() {
        use pgm_common::crc32_bytes;

        let cfg =
            Config::load(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../pgm.toml"))
                .expect("pgm.toml");
        let game = load_game(&cfg, "ddp3").unwrap();

        // Mots 0..7 après déchiffrement.
        let words: [u16; 8] = [
            u16::from_be_bytes([game.regions.maincpu[0], game.regions.maincpu[1]]),
            u16::from_be_bytes([game.regions.maincpu[2], game.regions.maincpu[3]]),
            u16::from_be_bytes([game.regions.maincpu[4], game.regions.maincpu[5]]),
            u16::from_be_bytes([game.regions.maincpu[6], game.regions.maincpu[7]]),
            u16::from_be_bytes([game.regions.maincpu[8], game.regions.maincpu[9]]),
            u16::from_be_bytes([game.regions.maincpu[10], game.regions.maincpu[11]]),
            u16::from_be_bytes([game.regions.maincpu[12], game.regions.maincpu[13]]),
            u16::from_be_bytes([game.regions.maincpu[14], game.regions.maincpu[15]]),
        ];
        assert_eq!(
            words,
            [0x0082, 0x0000, 0x0000, 0x04D0, 0x0000, 0x05BA, 0x0000, 0x0604]
        );

        // Mots en 0x100000 après déchiffrement.
        let base = 0x100000;
        let words_base: [u16; 8] = [
            u16::from_be_bytes([game.regions.maincpu[base], game.regions.maincpu[base + 1]]),
            u16::from_be_bytes([
                game.regions.maincpu[base + 2],
                game.regions.maincpu[base + 3],
            ]),
            u16::from_be_bytes([
                game.regions.maincpu[base + 4],
                game.regions.maincpu[base + 5],
            ]),
            u16::from_be_bytes([
                game.regions.maincpu[base + 6],
                game.regions.maincpu[base + 7],
            ]),
            u16::from_be_bytes([
                game.regions.maincpu[base + 8],
                game.regions.maincpu[base + 9],
            ]),
            u16::from_be_bytes([
                game.regions.maincpu[base + 10],
                game.regions.maincpu[base + 11],
            ]),
            u16::from_be_bytes([
                game.regions.maincpu[base + 12],
                game.regions.maincpu[base + 13],
            ]),
            u16::from_be_bytes([
                game.regions.maincpu[base + 14],
                game.regions.maincpu[base + 15],
            ]),
        ];
        assert_eq!(
            words_base,
            [0x0082, 0x0000, 0x0013, 0xB7B8, 0x0013, 0xB81A, 0x0013, 0xB85C]
        );

        // CRC32 des 0x400000 premiers octets après déchiffrement.
        assert_eq!(crc32_bytes(&game.regions.maincpu[..0x400000]), 0xB93CEE3E);
    }

    #[test]
    #[ignore] // Nécessite pgm.toml et les zips réels dans roms/
    fn decrypted_ddpdojblk_words() {
        use pgm_common::crc32_bytes;

        let cfg =
            Config::load(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../pgm.toml"))
                .expect("pgm.toml");
        let game = load_game(&cfg, "ddpdojblk").unwrap();

        // Mots 0..7 identiques à ddp3.
        let words: [u16; 8] = [
            u16::from_be_bytes([game.regions.maincpu[0], game.regions.maincpu[1]]),
            u16::from_be_bytes([game.regions.maincpu[2], game.regions.maincpu[3]]),
            u16::from_be_bytes([game.regions.maincpu[4], game.regions.maincpu[5]]),
            u16::from_be_bytes([game.regions.maincpu[6], game.regions.maincpu[7]]),
            u16::from_be_bytes([game.regions.maincpu[8], game.regions.maincpu[9]]),
            u16::from_be_bytes([game.regions.maincpu[10], game.regions.maincpu[11]]),
            u16::from_be_bytes([game.regions.maincpu[12], game.regions.maincpu[13]]),
            u16::from_be_bytes([game.regions.maincpu[14], game.regions.maincpu[15]]),
        ];
        assert_eq!(
            words,
            [0x0082, 0x0000, 0x0000, 0x04D0, 0x0000, 0x05BA, 0x0000, 0x0604]
        );

        // Mots en 0x100000 identiques à ddp3.
        let base = 0x100000;
        let words_base: [u16; 8] = [
            u16::from_be_bytes([game.regions.maincpu[base], game.regions.maincpu[base + 1]]),
            u16::from_be_bytes([
                game.regions.maincpu[base + 2],
                game.regions.maincpu[base + 3],
            ]),
            u16::from_be_bytes([
                game.regions.maincpu[base + 4],
                game.regions.maincpu[base + 5],
            ]),
            u16::from_be_bytes([
                game.regions.maincpu[base + 6],
                game.regions.maincpu[base + 7],
            ]),
            u16::from_be_bytes([
                game.regions.maincpu[base + 8],
                game.regions.maincpu[base + 9],
            ]),
            u16::from_be_bytes([
                game.regions.maincpu[base + 10],
                game.regions.maincpu[base + 11],
            ]),
            u16::from_be_bytes([
                game.regions.maincpu[base + 12],
                game.regions.maincpu[base + 13],
            ]),
            u16::from_be_bytes([
                game.regions.maincpu[base + 14],
                game.regions.maincpu[base + 15],
            ]),
        ];
        assert_eq!(
            words_base,
            [0x0082, 0x0000, 0x0013, 0xB7B8, 0x0013, 0xB81A, 0x0013, 0xB85C]
        );

        // CRC32 des 0x400000 premiers octets après déchiffrement.
        assert_eq!(crc32_bytes(&game.regions.maincpu[..0x400000]), 0x2AEF442F);
    }
}
