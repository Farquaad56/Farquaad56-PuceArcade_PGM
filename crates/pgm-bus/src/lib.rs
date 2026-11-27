//! pgm-bus — bus 68000 (carte mémoire, E/S, NVRAM, latches, RTC V3021), carte son Z80 (SoundBoard + ICS2115).
#![forbid(unsafe_code)]

#[cfg(test)]
mod tests {
    #[test]
    fn smoke() {
        assert_eq!(2 + 2, 4);
    }
}
