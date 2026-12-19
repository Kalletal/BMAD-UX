---
title: "Brief UX — Écran connexion au serveur d'inférence (BMAStudio)"
status: final
created: 2026-12-16
updated: 2026-12-16
for: Sally — bmad-agent-ux-designer
parent: solution-design-bmastudio-cockpit.md (section « Flux de connexion au serveur d'inférence »)
---

# Brief UX — Écran connexion au serveur d'inférence

## Contexte en trois lignes

BMAStudio exécute ses agents contre **Qwen4 servi par LM Studio** sur le PC fixe de Gilles, joint via accès distant. Il faut un écran Réglages où l'utilisateur branche ce serveur et vérifie qu'il répond — avant P3 (moteur). Aucun pixel n'est encore designé : c'est ton terrain.

## Contrat technique figé (ce que la surface DOIT gérer)

- **Champs** : URL de base du serveur (`http://localhost:1234/v1` en défaut pré-rempli), clé API optionnelle, timeout.
- **Action unique** : bouton « Tester la connexion » → ping réel `GET /v1/models` côté Rust. Résultat attendu : **la liste des modèles réellement chargés s'affiche dans la surface** (choix dans une liste vérifiée — jamais de saisie libre d'un nom de modèle).
- **Trois états uniques**, réutilisant le système de dots/pills existant (DESIGN.md `status-presence-dot`) : `connecté` / `injoignable` / `test en cours`. Pas de quatrième état inventé.
- **Cas vide / erreur** à traiter obligatoirement (cohérence EXPERIENCE.md « State Patterns ») : serveur éteint, modèle non chargé, timeout — chaque cas a un message français chaud + une action récupérable (« vérifie que LM Studio est lancé », bouton réessayer).

## Contrats hérités qui te lient

- [DESIGN.md](../prototypes/bmad-studio/DESIGN.md) : dark-first, accent cool blue réservé au live/actionnable, radius/pill/typo conformes ; ombres = popups uniquement.
- [EXPERIENCE.md](../prototypes/bmad-studio/EXPERIENCE.md) : **la nav « Réglages » n'existe pas encore dans l'IA** — la créer proprement (sidebar), sans voler de place au dashboard ; fraîcheur visible plutôt qu'état périmé silencieux ; zéro-token → aucune requête modèle implicite depuis cet écran, le ping `/v1/models` est gratuit.

## Ce qui t'appartient (décisions UX)

Placement et forme de la section Réglages ; comportement exact des trois états ; wording des messages d'erreur/vide ; interaction entre liste des modèles chargés et sélection du modèle par défaut pour l'app.

## Hors périmètre pour CE brief (pas dans ce premier écran)

Édition des tiers `[core.models]` quick/standard/deep (écran séparé ultérieur — lit `_bmad/custom/config.user.toml`) ; analytics de latence ; multi-serveurs d'inférence.

**À anticiper dès la structure de la nav « Réglages » (P5, Annexe A du doc parent)** : le périmètre des Réglages va grossir — ajout de serveurs MCP avec sélection d'outils par session, activation optionnelle de la recherche web (fournisseur + clé). Concevoir l'écran connexion comme un sous-écran extensible (« Serveur d'inférence » parmi une liste de paramètres), pas comme LA page entière.
