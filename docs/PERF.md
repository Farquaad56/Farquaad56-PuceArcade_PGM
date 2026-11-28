# Performances (T700)

Banc : `cargo run --release -p pgm-core --example bench -- <jeu> 3000` (profil release du workspace : optimisé + debuginfo).

| Date | Machine | Jeu | Trames/s | × temps réel (59,1856 Hz) | ms / trame | Rendu / trame |
|---|---|---|---|---|---|---|
| 2026-11-28 | AMD Ryzen 9 9950X3D, Windows | espgal | 100,4 | 1,70 | 9,96 | 0,89 ms (9 %) |
| 2026-11-28 | AMD Ryzen 9 9950X3D, Windows | kov | 99,3 | 1,68 | 10,07 | 0,99 ms (10 %) |

- Au-dessus du seuil de 1,5× : pas de profilage requis par la carte. Le rendu ne pèse que ~10 % ; le reste est l'émulation
  68000 + carte son (Z80 rattrapé à chaque T-state, ICS2115 à 33,8688 MHz / 768 ou 1024 par échantillon).
- Fait dans T700 : bitmaps de travail de `Video::render` réutilisés (`work_bitmap` / `work_pri`, non sauvegardés) au lieu d'être
  alloués à chaque trame (crc de rendu inchangé, tests de T207 verts).
- Pistes si besoin (non faites) : rattrapage de la carte son par lots plutôt qu'à chaque T-state ; décodage des tuiles fond à la volée
  (`bg_pixel` relit 5 bits par pixel) -> cache par tuile.

Autres exemples : `dump_frames` (PNG ; `PGM_LAYERS` = masque de couches), `dump_audio` (WAV 16 bits mono 33 075 Hz),
`dump_vram` (plage mémoire 68000 ; `PGM_RANGE`), `golden_check` (mesure rapide contre les golden, `PGM_EXPERIMENT`).
