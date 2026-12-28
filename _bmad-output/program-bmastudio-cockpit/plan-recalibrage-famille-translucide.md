---
title: 'Recalibrage de la famille translucide vers les cibles pixel du comp'
type: bugfix
ticket: ''
created: '2026-12-28'
status: built
baseline_revision: '5541aa6a08535b55a65528f1a817f911d1a825dd'
route: oneshot
route_source: pinned
risk: low
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context:
  - _bmad-output/prototypes/bmad-studio-native/mockups/dashboard-native.html
  - _bmad-output/prototypes/bmad-studio-native/mockups/captures/dash.png
  - _bmad-output/prototypes/bmad-studio-native/mockups/captures/regfloat.png
  - _bmad-output/evidence-degrades-mockup/RAPPORT.md
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Après le correctif premultiplié de `plan-degrades-conformes-mockup` (revue #1, commit
5541aa6), la famille des surfaces translucides peintes par `degrade` (bulle `.bub.me`, glow hero,
`pconn.done`, halo de table, halo du mark, fond `.main`) rend PLUS CLAIR que le composé sRGB du
comp : le pipeline premultiplié d'egui (texture en lumière linéaire, blend linéaire) surdose l'alpha
codé. Seule la bande `.regweb` a été calibrée (byte 2, SITE-3 « ajuster »). Décision Gilles
2026-12-28 : **« Recalibrer la famille »** — les six autres surfaces convergent vers leurs cibles
pixel, comme `.regweb`.

**Approach:** Calibration PAR MESURE, méthode du précédent `.regweb` (byte 2) : pour chaque site
translucide, cible = capture promue (`dash.png`/`regfloat.png`) quand la surface y est visible à sa
géométrie (référence de premier rang), sinon valeur du comp composée en sRGB au-dessus du fond
réel mesuré ; le byte d'alpha des stops est ajusté jusqu'à convergence (±1–2 par canal) ou jusqu'à
preuve qu'une seule constante ne ferme pas un écart PAR CANAL (alors résiduel consigné, jamais de
recalibrage à l'aveugle) ; chaque constante commentée cite le comp, la cible et les mesures.

</frozen-after-approval>

## Implementation Notes

Suit immédiat de `plan-degrades-conformes-mockup` (built, 5541aa6) : exécute la décision Gilles sur
le RAPPORT écarts 2 de ce plan. Périmètre exact de la famille = les 6 sites `degrade` à stops
translucides : bulle `.bub.me` (chat.rs, stops .28/.12 — cible travaillée ≈(36,57,92)→(34,46,64)
selon le RAPPORT écarts 2), glow hero (dashboard.rs, .13→transparent), `pconn.done` (dashboard.rs, .7→PCONN),
halo de table (dashboard.rs, .14→0), halo du mark (main.rs, .45→0), fond `.main` (main.rs,
.07→transparent 60%). HORS périmètre : `.regweb` (déjà calibré byte 2), hub (opaques),
`ACCENT_SOFT`/bordures (chemins `rect_filled`/`rect_stroke`, pas la texture — hors périmètre comp), échantillonneurs purs `degrade.rs` (inchangés — GRAD-1..7 restent verts). Pas de
constante centrale : le surdosement dépend du fond sous-jacent et de l'alpha, une seule valeur
centrale ne peut être exacte sur les 6 fonds différents — d'où la calibration par site.

Note cibles bulle (revue quick, finding #5) : les ≈(36,57,92)→(34,46,64) ci-dessus sont les
composés sRGB aux extrémités t=0/t=1 du dégradé 135° ; la calibration phase 3 échantillonne à
t≈0,2–0,3 et t≈0,8, d'où les triplettes cibles différents du tableau phase 3 ((36,55,86)/
(35,54,84) et (34,48,68)) — mêmes composés du comp, points t différents.

## Plan Change Log

## Review Triage Log

Revue quick 2026-12-28 — 1 lente (quick, session Bionic indépendante 11141537, modèle par défaut
de l'appareil) ; diff source : `_bmad-output/.tmp-build/plan-recalibrage-change.diff` depuis
`5541aa6`. Lentes thorough sautées (blind-hunter, edge-case-hunter, verification-gap,
intent-alignment) : route quick retenue pour un changement de constantes calibrées par mesure
(risque faible). Chaque finding a une ligne ; verdicts rendus après vérification personnelle au
fichier/ligne cités.

| # | Lente | Finding | Verdict | Preuve / réfutation | Route |
|---|-------|---------|---------|---------------------|-------|
| 1 | quick | Commentaires halo mark périmés contredisent le byte calibré : doc `draw_logo_mark` (main.rs:3416-3420 « halo radial doux accent .45→0 ») et commentaire inline (main.rs:3429 « accent .45×255 ≈ 115 au centre ») alors que le stop est passé à 8 | **medium** | Vérifié : le commentaire inline annonce toujours ≈ 115 au-dessus du byte 8 ; dans ce repo les commentaires sont l'enregistrement de calibration — une valeur contredite induit la prochaine passe en erreur. Patch : doc + inline réécrits — comp .45 cité, byte rendu calibré 8 pointé vers les mesures du stop. | **patch** |
| 2 | quick | Δ stop 1 bulle mal calculé (chat.rs + RAPPORT tableau phase 3) : « Δ(−4,−4,0) » / « r/g −4 SOUS » alors que (30,43,68)−(34,48,68) = (−4,−5,0) et (29,42,67)−(34,48,68) = (−5,−6,−1) | **medium** | Arithmétique revérifiée point par point : le vert est sous-estimé de 1–2 dans les deux documents. Patch : triplettes Δ corrigées, verdict « r 4–5 SOUS, g 5–6 SOUS, bleu 0/−1 » (chat.rs + RAPPORT + résumé écarts). | **patch** |
| 3 | quick | Comparaison byte 3 mal calculée : « Δ(−3,0,+5) », « erreur max 5 contre 4 » alors que 75−68 = +7 | **medium** | Recalcul : byte 3 → Δ(−3,0,+7), erreur max 7 ; byte 2 → erreur max 6 (corrigé par #2). Byte 2 reste retenu (6 < 7) — conclusion inchangée, chiffres corrigés (chat.rs + RAPPORT). Groupé avec #2 : même enregistrement stop 1, même cause (arithmétique Δ). | **patch** |
| 4 | quick | « milieux ±3 » glow hero contredit ses propres données : 1er milieu (31,48,60) vs (35,48,59) → Δr = −4 hors bande (RAPPORT + dashboard.rs) | **low** | Vérifié sur les deux documents ; la conclusion (résiduel de courbe, byte 5 retenu) est inchangée. Patch : bande remplacée par les Δ réels (−4,0,+1)/(−3,−3,−3). | **patch** |
| 5 | quick | Cibles bulle divergentes sans pointeur : notes du plan ≈(36,57,92)→(34,46,64) (extrémités t=0/t=1) vs triplettes phase 3 (36,55,86)/(35,54,84) et (34,48,68) (points t-projetés) | **low** | Reconciliable : le composé 135° varie avec t ; les commentaires chat.rs l'expliquent, pas le plan. Patch : note dans Implementation Notes reliant les deux ensembles de triplettes. | **patch** |
| 6 | quick | Plan ajouté sans newline final (`\ No newline at end of file` dans le diff) | **low** | Cosmétique mais visible à chaque append futur. Corrigé : finalisation de ce plan avec newline final. | **patch** |

## Verification

**Commands:**
- `cargo test -p bmad-ui` -- expected: suite verte (316 tests, aucun changement attendu — calibration = constantes de call sites).
- `cargo build --manifest-path Cargo.toml` -- expected: build sans warning.

**Manual checks (revue visuelle obligatoire AGENTS.md):**
- Lancer l'app ; re-capturer les 6 surfaces recalibrées + échantillonner chaque point cible (bulle,
glow hero, pconn, halo table, halo mark, fond main) contre cibles captures promues / compos sRGB ;
convergence ±1–2 par canal ou résiduel par canal prouvé consigné ; mettre à jour RAPPORT.md
(écarts 2 → résolu/résidus) ; preuves dans `_bmad-output/evidence-degrades-mockup/` (captures phase 3).
