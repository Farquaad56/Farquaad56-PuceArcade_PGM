//! Configuration locale (pgm.toml).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::error::CartError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RtcDate {
    pub year: u16,
    pub month: u8,
    pub day: u8,
    pub hour: u8,
    pub min: u8,
    pub sec: u8,
}

impl Default for RtcDate {
    fn default() -> Self {
        RtcDate {
            year: 2000,
            month: 1,
            day: 1,
            hour: 0,
            min: 0,
            sec: 0,
        }
    }
}

impl RtcDate {
    /// Parse "AAAA-MM-JJ hh:mm:ss" exactement.
    pub fn parse(s: &str) -> Result<RtcDate, CartError> {
        let parts: Vec<&str> = s.split_whitespace().collect();
        if parts.len() != 2 {
            return Err(CartError::Config(format!("format RTC invalide : {}", s)));
        }

        // Date part
        let date_parts: Vec<&str> = parts[0].split('-').collect();
        if date_parts.len() != 3 {
            return Err(CartError::Config(format!(
                "format date invalide : {}",
                parts[0]
            )));
        }

        let year: u16 = date_parts[0]
            .parse()
            .map_err(|_| CartError::Config(format!("année invalide : {}", date_parts[0])))?;
        let month: u8 = date_parts[1]
            .parse()
            .map_err(|_| CartError::Config(format!("mois invalide : {}", date_parts[1])))?;
        let day: u8 = date_parts[2]
            .parse()
            .map_err(|_| CartError::Config(format!("jour invalide : {}", date_parts[2])))?;

        // Time part
        let time_parts: Vec<&str> = parts[1].split(':').collect();
        if time_parts.len() != 3 {
            return Err(CartError::Config(format!(
                "format heure invalide : {}",
                parts[1]
            )));
        }

        let hour: u8 = time_parts[0]
            .parse()
            .map_err(|_| CartError::Config(format!("heure invalide : {}", time_parts[0])))?;
        let min: u8 = time_parts[1]
            .parse()
            .map_err(|_| CartError::Config(format!("minute invalide : {}", time_parts[1])))?;
        let sec: u8 = time_parts[2]
            .parse()
            .map_err(|_| CartError::Config(format!("seconde invalide : {}", time_parts[2])))?;

        // Bounds checking
        if !(1..=12).contains(&month) {
            return Err(CartError::Config(format!(
                "mois hors plage (1-12) : {}",
                month
            )));
        }
        if !(1..=31).contains(&day) {
            return Err(CartError::Config(format!(
                "jour hors plage (1-31) : {}",
                day
            )));
        }
        if hour >= 24 {
            return Err(CartError::Config(format!(
                "heure hors plage (0-23) : {}",
                hour
            )));
        }
        if min >= 60 {
            return Err(CartError::Config(format!(
                "minute hors plage (0-59) : {}",
                min
            )));
        }
        if sec >= 60 {
            return Err(CartError::Config(format!(
                "seconde hors plage (0-59) : {}",
                sec
            )));
        }

        Ok(RtcDate {
            year,
            month,
            day,
            hour,
            min,
            sec,
        })
    }
}

#[derive(Clone, Debug)]
pub struct Config {
    pub roms_dir: PathBuf,
    pub saves_dir: PathBuf,
    pub mame: Option<PathBuf>,
    pub game: String,
    pub bios: u8,
    pub allow_bad_crc: bool,
    pub rtc: RtcDate,
    pub dips: BTreeMap<String, u8>,
}

impl Config {
    /// Parse un fichier de configuration TOML.
    pub fn parse(text: &str) -> Result<Config, CartError> {
        let table: toml::Table = text
            .parse()
            .map_err(|e: toml::de::Error| CartError::Config(e.to_string()))?;

        // [paths] — obligatoire
        let paths_table = table
            .get("paths")
            .and_then(|v| v.as_table())
            .ok_or_else(|| CartError::Config("[paths] manquant ou invalide".to_string()))?;

        let roms_dir = paths_table
            .get("roms_dir")
            .and_then(|v| v.as_str())
            .map(PathBuf::from)
            .ok_or_else(|| CartError::Config("paths.roms_dir manquant ou invalide".to_string()))?;

        let saves_dir = paths_table
            .get("saves_dir")
            .and_then(|v| v.as_str())
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("saves"));

        let mame = paths_table
            .get("mame")
            .and_then(|v| v.as_str())
            .map(PathBuf::from);

        // [system] — optionnel
        let system_table = table.get("system").and_then(|v| v.as_table());

        let game = system_table
            .and_then(|t| t.get("game"))
            .and_then(|v| v.as_str())
            .map(String::from)
            .unwrap_or_else(|| "espgal".to_string());

        let bios = system_table
            .and_then(|t| t.get("bios"))
            .and_then(|v| v.as_integer())
            .unwrap_or(0);
        if !(0..=1).contains(&bios) {
            return Err(CartError::Config(format!(
                "bios hors plage (0 ou 1) : {}",
                bios
            )));
        }

        let allow_bad_crc = system_table
            .and_then(|t| t.get("allow_bad_crc"))
            .and_then(|v| v.as_bool())
            .unwrap_or(false);

        let rtc_str = system_table
            .and_then(|t| t.get("rtc"))
            .and_then(|v| v.as_str());
        let rtc = match rtc_str {
            Some(s) => RtcDate::parse(s)?,
            None => RtcDate::default(),
        };

        // [dips] — optionnel
        let dips = Self::parse_dips(&table)?;

        Ok(Config {
            roms_dir,
            saves_dir,
            mame,
            game,
            bios: bios as u8,
            allow_bad_crc,
            rtc,
            dips,
        })
    }

    /// Charger la configuration depuis un fichier.
    pub fn load(path: &Path) -> Result<Config, CartError> {
        let text = std::fs::read_to_string(path).map_err(|e| CartError::Io(e.to_string()))?;
        let mut cfg = Self::parse(&text)?;
        // Chemins relatifs : relatifs au dossier de pgm.toml (et non au dossier courant, qui vaut
        // crates/<crate> pendant `cargo test`).
        if let Some(base) = path.parent() {
            if cfg.roms_dir.is_relative() {
                cfg.roms_dir = base.join(&cfg.roms_dir);
            }
            if cfg.saves_dir.is_relative() {
                cfg.saves_dir = base.join(&cfg.saves_dir);
            }
            if let Some(m) = cfg.mame.as_mut() {
                if m.is_relative() {
                    *m = base.join(&*m);
                }
            }
        }
        Ok(cfg)
    }

    fn parse_dips(table: &toml::Table) -> Result<BTreeMap<String, u8>, CartError> {
        let mut dips = BTreeMap::new();

        if let Some(dips_table) = table.get("dips").and_then(|v| v.as_table()) {
            for (game_name, value) in dips_table {
                let dip_value = value
                    .as_integer()
                    .ok_or_else(|| CartError::Config(format!("dips.{} invalide", game_name)))?;

                if !(0..=255).contains(&dip_value) {
                    return Err(CartError::Config(format!(
                        "dips.{} hors plage (0-255) : {}",
                        game_name, dip_value
                    )));
                }

                dips.insert(game_name.clone(), dip_value as u8);
            }
        }

        Ok(dips)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rtc_parse_valid() {
        let date = RtcDate::parse("2026-11-27 13:45:59").expect("date valide");
        assert_eq!(date.year, 2026);
        assert_eq!(date.month, 11);
        assert_eq!(date.day, 27);
        assert_eq!(date.hour, 13);
        assert_eq!(date.min, 45);
        assert_eq!(date.sec, 59);
    }

    #[test]
    fn rtc_parse_invalid_month() {
        let result = RtcDate::parse("2026-13-01 00:00:00");
        assert!(matches!(result, Err(CartError::Config(_))));
    }

    #[test]
    fn rtc_parse_invalid_hour() {
        let result = RtcDate::parse("2026-11-27 24:00:00");
        assert!(matches!(result, Err(CartError::Config(_))));
    }

    #[test]
    fn rtc_parse_missing_time() {
        let result = RtcDate::parse("2026-11-27");
        assert!(matches!(result, Err(CartError::Config(_))));
    }

    #[test]
    fn rtc_default() {
        let date = RtcDate::default();
        assert_eq!(date.year, 2000);
        assert_eq!(date.month, 1);
        assert_eq!(date.day, 1);
        assert_eq!(date.hour, 0);
        assert_eq!(date.min, 0);
        assert_eq!(date.sec, 0);
    }

    #[test]
    fn parse_minimal_config() {
        let text = "[paths]\nroms_dir = \"roms\"";
        let config = Config::parse(text).expect("config minimale valide");
        assert_eq!(config.roms_dir, PathBuf::from("roms"));
        assert_eq!(config.saves_dir, PathBuf::from("saves"));
        assert_eq!(config.game, "espgal");
        assert_eq!(config.bios, 0);
        assert!(!config.allow_bad_crc);
        assert_eq!(config.rtc.year, 2000);
        assert!(config.dips.is_empty());
    }

    #[test]
    fn parse_full_config() {
        let text = r#"[paths]
roms_dir = "H:/__Emulator__/PuceArcade_PGM/roms"
saves_dir = "saves"
mame = "X:/Mame_0287/mame.exe"

[system]
game = "espgal"
bios = 0
allow_bad_crc = false
rtc = "2000-01-01 00:00:00"

[dips]
espgal = 0xFE"#;
        let config = Config::parse(text).expect("config complète valide");
        assert_eq!(
            config.roms_dir,
            PathBuf::from("H:/__Emulator__/PuceArcade_PGM/roms")
        );
        assert_eq!(config.saves_dir, PathBuf::from("saves"));
        assert_eq!(config.mame, Some(PathBuf::from("X:/Mame_0287/mame.exe")));
        assert_eq!(config.game, "espgal");
        assert_eq!(config.bios, 0);
        assert!(!config.allow_bad_crc);
        assert_eq!(config.rtc.year, 2000);
        assert_eq!(config.dips.get("espgal"), Some(&0xFE));
    }

    #[test]
    fn parse_invalid_bios() {
        let text = "[paths]\nroms_dir = \"roms\"\n\n[system]\nbios = 2";
        let result = Config::parse(text);
        assert!(matches!(result, Err(CartError::Config(_))));
    }

    #[test]
    fn parse_missing_roms_dir() {
        let text = "[paths]\nsaves_dir = \"saves\"";
        let result = Config::parse(text);
        assert!(matches!(result, Err(CartError::Config(_))));
    }

    #[test]
    fn parse_invalid_toml() {
        let text = "not valid toml at all";
        let result = Config::parse(text);
        assert!(matches!(result, Err(CartError::Config(_))));
    }

    #[test]
    fn load_from_file() {
        use tempfile::NamedTempFile;

        let text = "[paths]\nroms_dir = \"roms\"";
        let file = NamedTempFile::new().expect("tempfile");
        std::fs::write(&file, text).expect("write to tempfile");

        let config = Config::load(file.path()).expect("load from file");
        // Chemins relatifs résolus depuis le dossier du fichier de configuration.
        let base = file.path().parent().expect("parent");
        assert_eq!(config.roms_dir, base.join("roms"));
        assert_eq!(config.saves_dir, base.join("saves"));
    }
}
