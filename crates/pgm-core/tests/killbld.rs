//! The Killing Blade (killbld) : IGS025 + IGS022, golden MAME (ROT0). ROM absente : ignoré.
mod common;

use pgm_testkit::golden::Rot;

#[test]
#[ignore] // ROM + golden requis : --include-ignored
fn killbld_golden() {
    common::golden_run("killbld", Rot::Rot0);
}

#[test]
#[ignore]
fn killbld_determinism() {
    common::determinism_run("killbld");
}
