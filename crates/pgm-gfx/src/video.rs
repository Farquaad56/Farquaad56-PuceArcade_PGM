//! pgm-gfx — état vidéo IGS023 : ROM graphiques, RAM vidéo, registres, liste de sprites.
//!
//! Mémoires (spec 02 §Mémoires) :
//! - videoram : 0x4000 mots (bg 0x800, tx 0x1000, rowscroll 0x800)
//! - videoregs : 0x8000 mots (zoom table, scroll bg/tx)

use std::sync::Arc;

/// ROMs graphiques IGS023.
#[derive(Clone, Debug, Default)]
pub struct GfxRoms {
    pub tiles: Vec<u8>,
    pub sprcol: Vec<u16>,
    pub sprmask: Vec<u16>,
}

impl GfxRoms {
    /// Construit à partir des régions ROM brutes.
    /// sprcol/sprmask : u16 petit-boutistes (mot k = b[2k] | b[2k+1] << 8).
    pub fn from_regions(tiles: Vec<u8>, sprcol: &[u8], sprmask: &[u8]) -> GfxRoms {
        let sprcol_words = bytes_to_words(sprcol);
        let sprmask_words = bytes_to_words(sprmask);
        GfxRoms {
            tiles,
            sprcol: sprcol_words,
            sprmask: sprmask_words,
        }
    }
}

fn bytes_to_words(bytes: &[u8]) -> Vec<u16> {
    let mut words = Vec::with_capacity(bytes.len() / 2);
    for i in (0..bytes.len()).step_by(2) {
        let lo = bytes[i] as u16;
        let hi = bytes[i + 1] as u16;
        words.push(lo | (hi << 8));
    }
    words
}

/// Entrée de sprite IGS023.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Sprite {
    pub x: i32,
    pub y: i32,
    pub xgrow: bool,
    pub ygrow: bool,
    pub xzoom: u32,
    pub yzoom: u32,
    pub color: u32,
    pub offs: u32,
    pub width: u32,
    pub height: u32,
    pub flip: u8,
    pub pri: u8,
}

/// Curseur de dessin sprite (état de travail, non sauvegardé).
#[derive(Clone, Debug)]
pub struct SpriteCursor {
    pub aoffset: u32,
    pub abit: u8,
    pub boffset: u32,
}

/// Rectangle de clip (écran : 0..=447, 0..=223).
#[derive(Clone, Debug)]
pub struct Clip {
    pub min_x: i32,
    pub max_x: i32,
    pub min_y: i32,
    pub max_y: i32,
}

/// État vidéo complet IGS023.
#[derive(Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Video {
    /// RAM vidéo : 0x4000 mots (bg 0x800, tx 0x1000, rowscroll 0x800).
    pub videoram: Vec<u16>,
    /// Registres vidéo : 0x8000 mots.
    pub videoregs: Vec<u16>,
    /// Liste de sprites (copiée à chaque VBLANK).
    pub sprites: Vec<Sprite>,
    /// ROMs graphiques (non sérialisées, rechargées après save/load).
    #[cfg_attr(feature = "serde", serde(skip))]
    pub roms: Arc<GfxRoms>,
    /// Masque de couches : bit0=fond, bit1=sprites, bit2=texte. Défaut 7 (tout affiché).
    pub layer_mask: u32,
    /// Bitmaps de travail de `render` (pens, priorités), réutilisés d'une trame à l'autre (T700).
    #[cfg_attr(feature = "serde", serde(skip))]
    pub work_bitmap: Vec<u16>,
    #[cfg_attr(feature = "serde", serde(skip))]
    pub work_pri: Vec<u8>,
}

impl Video {
    /// Crée un état vidéo avec les ROMs graphiques données.
    pub fn new(roms: Arc<GfxRoms>) -> Self {
        let mut v = Video {
            videoram: vec![0; 0x4000],
            videoregs: vec![0; 0x8000],
            sprites: Vec::new(),
            roms,
            layer_mask: 7,
            work_bitmap: Vec::new(),
            work_pri: Vec::new(),
        };
        v.reset();
        v
    }

    /// Réinitialise RAM et registres à zéro, vide la liste de sprites.
    pub fn reset(&mut self) {
        for w in self.videoram.iter_mut() {
            *w = 0;
        }
        for w in self.videoregs.iter_mut() {
            *w = 0;
        }
        self.sprites.clear();
    }

    /// Relie de nouvelles ROMs graphiques (après chargement d'état).
    pub fn relink(&mut self, roms: Arc<GfxRoms>) {
        self.roms = roms;
    }

    // --- Accès RAM vidéo ---

    /// Lecture mot de la RAM vidéo (décalage w 0..0x3FFF).
    pub fn videoram_r(&self, w: usize) -> u16 {
        let w = w & 0x3FFF;
        if w < 0x2000 {
            self.bg(w)
        } else if w < 0x3800 {
            self.tx(w)
        } else {
            self.videoram[w]
        }
    }

    /// Écriture mot dans la RAM vidéo.
    /// bg/tx : mot entier (pas de COMBINE_DATA). rowscroll+ : COMBINE_DATA.
    pub fn videoram_w(&mut self, w: usize, data: u16, uds: bool, lds: bool) {
        let w = w & 0x3FFF;
        if w < 0x3800 && pgm_common::experiment::experiment("BYTEWR_COMBINE") {
            // variante Q-BYTEWR (T701) : COMBINE_DATA sur bg/tx
            let a = if w < 0x2000 {
                w & 0x7FF
            } else {
                0x2000 + (w & 0xFFF)
            };
            self.videoram[a] = pgm_common::combine_data(self.videoram[a], data, uds, lds);
        } else if w < 0x2000 {
            // bg : miroir ×4, mot entier (Q-BYTEWR)
            self.videoram[w & 0x7FF] = data;
        } else if w < 0x3800 {
            // tx : miroir, mot entier
            self.videoram[0x2000 + (w & 0xFFF)] = data;
        } else {
            // rowscroll et au-delà : COMBINE_DATA
            let addr = w;
            if uds && lds {
                self.videoram[addr] = data;
            } else if uds {
                let old = self.videoram[addr];
                self.videoram[addr] = (old & 0x00FF) | ((data << 8) & 0xFF00);
            } else if lds {
                let old = self.videoram[addr];
                self.videoram[addr] = (old & 0xFF00) | (data & 0x00FF);
            }
        }
    }

    // --- Accès registres vidéo ---

    /// Lecture mot des registres vidéo.
    pub fn videoregs_r(&self, w: usize) -> u16 {
        let w = w & 0x7FFF;
        self.videoregs[w]
    }

    /// Écriture mot dans les registres vidéo (COMBINE_DATA).
    pub fn videoregs_w(&mut self, w: usize, data: u16, uds: bool, lds: bool) {
        let w = w & 0x7FFF;
        if uds && lds {
            self.videoregs[w] = data;
        } else if uds {
            let old = self.videoregs[w];
            self.videoregs[w] = (old & 0x00FF) | ((data << 8) & 0xFF00);
        } else if lds {
            let old = self.videoregs[w];
            self.videoregs[w] = (old & 0xFF00) | (data & 0x00FF);
        }
    }

    // --- Accesseurs de vue ---

    /// Tuile fond à l'indice i (miroir 0x800).
    pub fn bg(&self, i: usize) -> u16 {
        self.videoram[i & 0x7FF]
    }

    /// Tuile texte à l'indice i (miroir 0x1000).
    pub fn tx(&self, i: usize) -> u16 {
        self.videoram[0x2000 + (i & 0xFFF)]
    }

    /// Défilement par ligne à l'ordonnée y.
    pub fn rowscroll(&self, y: usize) -> u16 {
        self.videoram[0x3800 + y]
    }
}

// Constantes d'indices de registres (spec 02 §Mémoires).
pub const REG_ZOOM: usize = 0x800;
pub const REG_BG_SCROLLY: usize = 0x1000;
pub const REG_BG_SCROLLX: usize = 0x1800;
pub const REG_TX_SCROLLY: usize = 0x2800;
pub const REG_TX_SCROLLX: usize = 0x3000;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gfxroms_from_regions_little_endian() {
        let roms = GfxRoms::from_regions(vec![], &[0x34, 0x12, 0x78, 0x56], &[]);
        assert_eq!(roms.sprcol, vec![0x1234u16, 0x5678]);
    }

    #[test]
    fn video_new_layer_mask_default() {
        let roms = Arc::new(GfxRoms::default());
        let v = Video::new(roms);
        assert_eq!(v.layer_mask, 7);
    }

    #[test]
    fn video_reset_clears_all() {
        let roms = Arc::new(GfxRoms::default());
        let mut v = Video::new(roms);
        // Écrire quelque chose
        v.videoram_w(0x10, 0xFFFF, true, true);
        v.videoregs_w(REG_BG_SCROLLY, 0xAAAA, true, true);
        v.sprites.push(Sprite {
            x: 10,
            ..Default::default()
        });
        // Reset
        v.reset();
        assert_eq!(v.bg(0), 0);
        assert_eq!(v.videoregs_r(REG_BG_SCROLLY), 0);
        assert!(v.sprites.is_empty());
    }

    #[test]
    fn video_relink() {
        let roms1 = Arc::new(GfxRoms {
            tiles: vec![1],
            sprcol: vec![],
            sprmask: vec![],
        });
        let mut v = Video::new(roms1.clone());
        assert_eq!(v.roms.tiles, vec![1]);
        let roms2 = Arc::new(GfxRoms {
            tiles: vec![2],
            sprcol: vec![],
            sprmask: vec![],
        });
        v.relink(roms2);
        assert_eq!(v.roms.tiles, vec![2]);
    }

    #[test]
    fn videoram_bg_mirror_write() {
        let roms = Arc::new(GfxRoms::default());
        let mut v = Video::new(roms);
        // Écriture bg : mot entier, miroir ×4
        v.videoram_w(0x0805, 0xAAAA, true, true);
        assert_eq!(v.bg(5), 0xAAAA);
        // Lecture via adresse miroir
        assert_eq!(v.videoram_r(0x1805), 0xAAAA);
    }

    #[test]
    fn videoram_tx_mirror_write() {
        let roms = Arc::new(GfxRoms::default());
        let mut v = Video::new(roms);
        // Écriture tx : mot entier, strobes ignorés
        v.videoram_w(0x2001, 0x1234, false, true);
        assert_eq!(v.tx(1), 0x1234);
        // Lecture via adresse miroir
        assert_eq!(v.videoram_r(0x3001), 0x1234);
    }

    #[test]
    fn videoram_rowscroll_combine_data() {
        let roms = Arc::new(GfxRoms::default());
        let mut v = Video::new(roms);
        // rowscroll : COMBINE_DATA (strobes)
        v.videoram_w(0x3800, 0xFFFF, true, true);
        assert_eq!(v.rowscroll(0), 0xFFFF);
        // Écriture octet bas seulement
        v.videoram_w(0x3800, 0x0000, true, false);
        assert_eq!(v.rowscroll(0), 0x00FF);
    }

    #[test]
    fn videoregs_write_read() {
        let roms = Arc::new(GfxRoms::default());
        let mut v = Video::new(roms);
        // Écriture mot entier
        v.videoregs_w(REG_BG_SCROLLY, 0x0123, true, true);
        assert_eq!(v.videoregs_r(REG_BG_SCROLLY), 0x0123);
    }

    #[test]
    fn videoregs_address_mask() {
        let roms = Arc::new(GfxRoms::default());
        let mut v = Video::new(roms);
        // Adresse masquée à 0x7FFF
        v.videoregs_w(0x9000, 5, true, true);
        assert_eq!(v.videoregs[REG_BG_SCROLLY], 5);
    }

    #[test]
    fn videoram_address_mask() {
        let roms = Arc::new(GfxRoms::default());
        let mut v = Video::new(roms);
        // Adresse masquée à 0x3FFF : 0x4010 -> 0x10 (bg region)
        v.videoram_w(0x4010, 0xBEEF, true, true);
        assert_eq!(v.bg(0x10), 0xBEEF);
    }
}
