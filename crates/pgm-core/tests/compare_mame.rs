//! T701 — outil d'enquête : pour un jeu et une trame, écrit côte à côte natif | golden MAME | différence
//! dans target/compare/<jeu>_f<trame>.png (différence : pixels différents en rouge sur l'image native assombrie).
//! `$env:PGM_GAME="py2k2"; $env:PGM_FRAME="3000"; cargo test --release -p pgm-core --test compare_mame -- --ignored --nocapture`
mod common;

use pgm_testkit::golden::{golden_dir, Rot};
use std::path::Path;

const W: usize = 448;
const H: usize = 224;

/// Lit un PNG RGB(A) 8 bits ; renvoie (largeur, hauteur, pixels 0x00RRGGBB).
fn read_png(path: &Path) -> (usize, usize, Vec<u32>) {
    let dec = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(path).unwrap()));
    let mut r = dec.read_info().unwrap();
    let mut buf = vec![0; r.output_buffer_size().unwrap()];
    let info = r.next_frame(&mut buf).unwrap();
    let ch = info.color_type.samples();
    let px = buf[..info.buffer_size()]
        .chunks(ch)
        .map(|c| ((c[0] as u32) << 16) | ((c[1] as u32) << 8) | c[2] as u32)
        .collect();
    (info.width as usize, info.height as usize, px)
}

/// Ramène une capture ROT270 (224 × 448) en 448 × 224 (repère du framebuffer natif).
fn unrotate(w: usize, h: usize, px: &[u32], rot: Rot) -> Vec<u32> {
    match rot {
        Rot::Rot0 => px.to_vec(),
        Rot::Rot270 => {
            assert_eq!((w, h), (H, W));
            let mut out = vec![0; W * H];
            for y in 0..H {
                for x in 0..W {
                    // ROT270 : le pixel natif (x, y) est affiché en (y, W - 1 - x)
                    out[y * W + x] = px[(W - 1 - x) * w + y];
                }
            }
            out
        }
    }
}

fn write_rgb(path: &Path, w: usize, h: usize, px: &[u32]) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let f = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut enc = png::Encoder::new(f, w as u32, h as u32);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    let data: Vec<u8> = px
        .iter()
        .flat_map(|&p| [(p >> 16) as u8, (p >> 8) as u8, p as u8])
        .collect();
    enc.write_header().unwrap().write_image_data(&data).unwrap();
}

#[test]
#[ignore] // outil : PGM_GAME, PGM_FRAME
fn compare_mame() {
    let game = std::env::var("PGM_GAME").unwrap_or_else(|_| "espgal".into());
    let frame: u64 = std::env::var("PGM_FRAME")
        .ok()
        .and_then(|f| f.parse().ok())
        .unwrap_or(1500);
    let golden = golden_dir(&game).join(format!("f{frame:06}.png"));
    if !golden.exists() {
        println!("golden absent : {}", golden.display());
        return;
    }
    let Some(mut m) = common::try_machine(&game) else {
        return;
    };
    for _ in 0..frame {
        m.run_frame();
    }
    let native = m.framebuffer().pixels.clone();
    let info = pgm_cart::romset::find_game(&game).unwrap();
    let rot = if info.rotation == 270 {
        Rot::Rot270
    } else {
        Rot::Rot0
    };
    let (gw, gh, gpx) = read_png(&golden);
    let gold = unrotate(gw, gh, &gpx, rot);
    let mut out = vec![0u32; 3 * W * H];
    let mut ndiff = 0;
    for y in 0..H {
        for x in 0..W {
            let (a, b) = (native[y * W + x], gold[y * W + x]);
            out[y * 3 * W + x] = a;
            out[y * 3 * W + W + x] = b;
            out[y * 3 * W + 2 * W + x] = if a != b {
                ndiff += 1;
                0xFF0000
            } else {
                (a >> 2) & 0x3F3F3F
            };
        }
    }
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(format!("../../target/compare/{game}_f{frame:06}.png"));
    write_rgb(&path, 3 * W, H, &out);
    println!(
        "{game} trame {frame} : {ndiff} pixels différents ({:.4} %) -> {}",
        100.0 * ndiff as f64 / (W * H) as f64,
        path.display()
    );
}
