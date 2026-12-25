---
id: 2
type: story
title: "Onglet Serveurs MCP : cartes, chips cochables, ajout inline et retrait derrière confirmation"
parent: epic-mcp-stdio
covers: [E12-REQ-01, E12-REQ-02, E12-REQ-03, E12-REQ-05]
invariants: [INV-1, INV-2]
context: [bmad-ui/src/reglages.rs, bmad-ui/src/main.rs, bmad-ui/src/chat.rs]
after: [1]
refined: false
hitl: false
risk: low
---

# Onglet Serveurs MCP : cartes, chips cochables, ajout inline et retrait derrière confirmation

## Description

Côté UI, conformément au spec **gelé** `mcp-settings-spec.md` (validé Gilles 2026-12-16, wording
corrigé 2026-12-21) : un **onglet « Serveurs MCP »** dans la fenêtre flottante Réglages — jamais une
page, jamais son propre écran. Une carte par serveur (nom, commande de lancement stdio, dot d'état,
pill Actif/Inactif) ; au premier affichage, listing des serveurs configurés + test de chaque
connexion dans le même langage que l'inférence (« Connecté » / « Injoignable — vérifie la commande ») ;
chips cochables par serveur (coché = exposé à la session, décoché barré, jamais tout-en-um) ;
formulaire inline « + Ajouter un serveur MCP… » (nom + commande stdio → test de connexion immédiat →
carte créée avec ses outils découverts cochés par défaut) ; retrait derrière confirmation explicite —
jamais destructif au clic nu. Lane `bmad-ui`, après S1 (l'UI consomme l'API moteur).

**Ce que l'UI consomme du contrat AD-22** (points 1, 3 et 4 — repliés) :

- **État sans polling** : variant additif `EngineEvent::ServeurMcpEtat { serveur, etat }` poussé à
  CHAQUE changement (idiome push `Vivacite`, zéro polling, zéro état deviné) —
  `etat ∈ { SondeEnCours, Connecte { outils }, Injoignable { cause }, Actif { pid }, Arrete { raison } }`.
  Rendu des cartes (spec gelé) : **dot** = verdict de la dernière sonde (vert « Connecté » / rouge
  « Injoignable — vérifie la commande » / accent pulsé « SondeEnCours », même langage que l'inférence) ;
  **pill Actif/Inactif** = état réel du processus (Actif = processus spawné vivant, Inactif =
  configuré sans processus vivant — la sonde terminée rend le pill à Inactif honnêtement, le dot garde
  le verdict). `chat::appliquer` et consommateurs existants ignorent les variants inconnus (garde
  `_ => {}`, discipline AD-14).
- **Commandes additives** : `ExplorerServeursMcp` (premier affichage de l'onglet : listing config
  sans spawn puis sondes — geste autorisé par la lecture E12 de l'INV-1), `TesterServeurMcp { serveur }`
  (re-sonde manuelle), `AjouterServeurMcp { nom, commande }` (sonde immédiate + cache des outils
  découverts — spec gelé : « test de connexion immédiat »), `RetirerServeurMcp { serveur }` (UI derrière
  confirmation explicite ; le moteur tue le processus vivant s'il y en a un, trace `stop{raison:"retrait"}`,
  puis la config est réécrite par l'UI).
- **Formulaire d'ajout** : la commande saisie est envoyée telle que saisie — le moteur la tokenise en
  argv (shell-words, expansion du `~` initial uniquement) et ne la passe JAMAIS à un shell ; l'argv
  validé est logué en texte joiné. Aucune installation de paquets depuis l'app.
- **Chips → défaut** : chaque édition de chips est miroitée au moteur par
  `EngineCommand::ConfigurerMcp` portant l'état MCP + recherche web complet (discipline identité
  AD-21) ; l'UI possède la config, le moteur ne la lit jamais lui-même (AD-18/C-2). Syntaxe plate de
  la config dans l'idiome du parser existant (`reglages.rs`) — la syntaxe exacte est laissée à ce
  build dans cet idiome (non lieuse) ; la sémantique lie : par serveur `nom`, `commande`,
  `outils_coches` (défaut — tous cochés à l'ajout), `outils_decouverts` (cache rafraîchi à chaque
  sonde) ; côté web : état du switch + `url_searxng` dans la même config (E13).
- **Édition en cours de session** : les chips éditées pendant qu'une session vit s'appliquent au
  PROCHAIN appel interne (relecture à chaque assemblage, idiome AD-21), jamais rétroactivement — un
  outil déjà publié et désélectché en cours de tour devient un refus `outil_non_selectionne` typé,
  pas un silence.
- **Garde-fou — aucune surface neuve** : l'approbation après contenu externe réutilise le bandeau V8
  existant (AD-13), le marqueur vit dans les messages, la trace vit au ledger — aucun écran à poser
  pour E12-REQ-06 ; pas d'addendum Sally requis (AD-22 point 4).

## Requirements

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
- **E12-REQ-05 — Processus tiers clairs :** chaque serveur stdio shall être affiché en carte (nom,
  commande de lancement, dot d'état, pill Actif/Inactif) ; le retrait shall passer derrière une
  confirmation explicite — jamais destructif au clic nu.

## Invariants & Boundaries

- Binding invariants : `INV-1` — aucun geste implicite (l'ajout, le test, le retrait sont des gestes
  explicites de Gilles ; le premier affichage de l'onglet déclenche listing local + sondes, rien
  d'autre) ; `INV-2` — les états disent la vérité : « Connecté » / « Injoignable — vérifie la
  commande » sur test réel (la sonde EST la preuve), pill lisant l'état réel du processus, chips
  disant ce qui est exposé — jamais de devinette.
- Must not change : idiomes Réglages existants (onglet Serveur d'inférence, knobs compactage V10/AD-21
  — aucun champ texte libre) ; les autres onglets ne régressent pas ; le system prompt n'est pas
  modifié ; le spec gelé n'est pas rouvert (son « ce qui est DEFINI » est repris mot pour mot).
- Non-goal : marketplace, install de paquets, granularité outil-par-agent, journal d'appels (spec gelé
  — hors périmètre DEFINI pour être clos) ; logique moteur (S1) ; démo hitl (S3).

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| [E12-REQ-01] | Formulaire inline « + Ajouter un serveur MCP… » : nom + commande stdio, serveur joignable | Test de connexion immédiat → carte créée avec ses outils découverts cochés par défaut ; commande envoyée telle que saisie (tokenization côté moteur, jamais shell) ; aucune install de paquets | Revue visuelle AGENTS.md + tests glue UI |
| [E12-REQ-02] | Premier affichage de l'onglet (ExplorerServeursMcp) | Listing config sans spawn puis sondes ; dot = verdict de la dernière sonde (« Connecté » / « Injoignable — vérifie la commande » / SondeEnCours pulsé) dans le langage de l'inférence — INV-2 | Revue visuelle + test réel serveur joignable/injoignable |
| [E12-REQ-03] | Chips cochables par serveur, édition pendant une session vit | Coché = exposé / décoché barré ; édition miroitée via ConfigurerMcp (état complet à chaque édition) ; applicable au PROCHAIN appel interne, jamais rétroactivement (désélection en cours de tour = refus `outil_non_selectionne` typé côté moteur, pas de silence) | Tests glue UI + revue visuelle |
| [E12-REQ-05] | Retrait d'un serveur | Confirmation explicite d'abord — jamais destructif au clic nu ; RetirerServeurMcp tue le processus vivant s'il y en a un (trace stop{raison:"retrait"}), puis l'UI réécrit la config | Revue visuelle + trace serveurs.jsonl |
| États push | Événements ServeurMcpEtat successifs | Pill Actif/Inactif = état réel du processus (sonde terminée → pill Inactif honnête, dot garde le verdict) ; zéro polling ; variants inconnus ignorés par les consommateurs existants (AD-14) | Revue visuelle + tests glue |
| Régression | Onglets Réglages voisins (Serveur d'inférence, Compactage V10) | Intacts, aucun champ texte libre ajouté hors idiome | Revue visuelle + suite existante verte |

- Non-régression : `chat::appliquer` et consommateurs d'événements inchangés (garde `_ => {}`).
- `cargo test --workspace` vert, zéro warning.
- Raffinage : livré 2026-12-25 (Sofia) — contrat AD-22 [ADOPTED] replié mot pour mot ; ce draft passe
  `refined: true` sur approbation Gilles (pattern E11).

Verify : revue visuelle AGENTS.md avec captures (règle du dépôt) — onglet MCP complet, états
honnêtes sur serveur réel joignable et injoignable ; revues thorough step-04 épinglées.

## References

- parent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-gated-externals/tickets/epic-mcp-stdio/epic-mcp-stdio.md, Requirements E12-REQ-01/02/03/05 + Done when
- contrat — AD-22 livrée [ADOPTED] Gilles 2026-12-25 : _bmad-output/program-bmastudio-cockpit/tickets/initiative-gated-externals/tickets/epic-mcp-stdio/decision-record-externals-p5/decision-record-externals-p5.md (point 1 — `ServeurMcpEtat` push zéro polling, dot vs pill, commandes ExplorerServeursMcp/TesterServeurMcp/AjouterServeurMcp/RetirerServeurMcp, argv jamais shell ; point 3 — syntaxe plate dans l'idiome reglages.rs laissée au build, ConfigurerMcp état complet à chaque édition ; point 4 — aucune surface neuve, pas d'addendum Sally requis)
- contract — _bmad-output/prototypes/bmad-studio-native/mcp-settings-spec.md (GELÉ — tableau « ce qui est DEFINI » repris mot pour mot : cartes, détection, chips, persistance, ajout, retrait)
- precedent — idiomes Réglages existants (onglet Serveur d'inférence, knobs compactage V10/AD-21 — aucun champ texte libre)

## Notes

- Raffinage livré 2026-12-25 (Sofia) : critères et verify repliés sur AD-22 [ADOPTED] — l'UI consomme
  l'API moteur de S1 (événements push, commandes additives, miroir ConfigurerMcp) ; le spec gelé prime
  sur toute la surface.
- Note: surface de l'override ponctuel au lancement — le spec gelé nomme le comportement sans
  contracter son écran ; le mécanisme moteur est prêt (`OuvrirSession.selection_mcp`, additif) sans
  surface en v1 (défaut seul exploitable). Point laissé à la discrétion de Gilles (AD-22, notes non
  lieuses) — ne bloque pas cette story.