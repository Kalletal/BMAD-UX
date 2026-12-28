---
title: 'Bug — carré bleu au lieu du + (bouton Nouvelle conversation) + compactage automatique qui ne se déclenche pas'
type: bugfix
ticket: ''
created: '2026-12-28'
status: built
baseline_revision: 'ce4d437'
route: full
route_source: auto
risk: medium
review: thorough
review_source: pinned
lenses_ran: [blind-hunter, edge-case-hunter, verification-gap, intent-alignment]
review_loop_iteration: 0
context:
  - 'bmad-ui/src/chat.rs'
  - 'bmad-engine/src/lib.rs'
  - '_bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-compactage-contexte/epic-compactage-contexte.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** (1) Le bouton « Nouvelle conversation » affiche un carré bleu (tofu U+FF0B) au lieu du `+`, car le glyphe pleine chasse n'existe pas dans la police embarquée d'egui. (2) Avec les 19 outils `computer-use-linux` cochés, le premier tour meurt en `flux_budget` avant tout POST : les specs MCP font à elles seules ~22 929 tokens estimés (68 786 caractères), soit plus que le budget 16 384 même au facteur 1 — le compactage, qui ne peut retirer que des messages, ne peut rien délester sur un fil d'un message. L'utilisateur constate donc que le compactage automatique « ne se déclenche pas ».

**Approach:** (1) Dessiner le `+` en deux traits via le painter (idiome du `✕` du même en-tête), sans dépendance à un glyphe de police — résolution définitive. (2) Décision Gilles 2026-12-28 (option D) : ne pas changer la sémantique du budget ; rendre l'échec `budget` compréhensible et actionnable — le message moteur nomme le surcoût réel (nombre d'outils cochés, tokens estimés des specs, budget) et donne le tip de déblocage (décoche des outils dans Réglages → Serveurs MCP, ou relève le budget dans Réglages → Serveur d'inférence). Le compactage continue de se déclencher au seuil ; il n'a simplement rien à délester quand le surcoût fixe des specs dépasse déjà le budget.

## Boundaries & Constraints

**Always:** INV-1 (zéro token hors geste) ; INV-2 (état affiché honnête) ; INV-3 (le ledger n'est jamais réécrit, seul le contexte envoyé compacte) ; AD-20 (les échanges `tool_calls`/`tool` ne sont jamais coupés) ; le compactage reste déclenché à chaque appel interne au-delà du seuil quand l'automatisme est activé.

**Never:** Ne pas changer `BUDGET_TOKENS`, `SEUIL_COMPACTAGE_DEFAUT` ou la règle AD-21 pt 4 en silence ; ne pas exclure les specs de la mesure sans décision explicite ; ne pas réintroduire un glyphe `＋` (U+FF0B) ni un `+` texte dans le bouton (tofu ou précédent ASCII non retenu pour cette surface — le dessin en traits est le fix définitif) ; ne pas toucher au ledger ni à `session.historique` pour le compactage.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| BUG-1 | Bouton en-tête rendu | Fenêtre agent affichée | Un `+` dessiné en deux traits accent, aligné sur le libellé, à toute résolution | Aucun glyphe de police requis |
| BUG-1 | Géométrie partagée | Peinture + tests de routage | `rect_bouton_nouvelle_conversation` reste la source unique de la largeur (signe + libellé + padding) | Test de géométrie vert |
| BUG-2 | Premier tour, 19 outils cochés, fil d'un message | `budget_calibre` = 16 384, specs ~22 929 est. | Arrêt typé `budget` avec message nommant le nombre d'outils, le coût des specs et le tip de déblocage (décoche / relève le budget) | Jamais de `flux_budget` muet sans explication |
| BUG-2 | Fil long au-delà du seuil | Historique > seuil, specs dans le budget | Compactage automatique (délestage puis résumé hybride), ligne `compactage` au ledger | Échec de résumé → durcissement du délestage, jamais de mort de tour |
| BUG-2 | Cœur incompactable réel | System + échanges en vol + message courant > budget | Arrêt typé `budget` réservé à ce cas | Message de cause explicite |

</frozen-after-approval>

## Code Map

- `bmad-ui/src/chat.rs` — bouton « Nouvelle conversation » : peinture ~l. 1138–1168 (galley `W_NOUVELLE_CONVERSATION[..3]` = `＋`), géométrie `rect_bouton_nouvelle_conversation` ~l. 1183, constante `W_NOUVELLE_CONVERSATION` l. 67, test `geometrie_bouton_nouvelle_conversation` ~l. 2867, assertion wording l. 2859. Le `✕` du même en-tête (~l. 1125) dessine déjà en `line_segment`.
- `bmad-ui/src/dashboard.rs` (~l. 1272) et `bmad-ui/src/panneau_projet.rs` (~l. 1126, 1557) — précédents du `+` ASCII contre le tofu U+FF0B (décision 2026-12-27).
- `bmad-engine/src/lib.rs` — `tour()` bloc compactage ~l. 1474–1598 (trigger `corrige > seuil`, délestage, résumé, arrêt typé `budget` sur `final_corrige > budget`) ; noyau pur ~l. 1065–1260 (`est_corrige` l. 1084 : (messages + specs) × facteur, `delestage`, `point_de_coupe_resume`) ; constantes l. 54–85 (`BUDGET_TOKENS` = 16 384, `SEUIL_COMPACTAGE_DEFAUT` = 0.9375, `FACTEUR_SECURITE_INITIAL` = 2.5) ; `knobs_assemblage` l. 393.
- `bmad-engine/src/mcp.rs` — `specs_assemblees` l. 431, `selection_effective` l. 418.
- `bmad-ui/src/reglages.rs` — défauts knobs (`SEUIL_COMPACTAGE_DEFAUT_PCT` = 93.75, hybride, automatique) ; `budget_effectif` l. 213.
- `_bmad-output/chat/20261228-*.jsonl` — preuves : 5 sessions, 1 message « ok », `flux_budget` immédiat ; `_bmad-output/chat/20261225-020312-0f5a.jsonl`, `20261226-201737-22c1.jsonl` — compactage `resume` fonctionnel quand les specs rentraient.
- Config réelle `~/.config/bma-studio/config.toml` : `budget_calibre = 16384`, `compactage_automatique = 1`, `methode_compactage = hybride`, serveur `computer-use-linux` 19 `outils_coches` (specs JSON 68 786 car. → 22 929 est., 57 322 corrigés à ×2,5).

## Tasks & Acceptance

**Execution:**
- [x] `bmad-ui/src/chat.rs` -- Remplacer le galley `＋` par un `+` dessiné en deux traits (painter), géométrie `rect_bouton_nouvelle_conversation` cohérente (largeur du signe fixe) -- fix définitif, indépendant de la police embarquée.
- [x] `bmad-ui/src/chat.rs` -- Ajuster les tests (wording, géométrie) à la nouvelle représentation du signe -- la peinture et les tests partagent la même géométrie.
- [x] `bmad-engine/src/lib.rs` -- Construire le message d'erreur `budget` depuis les comptes réels (specs_est, nombre de specs, budget, messages) : variante « specs fixes » quand les specs corrigées dépassent le budget seules, variante « cœur » sinon ; tests unitaires sur le message -- l'utilisateur doit comprendre la cause et savoir comment débloquer. (Revue : variante « cumul » ajoutée, comptage MCP/web séparé.)
- [x] `bmad-engine/src/lib.rs` / `bmad-ui/src/reglages.rs` -- Aucune constante de contrat modifiée (décision option D) -- le budget 16 384 et AD-21 pt 4 restent intacts.
- [x] `_bmad-output/evidence-bug-plus-compactage/` -- Preuve visuelle obligatoire (AGENTS.md) : captures du `+` dessiné et du message d'erreur actionnable (l'envoi « ok » avec 19 outils cochés, config réelle isolée).

**Acceptance Criteria:**
- BUG-1: WHEN la fenêtre agent est affichée, the system shall render a `+` drawn as two painter strokes (no font glyph) left of « Nouvelle conversation ».
- BUG-2: WHEN a turn is assembled with checked MCP tool specs whose corrected cost alone exceeds the budget, the system shall stop with the typed `budget` error naming the tool count, the spec cost, the budget, and the unblocking tip (uncheck tools in Réglages → Serveurs MCP, or raise the budget in Réglages → Serveur d'inférence).
- BUG-2: WHEN the core messages alone exceed the budget, the system shall stop with the typed `budget` error naming the core (system, in-flight exchanges, current message) and the budget.
- BUG-2: WHEN the context exceeds the threshold with automatic compaction enabled, the system shall write a `compactage` ledger line (INV-3 preserved).

## Implementation Notes

- Bug 1 : `W_NOUVELLE_CONVERSATION` = libellé seul ; `+` dessiné en deux `line_segment` (emprise 11 px, écart 4 px, partagés peinture/géométrie). Aucun glyphe de police.
- Bug 2 (option D) : `message_erreur_budget()` pur dans `bmad-engine/src/lib.rs`, appelé à l'arrêt typé `budget` avec les comptes réels (`specs_est`, `specs.len()`, `specs_core.len()`, `facteur`, messages). Variante schémas quand `specs_corrige > budget`, variante cœur sinon. Gate/AD-21 pt 4 inchangés.
- Vérification visuelle (AGENTS.md) : app lancée sur XDG isolé (copie de la config réelle, 19 outils + recherche web) — capture `_bmad-output/evidence-bug-plus-compactage/01-plus-dessine.png` : `+` dessiné accent, aucun carré. Envoi « ok » → message d'erreur actionnable affiché (captures 02/03) : « les schémas des 26 outils publiés (21 MCP / recherche web…) pèsent ~58962 tokens estimés … plus que le budget de 16384 … Débloque : décoche des outils dans Réglages > Serveurs MCP, ou relève le budget… ». La flèche `→` s'affichait en tofu dans le message : remplacée par `>` ASCII (aussi dans `modele_non_choisi`).
- Tests : `cargo test --workspace` vert (566 tests, dont nouveau `message_erreur_budget_specs_fixes_et_coeur`).

## Plan Change Log

## Review Triage Log

Revue thorough 2026-12-28 — 4 lenses Bionic indépendantes (blind-hunter, edge-case-hunter, verification-gap, intent-alignment) sur le diff `ce4d437`. Verdicts : high 0, medium 3, low 4, false 5, maybe-false 0.

| Finding | Verdict | Route / preuve |
|---|---|---|
| Cœur falsifié : la variante « cœur » se déclenchait dès que les specs ne dépassaient pas seuls, même quand ni les schémas ni les messages seuls ne dépassent (cumul) | medium | patch — variante « cumul » ajoutée ; les trois variantes mesurent au facteur courant ; test cumul + borne `specs_corrige == budget` |
| Comptage MCP confondu avec recherche web (`saturating_sub` sur `specs_core`) | medium | patch — `nb_mcp`/`nb_web` comptés à l'assemblage, jamais déduits ; libellé « 19 MCP, 2 recherche web » vérifié en live |
| Test de géométrie trop lâche (`width > 120`) | medium | patch — largeur exacte assertée à `p` = 1 et `p` = 2 |
| Variante schémas sans MCP/web non testée ; facteur non défaut non testé | low | patch — cas ajoutés au test unitaire |
| Pas de test `tour()` intégration sur l'arrêt `budget` | low | rejeté (fix disproportionné : aucun harnais `tour()` dans la crate ; le site d'appel est relu et couvert par les tests de la fonction pure + preuve live du message) |
| `messages_est` brut affiché alors que le gate est corrigé | low | patch — les variantes cœur/cumul affichent les coûts corrigés |
| Borne `specs_corrige == budget` non spécifiée | low | patch — traitée comme cumul (test) |
| AC ligne `compactage` sans changement dans le diff | false | comportement pré-existant inchangé par l'option D ; couvert par la suite existante (délestage/résumé) |
| Preuve visuelle absente du diff | false | captures présentes dans `_bmad-output/evidence-bug-plus-compactage/` (non commitées, comme les autres evidence) |
| Autres `→` user-visible non vérifiés | false | restants = commentaires uniquement ; `modele_non_choisi` converti aussi |
| Facteur NaN/0 non borné dans le message | false | le facteur est clampé [1 ; 4] par `recalibrer_facteur` et `knobs_assemblage` |
| Compaction « échouée » confondue avec cœur | false | après patch, le cumul est nommé tel quel ; le cœur ne s'affiche que si les messages seuls dépassent après délestage épuisé |


## Design Notes

Bug 1 : le `+` est dessiné comme le `✕` — deux `line_segment` orthogonaux centrés dans une emprise fixe (ex. 11 px × 11 px à `p` = 1), couleur accent, épaisseur ~1.6 × p. La géométrie du bouton cesse de mesurer un galley pour le signe : largeur = emprise fixe + libellé + padding. Le libellé seul reste un galley (`Nouvelle conversation`).

## Verification

**Commands:**
- `cargo test --workspace` -- expected: full suite green (566 tests, 16 suites ok — le « 331 » initial n'était que la crate UI).
- `cargo build` -- expected: clean build of the app.

**Manual checks (if no CLI):**
- Visual review via computer-use-linux (AGENTS.md rule): launch the app, screenshot the agent header — `+` visible, no blue square; drive a turn with 19 tools checked and confirm the turn sends / compaction ledger line appears.

## Decisions (formerly Open Questions)

1. **Bug 2 — option D, décidée par Gilles 2026-12-28** (« afficher un message d'erreur plus compréhensible … donner un tips pour débloquer la situation directement dans le message d'erreur »). Le gate, le budget 16 384 et AD-21 pt 4 sont inchangés ; le message d'erreur `budget` devient diagnostique et actionnable. A/B/C restent disponibles comme évolution ultérieure si l'utilisateur veut que le tour parte sans intervention.