---
tracker_id: ""
type: epic
title: "Un skill du vrai disque à l'écran"
parent: initiative-first-live-skill
covers: ["INIT-01"]
okrs: []
invariants: ["INV-3"]   # le filesystem est la base de données : parsing direct, jamais recopié
sources:
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-first-live-skill/initiative-first-live-skill.md
  - _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md   # P1 (fixtures, parser skills + vue catalogue bout en bout), table des crates bmad-core / bmad-watch, risque « dérive du format BMad »
companions: []
after: [epic-native-idiomes-p1]
refined: false
risk: medium   # parsers défensifs sur corpus fixtures ; ~1 semaine (chiffrage Sofia)
---

# Un skill du vrai disque à l'écran (P1 queue)

## Description

Le workspace 4 crates monte (`bmad-core` avec le parser SKILL.md pur — frontmatter + corps, chaque artefact parse en `Result` typé —, `bmad-ui` shell eframe issu de l'epic idiomes, `bmad-engine` et `bmad-watch` en coquille), un corpus fixtures reproduit la vraie install `_bmad/` du disque avec ses 31 skills, et le catalogue rendu en natif liste les skills parsés depuis le vrai projet — tokens transplantés de `DESIGN.md`. Preuve « disque → écran », pas encore de fraîcheur live.

## Outcome

Gilles ouvre son cockpit et voit ses vrais skills BMad lus directement du disque (`_bmad/`, `.agents/skills/`) dans une fenêtre native au chrome validé — la chaîne verticale qui rend tout le reste possible.

## OKRs

Pas d'OKR en source ; critère de sortie P1 : « un skill affiché depuis le vrai disque, testé sur fixtures ».

| ID | Measure | Baseline | Passable | Good | Excellent | How Measured | Owning Stories |
| --- | --- | --- | --- | --- | --- | --- | --- |
| — | Aucun (pas d'OKR en source) | — | Critère P1 : skill affiché depuis le vrai disque, testé sur fixtures | idem | idem | Test fixtures + démonstration build réel | à détailler au raffinage |

## Invariants

- **INV-3 — Le filesystem est la base :** `_bmad/` et `.agents/skills/` sont parsés directement du disque, jamais recopiés dans un store interne.

## Done when

- [ ] Un skill du vrai projet BMAD s'affiche dans la fenêtre egui avec titre et contenu frontmatter résolus — lu depuis le disque réel (INV-3).
- [ ] Le parser passe ses tests de régression sur le corpus fixtures, y compris un artefact malformé isolé en `Result` d'erreur (parsing défensif par artefact, pas d'effondrement total).
- [ ] Les trois autres crates (`bmad-watch`, `bmad-engine`, shell) sont présents et compilent sans logique métier embarquée.

## Boundaries

- Non-goal : fraîcheur live — le watcher notify + recompute snapshot vN suit l'initiative native-views (Decision: 2026-12-16).
- Non-goal : vues Sprint/Kanban, Documents, Sessions — initiative native-views du programme.
- Touch point: format BMad de bmad-method — parser épinglé contre une version — owner: epic-premier-skill-disque (risque « dérive du format » du doc).

## References

- [parent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-first-live-skill/initiative-first-live-skill.md, section Description]
- [solution-design — _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md, section Proposed solution (table des crates) + Risques (dérive du format BMad)]

## Notes

- Decision: 2026-12-16 — `bmad-watch` (notify + debounce + recompute vN) bascule dans l'initiative-native-views où sa dégradation visible est un exit P2 ; cette initiative ne prouve que disque→écran. Approuvé par Gilles.
- Decision: 2026-12-16 — chiffrage affiné de l'initiative : idiomes ~1 semaine (acté) + disque→écran ~1 semaine (Sofia) ≈ 2 semaines au total, cohérent avec le re-chiffrage programme.