//! pgm-gfx — sprites zoomés (port de igs023_video.cpp l.167-398, 537-562).
//!
//! license:BSD-3-Clause
//! copyright-holders:Roberto Zanchetta
//! source:ref/mame-pgm/igs023_video.cpp (lignes 167-398, 537-562)

use crate::sprite_draw::{draw_sprite_new_basic, get_sprite_pix};
use crate::video::{Clip, SpriteCursor, Video};

/// Dessine une ligne de sprite avec zoom X.
#[allow(clippy::too_many_arguments)]
fn draw_sprite_line(
    roms: &crate::video::GfxRoms,
    c: &mut SpriteCursor,
    wide: i32,
    mut row: Option<(&mut [u16], &mut [u8])>,
    clip: &Clip,
    xzoom: u32,
    xgrow: bool,
    flip: u8,
    xpos: i32,
    pri: u8,
    realxsize: i32,
    palt: u32,
) {
    let mut xoffset = 0;
    let mut xcntdraw = 0;

    for _xcnt in 0..wide {
        let msk = roms.sprmask[c.boffset as usize % roms.sprmask.len()];

        for x in 0..16 {
            if ((msk >> (x & 31)) & 1) == 0 {
                // Pixel opaque : lire la couleur et dessiner
                let pix = get_sprite_pix(roms, c);
                let srcdat = pix as u16 + (palt * 32) as u16;

                if let Some((dest, destpri)) = &mut row {
                    let xzoombit = ((xzoom >> (xoffset & 31)) & 1) == 1;
                    xoffset += 1;

                    if xzoombit && xgrow {
                        // Double cette colonne
                        let x1 = if flip & 1 == 0 {
                            xpos + xcntdraw
                        } else {
                            xpos + realxsize - xcntdraw
                        };
                        pgm_draw_pix(x1, pri, dest, destpri, clip, srcdat);

                        xcntdraw += 1;

                        let x2 = if flip & 1 == 0 {
                            xpos + xcntdraw
                        } else {
                            xpos + realxsize - xcntdraw
                        };
                        pgm_draw_pix(x2, pri, dest, destpri, clip, srcdat);

                        xcntdraw += 1;
                    } else if xzoombit && !xgrow {
                        // Sauter cette colonne
                    } else {
                        // Colonne normale
                        let x = if flip & 1 == 0 {
                            xpos + xcntdraw
                        } else {
                            xpos + realxsize - xcntdraw
                        };
                        pgm_draw_pix(x, pri, dest, destpri, clip, srcdat);

                        xcntdraw += 1;
                    }
                }
            } else {
                // Pixel transparent : ne pas lire la couleur, juste avancer
                let xzoombit = ((xzoom >> (xoffset & 31)) & 1) == 1;
                xoffset += 1;
                if xzoombit && xgrow {
                    xcntdraw += 2;
                } else if xzoombit && !xgrow {
                    // Sauter
                } else {
                    xcntdraw += 1;
                }
            }
        }

        c.boffset += 1;
    }
}

/// Dessine un pixel avec gestion de priorité.
fn pgm_draw_pix(x: i32, pri: u8, dest: &mut [u16], destpri: &mut [u8], clip: &Clip, srcdat: u16) {
    if x >= clip.min_x && x <= clip.max_x {
        if pri == 0 {
            // Sprite pri=0 : dessine si pas de sprite déjà posé
            if (destpri[x as usize] & 1) == 0 {
                dest[x as usize] = srcdat;
            }
        } else {
            // Sprite pri!=0 : dessine si pas de sprite et pas de fond
            if (destpri[x as usize] & 1) == 0 && (destpri[x as usize] & 2) == 0 {
                dest[x as usize] = srcdat;
            }
        }
        destpri[x as usize] |= 1;
    }
}

/// Dessine un sprite complet avec zoom.
#[allow(clippy::too_many_arguments)]
pub fn draw_sprite_new_zoomed(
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
    xzoom: u32,
    xgrow: bool,
    yzoom: u32,
    ygrow: bool,
    pri: u8,
) {
    // Initialiser le curseur à partir de l'offset du sprite (c.boffset = offs en entrée)
    let offs = c.boffset;
    c.aoffset = ((roms.sprmask[(offs + 1) as usize % roms.sprmask.len()] as u32) << 16)
        | (roms.sprmask[offs as usize % roms.sprmask.len()] as u32);
    c.aoffset >>= 2;
    c.abit = 0;
    c.boffset = offs + 2;

    // Précalculer la taille réelle en Y
    let mut ycnt = 0;
    let mut realysize = 0;
    while ycnt < high {
        let yzoombit = ((yzoom >> (ycnt & 31)) & 1) == 1;
        if yzoombit && ygrow {
            realysize += 2;
        } else if yzoombit && !ygrow {
            // Sauter
        } else {
            realysize += 1;
        }
        ycnt += 1;
    }
    realysize -= 1;

    // Précalculer la taille réelle en X
    let mut xcnt = 0;
    let mut realxsize = 0;
    while xcnt < wide * 16 {
        let xzoombit = ((xzoom >> (xcnt & 31)) & 1) == 1;
        if xzoombit && xgrow {
            realxsize += 2;
        } else if xzoombit && !xgrow {
            // Sauter
        } else {
            realxsize += 1;
        }
        xcnt += 1;
    }
    realxsize -= 1;

    // Dessiner ligne par ligne
    ycnt = 0;
    let mut ycntdraw = 0;

    while ycnt < high {
        let yzoombit = ((yzoom >> (ycnt & 31)) & 1) == 1;

        if yzoombit && ygrow {
            // Double cette ligne : sauvegarder les pointeurs, dessiner deux fois
            let temp_aoffset = c.aoffset;
            let temp_abit = c.abit;
            let temp_boffset = c.boffset;

            let ydrawpos = if flip & 2 == 0 {
                ypos + ycntdraw
            } else {
                ypos + realysize - ycntdraw
            };

            if ydrawpos >= clip.min_y && ydrawpos <= clip.max_y {
                let row = Some((
                    &mut bitmap[ydrawpos as usize * 448..(ydrawpos + 1) as usize * 448],
                    &mut pribm[ydrawpos as usize * 448..(ydrawpos + 1) as usize * 448],
                ));
                draw_sprite_line(
                    roms, c, wide, row, clip, xzoom, xgrow, flip, xpos, pri, realxsize, palt,
                );
            } else {
                // Hors écran : consommer les données sans dessiner
                draw_sprite_line(
                    roms, c, wide, None, clip, xzoom, xgrow, flip, xpos, pri, realxsize, palt,
                );
            }

            ycntdraw += 1;

            // Restaurer les pointeurs pour redessiner la même ligne
            c.aoffset = temp_aoffset;
            c.abit = temp_abit;
            c.boffset = temp_boffset;

            let ydrawpos2 = if flip & 2 == 0 {
                ypos + ycntdraw
            } else {
                ypos + realysize - ycntdraw
            };

            if ydrawpos2 >= clip.min_y && ydrawpos2 <= clip.max_y {
                let row = Some((
                    &mut bitmap[ydrawpos2 as usize * 448..(ydrawpos2 + 1) as usize * 448],
                    &mut pribm[ydrawpos2 as usize * 448..(ydrawpos2 + 1) as usize * 448],
                ));
                draw_sprite_line(
                    roms, c, wide, row, clip, xzoom, xgrow, flip, xpos, pri, realxsize, palt,
                );
            } else {
                // Hors écran : consommer les données sans dessiner
                draw_sprite_line(
                    roms, c, wide, None, clip, xzoom, xgrow, flip, xpos, pri, realxsize, palt,
                );

                if flip & 2 == 0 {
                    if ydrawpos2 >= clip.max_y {
                        return;
                    }
                } else {
                    if ydrawpos2 < clip.min_y {
                        return;
                    }
                }
            }

            ycntdraw += 1;
        } else if yzoombit && !ygrow {
            // Sauter cette ligne : consommer les données sans dessiner
            draw_sprite_line(
                roms, c, wide, None, clip, xzoom, xgrow, flip, xpos, pri, realxsize, palt,
            );
        } else {
            // Ligne normale
            let ydrawpos = if flip & 2 == 0 {
                ypos + ycntdraw
            } else {
                ypos + realysize - ycntdraw
            };

            if ydrawpos >= clip.min_y && ydrawpos <= clip.max_y {
                let row = Some((
                    &mut bitmap[ydrawpos as usize * 448..(ydrawpos + 1) as usize * 448],
                    &mut pribm[ydrawpos as usize * 448..(ydrawpos + 1) as usize * 448],
                ));
                draw_sprite_line(
                    roms, c, wide, row, clip, xzoom, xgrow, flip, xpos, pri, realxsize, palt,
                );
            } else {
                // Hors écran : consommer les données sans dessiner
                draw_sprite_line(
                    roms, c, wide, None, clip, xzoom, xgrow, flip, xpos, pri, realxsize, palt,
                );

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

            ycntdraw += 1;
        }

        ycnt += 1;
    }
}

/// Dessine tous les sprites de la liste (de la dernière à la première).
pub fn draw_sprites(roms: &crate::video::GfxRoms, v: &Video, bitmap: &mut [u16], pribm: &mut [u8]) {
    let clip = Clip {
        min_x: 0,
        max_x: 447,
        min_y: 0,
        max_y: 223,
    };

    // De la dernière entrée à la première (MAME l.537-562)
    for i in (0..v.sprites.len()).rev() {
        let sprite = &v.sprites[i];
        let mut c = SpriteCursor {
            aoffset: 0,
            abit: 0,
            boffset: sprite.offs,
        };

        if sprite.xzoom == 0 && sprite.yzoom == 0 {
            draw_sprite_new_basic(
                roms,
                &mut c,
                sprite.width as i32,
                sprite.height as i32,
                sprite.x,
                sprite.y,
                sprite.color,
                sprite.flip,
                bitmap,
                pribm,
                &clip,
                sprite.pri,
            );
        } else {
            draw_sprite_new_zoomed(
                roms,
                &mut c,
                sprite.width as i32,
                sprite.height as i32,
                sprite.x,
                sprite.y,
                sprite.color,
                sprite.flip,
                bitmap,
                pribm,
                &clip,
                sprite.xzoom,
                sprite.xgrow,
                sprite.yzoom,
                sprite.ygrow,
                sprite.pri,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::video::{GfxRoms, Sprite};
    use std::sync::Arc;

    fn make_test_roms() -> GfxRoms {
        // B (sprmask) : 0x100 mots à 0xFFFF sauf les valeurs de test
        let mut sprmask = vec![0xFFFFu16; 0x100];
        sprmask[0] = 0x0010; // pixel 4 transparent (bit 4 set)
        sprmask[1] = 0; // tous opaques -> aoffset = 4
        sprmask[2] = 0x0000; // 16 pixels opaques
        sprmask[3] = 0x0000; // 16 pixels opaques

        // A (sprcol) : mots à 0, puis les valeurs de test
        let mut sprcol = vec![0u16; 0x100];
        for k in 0..6 {
            // A[4 + k] = (3k+1) | (3k+2) << 5 | (3k+3) << 10
            let p1 = 3 * k + 1;
            let p2 = 3 * k + 2;
            let p3 = 3 * k + 3;
            sprcol[4 + k] = (p1 as u16) | ((p2 as u16) << 5) | ((p3 as u16) << 10);
        }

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
    fn sprite_zoom_x_skip_column() {
        let roms = make_test_roms();
        let (mut bitmap, mut pribm) = make_bitmap();
        let clip = clip_screen();

        // xzoom = 1 -> bit 0 à 1 -> colonne 0 sautée (xgrow=false)
        // realxsize = 14 (16 pixels - 2 car colonnes 0 et 15 sautées ? Non, juste 16-1=15... vérifions)
        // En fait : xzoom=1 -> bit 0 à 1. Pour chaque pixel source i, si bit(i & 31) est à 1 et !xgrow -> sauter.
        // Donc pixels sources 0, 32, ... sont sautés. Avec wide=1 (16 pixels), seul le pixel 0 est sauté.
        // realxsize = 15 - 1 = 14 (car on compte de 0 à 14)

        let mut c = SpriteCursor {
            aoffset: 0,
            abit: 0,
            boffset: 0,
        };

        draw_sprite_new_zoomed(
            &roms,
            &mut c,
            1,
            1,
            100,
            50,
            1, // palette 1 -> offset 32
            0,
            &mut bitmap,
            &mut pribm,
            &clip,
            1,     // xzoom = 1 (bit 0 à 1)
            false, // xgrow = false
            0,     // yzoom = 0
            false, // ygrow = false
            0,     // pri = 0
        );

        // Pixel source 0 sauté -> pixel source 1 (pen 2) en x=100
        assert_eq!(bitmap[50 * 448 + 100], 0x22); // pen 2 + palette 32 = 34 = 0x22

        // Pixel source 15 (pen 16) en x=114
        assert_eq!(bitmap[50 * 448 + 114], 0x30); // pen 16 + 32 = 48 = 0x30
    }

    #[test]
    fn sprite_zoom_x_grow_column() {
        let roms = make_test_roms();
        let (mut bitmap, mut pribm) = make_bitmap();
        let clip = clip_screen();

        // xzoom = 1 -> bit 0 à 1 -> colonne 0 doublée (xgrow=true)
        let mut c = SpriteCursor {
            aoffset: 0,
            abit: 0,
            boffset: 0,
        };

        draw_sprite_new_zoomed(
            &roms,
            &mut c,
            1,
            1,
            100,
            50,
            1, // palette 1 -> offset 32
            0,
            &mut bitmap,
            &mut pribm,
            &clip,
            1,     // xzoom = 1 (bit 0 à 1)
            true,  // xgrow = true
            0,     // yzoom = 0
            false, // ygrow = false
            0,     // pri = 0
        );

        // Pixel source 0 doublé -> en x=100 et x=101 (pen 1 + 32 = 33 = 0x21)
        assert_eq!(bitmap[50 * 448 + 100], 0x21);
        assert_eq!(bitmap[50 * 448 + 101], 0x21);

        // Pixel source 1 en x=102 (pen 2 + 32 = 34 = 0x22)
        assert_eq!(bitmap[50 * 448 + 102], 0x22);

        // Pixel source 15 en x=116 (pen 16 + 32 = 48 = 0x30)
        assert_eq!(bitmap[50 * 448 + 116], 0x30);
    }

    #[test]
    fn sprite_zoom_x_flip() {
        let roms = make_test_roms();
        let (mut bitmap, mut pribm) = make_bitmap();
        let clip = clip_screen();

        // xzoom = 1, flip=1 -> pixel source 0 sauté, pixel source 1 en x=xpos+realxsize-0
        let mut c = SpriteCursor {
            aoffset: 0,
            abit: 0,
            boffset: 0,
        };

        draw_sprite_new_zoomed(
            &roms,
            &mut c,
            1,
            1,
            100,
            50,
            1, // palette 1 -> offset 32
            1, // flip=1 (X)
            &mut bitmap,
            &mut pribm,
            &clip,
            1,     // xzoom = 1 (bit 0 à 1)
            false, // xgrow = false
            0,     // yzoom = 0
            false, // ygrow = false
            0,     // pri = 0
        );

        // Pixel source 1 (pen 2 + 32 = 34 = 0x22) en x=100+14-0=114
        assert_eq!(bitmap[50 * 448 + 114], 0x22);

        // Pixel source 15 (pen 16 + 32 = 48 = 0x30) en x=100+14-14=100
        assert_eq!(bitmap[50 * 448 + 100], 0x30);
    }

    #[test]
    fn sprite_zoom_y_grow_line() {
        let roms = make_test_roms();
        let (mut bitmap, mut pribm) = make_bitmap();
        let clip = clip_screen();

        // yzoom = 1 -> bit 0 à 1 -> ligne 0 doublée (ygrow=true)
        let mut c = SpriteCursor {
            aoffset: 0,
            abit: 0,
            boffset: 0,
        };

        draw_sprite_new_zoomed(
            &roms,
            &mut c,
            1,
            1,
            100,
            50,
            1, // palette 1 -> offset 32
            0,
            &mut bitmap,
            &mut pribm,
            &clip,
            0,     // xzoom = 0
            false, // xgrow = false
            1,     // yzoom = 1 (bit 0 à 1)
            true,  // ygrow = true
            0,     // pri = 0
        );

        // Ligne 0 doublée -> en y=50 et y=51
        assert_eq!(bitmap[50 * 448 + 100], 0x21); // pen 1 + 32 = 33 = 0x21
        assert_eq!(bitmap[51 * 448 + 100], 0x21);

        // Pixel source 15 en x=115, y=51 (pen 16 + 32 = 48 = 0x30)
        assert_eq!(bitmap[51 * 448 + 115], 0x30);
    }

    #[test]
    fn sprite_zoom_y_skip_line() {
        let roms = make_test_roms();
        let (mut bitmap, mut pribm) = make_bitmap();
        let clip = clip_screen();

        // yzoom = 1 -> bit 0 à 1 -> ligne 0 sautée (ygrow=false), high=2
        let mut c = SpriteCursor {
            aoffset: 0,
            abit: 0,
            boffset: 0,
        };

        draw_sprite_new_zoomed(
            &roms,
            &mut c,
            1,
            2, // high=2 (deux lignes de données)
            100,
            50,
            1, // palette 1 -> offset 32
            0,
            &mut bitmap,
            &mut pribm,
            &clip,
            0,     // xzoom = 0
            false, // xgrow = false
            1,     // yzoom = 1 (bit 0 à 1)
            false, // ygrow = false
            0,     // pri = 0
        );

        // Ligne 0 sautée -> ligne 1 des données en y=50
        // Pixel source de la ligne 1 : pen 17 (3*5+2) + 32 = 49 = 0x31
        assert_eq!(bitmap[50 * 448 + 100], 0x31);
    }

    #[test]
    fn draw_sprites_order() {
        let roms = make_test_roms();
        let (mut bitmap, mut pribm) = make_bitmap();

        // Deux sprites identiques sauf palette : sprites[0] palette 1, sprites[1] palette 3
        // Même position, sans zoom -> le DERNIER de la liste est dessiné en premier et bloque l'autre
        let v = Video {
            videoram: vec![0; 0x4000],
            videoregs: vec![0; 0x8000],
            sprites: vec![
                Sprite {
                    x: 100,
                    y: 50,
                    width: 1,
                    height: 1,
                    color: 1, // palette 1 -> offset 32
                    offs: 0,
                    ..Default::default()
                },
                Sprite {
                    x: 100,
                    y: 50,
                    width: 1,
                    height: 1,
                    color: 3, // palette 3 -> offset 96
                    offs: 0,
                    ..Default::default()
                },
            ],
            roms: Arc::new(roms.clone()),
            layer_mask: 7,
            work_bitmap: Vec::new(),
            work_pri: Vec::new(),
        };

        draw_sprites(&roms, &v, &mut bitmap, &mut pribm);

        // Le dernier sprite (palette 3) est dessiné en premier -> bloque le premier
        assert_eq!(bitmap[50 * 448 + 100], 0x61); // pen 1 + palette 96 = 97 = 0x61
    }
}
