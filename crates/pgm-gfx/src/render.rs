//! pgm-gfx — composition de trame (screen_update) vers le framebuffer.
//!
//! spec: docs/spec/02-video-igs023.md §Composition
//! ADR: docs/adr/004-ordre-vblank.md

use crate::palette::{pen_to_rgb, BACKGROUND_PEN};
use crate::sprite_zoom::draw_sprites;
use crate::tilemap::BITMAP_W;
use crate::video::Video;
use pgm_common::Framebuffer;

impl Video {
    /// Rend l'image courante (registres, RAM vidéo et liste de sprites `self.sprites` tels quels)
    /// dans `fb` (0x00RRGGBB) avec la RAM palette.
    pub fn render(&mut self, palette_ram: &[u16], fb: &mut Framebuffer) {
        // 1. bitmap = 0x3FF (pen de fond), pri = 0 (bitmaps de travail réutilisés)
        let mut bitmap = std::mem::take(&mut self.work_bitmap);
        let mut pri = std::mem::take(&mut self.work_pri);
        bitmap.clear();
        bitmap.resize(BITMAP_W * 224, BACKGROUND_PEN);
        pri.clear();
        pri.resize(BITMAP_W * 224, 0);

        // 2. Fond (priorité 2) si layer_mask bit 0
        if self.layer_mask & 1 != 0 {
            self.draw_bg(&mut bitmap, &mut pri);
        }

        // 3. Sprites (liste copiée au VBLANK précédent, ADR-004) si layer_mask bit 1
        if self.layer_mask & 2 != 0 {
            draw_sprites(&self.roms, self, &mut bitmap, &mut pri);
        }

        // 4. Texte si layer_mask bit 2
        if self.layer_mask & 4 != 0 {
            self.draw_tx(&mut bitmap);
        }

        // 5. Framebuffer = palette[bitmap]
        for (i, &pen) in bitmap.iter().enumerate() {
            fb.pixels[i] = pen_to_rgb(palette_ram, pen);
        }
        self.work_bitmap = bitmap;
        self.work_pri = pri;
    }

    /// Copie la liste de sprites depuis la RAM principale (appelé APRÈS render au VBLANK, ADR-004).
    pub fn latch_sprites(&mut self, main_ram: &[u16]) {
        self.get_sprites(main_ram);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::video::GfxRoms;
    use std::sync::Arc;

    fn fill_bg_tile(roms: &mut [u8], t: u32, pen: u8) {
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
        let byte_val = pen | (pen << 4);
        for i in 0..32usize {
            roms[32 * t as usize + i] = byte_val;
        }
    }

    fn make_palette() -> Vec<u16> {
        // RAM palette 0x900 mots : [0x3FF]=rouge, [0x420]=vert, [0x800]=bleu
        let mut ram = vec![0u16; 0x900];
        ram[0x3FF] = 0x7C00; // rouge pur (fond d'image)
        ram[0x420] = 0x03E0; // vert pur (bg pen 0, couleur 1 -> 0x400+32+0=0x420)
        ram[0x800] = 0x001F; // bleu pur (tx pen 0, couleur 0 -> palette 0x800+0+0=0x800)
        ram
    }

    #[test]
    fn render_full_layers() {
        let mut tiles = vec![0xFFu8; 0x20000];
        fill_bg_tile(&mut tiles, 1, 0); // tuile fond pen 0 -> palette 0x400+32*1+0=0x420 (vert)
        fill_tx_tile(&mut tiles, 0x800, 0); // tuile texte pen 0 -> palette 0x800+0+0=0x800 (bleu)

        let roms = Arc::new(GfxRoms {
            tiles,
            sprcol: vec![],
            sprmask: vec![],
        });

        let mut v = Video::new(roms);
        // bg(0)=code 1, couleur 1 (attr=0x0002) -> palette 0x420 (vert)
        v.videoram_w(0, 1, true, true);
        v.videoram_w(1, 0x0002, true, true);
        // tx(0)=code 0x800, couleur 0 -> palette 0x800 (bleu)
        v.videoram_w(0x2000, 0x800, true, true);
        v.videoram_w(0x2001, 0x0000, true, true);

        let palette = make_palette();
        let mut fb = Framebuffer::new();
        v.render(&palette, &mut fb);

        // Pixel (0,0) : texte bleu (pen 0 + palette 0x800 -> bleu pur)
        assert_eq!(fb.pixels[0], 0x0000FF);
        // Pixel (8,0) : fond vert (pen 0 + palette 0x420 -> vert pur)
        assert_eq!(fb.pixels[8], 0x00FF00);
        // Pixel (0,8) : fond vert
        assert_eq!(fb.pixels[8 * BITMAP_W], 0x00FF00);
        // Pixel (40,0) : tuile 0 transparente -> pen 0x3FF = rouge pur
        assert_eq!(fb.pixels[40], 0xFF0000);
        // Pixel (447,223) : tuile 0 transparente -> pen 0x3FF = rouge pur
        assert_eq!(fb.pixels[223 * BITMAP_W + 447], 0xFF0000);
    }

    #[test]
    fn render_layer_mask_bg_only() {
        let mut tiles = vec![0xFFu8; 0x20000];
        fill_bg_tile(&mut tiles, 1, 0);
        fill_tx_tile(&mut tiles, 0x800, 0);

        let roms = Arc::new(GfxRoms {
            tiles,
            sprcol: vec![],
            sprmask: vec![],
        });

        let mut v = Video::new(roms);
        v.videoram_w(0, 1, true, true);
        v.videoram_w(1, 0x0002, true, true);
        v.videoram_w(0x2000, 0x800, true, true);
        v.videoram_w(0x2001, 0x0000, true, true);
        v.layer_mask = 0b001; // fond seulement

        let palette = make_palette();
        let mut fb = Framebuffer::new();
        v.render(&palette, &mut fb);

        // Pixel (0,0) : pas de texte -> fond vert
        assert_eq!(fb.pixels[0], 0x00FF00);
    }

    #[test]
    fn render_layer_mask_none() {
        let roms = Arc::new(GfxRoms {
            tiles: vec![0xFFu8; 0x20000],
            sprcol: vec![],
            sprmask: vec![],
        });

        let mut v = Video::new(roms);
        v.layer_mask = 0; // rien affiché

        let palette = make_palette();
        let mut fb = Framebuffer::new();
        v.render(&palette, &mut fb);

        // Tous les pixels = fond (pen 0x3FF -> rouge pur)
        for i in 0..BITMAP_W * 224 {
            assert_eq!(fb.pixels[i], 0xFF0000);
        }
    }

    #[test]
    fn render_deterministic() {
        let roms = Arc::new(GfxRoms {
            tiles: vec![0xFFu8; 0x20000],
            sprcol: vec![],
            sprmask: vec![],
        });

        let mut v = Video::new(roms);

        let palette = make_palette();
        let mut fb1 = Framebuffer::new();
        let mut fb2 = Framebuffer::new();
        v.render(&palette, &mut fb1);
        v.render(&palette, &mut fb2);

        assert_eq!(fb1.crc32(), fb2.crc32());
    }

    #[test]
    fn latch_sprites_empty_before() {
        let roms = Arc::new(GfxRoms {
            tiles: vec![],
            sprcol: vec![],
            sprmask: vec![],
        });

        let mut v = Video::new(roms);
        assert!(v.sprites.is_empty());

        // latch d'une RAM vide -> toujours vide
        let ram = vec![0u16; 0x100];
        v.latch_sprites(&ram);
        assert!(v.sprites.is_empty());
    }

    #[test]
    fn latch_sprites_populates() {
        let roms = Arc::new(GfxRoms {
            tiles: vec![],
            sprcol: vec![0u16; 0x100],
            sprmask: vec![0u16; 0x100],
        });

        let mut v = Video::new(roms);
        assert!(v.sprites.is_empty());

        // RAM avec une entrée sprite valide (spr4 != 0)
        let mut ram = vec![0u16; 0x100];
        ram[0] = 0x8805; // x=5, xgrow=1, idx=1
        ram[1] = 0x07FF; // y=-1, ygrow=0, idx=0
        ram[2] = 0x6A85; // flip=3, color=0x0A, pri=1, offs_hi=0x05
        ram[3] = 0x1234; // offs_lo=0x1234
        ram[4] = 0x0610; // width=3, height=0x10

        v.latch_sprites(&ram);
        assert_eq!(v.sprites.len(), 1);
    }

    #[test]
    fn render_before_latch_no_sprite() {
        let roms = Arc::new(GfxRoms {
            tiles: vec![0xFFu8; 0x20000],
            sprcol: vec![0u16; 0x100],
            sprmask: vec![0u16; 0x100],
        });

        let mut v = Video::new(roms);

        // Render AVANT latch -> pas de sprite affiché
        let palette = make_palette();
        let mut fb = Framebuffer::new();
        v.render(&palette, &mut fb);

        // Maintenant latch et render à nouveau
        let mut ram = vec![0u16; 0x100];
        ram[0] = 0x8805; // x=5, xgrow=1, idx=1
        ram[1] = 0x07FF; // y=-1, ygrow=0, idx=0
        ram[2] = 0x6A85; // flip=3, color=0x0A, pri=1, offs_hi=0x05
        ram[3] = 0x1234; // offs_lo=0x1234
        ram[4] = 0x0610; // width=3 (×16=48px), height=0x10 (16px)
        v.latch_sprites(&ram);

        let mut fb2 = Framebuffer::new();
        v.render(&palette, &mut fb2);

        // Les deux framebuffers sont différents (le second a le sprite)
        assert_ne!(fb.crc32(), fb2.crc32());
    }
}
