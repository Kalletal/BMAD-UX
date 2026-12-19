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
status: done
refined: true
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
| — | Aucun (pas d'OKR en source) | — | Critère P1 : skill affiché depuis le vrai disque, testé sur fixtures | idem | idem | Test fixtures + démonstration build réel | S1 story-catalogue-natif (cargo test vert + démo disque→écran) |

## Invariants

- **INV-3 — Le filesystem est la base :** `_bmad/` et `.agents/skills/` sont parsés directement du disque, jamais recopiés dans un store interne.

## Requirements

- **E02-REQ-01 — Workspace qui compile :** WHEN la compilation du projet root est lancée, THEN le workspace cargo des quatre crates passe sans erreur.
- **E02-REQ-02 — Corpus fixtures réel :** WHEN les tests tournent sur `tests/fixtures/`, THEN ils lisent une install BMad réelle reproduite dans le repo, jamais un store interne (INV-3).
- **E02-REQ-03 — Parsing typé résolu :** WHEN le parser lit un SKILL.md valide du disque, THEN `bmad-core` rend un modèle `Skill` typé avec frontmatter résolu, en lecture directe du fichier.
- **E02-REQ-04 — Erreur de parse isolée :** IF un artefact du corpus est malformé, THEN le parser retourne une erreur `Result` pour cet artefact seul et continue les autres sans s'arrêter.
- **E02-REQ-05 — Skill affiché depuis le vrai disque :** WHEN l'app démarre sur la racine du projet ouvert, THEN le catalogue natif egui liste les skills réels du disque avec leur nom résolu (INV-3).
- **E02-REQ-06 — Rendu au style transplanté :** WHEN le catalogue s'affiche, THEN il utilise le style/Visuals eframe unique nourri des tokens `DESIGN.md`, sans aucun chrome web.

## Story Coverage Matrix

| Story | Chunky Vertical Slice | Requirements Covered | Binding Invariants | OKRs Moved |
| --- | --- | --- | --- | --- |
| **S1** story-catalogue-natif (disque→écran) | Workspace 4 crates + corpus fixtures réel + parser `bmad-core` typé et défensif + catalogue egui au style DESIGN.md, vérifiés par cargo test puis démo build | E02-REQ-01, E02-REQ-02, E02-REQ-03, E02-REQ-04, E02-REQ-05, E02-REQ-06 | INV-3 | — (pas d'OKR en source) |

## Done when

- [x] Un skill du vrai projet BMAD s'affiche dans la fenêtre egui avec titre et contenu frontmatter résolus — lu depuis le disque réel (INV-3). Passé : slice E02-REQ-05 (commit 79db2ad) + passe visuelle AGENTS.md, evidence-e02-req05-disque-ecran ; style prouvé au slice E02-REQ-06 (commit d2e012b), evidence-e02-req06-style-transplante.
- [x] Le parser passe ses tests de régression sur le corpus fixtures, y compris un artefact malformé isolé en `Result` d'erreur (parsing défensif par artefact, pas d'effondrement total). Passé : slices E02-REQ-03/04 — parse_skill_corpus.rs + scan_isolation.rs verts au plan, revues quick close sans finding ouvert.
- [x] Les trois autres crates (`bmad-watch`, `bmad-engine`, shell) sont présents et compilent sans logique métier embarquée. Passé : slice E02-REQ-01 (workspace 4 crates) ; bmad-watch/bmad-engine restent des coquilles <6 lignes sans dépendance, vérifié à la clôture.

## Boundaries

- Non-goal : fraîcheur live — le watcher notify + recompute snapshot vN suit l'initiative native-views (Decision: 2026-12-16).
- Non-goal : vues Sprint/Kanban, Documents, Sessions — initiative native-views du programme.
- Touch point: format BMad de bmad-method — parser épinglé contre une version — owner: epic-premier-skill-disque (risque « dérive du format » du doc).

## References

- [parent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-first-live-skill/initiative-first-live-skill.md, section Description]
- [solution-design — _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md, section Proposed solution (table des crates) + Risques (dérive du format BMad)]

## Notes

- Decision: 2026-12-16 — `bmad-watch` (notify + debounce + recompute vN) bascule dans l'initiative-native-views où sa dégradation visible est un exit P2 ; cette initiative ne prouve que disque→écran. Approuvé par Gilles.
- Decision: 2026-12-16 — même convention EARS française que l'epic sibling `epic-native-idiomes-p1` (voir sa Notes) : écart « shall » du lint advisory assumé, validation utilisateur sur le texte.
- Decision: 2026-12-16 — chiffrage affiné de l'initiative : idiomes ~1 semaine (acté) + disque→écran ~1 semaine (Sofia) ≈ 2 semaines au total, cohérent avec le re-chiffrage programme.
- Decision: 2026-12-19 — rétro de l'epic différée à demande de Gilles (« dans un premier temps » : cloture avant retro) ; la proposition bmad-retrospective reste valable si elle est voulue plus tard, sans bloquer la clôture.
- Clôture vérifiée par Sofia le 2026-12-19 contre les preuves d'implémentation (pas les statuts enfants), confirmation utilisateur : Done when ci-dessus coché avec ses preuves ; E02-REQ-01..06 tous livrés et revus (story catalogue done, commits 79db2ad + d2e012b) ; INV-3 satisfaite par construction (std::fs direct, zéro store interne) ; aucun OKR en source, critère P1 « skill affiché depuis le vrai disque, testé sur fixtures » atteint.