---
id: 2
type: story
title: "Tout piloter au clavier sans toucher une souris"
parent: epic-cockpit-vivant-nav
covers: [E03-REQ-04, E03-REQ-05, E03-REQ-06]
invariants: [INV-2]
context: [_bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md, _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md, _bmad-output/prototypes/bmad-studio/DESIGN.md]
after: [1]
refined: true
hitl: false
risk: medium
---

# Tout piloter au clavier sans toucher une souris

## Description

Le chrome de navigation du cockpit : le rail d'activités 64 px à icônes dessinées par l'app (tooltips custom ~150 ms, jamais OS), la primitive overlay intra-fenêtre avec sa pile Esc — toute couche se dessine au-dessus du catalogue permanent sans jamais le remplacer — et la navigation clavier complète : Ctrl+K/Ctrl+B câblés pour la nav, focus ring 2 px accent partout. Les siblings E04/E05 poseront leurs panneaux sur cette primitive ; ce slice livre la mécanique, pas encore leur contenu.

## Requirements

- **E03-REQ-04 — Rail d'activités 64 px :** WHEN le rail s'affiche, THEN icônes dessinées par l'app avec tooltips custom ~150 ms (jamais OS), pastille active accent sous l'icône courante, dot Sessions honnêtement « — » tant que le moteur n'existe pas (INV-2), Réglages ancré en bas.
- **E03-REQ-05 — Primitive overlay + pile Esc :** WHEN une couche est ouverte, THEN elle se dessine au-dessus du cockpit permanent sans jamais remplacer la vue sous-jacente ; WHEN Esc est pressé, THEN la couche du dessus de la pile se referme.
- **E03-REQ-06 — Navigation clavier complète :** WHEN Ctrl+K ou Ctrl+B sont câblés et que la navigation clavier s'effectue, THEN le focus ring 2 px accent suit toute la navigation au clavier (Ctrl+K/Ctrl+B câblés ici pour la nav ; palette sur données réelles = P4, pas contradiction).

## Invariants & Boundaries

- Binding invariants : `INV-2` — dot Sessions « — » sans moteur, aucun état inventé.
- Must not change : catalogue P1 intact sous les couches (c'est le contrat de la primitive) ; palette Ctrl+K reste un placeholder de nav ici (données réelles = P4) ; icônes et tooltips réutilisent les idiomes validés au gate P1, sans nouvelle famille visuelle ; accesskit/focus ring complet hors périmètre si jamais non livré — le focus ring 2 px de ce contrat est visuel.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| [E03-REQ-04] | Rail affiché au build réel ; survol ≥ 150 ms d'une icône | Icônes app-drawn, tooltip custom (jamais OS) à ~150 ms, pastille active accent sous l'icône courante qui suit la sélection, dot Sessions « — », Réglages ancré en bas du rail | Démo build réel + captures survol (AGENTS.md) |
| [E03-REQ-05] | Deux couches ouvertes empilées sur le catalogue ; Esc pressé deux fois | La couche du dessus se referme d'abord, puis celle dessous ; à chaque étape le catalogue permanent reste visible et intact en dessous | Démo build réel + captures avant/après pile (AGENTS.md) |
| [E03-REQ-06] | Navigation 100 % clavier : Tab/cycles, Ctrl+K, Ctrl+B sur build réel | Le focus ring 2 px accent suit chaque élément-focus ; Ctrl+K/Ctrl+B produisent leur effet de nav attendu sans souris | Démo build réel + captures focus ring (AGENTS.md) |

Verify: session « souris débranchée » sur le build — rail, couches et navigation s'opèrent entièrement au clavier avec les idiomes validés ; captures avant/après consignées dans le plan (`AGENTS.md`, revue visuelle obligatoire).

## References

- parent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-native-views/tickets/epic-cockpit-vivant-nav/epic-cockpit-vivant-nav.md, section Requirements
- ux-system — _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md, sections Information Architecture + Comportements liés au rendu natif (rail 64 px, tooltips contractuels)
- design — _bmad-output/prototypes/bmad-studio/DESIGN.md (tokens accent/line transplantés ; pastille active et focus ring composés depuis ces tokens)

## Notes

- Decision: 2026-12-19 — raffinée au complet dans la session PO, découpe S1/S2 approuvé Gilles ; après = [1] sur lane de code partagée (shell bmad-ui), pas une dépendance produit stricte.