//! Hypothèses alternatives pour les expériences de précision (T701). DIAGNOSTIC SEULEMENT.
//!
//! `PGM_EXPERIMENT=NOM[,NOM...]` active des variantes contraires aux décisions actuelles (docs/QUESTIONS.md) :
//! `VBL_SPRITES_FIRST` (Q-VBL), `IRQ4_T0` (Q-IRQ4), `NVRAM_BE` (Q-NVRAM), `BYTEWR_COMBINE` (Q-BYTEWR), `DSW_FF` (Q-DSW),
//! `UNMAP_FFFF` (Q-UNMAP), `PAL9_WRAP` (Q-PAL9). Sans la variable, le comportement est celui des décisions (aucune variante).
use std::sync::OnceLock;

fn active() -> &'static [String] {
    static A: OnceLock<Vec<String>> = OnceLock::new();
    A.get_or_init(|| {
        std::env::var("PGM_EXPERIMENT")
            .map(|v| {
                v.split(',')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect()
            })
            .unwrap_or_default()
    })
}

/// Vrai si la variante `name` est activée par `PGM_EXPERIMENT`.
pub fn experiment(name: &str) -> bool {
    active().iter().any(|a| a == name)
}

#[cfg(test)]
mod tests {
    #[test]
    fn inactive_by_default() {
        // Les tests ne définissent pas PGM_EXPERIMENT.
        if std::env::var("PGM_EXPERIMENT").is_err() {
            assert!(!super::experiment("IRQ4_T0"));
        }
    }
}
