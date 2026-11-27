# Oracles (générés par Claude, versionnés dans tests-data/)
Régénération : `powershell tools/oracles.ps1` (g++ requis). `git diff tests-data/` doit rester vide.

## ICS2115 — tests-data/ics2115/<scénario>_{o,s,i}.bin
Pilote `tools/ics2115_golden.cpp` : `ref/mame-sound/ics2115.cpp` (MAME 0.287) compilé TEL QUEL avec `tools/ics2115_shim/` (emu.h, logmacro.h minimaux).
- `_o.bin` : N échantillons × [G, D] en i32 LE = somme des `add_int` de toutes les voix (valeur MAME = somme / 32768).
- `_s.bin` : N octets, `read(0)` (état d'interruption) après chaque échantillon. `_i.bin` : N octets, ligne IRQ (0/1) après chaque échantillon.
Convention : horloge 33 868 800 Hz ; diviseur d = clock / rate (1024 en 32 voix, 768 en 24 voix) ; l'échantillon n (n ≥ 1) est produit à t = n × d ;
avant lui : (1) opérations planifiées « avant n » (écriture d'un registre = `write(1, reg)` puis `write(2, octet bas)` puis `write(3, octet haut)`
pour W16, seulement l'octet haut (`write(3, ..)`) pour WHI, seulement l'octet bas pour WLO ; lecture RDREG = `write(1, reg)`, `read(2)`, `read(3)`),
(2) minuteries échues (échéance <= n × d) dans l'ordre chronologique (`timer_cb(i)`, échéance += période ; changement de période à l'instant
(n-1) × d -> échéance (n-1) × d + période), (3) un échantillon. ROM : `rom(a) = (h ^ (h >> 15)) & 0xFF`, h = a × 0x9E3779B1 (u32), a < 0x200000.
Programmation d'une voix (`voice(...)` dans `main()`) : 0x4F (voix), 0x01 fc, 0x02/0x03 début, 0x04/0x05 fin, 0x0A/0x0B adresse, 0x06 incrément de volume,
0x07/0x08 début/fin de volume, 0x09 accumulateur de volume, 0x0C pan, 0x0D contrôle d'enveloppe, 0x11 adresse statique, 0x00 configuration, 0x10 = 0 (key on).
| Scénario | N | Contenu |
|---|---|---|
| silence | 1000 | rien |
| pcm8 | 1500 | voix 0, 8 bits, fc 0x0800, 0x1000-0x1800, s'arrête vers l'échantillon 1024 |
| pcm16_loop | 3000 | voix 0, 16 bits en boucle, fc 0x0300 (interpolation), pan 0x20 |
| ulaw_bidir | 3000 | voix 0, u-law, boucle bidirectionnelle, pan 0xE0 |
| vol_env | 3000 | voix 0, enveloppe de volume active (incr 0x45, 0x10-0xF0) |
| irq_osc | 400 | voix 0, IRQ de fin d'oscillateur ; lecture du registre 0x0F avant l'échantillon 200 |
| timers | 1000 | minuteries 0 puis 1, IRQ activées (0x4A), acquittements par lecture de 0x40 / 0x41 |
| multi | 2000 | voix 0, 1, 2, 31 (adresse statique 1), arrêt de la voix 1 (0x10 = 0x0F) avant l'échantillon 800 |
| voices24 | 2000 | mode 24 voix (0x0E = 23 -> 44 100 Hz), voix 0 et 23 |
Le détail exact des écritures est dans `main()` de tools/ics2115_golden.cpp (référence pour les tests Rust, carte T306).

## Captures MAME (golden, NON versionnées)
`powershell tools/mame_golden.ps1 -Game <jeu> -Frames 120,600,1500,3000 -Out tests-data/golden/<jeu>` (MAME 0.287, `X:\Mame_0287\mame.exe`,
une exécution par trame, configuration et NVRAM vierges, son coupé). Sortie : `f%06d.png` (ex. `f000120.png`).
Les jeux ROT270 (espgal, ddp3, ddpdojblk) donnent des PNG **224 × 448** (image tournée de 270° comme à l'écran) : le comparateur de
pgm-testkit les ramène en 448 × 224 (`diff_frame_rot`, carte T004). Les jeux ROT0 donnent 448 × 224.
