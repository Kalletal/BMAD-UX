---
id: 14
type: bug
title: "Panneau « nouvelle conversation » singleton : choisir un autre agent au roster rouvre le panneau ouvert sans échanger l'agent"
parent: none
covers: []
invariants: []
context:
  - bmad-ui/src/main.rs
  - _bmad-output/evidence-e11-s3-survie-compactage/README.md
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-compactage-contexte/tickets/story-preuve-hitl-une-session-longue-survit-au-compactage-sur-le-l-plan.md
after: []
assignee: ""
refined: true
hitl: false
risk: low
severity: P3
---

# Panneau « nouvelle conversation » singleton : choisir un autre agent au roster rouvre le panneau ouvert sans échanger l'agent

**Constat** (finding E11-S3-F1, démo hitl 2026-12-25) : tant qu'un panneau de chat existe (`chat` = Some), choisir un autre agent dans le sélecteur roster rouvre le panneau existant sans échanger l'agent. Observé en live : Sofia surlignée dans le roster → le panneau Mary demandé est un panneau Sofia existant, deux voies rendues.

**Localisation** : `bmad-ui/src/main.rs` ~L1256-1275 — garde `if chat.is_none()` ; aucune remise à `None` de `chat` lors du changement d'agent demandé au roster.

**Contournement** : instance dédiée neuve (voie utilisée par la démo). À confirmer si fermer le panneau ouvert puis choisir l'agent échange bien l'agent — sinon pas de contournement intra-instance.

**Sévérité P3** (décision Sofia 2026-12-25) : finding mineur hors acceptance criteria, panneau d'origine intact et utilisable ; comparable aux F-DEMO P3 (racine vide, SIGTERM).

**Preuve** : capture `_bmad-output/evidence-e11-s3-survie-compactage/finding-r1-mary-singleton.png` ; finding E11-S3-F1 au plan de la story E11 S3 (`story-preuve-hitl-une-session-longue-survit-au-compactage-sur-le-l-plan.md`).