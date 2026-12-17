---
title: 'Shell eframe frameless — slice E01-REQ-06 (face-pop signature en tween natif)'
type: feature
ticket: 1
created: '2026-12-16'
status: done
baseline_revision: f8dc65778b44b0547199fe747884aa1154a48636
route: oneshot
route_source: pinned
risk: high
review: quick
review_source: pinned
lenses_ran: ["quick"]
review_loop_iteration: 0
context:
  - _bmad-output/prototypes/bmad-studio/DESIGN.md
  - _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md
  - _bmad-output/prototypes/bmad-studio-native/handoff-winston-v2.md
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E01-REQ-01, E01-REQ-02, E01-REQ-03, E01-REQ-04, E01-REQ-05, E01-REQ-06, E01-REQ-07 (story 1.1 couvre les sept ; **ce run ne construit que E01-REQ-01** — les REQ 02..07 restent des slices ultérieurs du même plan)

**Problem:** BMAStudio n'a aucun shell applicatif : la story exige une fenêtre eframe unique dont le chrome est 100 % app-drawn (gate sensoriel P1, risque « craft idiomes sous-estimé »). Rien n'existe encore en Rust dans le dépôt.

**Approach:** Créer le projet Cargo minimal (`bma-studio/`) avec un shell eframe/wgpu qui ouvre **une seule fenêtre sans décoration OS** au lancement — premier slice de la story, posant la base sur laquelle les REQ 02..07 (titlebar dessinée, drag, scrollbars, tooltips, face-pop, état pressé) viendront se brancher.

</frozen-after-approval>

## Tasks & Acceptance

**Execution:**
- [x] `bma-studio/Cargo.toml` -- créer le projet binaire `bma-studio`, dépendance eframe (features wgpu), édition 2021+ -- premier artefact Rust du dépôt ; doit compiler offline après fetch initial
- [x] `bma-studio/src/main.rs` -- shell eframe minimal : viewport frameless (`Decorations::None`) au démarrage, titre « BMAStudio », contenu de placeholder sombre neutre (aucune logique métier — non-goal epic) -- E01-REQ-01

**Slice 2 — execution (E01-REQ-02, titlebar app-drawn) :**

- [x] `bma-studio/src/main.rs` -- titlebar app-drawn 40 px : fond `--soft`, bordure basse `--line`, mark pastille accent + halo à gauche, titre « BMAStudio » + sous-titre faint, boutons minimize/maximize/close 42×28 r7 à droite avec hover (`--p2` ; close `#5A2B2B`/`#FFD9D9`) et icônes filaires du comp -- chaque clic envoie sa ViewportCommand OS (Close / Maximized(!état) / Minimized) -- E01-REQ-02

**Slice 3 — execution (E01-REQ-03, zone drag centrale) :**

- [x] `bma-studio/src/main.rs` -- zone drag de la titlebar : interaction click sur l'aire du panneau tracée SOUS les widgets ; au pressage (`just_pressed`) envoyer `ViewportCommand::StartDrag` (délégué au compositeur/WM : `_NET_WM_MOVERESIZE` en X11, `xdg_toplevel._move` en Wayland) -- la fenêtre se déplace avec tout son contenu ; les boutons fenêtre gardent la priorité au pointeur -- E01-REQ-03

**Slice 4 — execution (E01-REQ-04, scrollbars overlay 8 px) :**

- [x] `bma-studio/src/main.rs` -- surface démo scrollable dans le CentralPanel (liste longue dépassant la vue, fond BG_DARK, aucune logique métier -- non-goal epic) + scrollbar **overlay dessinée par l'app** : fente 8 px collée au bord droit de la surface, rail transparent (rien n'est peint sous le thumb), thumb pilule token `--line` (#2A2F3B, rayon = largeur/2 « border-radius:99px » du comp) centré dans la fente avec l'inset 2 px de sa `border:2px solid var(--bg)` ; thumb draggable (drag vertical → offset inverse proportionnel), molette sur la surface qui scrolle, offset clampé [0, contenu−vue] -- E01-REQ-04
**Slice 5 — execution (E01-REQ-05, tooltip custom 150 ms) :**

- [x] `bma-studio/src/main.rs` -- déclencheurs de tooltip dans la surface démo : chaque ligne visible de la liste devient un rect d'interaction hover (`ui.interact` + `Id::new(("demo_row", i))`, `Sense::hover`) avec son texte-tip propre ; aucun widget `on_hover_text`/tooltip egui natif n'est utilisé (le popup est entièrement dessiné par l'app) -- E01-REQ-05
- [x] `bma-studio/src/main.rs` -- machine à états du délai (implémentée via `std::time::Instant` — `InputState` d'egui 0.31 n'expose aucune horloge, cf. Implementation Notes) : au survol d'un déclencheur, horodater l'entrée ; afficher le popup seulement après **150 ms** de survol continu (`hover_started_at` comparé à `ctx.input(|i| i.unix_time)` en secondes) ; cacher immédiatement si le pointeur quitte le rect du déclencheur ou change de déclencheur ; `request_repaint_after` armé pendant l'attente pour que le timer se déclenche même sans mouvement -- E01-REQ-05
- [x] `bma-studio/src/main.rs` -- popup dessiné par l'app (tokens du comp `[data-tip]:hover::before`) : panneau arrondi r8 sur fond `--p2`, bordure 1 px `--line`, texte `--text` ~11 pt, padding 5×11, une seule ligne (nowrap), positionné sous le déclencheur aligné à gauche avec un décalage +12 px comme le comp, clampé dans la fenêtre ; peint au-dessus de tout (painter après la surface et le thumb) -- E01-REQ-05
- [x] Passe visuelle post-built (règle AGENTS.md) exécutée — preuves `_bmad-output/program-bmastudio-cockpit/evidence-slice-req05/` ; détail sous Review Triage Log → passe visuelle. Le minutage fin avant/après 150 ms n'est pas isolable via les gestes portal (latence > délai) — dit explicitement ici, le « minutage à l'œil sur deux survols » reste au gate sensoriel de Gilles

**Slice 6 — execution (E01-REQ-06, face-pop signature en tween natif) :**

- [x] `bma-studio/src/main.rs` -- déclencheur dans la surface démo : chip app-drawn « Déclencher le face-pop » (position fixe sous la titlebar, tokens comp) ; aucun widget/animation egui native (pas d'`animate_...`) — le tween est porté par l'état de l'app et échantillonné à chaque frame en immediate-mode -- E01-REQ-06
- [x] `bma-studio/src/main.rs` -- sampler `cubic-bezier(.22,1.45,.36,1)` numérique (bisection sur la composante X) + track de keyframes dwPop échantillonnée SEGMENT PAR SEGMENT avec cette courbe (sémantique CSS d'`animation-timing-function`) : scale [(0 %, .6), (52 %, 1.075), (72 %, .982), (88 %, 1.012), (100 %, 1)], offset de translation en % de la taille du panneau, opacity [(0 %, 0), (30 %, 1)] puis tenu à 1 — durée totale .58 s mesurée en `std::time::Instant`, repaint armé pendant toute l'animation -- E01-REQ-06
- [x] `bma-studio/src/main.rs` -- panneau face-pop peint par l'app (tokens comp : fond `--panel` #1A1E26, bordure 1 px `--line`, radius **20** = rounded.xl « chose qui vient vers toi », backdrop rgba(8,10,14,.55) plein écran y compris sur la zone titlebar, z-order au-dessus de tout) ; rotateY approximé par compression horizontale cos(angle) (egui est 2D, pas de perspective — écart acté pour le gate sensoriel) -- E01-REQ-06
- [x] `bma-studio/src/main.rs` -- fermeture : Échap ou clic hors panneau rejoue la sortie du comp v1 en .2 s vers la pose cachée (scale .64, rotateY −14°, opacity 0) — courbe « ease-out » CSS standard par arbitrage DESIGN.md (« closes in 200ms ease-out reverse, no elastic exit », finding F2 revue quick) ; pas d'API egui native pour autant -- E01-REQ-06
- [x] Passe visuelle post-built (règle AGENTS.md) exécutée — preuves `_bmad-output/program-bmastudio-cockpit/evidence-slice-req06/` ; détail sous Review Triage Log → passe visuelle. Un écart visuel réel y a été attrapé et corrigé avant revue (backdrop rogné sous la titlebar, clip intersect) — V1 ci-dessous.

**Slice 7 — execution (E01-REQ-07, état pressé des contrôles dessinés) :**

- [x] `bma-studio/src/main.rs` -- machine à états du pressed-state commune aux contrôles cliquables : scale échantillonné par l'app vers .98 en ~60 ms à la pression (front montant `is_pointer_button_down_on()` entre frames), retour vers 1 au relâchement ; tween interruptible (re-pressage en cours de retour repris depuis la pose courante) ; repaint armé tant que le tween tourne -- E01-REQ-07
- [x] `bma-studio/src/main.rs` -- état pressé appliqué aux trois boutons fenêtre dessinés : fond hover et icône tracés vers .98 du centre du bouton pendant le maintien (géométrie pure, pas de rasterisation animée) -- E01-REQ-07
- [x] `bma-studio/src/main.rs` -- état pressé appliqué au chip face-pop : pilule + bordure tracées géométriquement à .98 et galley du texte transformé sommet par sommet (mesh UV normalisés, jamais re-layout — leçon V2b slice 6) ; chemin `painter.galley` de repos inchangé pour garantir le hash de repos -- E01-REQ-07
- [x] Passe visuelle post-built (règle AGENTS.md) exécutée avec ralentisseur temporaire du tween (précédent BMA_FP_TIME_SCALE slice 6, retiré avant commit) — preuves `_bmad-output/program-bmastudio-cockpit/evidence-slice-req07/` ; hash de repos comparé à celui des slices REQ-04..06

**Acceptance Criteria:**
- E01-REQ-01: WHEN le build est lancé, THEN une unique fenêtre eframe s'ouvre sans décoration du gestionnaire de fenêtres (aucun titlebar/bord OS visible ; chrome à venir par l'app dans les slices suivants).
- E01-REQ-02: WHEN l'on clique sur minimize / maximize / close de la titlebar dessinée, THEN chaque bouton accomplit son action OS attendue (réduire, basculer maximiser/restaurer, fermer).
- E01-REQ-03: WHEN le pointeur glisse dans la zone centrale de la titlebar, THEN l'app déplace la fenêtre avec tout son contenu (sans flicker ; boutons fenêtre toujours cliquables par-dessus).
- E01-REQ-04: WHEN une surface scrollable du démo déborde, THEN l'app dessine sa scrollbar overlay 8 px sur rail transparent (thumb pilule `--line`, draggable) et ne délègue jamais au système.
- E01-REQ-05: WHEN le pointeur survole un déclencheur du démo, THEN l'app affiche son propre popup dessiné après ~150 ms ; aucun tooltip OS natif n'est autorisé.
- E01-REQ-06: WHEN le chip de déclenchement est cliqué sur la surface démo, THEN le panneau face-pop joue la courbe .58 s avec overshoot scale 1.075 (~52 %) puis settle (.982 @72 % / 1.012 @88 %) en tween immediate-mode fluide, sans saccade visible ; fermeture 200 ms reverse (pas de sortie élastique).
- E01-REQ-07: WHEN un contrôle cliquable dessiné par l'app (bouton fenêtre ou chip) est maintenu pressé, THEN son rendu se contracte à scale .98 du centre en ~60 ms et revient au relâchement ; aucun widget natif ne fournit l'état.

## Implementation Notes

- Slice 7 (REQ-07), 2026-12-17 :
  - Contrat retenu : EXPERIENCE.md « États cliquables » (tout élément cliquable — scale .98, ~60 ms) ; la clause EARS figée du ticket porte la même valeur. Le `.btn-primary:active{scale(.97)}` sans transition du mockup v2 est cédé en conflit surface (précédent : EXPERIENCE gagne). La courbe n'est fixée ni par le contrat ni par le comp → arbitrage acté `ease` CSS standard cubic-bezier(.25,.1,.25,1), retour au relâchement sur la même durée (symétrie ; EXPERIENCE ne fixe pas la fermeture).
  - Périmètre : les contrôles CLICABLES de la démo — 3 boutons fenêtre + chip face-pop. Les lignes démo sont hover-seules (`Sense::hover()`, déclencheurs tooltip) et le thumb drag-seul : aucun contrat comp/EXPERIENCE ne leur donne d'état pressé ; hors périmètre, dit ici pour ne pas être omis en silence.
  - Implémentation : tween immediate-mode unique `pressed_scale()` (état porté par la `Data` egui, front montant/descendant entre frames via `is_pointer_button_down_on()`, re-pressage pendant un retour repris depuis la pose courante — interruption comme un `transition` CSS ; repaint armé tant que le tween tourne). Au terme du tween la valeur est EXACTEMENT .98 ou 1.0 → au repos s==1.0 et tous les chemins de peinture retombent sur les expressions d'avant ce slice : hash de repos garanti inchangé par construction.
  - Boutons fenêtre : contraction géométrique pure (fond hover recentré à size×s, icône passée à icon_scale×s — offsets ET trait comme un `transform` CSS). Pas de rasterisation animée.
  - Chip : pilule/bordure contractées du centre ; texte via `add_galley_mapped()` — galley pré-rastérisé transformé sommet par sommet avec UV normalisés par la taille d'atlas (leçon V2b slice 6 appliquée d'emblée ; le helper reprend le pattern de `bake_block` du face-pop sans toucher à ce code déjà validé).
  - Le rect de hit reste pleine taille pendant l'animation (un `transform` CSS ne change pas la layout non plus) — aucun impact sur les clics, vérifié fonctionnellement.
  - Vérification plan exécutée : `cargo build --manifest-path bma-studio/Cargo.toml` SUCCESS sans warning — DEUX builds : pré-revue puis post-retrait du ralentisseur temporaire (`BMA_PRESSED_SLOWMO`/`BMA_PRESSED_FREEZE`, grep de confirmation = 0 résidu dans l'arbre commité). Findings F1/F2 revue quick : voir Review Triage Log → slice 7.
  - Artefact capture `evidence-slice-req07/02-tooltip-pointer-residu-explique.png` (finding F2, consigné ici) : le geste portal laissait le pointeur posé sur une ligne démo sous le chip ; après 150 ms de survol le tooltip REQ-05 s'affiche — comportement CONTRACTUEL de ce slice antérieur, pas une régression : l'app ne rend que ce contrat. Le hash de repos propre (pointeur écarté) redevient identique au baseline (`6d6e5240`, `03`).

- Suite slice 6 — saccade du texte constatée par Gilles sur build réel (2026-12-17, post-livraison) :
  - Cause racine : le contenu de la carte re-layoutait ses galleys chaque frame avec une taille de police × scale animé ; le rasteriseur changeant de grille à chaque pas, les glyphes morphosaient visiblement pendant le tween.
  - Correctif : contenu rasterisé UNE FOIS par taille constante (meshs `row.visuals.mesh` pré-tessellés d'egui), puis transformés sommet par sommet avec la boîte du panneau (projection repos→courant + teinte alpha gamma) — exactement ce que fait le compositeur navigateur sur une couche texte ; UV constantes, aucune re-rastérisation.
  - Preuve multi-phases : captures portal impossible à vitesse normale (latence > .58 s), donc diagnostic temporaire `BMA_FP_TIME_SCALE` (retiré avant commit) ×40 → panneaux mesurés 1.007 → **1.100** → 1.087 → 1.076 → 1.004 (passage par le pic d'overshoot rendu ~1.1064 puis settle ✓) ; `evidence-slice-req06/anim/montage-phases.png` + `facepop-phases.gif`. Limites de méthode dites : pas d'enregistrement vidéo réel possible dans la session (raccourci shell GNOME inatteignable par injection portal ; ffmpeg système absent — un binaire via uv sert à assembler le GIF) ; la sensation à vitesse réelle reste au test direct de Gilles / gate sensoriel.
  - Vérification plan exécutée : `cargo build --manifest-path bma-studio/Cargo.toml` SUCCESS sans warning ; rendu au repos inchangé (hashs de repos précédents toujours valables).
  - V2b — régression attrapée par Gilles immédiatement après le correctif mesh (texte ABSENT du panneau mais animation bonne) : les UV des meshs de lignes d'egui sont en TEXELS non normalisés (« divide by the texture size », doc `RowVisuals` ; c'est le tessellateur qui normalise pour Shape::Text). Un `Shape::Mesh` direct échantillonnait hors de l'atlas → glyphes invisibles, géométrie intacte — ce signalement croisé confirme au passage que la saccade initiale venait bien du TEXTE re-rastérisé (l'état « sans texte » animait correctement). Correctif : UV normalisés par `fonts().font_image_size()` dans le bake. Vérifié par stats pixel contre la capture de contenu connue BON avant maillage (`07-...`) : titre même span x 440..624 (836 vs 707 px), lignes FAINT équivalentes (1469 vs 1441 px) — preuve `evidence-slice-req06/11`→renommée, `13`, `14`. Leçon consignée : ne jamais livrer un chemin de rendu custom sans vérification visuelle au repos OBLIGATOIRE sur ce build précis (le « build SUCCESS » ne prouvait rien ici).

- Validation sensorielle partielle (2026-12-17) : Gilles, sur build réel à vitesse normale après correctifs `e7f8935`+`fa7a3d6`, verdict « L'animation est parfaite » sur le face-pop — la courbe .58 s / overshoot / settle en tween immediate-mode passe son épreuve des yeux ; la saccade initiale était bien due au texte re-rastérisé.
- **GATE sensoriel P1 formel : PASSÉ — oui** (2026-12-17). Décision explicite de Gilles, en chat Amélia : « Pour moi la story 1.1 est ok je pense qu'on peut la fermer ». Démo complète des quatre idiomes + REQ-07 acceptée ; les résidus sensoriels reportés aux slices (pacing fin, ressenti .98/60 ms, minutage tooltip) sont avalisés par cette décision sans réserve consignée. Story fermée `done` sur cette validation ; ticket 2.1 (`epic-premier-skill-disque`) débloqué de son gate.

- Slice 6 (REQ-06), 2026-12-17 :
  - Track d'animation tranchée par Gilles et consignée au memlog de l'epic : option A = track dwPop complète des tokens motion face-pop-open de DESIGN.md + keyframes du prototype v1 (historique git) ; le mockup v2 simplifié n'est pas le contrat. Curves vérifiées par réplication Python exacte du sampler : keys nominales exactes (pic 1.075 @ u=.52, .982 @ .72, 1.012 @ .88, repos strict à u=1) ; le pic RENDU atteint 1.1064 vers t≈136 ms — fidèle au navigateur : l'easing `.22,1.45,.36,1` est appliqué intervalle par intervalle et son dépassement au-delà de 1 s'ajoute aux valeurs des keys. À valider sensoriellement au gate.
  - Piège API egui 0.31 (attrapé par la passe visuelle avant revue, V1) : `Painter::with_clip_rect` INTERSECTE le clip du painter parent (`painter.rs:71`) — impossible d'étendre un paint au-delà de l'aire du panneau central ; pour peindre plein viewport il faut cloner et `set_clip_rect`. Le backdrop ne couvrait donc pas la titlebar ; corrigé, re-vérifié au pixel (#14171D → #0D0F15 = mélange rgba(8,10,14,.55) exact).
  - Fuite de drag sous overlay (revue quick F3) vérifiée dans `hit_test.rs` : `hits.drag` est résolu sans égard aux widgets click-sense au-dessus — clic et molette étaient neutralisés par le backdrop mais pas le thumb ; gardé par `facepop.opened_at`, re-vérifié sur build réel (drag 250 px sous voile → hash repos identique).
  - Fermeture : courbe « ease-out » CSS standard cubic-bezier(0,0,.58,1) — arbitrage DESIGN.md (« close in 200ms ease-out reverse ») sur le `transition:.2s ease` du mockup v1 supprimé ; l'AC ne fixe pas la courbe exacte, seule la non-élasticité. Pose cachée = base CSS `.agent-drawer` (scale .64, rotateY −14°, opacity 0).
  - rotateY approché par compression horizontale cos(angle) (egui est 2D, pas de perspective 1100px comme le comp) ; ombre box-shadow et backdrop-filter blur omis même arbitrage que halo REQ-02 / ombre tooltip REQ-05 — tout ça au gate sensoriel.
  - Chip déclencheur en haut à droite : les lignes situées dessous perdent survol/tooltip dans sa zone (priorité pointeur) ; acceptable sur démo, acté au code.
  - Latence des allers-retours portal > durée du tween (.58 s) : aucune capture « milieu d'animation » fiable n'est possible via les gestes MCP — même limite que slice REQ-05, dite explicitement. La courbe est prouvée numériquement (réplication du sampler), la géométrie de repos au pixel (panneau 460×208 centré, bords LINE à x 410/870 et y 296/504, tokens exacts) ; le « sans saccade visible » et la mesure de pacing restent au gate sensoriel de Gilles.
  - Vérification plan exécutée : `cargo build --manifest-path bma-studio/Cargo.toml` SUCCESS sans warning (deux builds : pré-revue puis post-patches triage).

- Slice 5 (REQ-05), 2026-12-17 :
  - API egui 0.31 relevées au fil du build : `egui::Rect` n'a ni `is_empty()` en ce sens — `is_positive()` (emath 0.31.1 `rect.rs:487`) teste min<max ; `InputState` (dans `ctx.input(|i| ...)`) **n'expose pas** d'horloge de frame (`unix_time` absent) → délai mesuré en `std::time::Instant` porté par l'état du tooltip, ce qui est aussi plus fidèle au ressenti (temps mural vs horloge de frame). `Context::request_repaint_after(Duration)` existe et permet le déclenchement du timer pointeur immobile ; `Painter::galley(pos, galley, color)` dessine un galley pré-mesuré (`ctx.fonts(|f| f.layout_no_wrap(...))`) — largeur exacte du texte pour dimensionner le popup sans approximation de glyphes.
  - Déclencheurs : chaque ligne visible reçoit `ui.interact(trigger, Id::new(("demo_row", i)), Sense::hover())`, rect intersecté avec la surface et amputé de la fente scrollbar (8 px) pour que survol/drag du thumb ne lève pas de popup par-dessus le geste. Peinture (clipped painter) et interaction restent découplées comme au slice 4.
  - Machine à états : une seule entrée hover possible par frame (lignes disjointes) ; entrée → horodatage, sortie/changement → masquage immédiat (seul le délai d'AFFICHAGE est contractuel — EXPERIENCE.md ne fixe pas de délai de fermeture), affichage ≥ 150 ms. `request_repaint_after(reste + 8 ms)` armé uniquement pendant l'attente.
  - Popup : tokens exacts du comp `[data-tip]:hover::before` (`dashboard-native.html`) — fond `--p2`, bordure 1 px `--line` (StrokeKind::Middle), texte ~11 pt `--text` une ligne, padding 5×11, radius 8. Position sous le déclencheur aligné à gauche +12 px (le comp rail le pose à droite ; lignes pleine largeur ici → pas de place à droite), retourné au-dessus si la place manque en bas, clampé dans la surface. Ombre `0 14px 30px rgba(0,0,0,.4)` du comp omise (egui sans flou — même arbitrage que le halo du mark REQ-02) ; à revalider au gate sensoriel.
  - Aucun widget egui natif de tooltip (`on_hover_text`) utilisé : rendu entièrement app-drawn, conforme « aucun tooltip OS natif » (test négatif visuel en passe post-built).
  - Vérification plan exécutée : `cargo build --manifest-path bma-studio/Cargo.toml` SUCCESS sans warning.

- Slice 4 (REQ-04), 2026-12-17 :
  - Scrollbars egui 0.31 écartées comme solution directe : `ScrollStyle` ne pilote que largeurs/opacités — le thumb est peint en `rect_filled` avec le `corner_radius` GLOBAL des visuals (jamais pilule) sur un fond `extreme_bg_color` opaque (rail jamais transparent). Écart non rattrapable par style → chrome app-drawn à la main, cohérent avec le pattern du slice (titlebar/drag dessinés).
  - API relevées : `Painter::with_clip_rect(rect)` pour rogner au contenu (pas `clip_rect()` en setter) ; `Painter::text(pos, anchor, texte, FontId, color)` — le font précède la couleur dans 0.31 ; tailles de police en points logiques SANS multiplier par pixels_per_point (contrairement à la géométrie tracée) ; `ui.available_rect_before_wrap()` renvoie l'aire ENCORE avec les marges internes (vérifié sur captures : surface = viewport entier sous la titlebar).
  - Signe molette vérifié sur build réel : `offset -= raw_scroll_delta.y` scrolle vers l'avant au clic bas ✓ ; drag thumb : delta écran × ratio overflow/travel, clamp [0, contenu−vue] aux deux extrémités ✓ (dernière entrée 48/48 atteinte et arrêtée net).
  - Approx actée : le comp CSS donne au thumb une bordure opaque `--bg` de 2 px ; ici les 2 px d'inset sont transparents par-dessus le contenu (fidélité « overlay » — rien ne peint sous le rail, conformément à la table de vérification story).
  - Vérification plan exécutée : `cargo build --manifest-path bma-studio/Cargo.toml` SUCCESS sans warning. Passe visuelle post-built (règle AGENTS.md) sur GNOME/Wayland via computer-use-linux, preuves `_bmad-output/program-bmastudio-cockpit/evidence-slice-req04/`.
  - Piège méthodologique consigné : le tool MCP `drag` prend des pixels BRUTS d'écran (pas de cible fenêtre) — un drag « fenêtre-local » vise donc un autre point à l'écran ; les captures recadrées doivent être reconverties avant tout geste. Les gestes de vérification ci-dessus ont été rejoués dans le bon espace.
  - Reste pour le gate sensoriel (story, pas ce slice) : mesure du pacing sous stress scroll combiné tween+liste longue, et validation subjective Gilles sur build réel.

- Slice 3 (REQ-03), 2026-12-17 :
  - `ViewportCommand::StartDrag` existe en egui 0.31 et est implémenté par winit 0.30 sur les deux cibles P1 : X11 via `_NET_WM_MOVERESIZE` (`drag_initiate`) et Wayland via `xdg_toplevel._move` avec le serial du dernier pressage — aucun fallback à écrire côté app, contrairement au caveat frameless de REQ-01. Le drag est porté par le WM/compositeur : fenêtre déplacée avec tout son contenu sans boucle de mouvement dans l'app.
  - API egui relevées : pas de `Response::just_pressed()` en 0.31 (c'est du `PointerState`) ; front montant détecté via `is_pointer_button_down_on()` + booléen temp entre frames (`Data`), ce qui respecte aussi la priorité des widgets — sur un bouton fenêtre (alloué après, même couche) c'est lui qui capture le pointeur, donc pas de StartDrag parasite.
  - Zone : toute l'aire du panneau titlebar MOINS les boutons (mark + titre inclus dans la drag zone ; le comp HTML n'a pas d'app-region explicite — contracte EARS « zone centrale », superset sans effet sur les contrôles).
  - Vérification plan exécutée : `cargo build --manifest-path bma-studio/Cargo.toml` SUCCESS sans warning. Drag réel joué en revue visuelle (détails sous Review Triage Log → passe visuelle post-built).
  - Triage review quick (slice 3) : F1/F3/F5 patchés en un second build — filtrage du pressage au bouton PRIMAIRE dans le front montant (`Event::PointerButton{pressed:true,button:Primary}` scanné ce frame ; egui ne filtre pas le bouton et winit X11 enverrait MOVERESIZE « Button 1 » pour un droit), rect de drag pleine largeur via `ctx.available_rect()` (même source que la bordure) au lieu de `min_rect()` amputé des marges 16/8, doc header mis à jour. F2 différé dans deferred-work.md (garde has_focus d'egui-winit sur premier clic fenêtre non focalisée — X11 uniquement en pratique ; cible Wayland vérifiée). Re-vérification visuelle post-patch : centres +300/+100 exact, bande de bord gauche 703→953 draggable (zone morte F3 comblée), boutons toujours prioritaires (maximize/restaurer OK).

Agent-owned. Oneshot : ce run borne E01-REQ-01 seul (demande explicite de Gilles) — la story 1.1 n'est pas terminée après ce slice ; le plan reste ouvert pour REQ 02..07 et le gate sensoriel hitl.
- `eframe` avec `default-features = false` exige les features plateforme `x11`/`wayland` : sans elles, winit ne compile pas sous Linux (surprise rencontrée au premier build).
- Backend rendu explicitement `Renderer::Wgpu` comme demandé par l'epic ; titre de fenêtre « BMAStudio ».
- Fichiers créés : `bma-studio/Cargo.toml`, `bma-studio/src/main.rs`, `bma-studio/.gitignore` (target/), `bma-studio/Cargo.lock` (versionné, projet binaire).
- Vérification plan exécutée : `cargo build` SUCCESS. Le check manuel (fenêtre frameless) n'est pas automatisable ici ; à jouer par Gilles au lancement du démo.
- Risque résiduel pour le gate E01-REQ-01 : sur Linux, la disparition des décorations dépend du compositeur (`_MOTIF_WM_HINTS` sous X11, `xdg_toplevel.set_decorations` sous Wayland) ; aucun fallback côté code — un échec visuel serait environnemental.
- Slice 2 (REQ-02), 2026-12-16 :
  - API egui 0.31 relevées au fil du build : `TopBottomPanel::exact_height` + `show_separator_line(false)` (bordure tracée à la main en token LINE) ; état maximisé lu via `ctx.input(|i| i.viewport().maximized)` ; `ViewportCommand::Close` est une variante sans parenthèses ; `egui::Margin` est en i8.
  - Gradient du mark deep→glow approximé par un aplati médian #4FA0F0 + halo accent ~18 % (le comp CSS fait un linear-gradient + box-shadow) ; le gradient exact reste aux vues P2 — pas de perte pour la titlebar fonctionnelle, à revalider au gate sensoriel.
  - Hover des boutons fenêtre inclus (contrat `.wbtn` du comp : `--p2`, close `#5A2B2B`/`#FFD9D9`) ; l'état pressé scale .98 (E01-REQ-07) et le drag central (E01-REQ-03) restent aux slices suivants.
  - Arbre git sale hors périmètre au démarrage de ce slice (suppressions/docs non suivies dans `_bmad-output/prototypes/bmad-studio{,-native}`) : touché par personne, commit du slice borné à `bma-studio/src/main.rs`.
  - Vérification plan exécutée : `cargo build --manifest-path bma-studio/Cargo.toml` SUCCESS sans warning. Check manuel (trois actions OS au clic + captures des trois états) réservé au démo réel de Gilles.
  - Triage review quick (slice 2) : cinq correctifs balaillés en un patch — bordure basse tracée depuis l'aire du viewport (pleine largeur, plus amputée des marges internes), icônes à l'échelle rendue 11/12 + gap 2 px entre boutons (`.wctl`), halo du mark reconstruit sur le token --accent (#5AA2FF, alpha ~30 % — approximation d'un box-shadow flouté, actée au code), branche morte d'icône aplaties, newline final de `main.rs` rétabli. Re-build SUCCESS sans warning.
  - Note future extension macOS : egui-winit ne renseigne pas `ViewportInfo::maximized` hors init sur macOS (deadlock winit, issue #3494) — le basculement maximiser/restaurer supposerait alors un fallback côté app ; hors périmètre P1 (cibles X11/Wayland).

## Plan Change Log

Append-only; vide jusqu'au premier loopback de review.

- 2026-12-16 — slice REQ-02 : `baseline_revision` repositionné sur bbfe0a5 (merge du slice REQ-01 déjà trié) pour borner le diff de cette passe à la titlebar ; tasks/AC étendues au slice 2 ci-dessus. Le bloc frozen n'a pas été touché.
- 2026-12-17 — slice REQ-03 : `baseline_revision` repositionné sur 27997ad (merge des slices REQ-01/REQ-02 triés) pour borner le diff de cette passe à la zone drag ; tasks/AC étendues au slice 3 ci-dessus. Le bloc frozen n'a pas été touché.
- 2026-12-17 — slice REQ-04 : `baseline_revision` repositionné sur 1085a57 (HEAD après tri des slices REQ-01/02/03, docs F2 incluse) pour borner le diff de cette passe aux scrollbars overlay ; tasks/AC étendues au slice 4 ci-dessus. Le bloc frozen n'a pas été touché.
- 2026-12-17 — slice REQ-05 : `baseline_revision` repositionné sur 2829e3d (HEAD après commit du slice REQ-04 trié, correctifs F1/F2 inclus) pour borner le diff de cette passe aux tooltips custom ; tasks/AC étendues au slice 5 ci-dessus. Le bloc frozen n'a pas été touché.
- 2026-12-17 — slice REQ-06 : `baseline_revision` repositionné sur 88cecd9 (HEAD après commit du slice REQ-05 trié, correctif F1 inclus) pour borner le diff de cette passe au face-pop ; tasks/AC étendues au slice 6 ci-dessus. Source de la track d'animation tranchée par Gilles et consignée dans `.memlog.md` de l'epic : option A = track complète dwPop (.58 s, pic 1.075 @52 %, settle .982@72 %/1.012@88 %) conforme à la clause figée EARS et aux tokens motion de DESIGN.md ; le mockup v2 simplifié n'est pas le contrat. Le bloc frozen n'a pas été touché.
- 2026-12-17 — slice REQ-07 : `baseline_revision` repositionné sur f8dc657 (HEAD après validation sensorielle partielle du face-pop par Gilles) pour borner le diff de cette passe à l'état pressé ; tasks/AC étendues au slice 7 ci-dessus. Contrat retenu : EXPERIENCE.md « États cliquables » (scale .98, ~60 ms — gagne en conflit surface sur le `.active{scale(.97)}` sans transition du mockup v2). Périmètre : les contrôles CLICABLES de la démo (3 boutons fenêtre + chip face-pop) ; les lignes démo sont hover-seules et le thumb est drag-seul — pas des contrôles cliquables au sens du contrat. Le bloc frozen n'a pas été touché.

## Review Triage Log

### Slice 7 — E01-REQ-07 : passe « quick » (lens unique, sous-agent session aadb5b64 du projet BMAD-UX ; modèle Qwen4 35B A3B)

- **F1 registre de vérification manquant pour le slice 7** — `low`, vrai à l'instant T : aucune ligne « Vérification plan exécutée » dans les notes du slice, alors que la discipline du repo la porte depuis REQ-02 (retraits de diagnostic inclus). Résolu par ce patch : builds pré-revue et post-retrait du ralentisseur loggués ci-dessus (SUCCESS sans warning ×2 ; hash de repos final recontrôlé `6d6e5240`).
- **F2 artefact visuel consigné uniquement par nom de fichier** — `low`, vrai : l'écart (« tooltip résiduel ») n'était pas retranscrit en note datée comme le veut AGENTS.md étape 4. Diagnostic écrit dans les notes du slice : latence/synthèse pointeur MCP, comportement REQ-05 contractuel sous le geste, aucune régression de rendu (hash `6d6e5240` identique au baseline dès que le pointeur est écarté).

Verdicts : 0 high / 0 medium / 2 low patchés (consignation plan, aucun changement de code) / 0 différé. Rien dans deferred-work.md pour ce slice ; relecteur a par ailleurs confirmé sans finding la machine d'état partagée, l'exactitude des extrémités du tween (repos bit-identique au baseline — invariance hash par construction), le portage fidèle du pattern `bake_block`/UV normalisés et l'unicité des ids. Ligne EXPERIENCE « focus ring accent discret » : hors périmètre P1 acté dès la note de décision 2026-12-16 (exit P2) — pas une omission silencieuse.

#### Passe visuelle post-built (2026-12-17, règle AGENTS.md « revue visuelle obligatoire »)

Build réel lancé sur GNOME/Wayland via computer-use-linux ; preuves `_bmad-output/program-bmastudio-cockpit/evidence-slice-req07/` (`00`→`05`) :

- Repos bit-pour-bit identique au repos final des slices REQ-04..06 (md5 `6d6e5240e1b6001a88707cf8e1eba441`, diff nul sur les trois captures de comparaison) — zéro régression visuelle (`00`).
- Pose pressée gelée capturée via ralentisseur temporaire du tween ×30 + gel du relâchement (hook diagnostic retiré avant commit, grep 0 résidu) : pilule mesurée **142 → 139 px** (= .98 × 142) contractée symétriquement autour du centre ; texte « Déclencher le face-pop » rendu INTACT via le chemin meshs transformés (leçon V2b appliquée d'emblée, pas de mode échec glyphes invisibles) — `01` + crops ×2 comparatifs.
- Fonctionnel à vitesse normale sur l'arbre commité : minimize → fenêtre `hidden:true`, réactivation ✓ ; maximiser/restaurer par bounds (353,216 1280×800 ↔ aire de travail 67,32 1853×1168) ✓ — le tween pressé n'avale aucun clic ; chip → face-pop ouvre (`04`), Échap → retour AU HASH DE REPOS exact (`05`) ✓.
- Limite dite explicitement (clause AGENTS.md, même famille que slices REQ-05/06) : MCP sans primitif maintien pressé et gestes portal atomiques — la contraction des boutons fenêtre (~0.84 px à p=1 sur fond/icône) n'est pas isolable en capture fiable ; elle partage exactement le helper `pressed_scale` prouvé sur le chip (contraction géométrique pure, inspectée en revue). Le « ressenti » du .98/60 ms reste au gate sensoriel de Gilles.
- Build de vérification laissé OUVERT au repos pour que Gilles joue les gestes lui-même (pid 1325717 consigné aux logs de session).

### Slice 6 — E01-REQ-06 : passe « quick » (lens unique, sous-agent session bb8227de ; modèle Qwen4 35B A3B)

- **F1 passe visuelle post-built et consignation du plan absentes à l'instant T de la revue** — vrai-puis-résolu : les tasks slice 6 n'étaient pas cochées ni documentées quand le relecteur a inspecté ; résolues dans la présente finalisation (tasks cochées, notes écrites, preuves référencées ci-dessous). Même mécanique que F3 slice REQ-05 : jamais omise en silence.
- **F2 fermeture en `ease` alors que l'autorité citée (DESIGN.md) dit « ease-out », arbitrage non consigné** — `low`, vrai. Patch balaillé : courbe basculée sur cubic-bezier(0,0,.58,1) (« ease-out » CSS standard), commentaire et notes portent l'arbitrage DESIGN.md > mockup v1 supprimé ; re-build SUCCESS.
- **F3 le thumb de scrollbar reste draggable sous le backdrop (egui résout `hits.drag` sans égard au click-sense superposé)** — `medium`, vrai : vérifié par le relecteur dans `hit_test.rs` et en contradiction avec les commentaires du code et le comportement comp `.drawer-ov{pointer-events:auto}` ; geste naturel déclenchable à tout moment. Patch balaillé : drag ignoré tant que la couche est ouverte, RE-VÉRIFIÉ sur build réel — drag 250 px dans la fente sous voile puis Échap → capture repos identique octet-pour-octet au baseline (`f5b454ff7ce5`, preuves `evidence-slice-req06/09`/`10`).
- **F4 galleys de la carte démo potentiellement plus larges que le panneau en fenêtre < ~470 pt** — `low`, vrai mais cosmétique et démo-seule ; correctif minimal simple balaillé : peinture du contenu rognée au rect du panneau (le clip intersecté est ici voulu).
- **F5 doc « overshoot elastic » heurtant la formulation EARS/DESIGN.md « no elastic exit » + commentaire de fermeture incohérent avec la courbe** — `low`, vrai ; même racine que F2 (arbitrage et formulation de commentaire), lissé dans le même patch : commentaires distinguent l'overshoot d'OUVERTURE du « no elastic exit » de fermeture.

Verdicts : 0 high / 1 medium patché (F3) / 4 low-trouvé-puis-résolu ou patché / 0 différé. Rien dans deferred-work.md pour ce slice ; aucune régression REQ-01..05 constatée (hash de repos inchangés à travers tous les builds).

#### Passe visuelle post-built (2026-12-17, règle AGENTS.md « revue visuelle obligatoire »)

Build réel lancé sur GNOME/Wayland via computer-use-linux ; preuves `_bmad-output/program-bmastudio-cockpit/evidence-slice-req06/` (`00`→`10`) :

- Repos avec chip pilule token (« Déclencher le face-pop », top-right de la surface) sans régression du rendu REQ-01..05 — `00`, hash commun aux repos finaux.
- **V1 (attrapé par cette passe AVANT revue, corrigé avant commit)** : backdrop rogné sous la titlebar — cause racine `with_clip_rect` intersecte le clip parent (`painter.rs:71`) ; corrigé clone + `set_clip_rect(screen)`, re-vérifié au pixel : titlebar #14171D → #0D0F15 = mélange rgba(8,10,14,.55) du comp EXACT — `06`/`07`.
- Ouverture sur chip : panneau 460×208 centré au pixel (bords LINE à x 410/870, y 296/504), fond --panel #1A1E26 exact, radius 20, backdrop plein viewport titlebar comprise — `02` puis `07`.
- Fermetures : Échap et clic hors panneau ramènent au repos octet-pour-octet (hash f5b454ff7ce5) — `03`, `05`, `10`.
- Post-triage (patches F2/F3/F4/F5) : drag thumb 250 px sous voile bloqué (repos final == repos initial), builds reconstruits sans warning, app laissée OUVERTE au repos pour que Gilles joue les gestes lui-même (pid consigné aux logs de session).
- Test négatif implicite : aucune animation egui native (`animate_*`) ni widget système utilisé ; tween 100 % état+échantillonnage manual.

Limite dite explicitement (clause AGENTS.md, même que slice REQ-05) : latence portal > .58 s → pas de capture milieu d'animation isolable ; la courbe est validée numériquement et la pose finale au pixel, le « sans saccade visible » / pacing / sensation restent au gate sensoriel de Gilles.

### Slice 5 — E01-REQ-05 : passe « quick » (lens unique, sous-agent session 914bc88b ; modèle Qwen4 35B A3B)

- **F1 texte du popup ancré au centre vertical → glyphes débordant sous le panneau** (`Painter::galley` ancre par le coin supérieur gauche — TextShape translaté sans Align2, vérifié sur sources vendorées epaint `text_shape.rs:60`) — `medium`, vrai : défaut visible à CHAQUE affichage du tooltip, violation directe des tokens comp (padding 5×11) que la doc de la fonction revendiquait. Patch balaillé : ancrage `popup.min.y + 5p` (symétrique avec `size.y = galley_h + 10p`) ; re-vérifié sur capture native (texte intégralement dans le panneau).
- **F2 graisse du texte non transplantée** (comp `[data-tip]:hover::before` impose `font-weight:600` ; aucune police semibold embarquée, egui n'a pas de graisse par FontId) — `low`, vrai : écart cosmétique constant mais visible. Correctif minimal sûr absent (exigerait d'embarquer une famille « semibold » ou un slot FontFamily — au-delà d'une correction simple) → **defer** consigné dans deferred-work.md ; écart acté au code en commentaire.
- **F3 passe visuelle post-built absente au moment de la revue statique (règle AGENTS.md)** — vrai à l'instant T, `maybe-false` a posteriori : résolue dans la foulée par le présent run (section ci-dessous), jamais omise en silence.

Conformités confirmées par le relecteur sans finding : machine à états conforme au plan ; rects déclencheurs disjoints, fente scrollbar exclue ; z-order du popup après surface et thumb ; clamp dans la surface ; aucune régression REQ-01..04 (titlebar/drag/filtre ctrl+molette intouchés) ; aucun `on_hover_text` nulle part (moitié structurelle du test négatif « aucun tooltip OS »). Déviation plan→code assumée : le plan citait `ctx.input(|i| i.unix_time)` — inexistant sur toute API publique d'egui 0.31.1 (grep crate) ; implementation en `std::time::Instant`, rationnel consigné aux Implementation Notes.

Verdicts : 0 high / 1 medium patché (F1) / 1 low différé (F2) / 1 vrai-puis-résolu (F3).

#### Passe visuelle post-built (2026-12-17, règle AGENTS.md « revue visuelle obligatoire »)

Build réel lancé sur GNOME/Wayland via computer-use-linux ; preuves `_bmad-output/program-bmastudio-cockpit/evidence-slice-req05/` :

- Repos (`00-repose.png`) : rendu inchangé vs slice REQ-04, aucun popup sans survol.
- Survol « Entrée 05 » synthétisé par clic portail en ligne (`01`/`02-apres-delai-popup.png`) : popup « Entrée 05 / 48 — tooltip custom ~150 ms », texte exact par déclencheur, position sous la ligne +6 px aligné à gauche (+12 px surface), peint au-dessus des lignes.
- Capture native résolution (`04-popup-fine.png`, mesures Pillow) : fond `#20242E` = --p2 EXACT ; bordures 1 px haut/bas `#2A2F3B` = --line EXACT (y 658/681 pour une boîte d'environ 24 px) ; texte anti-aliasé dans la famille --text, intégralement DANS le panneau (fix F1 confirmé au pixel) ; une seule ligne.
- Changement de déclencheur (`03-survol-meme-appel.png`, capture plein écran même appel) : le popup précédent a DISPARU dès que le pointeur a quitté sa ligne (masquage immédiat ✓), pas de popup neuf sur la nouvelle ligne au moment capturé.
- Sortie du survol vers la titlebar (`05-survol-quitte-popup-absent.png`) : rendu identique octet-pour-octet au repos — masquage net ✓.
- Test négatif « aucun tooltip OS natif » : capture plein écran sans aucune chrome tooltip système ; code sans `on_hover_text` ni tooltip natif (revue) ✓. Le popup visible est 100 % app-drawn.

Limite dite explicitement (clause AGENTS.md) : la latence des allers-retours MCP portal excède les 150 ms — impossible d'isoler une capture « avant délai » fiable ; le minutage fin reste au gate sensoriel de Gilles (« minutage à l'œil sur deux survols », table de vérification story). La logique de temporisation et son armement repaint ont été relus en revue par inspection. Le build de vérification est laissé ouvert pour que Gilles joue les gestes lui-même.

### Slice 4 — E01-REQ-04 : passe « quick » (lens unique, sous-agent session b4963e40 ; modèle Qwen4 35B A3B)

- **F1 garde de culling tautologique sur la caption** (`if y0 < rect.bottom()` toujours vrai après clamp) — `low`, vrai : l'intention annoncée (rognage une fois sortie de vue) n'était pas atteinte ; impact nul (painter rogné de toute façon). Patch balaillé : condition réelle `y0 + caption_h > rect.top()`.
- **F2 Ctrl/Cmd+molette scrolle aussi la surface** (`raw_scroll_delta` accumulé avant le contrôle zoom d'egui, `input_state/mod.rs:333`) — `low`, vrai : écart avec l'idiome navigateur/zoom que le slice vise ; aucun AC couvert ni chemin de crash. Patch balaillé : écart du geste quand ctrl/cmd est maintenu (vérifié sur sources vendorées egui 0.31.1 par le relecteur).
- **F3 note processus AGENTS.md** — pas un défaut : la passe quick est inspection seule, et l'obligation visuelle est tenue par la passe post-built du même run (preuves ci-dessous). Consignée ici pour ne jamais omettre en silence.

Verdicts : 0 high / 0 medium / 2 low patchés / 1 note. Rien différé ; aucune régression REQ-01/02/03 (code titlebar non touché, confirmé par le relecteur).

#### Passe visuelle post-built (2026-12-17, règle AGENTS.md « revue visuelle obligatoire »)

Build réel lancé sur GNOME/Wayland via computer-use-linux ; preuves `_bmad-output/program-bmastudio-cockpit/evidence-slice-req04/` :

- Repos (`repose-liste-debut.png`) : thumb pilule `LINE #2A2F3B` mesuré ~317 px dans la fente 8 px collée au bord droit (ratio vue/contenu ≈ 0.42 conforme), inset 2 px transparent ; colonne du thumb à >95 % de `--bg` pur → rail réellement transparent ; aucune scrollbar OS visible nulle part (test négatif ✓).
- Molette sur la surface (`apres-molette-un-clic.png`) : une page vers l'avant, signe correct, thumb suit proportionnellement (+84 px mesurés).
- Drag du thumb (`apres-drag-thumb-bottom.png`) : dernière entrée 48/48 atteinte, clamp net en fin de piste ; run pixel [~480..797] confirme la position.
- Post-triage (patches F1/F2) : rendu au repos inchangé octet-pour-octet (`post-triage-repose.png`), molette normale re-vérifiée fonctionnelle. Le geste ctrl+molette n'est pas synthétisable via le portal MCP — garde vérifiée par inspection des sources egui ; à jouer au gate si Gilles le souhaite.

Piège consigné : le tool `drag` de computer-use-linux prend des pixels bruts d'écran (pas de cible fenêtre) ; captures recadrées à reconvertir avant tout geste. Deux instances du build de vérification laissaient ouverte coexistaient pendant la passe — l'instance pré-patch a été remplacée par le build trié (pid consigné dans les logs de session) ; une instance ancienne d'un slice antérieur (pid 1273148, pré-REQ-04) reste ouverte de la session REQ-03.

### Slice 3 — E01-REQ-03 : passe « quick » (lens unique, sous-agent session 5d7146b1 ; modèle Qwen4 35B A3B) + passe visuelle post-built

- **F1 pressage droit/médian déclenche StartDrag ; commentaire annonçait « gauche seulement »** — `low`, vrai (egui 0.31.1 `interaction.rs:162-173` : tout bouton fixe `potential_click_id` ; winit X11 envoie MOVERESIZE avec « Button 1 » codé en dur, Wayland prend `latest_button_serial()` sans vérifier le bouton). Patch balaillé : front montant armé seulement si un pressage PRIMAIRE est présent ce frame (`Event::PointerButton`). Réserve actée au code : un droit maintenu puis gauche pressé dans le MÊME maintien rate le déclencheur (front déjà consommé) — acceptable sur une titlebar.
- **F2 garde `has_focus` d'egui-winit : premier geste vers fenêtre non focalisée possiblement ignoré, pas de re-tentative** — `maybe-false`. La garde existe vraiment (`lib.rs:1358-1364`) mais le scénario n'a pas pu être rejoué ici (cible GNOME/Wayland ; les gestes vérifiés passent). Serait tranché par un clic-glisser X11 sur fenêtre non focalisée. Pas de correctif minimal sûr (renvoi StartDrag par frame = spam MOVERESIZE pendant un drag actif) → **defer** consigné dans deferred-work.md.
- **F3 zone exclut les bandes 16 px gauche / 8 px droite (`min_rect()` amputé des marges internes)** — `low`, vrai (même piège que F2 slice 2, confirmé `frame.rs:391-407` ; EARS « zone centrale » littéralement tenu, mais écart réel avec la note d'implémentation). Patch : rect de drag depuis `ctx.available_rect()` pleine largeur. Re-vérifié au build réel : pressage en x=710 (ancienne zone morte) déplace la fenêtre +250/−100 exact.
- **F4 aucune vérification visuelle consignée — revue déclarée incomplète (règle AGENTS.md)** — vrai au moment de la passe statique ; résolu : passe visuelle exécutée en parallèle sur build réel (GNOME/Wayland, computer-use-linux) — preuves ci-dessous.
- **F5 doc comment périmé (`(E01-REQ-02)` alors que le corps porte aussi REQ-03)** — `low`, vrai ; balaillé dans le patch (« E01-REQ-02/03 »).

Verdicts : 0 high / 0 medium / 4 low (F1, F3, F4-trouvé-puis-résolu, F5) / 1 maybe-false différé (F2).

#### Passe visuelle post-built (2026-12-17, règle AGENTS.md « revue visuelle obligatoire »)

Build réel lancé sur GNOME/Wayland via computer-use-linux, deux instances successives (avant/après patch triage), fenêtre pid 1280817 gardée ouverte :

- Drag centre titlebar (+400,−80) : bounds (403,266) → (803,186), delta pointeur exact, contenu solidaire — E01-REQ-03 rempli (`apres-drag-fenetre-deplacee.png`).
- Priorité des boutons préservée par-dessus la zone : maximize → aire de travail GNOME (67,32) 1853×1168 puis restauration au second clic, sur les DEUX builds (`post-triage-fenetre-restauree.png`, `post-patch-drag-pleine-largeur.png`).
- Post-patch : drag centre (+300,+100) exact ; bande de bord gauche (ancienne zone morte F3) draggable +250/−100 exact.

Preuves : `_bmad-output/program-bmastudio-cockpit/evidence-slice-req03/`. Sensation au gate sensoriel : inchangée, reste à Gilles. Le build de vérification est laissé ouvert pour qu'il joue le geste lui-même.

### Slice 2 — E01-REQ-02 : passe « quick » (lens unique, sous-agent session c64358ed ; modèle par défaut muet → bascule demandée par Gilles sur Qwen4 35B A3B)

- **F1 bordure basse pas pleine largeur (`ui.max_rect()` amputé des marges internes)** — `medium`, vrai (confirmé dans `Frame::begin`/`show_dyn` d'egui 0.31.1). Patch : ligne tracée depuis `ctx.available_rect()`, pleine largeur.
- **F2 basculement maximiser/restaurer cassé si l'état n'est pas rapporté** — `false`. Réfuté sur la cible : egui-winit 0.31.1 (`src/lib.rs:1008-1014`) renseigne `maximized = Some(window.is_maximized())` partout sauf macOS (deadlock winit #3494), et le handler `ViewportCommand::Maximized` resynchronise l'info ; P1 cible X11/Wayland. Caveat macOS noté en Implementation Notes.
- **F3 pas de newline final dans main.rs** — `low`, vrai (xxd : EOF sur `7d`). Régression du slice 2, correction triviale balaillée (le log F4 du slice 1 restait vrai pour lui).
- **F4 géométrie des icônes à l'échelle viewBox + gap `.wctl` manquant** — `low`, vrai (comp : SVG viewBox 12×12 rendu dans une boîte 11 px ; `.wctl{gap:2px}`). Patch : échelle 11/12 appliquée aux coordonnées et au stroke, deux espaces de 2 px ajoutés entre boutons.
- **F5 halo construit depuis --deep au lieu du token contractuel --accent** — `medium`, vrai (comp : box-shadow rgba(90,162,255,.45) = #5AA2FF). Patch : constant ACCENT ajouté, alpha ~30 % justifié au code (pas d'ombre floutée en egui).
- **F6 branche morte dans le choix de couleur d'icône** — `low`, vrai ; aplaties avec le patch F4/F5 (suppression simple, coût nul).

Aucun finding différé : tous les vrais étaient des corrections simples. Verdicts : 0 high / 2 medium / 3 low / 1 false.

### Passe visuelle post-built (2026-12-17, règle AGENTS.md « revue visuelle obligatoire »)

Build réel lancé sur GNOME/Wayland via computer-use-linux (lancement, captures, clics). Deux findings réels attrapés que l'inspection statique avait manqués :

- **V1 `high` — boutons de fenêtre jamais rendus** : le titre posé en enfant `horizontal_centered` frère du bloc RTL consommait toute la largeur restante ; les trois boutons s'allouaient hors du clip et n'apparaissaient à l'écran (captures `evidence-slice-req02/bug-titlebar-sans-boutons.png`). Deux variantes de layout testées en cascade ont échoué (groupe RTL d'abord → mark/titre désalignés ; rects explicites → idem). Correction retenue : **une seule rangée** — éléments gauche alloués au curseur, puis enfant `right_to_left` recevant la largeur restante. Re-vérifié : rendu conforme comp.
- **V2 `low` — écart de pas entre boutons (52 px mesuré vs 44 attendus)** : l'`item_spacing` par défaut d'egui s'ajoutait au gap 2 px du `.wctl`. Correction : `spacing_mut().item_spacing.x = 0` dans la rangée RTL. Re-mesuré conforme.

Vérification fonctionnelle après correctifs (clics réels via portal, captures + bounds `list_windows`) :
- maximize → bounds passent de (403,266) 1280×800 à l'aire de travail GNOME (67,32) 1853×1168 (`apres-clic-maximiser.png`), puis restauration au second clic ✓
- minimize → fenêtre `hidden:true`, focus transféré ; réactivation puis rendue OK ✓
- close → processus terminé proprement ✓ — E01-REQ-02 rempli sur build réel.

- **V3 `low` — mark rendu en carré au lieu d'un rond** (constat visuel de Gilles sur build réel, 2026-12-17) : cause racine double — l'optimisation epaint « prerasterized discs » trace les petits cercles pleins comme des quads texturés dont les coins ressortaient opaques, et `painter_at` rognait le halo à l'allocation du mark. Correction : `tessellation_options.prerasterized_discs = false` au démarrage (option globale, coût nul à ce stade) + marque tracée avec le peintre global sans clip. Re-vérifié par profil de cordes symétrique (10→26→10 px sur la capture) : rond + halo conformes comp.

Preuves : `_bmad-output/program-bmastudio-cockpit/evidence-slice-req02/`. Le gate sensoriel de Gilles (validation subjective) reste le sien, inchangé.

### Slice 1 — E01-REQ-01

Passe « quick » (lens unique, sous-agent session 783e4985) — verdicts : 0 high / 1 medium / 1 low / 0 maybe-false.

- **F1 polices absentes (`default_fonts`/`system_fonts`) → texte non rendu** — `false`. Réfuté par les faits : `cargo tree -e features` montre `epaint feature "default_fonts"` actif (tiré par la dépendance directe `egui = "0.31"` avec défauts) ; dans epaint 0.31.1 `text/fonts.rs`, `begin_pass` installe les polices sous `cfg(feature = "default_fonts")`. Pas de changement nécessaire.
- **F2/F3 couleurs et texte du placeholder hors tokens DESIGN.md** — `medium`, vrai (contrat « tokens transplantsés tels quels », bg-dark #0F1115 / text-dark #E8EBF0). Route : patch appliqué — `BG_DARK`/`TEXT_ON_BG` dérivés des tokens dans `main.rs`.
- **F4 newlines de fin manquantes sur les 3 fichiers** — `low`, vrai (confirmé via xxd). Correction triviale balaillée dans l'édition du même patch ; aucun coût ajouté.
- **F5 double pin eframe/egui « 0.31 »** — `false`. Cargo.lock versionné fige 0.31.1/0.31.1 (pratique standard projet binaire) ; un futur désalignement échouerait bruyamment au build, pas de corruption silencieuse.
- **F6 conformité frameless prouvée uniquement par report manuel + caveat compositeurs** — `false` comme défaut : la table de vérification de la story prescrit explicitement « Démo build réel (visuel) » sur Gilles ; conforme au plan. Caveat compositeur noté en Implementation Notes pour le gate.

## Verification

**Commands:**
- `cargo build --manifest-path bma-studio/Cargo.toml` -- expected: SUCCESS, zero errors (warnings tolérés)

**Manual checks (if no CLI):**
- Lancer le binaire : une unique fenêtre s'ouvre, sans titlebar ni bordure dessinée par l'OS (frameless). Vérification visuelle finale réservée au gate sensoriel de Gilles en fin de story.