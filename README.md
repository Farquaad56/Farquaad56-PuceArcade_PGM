# PuceArcade PGM

Émulateur **IGS PolyGame Master (PGM)** cycle-exact en Rust (GUI egui), construit carte par carte par un agent local (Hermes Kanban, profil `rust-dev`).
Priorité : **Espgaluda** (`espgal`), **DoDonPachi III / Dai-Ou-Jou** (`ddp3`, `ddpdojblk`) — jeux Cave sur PGM, BIOS intégré, protection
IGS027A simulée (pas d'ARM à émuler) ; puis les jeux IGS sur BIOS `pgm.zip` (Oriental Legend, Dragon World II, The Killing Blade…).

- CPU : crates de l'auteur, épinglées — [puce-m68k](https://github.com/Farquaad56/CPU-Motorola_68K_Crates_Rust) (68000 à 20 MHz) et
  [puce-z80](https://github.com/Farquaad56/CPU-Zilog-Z80_Crates_Rust) (Z80 à 8,4672 MHz).
- Référence matérielle : MAME 0.287 (`src/mame/igs/pgm*.cpp`, `igs023_video.cpp`, `src/devices/sound/ics2115.cpp`, `machine/v3021.cpp`), copiés dans `ref/` (BSD-3).
- GUI : frontal JAMMA réutilisable [PuceArcade_JammaGui_Crates](https://github.com/Farquaad56/PuceArcade_JammaGui_Crates).
- Méthode : celle de PuceArcade CPS1 (`docs/METHOD.md`) — specs digérées (`docs/spec/`), cartes autoportantes (`tasks/`), gate unique, oracles.

## Démarrer
1. `copy pgm.example.toml pgm.toml` puis renseigner `roms_dir` (romsets MAME 0.287 : espgal.zip, ddp3.zip — fusionné, contient ddpdojblk).
2. Importer les cartes dans Hermes : `powershell scripts/kanban_import.ps1` (board « pgm », chaîne linéaire T000 -> T702).
3. Chaque carte se termine par `powershell scripts/gate.ps1`.

## Arborescence
`crates/` (9 crates `pgm-*`), `docs/spec/` (00 horloges, 01 cartes mémoire/E-S, 02 vidéo IGS023, 03 son Z80/ICS2115, 04 romsets et
déchiffrement, 05 protections), `ref/` (sources de référence en lecture seule, dont le modèle `ref/pucearcade-cps1/`),
`tools/` (générateurs de tables, oracle ICS2115, scripts MAME golden), `tasks/` (cartes + `board.json` + `INDEX.md`), `tests-data/` (oracle ICS2115).

## Horloge
1 tick = 1/105,84 GHz (PPCM de 20 MHz, 33,8688 MHz et 10 MHz) : voir `docs/adr/001-tick-105840mhz.md`.

Aucune ROM n'est fournie ni versionnée.

## Licence
Projet d'émulateur en Rust par **Le Garrec Sebastien**. Licence **PuceArcade — usage non commercial, tous droits réservés** (fichier
[`LICENSE`](LICENSE)). Les parties issues de tiers (code porté de MAME sous BSD-3-Clause, dossier `ref/`) restent sous leur propre licence.

## ROMs à copier dans `roms/` (format MAME 0.287, zips non modifiés)
| Phase | Zip | Contenu | État dans roms/ (2026-11-27) |
|---|---|---|---|
| P4 | `espgal.zip` | Espgaluda (fusionné avec le clone espgalbl) | présent, complet |
| P4 | `ddp3.zip` | DoDonPachi III (BIOS Cave intégré, NVRAM par défaut) | présent, complet |
| P4 | `ddpdojblk` | DoDonPachi Dai-Ou-Jou Black Label (clone) | présent DANS ddp3.zip (romset fusionné), complet |
| P6 | `pgm.zip` | BIOS PGM — obligatoire pour tous les jeux IGS | présent, complet |
| P6 | `ket.zip` | Ketsui (Cave, T602 ; fusionné avec ket1, keta, ketarr…) | présent, complet |
| P6 | `drgw2.zip`, `drgw3.zip` | Dragon World II / 3 (T607, T609) | présents, complets |
| P6 | `orlegend.zip`, `killbld.zip`, `kov.zip`, `kovplus.zip`, `puzlstar.zip`, `py2k2.zip` | T604, T609, T611 | à ajouter |
| hors périmètre | `ddp2.zip`, `dmnfrnt.zip` | ARM7 réel (T702) ; `drgnwrld.zip` n'est pas un jeu PGM | présents, inutilisés |
`powershell scripts/copy_roms.ps1` copie les zips présents depuis `X:\Mame_0287\roms`.
