//! pgm-core — Machine, ordonnanceur (68000 maître), interruptions, trame, audio, savestates, débogage.
#![forbid(unsafe_code)]

pub mod audio;
pub mod debug;
pub mod events;
pub mod host68k;
pub mod machine;
pub mod machine_cfg;
pub mod sched;
pub mod state;

// Public API constants
pub const FRAME_HZ: f64 = pgm_common::FRAME_HZ;
pub const AUDIO_HZ: u32 = 33_075;

// Re-exports for convenience
pub use crate::machine::Machine;
pub use pgm_cart::config::{Config, RtcDate};
pub use pgm_cart::game::{load_game, Game};
pub use pgm_common::{Framebuffer, PgmInputs};

#[cfg(test)]
pub use crate::machine::testutil;

#[cfg(test)]
mod api_tests {
    use super::*;

    #[test]
    fn frame_hz_constant() {
        let diff = (FRAME_HZ - 59.185606).abs();
        assert!(diff < 1e-5, "FRAME_HZ off by {}", diff);
    }

    #[test]
    fn audio_hz_constant() {
        assert_eq!(AUDIO_HZ, 33_075);
    }
}
