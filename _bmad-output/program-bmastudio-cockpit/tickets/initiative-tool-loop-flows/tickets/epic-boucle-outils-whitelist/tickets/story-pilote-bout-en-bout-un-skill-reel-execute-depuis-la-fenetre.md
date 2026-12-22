---
id: 5
type: story
title: "Pilote bout en bout : un skill réel exécute depuis la fenêtre, le watch prouve vN+1"
parent: epic-boucle-outils-whitelist
covers: [E08-REQ-27]
invariants: [INV-1, INV-2, INV-3]
context: [AGENTS.md, _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/EXPERIENCE.md]
after: [3, 4]
refined: true
hitl: true
risk: medium
---

# Pilote bout en bout : un skill réel exécute depuis la fenêtre, le watch prouve vN+1

## Description

Gilles lance un skill BMad pilote depuis la fenêtre : le modèle appelle des outils, le moteur les exécute dans la whitelist, les artefacts atterrissent dans `_bmad-output/` vus live par le watch — Done when INIT-04 du programme, prouvé sur la boucle (S3) et l'approbation (S4) livrées. Geste humain (hitl) : Gilles lance le skill depuis la fenêtre puis mène la revue visuelle AGENTS.md — captures d'écran en preuve.

## Requirements

- **E08-REQ-27 — Pilote depuis la fenêtre :** WHEN Gilles lance un skill BMad pilote depuis la fenêtre, THEN le moteur shall exécuter ses scripts dans la whitelist.
- **E08-REQ-27 — Artefacts vus live :** WHEN le skill pilote écrit ses artefacts, THEN le watch shall afficher le snapshot vN+1 dans Documents — barre de statut qui répond.
- **E08-REQ-27 — Preuve bout en bout :** WHEN la démo pilote est menée, THEN Gilles shall consigner la revue visuelle AGENTS.md avec captures dans le plan du ticket.
- **INV-1 — Zéro token au repos :** IF aucune action explicite n'a été faite, THEN le moteur shall n'émettre aucun appel modèle ni aucun appel d'outil.
- **INV-2 — Preuve réelle :** la preuve affichée shall être session vivante, fichier sur disque ou snapshot vN — sinon « —/offline ».
- **INV-3 — Artefacts sur disque :** les artefacts du pilote shall atterrir directement dans `_bmad-output/` sur disque — aucun store interne.

## Invariants & Boundaries

- Binding invariants : `INV-1` — Zéro token ; `INV-2` — Jamais de faux vert ; `INV-3` — Le filesystem est la base de données.
- Must not change : contrat watch existant (snapshots vN strictement croissants) ; barre de statut 26 px et pile Esc gelés ; chat muet sur les outils (V6 [ADOPTED]) — la preuve reste le watch.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| [E08-REQ-27] | Skill pilote lancé depuis la fenêtre (build réel) | Scripts exécutés, artefacts écrits dans `_bmad-output/`, Documents vN+1 + fraîcheur barre de statut | Démo build réel + captures datées (AGENTS.md) |
| [E08-REQ-27] | Appel hors whitelist tenté en pilote | Refus typé au ledger, jamais exécuté | Relecture ledger (`cat` + jq) |
| [E08-REQ-27] | argv des scripts au ledger | Texte joiné citable — aucune commande concaténée depuis le modèle ou l'UI | Relecture ledger |
| [INV-1] | Boot et navigation avant tout geste | Aucun appel modèle, aucun fichier ledger nouveau | Inspection ledger + logs |
| [V6] | Activité d'outils pendant le pilote | Chat muet ; preuve = dot Sessions pulsé + fraîcheur + Documents vN+1 | Revue visuelle AGENTS.md |

Verify: Gilles mène le pilote depuis la fenêtre — captures avant/pendant/après dans le plan du ticket ; tout écart visuel consigné comme finding daté et localisé, jamais omis en silence.

## References

- parent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-boucle-outils-whitelist/epic-boucle-outils-whitelist.md, section Requirements (E08-REQ-27) + Done when
- contract — _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md (section Rollout and risks, P4 — critère de sortie : skill exécute scripts + artefacts vus live par le watch)
- design — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/EXPERIENCE.md#activite-des-outils--arbitrage-watch-seul (V6 [ADOPTED] — la preuve watch : dot + fraîcheur + Documents vN+1)
- repo rule — AGENTS.md, section « Revue visuelle obligatoire pour les projets graphiques » (règle du dépôt 2026-12-17 — captures en preuve, écarts consignés)

## Notes

- Assumption: le skill pilote exact est choisi par Gilles au moment de la démo (geste hitl) — la story contracte le comportement, pas un nom de skill ; portée au memlog de l'épopée, à confirmer avant la démo.