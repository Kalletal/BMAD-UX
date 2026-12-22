---
id: 2
type: spike
title: "Quels budgets de contexte réels par tier sur le LM Studio de Gilles ? (chiffrage AD-6)"
parent: none
covers: []
context:
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/arch-epic-chat-moteur-texte/arch-epic-chat-moteur-texte.md
  - _bmad/scripts/config_utils.py
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/ux-epic-chat-natif/EXPERIENCE.md
after: []
assignee: ""
refined: false
hitl: true
risk: low
---

# Quels budgets de contexte réels par tier sur le LM Studio de Gilles ? (chiffrage AD-6)

## Description

Le budget de contexte par tier est provisoire : 16 384 tokens (AD-6, arch-epic Winston).
Le chiffrage « après premières sessions réelles sur LM Studio » était prévu fin P3 et n'a pas
eu lieu — porté ici à la clôture de la P3 (open question des Notes de
initiative-engine-text-chat, rangée le 2026-12-22). En attendant la constante calibrée, la
micro-caption « · X % du contexte » reste masquée par construction (AD-6) et la barre de budget
annoncée en P4 (« après chiffrage Winston ») ne peut pas être posée. Tickets en attente de la
réponse : le slice barre de budget / % du contexte de P4.

## Approach

1. Rassembler les tours réels déjà au ledger `_bmad-output/chat/` (usage serveur `usage`).
2. Compléter jusqu'à ~10 tours réels sur qwen4-35b-a3b via le chat de l'app.
3. Mesurer le pic de contexte par tier (quick/standard/deep) depuis ledgers + `est_tokens`.
4. Comparer : provisoire 16 384 vs pic mesuré (percentile retenu documenté).
5. Livrer les constantes dans la config app BMAStudio avec leur justification chiffrée.
6. Sign-off Winston (contrat AD-6) + Gilles ; timebox une session ; sortie = constantes recordées.

## Acceptance Criteria

1. **Comparaison candidates:** Compare le provisoire 16 384 aux pics mesurés par tier, critères de décision nommés.
   Verify: tableau de comparaison consigné dans les Notes de ce ticket (ou plan).
2. **Mesure rejouable:** Le protocole de mesure est rejouable depuis les ledgers réels du repo.
   Verify: commande/procédure décrite et le chemin des ledgers analysés consignés.
3. **Décision recordée:** Les constantes retenues et leurs conséquences sont écrites où les tickets en attente peuvent les lier.
   Verify: Decision datée dans les Notes de ce ticket + config app BMAStudio à jour.
4. **Sign-off propriétaire:** Winston valide le chiffrage au contrat AD-6 ; Gilles valide la portée.
   Verify: lignes datées dans les Notes de ce ticket.

## References

- parent — none (standalone ; porté depuis l'open question « budgets de contexte chiffrés » des Notes de [_bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/initiative-engine-text-chat.md](_bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/initiative-engine-text-chat.md), rangée à la clôture P3 le 2026-12-22)
- arch-epic — _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/arch-epic-chat-moteur-texte/arch-epic-chat-moteur-texte.md, AD-6 (estimation avant envoi + usage serveur après coup, budget provisoire 16 384 calibré fin P3)
- config modèles — _bmad/scripts/config_utils.py (tiers `[core.models]` quick/standard/deep/router)
- contrat UX — _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/ux-epic-chat-natif/EXPERIENCE.md (« · X % du contexte » masqué tant que le budget n'est pas chiffré, AD-6)
- données — _bmad-output/chat/ (ledgers JSONL réels : usage serveur par tour)

## Notes

- Assumption: le percentile retenu sur ~10 tours réels (p95 pressenti) sera tranché à l'exécution, pas au draft.
- Open question: P4 adopte ce spike en première entrée de son slicing, ou le garde standalone — décision Sofia + Gilles au slicing de l'initiative-tool-loop-flows.