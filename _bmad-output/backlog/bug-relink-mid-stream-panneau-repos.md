---
id: 13
type: bug
title: "Relier un panneau pendant un tour en cours : le panneau tombe en Repos, Envoyer désactivé, plus de « ■ Arrêter »"
parent: none
covers: []
invariants: []
context:
  - bmad-ui/src/main.rs
  - bmad-ui/src/rail.rs
  - _bmad-output/evidence-e09-s3-demo-concurrence/README.md
after: []
assignee: ""
refined: true
hitl: false
risk: low
severity: P2
---

# Relier un panneau pendant un tour en cours : le panneau tombe en Repos, Envoyer désactivé, plus de « ■ Arrêter »

## Description

Finding F-DEMO-09 de la démo concurrence E09 S3 (tentative 13, 2026-12-24 00:07) : relier
(`Relier` sur une ligne Sessions) pendant que le tour visé streame laisse le panneau en phase
`Repos` — le composeur est désactivé (« Envoyer » gris) et le bouton « ■ Arrêter » a disparu
pendant qu'un tour tourne : l'utilisateur ne peut ni envoyer ni annuler le tour de ce panneau.
Bloque l'ordre inversé de la danse croisée (annuler A pendant le stream de B après relink de A).
La glu de relink (`decision_clic_ligne` / `lier_panneau_vivant`, `bmad-ui/src/rail.rs`, dispatch
`bmad-ui/src/main.rs`) est celle extraite par E09 S2 — finding porté ici, pas dans la story de
preuve.

## Reproduction

1. Lancer un tour long sur une session (stream en cours).
2. Ouvrir/relater le panneau Sessions et cliquer « Relier » sur la ligne du tour en cours.
3. Observer : phase Repos au lieu de Streaming, composeur désactivé, pas de « ■ Arrêter ».
4. Preuve : capture `_bmad-output/evidence-e09-s3-demo-concurrence/tentative4/09-cross4.png`
   et README finding F-DEMO-09.

## Ce qui trancherait

Soit le relink en phase Streaming conserve la phase du tour (composeur + « ■ Arrêter » actifs),
soit le relink est mis en file jusqu'à la fin du tour avec état nommé — jamais un Repos silencieux
pendant un tour vivant ; test discriminant relink-mid-stream (glue pure + bras shell).
## Triage sweep 2026-12-26 (mandat global Gilles — best-effort, sous clôture programme)

- Disposition : **defer → ticket gestionnaire sessions** (P2). Relier un panneau pendant un tour en cours le fait tomber en Repos avec Envoyer désactivé — état intermédiaire trompeur (INV-2 surface session). Correctif proposé : rebrancher le panneau sur la session vivante ou afficher l'état réel avec geste de reprise.
