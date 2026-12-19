---
title: 'Tout piloter au clavier sans toucher une souris — slice S2 (rail 64 px, primitive overlay + pile Esc, nav clavier)'
type: feature
ticket: 2
created: '2026-12-19'
status: built
baseline_revision: ce7a85539661d283cbc95a64240d58c6adecc8f2
route: full
route_source: auto
risk: medium
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context:
  - _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md   # rail/nav clavier au contrat P2, overlays intra-fenêtre actés (Gilles 2026-12-16)
  - _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md                              # comportements contractuels : tooltips jamais OS 150 ms, focus ring 2 px, rail icônes + tooltip nom+role
  - _bmad-output/prototypes/bmad-studio-native/mockups/dashboard-native.html              # comp `.rail`/`.ritem`/`[data-tip]` + markup rail (icônes, tooltips) — idiomes validés gate P1 ; Ctrl+B handler L648
  - _bmad-output/prototypes/bmad-studio/DESIGN.md                                         # tokens : accent/#5AA2FF, deep/glow (pastille active), softacc rgba(.13), muted/faint
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E03-REQ-04, E03-REQ-05, E03-REQ-06 / INV-2

**Problem:** Le cockpit P1/P2 est piloté uniquement à la souris : pas de rail d'activités, pas de
primitive overlay réutilisable (le panneau face-pop existant n'est qu'un cas isolé), aucun câblage
clavier — Ctrl+K/Ctrl+B/Esc sont dessinés en chips mais inertes. E04/E05 poseront leurs panneaux
sur cette mécanique ; aujourd'hui elle n'existe pas.

**Approach:** Livrer la mécanique de navigation dans le shell `bmad-ui` : rail d'activités 64 px à
icônes app-drawn avec tooltips custom ~150 ms, primitive overlay intra-fenêtre avec pile Esc (toute
couche se dessine au-dessus du catalogue permanent sans jamais le remplacer), et navigation clavier
complète (Ctrl+K/Ctrl+B câblés, Tab/cycles, focus ring 2 px accent visuel partout).

**Décisions (Gilles, 2026-12-19) :**
- **D1 — Ctrl+B reproduit l'idiome comp validé gate P1** : toggle « hidden-side » — le rail 64 px se replie/se déplie (comp grid `0px|1fr`, transition .3 s), état persistant en session. Aucune autre sémantique.
- **D2 — Les icônes du rail ouvrent des panneaux placeholders sur la primitive** : clic/Enter ouvre une couche flottante honnête « écran à venir » au-dessus du catalogue (wording comp par vue), refermable Esc ; les siblings E04/E05 remplaceront le contenu. Le dot Sessions et l'absence de moteur restent sans état inventé.

## Boundaries & Constraints

**Always:** INV-2 — jamais de faux vert : dot Sessions honnêtement « — » tant que le moteur n'existe pas (P3), aucun état inventé (pas de glow, pas de compteur fictif) ; fraîcheur/preuve fait foi. Catalogue P1 intact sous les couches — c'est le contrat de la primitive.

**Never:** Contenu des vues elles-mêmes : panneaux Sprint/Documents/Sessions/Réglages = siblings E04/E05 (ref 2.1/3.1 epic reglages) ; palette sur données réelles = P4, Ctrl+K reste placeholder de nav ici ; pas de tooltip OS/natif ni `title=` — idiomes P1 validés uniquement, sans nouvelle famille visuelle ; accesskit/focus ring système complet hors périmètre (le focus ring 2 px de ce contrat est visuel) ; ne pas toucher la plomberie bmad-watch / statut barre S1 au-delà du strict nécessaire.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| E03-REQ-04 | RAIL_HAPPY | App lancée, rail affiché ; survol ≥ 150 ms d'une icône | Rail 64 px : icônes dessinées par l'app (famille comp `.ritem` validée gate P1), tooltip custom à ~150 ms nommé+rôle (jamais OS) posé à droite de l'icône ; pastille active accent sous l'icône courante qui suit la sélection ; Réglages ancré en bas du rail | Pas d'erreur attendue sur chemin nominal |
| E03-REQ-04 / INV-2 | SESSIONS_DOT_HONNETE | Rail affiché, moteur Sessions inexistant (P3) | Le dot Sessions est statique et honnêtement « — » : aucune pastille live/glow ni compteur inventé ; le tooltip ne prétend aucun état | — |
| E03-REQ-05 | PILE_ESC_DEUX_COUCHES | Deux couches ouvertes empilées sur le catalogue ; Esc pressé 2× | Chaque Esc referme la couche du dessus de la pile uniquement ; à chaque étape les couches dessous ET le catalogue permanent restent visibles intacts dessous ; pile vide = cockpit nu | — |
| E03-REQ-05 | COUCHE_SUR_CATALOGUE | Une couche ouverte | La couche se dessine AU-DESSUS du cockpit permanent sans jamais remplacer la vue sous-jacente (catalogue rendu tel quel dessous) | — |
| E03-REQ-06 | NAV_100_CLAVIER | Tab/cycles, Ctrl+K, Ctrl+B sur build réel | Le focus ring 2 px accent suit chaque élément-focus de la navigation clavier ; Ctrl+K ouvre la couche placeholder palette ; Ctrl+B replie/déplie le rail (D1) — sans souris | Un shortcut pressé hors pile applicable ne casse rien (no-op silencieux pour Esc si pile vide — pas d'effet sur le catalogue) |
| E03-REQ-05 / D2 | ICONE_RAIL_OUVRE_PLACEHOLDER | Clic ou Enter sur une icône rail (hors Table ronde/Dock, hors Réglages fenêtre = sibling 3.1) | Une couche flottante placeholder au-dessus du catalogue intact : titre de la vue + « écran à venir », wording comp ; Esc (ou clic backdrop) referme ; si elle est déjà ouverte en pile, la nouvelle couche s'empile au-dessus | La Table ronde reste le cockpit permanent — l'icône courante ne fait que suivre la pastille active, jamais remplacer la vue dessous |

</frozen-after-approval>

## Code Map

- `bmad-ui/src/main.rs` L257–309 -- `BmaStudioApp` (état : catalog, tip, facepop…) ; à étendre pour rail/overlay-stack/nav.
- `bmad-ui/src/main.rs` L310–352 -- `update()` : ordre panneaux titlebar → statusbar → CentralPanel ; le rail s'insère comme `SidePanel::left(64)` entre titlebar etCentral (comp `.app` grid 64px|1fr) ; les couches se peignent en dernier sur screen_rect.
- `bmad-ui/src/main.rs` L358–633 -- `draw_catalog_surface` : reçoit des champs `&mut` déstructurés — refactoriser en passage d'un état partagé (rail/nav y branchent leur focus ring et la pile).
- `bmad-ui/src/main.rs` L239–247 + L593–627 + L671 -- idiome tooltip custom P1 : `TipState` (délai 150 ms, `TOOLTIP_DELAY_S`) + `draw_tooltip_custom` — RÉUTILISER tel quel pour les tooltips rail (comp rail le pose à droite avec offset 12 px).
- `bmad-ui/src/main.rs` L859–1064 -- `draw_facepop_overlay` : précédent direct de la primitive (couche sur screen_rect, backdrop, Esc referme) — généraliser en pile au lieu de dupliquer.
- `bmad-ui/src/main.rs` L723–768 + L1404 -- idiomes dessin : `pressed_scale`, `draw_window_icon` (traits stroke par chemins) — famille visuelle réutilisée pour les icônes rail SVG-equivalentes du comp.
- `_bmad-output/prototypes/bmad-studio-native/mockups/dashboard-native.html` L38–60 -- tokens comp rail : `.ritem` 42×42 radius 11, hover P2/texte, `.on` softacc+accent, pastille `::after` 14×3 gradient deep→glow bottom -5px ; `[data-tip]` popup P2/LINE/radius 8 à droite +12 px. L283–292 -- les 7 icônes + tooltips (Table ronde, Skills, Agents, Sprint, Sessions+rdot, Documents, Réglages). L648 -- Ctrl+B comp : toggle `hidden-side` (rail replié grid 0px, transition .3s).
- `bmad-watch/` -- NON TOUCHÉ par ce slice (S1 terminé) ; `draw_status_bar` inchangé sauf strict nécessaire.

## Tasks & Acceptance

**Execution:**
- [x] `bmad-ui/src/main.rs` (+ module(s) voisins si la taille l'exige) -- rail d'activités 64 px : SidePanel gauche plein (fond SOFT, bordure droite LINE), icônes app-drawn de la famille comp P1 avec hover/active états exacts du `.ritem`, pastille active accent qui suit la sélection, dot Sessions honnête « — », Réglages ancré en bas ; tooltips custom réutilisant TipState/draw_tooltip_custom (~150 ms, jamais OS).
- [x] `bmad-ui/src/main.rs` -- primitive overlay + pile Esc : généraliser le pattern face-pop en pile de couches dessinées au-dessus du catalogue intact ; Esc referme la couche du dessus, no-op si pile vide ; panneau placeholder D2 paramétré par vue (titre + « écran à venir »).
- [x] `bmad-ui/src/main.rs` -- nav clavier : Ctrl+K / Ctrl+B câblés (D1 = toggle rail hidden-side ; D2 = placeholders), Tab/cycles sur les éléments-focus avec focus ring 2 px accent dessiné autour de l'élément ; la couche overlay reçoit le focus à l'ouverture.
- [x] `bmad-ui/src/main.rs` -- tests unitaires des lignes pures de la matrice — DONE 2026-12-19 : portés dans `bmad-ui/src/rail.rs` (module dédié, voir Implementation Notes) — 7 tests verts (`pile_esc…`, `rail_structure_selon_comp`, `icone_rail_selection…`, `ordre_focus_et_cycles_complets`, `sessions_honnete_sans_moteur`, `facteur_glissement_bornes_exactes`, `ouvrir_palette_anti_doublon_et_focus`).
- [x] Vérification visuelle AGENTS.md sur build réel : rail nominal + pastille + dot Sessions honnête, placeholder D2 au-dessus du catalogue intact, pile deux couches + Esc×1/Esc×2 avec catalogue intact dessous, focus ring Tab, Ctrl+B repli D1 — 7 captures + README protocole dans `_bmad-output/evidence-e03-req04-rail-nav-clavier/`. **Contrainte d'environnement déclarée (règle AGENTS.md)** : l'injection synthétique pointeur/clavier n'atteint pas les apps de cette session Wayland (`press_key` portal `AccessDenied`, clics sans effet — vérifié bit à bit ; xdotool/ydotool absents) → captures « survol ≥ 150 ms » et frappes réelles impossibles ici ; états prouvés via timeline TEMPORAIRE `[DEMO-TEMP]` pilotant les MÊMES méthodes `NavState` que le gestionnaire clavier, scaffolding supprimé avant remise à niveau (diff vérifié sans trace). Détails complets dans le README des preuves.

**Acceptance Criteria:**
- E03-REQ-04: WHEN le rail s'affiche sur build réel et qu'une icône est survolée ≥ 150 ms, THEN un tooltip custom nommé+rôle apparaît à ~150 ms (jamais de tooltip OS), la pastille active accent suit la sélection sous l'icône courante, le dot Sessions reste honnêtement « — » sans glow ni compteur inventé, et Réglages est ancré en bas du rail.
- E03-REQ-05: WHEN deux couches sont ouvertes puis Esc est pressé deux fois, THEN la couche du dessus se referme d'abord puis celle dessous, le catalogue permanent restant visible et intact sous chaque étape — prouvé par captures avant/après (AGENTS.md) ; WHEN une couche est ouverte THEN elle ne remplace jamais la vue sous-jacente.
- E03-REQ-06: WHEN Tab/cycles ou Ctrl+K/Ctrl+B sont utilisés sur build réel, THEN le focus ring 2 px accent suit chaque élément-focus et les deux raccourcis produisent leur effet de nav sans souris — captures focus ring consignées (AGENTS.md).

## Implementation Notes

- 2026-12-19 — slice E03-REQ-04..06 implémenté. **Module dédié `bmad-ui/src/rail.rs`** (la taille l'exigeait : ~870 lignes dont tests ; la Code Map le prévoyait « + module(s) voisins si la taille l'exige »). Séparation tenue : sémantique PURE testable dans `NavState`/fonctions libres (pile Esc, cycles de focus, sélection, bornes du tween), rendu dans les fonctions `dessiner_*` uniquement. `main.rs` : champ `nav`, gestionnaire clavier global en tête d'`update()`, `SidePanel::left("rail")` entre titlebar et barre de statut (comp `.app` grid 64px|1fr, footer statusbar pleine largeur dessous), couches peintes après toute l'UI sur screen_rect, drag du thumb neutralisé si pile ouverte (extension du blocage face-pop F3 — contrat « catalogue intact »).
- Décisions d'implémentation consignées :
  - Anti-doublon Ctrl+K (palette déjà au sommet = no-op) ; par opposition l'ouverture depuis une icône rail s'empile TOUJOURS (littéral matrice gelée ICONE_RAIL_OUVRE_PLACEHOLDER « s'empile au-dessus »).
  - Réglages : la note Design Notes (« placeholder bientôt ») est REMPLACÉE par la matrice gelée, qui exclut explicitement Réglages du périmètre ouverture (sa fenêtre réelle = sibling epic-reglages-inference) — clic/Enter ne fait que suivre la sélection. Le bloc gelé gagne.
  - Ctrl+K refusé quand la couche face-pop E01 est ouverte : le backdrop plein écran bloque déjà le pointeur, le clavier suit la même règle (pas d'empilement sous un backdrop).
  - Pastille active : gradient deep→glow aplati au milieu de famille (#46AFEC), même arbitrage documenté que `draw_logo_mark` ; courbes du comp échantillonnées en polylines à l'échelle 19 px (famille tracé filaire préservée).
  - Focus cycle : rail + champ palette uniquement — les placeholders texte n'ont aucune action clavier attachée, pas de stop focus (Design Notes). Tab sans focus → premier stop ; Shift+Tab → dernier.
- **Contrainte d'environnement déclarée explicitement** (règle AGENTS.md) : dans la session Wayland de cette machine l'injection synthétique pointeur/clavier n'atteint pas les applications — `press_key` portal refuse (`AccessDenied: Invalid session`), clics MCP sans effet observable (captures bit-à-bit identiques sur cible connue), ni xdotool/ydotool/wtype installés. Preuve des états réalisée via scaffolding TEMPORAIRE `[DEMO-TEMP]` (variable d'env + fichier signal) appelant les MÊMES méthodes `NavState` que le gestionnaire clavier ; **supprimé avant remise à niveau** (diff vérifié sans trace `DEMO`/`dbg`). Le survol ≥ 150 ms en conditions réelles reste à re-valider sur un poste où l'injection d'entrée fonctionne — idiome tooltip = mécanisme P1 déjà prouvé, seul le délai contractuel est re-testé unitairement ici.
- Vérification visuelle AGENTS.md : 7 captures + README protocole dans `_bmad-output/evidence-e03-req04-rail-nav-clavier/` (rail nominal ; placeholder D2 au-dessus catalogue intact ; pile deux couches avec ring accent sur le champ ; Esc×1 → seule la dessus se referme, capture identique bit à bit à l'état « une couche » ; Esc×2 → catalogue nu intact ; focus ring Rail(1) ; Ctrl+B repli D1). Backdrop mesuré : luminance texte 233→111 (≈ voile .55).
- **2026-12-20 — re-vérification E03-REQ-05 EN DIRECT sur build réel** (demande Gilles « procède au E03-REQ-05 ») : la contrainte d'injection du 12/19 est partiellement levée — le clavier via portal MCP fonctionne désormais (« focused with exact window-focus verification »), seul le pointeur reste cassé (`click` → erreur interne MCP « Invalid URL », toutes formes). Matrice REQ-05 rejouée aux vraies frappes, captures + protocole dans `_bmad-output/evidence-e03-req05-recheck/README.md` : Tab×3→Return ouvre la couche Agents au-dessus du catalogue intact (ICONE_RAIL_OUVRE_PLACEHOLDER clavier + COUCHE_SUR_CATALOGUE) ; Ctrl+K empile la palette en cascade lisible (pile 2 couches) ; Esc×1 referme la seule palette ; Esc×2 restitue le catalogue nu intact ; Esc hors pile = no-op. Tests 12/12 re-passés, build sans warning. **Finding daté (environnement, non imputable au code)** : dans une première fenêtre d'essais, Tab→Tab→Enter sur un stop rail a fermé l'app proprement ×4 (`exit_group(0)`, strace ; winit 0.30.13 ne peut émettre cela que via `CloseRequested` du compositeur — source vérifiée L441-449 ; aucun chemin de sortie dans bmad-ui), puis la même mécanique a survécu et produit les captures — race du chemin portal/compositeur à re-surveiller sur un poste à injection fiable.
- **2026-12-20 — re-vérification E03-REQ-06 EN DIRECT** (demande Gilles « passe ensuite au E03-REQ-06 »), mêmes captures `r06-*` dans `_bmad-output/evidence-e03-req05-recheck/` : Tab → ring premier stop ; Shift+Tab → wrap arrière sur Réglages (cycles deux sens) ; Ctrl+B repli D1 avec catalogue recentré puis re-dépli restauré à l'identique, ring préservé sur sa cible ; Tab sur rail replié = no-op survécu sans état fantôme. CTRL-chaînes (Ctrl+K/Ctrl+B) et Shift+Tab atteignent fiablement l'app via le portal — aucune fermeture parasite observée sur cette passe.
- Tests : `cargo test -p bmad-ui --bin bmad-ui` **12/12 verts** (7 nav + 5 S1 inchangés) ; `bmad-watch` 5/5 ; clippy : zéro warning nouveau (les 6 existants = code P1 hors périmètre, localisation vérifiée).

## Plan Change Log

## Review Triage Log

Passe quick exécutée EN SESSION (2026-12-19) — ce harnais n'a pas de sous-agent relecteur indépendant (même limitation que les passes REQ-01/02/03 consignées sur le plan S1). Relecture à œil neuf du diff `/tmp/bmad-e03req04-change.diff` contre la matrice gelée, EXPERIENCE.md et le comp rail. Verdicts : 1 high patché.

| Finding | Verdict | Route | Evidence |
|---|---|---|---|
| Tooltip du rail invisible : `dessiner_astuce_rail` peignait avec le painter du `SidePanel`, rogné au rect du panneau — or la pose comp `[data-tip]` place le popup à droite de l'icône (x ≥ 65 hors de la colonne 64 px) → popup entièrement clippé, contrat E03-REQ-04 « tooltip custom ~150 ms » silencieusement rompu | high | patch (correction directe appliquée) | Source egui vérifiée : `egui-0.31/src/containers/panel.rs` L289/786/1121 — `set_clip_rect(panel_rect)` « If we overflow, don't do so visibly ». Corrigé par clone du painter + clip REMPLACÉ au screen_rect (mécanisme déjà démontré EN DIRECT sur ce build : backdrop des couches recouvre titlebar/rail/statut). Re-vérif impossible en conditions réelles ici (injection d'entrée refusée par la session — README preuves) ; pattern identique à celui dont le rendu est prouvé. Build + 12/12 tests re-passés après patch |

Vérifications sans finding : (a) exclusivité mutuelle face-pop/couches tenue par deux verrous croisés (Ctrl+K refusé sous backdrop face-pop ; backdrop des couches alloué APRÈS la chip → clics rail/chip bloqués, capture 03 prouve le backdrop plein viewport mesuré luminance 233→111) — pas de double-consumption d'Échappement possible ; (b) Échap pile vide = no-op testé, jamais d'effet catalogue ; drag du thumb neutralisé si pile ouverte (extension F3, contrat « catalogue intact ») ; (c) anti-doublon Ctrl+K vs empilement littéral des icônes rail (matrice gelée), focus libéré à la fermeture de la palette — tests dédiés ; (d) cycle de focus sans stop fantôme : placeholder texte = pas de stop, rail replié = stops recalculés sur la CIBLE (pas le tween) ; re-dépli réutilise le même chemin ; bornes exactes du glissement D1 testées + repaint armé tant que le tween tourne ; (e) ordre des panneaux conforme au comp (`footer` statusbar pleine largeur DESSOUS `.app`, rail entre titlebar et barre — capture 01), Réglages ancré en bas (test structure) ; (f) dot Sessions FAINT sans glow ni compteur, astuce sans chiffre inventé (INV-2, testé) ; pastille active suit la sélection clic ET Enter (captures 02/05).

Audit matrice (étape 3) : chaque ligne gelée couverte par au moins un test EXÉCUTÉ et vert — RAIL_HAPPY → `rail_structure_selon_comp` (+ délai 150 ms asserté ; rendu prouvé captures, contrainte survol déclarée README preuves), SESSIONS_DOT_HONNETE → `sessions_honnete_sans_moteur`, PILE_ESC_DEUX_COUCHES + COUCHE_SUR_CATALOGUE (pile) → `pile_esc_referme_le_dessus_seule_et_noop_a_vide` (+ captures 02→03→04→05 ; Esc×1 = capture bit-à-bit identique à l'état « une couche »), ICONE_RAIL_OUVRE_PLACEHOLDER → `icone_rail_selection_et_placeholder_selon_matrice`, NAV_100_CLAVIER (logique pure) → `ordre_focus_et_cycles_complets` + `ouvrir_palette_anti_doublon_et_focus` (+ captures 06/07 pour le ring et D1). Les lignes de rendu pur (couche au-dessus, tooltip visible) relèvent des captures AGENTS.md — le finding ci-dessus en est la preuve que cette passe a mordu.

## Design Notes

- Focus cycle : les éléments-focus sont les icônes rail + le contenu des couches ouvertes (la palette placeholder a son champ/recherche) ; les lignes du catalogue P1 n'ont aucune action clavier attachée → pas de stop focus, catalogue inchangé (contrat « intact sous les couches »).
- Sessions dot : rdot statique FAINT sans glow (comp = preuve live, qu'on n'a pas — INV-2) ; tooltip sans chiffre inventé.
- Placeholder D2 : une seule primitive de couche « vue à venir » paramétrée (titre de la vue + wording comp `data-tip`), jamais un panneau qui mime du contenu faux — l'honnêteté INV-2 s'applique au contenu comme aux états. Réglages ouvre sa fenêtre réelle en sibling 3.1 : ici sa couche reste le placeholder (« bientôt », wording comp).
- Pastille active : pilule 14×3 gradient `deep→glow` bottom -5px (`#3D7FE8→#6ED4F5`) sous l'icône `.on`, fond `softacc rgba(90,162,255,.13)`.

## Verification

**Commands:**
- `cargo test -p bmad-ui` -- expected: SUCCESS — suite S1 (5 tests statut/fraîcheur) inchangée + nouveaux tests pile/Esc, focus order, dot Sessions honnête.
- `cargo build --workspace` -- expected: SUCCESS, zéro warning nouveau dans les crates touchées.

**Manual checks:**
- `cargo run --manifest-path Cargo.toml` (règle visuelle AGENTS.md) : survol rail → tooltip custom ~150 ms ; Ctrl+K puis ouverture d'une couche → Esc×2 ferme du dessus vers le dessous avec catalogue intact ; Tab → focus ring 2 px accent suit ; Ctrl+B replie/déplie le rail (D1) — captures avant/après consignées.