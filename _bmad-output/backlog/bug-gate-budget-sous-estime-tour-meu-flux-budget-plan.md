---
title: "Le gate budget ne protège pas contre le compte réel serveur : l'estimation sous-estime les contextes riches en tool_calls et le tour meurt en flux_budget en plein stream"
ticket: 9
status: done
---

# Gate budget — triage 2026-12-28 : DÉJÀ CORRIGÉ (E11 S1, AD-21)

## Contexte

Finding E09 S3 (2026-12-23, `_bmad-output/evidence-e09-s3-demo-concurrence/`, ledgers
`20261223-172325-489d.jsonl` / `20261223-143341-838a.jsonl`) : l'estimation `est_tokens`
sous-estime ×2,5 le compte réel serveur sur les contextes riches en `tool_calls` ; le
délestage à l'assemblage ne se déclenche jamais, le POST part au-delà du budget et le tour meurt
en `flux_budget` en plein stream — protection promise avec la mauvaise règle.

## Correctif existant

**Commit `d4ab74a`** (E11 S1, « le tour compacte au-delà du budget calibré au lieu de mourir en
flux_budget », AD-21) : mesure corrigée (`est` × facteur de sécurité auto-calibré sur
`usage.prompt` ∈ [1;4]) au gate ET au trigger ; compactage HYBRIDE à progression garantie à
chaque appel interne au-delà du seuil (93,75 %) ; ligne typée `compactage` au ledger, ledger
jamais réécrit (INV-3) ; zéro appel hors tour lancé (INV-1). Le code cite explicitement le
bug : `bmad-engine/src/lib.rs:72` — « AD-21 — facteur de sécurité initial appliqué à
`est_tokens` (bug id 9 : les contextes riches… ». Épic E11 clos avec l'approbation de Gilles
(« oui, je valide »).

## Disposition

Clos **done** le 2026-12-28 (sync board du lot « tous les bugs du backlog ») — le correctif a
livré avec E11 S1 avant que le board ne soit resynchronisé ; aucun code de ce cycle. Référence :
commit `d4ab74a`, plan E11 S1, AD-21.