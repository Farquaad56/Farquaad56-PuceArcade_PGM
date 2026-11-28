//! Knights of Valour Plus (kovplus) : simulation IGS027A type 1, golden MAME (ROT0). ROM absente : ignoré.
mod common;

use pgm_testkit::golden::Rot;

#[test]
#[ignore] // ROM + golden requis : --include-ignored
fn kovplus_golden() {
    common::golden_run("kovplus", Rot::Rot0);
}

#[test]
#[ignore]
fn kovplus_determinism() {
    common::determinism_run("kovplus");
}
