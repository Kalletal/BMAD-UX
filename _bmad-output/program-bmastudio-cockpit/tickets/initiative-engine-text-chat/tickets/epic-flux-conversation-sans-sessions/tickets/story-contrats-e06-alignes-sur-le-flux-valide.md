---
tracker_id: ""
id: 3
type: story
title: "Contrats E06 alignés sur le flux validé"
parent: "epic-flux-conversation-sans-sessions"
covers: []
okrs: []
invariants: ["INV-1", "INV-2"]
context: ["_bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/ux-epic-chat-natif/EXPERIENCE.md"]
after: [2]
refined: true
hitl: false
risk: low
---

# Contrats E06 alignés sur le flux validé

## Description

Les sections du contrat E06 décrivent le flux validé — table ronde et bouton en en-tête — au lieu de
l'ancien passage par le panneau Sessions. Story documentaire : aucune ligne de code, aucun nouveau
comportement ; le contrat redevient la vérité des comportements livrés par S1 et S2.

## Requirements

- **Flux d'ouverture :** WHEN le lecteur lit EXPERIENCE.md, THEN le flux d'ouverture shall nommer le clic tuile et le bouton en en-tête — jamais le panneau Sessions.
- **Sélecteur :** WHEN la section sélecteur est lue, THEN elle shall dire que le sélecteur inline est retiré, le roster vit en popover sur la table.
- **Sessions P3 :** WHEN la section Sessions est lue, THEN elle shall dire que panneau, lignes et dot retirés, le ledger restant la source de vérité.
- **Pile :** WHEN le lecteur lit la section géométrie et pile, THEN elle shall dire que la fenêtre chat empile seule, plus au-dessus de Sessions.
- **Ligne :** WHEN l'arc d'honnêteté est lu, THEN il shall porter le wording de S1 (« suivie dans le ledger », « relisible depuis le ledger »), sans panneau retiré.
- **En-tête :** WHEN le lecteur lit les règles d'en-tête, THEN elles shall placer « ＋ Nouvelle conversation » entre la micro-caption tokens et ✕.

## Invariants & Boundaries

- Binding invariants: `INV-1` (zéro-token), `INV-2` (jamais de faux vert)
- Must not change: états de streaming (attente, caret, annulation, erreurs), composer multi-ligne, métrique de tokens, clavier et accessibilité, presse-papiers — sections E06 hors périmètre de ce repli.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| Flux d'ouverture | lire la section Flux d'EXPERIENCE.md | entrée = clic tuile + bouton en en-tête ; aucune mention du panneau Sessions comme point d'entrée | lecture + grep « Sessions » |
| Sélecteur inline | lire la section sélecteur | sélecteur inline déclaré retiré ; popover d'invitation sur la table ronde | lecture |
| Sessions P3 | lire la section Sessions honnêtes en P3 | panneau, lignes et dot rail retirés ; ledger source de vérité | lecture |
| Pile | lire la section géométrie et pile | chat empilé seul ; plus de « au-dessus de Sessions » | lecture + grep |
| Ligne d'honnêteté | lire l'arc d'honnêteté | wordings S1 (« suivie dans le ledger » / « relisible depuis le ledger ») ; aucun « Sessions » | lecture + grep |
| En-tête | lire les règles d'en-tête | bouton entre micro-caption tokens et ✕ | lecture |

Verify: `grep -n "Sessions" ux-epic-chat-natif/EXPERIENCE.md` ne retourne plus que des mentions de retrait
ou d'historique, jamais un point d'entrée ni un dot de rail ; les six sections ci-dessus racontent le flux
validé.

## References

- parent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-flux-conversation-sans-sessions/epic-flux-conversation-sans-sessions.md, section Requirements
- design — _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/ux-epic-chat-natif/EXPERIENCE.md, sections Flux — ouvrir une conversation, Sélecteur d'agent, Sessions honnêtes en P3, Microcopy et voix
- design — _bmad-output/prototypes/bmad-studio-native/mockups/cockpit-flux-conversation.html, notes de validation

## Notes

- Wording livré par le build S1 (« suivie dans le ledger » / « relisible depuis le ledger ») : S3 le replie tel quel, n'invente rien de plus.
- Aucune ligne de code dans cette story ; si une section du contrat contredit le code livré par S1/S2, c'est le code qui fait foi et la section se corrige en conséquence (source conflict signalé, pas tranché ici).