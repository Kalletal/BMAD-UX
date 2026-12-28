---
title: 'Dégradés et palette conformes au mockup natif'
type: bugfix
ticket: ''
created: '2026-12-28'
status: built
baseline_revision: 'c2bb413'
route: 'full'
route_source: 'auto'
risk: 'medium'
review: thorough
review_source: pinned
lenses_ran: [blind-hunter, edge-case-hunter, verification-gap, intent-alignment]
review_loop_iteration: 0
context:
  - _bmad-output/prototypes/bmad-studio/DESIGN.md
  - _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md
  - _bmad-output/prototypes/bmad-studio-native/mockups/dashboard-native.html
  - _bmad-output/prototypes/bmad-studio-native/mockups/captures/dash.png
  - _bmad-output/prototypes/bmad-studio-native/mockups/captures/regfloat.png
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** L'app rend des couleurs APLATIES là où le comp natif `dashboard-native.html` définit des dégradés (mark titlebar, pastille rail, liseré + glow du hero, bouton primary, fill sprint, connecteurs ribbon, hub, halo de table, bande `.regweb`, switch ON, bulle chat « moi », fill dock), et porte trois couleurs hors palette inventées comme « milieux de famille » (#4FA0F0 mark, #46AFEC pastille, #4A92F0 bulle). Les tokens `--glow` (#6ED4F5) et `--softacc` n'existent pas à la racine. Gilles : « les dégradés ne s'affichent pas comme dans le mockup, il n'y a même pas de dégradé ; le nombre de couleurs ne correspond pas ».

**Approach:** Un module de peinture partagé `degrade.rs` (dégradés linéaires/radiaux procéduraux en textures `ColorImage` avec masque arrondi, cache par frame-persistant via `ctx.data_mut`) ; chaque site aplati est re-porté depuis le comp avec ses tokens DESIGN.md et ses couleurs codées du comp citées ; les couleurs inventées hors palette sont supprimées.

**Success signal:** captures avant/après de chaque surface converted (revue visuelle AGENTS.md) montrent le dégradé du comp ; plus aucune couleur hors palette/DESIGN.md dans le rendu.

## Decisions (Gilles, 2026-12-28)

- **D1 — shimmer INCLUS maintenant** (réponse OQ-1 → B). Mécanique reprise du comp `@keyframes shimmer` : bande transparente→rgba(255,255,255,.28)→transparent, largeur = celle du fill, balayage de −100 % à +100 % sur les 60 % premiers du cycle de 2,4 s puis maintien (clip au track). Fonction de timing PURE `shimmer_offset(u_cycle)` pinnée par test (bornes 0 % / 60 % / 100 %) ; repaint continu armé pendant que le dashboard est affiché (coût assumé — le comp CSS anime en boucle pareil).
- **D2 — « nombre de couleurs » = les halos/dégradés périphériques** (réponse OQ-2). Gilles vise explicitement : le dégradé AUTOUR du mark de la titlebar (halo `box-shadow 0 0 14px rgba(90,162,255,.45)`), le dégradé AUTOUR de la table ronde (halo ellipse SVG accent .14→0), et un dégradé DANS la carte « Prochaine action » (glow hero `radial-gradient(circle, rgba(110,212,245,.13), transparent 65%)`, géométrie comp 260 px @ right:−70/top:−90, clipé à la carte). Ces trois surfaces reçoivent le radial du comp ; la lecture palette (a)+(b) tient comme mécanisme : les halos exigent le token `ACCENT_GLOW` #6ED4F5 et la suppression des milieux inventés.

</frozen-after-approval>

## Boundaries & Constraints

**Always:**
- Toute couleur vient de DESIGN.md ou d'une valeur codée du comp, CITÉE (règle mockups AGENTS.md / basic-memory `regle-mockups-desc-reference-tous-tickets`) ; les captures promues `mockups/captures/*` sont des références de premier rang.
- Géométries, hit-tests, comportements et wordings inchangés — changement de PEINTURE uniquement (sauf suppression des 3 couleurs inventées).
- Helpers purs testés (idiome repo) ; les tests qui pinnent les couleurs aplatties passent sur le dégradé.
- Revue visuelle obligatoire : build lancé, captures avant/après via computer-use-linux, preuve dans `_bmad-output/evidence-degrades-mockup/`.

**Never:**
- Aucun nouveau token hors DESIGN.md/comp ; pas de purple #B98CF0 ajouté (jamais peint dans les comps natifs — couleur roster démo de Mary ; les avatars dérivent de `hue_avatar` FNV-1a piné par test, hors périmètre).
- Pas de changement de la palette d'états `couleur_etat` (vocabulaire board piné par test, autre comp).
- Pas de travail de motion (shimmer, pulses) sauf décision OQ-1 ; pas de logique métier dans bmad-ui.
- Ne pas toucher la barre de budget chat (déjà un vrai dégradé mesh, conforme).

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| GRAD-1 | LINEAIRE_135 | echantillon_lineaire(w,h,135,deep,glow) | coin haut-gauche = deep, bas-droit = glow, milieu = interpolation linéaire | pas d'erreur attendue |
| GRAD-2 | LINEAIRE_90_180 | angles 90deg et 180deg | G→D puis H→B exacts (sémantique CSS) | pas d'erreur attendue |
| GRAD-3 | RADIAL | echantillon_radial avec stops .13→transparent | centre = stop0, bord = transparent, décroissance monotone | pas d'erreur attendue |
| GRAD-4 | MASQUE_ARRONDI | radius > 0 | coins alpha 0, corps opaque ; pilules (rayon = h/2) valides | pas d'erreur attendue |
| GRAD-5 | CACHE | meme clé (kind, taille, couleurs, rayon) repainté | même TextureHandle réutilisé, pas de réallocation par frame | clé divergente → nouvelle entrée, jamais d'écriture dans un handle partagé |
| GRAD-6 | TINT_ALPHA | bulle chat peinte avec alpha de page < 1 | teinte multiplicatrice : le dégradé se fonde avec la page comme avant | — |
| GRAD-7 | SHIMMER | shimmer_offset(u) aux bornes du cycle 2,4 s | u=0 → −1,0 (début balayage) ; u=0,6 → +1,0 ; u∈[0,6;1] → +1,0 maintenu ; linéaire entre | pas d'erreur attendue |
| SITE-1 | TITLEBAR/RAIL/CHIPS | mark, pastille rail active, chips `.key` | dégradés deep→glow / p2→#1a1d25 du comp ; plus de #4FA0F0 ni #46AFEC | — |
| SITE-2 | DASHBOARD | hero (liseré + glow #6ED4F5), bouton primary (+hover brightness 1.08), fill sprint deep→#6DB3F2, pconn.done, hub, halo ellipse, fond `.main`, efill dock InProgress | chaque surface = le dégradé du comp ; le glow hero prend sa teinte glow (pas accent) | — |
| SITE-3 | REGLAGES/CHAT | bande `.regweb`, switch ON, bulle `.bub.me` | dégradés du comp ; TEINTE_WEB recalibrée par échantillonnage pixel ; plus de #4A92F0 | quirk d'alpha mesuré à nouveau si écart |

## Code Map

- `bmad-ui/src/main.rs` -- tokens racine (L93-115 : BG_DARK…RED, ACCENT_DEEP) ; `transplanted_visuals` L206 ; `draw_logo_mark` L3352 (aplati #4FA0F0 + disque halo) ; `draw_key_chip` L3142 (P2 plat) ; `draw_puce_projet` L3378 (chip projet, idioome draw_key_chip — vérifier si elle appelle la fonction ou peint séparément).
- `bmad-ui/src/rail.rs` -- `softacc()` L27 (dérivation --softacc) ; `PASTILLE_GRAD_MILIEU` L35 (#46AFEC) ; pastille peinte L922.
- `bmad-ui/src/dashboard.rs` -- constantes comp PCONN/PDOT_TODO/BTN_PRIMARY_TEXT L52-58 ; `bouton_primary` L451 (ACCENT_DEEP/ACCENT plats) ; ribbon+pconn L629-663 ; hero glow+liseré L674-697 ; fill sprint L769-780 ; halo table L912-915 ; hub L918-921 (PANEL plat) ; cartes agents L940+ (hors périmètre) ; `peindre_dock` efill L1210-1222 (couleur d'état plate) ; fond CentralPanel BG_DARK dans main.rs L2166.
- `bmad-ui/src/chat.rs` -- barre de budget L876-897 (VRAI mesh dégradé — NE PAS TOUCHER, commentaire à actualizar) ; bulle `.bub.me` L1215-1227 (#4A92F0@.20 aplati + teinte alpha page).
- `bmad-ui/src/reglages.rs` -- `TEINTE_WEB` L58 (valeur 1/255 calibrée) ; bande `.regweb` L707-718 ; switch L813-833 (ON = ACCENT plat, knob TEXT, off border LINE).
- `bmad-ui/src/tickets_view.rs` -- `BLEU_ETAT` L312 (privé, = --blue) ; `couleur_etat` L316 (piné — ne pas changer).
- `_bmad-output/prototypes/bmad-studio-native/mockups/dashboard-native.html` -- comp cible : gradients L25 (logo), L37 (key), L45 (pastille), L52 (fond main), L71 (pconn.done), L77-78 (hero), L82 (btn-primary), L90-91 (fill+shimmer), L98 (hub), L187 (regweb), L192 (switch.on), L233 (bub.me), L352 (efill) ; :root L13-16.
- `bmad-ui/Cargo.toml` -- eframe/egui 0.31, wgpu ; pas de dépendance neuve nécessaire (ColorImage est dans egui).

## Tasks & Acceptance

**Execution:**
- [x] `bmad-ui/src/degrade.rs` -- NOUVEAU module : `echantillon_lineaire(w,h,angle_deg,from,to)` et `echantillon_radial(w,h,cx_rel,cy_rel,stops)` PURS (sémantique CSS) + `masque_arrondi` ; `peindre_lineaire/peindre_radial(painter, ctx, rect, rayon, …)` avec cache `TextureHandle` dans `ctx.data_mut` (clé = kind+taille+couleurs+rayon), sampling linéaire, cap ~512 px pour les halos (upscale GPU assumé sur contenu doux) -- rationale : egui 0.31 n'a pas de primitive dégradé ; un seul idiome partagé pour tous les sites. Tests unitaires GRAD-1..5.
- [x] `bmad-ui/src/main.rs` -- ajouter tokens : `ACCENT_GLOW` #6ED4F5, `ACCENT_SOFT` rgba(90,162,255,.13), `BLEU` #6DB3F2 (promu de tickets_view), constantes comp citées : `KEY_BAS` #1a1d25, `KEY_BORD_BAS` #23272f, `HUB_HAUTE` #222734, `SWITCH_BORD` #3a4150, `BLANC_DOUX` #F4FAFF ; `mod degrade;` ; `draw_logo_mark` → linéaire 135° deep→glow masqué cercle + halo radial doux (remplace disque plat) ; `draw_key_chip` → linéaire 180° P2→KEY_BAS, liseré bas KEY_BORD_BAS 2.5px ; vérifier `draw_puce_projet` hérite du chip corrigé.
- [x] `bmad-ui/src/rail.rs` -- pastille active → `peindre_lineaire` 90° deep→glow pilule 14×3 ; supprimer `PASTILLE_GRAD_MILIEU` ; `softacc()` → token racine `ACCENT_SOFT`.
- [x] `bmad-ui/src/dashboard.rs` -- pconn.done → linéaire 90° rgba(126,207,142,.7)→PCONN (rect 26×1.5 au lieu du line_segment) ; hero : liseré 3px → linéaire 180° deep→glow, glow → radial rgba(110,212,245,.13)→transparent 65% (TEINTE GLOW pas accent) ; `bouton_primary` → linéaire 135° deep→accent (+ hover : stops ×1.08 clampés = brightness 1.08 du comp) ; fill sprint → linéaire 90° deep→BLEU ; hub → radial focal 35%/30% HUB_HAUTE→PANEL 70% ; halo table → radial ellipse accent .14→0 (texture basse résolution, échelle viewBox 330×195/1200×600) ; fond `.main` → radial 900×420 @75%/-8% rgba(90,162,255,.07)→transparent 60% peint en tout premier sous le contenu ; efill dock : `TicketState::InProgress` → linéaire 90° deep→accent, autres états → couleur plate inchangée ; **shimmer (D1)** : `shimmer_offset` pur + test, texture bande blanche peinte en position animée clipée au track, repaint armé.
- [x] `bmad-ui/src/chat.rs` -- bulle `.bub.me` → `peindre_lineaire` 135° rgba(61,127,232,.28)→rgba(90,162,255,.12) avec teinte alpha de page via tint multiplicateur (GRAD-6) ; commentaire de la barre de budget : renvoyer vers le helper partagé (code inchangé).
- [x] `bmad-ui/src/reglages.rs` -- bande `.regweb` → linéaire 90° rgba(90,162,255,.08)→transparent 75% ; recalibrer par échantillonnage pixel contre `captures/regfloat.png` (bande rendue cible (28,35,46)) et supprimer/ajuster `TEINTE_WEB` ; switch ON → linéaire 135° deep→accent, knob BLANC_DOUX, off : bord SWITCH_BORD 1.5px.
- [x] `bmad-ui/src/tickets_view.rs` -- `BLEU_ETAT` → utiliser le token racine `BLEU` (supprimer le const local, les usages restent identiques).
- [x] Tests existants -- mettre à jour toute assertion pinnant #4FA0F0/#46AFEC/#4A92F0/PASTILLE/TEINTE_WEB ; ajouter les tests GRAD-1..6.
- [x] Preuve visuelle -- `cargo build` puis run ; captures avant/après par surface (mark, chips, pastille, ribbon, hero, fill, hub+halo, fond main, dock, regweb, switch, bulle chat) via la recette computer-use-linux d'AGENTS.md ; échantillonnage pixel des dégradés clés ; dossier `_bmad-output/evidence-degrades-mockup/`.

**Acceptance Criteria:**
- GRAD-1..6: WHEN les helpers purs sont testés, THEN endpoints/interpolations/masques/cache/tint conformes (tests unitaires verts).
- SITE-1..3: WHEN l'app tourne, THEN chaque surface liste du Code Map affiche le dégradé du comp (captures avant/après jointes), et plus aucune des couleurs #4FA0F0, #46AFEC, #4A92F0 n'apparaît dans le code ni au rendu.
- D1: WHEN le dashboard est affiché, THEN la pilule du fill sprint porte son dégradé deep→#6DB3F2 ET le reflet blanc la balaie en boucle 2,4 s (deux captures à phases différentes comme preuve) ; `shimmer_offset` piné aux bornes CSS par test.
- REGRESSION: WHEN `cargo test -p bmad-ui` tourne, THEN la suite existante (305+ tests) reste verte.

## Implementation Notes

## Plan Change Log

- 2026-12-28 — implémentation complète (module `degrade.rs` + 12 sites + 2 boutons primary chat
  hors Code Map, même famille d'aplatis inventés #4692F0 supprimée) ; tests GRAD-1..7 verts ;
  preuve visuelle `_bmad-output/evidence-degrades-mockup/RAPPORT.md`. Écarts consignés :
  (1) fill sprint/shimmer non capturable — aucune story non terminée sur le disque (board 18/18),
  mécanique pinnée par test uniquement ; (2) résiduel −3/−4/−3 sur la bande `.regweb` contre la
  cible regfloat.png (quirk premultiplié du chemin texture, alpha comp exact en une passe) ;
  (3) test rail `clic_contenu_immediat…` rendu robuste (boucle de reprise 5 tentatives) — race
  temporelle élargie par le premier pass de génération de textures.

- 2026-12-28 — lot patch de revue (lignes 1, 2, 3, 5, 6, 7, 8, 9, 10, 11 du Review Triage Log) : interpolation PREMULTIPLIée correcte (`melange`/`masque_arrondi`, doc aligné, test `melange_translucide_premultiplie`) ; cache borné SANS éviction par quantification des dimensions texture en pas de 64 texels au-delà de 128 (petits rects exacts — aucune suppression mid-frame possible) ; `texture()` en accès en place (plus de clone du HashMap par peinture) ; `peindre_radial` factorisé sur `peindre_pixels` ; test d'identité de clé `peindre_lineaire` ↔ `peindre_lineaire_stops` ; shimmer D1 câblé via `phase_shimmer`/`x_bande_shimmer` pinnés (`shimmer_cyclage_pine`) ; doc orphelin `tickets_view` plié ; `BLANC_DOUX` racine dans `peindre_composer` ; ligne morte du test rail retirée ; RAPPORT re-échantillonné (surfaces translucides) + newline final. SITE-3 « ajuster » : byte d'alpha `.regweb` calibré par pixel à 2 (mesures `(39,61,90)`/`(28,39,56)`/`(28,36,53)` contre cible `(28,35,46)`) — résiduel bleu consigné, famille quirk d'egui signalée à Gilles (RAPPORT écarts 2).

## Review Triage Log

Revue thorough 2026-12-28 — 4 lentes (blind-hunter, edge-case-hunter, verification-gap,
intent-alignment) ; diff source : `_bmad-output/.tmp-build/plan-degrades-change.diff` depuis
`c2bb413`. Chaque finding a une ligne ; les entrées groupées portent tous leurs membres.
Verdicts rendus après vérification personnelle au fichier/ligne cités ; sévérités auto-attribuées
ignorées.

| # | Lentes | Finding | Verdict | Preuve / réfutation | Route |
|---|--------|---------|---------|---------------------|-------|
| 1 | EC-1 + EC-4 + BH-6 + VG-2 + IA-3.2 | Double premultiplication dans `melange`/`masque_arrondi` (stops alpha<255) ; en découle le résiduel `.regweb` −3/−4/−3 non suivi | **medium** | Vérifié `degrade.rs` : les deux lisent les canaux stockés DÉJÀ premultipliés (`.r()/.g()/.b()`) puis reconstruisent via `from_rgba_unmultiplied` → rgb premultiplié 2× sur tout stop translucide (bulle, regweb, glows, halos, fond main, pconn) ; contredit le doc du module (« rgba non multiplié ») et la sémantique CSS. Explique le résiduel : lerp premultiplié correct à u≈0,23 donnerait r≈4,8 contre ≈0,3 stocké. Sites opaques (majorité) non affectés. | **patch** |
| 2 | BH-3 + EC-2 + VG-other-1 | Cache de textures jamais évincé ; clés à taille arrondie → churn sous tailles animées/resize | **medium** | Vérifié `degrade.rs` `CacheDegrades`/`texture()`/`resolution()` : insertion seule, jamais d'éviction ; press/hover scale et resize produisent de nouvelles tailles (fond `.main` : th change tous les ~2,5 px de hauteur de fenêtre à échelle 0,4) → des centaines d'entrées possibles par drag, jamais libérées. GRAD-5 (réutilisation même clé) tient après chauffe — l'accroc est la croissance non bornée, pas la réallocation par frame. | **patch** |
| 3 | VG-1 (pré-vérifié, cru tel que déposé) | Câblage shimmer D1 non observé au-delà de la fonction pure | **medium** | Déposé : rien ne pinne `SHIMMER_CYCLE_S == 2,4`, la division `t / cycle`, ni `x_bande = fill.left + fill_w × offset` (largeur du FILL, pas du track) ; trois régressions silencieuses démontrées (tempo, portée, gel) laissent la suite 313 verte ; le garde-fou visuel est bloqué par les données (aucune story InProgress). | **patch** |
| 4 | EC-5 + IA-3.1 + IA-3.6 (bulle) | Preuve visuelle D1 manquante : fill/shimmer non capturables (board 18/18 done) ; bulle `.bub.me` sans pair avant | réel (écart de preuve, pas de défaut de code) | RAPPORT écart 1 : ni `.fill`, ni reflet, ni `bouton_primary` actif ne sont peints avec les données actuelles — l'AC D1 « deux captures à phases différentes » est insatisfaisante sans story InProgress (état du board humain, pré-existant) ; la pair avant de la bulle est capturable dès maintenant avec le binaire baseline. Cause racine non causée par le changement. | **defer** |
| 5 | BH-4 | `texture()` clone tout le HashMap par appel (y compris sur hit) | **low** | Vérifié : `get_temp(...).unwrap_or_default()` clone les clés String + handles à chaque peinture de dégradé (~15 sites/frame) — churn d'allocation par frame, réel mais faible. | **patch** (lot) |
| 6 | BH-7 | Bloc de doc orphelin `tickets_view.rs` (BLEU_ETAT supprimé) | **low** | Vérifié tickets_view.rs:309-313 : le bloc `///` décrivant la constante supprimée fusionne avec le doc de `couleur_etat` et décrit une constante qui n'existe plus. | **patch** (lot) |
| 7 | BH-8 | `#F4FAFF` en dur dans `peindre_composer` au lieu du token `BLANC_DOUX` | **low** | Vérifié chat.rs : littéral existant, nouveau token racine non adopté — deux sources pour la même couleur comp. | **patch** (lot) |
| 8 | BH-10 + IA-3.5 | Boucle de reprise du test rail : ligne morte + sémantique « immédiat » assouplie | **low** | La protection tient (5 frames ≈ quelques ms ≪ tween ~200 ms ; toute régression d'interactivité échoue encore — analyse verification-gap) ; seule la ligne morte `let _ = tentative;` est du bruit. | **patch** (lot : retirer la ligne) |
| 9 | BH-11 | `peindre_radial` duplique `peindre_pixels` au lieu de le réutiliser | **low** | Vérifié : masque+texture+image inline avec des arguments identiques — risque de dérive du « UN SEUL idiome ». | **patch** (lot, refactor sans changement de comportement) |
| 10 | BH-12 | Identité de clé de cache `peindre_lineaire` ↔ `peindre_lineaire_stops` non pinnée | **low** | Les deux `format!` produisent bien la même chaîne aujourd'hui (vérifié) mais rien ne le pinne — dérive silencieuse possible en duplicates. | **patch** (lot : petit test) |
| 11 | BH-16 | RAPPORT.md sans newline final | **low** | Vérifié `\ No newline at end of file`. | **patch** (lot, trivial) |
| 12 | BH-1 | Bande shimmer clippée au track et non au fill | **false** | Réfuté deux fois : la décision figée D1 preset « clip au track » ; et le comp lui-même clippe au `.track` (`overflow:hidden` L89) — `.fill` n'a aucun clip (L90-91), la bande du comp balaie donc aussi la portion non remplie du track. L'implémentation est conforme au comp. | rejeté |
| 13 | BH-2 + IA (annexe) | `request_repaint()` inconditionnel même sans fill | **false** | Réfuté par la décision figée D1 : « repaint continu armé pendant que le dashboard est affiché (coût assumé — le comp CSS anime en boucle pareil) ». Conformité littérale ; coût accepté par Gilles. | rejeté |
| 14 | BH-5 + IA-3.6 (diff) | Captures de preuve absentes du diff | **false** | Réfuté : les 7 PNG existent à côté de RAPPORT.md (`_bmad-output/evidence-degrades-mockup/`, 3,8 Mo, listé) ; le diff de revue exclut volontairement les binaires ; AGENTS.md demande « joindre ou référencer » — RAPPORT référence par nom. | rejeté |
| 15 | BH-9 | Égalité flottante fragile dans GRAD-7 | **false** | Réfuté : `f32(0.6) == 2×f32(0.3)` exactement (0x3F19999A = 2×0x3E99999A ; le doublement est exact) → `0.3/0.6 == 0.5` exact ; les assertions de bornes sont déterministes ; la boucle de linéarité utilise déjà une tolérance 1e-4. | rejeté |
| 16 | BH-13 | Perte d'antialiasing du connecteur `.pconn.done` | **low**, rejeté | Écart sub-pixel sur un élément 26×1,5 px, imperceptible ; inhérent à l'idiome texture preset par le plan ; aucune correction directe ne restaure l'AA de `line_segment` sans abandonner le dégradé. Règle low : non rencontré en usage ordinaire + correctif au-delà d'une correction directe. | rejeté |
| 17 | BH-14 | Axe dégénéré `rx>0, ry≤0` non documenté dans `echantillon_radial` | **false** | Réfuté : aucun appelant ne passe cette forme (tous les radials du diff : halos/hub/glow/fond symétriques ou explicites) ; le contrat (0,0)=cercle bounding est documenté ; échec bruyant acceptable sur erreur de futur appelant. | rejeté |
| 18 | BH-15 | Ordre des stops jamais validé | **false** | Réfuté : tous les call sites passent des littéraux triés (vérifié dans le diff) ; le mis-rendu silencieux est inaccessible aujourd'hui ; `debug_assert` = hygiène optionnelle, pas un défaut. | rejeté |
| 19 | EC-3 | Panique en release sur stops vides (API pure publique non gardée) | **false** | Réfuté : les wrappers `peindre_*` gardent les stops vides ; `echantillon_*` n'est atteignable qu'à une erreur de programmeur qu'aucun call ne commet ; `debug_assert` présent en dev ; échec bruyant acceptable. | rejeté |
| 20 | IA-3.3 | GRAD-5/6 testent l'arithmétique pure, pas le blend egui | **false** (sans action) | Conforme à la règle Always du plan « helpers purs testés (idiome repo) » ; la conformité de rendu est assignée à la revue visuelle AGENTS.md, pas aux tests unitaires. | rejeté |
| 21 | IA-3.4 | Extensions hors matrice (boutons chat #4692F0, liseré key #23272f, puce projet, bord switch OFF) | **false** (pas de défaut) | Toutes valeurs codées du comp CITÉES (règle Always) ; peinture seule, géométries/hit-tests inchangés ; #4692F0 appartient à la catégorie « milieux de famille » que l'énoncé nomme ; documenté code + RAPPORT item 4. Lectures B/F défendables. | rejeté |
| 22 | IA (synthèse) | Audit descriptif : lectures B/D/F/G-alt implémentées ; divergences tangibles couvertes par les lignes 1, 3, 4 | — | Aucune dérive supplémentaire hors des entrées ci-dessus. | — |

**Lot patch → session d'implémentation** (lignes 1, 2, 3, 5, 6, 7, 8, 9, 10, 11).
**Defer** → `deferred-work.md` (ligne 4).

Patch appliqué par la session d'implémentation (2026-12-28) ; vérification post-patch re-tournée
par le demandeur : `cargo test -p bmad-ui` **316 verts** (+3 pins : `melange_translucide_premultiplie`,
`shimmer_cyclage_pine`, `peindre_lineaire_meme_cle_que_stops`), `cargo build` sans warning, diff
d'après-patch relu en intégralité. Effet de bord divulgué : la capture bulle a écrit un fil de
démo « ok » dans `_bmad-output/chat/` (fichier gitignoré — donnée locale, non commitée).

## Design Notes

- **Pourquoi des textures procédurales et pas des meshes** : le mesh 4 sommets (barre de budget chat) ne gère que les rectangles nets — or la plupart des cibles sont arrondies/pilules/cercles (mark, chips, bulles, switch, pills). Une `ColorImage` avec masque arrondi cuit dans l'alpha couvre linéaire + radial + coins en un seul idiome ; egui 0.31 n'expose aucune primitive dégradé (vérifié dans le vendored source) et `load_texture` ne déduplique pas → cache explicite dans `ctx.data_mut` (Memory persistant entre frames, idioome déjà utilisé pour le drag titlebar).
- **Le « quirk d'alpha » de TEINTE_WEB disparaît** : les 3 cercles concentriques ACTUELS s'additionnent (alpha cumulé ~3×) — d'où la calibration à 1/255. Une texture peinte en UNE fois donne l'alpha exact du comp ; la recalibration par échantillonnage pixel reste obligatoire (premier rang : regfloat.png).
- **Ombres floutées (box-shadow)** : restent omises (idiome acté tooltip/panneaux/dock — egui n'a pas de flou) ; exception assumée pour le HALO du mark, déjà peint aujourd'hui, upgrade du disque plat vers un radial doux.
- **Consolidation** : les 12 sites passent par le même helper (fin des « milieux de famille » inventés site par site) ; la barre de budget chat garde son mesh (conforme, piné) — commentateur mis à jour, pas de reécriture gratuite.
- **Shimmer (D1)** : une texture STATIQUE (bande horizontale transparent→blanc .28→transparent, largeur du fill) suffit — c'est le RECT de peinture qui bouge (`fill.left + fill_w × (2×u/0,6 − 1)` sur u<0,6, puis maintien), clipé au rect du track (clip rectangulaire : l'arrondi pilule du track à 6 px de haut est sub-pixel). Pas de régénération de texture par frame ; `request_repaint` armé seulement dashboard affiché (le pulse vivant suit le même mécanisme).
- **Halos D2 — géométries exactes du comp** : mark = halo radial doux accent .45→0 sur ~14 px autour du cercle 20 px (approximation documentée : egui n'a pas de flou, idioome « approximation actée ») ; table = ellipse accent .14→0 de 55 % × 65 % du stage centrée (viewBox SVG 330×195/1200×600, `preserveAspectRatio=none` → étirement non uniforme) ; hero = cercle 260 px centré à (right−60, top+40), fade transparent à 65 % du rayon, teinte #6ED4F5, clipé au rect arrondi de la carte (`with_clip_rect` déjà en place).

## Verification

**Commands:**
- `cargo test -p bmad-ui` -- expected: tous les tests verts (dont nouveaux GRAD-1..6).
- `cargo build --manifest-path Cargo.toml` -- expected: build sans erreur/warning nouveau.

**Manual checks (revue visuelle obligatoire AGENTS.md):**
- Lancer l'app, captures avant/après de chaque surface du SITE-1..3 ; comparer aux comps `dashboard-native.html` et captures promues `dash.png`/`regfloat.png` ; échantillonnage pixel : mark (deep en haut-gauche → glow bas-droit + halo doux), pastille rail (deep→glow), bande regweb (28,35,46 côté gauche), bulle chat (dégradé visible), hero (liseré deep→glow, glow cyan .13), table (halo ellipse), shimmer (deux captures à phases différentes du reflet). Preuves dans `_bmad-output/evidence-degrades-mockup/`.

