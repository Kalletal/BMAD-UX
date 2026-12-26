---
id: 2
type: story
title: "La signature face-pop ouvre toutes les fenêtres de l'application"
parent: epic-accueil-dashboard
covers: [E14-REQ-04]
invariants: []
context: [_bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md, _bmad-output/prototypes/bmad-studio/DESIGN.md]
after: [1]
refined: true
hitl: false
risk: medium
---

# La signature face-pop ouvre toutes les fenêtres de l'application

## Description

Clarification de Gilles le 2026-12-28 : « Le face-pop est à mettre en place à l'ouverture de toutes
les fenêtres de l'application, c'est pour ça qu'on l'a mis en place, pas juste pour faire joli. »
La signature du gate sensoriel E01-REQ-06 — ouverture .58 s avec overshoot scale 1.075 @52 %,
settle .982@72 % puis 1.012@88 %, fade alpha ; fermeture reverse 200 ms sans élasticité (tokens
DESIGN.md `motion.face-pop-open` / `face-pop-close`) — devient l'idiome d'ouverture de CHAQUE
fenêtre/panneau flottant : chat, Réglages, Documents, Sessions, Sprint, palette, aperçu, panneau
projet. La mécanique de pose existe déjà (tracks dwPop + `fp_open_pose` échantillonnées par frame) ;
elle est factorisée en un helper partagé et appliquée au dispatch des couches.

## Requirements

- **E14-REQ-04 — Signature à chaque ouverture de fenêtre :** WHEN une fenêtre/panneau flottant
  s'ouvre (chat, Réglages, Documents, Sessions, Sprint, palette, aperçu, panneau projet), THEN sa
  peinture suit la pose dwPop complète (.58 s overshoot + settle + fade) ; THEN sa fermeture reverse
  en 200 ms sans élasticité ; THEN les mouvements hors ouverture (rail D1 .3 s, tooltips ~150 ms,
  tweens 120–180 ms) restent conformes au contrat « 120–180 ms hors signature ».

## Invariants & Boundaries

- Jamais de re-layout/re-rastérisation pendant le tween (leçon V2b slice 6 : la galley est
  rasterisée une fois à taille constante puis transformée sommet par sommet — même discipline que
  l'overlay démo d'origine).
- Le hit-test pendant l'ouverture reste celui de la géométrie finale (pas de clic avalé par la pose
  animée) — la couche est interactive dès l'ouverture, comme avant.

## Acceptance

- Build réel : capture mi-overshoot + capture settle par fenêtre ouverte (revue visuelle AGENTS.md,
  captures consignées `_bmad-output/`) ; fermeture reverse observée ; build vert 0 warning.

## References

- [ux-system — _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md, section Motion]
- [tokens — _bmad-output/prototypes/bmad-studio/DESIGN.md, motion.face-pop-open/close]
- [code — bmad-ui/src/main.rs : tracks FP_KEYS_*, fp_open_pose, fermeture reverse (ex-overlay démo)]
