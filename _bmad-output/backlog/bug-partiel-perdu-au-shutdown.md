---
id: 4
type: bug
title: "Fermer l'app en plein streaming fait disparaître le texte partiel du ledger"
parent: none
covers: []
invariants: []
context:
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/epic-chat-streaming-fenetre-retrospective.md
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/tickets/story-une-conversation-live-annulable-a-tout-moment.md
  - bmad-engine/src/lib.rs
after: []
assignee: ""
refined: false
hitl: false
risk: low
severity: P2
---

# Fermer l'app en plein streaming fait disparaître le texte partiel du ledger

## Description

Quand Gilles ferme l'app pendant qu'un tour stream encore, le shutdown n'écrit au ledger que
`session_end` et le runtime est droppé sans vider le partiel reçu (finding AE-2 de la rétro E06).
À la réouverture, le transcript relu du ledger a perdu le texte déjà affiché — la règle d'or
« le partiel ne disparaît jamais » est violée sur ce chemin précis (annulation et erreur sont
couverts, le shutdown ne l'est pas).

## Reproduction

1. `cargo run -p bmad-ui` ; ouvrir une conversation contre un serveur lent (stub ou LM Studio réel).
2. Envoyer un prompt ; dès que du texte stream, fermer l'app (Ctrl+C ou fermeture fenêtre) en pleine réception.
3. Relancer l'app, rouvrir la session : attendu, le partiel reçu figure au transcript comme tour
   interrompu ; actuel (selon la rétro) : le partiel a disparu, seul `session_end` trace le passage.
4. Preuve source : `bmad-engine/src/lib.rs` ~L182-186 — shutdown : écrit `session_end`, runtime droppé.

## Cause Hypothesis

Défaut vraisemblable dans le chemin shutdown de `bmad-engine/src/lib.rs` (~L182-186) : l'arrêt
écrit l'événement de fin de session sans vider le partiel déjà reçu du tour en vol. Aucune
prescription de correctif ici.

## Acceptance Criteria

- **BUG-01 — Partiel au shutdown :** WHEN l'app se ferme pendant un stream actif, THEN le moteur shall écrire le partiel reçu au ledger avant de dropper le runtime.
- **BUG-02 — Troncature pas silencieuse :** WHEN la session est rouverte après un tel shutdown, THEN le transcript shall montrer le partiel comme tour interrompu, avec un marqueur typé.
- **BUG-03 — Test de regression :** WHEN la suite de tests tourne, THEN un test d'arrêt en plein stream shall échouer sans le correctif et passer avec.
- **BUG-04 — Non-régression annulation :** WHEN l'annulation « ■ Arrêter » est actionnée, THEN le comportement livré (partiel + ligne FAINT, `turn_abort`) shall rester inchangé.
- **BUG-05 — Preuve :** l'implémenteur shall consigner en Notes un arrêt réel testé + relecture du ledger ; pas de diff de rendu UI — revue visuelle AGENTS.md non applicable, dite explicitement.

## References

- parent — none (standalone ; finding issu de la rétro E06, épique clos)
- rétro — _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/epic-chat-streaming-fenetre-retrospective.md, finding AE-2 (medium) + action item AI-2
- story — _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/tickets/story-une-conversation-live-annulable-a-tout-moment.md (E06-REQ-02 règle d'or)

## Notes

- Assumption : severity P2 mappée depuis le finding medium de la rétro — chemin borné (fermer en
  plein stream), contournement par l'annulation propre avant fermeture. À confirmer par Gilles.