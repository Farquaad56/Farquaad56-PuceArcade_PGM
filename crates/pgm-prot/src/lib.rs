//! pgm-prot — protections : simulation IGS027A Cave (P4), ASIC3, IGS025/012/022, simulations type 1 (P6).
#![forbid(unsafe_code)]

pub mod cave;

/// Protection chip abstraction. The bus queries the protection BEFORE the base card
/// for address ranges it declares.
#[derive(Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Protection {
    None,
    CaveSim(cave::CaveSim),
}

impl Protection {
    /// Create a protection instance based on the game's init string.
    pub fn for_init(init: &str) -> Protection {
        match init {
            "init_ddp3" => Protection::CaveSim(cave::CaveSim::new(0x500000)),
            "init_espgal" | "init_ket" => Protection::CaveSim(cave::CaveSim::new(0x400000)),
            _ => Protection::None,
        }
    }

    /// Read from the protection chip at the given address.
    /// Returns Some(value) if the address is within the protection's range, None otherwise.
    pub fn read(&mut self, addr: u32) -> Option<u16> {
        match self {
            Protection::None => None,
            Protection::CaveSim(sim) => {
                let base = sim.base;
                if addr >= base && addr <= base + 5 {
                    let offset = (addr - base) >> 1;
                    Some(sim.read(offset))
                } else {
                    None
                }
            }
        }
    }

    /// Write to the protection chip at the given address.
    /// Returns true if the address is within the protection's range, false otherwise.
    /// uds/lds are ignored (MAME uses 16sm handlers).
    pub fn write(&mut self, addr: u32, data: u16, _uds: bool, _lds: bool) -> bool {
        match self {
            Protection::None => false,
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
        }
    }

    /// Reset the protection chip state.
    pub fn reset(&mut self) {
        match self {
            Protection::None => {}
            Protection::CaveSim(sim) => sim.reset(),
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
}
