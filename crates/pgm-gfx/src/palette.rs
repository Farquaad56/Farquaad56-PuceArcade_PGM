//! Palette xRGB_555 — 0x900 entrées, extension 5->8 bits.
//! spec: docs/spec/02-video-igs023.md §Palette

pub const PALETTE_ENTRIES: usize = 0x900; // spec: docs/spec/02 §Palette
pub const BACKGROUND_PEN: u16 = 0x3FF; // spec: docs/spec/02 §Palette (ddp2 igs logo)

/// Extension 5 bits -> 8 bits : pal5bit(v) = (v << 3) | (v >> 2).
pub fn pal5bit(v: u8) -> u8 {
    ((v & 0x1F) << 3) | ((v & 0x1F) >> 2)
}

/// Mot palette xRGB_555 -> couleur 0x00RRGGBB.
/// R = bits 14-10, V = bits 9-5, B = bits 4-0 ; bit 15 ignoré.
pub fn color_from_word(w: u16) -> u32 {
    let r = pal5bit(((w >> 10) & 0x1F) as u8);
    let g = pal5bit(((w >> 5) & 0x1F) as u8);
    let b = pal5bit((w & 0x1F) as u8);
    ((r as u32) << 16) | ((g as u32) << 8) | (b as u32)
}

/// Résolution d'un pen en couleur RGB.
/// Pen >= 0x900 ou hors limites -> noir (Q-PAL9).
pub fn pen_to_rgb(palette_ram: &[u16], pen: u16) -> u32 {
    if pgm_common::experiment::experiment("PAL9_WRAP") && !palette_ram.is_empty() {
        // variante Q-PAL9 (T701) : pen modulo la taille de la palette
        return color_from_word(palette_ram[pen as usize % palette_ram.len().min(PALETTE_ENTRIES)]);
    }
    if (pen as usize) < PALETTE_ENTRIES && (pen as usize) < palette_ram.len() {
        color_from_word(palette_ram[pen as usize])
    } else {
        0x000000
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pal5bit_values() {
        assert_eq!(pal5bit(0), 0);
        assert_eq!(pal5bit(1), 8);
        assert_eq!(pal5bit(0x14), 0xA5);
        assert_eq!(pal5bit(0x1F), 0xFF);
    }

    #[test]
    fn color_from_word_values() {
        // Blanc : tous les bits à 1 (sauf bit 15 ignoré)
        assert_eq!(color_from_word(0x7FFF), 0xFFFFFF);
        assert_eq!(color_from_word(0xFFFF), 0xFFFFFF);

        // Rouge pur
        assert_eq!(color_from_word(0x7C00), 0xFF0000);

        // Vert pur
        assert_eq!(color_from_word(0x03E0), 0x00FF00);

        // Bleu pur
        assert_eq!(color_from_word(0x001F), 0x0000FF);

        // Gris foncé (valeur de test spec)
        assert_eq!(color_from_word(0x0421), 0x080808);

        // Gris moyen (valeur de test spec)
        assert_eq!(color_from_word(0x5294), 0xA5A5A5);
    }

    #[test]
    fn pen_to_rgb_in_range() {
        let mut ram = vec![0u16; PALETTE_ENTRIES];
        // Entrée 0x8FF : rouge pur
        ram[0x8FF] = 0x7C00;
        assert_eq!(pen_to_rgb(&ram, 0x8FF), 0xFF0000);
    }

    #[test]
    fn pen_to_rgb_out_of_range() {
        let ram = vec![0u16; PALETTE_ENTRIES];
        // Pen >= 0x900 -> noir (Q-PAL9)
        assert_eq!(pen_to_rgb(&ram, 0x900), 0x000000);
        assert_eq!(pen_to_rgb(&ram, 0x9FF), 0x000000);
    }

    #[test]
    fn pen_to_rgb_short_ram() {
        // RAM plus courte que PALETTE_ENTRIES : pen valide mais hors limites -> noir
        let ram = vec![0u16; 10];
        assert_eq!(pen_to_rgb(&ram, 5), color_from_word(0));
        assert_eq!(pen_to_rgb(&ram, 100), 0x000000);
    }
}
