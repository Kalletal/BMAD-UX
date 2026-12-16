---
tracker_id: ""
type: epic
title: "Les idiomes natifs validés au gate sensoriel"
parent: initiative-first-live-skill
covers: ["INIT-01"]
okrs: []
invariants: []
sources:
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-first-live-skill/initiative-first-live-skill.md
  - _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md   # P1 (lot d'idiomes), décision 3 egui/eframe, risque « craft idiomes sous-estimé » et « sensation face-pop »
  - _bmad-output/prototypes/bmad-studio-native/handoff-winston-v2.md                      # idiomes contractuels : titlebar app-drawn, scrollbars overlay 8 px, tooltips custom 150 ms, motion tween
  - _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md                              # « Comportements liés au rendu natif » — gagne en conflit surface
companions: []
after: []
refined: false
risk: high   # sensation du face-pop non prouvée ; échec = repli slint avant toute vue
---

# Les idiomes natifs validés au gate sensoriel (P1 tête)

## Description

Un shell eframe minimal (wgpu) ouvre une fenêtre dont le chrome est 100 % app-drawn : titlebar dessinée avec boutons fenêtre et zone drag, scrollbar overlay fine 8 px sur rail transparent, tooltip custom à 150 ms, et le face-pop signature (.58s overshoot scale 1.075 + settle) en tween immediate-mode sur un comp vivant. Aucun fichier du projet n'est lu ici — c'est la preuve de craft et de sensation qui débloque toutes les vues du programme (risque n°1 du doc : « lot d'idiomes isolé en tête, validé avant toute vue »).

## Outcome

Gilles pose sa main sur un build réel et valide (ou non) la sensation des idiomes natifs — ce « oui » vaut gate de sortie P1 ; l'échec bascule slint avant d'engager les vues.

## OKRs

Pas d'OKR en source ; le critère de sortie P1 du doc v2.0.0 tient lieu de cible : « idiomes chrome P1 fonctionnels ; Gilles valide la sensation du face-pop sur build réel ».

| ID | Measure | Baseline | Passable | Good | Excellent | How Measured | Owning Stories |
| --- | --- | --- | --- | --- | --- | --- | --- |
| — | Aucun (pas d'OKR en source) | — | Gate sensoriel Gilles sur build réel | idem | idem | Validation manuelle sur build réel, une fois | à détailler au raffinage |

## Invariants

Hérite des invariants du programme ; aucun ne lie directement cet epic (ni tokens, ni statut serveur, ni store).

## Done when

- [ ] La fenêtre s'ouvre sans chrome OS : titlebar app-drawn fonctionnelle (drag zone + boutons fenêtre peints et cliquables).
- [ ] Scrollbars overlay 8 px sur rail transparent et tooltip custom ~150 ms opérationnels sur un contenu scrollable réel.
- [ ] Le face-pop (.58s overshoot scale 1.075 + settle) tourne en tween immediate-mode sur un comp vivant, sans saccade visible.
- [ ] Gilles valide la sensation sur build réel (gate P1) ; IF échec de sensation THEN décision repli slint est enregistrée avant toute vue (contrats UI moteur-indépendants).

## Boundaries

- Non-goal : aucune donnée projet lue, aucune vue métier — le shell ne parse rien.
- Non-goal : les vues natives du programme — elles héritent de ces idiomes via `after`.
- Touch point: choix egui vs slint au gate — la décision reste une réouverture ponctuelle du programme (Gilles + Winston).

## References

- [parent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-first-live-skill/initiative-first-live-skill.md, section Description]
- [ux-system — _bmad-output/prototypes/bmad-studio-native/handoff-winston-v2.md, contrats gelés idiomes natifs]
- [design tokens — _bmad-output/prototypes/bmad-studio/DESIGN.md (transplantation des tokens dans le style eframe)]

## Notes

- Decision: 2026-12-16 — lot d'idiomes isolé en epic propre et validé avant toute vue ; approuvé par Gilles.
- Open question: sensation du face-pop au gate — si échec, bascule slint (Gilles + Winston + Sally, fin P1).