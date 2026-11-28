//! Machine configuration table for PGM hardware variants.
//! Maps machine names to their memory map parameters (rom_end, nop_range, shared_ram).

use pgm_bus::map68k::MapKind;
use pgm_cart::romset::GameInfo;

/// Bus configuration for a specific machine type.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct MachineConfig {
    pub map_kind: MapKind,
    /// Last visible ROM byte address (inclusive).
    pub rom_end: u32,
    /// NOP range (read returns 0, writes ignored): Some((start, end)).
    pub nop_range: Option<(u32, u32)>,
    /// Shared RAM for protection chip: Some((base, word_count)).
    pub shared_ram: Option<(u32, usize)>,
}

/// Returns the bus configuration for a given game's machine type.
///
/// Returns None if the machine type is not supported yet.
pub fn machine_config(info: &GameInfo) -> Option<MachineConfig> {
    match info.machine {
        "pgm_arm_type1_cave" => Some(MachineConfig {
            map_kind: MapKind::Cave,
            rom_end: 0x3FFFFF,
            nop_range: None,
            shared_ram: None,
        }),
        "pgm" | "pgm_asic3" => Some(MachineConfig {
            map_kind: MapKind::Pgm,
            rom_end: 0x3FFFFF,
            nop_range: None,
            shared_ram: None,
        }),
        "pgm_012_025_drgw2" => Some(MachineConfig {
            map_kind: MapKind::Pgm,
            rom_end: 0x1FFFFF,
            nop_range: Some((0xD00000, 0xD00FFF)),
            shared_ram: None,
        }),
        "pgm_022_025_killbld" | "pgm_022_025_dw3" => Some(MachineConfig {
            map_kind: MapKind::Pgm,
            rom_end: 0x2FFFFF,
            nop_range: None,
            shared_ram: Some((0x300000, 0x2000)),
        }),
        // kov_sim_map : ROM de jeu jusqu'à 0x4EFFFF (protram simulée en 0x4F0000-0x4F003F)
        "pgm_arm_type1_sim" => Some(MachineConfig {
            map_kind: MapKind::Pgm,
            rom_end: 0x4EFFFF,
            nop_range: None,
            shared_ram: None,
        }),
        // Other machines added by subsequent tasks (T602+)
        _ => None,
    }
}

/// Jeu émulable : machine connue et init dont la protection / le déchiffrement sont portés.
/// Exclus : le BIOS seul (« pgm »), les simulations type 1 non portées (oldsplus, pgm3in1, puzzli2).
pub fn is_supported(info: &GameInfo) -> bool {
    machine_config(info).is_some()
        && info.name != "pgm"
        && !matches!(info.init, "init_oldsplus" | "init_pgm3in1" | "init_puzzli2")
}

#[cfg(test)]
mod tests {
    use super::*;
    use pgm_cart::romset::find_game;

    #[test]
    fn machine_config_pgm() {
        let info = find_game("pgm").unwrap();
        let cfg = machine_config(info).expect("pgm should be supported");
        assert_eq!(cfg.map_kind, MapKind::Pgm);
        assert_eq!(cfg.rom_end, 0x3FFFFF);
        assert!(cfg.nop_range.is_none());
        assert!(cfg.shared_ram.is_none());
    }

    #[test]
    fn machine_config_cave() {
        let info = find_game("espgal").unwrap();
        let cfg = machine_config(info).expect("espgal should be supported");
        assert_eq!(cfg.map_kind, MapKind::Cave);
        assert_eq!(cfg.rom_end, 0x3FFFFF);
    }

    #[test]
    fn machine_config_orlegend() {
        let info = find_game("orlegend").unwrap();
        // orlegend uses ASIC3, now supported via pgm_asic3 config (T604)
        let cfg = machine_config(info).expect("orlegend should be supported");
        assert_eq!(cfg.map_kind, MapKind::Pgm);
        assert_eq!(cfg.rom_end, 0x3FFFFF);
    }

    #[test]
    fn drgw2_config() {
        let info = find_game("drgw2").unwrap();
        let cfg = machine_config(info).unwrap();
        assert_eq!(cfg.map_kind, MapKind::Pgm);
        assert_eq!(cfg.rom_end, 0x1FFFFF);
        assert_eq!(cfg.nop_range, Some((0xD00000, 0xD00FFF)));
    }

    #[test]
    fn killbld_dw3_config() {
        for g in ["killbld", "drgw3", "dwex"] {
            let cfg = machine_config(find_game(g).unwrap()).unwrap();
            assert_eq!(cfg.rom_end, 0x2FFFFF, "{g}");
            assert_eq!(cfg.shared_ram, Some((0x300000, 0x2000)), "{g}");
        }
    }

    #[test]
    fn type1_sim_config() {
        for g in ["kov", "kovplus", "puzlstar", "py2k2"] {
            let cfg = machine_config(find_game(g).unwrap()).unwrap();
            assert_eq!((cfg.map_kind, cfg.rom_end), (MapKind::Pgm, 0x4EFFFF), "{g}");
        }
    }

    #[test]
    fn supported_list() {
        for g in [
            "espgal", "ddp3", "ket", "orlegend", "drgw2", "killbld", "drgw3", "kov", "kovplus",
            "puzlstar", "py2k2", "ddpdojp",
        ] {
            assert!(is_supported(find_game(g).unwrap()), "{g}");
        }
        for g in [
            "pgm", "oldsplus", "puzzli2", "pgm3in1", "ddp2", "dmnfrnt", "kov2",
        ] {
            assert!(!is_supported(find_game(g).unwrap()), "{g}");
        }
    }
}
