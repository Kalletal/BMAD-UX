---
tracker_id: ""
type: initiative
title: "Un skill BMad exécute ses scripts et écrit ses artefacts vus live"
parent: program-bmastudio-cockpit
covers: ["INIT-04"]
okrs: []
sources:
  - _bmad-output/program-bmastudio-cockpit/program-bmastudio-cockpit.md
  - _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md   # P4, Annexe A cœur (whitelist), gestionnaire multi-sessions, posture sécurité
companions: []
after: [initiative-engine-text-chat, initiative-native-views]
risk: high   # exécution réelle = seule surface à risque ; garde-fous durs non négociables
---

# Un skill BMad exécute ses scripts et écrit ses artefacts vus live (P4)

## Description

Boucle tool-calling bornée sur la whitelist fixe Annexe A cœur (`read_file`/`glob`, `write_artifact` sous `_bmad-output/**`, `run_script` = `uv run _bmad/scripts/*.py` validés par schéma, `update_state`) — jamais d'outil shell générique, écriture confinée à la racine projet ; gestionnaire de sessions concurrentes avec annulation (dots et badge Sessions lisent cet état) ; preview markdown cliquable depuis chat/Documents ; palette Ctrl+K opérationnelle sur skills/agents réels. Un flux BMAD complet s'exécute de bout en bout et le watch recompute le snapshot vN+1.

## Outcome

Un vrai skill produit ses artefacts dans `_bmad-output/` pendant que Gilles regarde la barre d'état et les vues se mettre à jour — la sortie destructrice passe toujours un bouton explicite, l'exécution reste derrière INV-1.

## References

- [contract — _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md, Annexe A (cœur P4) + Operational and security posture]
- [solution-design — section Rollout and risks, P4]

## Notes

- Assumption: budgets par tier et seuils mesurés en réelles sessions avant durcissement.
- Decision: 2026-12-22 — entrées de slicing portées depuis la clôture P3 (Gilles, « oui ») : le chiffrage des budgets est tracé au spike [`backlog/spike-chiffrage-budgets-contexte.md`](_bmad-output/backlog/spike-chiffrage-budgets-contexte.md) (conditionne l'Assumption ci-dessus, le « · X % du contexte » AD-6 et la barre de budget) ; la rétro E06 ([epic-chat-streaming-fenetre-retrospective.md](_bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/epic-chat-streaming-fenetre-retrospective.md)) porte les risques connus à résoudre dans cette initiative — AE-3 (session morte à vie après `ledger_inaccessible`), AE-4 (pas de timeout global ni annulation sur la phase connexion), EC-1 (course annulation/prologue), VF-1/2 (glu UI INV-1/INV-2 sans tests), plus la preview markdown cliquable (non-goal E06) et le multi-tours/annulation robustes ; les bugs AE-1 (historique assistant, P1) et AE-2 (partiel au shutdown, P2) sont tracés au backlog (ids 3 et 4), à traiter avant la démo P4 selon l'action item AI-1 de la rétro.
- Decision: 2026-12-22 — spike chiffrage ([spike-chiffrage-budgets-contexte.md](_bmad-output/backlog/spike-chiffrage-budgets-contexte.md)) complété et accepté (sign-off Winston + « feu » Gilles) : constante **16 384 conservée** comme calibrée (percentile max à n=10, critères nommés C1–C3) ; « · X % du contexte » débloqué via `budget_calibre = 16384` en config app (vérifié en app réelle, captures 17:12–17:16 consignées au spike) ; re-mesure déclenchée par sessions > 6 tours, contenu dense approchant le budget, ou tiers configurés. Le slice barre de budget P4 est débloqué ; l'Assumption « budgets mesurés avant durcissement » est satisfaite pour le modèle de session (`standard`). Reste ouvert pour ce slicing : adopter le spike en première entrée de P4 ou le garder standalone (Sofia + Gilles).