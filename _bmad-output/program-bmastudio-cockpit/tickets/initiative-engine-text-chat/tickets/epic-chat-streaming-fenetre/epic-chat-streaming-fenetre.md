---
tracker_id: ""
type: epic
title: "Le modèle répond dans la fenêtre, annulable à tout moment"
parent: initiative-engine-text-chat
covers: ["INIT-03"]
okrs: []
invariants: ["INV-1", "INV-2", "INV-3"]
sources:
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/initiative-engine-text-chat.md
  - _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md   # P3, crate bmad-engine, flux exécution agent, INV-1/2/3
companions:
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/ux-epic-chat-natif/ux-epic-chat-natif.md   # run UX final (Sally, 2026-12-21) — E06-REQ-01..05 à replier au raffinage
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/ux-epic-chat-natif/EXPERIENCE.md           # contrat porteur du chat natif : panneau, états, sessions, tokens, microcopy
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/arch-epic-chat-moteur-texte/arch-epic-chat-moteur-texte.md   # contrats moteur (Winston, 2026-12-21) — AD-1..AD-8 : seams de stories, ledger, budget, gate
after: []
status: done
refined: true
risk: high   # poste d'effort n°1 du build ; streaming LAN + annulation non prouvés avant ce epic
---

# Le modèle répond dans la fenêtre, annulable à tout moment (P3 — E06)

## Description

`bmad-engine` v1 sans outils : client OpenAI-compatible en streaming (reqwest + SSE, tokio current-thread — AD-2) contre le LM Studio du PC fixe, session + ledger JSONL inspectable (AD-4), assemblage de contexte sous budget mesuré par tier avec estimation avant envoi et `usage` serveur après coup (AD-6), annulation propre à tout moment via `select!(stream, signal)` (AD-3). Surface de chat native au contrat final Sally : panneau 720 × min(600, 84vh) empilé au-dessus de Sessions dans la pile Esc, ouvert depuis le panneau Sessions (« Nouvelle conversation » → sélecteur d'agents au contrat roster P3 — Decision: 2026-12-21), bulles streamées live, règle d'or **le texte partiel ne disparaît jamais**, métrique de tokens au micro-caption d'en-tête + totaux par ligne Sessions.

## Outcome

Gilles parle à son modèle local en streaming dans la fenêtre, annulable à tout moment, et voit l'état de chaque session sans faux : « en cours » = handle moteur ouverte (INV-2), historique relisible depuis le ledger (INV-3).

## OKRs

Pas d'OKR numérique en source (`okrs: []`) ; critères de sortie P3 du doc v2.0.0 tiennent lieu de cibles.

| ID | Measure | Baseline | Passable | Good | Excellent | How Measured | Owning Stories |
| --- | --- | --- | --- | --- | --- | --- | --- |
| — | Aucun (pas d'OKR en source) | — | Conversation fluide contre LM Studio, annulation fonctionnelle | idem | idem | Démo build réel + revue visuelle AGENTS.md | au raffinage |

## Invariants

- **INV-1 — Zéro token :** IF aucune action explicite de l'utilisateur, THEN le moteur shall émettre aucun appel modèle ; zéro retry automatique.
- **INV-2 — Jamais de faux vert :** WHEN l'UI affiche un « en cours », THEN le dot shall exiger un handle de session moteur ouverte (AD-5).
- **INV-3 — Le filesystem est la base de données :** le moteur shall écrire le ledger JSONL en clair sous `_bmad-output/chat/`, un fichier par session ; aucune rotation en P3.

## Requirements

IDs repliés du run UX (Decision: 2026-12-21) ; détail atomique par story dans `tickets/story-*.md`.

- **E06-REQ-01 — Panneau au-dessus de Sessions :** WHEN le chat s'ouvre depuis le panneau Sessions via le sélecteur d'agents, THEN l'app shall le peindre en couche overlay au-dessus de Sessions.
- **E06-REQ-01 — Géométrie et motion :** WHEN le panneau chat s'affiche, THEN il shall tenir 720 × min(600, 84vh), empilé dans la pile Esc, sans face-pop.
- **E06-REQ-01 — Composer qui pousse :** WHEN la composition dépasse deux lignes, THEN le composer shall pousser vers le haut jusqu'à six lignes.
- **E06-REQ-01 — Presse-papiers :** le presse-papiers shall insérer du texte brut uniquement.
- **E06-REQ-02 — Tous les états :** le chat shall exposer attente du 1er token, streaming, annulation, erreurs typées + Réessayer, vide, fin.
- **E06-REQ-02 — Règle d'or :** le chat shall conserver le texte partiel à chaque annulation ou erreur.
- **E06-REQ-03 — Sessions relues du disque :** le panneau Sessions shall relire le fil de chaque session depuis le ledger JSONL.
- **E06-REQ-03 — Dot = preuve :** le dot d'une session shall ne s'allumer que sur un handle moteur ouverte (INV-2).
- **E06-REQ-04 — Coût visible :** le panneau shall afficher les tokens consommés en micro-caption d'en-tête et en totaux par ligne Sessions.
- **E06-REQ-04 — Place de la métrique :** la métrique tokens shall rester hors de la barre de statut ; aucune barre de progression en P3.
- **E06-REQ-05 — Voix du chat :** le chat shall parler français chaud verbe-first avec l'arc d'honnêteté en trois temps en en-tête.
- **E06-REQ-05 — Salutation canned :** la salutation d'ouverture shall être canned, jamais générée par le modèle (INV-1).

## Story Coverage Matrix

| Story | Chunky Vertical Slice | Requirements Covered | Binding Invariants | OKRs Moved |
| --- | --- | --- | --- | --- |
| **S1** | Sessions → sélecteur → conversation live annulable, tous les états | E06-REQ-01, E06-REQ-02, E06-REQ-05 | INV-1, INV-2, INV-3 | — |
| **S2** | Sessions honnêtes relues du ledger + coût visible | E06-REQ-03, E06-REQ-04 | INV-2, INV-3 | — |

## Done when

- [x] Conversation fluide dans la fenêtre contre LM Studio : bulles streamées live, composer multi-ligne, états complets au contrat E06 (attente 1er token, streaming, annulation « ■ Arrêter » avec texte partiel préservé, erreurs milieu de flux famille connexion + Réessayer, vide « modèle pas configuré » + « Ouvrir les Réglages », fin = transcript relu du ledger). Passé : commits eb62330 → d6ffae4 ; evidence-e06-s1-conversation-live (états K0–K4, captures 08–23, tour réel LM Studio, bloc vide capture 22, fin = K4 relu du ledger capture fix-13) ; composer multi-ligne : contrat E06-REQ-01 contredit après revue (capture Gilles 2026-12-22), corrigé 1370cc9 — preuves avant/après evidence-bug-composer-chat-cadre.
- [x] Annulation fonctionnelle à tout moment : acquit « Arrêt en cours… » → bulle partielle + ligne FAINT, composer actif ; le partiel ne disparaît jamais (règle d'or). Passé : captures 19/20 evidence-e06-s1 contre stub lent (turn_abort au ledger, TCP fermé) ; re-vérif live post-patch partielle (injection d'entrée morte), couverte par harnais headless — limitation dite explicitement.
- [x] Sessions honnêtes P3 : dot live = handle moteur ouverte ; lignes live / terminée / non clôturée relues depuis le ledger au redémarrage. Passé : captures 02 (5 lignes) + fix-04 + cycle fermeture/relance vérifié (README evidence-e06-s2) ; réserve consignée : pulsation du dot live non capturée (injection d'entrée morte), couverture automatique nominative à la place — comme l'exige AGENTS.md.
- [x] Métrique de tokens : micro-caption « 1 240 tok » en en-tête (+ « · X % du contexte » seulement quand le budget du tier sera chiffré) + totaux par ligne Sessions ; compteur corrigé par l'`usage` réel à `TourFini`. Passé : « 241 tok » en-tête (capture 08, usage serveur réel), totaux par ligne (capture 02), « · X % » masqué par construction (AD-6, calibration fin P3), barre de statut vide (capture 01).
- [x] Mesure de latence LAN consignée au ledger (`ttft_ms`, `tok_s` par tour) ; aucune surface UI de latence inventée en P3. Passé : ttft_ms 65 / tok_s 165 au cat des ledgers réels (README evidence-e06-s1 et -s2) ; zéro surface UI de latence.
- [x] Revue visuelle selon la règle du repo (`AGENTS.md`, 2026-12-17) : captures des six états dans le plan ; revue fonctionnelle (envoyer, annuler, couper le serveur en cours de flux). Passé : revues consignées aux plans S1/S2 ; dossiers evidence-e06-s1 (31 preuves) et evidence-e06-s2 (39 preuves) avec README mappant chaque capture ; revue fonctionnelle en démo build réel (serveur coupé en pleine réponse → erreur typée + Réessayer) ; limitations d'environnement dites explicitement, jamais en silence.

## Boundaries

- Non-goal : boucle tool-calling et ses garde-fous anti-injection (P4 — Annexe A du solution-design) ; gestionnaire multi-sessions au-delà d'une session pilote (P4) ; preview markdown cliquable (P4) ; multimodal images/vidéos (AD-8 différé — voir [deferred-work.md](../../../../deferred-work.md)) ; surface de latence (mesure P6).
- Non-goal : récupération de fichiers projet dans l'assemblage (c'est P4 — pas de structure spéculative en P3).
- Touch point: serveur LM Studio (`/v1/chat/completions` SSE, `stream_options.include_usage`) — consommé par ce epic ; compatibilité à vérifier par curl en première story (Winston/Amelia).
- Touch point: crate `bmad-engine` exposée au sibling `epic-gate-capacite-modele` via le client réutilisable `tour_unique` (décision Sofia 2026-12-21).

## References

- [parent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/initiative-engine-text-chat.md, section Outcome]
- [ux-epic — ux-epic-chat-natif/EXPERIENCE.md (contrat porteur final ; mockups captures des six états)]
- [arch-epic — arch-epic-chat-moteur-texte.md (AD-1..AD-8, seams de stories, ledger, budget, latence)]
- [roster memo — _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/winston-proposition-roster-p3.md (contrat 7 points du sélecteur d'agents, option A validée Gilles — à replier au raffinage)]
- [comp v1 — _bmad-output/prototypes/bmad-studio-native/mockups/captures/chat.png (référence visuelle bulles/suggestions)]
- [solution-design — _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md, sections Proposed solution (bmad-engine) / flux exécution / P3]

## Notes

- Decision: 2026-12-21 — point d'entrée du chat tranché par Gilles : accès depuis le panneau Sessions ; profil agent minimal écarté (vrais profils + table ronde en P6). Voir Decision datée dans l'initiative.
- Decision: 2026-12-21 — découpe et choix validés par Gilles : budget contexte tissé dans ce epic (l'assemblage sous budget est le moteur) ; estimation `ceil(caractères/3)` pour gouverner, `usage` serveur pour dire vrai (AD-6) ; runtime tokio dans engine, UI synchrone en mpsc std (AD-2).
- Decision: 2026-12-21 — verdicts Sally (ux-epic final) et Winston (arch-epic final, AD-1..AD-8 tous `[ADOPTED]` validés Gilles) adoptés comme companions de ce epic.
- Open question: constante de calibration budget (fin P3, ~10 tours réels, Winston) — provisoire 16 384 en place (AD-6) ; non bloquant.
- Open question: source unique de la hue avatar agent (Amelia, build) — non bloquant ; hash déterministe du `code` membre en P3 (memo Winston option A), à confirmer au build.
- Decision: 2026-12-21 — raffinage sans prd-epic : les companions finaux ux-epic-chat-natif (contrat écran complet : géométrie, états, sessions, tokens, microcopy) et arch-epic-chat-moteur-texte (AD-1..AD-8 : seams, SSE, ledger, budget, latence) règlent le comportement de bout en bout ; E06-REQ-01..05 repliés verbatim du run UX ; roster P3 replié selon le memo Winston (option A validée Gilles) ; découpe 2 stories au choix de Sofia (S1 conversation live ∥ S2 sessions+coût), à valider Gilles.
- Decision: 2026-12-22 — clôture de ce epic SUSPENDUE par Gilles : bug de rendu du composer sur texte multi-lignes enveloppé (contrat E06-REQ-01 « Composer multi-ligne » contredit), signalé avec capture par Gilles — ticket `_bmad-output/backlog/bug-composer-chat-deborde-de-son-cadre.md` (P2, cause vraisemblable `bmad-ui/src/chat.rs` lignes comptées explicitement, wrapping visuel ignoré). Vérification indépendante des deux stories déjà rendue favorable (sessions Bionic bc6ee435/bb3744e0) ; les stories 1.1/1.2 restent en review et la clôture (Done when cochés contre preuves, réserve « pulsation dot live » incluse) suivra le correctif + la re-vérification visuelle du composer.
- Clôture vérifiée par Sofia le 2026-12-22 contre les preuves d'implémentation, confirmation utilisateur (« Tu peux clôturer E06 », Gilles) : les 6 « Done when » ci-dessus cochés un par un contre evidence-e06-s1/s2, ledgers réels et commits eb62330 → d6ffae4 ; vérification indépendante des stories en sessions Bionic lecture seule (bb3744e0, verdict favorable). Le bug post-revieu du contrat E06-REQ-01 (composer) a été corrigé 1370cc9 (mesure par galley enveloppée, plafond six lignes + défilement interne, test de régression headless, 84 tests verts, captures avant/après) — ticket backlog accepté done le même jour. Réserve consignée : pulsation du dot live non capturée en revue visuelle (injection d'entrée morte), couverture automatique nominative à la place, comme l'exige AGENTS.md. Travaux différés tracés au deferred-work.md (F6 wayland-data-control, F4 couverture de fonte, E12 newline ledger, Exit-placeholder) ; multimodal AD-8 différé au-delà de P3. Conséquence : la story E07-2.2 (carte verdict aux Réglages) est débloquée — dernier morceau de P3 avant la clôture de l'initiative-engine-text-chat. Rétro de l'epic non lancée — proposition bmad-retrospective valable si Gilles le demande.