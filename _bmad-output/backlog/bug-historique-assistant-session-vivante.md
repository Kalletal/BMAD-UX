---
id: 3
type: bug
title: "En session vivante, les réponses de l'assistant ne sont jamais poussées dans l'historique envoyé au modèle"
parent: none
covers: []
invariants: [INV-3]
context:
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/epic-chat-streaming-fenetre-retrospective.md
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/arch-epic-chat-moteur-texte/arch-epic-chat-moteur-texte.md
  - bmad-engine/src/lib.rs
after: []
assignee: ""
refined: false
hitl: false
risk: medium
severity: P1
---

# En session vivante, les réponses de l'assistant ne sont jamais poussées dans l'historique envoyé au modèle

## Description

Dans une conversation live continue, le moteur n'envoie au modèle que les messages utilisateur :
la réponse assistant de chaque tour n'est jamais poussée dans l'historique du tour suivant
(finding AE-1 de la rétro E06, re-vérifié à la source). Dès le deuxième tour, le modèle perd ses
propres réponses — la conversation perd sa cohérence. La reprise d'une session relit en revanche
tout du ledger : les deux chemins divergent. Invisible aux tests existants (un tour par handle).

## Reproduction

1. `cargo run -p bmad-ui` ; ouvrir une conversation, envoyer deux tours successifs sur le même
   handle moteur (sans fermer ni relancer l'app).
2. Attendu : la requête du tour 2 porte le tour 1 complet (question + réponse assistant).
   Actuel (selon la rétro) : seul le message utilisateur du tour 1 figure dans l'historique ;
   la réponse assistant est écrite au ledger mais jamais repoussée en contexte.
3. Preuve source : `bmad-engine/src/lib.rs` ~L570 — chemin « Tour sain » : append au ledger,
   seul push utilisateur dans `historique`.

## Cause Hypothesis

Défaut vraisemblable dans `bmad-engine/src/lib.rs` (~L570) : l'assemblage de contexte pousse le
message utilisateur avant l'envoi, mais le tour réussi ne repousse pas la réponse assistant dans
`historique` après complétion — alors que le chemin de reprise recharge tout du ledger. Aucune
prescription de correctif ici.

## Acceptance Criteria

- **BUG-01 — Push assistant :** WHEN un tour se termine sainement en session vivante, THEN le moteur shall pousser la réponse assistant dans l'historique du tour suivant.
- **BUG-02 — Deux tours, même handle :** WHEN la conversation continue sur deux tours avec le même handle moteur, THEN la requête du second tour shall contenir la réponse du premier.
- **BUG-03 — Test de regression :** WHEN la suite de tests tourne, THEN un test deux-tours shall échouer sans le correctif et passer avec.
- **BUG-04 — Cohérence avec la reprise :** WHEN la même session est reprise depuis le ledger, THEN le contenu des requêtes shall correspondre à l'historique live, sans divergence.
- **BUG-05 — Preuve :** l'implémenteur shall consigner en Notes une démo réelle deux tours (logs ou requêtes capturées).
- **BUG-06 — Revue visuelle :** l'implémenteur shall consigner en Notes que la revue AGENTS.md est non applicable (correctif moteur sans diff de rendu).

## References

- parent — none (standalone ; finding issu de la rétro E06, épique clos)
- rétro — _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/epic-chat-streaming-fenetre-retrospective.md, finding AE-1 (high) + action item AI-1 (« avant démo P4 »)
- story — _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/tickets/story-une-conversation-live-annulable-a-tout-moment.md (E06-REQ-01/02, assemblage de contexte sous budget)
- arch-epic — _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/arch-epic-chat-moteur-texte/arch-epic-chat-moteur-texte.md (contrats ledger + assemblage de contexte)

## Notes

- Assumption : severity P1 mappée depuis le finding high de la rétro — la conversation multi-tours
  est le cœur du produit livré ; le chemin de reprise n'est pas un contournement documenté pour
  l'utilisateur. À confirmer par Gilles.
- Assumption : l'INV-3 déclarée binding parce que le correctif touche l'écriture/lecture du ledger
  et l'assemblage de contexte — à valider au build.