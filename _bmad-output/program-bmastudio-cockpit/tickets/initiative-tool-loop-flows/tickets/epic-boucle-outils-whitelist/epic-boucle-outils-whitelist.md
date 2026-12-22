---
tracker_id: ""
type: epic
title: "Le modèle appelle des outils, le moteur les exécute dans la whitelist"
parent: initiative-tool-loop-flows
covers: ["INIT-04"]
okrs: []
invariants: ["INV-1", "INV-2", "INV-3"]
sources:
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/initiative-tool-loop-flows.md
  - _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md   # P4, Annexe A cœur (whitelist), Operational and security posture, flux exécution d'un agent
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/epic-chat-streaming-fenetre-retrospective.md   # risques fix-now portés : AE-3, AE-4, EC-1 (+AE-5/VF-8), VF-1/2 (AI-9)
companions:
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-boucle-outils-whitelist/arch-epic-boucle-outils-whitelist/arch-epic-boucle-outils-whitelist.md   # contrat moteur E08/E09 (Winston, final 2026-12-22) — AD-9..AD-20 [ADOPTED] Gilles : seams de dispatch, garde-fous, événements/ledger, robustesse AE-3/AE-4/EC-1, glu AI-9, budget sous outils
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/arch-epic-chat-moteur-texte/arch-epic-chat-moteur-texte.md   # précédents de seams réutilisés : AD-2 (runtime), AD-3 (annulation), AD-4 (ledger), AD-6 (budget) + cablage tools[] livré par E07
after: []
refined: false
risk: high   # exécution réelle = seule surface à risque ; garde-fous durs non négociables
---

# Le modèle appelle des outils, le moteur les exécute dans la whitelist (P4 — E08)

## Description

Boucle tool-calling bornée sur la whitelist Annexe A cœur : `read_file`/`glob` (racine projet, garde de taille), `write_artifact` (`_bmad-output/**` uniquement), `run_script` (`uv run _bmad/scripts/*.py` + scripts des modules, arguments validés par schéma), `update_state` (états tickets + ledger sessions, chemins whitelistés). Réutilise le cablage tool-calling déjà livré par E07 (`ToolSpecWire`, `ToolCallDeltaWire`, `fusionner_tool_calls` dans `bmad-core/src/wire.rs`). Garde-fous durs : jamais d'outil shell générique, aucune concaténation de commande depuis le modèle ou l'UI, écriture confinée à la racine projet, toute sortie destructrice passe un bouton explicite de l'utilisateur. Porte la robustesse rétro E06 sur le même lane moteur : AE-3 (session morte à vie après `ledger_inaccessible`), AE-4 (phase connexion bornée `timeout_s` et annulable avant le flux), EC-1 (course annulation/prologue — watch ou epoch par tour), AI-9 (glu extraite de `main.rs` en modules testables, claims gardés par tests).

## Outcome

Gilles lance un skill BMad pilote depuis la fenêtre : le modèle appelle des outils, le moteur les exécute dans la whitelist, les artefacts atterrissent dans `_bmad-output/` vus live par le watch (snapshot vN+1) — tout appel hors whitelist est refusé, jamais exécuté.

## OKRs

Pas d'OKR numérique en source (`okrs: []`) ; critère de sortie P4 du doc v2.0.0 tient lieu de cible.

| ID | Measure | Baseline | Passable | Good | Excellent | How Measured | Owning Stories |
| --- | --- | --- | --- | --- | --- | --- | --- |
| — | Aucun (pas d'OKR en source) | — | Un skill exécute ses scripts et écrit ses artefacts dans `_bmad-output/`, vus live par le watch | idem | idem | Démo build réel + revue visuelle AGENTS.md + tests de garde-fous | au raffinage |

## Invariants

- **INV-1 — Zéro token :** IF aucune action explicite de l'utilisateur, THEN le moteur shall émettre aucun appel modèle ni aucun appel d'outil.
- **INV-2 — Jamais de faux vert :** WHEN l'UI affiche une exécution, THEN la preuve shall être session vivante, fichier sur disque ou snapshot vN — sinon « —/offline ».
- **INV-3 — Le filesystem est la base de données :** le moteur shall écrire ledgers et artefacts directement sur disque (`_bmad-output/`), jamais dans un store interne.

## Done when

- [ ] Boucle bornée prouvée : le modèle requiert un outil, le moteur valide (chemin + schéma) puis exécute, rend le résultat, la boucle reprend ; hors whitelist (shell générique, chemin hors racine, écriture hors `_bmad-output/**`, concaténation de commande) = refus typé tracé au ledger, jamais exécuté — gardé par tests.
- [ ] `run_script` n'exécute que `uv run` sur les scripts whitelistés à arguments validés par schéma ; `update_state` ne touche que les chemins whitelistés (états tickets + ledger sessions).
- [ ] Toute sortie destructrice passe un bouton explicite de l'utilisateur ; « every command leaves as text » — aucune commande jamais concaténée depuis le modèle ou l'UI.
- [ ] Flux pilote bout en bout : le skill exécute ses scripts et écrit ses artefacts dans `_bmad-output/`, vus live par le watch (snapshot vN+1, barre de statut qui répond) — Done when INIT-04 du programme.
- [ ] Robustesse rétro E06 livrée et testée : AE-3 (session réutilisable après `ledger_inaccessible`, plus de mort à vie), AE-4 (phase connexion sous `timeout_s`, `Annuler` efficace avant le flux), EC-1 (annulation par tour jamais écrasée par le prologue), AI-9 (glu extraite testable, chaque commentaire de garantie gardé par un test ou reformulé).
- [ ] Revue visuelle selon la règle du repo (`AGENTS.md`, 2026-12-17) : captures dans le plan du ticket, écart visuel consigné comme finding daté et localisé.

## Boundaries

- Non-goal : outils externes gategardés (client MCP stdio `rmcp`, recherche web SearXNG) — P5 ; vues parallèles + annulation groupée — P6 ; lot dette AI-8 de la rétro E06 ; multimodal images/vidéos (AD-8).
- Non-goal : affichage de l'activité des outils dans le chat (bulles/chips) — arbitré 2026-12-22 (V6 [ADOPTED], run `ux-epic-surfaces-p4`) : **watch seul en P4** (dot Sessions + fraîcheur barre de statut + Documents vN+1) ; chips = slice différé nommé P5, critères de promotion : contrat d'événements moteur livré + usage réel montrant que le silence gêne. Les événements `OutilAppele`/`OutilTermine` existent dès E08 (AD-14), `chat::appliquer` les ignore.
- Touch point: serveur LM Studio (`/v1/chat/completions` SSE avec `tools[]`) — consommé par ce epic ; owner: epic-boucle-outils-whitelist.
- Touch point: `uv run _bmad/scripts/*.py` (+ scripts des modules) — consommé par `run_script` (Annexe A cœur) ; owner: epic-boucle-outils-whitelist.
- Touch point: snapshots vN du watch (bmad-watch, livré E03) — consommés par la preuve bout-en-bout ; owner: epic-boucle-outils-whitelist.

## References

- [parent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/initiative-tool-loop-flows.md, Outcome + Boundaries]
- [contract — _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md, Annexe A (cœur P4) + Operational and security posture]
- [solution-design — section Rollout and risks, P4 (contenu + critère de sortie)]
- [retro — _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/epic-chat-streaming-fenetre-retrospective.md, Action items AI-3/AI-4/AI-5/AI-9]
- [arch-epic — _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/arch-epic-chat-moteur-texte/arch-epic-chat-moteur-texte.md (AD-2/AD-3/AD-4/AD-6 — seams moteur réutilisés)]

## Notes

- Decision: 2026-12-22 — découpe en 3 épopées ratifiée par Gilles (« oui ») : INIT-04 composite (boucle + gestionnaire + surfaces), précédent INIT-03 → E06 ∥ E07 (Decision: 2026-12-21) ; chaîne sérielle E08 → E09 → E10 réglant les lanes partagées (`bmad-engine/src/lib.rs`, `bmad-ui/src/rail.rs`, `chat.rs`, `main.rs`) ; maison unique de la décision partagée AI-9 = ce epic (premier `[[epic]]`), E09/E10 attendent via leurs `after`.
- Decision: 2026-12-22 — affichage de l'activité des outils dans le chat tranché par le run Sally (V6 [ADOPTED], « Je valide » Gilles) : **watch seul en P4**, aucune bulle/chip ; chips = slice différé nommé P5 avec critères de promotion. Boundaries mis à jour en conséquence.
- Decision: 2026-12-22 — run `arch-epic` Winston livré et adopté : AD-9..AD-20 **[ADOPTED]** par Gilles (« Je valide »), sans modification, dont l'interprétation `update_state` d'AD-13 (mutation via `tickets.py mark` médiatisé par le moteur + approbation explicite ; écriture directe du ledger par le modèle exclue — AD-4). Document en `companions:` ; E09 le référence pour AD-15/AD-18.
- Decision: 2026-12-22 — gap constaté à l'adoption : la **surface du bouton d'approbation destructrice** (`ApprobationRequise` → rendu UI) n'est contractée par aucun run (Winston la confie à Sally ; le run `ux-epic-surfaces-p4`, livré en parallèle, ne la couvre pas). Addendum **V8** au run Sally proposé (bandeau/bulle/modal, wording, état en attente, pile Esc + règle d'or) — en attente de lancement. Le mécanisme moteur (AD-13) est acté ; la story E08 « sortie destructrice » marque l'inconnu surface jusqu'à V8.
- Note: routage du one-liner AI-6 au raffinage (AD-19) — fondu dans la story de glu : extraction `bmad-ui/src/pont.rs`, `predicat_rescan` gagne `TourAnnule`/`TourErreur` + assertion de fraîcheur.