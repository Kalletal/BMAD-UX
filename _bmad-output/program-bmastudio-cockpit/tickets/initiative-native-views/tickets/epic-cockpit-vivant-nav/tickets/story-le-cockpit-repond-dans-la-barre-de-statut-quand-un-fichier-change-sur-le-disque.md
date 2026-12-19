---
id: 1
type: story
title: "Le cockpit répond dans la barre de statut quand un fichier change sur le disque"
parent: epic-cockpit-vivant-nav
covers: [E03-REQ-01, E03-REQ-02, E03-REQ-03]
invariants: [INV-2, INV-3]
context: [_bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md, _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md, _bmad-output/prototypes/bmad-studio/DESIGN.md]
after: []
refined: true
hitl: false
risk: medium
---

# Le cockpit répond dans la barre de statut quand un fichier change sur le disque

## Description

La plomberie vivante du P2, prouvée de bout en bout : `bmad-watch` (notify + debounce 300 ms) surveille les cibles du projet, recompte l'état complet à chaque rafale en snapshot vN livré par channel interne — jamais de diffs, jamais de store — et la barre de statut basse 26 px fait foi : horodatage des données affichées, dot ambre « Watcher inactif — données du {timestamp} » dès que la chaîne casse. C'est le contrat INV-3 rendu visible : éditer un fichier sur disque, voir le cockpit répondre.

## Requirements

- **E03-REQ-01 — Recompute disque versionné :** WHEN un fichier surveillé change sur le disque, THEN `bmad-watch` (notify + debounce 300 ms) recompte l'état complet en snapshot vN livré par channel interne — jamais de diffs, lecture directe du disque (INV-3).
- **E03-REQ-02 — Remplacement idempotent :** WHEN le snapshot vN suivant arrive, THEN il remplace l'état affiché ; IF un event est perdu ou la surveillance interrompue, THEN le recompute complet suivant répare l'affichage sur la vérité disque courante.
- **E03-REQ-03 — Fraîcheur et dégradation visibles :** WHEN des données sont affichées, THEN la barre de statut 26 px porte leur horodatage ; IF une erreur isolée survient ou le watcher est inactif, THEN dot ambre + « Watcher inactif — données du {timestamp} » (INV-2).

## Invariants & Boundaries

- Binding invariants : `INV-2` (jamais de faux vert), `INV-3` (le filesystem est la base — snapshots recomputés, jamais recopiés).
- Must not change : le catalogue P1 reste le cockpit permanent affiché ; chips `Ctrl K · Ctrl B · Esc` présents à droite mais câblage clavier = S2 ; pas de rail modifié au-delà de son emplacement réservé ; idiomes et tokens héritent du gate P1 sans être redéfinis.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| [E03-REQ-01] | Édition d'un fichier surveillé pendant que l'app tourne (build réel) | Une rafale d'events → un seul recompute complet après ~300 ms, snapshot vN+1 livré par channel interne ; horodatage de fraîcheur qui avance | Démo build réel + logs watch consignés |
| [E03-REQ-02] | Event perdu simulé (watcher stoppé puis relancé entre deux éditions) / affichage figé | Le prochain recompute complet remplace l'affichage sur la vérité disque courante — pas de rattrapage par diffs, pas d'état périmé persistant après réparation | Test/chaos manuel build réel + revue du code (recompute intégral only) |
| [E03-REQ-03] | Watcher inactif ou erreur isolée dans les données | Dot ambre visible + « Watcher inactif — données du {timestamp} » ; horodatage toujours affiché quand tout va bien (INV-2, pas de faux vert) | Démo build réel, captures avant/après (AGENTS.md) |

Verify: éditer un fichier sur build réel et voir la barre de statut répondre en dessous de ~1 s après l'édition ; casser le watcher et voir l'ambre honnête au lieu d'un faux vert — captures consignées dans le plan (`AGENTS.md`).

## References

- parent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-native-views/tickets/epic-cockpit-vivant-nav/epic-cockpit-vivant-nav.md, section Requirements
- ux-system — _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md, sections Information Architecture + Comportements liés au rendu natif (status bar 26 px contractuelle)
- solution-design — _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md, section Intégration (flux lecture live + idempotence vN), table des crates (bmad-watch = notify ici)

## Notes

- Decision: 2026-12-19 — raffinée au complet dans la session PO, découpe S1/S2 approuvé Gilles ; même convention EARS française que les epics P1 (écart « shall » du lint advisory assumé).