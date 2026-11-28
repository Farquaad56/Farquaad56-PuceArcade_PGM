//! pgm-prot — protections : simulation IGS027A Cave (P4), ASIC3, IGS025/012/022, simulations type 1 (P6).
#![forbid(unsafe_code)]

pub mod asic3;
/// Ancien module (P4) : la simulation Cave est désormais `type1_sim::Type1Sim` (Handler::Ddp3).
pub mod cave {
    pub use crate::type1_sim::CaveSim;
}
pub mod igs022;
pub mod igs025;
pub mod igs025_drgw2;
pub mod killbld;
pub mod type1_sim;

/// Protection chip abstraction. The bus queries the protection BEFORE the base card
/// for address ranges it declares.
#[derive(Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Protection {
    None,
    CaveSim(cave::CaveSim),
    Asic3(asic3::Asic3),
    /// Dragon World II : IGS025 en 0xD80000-0xD80003 (IGS012 non émulé, comme MAME).
    Drgw2(igs025::Igs025),
    /// The Killing Blade / Dragon World 3 : IGS025 + IGS022 (RAM partagée du bus).
    Killbld(killbld::Killbld),
}

impl Protection {
    /// Create a protection instance based on the game's init string (legacy).
    pub fn for_init(init: &str) -> Protection {
        Self::for_game(init, "")
    }

    /// Create a protection instance based on the game's init and input strings.
    /// The input string determines region settings for games that use them.
    pub fn for_game(init: &str, input: &str) -> Protection {
        match init {
            "init_ddp3" => Protection::CaveSim(cave::CaveSim::new(0x500000)),
            "init_espgal" | "init_ket" => Protection::CaveSim(cave::CaveSim::new(0x400000)),
            "init_orlegend" => {
                // Region from input ports: orlegend=0 (World), orlegendt=4 (Taiwan), orlegendk=2 (Korea)
                let region = match input {
                    "orlegendt" => 4,
                    "orlegendk" => 2,
                    _ => 0, // orlegend default: World
                };
                Protection::Asic3(asic3::Asic3::new(region))
            }
            _ => {
                if let Some(chip) = igs025_drgw2::drgw2_igs025(init) {
                    Protection::Drgw2(chip)
                } else if let Some(k) = killbld::Killbld::for_init(init, input) {
                    Protection::Killbld(k)
                } else if let Some(sim) = type1_sim::Type1Sim::for_init(init, input) {
                    Protection::CaveSim(sim)
                } else {
                    Protection::None
                }
            }
        }
    }

    /// Read from the protection chip at the given address.
    /// Returns Some(value) if the address is within the protection's range, None otherwise.
    pub fn read(&mut self, addr: u32) -> Option<u16> {
        match self {
            Protection::None => None,
            Protection::Killbld(k) => k.read(addr),
            Protection::CaveSim(sim) => {
                let base = sim.base;
                if addr >= base && addr <= base + 5 {
                    let offset = (addr - base) >> 1;
                    Some(sim.read(offset))
                } else if sim.protram != type1_sim::ProtRam::None
                    && (0x4F0000..=0x4F003F).contains(&addr)
                {
                    Some(sim.protram_r((addr - 0x4F0000) >> 1))
                } else {
                    None
                }
            }
            Protection::Asic3(asic) => {
                // ASIC3 uses read16smo: same value regardless of offset within range
                if (0xC04000..=0xC0400F).contains(&addr) {
                    Some(asic.read())
                } else {
                    None
                }
            }
            Protection::Drgw2(chip) => {
                // read16sm killbld_igs025_prot_r, 0xD80000-0xD80003 (offset en mots)
                if (0xD80000..=0xD80003).contains(&addr) {
                    let offset = ((addr - 0xD80000) >> 1) as u8;
                    Some(chip.killbld_igs025_prot_r(offset))
                } else {
                    None
                }
            }
        }
    }

    /// Write to the protection chip at the given address.
    /// Returns true if the address is within the protection's range, false otherwise.
    /// uds/lds are ignored (MAME uses 16sm handlers).
    pub fn write(&mut self, addr: u32, data: u16, uds: bool, lds: bool) -> bool {
        self.write_ext(addr, data, uds, lds, &mut [], &[])
    }

    /// Écriture avec la RAM partagée du bus et la ROM de protection (igs022) ; seule Killbld s'en sert.
    pub fn write_ext(
        &mut self,
        addr: u32,
        data: u16,
        _uds: bool,
        _lds: bool,
        shared: &mut [u16],
        rom: &[u8],
    ) -> bool {
        match self {
            Protection::None => false,
            Protection::Killbld(k) => k.write(addr, data, shared, rom),
            Protection::CaveSim(sim) => {
                let base = sim.base;
                if addr >= base && addr <= base + 5 {
                    let offset = (addr - base) >> 1;
                    sim.write(offset, data);
                    true
                } else {
                    false
                }
            }
            Protection::Asic3(asic) => {
                if (0xC04000..=0xC0400F).contains(&addr) {
                    // write16sm : offset en mots (0..7) ; seul offset 0 sélectionne le registre
                    let offset = ((addr - 0xC04000) >> 1) as u8;
                    asic.write(offset, data);
                    true
                } else {
                    false
                }
            }
            Protection::Drgw2(chip) => {
                if (0xD80000..=0xD80003).contains(&addr) {
                    let offset = ((addr - 0xD80000) >> 1) as u8;
                    chip.drgw2_d80000_protection_w(offset, data);
                    true
                } else {
                    false
                }
            }
        }
    }

    /// Reset the protection chip state.
    pub fn reset(&mut self) {
        self.reset_ext(&mut [], &[]);
    }

    /// Reset avec la RAM partagée et la ROM de protection (IGS022 : remplissage 0xA55A + DMA automatique).
    pub fn reset_ext(&mut self, shared: &mut [u16], rom: &[u8]) {
        match self {
            Protection::None => {}
            Protection::Killbld(k) => k.reset(shared, rom),
            Protection::CaveSim(sim) => sim.reset(),
            Protection::Asic3(asic) => asic.reset(),
            Protection::Drgw2(chip) => chip.reset(),
        }
    }

    /// Rétablit les références vers les tables statiques (non sauvegardées) après un savestate.
    pub fn relink(&mut self) {
        match self {
            Protection::Drgw2(chip) => {
                chip.kb_source_data = Some(&igs025_drgw2::DRGW2_SOURCE_DATA[..])
            }
            Protection::Killbld(k) => k.relink(),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_for_init_ddp3() {
        let prot = Protection::for_init("init_ddp3");
        match prot {
            Protection::CaveSim(sim) => assert_eq!(sim.base, 0x500000),
            _ => panic!("expected CaveSim"),
        }
    }

    #[test]
    fn test_for_init_espgal() {
        let prot = Protection::for_init("init_espgal");
        match prot {
            Protection::CaveSim(sim) => assert_eq!(sim.base, 0x400000),
            _ => panic!("expected CaveSim"),
        }
    }

    #[test]
    fn test_for_init_ket() {
        let prot = Protection::for_init("init_ket");
        match prot {
            Protection::CaveSim(sim) => assert_eq!(sim.base, 0x400000),
            _ => panic!("expected CaveSim"),
        }
    }

    #[test]
    fn test_for_init_unknown() {
        let prot = Protection::for_init("init_pgm");
        match prot {
            Protection::None => {}
            _ => panic!("expected None"),
        }
    }

    #[test]
    fn test_read_espgal_range() {
        let mut prot = Protection::for_init("init_espgal");

        // read(0x400000) -> Some (offset 0)
        assert!(prot.read(0x400000).is_some());
        // read(0x400002) -> Some (offset 1)
        assert!(prot.read(0x400002).is_some());
        // read(0x400004) -> Some (offset 2)
        assert!(prot.read(0x400004).is_some());

        // read(0x400006) -> None (out of range)
        assert!(prot.read(0x400006).is_none());
        // read(0x500000) -> None (wrong base)
        assert!(prot.read(0x500000).is_none());
    }

    #[test]
    fn test_read_ddp3_range() {
        let mut prot = Protection::for_init("init_ddp3");

        // read(0x500002) -> Some (offset 1)
        assert!(prot.read(0x500002).is_some());
    }

    #[test]
    fn test_write_espgal_range() {
        let mut prot = Protection::for_init("init_espgal");

        // write(0x400002, ..) -> true (offset 1)
        assert!(prot.write(0x400002, 0xFF99, false, false));
        // write(0x3FFFFE, ..) -> false (out of range)
        assert!(!prot.write(0x3FFFFE, 0x1234, false, false));
    }

    #[test]
    fn test_reset() {
        let mut prot = Protection::for_init("init_espgal");

        // Write something to change state
        prot.write(0x400000, 0x1234, false, false);
        prot.write(0x400002, 0xFF99, false, false);

        // Reset should clear the state
        prot.reset();

        match prot {
            Protection::CaveSim(ref sim) => {
                assert_eq!(sim.value0, 0);
                assert_eq!(sim.valueresponse, 0);
            }
            _ => panic!("expected CaveSim"),
        }
    }

    #[test]
    fn test_none_read_write() {
        let mut prot = Protection::None;
        assert!(prot.read(0x400000).is_none());
        assert!(!prot.write(0x400000, 0x1234, false, false));
    }

    #[test]
    fn test_asic3_initial_read() {
        // Machine neuve : lecture en 0xC04000 avant toute écriture = 0 (reg=0, latch[0]=0, region=0)
        let mut prot = Protection::for_game("init_orlegend", "orlegend");
        assert_eq!(prot.read(0xC04000), Some(0));
    }

    #[test]
    fn test_asic3_for_game_range() {
        let mut prot = Protection::for_game("init_orlegend", "orlegend");
        // read(0xC04000) -> Some (within range)
        assert!(prot.read(0xC04000).is_some());
        // read(0xC04010) -> None (out of range, past 0xC0400F)
        assert!(prot.read(0xC04010).is_none());
        // write(0xC0400E, ..) -> true (within range)
        assert!(prot.write(0xC0400E, 0x1234, false, false));
    }

    #[test]
    fn test_asic3_for_game_region() {
        // Different input strings should create different region settings
        let prot_world = Protection::for_game("init_orlegend", "orlegend");
        let prot_taiwan = Protection::for_game("init_orlegend", "orlegendt");
        let prot_korea = Protection::for_game("init_orlegend", "orlegendk");

        // All should be Asic3 variants
        match &prot_world {
            Protection::Asic3(_) => {}
            _ => panic!("expected Asic3"),
        }
        match &prot_taiwan {
            Protection::Asic3(_) => {}
            _ => panic!("expected Asic3"),
        }
        match &prot_korea {
            Protection::Asic3(_) => {}
            _ => panic!("expected Asic3"),
        }
    }

    #[test]
    fn test_asic3_determinism() {
        // Déterminisme : 1000 écritures pseudo-aléatoires (xorshift) aux décalages 0 et 2
        // -> même suite de lectures sur deux instances.
        let mut prot1 = Protection::for_game("init_orlegend", "orlegend");
        let mut prot2 = Protection::for_game("init_orlegend", "orlegend");

        // Simple xorshift PRNG for test data
        let mut state: u32 = 0x12345678;
        fn xorshift(state: &mut u32) -> u32 {
            *state ^= *state << 13;
            *state ^= *state >> 17;
            *state ^= *state << 5;
            *state
        }

        for _ in 0..1000 {
            let data = xorshift(&mut state) as u16;
            // Write to offset 0 (reg selector) and offset 2 (data)
            prot1.write(0xC04000, data, false, false);
            prot1.write(0xC04004, data.wrapping_add(1), false, false);

            prot2.write(0xC04000, data, false, false);
            prot2.write(0xC04004, data.wrapping_add(1), false, false);

            // Reads should be identical
            let r1 = prot1.read(0xC04000);
            let r2 = prot2.read(0xC04000);
            assert_eq!(r1, r2);
        }
    }

    #[test]
    fn test_drgw2_for_game_range() {
        let mut prot = Protection::for_game("init_drgw2", "pgm");
        match &prot {
            Protection::Drgw2(c) => {
                assert_eq!(c.kb_region, 6);
                assert_eq!(c.kb_game_id, 0x06060606);
            }
            _ => panic!("expected Drgw2"),
        }
        assert!(prot.read(0xD80000).is_some());
        assert!(prot.read(0xD80002).is_some());
        assert!(prot.read(0xD80004).is_none());
        assert!(prot.write(0xD80002, 0, false, false));
        assert!(!prot.write(0xD80004, 0, false, false));
        // kb_ptr = 1 puis cmd 5 : 0x3f00 | game_id[0]
        prot.write(0xD80000, 0x20, false, false);
        prot.write(0xD80002, 0x00, false, false);
        prot.write(0xD80000, 0x05, false, false);
        assert_eq!(prot.read(0xD80002), Some(0x3f06));
        assert_eq!(prot.read(0xD80000), Some(0));
    }

    #[test]
    fn test_type1_sim_for_game() {
        let mut kov = Protection::for_game("init_kov", "sango");
        match &kov {
            Protection::CaveSim(s) => {
                assert_eq!(s.handler, type1_sim::Handler::Kov);
                assert_eq!(s.region, 5);
            }
            _ => panic!("expected Type1Sim"),
        }
        assert!(kov.read(0x500004).is_some());
        assert!(kov.read(0x500006).is_none());
        assert_eq!(kov.read(0x4F0008), Some(0)); // simregion avant 0x99
                                                 // commande 0x99 (reset), clé initiale 0 : w0 = 0, w1 = 0x0099
        kov.write(0x500000, 0, false, false);
        kov.write(0x500002, 0x0099, false, false);
        assert_eq!(kov.read(0x4F0008), Some(5));
        assert!(kov.read(0x4F0040).is_none());
        match Protection::for_game("init_pstar", "pstar") {
            Protection::CaveSim(s) => {
                assert_eq!((s.handler, s.region), (type1_sim::Handler::Pstars, 5))
            }
            _ => panic!(),
        }
        match Protection::for_game("init_py2k2", "py2k2") {
            Protection::CaveSim(s) => {
                assert_eq!((s.handler, s.region), (type1_sim::Handler::Py2k2, 3))
            }
            _ => panic!(),
        }
        match Protection::for_game("init_ket", "") {
            Protection::CaveSim(s) => assert_eq!(
                (s.handler, s.protram),
                (type1_sim::Handler::Ddp3, type1_sim::ProtRam::None)
            ),
            _ => panic!(),
        }
    }
}
