# ADR-002 — GUI = frontal JAMMA réutilisable
Statut : accepté (2026-11-27)
- Contexte : le CPS1 utilise `puce-jamma-gui` (PuceArcade_JammaGui_Crates) ; refaire un GUI serait du travail perdu.
- Décision : `pgm-gui` implémente `JammaBoard`/`BoardDriver` (contrat `ref/puce-jamma/00-contrat-jamma.md`), même révision git que le CPS1
  (89308786a80471842d6a98039592794c0350a0c6). Le cœur ne connaît ni egui ni threads.
- Conséquences : filtres CRT, bezels, manettes, DIP, débogueur fournis par le frontal. Image 448×224 + rotation (ROT270 pour les jeux Cave).
- Cartes impactées : T500-T505.
