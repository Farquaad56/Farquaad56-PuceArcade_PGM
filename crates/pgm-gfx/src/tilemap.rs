//! pgm-gfx — rendu des tilemaps fond (32×32) et texte (8×8).
//!
//! Bitmaps de travail : 448×224 pixels, u16 = index palette, u8 = priorité.
//! Fond : priorité 2 sur les pixels opaques. Texte : priorité inchangée.

use crate::decode::{bg_pixel, tx_pixel};
use crate::video::{Video, REG_BG_SCROLLX, REG_BG_SCROLLY, REG_TX_SCROLLX, REG_TX_SCROLLY};

pub const BITMAP_W: usize = 448;
pub const BITMAP_H: usize = 224;

impl Video {
    /// Dessine la couche fond (32×32 tiles) sur le bitmap.
    pub fn draw_bg(&self, bitmap: &mut [u16], pri: &mut [u8]) {
        let scrolly = self.videoregs[REG_BG_SCROLLY] as usize;
        for y in 0..BITMAP_H {
            let src_y = (y + scrolly) & 0x1FF;
            let sx = self.videoregs[REG_BG_SCROLLX].wrapping_add(self.rowscroll(y));
            for x in 0..BITMAP_W {
                let src_x = (x + sx as usize) & 0x7FF;
                let i = (src_y / 32) * 64 + src_x / 32;
                let code = self.bg(2 * i);
                let attr = self.bg(2 * i + 1);
                let color = (attr & 0x3E) >> 1;
                let flip = (attr & 0xC0) >> 6;
                let mut px = src_x % 32;
                let mut py = src_y % 32;
                if flip & 1 != 0 {
                    px = 31 - px;
                }
                if flip & 2 != 0 {
                    py = 31 - py;
                }
                let pen = bg_pixel(&self.roms.tiles, code as u32, px as u32, py as u32);
                if pen != 31 {
                    bitmap[y * BITMAP_W + x] = 0x400 + color * 32 + pen as u16;
                    pri[y * BITMAP_W + x] = 2;
                }
            }
        }
    }

    /// Dessine la couche texte (8×8 tiles) sur le bitmap.
    pub fn draw_tx(&self, bitmap: &mut [u16]) {
        let scrolly = self.videoregs[REG_TX_SCROLLY] as usize;
        for y in 0..BITMAP_H {
            let src_y = (y + scrolly) & 0xFF;
            let sx = self.videoregs[REG_TX_SCROLLX];
            for x in 0..BITMAP_W {
                let src_x = (x + sx as usize) & 0x1FF;
                let i = (src_y / 8) * 64 + src_x / 8;
                let code = self.tx(2 * i);
                let attr = self.tx(2 * i + 1);
                let color = (attr & 0x3E) >> 1;
                let flip = (attr & 0xC0) >> 6;
                let mut px = src_x % 8;
                let mut py = src_y % 8;
                if flip & 1 != 0 {
                    px = 7 - px;
                }
                if flip & 2 != 0 {
                    py = 7 - py;
                }
                let pen = tx_pixel(&self.roms.tiles, code as u32, px as u32, py as u32);
                if pen != 15 {
                    bitmap[y * BITMAP_W + x] = 0x800 + color * 16 + pen as u16;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::video::GfxRoms;
    use std::sync::Arc;

    fn fill_bg_tile(roms: &mut [u8], t: u32, pen: u8) {
        // Écrit les 1024 pixels de la tuile t par le flux de bits inverse
        for y in 0..32u32 {
            for x in 0..32u32 {
                let base = t * 5120 + y * 160 + x * 5;
                for k in 0..5u8 {
                    let bit_idx = base + k as u32;
                    let byte_off = (bit_idx >> 3) as usize;
                    let bit_pos = (bit_idx & 7) as u8;
                    if pen & (1 << k) != 0 {
                        roms[byte_off] |= 1 << bit_pos;
                    } else {
                        roms[byte_off] &= !(1 << bit_pos);
                    }
                }
            }
        }
    }

    fn fill_tx_tile(roms: &mut [u8], t: u32, pen: u8) {
        // 32 octets : chaque pixel = pen | pen << 4
        let byte_val = pen | (pen << 4);
        for i in 0..32usize {
            roms[32 * t as usize + i] = byte_val;
        }
    }

    #[test]
    fn bg_basic_tile() {
        let mut tiles = vec![0xFFu8; 0x20000];
        fill_bg_tile(&mut tiles, 1, 3);
        let roms = Arc::new(GfxRoms {
            tiles,
            sprcol: vec![],
            sprmask: vec![],
        });

        let mut v = Video::new(roms);
        // bg(0) = code=1, bg(1) = attr (couleur 2)
        v.videoram_w(0, 1, true, true);
        v.videoram_w(1, 0x0004, true, true);

        let mut bitmap = vec![0x3FFu16; BITMAP_W * BITMAP_H];
        let mut pri = vec![0u8; BITMAP_W * BITMAP_H];
        v.draw_bg(&mut bitmap, &mut pri);

        // Pixel (0,0) : tuile 1, pen 3 -> palette 0x400 + 2*32 + 3 = 0x443
        assert_eq!(bitmap[0], 0x443);
        assert_eq!(pri[0], 2);
        // Pixel (31,31) : même tuile
        assert_eq!(bitmap[31 * BITMAP_W + 31], 0x443);
        // Pixel (32,0) : tuile 0 transparente -> fond 0x3FF
        assert_eq!(bitmap[32], 0x3FF);
        assert_eq!(pri[32], 0);
    }

    #[test]
    fn bg_scroll_x() {
        let mut tiles = vec![0xFFu8; 0x20000];
        fill_bg_tile(&mut tiles, 1, 3);
        fill_bg_tile(&mut tiles, 2, 5);
        let roms = Arc::new(GfxRoms {
            tiles,
            sprcol: vec![],
            sprmask: vec![],
        });

        let mut v = Video::new(roms);
        // bg(0) = code=1 (couleur 2), bg(2) = code=2 (couleur 1)
        v.videoram_w(0, 1, true, true);
        v.videoram_w(1, 0x0004, true, true);
        v.videoram_w(2, 2, true, true);
        v.videoram_w(3, 0x0002, true, true);

        // Scroll X = 32 : décale d'une tuile à gauche
        v.videoregs[REG_BG_SCROLLX] = 32;

        let mut bitmap = vec![0x3FFu16; BITMAP_W * BITMAP_H];
        let mut pri = vec![0u8; BITMAP_W * BITMAP_H];
        v.draw_bg(&mut bitmap, &mut pri);

        // Pixel (0,0) : maintenant tuile 2, couleur 1 -> 0x400 + 1*32 + 5 = 0x425
        assert_eq!(bitmap[0], 0x425);
    }

    #[test]
    fn bg_scroll_y() {
        let mut tiles = vec![0xFFu8; 0x20000];
        fill_bg_tile(&mut tiles, 1, 3);
        fill_bg_tile(&mut tiles, 2, 5);
        let roms = Arc::new(GfxRoms {
            tiles,
            sprcol: vec![],
            sprmask: vec![],
        });

        let mut v = Video::new(roms);
        // Ligne 0 : tuile 1 (couleur 2)
        v.videoram_w(0, 1, true, true);
        v.videoram_w(1, 0x0004, true, true);
        // Ligne 16 (i=64) : tuile 2 (couleur 0)
        v.videoram_w(128, 2, true, true);
        v.videoram_w(129, 0x0000, true, true);

        // Scroll Y = 32 : décale d'une ligne de tuiles vers le haut
        v.videoregs[REG_BG_SCROLLY] = 32;

        let mut bitmap = vec![0x3FFu16; BITMAP_W * BITMAP_H];
        let mut pri = vec![0u8; BITMAP_W * BITMAP_H];
        v.draw_bg(&mut bitmap, &mut pri);

        // Pixel (0,0) : maintenant tuile 2, couleur 0 -> 0x400 + 0*32 + 5 = 0x405
        assert_eq!(bitmap[0], 0x405);
    }

    #[test]
    fn bg_rowscroll() {
        let mut tiles = vec![0xFFu8; 0x20000];
        fill_bg_tile(&mut tiles, 1, 3);
        fill_bg_tile(&mut tiles, 2, 5);
        let roms = Arc::new(GfxRoms {
            tiles,
            sprcol: vec![],
            sprmask: vec![],
        });

        let mut v = Video::new(roms);
        // bg(0) = code=1 (couleur 2), bg(2) = code=2 (couleur 0)
        v.videoram_w(0, 1, true, true);
        v.videoram_w(1, 0x0004, true, true);
        v.videoram_w(2, 2, true, true);
        v.videoram_w(3, 0x0000, true, true);

        // rowscroll[5] = 32 : ligne 5 décalée d'une tuile à gauche
        v.videoram_w(0x3805, 32, true, true);

        let mut bitmap = vec![0x3FFu16; BITMAP_W * BITMAP_H];
        let mut pri = vec![0u8; BITMAP_W * BITMAP_H];
        v.draw_bg(&mut bitmap, &mut pri);

        // Ligne 5 : tuile 2 -> 0x400 + 0*32 + 5 = 0x405
        assert_eq!(bitmap[5 * BITMAP_W], 0x405);
        // Ligne 4 : pas de rowscroll -> tuile 1 -> 0x400 + 2*32 + 3 = 0x443
        assert_eq!(bitmap[4 * BITMAP_W], 0x443);
    }

    #[test]
    fn bg_flip_x() {
        let mut tiles = vec![0xFFu8; 0x20000];
        // Tuile 4 : transparente (pen 31) sauf pixel (0,0) = pen 1
        fill_bg_tile(&mut tiles, 4, 31);
        // Réécrire juste le pixel (0,0) avec pen 1
        let base = 4 * 5120;
        for k in 0..5u8 {
            if 1 & (1 << k) != 0 {
                tiles[base >> 3] |= 1 << (k & 7);
            } else {
                tiles[base >> 3] &= !(1 << (k & 7));
            }
        }

        let roms = Arc::new(GfxRoms {
            tiles,
            sprcol: vec![],
            sprmask: vec![],
        });

        let mut v = Video::new(roms);
        // bg(0) = code=4, flip X (attr bit 6)
        v.videoram_w(0, 4, true, true);
        v.videoram_w(1, 0x0040, true, true);

        let mut bitmap = vec![0x3FFu16; BITMAP_W * BITMAP_H];
        let mut pri = vec![0u8; BITMAP_W * BITMAP_H];
        v.draw_bg(&mut bitmap, &mut pri);

        // Flip X : pixel (0,0) de la tuile -> écran (31,0)
        assert_eq!(bitmap[31], 0x401);
        assert_eq!(pri[31], 2);
        // Pixel (0,0) écran reste transparent
        assert_eq!(bitmap[0], 0x3FF);
    }

    #[test]
    fn bg_flip_y() {
        let mut tiles = vec![0xFFu8; 0x20000];
        fill_bg_tile(&mut tiles, 4, 31);
        // Pixel (0,0) = pen 1
        let base = 4 * 5120;
        for k in 0..5u8 {
            if 1 & (1 << k) != 0 {
                tiles[base >> 3] |= 1 << (k & 7);
            } else {
                tiles[base >> 3] &= !(1 << (k & 7));
            }
        }

        let roms = Arc::new(GfxRoms {
            tiles,
            sprcol: vec![],
            sprmask: vec![],
        });

        let mut v = Video::new(roms);
        // bg(0) = code=4, flip Y (attr bit 7)
        v.videoram_w(0, 4, true, true);
        v.videoram_w(1, 0x0080, true, true);

        let mut bitmap = vec![0x3FFu16; BITMAP_W * BITMAP_H];
        let mut pri = vec![0u8; BITMAP_W * BITMAP_H];
        v.draw_bg(&mut bitmap, &mut pri);

        // Flip Y : pixel (0,0) de la tuile -> écran (0,31)
        assert_eq!(bitmap[31 * BITMAP_W], 0x401);
    }

    #[test]
    fn tx_basic_tile() {
        let mut tiles = vec![0xFFu8; 0x20000];
        fill_tx_tile(&mut tiles, 0x800, 7);
        let roms = Arc::new(GfxRoms {
            tiles,
            sprcol: vec![],
            sprmask: vec![],
        });

        let mut v = Video::new(roms);
        // tx(0) = code=0x800, couleur 3 (attr bits 4-1 = 3)
        v.videoram_w(0x2000, 0x800, true, true);
        v.videoram_w(0x2001, 0x0006, true, true);

        let mut bitmap = vec![0x3FFu16; BITMAP_W * BITMAP_H];
        v.draw_tx(&mut bitmap);

        // Pixel (0,0) : tuile 0x800, pen 7 -> palette 0x800 + 3*16 + 7 = 0x837
        assert_eq!(bitmap[0], 0x837);
        // Pixel (8,0) : tuile suivante transparente -> fond inchangé
        assert_eq!(bitmap[8], 0x3FF);
    }

    #[test]
    fn tx_transparent_pen() {
        let mut tiles = vec![0xFFu8; 0x20000];
        fill_tx_tile(&mut tiles, 0x801, 15); // pen 15 = transparent
        let roms = Arc::new(GfxRoms {
            tiles,
            sprcol: vec![],
            sprmask: vec![],
        });

        let mut v = Video::new(roms);
        v.videoram_w(0x2000, 0x801, true, true);
        v.videoram_w(0x2001, 0x0000, true, true);

        let mut bitmap = vec![0x3FFu16; BITMAP_W * BITMAP_H];
        v.draw_tx(&mut bitmap);

        // Pen 15 transparent -> fond inchangé
        assert_eq!(bitmap[0], 0x3FF);
    }

    #[test]
    fn tx_scroll_x() {
        let mut tiles = vec![0xFFu8; 0x20000];
        fill_tx_tile(&mut tiles, 0x800, 7);
        fill_tx_tile(&mut tiles, 0x801, 5);
        let roms = Arc::new(GfxRoms {
            tiles,
            sprcol: vec![],
            sprmask: vec![],
        });

        let mut v = Video::new(roms);
        // tx(0) = code=0x801 (couleur 0), tx(2) = code=0x800 (couleur 3)
        v.videoram_w(0x2000, 0x801, true, true);
        v.videoram_w(0x2001, 0x0000, true, true);
        v.videoram_w(0x2002, 0x800, true, true);
        v.videoram_w(0x2003, 0x0006, true, true);

        // Scroll X = 8 : décale d'une tuile à gauche
        v.videoregs[REG_TX_SCROLLX] = 8;

        let mut bitmap = vec![0x3FFu16; BITMAP_W * BITMAP_H];
        v.draw_tx(&mut bitmap);

        // Pixel (0,0) : maintenant tuile 0x800 -> 0x800 + 3*16 + 7 = 0x837
        assert_eq!(bitmap[0], 0x837);
    }
}
