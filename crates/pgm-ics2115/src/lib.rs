//! pgm-ics2115 — ICS2115 (port MAME) + adaptateur cadencé (horloges ICS).
#![forbid(unsafe_code)]

pub mod clocked;
pub mod ics2115;
pub mod output;
pub mod port;
pub mod regs_read;
pub mod regs_write;
pub mod voice;
pub use ics2115::{Flags, Ics2115, Osc, Timer, Voice, Vol};
