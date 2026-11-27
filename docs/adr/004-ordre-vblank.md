# ADR-004 — Ordre au VBLANK : rendu, puis copie des sprites, puis IRQ6
Statut : accepté (2026-11-27), à confirmer par les golden (Q-VBL)
- Contexte : `screen.cpp vblank_begin` de MAME appelle `frame_update` (donc `screen_update`) AVANT les callbacks de VBLANK ; le CPS1 l'a confirmé
  au pixel près (ADR-004 du CPS1). Pour le PGM, le callback `screen_vblank` (pgm.cpp l.490-501) copie la liste de sprites puis lève IRQ6.
- Décision : à t = k × F + TICKS_VBLANK_START : (1) rendu avec la liste copiée au VBLANK précédent ; (2) `get_sprites()` ; (3) IRQ6 en attente.
- Conséquences : les sprites affichés ont une trame de retard sur la RAM, comme dans MAME.
- Cartes impactées : T207, T402.
