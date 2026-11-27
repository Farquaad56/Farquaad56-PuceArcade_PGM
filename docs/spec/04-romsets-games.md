# 04 — Romsets, chargement, déchiffrement (source : ref/mame-pgm/pgm.cpp l.553-5502, pgmcrypt.cpp, MAME 0.287)

## Table générée
`crates/pgm-cart/src/romsets_data.rs` = `python tools/extract_romsets.py` (150 romsets, 150 lignes GAME). Régions conservées : maincpu, igs023,
sprcol (`igs023:sprcol`), sprmask (`igs023:sprmask`), ics, sram, prot, user1, igs022 ; macros PGM_68K_BIOS / PGM_AUDIO_BIOS / PGM_VIDEO_BIOS
et DDP2_* développées. Types (`romset.rs`) :
```rust
pub enum Load { Byte, Byte16, Word16Swap }
pub enum Op { Load { kind: Load, file: &'static str, offset: u32, size: u32, crc: u32, bios: u8 }, Continue { offset: u32, size: u32 },
              Ignore { size: u32 }, NoDump { file: &'static str } }
pub struct RegionDef { pub name: &'static str, pub size: u32, pub fill: u8, pub ops: &'static [Op] }
pub struct RomSetDef { pub name: &'static str, pub regions: &'static [RegionDef] }
pub struct GameInfo { pub name: &'static str, pub parent: &'static str, pub machine: &'static str, pub input: &'static str,
                      pub init: &'static str, pub rotation: u16, pub maker: &'static str, pub title: &'static str,
                      pub not_working: bool, pub romset: &'static RomSetDef }
```
`bios` : 0xFF = toujours chargé ; 0 ou 1 = chargé seulement si `system.bios` vaut cette valeur (BIOS PGM v2 = 0 par défaut, v1 = 1).

## Sémantique des opérations (rom_load de MAME)
Les régions sont des tableaux d'octets dans l'ORDRE DE LA RÉGION MAME :
- `maincpu` (68000, gros-boutiste) : stockée « vue 68000 » : mot à l'adresse paire a = (r[a] << 8) | r[a+1].
- `sprcol`, `sprmask` (ROM_REGION16_LE) et les autres : octets du fichier tels quels (les u16 de sprcol/sprmask sont petit-boutistes).
| Op | Effet |
|---|---|
| Load Byte | `r[offset + i] = f[i]` pour i < size |
| Load Byte16 | `r[offset + 2i] = f[i]` pour i < size (un octet sur deux) |
| Load Word16Swap | maincpu : le fichier contient des mots petit-boutistes -> `r[offset + 2i] = f[2i+1]`, `r[offset + 2i + 1] = f[2i]` ; autre région : copie inversée identique |
| Continue | suite du DERNIER fichier chargé : `size` octets suivants à `offset` (même mode) |
| Ignore | saute `size` octets du dernier fichier |
| NoDump | aucun octet (région laissée à `fill`) ; le jeu reste chargeable |
Recherche d'un fichier : zip du jeu puis zip du parent (`GameInfo.parent`, récursif), par nom (insensible à la casse) puis par CRC32 ;
dossier `<roms_dir>/<jeu>/` accepté aussi. Le fichier peut être plus grand que `size` : seuls les `size` premiers octets (après la position courante)
comptent ; CRC calculé sur le fichier entier ; CRC différent = erreur (sauf `allow_bad_crc`).
Vérifiés sur les zips de l'utilisateur (MAME 0.287) : ddp3.zip (10 fichiers), ddpdojblk.zip (2 fichiers + parent ddp3), espgal.zip (fusionné avec espgalbl).

## Jeux cibles (P4)
| Jeu | Parent | Machine / init | Rot. | maincpu | Déchiffrement | Protection |
|---|---|---|---|---|---|---|
| espgal | — | pgm_arm_type1_cave / init_espgal | 270 | espgaluda_v100.u38 à 0 (2 Mio) | espgal, base 0 | sim. 0x400000 |
| ddp3 | — | pgm_arm_type1_cave / init_ddp3 | 270 | ddp3_bios.u37 à 0 + ddp3_v101_16m.u36 à 0x100000 | py2k2, base 0x100000 | sim. 0x500000 |
| ddpdojblk | ddp3 | idem ddp3 | 270 | ddp3_bios.u37 (parent) + ddb10_10_8_434f.u45 à 0x100000 | py2k2, base 0x100000 | sim. 0x500000 |
Valeurs de contrôle après chargement + déchiffrement (calculées par Claude sur les zips de l'utilisateur) : mots 68000 0..7 et CRC32 des
0x400000 premiers octets (vue 68000) :
- espgal : `0082 0000 0011 1FD4 0011 20C4 0011 2106`, CRC32 = 0x6C58F873
- ddp3 : `0082 0000 0000 04D0 0000 05BA 0000 0604` ; mots en 0x100000 : `0082 0000 0013 B7B8 0013 B81A 0013 B85C` ; CRC32 = 0xB93CEE3E
- ddpdojblk : mêmes 8 premiers mots et mêmes mots en 0x100000 que ddp3 ; CRC32 = 0x2AEF442F

## Déchiffrement IGS027A (pgmcrypt.cpp l.28-70 macros ; py2k2 l.699-722 ; ket l.744-768 ; espgal l.789-833)
Sur la région maincpu, à partir de `base` (0 pour ket/espgal, 0x100000 pour py2k2), pour i dans 0..0x200000 (mots) :
`x = mot68k(base + 2i)` ; appliquer dans l'ordre les macros du schéma (chacune : `if (cond(i)) x ^= bit`) ; `x ^= TAB[i & 0xFF] << 8` ; réécrire.
Les tables (`PY2K2_TAB`, `KET_TAB`, `ESPGAL_TAB`, …) sont générées dans `crypt_tables.rs` par `python tools/gen_crypt_tables.py`.
| Schéma | Macros dans l'ordre |
|---|---|
| py2k2 (ddp3, ddpdoj*) | CRYPT1, CRYPT2_ALT3, CRYPT3_ALT, CRYPT4_ALT, CRYPT5, CRYPT6_ALT, CRYPT7, CRYPT8 |
| ket | CRYPT1, CRYPT2_ALT, CRYPT3_ALT3, CRYPT4_ALT, CRYPT5, CRYPT6, CRYPT7, CRYPT8_ALT |
| espgal | CRYPT1, CRYPT2_ALT3, CRYPT3_ALT2, CRYPT4_ALT, CRYPT5_ALT, CRYPT6_ALT, CRYPT7, CRYPT8_ALT |
Macros (pgmcrypt.cpp l.28-70) : CRYPT1 `(i & 0x040480) != 0x000080` -> ^0x0001 ; CRYPT2_ALT `(i & 0x004008) == 0x004008` -> ^0x0002 ;
CRYPT2_ALT3 `(i & 0x084008) == 0x084008` -> ^0x0002 ; CRYPT3_ALT `(i & 0x000030) == 0x000010 && (i & 0x180000) != 0x080000` -> ^0x0004 ;
CRYPT3_ALT2 `(i & 0x000030) == 0x000010` -> ^0x0004 ; CRYPT3_ALT3 `(i & 0x080030) == 0x000010` -> ^0x0004 ; CRYPT4_ALT `(i & 0x000042) != 0x000042` -> ^0x0008 ;
CRYPT5 `(i & 0x008100) == 0x008000` -> ^0x0010 ; CRYPT5_ALT `(i & 0x048100) == 0x048000` -> ^0x0010 ; CRYPT6 `(i & 0x002004) != 0x000004` -> ^0x0020 ;
CRYPT6_ALT `(i & 0x022004) != 0x000004` -> ^0x0020 ; CRYPT7 `(i & 0x011800) != 0x010000` -> ^0x0040 ; CRYPT8 `(i & 0x004820) == 0x004820` -> ^0x0080 ;
CRYPT8_ALT `(i & 0x000820) == 0x000820` -> ^0x0080.

## Jeux PGM standard (P6, BIOS pgm.zip requis)
BIOS = parent `pgm` (région maincpu : pgm_p02s.u20 (bios 0) ou pgm_p01s.u20 (bios 1) à 0 ; igs023 : pgm_t01s.rom à 0 ; ics : pgm_m01s.rom à 0).
Cibles : orlegend (ASIC3), drgw2 (IGS025 + IGS012), killbld / drgw3 (IGS025 + IGS022), ket (Cave, KET_TAB), kov/kovplus/puzlstar/py2k2/
oldsplus/kovshp (simulations type 1). Les jeux à ARM réel (kovsh, photoy2k, kov2, ddp2, martmast, dmnfrnt, theglad, svg…) exigent un crate
ARM7 qui n'existe pas : hors périmètre (T702).
