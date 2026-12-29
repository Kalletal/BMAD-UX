---
tracker_id: ""
type: epic
title: "Un serveur MCP stdio ajoute ses outils filtrés à la session, le défaut survit au redémarrage"
parent: initiative-gated-externals
covers: ["INIT-05"]
okrs: []
invariants: ["INV-1", "INV-2", "INV-3"]
sources:
  - _bmad-output/program-bmastudio-cockpit/program-bmastudio-cockpit.md   # INIT-05 (l.51) + AC programme l.68
  - _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md   # P5 contrats v2 (table « externes gategardés »), flux serveurs MCP (l.162), Annexe A (l.225), règle whitelist (l.192), risque « explosion d'outils » (l.193)
  - _bmad-output/prototypes/bmad-studio-native/mcp-settings-spec.md   # contrat écran MCP — status final (validé Gilles 2026-12-16, wording corrigé 2026-12-21) — GELÉ, non rouvert sauf décision produit
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-gated-externals/tickets/epic-mcp-stdio/decision-record-externals-p5/decision-record-externals-p5.md   # AD-22 [ADOPTED] Gilles 2026-12-25 — contrat P5 externels : rmcp 3.17.0, cycle de vie SIGTERM tracé, persistance défaut + override, garde-fou marquage + taint du tour, client SearXNG, protocole seuil ~10, recette instance
companions: []
after: []
refined: true
status: done
risk: medium   # premiers processus tiers de l'app + contenu externe dans la boucle outils ; garde-fou dur contracté par le run arch
---

# Un serveur MCP stdio ajoute ses outils filtrés à la session, le défaut survit au redémarrage (P5 — E12)

## Description

P4 a borné la boucle d'outils sur la whitelist Annexe A cœur (E08) et prouvé un flux de bout en
bout (E09) ; rien d'externe n'entrait dans la boucle. P5 ouvre cette porte, gategardée : un client
MCP **stdio local uniquement** (crate `rmcp`) ajoute des serveurs tiers depuis Réglages — ajout
explicite (nom + commande stdio → test immédiat → carte créée avec ses outils découverts cochés par
défaut), listing et test au premier affichage dans le même langage que l'inférence (« Connecté » /
« Injoignable — vérifie la commande »), chips cochables par serveur (coché = exposé à la session,
jamais tout-en-um), sélection par session qui devient le défaut persistant (override ponctuel au
lancement sans réécriture), retrait derrière confirmation explicite, chaque processus tiers affiché
en carte. Contrat écran **gelé** : `mcp-settings-spec.md` (validé Gilles 2026-12-16).

Le HOW technique (intégration rmcp, cycle de vie des processus, persistance, mécanisme du garde-fou
dur, révision de l'Annexe A, méthode de mesure du seuil) vit dans le contrat **AD-22 [ADOPTED]
Gilles 2026-12-25** — `decision-record-externals-p5/decision-record-externals-p5.md` (brief :
`../../winston-brief-externals-p5.md`). Les trois stories sont rafinées, contrat replié mot pour
mot — en attente d'approbation Gilles (épopée `refined: true`, stories `refined: false`). Pas de run
Sally : le spec est gelé, le switch web déjà décidé (2026-12-21), et AD-22 confirme qu'aucune surface
neuve n'est requise — le garde-fou réutilise la surface d'approbation V8 existante.

## Outcome

Un serveur stdio ajouté apporte ses outils filtrés à la session et le défaut survit au redémarrage ;
rien de sortant n'est activé sans geste explicite, et aucun résultat externe ne déclenche un
enchaînement d'outils sans confirmation.

## OKRs

Pas d'OKR numérique en source (`okrs: []`) ; l'assumption « ~10 outils actifs visés » (solution-design
l.193) est mesurée en S3 sur le LM Studio réel.

| ID | Measure | Baseline | Passable | Good | Excellent | How Measured | Owning Stories |
| --- | --- | --- | --- | --- | --- | --- | --- |
| — | Aucun (pas d'OKR en source) | — | Serveur ajouté → outils filtrés à la session | idem + défaut persisté au redémarrage | idem + seuil ~10 mesuré sur LM Studio réel | Démo build réel + relecture ledger + revue visuelle AGENTS.md | S1–S3 ; preuve : S3 |

## Invariants

- **INV-1 — Zéro appel sans geste :** IF aucun geste explicite, THEN aucun processus tiers ne naît
  ni ne meurt, et zéro requête modèle — ajouter/lister/tester un serveur est local (stdio) ; le spawn
  d'un serveur suivi d'un geste explicite (ajout, sélection devenue défaut) ; un override ponctuel
  reste un geste.
- **INV-2 — Jamais de faux état :** les tests de connexion disent la vérité dans le langage de
  l'inférence (« Connecté » / « Injoignable — vérifie la commande ») ; les chips disent ce qui est
  exposé à la session ; la pill Actif/Inactif lit l'état réel du processus — jamais de devinette.
- **INV-3 — Le filesystem est la base de données :** serveurs configurés et défauts persistent en
  config app (sur disque, jamais en état caché) ; le ledger JSONL garde la trace des appels outils —
  les résultats externes y sont consignés marqués non fiables, rien n'est réécrit ni purgé.

## Requirements

<!-- Dérivées 2026-12-25 au slicing P5 : contrat écran mcp-settings-spec.md (GELÉ — validé Gilles
2026-12-16, wording 2026-12-21), table P5 du solution design (« externes gategardés »), flux serveurs
MCP (l.162), AC programme INIT-05 (l.68), outcome de l'initiative. Le HOW (rmcp, cycle de vie,
persistance, mécanisme du garde-fou, révision Annexe A) vit dans le contrat du run arch — ces lignes
disent le WHAT observable. -->

- **E12-REQ-01 — Ajout explicite de serveur :** l'onglet MCP de Réglages shall offrir un formulaire
  inline « + Ajouter un serveur MCP… » (nom + commande stdio) → test de connexion immédiat → carte
  créée avec ses outils découverts cochés par défaut. Aucune installation de paquets depuis l'app.
- **E12-REQ-02 — Détection honnête :** au premier affichage de l'onglet, l'app shall lister les
  serveurs MCP configurés sur la machine et tester chaque connexion dans le même langage que
  l'inférence (« Connecté » / « Injoignable — vérifie la commande »).
- **E12-REQ-03 — Sélection d'outils par session :** des chips cochables par serveur shall exposer à
  la session uniquement les outils cochés (décoché = barré) — jamais tout-en-um ; l'ensemble filtré
  atteint la boucle bornée du moteur (E08) : mêmes garde-fous, même whitelist élargie par la révision
  Annexe A du run arch.
- **E12-REQ-04 — Défaut persistant :** la sélection cochée shall devenir le défaut des prochaines
  sessions (persistée, survit au redémarrage) ; un override ponctuel au lancement de session shall ne
  jamais réécrire le défaut.
- **E12-REQ-05 — Processus tiers clairs :** chaque serveur stdio shall être affiché en carte (nom,
  commande de lancement, dot d'état, pill Actif/Inactif) ; le retrait shall passer derrière une
  confirmation explicite — jamais destructif au clic nu.
- **E12-REQ-06 — Garde-fou dur :** les résultats d'outils MCP (contenu externe) shall être marqués
  non fiables et jamais déclencher un enchaînement d'outils sans confirmation utilisateur — le
  mécanisme exact (marquage à l'assemblage, surface de confirmation : approbation P4 ou neuve) est
  tranché par le contrat du run arch.

## Story Coverage Matrix

| Story | Chunky Vertical Slice | Requirements Covered | Binding Invariants | OKRs Moved |
| --- | --- | --- | --- | --- |
| **S1** | Client MCP stdio moteur : cycle de vie rmcp, outils filtrés dans la boucle bornée, défaut persisté + override, garde-fou sur les résultats — lane `bmad-engine/src/lib.rs` (même lane qu'E08/E09/E11) | E12-REQ-03 à E12-REQ-06 | INV-1, INV-3 | — |
| **S2** | Onglet Serveurs MCP : cartes, détection/test, chips, formulaire d'ajout inline, retrait derrière confirmation — lane `bmad-ui/` (spec gelé) après S1 (API moteur) | E12-REQ-01 à E12-REQ-03, E12-REQ-05 | INV-1, INV-2 | — |
| **S3** | Preuve hitl : serveur stdio réel, défaut survit au redémarrage, override sans réécriture + mesure du seuil ~10 sur le LM Studio réel — captures AGENTS.md | E12-REQ-03, E12-REQ-04, E12-REQ-06 | INV-1, INV-2, INV-3 | — |

## Done when

- [x] Un serveur stdio ajouté explicitement apporte ses outils découverts à la session, filtrés par chips ; le défaut coché survit au redémarrage ; un override ponctuel au lancement ne réécrit pas le défaut. Passé : tests S1 (commit 07c2fa8 — defaut_miroite_override_memoire_seule, config_disque_non_reecrite_au_boot) + preuve hitl S3 P1/P2 (captures 65→83, redémarrage réel config IDENTIQUE) ; override moteur seul en v1 = AD-24 (option A Gilles 2026-12-26).
- [x] La détection teste chaque connexion dans le langage de l'inférence ; chaque processus tiers est affiché en carte ; le retrait passe derrière confirmation explicite. Passé : S2 (e6d33b5 + correctifs 941b0e2) — captures 21/43 (Connecté / Injoignable — vérifie la commande), 27/45/51 (cartes + confirmation retrait), trace stop{retrait}.
- [x] Le garde-fou dur tient : résultats MCP marqués non fiables, jamais déclencheur d'un enchaînement d'outils sans confirmation utilisateur (test + preuve). Passé : tests S1 chaîne MCP→MCP (marquage double + taint → approbation) + preuve hitl S3 P3 sur les deux issues (refus typé + approbation exécutée, captures 84→87).
- [x] Révision de l'Annexe A recordée par le run arch : les outils externes entrent dans le contrat whitelist (révision doc, pas code seul — solution-design l.192). Passé : AD-22 [ADOPTED] Gilles 2026-12-25 — Annexe A stampée + points 1-7 (decision-record-externals-p5).
- [x] Preuve hitl sur le LM Studio réel avec captures datées (AGENTS.md) + seuil ~10 outils actifs mesuré et consigné ; relecture ledger (résultats externes marqués, INV-3). Passé : evidence-e12-s3-seuil-outils — captures 51→137, 66 lignes protocole N∈{0,5,10,15,20}, 5 courbes SVG horodatées, manifeste sha256, ledger relu cat+jq (P5), propreté P6.
- [x] Zéro marketplace / zéro transport distant / zéro auth (spec gelé — hors périmètre défini pour être clos). Passé : rmcp 3.17.0 client stdio local seul, feature reqwest non activée (AGG-2 de la rétro).

## Boundaries

- Non-goal : marketplace de serveurs, transport MCP distant avec auth OAuth/tokens, granularité
  outil-par-agent (serveur × session seulement), journal d'appels outils (relève des Sessions /
  analytics v1+) — hors périmètre DEFINI du spec gelé ; réouverture seulement sur demande explicite.
- Non-goal : installer des paquets depuis BMAStudio — le formulaire ne fait que nom + commande stdio.
- Touch point: boucle outil bornée (`bmad-engine/src/lib.rs` — mêmes lane qu'E08/E09/E11, série avec
  E13) ; surface Réglages (`bmad-ui/src/reglages.rs`) ; nouvelle dépendance crate `rmcp` (tranchée
  par le run arch).

## References

- contract — _bmad-output/program-bmastudio-cockpit/tickets/initiative-gated-externals/tickets/epic-mcp-stdio/decision-record-externals-p5/decision-record-externals-p5.md (AD-22, [ADOPTED] Gilles 2026-12-25 — contrat P5 : rmcp 3.17.0, cycle de vie SIGTERM tracé `serveurs.jsonl`, persistance défaut + override, garde-fou marquage + taint du tour, client SearXNG, protocole seuil ~10, recette instance)
- [contract — _bmad-output/prototypes/bmad-studio-native/mcp-settings-spec.md (final GELÉ, validé Gilles 2026-12-16 — ne pas rouvrir sans décision produit)]
- [contract — _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md, table P5 « externes gategardés » + flux serveurs MCP (l.162) + Annexe A (l.225) + règle whitelist (l.192) + risque « explosion d'outils MCP » (l.193)]
- [parent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-gated-externals/initiative-gated-externals.md, Description + Outcome + Notes (open question instance SearXNG, assumption seuil ~10)]
- [precedent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-boucle-outils-whitelist/arch-epic-boucle-outils-whitelist/arch-epic-boucle-outils-whitelist.md (boucle bornée E08, surface d'approbation, AD-6/AD-20)]
- [brief — _bmad-output/program-bmastudio-cockpit/tickets/initiative-gated-externals/winston-brief-externals-p5.md (run arch intégré — contrat rmcp/cycle de vie/persistance/garde-fou/Annexe A/mesure seuil)]

## Notes

- Decision: 2026-12-25 — package P5 approuvé par Gilles (« oui ») : découpe en E12 `epic-mcp-stdio` (ce epic) + E13 `epic-recherche-web` après E12 (voie partagée — jamais en parallèle, même lane moteur + garde-fou construit ici) ; run arch Winston intégré à E12 ; pas de run Sally (spec gelé + switch web décidé 2026-12-21 — addendum seulement si surface neuve) ; numéros globaux E12/E13 (la P6 prendra E14+ au découpage).
- Decision: 2026-12-25 — ordre de raffinage : les 3 stories restent `refined: false` jusqu'au record du run arch [ADOPTED] — les raffinages replient le contrat mot pour mot (précédent E11/AD-21) ; E13 rafiné après E12 (voie partagée + mécanisme garde-fou connu).
- Note: 2026-12-25 — assumption solution-design l.193 : seuil d'outils actifs (~10 visé) mesuré en S3 sur le LM Studio réel ; interprétation = Gilles + run, le spec gelé ne se rouvre que par sa décision produit. Open question instance SearXNG (auto-hébergée vs publique) : tranchée par le run arch avec Gilles — elle ne bloque pas E12 (stdio local), elle porte E13.
- Decision: 2026-12-25 — record arch **AD-22 [ADOPTED]** par Gilles (« je valide ») dans son ensemble, sans modification : `decision-record-externals-p5/decision-record-externals-p5.md` (v1.1.0). Raffinage des 3 stories E12 débloqué — le contrat y est replié mot pour mot (précédent E11/AD-21) ; E13 consomme les points 4–5 (garde-fou dur, client SearXNG) tels quels après E12. Révision Annexe A stampée dans le solution-design (amendment additif « contrat de dispatch des outils externes ») ; open question instance SearXNG clôturée (recette de mise en place au point 7 du record — installation Docker = geste Gilles avant E13 S3).
- Decision: 2026-12-25 — raffinage livré (Sofia) : contrat AD-22 [ADOPTED] replié mot pour mot dans les trois stories — S1 moteur (points 1–4 : rmcp 3.17.0, sonde bornée 30 s + serveur de session paresseux 120 s PROPOSÉES, SIGTERM borné 2 s + repli SIGKILL tracé `serveurs.jsonl`, namespace `S__t` + `collision_nommage`, filtrage `outil_non_selectionne` au dispatch, specs telles quelles + bornes 256/64 KiB, marquage non fiable aux deux endroits + taint du tour via `ApprobationRequise` AD-13, persistance config app + `ConfigurerMcp` + override `OuvrirSession.selection_mcp` jamais réécrit) ; S2 UI (spec gelé + `ServeurMcpEtat` push zéro polling + commandes Explorer/Tester/Ajouter/Retirer + retrait derrière confirmation + syntaxe config plate dans l'idiome `reglages.rs` laissée au build) ; S3 preuve hitl (protocole de mesure point 6 : N ∈ {0, 5, 10, 15, 20}, batterie ~12 prompts, données depuis registres réels, sortie `evidence-e12-s3-seuil-outils/`, interprétation laissée à Gilles). Epic `refined: true`, stories `refined: false` en attente d'approbation Gilles ; tickets.toml verify aligné sur les trois ; checks : status/trace clean.
- Decision: 2026-12-25 — raffinage approuvé par Gilles (« oui ») : les 3 Refined Stories validées, `refined: true` passé aux trois fichiers ; E12 S1 buildable (aucun gate dans l'initiative), S2 après S1, S3 preuve hitl après S1+S2. Check : status/trace clean.
- Decision: 2026-12-26 — Gilles valide E12 S2 (« je valide ») : ligne review → done (commit plan 35b6a93). Open Question #2 du plan S3 tranchée = option A : E12-REQ-04 prouvé en S3 au niveau moteur (test non-réécriture S1 + absence structurelle de chemin d'écriture config) + redémarrage/diff config en live ; le constat « pas de surface override en v1 » est consigné en finding daté à l'evidence — zéro code dans S3. Surface minimale de l'override (chips éditables dans le geste de lancement, traitement AD-22) = ticket dédié Sofia, à écrire par la suite (Gilles 2026-12-26 : « on fera ce petit ticket par la suite ») ; ne bloque ni E12 ni E13 (AD-22).
- Clôture vérifiée par Sofia le 2026-12-26 contre les preuves d'implémentation (pas les statuts enfants), confirmation utilisateur par délégation Gilles (« prends la meilleure solution ») : Done when ci-dessus coché avec ses preuves ; E12-REQ-01..06 tous tenus, INV-1/2/3 satisfaits (deux edges de fenêtre en open items bornés — AI-2 de la rétro) ; aucun OKR en source ; companions [] ; aucun travail dropped (3/3 stories done). Rétro : epic-mcp-stdio-retrospective.md — verdict accepted-with-open-items confirmé Gilles 2026-12-26 (commit 39dc85d) ; decision records AD-23/AD-24/AD-25 écrits le même jour (decision-record-e12-retro/, commit 1da558a) ; open items AI-1..AI-5 nommés, rien ne bloque E13.
