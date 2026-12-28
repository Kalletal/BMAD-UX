---
tracker_id: ""
type: epic
title: "Flux conversation sans panneau Sessions"
parent: "initiative-engine-text-chat"
covers: []
okrs: []
invariants: [INV-1, INV-2, INV-4, INV-5]
sources:
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/sally-brief-flux-conversation.md
companions:
  - _bmad-output/prototypes/bmad-studio-native/mockups/cockpit-flux-conversation.html
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/ux-epic-chat-natif/EXPERIENCE.md
  - _bmad-output/prototypes/bmad-studio/DESIGN.md
after: []
status: done
refined: false
risk: high
---

# Flux conversation sans panneau Sessions

## Description

Le cockpit devient le seul lieu des conversations : le bouton « Sessions » et son panneau disparaissent du
rail, l'invitation d'agents garde son popover sur la table ronde, et chaque fenêtre agent porte un bouton
« ＋ Nouvelle conversation » qui repart d'une session vierge. Seul ce que l'agent a généré sur disque survit
à l'effacement d'un fil. Source : brief validé par Gilles 2026-12-28 ; comp validé en face.

## Outcome

Gilles reprend la main sur une conversation vierge depuis la fenêtre de n'importe quel agent, sans passer par
un panneau d'historique — et ne perd jamais un fichier généré quand il efface un fil.

## OKRs

<!-- Aucun OKR chiffré : stakes personnels, mesure = démonstration au comp et au build (Done when). -->

| ID | Measure | Baseline | Passable | Good | Excellent | How Measured | Owning Stories |
| --- | --- | --- | --- | --- | --- | --- | --- |
| — | Démonstration du flux validé | panneau Sessions présent | flux coupé sur une story | flux complet validé Gilles | — | captures avant/après + clics Gilles | S1, S2, S3 |

## Invariants

- **INV-1 — Zéro-token :** WHEN « ＋ Nouvelle conversation » est cliqué, l'app shall émettre aucune requête modèle. *(hérité E06)*
- **INV-2 — Jamais de faux vert :** WHEN aucun handle moteur ne prouve une session vivante, l'app shall afficher FAINT. *(hérité E06)*
- **INV-4 — Les fichiers survivent :** WHEN un fil est effacé, l'app shall conserver chaque fichier généré par l'agent sur disque.
- **INV-5 — Pas d'action destructive au clic nu :** WHEN un fil non vide est menacé d'effacement, l'app shall exiger Effacer/Annuler. *(DESIGN.md)*

## Requirements

- **REQ-01 — Rail sans Sessions :** WHEN l'app tourne, THEN le rail shall afficher Table ronde, Skills & Workflows, Agents, Sprint · Epics, Documents, Réglages — aucun bouton Sessions ni emplacement fantôme.
- **REQ-02 — Panneau Sessions retiré :** WHEN l'app affiche ses vues, THEN elle shall offrir ni panneau Sessions, ni liste de sessions, ni sélecteur d'agent inline.
- **REQ-03 — Invitation chez soi :** WHEN « Inviter un agent » est cliqué, THEN l'app shall ouvrir un popover de roster sur la table ronde et asseoir l'agent choisi.
- **REQ-04 — Confirmation avant effacement :** WHEN « ＋ Nouvelle conversation » est cliqué sur un fil non vide, THEN l'app shall déployer un bandeau Effacer/Annuler avant tout effacement.
- **REQ-05 — Fichiers conservés :** WHEN un fil est effacé, THEN l'app shall supprimer le seul ledger de la conversation et laisser les fichiers générés intacts.
- **REQ-06 — Fil vierge sans effet :** WHEN « ＋ Nouvelle conversation » est cliqué sur un fil sans message envoyé, THEN l'app shall rien effacer et le signaler.
- **REQ-07 — Brouillon signalé :** IF le composer contient du texte au clic sur « ＋ Nouvelle conversation », THEN le bandeau shall dire que le brouillon est effacé aussi.
- **REQ-08 — Session vierge après effacement :** WHEN l'effacement aboutit, THEN la fenêtre agent shall afficher la session vierge (salutation canned, cartes-suggestions, ligne d'honnêteté pré-premier-message).
- **REQ-09 — Ligne d'honnêteté sans Sessions :** WHEN la fenêtre agent montre un fil vivant ou clos, THEN sa ligne d'honnêteté shall ne nommer aucun panneau retiré.
- **REQ-10 — Ledger au premier envoi :** WHEN une conversation n'a aucun message envoyé, THEN l'app shall créer aucun fichier ledger pour elle.

## Story Coverage Matrix

| Story | Chunky Vertical Slice | Requirements Covered | Binding Invariants | OKRs Moved |
| --- | --- | --- | --- | --- |
| **S1 — Rail nu, invitation chez soi** | bouton Sessions et panneau disparaissent ; l'invitation ouvre son popover et asseoit un agent ; ligne d'honnêteté sans « Sessions » | REQ-01, REQ-02, REQ-03, REQ-09 | INV-1, INV-2 | — |
| **S2 — Nouvelle conversation dans la fenêtre agent** | bouton en en-tête, bandeau de confirmation, effacement du fil seul, session vierge | REQ-04, REQ-05, REQ-06, REQ-07, REQ-08, REQ-10 | INV-1, INV-2, INV-4, INV-5 | — |
| **S3 — Contrats E06 alignés** | sections E06 repliées sur le flux validé (docs seules) | — (alignement docs) | INV-1, INV-2 | — |

## Done when

- Le rail de l'app tournante ne montre ni bouton Sessions ni fantôme (capture avant/après).
- « Inviter un agent » asseoit un agent depuis le popover ; l'ellipse grandit.
- Effacer un fil : bandeau confirmé, ledger supprimé, fichiers générés toujours sur disque.
- Un clic sur « ＋ Nouvelle conversation » avec fil vide n'efface rien.
- La ligne d'honnêteté ne cite plus Sessions ; sections E06 du contrat mises à jour.

## Boundaries

- Non-goal : purge des anciens ledgers non listés (décision séparée Winston + Gilles).
- Non-goal : tout changement des droits d'accès fichiers ou des gates MCP (Annexe A, AD-12/13).
- Non-goal : réimplanter ailleurs les infos utiles du panneau retiré (« le temps voulu », Gilles) — Parked.
- Touch point: bmad-ui/src/rail.rs — retrait bouton Sessions ; owner: epic-flux-conversation-sans-sessions
- Touch point: bmad-ui/src/main.rs — ouvrir_discussion_agent, entrer_selecteur ; owner: epic-flux-conversation-sans-sessions
- Touch point: bmad-ui/src/chat.rs — en-tête, bouton nouvelle conversation, bandeau ; owner: epic-flux-conversation-sans-sessions

## References

- brief — _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/sally-brief-flux-conversation.md, sections 1-4
- comp validé — _bmad-output/prototypes/bmad-studio-native/mockups/cockpit-flux-conversation.html, notes de validation
- contrat E06 — ux-epic-chat-natif/EXPERIENCE.md, sections Flux / Sélecteur / Sessions P3 / Métrique
- règle destructive — _bmad-output/prototypes/bmad-studio/DESIGN.md, Do's and Don'ts

## Notes

- Decision: 2026-12-28 — Gilles valide le comp : variante A (confirmation avant effacement) retenue ; popover d'invitation validé avec le comp.
- Decision: 2026-12-28 — le slot fantôme du rail n'est qu'un marqueur de validation, jamais un pixel shipped.
- Open question: wording final de la ligne d'honnêteté vivante/clos — Sally tranche ; non bloquant pour S1 (contrat négatif : pas de « Sessions »).
- Open question: raccourci clavier de « ＋ Nouvelle conversation » (aucun au comp) — Sofia + Sally.
- Parked: réimplanter ailleurs les infos utiles du panneau retiré, « le temps voulu » (Gilles 2026-12-28).
- Waits on: plus rien — REQ-09 dans S1 avec contrat négatif ; le wording exact (Open question Sally) n'attend personne pour bloquer le build.
- Decision: 2026-12-28 — découpe S1/S2/S3 et ordre validés verbatim par Gilles ; aucune suggestion déclinée.
- Decision: 2026-12-28 — epic hébergé dans initiative-engine-text-chat (capacité close le 2026-12-22) : réouverture documentée, brief et contrat E06 restent en place.
- Decision: 2026-12-28 — interim replié : REQ-09 passe dans S1 (plus aucun état shipped ne ment) ; S3 garde l'alignement docs E06. Le wording exact reste une Open question Sally, non bloquante : le contrat est négatif (la ligne ne doit pas contenir « Sessions »).