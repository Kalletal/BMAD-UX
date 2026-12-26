---
tracker_id: ""
type: initiative
title: "Plusieurs agents tournent réellement en parallèle, dots honnêtes"
parent: program-bmastudio-cockpit
covers: ["INIT-06"]
okrs: []
sources:
  - _bmad-output/program-bmastudio-cockpit/program-bmastudio-cockpit.md
  - _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md   # P6, Annexe A orchestration, risque latence multi-agents
companions: []
after: [initiative-tool-loop-flows]
risk: medium   # déferrable (Decision: 2026-12-16) ; débit borné par l'inférence locale sérialisée — mesurer avant toute promesse
---

# Plusieurs agents tournent réellement en parallèle, dots honnêtes (P6)

## Description

N sessions concurrentes du gestionnaire (mêmes outils Annexe A, contextes séparés), vues parallèles dans la table ronde avec ellipse auto-extensible jusqu'à 12 sièges, annulation groupée ; mesure du débit réel Qwen4 sur le serving LM Studio (batching/VRAM) avant tout engagement de latence.

## Outcome

Deux agents au moins tournent en concurrence avec des dots pulsants indépendants et une annulation globale qui fonctionne — chaque dot reste une preuve, jamais un faux vert (INV-2).

## References

- [solution-design — section Rollout and risks, P6 + risque « Latence multi-agents » ; Annexe A (orchestration)]

## Notes

- Decision: 2026-12-16 — initiative marquée déferrable : dernière du programme, reprise seulement après mesure de débit.
- Open question: débit réel multi-agents avec Qwen4 sur le serving LM Studio du PC fixe (Winston, début P6).- Decision: 2026-12-26 — **Évaluation P6 sous mandat global Gilles : DÉFERRÉE (statu quo gelé 2026-12-16
  confirmé)**. Raisons : (1) décision produit antérieure gelée « déferrable », initiative vide par
  design (« si reprise ») — découper un epic P6 maintenant inventerait du scope hors contrat gelé ;
  (2) le gate « mesurer le débit avant toute promesse de latence » exige une capacité serving dédiée :
  la mesure mono-session disponible (ledger E13 S3 : ~161-179 tok/s sur qwen4-35b-a3b résident via
  tailscale, endpoint partagé) ne permet PAS une mesure honnête de concurrence N sans charger un
  serving partagé ; (3) rien dans les outcomes P1-P5 ne dépend de P6 (sessions séquentielles +
  annulation fonctionnelles, dots honnêtes). Déclencheurs de reprise : décision explicite de Gilles
  OU capacité serving dédiée fournie OU demande utilisateur de table ronde parallèle. Data point
  consigné ici pour la future mesure. Programme : case INIT-06 laissée décochée (« si reprise »).
