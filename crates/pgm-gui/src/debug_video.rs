//! Débogage vidéo et son (T504) : registres IGS023/ICS2115/protection, palette, tuiles.
//! spec: docs/spec/02-video-igs023.md §Registres §Palette

use pgm_core::Machine;
use pgm_gfx::video::{REG_BG_SCROLLX, REG_BG_SCROLLY, REG_TX_SCROLLX, REG_TX_SCROLLY, REG_ZOOM};
use puce_jamma::debug::DebugImage;

pub const LAYER_NAMES: [&str; 3] = ["Fond", "Sprites", "Texte"];

fn hex4(v: u16) -> String {
    format!("{v:04X}")
}

fn hex8(v: u32) -> String {
    format!("{v:08X}")
}

pub fn registers(m: &Machine) -> Vec<(String, Vec<(String, String)>)> {
    let v = &m.bus.video;

    // IGS023 : défilements fond/texte, zoom table, nombre de sprites
    let bg_scroll_x = hex4(v.videoregs_r(REG_BG_SCROLLX));
    let bg_scroll_y = hex4(v.videoregs_r(REG_BG_SCROLLY));
    let tx_scroll_x = hex4(v.videoregs_r(REG_TX_SCROLLX));
    let tx_scroll_y = hex4(v.videoregs_r(REG_TX_SCROLLY));

    let zoom_entries: Vec<(String, String)> = (0..16)
        .map(|i| {
            let val = v.videoregs_r(REG_ZOOM + i);
            (format!("zoom[{i}]"), hex4(val))
        })
        .collect();

    let mut igs023 = vec![
        ("bg_scroll_x".into(), bg_scroll_x),
        ("bg_scroll_y".into(), bg_scroll_y),
        ("tx_scroll_x".into(), tx_scroll_x),
        ("tx_scroll_y".into(), tx_scroll_y),
        ("sprite_count".into(), v.sprites.len().to_string()),
    ];
    igs023.extend(zoom_entries);

    // Sprites : 8 premières entrées (x, y, taille, palette, zoom)
    let sprites: Vec<(String, String)> = v
        .sprites
        .iter()
        .take(8)
        .enumerate()
        .map(|(i, s)| {
            (
                format!("sprite[{i}]"),
                format!(
                    "x={:>4} y={:>3} w={} h={} pal={} zoom_x=0x{:X} zoom_y=0x{:X}",
                    s.x, s.y, s.width, s.height, s.color, s.xzoom, s.yzoom
                ),
            )
        })
        .collect();

    // ICS2115 : voix actives et 8 premières voix jouant
    let sound = &m.bus.sound;
    let chip = &sound.chip.chip;
    let active_osc = chip.active_osc;
    let mut ics_entries: Vec<(String, String)> =
        vec![("active_voices".into(), active_osc.to_string())];

    for i in 0..8 {
        if i < active_osc && chip.voice[i as usize].on {
            let voice = &chip.voice[i as usize];
            ics_entries.push((
                format!("voice[{i}]"),
                format!(
                    "addr=0x{:X} fc={} vol={} pan={}",
                    voice.regs[1] | ((voice.regs[2] & 0xFF) << 8),
                    voice.regs[0],
                    voice.regs[4],
                    voice.regs[5]
                ),
            ));
        }
    }

    // Protection (Cave) : valuekey, valueresponse, dernière commande
    let prot = &m.bus.prot;
    let protection = match prot {
        pgm_prot::Protection::None => vec![("type".into(), "none".to_string())],
        pgm_prot::Protection::CaveSim(sim) => vec![
            ("valuekey".into(), hex4(sim.valuekey)),
            ("valueresponse".into(), hex8(sim.valueresponse)),
            ("last_cmd".into(), format!("0x{:X}", sim.lastcommand)),
        ],
        pgm_prot::Protection::Asic3(asic) => vec![
            ("reg".into(), format!("0x{:X}", asic.reg)),
            ("hold".into(), hex4(asic.hold)),
            ("region".into(), asic.region.to_string()),
        ],
        pgm_prot::Protection::Killbld(k) => vec![
            ("cmd".into(), format!("0x{:X}", k.igs025.kb_cmd)),
            ("hold".into(), hex4(k.igs025.kb_prot_hold)),
            ("igs022_sp".into(), k.igs022.stack_ptr.to_string()),
        ],
        pgm_prot::Protection::Drgw2(chip) => vec![
            ("cmd".into(), format!("0x{:X}", chip.kb_cmd)),
            ("hold".into(), hex4(chip.kb_prot_hold)),
            ("hilo".into(), hex4(chip.kb_prot_hilo)),
        ],
    };

    // Son : latches, Z80 halt
    let sound_group = vec![
        ("latch0".into(), hex4(sound.latch[0] as u16)),
        ("latch1".into(), hex4(sound.latch[1] as u16)),
        ("latch2".into(), hex4(sound.latch[2] as u16)),
        ("z80_halt".into(), sound.halted.to_string()),
    ];

    // RTC : date
    let rtc = &m.bus.rtc;
    let (year, month, day, _dow, hour, min, sec) = rtc.date;
    let rtc_group = vec![(
        "date".into(),
        format!(
            "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
            year, month, day, hour, min, sec
        ),
    )];

    vec![
        ("IGS023".into(), igs023),
        ("Sprites".into(), sprites),
        ("ICS2115".into(), ics_entries),
        ("Protection".into(), protection),
        ("Son".into(), sound_group),
        ("RTC".into(), rtc_group),
    ]
}

pub fn images(m: &Machine) -> Vec<DebugImage> {
    let mut imgs = vec![];

    // Palette : 32 × 72 cases de 8 px = 0x900 couleurs (256 × 576 pixels)
    let palette_img = build_palette_image(&m.bus.palette);
    imgs.push(palette_img);

    // Tuiles texte : planche 64 × 64 tuiles 8×8 avec la palette texte 0
    let tx_tiles = build_text_tile_sheet(m);
    imgs.push(tx_tiles);

    // Tuiles fond : 32 × 16 tuiles 32×32, palette fond 0
    let bg_tiles = build_bg_tile_sheet(m);
    imgs.push(bg_tiles);

    imgs
}

fn build_palette_image(palette_ram: &[u16]) -> DebugImage {
    // 32 colonnes × 72 lignes de cases de 8 px = 256 × 576 pixels
    let cols = 32;
    let rows = 72;
    let cell_size = 8;
    let width = (cols * cell_size) as u32;
    let height = (rows * cell_size) as u32;

    let mut pixels = vec![0u32; (width * height) as usize];

    for pen in 0..0x900 {
        let col = pen % cols;
        let row = pen / cols;
        let x = col * cell_size;
        let y = row * cell_size;

        let color = pgm_gfx::palette::pen_to_rgb(palette_ram, pen as u16);

        for dy in 0..cell_size {
            for dx in 0..cell_size {
                let px = (x + dx) as usize;
                let py = (y + dy) as usize;
                pixels[py * cols as usize * cell_size as usize + px] = color;
            }
        }
    }

    DebugImage {
        name: "Palette".into(),
        width,
        height,
        pixels,
    }
}

fn build_text_tile_sheet(m: &Machine) -> DebugImage {
    // 64 × 64 tuiles texte de 8×8 px = 512 × 512 pixels
    let tiles_x = 64;
    let tiles_y = 64;
    let tile_size: usize = 8;
    let width = (tiles_x * tile_size) as u32;
    let height = (tiles_y * tile_size) as u32;

    let mut pixels = vec![0u32; (width * height) as usize];

    // Palette texte : offset 0x800 dans la palette RAM
    let tx_palette_offset: u16 = 0x800;
    let roms = &m.bus.video.roms;

    for ty in 0..tiles_y {
        for tx in 0..tiles_x {
            let tile_code = (ty * tiles_x + tx) as u32;
            let x_base = tx * tile_size;
            let y_base = ty * tile_size;

            for py in 0..tile_size {
                for px in 0..tile_size {
                    let pen =
                        pgm_gfx::decode::tx_pixel(&roms.tiles, tile_code, px as u32, py as u32);
                    let color = if pen == 15 {
                        // Pen 15 transparent -> noir pour la planche
                        0x000000u32
                    } else {
                        pgm_gfx::palette::pen_to_rgb(&m.bus.palette, tx_palette_offset + pen as u16)
                    };

                    let x = x_base + px;
                    let y = y_base + py;
                    pixels[y * tiles_x * tile_size + x] = color;
                }
            }
        }
    }

    DebugImage {
        name: "Tuiles texte".into(),
        width,
        height,
        pixels,
    }
}

fn build_bg_tile_sheet(m: &Machine) -> DebugImage {
    // 32 × 16 tuiles fond de 32×32 px = 1024 × 512 pixels
    let tiles_x = 32;
    let tiles_y = 16;
    let tile_size: usize = 32;
    let width = (tiles_x * tile_size) as u32;
    let height = (tiles_y * tile_size) as u32;

    let mut pixels = vec![0u32; (width * height) as usize];

    // Palette fond : offset 0x0 dans la palette RAM
    let roms = &m.bus.video.roms;

    for ty in 0..tiles_y {
        for tx in 0..tiles_x {
            let tile_code = (ty * tiles_x + tx) as u32;
            let x_base = tx * tile_size;
            let y_base = ty * tile_size;

            for py in 0..tile_size {
                for px in 0..tile_size {
                    let pen =
                        pgm_gfx::decode::bg_pixel(&roms.tiles, tile_code, px as u32, py as u32);
                    let color = if pen == 31 {
                        // Pen 31 transparent -> noir pour la planche
                        0x000000u32
                    } else {
                        pgm_gfx::palette::pen_to_rgb(&m.bus.palette, pen as u16)
                    };

                    let x = x_base + px;
                    let y = y_base + py;
                    pixels[y * tiles_x * tile_size + x] = color;
                }
            }
        }
    }

    DebugImage {
        name: "Tuiles fond".into(),
        width,
        height,
        pixels,
    }
}

#[cfg(test)]
mod tests {
    use crate::board::tests::synthetic_board;
    use puce_jamma::board::JammaBoard;
    use puce_jamma::debug::BoardDebug;

    #[test]
    fn debug_images_palette() {
        let mut b = synthetic_board();
        // Définir palette[0x3FF] = rouge pur (0x7C00)
        b.machine.bus.palette[0x3FF] = 0x7C00;

        let imgs = b.images();
        assert_eq!(imgs.len(), 3);
        assert_eq!(imgs[0].name, "Palette");
        assert_eq!((imgs[0].width, imgs[0].height), (256, 576));

        // Case 0x3FF : ligne 0x3FF/32 = 31, colonne 0x3FF%32 = 31
        let cell_x = 31 * 8;
        let cell_y = 31 * 8;
        // Pixel dans la case doit être rouge (0xFF0000)
        let pixel_idx = (cell_y as usize) * 256 + cell_x;
        assert_eq!(imgs[0].pixels[pixel_idx], 0xFF0000);
    }

    #[test]
    fn debug_images_tile_sheets() {
        let b = synthetic_board();
        let imgs = b.images();
        assert_eq!(imgs[1].name, "Tuiles texte");
        assert_eq!((imgs[1].width, imgs[1].height), (512, 512));
        assert_eq!(imgs[2].name, "Tuiles fond");
        assert_eq!((imgs[2].width, imgs[2].height), (1024, 512));
    }

    #[test]
    fn debug_layer_names() {
        let b = synthetic_board();
        let names = b.layer_names();
        assert_eq!(names, vec!["Fond", "Sprites", "Texte"]);
    }

    #[test]
    fn layer_mask_zero_hides_all_layers() {
        let mut b = synthetic_board();
        // Définir palette[0x3FF] (background pen) à une couleur distinctive
        b.machine.bus.palette[0x3FF] = 0x7C00; // rouge

        // Masquer toutes les couches -> framebuffer doit être uniformément la couleur du pen 0x3FF
        b.set_layer_mask(0);
        b.run_frame();

        let fb = b.video().pixels;
        // Tous les pixels doivent être rouges (0xFF0000)
        for &p in fb.iter() {
            assert_eq!(p, 0xFF0000, "pixel non uniforme: {:#X}", p);
        }
    }
}
