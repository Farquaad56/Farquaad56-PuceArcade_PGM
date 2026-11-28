//! pgm-cart — romsets, chargement zip/dossier/parent, régions, déchiffrement IGS027A, configuration pgm.toml.
#![forbid(unsafe_code)]

pub mod config;
pub mod crypt;
pub mod crypt_igs025;
pub mod error;
pub mod game;
pub mod regions;
pub mod romset;
#[allow(clippy::all)]
#[rustfmt::skip]
pub mod romsets_data;
#[allow(clippy::all)]
#[rustfmt::skip]
pub mod crypt_tables;
pub mod source;

#[cfg(test)]
mod tests {
    #[test]
    fn smoke() {
        assert_eq!(2 + 2, 4);
    }
}
