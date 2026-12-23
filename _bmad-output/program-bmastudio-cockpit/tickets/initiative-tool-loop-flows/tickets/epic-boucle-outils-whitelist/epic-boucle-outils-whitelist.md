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
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/EXPERIENCE.md   # surfaces P4 (Sally) — V6 [ADOPTED] watch seul (S3), addendum V8 approbation (S4, verdict [ADOPTED]) ; compagnon partagé d'E10
after: []
status: done
refined: true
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
| — | Aucun (pas d'OKR en source) | — | Un skill exécute ses scripts et écrit ses artefacts dans `_bmad-output/`, vus live par le watch | idem | idem | Démo build réel + revue visuelle AGENTS.md + tests de garde-fous | S1–S5 ; preuve bout en bout : S5 |

## Invariants

- **INV-1 — Zéro token :** IF aucune action explicite de l'utilisateur, THEN le moteur shall émettre aucun appel modèle ni aucun appel d'outil.
- **INV-2 — Jamais de faux vert :** WHEN l'UI affiche une exécution, THEN la preuve shall être session vivante, fichier sur disque ou snapshot vN — sinon « —/offline ».
- **INV-3 — Le filesystem est la base de données :** le moteur shall écrire ledgers et artefacts directement sur disque (`_bmad-output/`), jamais dans un store interne.

## Requirements

<!-- Dérivées 2026-12-22 au raffinage E08 des contrats adoptés : arch-epic AD-9..AD-20 [ADOPTED], run Sally V6 [ADOPTED] + addendum V8 [ADOPTED], solution-design Annexe A + posture, rétro E06 fix-now. Le HOW vit dans les companions ; ces lignes dirent le WHAT observable. -->

- **E08-REQ-01 — Tour borné :** WHEN un geste explicite lance un tour, THEN le moteur shall mener appels modèle internes et exécutions d'outils bornés jusqu'au texte final ou arrêt typé.
- **E08-REQ-02 — Zéro outil involontaire :** le moteur shall exclure tout appel d'outil hors d'un tour lancé par geste explicite — aucune commande UI ni reprise n'exécute d'outil.
- **E08-REQ-03 — Whitelist fermée :** le moteur shall exposer au modèle uniquement read_file, glob, write_artifact, run_script et update_state — jamais d'outil shell générique.
- **E08-REQ-04 — Chemin hors racine :** IF un chemin d'appel résout hors de la racine projet, THEN le moteur shall refuser typé `hors_racine`, tracer au ledger, jamais exécuter.
- **E08-REQ-05 — Écriture confinée :** IF write_artifact cible hors `_bmad-output/**`, THEN le moteur shall refuser typé `hors_whitelist_ecriture`, tracer au ledger, jamais exécuté.
- **E08-REQ-06 — Schéma typé :** le moteur shall valider chaque appel par struct d'arguments typée avant exécution — champs inconnus ou schéma invalide = refus typé tracé.
- **E08-REQ-07 — argv, jamais shell :** le moteur shall exécuter run_script uniquement en `uv run` sur scripts whitelistés, argv array validé — aucune chaîne shell concaténée par le modèle ni l'UI.
- **E08-REQ-08 — Mutation interdite par script :** IF run_script vise une mutation (sous-commandes tickets.py hors lecture comprises), THEN le moteur shall refuser `mutation_interdite`, tracer au ledger.
- **E08-REQ-09 — Refus retourné au modèle :** WHEN un garde-fou refuse un appel, THEN le moteur shall rendre le refus typé au modèle comme résultat d'outil — jamais un silence.
- **E08-REQ-10 — Plafonds honnêtes :** le moteur shall borner lectures, glob et sorties de scripts, avec marqueur explicite de troncature — jamais silencieuse.
- **E08-REQ-11 — Borne d'appels par tour :** WHEN un tour dépasse sa borne d'appels d'outils (16, valeur de travail), THEN le moteur shall s'arrêter typé `limite_outils`, tracer au ledger.
- **E08-REQ-12 — Budget sous outils :** le moteur shall vérifier à chaque appel interne le budget 16 384 du fil complet, échanges outils en vol conservés entiers — sinon arrêt typé `budget`.
- **E08-REQ-13 — Usage cumulé honnête :** WHEN un tour finit, THEN le ledger shall porter l'usage cumulé et le nombre d'appels de tous ses appels internes — compteur UI inchangé (completion seule).
- **E08-REQ-14 — Sortie destructrice sous approbation :** WHEN write_artifact vise une cible existante ou update_state est appelé, THEN le moteur shall suspendre le tour et attendre la décision explicite de Gilles.
- **E08-REQ-15 — Refus d'approbation rendu :** WHEN Gilles refuse une sortie destructrice, THEN le moteur shall rendre au modèle un résultat typé « refusé » et reprendre le tour sous les mêmes bornes.
- **E08-REQ-16 — Attente annulable, sans minuteur :** WHEN l'attente d'approbation est annulée, THEN le moteur shall acquitter le tour avec son partiel — l'annulation est la seule sortie, aucun minuteur automatique.
- **E08-REQ-17 — update_state médiatisé :** le moteur shall médiatiser update_state via `tickets.py mark` + approbation explicite ; le modèle n'écrit jamais directement le ledger de session.
- **E08-REQ-18 — Non destructeur sans friction :** le moteur shall exécuter sans approbation lectures, scripts whitelistés et write_artifact sur fichier neuf.
- **E08-REQ-19 — Trace ledger corrélée :** le moteur shall tracer chaque appel soumis en tool_call + tool_result corrélés (tour, appel) — contenu d'artefact jamais loggé, `v:1` conservé.
- **E08-REQ-20 — Événements additifs :** le moteur shall émettre OutilAppele, OutilTermine et ApprobationRequise — readers et consommateurs existants intacts, discipline additive testée.
- **E08-REQ-21 — Chat muet sur les outils (V6) :** le chat shall n'afficher aucune bulle ni chip d'outil en P4 — la preuve reste le watch ; consommation ignorée testée.
- **E08-REQ-22 — Annulation à tout pas :** WHEN Annuler arrive à n'importe quel pas d'un tour (avant premier poll compris), THEN le moteur shall acquitter avec partiel — aucun signal résiduel entre tours.
- **E08-REQ-23 — Connexion bornée :** le moteur shall borner chaque phase connexion par timeout_s et annulation — timeout = erreur typée, annulation avant en-têtes = partiel vide honnête.
- **E08-REQ-24 — Session jamais morte à vie :** WHEN l'ouverture du ledger échoue, THEN le moteur shall réinjecter l'attente avec son texte — « Réessayer » réessaie l'ouverture, la session survit.
- **E08-REQ-25 — Glu testable :** la glu moteur↔UI shall vivre extraite en module testable — retirer ou inverser un bras rend la suite rouge ; commentaires de garantie gardés par un test.
- **E08-REQ-26 — Rescan frais :** WHEN un tour s'annule ou échoue, THEN le rail shall rescanner Sessions (TourAnnule/TourErreur couverts) avec assertion de fraîcheur.
- **E08-REQ-27 — Pilote bout en bout :** un skill BMad pilote shall exécuter ses scripts et écrire ses artefacts dans `_bmad-output/`, vus live par le watch (snapshot vN+1, barre de statut).

## Story Coverage Matrix

| Story | Chunky Vertical Slice | Requirements Covered | Binding Invariants | OKRs Moved |
| --- | --- | --- | --- | --- |
| **S1** | Tour moteur résilient : annulation efficace à tout pas, connexion bornée, session réutilisable (AE-3/AE-4/EC-1 + branches VF-3) | E08-REQ-22, E08-REQ-23, E08-REQ-24 | INV-2 | — |
| **S2** | Glu UI testable : `pont.rs` extrait de `main.rs`, gestes verrouillés par tests de call sites, rescan frais (AI-9 + AI-6 fondu) | E08-REQ-25, E08-REQ-26 | INV-1, INV-2 | — |
| **S3** | Boucle d'outils bornée : whitelist Annexe A appliquée, refus typés tracés jamais exécutés, budget par appel interne, usage cumulé, ledger/événements additifs (AD-9..AD-12, AD-14, AD-20) | E08-REQ-01 à E08-REQ-13, E08-REQ-19, E08-REQ-20, E08-REQ-21 | INV-1, INV-2, INV-3 | — |
| **S4** | Sortie destructrice sous approbation explicite : suspension, décision rendue au modèle, attente annulable, update_state médiatisé (AD-13) — surface V8 ⏳ en attente de verdict | E08-REQ-14, E08-REQ-15, E08-REQ-16, E08-REQ-17, E08-REQ-18 | INV-1, INV-2, INV-3 | — |
| **S5** | Pilote bout en bout : skill réel depuis la fenêtre, watch prouve vN+1, revue visuelle AGENTS.md | E08-REQ-27 | INV-1, INV-2, INV-3 | — |

## Done when

- [x] Boucle bornée prouvée : le modèle requiert un outil, le moteur valide (chemin + schéma) puis exécute, rend le résultat, la boucle reprend ; hors whitelist (shell générique, chemin hors racine, écriture hors `_bmad-output/**`, concaténation de commande) = refus typé tracé au ledger, jamais exécuté — gardé par tests.
- [x] `run_script` n'exécute que `uv run` sur les scripts whitelistés à arguments validés par schéma ; `update_state` ne mute que le ticket tree via `tickets.py mark` médiatisé par le moteur + approbation explicite — le ledger sessions reste en écriture engine seule, jamais écrit directement par le modèle (AD-13/AD-4).
- [x] Toute sortie destructrice passe un bouton explicite de l'utilisateur ; « every command leaves as text » — aucune commande jamais concaténée depuis le modèle ou l'UI.
- [x] Flux pilote bout en bout : le skill exécute ses scripts et écrit ses artefacts dans `_bmad-output/`, vus live par le watch (snapshot vN+1, barre de statut qui répond) — Done when INIT-04 du programme.
- [x] Robustesse rétro E06 livrée et testée : AE-3 (session réutilisable après `ledger_inaccessible`, plus de mort à vie), AE-4 (phase connexion sous `timeout_s`, `Annuler` efficace avant le flux), EC-1 (annulation par tour jamais écrasée par le prologue), AI-9 (glu extraite testable, chaque commentaire de garantie gardé par un test ou reformulé).
- [x] Revue visuelle selon la règle du repo (`AGENTS.md`, 2026-12-17) : captures dans le plan du ticket, écart visuel consigné comme finding daté et localisé.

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
- [ux-epic — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/EXPERIENCE.md, sections « Activité des outils — arbitrage watch seul » (V6 [ADOPTED]) + « Approbation destructrice — surface du geste » (addendum V8, verdict ⏳ en attente)]

## Notes

- Decision: 2026-12-22 — découpe en 3 épopées ratifiée par Gilles (« oui ») : INIT-04 composite (boucle + gestionnaire + surfaces), précédent INIT-03 → E06 ∥ E07 (Decision: 2026-12-21) ; chaîne sérielle E08 → E09 → E10 réglant les lanes partagées (`bmad-engine/src/lib.rs`, `bmad-ui/src/rail.rs`, `chat.rs`, `main.rs`) ; maison unique de la décision partagée AI-9 = ce epic (premier `[[epic]]`), E09/E10 attendent via leurs `after`.
- Decision: 2026-12-22 — affichage de l'activité des outils dans le chat tranché par le run Sally (V6 [ADOPTED], « Je valide » Gilles) : **watch seul en P4**, aucune bulle/chip ; chips = slice différé nommé P5 avec critères de promotion. Boundaries mis à jour en conséquence.
- Decision: 2026-12-22 — run `arch-epic` Winston livré et adopté : AD-9..AD-20 **[ADOPTED]** par Gilles (« Je valide »), sans modification, dont l'interprétation `update_state` d'AD-13 (mutation via `tickets.py mark` médiatisé par le moteur + approbation explicite ; écriture directe du ledger par le modèle exclue — AD-4). Document en `companions:` ; E09 le référence pour AD-15/AD-18.
- Decision: 2026-12-22 — gap constaté à l'adoption : la **surface du bouton d'approbation destructrice** (`ApprobationRequise` → rendu UI) n'est contractée par aucun run (Winston la confie à Sally ; le run `ux-epic-surfaces-p4`, livré en parallèle, ne la couvre pas). Addendum **V8** au run Sally proposé (bandeau/bulle/modal, wording, état en attente, pile Esc + règle d'or) — en attente de lancement. Le mécanisme moteur (AD-13) est acté ; la story E08 « sortie destructrice » marque l'inconnu surface jusqu'à V8.
- Note: routage du one-liner AI-6 au raffinage (AD-19) — fondu dans la story de glu : extraction `bmad-ui/src/pont.rs`, `predicat_rescan` gagne `TourAnnule`/`TourErreur` + assertion de fraîcheur.
- Decision: 2026-12-22 — gate PRD : pas de `prd-epic` pour E08 — les companions finaux règlent le comment : contrat moteur AD-9..AD-20 [ADOPTED] + surfaces V1..V7 [ADOPTED] / addendum V8 livré + solution-design Annexe A et posture sécurité + rétro E06 fix-now. Skip des questions ouvertes consommé par Gilles ; la seule inconnue restante (surface d'approbation) est portée par la story S4 jusqu'au verdict V8 — pas une discovery produit ouverte.
- Decision: 2026-12-22 — borne d'appels d'outils par tour : 16 = valeur de travail (AD-10), recalibrée en fin de pilote sur les comptes mesurés du skill pilote ; non bloquant pour le raffinage ni pour le build.
- Decision: 2026-12-22 — AI-6 confirmé fondu dans la story de glu S2 (routage AD-19) : `predicat_rescan` gagne `TourAnnule`/`TourErreur` + assertion de fraîcheur, même module `pont.rs`.
- Decision: 2026-12-22 — périmètre E08 confirmé : P5 (outils MCP gategardés, chips d'activité), P6 (vues parallèles, table ronde), lot dette AI-8 et duplication `est_tokens` (AI-7) hors périmètre — Boundaries inchangés.
- Decision: 2026-12-22 — Done when check 2 aligné sur l'interprétation update_state adoptée (AD-13) : mutation du ticket tree via `tickets.py mark` médiatisé par le moteur + approbation explicite ; ledger sessions en écriture engine seule (AD-4).
- Decision: 2026-12-22 — V8 [ADOPTED] par Gilles (« Oui, je valide ») : surface du bouton d'approbation destructrice contractée au run Sally (addendum — bandeau du panneau chat entre fil et composer, wordings figés, attente sans minuteur, refus FAINT nommé, pile Esc intacte, 3 captures mockups) ; l'unknown porté par S4 est levée ; ID `E10-REQ-06` repliable au raffinage d'E10.
- Note: découpe en 5 stories (`tickets/tickets.toml`) approuvée par Gilles (« Oui, je valide », 2026-12-22) : S1 robustesse moteur ∥ S2 glu UI (lanes parallèles), S3 boucle bornée (après S1), S4 approbation (après S2+S3), S5 pilote (hitl, après S3+S4) ; stories fines `refine = true` — détaillage en fichiers story après adoption.
- Decision: 2026-12-22 — 5 Refined Stories livrées par chat dédié puis approuvées par Gilles (« oui ») : critères EARS atomiques couvrant les 27 REQ (3+2+16+5+1), `refined: true` sur les 5 fichiers ; S3 porte le contrôle au-delà des critères (audit lecture-écriture des scripts whitelistés, risk high), S5 l'assumption « skill pilote choisi par Gilles avant la démo » (memlog) ; checks : status/trace clean (27/27), spec_lint 0 finding.