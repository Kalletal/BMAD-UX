---
tracker_id: ""
type: epic
title: "Les vues du projet en panneaux flottants"
parent: initiative-native-views
covers: ["INIT-02"]
okrs: []
invariants: ["INV-2", "INV-3"]
sources:
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-native-views/initiative-native-views.md
  - _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md   # P2 (Sprint/Kanban, ticket tree, Documents, Sessions en panneaux flottants), table des crates bmad-core (ticket tree)
  - _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md                              # contrats surface : panneaux flottants au-dessus du cockpit permanent, rail + tooltips
companions: []
after: [epic-cockpit-vivant-nav]
status: done
refined: true
risk: medium   # vues en lecture seule sur données réelles ; parseur ticket tree étendu dans bmad-core (INV-3 direct)
---

# Les vues du projet en panneaux flottants (P2 corps)

## Description

Sprint/Kanban et le ticket tree lus depuis les `tickets.toml` réels du repo (parseur de l'arbre d'epics étendu dans `bmad-core`, lecture directe du disque), la vue Documents sur `_bmad-output/`, et Sessions en shell honnête — tout affiché dans des panneaux flottants au-dessus du cockpit permanent, jamais une page qui remplace la vue (contrat UX v2). Deux stories prévues au raffinage : S1 = le couple ticket tree/Sprint (même lane de parsing + rendu d'état), S2 = Documents + Sessions.

## Outcome

Gilles ouvre son vrai projet BMAD et ses tickets, docs et sessions s'affichent en panneaux flottants qui suivent les snapshots vN — sans jamais que le catalogue sous-jacent ne soit remplacé par une page.

## OKRs

Pas d'OKR en source ; critère P2 du doc : « 5 vues live » avec décompte validé Gilles 2026-12-17 (catalogue Skills P1, Sprint/Kanban+tree tickets, Documents, Sessions, Réglages — vue Agents hors P2).

| ID | Measure | Baseline | Passable | Good | Excellent | How Measured | Owning Stories |
| --- | --- | --- | --- | --- | --- | --- | --- |
| — | Aucun (pas d'OKR en source) | — | Vues live sur ce repo via snapshots vN | idem | idem | Démo build réel + revue visuelle AGENTS.md | S1 tickets réels panneau vivant, S2 Documents + Sessions honnêtes |

## Invariants

- **INV-2 — Jamais de faux vert :** la vue Sessions affiche « — » / offline sans moteur (P3) ; aucun état inventé.
- **INV-3 — Le filesystem est la base :** ticket tree, statuts et documents sont lus du disque à chaque snapshot vN ; les plans Amelia restent hors affichage shipped.

## Requirements

- **E04-REQ-01 — Arbre de tickets typé depuis le disque :** WHEN le parseur `bmad-core` lit un `tickets.toml` réel du repo, THEN il rend un modèle typé de l'arbre epics/initiatives/stories avec statuts, en lecture directe du fichier (INV-3).
- **E04-REQ-02 — Vue Sprint drill-down paginée vivante :** WHEN la vue Sprint s'affiche, THEN elle rend l'arbre réel du repo page par page (initiatives → épics → stories, glissement latéral entre pages, contrat comp `sprint-panel-drilldown.html` validé Gilles 2026-12-20) depuis le snapshot vN courant, et se met à jour à chaque nouveau snapshot sans redémarrer l'app.
- **E04-REQ-03 — Documents en direct du disque :** WHEN la vue Documents s'affiche, THEN elle rend `_bmad-output/` lu directement du disque en drill-down paginé (répertoires → fichiers, glissement latéral entre pages, fil d'ariane pour remonter, contrat comp `documents-panel-drilldown.html` validé Gilles 2026-12-20), et au clic sur un fichier elle glisse vers un **aperçu en place** du fichier (texte brut — la preview markdown reste P4 ; édition = hors périmètre).
- **E04-REQ-04 — Sessions honnêtement offline :** WHEN la vue Sessions s'affiche sans moteur (`bmad-engine` coquille), THEN elle montre « — » / offline avec le vocabulaire des dots de la plomberie E03 — aucun état inventé (INV-2).
- **E04-REQ-05 — Panneaux flottants au-dessus du cockpit :** WHEN une vue s'ouvre ou se referme, THEN elle vit dans un panneau flottant au-dessus du catalogue permanent et ne remplace jamais la vue sous-jacente ; Esc referme la couche du dessus (pile E03).

## Done when

- [x] Vue Sprint drill-down paginée (initiatives → épics → stories) rendue depuis les `tickets.toml` réels de ce repo, mise à jour à chaque snapshot vN sans redémarrer l'app.
- [x] Documents rendus en drill-down paginé sur `_bmad-output/` lu en direct du disque ; clic fichier → aperçu en place en texte brut (preview markdown = P4), fil d'ariane pour remonter.
- [x] Sessions affiché honnêtement vide/offline (« — ») avec le vocabulaire des dots de la plomberie P2.
- [x] Chaque vue ouvre et se referme en panneau flottant au-dessus du cockpit permanent ; Esc referme la couche du dessus (pile héritée de l'epic 1).
- [x] Revue visuelle selon la règle du repo (`AGENTS.md`, 2026-12-17) : captures avant/après par vue dans le plan.

## Boundaries

- Non-goal : vue Agents — hors décompte P2 validé Gilles (Decision initiative 2026-12-17).
- Non-goal : preview markdown cliquable depuis chat, palette sur données réelles — P4 ; édition de tickets depuis l'app — hors périmètre v2.x initial.

## References

- [parent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-native-views/initiative-native-views.md, section Description]
- [ux-system — _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md, section Information Architecture (panneaux flottants au-dessus du cockpit)]
- [solution-design — _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md, sections Rollout P2 + table des crates bmad-core]

## Notes

- Assumption: le catalogue natif de P1 sert de fond permanent du cockpit jusqu'à la vraie table ronde P6 (Decision initiative 2026-12-17).
- Decision: 2026-12-19 — raffinage sans prd-epic : vues en lecture seule au contrat UX v2 figé (panneaux flottants, EXPERIENCE.md#Information Architecture), décompte des 5 vues validé Gilles (Decision initiative 2026-12-17) ; aucune question produit ouverte. IDs E04-REQ-* mintés ici (E01/E02 pris par P1).
- Decision: 2026-12-19 — offres non sollicitées Sally / Winston passées : contrats surface et décision d'archi partagée (parseur dans bmad-core, INV-3) déjà réglés par le solution design v2.0.0 ; l'édition de tickets depuis l'app reste hors périmètre v2.x initial.
- Decision: 2026-12-19 — découpe en 2 stories validée Gilles, conforme aux « deux stories prévues au raffinage » de la Description : S1 parseur + Sprint/Kanban/tree (EARS-01/02) avec le cycle de vie panneau posé (EARS-05, premier consumer), S2 Documents + Sessions honnêtes (EARS-03/04). Toutes les stories détaillées dès l'inception par défaut demandé Gilles.
- Decision: 2026-12-20 — E04-REQ-02 retayé avec son ID conservé : **pas de tableau kanban dans ce produit** — le terme « Sprint/Kanban » du solution design P2 et du raffinage initial n'a jamais reçu de comp ; Sally a dessiné à la demande de Gilles la vue validée = **drill-down paginé** (liste d'initiatives → glissement vers les épics → glissement vers les stories, fil d'ariane pour remonter, page vide honnête si non découpé). Contrat : `_bmad-output/prototypes/bmad-studio-native/mockups/sprint-panel-drilldown.html` validé à l'œil par Gilles 2026-12-20. Slugs/fichiers gardant « kanban » = identifiants stables, non renommés (join des plans par id d'entrée).
- Decision: 2026-12-20 — E04-REQ-03 retayé avec son ID conservé : après le drill-down Sprint, Gilles a demandé pour Documents la **même mécanique de drill-down glissant** ; Sally l'a dessinée et Gilles l'a validée à l'œil sur le comp `_bmad-output/prototypes/bmad-studio-native/mockups/documents-panel-drilldown.html` (2026-12-20). Geste du clic fichier tranché par Gilles via le toggle A/B du comp : **« aperçu en place »** (page texte brut) plutôt que « ouvrir avec l'app par défaut » — le xdg-open du build `5aa39c5` sort du contrat P2 validé ; la vue markdown reste P4 et l'édition de fichiers hors périmètre (« peut-être qu'on rajoutera des options d'édition plus tard », Gilles 2026-12-20 — noté, pas engagement). Le build `5aa39c5` (liste plate + ouverture externe) sera rebâti au comp validé dans un nouveau slice.
- Decision: 2026-12-20 — renégociation humaine post-build du geste fichier E04-REQ-03 (demandée par Gilles sur `2e0ed92`, avant de passer à la suite) : **les images s'affichent dans l'aperçu en place** — PNG/JPEG décodés du disque et peints comme texture ajustée au cadre ; les formats d'image connus non décodés (GIF/WebP/BMP), les fichiers au-delà de 16 Mo et les fichiers corrompus sont des états NOMMÉS avec leur motif (jamais le charabia « fichier non UTF-8 » de l'ancien chemin texte). GIF/WebP/BMP : à proposer à Gilles plus tard s'il les veut.
- Decision: 2026-12-21 — epic clôturée par Gilles après check de clôture indépendant (session Bionic lecture seule, section Closure de validate.md) : les 5 lignes du Done when, E04-REQ-01..05 et INV-2/INV-3 prouvés ou prouvés-sous-contrainte contre les preuves d'implémentation (commits vérifiés, captures disque inspectées, `cargo test -p bmad-ui -p bmad-core` rejoué vert — 76 tests). Contraintes consignées : aucune capture disque persistée pour E04-REQ-03/04 (contrainte de transport dite à chaque occurrence selon AGENTS.md 2026-12-17, acceptation visuelle humaine obtenue — `baa0500`) ; review par sous-agent indépendant reportée aux passes quick futures (règle AGENTS.md 2026-12-21, postérieure à S2). Rétrospective offerte à Gilles au moment de la clôture, non réclamée — disponible a posteriori (`bmad-retrospective`). Aucun travail dropped : les non-goals sont des Boundaries datés.