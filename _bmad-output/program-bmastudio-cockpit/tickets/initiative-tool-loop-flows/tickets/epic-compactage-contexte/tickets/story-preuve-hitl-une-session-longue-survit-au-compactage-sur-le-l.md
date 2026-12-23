---
id: 3
type: story
title: "Preuve hitl : une session longue survit au compactage sur le LM Studio réel"
parent: epic-compactage-contexte
covers: [E11-REQ-06]
invariants: [INV-1, INV-2, INV-3]
context: [AGENTS.md, _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-compactage-contexte/epic-compactage-contexte.md]
after: [1]
refined: false
hitl: true
risk: medium
---

# Preuve hitl : une session longue survit au compactage sur le LM Studio réel

## Description

La preuve vue live du compactage : Gilles mène une conversation longue avec un skill BMad sur son
LM Studio réel — le contexte dépasse le seuil AD-21 (défaut 93,75 % du budget, knobs par défaut), le
moteur compacte selon le contrat [ADOPTED] — hybride : délestage d'abord, résumé du tour en second
recours — et le tour acheve. C'est le constat du bug backlog id 9 (tour mort en `flux_budget` en
plein stream, démo E09 S3) qui disparaît de ce chemin. Story de preuve, geste hitl : le choix de la session longue est
laissé à Gilles au geste (précédent E08 S5 / E09 S3 — la story contracte le comportement, pas un
nom). Revue visuelle AGENTS.md : captures avant/pendant/après au plan + relecture des deux chemins —
ledger complet (INV-3) vs contexte envoyé compacté (événements typés).

## Requirements

- **E11-REQ-06 — Preuve hitl sur LM Studio réel :** une session longue menée par Gilles shall
  survivre au compactage (tour achevé, zéro `flux_budget`) — démo build réel + captures datées
  (AGENTS.md) + relecture des deux chemins (ledger complet vs contexte envoyé).

## Invariants & Boundaries

- Binding invariants : `INV-1` — listings avant/après prouvent zéro appel implicite ; `INV-2` —
  l'affichage dit la vérité sur l'état compacté ; `INV-3` — le ledger complet survit à la démo.
- Must not change : aucun code dans cette story (story de preuve — comme E08 S5) ; wordings figés.
- Non-goal : comparer les méthodes de compactage entre elles (le contrat Winston tranche avant).

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| [E11-REQ-06] | Session longue au-delà du seuil AD-21 (défaut 93,75 %), LM Studio réel | Compactage hybride observé : événement typé `compactage` au ledger, tour achevé — zéro `flux_budget` | Démo build réel + captures datées au plan (AGENTS.md) |
| [INV-3] | Relecture ledger après démo | Historique JSONL complet intact + événements typés `compactage` (méthode, compte) | `cat` + jq / `lire_ledger` |
| [INV-1] | Listings avant démo puis après | Zéro requête modèle ni ledger neuf hors gestes | Inspection ledger + logs |
| [INV-2] | Affichage pendant/après le tour compacté | Suffixe caption « · compacté » + ligne FAINT au fil si S2 livré ; sinon événement typé lisible au plan — jamais d'état inventé | Revue visuelle + relecture |
| Calibration | `usage.prompt` des tours réels de la démo | Données consignées au plan pour la règle de mesure AD-21 (facteur ×2,5 PROPOSÉ, bornes [1 ; 4]) et le spike id 2 | Relecture ledger |

Verify : tout écart visuel ou comportemental consigné comme finding daté et localisé au plan, jamais
omis en silence ; si l'environnement rend une étape impossible, le dire explicitement au plan.

## References

- parent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-compactage-contexte/epic-compactage-contexte.md, Requirement E11-REQ-06 + Done when
- precedent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-gestionnaire-sessions-annulation/tickets/story-demo-concurrence-gilles-lance-deux-sessions-de-front-annule.md (runbook démo hitl + evidence E09 S3)
- precedent — _bmad-output/evidence-e08-s5-pilote/README.md (runbook revue visuelle instance réelle)
- precedent — _bmad-output/backlog/bug-gate-budget-sous-estime-tour-meu-flux-budget.md (le constat que cette démo fait disparaître)

## Notes

- Assumption : la session longue (skill BMad ou conversation) est choisie par Gilles au moment du
  geste — porté au memlog d'épique, à confirmer avant la démo (précédent E08 S5/E09 S3).
- Cette démo produit aussi des données réelles de contexte par tier (usage serveur) — utiles à la
  calibration du contrat Winston et au spike backlog id 2 ; les consigner au plan.
- Raffinage livré 2026-12-23 (Sofia) : contrat AD-21 replié (hybride, seuil défaut 93,75 %, événement
  `compactage` source de vérité) ; la démo produit les `usage.prompt` réels qui recalibrent la règle
  de mesure PROPOSÉE par le contrat.