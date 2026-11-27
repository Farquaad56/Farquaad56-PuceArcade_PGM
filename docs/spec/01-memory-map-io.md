# 01 — Cartes mémoire et entrées/sorties (source : ref/mame-pgm/pgm.cpp l.221-366, l.373-455 ; pgmprot_igs027a_type1.cpp l.180-185, l.2490-2518)

## 68000 — carte de base (`pgm_base_mem`, pgm.cpp l.324-354), commune à tous les PGM
Adresses sur 24 bits (`addr & 0xFF_FFFF`). Accès mot ; les octets passent par les strobes UDS (octet pair, bits 15-8) / LDS (octet impair, bits 7-0).
| Plage | Rôle | Détail |
|---|---|---|
| 0x700006-0x700007 | « watchdog » | écriture ignorée (l.326) |
| 0x800000-0x8FFFFF | RAM principale 128 Kio (0x20000 o) | miroir : `(addr & 0x1FFFF)` (l.328, `mirror(0x0e0000)`) ; partagée avec la NVRAM « sram » (§NVRAM) ; les 0xA00 premiers octets = liste de sprites (02 §Sprites) |
| 0x900000-0x9FFFFF | RAM vidéo IGS023 (VideoPort) | décalage mot `w = (addr & 0x7FFF) >> 1` (l.330, `mirror(0x0f8000)`) ; 02 §RAM vidéo |
| 0xA00000-0xA011FF | RAM palette 0x900 mots | lecture/écriture normales (strobes) ; 02 §Palette |
| 0xB00000-0xB0FFFF | registres vidéo (0x8000 mots) | `COMBINE_DATA` (l.332) ; 02 §Registres |
| 0xC00002-0xC00003 | latch son 0 (octet impair 0xC00003) | lecture = latch0 ; écriture = latch0 puis **NMI** Z80 (impulsion) (l.341, l.291-296) |
| 0xC00004-0xC00005 | latch son 1 (0xC00005) | lecture/écriture latch1 (l.342) |
| 0xC00006-0xC00007 | RTC V3021 (0xC00007) | lecture : bit 0 = `v3021.read()` ; écriture : `v3021.write(data & 0xFF)` (l.343) |
| 0xC00008-0xC00009 | contrôle Z80 (mot) | écriture : `data == 0x5050` -> reset ICS2115 + Z80 relâché (HALT=0) + reset Z80 ; sinon Z80 en HALT (l.262-278) |
| 0xC0000A-0xC0000B | « z80_ctrl » | écriture ignorée (l.280-283) |
| 0xC0000C-0xC0000D | latch son 2 (0xC0000D) | lecture/écriture latch2 (l.346) |
| 0xC08000-0xC08001 | entrées P1P2 | lecture (§Entrées) |
| 0xC08002-0xC08003 | entrées P3P4 | lecture |
| 0xC08004-0xC08005 | entrées Service | lecture |
| 0xC08006-0xC08007 | DSW (lecture) / compteurs de pièces (écriture, bits 0-3, sans effet émulé) | |
| 0xC10000-0xC1FFFF | fenêtre sur la RAM du Z80 (64 Kio) | octet à l'adresse A <-> `z80_ram[A - 0xC10000]` ; mot pair = (ram[o] << 8) \| ram[o+1] (l.353, l.243-260) |
Octets « vides » des registres 8 bits (0xC00002, 0xC00004, 0xC00006, 0xC0000C : octet pair) : lecture 0, écriture ignorée.
Toute autre adresse non listée : lecture 0, écriture ignorée (valeur « unmap » par défaut de MAME : 0 — Q-UNMAP).
Synchronisation Z80 de MAME (`z80_sync`, `retry_access`, l.229-241) : sert seulement à rattraper le Z80 ; ici l'ordonnanceur rattrape la carte
son à chaque horloge 68000 (03 §Ordonnancement) : accès direct, un seul effet par accès.

## 68000 — ROM selon la machine
- **Cave** (`cavepgm_mem`, type1.cpp l.180-185 ; ddp3, ddpdoj*, espgal, ket) : 0x000000-0x3FFFFF = ROM (région maincpu, 4 Mio, après
  déchiffrement 04 §Déchiffrement) ; protection simulée : 0x500000-0x500005 (init_ddp3) ou 0x400000-0x400005 (init_espgal, init_ket) (05).
- **PGM standard** (`pgm_basic_mem`, l.356-366 ; P6) : 0x000000-0x0FFFFF = BIOS (région maincpu 0..0xFFFFF), 0x100000-0x3FFFFF = jeu
  (`bank1` = région maincpu à partir de 0x100000). Les protections IGS ajoutent leurs plages (05).
Écritures dans la ROM : ignorées.

## NVRAM « sram » (pgm.cpp l.514 `NVRAM(config, "sram", DEFAULT_ALL_0)`)
La RAM principale EST la NVRAM. Au démarrage (machine neuve) : si le romset a une région `sram` (ddp3 : ddp3_defaults.nv ; ddpdojblk :
ddp3blk_defaults.nv « needed to boot »), elle est copiée octet par octet dans la RAM ; sinon RAM = 0. MAME copie les octets dans un tableau
de u16 natifs (hôte petit-boutiste) : **mot 68000 k = fichier[2k] | (fichier[2k+1] << 8)** (Q-NVRAM : si le jeu signale des réglages corrompus,
essayer l'ordre gros-boutiste). Le reset (touche F3 de MAME) ne recharge PAS la NVRAM. Les golden MAME sont pris avec une NVRAM vierge.

## Z80 (son, pgm.cpp l.309-320)
- Mémoire : 0x0000-0xFFFF = 64 Kio de RAM (chargée par le 68000 via 0xC10000).
- E/S (adresse de port 16 bits complète, `in a,(c)` / `out (c),a`) :
| Port | Rôle |
|---|---|
| 0x8000-0x8003 | ICS2115 `read(port & 3)` / `write(port & 3, data)` |
| 0x8100-0x81FF | lecture latch2 ; écriture latch2 (`z80_latch3_w`) |
| 0x8200-0x82FF | lecture/écriture latch0 |
| 0x8400-0x84FF | lecture/écriture latch1 |
| autres | lecture 0, écriture ignorée |
- Interruptions : NMI = impulsion à chaque écriture 68000 de latch0 ; INT = ligne IRQ de l'ICS2115 (niveau, active tant que l'ICS la tient) ;
  donnée lue au cycle d'acquittement = 0xFF. Reset machine : Z80 en HALT (l.474-478) jusqu'à une écriture 0x5050 en 0xC00008.
- Les 3 latches (`generic_latch_8`) sont de simples octets partagés (lecture non destructive) ; valeur initiale 0 ; l'écriture prend effet
  immédiatement (MAME la diffère au prochain « timeslice » : Q-LATCH).

## Entrées (actives basses, INPUT_PORTS pgm l.373-455, espgal/ddp3 type1.cpp l.2490-2518)
| Port | Bits |
|---|---|
| P1P2 (0xC08000) | 0 START1, 1 HAUT, 2 BAS, 3 GAUCHE, 4 DROITE, 5 B1, 6 B2, 7 B3 (joueur 1) ; 8 START2, 9-15 idem joueur 2 |
| P3P4 (0xC08002) | même disposition, joueurs 3-4 (espgal/ddp3 : inutilisé, lu 0xFFFF) |
| Service (0xC08004) | 0-3 PIÈCE1-4, 4 TEST (P1+P2), 5 SERVICE (P1+P2), 6 TEST (P3+P4), 7 SERVICE (P3+P4), 8 B4 J1, 9 B4 J2, 10 B4 J3, 11 B4 J4, 12-15 inutilisés (1) |
| DSW (0xC08006) | bits 0-7 = DIP SW1 (actifs bas) ; bits 8-15 = 0 (Q-DSW) |
Valeurs au repos : P1P2 = P3P4 = Service = 0xFFFF. DIP par défaut : 0xFF (pgm : bit0 test=off, Music=on, Voice=on, Free=off, Stop=off ;
espgal/ddp3 : 8 inconnus actifs bas). Boutons utilisés : espgal 4 (B1-B4), ddp3 3 (B1-B3, « No button 4 »), PGM standard 4.

## RTC V3021 (ref/mame-machine/v3021.cpp)
Série 1 bit : `read()` (l.202-211) renvoie `io_r() & 1` puis impulsion CS ; `write(d)` (l.213-225) : `io_w(d & 1)` puis impulsion CS.
Date initiale = `system.rtc` de pgm.toml (défaut 2000-01-01 00:00:00 ; jour de la semaine 1-7 avec 1 = dimanche comme `dirtc` de MAME :
2000-01-01 = samedi = 7 ; jamais l'horloge système) ; avance d'une seconde toutes les TICKS_PER_RTC_SECOND (calendrier grégorien : 60 s, 60 min, 24 h, jours du mois, années bissextiles,
année 2 chiffres BCD).
