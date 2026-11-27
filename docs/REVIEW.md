# Checklist de revue (session séparée, contexte vierge)
- [ ] Gate verte, metrics non régressés.
- [ ] Aucun « cycle ajouté en bloc » ; tous les accès passent par `Bus` ; temps en ticks (ADR-001).
- [ ] Aucune constante matérielle sans référence `spec:`.
- [ ] Aucun test affaibli, aucun oracle modifié sans `--bless`.
- [ ] Fichiers ≤ 400 lignes (hors fichiers générés), pas de `unsafe`, pas de `unwrap` hors tests.
- [ ] Fichiers générés à jour (`python tools/extract_romsets.py --check`, `python tools/gen_crypt_tables.py --check`).
- [ ] Tous les modules déclarés dans lib.rs ; leurs tests apparaissent dans `cargo test`.
- [ ] STATE.md et board.json cohérents avec le code.
Sortie : liste de défauts classés (bloquant / mineur). Un bloquant recrée une carte.
