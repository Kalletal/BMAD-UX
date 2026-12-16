---
id: 1
type: story
title: "Le catalogue natif affiche les skills réels du projet ouvert"
parent: epic-premier-skill-disque
covers: [E02-REQ-01, E02-REQ-02, E02-REQ-03, E02-REQ-04, E02-REQ-05, E02-REQ-06]
invariants: [INV-3]
context: [_bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md, _bmad-output/prototypes/bmad-studio/DESIGN.md]
after: []
refined: true
hitl: false
risk: medium
---

# Le catalogue natif affiche les skills réels du projet ouvert

## Description

Le workspace quatre crates compile, le parser `bmad-core` lit les SKILL.md directement du disque sur un corpus fixtures réel (erreur isolée par artefact malformé), et le catalogue egui affiche les skills du projet ouvert au style transplanté de DESIGN.md. La preuve « disque → écran » du programme : sans elle, aucune vue ne démarre.

## Requirements

- **E02-REQ-01 — Workspace qui compile :** WHEN la compilation du projet root est lancée, THEN le workspace cargo des quatre crates passe sans erreur.
- **E02-REQ-02 — Corpus fixtures réel :** WHEN les tests tournent sur `tests/fixtures/`, THEN ils lisent une install BMad réelle reproduite dans le repo, jamais un store interne (INV-3).
- **E02-REQ-03 — Parsing typé résolu :** WHEN le parser lit un SKILL.md valide du disque, THEN `bmad-core` rend un modèle `Skill` typé avec frontmatter résolu, en lecture directe du fichier.
- **E02-REQ-04 — Erreur de parse isolée :** IF un artefact du corpus est malformé, THEN le parser retourne une erreur `Result` pour cet artefact seul et continue les autres sans s'arrêter.
- **E02-REQ-05 — Skill affiché depuis le vrai disque :** WHEN l'app démarre sur la racine du projet ouvert, THEN le catalogue natif egui liste les skills réels du disque avec leur nom résolu (INV-3).
- **E02-REQ-06 — Rendu au style transplanté :** WHEN le catalogue s'affiche, THEN il utilise le style/Visuals eframe unique nourri des tokens `DESIGN.md`, sans aucun chrome web.

## Invariants & Boundaries

- Binding invariants : `INV-3` (le filesystem est la base de données).
- Must not change : les crates `bmad-watch` et `bmad-engine` restent des coquilles compilant vert — aucune logique watch ni moteur dans cette story ; pas de barre de statut, pas de welcome surface (P2) ; idiomes et tokens héritent du gate P1 sans être redéfinis ici.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| [E02-REQ-01] | Compilation cargo du workspace root | Les quatre crates (`bmad-core`, `bmad-watch`, `bmad-engine`, `bmad-ui`) compilent sans erreur | CLI build (automatisable) |
| [E02-REQ-02] | Suite de tests sur `tests/fixtures/` | Le corpus fixtures BMad réel est lu depuis le repo ; aucun store interne n'existe ni n'est consulté | Tests + revue du code des parsers |
| [E02-REQ-03] | Parse d'un SKILL.md valide du corpus (et du vrai `_bmad/`) | Modèle `Skill` typé : nom et frontmatter résolus, en lecture directe du fichier | Test unitaire automatisé |
| [E02-REQ-04] | Parse d'un SKILL.md malformé isolé dans le corpus | `Result::Err` pour cet artefact seul ; les autres skills parsent quand même | Test négatif automatisé |
| [E02-REQ-05] | Lancement du build sur la racine de ce projet BMAD | Le catalogue egui liste les vrais skills du disque avec leur nom résolu, lus en direct | Démo build réel + test fixtures |
| [E02-REQ-06] | Affichage du catalogue dans le build | Rendu au style eframe transplanté de `DESIGN.md` ; aucun chrome web visible | Démo build réel (visuel) |

Verify: `cargo test` vert sur les fixtures (dont un SKILL.md malformé en erreur isolée), puis ouvrir le build sur ce projet et compter ses skills BMad à l'écran.

## References

- parent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-first-live-skill/tickets/epic-premier-skill-disque/epic-premier-skill-disque.md, section Requirements
- architecture/solution — _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md, section Proposed solution (table des crates : règle dure bmad-core sans dépendance UI)
- design — _bmad-output/prototypes/bmad-studio/DESIGN.md (tokens transplantés dans le style eframe unique)
- ux-system — _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md, section Information Architecture (Skills & Workflows)

## Notes

- Decision: 2026-12-16 — même convention EARS française que l'epic sibling `epic-native-idiomes-p1` (voir sa Notes) : écart « shall » du lint advisory assumé.
- Assumption: format BMad épinglé contre la version de bmad-method installée v7 du repo ; noter le numéro exact dans les Notes à la livraison du parser.