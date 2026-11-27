# 05 — Protections (source : ref/mame-pgm/pgmprot_*.cpp, igs025/igs022/igs028.cpp, MAME 0.287)

Crate `pgm-prot` : `pub enum Protection { None, CaveSim(CaveSim), Asic3(Asic3), Igs025_012(..), Igs025_022(..), .. }` avec
`fn read(&mut self, addr: u32) -> Option<u16>` (None = adresse non gérée par la protection), `fn write(&mut self, addr: u32, data: u16, uds: bool, lds: bool) -> bool`
(true = gérée), `fn reset(&mut self)`. Le bus 68000 interroge la protection AVANT la carte de base pour les plages qu'elle déclare.

## Simulation IGS027A « type 1 Cave » (P4) — pgmprot_igs027a_type1.cpp
Utilisée par ddp3, ddpdoj*, espgal, ket (la ROM interne ARM n'est pas dumpée : NO_DUMP ; MAME simule les commandes, l.1823-1845).
État : `value0: u16, value1: u16, valuekey: u16, valueresponse: u32, curslots: i32, slots: [u32; 0x100], simregion: i32, lastcommand: u32`, tout à 0
au démarrage (pgmprot_igs027a_type1.h l.43-49, l.102).
- Plage : 3 mots à `base` (0x500000 ddp3/ddpdoj* ; 0x400000 espgal/ket), décalage `o = (addr - base) >> 1` ∈ {0, 1, 2} (l.1828, l.1836, l.1844).
- Lecture (`arm7_type1_sim_r`, l.469-489) : `realkey = (valuekey >> 8) | valuekey` ; o = 0 -> `(valueresponse & 0xFFFF) ^ realkey` ;
  o = 1 -> `(valueresponse >> 16) ^ realkey` ; o = 2 -> 0xFFFF.
- Écriture (`arm7_type1_sim_w`, l.1762-1795) : o = 0 -> `value0 = data` ; o = 1 -> si `(data >> 8) == 0xFF` : `valuekey = 0xFF00` ;
  `realkey = (valuekey >> 8) | valuekey` ; puis `valuekey = (valuekey + 0x100) & 0xFF00`, si `valuekey == 0xFF00` : `valuekey = 0x100` ;
  `data ^= realkey` ; `value1 = data` ; `value0 ^= realkey` ; `lastcommand = value1 & 0xFF` ; exécuter la commande ; o = 2 -> rien.
  (Les accès octet sont traités comme des accès mot, gestionnaires `16sm` de MAME.)
- Commandes (`command_handler_ddp3`, l.491-532) :
| Cmd | Effet |
|---|---|
| 0x40 | `valueresponse = 0x880000` ; `slots[(value0 >> 10) & 0x1F] = (slots[(value0 >> 5) & 0x1F] + slots[value0 & 0x1F]) & 0xFFFFFF` |
| 0x67 | `valueresponse = 0x880000` ; `curslots = (value0 & 0xFF00) >> 8` ; `slots[curslots] = (value0 & 0xFF) << 16` |
| 0xE5 | `valueresponse = 0x880000` ; `slots[curslots] |= value0 & 0xFFFF` |
| 0x8E | `valueresponse = slots[value0 & 0xFF]` |
| 0x99 | `simregion = 0` ; `valuekey = 0x100` ; `valueresponse = 0x00880000 | (simregion << 8)` |
| autre | `valueresponse = 0x880000` (MAME l'affiche par printf : ici rien) |

## Protections des jeux PGM standard (P6) — ports 1:1, plages d'adresses lues dans le fichier source de chaque carte
| Puce | Fichier | Jeux |
|---|---|---|
| ASIC3 | pgmprot_orlegend.cpp l.19-231 | orlegend* |
| IGS025 (+ IGS012) | igs025.cpp l.19-339 ; pgmprot_igs025_igs012.cpp l.26-225 | drgw2* |
| IGS025 + IGS022 (DMA chiffré, ROM `igs022`) | igs022.cpp l.22-416 ; pgmprot_igs025_igs022.cpp l.34-447 | killbld*, drgw3*, dwex* |
| IGS027A type 1 simulé (autres commandes) | pgmprot_igs027a_type1.cpp l.576-1760 (puzzli2, py2k2, pstars, kov, oldsplus) | kov, kovplus, puzlstar, puzzli2, py2k2, oldsplus |
