//! Entrées JAMMA PGM (actives basses). spec: docs/spec/01 §Entrées

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PgmInputs {
    pub p1p2: u16,
    pub p3p4: u16,
    pub service: u16,
    pub dsw: u16,
}

impl Default for PgmInputs {
    fn default() -> Self {
        // spec: docs/spec/01 §Entrées — valeurs au repos
        PgmInputs {
            p1p2: 0xFFFF,
            p3p4: 0xFFFF,
            service: 0xFFFF,
            dsw: 0x00FF,
        }
    }
}

/// Bits du pad (joueur 1). Joueur 2 = bits << 8. spec: docs/spec/01 §Entrées
pub mod pad {
    pub const START: u16 = 0x01;
    pub const UP: u16 = 0x02;
    pub const DOWN: u16 = 0x04;
    pub const LEFT: u16 = 0x08;
    pub const RIGHT: u16 = 0x10;
    pub const B1: u16 = 0x20;
    pub const B2: u16 = 0x40;
    pub const B3: u16 = 0x80;
}

/// Bits du service. spec: docs/spec/01 §Entrées
pub mod service {
    pub const COIN1: u16 = 0x01;
    pub const COIN2: u16 = 0x02;
    pub const COIN3: u16 = 0x04;
    pub const COIN4: u16 = 0x08;
    pub const TEST12: u16 = 0x10;
    pub const SERVICE12: u16 = 0x20;
    pub const TEST34: u16 = 0x40;
    pub const SERVICE34: u16 = 0x80;
    pub const B4_P1: u16 = 0x100;
    pub const B4_P2: u16 = 0x200;
    pub const B4_P3: u16 = 0x400;
    pub const B4_P4: u16 = 0x800;
}
