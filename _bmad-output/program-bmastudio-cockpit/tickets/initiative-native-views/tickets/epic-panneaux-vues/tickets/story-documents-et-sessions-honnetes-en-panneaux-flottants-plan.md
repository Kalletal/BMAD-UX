---
title: 'Documents et Sessions honnêtes en panneaux flottants (E04-REQ-03/04)'
type: feature
ticket: 2
created: '2026-12-20'
status: built
baseline_revision: bb223abce02e21e7b6ea55a9f09e86b661bc297f
route: full
route_source: auto
risk: low
review: quick
review_source: pinned
lenses_ran:
  - quick
review_loop_iteration: 0
context:
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-native-views/tickets/epic-panneaux-vues/tickets/story-documents-et-sessions-honnetes-en-panneaux-flottants.md
  - _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md   # IA v2 : panneaux flottants AU-DESSUS du cockpit permanent, jamais une page qui remplace la vue
  - _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md   # Rollout P2 + flux lecture live (snapshots vN)
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E04-REQ-03, E04-REQ-04 / INV-2. Mécanique de panneau posée par S1 (E04-REQ-01/02) réutilisée telle quelle ; les finitions « cycle de vie panneau » E04-REQ-05 restent au slice ultérieur sans régression.

**Problem:** Les couches Documents et Sessions du rail sont des placeholders « écran à venir ». Rien ne lit `_bmad-output/` en direct pour la vue Documents, et Sessions n'a aucun affichage honnête « — » / offline au vocabulaire des dots E03 faute de moteur (`bmad-engine` coquille).

**Approach:** Étendre l'extension S1 aux deux surfaces restantes sans mécanique nouvelle : un troisième watcher sur `_bmad-output/` recompute la liste Documents à chaque rafale (miroir exact du chemin Arbres, INV-3) ; le panneau Documents rend cette liste avec des fichiers cliquables ouverts via l'app par défaut ; le panneau Sessions est statique et honnête (« — », dot FAINT E03, INV-2).

## Boundaries & Constraints

**Always:** INV-2 — jamais de faux vert : Sessions sans preuve de moteur reste « — » / offline avec les dots E03 (`couleur_dot_sessions`), aucun état inventé ; INV-3 — recompute complet du disque à chaque snapshot vN, zéro cache intermédiaire ; primitives overlay/pile Esc d'E03 réutilisées (le panneau ne remplace JAMAIS la vue dessous) ; rendu peint à la main depuis les tokens DESIGN.md transplantés, dark-only.

**Never:** modifier `bmad-core`, `bmad-watch` ou le chemin Sprint S1 (consommation pure) ; pas de preview markdown ni palette sur données réelles (= P4) ; aucune écriture disque depuis l'app (lecture seule) ; pas d'édition de tickets ; pas de nouvelle dépendance dans aucun crate ; E04-REQ-05 (cycle de vie panneau) hors périmètre mais non à régresser.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| E04-REQ-03 | DOSSIERS_LISTES_EN_DIRECT | App sur ce repo ; ouvrir la couche Documents depuis le rail | Panneau flottant AU-DESSUS du catalogue intact : liste de `_bmad-output/` lue en direct (dossiers + fichiers, chemins relatifs), parcourable — fidèle au disque (`find _bmad-output`) | Racine absente ou illisible → erreur typée avec son chemin peinte dans le panneau, jamais de panic ni d'état inventé (même politique D4 S1) |
| E04-REQ-03 / INV-2 | FICHIER_OUVERT_SIMPLEMENT | Clic sur une ligne fichier du panneau Documents | Le fichier s'ouvre avec l'app par défaut du système (ouverture simple, PAS de preview markdown = P4) ; le catalogue dessous reste intact | Échec du spawn d'ouverture → message honnête dans le panneau, jamais un silence trompeur ni un faux succès |
| INV-3 / D3-S1 | SNAPSHOT_DOC_VIVANT | App tourne, vue Documents ouverte ; ajout/retrait d'un fichier sous `_bmad-output/` sur disque | Au snapshot vN suivant (≤ ~600 ms) la liste reflète le changement sans redémarrer — captures avant/après consignées (AGENTS.md) | Event perdu → la rafale suivante répare (idempotence structurelle déjà prouvée E03-REQ-01) |
| E04-REQ-04 / INV-2 | SESSIONS_HONNETES_OFFLINE | Moteur absent (`bmad-engine` coquille) ; ouvrir la couche Sessions | « — » / offline avec le vocabulaire des dots de la plomberie E03 (dot FAINT statique `couleur_dot_sessions`) — aucun chiffre, aucune activité inventée | Aucun : contenu statique par construction, rien à surveiller ni à inventorier |
| E04-REQ-05 (non-régression) | ESC_ET_Z_ORDRE_INTACTS | Panneau Documents ou Sessions ouvert, empilé sur d'autres couches ; clics Sprint en dessous de pile | Échap referme la couche du dessus quelle que soit sa nature ; clics hors panneau referment ; les clics des lignes Sprint (fix z-ordre `bb223ab`) fonctionnent toujours — ordre d'allocation backdrop/cartes/contenu préservé | Pile vide = no-op silencieux (comportement existant) |

</frozen-after-approval>

## Code Map

- `bmad-ui/src/tickets_view.rs` -- LE gabarit à dupliquer pour les deux nouvelles vues : frame panneau 14 px PANEL/LINE, entrée avec pastille ACCENT + titre (~L422+), helpers réutilisables (`super::tronquer`, tokens racine). S1 closé : fichier NON touché, consommation de ses constantes (`PANNEAU_W/H`) seulement.
- `bmad-ui/src/rail.rs` -- points de branchement : `items()` (astuce DOCUMENTS/SESSIONS à retiraquer, plus « écran à venir »), `geom_couche` (~L518 : dispatcher SPRINT déjà en place → ajouter les deux nouvelles géométries panneau), `dessiner_couches` (~L540 : dispatch de peinture + ordre d'allocation z-ordre documenté à PRÉSERVER). `couleur_dot_sessions()` (~L296) = vocabulaire dot honnête réutilisé tel quel pour le panneau Sessions.
- `bmad-ui/src/main.rs` -- câblage miroir du chemin Arbres : spawn watchers au boot (~L181/L204), champs d'état sur `BmaStudioApp` (`arbres/pending_arbres/arbres_version` ~L327-336 → dupliquer pour Documents), pompage de file dans `update()` (~L395-408), appel `dessiner_couches` avec la vue construite (~L476-478).
- `bmad-watch/src/lib.rs` -- réutilisé TEL QUEL : `spawn(dir, DEBOUNCE 300 ms, recompute) -> Option<Receiver<Snapshot<T>>>`, v1 immédiat. Aucune modification attendue (règle Never S1).
- `bmad-core` -- NON touché : aucune API de listing générique n'est requise ; le scan `_bmad-output/` est spécifique à cette vue et vit dans bmad-ui comme la logique de projection S1.

## Tasks & Acceptance

**Execution:**
- [x] `bmad-ui/src/documents_view.rs` (nouveau) -- module dédié : `lister_documents(root)` pur et typé (marche récursive depth-first de `_bmad-output/`, dossiers + fichiers, chemins relatifs triés ; erreur IO localisée avec chemin), état scroll du panneau, ouverture d'un fichier (`std::process::Command` xdg-open, spawn détaché), peinture du panneau aux idiomes tickets_view (frame 14 px, pastille+titre, lignes dossier/fichier, défilement molette borné).
- [x] `bmad-ui/src/documents_view.rs` -- tests unitaires purs : fidélité du listing sur un répertoire temporaire (ordre dossiers+fichiers), racine absente → erreur typée localisée (jamais panique), dossier vide → état vide honnête, bornes du scroll.
- [x] `bmad-ui/src/main.rs` -- câblage Documents miroir exact du chemin Arbres : scan boot direct + troisième `bmad_watch::spawn(root/_bmad-output)` recompute = listing complet ; file pending + comparaison de version dans `update()` ; thread de réveil identique ; état passé à `dessiner_couches`.
- [x] `bmad-ui/src/rail.rs` -- branchement des couches DOCUMENTS/SESSIONS sur les panneaux réels : géométries dédié, dispatch de peinture (Sessions = panneau statique honnête peint avec `couleur_dot_sessions`, « — » / offline), astuces rail retayées ; ordre d'allocation z-ordre et pile Esc inchangés.

**Acceptance Criteria:**
- E04-REQ-03: WHEN la vue Documents s'affiche, THEN elle liste `_bmad-output/` lu directement du disque (fidèle à `find`) et un fichier cliqué s'ouvre avec l'app par défaut — preview markdown absente (= P4).
- INV-3: WHEN des fichiers sont ajoutés ou retirés sous `_bmad-output/` app ouverte, THEN au snapshot vN suivant la vue reflète le changement sans redémarrer (démo edit→écran, captures AGENTS.md).
- E04-REQ-04: WHEN la couche Sessions s'ouvre moteur absent, THEN elle montre « — » / offline au vocabulaire des dots E03 — INV-2 par construction, zéro état inventé.

## Implementation Notes

<!-- Append-only ; vide à la planification. -->

2026-12-20 (Amélia) — implémentation terminée, tests verts.
- **Livré :** nouveau `bmad-ui/src/documents_view.rs` (~559 l. : `lister_documents` recompute INV-3 depth-first déterministe dossiers-triés-puis-fichiers, symlinks jamais suivis, erreur typée localisée ; `EtatDocs` scroll borné + erreur d'ouverture honnête ; ouverture xdg-open zero-dépendance ; peinture panneau idiomes S1) ; `main.rs` (mod + scan boot + 3e watcher `_bmad-output/` + pompage vN dans `update()` + champ `racine_projet`) ; `rail.rs` (`geom_couche` gabarit commun Sprint/Documents/Sessions, dispatch DOCUMENTS → panneau listing, SESSIONS → panneau statique honnête avec `couleur_dot_sessions`, astuces rail retayées). Aucune modif `bmad-core`/`bmad-watch`/`tickets_view.rs`, aucune nouvelle dépendance. Ordre d'allocation z-ordre S1 (`bb223ab`) INTACT (rects → backdrop → contenus).
- **Vérifs :** `cargo test -p bmad-ui` = 30/30 verts (dont suites rail/tickets_view intactes + 8 nouveaux tests purs documents_view) ; `cargo clippy --workspace --all-targets -- -D warnings` propre.
- **Audit matrice — chaque ligne couverte par test exécuté et passé :** DOSSIERS_LISTES_EN_DIRECT → `listing_fidele_chemins_profondeur_et_ordre`, `racine_absente_est_erreur_typee_localisee`, `racine_vide_est_liste_vide_honnete` ; FICHIER_OUVERT_SIMPLEMENT (partie testable) → `les_fichiers_portent_une_cible_absolute_ouvrable`, `echec_ouverture_est_note_honnetement` — le spawn xdg-open lui-même n'est PAS unitable sans lancer la viewer réelle, validé à l'œil/au clic ci-dessous ; SNAPSHOT_DOC_VIVANT → `inv3_deux_prises_autour_d_une_edition` (preuve données) + preuve écran live ci-dessous ; SESSIONS_HONNETES_OFFLINE → `sessions_panneau_contenu_figé_honnete`, `sessions_honnete_sans_moteur` ; ESC_ET_Z_ORDRE_INTACTS → non-régression suite rail verte (`pile_esc_referme_le_dessus_seule_et_noop_a_vide` et consorts) + preuve écran empilement.
- **Revue visuelle AGENTS.md — FAITE EN DIRECT sur build réel** (fenêtre gardée ouverte, navigation 100 % clavier via nav E03 Tab/Enter/Esc — portal MCP fonctionnel) : panneau Documents ouvert au-dessus du catalogue intact avec liste fidèle à `find _bmad-output` (pied « 43 dossiers · 152 fichiers — lecture directe du disque ») ; démo edit→écran SANS redémarrage : `touch _bmad-output/zz-preuve-live.md` app ouverte → pied passe à « 153 fichiers » au vN suivant (~0,6 s), fichier retiré ensuite (git status propre) ; panneau Sessions = « — » + dot FAINT + « Hors ligne — pas de moteur pour l'instant : aucun état affiché, aucun inventé. », catalogue dessous intact ; Échap referme chaque couche, pile vide = no-op, ring focus préservé ; empilement Documents-sur-placeholder observé en direct (z-ordre correct).
- **CONTRAINTE consignée (jamais omise en silence) : captures PNG NON PERSISTÉES dans `_bmad-output/evidence-e04-req03/`** — le transport MCP de cette session est en écoute HTTP (`mcp --listen`) qui refuse `screenshot_file_path`, et toutes les routes CLI sont bloquées sur ce poste (gnome-screenshot : interface Shell refusée + fallback X11 cassé sous Wayland ; gdbus org.gnome.Shell.Screenshot → AccessDenied ; flameshot snap sans permissions ; xdotool/ydotool absents). Les vérifications ci-dessus ont été faites et constatées visuellement en direct via captures MCP complètes (source xdg-desktop-portal) ; dossier evidence supprimé vide pour garder le repo propre.
- **Contrainte souris (réessayée, toujours bloquée) :** doctor computer-use-linux confirme uinput permission refusée + aucun injecteur dispo — seule la frappe clavier passe par le portail. Le clic fichier réel (xdg-open) et les survols molette restent donc à valider par Gilles sur la fenêtre ouverte (fallback consigné plan S1, même politique).
- **Note test existant retayé :** `sessions_honnete_sans_moteur` (rail.rs) assertait « venir » dans l'astuce Sessions — obsolète depuis que la couche est un panneau offline réel ; assertion remplacée par « hors ligne ou moteur » (INV-2 inchangée, toujours zéro chiffre).
- **Patches post-revue quick (itération 1, findings 1/2/4b — voir Review Triage Log) :** pied du panneau en PRIORITÉ erreur d'ouverture sur le compte ; bornage `etat.scroll` par frame dans `peindre_listing` avant projection/thumb ; docstring `teinte_accent` alignée sur le mélange réel + newline finale. Re-vérif après patch : 30/30 tests verts, clippy `-D warnings` workspace propre.

## Plan Change Log

## Review Triage Log

**Passe Quick (`review: quick`, `review_source: pinned`).** Lens lancée via le sous-agent isolé (sans contexte d'implémentation) sur `.review-tmp-e04req02s.diff` vs baseline `bb223ab` — formulation en règles R1–R6 tirant verdict par règle (même mécanisme que la passe S1, consignée au plan S1 — formulation en énoncé de règles obligatoire, sinon le sous-agent rend une carte de fichiers sans constats). Contrainte harness : aucun sous-agent d'implémentation à recontacter (slice implémenté directement) — patches appliqués moi-même.

| # | Finding (lens Quick) | Verdict | Preuve / routage |
|---|----------------------|---------|------------------|
| 1 | Pied du panneau : `compte Some` sur liste saine → la branche « erreur d'ouverture » n'est jamais atteinte — un échec xdg-open sur `_bmad-output/` lisible est avalé en silence, contredisant la matrice FICHIER_OUVERT_SIMPLEMENT gelée | `medium`, réel | Vérifié dans `documents_view.rs` (pied : `if Some(compte) … else if erreur`). Routé **patch** : priorité inversée — erreur d'ouverture affichée RISK d'abord, compte ensuite. Re-vérif 30/30 + clippy propre. |
| 2 | Scroll périmé : borné uniquement dans `defiler` (molette) ; un vN rétractant la liste sous le pointeur laisse viewport vide + thumb hors corps jusqu'au prochain geste | `low`, réel | Routé **patch** : clamp par frame de `etat.scroll` avant projection/thumb dans `peindre_listing`. |
| 3 | Collision d'ids `("docs_ligne", i)` entre deux couches Documents empilées (pile autorisée à doubler) | `false` | Les couches dessous reçoivent `Sense::empty()` ; le hit-test egui 0.31 ne retient pour clic que les widgets qui sentent le clic (`hit_test.rs`, vérifié à la source en revue S1) — aucune capture fantôme possible ; pattern identique au Sprint empilé déjà validé par Gilles (`bb223ab`). Aucun mauvais outcome nommé. |
| 4a | Si `_bmad-output/` absent AU BOOT, `bmad_watch::spawn → None` : jamais réarmé, l'erreur typée persiste après création tardive du dossier | `false` (arbitrage repris) | Politique gelée D3-S1 (« miroir exact du chemin Arbres ») ; même préoccupation déjà rejetée en revue S1 (finding 3, même raisonnement) : l'honnêteté INV-2/INV-3 est servie par l'erreur typée visible dans la vue ; réouverture = renégociation d'un intent accepté. |
| 4b | Docstring `teinte_accent` décrit « translucide .13 » alors que le code mélange 60/40 opaque ; newline finale manquante du fichier neuf | `low`, réel | Routé **patch** : docstring alignée sur l'implémentation réelle (tokens `--p2`+`--accent`) + newline ajoutée. |

Aucun finding `intent_gap` ni `bad_plan` — pas de boucle (`review_loop_iteration` reste 0). Trois **patches** appliqués et re-vérifiés ; aucun finding différé (`deferred-work.md` non touché).

## Design Notes

- **Troisième watcher dédié plutôt qu'élargir les deux existants** (cohérent avec la Design Note S1 : un compteur de version par état, chaque vue idempotente par vN indépendamment). Le recompute liste `_bmad-output/` en entier à chaque rafale — jamais de delta.
- **Sessions = panneau 100 % statique.** Rien ne fait l'objet d'une surveillance : aucun watcher, aucun état — le FAINT honnête et « — » proviennent directement du vocabulaire E03 (`couleur_dot_sessions`), INV-2 par construction plutôt que par test de négation.
- **Ouverture via xdg-open** (standard XDG desktop Linux) en `Command::spawn` détaché : zéro dépendance, l'app reste strictement en lecture sur le disque ; un échec de spawn s'affiche honnêtement dans le panneau (INV-2 par extension).
- **Lignes Documents cliquables à la souris uniquement** : les stops clavier E03 (Tab/Enter) restent inchangés — aucun nouveau `Stop` introduit, la navigation clavier des fichiers n'est pas au contrat de ce slice.

## Verification

**Commands:**
- `cargo test -p bmad-ui` -- expected: tous les tests verts, dont suites rail + tickets_view existantes intactes et nouveaux tests purs `documents_view`.
- `cargo clippy --workspace --all-targets --manifest-path Cargo.toml -- -D warnings` -- expected: zéro warning workspace.

**Manual checks (preuve visuelle AGENTS.md — obligatoire ce slice) :**
- Build réel lancé sur ce repo (`cargo run`) : ouvrir la couche Documents → panneau AU-DESSUS du catalogue intact, liste confrontée à `find _bmad-output | sort` ; captures consignées dans `_bmad-output/evidence-e04-req03/`.
- Toucher un fichier sous `_bmad-output/` app ouverte (vue Documents ouverte) → capture avant/après au prochain vN sans redémarrer.
- Ouvrir Sessions → « — » / offline + dot FAINT, captures par vue ; Échap referme chaque panneau, catalogue dessous intact (non-régression E03).
- Clic fichier réel : l'injection souris était impossible en session S1 (uinput refusé, xdotool absent) — réessayer via computer-use-linux ; si toujours bloqué, le dire explicitement et demander la validation du clic à Gilles (fallback déjà consigné plan S1), jamais omettre en silence.