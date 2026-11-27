# Méthode de développement agentique (reprise de PuceArcade CPS1, elle-même issue de Puce16 Neo Geo)

Objectif : permettre à un modèle local (≈27B, 135k tokens) de construire un émulateur PGM cycle-exact sans perdre le fil, sans régresser,
avec un score mesurable à chaque étape.

| Problème d'un petit modèle | Réponse |
|---|---|
| Contexte limité | **Carte = unité de contexte** : chaque carte liste exactement quoi lire (plages de lignes), budget ≤ 60k. |
| Hallucination matérielle | **Specs digérées** (`docs/spec`) écrites par Claude depuis MAME 0.287, chaque valeur sourcée. Pas de web pendant le dev. |
| « Ça compile donc c'est bon » | **Oracle d'abord** : chaque carte a une commande d'acceptation chiffrée (valeurs calculées par Claude). |
| Dérive silencieuse | **Gate unique** (`scripts/gate.ps1`) + `metrics/*.json` : un score ne peut pas baisser. |
| Oubli entre sessions | `docs/STATE.md` + cases à cocher ; session neuve à chaque carte. |
| Boucles infinies | Règle des 3 essais, puis bissection et `blocked`. |
| Auto-évaluation complaisante | Revue séparée (contexte vierge) à chaque fin de phase : `docs/REVIEW.md`. |
| Réécriture de code déjà validé | **Modèle CPS1** (`ref/pucearcade-cps1/`) : copie par commande puis éditions ciblées. |

## Règle « Claude pense, le codeur applique »
Architecture, algorithmes, constantes, valeurs de test et commandes d'acceptation sont décidés dans les cartes. Le LLM local applique.
Cartes « port » = traduction 1:1 d'un fichier de `ref/` (MAME igs023_video, ics2115, v3021, pgmprot_*). Tables : générées par `tools/*.py`.

## Leçons du CPS1 intégrées aux cartes
- Frontières de trame absolues (multiples de TICKS_PER_FRAME) ; ordre au VBLANK : rendu puis callbacks (ADR-004).
- Dérivations serde dès la création des structures (sinon la carte savestate explose).
- Tout nouveau module est déclaré dans lib.rs dans la même sous-tâche (un module non compilé laisse la gate verte « à vide »).
- Programmes de test 68000/Z80 recopiés octet pour octet ; vecteurs de reset en 0x000000/0x000004 ; vérifier le PC avant de chercher plus loin.
- Golden des jeux ROT270 : les captures MAME sont tournées (224×448) ; le comparateur les ramène en 448×224.
- metrics/games.json compte un résultat par jeu, pas par exécution de test.

## Oracles
- 68000 / Z80 : crates de l'utilisateur, déjà validées ; ici test de fumée (T003).
- ICS2115 : vecteurs `tests-data/ics2115/*` (tools/ics2115_golden.cpp, ics2115.cpp de MAME compilé tel quel).
- Déchiffrement : mots et CRC32 calculés par Claude sur les zips de l'utilisateur (spec 04).
- Vidéo : tests unitaires à valeurs calculées à la main (décodage, palette, priorité, zoom) + captures PNG de MAME (golden, `tools/mame_golden.ps1`, seuil 2 %).
- Déterminisme : chaque test d'intégration s'exécute deux fois et compare un hash d'état.

## Phases (chaîne linéaire, voir tasks/INDEX.md)
P0 fondations -> P1 ROMs, déchiffrement, bus -> P2 vidéo IGS023 -> P3 son ICS2115 -> P4 intégration (espgal, ddp3, ddpdojblk) -> P5 GUI (frontal JAMMA)
-> P6 jeux PGM standard (BIOS pgm.zip, protections IGS) -> P7 précision et outils.
Kanban Hermes : `tasks/board.json` (id, phase, deps, statut) importé par `scripts/kanban_import.ps1` (board « pgm », profil `rust-dev`).

## Granularité (petit modèle, contexte 135k)
- Une carte = UNE session neuve. Budget dans l'en-tête ; cible ≤ 60k, arrêt propre à 90k.
- ≤ ~250 lignes de Rust écrites à la main par carte, ≤ 4 sous-tâches, chacune compilable et testée seule.
- Fichiers repris du CPS1 : copie par commande (`Copy-Item`), puis éditions ciblées ; jamais réécrits en entier dans la réponse.
- Sorties d'outils filtrées (`| Select-Object -Last 40`) ; tests ciblés pendant la sous-tâche, gate complète en fin de sous-tâche.
