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
pill Actif/Inactif) ; au premier affichage, listing des serveurs configurés sur la machine + test de
chaque connexion dans le même langage que l'inférence (« Connecté » / « Injoignable — vérifie la
commande ») ; chips cochables par serveur (coché = exposé à la session, décoché barré, jamais
tout-en-um) ; formulaire inline « + Ajouter un serveur MCP… » (nom + commande stdio → test de
connexion immédiat → carte créée avec ses outils découverts cochés par défaut) ; retrait derrière
confirmation explicite — jamais destructif au clic nu. Lane `bmad-ui`, après S1 (l'UI consomme
l'API moteur : listing, test, sélection).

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
  explicites de Gilles) ; `INV-2` — les états disent la vérité : « Connecté » / « Injoignable —
  vérifie la commande » sur test réel, pill lisant l'état réel du processus, chips disant ce qui est
  exposé — jamais de devinette.
- Must not change : idiomes Réglages existants (onglet Serveur d'inférence, knobs compactage V10/AD-21
  — aucun champ texte libre) ; les autres onglets ne régressent pas.
- Non-goal : marketplace, install de paquets, granularité outil-par-agent, journal d'appels (spec gelé
  — hors périmètre DEFINI pour être clos) ; logique moteur (S1) ; démo hitl (S3).

## Verification

- Revue visuelle AGENTS.md avec captures : onglet MCP (cartes avec nom/commande/dot/pill), formulaire
  d'ajout inline → test immédiat → carte créée aux outils découverts cochés par défaut, chips
  (coché = exposé / décoché barré), confirmation explicite au retrait.
- États honnêtes sur test réel : « Connecté » / « Injoignable — vérifie la commande » (INV-2) ; pill
  Actif/Inactif cohérente avec l'état du processus tiers.
- Non-régression : onglets Réglages voisins (Serveur d'inférence, section Compactage du contexte V10).
- Tests glue UI là où l'idiome le permet (validation formulaire, état des chips).
- Raffinage : ce draft ne devient `refined: true` qu'après le record du run arch [ADOPTED] (API moteur
  + éventuelle surface de confirmation du garde-fou), contrat replié mot pour mot.