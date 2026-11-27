//! Sources de fichiers ROM (dossier, zip, chaîne).
//! spec: docs/spec/04 §Recherche des fichiers

use std::fs;
use std::io::Read;
use std::path::PathBuf;

use crate::config::Config;
use crate::error::CartError;
use crate::romset::GameInfo;

/// Source de fichiers ROM.
pub trait FileSource: std::fmt::Debug {
    fn fetch(&self, file: &str, crc: u32) -> Result<Vec<u8>, CartError>;

    /// Vérifie si le fichier existe dans cette source (sans le lire).
    fn contains(&self, file: &str, crc: u32) -> bool;
}

/// Source : dossier local (recherche insensible à la casse).
#[derive(Debug)]
pub struct DirSource {
    pub dir: PathBuf,
}

impl FileSource for DirSource {
    fn contains(&self, file: &str, _crc: u32) -> bool {
        self.contains_name(file)
    }
    fn fetch(&self, file: &str, _crc: u32) -> Result<Vec<u8>, CartError> {
        let path = self.dir.join(file);
        if path.exists() {
            return fs::read(&path).map_err(|e| CartError::Io(e.to_string()));
        }

        // Recherche insensible à la casse dans le dossier.
        let entries = fs::read_dir(&self.dir)
            .map_err(|e| CartError::Io(format!("lecture de {} : {}", self.dir.display(), e)))?;

        for entry in entries {
            let entry = entry.map_err(|e| CartError::Io(e.to_string()))?;
            if !entry.file_type().map(|t| t.is_file()).unwrap_or(false) {
                continue;
            }
            let name = entry.file_name();
            let name_str = name.to_string_lossy();
            if name_str.eq_ignore_ascii_case(file) {
                return fs::read(entry.path()).map_err(|e| {
                    CartError::Io(format!("lecture de {} : {}", entry.path().display(), e))
                });
            }
        }

        Err(CartError::MissingFile {
            game: String::new(),
            file: file.to_string(),
        })
    }
}

impl DirSource {
    pub fn contains_name(&self, file: &str) -> bool {
        let path = self.dir.join(file);
        if path.exists() {
            return true;
        }
        match fs::read_dir(&self.dir) {
            Ok(mut entries) => entries.any(|e| {
                e.ok()
                    .and_then(|entry| {
                        entry.file_type().ok().filter(|t| t.is_file()).map(|_| {
                            entry
                                .file_name()
                                .to_string_lossy()
                                .eq_ignore_ascii_case(file)
                        })
                    })
                    .unwrap_or(false)
            }),
            Err(_) => false,
        }
    }
}

/// Source : fichier zip (recherche par nom insensible à la casse, puis par CRC).
#[derive(Debug)]
pub struct ZipSource {
    pub path: PathBuf,
}

fn basename(path: &str) -> &str {
    match path.rfind('/') {
        Some(pos) => &path[pos + 1..],
        None => path,
    }
}

impl FileSource for ZipSource {
    fn contains(&self, file: &str, crc: u32) -> bool {
        self.contains_entry(file, crc)
    }
    fn fetch(&self, file: &str, crc: u32) -> Result<Vec<u8>, CartError> {
        let mut archive =
            zip::ZipArchive::new(fs::File::open(&self.path).map_err(|e| {
                CartError::Io(format!("ouverture de {} : {}", self.path.display(), e))
            })?)
            .map_err(|e| {
                CartError::Io(format!(
                    "archive zip {} invalide : {}",
                    self.path.display(),
                    e
                ))
            })?;

        // Recherche (a) : CRC32 égal ET nom de base égal.
        for i in 0..archive.len() {
            let mut entry = archive
                .by_index(i)
                .map_err(|e| CartError::Io(e.to_string()))?;
            if !entry.is_dir() && entry.crc32() == crc {
                let name = entry.name().map_err(|e| CartError::Io(e.to_string()))?;
                if basename(name.as_ref()).eq_ignore_ascii_case(basename(file)) {
                    let mut data = Vec::new();
                    entry
                        .read_to_end(&mut data)
                        .map_err(|e| CartError::Io(e.to_string()))?;
                    return Ok(data);
                }
            }
        }

        // Recherche (b) : CRC32 égal.
        for i in 0..archive.len() {
            let mut entry = archive
                .by_index(i)
                .map_err(|e| CartError::Io(e.to_string()))?;
            if !entry.is_dir() && entry.crc32() == crc {
                let mut data = Vec::new();
                entry
                    .read_to_end(&mut data)
                    .map_err(|e| CartError::Io(e.to_string()))?;
                return Ok(data);
            }
        }

        // Recherche (c) : nom de base égal, entrées à la racine d'abord.
        let mut root_match = None;
        for i in 0..archive.len() {
            let entry = archive
                .by_index(i)
                .map_err(|e| CartError::Io(e.to_string()))?;
            if entry.is_dir() {
                continue;
            }
            let name = entry.name().map_err(|e| CartError::Io(e.to_string()))?;
            if basename(name.as_ref()).eq_ignore_ascii_case(basename(file)) {
                if !name.contains('/') {
                    root_match = Some(i);
                    break;
                } else if root_match.is_none() {
                    root_match = Some(i);
                }
            }
        }

        if let Some(idx) = root_match {
            let mut entry = archive
                .by_index(idx)
                .map_err(|e| CartError::Io(e.to_string()))?;
            let mut data = Vec::new();
            entry
                .read_to_end(&mut data)
                .map_err(|e| CartError::Io(e.to_string()))?;
            return Ok(data);
        }

        Err(CartError::MissingFile {
            game: String::new(),
            file: file.to_string(),
        })
    }
}

impl ZipSource {
    pub fn contains_entry(&self, file: &str, crc: u32) -> bool {
        let Ok(archive_file) = fs::File::open(&self.path) else {
            return false;
        };
        let Ok(mut archive) = zip::ZipArchive::new(archive_file) else {
            return false;
        };

        // Recherche (a) : CRC32 égal ET nom de base égal.
        for i in 0..archive.len() {
            let Ok(entry) = archive.by_index(i) else {
                continue;
            };
            if !entry.is_dir() && entry.crc32() == crc {
                if let Ok(name) = entry.name() {
                    if basename(name.as_ref()).eq_ignore_ascii_case(basename(file)) {
                        return true;
                    }
                }
            }
        }

        // Recherche (b) : CRC32 égal.
        for i in 0..archive.len() {
            let Ok(entry) = archive.by_index(i) else {
                continue;
            };
            if !entry.is_dir() && entry.crc32() == crc {
                return true;
            }
        }

        // Recherche (c) : nom de base égal, entrées à la racine d'abord.
        let mut root_match = false;
        for i in 0..archive.len() {
            let Ok(entry) = archive.by_index(i) else {
                continue;
            };
            if entry.is_dir() {
                continue;
            }
            if let Ok(name) = entry.name() {
                if basename(name.as_ref()).eq_ignore_ascii_case(basename(file)) {
                    if !name.contains('/') {
                        return true;
                    } else if !root_match {
                        root_match = true;
                    }
                }
            }
        }

        // Nom trouvé seulement dans un sous-dossier (romset fusionné) : présent aussi.
        root_match
    }
}

/// Source en chaîne : essaie chaque source dans l'ordre.
#[derive(Debug)]
pub struct ChainSource {
    pub sources: Vec<Box<dyn FileSource>>,
}

impl FileSource for ChainSource {
    fn contains(&self, file: &str, crc: u32) -> bool {
        self.contains_any(file, crc)
    }
    fn fetch(&self, file: &str, crc: u32) -> Result<Vec<u8>, CartError> {
        let mut last_err = None;
        for source in &self.sources {
            match source.fetch(file, crc) {
                Ok(data) => return Ok(data),
                Err(CartError::MissingFile { .. }) => continue,
                Err(e) => {
                    last_err = Some(e);
                    break;
                }
            }
        }

        if let Some(err) = last_err {
            Err(err)
        } else {
            Err(CartError::MissingFile {
                game: String::new(),
                file: file.to_string(),
            })
        }
    }
}

impl ChainSource {
    pub fn contains_any(&self, file: &str, crc: u32) -> bool {
        for source in &self.sources {
            if source.contains(file, crc) {
                return true;
            }
        }
        false
    }
}

/// Construit la chaîne de sources pour un jeu donné.
/// Ordre : pour chaque jeu de parent_chain(info) : <roms>/<nom>.zip puis <roms>/<nom>/
pub fn sources_for(cfg: &Config, info: &'static GameInfo) -> ChainSource {
    let mut sources: Vec<Box<dyn FileSource>> = Vec::new();

    for game_info in crate::romset::parent_chain(info) {
        // Zip du jeu.
        let game_zip = cfg.roms_dir.join(format!("{}.zip", game_info.name));
        if game_zip.exists() {
            sources.push(Box::new(ZipSource { path: game_zip }));
        }

        // Dossier du jeu.
        let game_dir = cfg.roms_dir.join(game_info.name);
        if game_dir.is_dir() {
            sources.push(Box::new(DirSource { dir: game_dir }));
        }
    }

    ChainSource { sources }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::romset::{find_game, RomSetDef};
    use std::io::Write;
    use std::path::Path;
    use tempfile::TempDir;

    fn make_config(roms_dir: PathBuf) -> Config {
        Config {
            roms_dir,
            saves_dir: PathBuf::from("saves"),
            mame: None,
            game: "test".to_string(),
            bios: 0,
            allow_bad_crc: false,
            rtc: crate::config::RtcDate::default(),
            dips: std::collections::BTreeMap::new(),
        }
    }

    #[test]
    fn dir_source_case_insensitive() {
        let tmp = TempDir::new().unwrap();
        let file_path = tmp.path().join("AB.BIN");
        fs::write(&file_path, [1, 2, 3]).unwrap();

        let source = DirSource {
            dir: tmp.path().to_path_buf(),
        };
        let data = source.fetch("ab.bin", 0).unwrap();
        assert_eq!(data, vec![1, 2, 3]);
    }

    #[test]
    fn dir_source_missing_file() {
        let tmp = TempDir::new().unwrap();
        let source = DirSource {
            dir: tmp.path().to_path_buf(),
        };
        let result = source.fetch("missing.bin", 0);
        assert!(matches!(result, Err(CartError::MissingFile { .. })));
    }

    #[test]
    fn zip_source_case_insensitive() {
        let tmp = TempDir::new().unwrap();
        let zip_path = tmp.path().join("test.zip");

        // Créer un zip avec une entrée "x.rom".
        {
            let file = fs::File::create(&zip_path).unwrap();
            let mut writer = zip::ZipWriter::new(file);
            writer
                .start_file::<&str, ()>(
                    "x.rom",
                    zip::write::FileOptions::default()
                        .compression_method(zip::CompressionMethod::Stored),
                )
                .unwrap();
            writer.write_all(&[1, 2, 3]).unwrap();
            writer.finish().unwrap();
        }

        let source = ZipSource { path: zip_path };
        let data = source.fetch("X.ROM", 0).unwrap();
        assert_eq!(data, vec![1, 2, 3]);
    }

    #[test]
    fn zip_source_by_crc() {
        let tmp = TempDir::new().unwrap();
        let zip_path = tmp.path().join("test.zip");

        // Créer un zip avec une entrée "x.rom".
        {
            let file = fs::File::create(&zip_path).unwrap();
            let mut writer = zip::ZipWriter::new(file);
            writer
                .start_file::<&str, ()>(
                    "x.rom",
                    zip::write::FileOptions::default()
                        .compression_method(zip::CompressionMethod::Stored),
                )
                .unwrap();
            writer.write_all(&[1, 2, 3]).unwrap();
            writer.finish().unwrap();
        }

        let source = ZipSource { path: zip_path };
        // Recherche par CRC (nom différent).
        let crc = pgm_common::crc32_bytes(&[1, 2, 3]);
        let data = source.fetch("autre", crc).unwrap();
        assert_eq!(data, vec![1, 2, 3]);
    }

    #[test]
    fn chain_source_fallback() {
        let tmp1 = TempDir::new().unwrap();
        let tmp2 = TempDir::new().unwrap();

        // Fichier dans le deuxième dossier.
        fs::write(tmp2.path().join("file.bin"), [4, 5, 6]).unwrap();

        let chain = ChainSource {
            sources: vec![
                Box::new(DirSource {
                    dir: tmp1.path().to_path_buf(),
                }),
                Box::new(DirSource {
                    dir: tmp2.path().to_path_buf(),
                }),
            ],
        };

        let data = chain.fetch("file.bin", 0).unwrap();
        assert_eq!(data, vec![4, 5, 6]);
    }

    #[test]
    fn sources_for_builds_chain() {
        let tmp = TempDir::new().unwrap();
        let cfg = make_config(tmp.path().to_path_buf());

        // Créer un zip pour le jeu.
        let game_zip = tmp.path().join("mygame.zip");
        fs::write(&game_zip, []).unwrap();

        static ROMSET: RomSetDef = RomSetDef {
            name: "test",
            regions: &[],
        };
        static INFO: GameInfo = GameInfo {
            name: "mygame",
            parent: "",
            machine: "pgm_arm_type1_cave",
            input: "",
            init: "",
            rotation: 0,
            maker: "",
            title: "",
            not_working: false,
            romset: &ROMSET,
        };
        let chain = sources_for(&cfg, &INFO);
        assert_eq!(chain.sources.len(), 1); // Seulement le zip du jeu.
    }

    #[test]
    fn sources_for_with_parent() {
        let tmp = TempDir::new().unwrap();
        let cfg = make_config(tmp.path().to_path_buf());

        // Créer un zip pour le jeu et un dossier pour le parent.
        fs::write(tmp.path().join("child.zip"), []).unwrap();
        fs::create_dir(tmp.path().join("parent")).unwrap();

        static ROMSET: RomSetDef = RomSetDef {
            name: "test",
            regions: &[],
        };
        static INFO: GameInfo = GameInfo {
            name: "child",
            parent: "parent",
            machine: "pgm_arm_type1_cave",
            input: "",
            init: "",
            rotation: 0,
            maker: "",
            title: "",
            not_working: false,
            romset: &ROMSET,
        };
        let chain = sources_for(&cfg, &INFO);
        // child.zip trouvé ; parent/ pas trouvé car "parent" n'est pas dans la table des jeux.
        assert_eq!(chain.sources.len(), 1);
    }

    #[test]
    fn zip_source_merged_romsets() {
        use pgm_common::crc32_bytes;

        let tmp = TempDir::new().unwrap();
        let zip_path = tmp.path().join("merged.zip");

        // Créer un zip fusionné avec deux fichiers de même nom dans des sous-dossiers différents.
        {
            let file = fs::File::create(&zip_path).unwrap();
            let mut writer = zip::ZipWriter::new(file);

            // x/d.nv (contenu [1])
            writer
                .start_file::<&str, ()>(
                    "x/d.nv",
                    zip::write::FileOptions::default()
                        .compression_method(zip::CompressionMethod::Stored),
                )
                .unwrap();
            writer.write_all(&[1]).unwrap();

            // y/d.nv (contenu [2])
            writer
                .start_file::<&str, ()>(
                    "y/d.nv",
                    zip::write::FileOptions::default()
                        .compression_method(zip::CompressionMethod::Stored),
                )
                .unwrap();
            writer.write_all(&[2]).unwrap();

            writer.finish().unwrap();
        }

        let source = ZipSource { path: zip_path };

        // Recherche par CRC : doit trouver le bon fichier.
        let crc1 = crc32_bytes(&[1]);
        let data1 = source.fetch("d.nv", crc1).unwrap();
        assert_eq!(data1, vec![1]);

        let crc2 = crc32_bytes(&[2]);
        let data2 = source.fetch("d.nv", crc2).unwrap();
        assert_eq!(data2, vec![2]);
    }

    #[test]
    fn sources_for_parent_chain() {
        // Test avec un jeu réel de la table : ddpdojblk -> ddp3
        let tmp = TempDir::new().unwrap();
        let cfg = make_config(tmp.path().to_path_buf());

        // Créer les zips pour le parent (ddp3) seulement.
        fs::write(tmp.path().join("ddp3.zip"), []).unwrap();

        let info = find_game("ddpdojblk").expect("ddpdojblk should exist");
        let chain = sources_for(&cfg, info);
        // Doit trouver ddp3.zip (parent) mais pas ddpdojblk.zip (n'existe pas).
        assert_eq!(chain.sources.len(), 1);
    }

    #[test]
    fn dir_source_contains() {
        let tmp = TempDir::new().unwrap();
        fs::write(tmp.path().join("ROM.BIN"), [1, 2, 3]).unwrap();

        let source = DirSource {
            dir: tmp.path().to_path_buf(),
        };
        assert!(source.contains_name("rom.bin"));
        assert!(!source.contains_name("missing.bin"));
    }

    #[test]
    fn zip_source_contains() {
        let tmp = TempDir::new().unwrap();
        let zip_path = tmp.path().join("test.zip");

        {
            let file = fs::File::create(&zip_path).unwrap();
            let mut writer = zip::ZipWriter::new(file);
            writer
                .start_file::<&str, ()>(
                    "rom.bin",
                    zip::write::FileOptions::default()
                        .compression_method(zip::CompressionMethod::Stored),
                )
                .unwrap();
            writer.write_all(&[1, 2, 3]).unwrap();
            writer.finish().unwrap();
        }

        let source = ZipSource { path: zip_path };
        assert!(source.contains("rom.bin", 0));
        assert!(!source.contains("missing.bin", 0));
    }

    #[test]
    #[ignore] // Nécessite pgm.toml et les zips réels dans roms/
    fn real_zips_ddpdojblk() {
        let cfg = Config::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../pgm.toml"))
            .expect("pgm.toml");
        let info = find_game("ddpdojblk").expect("ddpdojblk should exist");
        let chain = sources_for(&cfg, info);

        // ddp3_bios.u37 doit être trouvé (dans le zip parent ddp3.zip)
        assert!(chain.contains("ddp3_bios.u37", 0));

        // ddb10_10_8_434f.u45 (2 Mio) dans le zip fusionné ddp3.zip
        let crc = pgm_common::crc32_bytes(&[0; 1]); // CRC inconnu, on teste par nom
        assert!(chain.contains("ddb10_10_8_434f.u45", crc));

        // Le fichier ddp3blk_defaults.nv de CRC 0xC2282720 doit être celui de ddpdojblk/
        let nv_crc = 0xC2282720;
        assert!(chain.contains("ddp3blk_defaults.nv", nv_crc));
    }
}
