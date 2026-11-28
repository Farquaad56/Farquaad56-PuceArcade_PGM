//! Puzzle Star (puzlstar) : simulation IGS027A type 1, golden MAME (ROT0). ROM absente : ignoré.
mod common;

use pgm_testkit::golden::Rot;

#[test]
#[ignore] // ROM + golden requis : --include-ignored
fn puzlstar_golden() {
    common::golden_run("puzlstar", Rot::Rot0);
}

#[test]
#[ignore]
fn puzlstar_determinism() {
    common::determinism_run("puzlstar");
}
