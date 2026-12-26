---
title: "AD-25 — Idiomme des démos hitl : l'agent mène via computer-use-linux sur instance dédiée, Gilles observe et tranche"
template: decision-record
version: 1.0.0
category: decisions
description: "Idiomme formalisé en E12 S3 et consigné par la rétro : les stories de preuve hitl disaient « Gilles mène la démo » — en pratique l'agent la mène sur une instance dédiée, Gilles lit l'evidence et tranche. Troisième occurrence (E09 S3, E11 S3, E12 S3)."
not_for: "La recette technique d'input computer-use-linux (AGENTS.md) ; la validation humaine, qui reste exigée — l'agent mène, Gilles confirme."
status: final   # [RECORDED] — idiomme observé E09/E11/E12, formalisé au mandat E12 S3 (plan approuvé Gilles, commit 503678a) ; consigné a posteriori par la rétro E12, reprise validée par délégation Gilles 2026-12-26
created: "2026-12-26"
updated: "2026-12-26"
sources:
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-gated-externals/tickets/epic-mcp-stdio/tickets/story-preuve-hitl-serveur-stdio-reel-defaut-survit-au-redemarrage-plan.md   # mandat frozen (note du reliquat « Gilles mène la démo »)
  - _bmad-output/evidence-e12-s3-seuil-outils/README.md   # déroulé P0→P6, recette input, manifeste sha256
  - AGENTS.md   # recette input MCP computer-use-linux (complément technique, stampée 2026-12-26)
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-gated-externals/tickets/epic-mcp-stdio/epic-mcp-stdio-retrospective.md   # rétro E12 — ADR-4
---

# AD-25 — Idiomme des démos hitl : l'agent mène, Gilles observe et tranche

## Contexte

Les stories de preuve `hitl: true` nomment « Gilles mène la démo » ; en pratique c'est un reliquat
qu'il n'a jamais menée ni validé lui-même (note du plan S3). Troisième occurrence consignée :
E09 S3, E11 S3, E12 S3 — chaque plan a dû re-trancher le même point.

## Décision

**L'agent mène la démo via computer-use-linux sur une instance dédiée** (config isolée, md5 vérifié
avant/après), avec captures datées et ledgers verbatim comme preuve ; **Gilles lit l'evidence et
tranche les points ouverts** (interprétation produit, ratifications). Chaque plan d'épopée continue
de geler son propre mandat — ce record nomme l'idiome par défaut et son pourquoi, pour ne pas le
re-décider à chaque épopée. E12 S3 : mandat gelé au plan approuvé (commit `503678a`), recette input
définitive stampée à AGENTS.md (2026-12-26).

## Pourquoi

- **Surprenant** : le wording des stories contredit la pratique — la contradiction est résolue ici.
- **Trade-off réel** : session agent de 1-2 h (coût) vs disponibilité humaine (rare). La preuve hitl
  reste recevable car l'evidence est verbatim + re-vérifiable (manifeste sha256, revue step-04
  « rien de fabriqué »).

## Ce que ça gouverne

Toute story `hitl: true` future ; la recette input MCP computer-use-linux d'AGENTS.md en est le
complément technique. La validation humaine reste exigée : l'agent mène, Gilles confirme.