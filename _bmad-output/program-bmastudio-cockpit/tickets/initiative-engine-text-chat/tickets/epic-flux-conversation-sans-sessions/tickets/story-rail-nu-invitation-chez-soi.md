---
tracker_id: ""
id: 1
type: story
title: "Rail nu, invitation chez soi"
parent: "epic-flux-conversation-sans-sessions"
covers: ["REQ-01", "REQ-02", "REQ-03", "REQ-09"]
okrs: []
invariants: ["INV-1", "INV-2"]
context: ["bmad-ui/src/rail.rs", "bmad-ui/src/main.rs", "bmad-ui/src/dashboard.rs"]
after: []
refined: true
hitl: false
risk: high
---

# Rail nu, invitation chez soi

## Description

Le rail cesse de porter « Sessions » et l'invitation d'agents trouve son chez-soi : un popover sur la table
ronde. Une fois cette story livrée, plus aucun bouton mort ni panneau orphelin dans l'app tournante.

## Requirements

- **REQ-01 — Rail sans Sessions :** WHEN le rail se rend, THEN il shall omettre tout bouton Sessions et tout emplacement fantôme, ses autres boutons intacts.
- **REQ-02 — Panneau retiré :** WHEN l'utilisateur ouvre une vue du cockpit, THEN l'app shall offrir ni panneau Sessions, ni liste de sessions, ni sélecteur d'agent inline.
- **REQ-03 — Invitation chez soi :** WHEN « Inviter un agent » est cliqué, THEN l'app shall ouvrir un popover de roster au-dessus de la table ronde.
- **REQ-03 — Sièges sans carte vide :** WHEN un agent est choisi dans le popover d'invitation, THEN la table shall l'asseoir et agrandir son ellipse sans carte vide.
- **REQ-09 — Ligne d'honnêteté sans Sessions :** WHEN la fenêtre agent montre un fil vivant ou clos, THEN sa ligne d'honnêteté shall ne nommer aucun panneau retiré.
- **INV-1 — Zéro-token :** WHEN un bouton du rail ou l'invitation est cliqué, THEN l'app shall émettre aucune requête modèle.
- **INV-2 — Jamais de faux vert :** WHEN aucun handle moteur ne prouve une session vivante, THEN les dots de la table shall rester FAINT.

## Invariants & Boundaries

- Binding invariants: `INV-1` (zéro-token), `INV-2` (jamais de faux vert)
- Must not change: ordre et apparence des autres boutons du rail ; palette Ctrl K ; clic tuile → fenêtre de discussion de l'agent (`agent_clic`).

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| REQ-01 | app lancée, capture du rail | six entrées + Réglages, ni bouton Sessions ni slot fantôme | capture visuelle + test rail |
| REQ-02 | ouvrir Documents, Sprint, Agents, Réglages | aucune vue ne liste de sessions ni ne propose un sélecteur inline | clics manuels + captures |
| REQ-03 | cliquer « Inviter un agent » | popover de roster au-dessus de la table ; choisir asseoit l'agent, ellipse agrandie | clics manuels + captures |
| INV-1 | cliquer boutons rail + invitation | zéro requête modèle émise (ni ping, ni session) | journal moteur |
| INV-2 | table sans session vivante | dots FAINT, jamais d'accent pulsé sans preuve moteur | visuel + handle moteur |
| REQ-09 | ouvrir un fil vivant puis un fil clos | la ligne d'en-tête ne contient pas le mot « Sessions » | visuel + texte de l'en-tête |

Verify: sur l'app tournante, le rail ne montre ni entrée Sessions ni fantôme ; « Inviter un agent » asseoit un
agent depuis son popover ; aucune vue ne liste de sessions.

## References

- parent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-flux-conversation-sans-sessions/epic-flux-conversation-sans-sessions.md, section Requirements
- design — _bmad-output/prototypes/bmad-studio-native/mockups/cockpit-flux-conversation.html, notes de validation (rail + popover validés)
- design — _bmad-output/prototypes/bmad-studio/DESIGN.md, Do's and Don'ts
- design — _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/ux-epic-chat-natif/EXPERIENCE.md, section Flux — ouvrir une conversation

## Notes

- Check au-delà des critères (risk high) : après retrait, chercher dans le code les références résiduelles au panneau ou au sélecteur Sessions (tooltips, barre de statut, chemin mort `entrer_selecteur`).