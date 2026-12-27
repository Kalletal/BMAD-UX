---
title: "Le panneau épics s'ouvre et reste ouvert même sans épic ni projet en cours"
type: story
ticket: '15'
created: '2026-12-28'
status: done
baseline_revision: 'b7ffbc2'
route: oneshot
route_source: auto
risk: low
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context:
  - _bmad-output/backlog/story-panneau-epics-ouvert-sans-epics.md
  - _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md
warnings: []
deferred:
  - 'gap mort 8 px languette↔panel (flicker au passage) — préexistant, hors périmètre'
  - 'idiome request_repaint sous hover (boucle redraw immobilisée) — préexistant, conservé'
---

# Plan — Le panneau épics s'ouvre et reste ouvert même sans épic ni projet en cours

## Tasks & Acceptance

**Execution:**
- [x] `bmad-ui/src/dashboard.rs` — languette `Sense::click()` + `clicked()` amorce `dock_survol` (REQ-01) ; `dans_panel` calculé une fois après le rect du panel et utilisé par la branche d'état vide comme par le cas non vide (REQ-03/06) ; doc du champ `dock_survol` alignée.

**Acceptance Criteria:**
- REQ-01..06 du ticket : ouverture au clic ET au survol, maintien dans le panneau état vide compris, fermeture à la sortie (contrat v1), état vide honnête « Aucun épic non terminé. », uniformité vide/non vide.

## Implementation Notes

- 2026-12-28 (implémentation) : trois edits dans `peindre_dock` — (1) `ui.interact(rect_tab, …, Sense::click())` au lieu de `Sense::hover()` ; (2) `if resp_tab.clicked() { etat.dock_survol = true; }` juste avant le calcul de `panel_ouvert` ; (3) `let dans_panel = …` déplacé après le rect du panel, et la branche `epics.is_empty()` met maintenant à jour `dock_survol = hovered() || dans_panel` (+ `request_repaint`) au lieu de le resetter — c'était l'asymétrie : en état vide le panneau se refermait dès que la souris quittait la languette.
- Sémantique egui 0.31.1 vérifiée dans la source du crate par le reviewer quick (indépendant) : `Flags::HOVERED` est posé depuis `interact_widgets.hovered` indépendamment du `Sense` (donc `Sense::click()` conserve le hover de la languette) ; `clicked()` fiable sur la frame de relâchement ; `PointerGone` vide `latest_pos` (le pinning fantôme signalé par la revue est donc mitigé par egui).
- Vérification visuelle AGENTS.md (obligatoire) : build lancé, captures `_bmad-output/evidence-backlog-15-dock/` — 01 clic sur « ÉPICS · 0 » état vide → panneau ouvert « Aucun épic non terminé. » ; 02 souris dans le panneau (état vide) → reste ouvert ; 03 souris hors languette+panneau → refermé, languette MUTED.

## Review Triage Log

- 2026-12-28 (revue quick — 1 lente Bionic indépendante, session 76288d7e, diff `_bmad-output/.tmp-build/backlog-15-change.diff`) : **7 findings — 0 high, 0 medium, 5 low tracés, 2 faux**.
- `[false]` `[reject]` « `Sense::click()` casse le hover de la languette » : vérifié faux dans egui-0.31.1 (context.rs ~1290 : HOVERED indépendant du sense).
- `[false]` `[reject]` « régression du cas non vide par le déplacement de `dans_panel` » : vérifié faux (même rect, même état pointeur, logique finale inchangée).
- `[low]` `[trace]` Le clic seul ne « tient » qu'une frame hors présence souris — conforme au contrat v1 (fermeture à la sortie) ; le ticket précise déjà « clic = ouverture simple, pas de mode épinglé ». Aucun patch (arbitrage tracé au ticket, Notes).
- `[low]` `[trace]` `latest_pos()` figé pourrait bloquer le panneau ouvert + repaint en boucle après perte de focus sans événement de sortie — préexistant au diff (cas non vide) ; mitigé par `PointerGone` qui vide `latest_pos` (vérifié egui-0.31.1 input_state/mod.rs). Différé (frontmatter).
- `[low]` `[trace]` `request_repaint()` sous hover = boucle redraw immobilisée, idiome préexistant du cas non vide conservé tel quel par cohérence ; extension à l'état vide assumée (même idiom). Différé (frontmatter).
- `[low]` `[trace]` Gap mort 8 px languette↔panel → flicker au passage souris — préexistant, non aggravé par ce diff ; hors périmètre (contrat v1). Différé (frontmatter).
- Note process reviewer : la revue est statique ; la vérification visuelle obligatoire AGENTS.md a été faite AVANT acceptation (captures ci-dessus) — l'exigence est donc satisfaite, pas omise en silence.

## Verification

**Commands:**
- `cargo test --workspace` -- expected: verts, 0 warning. ✅ 472 verts / 0 échec / 0 warning.
- `cargo build --workspace` -- expected: SUCCESS. ✅

**Manual checks (if no CLI):**
- Revue visuelle AGENTS.md : clic + survol + maintien + fermeture en état vide — captures `_bmad-output/evidence-backlog-15-dock/` 01→03. ✅

## Auto Run Result

Status: built

- Résumé : le panneau épics du dashboard s'ouvre au clic comme au survol et reste ouvert tant que la souris vit dans le panneau ou sur la languette — état vide (« Aucun épic non terminé. ») compris ; fermeture à la sortie conservée (contrat v1). L'asymétrie d'état vide (panneau qui se refermait dès la sortie de la languette) est corrigée.
- Fichiers : `bmad-ui/src/dashboard.rs` (languette `Sense::click()` + amorce `clicked()`, `dans_panel` unifié, branche vide alignée, doc champ).
- Revue quick (1 lente Bionic indépendante) : 7 findings — 0 high/0 medium, 2 faux rejetés avec preuve source egui, 5 low tracés/différés avec raison. Aucun patch nécessaire.
- Vérification : 472 tests verts 0 warning, build SUCCESS ; revue visuelle AGENTS.md captures 01→03 (`_bmad-output/evidence-backlog-15-dock/`).
- Risques résiduels : gap mort 8 px (flicker au passage, préexistant) ; boucle repaint sous hover (idiome préexistant) — tous deux différés au frontmatter.