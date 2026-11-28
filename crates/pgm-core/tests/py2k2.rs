//! Photo Y2K 2 (py2k2) : simulation IGS027A type 1, golden MAME (ROT0). ROM absente : ignoré.
mod common;

use pgm_testkit::golden::Rot;

#[test]
#[ignore] // ROM + golden requis : --include-ignored
fn py2k2_golden() {
    common::golden_run("py2k2", Rot::Rot0);
}

#[test]
#[ignore]
fn py2k2_determinism() {
    common::determinism_run("py2k2");
}
