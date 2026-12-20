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

Les deux dernières vues du décompte P2, sur la mécanique de panneaux posée par S1 : Documents rend `_bmad-output/` lu directement du disque en **drill-down paginé** (même glissement latéral que la vue Sprint validée, comp `documents-panel-drilldown.html` validé Gilles 2026-12-20) avec au clic fichier un **aperçu en place** en texte brut (la preview markdown reste P4 ; l'édition est hors périmètre), et Sessions affiche « — » / offline avec le vocabulaire des dots de la plomberie E03, faute de moteur (`bmad-engine` coquille). La mécanique de glissement n'est pas nouvelle : c'est celle du comp Sprint validé, étendue aux deux surfaces restantes.

## Requirements

- **E04-REQ-03 — Documents en direct du disque :** WHEN la vue Documents s'affiche, THEN elle rend `_bmad-output/` lu directement du disque en drill-down paginé (répertoires → fichiers, glissement latéral, fil d'ariane pour remonter), et au clic sur un fichier glisse vers un aperçu en place du fichier (texte brut — preview markdown = P4, édition hors périmètre).
- **E04-REQ-04 — Sessions honnêtement offline :** WHEN la vue Sessions s'affiche sans moteur (`bmad-engine` coquille), THEN elle montre « — » / offline avec le vocabulaire des dots de la plomberie E03 — aucun état inventé (INV-2).

## Invariants & Boundaries

- Binding invariants : `INV-2` — jamais de faux vert ; Sessions sans preuve de moteur reste « — ».
- Must not change : preview markdown et palette sur données réelles = P4 ; édition de tickets hors périmètre ; vues posées en lecture seule, aucune écriture dans le disque depuis l'app.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| [E04-REQ-03] | Ouverture de la vue Documents sur build réel (repo avec `_bmad-output/` peuplé) ; clic sur un répertoire puis sur un fichier | Drill-down fidèle au disque en direct, glissement latéral entre pages comme le Sprint validé ; clic fichier → page d'aperçu du texte brut + retour par le fil d'ariane (pas de preview markdown, pas d'app externe) | Démo build réel + captures (AGENTS.md) ; comparaison au comp `documents-panel-drilldown.html` |
| [E04-REQ-03] | Ajout d'un dossier/fichier sous `_bmad-output/` sur disque entre deux snapshots | La vue reflète le changement au snapshot vN suivant, sans redémarrer l'app | Démo build réel : edit→écran |
| [E04-REQ-04] | Ouverture de la vue Sessions moteur absent (`bmad-engine` coquille) | « — » / offline affiché avec les dots E03 ; aucun chiffre, aucune activité inventée (INV-2) | Démo build réel + capture (AGENTS.md), revue contre `bmad-engine` coquille |

Verify: les deux vues s'ouvrent et se referment en panneaux au-dessus du catalogue permanent (Esc), Documents drill-down suit le disque en direct avec aperçu de fichier en place, Sessions reste honnêtement vide — captures par vue consignées dans le plan (`AGENTS.md`).

## References

- parent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-native-views/tickets/epic-panneaux-vues/epic-panneaux-vues.md, section Requirements
- ux-system — _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md, section Information Architecture (Documents + Sessions au contrat v2)
- solution-design — _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md, sections Rollout P2 + Intégration (flux lecture live)

## Notes

- Decision: 2026-12-19 — raffinée au complet dans la session PO ; découpe S1/S2 approuvé Gilles. after = [1] : panneau, pile Esc et lane bmad-core hérités de S1.
- Decision: 2026-12-20 — E04-REQ-03 retayé (ID conservé) : build `5aa39c5` livré avec liste plate + ouverture externe (contrat P2 initial), puis Gilles a demandé le drill-down glissant ; comp Sally validé à l'œil + geste fichier tranché = **« aperçu en place »** (texte brut). Le panneau Documents sera rebâti au comp validé dans un nouveau slice de cette story ; Sessions (E04-REQ-04) reste inchangé et déjà conforme.