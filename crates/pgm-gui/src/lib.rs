//! pgm-gui — adaptateur JAMMA (PgmBoard, PgmDriver) + binaire qui lance le frontal puce-jamma-gui.
#![forbid(unsafe_code)]

pub mod board;
pub mod debug;
pub mod debug_video;
pub mod driver;
pub mod inputs;

#[cfg(test)]
mod tests {
    #[test]
    fn smoke() {
        assert_eq!(2 + 2, 4);
    }
}
