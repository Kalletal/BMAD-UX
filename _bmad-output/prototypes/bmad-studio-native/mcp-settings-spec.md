---
title: "Définition — Réglages · onglet Serveurs MCP"
status: final                   # validé par Gilles le 2026-12-16 (handoff-winston-v2 + confirmation en session) — clos et non-réouvert sauf besoin d'auth distante ou granularité outil-par-agent
created: 2026-12-16
updated: 2026-12-21
author: Sally (bmad-agent-ux-designer)
parent: ux-quick-bmastudio-rust-native.md · EXPERIENCE.md v2
comps: mockups/dashboard-native.html?demo=regmcp
note: "« Cadrer » ici = définir le contrat de cette surface pour clore la discussion (demande Gilles 2026-12-16). Le comp interactif est une première illustration conforme — pas un engagement de périmètre. Wording « bandeau bas » corrigé en « en tête » le 2026-12-21 (décision Gilles, comp approuvé regfloat.png) — correction factuelle de surface, pas une réouverture de périmètre."
---

# Définition — Onglet « Serveurs MCP »

## Surface et entrée

Un **onglet** dans la fenêtre flottante Réglages (jamais une page, jamais son propre écran) — au même titre que « Serveur d'inférence ». Le bandeau commun en tête (« Recherche web des agents », switch SearXNG sans clé — décision Gilles 2026-12-21, aligné sur le comp approuvé regfloat.png) reste visible quel que soit l'onglet actif.

## Contenu — ce qui est DEFINI

| Élément | Contrat |
|---|---|
| Liste des serveurs | Une carte par serveur détecté/configuré : nom, commande de lancement (stdio), dot d'état, pill Actif/Inactif |
| Détection | Au premier affichage, BMAStudio liste les serveurs MCP configurés sur la machine ; chaque connexion est testée avec le même langage que l'inférence (« Connecté », « Injoignable — vérifie la commande ») |
| Sélection d'outils **par session** | Chips cochables sous chaque serveur (contrat hérité du brief Winston : « sélection d'outils par session »). Coché = exposé à la session ; décoché barré. Jamais tout-en-un |
| Persistance | La sélection cochée devient le défaut des prochaines sessions ; un override ponctuel est possible au lancement de session, il ne réécrit pas le défaut |
| Ajouter un serveur | Bouton en pointillé « + Ajouter un serveur MCP… » → formulaire inline : nom + commande stdio (ex. `npx -y @modelcontextprotocol/server-filesystem ~/…`) → test de connexion immédiat → carte créée avec ses outils découverts cochés par défaut |
| Retirer un serveur | Action disponible mais **jamais destructive au clic nu** — confirmation explicite (règle v1 : pas d'action destructrice sans intention claire) |

## Ce qui est HORS périmètre — DEFINIS pour être clos

- Pas de marché/marketplace de serveurs intégré, pas d'installation de paquets depuis BMAStudio
- Pas de serveurs MCP distants avec auth OAuth/tokens (stdio local uniquement dans cette définition ; à rouvrir seulement si un besoin réel apparaît)
- Pas de sélection d'outils fine par *agent* — la granularité est serveur × session, pas plus
- Pas de journal d'appels outils (relève des Sessions/analytics, horizon v1+)

## Recherche web — décision associée (2026-12-16)

Contrainte posée par Gilles : **aucun fournisseur à clé API**. Fait vérifié : les seuls moteurs réellement sans clé sont compatibles SearXNG (auto-hébergé ou instance publique). Un seul moteur réel ⇒ **pas d'écran ni d'onglet dédié** — un simple switch dans le bandeau commun, éteint par défaut (« zéro recherche émise », cohérent zéro-token). Tavily/Brave/Exa sont exclus par la contrainte sans-clé.

## Revalidation

Ce document ne se rouvre que si : un besoin d'auth distante apparaît, ou la granularité outil-par-agent devient une demande explicite. Sinon : gelé après validation de Gilles.