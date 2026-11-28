//! Commandes JAMMA (actives hautes) -> ports d'entrée PGM (actifs bas).
//! spec: docs/spec/01 §Entrées

use puce_jamma::inputs::{JammaInputs, PlayerControls};

/// Octet d'un joueur dans P1P2/P3P4 : START, UP, DOWN, LEFT, RIGHT, B1-B3.
fn player_byte(p: &PlayerControls) -> u8 {
    let mut byte = 0xFF;
    if p.start {
        byte &= !0x01;
    }
    if p.up {
        byte &= !0x02;
    }
    if p.down {
        byte &= !0x04;
    }
    if p.left {
        byte &= !0x08;
    }
    if p.right {
        byte &= !0x10;
    }
    if p.buttons[0] {
        byte &= !0x20;
    }
    if p.buttons[1] {
        byte &= !0x40;
    }
    if p.buttons[2] {
        byte &= !0x80;
    }
    byte
}

pub fn to_pgm_inputs(j: &JammaInputs, dsw: u16) -> pgm_bus::map68k::PgmInputs {
    let [p1, p2, p3, p4] = j.players;

    // P1P2 : joueur 1 (octet bas), joueur 2 (octet haut)
    let p1p2 = u16::from(player_byte(&p2)) << 8 | u16::from(player_byte(&p1));

    // P3P4 : joueur 3 (octet bas), joueur 4 (octet haut)
    let p3p4 = u16::from(player_byte(&p4)) << 8 | u16::from(player_byte(&p3));

    // Service : coins bits 0-3, test bit 4, service bit 5, bits 6-7 à 1, B4 joueurs bits 8-11, bits 12-15 à 1
    let mut service = 0xFFFF;
    if j.coins[0] {
        service &= !0x01;
    }
    if j.coins[1] {
        service &= !0x02;
    }
    if j.coins[2] {
        service &= !0x04;
    }
    if j.coins[3] {
        service &= !0x08;
    }
    if j.test {
        service &= !0x10;
    }
    if j.service {
        service &= !0x20;
    }
    // bits 6-7 déjà à 1 (TEST34, SERVICE34 inutilisés)
    if p1.buttons[3] {
        service &= !0x100;
    }
    if p2.buttons[3] {
        service &= !0x200;
    }
    if p3.buttons[3] {
        service &= !0x400;
    }
    if p4.buttons[3] {
        service &= !0x800;
    }

    pgm_bus::map68k::PgmInputs {
        p1p2,
        p3p4,
        service,
        dsw,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_input_all_ones() {
        let j = JammaInputs::default();
        let inp = to_pgm_inputs(&j, 0x00FF);
        assert_eq!(inp.p1p2, 0xFFFF);
        assert_eq!(inp.p3p4, 0xFFFF);
        assert_eq!(inp.service, 0xFFFF);
    }

    #[test]
    fn player_buttons() {
        // Joueur 1 START + B1 -> p1p2 = 0xFFDE
        let j = JammaInputs {
            players: [
                PlayerControls {
                    start: true,
                    buttons: [true, false, false, false, false, false],
                    ..Default::default()
                },
                Default::default(),
                Default::default(),
                Default::default(),
            ],
            ..Default::default()
        };
        assert_eq!(to_pgm_inputs(&j, 0).p1p2, 0xFFDE);

        // Joueur 2 HAUT -> p1p2 = 0xFDFF
        let j = JammaInputs {
            players: [
                Default::default(),
                PlayerControls {
                    up: true,
                    ..Default::default()
                },
                Default::default(),
                Default::default(),
            ],
            ..Default::default()
        };
        assert_eq!(to_pgm_inputs(&j, 0).p1p2, 0xFDFF);

        // Joueur 3 DROITE -> p3p4 = 0xFFEF
        let j = JammaInputs {
            players: [
                Default::default(),
                Default::default(),
                PlayerControls {
                    right: true,
                    ..Default::default()
                },
                Default::default(),
            ],
            ..Default::default()
        };
        assert_eq!(to_pgm_inputs(&j, 0).p3p4, 0xFFEF);
    }

    #[test]
    fn service_buttons() {
        // coins[0] -> service = 0xFFFE
        let j = JammaInputs {
            coins: [true, false, false, false],
            ..Default::default()
        };
        assert_eq!(to_pgm_inputs(&j, 0).service, 0xFFFE);

        // test -> 0xFFEF
        let j = JammaInputs {
            test: true,
            ..Default::default()
        };
        assert_eq!(to_pgm_inputs(&j, 0).service, 0xFFEF);

        // service -> 0xFFDF
        let j = JammaInputs {
            service: true,
            ..Default::default()
        };
        assert_eq!(to_pgm_inputs(&j, 0).service, 0xFFDF);

        // joueur 1 buttons[3] -> 0xFEFF (B4_P1 bit 8)
        let j = JammaInputs {
            players: [
                PlayerControls {
                    buttons: [false, false, false, true, false, false],
                    ..Default::default()
                },
                Default::default(),
                Default::default(),
                Default::default(),
            ],
            ..Default::default()
        };
        assert_eq!(to_pgm_inputs(&j, 0).service, 0xFEFF);

        // joueur 4 buttons[3] -> 0xF7FF (B4_P4 bit 11)
        let j = JammaInputs {
            players: [
                Default::default(),
                Default::default(),
                Default::default(),
                PlayerControls {
                    buttons: [false, false, false, true, false, false],
                    ..Default::default()
                },
            ],
            ..Default::default()
        };
        assert_eq!(to_pgm_inputs(&j, 0).service, 0xF7FF);
    }

    #[test]
    fn dsw_copied() {
        let j = JammaInputs::default();
        let inp = to_pgm_inputs(&j, 0x1234);
        assert_eq!(inp.dsw, 0x1234);
    }

    #[test]
    fn ignored_inputs() {
        // tilt, analog, buttons[4..6] ignorés
        let j = JammaInputs {
            tilt: true,
            analog: [123, 0, 0, 0],
            players: [
                PlayerControls {
                    buttons: [false, false, false, false, true, true],
                    ..Default::default()
                },
                Default::default(),
                Default::default(),
                Default::default(),
            ],
            ..Default::default()
        };
        let inp = to_pgm_inputs(&j, 0x00FF);
        assert_eq!(inp.p1p2, 0xFFFF);
        assert_eq!(inp.service, 0xFFFF);
    }
}
