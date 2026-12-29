---
tracker_id: ""
id: 1
type: story
title: "Le gate prouve la vision"
parent: "epic-multimodal-images"
covers: ["REQ-04"]
okrs: []
invariants: ["INV-1", "INV-2"]
context: ["bmad-engine/src/gate.rs", "bmad-ui/src/reglages.rs"]
after: []
refined: true
hitl: false
risk: high
---

# Le gate prouve la vision

## Description

Le gate capacité prouve la vision du modèle par un probe image à sujet connu ; le verdict
porte `vision: bool` et l'UI n'offre l'insertion d'image qu'avec une preuve. Un modèle qui
déclare `image: true` sans passer le probe reste texte seul (INV-2).

## Requirements

- **REQ-04 — Pas de vision prouvée, pas d'image :** IF le verdict du gate ne porte pas `vision: true`, THEN l'UI shall désactiver l'insertion d'image.
- **Probe vision :** WHEN un modèle est évalué, le gate shall envoyer une image à sujet connu et vérifier la réponse par needle.
- **Verdict vision :** WHEN l'évaluation se termine, le verdict shall enregistrer `vision: true` ou `vision: false` aux côtés du verdict de conformité.
- **Métadonnées non décisives :** IF le modèle déclare `image: true` mais échoue au probe, THEN le verdict shall rester `vision: false`.

## Invariants & Boundaries

- Binding invariants: `INV-1` (un seul writer), `INV-2` (jamais de faux vert).
- Must not change: les probes texte/outils existants et les exit codes du binaire `gate-capacite`.

## Verification

- Un modèle prouvé vision passe le probe ; un modèle non vision échoue et le verdict le dit.
- Le composer désactive l'insertion sans preuve, ligne muted E06 sur tentative.

## Notes

- Clôturée 2026-12-29 (validation Gilles).