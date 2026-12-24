---
title: 'Palette Ctrl+K : drag du scrollbar continu et lignes cliquables'
type: bugfix
ticket: ''
created: '2026-12-24'
status: built
baseline_revision: '6b60558aa5b0fe323862d1ca2403fee8c1462fe2'
route: oneshot
route_source: pinned
risk: medium
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context:
  - bmad-ui/src/palette.rs
  - bmad-ui/src/documents_view.rs
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/tickets/story-palette-ctrl-k-sur-donnees-reelles-et-budget-affiche-dans-le-plan.md
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Deux défauts souris remontés par Gilles sur la palette Ctrl+K : (1) le drag du thumb de scrollbar ne suit pas le pointeur en un seul geste — le contrôle se perd en pleine gestuelle et il faut relâcher puis re-cliquer pour reprendre la main ; (2) les lignes de résultats ne produisent aucun effet observable au clic (« pas cliquables »).

**Approach:** rendre le drag du thumb continu en un seul geste (l'auto-scroll par frame vers la ligne sélectionnée ne doit pas combattre le geste du pointeur), et donner au clic sur une ligne la MÊME action validée que `Enter` (copie `/{slug}` + pied « Copié … » + fermeture) — cliquer un résultat devient une référence, jamais un envoi ni une ouverture.

## Boundaries & Constraints

**Always:** contrat V4 intact (copie = référence ; aucun envoi ni ouverture, au `Enter` comme au clic) ; wordings figés mot pour mot ; pile Esc E03 + anti-doublon `Ctrl+K` intacts ; géométrie et idiomes validés (lignes 40 px, scrollbar overlay 8 px) conservés ; aucun nouveau token.

**Never:** toucher `budget_calibre`/son câblage ni la barre de budget du chat (hors périmètre de ce bug) ; réintroduire un auto-scroll qui s'applique à chaque frame indépendamment du geste ; faire du clic une ouverture d'un skill (pas de parseur slash — E10-REQ-05/06 hors périmètre).

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| BUG-1 | Drag thumb un geste | Palette ouverte, liste overflowante ; press sur le thumb + déplacement continu vers le bas | `scroll` suit le geste frame par frame jusqu'à `overflow` SANS relâcher ni re-grabber ; le thumb peint reste sous le pointeur | — |
| BUG-1 | Drag puis flèches | Drag terminé ; ensuite ↑↓ | L'auto-scroll vers la sélection fonctionne toujours pour la navigation clavier (la sélection reste visible) | — |
| BUG-2 | Clic sur une ligne | Clic press+release sur une ligne de résultat | Même effet que `Enter` sur cette ligne : `/{slug}` copié, pied « Copié … », fermeture ~1,1 s ; aucun envoi ni ouverture | — |
| BUG-2 | Clic hors carte | Clic sur le backdrop | La pile se referme (idiome backdrop inchangé) ; pas de copie parasite | — |
</frozen-after-approval>

## Implementation Notes

Route oneshot : correctif d'interaction ciblé et borné sur du code frais (palette livrée le jour même), utilisateur présent ; la revue visuelle AGENTS.md compense l'absence d'approbation de plan. Reproduire d'abord en test headless egui (harnais `tests_peinture` existant) : un test qui échoue sur le code actuel gèle chaque bug avant correctif.

- 2026-12-24 — reproduction gelée AVANT correctif : `drag_thumb_un_geste_descend_tout_en_bas` échouait avec `scroll = 24 / 954` en un seul geste (l'auto-scroll ramenait le scroll à chaque frame) ; `clic_ligne_valide_comme_enter` échouait avec `copies = []` (le clic ne faisait que re-sélectionner). 166 autres tests verts au même instant.
- Correctif BUG-1 : champ privé `selection_avant` dans `EtatPalette` ; l'auto-scroll de `peindre_liste` ne se déclenche plus QUE sur un changement de sélection, et jamais tant qu'un bouton est enfoncé (`pointer.any_down()`) — le drag du thumb suit le geste frame par frame, et `selection_avant` continue de suivre la sélection pendant le geste (sans snap) pour qu'aucun snap tardif ne se déclenche après le relâchement. ↑↓ / survol / saisie conservent l'auto-scroll vers la sélection (matrice BUG-1 ligne 2).
- Correctif BUG-2 : helper `valider_ligne(ctx, etat, ligne)` — UNE SEULE implémentation pour `Enter` ET le clic (commande canonique via `slug_commande`, copie `/{slug}` + armement copie→fermeture, contrat V4 inchangé : référence, jamais envoi ni ouverture). Le clic capture la ligne clonée dans la boucle (`clic: Option<LignePalette>`) et valide APRÈS la boucle : l'itérateur retient un emprunt de `etat.lignes`, incompatible avec `&mut EtatPalette` dans la boucle. Validation gated pendant la fenêtre « Copié … » comme le clavier.
- Fichier touché : `bmad-ui/src/palette.rs` uniquement (doc-module + doc `slug_commande` mises à jour pour dire « `Enter` OU clic »). Aucun token, aucune géométrie, aucun wording changés.
- Tests : 168 passés (166 existants intacts + 2 reproductions devenues vertes) ; `cargo build --workspace` SUCCESS ; clippy : aucun warning sur `palette.rs`.

## Plan Change Log

- 2026-12-24 — AMENDEMENT des Design Notes non figées du plan 3.2 (« clic = sélection ; validation = `Enter` ») : le clic sur une ligne fait maintenant la MÊME action validée que `Enter` (copie `/{slug}`), conformément à la matrice BUG-2 gelée ci-dessus. La matrice figée ne pinnait que `Enter` ; aucune violation de contrat (copie = référence, pas d'envoi ni d'ouverture).

## Review Triage Log

Revue `quick` par session Bionic indépendante `c8db0cfa/7bacaa0d` (modèle par défaut de l'appareil, sans `--model`) — inspection seule, 6 findings triés un à un :

1. **`low` rejeté** — « ↑↓ avec un bouton souris enfoncé perd l'auto-scroll sans snap tardif » : réel mais combinaison d'entrées rare (bouton maintenu + flèche) ; l'état s'auto-répare à la prochaine flèche/survol bouton relâché (`selection != selection_avant` repart). Le « correctif » simple (synchroniser `selection_avant` dans le garde) reintroduirait un snap tardif vers la ligne survolée après CHAQUE drag du thumb — exactement le symptôme remonté par Gilles ; le trade est régressif, donc rejeté.
2. **`false`** (même cause racine que 1/3 : suppression de l'auto-scroll par frame) — « sélection hors écran après resize ou pop→reopen sans scroll correctif » : la matrice figée ne pinnait la visibilité de la sélection QUE pour les flèches après drag (ligne BUG-1-2, vérifiée `03-fleches-apres-drag.png`) ; la persistance du scroll à la réouverture est cohérente avec G1 du ticket 3.2 (la query persiste aussi) ; une sélection hors écran après scroll utilisateur est la sémantique standard des scrollbars — un snap correctif annulerait le résultat du drag de l'utilisateur.
3. **`false`** (même groupe) — « `Enter` peut valider une ligne invisible » : sémantique standard des palettes de commandes (VS Code Ctrl+P inclus) ; le survol = sélection garde la ligne visée sous le pointeur sélectionnée ; la matrice figée ne pinnait pas la visibilité pour `Enter`.
4. **`low` rejeté** — « `geom_test` duplique la géométrie de `peindre_palette` » : un décalage de géométrie ferait ÉCHOIR bruyamment les tests (press hors thumb → pas de drag → scroll reste 0 → assertion échoue), pas passer silencieusement ; le correctif (extraire un helper de géométrie partagé peinture+tests) est un refactor disproportionné pour une hygiène de test.
5. **`low` PATCHÉ** — la matrice BUG-1 exigeait « scroll suit le geste frame par frame … thumb peint sous le pointeur » mais le test n'assérait que l'état final : ajout de relevés à chaque mouvement (non-régression du scroll pendant le geste + centre du thumb à ≤ 2 px du pointeur hors borne, via `geometrie_thumb` — linéaire hors borne par construction). Voie de régression plausible couverte : un snap re-gardé sur le survol en pleine gestuelle passerait l'assertion finale seule. Pré-fix, ces assertions échouaient (scroll pinné ~24 pendant que le pointeur avançait).
6. **`low` PATCHÉ** — plan ajouté sans newline final (bruit de diff classe G10 déjà trié sur le story-palette) : newline restauré.

## Verification

**Commands:**
- `cargo test -p bmad-ui` -- expected: SUCCESS — nouveaux tests headless (drag un geste jusqu'en bas ; clic ligne = copie `/{slug}` + armement) + TOUS les tests existants intacts.
- `cargo build --workspace` -- expected: SUCCESS.

**Manual checks (revue visuelle AGENTS.md, obligatoire) :**
- App réelle : un seul geste de drag sur le thumb du bas vers le haut → le thumb arrive en bas sans re-grab (captures avant/après) ; clic sur une ligne → pied « Copié : /{slug} … » puis fermeture ; `Ctrl+V` composeur = référence collée, rien envoyé ; Esc / anti-doublon intacts.
- Captures consignées dans ce plan.

**Log de revue visuelle 2026-12-24 16:57–17:05 (binaire `cargo run -p bmad-ui`, fenêtre BMAStudio, backend computer-use-linux/portal ; build de revue TEMPORAIRE avec délai de fermeture allongé à 8 s pour photographier le pied « Copié … », constant regravé à 1,1 s avant livraison) — preuves dans `preuves-visuelles/bugfix-palette-souris/` de cet epic :**
- `00-ui-normale.png` — UI normale avant intervention (liste de sessions, rail).
- `01-ctrl-k.png` — Ctrl+K sur le projet réel : catalogue groupé AGENTS (Amelia sélectionnée) puis SKILLS, liste overflowante (scrollbar présente), pied « Échap referme · clic hors panneau ».
- `02-apres-drag-un-geste.png` — **BUG-1 vérifié : UN SEUL geste de drag (press sur le thumb + déplacement continu vers le bas, sans relâcher ni re-grabber) amène le scroll tout en bas** — dernières lignes du catalogue (`bmad-walkthrough`, `bmod-core-tools`, `bmod-method`, `bmad-toolsmith`) visibles, palette ouverte. Avant correctif ce geste se coupait en pleine gestuelle (test headless : `scroll = 24 / 954`).
- `03-fleches-apres-drag.png` — matrice BUG-1 ligne 2 : après le drag, `↓` → la liste revient sur la sélection (Clio, ligne 1) avec auto-scroll vers la sélection intact pour la navigation clavier.
- `04-clic-footer-copie.png` — **BUG-2 vérifié : clic sur la ligne « John » → pied « Copié : /bmad-agent-pm — colle-le dans une conversation » FAINT mot pour mot + ligne sélectionnée** (build 8 s ; sur le build nominal la fermeture ~1,1 s + tween suit).
- `05-esc-ferme.png` — `Esc` referme la palette vers l'UI normale : pile E03 intacte.
- `06-conversation-ouverte.png`, `07-rail-stop4.png`, `08-conversation-winston.png` — navigation vers une conversation (stop Sessions du rail) pour le test de collage.
- `09-paste-reference.png` — `Ctrl+V` dans le composeur : `/bmad-agent-pm` (référence copiée par le CLIC) collé dans le champ, RIEN envoyé (contrat V4 : référence, pas d'envoi).
- `10-nominal-apres-clic.png`, `11-nominal-avant-clic.png`, `12-nominal-apres-clic-2.png` — build NOMINAL (1,1 s regravé) : séquence contrôlée Ctrl+K (11, palette ouverte) → clic sur une ligne → capture après 3 s (12) : palette fermée — la machine copie→fermeture se déclenche bien au délai contractuel sur le clic ; aucune app/watcher laissé (instance de revue terminée ; instance utilisateur distincte NON touchée).
- Matrice « clic hors carte » : inchangée par ce correctif (`valider_ligne` n'est appelée que depuis le clic sur une LIGNE et depuis `Enter`) ; fermeture backdrop gardée par `clic_hors_carte_referme_la_couche_reglages` (test rail).
