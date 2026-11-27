# 02 — Vidéo IGS023 (source : ref/mame-pgm/igs023_video.cpp, MAME 0.287 ; ref/mame-emu/tilemap.cpp pour la sémantique du défilement)

## Mémoires
- **RAM vidéo** : 0x4000 mots (`m_videoram`, 0x8000 o), l.697-726. Vues : `bg` = mots 0x0000-0x07FF (0x800 mots utilisés), `tx` = mots
  0x2000-0x2FFF, `rowscroll` = mots 0x3800-0x3FFF.
- Accès 68000 (décalage mot `w` de 0 à 0x3FFF, l.70-88) :
  - `w < 0x2000` : `bg[w & 0x7FF]` (miroir ×4) ; `0x2000 <= w < 0x3800` : `tx[w & 0xFFF]` (tx = mots 0x2000.., le reste 0x3000-0x37FF est un miroir) ;
    `w >= 0x3800` : `videoram[w]` (rowscroll et au-delà).
  - Écriture bg/tx : **le mot entier reçoit `data`** (pas de COMBINE_DATA, l.647-651 / l.678-682, Q-BYTEWR : MAME passe à ces gestionnaires
    la donnée du bus telle quelle) ; écriture ailleurs (w >= 0x3800) : COMBINE_DATA (strobes).
- **Registres** (`m_videoregs`, 0x8000 mots, l.60-68) : lecture directe, écriture COMBINE_DATA. Utilisés : mot 0x800-0x81F = table de zoom
  (16 entrées de 32 bits, mot fort d'abord), 0x1000 = défilement Y du fond, 0x1800 = défilement X du fond, 0x2800 = défilement Y du texte,
  0x3000 = défilement X du texte (adresses 68000 0xB01000, 0xB02000, 0xB03000, 0xB05000, 0xB06000). 0xB04000 et 0xB0E000 : non émulés (MAME).
- **Données des sprites** : `sprcol` (« A », couleurs) et `sprmask` (« B », masques), régions ROM_REGION16_LE vues comme des `u16`
  petit-boutistes (mot k = octet[2k] | octet[2k+1] << 8), tailles puissances de 2 ; tout indice est masqué par `len - 1` (l.155-165, l.181).

## Palette (pgm.cpp l.331, l.525 : `palette_device::xRGB_555`, 0x900 entrées)
Entrée i = mot i de la RAM palette (0xA00000 + 2i). R = bits 14-10, V = bits 9-5, B = bits 4-0 ; extension 5->8 bits `pal5bit(v) = (v << 3) | (v >> 2)`.
Pixel final 0x00RRGGBB. Plages : sprites 0x000-0x3FF (32 palettes × 32), fond 0x400-0x7FF (32 × 32), texte 0x800-0x9FF (32 × 16) ; un pen
>= 0x900 (texte, palettes 16-31) n'a pas d'entrée : noir (Q-PAL9). Couleur de remplissage du fond d'image : pen 0x3FF (l.735, « ddp2 igs logo »).
Exemples : 0x7FFF -> 0xFFFFFF ; 0x7C00 -> 0xFF0000 ; 0x0421 -> 0x080808 ; 0x5294 -> 0xA5A5A5 ; 0x03E0 -> 0x00FF00.

## Décodage des tuiles (région `igs023`, l.15-24, l.53-56)
- **Texte 8×8×4** (`gfx_8x8x4_packed_lsb`, couleur de base 0x800) : tuile t = 32 octets à `32t` ; ligne y = 4 octets à `32t + 4y` ;
  pixel x = octet `32t + 4y + x/2` : x pair -> quartet bas, x impair -> quartet haut. Nombre de tuiles = taille / 32 ; code = `tileno % nombre`.
- **Fond 32×32×5** (`pgm32_charlayout` + REVERSEBITS, couleur de base 0x400) : flux de bits LSB d'abord : bit n = `(rom[n >> 3] >> (n & 7)) & 1`.
  Pixel (x, y) de la tuile t : base = `t * 5120 + y * 160 + x * 5` ; pen = Σ(k=0..4) bit(base + k) << k (drawgfx.cpp `readbit(...) ^ xormask 7`).
  Nombre de tuiles = taille / 640 ; code = `tileno % nombre`.
  Exemples : rom[0] = 0xE3, rom[1] = 0x01 -> tuile 0 : pixel (0,0) = 0x03, pixel (1,0) = 0x0F ; pixel (0,1) = rom[20] & 0x1F ; tuile 1, (0,0) = rom[640] & 0x1F.

## Tilemaps (l.647-693, l.733-754)
Entrée de tuile i (bg ou tx) : `code = mem[2i]`, `attr = mem[2i+1]`, couleur = `(attr & 0x3E) >> 1`, flip = `(attr & 0xC0) >> 6`
(bit 0 = flip X, bit 1 = flip Y ; `TILE_FLIPYX`). Tuile retournée : px = taille-1-px, py = taille-1-py.
- **Fond** : 64 × 16 tuiles de 32×32 (2048 × 512 px), lignes balayées (`TILEMAP_SCAN_ROWS` : i = ligne × 64 + colonne), pen transparent 31.
  Défilement par ligne (`set_scroll_rows(512)`) : pour la ligne écran y (0..223) : `sy = regs[0x1000]`, `src_y = (y + sy) & 0x1FF`,
  `sx = regs[0x1800].wrapping_add(rowscroll[y])` (u16), `src_x = (x + sx) & 0x7FF`. Pixel opaque -> bitmap = 0x400 + couleur × 32 + pen, priorité = 2.
- **Texte** : 64 × 32 tuiles de 8×8 (512 × 256 px), pen transparent 15, `src_y = (y + regs[0x2800]) & 0xFF`, `src_x = (x + regs[0x3000]) & 0x1FF`.
  Pixel opaque -> bitmap = 0x800 + couleur × 16 + pen (priorité inchangée).
Sémantique MAME du défilement : « tilemap x = écran x + scroll » (tilemap.cpp ; vérifié sur le CPS1, T204/T206).

## Liste de sprites (`get_sprites`, l.564-644) — copiée à chaque VBLANK depuis la RAM principale (mots 0..0x4FF, `sprites_r` pgm.cpp l.480)
Entrées de 5 mots, au plus 0xA00/2/5 = 256 ; arrêt à la première entrée dont `spr4 == 0`.
| Mot | Bits |
|---|---|
| spr0 | 15 x-grow ; 14-11 index de zoom X ; 10-0 X signé 11 bits : `x = (spr0 & 0x3FF) - (spr0 & 0x400)` |
| spr1 | 15 y-grow ; 14-11 index de zoom Y ; 9-0 Y signé 10 bits : `y = (spr1 & 0x1FF) - (spr1 & 0x200)` |
| spr2 | 14-13 flip (bit 0 = X, bit 1 = Y) ; 12-8 palette ; 7 priorité (1 = derrière le fond) ; 6-0 bits 22-16 de `offs` |
| spr3 | bits 15-0 de `offs` (indice de MOT dans sprmask) |
| spr4 | 14-9 largeur (×16 px) ; 8-0 hauteur (px) |
Zoom : si grow, `idx = 0x10 - idx` ; `zoom = (idx == 0xF) ? 1 : (table[2·idx] << 16) | table[2·idx+1]` (table = registres 0x800..).
Remarque : avec grow et idx = 0 -> idx = 0x10 -> lit table[0x20]/[0x21] (registres 0x820-0x821) : recopier tel quel.

## Dessin des sprites (l.105-562)
Ordre : de la DERNIÈRE entrée à la première (l.537-562). Sans zoom (`xzoom == 0 && yzoom == 0`) : `draw_sprite_new_basic` ; sinon `draw_sprite_new_zoomed`.
- Début : `aoffset = ((B[offs+1] << 16) | B[offs]) >> 2` (indice de mot dans sprcol), `abit = 0`, `boffset = offs + 2`.
- Pour chaque ligne puis chaque groupe de 16 pixels : un mot de masque `msk = B[boffset]` (bit 0 d'abord, 1 = transparent) ; pixel opaque :
  `pix = (A[aoffset] >> abit) & 0x1F` puis `abit += 5`, si `abit >= 15` : `aoffset += 1, abit = 0` (3 pixels par mot) ; pen = pix + palette × 32.
  Les lignes hors écran consomment les données sans dessiner.
- Priorité par pixel (bitmap de priorité u8 : 0 rien, 2 fond, |1 sprite déjà posé) : sprite priorité 0 : dessine si `!(pri & 1)` ; priorité 1 :
  dessine si `!(pri & 1) && !(pri & 2)` ; dans tous les cas (même non dessiné) `pri |= 1` si x dans l'écran.
- Zoom : bits du mot de zoom indexés par `compteur & 0x1F` : bit à 1 + grow = ligne/colonne doublée ; bit à 1 sans grow = sautée ; 0 = normale.
- Écran : clip x 0..447, y 0..223.

## Composition (`screen_update`, l.733-754) — à chaque VBLANK, image entière
1. bitmap (448×224, u16) = 0x3FF ; priorité = 0. 2. Fond (priorité 2). 3. Sprites (liste copiée au VBLANK précédent, ADR-004). 4. Texte.
5. Framebuffer = palette[bitmap]. Les registres et la RAM vidéo sont lus à l'instant du rendu (pas de rendu par ligne).
