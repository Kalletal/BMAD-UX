---
id: 10
type: spike
title: "Compactage automatique du contexte : quel contrat (résumer vs délever, par tier, à quel coût) ?"
parent: none
covers: []
invariants: []
context:
  - _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md
  - bmad-engine/src/lib.rs
  - _bmad-output/backlog/spike-chiffrage-budgets-contexte.md
after: []
assignee: ""
refined: true
hitl: true
risk: low
---

# Compactage automatique du contexte : quel contrat (résumer vs délever, par tier, à quel coût) ?

## Description

Aucun compactage automatique n'existe ni n'est prévu aujourd'hui : le seul gestion de contexte est
le gate budget provisoire 16 384 tokens estimés (AD-6), qui déleste les messages anciens à
l'assemblage et s'arrête typé au-delà — et l'estimation sous-estime les contextes riches en
tool_calls (bug id 9), de sorte que les tours meurent en `flux_budget` en plein stream quand un
skill BMAD volumineux s'installe en contexte. Le risque « pression sur le contexte (templates BMAD
volumineux) » est documenté au solution design (ligne 190) sans réponse produit au-delà de
l'assemblage sélectif. Question posée par Gilles à la démo E09 S3 (2026-12-23) : le compactage
automatique est-il la réponse à cette pression, ou autre chose ?

**Promu (2026-12-23)** : Gilles a tranché — fonctionnalité essentielle à traiter maintenant ; le spike
devient le run arch du nouvel epic `epic-compactage-contexte` (E11), brief Winston prêt au dossier de
l'initiative. Les quatre directives cadreront le contrat : niveau graphique (Réglages + affichage
honnête, addendum Sally V10), paramétrable (knobs persistés en config app), méthode de compactage,
et automatisme du compactage.

**Contrat livré (2026-12-23)** : le run arch Winston d'E11 a recordé la décision en **AD-21**
(`tickets/epic-compactage-contexte/decision-record-compactage-contexte/decision-record-compactage-contexte.md`,
[ADOPTED] Gilles) — méthode hybride (délestage puis résumé par le modèle du tour, garantie de
progression), seuil défaut 93,75 % du budget réglable, budget global réglable, automatisme à chaque
appel interne, règle de mesure revue (facteur ×2,5 PROPOSÉ + auto-calibration sur `usage.prompt`),
bug id 9 fermé avec S1. Spike clos par ce record ; le chiffrage par tier reste au spike id 2.

## Approach

1. Cartographier l'existant : `assembler_tour` (délestage), `est_tokens`, gate AD-6/AD-20, spike id 2
   (chiffrage par tier), barre de budget P4 bloquée derrière le spike id 2.
2. Décider du contrat avec Winston (architecture) + Gilles (produit) : résumer (coût d'un appel
   modèle supplémentaire, fidélité) vs délever agressivement (perte d'historique) vs hybride ;
   par tier quick/standard/deep ; déclenchement (seuil, à chaque appel interne ?) ; interaction
   avec le ledger (INV-3 : le ledger garde tout, le compactage ne touche qu'au contexte envoyé).
3. Chiffrer le coût sur le LM Studio de Gilles (appels de résumé = tokens locaux) et l'articuler
   avec le spike id 2 (budgets calibrés) et la barre de budget P4.
4. Sortie = décision de contrat recordée (AD nouvelle ou amendement AD-6/AD-20) + ticket de
   build dérivé si le compactage est retenu. Timebox une session.

## Acceptance Criteria

- Décision de contrat écrite et signée (Winston + Gilles), avec coût chiffré sur LM Studio réel.
- Lien explicite avec les budgets par tier (spike id 2) et la barre de budget P4 : lequel débloque
  quel quoi, sans conflit de seuils.
- Si le compactage est retenu : ticket de build dérivé (épopée à désigner) ; sinon : repli
  documenté (délestage calibré seul) dans le memlog de l'initiative concernée.
## Triage sweep 2026-12-26 (mandat global Gilles — best-effort, sous clôture programme)

- Disposition : **defer → spike Sofia** (contrat produit). Le contrat de compactage auto (résumer vs délever, par tier, coût) reste une question produit ; les knobs V10/AD-21 livrés (seuil/méthode/automatisme) suffisent à l'usage courant E13 ; spike à planifier quand la mesure de débit P6 ou la demande utilisateur l'exigera.
