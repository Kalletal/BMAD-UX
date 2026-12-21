---
id: 1
type: story
title: "Une conversation live, annulable à tout moment"
parent: epic-chat-streaming-fenetre
covers: [E06-REQ-01, E06-REQ-02, E06-REQ-05]
invariants: [INV-1, INV-2, INV-3]
context:
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/ux-epic-chat-natif/EXPERIENCE.md
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/arch-epic-chat-moteur-texte/arch-epic-chat-moteur-texte.md
  - _bmad-output/prototypes/bmad-studio/DESIGN.md
  - _bmad/scripts/roster.py
after: []
refined: true
hitl: false
risk: high
---

# Une conversation live, annulable à tout moment

## Description

Le cœur de P3 : Sessions → sélecteur d'agents → panneau chat au-dessus, et un tour complet avec le LM Studio réel — streaming live, annulation propre, erreurs typées avec Réessayer. Le moteur (`bmad-engine` v1, AD-2…AD-5) naît ici ; la règle d'or du contrat tient : le texte partiel ne disparaît jamais.

## Requirements

- **E06-REQ-01 — Sélecteur inline :** WHEN « ＋ Nouvelle conversation » est actionné, THEN le corps de Sessions shall être remplacé sur place par le sélecteur ; « ← Sessions » revient.
- **E06-REQ-01 — Roster P3 depuis le disque :** WHEN le sélecteur s'affiche, THEN `bmad-core` shall lister les membres à `skill` des `roster.toml` installés, lus en direct (INV-3).
- **E06-REQ-01 — Ouverture au-dessus :** WHEN un agent est choisi au clic ou `Entrée`, THEN le chat shall s'ouvrir au-dessus de Sessions en 120–180 ms.
- **E06-REQ-01 — Zéro appel à l'ouverture :** WHEN le chat s'ouvre, THEN aucun appel modèle shall partir ; l'en-tête affiche « rien n'est envoyé avant ton premier message ».
- **E06-REQ-01 — Composer qui pousse :** WHEN la composition dépasse deux lignes, THEN le composer shall basculer en `rounded.md` et pousser jusqu'à six lignes.
- **E06-REQ-01 — Presse-papiers honnête :** WHEN un texte riche ou multi-lignes est collé, THEN il shall être inséré tel quel sans envoi.
- **E06-REQ-01 — Refus non-texte :** IF une image ou un fichier est collé, THEN une ligne muted shall apparaître et s'effacer à la prochaine saisie réelle.
- **E06-REQ-01 — Carte conditionnelle :** IF l'agent choisi n'a aucun skill sur le disque, THEN la carte « Lancer ton skill habituel » shall être masquée.
- **E06-REQ-02 — Salutation canned :** WHEN le chat s'ouvre sans message, THEN une salutation canned + cartes-suggestions shall s'afficher avec dot FAINT statique.
- **E06-REQ-02 — Attente du 1er token :** WHEN le premier message est envoyé, THEN le moteur shall écrire `session_start` ; trois points accent pulsés attendent le premier token.
- **E06-REQ-02 — Streaming live :** WHEN des tokens arrivent, THEN la bulle shall grossir au vrai flux avec caret accent pulsant en fin de texte.
- **E06-REQ-02 — Annulation demandée :** WHEN « ■ Arrêter » est actionné, THEN le bouton shall devenir « Arrêt en cours… » jusqu'à l'acquit `TourAnnule`.
- **E06-REQ-02 — Partiel conservé :** WHEN l'acquit arrive, THEN le texte partiel shall rester avec la ligne FAINT « Réponse interrompue à ta demande. ».
- **E06-REQ-02 — Coupe milieu de flux :** IF la connexion se coupe en pleine réponse, THEN une ligne rouge shall s'afficher sous la bulle partielle + Réessayer.
- **E06-REQ-02 — Timeout par frame :** IF aucune frame n'arrive dans les 30 s précédentes, THEN le tour shall porter « Pas de réponse du serveur depuis 30 s — Réessayer ».
- **E06-REQ-02 — Erreur serveur typée :** IF le serveur renvoie un code d'erreur, THEN la ligne rouge shall citer le code et proposer Réessayer.
- **E06-REQ-02 — Réessayer même tour :** WHEN Réessayer est actionné, THEN le même tour shall relancer sans dupliquer le message utilisateur au ledger.
- **E06-REQ-02 — Bloc vide re-évalué :** IF aucun modèle n'est choisi, THEN un bloc vide shall s'afficher avec « Ouvrir les Réglages » et le composer désactivé.
- **E06-REQ-02 — Scroll ancré :** le fil shall suivre le flux tant qu'on est en bas ; scroller vers le haut pause le suivi.
- **E06-REQ-05 — Arc d'honnêteté :** la ligne d'en-tête shall porter l'arc d'honnêteté en trois temps selon l'état de la session.
- **E06-REQ-05 — Messages immuables :** les messages envoyés shall être immuables en P3 ; un message faux se corrige par un message nouveau.
- **INV-1 — Un geste, un appel :** WHEN l'envoyer est actionné, THEN exactement un `POST /v1/chat/completions` SSE shall partir ; aucun retry automatique.
- **INV-3 — Ledger écrit à chaque tour :** le ledger shall recevoir `session_start`, `message`, `turn_done`/`turn_abort`/`turn_error` selon AD-4 ; le partiel s'écrit à abort/erreur.

## Invariants & Boundaries

- Binding invariants : `INV-1` (zéro token hors geste explicite), `INV-2` (dot live = handle moteur ouverte via `Vivacite`), `INV-3` (ledger en clair, filesystem = DB).
- Must not change : contrat Réglages/connexion FIGÉ (vocabulaire dots et wording d'erreur réutilisé, jamais modifié) ; comportement Sessions « — »/offline pré-P3 (E04-REQ-04) jusqu'à ce que S2 le fasse vivre ; catalogue/rail/pile Esc hérités d'E03/E04 sans régression.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| [E06-REQ-01] | « ＋ Nouvelle conversation » → roster → choix d'un agent | Sélecteur inline dans Sessions ; chat 720×min(600,84vh) au-dessus ; tween sans face-pop ; Esc referme chat puis Sessions | Démo build réel + captures (AGENTS.md) |
| [E06-REQ-01] | Paste multi-lignes / image | Texte inséré sans envoi ; image → ligne muted qui s'efface | Démo build réel + capture |
| [E06-REQ-02] | Envoi d'un message contre LM Studio réel | Trois points pulsés puis bulle streamée + caret ; micro-caption tokens compte | Démo build réel contre LM Studio (capture K1/K2) |
| [E06-REQ-02] | « ■ Arrêter » en plein flux | « Arrêt en cours… » → partiel + ligne FAINT ; composer actif ; ledger `turn_abort` | Démo build réel + relecture ledger |
| [E06-REQ-02] | Coupe serveur en plein flux / timeout / code erreur | Ligne rouge famille connexion + Réessayer sur le même tour ; partiel conservé ; ledger `turn_error` | Démo build réel (serveur arrêté) + stub réseau |
| [E06-REQ-02] | Modèle non choisi | Bloc vide + « Ouvrir les Réglages », composer désactivé, re-évalué au focus | Démo build réel + capture |
| [INV-1/INV-3] | Observation réseau + ledger après tour | Un seul POST par envoi ; ledger JSONL avec kinds AD-4 ; partiel écrit à abort/erreur | Logs reqwest + `cat` du ledger |

Verify: brancher LM Studio, ouvrir une conversation depuis Sessions, envoyer — voir la bulle se remplir au vrai flux, couper le serveur en pleine réponse et voir la ligne rouge + Réessayer sur le même tour, annuler proprement avec texte partiel conservé ; captures des états K0–K4 dans le plan (AGENTS.md), ledger inspectable en clair.

## References

- parent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/epic-chat-streaming-fenetre.md, section Requirements
- ux-epic — ux-epic-chat-natif/EXPERIENCE.md, sections « Panneau chat natif — géométrie et pile », « Flux — ouvrir une conversation », « Sélecteur d'agent — inline dans Sessions », « Composer multi-ligne », « États de la conversation », « Microcopy et voix »
- arch-epic — arch-epic-chat-moteur-texte.md (AD-2 tokio/mpsc, AD-3 SSE idle-par-frame zéro retry, AD-4 ledger, AD-5 vivacité ; seams `EngineCommand`/`EngineEvent`)
- roster — _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/winston-proposition-roster-p3.md (option A validée Gilles 2026-12-21)
- design — _bmad-output/prototypes/bmad-studio/DESIGN.md (tokens, lecture seule) ; code vivant : bmad-ui/src/rail.rs (panneau Sessions + pile), bmad-ui/src/ping.rs (idiom canal mpsc), bmad-core/src/skill.rs (`read_skill` → system prompt)

## Notes

- Decision: 2026-12-21 — raffinée au complet dans la session PO ; découpe S1/S2 au choix de Sofia (S1 conversation live ∥ S2 sessions+coût), à valider Gilles ; lane unique engine+ui donc `after = [1]` porté par S2.
- Open question: hue avatar en-tête = hash déterministe du `code` membre en P3 (memo Winston) — à confirmer au build (Amelia) ; non bloquant.