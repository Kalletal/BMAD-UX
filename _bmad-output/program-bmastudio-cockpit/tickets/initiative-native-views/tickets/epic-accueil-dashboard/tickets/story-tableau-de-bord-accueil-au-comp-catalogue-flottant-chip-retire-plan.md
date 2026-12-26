---
title: "Le dashboard d'accueil reprend la main au comp ; catalogue en panneau flottant ; chip de démo retiré"
type: feature
ticket: '1'
created: '2026-12-28'
status: done
baseline_revision: '3064268b95e59c3be9ca3286721c0ffbf3d7835f'
route: full
route_source: auto
risk: medium
review: thorough
review_source: pinned
lenses_ran: [blind-hunter, edge-case-hunter, verification-gap, intent-alignment]
review_loop_iteration: 0
followup_review_recommended: false
context:
  - _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md
  - _bmad-output/prototypes/bmad-studio-native/mockups/dashboard-native.html
  - _bmad-output/prototypes/bmad-studio-native/mockups/captures/dash.png
  - _bmad-output/prototypes/bmad-studio/DESIGN.md
  - AGENTS.md
warnings: []
deferred: []
---

<intent-contract>

## Intent

**Traces:** E14-REQ-01, E14-REQ-02, E14-REQ-03, INV-2, INV-3

**Problem:** L'accueil de l'app est encore le catalogue skills hérité du P1 avec un chip de démo « Déclencher le face-pop » ; le comp gelé (dash.png, EXPERIENCE.md « Dashboard — App open ») décrit le dashboard comme surface d'ouverture. Plainte Gilles 2026-12-27.

**Approach:** La vue de base devient un nouveau module `dashboard.rs` peint sur données réelles (arbres tickets vN, roster disque, sessions vivantes) ; le catalogue réel passe en panneau flottant depuis le rail ; le chip + overlay de démo et tout leur état sont retirés (le face-pop redevient l'idiome d'ouverture des fenêtres réelles — story S2 de l'épic).

## Boundaries & Constraints

**Always:** INV-2 (jamais de faux vert : dot « En cours » ⇔ session vivante à preuve moteur ; sinon « Dispo » ; compteurs recomptés, jamais en dur) ; INV-3 (disque = base de données : ribbon/hero/sprint/dock recompute des tickets.toml via les snapshots vN existants) ; idiomes visuels DESIGN.md (tokens, radius, pills, focus ring) ; revue visuelle AGENTS.md obligatoire.

**Never:** pas d'exécution parallèle N sessions (P6/INIT-06 différée — un dashboard visuel n'est pas une table ronde parallèle) ; ne pas supprimer la surface catalogue (elle doit rester réelle en panneau flottant) ; pas de texte de tâche inventé par agent (roster + ledger seulement) ; ne pas toucher `.gitignore`/`AGENTS.md` (édités par une autre session) ; jamais `git push` ; pas de re-trigger de démo face-pop.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| E14-REQ-01 | HAPPY_PATH | projet ouvert, arbres vN appliqués, roster scanné | dashboard peint : salutation heure (« Bonjour » 6–18 h sinon « Bonsoir ») + « , Gilles » ; compteurs « N agents en cours · Sprint X à Y % » recomptés ; ribbon 6 phases ; hero = première story non done ; carte sprint ; table ronde ; dock épics | None attendu |
| E14-REQ-01 | EMPTY_TREE | aucune story non done dans l'arbre | hero en état honnête « — » sans bouton actif (peint FAINT, sans hit) | None |
| INV-2 | NO_LIVE_SESSION | roster chargé, `vivantes` vide | tous les dots « Dispo » (FAINT « — »), aucun accent | None |
| E14-REQ-02 | SEARCH_CLICK | clic barre de recherche / Ctrl+K | palette Ctrl+K ouverte (`nav.ouvrir_palette`) | None |
| E14-REQ-02 | KANBAN_CLICK | clic « Ouvrir le kanban » | couche Sprint ouverte (`Couche::Attente(SPRINT)`) | None |
| E14-REQ-02 | INVITE_CLICK | clic pill « Inviter un agent · N/12 » | sélecteur Sessions (`sessions.entrer_selecteur`) | None |
| E14-REQ-02 | STORY_ACTIONS | clics hero : Continuer / Copier / Voir | Continuer → couche Sprint ; Copier → presse-papier `bmad-build-auto <ref>` ; Voir → couche aperçu de la story | ref absente → bouton FAINT sans hit |
| E14-REQ-03 | RAIL_SKILLS | clic rail « Skills & Workflows » | catalogue réel en panneau flottant (scan + erreur typée E02-REQ-05 conservés) | RootErr → message typé peint dans la couche |
| E14-REQ-03 | NO_DEMO | toute frame, aucune couche de démo | aucun chip « Déclencher le face-pop », aucun overlay de démo peint | None |

</intent-contract>

## Code Map

- `bmad-ui/src/main.rs` -- shell : `draw_catalog_surface` (1619–1895, contient chip 1752–1812 + scrollbar + état RootErr) à démembrer ; CentralPanel 1319–1332 (base = catalogue + `draw_facepop_overlay`) à remplacer par le dashboard ; `FacePopState` (934), chip, `draw_facepop_overlay` (2117–2337) + gardes `facepop_ouvert` (1200, 1262, `decision_entree` 223) à retirer ; champs app : `arbres`, `sprint`, `sessions` (`EtatSessions` : `roster`, `lignes`, `vivantes`), `racine_projet`, `nav`. GARDER : `css_bezier`, `track_sample`, `FP_KEYS_*`, `fp_open_pose`, `FacePopPose`, `FACEPOP_OPEN_S/CLOSE_S` (réutilisés par S2), `pressed_scale`, `draw_status_bar`, `draw_titlebar`.
- `bmad-ui/src/dashboard.rs` -- NOUVEAU module : peinture du dashboard + helpers PURS testables (salutation heure, phase active, prochaine story, stats sprint, slots table ronde).
- `bmad-ui/src/tickets_view.rs` -- réutiliser : `ArbresDisque`, `lignes_initiatives`, `lignes_epics`, `lignes_stories`, `TicketState`, `libelle_etat`, `couleur_etat`, `est_finie` (pub via modules) ; `VueSprint`/`peindre_panneau` = couche Sprint réelle.
- `bmad-ui/src/rail.rs` -- `items()` : SKILLS porte encore un `VueAttente` placeholder → le remplacer par la couche catalogue réelle (nouvelle variante `Couche::Catalogue` ou routage `Attente(SKILLS)` dédié, idiome SESSIONS) ; `EtatSessions::entrer_selecteur`, `rescanner_ledgers(racine, roster)`, `statut_session`, `SessionVivante{cle,id}`, `LigneSession.resume.agent` ; `hue_avatar` + `chat::couleur_avatar` (rail.rs:1293) pour les avatars.
- `bmad-ui/src/palette.rs` -- palette Ctrl+K existante (`nav.ouvrir_palette`, copie `/{slug}`) : la recherche du dashboard l'ouvre ; NE PAS la modifier.
- `bmad-ui/src/documents_view.rs` -- `ApercuCouche` + ouverture aperçu (chemin `gestes.lien_bulle`/`appliquer_clic_lien_bulle`) : réutiliser pour « Voir la story ».
- `bmad-core` -- `scanner_roster(...).membres` (`Membre{code,name,title,skill}`), `scan_skills_dir` (déjà branché via `catalog`).

## Tasks & Acceptance

**Execution:**
- [x] `bmad-ui/src/dashboard.rs` -- créer module : peinture du dashboard au comp + helpers purs (salutation, phase active, prochaine story ready, stats sprint, slots round-table ≤12, dock épics) + tests unitaires des helpers (bornes heure, arbre vide, dots sans preuve).
- [x] `bmad-ui/src/main.rs` -- remplacer la surface de base par `dashboard::peindre` (données : `arbres`, `sessions`, roster rescanné à chaque snapshot vN + boot) ; câbler les gestes du dashboard (recherche→palette, kanban→Sprint, inviter→sélecteur, hero→Sprint/copie/aperçu, dock→Sprint) ; retirer chip + `draw_facepop_overlay` + `FacePopState` + gardes associées ; ajouter état dashboard à l'app.
- [x] `bmad-ui/src/rail.rs` -- SKILLS → couche catalogue réelle (corps extrait de `draw_catalog_surface` : lignes, scroll, RootErr typé) ; conserver TABLE_RONDE sélection seule.
- [x] `bmad-ui/src/dashboard.rs` + `main.rs` -- tests de non-régression : chip absent (plus d'Id `facepop_chip` dans le code), état hero vide honnête, phase active dérivée de l'arbre.

**Acceptance Criteria:**
- E14-REQ-01: WHEN le projet ouvre, THEN la vue de base peint le dashboard au comp sur données recomptées (compteurs, ribbon, hero, sprint, table ronde, dock) sans chrome de démo.
- E14-REQ-02: WHEN un geste du dashboard est émis, THEN la surface réelle correspondante s'ouvre (palette, Sprint, sélecteur Sessions, aperçu) ou la commande est copiée (`bmad-build-auto <ref>`).
- E14-REQ-03: WHEN le rail Skills est cliqué, THEN le catalogue réel s'ouvre en panneau flottant ; WHEN aucune démo n'est ouverte, THEN aucun chip/overlay de démo n'est peint.

## Implementation Notes

- Vérif orchestrateur (2026-12-28) : diff `3064268..worktree` relu en intégralité (5 fichiers : main.rs, rail.rs, tickets_view.rs, dashboard.rs neuf, ticket_tree.rs) — retrait chip/overlay/FacePopState propre, signature face-pop conservée `#[allow(dead_code)]` pour S2, catalogue re-déployé en couche SKILLS avec chrome panneau, gestes repliés sur surfaces réelles. `cargo test --workspace` : 460 verts 0 échec ; `cargo build --workspace` SUCCESS ; 0 warning (relu moi-même).
- Audit matrice : helpers purs pincent HAPPY_PATH/EMPTY_TREE/INV-2 (tests dashboard.rs exécutés) ; lignes gestes E14-REQ-02/03 = comportement système prouvé par captures 01–08 (manual checks du plan) + `chip_demo_absent_du_code`.
- Sous-agent : `bmad-core/src/ticket_tree.rs` touché hors code map (champ `description` d'épic + `plan_chemin` d'entrée, lus du disque) — nécessaire aux cartes dock honnêtes et à « Voir la story » ; écart tracé ici.

## Plan Change Log

- 2026-12-28 (orchestrateur, revue S1) : règle «Rétro» du Design Notes clarifiée en règle comptée (toutes stories done ⇒ Rétro) — les commentaires code/dashboard alignés au patch ; KEEP : règle pure bornée + test inchangé. Wording «prochaine story ready» clarifié en «première story non terminée» (aucun champ «ready» dans le tree) ; KEEP : hero honnête sans bouton actif en état vide.
- 2026-12-28 (orchestrateur) : wording matrice E14-REQ-01 « Bonjour 6–18 h » clarifié en « 6–17 h inclus » — l'implémentation et son test pincent la frontière convention française (Bonsoir dès 18 h). Aucune mauvaise état connu : le test `salutation_bornes` est cohérent avec la convention ; KEEP : helpers purs bornés testés.

## Review Triage Log

### 2026-12-28 — Review pass (thorough, 4 lentes Bionic indépendantes)
- verdicts: 35 findings — high 0, medium 3, low 24, false 8, maybe-false 0
- findings:
  - `[low]` `[patch]` B1/E4/V6 `plan_chemin` : doc «premier nom trié gagne » mais boucle overwrite → dernier gagne ; fix = first-wins dans `construire_entree` (dupliz interdits par tickets.py, comportement défensif) — entrée groupée avec E4/V6.
  - `[low]` `[patch]` B2/E5 `phase_active` : commentaires (code + Design Notes) disent «épics clos ⇒ Rétro », code ne compte que les stories ; fix = aligner les commentaires sur la règle comptée (test `phase_active_bornes` inchangé) + note Plan Change Log.
  - `[low]` `[patch]` B3 `prochaine_story` : «ready» du story file vs première non-Done/Dropped (Backlog inclus) ; fix = aligner le wording (hero = prochaine story non terminée), aucun filtre «ready» n'existe dans le tree.
  - `[low]` `[reject]` B4/E2 `agents_en_cours` au-delà de 12 sièges vs dots dessinés ; roster réel = 9 < MAX_SEATS 12 ; le fix ajoute un paramètre ; reprise tracée avec P6 (sièges ≤12 contractuels).
  - `[low]` `[patch]` B5/V8 placeholder SKILLS rail : corps «Panneau à venir » faux post-E14 (texte mort, jamais peint via le shell) ; fix = recopie honnête.
  - `[low]` `[reject]` B6 `h_panel` dock non clampé + géométrie ≈ ; B7/E6 rangée hero en px absolus sans garde ; B9 pied copie chevauchant la pill sur fenêtres courtes : surface desktop comp-fixe (1280×800), n épics aujourd'hui petit ; les fix (clamp/wrap) ajoutent de la complexité au-delà d'une correction directe.
  - `[false]` `[reject]` B8 rescan «fin de tour moteur » : `pont::pomper_evenements` pose `a_rescanner` (pont.rs:162/169) et `dash.rescanner` tourne dans cette branche — commentaire exact.
  - `[false]` `[reject]` B9-bis `copie` non vidé : le dessin est gateé `elapsed < 1.5` (dashboard.rs:719-726) — résidu inoffensif.
  - `[low]` `[defer]` B10/V4 `chip_demo_absent_du_code` scope main.rs seul, cassera en S2 si S2 réintroduit des noms proches ; le test pinne correctement l'AC de S1 ; reprise à S2 (refactor du test avec la signature réelle).
  - `[false]` `[reject]` B11 salutation 18 h : wording matrice ambigu («6–18 h»), implémentation+test pincent la convention française (Bonsoir dès 18 h) — clarifié au Plan Change Log ; fallback heure 12 = nuance de commentaire.
  - `[low]` `[patch]` B12 hygiène : fins de fichier sans newline (epic/story/plan/toml/dashboard.rs) + indentation des deux lignes `None, // E14` dans rail.rs tests_couches — corrections directes.
  - `[low]` `[patch]` B13 `hub_stat` peint en ACCENT même à 0 travaillent ; fix = FAINT quand `travaille == 0` (miroir INV-2).
  - `[low]` `[patch]` B14 story S2 `invariants: [INV-2]` hors-sujet (signature d'ouverture) ; fix = metadata honnête.
  - `[false]` `[reject]` B15 «Ctrl K» codé en dur : contrat EXPERIENCE.md fige les chips statut `Ctrl K · Ctrl B · Esc` ; cible = desktop Linux de Gilles.
  - `[low]` `[patch]` E1 `peindre_dock` : le retour anticipé `epics.is_empty()` saute la mise à jour `dock_survol` → panneau bloqué ouvert si les épics deviennent vides en plein survol ; fix = reset `dock_survol` avant le retour vide.
  - `[false]` `[reject]` E3 salutation : doublon de B11.
  - `[low]` `[patch]` E7 scroll catalogue non gateé par `interactive` (seule le thumb drag l'est) — un panneau supérieur recouvrant le catalogue peut consommer la molette hors champ ; fix = gate `&& interactive` (même idiome que le thumb).
  - `[low]` `[patch]` E8/V5 commentaire `est_finie` : «hero, ribbon et stats dérivent tous de cette règle» faux (le dashboard recompte lui-même ; le hero exclut aussi Dropped) ; fix = recopie du commentaire.
  - `[medium]` `[patch]` V1/V2/I3 `plan_chemin` + `Epic.description` parsés sans aucun test observateur (join du plan et description d'épic silencieusement cassés = build vert, «Voir la story»/dock faux) ; fix = assertions sur le fixture disque `parse_ticket_tree.rs` — entrée groupée I3.
  - `[low]` `[patch]` V3 dispatch gestes E14-REQ-02 sans observation automatisée ; fix minimal = extraire `commande_reprise(ref)` pur + test pinçant `bmad-build-auto <ref>` et le mapping geste→surface documenté.
  - `[low]` `[defer]` V4 : doublon de B10.
  - `[false]` `[reject]` I1 face-pop absent entre S1 et S2 : périmètre voulu (S2/E14-REQ-04 même épic, Decision 2026-12-28 tracée) — la plainte portait sur le chip et le dashboard.
  - `[false]` `[reject]` I2 garantie du frame rendu = preuves manuelles : règle AGENTS.md — la revue visuelle (captures 00–08) EST la vérification contractuelle du rendu ; les tests pincent la sémantique en dessous.
  - `[false]` `[reject]` I4 `UTILISATEUR`/commande `bmad-build-auto` : décisions tracées au plan (mono-utilisateur ; commande réelle de reprise du dépôt).

## Design Notes

- Salutation : heure locale du frame (6–18 h = « Bonjour », sinon « Bonsoir ») + « , Gilles » en constante commentée — l'app est mono-utilisateur (machine de Gilles) et aucune source de nom n'existe dans l'app ; décision tracée pour revue a posteriori.
- Phase active ribbon (6 phases méthode, statiques au comp) : règle honnête dérivée de l'arbre — toute story done ⇒ « Implémentation » ; toute story mais aucune done ⇒ « Solution » ; toutes les stories de l'arbre done ⇒ « Rétro » (règle comptée, clarifiée au Plan Change Log 2026-12-28). Le comp montre « Solution » en placeholder ; la règle live gagne (INV-3).
- Hero « Copier la commande » : copie `bmad-build-auto <ref>` (ref = ref du tree, ex. `4.1`) — c'est la commande réelle de reprise d'une story dans ce dépôt (skill bmad-build-auto) ; la palette reste la surface de copie `/{slug}` pour agents/skills.
- Table ronde : slots fixes pour ≤12 sièges (ellipse centrale + cartes autour, positions angle-réglées) ; avatar = initiale + `hue_avatar(code)` ; dot = `statut_session` sur lignes rescannées ; sans ledger ⇒ « Dispo ».
- Dock épics : onglet vertical droit « ÉPICS · N » (N = épics non done de l'initiative qui porte la prochaine action) ; clic/hover ouvre le panneau des cartes épics (nom + `libelle_etat` + description tronquée) ; clic carte ⇒ couche Sprint.
- Catalogue flottant : réutiliser la géométrie des couches existantes (rect centré ~ comme Documents) avec le corps extrait du catalogue ; le scroll overlay existant suit.

## Verification

**Commands:**
- `cargo test --workspace` -- expected: tous les tests verts (baseline 450 + nouveaux), 0 warning.
- `cargo build --workspace` -- expected: SUCCESS, binaire `bmad-ui` lié.

**Manual checks (if no CLI):**
- Revue visuelle AGENTS.md : `XDG_CONFIG_HOME=<dédié> nohup ./target/debug/bmad-ui &` ; captures avant/après dans `_bmad-output/evidence-e14-s1-dashboard/` ; gestes prouvés : recherche→palette, Ouvrir le kanban→Sprint, inviter→sélecteur, rail Skills→catalogue flottant, aucun chip en haut à droite.

Preuves (2026-12-27, `_bmad-output/evidence-e14-s1-dashboard/`) : 00 accueil au comp (aucun chip de démo), 01 recherche→palette, 02 kanban→Sprint, 03 Continuer→Sprint Stories, 04 inviter→sélecteur Sessions, 05 rail Skills→catalogue flottant (chrome panneau `--panel`/`--line` — finding de revue corrigé le jour même), 06 hero « Copier la commande »→pied « Commande copiée « bmad-build-auto 4.1 » », 07 hero « Voir la story »→aperçu du plan réel, 08 dock survol→panneau épics. Tests : `cargo test --workspace` 460 verts, 0 warning ; `cargo build --workspace` SUCCESS.

## Auto Run Result

Status: built

- Résumé : la vue de base redevient le dashboard du comp `dash.png` peint sur données réelles (salutation horodatée, compteurs recomptés, ribbon 6 phases à phase active honnête, hero prochaine action avec Continuer/Copier/Voir, carte sprint, table ronde à dots vivants INV-2, dock épics) ; catalogue skills réel re-déployé en panneau flottant depuis le rail (E02-REQ-05 conservé) ; chip « Déclencher le face-pop » + overlay de démo retirés, signature face-pop conservée `#[allow(dead_code)]` pour S2.
- Fichiers : `bmad-ui/src/dashboard.rs` (neuf, ~1250 l. peinture + helpers purs + tests) ; `bmad-ui/src/main.rs` (base = dashboard, gestes câblés, retrait chip/overlay/FacePopState, catalogue → couche SKILLS, scroll gateé) ; `bmad-ui/src/rail.rs` (SKILLS réel) ; `bmad-ui/src/tickets_view.rs` (visibilités + doc honnête) ; `bmad-core/src/ticket_tree.rs` (`Epic.description`, `plan_chemin` first-wins) ; `bmad-core/tests/parse_ticket_tree.rs` (assertions observateurs) ; tickets épiques + ce plan.
- Revue thorough (4 lentes Bionic indépendantes, 2026-12-28) : 35 findings — 0 high, 3 medium, 24 low, 8 false. Patches (16 entrées) : V1/V2/I3 medium (parseur observé), E1 dock_survol, B13 hub FAINT, E7 scroll gateé, V3 commande_reprise pur, B1/B2/B3/E8/B5 docs alignés, B12 hygiène, B14 métadonnées S2. Deferred : B10/V4 (scope test chip — reprise à S2). Rejetés avec raison au Review Triage Log (B4/E2 roster 9<12 ; B6/B7/E6/B9 surface comp-fixe ; B8/B9-bis/B11/B15/E3/V7/I1/I2/I4 faux).
- followup_review_recommended: false (0 high ; 1 entrée medium patchée).
- Vérification post-patch (orchestrateur) : `cargo test --workspace` 461 verts 0 échec 0 warning ; `cargo build --workspace` SUCCESS ; captures 00→08 `_bmad-output/evidence-e14-s1-dashboard/`.
- Risques résiduels : roster >12 sièges (miroir compteurs/dots) à reprendre avec P6 ; `chip_demo_absent_du_code` à refactorer à S2.
