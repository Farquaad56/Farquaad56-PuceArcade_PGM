# ADR-003 — Jeux Cave d'abord, BIOS pgm.zip ensuite
Statut : accepté (2026-11-27)
- Contexte : les jeux IGS demandent le BIOS pgm.zip (absent chez l'utilisateur) et des protections variées (ASIC3, IGS025/012/022, IGS027A avec ARM).
  Les jeux Cave (espgal, ddp3, ddpdojblk — présents chez l'utilisateur) ont le BIOS dans leur ROM et une protection simulée en 6 commandes
  (pgmprot_igs027a_type1.cpp l.491-532) : aucun ARM, aucun DMA.
- Décision : P4 vise espgal, ddp3, ddpdojblk (carte mémoire `cavepgm_mem`). Le BIOS PGM, la banque 0x100000 et les protections IGS viennent en P6.
- Conséquences : le cœur (vidéo, son, ordonnanceur) est validé sur des jeux Cave exigeants (sprites nombreux, zoom) avant les protections.
- Cartes impactées : T400-T406, T600-T610.
