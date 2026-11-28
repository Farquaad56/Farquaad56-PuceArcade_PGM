//! pgm-core — Machine, ordonnanceur (68000 maître), interruptions, trame, audio, savestates, débogage.
#![forbid(unsafe_code)]

pub mod audio;
pub mod events;
pub mod host68k;
pub mod machine;
pub mod sched;

#[cfg(test)]
pub use crate::machine::testutil;
