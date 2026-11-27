# Architecture

## Horloge (ADR-001)
1 tick = 1/105 840 000 000 s (PPCM entier de 20 MHz, 33,8688 MHz et 10 MHz). Voir `docs/spec/00-clock-timing.md`.
68000 : 5 292 ticks/horloge. Z80 : 12 500. ICS2115 : 3 125. Pixel : 10 584. Trame : 1 788 272 640 ticks (59,1856 Hz, 337 920 horloges 68000).

## Workspace
```
PuceArcade_PGM/
  crates/
    pgm-common   Tick + constantes, Framebuffer 448×224, entrées (PgmInputs), CRC, combine_data   (INTERFACES GELÉES)
    pgm-cart     romsets (générés depuis pgm.cpp), chargement zip/dossier/parent, régions, déchiffrement IGS027A, configuration pgm.toml
    pgm-gfx      vidéo IGS023 : palette, décodage tuiles, RAM/registres, tilemaps fond/texte, liste et dessin des sprites, composition
    pgm-ics2115  ICS2115 (port MAME) + adaptateur cadencé (horloges ICS)
    pgm-prot     protections : simulation IGS027A Cave (P4), ASIC3, IGS025/012/022, simulations type 1 (P6)
    pgm-bus      bus 68000 (carte mémoire, E/S, NVRAM, latches, RTC V3021), carte son Z80 (SoundBoard + ICS2115)
    pgm-core     Machine, ordonnanceur (68000 maître), interruptions, trame, audio, savestates, débogage
    pgm-testkit  comparateur d'images golden (PNG MAME, rotation ROT270) et utilitaires d'oracle
    pgm-gui      adaptateur JAMMA (PgmBoard, PgmDriver) + binaire qui lance le frontal puce-jamma-gui (ADR-002)
  tools/        générateurs (romsets, tables de chiffrement), oracle ICS2115 (C++), scripts MAME golden
  ref/          sources de référence EN LECTURE SEULE (MAME igs/sound/machine/emu, crates CPU, contrat JAMMA, modèle PuceArcade CPS1)
  docs/ spec/ adr/
  tasks/        cartes Txxx.md + board.json (import Hermes Kanban : scripts/kanban_import.ps1)
  metrics/      scores des suites (versionnés)
  roms/ saves/ tests-data/golden/   (ignorés par git)
```
**CPU = crates de l'utilisateur** (dépendances git épinglées, jamais copiées ni modifiées) : `puce-m68k` (68000 cycle-exact, API `Bus`/`step_clock`)
et `puce-z80` (Z80, API broches `tick`). Docs d'API : `ref/cpu-crates/`.
Graphe (sans cycle) : `pgm-common` <- (`pgm-gfx`, `pgm-ics2115`, `pgm-cart`, `pgm-prot`) <- `pgm-bus` (+ puce-z80) <- `pgm-core` (+ puce-m68k) <- `pgm-gui`.
`pgm-testkit` dépend de `pgm-common` ; `pgm-core` l'utilise en dev-dependency.

## Ordonnanceur (DÉCISION, cartes T401-T403)
Le 68000 est MAÎTRE et avance d'une horloge à la fois (`puce_m68k::cpu::Cpu::step_clock`). `Bus::on_tick` : `now += 5292` puis
(1) rattrapage de la carte son au T-state Z80 (12 500 ticks), l'ICS2115 avancé avant chaque E/S du Z80 et en fin de rattrapage ;
(2) événements : IRQ4 (début de trame, k ≥ 1), VBLANK (rendu, copie des sprites, IRQ6), seconde RTC.
`Bus::ipl` = 6 si IRQ6 en attente, sinon 4 si IRQ4 en attente, sinon 0 (HOLD_LINE) ; `Bus::int_ack(level)` efface ce niveau et renvoie `None` (autovecteur).
`Bus::wait_clocks` = 0 partout (MAME n'émule pas d'attente). Savestate / débogueur uniquement à une frontière d'instruction.

## Rendu
Composition de trame complète au début du VBLANK (comme `screen_update` de MAME, rendu AVANT la copie des sprites et l'IRQ6 : ADR-004).
Le framebuffer 448×224 (0x00RRGGBB, orientation native) est la référence comparée aux PNG MAME (ramenés de 224×448 pour les jeux ROT270).

## GUI (ADR-002)
Le GUI est le frontal réutilisable `puce-jamma-gui` (PuceArcade_JammaGui_Crates, même révision que le CPS1). `pgm-gui` implémente le contrat `JammaBoard`
(`ref/puce-jamma/00-contrat-jamma.md`, modèle `ref/pucearcade-cps1/cps-gui/`) : entrées JAMMA actives hautes -> P1P2/P3P4/Service actifs bas,
image 448×224 (rotation du jeu), son mono 33 075 Hz, DIP décrits, savestates, NVRAM, débogage (68000, Z80, IGS023, palette, couches, voix ICS).

## Dépendances autorisées
`puce-m68k`, `puce-z80` (git épinglé) ; `puce-jamma`, `puce-jamma-gui` (git épinglé, pgm-gui uniquement) ; `serde` + `bincode`, `toml`, `zip`,
`png`, `tempfile` (dev) — mêmes versions que PuceArcade CPS1 (voir `ref/pucearcade-cps1/*/Cargo.toml`). Tout autre ajout = ADR.
