---
id: 6
type: bug
title: "Pas de saisie clavier directe à « ＋ Nouvelle conversation »"
parent: none
covers: []
invariants: []
context:
  - bmad-ui/src/rail.rs
  - _bmad-output/evidence-e08-s4-approbation/README.md
after: []
assignee: ""
refined: true
hitl: false
risk: low
severity: P3
---

# Pas de saisie clavier directe à « ＋ Nouvelle conversation »

## Description

Le widget « ＋ Nouvelle conversation » du panneau Sessions (wording E06 du panneau vide) est un widget egui custom click-only : aucune entrée clavier directe pour l'activer. Asymétrie avec le sélecteur roster dont les lignes sont par contre accessibles au clavier (↑↓ + Entrée). Observation F6 de la revue visuelle E08 S4 (2026-12-23) — hors périmètre S4. Impact : ergonomie clavier (la souris marche ; le roster offre un chemin clavier pour reprendre une ligne).

## Reproduction

1. Lancer l'app ; se déplacer au clavier via le cycle nav (Tab / flèches).
2. Attendu : atteindre et activer « ＋ Nouvelle conversation » au clavier d'un geste délibéré ; actuel : le widget n'entre pas dans le cycle clavier — clic souris requis. Widget : `bmad-ui/src/rail.rs` (surface Sessions, ~l.851-936).

## Cause Hypothesis

Widget custom hors du système de navigation clavier (`NavState`/`Stop`, rail.rs) : aucune variante Stop ni activation clavier portée pour ce widget. Aucune prescription de correctif ici.

## Acceptance Criteria

- **BUG-01 — Atteignable au clavier :** WHEN le cycle clavier nav tourne, THEN « ＋ Nouvelle conversation » shall être atteignable avec l'anneau visible.
- **BUG-02 — Activation délibérée :** WHEN le widget est focusé, THEN une activation explicite (Entrée sur focusé, idiom du reste) shall lancer la nouvelle conversation — aucun raccourci global.
- **BUG-03 — Non-régression roster :** WHEN les lignes du sélecteur roster sont naviguées (↑↓ + Entrée), THEN le comportement livré shall rester inchangé.
- **BUG-04 — Preuve :** l'implémenteur shall consigner captures avant/après + revue visuelle AGENTS.md (widget rendu — surface UI).

## References

- parent — none (standalone ; observation F6 de la revue visuelle E08 S4)
- evidence — _bmad-output/evidence-e08-s4-approbation/README.md, section « Findings » F6 (2026-12-23)
- precedent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/ux-epic-chat-natif/EXPERIENCE.md (wording « ＋ Nouvelle conversation » du panneau vide, E06)

## Notes

- Assumption : severity P3 — ergonomie clavier, contournements existants (souris ; roster) ; l'accès formel clavier n'est pas contracté en P4 (règle repo : accessibilité formelle opt-in, activations clavier différées nommément au contrat P4). Entrée backlog créée sur feu vert Gilles 2026-12-23.
## Triage sweep 2026-12-26 (mandat global Gilles — best-effort, sous clôture programme)

- Disposition : **defer** (ergonomie P3). Le picker d'agent s'ouvre au clic « ＋ Nouvelle conversation » (observé E13 S2/S3) ; la saisie clavier directe manque. Candidat lot ergonomie avec R7/R8 rétro E13 (clics avalés après fermeture de couche, hit-area toggle) — un seul ticket UX cohérent plutôt que trois épars.
