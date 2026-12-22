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
refined: false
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
| — | Aucun (pas d'OKR en source) | — | N sessions concurrentes chacune annulable, dots honnêtes | idem | idem | Démo build réel + revue visuelle AGENTS.md (dots multiples, annulation croisée) | au raffinage |

## Invariants

- **INV-1 — Zéro token :** IF aucune action explicite de l'utilisateur, THEN le gestionnaire shall démarrer aucune session ; la concurrence ne crée aucun appel implicite.
- **INV-2 — Jamais de faux vert :** WHEN le panneau affiche « en cours », THEN le dot shall exiger un handle moteur ouverte pour cette session — jamais de devinette.
- **INV-3 — Le filesystem est la base de données :** chaque session shall écrire son propre ledger JSONL en clair sous `_bmad-output/chat/` ; aucune rotation ni purge en P4.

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