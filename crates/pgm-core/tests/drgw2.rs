//! Dragon World II (drgw2) : IGS025 + IGS012, golden MAME (ROT0). ROM absente : ignoré.
mod common;

use pgm_testkit::golden::Rot;

#[test]
#[ignore] // ROM + golden requis : --include-ignored
fn drgw2_golden() {
    common::golden_run("drgw2", Rot::Rot0);
}

#[test]
#[ignore]
fn drgw2_determinism() {
    common::determinism_run("drgw2");
}
