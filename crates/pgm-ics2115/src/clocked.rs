// license:BSD-3-Clause
// copyright-holders:Alex Marshall, nimitz, austere
// Adaptateur cadencé pour ICS2115 (convention de l'oracle tools/ics2115_golden.cpp)

use crate::ics2115::Ics2115;
use std::sync::Arc;

/// Wrapper qui gère le temps en horloges ICS et la génération d'échantillons.
#[derive(Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ClockedIcs2115 {
    pub chip: Ics2115,
    /// Temps courant en horloges ICS
    pub time: u64,
    /// Instant du dernier changement de diviseur (en horloges ICS)
    pub base: u64,
    /// Nombre d'échantillons générés depuis le dernier changement de diviseur
    pub n: u64,
    /// Diviseur courant : 32 * (active_osc + 1)
    pub divisor: u64,
    /// Échéances des minuteries (en horloges ICS) ; 0 = arrêtée
    pub due: [u64; 2],
    /// Périodes des minuteries (en horloges ICS) ; 0 = arrêtée
    pub per: [u64; 2],
    /// Échantillons générés : (instant ICS, gauche, droite)
    pub samples: Vec<(u64, i32, i32)>,
}

impl ClockedIcs2115 {
    /// Après un chargement d'état : ROM d'échantillons et tables de la puce.
    pub fn relink(&mut self, rom: std::sync::Arc<Vec<u8>>) {
        self.chip.relink(rom);
    }

    /// Créer un adaptateur cadencé avec la ROM d'échantillons.
    pub fn new(rom: Arc<Vec<u8>>) -> Self {
        let mut clocked = ClockedIcs2115 {
            chip: Ics2115::new(rom),
            time: 0,
            base: 0,
            n: 0,
            divisor: 32, // Will be set correctly by reset()
            due: [0; 2],
            per: [0; 2],
            samples: Vec::new(),
        };
        clocked.reset();
        clocked
    }

    /// Réinitialiser l'adaptateur.
    pub fn reset(&mut self) {
        self.chip.reset();
        self.base = self.time;
        self.n = 0;
        self.divisor = 1024; // 32 * (active_osc + 1) après reset (active_osc=31 -> 1024)
        self.due[0] = 0;
        self.due[1] = 0;
        self.per[0] = 0;
        self.per[1] = 0;
    }

    /// Avancer le temps jusqu'à t (en horloges ICS).
    /// Génère les échantillons et déclenche les minuteries échues.
    pub fn advance_to(&mut self, t: u64) {
        // Vérifier si le diviseur a changé depuis le dernier accès
        let new_divisor = self.chip.sample_divisor();
        if new_divisor != self.divisor {
            self.base += self.n * self.divisor;
            self.n = 0;
            self.divisor = new_divisor;
        }

        // Mettre à jour les périodes des minuteries si elles ont changé
        for i in 0..2 {
            let period = self.chip.timer[i].period;
            if period != self.per[i] {
                self.per[i] = period;
                if period == 0 {
                    self.due[i] = 0; // arrêtée
                } else {
                    self.due[i] = t + period;
                }
            }
        }

        // Générer les échantillons jusqu'à t
        while self.base + (self.n + 1) * self.divisor <= t {
            let sample_time = self.base + (self.n + 1) * self.divisor;

            // Déclencher les minuteries échues avant cet échantillon
            for i in 0..2 {
                if self.due[i] != 0 && self.due[i] <= sample_time {
                    self.chip.timer_cb(i);
                    self.due[i] += self.per[i];
                }
            }

            // Générer l'échantillon
            let (l, r) = self.chip.generate();
            self.samples.push((sample_time, l, r));
            self.n += 1;
        }

        self.time = t;
    }

    /// Lire un port à l'instant courant.
    pub fn read(&mut self, offset: u8) -> u8 {
        // Vérifier si le diviseur a changé depuis le dernier accès
        let new_divisor = self.chip.sample_divisor();
        if new_divisor != self.divisor {
            self.base += self.n * self.divisor;
            self.n = 0;
            self.divisor = new_divisor;
        }

        // Mettre à jour les périodes des minuteries si elles ont changé
        for i in 0..2 {
            let period = self.chip.timer[i].period;
            if period != self.per[i] {
                self.per[i] = period;
                if period == 0 {
                    self.due[i] = 0; // arrêtée
                } else {
                    self.due[i] = self.time + period;
                }
            }
        }

        self.chip.read(offset)
    }

    /// Écrire sur un port à l'instant courant.
    pub fn write(&mut self, offset: u8, data: u8) {
        // Vérifier si le diviseur a changé depuis le dernier accès
        let new_divisor = self.chip.sample_divisor();
        if new_divisor != self.divisor {
            self.base += self.n * self.divisor;
            self.n = 0;
            self.divisor = new_divisor;
        }

        self.chip.write(offset, data);

        // Mettre à jour les périodes des minuteries si elles ont changé (après l'écriture)
        for i in 0..2 {
            let period = self.chip.timer[i].period;
            if period != self.per[i] {
                self.per[i] = period;
                if period == 0 {
                    self.due[i] = 0; // arrêtée
                } else {
                    self.due[i] = self.time + period;
                }
            }
        }
    }

    /// État de la ligne IRQ.
    pub fn irq(&self) -> bool {
        self.chip.irq_on
    }

    /// Récupérer les échantillons générés et vider le tampon.
    pub fn take_samples(&mut self) -> Vec<(u64, i32, i32)> {
        std::mem::take(&mut self.samples)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_test_rom() -> Arc<Vec<u8>> {
        let mut rom_data = vec![0u8; 0x200000];
        for (i, slot) in rom_data.iter_mut().enumerate() {
            *slot = i as u8;
        }
        Arc::new(rom_data)
    }

    #[test]
    fn test_clocked_new_and_reset() {
        let rom = make_test_rom();
        let mut clocked = ClockedIcs2115::new(rom);

        assert_eq!(clocked.time, 0);
        assert_eq!(clocked.base, 0);
        assert_eq!(clocked.n, 0);
        assert_eq!(clocked.divisor, 1024);

        clocked.reset();
        assert_eq!(clocked.chip.sample_divisor(), 1024);
    }

    #[test]
    fn test_advance_generates_samples() {
        let rom = make_test_rom();
        let mut clocked = ClockedIcs2115::new(rom);

        // Advance to 10 samples worth of time (10 * 1024)
        clocked.advance_to(1024 * 10);

        assert_eq!(clocked.time, 10240);
        let samples = clocked.take_samples();
        assert_eq!(samples.len(), 10);

        // Check sample times are correct: 1024, 2048, ..., 10240
        for (i, (t, _, _)) in samples.iter().enumerate() {
            assert_eq!(*t, (i + 1) as u64 * 1024);
        }
    }

    #[test]
    fn test_advance_no_extra_samples() {
        let rom = make_test_rom();
        let mut clocked = ClockedIcs2115::new(rom);

        // Advance to exactly 10 samples
        clocked.advance_to(1024 * 10);
        assert_eq!(clocked.take_samples().len(), 10);

        // Advance a bit more but not enough for another sample
        clocked.advance_to(10240 + 1023);
        assert_eq!(clocked.take_samples().len(), 0);
    }

    #[test]
    fn test_divisor_change() {
        let rom = make_test_rom();
        let mut clocked = ClockedIcs2115::new(rom);

        // Generate some samples with default divisor (1024)
        clocked.advance_to(1024 * 10);
        assert_eq!(clocked.take_samples().len(), 10);

        // Change to 24 voices mode: divisor = 32 * (23 + 1) = 768
        clocked.write(1, 0x0E); // select active_osc register
        clocked.write(3, 23); // set high byte to 23

        // Now samples should be spaced by 768
        clocked.advance_to(10240 + 768 * 5);
        let samples = clocked.take_samples();
        assert_eq!(samples.len(), 5);

        // Check spacing is now 768
        for (i, (t, _, _)) in samples.iter().enumerate() {
            assert_eq!(*t, 10240 + (i as u64 + 1) * 768);
        }
    }

    #[test]
    fn test_timer_irq() {
        let rom = make_test_rom();
        let mut clocked = ClockedIcs2115::new(rom);

        // Configure timer 0: scale=3, preset=0x40 -> period = 4160 ICS clocks
        // Order matters: enable IRQ, set scale, then set preset (triggers recalc)
        clocked.write(1, 0x4A); // IRQ enable register
        clocked.write(2, 1); // enable timer 0 IRQ

        clocked.write(1, 0x42); // timer 0 scale register
        clocked.write(2, 3); // scale = 3

        clocked.write(1, 0x40); // timer 0 preset register
        clocked.write(2, 0x40); // preset = 64 -> period = ((3&0x1F)+1)*(64+1) << (4+(3>>5)) = 4*65<<4 = 4160

        // Advance to just before timer expires
        clocked.advance_to(4160);
        assert!(!clocked.irq());

        // Advance past timer expiry - should trigger IRQ
        clocked.advance_to(5120);
        assert!(clocked.irq());

        // Read status register to confirm
        let status = clocked.read(0);
        assert_eq!(status & 0x81, 0x81); // irq_on and timer IRQ pending
    }
}
