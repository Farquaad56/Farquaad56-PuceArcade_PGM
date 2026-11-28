//! pgm-common — Tick + constantes, Framebuffer 448×224, entrées (PgmInputs), CRC, combine_data.
#![forbid(unsafe_code)]

pub mod bits;
pub mod clock;
pub mod crc;
pub mod experiment;
pub mod input;
pub mod video;

pub use bits::combine_data;
pub use clock::*;
pub use crc::crc32_bytes;
pub use input::*;
pub use video::*;

#[cfg(test)]
mod tests {
    use super::*;

    // Tests horloge — spec: docs/spec/00 §Horloges, §Trame, §Son
    #[test]
    fn clock_frequencies() {
        assert_eq!(TICKS_PER_SECOND / TICKS_PER_68K, 20_000_000);
        assert_eq!(TICKS_PER_SECOND / TICKS_PER_Z80, 8_467_200);
        assert_eq!(TICKS_PER_SECOND / TICKS_PER_ICS, 33_868_800);
        assert_eq!(TICKS_PER_SECOND / TICKS_PER_PIXEL, 10_000_000);
    }

    #[test]
    fn frame_timing() {
        assert_eq!(TICKS_PER_LINE, PIXELS_PER_LINE * TICKS_PER_PIXEL);
        assert_eq!(TICKS_PER_FRAME, LINES_PER_FRAME * TICKS_PER_LINE);
        assert_eq!(TICKS_PER_FRAME % TICKS_PER_68K, 0);
        assert_eq!(TICKS_PER_FRAME / TICKS_PER_68K, 337_920);
    }

    #[test]
    fn vblank_and_audio() {
        assert_eq!(TICKS_VBLANK_START, VBLANK_START_LINE * TICKS_PER_LINE);
        assert_eq!(
            TICKS_PER_AUDIO_SAMPLE,
            ICS_CLOCKS_PER_SAMPLE_32 * TICKS_PER_ICS
        );
        assert_eq!(TICKS_PER_SECOND / TICKS_PER_AUDIO_SAMPLE, 33_075);
        assert_eq!(TICKS_PER_SECOND % TICKS_PER_AUDIO_SAMPLE, 0);
    }

    #[test]
    fn frame_rate() {
        let diff = (FRAME_HZ - 59.185606).abs();
        assert!(diff < 1e-5, "FRAME_HZ off by {}", diff);
    }

    // Tests framebuffer — spec: docs/spec/00 §Trame
    #[test]
    fn framebuffer_size() {
        let fb = Framebuffer::new();
        assert_eq!(fb.pixels.len(), 100_352);
    }

    #[test]
    fn framebuffer_crc_empty() {
        let fb = Framebuffer::new();
        assert_eq!(fb.crc32(), 0xF554_2C23);
    }

    #[test]
    fn framebuffer_write_ppm() {
        use std::fs;
        let path = "/tmp/pgm_test_fb.ppm";
        let fb = Framebuffer::new();
        fb.write_ppm(std::path::Path::new(path)).unwrap();
        let meta = fs::metadata(path).unwrap();
        assert_eq!(meta.len(), 301_071);
        fs::remove_file(path).ok();
    }

    // Tests CRC — spec: docs/spec/01 §Conventions
    #[test]
    fn crc32_standard() {
        assert_eq!(crc32_bytes(b"123456789"), 0xCBF4_3926);
    }

    // Tests combine_data — spec: docs/spec/01 §Conventions
    #[test]
    fn combine_data_tests() {
        assert_eq!(combine_data(0x1234, 0xABCD, true, false), 0xAB34);
        assert_eq!(combine_data(0x1234, 0xABCD, false, true), 0x12CD);
        assert_eq!(combine_data(0x1234, 0xABCD, true, true), 0xABCD);
        assert_eq!(combine_data(0x1234, 0xABCD, false, false), 0x1234);
    }

    // Tests entrées — spec: docs/spec/01 §Entrées
    #[test]
    fn inputs_default() {
        let inp = PgmInputs::default();
        assert_eq!(inp.p1p2, 0xFFFF);
        assert_eq!(inp.p3p4, 0xFFFF);
        assert_eq!(inp.service, 0xFFFF);
        assert_eq!(inp.dsw, 0x00FF);
    }

    #[test]
    fn pad_constants() {
        assert_eq!(pad::START, 0x01);
        assert_eq!(pad::UP, 0x02);
        assert_eq!(pad::DOWN, 0x04);
        assert_eq!(pad::LEFT, 0x08);
        assert_eq!(pad::RIGHT, 0x10);
        assert_eq!(pad::B1, 0x20);
        assert_eq!(pad::B2, 0x40);
        assert_eq!(pad::B3, 0x80);
    }

    #[test]
    fn service_constants() {
        assert_eq!(service::COIN1, 0x01);
        assert_eq!(service::COIN2, 0x02);
        assert_eq!(service::COIN3, 0x04);
        assert_eq!(service::COIN4, 0x08);
        assert_eq!(service::TEST12, 0x10);
        assert_eq!(service::SERVICE12, 0x20);
        assert_eq!(service::TEST34, 0x40);
        assert_eq!(service::SERVICE34, 0x80);
        assert_eq!(service::B4_P1, 0x100);
        assert_eq!(service::B4_P2, 0x200);
        assert_eq!(service::B4_P3, 0x400);
        assert_eq!(service::B4_P4, 0x800);
    }
}
