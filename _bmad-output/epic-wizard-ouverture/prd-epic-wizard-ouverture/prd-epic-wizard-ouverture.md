---
title: "PRD epic — Wizard d'ouverture (choix BMAD / GDS)"
status: draft
created: "2026-12-29"
sources:
  - ../epic-wizard-ouverture.md
  - https://game-dev-studio-docs.bmad-method.org/
  - https://github.com/bmad-code-org/bmad-module-game-dev-studio/blob/main/README.md
---

# PRD epic — Wizard d'ouverture

## Le problème

Un premier lancement sans projet mémorisé ouvre aujourd'hui le sélecteur de répertoire.
L'utilisateur doit savoir où mettre ses sources, quelles versions installer, et comment
vérifier que l'installation est bonne — trois questions qu'il ne devrait pas avoir à se
poser. Le wizard les absorbe : il demande le choix, puis installe.

## Ce que chaque choix promet

| Choix | Sources | Ce que l'utilisateur obtient |
|---|---|---|
| **BMAD** | BMAD-METHOD v7.1.3 (5 bundles, 30 skills) | La méthode logicielle complète : agents, epics, stories, builds vérifiés. Pour construire un logiciel. |
| **GDS** | Game Dev Studio v6.12 (repo `bmad-module-game-dev-studio`) | La méthode adaptée aux jeux : GDD (21 types de jeux), narrative design, architecture par moteur (Unity, Unreal, Godot, Roblox), production epic-driven, prototypage rapide. Pour construire un jeu. GDS fonctionne seul, sans le module BMM. |

Les deux choix sont présentés sur un pied d'égalité : aucun n'est le « défaut » de
l'autre. Le wizard ne doit pas deviner pour l'utilisateur — le choix est explicite, et
l'installation n'a lieu qu'après.

## Le parcours

1. Aucun projet ouvert ni mémorisé → le wizard apparaît à la place du panneau projet.
2. L'utilisateur choisit BMAD ou GDS (et le répertoire du projet).
3. Le wizard télécharge les sources choisies, les vérifie, les installe.
4. Échec à une étape → échec typé, jamais un projet « prêt » silencieux (INV-2) ; l'utilisateur
   peut réessayer sans perdre son choix.
5. Succès → le projet est ouvert, vivant, et mémorisé pour les relances directes.

La relance sur un root mémorisé reste inchangée : pas de wizard.

## Ce que le wizard ne fait pas

- Il n'installe pas les deux modules ensemble — un projet naît avec un seul choix.
- Il ne met pas à jour un projet déjà installé.
- Il ne promet pas de GDS v7 : la source livrée est v6.12, dite telle quelle.

## Chunky story slice map (proposition pour Sofia)

- **S1 « Le wizard choisit »** — apparition conditionnelle, choix BMAD/GDS, répertoire ;
  aucune installation. Vérifiable : le wizard se comporte correctement avec et sans
  projet mémorisé.
- **S2 « L'installation à la fin »** — téléchargement, vérification et installation des
  sources choisies (BMAD v7.1.3, GDS v6.12), échec typé. Vérifiable de bout en bout :
  un premier lancement produit un projet installé et vivant.

## Open questions

- Le choix GDS demande-t-il un moteur (Unity/Unreal/Godot/Roblox) dès le wizard, ou plus
  tard dans le flux GDS ? (John + Sally — la doc GDS fait ce choix dans ses propres
  workflows ; le wizard peut rester muet dessus.)
- Un utilisateur peut-il changer de choix après installation ? (Hors périmètre v1 : non.)