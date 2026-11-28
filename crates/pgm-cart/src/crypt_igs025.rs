//! Déchiffrements IGS025 pour les jeux Dragon World 2, Kill Bld, Dragon World 3.
//! Port 1:1 de ref/mame-pgm/pgmprot_igs025_igs012.cpp (lignes 26-44) et
//! ref/mame-pgm/pgmprot_igs025_igs022.cpp (lignes 34-72).
//! license:BSD-3-Clause
//! copyright-holders: David Haywood, ElSemi

/// pgm_drgw2_decrypt — Dragon World 2 et variantes.
/// Opère sur 0x80000 octets (0x40000 mots) à partir de l'offset 0x100000.
pub fn drgw2_decrypt(maincpu: &mut [u8]) {
    let base = 0x100000;
    let word_count: usize = 0x40000;

    for i in 0..word_count {
        let addr = base + (i * 2);
        let x = ((maincpu[addr] as u16) << 8) | (maincpu[addr + 1] as u16);

        let mut result = x;

        // Condition 1: XOR bit 1
        if ((i & 0x20890) == 0) || ((i & 0x20000) == 0x20000 && (i & 0x01500) != 0x01400) {
            result ^= 0x0002;
        }

        // Condition 2: XOR bit 10
        if ((i & 0x20400) == 0 && (i & 0x02010) != 0x02010)
            || ((i & 0x20000) == 0x20000 && (i & 0x00148) != 0x00140)
        {
            result ^= 0x0400;
        }

        maincpu[addr] = ((result >> 8) & 0xFF) as u8;
        maincpu[addr + 1] = (result & 0xFF) as u8;
    }
}

/// pgm_killbld_decrypt — Kill Bld.
/// Opère sur 0x200000 octets (0x100000 mots) à partir de l'offset 0x100000.
pub fn killbld_decrypt(maincpu: &mut [u8]) {
    let base = 0x100000;
    let word_count: usize = 0x100000;

    for i in 0..word_count {
        let addr = base + (i * 2);
        let x = ((maincpu[addr] as u16) << 8) | (maincpu[addr + 1] as u16);

        let mut result = x;

        // Condition 1: XOR bit 3
        if (i & 0x006d00) == 0x000400 || (i & 0x006c80) == 0x000880 {
            result ^= 0x0008;
        }

        // Condition 2: XOR bit 12
        if (i & 0x007500) == 0x002400 || (i & 0x007600) == 0x003200 {
            result ^= 0x1000;
        }

        maincpu[addr] = ((result >> 8) & 0xFF) as u8;
        maincpu[addr + 1] = (result & 0xFF) as u8;
    }
}

/// pgm_dw3_decrypt — Dragon World 3.
/// Opère sur 0x100000 octets (0x80000 mots) à partir de l'offset 0x100000.
pub fn dw3_decrypt(maincpu: &mut [u8]) {
    let base = 0x100000;
    let word_count: usize = 0x80000;

    for i in 0..word_count {
        let addr = base + (i * 2);
        let x = ((maincpu[addr] as u16) << 8) | (maincpu[addr + 1] as u16);

        let mut result = x;

        // Condition 1: XOR bit 8
        if (i & 0x005460) == 0x001400 || (i & 0x005450) == 0x001040 {
            result ^= 0x0100;
        }

        // Condition 2: XOR bit 6
        if (i & 0x005e00) == 0x001c00 || (i & 0x005580) == 0x001100 {
            result ^= 0x0040;
        }

        maincpu[addr] = ((result >> 8) & 0xFF) as u8;
        maincpu[addr + 1] = (result & 0xFF) as u8;
    }
}

/// Correctifs ROM pour les variantes init_drgw2*.
/// Retourne une liste de (adresse, valeur mot) à appliquer après le déchiffrement.
pub fn rom_patches(init: &str) -> &'static [(u32, u16)] {
    match init {
        "init_drgw2" => &[(0x131098, 0x4E93), (0x13113E, 0x4E93), (0x1311CE, 0x4E93)],
        "init_dw2v100x" => &[(0x131084, 0x4E93), (0x13112A, 0x4E93), (0x1311BA, 0x4E93)],
        "init_drgw2c" => &[(0x1303BC, 0x4E93), (0x130462, 0x4E93), (0x1304F2, 0x4E93)],
        "init_drgw2c101" => &[(0x1306E4, 0x4E93), (0x13078A, 0x4E93), (0x13081A, 0x4E93)],
        "init_drgw2j" => &[(0x1302C0, 0x4E93), (0x130366, 0x4E93), (0x1303F6, 0x4E93)],
        "init_drgw2hk" => &[(0x12F520, 0x4E93), (0x12F5C6, 0x4E93), (0x12F656, 0x4E93)],
        _ => &[],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Involution : decrypt(decrypt(x)) == x pour drgw2 sur 64 Kio pseudo-aléatoires.
    #[test]
    fn drgw2_is_involution() {
        let mut region = vec![0u8; 0x180000]; // base + 0x80000
        for (i, byte) in region.iter_mut().enumerate() {
            *byte = ((i * 31) ^ 0xA5) as u8;
        }

        let original = region.clone();
        drgw2_decrypt(&mut region);
        drgw2_decrypt(&mut region);
        assert_eq!(region, original);
    }

    /// Involution pour killbld.
    #[test]
    fn killbld_is_involution() {
        let mut region = vec![0u8; 0x300000]; // base + 0x200000
        for (i, byte) in region.iter_mut().enumerate() {
            *byte = ((i * 31) ^ 0xA5) as u8;
        }

        let original = region.clone();
        killbld_decrypt(&mut region);
        killbld_decrypt(&mut region);
        assert_eq!(region, original);
    }

    /// Involution pour dw3.
    #[test]
    fn dw3_is_involution() {
        let mut region = vec![0u8; 0x200000]; // base + 0x100000
        for (i, byte) in region.iter_mut().enumerate() {
            *byte = ((i * 31) ^ 0xA5) as u8;
        }

        let original = region.clone();
        dw3_decrypt(&mut region);
        dw3_decrypt(&mut region);
        assert_eq!(region, original);
    }

    /// rom_patches pour init_drgw2.
    #[test]
    fn rom_patches_init_drgw2() {
        let patches = rom_patches("init_drgw2");
        assert_eq!(patches.len(), 3);
        assert_eq!(patches[0], (0x131098, 0x4E93));
        assert_eq!(patches[1], (0x13113E, 0x4E93));
        assert_eq!(patches[2], (0x1311CE, 0x4E93));
    }

    /// rom_patches pour init_drgw2c.
    #[test]
    fn rom_patches_init_drgw2c() {
        let patches = rom_patches("init_drgw2c");
        assert_eq!(patches.len(), 3);
        assert_eq!(patches[0], (0x1303BC, 0x4E93));
    }

    /// rom_patches inconnu.
    #[test]
    fn rom_patches_unknown() {
        let patches = rom_patches("init_pgm");
        assert_eq!(patches.len(), 0);
    }
}
