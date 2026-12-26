---
id: 11
type: bug
title: "SIGTERM sur handles idles : aucune ligne session_end au ledger — la trace de clôture manque"
parent: none
covers: []
invariants: ["INV-3"]
context:
  - bmad-engine/src/lib.rs
  - _bmad-output/evidence-e09-s3-demo-concurrence/README.md
after: []
assignee: ""
refined: true
hitl: false
risk: low
severity: P3
---

# SIGTERM sur handles idles : aucune ligne session_end au ledger — la trace de clôture manque

## Description

Observation F-DEMO-12 de la démo concurrence E09 S3 (clôture 2026-12-24 00:25) : l'arrêt de
l'instance dédiée (SIGTERM propre) avec les handles A et B ouverts mais idles n'a écrit aucune
ligne `session_end` au ledger — la trace `session_end raison app_exit` existante porte un ts de
l'instance précédente (17:30:45). Le « relâchement propre » du contrat n'est pas forcément couvert
par SIGTERM : à confirmer par lecture code (chemin shutdown `bmad-engine/src/lib.rs`). Observation
consignée comme écart, pas comme déviation actée.

## Reproduction

1. Lancer l'app, ouvrir deux sessions (handles ouverts), les laisser idles.
2. SIGTERM sur le processus (clôture propre).
3. Relecture ledgers `_bmad-output/chat/` : aucune ligne `session_end` pour les tours/handles
   courants ; preuve : README finding F-DEMO-12 + `relecture-ledgers.txt`.

## Ce qui trancherait

Lecture du chemin shutdown : si SIGTERM/app_exit n'écrit pas `session_end` par conception, le
contrat doit le nommer (ou écrire la ligne avec raison `app_exit`/`sigterm`) ; test discriminant
shutdown avec handle idle ouvert.
## Triage sweep 2026-12-26 (mandat global Gilles — best-effort, sous clôture programme)

- Disposition : **defer → famille E12 rétro AI-2** (traces de clôture). Même theme que ADV-3/AI-2 E12 (SIGTERM borné, marques pid, session_end) : lot « propreté traces moteur » à grouper ; INV-3 sur-promet en cas de drop — candidat test de trace.
