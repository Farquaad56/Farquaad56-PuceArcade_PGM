# Index des tâches (CHAÎNE LINÉAIRE : chaque carte dépend de la précédente ; profil rust-dev)

Phases : P0 fondations, P1 ROMs/déchiffrement/bus, P2 vidéo IGS023, P3 son ICS2115, P4 intégration (espgal, ddp3, ddpdojblk), P5 GUI JAMMA, P6 jeux PGM standard (pgm.zip), P7 précision.

| Ordre | Id | Phase | Titre |
|---|---|---|---|
| 1 | T000 | P0 Fondations | Workspace Cargo vérifié, 9 crates vides, gate, métriques |
| 2 | T001 | P0 Fondations | pgm-common : horloge (ticks 105,84 GHz), framebuffer 448×224, entrées PGM, CRC, COMBINE_DATA |
| 3 | T002 | P0 Fondations | pgm-cart : configuration locale (pgm.toml), date RTC et erreurs |
| 4 | T003 | P0 Fondations | Dépendances CPU : puce-m68k et puce-z80 (git épinglé) et test de fumée |
| 5 | T004 | P0 Fondations | pgm-testkit : comparateur d'images golden (PNG MAME, rotation ROT270) |
| 6 | T100 | P1 ROMs, déchiffrement, bus | pgm-cart : types de romsets, table générée (pgm.cpp) et sources de fichiers (zip, dossier, parent) |
| 7 | T101 | P1 ROMs, déchiffrement, bus | pgm-cart : construction des régions, sélection du BIOS, chargement d'un jeu |
| 8 | T102 | P1 ROMs, déchiffrement, bus | pgm-cart : déchiffrement IGS027A (py2k2, ket, espgal) et tables générées |
| 9 | T103 | P1 ROMs, déchiffrement, bus | pgm-prot : énumération Protection et simulation IGS027A Cave (command_handler_ddp3) |
| 10 | T104 | P1 ROMs, déchiffrement, bus | pgm-bus : RTC V3021 (port, date déterministe, calendrier) |
| 11 | T105 | P1 ROMs, déchiffrement, bus | pgm-bus : carte son Z80 (SoundBoard, RAM 64 Kio, latches, NMI, HALT, serveur de broches) |
| 12 | T106 | P1 ROMs, déchiffrement, bus | pgm-bus : bus 68000 (1/2) — ROM, RAM + miroir, NVRAM, palette, vidéo (VideoPort), entrées |
| 13 | T106b | P1 ROMs, déchiffrement, bus | pgm-bus : bus 68000 (2/2) — latches son, fenêtre RAM Z80, contrôle Z80, RTC, IRQ4/IRQ6 |
| 14 | T200 | P2 Vidéo IGS023 | pgm-gfx : palette xRGB_555 (pal5bit, 0x900 entrées) |
| 15 | T201 | P2 Vidéo IGS023 | pgm-gfx : décodage des tuiles texte 8×8×4 et fond 32×32×5 |
| 16 | T202 | P2 Vidéo IGS023 | pgm-gfx : état vidéo (Video), ROM graphiques, RAM vidéo et registres |
| 17 | T203 | P2 Vidéo IGS023 | pgm-gfx : tilemaps fond (32×32, défilement par ligne) et texte (8×8) |
| 18 | T204 | P2 Vidéo IGS023 | pgm-gfx : liste de sprites (get_sprites) et table de zoom |
| 19 | T205 | P2 Vidéo IGS023 | pgm-gfx : dessin des sprites sans zoom (get_sprite_pix, draw_pix, draw_sprite_new_basic) |
| 20 | T206 | P2 Vidéo IGS023 | pgm-gfx : sprites zoomés (draw_sprite_line, draw_sprite_new_zoomed) et draw_sprites |
| 21 | T207 | P2 Vidéo IGS023 | pgm-gfx : composition de trame (screen_update) vers le framebuffer |
| 22 | T208 | P2 Vidéo IGS023 | pgm-bus : branchement de la vidéo (VideoPort pour pgm_gfx::Video) |
| 23 | T300 | P3 Son ICS2115 | pgm-ics2115 : tables (volume, u-law, panlaw), structures voix/minuteries, reset |
| 24 | T301 | P3 Son ICS2115 | pgm-ics2115 : enveloppe de volume, oscillateur, interpolation (get_sample), rampe |
| 25 | T302 | P3 Son ICS2115 | pgm-ics2115 : génération d'un échantillon (fill_output, sound_stream_update), keyon, recalc_irq |
| 26 | T303 | P3 Son ICS2115 | pgm-ics2115 : lecture des registres (reg_read) |
| 27 | T304 | P3 Son ICS2115 | pgm-ics2115 : écriture des registres (reg_write) |
| 28 | T305 | P3 Son ICS2115 | pgm-ics2115 : ports d'accès, minuteries et adaptateur cadencé (horloges ICS) |
| 29 | T306 | P3 Son ICS2115 | Oracle ICS2115 : comparaison aux vecteurs de MAME (tests-data/ics2115) |
| 30 | T307 | P3 Son ICS2115 | pgm-bus : ICS2115 réel sur la carte son (SoundChip pour ClockedIcs2115) |
| 31 | T400 | P4 Intégration | pgm-core : Machine (construction depuis Game, reset, accesseurs) |
| 32 | T401 | P4 Intégration | pgm-core : hôte 68000 (Bus), rattrapage de la carte son, boucle de trame à frontières absolues |
| 33 | T402 | P4 Intégration | pgm-core : événements de trame — IRQ4, VBLANK (rendu, copie des sprites, IRQ6), seconde RTC |
| 34 | T403 | P4 Intégration | pgm-core : API publique — boucle, entrées, audio 33 075 Hz par trame |
| 35 | T404 | P4 Intégration | Espgaluda (espgal) : démarrage et attract mode (golden MAME, ROT270) |
| 36 | T405 | P4 Intégration | DoDonPachi III (ddp3) : démarrage, NVRAM par défaut, attract mode (golden MAME) |
| 37 | T406 | P4 Intégration | DoDonPachi Dai-Ou-Jou Black Label (ddpdojblk) : clone (ROM du parent), NVRAM « needed to boot » |
| 38 | T407 | P4 Intégration | pgm-core : savestates (sérialisation complète, ROM exclues) |
| 39 | T500 | P5 GUI (frontal JAMMA) | pgm-gui : dépendances JAMMA épinglées et conversion des entrées (JammaInputs -> P1P2/P3P4/Service) |
| 40 | T501 | P5 GUI (frontal JAMMA) | pgm-gui : carte PgmBoard (BoardInfo, vidéo, son, entrées, DIP décrits, NVRAM, savestates) |
| 41 | T502 | P5 GUI (frontal JAMMA) | pgm-gui : catalogue (PgmDriver), point d'entrée et validation manuelle |
| 42 | T503 | P5 GUI (frontal JAMMA) | pgm-core : primitives de débogage (pas à pas, lectures sans effet de bord) |
| 43 | T504 | P5 GUI (frontal JAMMA) | pgm-gui : BoardDebug (CPU, registres IGS023/ICS2115/protection, palette, tuiles, couches) |
| 44 | T505 | P5 GUI (frontal JAMMA) | pgm-gui : tests d'intégration par le contrat JAMMA |
| 45 | T600 | P6 Jeux PGM standard (BIOS pgm.zip) | pgm-bus : carte mémoire PGM standard (BIOS + banque de jeu, fin de ROM par machine, RAM partagée de protection) |
| 46 | T601 | P6 Jeux PGM standard (BIOS pgm.zip) | pgm-core : machine « pgm » (BIOS pgm.zip, init_pgm), démarrage du BIOS seul |
| 47 | T602 | P6 Jeux PGM standard (BIOS pgm.zip) | Ketsui (ket) : jeu Cave (déchiffrement KET, protection 0x400000) |
| 48 | T603 | P6 Jeux PGM standard (BIOS pgm.zip) | pgm-prot : ASIC3 (Oriental Legend) — port de pgmprot_orlegend.cpp |
| 49 | T604 | P6 Jeux PGM standard (BIOS pgm.zip) | Oriental Legend (orlegend) : intégration ASIC3 (golden MAME) |
| 50 | T605 | P6 Jeux PGM standard (BIOS pgm.zip) | pgm-cart : déchiffrements IGS025 (drgw2, killbld, dw3) et correctifs ROM des init_drgw2* |
| 51 | T606 | P6 Jeux PGM standard (BIOS pgm.zip) | pgm-prot : IGS025 (1/2) — état, killbld_igs025_prot_w/r, hold et hilo |
| 52 | T606b | P6 Jeux PGM standard (BIOS pgm.zip) | pgm-prot : IGS025 (2/2) — drgw2_d80000_protection_w, variantes Dragon World II, Protection |
| 53 | T607 | P6 Jeux PGM standard (BIOS pgm.zip) | Dragon World II (drgw2) : intégration IGS025 + IGS012 (golden MAME) |
| 54 | T608 | P6 Jeux PGM standard (BIOS pgm.zip) | pgm-prot : IGS022 (1/2) — état, DMA chiffré, pile, registres |
| 55 | T608b | P6 Jeux PGM standard (BIOS pgm.zip) | pgm-prot : IGS022 (2/2) — handle_command, 0x6D, tables killbld/dw3, Protection::Killbld |
| 56 | T609 | P6 Jeux PGM standard (BIOS pgm.zip) | The Killing Blade (killbld) et Dragon World 3 (drgw3) : intégration IGS025 + IGS022 |
| 57 | T610 | P6 Jeux PGM standard (BIOS pgm.zip) | pgm-prot : simulations IGS027A type 1 (kov, kovplus, puzlstar, py2k2) — commandes |
| 58 | T611 | P6 Jeux PGM standard (BIOS pgm.zip) | Knights of Valour (kov, kovplus), Puzzle Star (puzlstar), Photo Y2K 2 (py2k2) : intégration |
| 59 | T612 | P6 Jeux PGM standard (BIOS pgm.zip) | Validation du catalogue PGM (golden MAME par lot) |
| 60 | T700 | P7 Précision et outils | Banc de performance, exemples (trames, audio) et mesure de référence |
| 61 | T701 | P7 Précision et outils | Précision : revue des questions ouvertes (Q-VBL, Q-IRQ4, Q-NVRAM, Q-LATCH, Q-BYTEWR, Q-DSW, Q-UNMAP, Q-PAL9) contre les golden |
| 62 | T702 | P7 Précision et outils | Périmètre ARM7 : ADR et plan des jeux à IGS027A réel (kovsh, photoy2k, kov2, ddp2, martmast, dmnfrnt, theglad…) |
