//! pgm-gfx — liste de sprites IGS023 (get_sprites).
//!
//! Port 1:1 de `igs023_video_device::get_sprites` (ref/mame-pgm/igs023_video.cpp l.589-644).
//! Copie la liste de sprites depuis la RAM principale du 68000 à chaque VBLANK.

use crate::video::{Sprite, Video};

impl Video {
    /// Copie la liste de sprites depuis la RAM principale (mots) vers self.sprites.
    /// Entrées de 5 mots, au plus 256 ; arrêt à la première entrée dont spr4 == 0.
    pub fn get_sprites(&mut self, ram: &[u16]) {
        let table = &self.videoregs[crate::video::REG_ZOOM..];

        self.sprites.clear();
        let mut sprite_num = 0;

        while sprite_num < 0xA00 / 2 {
            // Lire spr4 d'abord pour vérifier la fin de liste
            let spr4 = read_word(ram, sprite_num + 4);
            if spr4 == 0 {
                break;
            }

            let spr0 = read_word(ram, sprite_num);
            let mut xzom = (spr0 & 0x7800) >> 11;
            let xgrow = (spr0 & 0x8000) != 0;
            let x = ((spr0 & 0x03FF) as i32) - ((spr0 & 0x0400) as i32);

            let spr1 = read_word(ram, sprite_num + 1);
            let mut yzom = (spr1 & 0x7800) >> 11;
            let ygrow = (spr1 & 0x8000) != 0;
            let y = ((spr1 & 0x01FF) as i32) - ((spr1 & 0x0200) as i32);

            let spr2 = read_word(ram, sprite_num + 2);
            let spr3 = read_word(ram, sprite_num + 3);

            let flip = (spr2 >> 13) & 0x03;
            let color = (spr2 >> 8) & 0x1F;
            let pri = (spr2 >> 7) & 0x01;
            let offs = (((spr2 & 0x007F) as u32) << 16) | (spr3 as u32);

            // (spr4 & 0x7e00) >> 9 : 6 bits (jusqu'à 63 × 16 pixels ; py2k2 : fond de 42 × 16)
            let width = (spr4 >> 9) & 0x3F;
            let height = spr4 & 0x01FF;

            // Zoom : si grow, idx = 0x10 - idx (peut dépasser la table de 16 entrées)
            if xgrow {
                xzom = 0x10 - xzom;
            }
            if ygrow {
                yzom = 0x10 - yzom;
            }

            let xzoom = lookup_zoom(table, xzom);
            let yzoom = lookup_zoom(table, yzom);

            self.sprites.push(Sprite {
                x,
                y,
                xgrow,
                ygrow,
                xzoom,
                yzoom,
                color: color as u32,
                offs,
                width: width as u32,
                height: height as u32,
                flip: flip as u8,
                pri: pri as u8,
            });

            sprite_num += 5;
        }
    }
}

/// Lecture mot depuis la RAM principale (retourne 0 si hors limites).
fn read_word(ram: &[u16], idx: usize) -> u16 {
    if idx < ram.len() {
        ram[idx]
    } else {
        0
    }
}

/// Recherche dans la table de zoom (spec 02 §Liste de sprites).
fn lookup_zoom(table: &[u16], idx: u16) -> u32 {
    if idx == 0xF {
        return 1;
    }
    let hi = table[idx as usize * 2] as u32;
    let lo = table[idx as usize * 2 + 1] as u32;
    (hi << 16) | lo
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::video::GfxRoms;
    use std::sync::Arc;

    fn make_video() -> Video {
        let roms = Arc::new(GfxRoms::default());
        Video::new(roms)
    }

    #[test]
    fn width_six_bits() {
        let mut v = make_video();
        let mut ram = vec![0u16; 0x100];
        ram[4] = 0x54E0; // py2k2 : largeur 0x2A, hauteur 0xE0
        v.get_sprites(&ram);
        assert_eq!((v.sprites[0].width, v.sprites[0].height), (0x2A, 0xE0));
    }

    #[test]
    fn empty_sprite_list() {
        let mut v = make_video();
        // RAM vide (tous zéros) -> spr4=0 dès la première entrée
        let ram = vec![0u16; 0x100];
        v.get_sprites(&ram);
        assert!(v.sprites.is_empty());
    }

    #[test]
    fn single_sprite_parse() {
        let mut v = make_video();
        // Configurer la table de zoom : entrée 0 -> 0x12345678 (pour yzoom)
        v.videoregs[crate::video::REG_ZOOM] = 0x1234;
        v.videoregs[crate::video::REG_ZOOM + 1] = 0x5678;

        let mut ram = vec![0u16; 0x100];
        // Une entrée sprite complète (spr4 != 0)
        ram[0] = 0x8805; // x-grow=1, idx=1 -> ajusté à 0xF -> zoom=1 ; x=5
        ram[1] = 0x07FF; // y-grow=0, idx=0 -> table[0]=0x12345678 ; y=-1
        ram[2] = 0x6A85; // flip=3, color=0x0A, pri=1, offs_hi=0x05
        ram[3] = 0x1234; // offs_lo=0x1234
        ram[4] = 0x0610; // width=3, height=0x10

        v.get_sprites(&ram);
        assert_eq!(v.sprites.len(), 1);

        let s = &v.sprites[0];
        assert_eq!(s.x, 5);
        assert_eq!(s.y, -1);
        assert!(s.xgrow);
        assert!(!s.ygrow);
        // x: grow + idx=1 -> 0x10-1=0xF -> zoom = 1 (hardcoded)
        assert_eq!(s.xzoom, 1);
        // y: no grow, idx=0 -> table[0] = 0x12345678
        assert_eq!(s.yzoom, 0x12345678);
        assert_eq!(s.flip, 3);
        assert_eq!(s.color, 0x0A);
        assert_eq!(s.pri, 1);
        assert_eq!(s.offs, 0x051234);
        assert_eq!(s.width, 3);
        assert_eq!(s.height, 0x10);
    }

    #[test]
    fn x_position_signed() {
        let mut v = make_video();
        let mut ram = vec![0u16; 0x100];

        // spr0 = 0x0400 -> x = (0 & 0x3FF) - (0x400) = -1024
        ram[0] = 0x0400;
        ram[4] = 1;
        v.get_sprites(&ram);
        assert_eq!(v.sprites[0].x, -1024);

        // spr0 = 0x07FF -> x = (0x3FF) - (0x400) = -1
        ram[0] = 0x07FF;
        v.get_sprites(&ram);
        assert_eq!(v.sprites[0].x, -1);
    }

    #[test]
    fn y_position_signed() {
        let mut v = make_video();
        let mut ram = vec![0u16; 0x100];

        // spr1 = 0x0200 -> y = (0 & 0x1FF) - (0x200) = -512
        ram[1] = 0x0200;
        ram[4] = 1;
        v.get_sprites(&ram);
        assert_eq!(v.sprites[0].y, -512);
    }

    #[test]
    fn grow_idx_zero_reads_past_table() {
        let mut v = make_video();
        // Table entry at index 0x10 (past the 16 entries) -> videoregs[0x800 + 0x20]/[0x800 + 0x21]
        v.videoregs[crate::video::REG_ZOOM + 0x20] = 0xAAAA;
        v.videoregs[crate::video::REG_ZOOM + 0x21] = 0x5555;

        let mut ram = vec![0u16; 0x100];
        // spr0: xgrow=1, idx=0 -> adjusted to 0x10
        ram[0] = 0x8000;
        ram[4] = 1;

        v.get_sprites(&ram);
        assert_eq!(v.sprites[0].xzoom, 0xAAAA5555);
    }

    #[test]
    fn max_256_sprites() {
        let mut v = make_video();
        // Fill all 256 entries with spr4=1 (non-zero)
        let ram_size = 0xA00 / 2; // 1280 words
        let mut ram = vec![0u16; ram_size];
        for i in 0..256 {
            ram[i * 5 + 4] = 1; // spr4 non-zero for all entries
        }

        v.get_sprites(&ram);
        assert_eq!(v.sprites.len(), 256);
    }

    #[test]
    fn spr4_zero_stops_parsing() {
        let mut v = make_video();
        let mut ram = vec![0u16; 0x100];

        // First entry has spr4=0 -> empty list
        ram[0] = 0x8805;
        ram[1] = 0x07FF;
        ram[2] = 0x6A85;
        ram[3] = 0x1234;
        ram[4] = 0; // spr4=0

        v.get_sprites(&ram);
        assert!(v.sprites.is_empty());
    }
}
