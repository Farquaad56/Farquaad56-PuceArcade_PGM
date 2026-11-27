//! Décodage des tuiles IGS023 : texte 8×8×4 et fond 32×32×5.
//! Décodage à la volée (pas de pré-décodage).

/// Nombre de tuiles texte dans une ROM de longueur donnée.
pub fn tx_count(rom_len: usize) -> u32 {
    let n = rom_len / 32;
    if n == 0 {
        1
    } else {
        n as u32
    }
}

/// Nombre de tuiles fond dans une ROM de longueur donnée.
pub fn bg_count(rom_len: usize) -> u32 {
    let n = rom_len / 640;
    if n == 0 {
        1
    } else {
        n as u32
    }
}

/// Pixel d'une tuile texte 8×8×4.
/// code : numéro de tuile (modulo tx_count)
/// x, y : coordonnées du pixel (0..7)
pub fn tx_pixel(rom: &[u8], code: u32, x: u32, y: u32) -> u8 {
    let count = tx_count(rom.len());
    let t = code % count;
    let byte_off = 32 * t + 4 * y + x / 2;
    if byte_off >= rom.len() as u32 {
        return 0;
    }
    let byte = rom[byte_off as usize];
    if x & 1 == 0 {
        byte & 0x0F
    } else {
        (byte >> 4) & 0x0F
    }
}

/// Pixel d'une tuile fond 32×32×5.
/// code : numéro de tuile (modulo bg_count)
/// x, y : coordonnées du pixel (0..31)
pub fn bg_pixel(rom: &[u8], code: u32, x: u32, y: u32) -> u8 {
    let count = bg_count(rom.len());
    let t = code % count;
    // base bit index for this pixel's 5 bits
    let base = t * 5120 + y * 160 + x * 5;
    let mut pen: u8 = 0;
    for k in 0..5 {
        let bit_idx = base + k;
        if bit_idx >= rom.len() as u32 * 8 {
            break;
        }
        let byte_off = (bit_idx >> 3) as usize;
        let bit_pos = (bit_idx & 7) as u8;
        let bit = (rom[byte_off] >> bit_pos) & 1;
        pen |= bit << k;
    }
    pen
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tx_count_min() {
        assert_eq!(tx_count(0), 1);
        assert_eq!(tx_count(31), 1);
        assert_eq!(tx_count(32), 1);
        assert_eq!(tx_count(64), 2);
    }

    #[test]
    fn bg_count_min() {
        assert_eq!(bg_count(0), 1);
        assert_eq!(bg_count(639), 1);
        assert_eq!(bg_count(640), 1);
        assert_eq!(bg_count(1280), 2);
    }

    #[test]
    fn tx_pixel_basic() {
        // rom[32] = 0x21 -> tile 1, row 0: low nibble=1 (x=0), high nibble=2 (x=1)
        let mut rom = vec![0u8; 64];
        rom[32] = 0x21;
        assert_eq!(tx_pixel(&rom, 1, 0, 0), 1);
        assert_eq!(tx_pixel(&rom, 1, 1, 0), 2);

        // rom[32 + 4*7 + 3] = 0xF0 -> tile 1, row 7: low nibble=0 (x=6), high nibble=15 (x=7)
        rom[32 + 4 * 7 + 3] = 0xF0;
        assert_eq!(tx_pixel(&rom, 1, 6, 7), 0);
        assert_eq!(tx_pixel(&rom, 1, 7, 7), 15);

        // code wraps: tx_count(64) = 2, so code 2 == code 0
        rom[0] = 0xAB;
        assert_eq!(tx_pixel(&rom, 2, 0, 0), tx_pixel(&rom, 0, 0, 0));
    }

    #[test]
    fn bg_pixel_basic() {
        // rom[0] = 0xE3, rom[1] = 0x01 -> tile 0: pixel (0,0) = 0x03, pixel (1,0) = 0x0F
        let mut rom = vec![0u8; 1280];
        rom[0] = 0xE3;
        rom[1] = 0x01;
        assert_eq!(bg_pixel(&rom, 0, 0, 0), 0x03);
        assert_eq!(bg_pixel(&rom, 0, 1, 0), 0x0F);

        // pixel (0,1) = rom[20] & 0x1F
        rom[20] = 0x1B;
        assert_eq!(bg_pixel(&rom, 0, 0, 1), 0x1B);

        // tile 1: rom[640] = 0xFF -> pixel (0,0) = 0x1F
        rom[640] = 0xFF;
        assert_eq!(bg_pixel(&rom, 1, 0, 0), 0x1F);

        // pixel (31,31) of tile 0: bits 5115..5119 -> byte 639
        rom[639] = 0xF8;
        assert_eq!(bg_pixel(&rom, 0, 31, 31), 0x1F);
        rom[639] = 0x08;
        assert_eq!(bg_pixel(&rom, 0, 31, 31), 0x01);

        // code wraps: bg_count(1280) = 2, so code 3 == code 1
        rom[640] = 0xFF;
        assert_eq!(bg_pixel(&rom, 3, 0, 0), bg_pixel(&rom, 1, 0, 0));
    }

    #[test]
    fn tx_out_of_bounds() {
        let rom = vec![0u8; 32];
        // byte_off would be past end -> return 0
        assert_eq!(tx_pixel(&rom, 0, 7, 7), 0);
    }

    #[test]
    fn bg_out_of_bounds() {
        let rom = vec![0u8; 640];
        // bit index past end -> return 0
        assert_eq!(bg_pixel(&rom, 1, 0, 0), 0);
    }
}
