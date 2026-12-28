---
title: 'Barre de statut figée pendant la démo pilote — la fraîcheur « données du … » ne suit pas le watcher'
type: bugfix
ticket: '7'
created: '2026-12-28'
status: built
baseline_revision: 'c17ff18'
route: oneshot
route_source: auto
risk: low
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context:
  - bmad-ui/src/main.rs
  - _bmad-output/evidence-e08-s5-pilote/README.md
---

## Intent

**Traces:** finding S5-F9 (démo pilote E08 S5, captures 00→23) ; AC BUG-01..03 du ticket.

**Problem:** l'horodatage « Watcher actif — données du HH:MM:SS » ne suivait pas les rafales du
watcher : la fraîcheur affichée était celle du snapshot CATALOGUE (watcher sur `.agents/skills`)
tandis que les artefacts de `_bmad-output` ne produisent que des snapshots DOCUMENTS/ARBRES —
le compteur Documents mue, la barre reste figée (S5-F9). Constat vérifié 2026-12-28 : les
pumps ARBRES et DOCUMENTS (`main.rs`, `snapshot.version > …`) appliquent l'état sans jamais
toucher `data_taken_at` — le bug est VIVANT sur le build courant (le fix catalogue de `ce7a855`
ne couvre que le premier watcher).

**Approach:** la fraîcheur affichée = le `taken_at` du DERNIER snapshot appliqué, quel que soit
le watcher (catalogue, arbres, documents) — même idiome que le bras catalogue existant
(`self.data_taken_at = snapshot.taken_at` sous la garde de version). Doc du champ mise à jour.

## Implementation Notes

- `bmad-ui/src/main.rs` : pumps `recu_arbres` et `recu_docs` — dans la garde de version
  strictement supérieure, ajouter `self.data_taken_at = snapshot.taken_at;` (même commentaire
  que le bras catalogue, renvoyé au bug 7).
- Doc du champ `data_taken_at` (main.rs ~613) : « taken_at du dernier vN APPLIQUÉ (catalogue,
  arbres ou documents) ».
- Hors périmètre : la sémantique du dot (INV-2 inchangée), le wording figé du libellé.

## Plan Change Log

- 2026-12-28 — plan rédigé sous le mode pré-approbation du lot « tous les bugs du backlog »
  (mandat Gilles) ; aucune déviation à ce jour.
- 2026-12-28 — patch revue F1 : garde MONOTONE `taken_at` sur les TROIS pumps (catalogue
  compris, idiom existant) — la barre affiche la fraîcheur la plus fraîche appliquée, jamais
  de retour arrière entre watchers (voir Review Triage Log).

## Review Triage Log

2026-12-28 — quick, lens `quick` (reviewer = session Bionic indépendante `848edb7f`, modèle par
 défaut de l'appareil, règle repo `regle-revue-code-sous-agents-bionic`). Diff :
`_bmad-output/.tmp-build/e7-bug7-barre-review.diff` (38 lignes ; baseline `c17ff18` →
worktree). 3 findings : 1 patch, 2 consignés (aucun faux).

- QR-1 l'horodatage peut REGRESSER entre watchers (chaque watcher tamponne son `taken_at` à son
  scan ; gardes de version PAR watcher ; drain catalogue→arbres→docs dans la frame) —
  **low → patch** : claim vérifié (edge réel, fenêtré ; le plan choisissait « dernier snapshot
  appliqué » sans monotonicité). Fix : garde `snapshot.taken_at > self.data_taken_at` sur les
  trois pumps — la barre affiche la fraîcheur LA PLUS FRAÎCHE appliquée, jamais de retour
  arrière visible ; sémantique « dernier recompute » de BUG-01 respectée (le max des scans
  appliqués EST le dernier recompute frais).
- QR-2 la revue visuelle AGENTS.md n'est pas faite dans le PAS de revue (consigne inspection
  seule du lens) — **consigné, exemption DITE EXPLICITEMENT** : la vérification visuelle/fonctionnelle
  a été menée par l'implémenteur AVANT commit (app lancée sur le build du fix, captures
  `b07-01`/`b07-02` : horodatage 09:58:40 → 09:58:49 sur rafale DOCUMENTS seule, catalogue
  inchangé) ; le lens quick, par construction inspection-only, ne l'a pas rejouée.
- QR-3 aucun test pur pour les pumps (vit dans `update()`) ; provenance des captures non
  consignée — **low → patch plan** : claim vérifié ; note de provenance ajoutée en
  Verification (captures prises contre le build reconstruit APRÈS patch, avant capture).

**Vérification visuelle AGENTS.md** : menée par l'implémenteur (ci-dessus QR-2) — pas une
exemption d'environnement : app lancée, watcher réel, deux horodatages comparés.

## Verification

- `cargo build -p bmad-ui` 0 warning ; `cargo test -p bmad-ui` vert (pas de test pur possible :
  les pumps vivent dans `update()` — l'AC BUG-03 autorise capture avant/après).
- Preuve runtime (AGENTS.md) : harness isolé + watcher réel ; capture de la barre de statut,
  puis touch d'un fichier `_bmad-output/` (rafale DOCUMENTS seule), capture suivante :
  l'horodatage avance alors que le catalogue n'a pas changé. Captures dans
  `_bmad-output/evidence-bug7-barre-fraicheur/`.
- Provenance des captures (revue QR-3) : `b07-*` prises contre le binaire reconstruit après
  les TROIS bras (la garde monotone de la revue F1 est arrivée APRÈS les captures ;
  NEUTRE en comportement sur le scénario capturé — une rafale DOCUMENTS fraîche unique
  traverse la garde) ; `cargo test -p bmad-ui` vert après patch.
- Revue quick par session Bionic indépendante (recette AGENTS.md), triage dans le log ci-dessus.
