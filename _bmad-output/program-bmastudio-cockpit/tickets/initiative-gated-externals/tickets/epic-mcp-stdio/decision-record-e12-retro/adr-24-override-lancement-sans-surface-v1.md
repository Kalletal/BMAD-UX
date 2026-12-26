---
title: "AD-24 — Override ponctuel au lancement : pas de surface UI en v1, preuve au niveau moteur (option A, E12-REQ-04)"
template: decision-record
version: 1.0.0
category: decisions
description: "Décision produit Gilles 2026-12-26 consignée par la rétro E12 : le spec gelé nomme un override au lancement sans écran contracté ; v1 prouve le mécanisme moteur (non-réécriture du défaut) et diffère la surface UI."
not_for: "Le mécanisme moteur lui-même (AD-22, tests S1) ; le choix du moment du ticket surface (open — AI-4)."
status: final   # [ADOPTED] Gilles 2026-12-26 (option A, Open Question #2 du plan S3) — gelée au plan S3 + Notes story S3, commit a7eff41 ; consignée a posteriori par la rétro E12
created: "2026-12-26"
updated: "2026-12-26"
sources:
  - _bmad-output/prototypes/bmad-studio-native/mcp-settings-spec.md   # « override ponctuel au lancement » nommé sans écran contracté (spec GELÉ)
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-gated-externals/tickets/epic-mcp-stdio/tickets/story-preuve-hitl-serveur-stdio-reel-defaut-survit-au-redemarrage-plan.md   # OQ#2 tranchée option A, mandat frozen
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-gated-externals/tickets/epic-mcp-stdio/tickets/story-preuve-hitl-serveur-stdio-reel-defaut-survit-au-redemarrage.md   # Notes S3
  - _bmad-output/evidence-e12-s3-seuil-outils/README.md   # P2 (redémarrage réel) + finding 5 (pas de surface v1)
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-gated-externals/tickets/epic-mcp-stdio/epic-mcp-stdio-retrospective.md   # rétro E12 — ADR-2, AGG-6(a)
  - bmad-ui/src/main.rs   # OuvrirSession.selection_mcp: None (voie moteur)
  - bmad-ui/src/rail.rs   # idem (voie rail)
---

# AD-24 — Override ponctuel au lancement : pas de surface UI en v1

## Contexte

Le spec gelé `mcp-settings-spec.md` nomme « un override ponctuel est possible au lancement de
session » sans contracter d'écran ; E12-REQ-04 porte « le défaut coché survit au redémarrage ; un
override ponctuel au lancement ne réécrit pas le défaut ». L'Open Question #2 du plan S3 demandait
de trancher la forme de la preuve.

## Décision

**Option A (Gilles, 2026-12-26) : pas de surface UI d'override en v1.** Le mécanisme est prouvé au
niveau moteur : `OuvrirSession.selection_mcp: None` aux deux chemins (`main.rs`, `rail.rs`) — absence
structurelle de tout chemin d'écriture config au lancement — + tests S1
(`defaut_miroite_override_memoire_seule`, `config_disque_non_reecrite_au_boot`) + redémarrage réel
avec config re-diffée IDENTIQUE (S3 P2). La surface minimale (chips éditables dans le geste de
lancement, traitement AD-22) est un ticket Sofia différé — « on fera ce petit ticket par la suite »
(Gilles 2026-12-26).

## Pourquoi

- **Affecte l'interprétation d'un spec GELÉ** : sans record, tout lecteur suivant re-flaggerait
  « override nommé au spec, aucun écran » (c'est exactement le finding 5 de l'evidence). Ce record
  stoppe le re-flag : la déviation est une décision datée, pas un oubli.
- **Trade-off réel** : preuve moteur + tests (coût faible, livré et prouvé live) vs surface UI
  complète (coût d'un slice S2-scale, non planifié en P5).
- **Réversible** : ajouter la surface plus tard ne change aucun format persisté.

## Ce que ça gouverne

E12-REQ-04 ; INV-3 (l'override mémoire ne réécrit jamais le défaut disque). La surface future est une
décision produit neuve au moment choisi — ne bloque ni E12 ni E13.