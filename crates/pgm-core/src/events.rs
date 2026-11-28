//! Événements vidéo et RTC (IRQ4, VBLANK, seconde RTC).
//! spec: docs/ARCHITECTURE.md §Ordonnanceur
//! T402 : implémentation complète ; pour l'instant fonction vide.

use crate::host68k::Host68k;

pub fn run_events(_host: &mut Host68k<'_>) {
    // T402 : IRQ4 (début de trame), VBLANK (rendu, copie sprites, IRQ6), seconde RTC
}
