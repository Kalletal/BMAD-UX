---
id: 7
type: bug
title: "Barre de statut figée pendant la démo pilote — la fraîcheur « données du … » ne suit pas le watcher"
parent: none
covers: []
invariants: []
context:
  - bmad-ui/src/main.rs
  - _bmad-output/evidence-e08-s5-pilote/README.md
after: []
assignee: ""
refined: true
hitl: false
risk: low
severity: P3
---

# Barre de statut figée pendant la démo pilote — la fraîcheur « données du … » ne suit pas le watcher

## Description

Pendant la démo pilote E08 S5 (2026-12-23), la barre de statut est restée figée sur « Watcher actif — données du 14:29:58 » — pixel-identique sur toutes les captures `00`→`23` (strip bas comparé par hash puis pixels) — alors que le watcher journalisait v2…v11 (recompute complets, log app) et que le compteur au pied du panneau Documents bougeait. Le watch fonctionnait (vN+1 prouvé) ; l'affichage de fraîcheur de la barre ne suivait pas. Finding S5-F9 (observation app), consigné à la démo comme écart visuel daté.

## Reproduction

1. Lancer l'app contre un modèle réel, mener un tour qui produit des artefacts (`_bmad-output/`).
2. Observer la barre de statut à travers les snapshots : l'horodatage « données du HH:MM:SS » reste figé alors que le compteur Documents (et le log watcher) avance.
3. Preuve : finding S5-F9 du `_bmad-output/evidence-e08-s5-pilote/README.md` (captures 00→23, comparaison hash + pixels du strip bas). Barre de statut : `bmad-ui/src/main.rs` ~L1937 (`StatutBarre::Actif => "Watcher actif — données du {heure}"`).

## Cause Hypothesis

L'horodatage de la barre n'est pas rafraîchi sur les recompute du watcher (vN+1) — soit la valeur `{heure}` est calculée une fois et non relue à chaque frame/snapshot, soit la barre n'observe pas les changements de snapshot. Aucune prescription de correctif ici.

## Acceptance Criteria

- **BUG-01 — Fraîcheur qui suit :** WHEN le watcher journalise un nouveau snapshot (vN+1), THEN l'horodatage de la barre de statut shall refléter le dernier recompute.
- **BUG-02 — Non-régression watch :** WHEN la barre est rafraîchie, THEN le comportement Documents vN+1 et le compteur shall rester inchangés (déjà prouvés en S5).
- **BUG-03 — Preuve :** l'implémenteur shall consigner une capture avant/après (ou un test) montrant l'horodatage avancer sur deux snapshots.

## References

- parent — none (standalone ; finding S5-F9 de la démo pilote E08 S5)
- evidence — _bmad-output/evidence-e08-s5-pilote/README.md, finding S5-F9 (2026-12-23)
- precedent — E08 Done when 4 (« barre de statut qui répond ») — écart consigné conformément à AGENTS.md

## Notes

- Assumption : severity P3 — affichage seulement, le watch est prouvé fonctionnel (vN+1, compteur meut) ; aucun impact sur les données ni les garde-fous. Entrée backlog créée sur feu vert Gilles 2026-12-23 (fermeture E08).
## Triage sweep 2026-12-26 (mandat global Gilles — best-effort, sous clôture programme)

- Disposition : **defer → note démo** (observé pendant la démo pilote E12 S3, pas pendant les runs E13 : barre « Watcher actif — données du … » fraîche sur les captures E13 S2/S3). Re-vérifier sur build courant avant de trier correctif/accept ; si la fraîcheur suit le watcher en E13, fermer comme résolu par le temps.
