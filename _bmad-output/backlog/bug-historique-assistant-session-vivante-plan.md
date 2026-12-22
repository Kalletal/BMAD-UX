---
title: 'AE-1 — la réponse assistant est poussée dans l''historique de session vivante'
type: bugfix
ticket: 'bug-historique-assistant-session-vivante'
created: '2026-12-22'
status: done
baseline_revision: 'b0a19aa894cabfb6cb818f8722bdb733b23229ec'
route: oneshot
route_source: auto
risk: medium
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context:
  - _bmad-output/backlog/bug-historique-assistant-session-vivante.md
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/epic-chat-streaming-fenetre-retrospective.md
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/arch-epic-chat-moteur-texte/arch-epic-chat-moteur-texte.md
  - bmad-engine/src/lib.rs   # ajouté 2026-12-22 (alignement trace) : context de la ticket absent du plan
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** INV-3 (critères du ticket backlog : BUG-01..BUG-06)

**Problem:** En session vivante, le moteur n'envoie au modèle que les messages utilisateur — la réponse assistant de chaque tour n'est jamais poussée dans `session.historique` (finding rétro E06 AE-1, re-vérifié à la source). Dès le 2ᵉ tour d'un même handle, le modèle perd ses propres réponses ; le chemin de reprise relit lui tout du ledger : les deux chemins divergent (finding high, P1, avant démo multi-tours P4).

**Approach:** Au chemin « Tour sain » de `tour()` (`bmad-engine/src/lib.rs`), pousser la réponse finale dans `session.historique` en même temps qu'elle est écrite au ledger — miroir exact de ce que `charger_historique` recharge à la reprise (lignes `message` assistant non vides). Gardé par un test d'intégration deux tours sur le MÊME handle qui vérifie le corps des DEUX requêtes capturées par le stub.

Critères du ticket (legacy, verbatim — `refined: true`, pas de re-écriture) :

- **BUG-01** — WHEN un tour se termine sainement en session vivante, THEN le moteur shall pousser la réponse assistant dans l'historique du tour suivant.
- **BUG-02** — WHEN la conversation continue sur deux tours avec le même handle moteur, THEN la requête du second tour shall contenir la réponse du premier.
- **BUG-03** — WHEN la suite de tests tourne, THEN un test deux-tours shall échouer sans le correctif et passer avec.
- **BUG-04** — WHEN la même session est reprise depuis le ledger, THEN le contenu des requêtes shall correspondre à l'historique live, sans divergence.
- **BUG-05** — l'implémenteur shall consigner en Notes une démo réelle deux tours (logs ou requêtes capturées).
- **BUG-06** — l'implémenteur shall consigner en Notes que la revue AGENTS.md est non applicable (correctif moteur sans diff de rendu).

</frozen-after-approval>

## Implementation Notes

Oneshot : correctif ciblé (~5 lignes dans un chemin existant) + un test d'intégration calqué sur les harnais existants (`stub` capture déjà le corps des requêtes). Pas de structure neuve.

- 2026-12-22 — Correctif appliqué au chemin « Tour sain » de `tour()` (`bmad-engine/src/lib.rs`, après l'écriture `message{role:"assistant"}` au ledger) : push de `MessageWire::assistant(texte)` dans `session.historique`, gardé par `!texte.is_empty()` — miroir de `charger_historique` qui écarte les contenus vides à la relecture (esprit E2), donc reprise et session vivante convergent (BUG-04).
- 2026-12-22 — BUG-03 prouvé : test `deux_tours_meme_handle` écrit AVANT le correctif → ROUGE avec la requête du tour 2 en `[system, user1, user2]` (reproduction fidèle du finding AE-1) ; VERT après le correctif. Suite moteur complète : 22 unitaires + 18 intégration verts, 0 warning ; `cargo check --workspace` OK (bmad-ui consomme toujours bmad-engine).
- 2026-12-22 — **BUG-05, preuve requêtes capturées** (test stub TCP réel, moteur réel, exécuté avec `--nocapture`) : requête tour 1 = `{"role":"system",…},{"role":"user","content":"question-du-tour-1"}` ; requête tour 2 = `{"role":"system",…},{"role":"user","content":"question-du-tour-1"},{"role":"assistant","content":"reponse-du-tour"},{"role":"user","content":"question-du-tour-2"}`. Le test asserte en plus l'ordre user1 → assistant1 → user2 dans le corps JSON (positions `find`) et l'égalité du ledger relu avec un `vec!` attendu — l'égalité requête ↔ ledger est inférée des deux assertions, pas assertée directement (nuance revue rapide, finding F3).
- 2026-12-22 — **BUG-06, revue visuelle AGENTS.md : NON APPLICABLE** — correctif 100 % moteur (`bmad-engine`), aucun diff de rendu UI ; la bulle/le fil chat sont inchangés. Dit explicitement ici, jamais omis en silence.
- Assomption du ticket levée : INV-3 déclarée binding et validée au build — le correctif aligne l'historique live sur ce que le ledger (filesystem = DB) contient déjà ; aucune nouvelle écriture de ledger, aucun store interne.
- Surprise mineure : la première version du test attendait 3 lignes `message` au ledger après deux tours ; le chemin sain écrit aussi la réponse du tour 2 → 4 lignes attendues, assertion corrigée (le prefixe user1/assistant1/user2 est l'invariant BUG-04).

## Plan Change Log

## Review Triage Log

Revue rapide (lentille `quick`, session Bionic indépendante `d795a642`, modèle par défaut de l'appareil — règle AGENTS.md 2026-12-21). Verdicts : 0 high / 1 medium (F1, différé) / 2 low parcheminillés (F2, F3) / 1 low rejeté (F4) / 0 maybe-false.

- **F1 (medium, différé)** — divergence résiduelle live ↔ ledger APRÈS annulation/erreur : `echouer`/`acquitter_annulation` écrivent `message{partiel:true}` au ledger que `charger_historique` recharge à la reprise, alors que l'historique live ne les porte jamais. Vérifié par la lentille (aucun filtre `partiel` dans `charger_historique`, lib.rs:422-445). Pré-existant (existant avant ce correctif ; AE-1 le rétruit sans l'éliminer) et son correctif tranche une question produit (faut-il que le modèle revoie sa propre réponse interrompue en contexte ?) → routé vers deferred-work.md, pas de patch hasardeux.
- **F2 (low, patch — fait)** — la section Verification du plan citait `reponse-du-tour-1` alors que la fixture émet `reponse-du-tour` : wording corrigé dans le plan.
- **F3 (low, patch — fait)** — les Notes surevaluaient l'assertion d'égalité requête ↔ ledger (elle est inférée de deux assertions, pas assertée directement) : Notes reformulées.
- **F4 (low, rejeté)** — fuite du répertoire harnais si une assertion échoue : motif déjà présent dans TOUS les tests du fichier (`flux_nominal_avec_usage` compris), pas une régression de ce change ; corriger serait un chantier transversal de harnais, hors périmètre AE-1.

## Verification

**Commands:**
- `cargo test -p bmad-engine --test integration deux_tours_meme_handle` -- expected: ROUGE sans le correctif (BUG-03), VERT avec ; la requête du tour 2 contient `reponse-du-tour` en rôle assistant, entre `question-du-tour-1` et `question-du-tour-2`
- `cargo test -p bmad-engine` -- expected: toute la suite moteur verte, 0 warning
- `cargo check --workspace` -- expected: bmad-ui (consommateur de bmad-engine) compile toujours

**Manual checks (if no CLI):**
- Relecture des requêtes capturées du test deux tours (BUG-05) consignée en Notes : tour 1 = `[system, user1]`, tour 2 = `[system, user1, assistant1, user2]`.
- Revue visuelle AGENTS.md : NON APPLICABLE (BUG-06) — correctif 100 % moteur (`bmad-engine`), aucun diff de rendu UI ; à consigner explicitement en Notes, jamais omis en silence.