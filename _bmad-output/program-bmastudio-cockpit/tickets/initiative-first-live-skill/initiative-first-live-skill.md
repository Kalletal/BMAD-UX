---
tracker_id: ""
type: initiative
title: "Un premier skill vivant à l'écran dans une fenêtre egui"
parent: program-bmastudio-cockpit
covers: ["INIT-01"]
okrs: []
sources:
  - _bmad-output/program-bmastudio-cockpit/program-bmastudio-cockpit.md
  - _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md   # P1, crate table (bmad-core/bmad-watch/bmad-ui), décision 3 egui/eframe
  - _bmad-output/prototypes/bmad-studio-native/handoff-winston-v2.md                      # idiomes natifs contractuels, gate sensoriel face-pop
  - _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md                              # gagne en conflit surface
companions: []
after: []
risk: high   # sensation du face-pop non prouvée — échec = repli slint avant les vues
---

# Un premier skill vivant à l'écran dans une fenêtre egui (P1)

## Description

Workspace 4 crates (`bmad-core`, `bmad-watch` et `bmad-engine` en coquille, `bmad-ui` = egui/eframe + wgpu), fixtures sur la vraie install `_bmad/` du disque, parser SKILL.md bout en bout jusqu'à l'affichage (le watch live — notify, debounce, recompute vN — suit l'initiative-native-views : Decision 2026-12-16) ; premier lot d'idiomes natifs (~1 semaine) : titlebar app-drawn + drag zone, scrollbar overlay 8 px, tooltip custom — et le face-pop tween (overshoot .58s scale 1.075 + settle) sur un comp vivant, validé sensoriellement par Gilles sur build réel avant d'engager les vues.

## Outcome

Gilles voit son premier skill lu depuis le vrai disque dans une fenêtre Rust native dont le chrome et la sensation sont déjà validés — toutes les initiatives à vues en héritent.

## References

- [solution-design — _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md, sections Proposed solution (crates) / Rollout P1 / Risques (craft idiomes, face-pop)]
- [ux-system — _bmad-output/prototypes/bmad-studio-native/handoff-winston-v2.md, contrats gelés]

## Notes

- Open question: gate sensoriel fin P1 — si la sensation du face-pop échoue en tween immediate-mode, bascule slint avant d'engager les vues (Gilles + Winston + Sally).