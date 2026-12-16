---
tracker_id: ""
type: initiative
title: "Gilles parle à son modèle local en streaming dans la fenêtre"
parent: program-bmastudio-cockpit
covers: ["INIT-03"]
okrs: []
sources:
  - _bmad-output/program-bmastudio-cockpit/program-bmastudio-cockpit.md
  - _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md   # P3, crate bmad-engine, contrôle capacité, flux exécution agent
companions: []
after: [initiative-first-live-skill]
risk: high   # poste d'effort n°1 ; périmètre grossi par D-1 (harness intégré) ; fiabilité tool-calling des modèles locaux incertaine
---

# Gilles parle à son modèle local en streaming dans la fenêtre (P3)

## Description

`bmad-engine` v1 sans outils : client OpenAI-compatible en streaming (reqwest + SSE), assemblage de contexte sous budget tokens mesuré par tier, annulation disponible à tout moment depuis l'UI ; gate d'évaluation capacité passé sur Qwen4/LM Studio (conformité outil + résumé long-contexte ≥ 32k utiles) avant configuration du modèle — jamais de configuration silencieusement inapte.

## Outcome

Une conversation fluide a lieu dans la fenêtre contre le LM Studio du PC fixe, annulable à tout moment ; « session en cours » = session moteur vivante (définition déterministe pour INV-2).

## References

- [solution-design — _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md, section Proposed solution (bmad-engine) / Intégration (flux exécution) / P3]
- [config modèles — _bmad/scripts/config_utils.py (tiers `[core.models]` quick/standard/deep/router)]

## Notes

- Open question: budgets de contexte chiffrés après premières sessions réelles sur LM Studio (Winston, fin P3).
- Open question: clé API serveur d'inférence — trousseau OS vs fichier config selon plateforme retenue en P1 (Winston, fin P1).