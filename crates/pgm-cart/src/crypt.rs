//! Déchiffrement IGS027A pour les jeux Cave sur PGM (py2k2, ket, espgal).
//! Port 1:1 de ref/mame-pgm/pgmcrypt.cpp (lignes 28-70 macros ; py2k2 l.699-722 ;
//! ket l.744-768 ; espgal l.789-833).
//! license:BSD-3-Clause
//! copyright-holders: David Haywood, ElSemi
//! spec: docs/spec/04 §Déchiffrement IGS027A

use crate::crypt_tables::{ESPGAL_TAB, KET_TAB, KOV_TAB, PSTAR_TAB, PY2K2_TAB};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scheme {
    Py2k2,
    /// pgm_kov_decrypt (pgmcrypt.cpp l.91-114)
    Kov,
    /// pgm_pstar_decrypt (pgmcrypt.cpp l.226-247)
    Pstar,
    Ket,
    Espgal,
    Drgw2,
    Killbld,
    Dw3,
}

/// Détermine le schéma de déchiffrement à partir du nom d'init.
pub fn scheme_for_init(init: &str) -> Option<Scheme> {
    match init {
        "init_ddp3" | "init_py2k2" => Some(Scheme::Py2k2),
        "init_kov" => Some(Scheme::Kov),
        "init_pstar" => Some(Scheme::Pstar),
        "init_ket" => Some(Scheme::Ket),
        "init_espgal" => Some(Scheme::Espgal),
        "init_drgw2" | "init_dw2v100x" | "init_drgw2c" | "init_drgw2c101" | "init_drgw2j"
        | "init_drgw2hk" => Some(Scheme::Drgw2),
        "init_killbld" => Some(Scheme::Killbld),
        "init_drgw3" => Some(Scheme::Dw3),
        _ => None,
    }
}

// Macros de pgmcrypt.cpp traduites en fonctions Rust.
// Chaque fonction renvoie la valeur à XORer (0 ou le bit concerné).

fn crypt1(i: usize) -> u16 {
    if (i & 0x040480) != 0x000080 {
        0x0001
    } else {
        0
    }
}

fn crypt2_alt(i: usize) -> u16 {
    if (i & 0x004008) == 0x004008 {
        0x0002
    } else {
        0
    }
}

fn crypt2_alt3(i: usize) -> u16 {
    if (i & 0x084008) == 0x084008 {
        0x0002
    } else {
        0
    }
}

fn crypt3_alt(i: usize) -> u16 {
    if (i & 0x000030) == 0x000010 && (i & 0x180000) != 0x080000 {
        0x0004
    } else {
        0
    }
}

fn crypt3_alt2(i: usize) -> u16 {
    if (i & 0x000030) == 0x000010 {
        0x0004
    } else {
        0
    }
}

fn crypt3_alt3(i: usize) -> u16 {
    if (i & 0x080030) == 0x000010 {
        0x0004
    } else {
        0
    }
}

fn crypt4(i: usize) -> u16 {
    if (i & 0x000242) != 0x000042 {
        0x0008
    } else {
        0
    }
}

fn crypt4_alt(i: usize) -> u16 {
    if (i & 0x000042) != 0x000042 {
        0x0008
    } else {
        0
    }
}

fn crypt5(i: usize) -> u16 {
    if (i & 0x008100) == 0x008000 {
        0x0010
    } else {
        0
    }
}

fn crypt5_alt(i: usize) -> u16 {
    if (i & 0x048100) == 0x048000 {
        0x0010
    } else {
        0
    }
}

fn crypt6(i: usize) -> u16 {
    if (i & 0x002004) != 0x000004 {
        0x0020
    } else {
        0
    }
}

fn crypt6_alt(i: usize) -> u16 {
    if (i & 0x022004) != 0x000004 {
        0x0020
    } else {
        0
    }
}

fn crypt7(i: usize) -> u16 {
    if (i & 0x011800) != 0x010000 {
        0x0040
    } else {
        0
    }
}

fn crypt8(i: usize) -> u16 {
    if (i & 0x004820) == 0x004820 {
        0x0080
    } else {
        0
    }
}

fn crypt8_alt(i: usize) -> u16 {
    if (i & 0x000820) == 0x000820 {
        0x0080
    } else {
        0
    }
}

/// Déchiffre la région maincpu selon le schéma IGS027A ou IGS025.
/// `maincpu` est la région vue 68000 (big-endian).
/// Pour Py2k2, base = 0x100000 ; pour Ket/Espgal, base = 0.
pub fn decrypt(maincpu: &mut [u8], scheme: Scheme) {
    // Schémas IGS025 (Dragon World 2/3, Kill Bld).
    match scheme {
        Scheme::Drgw2 => {
            crate::crypt_igs025::drgw2_decrypt(maincpu);
            return;
        }
        Scheme::Killbld => {
            crate::crypt_igs025::killbld_decrypt(maincpu);
            return;
        }
        Scheme::Dw3 => {
            crate::crypt_igs025::dw3_decrypt(maincpu);
            return;
        }
        _ => {}
    }

    // Schémas IGS027A (Cave).
    let base = match scheme {
        Scheme::Py2k2 | Scheme::Kov | Scheme::Pstar => 0x100000,
        _ => 0,
    };

    // rom_size / 2 mots : 0x400000 octets (pstar : 0x100000).
    let word_count: usize = match scheme {
        Scheme::Pstar => 0x80000,
        _ => 0x200000,
    };

    for i in 0..word_count {
        let addr = base + (i * 2);
        // Lire le mot big-endian.
        let x = ((maincpu[addr] as u16) << 8) | (maincpu[addr + 1] as u16);

        // Appliquer les macros du schéma dans l'ordre.
        let mut result = x;
        match scheme {
            Scheme::Py2k2 => {
                result ^= crypt1(i);
                result ^= crypt2_alt3(i);
                result ^= crypt3_alt(i);
                result ^= crypt4_alt(i);
                result ^= crypt5(i);
                result ^= crypt6_alt(i);
                result ^= crypt7(i);
                result ^= crypt8(i);
            }
            Scheme::Kov => {
                result ^= crypt1(i);
                result ^= crypt2_alt(i);
                result ^= crypt3_alt(i);
                result ^= crypt4(i);
                result ^= crypt5(i);
                result ^= crypt6_alt(i);
                result ^= crypt7(i);
                result ^= crypt8(i);
            }
            Scheme::Pstar => {
                result ^= crypt1(i);
                result ^= crypt3_alt2(i);
                result ^= crypt4(i);
                result ^= crypt5(i);
                result ^= crypt6_alt(i);
                result ^= crypt7(i);
                result ^= crypt8(i);
            }
            Scheme::Ket => {
                result ^= crypt1(i);
                result ^= crypt2_alt(i);
                result ^= crypt3_alt3(i);
                result ^= crypt4_alt(i);
                result ^= crypt5(i);
                result ^= crypt6(i);
                result ^= crypt7(i);
                result ^= crypt8_alt(i);
            }
            Scheme::Espgal => {
                result ^= crypt1(i);
                result ^= crypt2_alt3(i);
                result ^= crypt3_alt2(i);
                result ^= crypt4_alt(i);
                result ^= crypt5_alt(i);
                result ^= crypt6_alt(i);
                result ^= crypt7(i);
                result ^= crypt8_alt(i);
            }
            _ => unreachable!(),
        }

        // Appliquer la table XOR (octet haut).
        let tab = match scheme {
            Scheme::Py2k2 => PY2K2_TAB,
            Scheme::Kov => KOV_TAB,
            Scheme::Pstar => PSTAR_TAB,
            Scheme::Ket => KET_TAB,
            Scheme::Espgal => ESPGAL_TAB,
            _ => unreachable!(),
        };
        result ^= (tab[i & 0xFF] as u16) << 8;

        // Réécrire le mot big-endian.
        maincpu[addr] = ((result >> 8) & 0xFF) as u8;
        maincpu[addr + 1] = (result & 0xFF) as u8;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scheme_for_init_matches() {
        assert_eq!(scheme_for_init("init_ddp3"), Some(Scheme::Py2k2));
        assert_eq!(scheme_for_init("init_ket"), Some(Scheme::Ket));
        assert_eq!(scheme_for_init("init_espgal"), Some(Scheme::Espgal));
    }

    #[test]
    fn scheme_for_init_unknown() {
        assert_eq!(scheme_for_init("init_pgm"), None);
        assert_eq!(scheme_for_init("other"), None);
    }

    /// Test synthétique : région à zéro, vérifier le mot 0 après déchiffrement.
    /// Pour i=0 : CRYPT1 -> ^1 ; CRYPT4_ALT -> ^8 ; CRYPT6_ALT -> ^0x20 ; CRYPT7 -> ^0x40
    /// => bits = 0x0069. ESPGAL_TAB[0] = 0x49 -> mot 0 = 0x4969.
    #[test]
    fn decrypt_espgal_word_zero() {
        let mut region = vec![0u8; 0x600000];
        decrypt(&mut region, Scheme::Espgal);

        // Mot 0 en vue 68000 (big-endian).
        let word0 = ((region[0] as u16) << 8) | (region[1] as u16);
        assert_eq!(word0, 0x4969);
    }

    /// Même calcul pour Ket : bits = 0x0069 ; KET_TAB[0] = 0x49 -> mot 0 = 0x4969.
    #[test]
    fn decrypt_ket_word_zero() {
        let mut region = vec![0u8; 0x600000];
        decrypt(&mut region, Scheme::Ket);

        let word0 = ((region[0] as u16) << 8) | (region[1] as u16);
        assert_eq!(word0, 0x4969);
    }

    /// Py2k2 : base 0x100000. Le mot à l'adresse 0x100000 vaut 0x0069 ^ (PY2K2_TAB[0] << 8).
    #[test]
    fn decrypt_py2k2_word_at_base() {
        let mut region = vec![0u8; 0x600000];
        decrypt(&mut region, Scheme::Py2k2);

        // Mot à l'adresse 0x100000 (i=0).
        let addr = 0x100000;
        let word0 = ((region[addr] as u16) << 8) | (region[addr + 1] as u16);
        // bits = 0x0069 ; PY2K2_TAB[0] = 0x74 -> mot = 0x7469.
        assert_eq!(word0, 0x7469);
    }

    /// Involution : decrypt(decrypt(x)) == x sur une région pseudo-aléatoire de 4 Kio.
    #[test]
    fn decrypt_is_involution_espgal() {
        // Espgal opère sur 0x400000 octets à partir de base 0.
        let mut region = vec![0u8; 0x400000];
        // Remplir avec des données pseudo-aléatoires (deterministic seed).
        for (i, byte) in region.iter_mut().enumerate() {
            *byte = ((i * 31) ^ 0xA5) as u8;
        }

        let original = region.clone();
        decrypt(&mut region, Scheme::Espgal);
        decrypt(&mut region, Scheme::Espgal);
        assert_eq!(region, original);
    }

    #[test]
    fn decrypt_is_involution_ket() {
        // Ket opère sur 0x400000 octets à partir de base 0.
        let mut region = vec![0u8; 0x400000];
        for (i, byte) in region.iter_mut().enumerate() {
            *byte = ((i * 31) ^ 0xA5) as u8;
        }

        let original = region.clone();
        decrypt(&mut region, Scheme::Ket);
        decrypt(&mut region, Scheme::Ket);
        assert_eq!(region, original);
    }

    #[test]
    fn decrypt_is_involution_py2k2() {
        // Py2k2 opère à partir de 0x100000 ; la région doit être assez grande.
        let mut region = vec![0u8; 0x600000];
        for (i, byte) in region.iter_mut().enumerate() {
            *byte = ((i * 31) ^ 0xA5) as u8;
        }

        let original = region.clone();
        decrypt(&mut region, Scheme::Py2k2);
        decrypt(&mut region, Scheme::Py2k2);
        assert_eq!(region, original);
    }

    #[test]
    fn kov_pstar_schemes() {
        assert_eq!(scheme_for_init("init_kov"), Some(Scheme::Kov));
        assert_eq!(scheme_for_init("init_pstar"), Some(Scheme::Pstar));
        assert_eq!(scheme_for_init("init_py2k2"), Some(Scheme::Py2k2));
        assert_eq!(scheme_for_init("init_kovboot"), None);
        // mot 0 (i = 0) : kov = CRYPT1 ^ CRYPT4 ^ CRYPT6_ALT ^ CRYPT7 ^ (KOV_TAB[0] << 8) appliqué à 0
        let mut m = vec![0u8; 0x500000];
        decrypt(&mut m, Scheme::Kov);
        let w0 = ((m[0x100000] as u16) << 8) | m[0x100001] as u16;
        assert_eq!(
            w0,
            0x0001 ^ 0x0008 ^ 0x0020 ^ 0x0040 ^ ((KOV_TAB[0] as u16) << 8)
        );
        // involution
        let mut a: Vec<u8> = (0..0x500000u32)
            .map(|i| (i.wrapping_mul(2654435761) >> 13) as u8)
            .collect();
        let orig = a.clone();
        for sc in [Scheme::Kov, Scheme::Pstar] {
            decrypt(&mut a, sc);
            assert_ne!(a, orig);
            decrypt(&mut a, sc);
            assert_eq!(a, orig);
        }
        // pstar : seulement 0x100000 octets à partir de 0x100000
        let mut p = vec![0u8; 0x300000];
        decrypt(&mut p, Scheme::Pstar);
        assert!(p[0x200000..].iter().all(|&b| b == 0));
        assert_ne!(p[0x100000..0x200000].iter().filter(|&&b| b != 0).count(), 0);
    }
}
