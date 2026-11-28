//! pgm-bus — bus 68000 (carte mémoire, E/S, NVRAM, latches, RTC V3021), carte son Z80 (SoundBoard + ICS2115).
#![forbid(unsafe_code)]

#[cfg(test)]
pub(crate) mod chip_stub;
pub mod ics_chip;
pub mod map68k;
mod map68k_io;
#[cfg(test)]
mod map68k_pgm;
pub mod rtc;
pub mod sound;
pub mod video_port;
#[cfg(test)]
pub(crate) mod video_stub;

/// Sound board with the real ICS2115 chip.
pub type PgmSound = sound::SoundBoard<pgm_ics2115::clocked::ClockedIcs2115>;
