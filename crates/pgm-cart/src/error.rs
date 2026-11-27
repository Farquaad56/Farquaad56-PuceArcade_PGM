//! Erreurs de chargement et configuration des cartouches PGM.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CartError {
    Io(String),
    Config(String),
    MissingFile {
        game: String,
        file: String,
    },
    BadSize {
        file: String,
        expected: u32,
        actual: u32,
    },
    BadCrc {
        file: String,
        expected: u32,
        actual: u32,
    },
    UnknownGame(String),
    UnsupportedMachine(String),
    OutOfRegion {
        region: String,
        offset: u32,
        size: u32,
    },
}

impl std::fmt::Display for CartError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CartError::Io(msg) => write!(f, "erreur E/S : {}", msg),
            CartError::Config(msg) => write!(f, "configuration invalide : {}", msg),
            CartError::MissingFile { game, file } => {
                write!(f, "fichier manquant pour {} : {}", game, file)
            }
            CartError::BadSize {
                file,
                expected,
                actual,
            } => {
                write!(
                    f,
                    "taille incorrecte pour {} : attendu {} octets, obtenu {}",
                    file, expected, actual
                )
            }
            CartError::BadCrc {
                file,
                expected,
                actual,
            } => {
                write!(
                    f,
                    "CRC incorrect pour {} : attendu {:08X}, obtenu {:08X}",
                    file, expected, actual
                )
            }
            CartError::UnknownGame(name) => write!(f, "jeu inconnu : {}", name),
            CartError::UnsupportedMachine(name) => {
                write!(f, "machine non supportée : {}", name)
            }
            CartError::OutOfRegion {
                region,
                offset,
                size,
            } => {
                write!(
                    f,
                    "déplacement hors de la région {} (offset {:X}, taille {})",
                    region, offset, size
                )
            }
        }
    }
}

impl std::error::Error for CartError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_io() {
        let err = CartError::Io("lecture échouée".to_string());
        assert_eq!(format!("{}", err), "erreur E/S : lecture échouée");
    }

    #[test]
    fn display_config() {
        let err = CartError::Config("clé manquante".to_string());
        assert_eq!(format!("{}", err), "configuration invalide : clé manquante");
    }

    #[test]
    fn display_missing_file() {
        let err = CartError::MissingFile {
            game: "espgal".to_string(),
            file: "espgal.zip".to_string(),
        };
        assert_eq!(
            format!("{}", err),
            "fichier manquant pour espgal : espgal.zip"
        );
    }

    #[test]
    fn display_bad_size() {
        let err = CartError::BadSize {
            file: "rom.bin".to_string(),
            expected: 1024,
            actual: 512,
        };
        assert_eq!(
            format!("{}", err),
            "taille incorrecte pour rom.bin : attendu 1024 octets, obtenu 512"
        );
    }

    #[test]
    fn display_bad_crc() {
        let err = CartError::BadCrc {
            file: "rom.bin".to_string(),
            expected: 0xDEADBEEF,
            actual: 0xCAFEBABE,
        };
        assert_eq!(
            format!("{}", err),
            "CRC incorrect pour rom.bin : attendu DEADBEEF, obtenu CAFEBABE"
        );
    }

    #[test]
    fn display_unknown_game() {
        let err = CartError::UnknownGame("foo".to_string());
        assert_eq!(format!("{}", err), "jeu inconnu : foo");
    }

    #[test]
    fn display_unsupported_machine() {
        let err = CartError::UnsupportedMachine("bar".to_string());
        assert_eq!(format!("{}", err), "machine non supportée : bar");
    }

    #[test]
    fn display_out_of_region() {
        let err = CartError::OutOfRegion {
            region: "rom".to_string(),
            offset: 0x100,
            size: 64,
        };
        assert_eq!(
            format!("{}", err),
            "déplacement hors de la région rom (offset 100, taille 64)"
        );
    }

    #[test]
    fn error_trait() {
        let err = CartError::Io("test".to_string());
        let _dyn: &dyn std::error::Error = &err;
    }
}
