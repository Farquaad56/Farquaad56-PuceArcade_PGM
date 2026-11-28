//! Knights of Valour (kov) : simulation IGS027A type 1, golden MAME (ROT0). ROM absente : ignoré.
mod common;

use pgm_testkit::golden::Rot;

#[test]
#[ignore] // ROM + golden requis : --include-ignored
fn kov_golden() {
    common::golden_run("kov", Rot::Rot0);
}

#[test]
#[ignore]
fn kov_determinism() {
    common::determinism_run("kov");
}
