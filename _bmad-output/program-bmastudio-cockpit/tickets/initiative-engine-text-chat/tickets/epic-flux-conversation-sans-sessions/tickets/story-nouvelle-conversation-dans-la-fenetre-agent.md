---
tracker_id: ""
id: 2
type: story
title: "Nouvelle conversation dans la fenêtre agent"
parent: "epic-flux-conversation-sans-sessions"
covers: ["REQ-04", "REQ-05", "REQ-06", "REQ-07", "REQ-08", "REQ-10"]
okrs: []
invariants: ["INV-1", "INV-2", "INV-4", "INV-5"]
context: ["bmad-ui/src/chat.rs", "bmad-ui/src/main.rs", "bmad-ui/src/pont.rs"]
after: [1]
refined: true
hitl: false
risk: medium
---

# Nouvelle conversation dans la fenêtre agent

## Description

Chaque fenêtre agent porte « ＋ Nouvelle conversation » à côté de la micro-caption tokens et du ✕ : un fil
non vide passe par un bandeau Effacer/Annuler, le fil seul est supprimé (son ledger), les fichiers générés
survivent et la session vierge reprend.

## Requirements

- **REQ-04 — Confirmation avant effacement :** WHEN « ＋ Nouvelle conversation » est cliqué sur un fil non vide, THEN l'en-tête shall déployer un bandeau Effacer/Annuler avant tout effacement.
- **REQ-05 — Effacement du fil seul :** WHEN l'effacement est confirmé, THEN l'app shall supprimer le seul ledger de la conversation courante et laisser les fichiers générés intacts.
- **REQ-06 — Fil vierge sans effet :** WHEN « ＋ Nouvelle conversation » est cliqué sans message envoyé, THEN l'app shall rien effacer et afficher la session vierge.
- **REQ-07 — Brouillon signalé :** IF le composer contient du texte au clic sur « ＋ Nouvelle conversation », THEN le bandeau shall dire que le brouillon est effacé aussi.
- **REQ-08 — Session vierge après effacement :** WHEN l'effacement aboutit, THEN la fenêtre agent shall afficher la session vierge (salutation canned, cartes-suggestions, ligne d'honnêteté pré-premier-message).
- **REQ-10 — Ledger au premier envoi :** WHEN une conversation n'a aucun message envoyé, THEN l'app shall créer aucun fichier ledger pour elle.
- **INV-1 — Zéro-token :** WHEN « ＋ Nouvelle conversation » est cliqué ou confirmé, THEN l'app shall émettre aucune requête modèle.
- **INV-2 — Jamais de faux vert :** WHEN l'effacement aboutit, THEN l'en-tête shall ne montrer ni pulsation accent ni compteur de tokens.
- **INV-4 — Les fichiers survivent :** WHEN un fil est effacé, THEN l'app shall conserver chaque fichier généré par l'agent sur disque.
- **INV-5 — Pas d'action destructive au clic nu :** WHEN un fil non vide est menacé d'effacement, THEN l'app shall exiger Effacer ou Annuler.

## Invariants & Boundaries

- Binding invariants: `INV-1` (zéro-token), `INV-2` (jamais de faux vert), `INV-4` (les fichiers survivent), `INV-5` (pas d'action destructive au clic nu)
- Must not change: gestes Envoyer / Réessayer / Annuler et leurs sémantiques (`pont.rs`) ; format des ledgers des autres conversations ; sémantique CONTINUE d'`ouvrir_discussion_agent` quand un autre agent est ouvert.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| REQ-04 | cliquer « ＋ Nouvelle conversation » sur un fil actif | bandeau Effacer/Annuler sous l'en-tête, fil intact | clic manuel + capture |
| REQ-04 / INV-5 | cliquer Annuler, puis Échap | bandeau refermé, fil intact, zéro suppression | clic manuel + Échap |
| REQ-05 | confirmer Effacer | le `.jsonl` de la conversation courante seul disparaît ; fichiers générés toujours sur disque | contrôle filesystem |
| REQ-06 | cliquer sur fil sans message envoyé | rien d'effacé ; signal « déjà vierge » ; aucun ledger créé | clic manuel + filesystem |
| REQ-07 | taper un brouillon puis cliquer le bouton | le bandeau mentionne l'effacement du brouillon | clic manuel + capture |
| REQ-08 | après Effacer | salutation canned, cartes-suggestions, ligne d'honnêteté pré-premier-message | visuel |
| REQ-10 | ouvrir une conversation, ne rien envoyer, refermer | aucun `.jsonl` créé dans `_bmad-output/chat` | contrôle filesystem |
| INV-1 | cliquer et confirmer | aucune requête modèle dans le journal moteur | journal moteur |
| INV-2 | après effacement | en-tête sans pulsation accent ni compteur de tokens | visuel |

Verify: sur un fil actif avec un brouillon tapé, cliquer « ＋ Nouvelle conversation » déploie le bandeau ;
Effacer supprime le seul `.jsonl` de la conversation et la fenêtre revient à la session vierge avec la ligne
d'honnêteté pré-premier-message.

## References

- parent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-flux-conversation-sans-sessions/epic-flux-conversation-sans-sessions.md, section Requirements
- design — _bmad-output/prototypes/bmad-studio-native/mockups/cockpit-flux-conversation.html, notes de validation (bandeau de confirmation)
- design — _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/ux-epic-chat-natif/EXPERIENCE.md, sections États de la conversation et Composer multi-ligne
- design — _bmad-output/prototypes/bmad-studio/DESIGN.md, Do's and Don'ts

## Notes

- Check au-delà des critères : après effacement, `rescanner_ledgers` (INV-3) ne liste plus aucune ligne pour la conversation effacée.
- Le bandeau vit sous l'en-tête (tokens + ✕ restent visibles pendant la confirmation) — tel que pinné au comp.