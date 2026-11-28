//! Dragon World 3 (drgw3) : IGS025 + IGS022 (MACHINE_UNEMULATED_PROTECTION dans MAME, comparé quand même), golden MAME (ROT0). ROM absente : ignoré.
mod common;

use pgm_testkit::golden::Rot;

#[test]
#[ignore] // ROM + golden requis : --include-ignored
fn drgw3_golden() {
    common::golden_run("drgw3", Rot::Rot0);
}

#[test]
#[ignore]
fn drgw3_determinism() {
    common::determinism_run("drgw3");
}
