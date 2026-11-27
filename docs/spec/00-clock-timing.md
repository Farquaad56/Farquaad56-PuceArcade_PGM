# 00 — Horloges, unité de temps, trame (source : ref/mame-pgm/pgm.cpp l.503-541, ref/mame-sound/ics2115.cpp)

## Horloges du matériel
| Composant | Fréquence | Source |
|---|---|---|
| 68000 (MC68HC000FN20) | 20 MHz (`20_MHz_XTAL`, « verified on real board ») | pgm.cpp l.506 |
| Z80 (son) | 33,8688 MHz / 4 = 8,4672 MHz | pgm.cpp l.510 |
| ICS2115 (WaveFront) | 33,8688 MHz | pgm.cpp l.538 |
| Pixel (IGS023) | 50 MHz / 5 = 10 MHz | pgm.cpp l.520 |
| RTC V3021 | 32 768 Hz (une avance d'une seconde par seconde) | pgm.cpp l.516, v3021.cpp l.157 |

## Horloge du projet (ADR-001)
1 tick = 1/105 840 000 000 s (PPCM entier de 20 MHz = 2^8·5^7, 33,8688 MHz = 2^10·3^3·5^2·7^2 et 10 MHz). `Tick = u64` (débordement après 5,5 ans).
| Constante | Valeur | Calcul |
|---|---|---|
| TICKS_PER_SECOND | 105 840 000 000 | |
| TICKS_PER_68K | 5 292 | 105,84 GHz / 20 MHz |
| TICKS_PER_Z80 | 12 500 | / 8,4672 MHz |
| TICKS_PER_ICS | 3 125 | / 33,8688 MHz |
| TICKS_PER_PIXEL | 10 584 | / 10 MHz |
| TICKS_PER_RTC_SECOND | 105 840 000 000 | 1 s |

## Trame (raw params MAME : `set_raw(50_MHz_XTAL/5, 640, 0, 448, 264, 0, 224)`, pgm.cpp l.520)
| Constante | Valeur |
|---|---|
| PIXELS_PER_LINE | 640 (visibles 0..447) |
| LINES_PER_FRAME | 264 (visibles 0..223) |
| SCREEN_W × SCREEN_H | 448 × 224 |
| TICKS_PER_LINE | 6 773 760 (= 640 × 10 584) |
| TICKS_PER_FRAME | 1 788 272 640 (= 264 × 6 773 760 = 337 920 horloges 68000 exactement) |
| VBLANK_START_LINE | 224 -> TICKS_VBLANK_START = 1 517 322 240 |
| FRAME_HZ | 105 840 000 000 / 1 788 272 640 = 59,185 606 Hz |

## Événements de trame (machine démarrée à t = 0 = début de la ligne 0 de la trame 0)
- **VBLANK** (front montant, ligne 224) de chaque trame k : t = k × TICKS_PER_FRAME + TICKS_VBLANK_START. Ordre (ADR-004, leçon du CPS1 :
  `screen.cpp vblank_begin` appelle `frame_update` AVANT les callbacks) : (1) rendu de l'image avec la liste de sprites copiée au VBLANK
  précédent ; (2) `get_sprites()` (copie de la liste depuis la RAM principale) ; (3) IRQ6 maintenue (HOLD_LINE). pgm.cpp l.490-501.
- **IRQ4** (« vblank end », minuterie de ligne, ligne 0) : t = k × TICKS_PER_FRAME pour k ≥ 1 (MAME `time_until_pos` repousse d'une trame
  une position égale à la position courante : pas d'IRQ4 à t = 0 — Q-IRQ4). HOLD_LINE. Désactivable (`irq4_disabled`, inutilisé par les jeux
  Cave). pgm.cpp l.459-472.
- Une trame de `run_frame` = [k × F, (k+1) × F[ avec F = TICKS_PER_FRAME, frontières ABSOLUES (multiples de F ; leçon du CPS1 : ne jamais repartir
  de `now`, qui contient le dépassement de la dernière instruction). Après le n-ième `run_frame`, l'image = n-ième rendu = capture MAME n.

## Son
- ICS2115 : un échantillon toutes les 32 × (voix_actives + 1) horloges ICS (ics2115.cpp l.155, l.1063 `0x0e`) : 1 024 horloges (32 voix,
  33 075 Hz, 3 200 000 ticks) au reset ; 768 horloges (24 voix, 44 100 Hz) si le jeu écrit 23 dans le registre 0x0E.
- Sortie du cœur : 33 075 Hz fixes, mono. Échantillon de sortie j produit à t = j × 3 200 000 = dernier échantillon ICS produit à un instant
  ≤ t (maintien d'ordre 0) ; mono = clamp((G + D) / 32768, -1, 1) (pgm.cpp l.528 + l.540 : les deux sorties ICS sur un haut-parleur mono).
  ≈ 558,8 échantillons par trame.
