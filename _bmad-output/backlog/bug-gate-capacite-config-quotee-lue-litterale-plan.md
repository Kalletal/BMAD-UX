---
title: 'Le reader gate-capacité lit config.toml sans stripper les guillemets — config quotée = URL/modèle corrompus côté engine (famille bug 5)'
type: bugfix
ticket: '18'
created: '2026-12-28'
status: built
baseline_revision: '5fcede93ece29faf24cef9fb1fecf09f5e9f1269'
route: oneshot
route_source: auto
risk: low
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context:
  - bmad-engine/src/gate.rs
  - bmad-engine/tests/gate.rs
  - _bmad-output/backlog/bug-parser-config-guillemets-url-invalide.md
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** le ticket ne porte ni `covers` REQ/CAP/FR, ni `invariants` INV-N, ni OKR ; ses AC GATE-01→04 font foi.

**Problem:** `bmad-engine/src/gate.rs::lire_config_plate` lit le même `config.toml` plat que l'app (via `config_app_lue` → binaire `gate-capacite`) avec uniquement `trim()` — une config écrite quotée à la main (idiome TOML, fichier `.toml`) y charge `url`/`modele` littéraux guillemets compris → sondes de capacité sur URL/modèle corrompus → verdict faux « Injoignable » ou modèle non résolu, alors que l'app charge proprement la même config depuis `e672a07` (bug 5). Asymétrie non propagée du correctif bug 5.

**Approach:** duplicata module-local du `strip_guillemets` du bug 5 (~12 lignes, même contrat : UNE paire de guillemets identiques environnants `"`/`'`, ASCII, lecture défensive seule), appliqué uniformément dans `lire_config_plate` après trim avant le match — décision de forme portée AU TICKET : duplication (precedent repo : duplication module-local volontaire, zéro couplage inter-crates — cf. la doc de `gate.rs` qui assume déjà la duplication du lecteur plat ~25 lignes de `bmad-ui`) plutôt que consolidation dans `bmad-core` (refactor séparé). L'écriture n'existe pas côté gate (LECTURE seule). Test de régression dans `bmad-engine/tests/gate.rs`.

**AC (verbatim du ticket) :**
- GATE-01 — Guillemets strippés au chargement gate : WHEN une config écrite entre guillemets est chargée par le reader gate-capacité, THEN les valeurs `url` et `modele` lues shall être identiques aux valeurs écrites, sans guillemets littéraux.
- GATE-02 — Non-régression config non quotée : WHEN une config existante non quotée est chargée, THEN le comportement livré shall rester inchangé.
- GATE-03 — Test de regression : WHEN la suite de tests tourne, THEN un test de régression config quotée dans `bmad-engine/tests/gate.rs` shall échouer sans le correctif et passer avec.
- GATE-04 — Clés ignorées inchangées : WHEN des clés autres que `url`/`cle_api`/`timeout_s`/`modele` (`searxng`, `mcp_serveur`, inconnues) sont présentes, THEN le reader shall continuer à les ignorer sans régression.

</frozen-after-approval>

## Implementation Notes

Route oneshot : correctif borné (~15 lignes de code + ~50 lignes de tests, deux fichiers `bmad-engine/src/gate.rs` + `bmad-engine/tests/gate.rs`), risque low (strip défensif sur un chemin LECTURE seule du binaire gate, aucun impact écriture ; config réelle mesurée non quotée au bug 5 → strip no-op). Precedent direct : `e672a07` (bug 5, même famille, même helper dupliqué `memoire_projet`/`reglages`).

Limites héritées du bug 5 (déjà documentées, hors périmètre ici — consigné `deferred-work.md`) : commentaires en ligne après valeur, séquences d'échappement internes, guillemets non-ASCII — le format plat n'est pas un vrai lecteur TOML ; les traiter serait un changement de format (risque URLs fragment `#`).

Pas de surface UI (binaire sans fenêtre) → pas de revue visuelle AGENTS.md requise ; à dire explicitement au log de revue du build.

2026-12-28 — implémentation : `strip_guillemets` dupliqué dans `gate.rs` (identique aux variantes `reglages`/`memoire_projet`, doc adaptée au gate : aucune écriture de ce côté, décision ticket 18), appliqué uniformément après trim avant le match ; doc `lire_config_plate` mise à jour. Tests : `guillemets_strippes_au_chargement_gate` (GATE-01/03) + `limites_strip_guillemets_gate` (GATE-02/04 + limites : guillemets mixés → littéral, clés ignorées quotées jamais écrasées, `url = ""` → défaut, `timeout_s = "0"` → défaut figé).

Preuve GATE-03 exécutée : strip retiré temporairement → exactement les 2 nouveaux tests ÉCHOUENT (0/2) ; fix restauré → 2/2 OK, suite complète `cargo test -p bmad-engine` 175/0 (30+24+121), 0 warning.

Preuve verbatim (finding revue QR-3 — artefact consigné) : `cargo test -p bmad-engine --test gate guillemets`

```
; strip retiré temporairement (sed sur gate.rs:89 → `let valeur = valeur.trim();`) :
test guillemets_strippes_au_chargement_gate ... FAILED
test limites_strip_guillemets_gate ... FAILED
thread 'guillemets_strippes_au_chargement_gate' panicked at bmad-engine/tests/gate.rs:486:5:
assertion `left == right` failed: GATE-01 : aucun guillemet littéral
thread 'limites_strip_guillemets_gate' panicked at bmad-engine/tests/gate.rs:511:5:
assertion `left == right` failed
test result: FAILED. 0 passed; 2 failed; 0 ignored; 0 measured; 22 filtered out

; fix restauré (`let valeur = strip_guillemets(valeur.trim());`) :
test limites_strip_guillemets_gate ... ok
test guillemets_strippes_au_chargement_gate ... ok
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 22 filtered out
```

Confirmation runtime du symptôme (Reproduction du ticket) : `XDG_CONFIG_HOME` isolé + config QUOTÉE (`url = "http://127.0.0.1:9/v1"`, `modele = 'qwen4-test'`) → binaire `gate-capacite` : AVANT correctif stderr = `évaluation de « 'qwen4-test' » via "http://127.0.0.1:9/v1"` (guillemets littéraux — symptôme confirmé à l'exécution) ; APRÈS = `évaluation de « qwen4-test » via http://127.0.0.1:9/v1` (sondes propres). Les deux runs : échec transport typé sur le port 9 fermé, AUCUN verdict écrit (INV-3 respectée).

Artefacts UX : aucun comp/EXPERIENCE.md concerné — lecteur de config engine sans surface applicative (ticket Notes : « Pas de surface UI (binaire sans fenêtre) ») ; rien à lire ni à inventer.

## Plan Change Log

## Review Triage Log

2026-12-28 — quick, lens `quick` (reviewer = session Bionic indépendante `2807d2cd`, modèle par défaut de l'appareil, règle repo `regle-revue-code-sous-agents-bionic`). Diff : `_bmad-output/.tmp-build/e18-ticket18-gate-guillemets-review.diff` (13,2 ko ; baseline `5fcede9` → worktree, plan inclus via `git add -N`). 4 findings : 4 patch, 0 defer, 0 false.

- QR-1 registre de différé périmé — **medium → patch** : claim vérifié — l'entrée « Lecteur frère non corrigé » (`deferred-work.md`, ticket 5) cite exactement ce gap ; ce changement la rend fausse sans la réconcilier. Cause par ce diff → fix minimal = ligne de résolution ajoutée (texte d'origine préservé, append-only). APPLIQUÉ : `résolution: 2026-12-28 — RÉSOLU par le ticket 18…`.
- QR-2 doc/AC : jeu de clés — **low → patch** : claim vérifié — la doc de `lire_config_plate` (bloc touché par ce diff) listait `searxng`/`budget_calibre` alors que GATE-04 nomme `mcp_serveur` (exercé par le nouveau test). Comportement déjà correct (`_ => {}`), seule la liste documentée incomplète. APPLIQUÉ : doc → « `searxng` / `mcp_serveur` / `budget_calibre` (ou toute clé future) … GATE-04 ».
- QR-3 preuve négative GATE-03 sans artefact — **low → patch** : claim réel (preuve prose seulement) ; precedent bug 5 également prose, mais le fix est une correction simple → non rejeté. APPLIQUÉ : sorties verbatim ajoutées dans Implementation Notes (ci-dessus).
- QR-4 exemption revue visuelle hors section visée — **low → patch** : claim vérifié — la déclaration n'était que dans Verification/Manual checks, le Review Triage Log était vide au moment de la revue. La règle AGENTS.md exige qu'elle soit dite explicitement dans le log de revue → cette ligne + la déclaration ci-dessous la déchargent. APPLIQUÉ.

Revue visuelle AGENTS.md (exemption DITE EXPLICITEMENT, règle repo) : **non requise** — binaire sans fenêtre, aucune surface applicative touchée par ce changement ; rien à vérifier visuellement au-delà des sondes runtime consignées (stderr avant/après du binaire `gate-capacite` sous XDG isolé, Implementation Notes). Ce n'est pas une omission silencieuse : ticket Notes + Verification du plan + ce log la disent tous les trois.

Groupes : A (QR-1) réconciliation registre ; B (QR-2) cohérence doc ; C (QR-3) artefact de preuve ; D (QR-4) placement exemption. Chacun patch indépendant ; pas de HALT, pas de defer.

## Verification

**Commands:**
- `cargo test -p bmad-engine` -- expected: 0 failed, dont le nouveau test de régression config quotée (GATE-03 : il échoue sans le correctif — preuve à exécuter en retirant temporairement le strip) et les tests existants du lecteur (`lecteur_config_plate_format_e05`, GATE-02/GATE-04) toujours verts.
- `cargo build -p bmad-engine --bin gate-capacite 2>&1 | grep -c "^warning" || true` -- expected: `0` (discipline zéro-warning du repo ; le `|| true` neutralise le code de sortie 1 de `grep -c` sur compteur nul).

**Manual checks:**
- Confirmation runtime du symptôme (Reproduction du ticket) : `XDG_CONFIG_HOME` isolé avec `config.toml` QUOTÉ (`url = "http://127.0.0.1:9/v1"`, `modele = 'qwen4-test'`) → `cargo run -p bmad-engine --bin gate-capacite` → avant correctif : erreur URL corrompue (guillemets littéraux) ; après : sonde sur l'URL propre (connection refused typé sur le port 9, ou modèle résolu propre). Sorties avant/après consignées dans les notes.
- Revue visuelle AGENTS.md : NON requise et explicitly dite — binaire sans fenêtre, aucune surface applicative touchée (règle repo `regle-mockups-desc-reference-tous-tickets` : pas de comp/EXPERIENCE.md concerné par un lecteur de config engine).