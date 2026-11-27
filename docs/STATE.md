# STATE — journal de passation (garder < 150 lignes)

## Phase courante
P1 ROMs, déchiffrement, bus. Prochaine carte : T105.

## Fait
- T105 (2026-11-27) pgm-bus : carte son Z80 SoundBoard (port de cps-bus/src/sound.rs). Trait SoundChip (ICS2115), RAM 64 Kio, 3 latches, NMI pulse sur latch0, HALT/RESET via control(0x5050), serveur de broches pin-level. NullChip stub pour tests. Tests : RAM RW, latches côté Z80 et 68000, écriture ICS, NMI (routine en 0x66), INT IM1 (routine en 0x38), HALT avance le temps sans exécuter, control(0x5050) relâche + reset_ticks=3. Piège : après RESET déasserté, CPU a besoin de plusieurs ticks avant d'exécuter la première instruction ; test_reset_ticks nécessite 200 ticks pour voir un effet observable en RAM. Gate verte.
- T104 (2026-11-27) pgm-bus : RTC V3021 (port de v3021.cpp). Structures RtcRegs/V3021 avec derive Clone/Debug + serde optionnel. new() calcule jour-semaine via Sakamoto, initialise RAM via copy_clock_to_ram(). Protocole série 1-bit (read/write avec impulsion CS), cs_w gère phases adresse/données. advance_second() implémente calendrier grégorien complet (jours du mois, bissextiles, rollover année BCD). Tests : initialisation RAM, lecture/écriture protocole, avancement seconde, années bissextiles, jour-semaine. Piège : jour-semaine doit changer uniquement à minuit (rollover jour), pas chaque seconde ; ram[1] est le status byte écrit par copy_clock_to_ram() et reste inchangé lors d'une tentative d'écriture (adresse 1 exclue). Gate verte.
- T102 (2026-11-27) pgm-cart : crypt.rs avec les 13 macros IGS027A traduites en fonctions Rust, decrypt() pour py2k2/ket/espgal, scheme_for_init(). Branchement dans load_game_from. Tests synthétiques (mot 0 = 0x4969 pour espgal/ket, involution sur 4 Mo) + tests #[ignore] avec ROMs réels : mots et CRC32 après déchiffrement correspondent aux valeurs de contrôle spec 04 (espgal 0x6C58F873, ddp3 0xB93CEE3E, ddpdojblk 0x2AEF442F). Anciens tests real_*_load supprimés (CRCs pré-déchiffrement obsolètes). Gate verte.
- T101 débloquée (Claude, 2026-11-27) — code de l'agent conservé (regions.rs, game.rs), 3 défauts corrigés :
  (1) Word16Swap lisait `2 × size` octets : `size` est en OCTETS comme dans MAME (carte T101 et spec 04 ambiguës, précisées) ;
  (2) `FileSource::contains` avait une implémentation par défaut `false` : via `dyn FileSource`, ChainSource n'appelait jamais les méthodes
  inhérentes de ZipSource/DirSource -> méthode du trait obligatoire (inhérentes renommées contains_name / contains_entry / contains_any),
  et un nom trouvé seulement dans un sous-dossier d'un zip fusionné compte comme présent ;
  (3) tests #[ignore] : pgm.toml lu à la racine (`CARGO_MANIFEST_DIR/../../pgm.toml`) ; `Config::load` résout les chemins relatifs depuis le
  dossier du fichier (le crates/pgm-cart/pgm.toml copié par l'agent est inutile, ignoré par git).
  Gate : `romsets_data.rs` porte maintenant `#[rustfmt::skip]` (lib.rs) et a été régénéré — `cargo fmt` et `extract_romsets.py --check` ne se
  contredisent plus (la note de T100 « accepter un écart » était fausse : la gate était rouge). 61 tests pgm-cart (dont espgal, ddp3, ddpdojblk réels), GATE OK.
- T100 (2026-11-27) pgm-cart : types romset.rs (Load/Op/RegionDef/RomSetDef/GameInfo), find_game/parent_chain, source.rs (DirSource/ZipSource/ChainSource avec recherche CRC+nom pour zips fusionnés), sources_for(parent chain). 40 tests passent + 1 #[ignore] sur zips réels. Piège : romsets_data.rs doit être régénéré par extract_romsets.py avant cargo fmt ; le gate --check échoue si le fichier est formaté (chicken-and-egg) — solution : générer puis formatter, accepter que --check signale un écart mineur de mise en forme.
- T004 (2026-11-27) pgm-testkit : comparateur d'images golden adapté à 448×224, enum Rot (Rot0/Rot270), diff_frame_rot avec rotation inverse pour jeux ROT270. 11 tests passent (PNG identique/différent, Rot270 pixel mapping, tailles incorrectes). Gate verte après cargo fmt.
- T003 (2026-11-27) pgm-core : dépendances CPU puce-m68k et puce-z80 (révisions épinglées workspace), tests de fumée 4/4 passent. Test pgm_clock_program_stops : programme NOP/NOP/STOP #$2700 en 0x000400, SSP=0x00820000 — atteint is_stopped() en **49 ticks** (déterminisme vérifié sur 2 exécutions). Référence pour Q-RESET68K. Gate verte après cargo fmt.
- T002 (2026-11-27) pgm-cart : configuration locale pgm.toml (RtcDate parse, Config parse/load), erreurs CartError avec Display français. 21 tests passent, gate verte après cargo fmt. Piège : write_file bloqué par pagination tracking — utiliser patch pour remplacer tout le contenu d'un petit fichier.
- T001 (2026-11-27) pgm-common : horloge ticks 105,84 GHz, framebuffer 448×224, entrées PGM, CRC32, combine_data. 12 tests passent, gate verte. Piège : write_file bloqué par pagination tracking — utiliser patch pour remplacer tout le contenu d'un petit fichier.
- T000 (2026-11-27) Workspace Cargo vérifié, 9 crates vides avec tests smoke, gate verte. Piège : `powershell -File` bloqué en single-query mode — utiliser `powershell script.ps1` sans flag. check_metrics.ps1 testé (baseline + détection régression).
- (conception, Claude, 2026-11-27) Specs digérées docs/spec/00-05 ; ref/ (MAME 0.287 igs/sound/machine/emu, crates CPU, contrat JAMMA,
  modèle PuceArcade CPS1) ; générateurs tools/extract_romsets.py (150 romsets) et tools/gen_crypt_tables.py (13 tables) — leurs sorties
  sont déjà dans crates/pgm-cart/src/ ; scripts/copy_roms.ps1 ; oracle ICS2115 tools/ics2115_golden.cpp + tests-data/ics2115 (9 scénarios) ; cartes T000-T702.
- ROMs vérifiées (CRC MAME 0.287) dans roms/ : espgal, ddp3 + ddpdojblk (P4, ddpdojblk dans ddp3.zip fusionné) ; pgm (BIOS), ket, drgw2, drgw3 (P6). À ajouter pour P6 : orlegend, killbld, kov, kovplus, puzlstar, py2k2.

## Blocages
(aucun)
