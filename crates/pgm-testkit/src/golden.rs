//! Comparateur d'images golden : PNG de MAME contre trame émulateur.
//!
//! Les snapshots MAME du PGM font 448x224 (zone visible complète).

use std::io::{BufReader, Write};
use std::path::Path;

use pgm_common::{Framebuffer, SCREEN_H, SCREEN_W};

/// Résultat d'une comparaison de frames.
#[derive(Debug)]
pub struct Diff {
    /// Nombre de pixels différents.
    pub different: usize,
    /// Nombre total de pixels comparés.
    pub total: usize,
    /// Position (x,y) du premier pixel différent, ou None si identiques.
    pub first: Option<(usize, usize)>,
}

impl Diff {
    /// Ratio de pixels différents (0.0 = identique, 1.0 = tout différent).
    pub fn ratio(&self) -> f64 {
        self.different as f64 / self.total as f64
    }
}

/// Charge un PNG et retourne (largeur, hauteur, pixels en 0x00RRGGBB).
pub fn load_png_rgb(path: &Path) -> Result<(usize, usize, Vec<u32>), String> {
    let file = std::fs::File::open(path)
        .map_err(|e| format!("ouverture de {} : {}", path.display(), e))?;
    let buf_reader = BufReader::new(file);
    let decoder = png::Decoder::new(buf_reader);

    let mut reader = decoder
        .read_info()
        .map_err(|e| format!("lecture PNG de {} : {}", path.display(), e))?;
    let info = reader.info();
    let width = info.width as usize;
    let height = info.height as usize;

    // Déterminer le nombre d'octets par pixel selon le type de couleur
    let bytes_per_pixel = match info.color_type {
        png::ColorType::Rgb => 3,
        png::ColorType::Rgba => 4,
        other => return Err(format!("type de couleur PNG non supporté : {:?}", other)),
    };

    let row_bytes = width * bytes_per_pixel;
    let mut pixels = Vec::with_capacity(width * height);
    let mut row_buf = vec![0u8; row_bytes];

    for _ in 0..height {
        reader
            .read_row(&mut row_buf)
            .map_err(|e| format!("lecture ligne PNG : {}", e))?;
        for x in 0..width {
            let offset = x * bytes_per_pixel;
            let r = row_buf[offset] as u32;
            let g = row_buf[offset + 1] as u32;
            let b = row_buf[offset + 2] as u32;
            // Alpha ignoré (offset+3 pour RGBA)
            pixels.push((r << 16) | (g << 8) | b);
        }
    }

    Ok((width, height, pixels))
}

/// Compare une trame émulateur avec un golden. Retourne Err si taille incorrecte.
pub fn diff_frame(fb: &Framebuffer, golden: &[u32], w: usize, h: usize) -> Result<Diff, String> {
    if w != SCREEN_W || h != SCREEN_H {
        return Err(format!("taille golden {}x{}, attendu 448x224", w, h));
    }

    let total = w * h;
    if fb.pixels.len() != total || golden.len() != total {
        return Err("longueur de pixels incorrecte".to_string());
    }

    let mut different = 0usize;
    let mut first: Option<(usize, usize)> = None;

    for y in 0..h {
        for x in 0..w {
            let idx = y * w + x;
            if fb.pixels[idx] != golden[idx] {
                different += 1;
                if first.is_none() {
                    first = Some((x, y));
                }
            }
        }
    }

    Ok(Diff {
        different,
        total,
        first,
    })
}

/// Écrit une image de différence au format PPM : pixels identiques en gris, différents en rouge.
pub fn write_diff_ppm(fb: &Framebuffer, golden: &[u32], path: &Path) -> std::io::Result<()> {
    let w = SCREEN_W;
    let h = SCREEN_H;

    let mut f = std::fs::File::create(path)?;
    writeln!(f, "P6")?;
    writeln!(f, "{} {}", w, h)?;
    writeln!(f, "255")?;

    for y in 0..h {
        for x in 0..w {
            let idx = y * w + x;
            if fb.pixels[idx] == golden[idx] {
                // Identique : gris (128,128,128)
                f.write_all(&[128u8, 128, 128])?;
            } else {
                // Différent : rouge (255,0,0)
                f.write_all(&[255u8, 0, 0])?;
            }
        }
    }

    Ok(())
}

/// Chemin du répertoire golden pour un jeu donné.
pub fn golden_dir(game: &str) -> std::path::PathBuf {
    // env!("CARGO_MANIFEST_DIR") = crates/pgm-testkit/
    // ../.. = racine du dépôt
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    manifest_dir
        .join("../..")
        .join("tests-data/golden")
        .join(game)
}

/// Rotation de l'image MAME par rapport au framebuffer natif.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rot {
    /// Image MAME dans la même orientation que le framebuffer (448×224).
    Rot0,
    /// Image MAME tournée de 270° horaire (224×448) — jeux ROT270.
    Rot270,
}

/// Compare le framebuffer natif 448×224 à un PNG MAME avec rotation.
///
/// - `Rot::Rot0` : PNG attendu en 448×224, pixel (x,y) du FB = pixel (x,y) du PNG.
/// - `Rot::Rot270` : PNG attendu en 224×448, le pixel natif (x,y) est au point
///   (y, 447-x) du PNG (rotation horaire de 270° : (x,y) -> (y, w-1-x), contrat JAMMA §rotate).
pub fn diff_frame_rot(fb: &Framebuffer, png_path: &Path, rot: Rot) -> Result<Diff, String> {
    let (png_w, png_h, png_pixels) = load_png_rgb(png_path)?;

    match rot {
        Rot::Rot0 => {
            if png_w != SCREEN_W || png_h != SCREEN_H {
                return Err(format!(
                    "PNG {}x{} avec Rot0 : attendu 448x224",
                    png_w, png_h
                ));
            }
            diff_frame(fb, &png_pixels, png_w, png_h)
        }
        Rot::Rot270 => {
            if png_w != SCREEN_H || png_h != SCREEN_W {
                return Err(format!(
                    "PNG {}x{} avec Rot270 : attendu 224x448",
                    png_w, png_h
                ));
            }

            // Comparer pixel par pixel en appliquant la rotation inverse.
            // Pixel natif (x,y) -> PNG (y, 447-x).
            let total = SCREEN_W * SCREEN_H;
            if fb.pixels.len() != total || png_pixels.len() != total {
                return Err("longueur de pixels incorrecte".to_string());
            }

            let mut different = 0usize;
            let mut first: Option<(usize, usize)> = None;

            for y in 0..SCREEN_H {
                for x in 0..SCREEN_W {
                    let fb_idx = y * SCREEN_W + x;
                    // Rotation inverse : PNG (y, w-1-x) -> FB (x, y)
                    let png_x = y;
                    let png_y = SCREEN_W - 1 - x;
                    let png_idx = png_y * png_w + png_x;

                    if fb.pixels[fb_idx] != png_pixels[png_idx] {
                        different += 1;
                        if first.is_none() {
                            first = Some((x, y));
                        }
                    }
                }
            }

            Ok(Diff {
                different,
                total,
                first,
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    fn temp_path(name: &str) -> PathBuf {
        let dir = std::env::temp_dir();
        let path = dir.join(format!("cps-testkit-{}", name));
        let _ = fs::remove_file(&path);
        path
    }

    /// Écrit un PNG 2x2 avec des couleurs connues.
    fn write_test_png(path: &Path) {
        let file = std::fs::File::create(path).unwrap();
        let mut encoder = png::Encoder::new(file, 2, 2);
        encoder.set_color(png::ColorType::Rgb);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().unwrap();

        // Pixel (0,0): rouge, (1,0): vert, (0,1): bleu, (1,1): blanc
        let row = [255u8, 0, 0, 0, 255, 0, 0, 0, 255, 255, 255, 255];
        writer.write_image_data(&row).unwrap();
    }

    #[test]
    fn load_png_roundtrip() {
        let path = temp_path("roundtrip.png");
        write_test_png(&path);

        let (w, h, pixels) = load_png_rgb(&path).expect("load_png_rgb failed");
        assert_eq!(w, 2);
        assert_eq!(h, 2);
        assert_eq!(pixels.len(), 4);

        // Pixel (0,0): rouge
        assert_eq!(pixels[0], 0x00FF0000);
        // Pixel (1,0): vert
        assert_eq!(pixels[1], 0x0000FF00);
        // Pixel (0,1): bleu
        assert_eq!(pixels[2], 0x000000FF);
        // Pixel (1,1): blanc
        assert_eq!(pixels[3], 0x00FFFFFF);

        let _ = fs::remove_file(&path);
    }

    #[test]
    fn diff_frame_identical() {
        let fb = Framebuffer::new();
        let golden = fb.pixels.clone();
        let result = diff_frame(&fb, &golden, SCREEN_W, SCREEN_H).expect("diff failed");
        assert_eq!(result.different, 0);
        assert_eq!(result.total, 448 * 224);
        assert_eq!(result.first, None);
        assert_eq!(result.ratio(), 0.0);
    }

    #[test]
    fn diff_frame_single_pixel() {
        let mut fb = Framebuffer::new();
        let golden = fb.pixels.clone();

        // Modifier un pixel spécifique : (50, 100)
        let idx = 100 * SCREEN_W + 50;
        fb.pixels[idx] = 0x00FF0000;

        let result = diff_frame(&fb, &golden, SCREEN_W, SCREEN_H).expect("diff failed");
        assert_eq!(result.different, 1);
        assert_eq!(result.first, Some((50, 100)));
    }

    #[test]
    fn diff_frame_wrong_size() {
        let fb = Framebuffer::new();
        let golden = vec![0u32; 100 * 100];
        let result = diff_frame(&fb, &golden, 100, 100);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("448x224"));
    }

    #[test]
    fn write_diff_ppm_creates_file() {
        let fb = Framebuffer::new();
        let golden = fb.pixels.clone();
        let path = temp_path("diff.ppm");

        write_diff_ppm(&fb, &golden, &path).expect("write failed");
        assert!(path.exists());

        // Vérifier la taille : header + 448*224*3 octets de données
        let metadata = fs::metadata(&path).unwrap();
        // Header "P6\n448 224\n255\n" = 15 bytes
        assert_eq!(metadata.len(), 15 + (SCREEN_W * SCREEN_H * 3) as u64);

        let _ = fs::remove_file(&path);
    }

    #[test]
    fn golden_dir_returns_correct_path() {
        let path = golden_dir("ghouls2");
        // On Windows the separator is backslash, on Unix it's slash.
        // Check that the last component is correct regardless of separator.
        assert_eq!(path.file_name().unwrap(), "ghouls2");
        assert_eq!(path.parent().unwrap().file_name().unwrap(), "golden");
    }

    /// Écrit un PNG 448×224 noir (Rot0).
    fn write_black_png_448x224(path: &Path) {
        let file = std::fs::File::create(path).unwrap();
        let mut encoder = png::Encoder::new(file, 448, 224);
        encoder.set_color(png::ColorType::Rgb);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().unwrap();
        let data = vec![0u8; 448 * 224 * 3];
        writer.write_image_data(&data).unwrap();
    }

    /// Écrit un PNG 224×448 noir (Rot270).
    fn write_black_png_224x448(path: &Path) {
        let file = std::fs::File::create(path).unwrap();
        let mut encoder = png::Encoder::new(file, 224, 448);
        encoder.set_color(png::ColorType::Rgb);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().unwrap();
        let data = vec![0u8; 224 * 448 * 3];
        writer.write_image_data(&data).unwrap();
    }

    /// Écrit un PNG 224×448 noir sauf pixel (0, 447) rouge.
    fn write_rotated_red_pixel_png(path: &Path) {
        let file = std::fs::File::create(path).unwrap();
        let mut encoder = png::Encoder::new(file, 224, 448);
        encoder.set_color(png::ColorType::Rgb);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().unwrap();
        let mut data = vec![0u8; 224 * 448 * 3];
        // Pixel (0, 447) rouge : ligne 447, pixel 0 -> offset 447*224*3 + 0*3
        let offset = 447 * 224 * 3;
        data[offset] = 255; // R
        writer.write_image_data(&data).unwrap();
    }

    #[test]
    fn diff_frame_rot_identical() {
        let fb = Framebuffer::new();
        let path = temp_path("rot-identical.png");
        write_black_png_448x224(&path);
        let result = diff_frame_rot(&fb, &path, Rot::Rot0).expect("diff failed");
        assert_eq!(result.different, 0);
        assert_eq!(result.ratio(), 0.0);
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn diff_frame_rot270_identical() {
        // Framebuffer avec pixel (0,0) rouge, reste noir.
        let mut fb = Framebuffer::new();
        fb.pixels[0] = 0x00FF0000;

        // PNG Rot270 : pixel natif (0,0) -> PNG (0, 447).
        let path = temp_path("rot270-identical.png");
        write_rotated_red_pixel_png(&path);
        let result = diff_frame_rot(&fb, &path, Rot::Rot270).expect("diff failed");
        assert_eq!(result.different, 0);
        assert_eq!(result.ratio(), 0.0);
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn diff_frame_rot270_single_pixel() {
        // Framebuffer avec pixel (0,0) rouge, reste noir.
        let mut fb = Framebuffer::new();
        fb.pixels[0] = 0x00FF0000;

        // PNG Rot270 tout noir -> pixel (0,0) différent.
        let path = temp_path("rot270-diff.png");
        write_black_png_224x448(&path);
        let result = diff_frame_rot(&fb, &path, Rot::Rot270).expect("diff failed");
        assert_eq!(result.different, 1);
        assert_eq!(result.first, Some((0, 0)));
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn diff_frame_rot_wrong_size_rot270() {
        let fb = Framebuffer::new();
        let path = temp_path("wrong-size-rot270.png");
        write_black_png_448x224(&path);
        let result = diff_frame_rot(&fb, &path, Rot::Rot270);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("attendu 224x448"));
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn diff_frame_rot_wrong_size_rot0() {
        let fb = Framebuffer::new();
        let path = temp_path("wrong-size-rot0.png");
        write_black_png_224x448(&path);
        let result = diff_frame_rot(&fb, &path, Rot::Rot0);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("attendu 448x224"));
        let _ = fs::remove_file(&path);
    }
}
