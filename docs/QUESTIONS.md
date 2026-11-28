# Questions ouvertes

## Décisions prises à la conception (2026-11-27)
- Jeux prioritaires : espgal, puis ddp3 et ddpdojblk (Cave sur PGM : BIOS intégré, protection IGS027A simulée par MAME, pas d'ARM à émuler).
  Ensuite (P6) les jeux IGS sur BIOS pgm.zip dont la protection n'exige pas d'ARM : orlegend, drgw2, killbld, drgw3, kov, kovplus, puzlstar, py2k2, oldsplus, ket.
- Jeux à ARM réel (IGS027A émulé : kovsh, photoy2k, kov2*, ddp2*, martmast, dmnfrnt, theglad, svg, happy6, killbldp…) : hors périmètre tant qu'un crate ARM7 n'existe pas (T702).
- Référence vidéo : MAME 0.287 (`X:\Mame_0287`) ; captures par tools/mame_golden.ps1.

## Décision demandée à l'utilisateur
- [OUVERT] Q-ARM7 : lancer la phase P8 (crate `puce-arm7` séparé + intégration IGS027A type 1/2/3, ADR-006, 79 romsets) ? Proposé : oui, en commençant par le type 1 (kovsh, photoy2k).

## Points ouverts (à trancher par les golden, T701)
- [INFO] Trame 600 (T701/T612) : écart constant de ~1,1-1,3 % sur les jeux IGS = l'horloge du BIOS (date et heure RTC) : MAME prend l'heure du PC,
  nous `system.rtc` de pgm.toml (2000-01-01). Pas un défaut d'émulation ; les jeux Cave (BIOS intégré sans écran d'horloge) sont à 0 %.
- Variantes rejouables : `PGM_EXPERIMENT=<NOM> cargo run --release -p pgm-core --example golden_check` (pgm-common/src/experiment.rs).
- [RÉSOLU] Q-VBL (T701, 2026-11-28 : `golden_check`, 12 jeux × trames 120/1500/3000 = 36 comparaisons ; référence actuelle 36/36 identiques au pixel près) : variante « copie des sprites puis rendu » (`VBL_SPRITES_FIRST`) = 22/36 identiques, moyenne 3,74 % (espgal 16 %, ddp3 39 %, orlegend 38 % à la trame 3000) -> ADR-004 confirmé. Énoncé d'origine : ordre au VBLANK = rendu, puis copie des sprites, puis IRQ6 (ADR-004, comme le CPS1). Si les sprites sont décalés d'une trame : inverser (ADR).
- [RÉSOLU] Q-IRQ4 (T701, 2026-11-28 : `golden_check`, 12 jeux × trames 120/1500/3000 = 36 comparaisons ; référence actuelle 36/36 identiques au pixel près) : variante IRQ4 dès t = 0 (`IRQ4_T0`) = 36/36, sans effet observable -> décision actuelle gardée. Énoncé : première IRQ4 à t = 1 trame (pas à t = 0).
- [RÉSOLU] Q-NVRAM (T701, 2026-11-28 : `golden_check`, 12 jeux × trames 120/1500/3000 = 36 comparaisons ; référence actuelle 36/36 identiques au pixel près) : ordre inverse (`NVRAM_BE`) = 33/36, ddpdojblk 18,6 / 18,8 / 92,7 % (seul jeu « NVRAM needed to boot ») -> ordre actuel confirmé. Énoncé : ordre des octets de la NVRAM par défaut (mot = fichier[2k] | fichier[2k+1] << 8).
- [OUVERT] Q-LATCH (T701 : non testé — l'écriture différée au prochain timeslice demande de changer l'ordonnanceur, hors « une hypothèse derrière un drapeau » ; aucun écart son/image observé : espgal WAV identique à MAME, 36/36 golden) : écriture des latches son immédiate (MAME : au prochain timeslice).
- [RÉSOLU] Q-BYTEWR (T701, 2026-11-28 : `golden_check`, 12 jeux × trames 120/1500/3000 = 36 comparaisons ; référence actuelle 36/36 identiques au pixel près) : COMBINE_DATA sur bg/tx (`BYTEWR_COMBINE`) = 36/36, sans effet -> mot entier gardé (comme MAME `bg_videoram_w`). Énoncé : écriture octet dans la RAM bg/tx = mot entier `data` tel que fourni par le CPU.
- [RÉSOLU] Q-DSW (T701, 2026-11-28 : `golden_check`, 12 jeux × trames 120/1500/3000 = 36 comparaisons ; référence actuelle 36/36 identiques au pixel près) : bits 8-15 à 1 (`DSW_FF`) = 36/36, sans effet -> 0 gardé. Énoncé : bits 8-15 du port DSW lus à 0.
- [RÉSOLU] Q-UNMAP (T701, 2026-11-28 : `golden_check`, 12 jeux × trames 120/1500/3000 = 36 comparaisons ; référence actuelle 36/36 identiques au pixel près) : 0xFFFF (`UNMAP_FFFF`) = 36/36, sans effet -> 0 gardé (valeur par défaut de MAME ; essai côté 68000 seulement). Énoncé : lecture d'une adresse non mappée = 0 (68000 et Z80).
- [RÉSOLU] Q-PAL9 (T701, 2026-11-28 : `golden_check`, 12 jeux × trames 120/1500/3000 = 36 comparaisons ; référence actuelle 36/36 identiques au pixel près) : pen modulo 0x900 (`PAL9_WRAP`) = 36/36, sans effet -> noir gardé. Énoncé : pens >= 0x900 (texte, palettes 16-31) affichés en noir.
- [OUVERT] Q-RESET68K : la séquence de reset de puce-m68k peut différer de quelques horloges de celle de MAME.
- [OUVERT] Q-AUDIOCLK : l'audio suit la vidéo (59,1856 Hz) ; dérive gérée par le frontal JAMMA.

## T407 — savestates : structures sans derive serde (2026-11-28)
Les structures suivantes n'ont pas `#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]` et bloquent l'implémentation des savestates. Règle AGENTS.md : ne pas modifier un autre crate pour ajouter ces derives — à trancher par le concepteur.
- [RÉSOLU, Claude 2026-11-28] dérivations ajoutées (voir STATE.md) — `PgmBus<V,C>` (crates/pgm-bus/src/map68k.rs:48) — contient ram, palette, inputs, prot, rtc, sound ; nécessaire pour sérialiser l'état du bus 68000.
- [RÉSOLU] `SoundBoard<C>` (crates/pgm-bus/src/sound.rs:17) — contient ram, latch, time, halted, nmi_pulse, reset_ticks ; nécessaire pour sérialiser la carte son Z80.
- [RÉSOLU] `ClockedIcs2115` (crates/pgm-ics2115/src/clocked.rs:9) — contient chip, time, base, n, divisor, due, per, samples ; nécessaire pour sérialiser l'état audio ICS2115.
