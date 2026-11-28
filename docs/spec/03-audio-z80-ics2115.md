# 03 — Son : Z80 + ICS2115 (source : ref/mame-pgm/pgm.cpp l.262-320, l.538-540 ; ref/mame-sound/ics2115.cpp, MAME 0.287)

## Carte son
Z80 8,4672 MHz (12 500 ticks/T-state), 64 Kio de RAM (programme chargé par le 68000), E/S 01 §Z80, ICS2115 à 33,8688 MHz (3 125 ticks/horloge),
ROM d'échantillons = région `ics` (adresse 24 bits ; `read_sample` = rom[((saddr << 20) & 0xFFFFFF) | (addr & 0xFFFFF)] (ics2115.cpp l.486 ; saddr est un octet complet), 0 hors région).
Reset 0x5050 (0xC00008) : `ics.reset()` (device_reset, l.150-189) + Z80 relâché + reset Z80 ; autre valeur : Z80 en HALT.

## ICS2115 — port 1:1 de ics2115.cpp
| Bloc | Lignes | Carte |
|---|---|---|
| tables (volume 4096, u-law 256, panlaw 256) | l.64-105 (device_start) | T300 |
| structures voix/minuteries, device_reset | ics2115.h l.37-118 ; l.150-189 | T300 |
| update_volume_envelope, update_oscillator | l.233-359 | T301 |
| get_sample, playing, update_ramp | l.362-429 | T301 |
| fill_output, sound_stream_update, keyon, recalc_irq | l.431-520, l.1041-1081 | T302 |
| reg_read | l.523-709 | T303 |
| reg_write | l.711-929 | T304 |
| read, write (ports 0-3), timer_cb, recalc_timer | l.931-990, l.1083-1105 | T305 |
Sortie d'un échantillon = (G, D) en i32 : somme sur les voix 0..=active_osc de `(sample * vleft) >> 20` et `(sample * vright) >> 20`
(`add_int(.., 32768)` : la valeur MAME est somme / 32768). `volume_bits = 15`.

## Adaptateur cadencé (T305) — conventions identiques à l'oracle tools/ics2115_golden.cpp
Temps en horloges ICS (`ics_time = tick / 3125`). Diviseur d = 32 × (active_osc + 1) (1 024 au reset). L'échantillon n (n ≥ 1, compté depuis le
dernier changement de diviseur) est produit à `t_n = t_base + n × d`. Une écriture/lecture à l'instant t avec t_(n-1) <= t < t_n agit avant
l'échantillon n. Avant chaque échantillon : minuteries dont l'échéance <= t_n, dans l'ordre chronologique (à égalité : minuterie 0 d'abord) :
`timer_cb(i)` puis échéance += période. Période d'une minuterie (horloges ICS) : `((scale & 0x1F) + 1) × (preset + 1) << (4 + (scale >> 5))`
(l.1093-1105) ; un changement de période à l'instant t fixe l'échéance à t + période ; période 0 = arrêtée.
Ligne IRQ = `m_irq_on` (recalc_irq, l.1070-1081) -> INT du Z80.

## Oracle (tests-data/ics2115, tools/README-golden.md §ICS2115)
ics2115.cpp de MAME compilé tel quel (shim). 9 scénarios : silence, pcm8, pcm16_loop, ulaw_bidir, vol_env, irq_osc, timers, multi, voices24.
`<nom>_o.bin` = N × [G, D] i32 LE ; `<nom>_s.bin` = read(0) après chaque échantillon ; `<nom>_i.bin` = ligne IRQ après chaque échantillon.
ROM de test : `rom(a) = (h ^ (h >> 15)) & 0xFF`, h = a × 0x9E3779B1 (u32) pour a < 0x200000, 0 au-delà.

## Ordonnancement (cartes T401-T403)
Le 68000 est MAÎTRE et avance d'une horloge à la fois (`step_clock`). `Bus::on_tick` : `now += 5292` puis
(1) rattrapage de la carte son : tant que `sound.time + 12500 <= now` : un T-state Z80 (si non HALT) ; l'ICS2115 est avancé jusqu'à
`sound.time / 3125` avant chaque accès E/S du Z80 et à la fin du rattrapage ; (2) événements vidéo (00 §Événements) et RTC.
Les accès 68000 aux latches, à la RAM Z80 et au contrôle 0xC00008 se font donc avec la carte son à l'heure (`sound.time` ∈ ]now-12500, now]).
Z80 en HALT : le temps de la carte son avance quand même (T-states « vides »), l'ICS continue de produire.
