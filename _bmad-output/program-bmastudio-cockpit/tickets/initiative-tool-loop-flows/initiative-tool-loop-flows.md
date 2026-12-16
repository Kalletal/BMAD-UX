---
tracker_id: ""
type: initiative
title: "Un skill BMad exécute ses scripts et écrit ses artefacts vus live"
parent: program-bmastudio-cockpit
covers: ["INIT-04"]
okrs: []
sources:
  - _bmad-output/program-bmastudio-cockpit/program-bmastudio-cockpit.md
  - _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md   # P4, Annexe A cœur (whitelist), gestionnaire multi-sessions, posture sécurité
companions: []
after: [initiative-engine-text-chat, initiative-native-views]
risk: high   # exécution réelle = seule surface à risque ; garde-fous durs non négociables
---

# Un skill BMad exécute ses scripts et écrit ses artefacts vus live (P4)

## Description

Boucle tool-calling bornée sur la whitelist fixe Annexe A cœur (`read_file`/`glob`, `write_artifact` sous `_bmad-output/**`, `run_script` = `uv run _bmad/scripts/*.py` validés par schéma, `update_state`) — jamais d'outil shell générique, écriture confinée à la racine projet ; gestionnaire de sessions concurrentes avec annulation (dots et badge Sessions lisent cet état) ; preview markdown cliquable depuis chat/Documents ; palette Ctrl+K opérationnelle sur skills/agents réels. Un flux BMAD complet s'exécute de bout en bout et le watch recompute le snapshot vN+1.

## Outcome

Un vrai skill produit ses artefacts dans `_bmad-output/` pendant que Gilles regarde la barre d'état et les vues se mettre à jour — la sortie destructrice passe toujours un bouton explicite, l'exécution reste derrière INV-1.

## References

- [contract — _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md, Annexe A (cœur P4) + Operational and security posture]
- [solution-design — section Rollout and risks, P4]

## Notes

- Assumption: budgets par tier et seuils mesurés en réelles sessions avant durcissement.