---
id: 9
type: bug
title: "Le gate budget ne protège pas contre le compte réel serveur : l'estimation sous-estime les contextes riches en tool_calls et le tour meurt en flux_budget en plein stream"
parent: none
covers: []
invariants: ["INV-3"]
context:
  - bmad-engine/src/lib.rs
  - _bmad-output/chat/20261223-172325-489d.jsonl
  - _bmad-output/chat/20261223-143341-838a.jsonl
after: []
assignee: ""
refined: true
hitl: false
risk: low
severity: P2
---

# Le gate budget ne protège pas contre le compte réel serveur : l'estimation sous-estime les contextes riches en tool_calls et le tour meurt en flux_budget en plein stream

## Description

Le gate budget (AD-6/AD-20, REQ-12 E08 : « le gate s'applique à CHAQUE appel interne ») assemble
le contexte sous `BUDGET_TOKENS` = 16 384 en **estimant** (`est_tokens` = (chars+2)/3,
`bmad-engine/src/lib.rs:765`). Pour un contexte riche en `tool_calls`/JSON (le cas central de P4),
cette estimation sous-estime d'environ ×2,5 le compte réel serveur : le délestage des messages
anciens (`assembler_tour`, lib.rs:799) ne se déclenche jamais, le POST part avec 25–36k tokens
réels, puis la vérification de flux tue le tour en plein stream — `turn_error.cause = flux_budget`
(idiom `CauseEchec::ErreurFlux`, préfixe `flux_` au ledger). La protection promise existe donc,
mais avec la mauvaise règle : l'arrêt arrive après consommation et texte déjà streamés, au lieu du
délestage à l'assemblage.

## Reproduction

1. Démo E09 S3 (2026-12-23) : deux sessions menées contre le LM Studio réel avec un skill BMAD
   (templates volumineux) — `_bmad-output/evidence-e09-s3-demo-concurrence/`.
2. Ledgers : `_bmad-output/chat/20261223-172325-489d.jsonl` — `turn_done usage.prompt = 36 370`
   pour `budget: 16384` (17:23:36), puis `turn_error cause flux_budget` (17:26:27) ;
   `_bmad-output/chat/20261223-143341-838a.jsonl` — `usage.prompt = 25 007` (14:33:55), puis
   `turn_error cause flux_budget` (17:24:57).
3. Ancres code : `est_tokens` lib.rs:765 ; `assembler_tour` lib.rs:787-807 (délestage sur estimation,
   arrêt typé si encore au-dessus) ; cause ledger `flux_budget` = idiom E08 S3 documenté
   (plan story-boucle-d-outils-bornee…, ligne 328).

## Ce qui trancherait

Une règle de budget fidèle au compte réel : estimation calibrée par tier (spike id 2, chiffrage
AD-6) ET/ou délestage rejoué sur le comptage serveur (`usage.prompt` renvoyé), pour que l'arrêt
typé `budget` se déclenche à l'assemblage plutôt qu'en plein stream. Décision de contrat à porter
par Winston (AD-6/AD-20) ; lié au spike de compactage automatique (id 10) — un compactage qui
résume plutôt que tuer rendrait l'écart moins violent, mais ne le remplace pas.

Promu le 2026-12-23 : le spike id 10 devient le contrat du nouvel epic
`epic-compactage-contexte` (E11, story S1 moteur) — l'écart estimation/compte serveur y sera tranché
par le contrat Winston ; ce bug reste debout jusqu'à la livraison de S1.
## Triage sweep 2026-12-26 (mandat global Gilles — best-effort, sous clôture programme)

- Disposition : **defer → spike/mesure** (P1 côté fiabilité). Le gate budget sous-estime les contextes riches en tool_calls → tour meurt en flux_budget en plein stream. Mesure live E13 S3 : tokens_est vs usage serveur divergent déjà visibles au ledger (ex. tour 6 : tokens_est 448 vs usage total 2515) — alimente le spike ; correctif = facteur de correction ou marge sur specs outils (AD-20/21 déjà en place, à recalibrer).
