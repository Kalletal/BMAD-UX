---
tracker_id: ""   # with remote (url): set at publish on a tracker; cut on the repo store
type: program
title: "Gilles pilote et exécute ses agents BMad depuis un cockpit Rust natif mono-fenêtre"
parent: ""   # parent program or initiative folder name; cut on a top-level container
covers: ["INIT-01", "INIT-02", "INIT-03", "INIT-04", "INIT-05", "INIT-06"]
okrs: []
sources:
  - _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md   # doc v2.0.0 final (validé Gilles 2026-12-16) — source unique de ce slicing
  - _bmad-output/prototypes/bmad-studio-native/handoff-winston-v2.md                      # handoff UX v2 → Winston (contrats gelés)
  - _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md                              # experience spine v2 natif — gagne sur les autres docs en conflit surface
  - _bmad-output/prototypes/bmad-studio-native/ux-quick-bmastudio-rust-native.md          # spec UX complète v2 (final)
  - _bmad-output/prototypes/bmad-studio-native/mcp-settings-spec.md                       # contrat clos écran MCP (stdio local, sélection par session persistée)
  - _bmad-output/solution-design-bmastudio-cockpit/sally-brief-connexion-inference.md     # brief one-page UX Sally — contrat connexion inférence figé
  - _bmad-output/prototypes/bmad-studio/DESIGN.md                                         # tokens visuels transplantsés tels quels dans le moteur natif
companions: []
after: []
risk: high   # poste d'effort n°1 = bmad-engine (périmètre grossi par D-1) ; sensation face-pop non prouvée avant le gate P1
---

<!-- Container contract: hold only the reconciled contract — Outcome, OKRs, verbatim Capabilities (`INIT-01..`, `CAP-N`, `E01..`), EARS Invariants, `Done when`, Boundaries, typed `References`, and `Notes`. Keep full PRD prose, journeys, and architecture backlinked in `sources:` or `companions:`. -->

# BMAStudio — Cockpit BMAD full Rust natif (egui)

## Description

BMAStudio est un cockpit plein écran mono-fenêtre qui lit un projet BMAD sur le disque (`_bmad/`, `.agents/skills/`, `_bmad-output/**`) et exécute lui-même les agents via `bmad-engine` (harness intégré, décision D-1), sans aucune WebView shippée : chrome 100 % app-drawn dans egui/eframe (décision 3, validée Gilles 2026-12-16). Ce programme porte le slicing du doc v2.0.0 en six initiatives capacités — les phases P1–P6 du doc ne sont pas découpées comme telles : elles donnent l'ordre de build et les critères de sortie, jamais des conteneurs (le lot d'idiomes natifs vit dans INIT-01, le gate face-pop bloque toutes les vues).

## Outcome

Gilles ouvre une seule fenêtre Rust native, voit son projet BMad vivant sur disque, parle à ses agents locaux en streaming et leur laisse exécuter de vrais flux — sans token involontaire ni faux statut vert.

## OKRs

Pas d'OKR dans la source (doc v2.0.0). Les critères de sortie des phases P1–P6 du doc tiennent lieu de cibles vérifiables ; chaque initiative hérite du sien via `Done when`. Voir Notes (`Decision:` 2026-12-16).

| ID | Measure | Baseline | Passable | Good | Excellent | How Measured | Owning Children |
| --- | --- | --- | --- | --- | --- | --- | --- |
| — | Aucun (pas d'OKR en source) | — | Critères de sortie P1–P6 du doc v2.0.0 | idem | idem | `tickets.py status` / gates par initiative | voir Capabilities |

## Capabilities

<!-- IDs INIT-01.. mintés par ce slicing (pas d'Initiative Map amont) ; mapping phase → capacité tracé en Notes. -->

| ID | Capability / Workstream | Owning Children | OKRs Moved |
| --- | --- | --- | --- |
| INIT-01 | Premier skill vivant — workspace 4 crates, fixtures, parser skills, watch, catalogue bout en bout + premier lot d'idiomes natifs (~1 sem.) et gate sensoriel face-pop (P1) | initiative-first-live-skill | — |
| INIT-02 | Cockpit pilotable — rail 64 px, Sprint/Kanban, ticket tree, Documents, Sessions en overlays intra-fenêtre ; Réglages flottant (onglet Serveur d'inférence contrat figé Sally) ; dégradation watcher visible ; nav clavier complète (P2) | initiative-native-views | — |
| INIT-03 | Parler au modèle — `bmad-engine` v1 : chat streaming sans outils, budget contexte mesuré, gate capacité Qwen4 avant configuration (P3) | initiative-engine-text-chat | — |
| INIT-04 | Le moteur exécute un vrai flux BMAD — boucle tool-calling whitelist (Annexe A cœur), gestionnaire multi-sessions + annulation, preview markdown, Ctrl+K sur données réelles (P4) | initiative-tool-loop-flows | — |
| INIT-05 | Externes gategardés — client MCP stdio (`rmcp`) avec chips d'outils par session à défaut persisté ; switch SearXNG éteint par défaut ; garde-fou anti-injection dur (P5) | initiative-gated-externals | — |
| INIT-06 | Table ronde parallèle réelle — N sessions concurrentes, vues parallèles ≤ 12 sièges, annulation groupée ; mesure débit Qwen4 avant toute promesse de latence (P6, déferrable) | initiative-parallel-roundtable | — |

## Invariants

Repris verbatim du doc v2.0.0 ; EXPERIENCE.md v2 gagne en conflit surface (doc C-1).

- **INV-1 — Zéro token involontaire :** le cockpit ne consomme aucun jeton sans action explicite de l'utilisateur ; l'exécution vit derrière le bouton « Parler à X » ; le ping `/v1/models` est gratuit et n'enfreint pas ce principe.
- **INV-2 — Jamais de faux vert :** un statut « en cours » exige une preuve (session moteur vivante, endpoint joignable) ; sinon « —/offline ».
- **INV-3 — Le filesystem est la base de données :** `_bmad/`, `.agents/skills/`, `_bmad-output/**` sont parsés directement, jamais recopiés dans un store interne.

## Done when

- [x] INIT-01 : un skill affiché depuis le vrai disque dans une fenêtre egui ; idiomes chrome P1 fonctionnels ; Gilles valide la sensation du face-pop sur build réel (échec → repli slint avant toute vue) — clos 2026-12-19 : initiative-first-live-skill done, preuves evidence-e02-req01/05/06 + gate P1 passé (pas de repli slint).
- [x] INIT-02 : 5 vues live + dégradation watcher visible dans la barre de statut ; navigation clavier complète (Ctrl+K, Ctrl+B, Esc, focus ring). — clos 2026-12-26 (bookkeeping mandat) : initiative-native-views done ; vues live visibles sur les captures E13 S2/S3 (`evidence-e13-s2-switch-web/`, `evidence-e13-s3-recherche-web/` : rail, overlays Sessions/chat, Réglages flottant, barre « Watcher actif — données du … »).
- [x] INIT-03 : conversation fluide dans la fenêtre contre LM Studio, annulation fonctionnelle ; gate capacité passé avant configuration du modèle. — clos 2026-12-26 (bookkeeping mandat) : initiative-engine-text-chat done ; tour live réel en E13 S3 (modèle qwen4-35b-a3b, `usage`/`ttft_ms` au ledger, streaming observable captures 07→21) ; gate capacité passé antérieurement (série E03).
- [x] INIT-04 : un skill exécute ses scripts et écrit ses artefacts dans `_bmad-output/`, vus live par le watch. — clos 2026-12-26 (bookkeeping mandat) : initiative-tool-loop-flows done ; boucle tool-calling whitelist exécutée live en E12/E13 (`tool_call`/`tool_result` au ledger, V8 approbation E13 S3 captures 13/16) ; artefacts `_bmad-output/**` vus live par le watch (barre statut « Watcher actif »).
- [x] INIT-05 : un serveur MCP stdio ajouté apporte ses outils filtrés à une session, défaut persistant au redémarrage ; recherche web testée derrière activation explicite du switch SearXNG. — clos 2026-12-26 (bookkeeping mandat) : initiative-gated-externals CLOS (E12 `epic-mcp-stdio` rétro accepted-with-open-items + preuve hitl défaut-survit-redémarrage `evidence-e12-s3-seuil-outils/` ; E13 `epic-recherche-web` rétro accepted-with-open-items + preuve hitl S3 `evidence-e13-s3-recherche-web/` — recherche web testée derrière activation explicite, AC INIT-05).
- [ ] INIT-06 (si reprise) : deux agents en concurrence, dots pulsants indépendants, annulation globale fonctionnelle — débit mesuré avant engagement de latence.

## Boundaries

- Non-goal (hors périmètre même après P6 sans nouvelle décision) : agents sur d'autres machines ; écriture hors racine projet ; outil shell générique ; MCP distant avec auth et marketplace de serveurs.
- Non-goal v2.x initial : analytics de latence, multi-serveurs d'inférence, thème light (ASSUMPTION abandonné — dark-first).
- Touch point: serveur LM Studio du PC fixe (`/v1/models`, `/v1/chat/completions` SSE, function-calling Qwen4) — consommé par initiative-engine-text-chat puis tool-loop-flows.
- Touch point: `uv run _bmad/scripts/*.py` (scripts BMad existants) — consommé par initiative-tool-loop-flows via la whitelist Annexe A.
- Touch point: instance SearXNG configurée par Gilles (opt-in, éteinte par défaut) — consommée par initiative-gated-externals.

## References

- [solution-design — _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md, sections Proposed solution / Rollout and risks / Cost and effort / Annexe A]
- [ux-system — _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md (spine v2 natif — gagne en conflit surface)]
- [contract — _bmad-output/prototypes/bmad-studio-native/mcp-settings-spec.md (status final, écran MCP)]
- [companion — _bmad-output/solution-design-bmastudio-cockpit/sally-brief-connexion-inference.md (contrat connexion inférence figé)]
- [design tokens — _bmad-output/prototypes/bmad-studio/DESIGN.md]

## Notes

- Decision: 2026-12-16 — les estimations v1 « Tauri + HTML » sont mortes ; re-chiffrage Sofia (slicing) : idiomes P1 ≈ 1 semaine et vues natives ≈ 2 semaines (chiffres actés Gilles), moteur texte ≈ 2,5–3 sem., boucle outils ≈ 3–4 sem., externes ≈ 2 sem., parallèle ≈ 1,5–2 sem. ; total solo ≈ 13–15 semaines, à re-calibrer aux gates.
- Decision: 2026-12-16 — le lot d'idiomes natifs reste dans initiative-first-live-skill (gate sensoriel en tête de file) et bloque `after` toutes les initiatives à vues ; approuvé par Gilles.
- Decision: 2026-12-16 — P6 gardée comme dernière initiative, marquée déferrable : la mesure de débit Qwen4/serving est un gate, pas une feature différable en cours de route ; approuvé par Gilles.
- Assumption: IDs INIT-01.. mintés à ce slicing (pas d'Initiative Map PRD amont) ; mapping phases P1–P6 → capacités tracé dans Capabilities. Phases jamais découpées comme conteneurs.
- Open question: thème light conservé ou abandonné en v2 natif (ASSUMPTION doc : abandonné, dark-first) — Gilles, avant INIT-02, non bloquant.
- Parked: evolution multi-viewport (vraies fenêtres OS détachables) — écarté 2026-12-16 au profit des overlays intra-fenêtre ; réouverture sur besoin réel seulement.
- Decision: 2026-12-27 — AD-26 [ACCEPTED] (bootstrap BMad à la création) étend le périmètre hors du slicing v2.0.0 : epic autonome **E15** `_bmad-output/epic-bootstrap-projet-neuf/` à la racine des sorties — le programme range des initiatives (toutes closes ou différées) ; la table Capabilities INIT-01..06 reste intacte. Pointeur daté consigné ici pour que l'arbre ne soit pas surpris d'un conteneur hors programme ; ordre S1 → S2 ; validation visuelle hitl par ticket (règle AGENTS.md).
- Decision: 2026-12-28 — intégration du module GDS : véhicule choisi par Gilles = un **wizard d'ouverture** au choix du module à la création (**BMAD / GDS**), **apparaissant quand aucun projet n'est ouvert/mémorisé** (remplace le sélecteur de répertoire dans ce cas), séquence **après E15**. E15 reste livré tel que validé ; revisit condition GDS v7 inchangée. Détail, open questions et déclenchement du run UX Sally : entrée « Intégration du module Game Dev Studio (GDS) » de `deferred-work.md`.