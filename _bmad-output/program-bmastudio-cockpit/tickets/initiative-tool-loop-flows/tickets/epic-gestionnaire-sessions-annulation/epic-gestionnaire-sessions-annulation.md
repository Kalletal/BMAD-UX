---
tracker_id: ""
type: epic
title: "Plusieurs sessions tournent en parallèle, chacune annulable, les dots disent la vérité"
parent: initiative-tool-loop-flows
covers: ["INIT-04"]
okrs: []
invariants: ["INV-1", "INV-2", "INV-3"]
sources:
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/initiative-tool-loop-flows.md
  - _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md   # P4 (gestionnaire de sessions concurrentes avec annulation), Annexe A P6 (N sessions concurrentes du gestionnaire « déjà prévue »), flux exécution
companions:
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-boucle-outils-whitelist/arch-epic-boucle-outils-whitelist/arch-epic-boucle-outils-whitelist.md   # contrats moteur partagés (Winston, final 2026-12-22, sous le dossier d'E08) — AD-15 (annulation par tour), AD-18 (clés seules en E08, généralisation UI ici) [ADOPTED] Gilles 2026-12-22
after: [epic-boucle-outils-whitelist]
status: done
refined: true
risk: medium   # généralisation d'un lane éprouvé (E06) ; concurrence bornée par le serving local, débit mesuré en P6
---

# Plusieurs sessions tournent en parallèle, chacune annulable, les dots disent la vérité (P4 — E09)

## Description

Le gestionnaire moteur (`Registre` + `tour()` de `bmad-engine/src/lib.rs`, mono-session depuis E06) passe à N sessions concurrentes : mêmes outils qu'E08, contextes et ledgers JSONL séparés par session, annulation indépendante de chacune. Les dots et le badge Sessions lisent l'état du gestionnaire — un dot par session vivante sur preuve (handle moteur ouverte), jamais de devinette (INV-2) ; `EtatSessions` (`bmad-ui/src/rail.rs`, aujourd'hui `vivante: Option<String>`) passe d'une session vivante à N. C'est le gestionnaire multi-sessions que la table ronde P6 (INIT-06) branche, avec annulation groupée différée là-bas.

## Outcome

Gilles lance deux skills (ou conversations) de front depuis la fenêtre : chacun tourne dans son contexte, l'annulation de l'un ne touche pas l'autre, et le panneau Sessions dit la vérité sur chaque ligne — « en cours » = handle moteur ouverte.

## OKRs

Pas d'OKR numérique en source (`okrs: []`) ; la concurrence réelle est le socle P6, pas une cible mesurée en P4 (débit Qwen4/serving = gate P6).

| ID | Measure | Baseline | Passable | Good | Excellent | How Measured | Owning Stories |
| --- | --- | --- | --- | --- | --- | --- | --- |
| — | Aucun (pas d'OKR en source) | — | N sessions concurrentes chacune annulable, dots honnêtes | idem | idem | Démo build réel + revue visuelle AGENTS.md (dots multiples, annulation croisée) | S1–S3 ; preuve démo concurrence : S3 |

## Invariants

- **INV-1 — Zéro token :** IF aucune action explicite de l'utilisateur, THEN le gestionnaire shall démarrer aucune session ; la concurrence ne crée aucun appel implicite.
- **INV-2 — Jamais de faux vert :** WHEN le panneau affiche « en cours », THEN le dot shall exiger un handle moteur ouverte pour cette session — jamais de devinette.
- **INV-3 — Le filesystem est la base de données :** chaque session shall écrire son propre ledger JSONL en clair sous `_bmad-output/chat/` ; aucune rotation ni purge en P4.

## Requirements

<!-- Dérivées 2026-12-22 au raffinage E09 des contrats adoptés : arch-epic AD-15 (annulation par tour) / AD-18 (clés seules dès E08, généralisation UI ici, sans redesign moteur) / AD-19 (glu testable) [ADOPTED], solution-design P4 + Annexe A P6 + flux exécution, précédent E06 (dot = handle moteur ouverte, relâchement honnête Q1a), Done when existants. Le HOW vit dans les companions ; ces lignes dirent le WHAT observable. -->

- **E09-REQ-01 — N sessions concurrentes :** le moteur shall exécuter N sessions concurrentes, chacune avec son contexte, son historique et son ledger JSONL séparés.
- **E09-REQ-02 — Annulation sans contamination :** WHEN une session est annulée, THEN le moteur shall laisser les autres sessions tourner — leurs fils et ledgers intacts.
- **E09-REQ-03 — Annulation clé par session :** le moteur shall poser le signal d'annulation que sur le tour courant de la session visée — aucun signal ne fuit vers une autre session.
- **E09-REQ-04 — Annulation à tout pas sous concurrence :** WHEN deux sessions tournent en parallèle, THEN chaque annulation shall rester efficace à tout pas de son tour avec partiel honnête.
- **E09-REQ-05 — Machinerie E08 héritée :** chaque session concurrente shall exécuter ses tours porteurs d'outils par la boucle E08 — aucun chemin d'exécution neuf ni dupliqué.
- **E09-REQ-06 — Zéro appel implicite sous concurrence :** le moteur shall lancer chaque session concurrente uniquement sur geste explicite de Gilles — jamais via une autre session.
- **E09-REQ-07 — EtatSessions à N :** le panneau Sessions shall suivre N sessions vivantes par clé — plus de clé pilote unique dans l'état affiché.
- **E09-REQ-08 — Un dot par preuve :** le dot d'une ligne Sessions shall s'allumer uniquement si cette session détient un handle moteur ouverte — jamais la vivacité d'une autre.
- **E09-REQ-09 — Badge fidèle au gestionnaire :** le dot et l'astuce du rail Sessions shall refléter le comptage des sessions vivantes (wording figé V9) — handles ouverts seulement, jamais en déviation du panneau.
- **E09-REQ-10 — Relâchement honnête :** WHEN le dernier tour d'une session s'achève, s'annule ou échoue, THEN son dot shall s'éteindre sur preuve — rescan frais par clé.
- **E09-REQ-11 — Reprise par clé :** WHEN Gilles reprend une ligne Sessions, THEN le moteur shall reprendre le ledger de cette ligne — jamais celui d'une autre session.
- **E09-REQ-12 — Chat lié à sa session :** le panneau chat shall afficher que le fil de la session pour laquelle il est ouvert — les événements des autres sessions n'y arrivent jamais.
- **E09-REQ-13 — Démo concurrence :** Gilles shall pouvoir lancer deux sessions de front depuis la fenêtre, chacune portant des tours d'outils E08 — l'une annulable sans toucher l'autre.

## Story Coverage Matrix

| Story | Chunky Vertical Slice | Requirements Covered | Binding Invariants | OKRs Moved |
| --- | --- | --- | --- | --- |
| **S1** | Concurrence moteur prouvée : deux tours porteurs d'outils E08 en parallèle, annulation croisée indépendante, fils et ledgers intacts (AD-15/AD-18 hérités, même lane lib.rs) | E09-REQ-01 à E09-REQ-06 | INV-1, INV-3 | — |
| **S2** | Panneau Sessions honnête à N : dots par preuve, mapping/rescan/reprise par clé, chat lié à sa session (AD-18 généralisation UI, AD-19 glu testable) | E09-REQ-07 à E09-REQ-12 | INV-1, INV-2, INV-3 | — |
| **S3** | Démo concurrence hitl : Gilles lance deux sessions de front, annule l'une pendant que l'autre tourne — dots multiples + annulation croisée vus live, revue visuelle AGENTS.md | E09-REQ-13 | INV-1, INV-2, INV-3 | — |

## Done when

- [ ] Le moteur exécute N sessions concurrentes (contextes et ledgers séparés), chacune annulable indépendamment — annuler l'une ne touche ni l'autre ni sa ledger ; l'annulation par tour d'E08 (EC-1 : watch/epoch par tour) tient sous concurrence.
- [ ] Dots et badge Sessions lisent l'état du gestionnaire : `EtatSessions` passe à N sessions vivantes, un dot par preuve (handle ouverte), badge cohérent — INV-2 vérifiée en démo (deux sessions live, une annulée).
- [ ] Handoff P6 lisible des deux côtés : l'état du gestionnaire est celui sur lequel la table ronde INIT-06 se branche (annulation groupée et vues parallèles hors périmètre P4) — ligne consignée aux Notes de l'initiative (2026-12-22).
- [ ] Revue visuelle selon la règle du repo (`AGENTS.md`, 2026-12-17) : captures des dots multiples et de l'annulation croisée dans le plan du ticket.

## Boundaries

- Non-goal : vues parallèles en table ronde + annulation groupée — P6 (INIT-06) ; mesure de débit Qwen4/serving avant promesse de latence — gate P6.
- Non-goal : scroll du panneau Sessions au-delà du viewport (lot dette AI-8, déferré — non porté par la Decision: 2026-12-22 de l'initiative) ; rotation/purge des ledgers (INV-3).
- Touch point: panneau Sessions (`bmad-ui/src/rail.rs`) — l'état du gestionnaire y est affiché ; owner: epic-gestionnaire-sessions-annulation (la palette Ctrl+K du même fichier appartient à epic-surfaces-p4, en aval).

## References

- [parent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/initiative-tool-loop-flows.md, Description + Boundaries]
- [contract — _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md, Proposed solution (gestionnaire de sessions concurrentes) + Annexe A P6 + Rollout P4]
- [precedent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/epic-chat-streaming-fenetre.md (E06 : dot = handle moteur ouverte, relâchement honnête Q1a)]

## Notes

- Decision: 2026-12-22 — ce epic porte le handoff inter-initiative vers INIT-06 : la solution-design P6 dit « N sessions concurrentes **du gestionnaire (déjà prévue)** » — le gestionnaire est construit ici (P4), la table ronde s'y branche en P6.
- Decision: 2026-12-22 — `after` epic-boucle-outils-whitelist ratifié par Gilles (« oui ») : le gestionnaire spawn et annule des tours porteurs d'outils via exactement la machinerie rendue robuste là (EC-1, AE-4) et la glu extraite (AI-9) — même lane `bmad-engine/src/lib.rs`.
- Decision: 2026-12-22 — contrats moteur partagés adoptés (arch-epic E08, AD-9..AD-20 [ADOPTED] Gilles « Je valide ») : **AD-18 cadre ce epic** — le moteur est construit en clés seules dès E08 (aucun état « session courante » global, `Registre` en `HashMap` par clé), chaque tour = tâche autonome (watch AD-15, verrou, historique, ledger) ; ce epic porte la généralisation UI (`EtatSessions` → N, `rail.rs`) sans redesign moteur attendu. Companion sous le dossier d'E08, référencé ici.
- Decision: 2026-12-22 — raffinage E09 livré (chat dédié) et approuvé par Gilles (« oui ») : 13 exigences EARS `E09-REQ-01..13` dérivées des contrats adoptés (AD-15/AD-18/AD-19, précédent E06 dot = preuve), `refined: true` ; découpe en 3 stories approuvée (S1 preuve moteur ∥ S2 panneau Sessions à N, S3 démo concurrence hitl) ; assumptions du memlog portées (geste d'annulation = « ■ Arrêter » figé, N sans borne numérique en P4, reprise par clé = véracité) + 1 open question non bloquante (astuce/badge du rail sous N) ; drafts `tickets/` — détaillage après ce commit ; checks : status/trace clean (13/13), spec_lint 0 finding.
- Decision: 2026-12-22 — Détaillage E09 approuvé par Gilles (« oui ») : les 3 Refined Stories validées (`refined: true`) ; open question « astuce/badge du rail sous N » maintenue non bloquante (à trancher avant le build d'E09) ; assumption démo : les deux sessions sont choisies par Gilles au geste ; correction d'adoption : `bmad-ui/src/pont.rs` ajouté au context de S2 (livré depuis par E08 S2) ; trace clean, spec_lint 0 finding.
- Decision: 2026-12-22 — open question « astuce/badge du rail sous N » tranchée par Gilles : **option B — wording compté** (le boolean figé E06 cède la place à un comptage honnête des sessions vivantes). Microcopy + rendu sous contrat Sally (addendum V9 au run ux-epic-surfaces-p4, run à lancer) ; repli dans `E09-REQ-09` + story S2 après verdict [ADOPTED] ; INV-2 tient : le compte ne dénombre que les sessions à handle moteur ouverte.
- Decision: 2026-12-22 — addendum V9 (badge/astuce comptés du rail Sessions) livré par Sally et [ADOPTED] par Gilles (« Ok, alors je valide ») : **repli fait** — E09-REQ-09 exige le comptage (astuce comptée, wording figé V9, handles ouverts seulement, jamais en déviation du panneau) ; story S2 : clause « Wording figé V9 » (f(0)/f(1)/f(N≥2)) + verify (astuce_sessions(n) pure, pas de plafond, aucune queue au rail) ; contrat complet au run ux-epic-surfaces-p4 (section « Sessions vivantes à N », 4 captures sessions-n0/n1/n3/grand).
- Decision: 2026-12-24 — E09 `epic-gestionnaire-sessions-annulation` fermée : S1/S2 adoptées par Gilles (« oui »), mark done — 3/3 stories done ; S3 acceptée la veille par la voie (a) (preuve partielle actée, écarts repliés backlog ids 9/10/11 + notes plans) ; conteneur passé `status: done` ; Done when : N sessions concurrentes annulables prouvées (S1), dots/badge à N sur preuve (S2), handoff P6 consigné, démo concurrence live partielle (cross ledger t14, K3a écran couvert par tests + E06) — réserve honnête actée à l'acceptation S3 ; gate E10 + E11 ouverts.