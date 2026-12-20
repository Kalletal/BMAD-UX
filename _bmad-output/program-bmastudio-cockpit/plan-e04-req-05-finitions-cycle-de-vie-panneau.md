---
title: 'E04-REQ-05 — Finitions du cycle de vie des panneaux flottants'
type: feature
ticket: '' # hors entrée : EARS-REQ-05 est couvert par l'entry 2.1 (built) ; ce plan porte le slice de finitions qu'elle a différé
created: '2026-12-20'
status: draft
baseline_revision: baa0500a4b29ff193009a3edf8324287a74c25c9
route: full
route_source: auto
risk: medium # surface d'interaction centrale (pile Esc, backdrop, z-ordre des clics déjà écornée une fois — finding Gilles 2026-12-20) ; lecture seule donc pas de risque métier au-delà du cockpit lui-même
review: ''
review_source: ''
lenses_ran: []
review_loop_iteration: 0
context:
  - _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-native-views/tickets/epic-panneaux-vues/epic-panneaux-vues.md
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E04-REQ-05 (exigence epic-panneaux-vues ; entrée 2.1 built, ce slice = les « finitions cycle de vie panneau » que son plan a différées) / INV-3 sans objet direct ici — aucune donnée lue ni affichée ne change dans ce slice.

**Problem:** Le contrat E04-REQ-05 (panneau flottant au-dessus du catalogue permanent, Esc referme la couche du dessus, pile E03) est déjà tenu et prouvé par les slices REQ-01/02/03 — mais le CYCLE DE VIE est sans motion : un panneau apparaît et disparaît en un frame sec (backdrop inclus), alors qu'EXPERIENCE.md contracte « tween explicites 120–180 ms hors signature ». C'est exactement la finition que le plan S1 a renvoyée à « slice ultérieur ».

**Approach:** (PROPOSÉ — en attente de la réponse OQ-1) Poser l'ouverture/fermeture animées des couches : backdrop qui se fane, panneau qui entre/sort par un léger fade+scale dans la fenêtre 120–180 ms, fermeture rejouée avant le pop réel de la pile ; sémantique Esc/backdrop strictement inchangée (mêmes effets observables au terme de l'animation), captures avant/après consignées.

## Boundaries & Constraints

**Always:** le catalogue dessous reste visible et intact à chaque instant du cycle de vie (jamais remplacé — E04-REQ-05 littéral) ; Esc referme la couche DU DESSUS quelle que soit l'animation en cours ; aucune nouvelle dépendance.

**Never:** pas de changement des contenus de panneaux (Sprint/Documents/Sessions), pas de refactor du tween trois-fois en composant partagé (politique « copie de discipline » du repo) ; pas de modification `bmad-core` ni des watchers ; la story 2.1 et le plan S2 restent closés — ce slice n'y touche pas.

## I/O & Edge-Case Matrix

(à figer après OQ-1 — voir ci-dessous)

</frozen-after-approval>

## Code Map

- `bmad-ui/src/rail.rs` -- LE cœur du cycle de vie : `Couche`, `NavState{couches,…}` (:122-158), `ouvrir_couche/ouvrir_palette/pop_couche` (:193-214) ; rendu `dessiner_couches` (:667-770) avec l'ordre d'allocation z-ordre documenté (rects cartes → backdrop plein écran → contenu peint) — NE PAS régresser cet ordre (finding Gilles 2026-12-20 sur les clics avalés par le backdrop) ; `geom_couche` (:586) cascade par profondeur.
- `bmad-ui/src/main.rs` -- touche Échap : pop direct si pile non vide (:507-508) ; appel unique à `rail::dessiner_couches` (:552) ; idiomes tween existants : `request_repaint()` pendant la transition, helper partagé `css_bezier` (:1016), tweens datés `{debut,…}` + facteur échantillonné (rail D1 ~:169-187, `facteur_tween` :288).
- `bmad-ui/src/tickets_view.rs` -- `peindre_panneau(ui, rect, vue, interactive)` (:422) et `teinte(couleur, alpha)` (:320) : le fondu alpha existe déjà comme idiome dans ce module (pages du glissement) — répliquer la discipline pour un fade global de panneau ; `PANNEAU_W/H` 680×540 (:300-301).
- `bmad-ui/src/documents_view.rs` -- même discipline, son propre fondu de page déjà présent (copie) ; signature `peindre_panneau(ui, rect, racine, disque, version_vn, etat, top)` à préserver.
- `bmad-ui/src/rail.rs::peindre_panneau_sessions` (:601) -- panneau statique Sessions : reçoit le même fade via son paramètre rect/alpha ajouté ici.
- `_bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md` -- contrat Motion (« tween explicites 120–180 ms hors signature », « état pressé scale .98 ~60 ms ») ; la ligne Dock épics (.3 s motion.slide) est un contrat v1 non livré — HORS périmètre de ce slice.

## Tasks & Acceptance

(à figer après OQ-1.)

**Execution:**
- [ ] (provisoire, OQ-1 = A) `bmad-ui/src/rail.rs` -- état « fermeture en cours » dans la pile (sortie rejouée avant pop réel ; un nouvel Esc/backdrop pendant la sortie termine la pile d'un cran sans animation supplémentaire), ouverture avec tween daté + `request_repaint` tant qu'il tourne.
- [ ] (provisoire, OQ-1 = A) `bmad-ui/src/rail.rs`, `tickets_view.rs`, `documents_view.rs` -- fade backdrop + entrée/sortie panneau (fade+scale léger ≤ 180 ms) appliqués en aval aux trois peintres de panneaux sans changer leurs signatures sémantiques ; couleurs via l'idiome `teinte`.
- [ ] Tests : sortie rejouée puis pop effectif, pile intacts pendant la fermeture, anti-doublon ouverture conservé — couvrant chaque ligne de matrice figée.

**Acceptance Criteria:**
- E04-REQ-05: WHEN un panneau s'ouvre ou se referme sur build réel, THEN il vit en panneau flottant au-dessus du catalogue permanent à chaque frame du cycle (jamais remplacé), et Esc referme la couche du dessus — captures avant/après consignées dans ce plan (AGENTS.md).

## Implementation Notes

<!-- Append-only ; vide à la planification. -->

## Plan Change Log

2026-12-20 — création du brouillon pour le slice de finitions E04-REQ-05 différé par les plans S1/S2 (aucune entrée d'arbre résolue : `find E04-REQ-05` → « no ticket matches » ; l'exigence vit en `covers` de l'entry 2.1, built). Scope en attente de la réponse OQ-1 avant figeage du bloc gelé et des tâches.

## Review Triage Log

## Design Notes

## Verification

**Commands:**
- `cargo test -p bmad-ui` -- expected: tous les tests verts, dont la suite rail/pile existante intacte + nouveaux tests de cycle de vie.
- `cargo clippy --workspace --all-targets --manifest-path Cargo.toml -- -D warnings` -- expected: zéro avertissement.

**Manual checks (revue visuelle AGENTS.md — obligatoire ce slice) :**
- Build réel lancé sur ce repo : ouvrir chaque panneau (Sprint, Documents, Sessions) → capture de la transition ; Esc → capture fermeture ; pile empilée ×2 puis double-Esc ; clic backdrop pendant une sortie. Catalogue intact entre les étapes à chaque capture.

## Open Questions

1. **Portée du slice « finitions cycle de vie panneau E04-REQ-05 » — que veut-on livrer exactement ?**
   - **A — Motion du cycle de vie (proposition)** : ouverture/fermeture animées des panneaux et du backdrop (fade, léger scale, 120–180 ms selon le contrat EXPERIENCE.md « tween explicites hors signature »), fermeture rejouée avant pop réel ; sémantique Esc/backdrop/pile strictement inchangée au terme. C'est la finition que le plan S1 nommait différée sous ce titre exact. Coût : ~200 l. dans rail.rs + propagation du fade aux trois panneaux ; risque de régression sur les clics/z-ordre — d'où la revue soignée et les captures.
   - **B — Rien à construire** : au littéral, EARS-05 est déjà tenu et prouvé (panneau flottant jamais remplaçant + Esc pop top, vérifiés REQ-02/REQ-03 avec captures) ; on closait la requirement sur le board et on passait à la suite (`tickets.py next` → 3.1 « La fenêtre Réglages posée au contrat et persistante », ready to start).
   - **C — Autre chose** : Gilles a en tête une autre finition (ex. recentering de la cascade, états hover/pressé des panneaux, focus clavier…) — à décrire ; le plan se rescope alors.