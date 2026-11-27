# Tests et oracles
| Cible | Oracle | Format | Cartes |
|---|---|---|---|
| 68000 / Z80 | crates puce-m68k / puce-z80 + test de fumée | cargo test | T003 |
| ROMs | CRC des fichiers (table générée) ; mots et CRC32 après déchiffrement (spec 04) | cargo test (#[ignore] si ROM absente) | T100-T102 |
| Vidéo | valeurs calculées dans les cartes + golden MAME | CRC / PNG | T200-T207, T404-T406 |
| ICS2115 | ics2115.cpp de MAME (tests-data/ics2115) | i32 LE [G, D] + octets d'état / IRQ | T300-T306 |
| Protection Cave | séquences calculées dans la carte | cargo test | T106 |
| Jeux | captures MAME 0.287 (`tools/mame_golden.ps1`) | PNG 448×224 (ou 224×448 tourné), seuil 2 % | T404-T406, T610 |
## Règles
- `metrics/<suite>.json` = `{pass, fail, total}` ; le gate refuse une baisse (tools/check_metrics.ps1). games.json : un résultat par jeu.
- Tests nécessitant une ROM : `#[ignore]`, chemin lu dans `pgm.toml` (jamais commité, résolu via `CARGO_MANIFEST_DIR/../../pgm.toml`) ;
  lancés avec `cargo test -- --include-ignored`.
- Pas de ROM ni de capture MAME dans le dépôt (tests-data/golden/ ignoré).
