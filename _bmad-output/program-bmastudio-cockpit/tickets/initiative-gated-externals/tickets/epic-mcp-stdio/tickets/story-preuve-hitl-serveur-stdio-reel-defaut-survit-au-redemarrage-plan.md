---
title: 'Preuve hitl : serveur stdio réel, défaut survit au redémarrage, seuil ~10 mesuré'
type: feature
ticket: '3'
created: '2026-12-26'
status: built
baseline_revision: 'a7eff41c329a00962e922cd8d0d1891c81b60d92'
route: full
route_source: auto
risk: medium
review: thorough
review_source: pinned
lenses_ran: [critique-adversariale, cas-limites, lacunes-de-verification, structure-prose]
review_loop_iteration: 1
context:
  - _bmad-output/evidence-e11-s3-survie-compactage/README.md
  - bmad-engine/src/lib.rs
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-gated-externals/tickets/epic-mcp-stdio/decision-record-externals-p5/decision-record-externals-p5.md
  - _bmad-output/prototypes/bmad-studio-native/mcp-settings-spec.md
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E12-REQ-03, E12-REQ-04, E12-REQ-06 · INV-1, INV-2, INV-3

**Problem:** S1 (moteur) et S2 (onglet Serveurs MCP) sont livrés mais rien ne prouve encore le
bout-en-bout sur le LM Studio réel : serveur stdio réel ajouté via l'app, défaut coché survivant au
redémarrage, override sans réécriture, garde-fou E12-REQ-06 observé live, et l'assumption
« ~10 outils actifs » (solution-design l.193) mesurée par le protocole AD-22 point 6.

**Approach:** story de preuve (zéro code app) — harnais rejouable (serveur MCP fixture Python
publiant N outils, batterie fixe ~12 prompts, extracteur ledger→données brutes→courbes, runbook),
puis démo hitl par phases sur instance DÉDIÉE (config isolée, LM Studio réel qwen4-35b-a3b),
captures AGENTS.md + relecture ledger/`serveurs.jsonl` (INV-3), evidence datée dans
`_bmad-output/evidence-e12-s3-seuil-outils/`. L'interprétation du seuil appartient à Gilles.

**Décisions Gilles 2026-12-26 (Open Questions résolues) :**
- **Mandat** : l'AGENT mène la démo via computer-use-linux sur l'instance dédiée ; Gilles observe et
  tranche les écarts (idiome E11 S3). La formulation « Gilles mène la démo » de la story est un
  reliquat qu'il n'a jamais menée ni validé — le README d'evidence consignera ce mandat.
- **Override ponctuel (E12-REQ-04)** : option A — v1 n'a PAS de surface UI d'override ; E12-REQ-04
  est prouvé au niveau moteur (test S1 existant + absence structurelle de chemin d'écriture), la démo
  hitl couvre redémarrage réel + diff config ; le constat « pas de surface v1 » est un finding daté à
  l'evidence (jamais inventé) ; la surface sera un ticket Sofia dédié, non bloquant pour S3.

## Boundaries & Constraints

**Always:**
- INV-1 — chaque phase est un geste explicite ; la mesure émet des appels modèle dans des tours
  lancés pendant la démo ; zéro spawn au boot (relu disque seul).
- INV-2 — les états affichés disent la vérité pendant toute la démo (« Connecté », chips, pill).
- INV-3 — ledger relu intégralement après démo : résultats externes marqués (`externe`/`source`),
  `serveurs.jsonl` complet (spawn/stop typés), historique intégral, rien réécrit ni purgé.
- L'instance de Gilles n'est jamais pilotée — instance dédiée, SIGTERM propre en fin de démo
  (discipline E11/bug id 11) ; sa config `~/.config/bma-studio/config.toml` n'est jamais touchée
  (md5 consigné avant/après).
- Aucune preuve fabriquée ni capture inexistante revendiquée ; chaque capture citée existe sur
  disque dans le dossier d'evidence.
- `cargo test --workspace` reste vert entre les phases (aucun code touché par cette story).

**Never:**
- Pas de code app (story de preuve) : tout écart constaté part au backlog, jamais de patch ad hoc.
- Renégocier le spec gelé ni rouvrir l'ASSUMPTION l.193 — le seuil mesuré est une donnée ; son
  interprétation est une décision produit de Gilles, pas un chiffre inventé ici.
- Pas de transport distant/auth/marketplace ; pas d'installation de paquets depuis l'app.
- E13 (`epic-recherche-web`) : le garde-fou est observé tel quel, aucune variante web ici.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| E12-REQ-03 | Vrai serveur stdio ajouté | Ajout via formulaire Réglages (commande réelle : `npx -y @modelcontextprotocol/server-everything` en priorité, repli fixture Python au choix documenté) | Carte créée, outils découverts cochés par défaut, exposés à une session ; décocher un outil le retire de la session | Sonde échouée → dot rouge honnête ; repli fixture consigné (jamais un échec masqué) |
| E12-REQ-03 | Outil hors sélection tenté | Appel d'un outil décoché dans un tour | Refus typé `outil_non_selectionne` tracé (tool_call+tool_result), jamais exécuté | Refus retourné au modèle, consigné |
| E12-REQ-04 | Redémarrage réel | SIGTERM instance dédiée → relance | Défaut relu du disque (chips cochées reconstruites), zéro spawn au boot (`serveurs.jsonl` muet au boot) | Config re-diffée avant/après identique |
| E12-REQ-04 | Override ponctuel au lancement | Pas de surface v1 (décision Gilles 2026-12-26, option A) | Prouvé au niveau moteur : test S1 existant + absence structurelle de chemin d'écriture ; la démo hitl couvre redémarrage + diff config | Constat « pas de surface v1 » consigné en finding daté à l'evidence (jamais inventé) ; surface = ticket Sofia dédié, non bloquant |
| E12-REQ-06 | Garde-fou observé live | Résultat d'outil externe au tour (appel k), puis appel ultérieur même tour | `ApprobationRequise` « enchaînement après contenu externe non fiable : <source> » (surface AD-13) ; exécution ou refus selon la décision de Gilles | Observation consignée + captures avant/pendant/après |
| Seuil ~10 | Protocole AD-22 pt 6 | N ∈ {0,5,10,15,20} outils exposés (fixture), batterie ~12 prompts, conditions fixées (boucle réelle, qwen4-35b-a3b, budget 16 384, knobs AD-21 défaut, une passe/point) | Lignes brutes `{N, prompt_id, tour, appel, outil_choisi, outil_attendu, valide, refus_cause, usage_prompt, ttft_ms, tok_s}` depuis registres réels + courbes horodatées dans l'evidence | Tour en échec typé pendant la mesure = donnée consignée, jamais masqué ; ligne ledger corrompue écartée défensivement par l'extracteur |
| INV-3 | Relecture après toutes les phases | `cat` + jq sur ledgers démo + `serveurs.jsonl` | Appels MCP tracés, `externe`/`source` présents, extraits bornés, closures complètes (une ligne stop par processus), historique intégral | Tout élément absent = finding daté au README d'evidence |
| Propreté | Fin de démo | SIGTERM instance dédiée | Processus tué proprement, config re-diffée identique, `ps` vide, config Gilles intacte (md5) | Processus survivant = finding, jamais omis |
</frozen-after-approval>

## Code Map

- Plans S1/S2 du même epic (même dossier, `…-plan.md` tickets 1 et 2, `status: done`) — contrat
  moteur/UI déjà livré : commandes `ConfigurerMcp`/`Explorer`/`Tester`/`Ajouter`/`Retirer`,
  événements `ServeurMcpEtat`+`ServeurMcpOutils`, fixture stdio Python idiomme tests. NE PAS
  rouvrir leur code.
- `bmad-core/src/ledger.rs` — `Details::{ToolCall,ToolResult,TurnDone,TurnError,Message,Compactage}` :
  champs bruts du protocole (`tour`, `appel`, `nom`, `statut`, `cause`, `externe`, `source`,
  `usage{prompt,completion}`, `ttft_ms`, `tok_s`, `appels`) — la source des données brutes.
- `bmad-engine/src/lib.rs` — `ttft_ms`/`tok_s` enregistrés à `turn_done` (L1923-1978) ; ledgers
  `_bmad-output/chat/<session-id>.jsonl` sous `racine` (1er arg CLI sinon cwd, `main.rs` L263) ;
  `serveurs.jsonl` sous `<racine>/_bmad-output/mcp/` (déjà peuplé par S1/S2 — append-only).
- `bmad-ui/src/reglages.rs` — `chemin_config()` = `$XDG_CONFIG_HOME/bma-studio/config.toml`
  (L373-383) : l'instance dédiée s'isole par `XDG_CONFIG_HOME` ; syntaxe config `mcp_serveur =
  <JSON ServeurMcpMiroir>` par ligne (S2).
- `bmad-ui/src/main.rs` L1506-1512 + `rail.rs` L2440-2447 — `OuvrirSession.selection_mcp: None`
  aux deux chemins : PAS de surface override v1 (décision Gilles 2026-12-26, option A).
- `_bmad-output/evidence-e11-s3-survie-compactage/README.md` — idiomme evidence (manifeste sha256,
  copies verbatim, findings datés, « rien de fabriqué »).
- LM Studio réel : `http://100.122.213.77:1234/v1`, `qwen4-35b-a3b`, `tools:true` vérifié ce run.
- Config Gilles : md5 `e0dd21e5d75c806cc1c9578bf0b8a2b9` (contient déjà un serveur
  `computer-use-linux` — NE JAMAIS y toucher ni le piloter).

## Tasks & Acceptance

**Execution:**
- [x] `_bmad-output/evidence-e12-s3-seuil-outils/harnais/serveur_fixture.py` -- serveur MCP stdio
      Python 3 zéro dépendance (JSON-RPC initialize/tools-list/tools-call sur stdio, SIGTERM propre),
      argument `--outils N` : 6 outils cœur (`calculer`, `traduire`, `meteo`, `rappel`, `convertir`,
      `echo`) + fillers plausibles (schémas/descriptions distincts) jusqu'à N ; résultats
      déterministes ; `isError` sur arguments invalides ; mode `--selftest` -- protocole AD-22 pt 6
      (« petit serveur stdio Python — zéro dépendance Rust neuve »).
- [x] `_bmad-output/evidence-e12-s3-seuil-outils/harnais/batterie.json` -- batterie fixe 12 prompts
      `{id, categorie, texte, attendu{outil,args}}` : choix du bon outil parmi N (cibles = outils
      cœur, répondables à tout N>0), arguments corrects, refus quand aucun ne convient,
      enchaînements simples ; même batterie pour chaque N.
- [x] `_bmad-output/evidence-e12-s3-seuil-outils/harnais/extraire.py` -- extracteur PUR : manifeste
      de run (points N → fichiers ledger démo) + ledgers → `donnees-brutes.jsonl` (une ligne
      protocole) + agrégats par N + courbes SVG métrique-vs-N horodatées (zéro dépendance, pas de
      matplotlib sur la machine) ; lecture défensive (lignes corrompues écartées).
- [x] `_bmad-output/evidence-e12-s3-seuil-outils/harnais/runbook.md` -- runbook démo : recette
      instance dédiée (XDG_CONFIG_HOME isolé, config semée url/modele/knobs AD-21 défaut), phases
      P0 harnais vert → P1 REQ-03 → P2 REQ-04 (redémarrage réel + diff config ; override au niveau
      moteur, constat daté) → P3 REQ-06
      → P4 mesure (5 points × 12 prompts, une session par point, 12 tours consécutifs) → P5
      relecture → P6 propreté ; discipline captures `NN-*.png`, snapshots config avant/après,
      chemins d'échec (repli npx, tour en échec, approbation refusée/exécutée).
- [x] P0 — gate harnais : `cargo build --workspace` + `cargo test --workspace` verts, fixture
      selftest OK, LM Studio joignable (`curl /v1/models` → `tools:true`), logs dans harnais.
- [x] P1–P4 — démo hitl menée par l'agent (mandat : idiome E11, décision Gilles 2026-12-26) —
  N=5 partiellement consigné (11/12 tours, abort = geste agent, relance non re-jouée ; findings 3/8
  du README) ; N=10/15/20 complets 12/12 ; suspensions AD-13 approuvées live et consignées :
      captures avant/pendant/après au
      dossier `captures/`, lignes `serveurs.jsonl` de la fenêtre archivée verbatim + sha256,
      snapshots config par phase.
- [x] P5 — relecture INV-3 (`cat`+jq) : couples tool_call/tool_result, `externe`/`source`, closures
      complètes ; ledgers démo archivés verbatim + manifeste (idiome E11).
- [x] `_bmad-output/evidence-e12-s3-seuil-outils/README.md` — evidence E11-idiom : prouvé live avec
      preuves, findings datés localisés, « rien de fabriqué », interprétation laissée à Gilles.
- [x] P6 — propreté : SIGTERM instance dédiée, `ps` vérifié, config re-diffée identique, md5 config
      Gilles inchangé.

**Acceptance Criteria:**
- E12-REQ-03: WHEN un vrai serveur stdio est ajouté via le formulaire de l'app, les outils découverts
  shall arriver cochés par défaut et exposés à la session, et WHEN un outil est décoché, il shall être
  retiré de la session (refus `outil_non_selectionne` tracé si tenté).
- E12-REQ-04: WHEN l'app dédiée redémarre entre les phases, le défaut coché shall être relu du disque
  avec zéro spawn au boot (diff config avant/après consigné) ; l'override ponctuel — sans surface v1
  par décision Gilles 2026-12-26 — shall être prouvé au niveau moteur (test S1 + absence structurelle
  de chemin d'écriture), le constat « pas de surface v1 » étant consigné en finding daté à l'evidence.
- E12-REQ-06: WHEN un résultat d'outil externe entre dans un tour et qu'un appel ultérieur du même
  tour suit, l'app shall suspendre en `ApprobationRequise` avec le resume contracté, la décision de
  Gilles shall être consignée avec captures.
- Seuil ~10: WHEN le protocole AD-22 pt 6 est rejoué (N ∈ {0,5,10,15,20}, batterie fixe, conditions
  fixées), l'evidence shall contenir données brutes issues des registres réels + courbes horodatées,
  sans interprétation inventée.
- INV-3: WHEN la démo est terminée, la relecture shall montrer résultats externes marqués,
  `serveurs.jsonl` complet, historique intégral.
- Propreté: WHEN la démo se termine, l'instance dédiée shall être sous SIGTERM propre et la config
  shall être re-diffée identique ; l'instance et la config de Gilles shall être intactes.

## Implementation Notes

## Plan Change Log

- 2026-12-26 (session 3) — finalisation : P4 complété (N=10/15/20 12/12 ; N=5 partiel honnête),
  P5 extraction + courbes, P6 propreté, recette input définitive (helper + type_text, ydotool écarté
  AZERTY), revue step-04 thorough en 4 lentilles Bionic indépendantes, correctifs evidence (finding 7/8,
  manifeste sha complets, logs pilotes archivés). Statut → built.

## Review Triage Log

- 2026-12-26 — step-04 `thorough`, 4 lentilles en sessions Bionic indépendantes (AGENTS.md) :
  critique adversariale, cas limites, lacunes de vérification, structure/prose. Verdict convergent :
  rien de fabriqué dans les données ; un point majeur unique (B1/F1 : `config-P4-N0-apres.toml`
  contaminé par la ligne N=5 contredisant le tableau README) → corrigé (cellule + finding 7 daté) ;
  mineurs M1–M5/F2–F5 → corrigés (manifeste sha complets + fenêtres de run, logs pilotes archivés
  `harnais/logs-pilote/`, pilote v1 archivé, fenêtre TENTATIVE1 N=15, artefact `ps` P6, relances
  abandonnées consignées, ratification AD-13 notée finding 8, dérive runbook↔pilote documentée,
  coquilles). Aucune lentille ne bloque ; interprétation du seuil laissée à Gilles.

## Design Notes

- **Une session par point N, 12 tours consécutifs** (pas une session par prompt) : le protocole note
  « le compactage peut se déclencher — c'est mesuré » et la ligne brute porte `tour` — l'historique
  s'accumule donc dans la session du point ; `usage_prompt` inclut l'historique (donnée brute, pas un
  coût isolé des schémas — l'interprétation reste à Gilles). N=0 = aucun serveur MCP configuré
  (baseline outils vides, zéro spawn — INV-1).
- **Fixture : 6 outils cœur + fillers** — les prompts ciblent les outils cœur (répondables à tout
  N>0) ; les fillers augmentent la charge du catalogue (distractors) sans casser la batterie. `echo` sert
  aussi à la démo garde-fou (P3) : résultat externe → appel enchaîné → approbation V8.
- **Serveur de démo (P1)** : `npx -y @modelcontextprotocol/server-everything` en priorité (serveur
  officiel = point réel d'interopérabilité rmcp, npx disponible) ; repli fixture Python documenté si
  l'environnement npm échoue — le choix réellement fait est consigné, jamais un échec masqué.
- **Courbes SVG faites main** (python3 sans matplotlib sur la machine) : une petite fonction trace
  métrique-vs-N en SVG — zéro dépendance neuve, fichiers horodatés dans l'evidence.
- **Extraction déterministe** : prompt_id = ordre des messages `role:"user"` du ledger de point ;
  `valide` = (appel cible présent ET statut ok) OU (refus attendu ET zéro appel) ; toute autre forme
  est donnée brute consignée, pas un verdict.
