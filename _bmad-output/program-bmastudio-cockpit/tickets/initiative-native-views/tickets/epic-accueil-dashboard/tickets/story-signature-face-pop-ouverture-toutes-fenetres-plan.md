---
title: "La signature face-pop ouvre toutes les fenêtres de l'application"
type: feature
ticket: '2'
created: '2026-12-28'
status: done
baseline_revision: '55d1a0b3d9a6c821a363f21f1139ab8e6c9a5dab'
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
  - _bmad-output/prototypes/bmad-studio/DESIGN.md
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-native-views/tickets/epic-accueil-dashboard/tickets/story-tableau-de-bord-accueil-au-comp-catalogue-flottant-chip-retire-plan.md
warnings: []
deferred: []
---

<intent-contract>

## Intent

**Traces:** E14-REQ-04, INV-2

**Problem:** Clarification Gilles 2026-12-28 : « Le face-pop est à mettre en place à l'ouverture de toutes les fenêtres de l'application, c'est pour ça qu'on l'a mis en place, pas juste pour faire joli. » Après S1, la signature existe en mécanique dormante (`#[allow(dead_code)]` dans main.rs) mais aucune fenêtre réelle ne l'utilise.

**Approach:** Câbler la pose dwPop (.58 s overshoot scale + settle + fade, fermeture reverse 200 ms sans élasticité) à l'ouverture de CHAQUE couche/fenêtre de la pile rail (Sprint, Documents, Sessions, Catalogue/SKILLS, Agents, Palette, Réglages, Chat, Aperçu), en réutilisant la mécanique existante (FP_KEYS_*, fp_open_pose, FACEPOP_OPEN_S/CLOSE_S, FacePopPose) et en conservant les mouvements hors signature (rail D1 .3 s, tooltips ~150 ms, tweens 120–180 ms).

## Boundaries & Constraints

**Always:** E14-REQ-04 (ouverture : pose dwPop complète ; fermeture reverse 200 ms) ; leçon V2b slice 6 (jamais de re-layout/re-rastérisation du texte pendant le tween — la taille de police reste constante) ; hit-test = géométrie FINALE dès l'ouverture (pas de clic avalé par la pose animée) ; INV-2 inchangée ; mouvements hors signature conservés (rail D1, tooltips, fermetures 120–180 ms des autres couches).

**Never:** pas de panneau projet (n'existe pas encore dans l'app Rust — hors périmètre, tracé) ; pas de réintroduction d'un chip/overlay de démo ; ne pas toucher `.gitignore`/`AGENTS.md` ; jamais push ; ne pas modifier le test `chip_demo_absent_du_code` sauf refactor borné noté au triage S1 (B10/V4 defer — à S2 : si la signature réintroduit des noms proches dans main.rs, recoper le test sur le libellé/Id du chip de démo uniquement).

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| E14-REQ-04 | OPEN_ANY_WINDOW | une couche quelconque est poussée (clic, Ctrl+K, geste dashboard) | sa peinture suit la pose dwPop : capture mi-overshoot scale >1 visible ; settle 1.0 au terme ; fade d'entrée | None |
| E14-REQ-04 | CLOSE_ANY_WINDOW | Échap / ✕ sur une couche ouverte | fermeture reverse 200 ms sans élasticité depuis la pose courante ; contenu retiré au terme | Échap en pleine ouverture = continuité (snapshot pose) |
| E14-REQ-04 | INTERACT_DURING_OPEN | clic pendant l'ouverture | le geste porte sur la géométrie finale (la couche est interactive immédiatement) | None |
| E14-REQ-04 | STACKED | deux couches ouvertes | chaque couche porte SA propre horodatage d'ouverture ; le pop du dessus joue sa fermeture sans affecter la dessous | None |
| INV-2 | NO_FAKE | aucune session | inchangé — la signature n'introduit aucun état faux | None |

</intent-contract>

## Code Map

- `bmad-ui/src/main.rs` -- mécanisme GARDÉ par S1 à CONSOMMER ici : `FACEPOP_OPEN_S`/`FACEPOP_CLOSE_S`, `FP_KEYS_*`, `fp_open_pose`, `FacePopPose`, `track_sample`, `css_bezier` (retirer les `#[allow(dead_code)]`) ; helper pur de fermeture reverse à extraire de l'ancien overlay (interpolation depuis une pose snapshot vers `FP_HIDDEN`, ease `css_bezier(uc, 0,0,0.58,1)`).
- `bmad-ui/src/rail.rs` -- `NavState` (pile `couches`, `ouvrir_couche`, `ouvrir_palette`, `pop_couche`) : ajouter horodatages d'ouverture par couche + liste de fermetures en cours ; `dessiner_couches` applique la pose à chaque couche peinte (rect transformé + chrome/fade) ; `geom_couche` reste la géométrie FINALE pour le hit-test.
- Points de push directs hors NavState (à centraliser) : `main.rs` — Chat (`gestes.agent_choisi`/`retour_sessions`), Réglages (`gestes.ouvrir_reglages`), Sprint/Sessions/Aperçu (`gestes_dash` S1), Sélecteur Sessions (`inviter`) ; `rail.rs` — `ouvrir_couche`, `ouvrir_palette`, `pop_couche` (+ cas spécial sélecteur Sessions dans l'handler Esc de main.rs).
- `bmad-ui/src/chat.rs` -- tween d'ouverture actuel `CHAT_TWEEN_S` (fade 150 ms « SANS face-pop ») : remplacé par la signature pour l'ouverture (le commentaire 815 est périmé — recopier).
- Tests : helpers purs (pose→rect, machine fermeture) + test de pile (deux horodatages indépendants).

## Tasks & Acceptance

**Execution:**
- [x] `bmad-ui/src/main.rs` -- consommer la mécanique face-pop : helpers purs ouverts/fermeture + retirer les `#[allow(dead_code)]`.
- [x] `bmad-ui/src/rail.rs` -- NavState horodatages + fermetures ; `dessiner_couches` pose dwPop à l'ouverture de chaque couche (chrome + fade + transform géométrique du rect, hit-test final) ; centraliser push/pop.
- [x] `bmad-ui/src/chat.rs` -- ouverture du chat = signature (recopier le commentaire 815).
- [x] `bmad-ui/src/rail.rs` + `main.rs` -- tests purs (pose, fermeture, pile) ; refactor borné de `chip_demo_absent_du_code` (B10/V4).

**Acceptance Criteria:**
- E14-REQ-04: WHEN une fenêtre s'ouvre, THEN la pose dwPop complète est observable (mi-overshoot capturé) ; THEN la fermeture reverse 200 ms sans élasticité ; THEN les mouvements hors signature sont inchangés.

## Implementation Notes

- 2026-12-27 (implémentation S2) : mécanique face-pop consommée telle quelle — `FACEPOP_OPEN_S/CLOSE_S`, `FP_KEYS_*`, `fp_open_pose`, `FacePopPose`, `track_sample`, `css_bezier` sans aucun `#[allow(dead_code)]` résiduel ; nouveaux helpers purs `fp_open_at` (pose à un elapsed), `fp_close_pose` (snapshot → `FP_HIDDEN`, ease-out CSS `cubic-bezier(0,0,.58,1)`, sans élasticité) et `rect_transforme` (scale centre + compression cos(ry) + translate (tx+50) % de la boîte — ancrage −50 % documenté : les tracks CSS sont centrées autour du recentrage `left/top:50%; translate(-50%,-50%)` du comp v1 ; à la pose de repos le rect transformé EST le rect d'origine).
- `rail.rs` : `NavState` porte `ouvert_at` (horodatage PAR couche, parallèle à `couches`) et `fermetures` (snapshots au pop) ; push centralisés (`pousser`, `pousser_si_absent`, `remonter`) ; `pop_couche` amorce le reverse 200 ms depuis la pose COURANTE (continuité en pleine ouverture) ; `pop_couche_sans_signature` réservé à la machine palette après copie (son fade 150 ms propre reste le seul exit — mouvement hors signature conservé). `dessiner_couches` : dispatch de peinture factorisé en closure (mêmes corps pour couches ouvertes et fermetures non-interactives) ; chaque couche peinte dans son rect TRANSFORMÉ + voile `BG_DARK` d'alpha (1−opacity) radius 20 (approximation honnête documentée : egui n'a pas d'opacité de groupe) ; hit-test = géométrie FINALE inchangée (allocation `couche_carte` + backdrop) ; l'Area du shell survit tant qu'une fermeture tourne (`a_des_couches_ou_fermetures`) ; garde `n > 0` sur le clic backdrop quand seules des fermetures restent.
- Push directs hors NavState centralisés dans `main.rs` : Sprint/Inviter/Chat/Rouvrir/Relier/Reprendre → `pousser_si_absent`, Aperçu → `remonter`, Réglages → `pousser` ; champ app `chat_ouvert_at` et paramètre homonyme de `dessiner_couches` supprimés (l'horodatage vit dans NavState).
- `chat.rs` : tween E06 « fade + montée 12 px SANS face-pop » remplacé par la signature — le paramètre `tween` ne porte plus que le canal d'opacité (fade interne + bandeau d'approbation), la montée 12 px supprimée (le translate de la pose la remplace) ; commentaire 815 recopié honnêtement.
- Tests : `tests_facepop_purs` (main.rs — overshoot/repos exact, machine reverse monotone sans élasticité, rect transformé repos = original et agrandi mi-overshoot) ; `rail::tests_couches` (pile à deux horodatages + fermeture isolée, snapshot en pleine ouverture, pop sans signature palette, `remonter` synchronisé) ; helper `ageder_pile` pour les tests qui cliquent le CONTENU d'un panneau (géométrie pinnée au repos). Refactor borné B10/V4 : `chip_demo_absent_du_code` ne pinse plus que l'Id et le libellé du chip de démo (la signature réintroduit des noms proches légitimes dans main.rs).
- 2026-12-27 (patch pass revue thorough S2 — G1–G6, BH1/E2) : **G1 (high)** — `appliquer_clic_lien_bulle` passe par `NavState::remonter` (plus de push direct sur `nav.couches` ; `ouvert_at` resynchronisé, égalité pinnée par le test VG-A/IA-08 via `nb_horodatages() == couches.len()`, observateur `#[cfg(test)]`). **G2** — `voile_fade` au rayon 14 (radius des panneaux ; le « radius 20 » de la note S2 ci-dessus est caduc). **G3** — alpha du backdrop en ease-out sur les 200 ms de la dernière fermeture quand la pile est vide (plus de snap purgé). **G4** — double fade du chat arbitré : le voile du rail porte le fade, l'alpha interne `teinte` reste à 1 pendant le tween (trace en commentaire rail.rs + chat.rs). **BH1/E2** — `CoucheFermeture.uid` (compteur `NavState.prochain_uid_fermeture`) + espace d'ids `d_fermeture` (`usize::MAX − uid`) : plus de collision possible entre ids de fermeture et profondeurs renumérotées ; test `ids_de_fermeture_uniques_sans_collision`. **G5** — tests ajoutés : `clic_contenu_immediat_apres_push_sans_ageder` (interactif dès le premier frame, cible recomptée après chauffe — egui route sur les rects du pass précédent), `fermeture_purgee_apres_200ms`, `constantes_signature_pinnees` (.58/.20).
- Vérification : `cargo test --workspace` 472 verts 0 échec 0 warning (ré-execution après patch pass : baseline 468 + 4 tests ajoutés) ; `cargo build --workspace` SUCCESS 0 warning ; revue visuelle AGENTS.md dans `_bmad-output/evidence-e14-s2-face-pop/` (README : limitation de latence portal tracée — le pic d'overshoot 100 ms est non capturable par le portal ≈ 450 ms ; les captures mi-ouverture saisissent la phase settle avec géométrie mesurablement ≠ repos ; le pic et le reverse sont pinnés par les tests purs).

## Plan Change Log

- 2026-12-27 (patch pass revue thorough S2, G6) : provenance B10/V4 ajoutée ici — le refactor borné de `chip_demo_absent_du_code` (différé au triage S1, repris à S2 comme prévu) est implémenté dans ce slice : le test ne pinse plus que l'Id et le libellé du chip de démo, la signature face-pop légitimant des noms proches dans main.rs. Hygiène : newline final de ce fichier ajouté ; indentation surementée des lignes `None,` des appels `dessiner_couches` dans les tests de `rail.rs` corrigée (artefact du retrait du paramètre `chat_ouvert_at`).

## Review Triage Log

- 2026-12-27 (revue thorough S2 — 4 reviewers lentes Bionic indépendants, diffs `_bmad-output/.tmp-build/e14-s2-change.diff`) : **34 findings triés — high 1, medium 0, low 15, false 18, maybe-false 0**.

### Findings patchés (low + high)

- `[high]` **G1** `[patch]` — `documents_view::appliquer_clic_lien_bulle` (documents_view.rs:1036-1037, appelé main.rs:1503-1507) pousse encore `Couche::Aperçu` EN DIRECT sur `nav.couches` → `ouvert_at` d'une unité court en PRODUCTION (clic lien bulle) → `pose_ouverture` retombe sur le fallback `maintenant` chaque frame → aperçu invisible (voile alpha 0) + `en_mouvement` vrai éternellement (repaint infini) + désynchronisation propagée aux pops suivants. Fix : passer par `NavState` (`remonter`) + test d'adoption (longueurs `ouvert_at`/`couches` égales).
- `[low]` **G2** `[patch]` — `voile_fade` radius 20 vs rayon panneaux 14 → artefacts d'angle ; voile au rayon 14.
- `[low]` **G3** `[patch]` — backdrop constant 0.55 puis snap purgé → discontinuité visuelle ; alpha ease-out sur la dernière fermeture (200 ms).
- `[low]` **G4** `[patch]` — double fade du chat (voile rail + alpha interne `teinte`) ; le voile porte le fade, alpha interne à 1 pendant le tween (arbitrage minimal tracé).
- `[low]` **G5** `[patch]` — 3 tests manquants : clic contenu immédiatement après push sans `ageder_pile` ; cycle de vie fermeture (pop → age > 200 ms → `dessiner_couches` → `fermetures` vide) ; pin des constantes .58/.20.
- `[low]` **G6** `[patch]` — hygiène plan : newline final, indentation surementée des lignes `None,`, provenance B10/V4 au Plan Change Log.
- `[low]` **BH1/E2** `[patch]` — `CoucheFermeture.profondeur` figée au pop vs renumérotation de la pile → collision d'ids potentielle ; discriminer les ids de fermeture + test.

### Findings rejetés (false positives — 18)

- BH6/7/20/24/25/26/27/28 : self-dismissed ou sémantique E06 voulue (mouvement hors signature conservé par contrat).
- BH22/IA4 : latence portail déjà documentée au README evidence ; courbe pinnée par tests purs.
- BH29 : motions hors signature déjà pinnées.
- BH30/edge#12 : boundary tracée.
- IA1 : fermeture palette Esc = reverse REQ-04 ; 150 ms = machine post-copie, hors signature.
- IA2/L3b : V2b respecté (rasterisation unique, pas de morphose de glyphes).
- IA3/L1b : « CHAQUE » fenêtre = les couches de la pile rail (app mono-fenêtre egui).
- BH4/BH21/edge#3 : fallback inoffensif une fois G1 corrigé.
- edge#2 : `pub couches` requis pour les tests ; G1 ferme le chemin de production restant.
- VG6/edge#7 : refactor dans le scope sanctionné B10/V4.
- VG7 : pushs directs restants = tests uniquement.

## Design Notes

- Transform géométrique par couche : rect transformé (scale autour du centre, compression horizontale cos(ry) comme l'ancien overlay, translate tx/ty % de la boîte) passé aux `peindre_*` ; le contenu se dispose dans un rect animé (taille de police constante — pas de morphose de glyphes, leçon V2b respectée) ; chrome peint dans le rect transformé.
- Fade sur fond sombre : voile `BG_DARK` d'alpha (1−opacity) au-dessus du rect de la couche pendant le tween — approximation honnête documentée (egui n'a pas d'opacité de groupe) ; le cockpit dessous étant sombre, le rendu équivaut à un fade.
- Fermeture : au pop, snapshot de la pose courante → couche peinte en non-interactive pendant 200 ms reverse depuis cette pose, puis retirée (pile réelle déjà poppée).
- Chaque couche porte son horodatage à SON premier push (pile empilée = ouvertures indépendantes).

## Verification

**Commands:**
- `cargo test --workspace` -- expected: verts, 0 warning.
- `cargo build --workspace` -- expected: SUCCESS.

**Manual checks (if no CLI):**
- Revue visuelle AGENTS.md : capture mi-overshoot + capture settle pour au moins chat, Réglages, Sprint, palette ; fermeture reverse observée ; captures dans `_bmad-output/evidence-e14-s2-face-pop/`.

Preuves (2026-12-27, `_bmad-output/evidence-e14-s2-face-pop/` + README) : 00 dashboard au comp, 01–04 Réglages settle (1255 px = contrat) et mi-pose (1258–1262 px ≠ repos — tween réel), 05–06 Sprint mi-pose/repos (682/680 px), 07–08 palette empilée sur Sprint, 10 palette seule au repos (560 px), 11–12 Sessions + sélecteur roster live, 13–14 chat au-dessus de Sessions (cascade d=1 exacte 310→1030, haut 126), 15 fermeture : chat retiré, Sessions intacte. Écart tracé au README : le pic d'overshoot 1.075 (~100 ms) est NON capturable via le portal (latence ≈ 450 ms mesurée) — les captures mi-ouverture saisissent la phase settle ; le pic complet et le reverse 200 ms sont pinnés par les tests purs (`tests_facepop_purs`, `rail::tests_couches`).

## Auto Run Result

Status: built

- Résumé : la signature face-pop s'applique désormais à l'ouverture de CHAQUE fenêtre de la pile rail (Sprint, Documents, Sessions, Catalogue/SKILLS, Agents, Palette, Réglages, Chat, Aperçu) — pose dwPop .58 s overshoot+settle+fade, fermeture reverse 200 ms sans élasticité depuis la pose courante, hit-test sur la géométrie FINALE, horodatage par couche et pushes centralisés via `NavState` ; mouvements hors signature conservés (rail D1, tooltips, machine palette post-copie).
- Fichiers : `bmad-ui/src/main.rs` (helpers purs `fp_open_at`/`fp_close_pose`/`rect_transforme`, consommation de la mécanique dormante, call sites centralisés) ; `bmad-ui/src/rail.rs` (`NavState.ouvert_at`/`fermetures`, `pousser`/`pousser_si_absent`/`remonter`, `pop_couche`/`pop_couche_sans_signature`, `voile_fade`, `dessiner_couches` en rect transformé) ; `bmad-ui/src/chat.rs` (tween E06 remplacé par la signature) ; `bmad-ui/src/documents_view.rs` (G1 : `remonter`) ; tests purs + pile + fermetures.
- Revue thorough (4 lentes Bionic indépendantes, 2026-12-27) : 34 findings — 1 high, 0 medium, 15 low, 18 false. Patches (7 entrées) : G1 high (push direct Aperçu → `NavState::remonter` + test de synchro), G2 (voile radius 14), G3 (backdrop ease-out dernière fermeture), G4 (double fade chat arbitré), G5 (3 tests : clic immédiat, purge fermeture, pin .58/.20), G6 (hygiène plan), BH1/E2 (uids de fermeture discriminés + test). Rejetés avec raison au Review Triage Log.
- followup_review_recommended: false (high patché, 0 medium).
- Vérification post-patch (orchestrateur, 2026-12-28) : `cargo test --workspace` 472 verts 0 échec 0 warning ; `cargo build --workspace` SUCCESS 0 warning ; revue visuelle AGENTS.md captures 00→15 `_bmad-output/evidence-e14-s2-face-pop/` (README : limitation latence portal tracée — pic d'overshoot pinné par tests purs).
- Risques résiduels : test G5a dépendant du timing réel (egui route les clics sur les rects du pass précédent ; marge ~10 px sur bouton 30 px) — stable 10/10 sur cette machine, sensible théoriquement sous forte charge CPU ; roster >12 sièges (miroir compteurs/dots) différé à P6.
