//! pgm-cart — romsets, chargement zip/dossier/parent, régions, déchiffrement IGS027A, configuration pgm.toml.
#![forbid(unsafe_code)]

pub mod config;
pub mod error;

#[cfg(test)]
mod tests {
    #[test]
    fn smoke() {
        assert_eq!(2 + 2, 4);
    }
}
