---
title: 'Les tickets réels du repo en vue Sprint drill-down paginée — slice rendu vivant (E04-REQ-02)'
type: feature
ticket: 1
created: '2026-12-20'
status: done
baseline_revision: 81768d1615ef391f8d3c4da6a052d33eb4622d7e
route: full
route_source: auto
risk: medium
review: quick
review_source: pinned
lenses_ran:
  - quick
review_loop_iteration: 1
context:
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-native-views/tickets/epic-panneaux-vues/tickets/story-les-tickets-reels-du-repo-dans-un-panneau-flottant-sprint-kanban-arbre.md   # story retayée 81768d1 : E04-REQ-02 = drill-down paginé, verification par case
  - _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md   # ajouté 2026-12-22 (clôture) : context de la story absent du plan — trace missing_context
  - _bmad-output/prototypes/bmad-studio-native/mockups/sprint-panel-drilldown.html                              # LE contrat visuel validé à l'œil Gilles 2026-12-20 — pages, glissement .3 s, fil d'ariane, états vides honnêtes
  - _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md                              # IA : panneau flottant AU-DESSUS du cockpit ; rail 64 px — le catalogue n'est jamais remplacé
  - _bmad-output/prototypes/bmad-studio/DESIGN.md                                          # tokens transplantés déjà posés dans bmad-ui — tout rendu neuf puise dedans, dark-only confirmé 2026-12-20
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E04-REQ-02 retayé (slice courant ; le parseur E04-REQ-01 est closé sur `39389eb`, les finitions panneau E04-REQ-05 viendront en slice ultérieur) / INV-3. D2 du slice S1 (états dérivés Board {Backlog, InProgress, Review, Done, Dropped}) = chips d'état de ce rendu.

**Problem:** Le rail ouvre « Sprint · Epics » sur un placeholder (« écran à venir »). Le parseur `ticket_tree` de S1 n'est consommé par aucune vue : rien ne lit les `tickets.toml` du repo en live, et aucun watcher ne surveille `_bmad-output/`.

**Approach:** Dupliquer la plomberie snapshot vN existante (E03-REQ-01) pour l'arbre de tickets — premier scan direct au boot + `bmad_watch::spawn` sur `<root>/_bmad-output` qui RECOMPUTE le chargement complet à chaque rafale consolidée (INV-3, jamais de delta) ; l'app remplace son état arbre par le dernier vN appliqué. La couche SPRINT cesse d'être un placeholder et rend la vue validée **drill-down paginé** au comp `sprint-panel-drilldown.html` : page initiatives → glissement latéral vers les épics → glissement vers les stories, fil d'ariane pour remonter, pages vides honnêtes — mise à jour visible sans redémarrer quand un `tickets.toml` change sur disque (démo edit→écran, captures AGENTS.md).

**Décisions (slice courant) :**
- **D3 — Deuxième watcher, même contrat.** Un second `bmad_watch::spawn` dédié aux tickets, racine `<root>/_bmad-output`, DEBOUNCE 300 ms ; recompute = découverte des dossiers `program-*` ayant un `tickets/` puis `load_ticket_tree` de chacun (aucun slug codé en dur). File + comparaison de version dans `update()`, miroir exact du chemin Catalog (remplacement idempotent par vN plus récent).
- **D4 — Dégradation honnête.** `_bmad-output` absent, programme vide ou `TreeError` : la vue porte l'erreur typée avec son chemin — jamais un état inventé, jamais de panic ; initiative/épic sans arborescence sur disque = page vide honnête (« pas encore d'arborescence »), comme le comp.
- **D5 — Contrat visuel gelé au comp validé (Gilles 2026-12-20).** Drill-down paginé : une page par niveau, glissement vers la gauche à l'aller et inverse au retour, même courbe .3 s `cubic-bezier(.4,0,.2,1)` que le rail D1 ; fil d'ariane en tête de panneau pour remonter (Échap reste contracté = fermer TOUT le panneau, jamais « retour ») ; lignes stories en lecture seule. PAS de tableau kanban — retayage E04-REQ-02 commit `81768d1`.

## Boundaries & Constraints

**Always:** INV-3 — recompute complet à chaque snapshot/rafale, zéro cache intermédiaire ; les primitives overlay/pile Esc d'E03 sont réutilisées telles quelles (le panneau ne remplace JAMAIS la vue dessous) ; rendu peint à la main depuis les tokens DESIGN.md transplantés, dark-only.

**Never:** modifier `bmad-core` (le parseur S1 est closé et testé — ce slice en est un consommateur pur) ; pas de nouvelle dépendance dans aucun crate ; pas d'édition de tickets depuis l'app ni d'interaction sur les lignes stories (hors périmètre v2.x initial) ; ne pas rouvrir la sémantique `STATE_OF`/join plans ; les finitions « cycle de vie panneau » propres à E04-REQ-05 restent au slice suivant — mais ce slice ne doit pas les régresser.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| E04-REQ-02 / D5 | PANNEAU_DRILLDOWN | App lancée sur ce repo ; ouvrir la couche Sprint depuis le rail | Panneau flottant au-dessus du catalogue (jamais à sa place) : page initiatives réelles avec compteurs ; clic initiative → glissement vers ses épics ; clic épic → glissement vers stories + chips d'état D2 ; fil d'ariane remonte d'un niveau — comptages confrontables à `tickets.py status` au même instant | Pages sans arborescence sur disque (initiatives 3-6 aujourd'hui) = page vide honnête, jamais de faux contenu |
| E04-REQ-02 | SNAPSHOT_EDIT_VIVANT | App tourne ; éditer un `tickets.toml` (titre ou statut) sur disque ; vue Sprint ouverte même en drilledown | Au snapshot vN suivant (≤ ~600 ms), la page courante reflète l'édition sans redémarrer — captures avant/après consignées (AGENTS.md) | Event perdu → la rafale suivante répare (idempotence structurelle, déjà prouvée E03-REQ-01) |
| INV-3 / D4 | ECHEC_LECTURE_TYPE | `_bmad-output` absent, illisible, ou `tickets.toml` malformé au recompute | La vue porte l'erreur typée `TreeError` avec son chemin ; le catalogue dessous reste intact et visible | Jamais de panic : erreur dans l'état, affichée — même politique que la ligne d'erreur du catalogue E02-REQ-05 |
| E04-REQ-05 (non-régression) | ESC_EN_DRILLDOWN | Drill-down en cours page stories ; touche Échap | La couche entière se referme (pile E03 inchangée), quel que soit le niveau — pas de « retour arrière » détourné d'Échap | Pile vide = no-op silencieux (comportement existant préservé) |

</frozen-after-approval>

## Code Map

- `bmad-ui/src/main.rs` -- LE gabarit à dupliquer : spawn watcher au boot (~L176), type d'état `Catalog`, champs `pending_snapshots/catalog_version/watcher_armed/data_taken_at` sur `BmaStudioApp` (~L262-285), pompage file par vN dans `update()` (~L317-337). NE PAS toucher au chemin Catalog existant ; le nouveau chemin vit à côté, même forme. Les tweens temporisés (rail D1, face-pop E01) montrent l'idiome animation immediate-mode avec `request_repaint` — le glissement des pages suit ce pattern, pas une API d'animation egui.
- `bmad-ui/src/rail.rs` -- l'item rail SPRINT (~L57), la pile Esc (`Couche`, `ouvrir_couche/pop_couche`), et le rendu couches (`dessiner_couches/dessiner_carte`, `carte_geom`) : le CONTENU de la couche SPRINT devient réel ; les cartes placeholder 440×190 restent pour les autres vues — géométrie + contenu dédiés à Sprint. Tests NavState existants intacts.
- `bmad-watch/src/lib.rs` -- réutilisé TEL QUEL (générique sur `T: Send`) : `Snapshot{version,taken_at,state}`, DEBOUNCE 300 ms, v1 immédiat au spawn, `None` si racine inarmable. Aucune modification attendue.
- `bmad-core/src/ticket_tree.rs` + re-export `lib.rs` -- API consommée : `load_ticket_tree(program_tickets_dir) -> Result<TicketTree, TreeError>` ; `TicketTree/Initiative/Epic/TicketEntry{id,title,covers,plan_status,state}` ; `TicketState`. Fichier INTERDIT à modifier (S1 closé).
- `_bmad-output/prototypes/bmad-studio-native/mockups/sprint-panel-drilldown.html` -- contrat visuel : structure des pages, compteurs « n/m ✓ », chips d'état par classe CSS (mêmes couleurs que les tokens bmad-ui), textes d'état vide exacts.
- `_bmad/method/scripts/tickets.py` -- référence de confrontation une fois consignée (D2 déjà prouvée en S1).

## Tasks & Acceptance

**Slice E04-REQ-02 — Vue Sprint drill-down paginée vivante (Execution):**
- [x] `bmad-ui/src/main.rs` -- état arbres : premier scan direct au boot + second `bmad_watch::spawn` sur `<root>/_bmad-output` (recompute = découverte `program-*` + `load_ticket_tree`) ; file pending + comparaison de version dans `update()` à côté du chemin Catalog — D3.
- [x] `bmad-ui/src/tickets_view.rs` (nouveau) -- logique PURE testable sans egui : modèle de navigation par niveau (chemin initiative/épic courants, aller/retour), projection `TicketTree` → pages avec compteurs « n/m ✓ », détection des cas vides honnêtes ; le glissement lui-même est un tween horodaté comme rail D1.
- [x] `bmad-ui/src/rail.rs` -- branchement de la couche SPRINT sur la vue réelle : panneau plus grand que les cartes placeholder, pages + fil d'ariane peints à la main aux tokens transplantés, transitions par frames (`request_repaint` tant que le tween tourne), clics des lignes via `interact`, corps d'erreur typée en cas d'échec — D4/D5 ; non-régression pile/Esc (matrice).
- [x] `bmad-ui/src/tickets_view.rs` -- tests unitaires des lignes de matrice : mapping état→chip, chemin de navigation aller/retour, pages vides vs erreur, remplacement par snapshot plus récent.

**Acceptance Criteria:**
- E04-REQ-02: WHEN la vue Sprint s'affiche sur ce repo, THEN elle rend l'arbre réel page par page au contrat du comp (initiatives → épics → stories, glissements, fil d'ariane), depuis le dernier snapshot vN appliqué — comptages confrontés à `tickets.py status` une fois consignée.
- E04-REQ-02: WHEN un `tickets.toml` est édité sur disque pendant que l'app tourne, THEN au snapshot vN suivant la vue courante reflète l'édition sans redémarrer — démo edit→écran captures avant/après (AGENTS.md).
- INV-3: WHEN le recompute s'exécute à chaque rafale, THEN tout est relu du disque sans état conservé entre snapshots (structurel par construction ; prouvé par revue + double-load S1 côté core).

## Implementation Notes

<!-- Append-only ; vide à la planification. -->

2026-12-20 (Amélia) — implémentation terminée, tests verts.
- **Livré :** nouveau `bmad-ui/src/tickets_view.rs` (~929 l. : `charger_arbres` recompute INV-3 sur `_bmad-output/program-*`, projections pures, `EtatSprint` nav testable sans egui, peinture du panneau au comp) ; `main.rs` (mod + scan boot + 2e watcher + drain vN dans `update()`) ; `rail.rs` (`geom_couche` panneau Sprint 680×540 clamp écran, dispatch couche SPRINT → `tickets_view::peindre_panneau`). Aucune modif `bmad-core`, aucune nouvelle dépendance.
- **Vérifs :** `cargo test -p bmad-ui` = 20/20 verts (dont suite rail existante intacte) ; `cargo clippy --workspace --all-targets -- -D warnings` propre. Note : `cargo fmt --check` a un diff PRÉEXISTANT dans `bmad-core/src/lib.rs` — hors périmètre, non touché.
- **Chasse aux lints :** le nouveau clippy 1.100 signale des lints sur du code PRÉEXISTANT ; corrections minimales uniquement où le workspace `-D warnings` exigeait (`&open`, `draw_window_icon(&…)`, cast test rail) — pas de refacto au passage.
- **Audit matrice (étape 3), chaque ligne couverte par test exécuté :**
  - PANNEAU_DRILLDOWN → `navigation_aller_retour_et_directions`, `projections_compteurs_vide_et_introuvables`, `progression_bornes_exactes`, `libelle_etat_vocabulaire_board_exact`, `charger_arbres_decouvre_ignore_le_bruit_et_porte_les_etats` ; rendu réel capturé `_bmad-output/evidence-e04-req02/01…/02…`. Comptages confrontés à `tickets.py status` (2026-12-20) : init 1 = total 2/done 2 ↔ panneau « 2/2 ✓ » ; init 2 = 6/2 ↔ « 2/6 ✓ » ; inits 3–6 = 0 ↔ « à découper » (pages vides honnêtes) ; pied du panneau « 8 stories réelles » ↔ total 8.
  - SNAPSHOT_EDIT_VIVANT → `inv3_deux_prises_autour_d_une_edition` (données) + preuve écran `_bmad-output/evidence-e04-req02/03-edition-live-refletée-sans-redemarrer.png` : titre d'initiative 6 édité sur disque (`sed`) pendant que l'app tourne, reflété dans le panneau ouvert sans redémarrage ; **titre restauré immédiatement** après capture (diff tickets.toml vide vérifié).
  - ECHEC_LECTURE_TYPE → `charger_arbres_absent_honnete` + `charger_arbres_erreur_typee_localisee`.
  - ESC_EN_DRILLDOWN → non-régression : suite rail intacte (`pile_esc_referme_le_dessus_seule_et_noop_a_vide`) + preuve écran `_bmad-output/evidence-e04-req02/04-echap-femme-le-panneau-sprint.png` (Échap via portal MCP → panneau refermé, catalogue dessous intact).
- **Patch post-revue quick (finding 1, médian — voir Review Triage Log) :** `ArbresDisque::Absent` supprimée ; `_bmad-output` absent remonte maintenant en `Erreur(TreeError::Io{path})` affiché comme cause typée à son chemin (conformité D4 frozen) ; test dédié mis à jour. Re-vérif : 20/20 tests, clippy propre.
- **Incident post-clôture 2026-12-20 (signalé Gilles : « le clic de souris n'a pas d'effet » sur les lignes)** — diagnostic racine vérifié dans le SOURCE egui 0.31.1 (`src/hit_test.rs::find_closest_within` : « In case of a tie, take the last one = the one on top » ; l'exception « thin hit » ne vise que ≤ 16 px). Le backdrop plein écran `couches_backdrop` était alloué APRÈS les lignes/fil de `peindre_panneau` → il gagnait chaque clic du viewport (et comme le point est dans `top_rect`, aucun pop non plus) : « rien ne se passe ». L'interacteur `couche_carte` et son commentaire supposaient la sémantique inverse. **Fix (rail.rs)** : allocation du backdrop remportée entre les rects de cartes et la peinture des contenus — ordre = z-ordre documenté ; contrat E03 préservé (clic hors panneau referme toujours, y compris sur une bande de carte dessous). Tests 20/20 + clippy verts après fix. La sémantique d'ordering egui n'est pas testable en pur — validation par clic réel Gilles demandée (contrainte souris consignée ci-dessous) ; **Confirmé par Gilles au clic réel le 2026-12-20** (« tu peux commiter c'est fonctionnel ») — drill-down initiatives → épics → stories, fil d'ariane et fermeture hors panneau validés ; commit `fix(bmad-ui)` accompagne cette note.
- **Contrainte consignée (AGENTS.md) :** l'injection de SOURIS est impossible dans cette session (doctor computer-use-linux : uinput permission refusé ; xdotool/ydotool absents — seul le clavier passe par le portail, déjà constaté E03 r05/r06). Les chemins cliquables drill-down (lignes initiatives/épics → glissements, chips, fil d'ariane) n'ont donc pas pu être parcourus par l'agent ; validation visuelle fonctionnelle complète demandée à Gilles sur la fenêtre ouverte (fallback consigné ici, jamais omis en silence). La logique de navigation aller/retour est couverte par tests purs côté `EtatSprint`.

## Plan Change Log

2026-12-20 — re-planification du fichier canonique pour le slice E04-REQ-02 (convention repo : un plan par entrée, fait évoluer d'une tranche à l'autre — `tickets.py` refuse deux plans joignant la même entrée ; precedent idiomes P1). Le record S1 reste dans git (`39389eb`, fermeture `c6ae5dd`) et les sections append-only de ce fichier.
2026-12-20 — plan réécrit sur le retayage E04-REQ-02 (`81768d1`) : OQ layout tranchée par Gilles au comp validé (D5 drill-down, kanban abandonné) ; OQ watcher racine close en D3 sans objection. Baseline reposée sur `81768d1`.

## Review Triage Log

Record slice E04-REQ-01 (closé, quick acceptée Gilles 2026-12-20) — voir `git show c6ae5dd` ; rien diféré, aucun finding restant.

**Slice courant — passe Quick (`review: quick`, `review_source: pinned`, itération 1).** Lens lancée sur `.review-tmp-diff.patch` vs baseline `81768d1`. Contrainte harness consignée : le relecteur est un sous-agent isolé (sans contexte d'implémentation) sur le diff + plan ; la passe « quick » du workflow pinned est celle exécutée.

| # | Finding (lens Quick) | Verdict | Preuve / routage |
|---|----------------------|---------|------------------|
| 1 | R3/ECHEC_LECTURE_TYPE : `_bmad-output` absent décodé en variante `Absent` → page vide honnête, au lieu de l'« erreur typée TreeError avec son chemin » exigé par D4 frozen et la matrice | `medium`, réel | Vérifié dans `tickets_view.rs` (variante `Absent`, branchement NotFound, ligne vide « _bmad-output absent… »). Routé **patch** : appliqué — NotFound → `ArbresDisque::Erreur(TreeError::Io{path,_})`, variante `Absent` supprimée ; test `charger_arbres_absent_honnete` remplacé par `charger_arbres_racine_absente_est_erreur_typee_localisee` (vérifie chemin + ErrorKind::NotFound). Re-vérif après patch : 20/20 tests verts, clippy `-D warnings` propre. |
| 2 | R2 obs. : pas d'équivalent de `data_taken_at` côté arbres — le panneau Sprint ne porte pas d'horodatage de fraîcheur | `false` | Aucun exigent de matrice/frozen ne demande d'horodatage dans le panneau ; la barre de statut globale affiche déjà « Watcher actif — données du hh:mm:ss » (visible sur captures 03/04). Pas de mauvais outcome nommé. |
| 3 | R2 obs. : pas d'indication « watcher inactif » équivalente si le spawn arbres renvoie None (racine non armable) | `false` | Aucun exigent D3/matrice ; bmad-watch log explicitement un échec d'armement ; et depuis le patch du finding 1, une racine absente/illisible est visible par l'erreur typée à son chemin dans la vue elle-même. Pas de mauvais outcome nommé. |

Aucun finding `intent_gap` ni `bad_plan` — pas de boucle. Un seul **patch** (finding 1), appliqué et re-vérifié ; aucun finding différé (`deferred-work.md` non touché).

## Design Notes

- **Deuxième watcher plutôt qu'un watcher élargi.** La plomberie E03 surveille `<root>/.agents/skills` avec le scan skills en recompute ; y greffer l'arbre melange deux contrats de fraîcheur sur un compteur de version. Un second `spawn` garde chaque état idempotent par vN indépendamment.
- **Découverte plutôt que slug codé en dur.** Le recompute liste `<root>/_bmad-output/program-*` ayant un `tickets/` et load chacun ; plusieurs programmes s'empilent sans concept UI supplémentaire (les initiatives sont déjà la racine d'affichage).
- **Pages = logique pure + peinture immédiate.** La navigation drill-down (chemin courant, aller/retour, projection du modèle en pages) vit dans `tickets_view.rs` testable sans egui — même discipline que `NavState`. Le rendu suit l'idiome maison : lignes peintes à la main depuis les tokens, tween horodaté + `request_repaint` pendant la transition (.3 s courbe rail D1), jamais une pile de widgets au défaut.
- **Échap reste « fermer le panneau ».** Le comp pose la remontée sur le fil d'ariane uniquement ; doubler Échap en « retour arrière » créerait une ambiguïté avec la pile E03 — arbitrage design consigné D5, non négociable côté ticket.

## Verification

**Commands:**
- `cargo test -p bmad-ui` -- expected: tous les tests verts, dont la suite rail existante intacts + nouveaux tests purs `tickets_view`.
- `cargo clippy --all-targets -D warnings --manifest-path Cargo.toml` -- expected: zéro warning workspace.

**Manual checks (preuve visuelle AGENTS.md — obligatoire ce slice) :**
- Build réel lancé sur ce repo (`cargo run`) : ouvrir la couche Sprint → panneau AU-DESSUS du catalogue intact ; naviguer initiatives → épic → stories avec captures par étape (contrat comp) ; captures consignées.
- Éditer un `tickets.toml` sur disque app ouverte (idéalement en drilledown) → capture avant/après au prochain vN sans redémarrer (E04-REQ-02).
- Initiative non découpée (ex. 3) → page vide honnête ; Échap depuis n'importe quelle page referme la couche, catalogue dessous intact (non-régression E03-REQ-05/06 + prep E04-REQ-05) ; captures.
## Vérification visuelle E04-REQ-05 — part automatisée (2026-12-20)

Sur build réel HEAD (`cargo build` à jour, app relancée, pid `/tmp/bma-run.pid`) via computer-use-linux :

- Panneau Sprint ouvert au clavier (focus Rail(3) + Entrée), capture en session : il vit EN PANNEAU FLOTTANT AU-DESSUS du catalogue permanent — vue sous-jacente jamais remplacée ; arbre réel avec comptes honnêtes (« 2/2 » done, « 3/6 », « à découper »), footer « 8 stories réelles — lecture directe du disque » (re-confirme E04-REQ-02 au passage).
- Échap : panneau refermé en une couche, catalogue dessous rigoureusement intact. Pile Esc OK sur la page racine ; re-testé aussi sur Sessions dans la même session.

**Reste NON prouvable depuis ce poste — dit explicitement (AGENTS.md)** : « Esc quelle que soit la page courante » avec drill-down en cours exige des clics souris ; l'injection pointeur échoue systematiquement (« Invalid URL », réessayé 2026-12-20) et aucun injecteur Wayland n'est installé (ydotool/xdotool/wtype absents). Captures PNG toujours non persistables sur disque. Geste laissé à Gilles, app ouverte : ouvrir le panneau Sprint → clic sur une initiative pour descendre d'une page → Échap pendant la navigation ; attendu = panneau ENTIER clos en un Esc sur catalogue intact.

**Validation à l'œil de Gilles (2026-12-20) :** test souris effectué sur build réel — panneau Sprint ouvert, drill-down par clic, Échap en pleine navigation : le panneau entier se ferme d'un seul Esc sur catalogue intact. E04-REQ-05 est donc intégralement vérifié (part automatisée ci-dessus + ce geste rendu à la validation humaine, comme le prévoyait sa ligne de Verification).
