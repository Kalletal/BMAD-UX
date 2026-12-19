---
id: 1
type: story
title: "Les tickets réels du repo dans un panneau flottant Sprint/Kanban + arbre"
parent: epic-panneaux-vues
covers: [E04-REQ-01, E04-REQ-02, E04-REQ-05]
invariants: [INV-3]
context: [_bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md, _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md]
after: ["epic-cockpit-vivant-nav"]
refined: true
hitl: false
risk: medium
---

# Les tickets réels du repo dans un panneau flottant Sprint/Kanban + arbre

## Description

Première vue à contenu réel au-dessus du catalogue permanent : le parseur `tickets.toml` de l'arbre d'epics étendu dans `bmad-core` lit en direct les vrais arbres du repo (INV-3, zéro dépendance préservée), et Sprint/Kanban + ticket tree s'affichent dans un panneau flottant qui suit chaque snapshot vN — éditer un tickets.toml sur disque met la vue à jour sans redémarrer. C'est le premier consumer des panneaux : le cycle de vie « jamais une page qui remplace la vue » est posé ici pour tous les suivants.

## Requirements

- **E04-REQ-01 — Arbre de tickets typé depuis le disque :** WHEN le parseur `bmad-core` lit un `tickets.toml` réel du repo, THEN il rend un modèle typé de l'arbre epics/initiatives/stories avec statuts, en lecture directe du fichier (INV-3).
- **E04-REQ-02 — Sprint/Kanban + ticket tree vivants :** WHEN les vues s'affichent, THEN elles rendent les tickets réels de ce repo depuis le snapshot vN courant et se mettent à jour à chaque nouveau snapshot sans redémarrer l'app.
- **E04-REQ-05 — Panneaux flottants au-dessus du cockpit :** WHEN une vue s'ouvre ou se referme, THEN elle vit dans un panneau flottant au-dessus du catalogue permanent et ne remplace jamais la vue sous-jacente ; Esc referme la couche du dessus (pile E03).

## Invariants & Boundaries

- Binding invariants : `INV-3` — lecture directe des tickets.toml à chaque snapshot, jamais de store interne.
- Must not change : `bmad-core/Cargo.toml` reste sans AUCUNE dépendance ; corpus fixtures et tests parser existants intouchés ; édition de tickets depuis l'app hors périmètre (v2.x initial) ; thème light non tranché — construction dark-first (Decision initiative 2026-12-19), confirmation demandée avant ce slice.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| [E04-REQ-01] | Parse des tickets.toml réels de `_bmad-output/program-bmastudio-cockpit` en direct du disque | Modèle typé épics/initiatives/stories avec statuts exacts face au `tickets.py status` réel (3 epics P2, stories E03/E05…) ; test unitaire sur fixtures dédiés + lecture directe prouvée par revue | Tests automatisés bmad-core + revue du code (INV-3) |
| [E04-REQ-02] | App lancée sur ce repo ; éditer un tickets.toml (statut ou titre) sur disque | Panneau Sprint/Kanban + arbre rendu avec les vrais tickets ; après snapshot vN suivant, la vue reflète l'édition sans redémarrer l'app | Démo build réel : edit→écran, captures avant/après (AGENTS.md) |
| [E04-REQ-05] | Ouverture puis fermeture du panneau sur build réel | Le panneau se dessine au-dessus du catalogue permanent ; Esc referme la couche du dessus ; le catalogue dessous reste intact et visible entre les étapes | Démo build réel + captures pile (AGENTS.md) |

Verify: éditer un tickets.toml de ce repo pendant que l'app tourne et voir Sprint/Kanban suivre à l'écran, panneau au-dessus d'un catalogue jamais remplacé — cargo test bmad-core vert, captures consignées dans le plan (`AGENTS.md`).

## References

- parent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-native-views/tickets/epic-panneaux-vues/epic-panneaux-vues.md, section Requirements
- ux-system — _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md, section Information Architecture (panneaux flottants au-dessus du cockpit permanent)
- solution-design — _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md, sections Rollout P2 + table des crates (ticket tree dans bmad-core)

## Notes

- Decision: 2026-12-19 — raffinée au complet dans la session PO ; découpe approuvé Gilles. Pré-requis hors story : confirmation thème (dark-first retenu, OQ light à clore avant ce slice).
- Decision: 2026-12-20 — pré-requis closé : Gilles confirme **dark-only**, light abandonné. Cette story peut partir sans condition ; tokens DESIGN.md transposés suffisent.