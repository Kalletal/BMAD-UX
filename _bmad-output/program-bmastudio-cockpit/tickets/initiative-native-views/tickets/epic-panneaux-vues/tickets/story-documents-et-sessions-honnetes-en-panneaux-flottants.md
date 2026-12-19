---
id: 2
type: story
title: "Documents et Sessions honnêtes en panneaux flottants"
parent: epic-panneaux-vues
covers: [E04-REQ-03, E04-REQ-04]
invariants: [INV-2]
context: [_bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md, _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md]
after: [1]
refined: true
hitl: false
risk: low
---

# Documents et Sessions honnêtes en panneaux flottants

## Description

Les deux dernières vues du décompte P2, sur la mécanique de panneaux posée par S1 : Documents liste `_bmad-output/` lu directement du disque — un fichier cliquable au minimum s'ouvre (la preview markdown reste P4) — et Sessions affiche « — » / offline avec le vocabulaire des dots de la plomberie E03, faute de moteur (`bmad-engine` coquille). Aucune mécanique nouvelle : c'est l'extension honnête du contrat aux deux surfaces restantes.

## Requirements

- **E04-REQ-03 — Documents en direct du disque :** WHEN la vue Documents s'affiche, THEN elle liste `_bmad-output/` lu directement du disque ; au minimum un fichier est cliquable pour l'ouvrir (preview markdown = P4).
- **E04-REQ-04 — Sessions honnêtement offline :** WHEN la vue Sessions s'affiche sans moteur (`bmad-engine` coquille), THEN elle montre « — » / offline avec le vocabulaire des dots de la plomberie E03 — aucun état inventé (INV-2).

## Invariants & Boundaries

- Binding invariants : `INV-2` — jamais de faux vert ; Sessions sans preuve de moteur reste « — ».
- Must not change : preview markdown et palette sur données réelles = P4 ; édition de tickets hors périmètre ; vues posées en lecture seule, aucune écriture dans le disque depuis l'app.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| [E04-REQ-03] | Ouverture de la vue Documents sur build réel (repo avec `_bmad-output/` peuplé) ; clic sur un fichier | Arborescence/liste fidèle au disque en direct ; le fichier cliqué s'ouvre (ouverture simple, pas de preview markdown) | Démo build réel + captures (AGENTS.md) |
| [E04-REQ-03] | Ajout d'un dossier/fichier sous `_bmad-output/` sur disque entre deux snapshots | La vue reflète le changement au snapshot vN suivant, sans redémarrer l'app | Démo build réel : edit→écran |
| [E04-REQ-04] | Ouverture de la vue Sessions moteur absent (`bmad-engine` coquille) | « — » / offline affiché avec les dots E03 ; aucun chiffre, aucune activité inventée (INV-2) | Démo build réel + capture (AGENTS.md), revue contre `bmad-engine` coquille |

Verify: les deux vues s'ouvrent et se referment en panneaux au-dessus du catalogue permanent (Esc), Documents suit le disque en direct avec ouverture de fichier, Sessions reste honnêtement vide — captures par vue consignées dans le plan (`AGENTS.md`).

## References

- parent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-native-views/tickets/epic-panneaux-vues/epic-panneaux-vues.md, section Requirements
- ux-system — _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md, section Information Architecture (Documents + Sessions au contrat v2)
- solution-design — _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md, sections Rollout P2 + Intégration (flux lecture live)

## Notes

- Decision: 2026-12-19 — raffinée au complet dans la session PO ; découpe S1/S2 approuvé Gilles. after = [1] : panneau, pile Esc et lane bmad-core hérités de S1.