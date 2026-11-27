//! pgm-gfx — vidéo IGS023 : palette, décodage tuiles, RAM/registres, tilemaps fond/texte, liste et dessin des sprites, composition.
#![forbid(unsafe_code)]

pub mod decode;
pub mod palette;
pub mod render;
pub mod sprite_draw;
pub mod sprite_list;
pub mod sprite_zoom;
pub mod tilemap;
pub mod video;

#[cfg(test)]
mod tests {
    #[test]
    fn smoke() {
        assert_eq!(2 + 2, 4);
    }
}
