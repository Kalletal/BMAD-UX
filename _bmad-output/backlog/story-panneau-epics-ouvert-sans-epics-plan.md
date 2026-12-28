---
title: "Le panneau épics s'ouvre et reste ouvert même sans épic ni projet en cours"
type: feature
ticket: '15'
created: '2026-12-28'
status: done
baseline_revision: 'b7ffbc2'
route: oneshot
route_source: auto
risk: low
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context:
  - _bmad-output/backlog/story-panneau-epics-ouvert-sans-epics.md
  - _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md
warnings: []
deferred:
  - 'gap mort 8 px languette↔panel (flicker au passage) — préexistant, hors périmètre'
  - 'idiome request_repaint sous hover (boucle redraw immobilisée) — préexistant, conservé'
---

# Plan — Le panneau épics s'ouvre et reste ouvert même sans épic ni projet en cours

## Tasks & Acceptance

**Execution:**
- [x] `bmad-ui/src/dashboard.rs` — languette `Sense::click()` + `clicked()` amorce `dock_survol` (REQ-01) ; `dans_panel` calculé une fois après le rect du panel et utilisé par la branche d'état vide comme par le cas non vide (REQ-03/06) ; doc du champ `dock_survol` alignée.

**Acceptance Criteria:**
- REQ-01..06 du ticket : ouverture au clic ET au survol, maintien dans le panneau état vide compris, fermeture à la sortie (contrat v1), état vide honnête « Aucun épic non terminé. », uniformité vide/non vide.

## Implementation Notes

- 2026-12-28 (implémentation) : trois edits dans `peindre_dock` — (1) `ui.interact(rect_tab, …, Sense::click())` au lieu de `Sense::hover()` ; (2) `if resp_tab.clicked() { etat.dock_survol = true; }` juste avant le calcul de `panel_ouvert` ; (3) `let dans_panel = …` déplacé après le rect du panel, et la branche `epics.is_empty()` met maintenant à jour `dock_survol = hovered() || dans_panel` (+ `request_repaint`) au lieu de le resetter — c'était l'asymétrie : en état vide le panneau se refermait dès que la souris quittait la languette.
- 2026-12-28 (suite, après remarque de Gilles + relecture du mockup Sally `dashboard-native.html` lignes 113-126/339-361/713-724) : clic sur la languette = **épingle** le panneau — état `.open` du mockup (`.dockwrap.open .epicpanel`, ligne 118) : ouvert SANS survol tant que l'épingle tient ; clic suivant = dé-épingle ; clic carte épics = dé-épingle (navigation). La première version (« clic amorce `dock_survol` ») était un demi-mesure de son `.open`. Zone hover/clic **élargie invisible** : languette peinte 30 px en bord de fenêtre + 26 px vers l'intérieur, ±60 px verticalement, bornée au rect du dashboard — la bande peinte n'était jamais atteinte par le pointeur réel de Gilles (« ni au clic ni au survol »). Dessin inchangé. Champ `EtatDashboard.dock_epingle` ajouté.
- 2026-12-28 (correctif géométrique, remarque Gilles sur `captures/dock.png`) : le dock devient une **unité languette+panel attenante** (languette à gauche du panel) glissant ensemble — le mockup HTML épingle la languette au bord (écart relevé par Gilles, surchargé par sa spec, tracé Decision au ticket). Implémentation : `dock_slide_offset(w_panel,p,e) = (1−e)·w_panel·p` appliqué à toute l'unité via un `dx` unique (languette peinte à `rect_tab_cache.translate(dx)`, panel `[right−316+dx, right+dx]`) ; `rect_tab_cache` = position languette au repos OUVERT (sinon le décalage +316 du caché la poussait hors écran — bug attrapé par la capture 06 du premier build) ; zone interact toujours sur la position visuelle de la languette (frame précédente) ; machine d'animation `dock_anim`/`dock_e`/`css_bezier(.4,0,.2,1)` .3 s (DESIGN.md `motion.slide`). 473 tests verts / 0 warning (`dock_slide_offset_pins` aligné 316/0).
- 2026-12-28 (vérification visuelle post-correctif) : captures `_bmad-output/evidence-backlog-15-dock/` — 06 repos → languette seule au bord droit ; 07 survol → ouvert, languette attenante à gauche du panel ; 08 clic épingle + pointeur éloigné → reste ouvert ; 09 clic dé-épine + éloigné → refermé. Cadre mi-glisse **non capturable** : latence de capture du portail (≈0,2–0,5 s) supérieure au glisse .3 s — sondé de 0,12 à 1,2 s, toutes les captures tombent fermé ou ouvert (consigné honnêtement, pas d'usurpation) ; le glisse est pinné par test unitaire + code (`dx` unique aux deux rects).
- 2026-12-28 (hauteurs, remarques Gilles, état final) : `h_panel = ((46 + 82·n + 16) × 3 × p + 20·p)` plafonné à `rect.height() − 60·p` (×3 puis +10 px haut/bas) ; `h_tab = col_h + 28·p` — la languette garde sa hauteur d'origine (« n'augmente pas la taille de la languette ») : la première tentative (`h_tab = h_panel`, languette pleine hauteur) était rejetée ; colonne recentrée sur `rect_tab.center().y − col_h/2` (équivalent à l'ancien ancrage pour une languette à hauteur de contenu). Comportement inchangé. 473 tests verts 0 warning ; captures : 10/11 (×3, languette pleine hauteur — rejetée), 13/14 (×3+20, languette pleine hauteur — rejetée), 15/16 (final : panel vide 206 px, languette d'origine ≈ 163 px recentrée).
- 2026-12-28 (environnement Gilles) : hypothèse « le panneau ne s'ouvre pas » = binaire **release périmé** lancé par Gilles (hover prouvé fonctionnel au pointeur injecté sur le build debug) → `cargo build --release -p bmad-ui` ; instance unique laissée tourner.
- Sémantique egui 0.31.1 vérifiée dans la source du crate par le reviewer quick (indépendant) : `Flags::HOVERED` est posé depuis `interact_widgets.hovered` indépendamment du `Sense` (donc `Sense::click()` conserve le hover de la languette) ; `clicked()` fiable sur la frame de relâchement ; `PointerGone` vide `latest_pos` (le pinning fantôme signalé par la revue est donc mitigé par egui).
- Vérification visuelle AGENTS.md (obligatoire) : build lancé, captures `_bmad-output/evidence-backlog-15-dock/` — 01 clic sur « ÉPICS · 0 » état vide → panneau ouvert « Aucun épic non terminé. » ; 02 souris dans le panneau (état vide) → reste ouvert ; 03 souris hors languette+panneau → refermé, languette MUTED ; 04 après clic, souris LOIN du dock → panneau RESTE ouvert (épingle `.open`, tab ACCENT) ; 05 clic dé-épinglage + sortie → refermé, tab MUTED.

## Review Triage Log

- 2026-12-28 (revue quick — 1 lente Bionic indépendante, session 76288d7e, diff `_bmad-output/.tmp-build/backlog-15-change.diff`) : **7 findings — 0 high, 0 medium, 5 low tracés, 2 faux**.
- `[false]` `[reject]` « `Sense::click()` casse le hover de la languette » : vérifié faux dans egui-0.31.1 (context.rs ~1290 : HOVERED indépendant du sense).
- `[false]` `[reject]` « régression du cas non vide par le déplacement de `dans_panel` » : vérifié faux (même rect, même état pointeur, logique finale inchangée).
- `[low]` `[trace]` Le clic seul ne « tient » qu'une frame hors présence souris — conforme au contrat v1 (fermeture à la sortie) ; le ticket précise déjà « clic = ouverture simple, pas de mode épinglé ». Aucun patch (arbitrage tracé au ticket, Notes).
- `[low]` `[trace]` `latest_pos()` figé pourrait bloquer le panneau ouvert + repaint en boucle après perte de focus sans événement de sortie — préexistant au diff (cas non vide) ; mitigé par `PointerGone` qui vide `latest_pos` (vérifié egui-0.31.1 input_state/mod.rs). Différé (frontmatter).
- `[low]` `[trace]` `request_repaint()` sous hover = boucle redraw immobilisée, idiome préexistant du cas non vide conservé tel quel par cohérence ; extension à l'état vide assumée (même idiom). Différé (frontmatter).
- `[low]` `[trace]` Gap mort 8 px languette↔panel → flicker au passage souris — préexistant, non aggravé par ce diff ; hors périmètre (contrat v1). Différé (frontmatter).
- Note process reviewer : la revue est statique ; la vérification visuelle obligatoire AGENTS.md a été faite AVANT acceptation (captures ci-dessus) — l'exigence est donc satisfaite, pas omise en silence.

## Verification

**Commands:**
- `cargo test --workspace` -- expected: verts, 0 warning. ✅ 472 verts / 0 échec / 0 warning.
- `cargo build --workspace` -- expected: SUCCESS. ✅

**Manual checks (if no CLI):**
- Revue visuelle AGENTS.md : clic + survol + maintien + fermeture en état vide + épingle sans souris + dé-épinglage — captures `_bmad-output/evidence-backlog-15-dock/` 01→05. ✅

## Auto Run Result

Status: built

- Résumé : le panneau épics du dashboard s'ouvre au survol (contrat v1, maintien dans le panneau état vide compris) et le clic **épingle** l'état `.open` du mockup Sally (ouvert sans survol ; clic suivant = dé-épingle ; clic carte = dé-épingle) ; zone hover/clic élargie invisible pour tolérer les frôlements du pointeur réel ; fermeture à la sortie conservée sans épingle. L'asymétrie d'état vide (panneau qui se refermait dès la sortie de la languette) est corrigée.
- Fichiers : `bmad-ui/src/dashboard.rs` (languette `Sense::click()` sur zone élargie invisible, `dock_epingle` (mockup `.open`), `dans_panel` unifié, branche vide alignée, docs champs).
- Revue quick (1 lente Bionic indépendante) : 7 findings — 0 high/0 medium, 2 faux rejetés avec preuve source egui, 5 low tracés/différés avec raison. Aucun patch nécessaire.
- Vérification : 472 tests verts 0 warning, build SUCCESS ; revue visuelle AGENTS.md captures 01→05 (`_bmad-output/evidence-backlog-15-dock/`).
- Risques résiduels : gap mort 8 px (flicker au passage, préexistant) ; boucle repaint sous hover (idiome préexistant) — tous deux différés au frontmatter.