//! Types pour les définitions de romsets PGM (générées par tools/extract_romsets.py).
//! spec: docs/spec/04 §Table générée

use crate::romsets_data;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Load {
    Byte,
    Byte16,
    Word16Swap,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    Load {
        kind: Load,
        file: &'static str,
        offset: u32,
        size: u32,
        crc: u32,
        bios: u8,
    },
    Continue {
        offset: u32,
        size: u32,
    },
    Ignore {
        size: u32,
    },
    NoDump {
        file: &'static str,
    },
}

#[derive(Debug)]
pub struct RegionDef {
    pub name: &'static str,
    pub size: u32,
    pub fill: u8,
    pub ops: &'static [Op],
}

#[derive(Debug)]
pub struct RomSetDef {
    pub name: &'static str,
    pub regions: &'static [RegionDef],
}

#[derive(Debug)]
pub struct GameInfo {
    pub name: &'static str,
    pub parent: &'static str,
    pub machine: &'static str,
    pub input: &'static str,
    pub init: &'static str,
    pub rotation: u16, // 0 ou 270 (ROTxx de MAME)
    pub maker: &'static str,
    pub title: &'static str,
    pub not_working: bool,
    pub romset: &'static RomSetDef,
}

/// Recherche exacte d'un jeu par nom dans la table générée.
pub fn find_game(name: &str) -> Option<&'static GameInfo> {
    romsets_data::GAMES.iter().find(|g| g.name == name)
}

/// Chaîne de parents : [info, parent, grand-parent…] (arrêt si parent vide ou introuvable).
pub fn parent_chain(info: &'static GameInfo) -> Vec<&'static GameInfo> {
    let mut chain = vec![info];
    let mut current = info;
    loop {
        if current.parent.is_empty() {
            break;
        }
        match find_game(current.parent) {
            Some(parent_info) => {
                chain.push(parent_info);
                current = parent_info;
            }
            None => break,
        }
    }
    chain
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn games_count() {
        assert_eq!(romsets_data::GAMES.len(), 150);
    }

    #[test]
    fn find_espgal() {
        let info = find_game("espgal").expect("espgal should exist");
        assert_eq!(info.parent, "");
        assert_eq!(info.machine, "pgm_arm_type1_cave");
        assert_eq!(info.init, "init_espgal");
        assert_eq!(info.rotation, 270);
    }

    #[test]
    fn find_ddpdojblk_parent() {
        let info = find_game("ddpdojblk").expect("ddpdojblk should exist");
        assert_eq!(info.parent, "ddp3");
    }

    #[test]
    fn find_orlegend_parent() {
        let info = find_game("orlegend").expect("orlegend should exist");
        assert_eq!(info.parent, "pgm");
    }

    #[test]
    fn find_unknown() {
        assert!(find_game("zzz").is_none());
    }

    #[test]
    fn parent_chain_ddpdojblk() {
        let info = find_game("ddpdojblk").expect("ddpdojblk should exist");
        let chain = parent_chain(info);
        assert_eq!(chain.len(), 2);
        assert_eq!(chain[0].name, "ddpdojblk");
        assert_eq!(chain[1].name, "ddp3");
    }

    #[test]
    fn parent_chain_orlegend() {
        let info = find_game("orlegend").expect("orlegend should exist");
        let chain = parent_chain(info);
        assert_eq!(chain.len(), 2);
        assert_eq!(chain[0].name, "orlegend");
        assert_eq!(chain[1].name, "pgm");
    }

    #[test]
    fn espgal_regions() {
        let info = find_game("espgal").expect("espgal should exist");
        let regions = &info.romset.regions;
        assert_eq!(regions.len(), 6);
        assert_eq!(regions[0].name, "maincpu");
        assert_eq!(regions[0].size, 0x600000);
        assert_eq!(regions[1].name, "prot");
        // prot is NoDump
        assert!(!regions[1].ops.is_empty());
        if let Op::NoDump { .. } = regions[1].ops[0] {
            // OK
        } else {
            panic!("expected NoDump for prot region");
        }
        assert_eq!(regions[2].name, "igs023");
        assert_eq!(regions[2].size, 0xa00000);
        assert_eq!(regions[3].name, "sprcol");
        assert_eq!(regions[3].size, 0x1000000);
        assert_eq!(regions[4].name, "sprmask");
        assert_eq!(regions[4].size, 0x800000);
        assert_eq!(regions[5].name, "ics");
        assert_eq!(regions[5].size, 0x800000);
    }
}
