# AGENTS.md — règles pour l'agent de développement (modèle local, contexte 135k)

Projet : **PuceArcade PGM**, émulateur IGS PolyGame Master (PGM) cycle-exact en Rust, GUI egui (frontal JAMMA).
Priorité : jeux Cave sur PGM sans BIOS séparé — **Espgaluda** (`espgal`), puis **DoDonPachi III / Dai-Ou-Jou** (`ddp3`, `ddpdojblk`) ;
ensuite les jeux IGS avec BIOS `pgm.zip` (P6). Hôte : Windows / PowerShell. Profil Hermes : `rust-dev`. Aucune ROM commerciale dans le dépôt.

## Boucle de travail (toujours la même)
1. Lire `docs/STATE.md` puis **une seule** carte `tasks/Txxx.md`. Ne rien lire d'autre que sa section « À lire ».
2. Faire la 1re sous-tâche non cochée. Écrire/brancher le test AVANT le code.
3. Lancer le critère d'acceptation ciblé, puis `powershell scripts/gate.ps1`.
4. Cocher la sous-tâche, commit (`Txxx.n: message`). Passer à la suivante.
5. Fin de carte : mettre à jour `docs/STATE.md` et `tasks/board.json`.

## Budget de contexte (135k)
- ~12k : ce fichier + STATE + carte. ~15k : specs digérées. ≤ 3 fichiers source ouverts en entier.
- Ne jamais lire un fichier > 400 lignes en entier : utiliser la plage de lignes donnée par la carte (ou `Select-String` + lecture par plage).
- Sortie de tests : toujours filtrée (`2>&1 | Select-Object -Last 40`). Jamais de dump complet.
- À 90k tokens utilisés : terminer la sous-tâche en cours, écrire STATE.md, s'arrêter proprement.

## Granularité — règles de découpage des cartes
- Une carte = UNE session neuve. Budget dans l'en-tête de chaque carte (« lecture ≈ Xk ; code ≈ N lignes ; session ≈ Yk ») ; cible ≤ 60k, arrêt à 90k.
- Au plus ~250 lignes de Rust écrites à la main par carte (hors fichiers générés par `tools/` et fichiers copiés par commande), au plus 4 sous-tâches,
  chacune compilable et testée seule. Une carte trop grosse a été découpée en `Txxx` + `Txxxb` (fichiers distincts).
- Fichiers repris du projet CPS1 (`ref/pucearcade-cps1/…`) : **copie par commande** (`Copy-Item`), puis éditions ciblées ;
  ne jamais les réécrire en entier dans la réponse. Lecture par plages (`Select-String` pour trouver, puis lignes ciblées).
- Les cartes sont rédigées par Claude : l'agent ne les réécrit pas (il coche les sous-tâches et met à jour board.json).

## Règles de code
- Un crate par carte. Ne pas modifier un autre crate ; interfaces gelées dans `pgm-common` (changement = ADR dans `docs/adr/`).
- Fichiers ≤ 400 lignes, fonctions ≤ 60 lignes. Tables volumineuses **générées** par `tools/` (`romsets_data.rs`, `crypt_tables.rs`), jamais éditées à la main.
- **Cycle-exact par construction** : le temps est en ticks (1/105,84 GHz, ADR-001). Interdit : « ajouter N cycles » en bloc après une instruction.
- Déterminisme : pas d'horloge système (la RTC V3021 part d'une date de `pgm.toml`), pas de HashMap itéré, pas de threads dans le cœur.
- `#![forbid(unsafe_code)]` dans tous les crates. Pas de `unwrap()` hors tests.
- Structures d'état : `#[derive(Clone, Debug)]` + `#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]` **dès leur création** (savestates T407).
- Nouveau module : l'ajouter à `lib.rs` (`pub mod x;`) dans la même sous-tâche et vérifier que ses tests apparaissent dans la sortie de `cargo test`.
- Constantes matérielles : toujours avec un commentaire `// spec: docs/spec/NN §section`.
- Cartes « port » : traduction 1:1 du fichier de `ref/` indiqué (MAME), mêmes noms en snake_case, même ordre ; `// PORT-NOTE:` pour tout écart syntaxique.
  En-tête de licence du source (`// license:BSD-3-Clause` + `// copyright-holders:`) en tête de chaque fichier porté.

## Anti-boucle
- 3 tentatives max sur un même échec. Ensuite : réduire (bissection), documenter dans STATE.md « Blocage », et passer en `blocked`.
- Ne jamais désactiver/affaiblir un test pour le faire passer. Ne jamais éditer un oracle (tests-data/, golden) sans `--bless` justifié dans le commit.
- Une carte n'est `done` que si SA commande d'acceptation passe ET la gate est verte. Un échec de gate n'est jamais « pré-existant » : `blocked`.
- Recopier tels quels les octets, adresses et valeurs donnés par une carte (programmes de test 68000/Z80 compris).
- Pas de web pendant le dev : utiliser `docs/spec/` et `ref/`. Une info manquante va dans `docs/QUESTIONS.md`.

## Interdits
Modifier les crates CPU `puce-m68k`/`puce-z80` (un manque va dans `docs/QUESTIONS.md`) ; modifier `ref/` ; commits de ROM/saves/captures MAME ;
dépendances non listées dans `docs/ARCHITECTURE.md` ; refactor hors périmètre de la carte.
