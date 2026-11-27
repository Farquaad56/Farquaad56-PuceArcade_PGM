//! pgm-bus — bus 68000 (carte mémoire, E/S, NVRAM, latches, RTC V3021), carte son Z80 (SoundBoard + ICS2115).
#![forbid(unsafe_code)]

#[cfg(test)]
pub(crate) mod chip_stub;
pub mod map68k;
mod map68k_io;
pub mod rtc;
pub mod sound;
pub mod video_port;
#[cfg(test)]
pub(crate) mod video_stub;
