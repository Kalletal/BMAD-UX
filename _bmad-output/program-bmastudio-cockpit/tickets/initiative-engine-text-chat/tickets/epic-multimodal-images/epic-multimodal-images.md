---
tracker_id: ""
type: epic
title: "Le modèle voit les images jointes au fil"
parent: "initiative-engine-text-chat"
covers: []
okrs: []
invariants: [INV-1, INV-2, INV-4]
sources:
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/arch-epic-chat-moteur-texte/arch-epic-chat-moteur-texte.md
companions:
  - _bmad-output/program-bmastudio-cockpit/deferred-work.md
after: []
refined: false
risk: high
---

# Le modèle voit les images jointes au fil

## Description

L'utilisateur joint une image à un message ; le modèle vision la reçoit et y répond. Le gate
capacité prouve la vision avant de l'autoriser, et le ledger v2 stocke l'image par référence
sous `_bmad-output/chat/`, jamais inline. Images seules — la vidéo est hors périmètre
(AD-8 : images d'abord). Réouverture de l'AD-8, différée au-delà de P3 : un modèle vision est
désormais servi côté LM Studio (`muse-glimmer-1.5`, `image: true`, vérifié 2026-12-29).

## Outcome

Un agent reçoit une image jointe par Gilles et y répond en contexte, sur un modèle dont la
vision a été prouvée par le gate — jamais sur un modèle déclaré vision sans preuve.

## OKRs

Aucun OKR déclaré à ce stade — à fixer au raffinement, après l'`arch-epic`.

## Invariants

- **INV-1 — Un seul writer :** le moteur `bmad-engine` shall toujours être le seul écrivain du ledger.
- **INV-2 — Jamais de faux vert :** IF le modèle n'a pas prouvé la vision au gate, THEN l'UI shall refuser d'envoyer une image à ce modèle.
- **INV-4 — Suppression confinée :** la suppression d'une conversation shall rester confinée au ledger courant.

## Boundaries

- Réutilise le client OpenAI-compatible de l'epic 1 (`epic-chat-streaming-fenetre`) et le gate
  capacité de l'epic 2 (`epic-gate-capacite-modele`) — aucun nouveau client.
- Touch points : `bmad-core/src/wire.rs` (parts), `bmad-engine/src/gate.rs` (probe vision),
  composer de `bmad-ui` (surface Sally, à dessiner après l'`arch-epic`).
- Hors périmètre : vidéo, génération d'images, collage d'image sans preuve de vision.

## Done when

Une image jointe reçoit une réponse vision du modèle prouvé par le gate, et la conversation
reste relisible depuis le ledger v2 (image par référence, jamais inline).

## Notes

- Decision: 2026-12-29 — epic ouvert par Gilles ; images seules, vidéo hors périmètre ; modèle
  vision servi vérifié (muse-glimmer-1.5, `image: true`).
- Open question: taille/format acceptés pour les images (limites, encodage data-URL vs référence) — Winston tranche à l'`arch-epic`.
- Open question: surface composer (chips, vignettes) — Sally, après l'`arch-epic`.
- Waits on: `arch-epic` de Winston, puis surface de Sally, avant le découpage en stories.