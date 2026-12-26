---
id: 3
type: story
title: "Preuve hitl : serveur stdio réel, défaut survit au redémarrage, seuil ~10 mesuré"
parent: epic-mcp-stdio
covers: [E12-REQ-03, E12-REQ-04, E12-REQ-06]
invariants: [INV-1, INV-2, INV-3]
context: [_bmad-output/evidence-e11-s3-survie-compactage/README.md, bmad-engine/src/lib.rs]
after: [1, 2]
refined: true
hitl: true
risk: medium
---

# Preuve hitl : serveur stdio réel, défaut survit au redémarrage, seuil ~10 mesuré

## Description

Story de preuve (geste hitl) — idiom E08 S5 / E09 S3 / E11 S3 : Gilles mène la démo sur son LM Studio
réel. Un **vrai serveur MCP stdio** est ajouté via l'app (commande réelle — au choix : `npx -y` d'un
serveur officiel du protocole ou petit serveur stdio Python servi par `uv`) : ses outils découverts
arrivent cochés par défaut, exposés à une session et **filtrés par chips** (décocher un outil le retire
de la session). **Redémarrage de l'app** → le défaut coché survit (relu du disque, pas d'état en
mémoire). **Override ponctuel** au lancement → ne réécrit pas le défaut (config re-diffée
avant/après). Le **garde-fou observé live** : après un résultat d'outil externe dans un tour, tout
appel ultérieur du même tour passe par l'approbation V8 (`ApprobationRequise`, resume
« enchaînement après contenu externe non fiable : <source> » — surface AD-13 existante). Captures
avant/pendant/après au plan (AGENTS.md) + relecture ledger : résultats d'outils externes marqués non
fiables (`externe`/`source`), traces de clôture `serveurs.jsonl` complètes (INV-3), historique
intégral.

**Mesure du seuil d'outils actifs** (~10 visé, assumption solution-design l.193) selon le protocole
AD-22 point 6 — rejouable, sur le LM Studio réel :

- **Variable** : N ∈ {0, 5, 10, 15, 20} outils exposés, publiés par un serveur MCP de fixture (au
  choix du build : petit serveur stdio Python via `uv` — zéro dépendance Rust neuve — ou
  `@modelcontextprotocol/server-everything` pour un point réel), schémas plausibles et descriptions
  distincts.
- **Batterie fixe** : ~12 prompts couvrant : choix du bon outil parmi N, arguments corrects, refus de
  déclencher un outil quand aucun ne convient, enchaînement simple. Même batterie pour chaque N.
- **Conditions fixées** : boucle réelle (tools[] publiés), Qwen4 servi par LM Studio, budget 16 384,
  knobs AD-21 par défaut (le compactage peut se déclencher — c'est mesuré, pas masqué), une passe par
  point.
- **Données brutes** (par ligne `{N, prompt_id, tour, appel, outil_choisi, outil_attendu, valide,
  refus_cause, usage_prompt, ttft_ms, tok_s}`) issues des **registres réels** (`tool_call`/
  `tool_result`, `turn_done.usage` = vérité serveur, discipline AD-21) : justesse de sélection,
  validité des arguments (taux `schema_invalide`/`outil_non_selectionne`), coût en tokens prompt des N
  schémas, latence (TTFT, tok/s), arrêts typés.
- **Sortie** : dossier `_bmad-output/evidence-e12-s3-seuil-outils/` — données brutes + courbes
  (métrique vs N) horodatées. **L'interprétation est laissée à Gilles** : la donnée brute suffit à
  confirmer ou infirmer « ~10 » ; si la mesure déplace le nombre cible, c'est une décision produit de
  Gilles — l'ASSUMPTION l.193 est amendée par décision, jamais par un chiffre inventé ici. Le spec
  gelé ne se rouvre pas (il ne fixe aucun nombre d'outils).
- **Limite nommée** : les outils factices n'ont pas la qualité sémantique d'outils réels — la mesure
  porte sur la CHARGE du catalogue au modèle, pas sur la difficulté sémantique des choix.

## Requirements

- **E12-REQ-03 — Sélection d'outils par session :** des chips cochables par serveur shall exposer à
  la session uniquement les outils cochés (décoché = barré) — jamais tout-en-um ; l'ensemble filtré
  atteint la boucle bornée du moteur (E08) : mêmes garde-fous, même whitelist élargie par la révision
  Annexe A du run arch.
- **E12-REQ-04 — Défaut persistant :** la sélection cochée shall devenir le défaut des prochaines
  sessions (persistée, survit au redémarrage) ; un override ponctuel au lancement de session shall ne
  jamais réécrire le défaut.
- **E12-REQ-06 — Garde-fou dur :** les résultats d'outils MCP (contenu externe) shall être marqués
  non fiables et jamais déclencher un enchaînement d'outils sans confirmation utilisateur — le
  mécanisme exact (marquage à l'assemblage, surface de confirmation : approbation P4 ou neuve) est
  tranché par le contrat du run arch.

## Invariants & Boundaries

- Binding invariants : `INV-1` — rien ne naît sans geste (chaque phase de la démo est un geste de
  Gilles — la mesure émet des appels modèle dans des tours qu'il lance) ; `INV-2` — les états
  affichés disent la vérité pendant toute la démo (« Connecté », chips, pill) ; `INV-3` — ledger
  complet relu après démo, résultats externes marqués, `serveurs.jsonl` complet, rien réécrit.
- Must not change : l'instance de Gilles n'est jamais pilotée (instance dédiée, SIGTERM propre —
  discipline E11/bug id 11) ; aucune preuve fabriquée ni capture inexistante revendiquée.
- Non-goal : renégocier le spec gelé (le seuil mesuré est une donnée, pas un changement de contrat) ;
  code (story de preuve — repli backlog des écarts, jamais de patch ad hoc hors story).

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| [E12-REQ-03] | Vrai serveur stdio ajouté via l'app, session avec chips | Outils découverts cochés par défaut exposés ; décocher un outil le retire de la session (refus `outil_non_selectionne` tracé si tenté) | Démo hitl + captures + ledger relu |
| [E12-REQ-04] | Redémarrage réel de l'app entre les phases ; override ponctuel au lancement | Défaut relu du disque (zéro spawn au boot) ; override sans réécriture — config re-diffée avant/après identique hors override | Démo hitl + diff config |
| [E12-REQ-06] | Résultat d'outil externe dans un tour, puis appel ultérieur du même tour | Approbation V8 demandée (« enchaînement après contenu externe non fiable : <source> »), exécution ou refus selon la décision de Gilles — observation consignée + captures | Démo hitl + captures |
| Seuil ~10 (l.193) | Protocole AD-22 point 6 : N ∈ {0, 5, 10, 15, 20}, batterie ~12 prompts, conditions fixées | Données brutes par ligne depuis les registres réels + courbes horodatées dans `_bmad-output/evidence-e12-s3-seuil-outils/` ; interprétation laissée à Gilles | Registres relu `cat` + jq |
| INV-3 | Relecture après toutes les phases | Appels outils MCP tracés, résultats externes marqués (`externe`/`source`), extraits bornés uniquement, traces de clôture `serveurs.jsonl` complètes, historique intégral | `cat` + jq dans les tests/revue |
| Propreté | Fin de démo | SIGTERM propre de l'instance dédiée (discipline E11/bug id 11) ; config re-diffée identique | Diff + processus vérifiés |

- Preuve rien de fabriqué : chaque capture citée existe sur disque dans un dossier d'evidence daté
  (`_bmad-output/evidence-e12-s3-seuil-outils/` + captures plan, idiom `_bmad-output/evidence-e11-s3-…/`).
- `cargo test --workspace` reste vert entre les phases (aucun code touché par cette story).
- Raffinage : livré 2026-12-25 (Sofia) — contrat AD-22 [ADOPTED] (point 6 + Confirmation) replié mot
  pour mot ; ce draft passe `refined: true` sur approbation Gilles (pattern E11).

Verify : dossier d'evidence complet et horodaté (données + courbes + captures) ; ledger relu ; verdict
de mesure consigné au plan — rien de fabriqué, interprétation à Gilles.

## References

- parent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-gated-externals/tickets/epic-mcp-stdio/epic-mcp-stdio.md, Requirements E12-REQ-03/04/06 + Done when
- contrat — AD-22 livrée [ADOPTED] Gilles 2026-12-25 : _bmad-output/program-bmastudio-cockpit/tickets/initiative-gated-externals/tickets/epic-mcp-stdio/decision-record-externals-p5/decision-record-externals-p5.md (point 6 — protocole de mesure du seuil : N croissant, batterie fixe, conditions fixées, données depuis registres réels, sortie evidence, interprétation laissée à Gilles ; section Confirmation — matrice de preuve hitl)
- precedent — _bmad-output/evidence-e11-s3-survie-compactage/README.md (runbook démo hitl + evidence datée, idiom E09 S3)
- precedent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-gestionnaire-sessions-annulation/tickets/story-demo-concurrence-gilles-lance-deux-sessions-de-front-annule-plan.md (runbook démo hitl E09 S3)

## Notes

- Raffinage livré 2026-12-25 (Sofia) : verify replié sur AD-22 point 6 + Confirmation — protocole
  rejouable, métriques depuis les registres réels (zéro instrumentation spécifique à inventer).
- Note: limite nommée du protocole — outils factices = mesure de la CHARGE du catalogue au modèle,
  pas de la difficulté sémantique des choix (AD-22 point 6).
- Note: l'interprétation du seuil mesuré appartient à Gilles — ASSUMPTION l.193 amendée par décision
  produit explicite uniquement ; le spec gelé ne fixe aucun nombre et ne se rouvre pas.
- Decision: 2026-12-26 — Open Question #2 du plan résolue par Gilles : option A. v1 n'a PAS de surface
  UI d'override (`OuvrirSession.selection_mcp: None` aux deux chemins ; mécanisme moteur prêt et testé
  en S1). E12-REQ-04 est prouvé au niveau moteur : redémarrage réel + diff config en live dans la démo,
  « override ne réécrit jamais le défaut » couvert par le test S1 + l'absence structurelle de chemin
  d'écriture ; le constat « pas de surface v1 » est noté en finding daté à l'evidence (jamais inventé).
  Zéro code dans cette story. La surface d'override (chips éditables au geste de lancement) sera un
  ticket dédié écrit par Sofia par la suite — elle ne bloque pas S3. Reste ouvert : Open Question #1
  (mandat de la démo, A agent mené / B Gilles mène) — décision Gilles avant run.