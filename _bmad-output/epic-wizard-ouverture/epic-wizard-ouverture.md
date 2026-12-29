---
tracker_id: ""
type: epic
title: "Wizard d'ouverture : le choix du module, l'installation à la fin"
parent: ""
covers: []
okrs: []
invariants: ["INV-1", "INV-2", "INV-3"]
sources:
  - _bmad-output/program-bmastudio-cockpit/deferred-work.md
  - _bmad-output/epic-bootstrap-projet-neuf/epic-bootstrap-projet-neuf.md
companions: []
after: []
refined: false
risk: high
---

# Wizard d'ouverture : le choix du module, l'installation à la fin

## Description

Quand aucun projet n'est ouvert ni mémorisé, l'app ouvre un wizard à la place du
sélecteur de répertoire. L'utilisateur choisit le module pendant le wizard (BMAD ou GDS) ;
l'installation — téléchargement des sources — a lieu à la fin, selon le choix : sources
BMAD v7.1.3 ou sources GDS v6.12. Le wizard remplace le panneau projet dans ce seul cas ;
la relance sur un root mémorisé reste inchangée.

## Outcome

Un premier lancement produit un projet installé et vivant, sans que l'utilisateur ait à
connaître les sources, les versions ni les répertoires.

## OKRs

Aucun OKR déclaré à ce stade — à fixer au raffinement, après les passes John, Winston, Sally.

## Invariants

- **INV-1 — Installation vérifiée :** toute source téléchargée shall être vérifiée avant activation.
- **INV-2 — Jamais de faux vert :** IF l'installation échoue, THEN l'app shall afficher l'échec typé, jamais un projet « prêt » silencieux.
- **INV-3 — Filesystem = DB :** l'état d'installation shall vivre sur disque, jamais en mémoire seule.

## Boundaries

- Hors périmètre : toute autre source que BMAD v7.1.3 et GDS v6.12 ; la mise à jour d'un
  projet déjà installé ; le choix de module sur un root mémorisé (relance inchangée).
- Prérequis : E15 clôturé (2 stories en review au 2026-12-29).

## Done when

Un premier lancement sans projet mémorisé ouvre le wizard ; le choix BMAD ou GDS y est
fait ; à la fin du wizard, les sources choisies sont téléchargées, vérifiées et installées.

## Notes

- Decision: 2026-12-29 — l'installation se fait à la fin du wizard, après le choix du
  module : sources BMAD v7.1.3 ou GDS v6.12 (Gilles).
- Decision: 2026-12-29 — passes requises avant le découpage : John (produit GDS, inconnu
  de Gilles), Winston (deuxième source versionnée, moule AD-27…AD-32), Sally (comps wizard
  + sync EXPERIENCE.md « Panneau projet »).
- Open question: GDS v6.12 — qu'est-ce que l'utilisateur gagne, en un paragraphe produit ? (John)
- Open question: source GDS — où télécharger, comment vérifier et verrouiller la version ? (Winston)
- Open question: relance directe sur root mémorisé inchangée ? (à confirmer par Gilles)