//! pgm-gfx — dessin des sprites sans zoom (port de igs023_video.cpp l.105-165, 401-534).
//!
//! license:BSD-3-Clause
//! copyright-holders:Roberto Zanchetta
//! source:ref/mame-pgm/igs023_video.cpp (lignes 105-165, 401-534)

use crate::video::{Clip, SpriteCursor};

/// Extrait un pixel de 5 bits des données de couleur du sprite.
/// Avance le curseur (abit/aoffset).
pub fn get_sprite_pix(roms: &crate::video::GfxRoms, c: &mut SpriteCursor) -> u8 {
    let a = roms.sprcol[c.aoffset as usize % roms.sprcol.len()];
    let srcdat = ((a >> c.abit) & 0x1F) as u8;
    c.abit += 5; // 5 bits par pixel, 3 pixels par mot ; 15 bits utilisés
    if c.abit >= 15 {
        c.aoffset += 1;
        c.abit = 0;
    }
    srcdat
}

/// Dessine un pixel avec gestion de priorité (sprite pri=0).
fn pgm_draw_pix_nopri(x: i32, dest: &mut [u16], destpri: &mut [u8], clip: &Clip, srcdat: u16) {
    if x >= clip.min_x && x <= clip.max_x {
        if (destpri[x as usize] & 1) == 0 {
            dest[x as usize] = srcdat;
        }
        destpri[x as usize] |= 1;
    }
}

/// Dessine un pixel avec gestion de priorité (sprite pri!=0).
fn pgm_draw_pix_pri(x: i32, dest: &mut [u16], destpri: &mut [u8], clip: &Clip, srcdat: u16) {
    if x >= clip.min_x && x <= clip.max_x {
        if (destpri[x as usize] & 1) == 0 && (destpri[x as usize] & 2) == 0 {
            dest[x as usize] = srcdat;
        }
        destpri[x as usize] |= 1;
    }
}

/// Dessine une ligne de sprite sans zoom.
#[allow(clippy::too_many_arguments)]
fn draw_sprite_line_basic(
    roms: &crate::video::GfxRoms,
    c: &mut SpriteCursor,
    wide: i32,
    mut row: Option<(&mut [u16], &mut [u8])>,
    clip: &Clip,
    flip: u8,
    xpos: i32,
    pri: u8,
    realxsize: i32,
    palt: u32,
) {
    let mut xcntdraw = 0;

    for _xcnt in 0..wide {
        let mut msk = roms.sprmask[c.boffset as usize % roms.sprmask.len()];

        for _x in 0..16 {
            if (msk & 1) == 0 {
                // Pixel opaque : lire la couleur et dessiner
                let pix = get_sprite_pix(roms, c);
                let srcdat = pix as u16 + (palt * 32) as u16;

                if let Some((dest, destpri)) = &mut row {
                    let xdrawpos = if flip & 1 == 0 {
                        xpos + xcntdraw
                    } else {
                        xpos + realxsize - xcntdraw
                    };

                    if pri == 0 {
                        pgm_draw_pix_nopri(xdrawpos, dest, destpri, clip, srcdat);
                    } else {
                        pgm_draw_pix_pri(xdrawpos, dest, destpri, clip, srcdat);
                    }

                    xcntdraw += 1;
                }
            } else {
                // Pixel transparent : ne pas lire la couleur, juste avancer
                xcntdraw += 1;
            }

            msk >>= 1;
        }

        c.boffset += 1;
    }
}

/// Dessine un sprite complet sans zoom.
#[allow(clippy::too_many_arguments)]
pub fn draw_sprite_new_basic(
    roms: &crate::video::GfxRoms,
    c: &mut SpriteCursor,
    wide: i32,
    high: i32,
    xpos: i32,
    ypos: i32,
    palt: u32,
    flip: u8,
    bitmap: &mut [u16],
    pribm: &mut [u8],
    clip: &Clip,
    pri: u8,
) {
    // Initialiser le curseur à partir de l'offset du sprite (c.boffset = offs en entrée)
    let offs = c.boffset;
    c.aoffset = ((roms.sprmask[(offs + 1) as usize % roms.sprmask.len()] as u32) << 16)
        | (roms.sprmask[offs as usize % roms.sprmask.len()] as u32);
    c.aoffset >>= 2;
    c.abit = 0;
    c.boffset = offs + 2;

    let realysize = high - 1;
    let realxsize = (wide * 16) - 1;

    // Dessiner ligne par ligne
    for ycnt in 0..high {
        let ydrawpos = if flip & 2 == 0 {
            ypos + ycnt
        } else {
            ypos + realysize - ycnt
        };

        if ydrawpos >= clip.min_y && ydrawpos <= clip.max_y {
            // Ligne à l'écran : dessiner
            let row = Some((
                &mut bitmap[ydrawpos as usize * 448..(ydrawpos + 1) as usize * 448],
                &mut pribm[ydrawpos as usize * 448..(ydrawpos + 1) as usize * 448],
            ));
            draw_sprite_line_basic(roms, c, wide, row, clip, flip, xpos, pri, realxsize, palt);
        } else {
            // Ligne hors écran : consommer les données sans dessiner
            draw_sprite_line_basic(roms, c, wide, None, clip, flip, xpos, pri, realxsize, palt);

            // Retours anticipés (MAME l.517-528)
            if flip & 2 == 0 {
                if ydrawpos >= clip.max_y {
                    return;
                }
            } else {
                if ydrawpos < clip.min_y {
                    return;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::video::GfxRoms;

    fn make_test_roms() -> GfxRoms {
        // B (sprmask) : 0x100 mots à 0xFFFF sauf B[0]=0x0010, B[1]=0, B[2]=0xFFFC, B[3]=0xFFFE
        let mut sprmask = vec![0xFFFFu16; 0x100];
        sprmask[0] = 0x0010; // pixel 4 opaque (bit 4)
        sprmask[1] = 0; // tous opaques
        sprmask[2] = 0xFFFC; // pixels 0 et 1 opaques, le reste transparent
        sprmask[3] = 0xFFFE; // pixel 0 opaque

        // A (sprcol) : 0x100 mots à 0, A[4]=0x14E3 (pixels 3,7,5)
        let mut sprcol = vec![0u16; 0x100];
        sprcol[4] = 0x14E3; // bits 0-4: pixel 3=3, bits 5-9: pixel 7=7, bits 10-14: pixel 5=5

        GfxRoms {
            tiles: vec![],
            sprcol,
            sprmask,
        }
    }

    fn make_bitmap() -> (Vec<u16>, Vec<u8>) {
        let bitmap = vec![0x3FFu16; 448 * 224];
        let pribm = vec![0u8; 448 * 224];
        (bitmap, pribm)
    }

    fn clip_screen() -> Clip {
        Clip {
            min_x: 0,
            max_x: 447,
            min_y: 0,
            max_y: 223,
        }
    }

    #[test]
    fn sprite_basic_draw() {
        let roms = make_test_roms();
        let (mut bitmap, mut pribm) = make_bitmap();
        let clip = clip_screen();

        // Sprite : wide=1, palette=2, c.boffset=0
        let mut c = SpriteCursor {
            aoffset: 0,
            abit: 0,
            boffset: 0,
        };

        draw_sprite_new_basic(
            &roms,
            &mut c,
            1,
            1,
            10,
            20,
            2,
            0,
            &mut bitmap,
            &mut pribm,
            &clip,
            0,
        );

        // Pixel 3 en x=10 (pen 3 + palette 2*32 = 67 = 0x43)
        assert_eq!(bitmap[20 * 448 + 10], 0x43);
        // Pixel 7 en x=11 (pen 7 + 64 = 71 = 0x47)
        assert_eq!(bitmap[20 * 448 + 11], 0x47);
        // Pixel 5 en x=12 (pen 5 + 64 = 69 = 0x45) — mais B[2] a pixels 0,1 opaques seulement
        // Donc pixel 5 est transparent -> reste 0x3FF
        assert_eq!(bitmap[20 * 448 + 12], 0x3FF);

        // Priorités : 1 aux deux points dessinés, 0 ailleurs
        assert_eq!(pribm[20 * 448 + 10], 1);
        assert_eq!(pribm[20 * 448 + 11], 1);
        assert_eq!(pribm[20 * 448 + 12], 0);

        // Après dessin : c.aoffset=4, c.abit=10 (2 pixels lus = 10 bits)
        assert_eq!(c.aoffset, 4);
        assert_eq!(c.abit, 10);
    }

    #[test]
    fn sprite_two_lines() {
        let roms = make_test_roms();
        let (mut bitmap, mut pribm) = make_bitmap();
        let clip = clip_screen();

        let mut c = SpriteCursor {
            aoffset: 0,
            abit: 0,
            boffset: 0,
        };

        draw_sprite_new_basic(
            &roms,
            &mut c,
            1,
            2,
            10,
            20,
            2,
            0,
            &mut bitmap,
            &mut pribm,
            &clip,
            0,
        );

        // Ligne 0 : pixels 3,7 en x=10,11 (comme test précédent)
        assert_eq!(bitmap[20 * 448 + 10], 0x43);
        assert_eq!(bitmap[20 * 448 + 11], 0x47);

        // Ligne 1 : pixel 5 en x=10 (pen 5 + 64 = 69 = 0x45) — B[3] a pixel 0 opaque
        assert_eq!(bitmap[21 * 448 + 10], 0x45);
    }

    #[test]
    fn sprite_flip_y() {
        let roms = make_test_roms();
        let (mut bitmap, mut pribm) = make_bitmap();
        let clip = clip_screen();

        let mut c = SpriteCursor {
            aoffset: 0,
            abit: 0,
            boffset: 0,
        };

        draw_sprite_new_basic(
            &roms,
            &mut c,
            1,
            2,
            10,
            20,
            2,
            2, // flip=2 (Y)
            &mut bitmap,
            &mut pribm,
            &clip,
            0,
        );

        // Flip Y : ligne 0 des données en y = ypos + realysize - 0 = 20 + 1 = 21
        // Ligne 1 des données en y = 20 + 1 - 1 = 20
        assert_eq!(bitmap[21 * 448 + 10], 0x43); // ligne 0 -> y=21
        assert_eq!(bitmap[20 * 448 + 10], 0x45); // ligne 1 (pixel 5) -> y=20
    }

    #[test]
    fn sprite_offscreen_top() {
        let roms = make_test_roms();
        let (mut bitmap, mut pribm) = make_bitmap();
        let clip = clip_screen();

        let mut c = SpriteCursor {
            aoffset: 0,
            abit: 0,
            boffset: 0,
        };

        draw_sprite_new_basic(
            &roms,
            &mut c,
            1,
            2,
            10,
            -1,
            2,
            0, // ypos=-1, high=2
            &mut bitmap,
            &mut pribm,
            &clip,
            0,
        );

        // Ligne 0 hors écran (y=-1) : consommée sans dessin
        // Ligne 1 en y=0 : pixel 5 -> 0x45
        assert_eq!(bitmap[10], 0x45);
    }

    #[test]
    fn sprite_priority_higher() {
        let roms = make_test_roms();
        let clip = clip_screen();

        // Scénario A : pri existante = 2, sprite pri=1 -> ne dessine pas
        {
            let (mut bitmap, mut pribm) = make_bitmap();
            pribm[20 * 448 + 10] = 2;

            let mut c = SpriteCursor {
                aoffset: 0,
                abit: 0,
                boffset: 0,
            };
            draw_sprite_new_basic(
                &roms,
                &mut c,
                1,
                1,
                10,
                20,
                2,
                0,
                &mut bitmap,
                &mut pribm,
                &clip,
                1,
            );

            // Bitmap inchangé (0x3FF), pri devient 3 (2|1)
            assert_eq!(bitmap[20 * 448 + 10], 0x3FF);
            assert_eq!(pribm[20 * 448 + 10], 3);
        }

        // Scénario B : pri existante = 2, sprite pri=0 -> dessine
        {
            let (mut bitmap, mut pribm) = make_bitmap();
            pribm[20 * 448 + 10] = 2;

            let mut c = SpriteCursor {
                aoffset: 0,
                abit: 0,
                boffset: 0,
            };
            draw_sprite_new_basic(
                &roms,
                &mut c,
                1,
                1,
                10,
                20,
                2,
                0,
                &mut bitmap,
                &mut pribm,
                &clip,
                0,
            );

            // Dessiné (0x43), pri devient 3
            assert_eq!(bitmap[20 * 448 + 10], 0x43);
            assert_eq!(pribm[20 * 448 + 10], 3);
        }
    }

    #[test]
    fn sprite_priority_already_set() {
        let roms = make_test_roms();
        let (mut bitmap, mut pribm) = make_bitmap();
        let clip = clip_screen();

        // Priorité déjà posée par un autre sprite
        pribm[20 * 448 + 10] = 1;

        let mut c = SpriteCursor {
            aoffset: 0,
            abit: 0,
            boffset: 0,
        };

        draw_sprite_new_basic(
            &roms,
            &mut c,
            1,
            1,
            10,
            20,
            2,
            0,
            &mut bitmap,
            &mut pribm,
            &clip,
            0,
        );

        // Rien dessiné à ce point (pri&1 != 0)
        assert_eq!(bitmap[20 * 448 + 10], 0x3FF);
    }

    #[test]
    fn sprite_clip_right() {
        let roms = make_test_roms();
        let (mut bitmap, mut pribm) = make_bitmap();
        let clip = clip_screen();

        let mut c = SpriteCursor {
            aoffset: 0,
            abit: 0,
            boffset: 0,
        };

        draw_sprite_new_basic(
            &roms,
            &mut c,
            1,
            1,
            446,
            20,
            2,
            0, // xpos=446
            &mut bitmap,
            &mut pribm,
            &clip,
            0,
        );

        // Seul x=446 et x=447 dessinés (x=448 hors écran)
        assert_eq!(bitmap[20 * 448 + 446], 0x43);
        assert_eq!(bitmap[20 * 448 + 447], 0x47);
    }

    #[test]
    fn sprite_flip_x() {
        let roms = make_test_roms();
        let (mut bitmap, mut pribm) = make_bitmap();
        let clip = clip_screen();

        let mut c = SpriteCursor {
            aoffset: 0,
            abit: 0,
            boffset: 0,
        };

        draw_sprite_new_basic(
            &roms,
            &mut c,
            1,
            1,
            25,
            20,
            2,
            1, // flip=1 (X)
            &mut bitmap,
            &mut pribm,
            &clip,
            0,
        );

        // Flip X : pixel 0 en x = xpos + realxsize - 0 = 25 + 15 = 40
        // Pixel 1 en x = 25 + 15 - 1 = 39
        assert_eq!(bitmap[20 * 448 + 40], 0x43);
        assert_eq!(bitmap[20 * 448 + 39], 0x47);
    }

    #[test]
    fn sprite_clip_left() {
        let roms = make_test_roms();
        let (mut bitmap, mut pribm) = make_bitmap();
        let clip = clip_screen();

        let mut c = SpriteCursor {
            aoffset: 0,
            abit: 0,
            boffset: 0,
        };

        draw_sprite_new_basic(
            &roms,
            &mut c,
            1,
            1,
            -1,
            20,
            2,
            0, // xpos=-1
            &mut bitmap,
            &mut pribm,
            &clip,
            0,
        );

        // Pixel 0 en x = -1 + 0 = -1 (hors écran)
        // Pixel 1 en x = -1 + 1 = 0 (sur l'écran) -> pen 7 + 64 = 71 = 0x47
        assert_eq!(bitmap[20 * 448], 0x47);
    }
}
