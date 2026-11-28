//! Événements vidéo et RTC (IRQ4, VBLANK, seconde RTC).
//! spec: docs/ARCHITECTURE.md §Ordonnanceur

use crate::host68k::Host68k;
use pgm_common::clock::{TICKS_PER_FRAME, TICKS_PER_RTC_SECOND};

pub fn run_events(host: &mut Host68k<'_>) {
    let now = *host.now;

    // IRQ4 : début de trame (ligne 0), pas à la trame 0 (Q-IRQ4)
    if now >= *host.next_irq4 && !host.irq4_disabled {
        host.bus.irq4 = true;
        *host.next_irq4 += TICKS_PER_FRAME;
    }

    // VBLANK : ligne 224 — rendu, copie sprites, IRQ6 (ADR-004)
    if now >= *host.next_vblank {
        if pgm_common::experiment::experiment("VBL_SPRITES_FIRST") {
            // Variante Q-VBL (T701) : copie des sprites puis rendu
            host.bus.video.latch_sprites(&host.bus.ram);
            host.bus.video.render(&host.bus.palette, host.fb);
        } else {
            // (a) Rendu avec la liste de sprites copiée au VBLANK précédent
            host.bus.video.render(&host.bus.palette, host.fb);

            // (b) Copie de la liste des sprites depuis la RAM principale
            host.bus.video.latch_sprites(&host.bus.ram);
        }

        // (c) IRQ6 maintenue (HOLD_LINE)
        host.bus.irq6 = true;

        // (d) Compteur de trame
        *host.frame += 1;

        // Prochain VBLANK
        *host.next_vblank += TICKS_PER_FRAME;
    }

    // RTC : une seconde par seconde
    if now >= *host.next_rtc {
        host.bus.rtc.advance_second();
        *host.next_rtc += TICKS_PER_RTC_SECOND;
    }
}
