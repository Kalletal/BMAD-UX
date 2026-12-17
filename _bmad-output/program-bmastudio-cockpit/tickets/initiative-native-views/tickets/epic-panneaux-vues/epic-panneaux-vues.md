---
tracker_id: ""
type: epic
title: "Les vues du projet en panneaux flottants"
parent: initiative-native-views
covers: ["INIT-02"]
okrs: []
invariants: ["INV-2", "INV-3"]
sources:
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-native-views/initiative-native-views.md
  - _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md   # P2 (Sprint/Kanban, ticket tree, Documents, Sessions en panneaux flottants), table des crates bmad-core (ticket tree)
  - _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md                              # contrats surface : panneaux flottants au-dessus du cockpit permanent, rail + tooltips
companions: []
after: [epic-cockpit-vivant-nav]
refined: false
risk: medium   # vues en lecture seule sur données réelles ; parseur ticket tree étendu dans bmad-core (INV-3 direct)
---

# Les vues du projet en panneaux flottants (P2 corps)

## Description

Sprint/Kanban et le ticket tree lus depuis les `tickets.toml` réels du repo (parseur de l'arbre d'epics étendu dans `bmad-core`, lecture directe du disque), la vue Documents sur `_bmad-output/`, et Sessions en shell honnête — tout affiché dans des panneaux flottants au-dessus du cockpit permanent, jamais une page qui remplace la vue (contrat UX v2). Deux stories prévues au raffinage : S1 = le couple ticket tree/Sprint (même lane de parsing + rendu d'état), S2 = Documents + Sessions.

## Outcome

Gilles ouvre son vrai projet BMAD et ses tickets, docs et sessions s'affichent en panneaux flottants qui suivent les snapshots vN — sans jamais que le catalogue sous-jacent ne soit remplacé par une page.

## OKRs

Pas d'OKR en source ; critère P2 du doc : « 5 vues live » avec décompte validé Gilles 2026-12-17 (catalogue Skills P1, Sprint/Kanban+tree tickets, Documents, Sessions, Réglages — vue Agents hors P2).

| ID | Measure | Baseline | Passable | Good | Excellent | How Measured | Owning Stories |
| --- | --- | --- | --- | --- | --- | --- | --- |
| — | Aucun (pas d'OKR en source) | — | Vues live sur ce repo via snapshots vN | idem | idem | Démo build réel + revue visuelle AGENTS.md | à détailler au raffinage |

## Invariants

- **INV-2 — Jamais de faux vert :** la vue Sessions affiche « — » / offline sans moteur (P3) ; aucun état inventé.
- **INV-3 — Le filesystem est la base :** ticket tree, statuts et documents sont lus du disque à chaque snapshot vN ; les plans Amelia restent hors affichage shipped.

## Done when

- [ ] Sprint/Kanban + ticket tree rendus depuis les `tickets.toml` réels de ce repo, mis à jour à chaque snapshot vN sans redémarrer l'app.
- [ ] Documents listant `_bmad-output/` en direct du disque ; cliquable au minimum pour ouvrir un fichier (preview = P4, ici simple ouverture).
- [ ] Sessions affiché honnêtement vide/offline (« — ») avec le vocabulaire des dots de la plomberie P2.
- [ ] Chaque vue ouvre et se referme en panneau flottant au-dessus du cockpit permanent ; Esc referme la couche du dessus (pile héritée de l'epic 1).
- [ ] Revue visuelle selon la règle du repo (`AGENTS.md`, 2026-12-17) : captures avant/après par vue dans le plan.

## Boundaries

- Non-goal : vue Agents — hors décompte P2 validé Gilles (Decision initiative 2026-12-17).
- Non-goal : preview markdown cliquable depuis chat, palette sur données réelles — P4 ; édition de tickets depuis l'app — hors périmètre v2.x initial.

## References

- [parent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-native-views/initiative-native-views.md, section Description]
- [ux-system — _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md, section Information Architecture (panneaux flottants au-dessus du cockpit)]
- [solution-design — _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md, sections Rollout P2 + table des crates bmad-core]

## Notes

- Assumption: le catalogue natif de P1 sert de fond permanent du cockpit jusqu'à la vraie table ronde P6 (Decision initiative 2026-12-17).