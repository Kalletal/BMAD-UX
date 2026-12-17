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
status: done
refined: true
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
| — | Aucun (pas d'OKR en source) | — | Gate sensoriel Gilles sur build réel | idem | idem | Validation manuelle sur build réel, une fois | S1 story-idiomes-natifs (gate sensoriel) |

## Invariants

Hérite des invariants du programme ; aucun ne lie directement cet epic (ni tokens, ni statut serveur, ni store).

## Requirements

- **E01-REQ-01 — Fenêtre frameless unique :** BMAStudio ouvre une fenêtre eframe sans décoration ; aucun chrome OS dessiné par le gestionnaire de fenêtres n'est visible.
- **E01-REQ-02 — Titlebar app-drawn fonctionnelle :** l'app dessine sa titlebar (mark + titre à gauche, minimize/maximize/close à droite) et chaque clic sur un bouton accompli son action OS.
- **E01-REQ-03 — Zone drag centrale :** WHEN le pointeur glisse dans la zone centrale de la titlebar, THEN l'app déplace la fenêtre avec tout son contenu.
- **E01-REQ-04 — Scrollbars overlay 8 px :** WHEN une surface scrollable déborde, THEN l'app dessine sa scrollbar overlay 8 px sur rail transparent et ne délègue jamais au système.
- **E01-REQ-05 — Tooltip custom 150 ms :** WHEN le pointeur survole un déclencheur du démo, THEN l'app affiche son propre popup dessiné après 150 ms ; aucun tooltip OS natif n'est autorisé.
- **E01-REQ-06 — Face-pop signature en tween natif :** WHEN déclenché sur le comp vivant, THEN le moteur joue la courbe .58s overshoot scale 1.075 puis settle (.982/1.012) en immediate-mode.
- **E01-REQ-07 — État pressé des contrôles dessinés :** WHEN un contrôle cliquable de l'app est pressé, THEN il affiche l'état scale .98 (~60 ms).

## Story Coverage Matrix

| Story | Chunky Vertical Slice | Requirements Covered | Binding Invariants | OKRs Moved |
| --- | --- | --- | --- | --- |
| **S1** story-idiomes-natifs (gate sensoriel) | Shell eframe frameless + quatre idiomes contractuels et face-pop sur un comp de démo, validés au gate sensoriel de Gilles | E01-REQ-01, E01-REQ-02, E01-REQ-03, E01-REQ-04, E01-REQ-05, E01-REQ-06, E01-REQ-07 | — (aucun INV lié à cet epic) | — (pas d'OKR en source) |

## Done when

- [x] La fenêtre s'ouvre sans chrome OS : titlebar app-drawn fonctionnelle (drag zone + boutons fenêtre peints et cliquables).
- [x] Scrollbars overlay 8 px sur rail transparent et tooltip custom ~150 ms opérationnels sur un contenu scrollable réel.
- [x] Le face-pop (.58s overshoot scale 1.075 + settle) tourne en tween immediate-mode sur un comp vivant, sans saccade visible.
- [x] Gilles valide la sensation sur build réel (gate P1 — passé, oui, voir Notes 2026-12-17) ; IF échec de sensation THEN décision repli slint est enregistrée avant toute vue (contrats UI moteur-indépendants).

## Boundaries

- Non-goal : aucune donnée projet lue, aucune vue métier — le shell ne parse rien.
- Non-goal : les vues natives du programme — elles héritent de ces idiomes via `after`.
- Touch point: choix egui vs slint au gate — la décision reste une réouverture ponctuelle du programme (Gilles + Winston).

## References

- [parent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-first-live-skill/initiative-first-live-skill.md, section Description]
- [ux-system — _bmad-output/prototypes/bmad-studio-native/handoff-winston-v2.md, contrats gelés idiomes natifs]
- [design tokens — _bmad-output/prototypes/bmad-studio/DESIGN.md (transplantation des tokens dans le style eframe)]

## Notes

- Decision: 2026-12-16 — périmètre P1 borné aux quatre idiomes + face-pop ; statut bar, rail, fullscreen/alt+Enter, welcome surface et focus ring clavier complet restent aux vues (exit P2). Approuvé Gilles.
- Decision: 2026-12-16 — clauses EARS tenues en français avec validation utilisateur ; `spec_lint.py` (advisory) signale l'absence du mot-clé « shall » sur les lignes REQ — écart volontaire assumé, réécriture anglaise seulement si un outil aval la demande.
- Decision: 2026-12-17 — GATE sensoriel P1 PASSÉ et épic fermé `done` : Gilles (chat Amélia) « Pour moi la story 1.1 est ok je pense qu'on peut la fermer ». Story 1.1 portée `done` sur cette décision ; open question sensation face-pop résolue sans bascule slint (verdict « l'animation est parfaite » sur build réel + aval global du gate). Rétrospective d'épic non jouée : épic mono-story déjà trié slice par slice avec preuves visuelles consignées au plan — décision de Gilles, rejouable à la demande via `bmad-retrospective`. Détails et preuves : plan de la story 1.1 (Review Triage Log + evidence-slice-req02..07).