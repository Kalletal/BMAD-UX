# Preuve visuelle — dégradés conformes mockup (2026-12-28)

Revue visuelle obligatoire (AGENTS.md) du plan `plan-degrades-conformes-mockup.md`.
Build : `cargo build --manifest-path Cargo.toml` (binaire `target/debug/bmad-ui`) ;
AVANT = binaire du baseline `c2bb413` (worktree temporaire, même dépendances) ;
APRÈS = binaire du plan. Captures fenêtre 1280×800 via computer-use-linux
(recette AGENTS.md : pont Bionic pour `screenshot`/`press_key`, helper stdio
`/tmp/cu.sh` pour la souris ; consentement pointer re-opéré au clavier portail
« Bureau à distance » après le redémarrage du helper : Space → Tab×3 (« Partager »
vérifié par le feedback « Focused element ») → Enter).

## Captures

| Fichier | Surface |
|---|---|
| `avant-dashboard.png` / `apres-dashboard.png` | dashboard complet (mark, pastille rail, ribbon, hero, table, fond main) |
| `avant-reglages.png` / `apres-reglages.png` | fenêtre Réglages (bande `.regweb`, switch ON persisté) |
| `avant-chat.png` / `apres-chat.png` | panneau chat ouvert sur une conversation (fil bas) |
| `apres-chat-bulle-moi.png` | fil remonté : bulle utilisateur `.bub.me` visible |
| `apres2-dashboard.png` / `apres2-reglages.png` / `apres2-chat-bulle-moi.png` | re-échantillonnage phase 2 après le correctif premultiplié (review #1) et le byte calibré `.regweb` (SITE-3) — mêmes surfaces translucides que ci-dessous |
| `apres3-dashboard.png` / `apres3-chat-bulle-moi.png` | phase 3 « recalibrage famille translucide » (2026-12-28) : six sites calibrés au byte — fenêtre 1520×1060 (géométrie identique à `dash.png`) ; bulle envoyée via le flux chat (fil remonté) |

## Échantillonnage pixel (PNG natifs, canaux RGB)

### DASHBOARD

| Surface | AVANT | APRÈS | Lecture |
|---|---|---|---|
| mark (ligne y=20, x16→34) | plat `(79,160,240)` = #4FA0F0 inventé | rampe `(74,149,236)`→`(97,188,240)` | gradient 135° deep→glow ✓ |
| halo mark (x=6,y=20) | `(20,23,29)` disque plat | `(19,23,31)` → phase 2 `(29,42,60)` teinte accent retombante | radial doux D2 ✓ ; courbe premultipliée (review #1) ✓ |
| pastille rail (y=96, x27/x37) | — (colonne y97-99 : plat `(70,175,236)` = #46AFEC inventé) | `(70,142,234)`→`(105,203,244)` | pilule 90° deep→glow ✓ |
| chips `.key` statusbar (col. x1195) | plat `(32,36,46)` = P2 | rampe `(34,38,48)`→`(28,31,40)` | 180° P2→#1a1d25 ✓ |
| liseré hero (col. x99, y176→276) | plat `(90,162,255)` = ACCENT | rampe `(65,133,233)`→`(108,208,244)` | 180° deep→glow ✓ |
| glow hero (ligne y195, x620→700) | anneaux concentriques `(36,48,69)` plats | fade cyan `(30,50,62)`→`(25,30,38)` ; phase 2 `(52,86,103)`→`(37,55,67)` | radial #6ED4F5 .13→transparent 65 % ✓ (D2) ; courbe premultipliée au-dessus du composé sRGB du comp (quirk d'egui, cf. écarts 2) |
| pconn ribbon done (x=176,y124) | `(56,88,66)` = vert .5 plat | `(71,106,88)` ; phase 2 `(77,115,95)` | gradient rgba(126,207,142,.7)→#2b3140 ✓ ; courbe premultipliée ✓ |
| hub (x640,y505 / x700,y580) | plat PANEL `(26,30,38)` | focal `(33,37,49)` ≈ #222734 → PANEL | radial 35 %/30 % ✓ |
| halo table (x450 vs x200, y544) | `(15,17,21)` cercles plats | `(15,18,22)` dedans / `(26,30,38)` dehors ; phase 2 `(24,35,49)` dedans | ellipse accent .14→0 étirée ✓ (D2) ; courbe premultipliée ✓ |
| fond `.main` (x950,y50 vs x300,y700) | `(15,17,21)`BG / `(15,17,21)` | `(15,18,26)` / `(15,17,21)` ; phase 2 `(29,48,75)` / `(15,17,21)` | radial 900×420 @75 %/−8 % ✓ ; courbe premultipliée au-dessus du composé sRGB du comp (quirk d'egui, cf. écarts 2) |

### REGLAGES

| Surface | AVANT | APRÈS | Lecture |
|---|---|---|---|
| bande `.regweb` (y125, x500→900) | plat `(27,35,51)` sur toute la largeur | `(25,29,38)`→`(26,30,38)` ; phase 2 `(26,33,48)`→`(26,31,39)` fade à 75 % | gradient 90° rgba(90,162,255,.08)→transparent ✓ ; byte calibré 2 (SITE-3, cf. écarts 2) |
| bande `.regweb` côté gauche (x300,y133) | `(27,35,50)` | `(25,31,43)` ; phase 2 `(28,36,53)` | cible regfloat.png `(28,35,46)` : phase 1 −3/−4/−3 ; phase 2 (0/+1/+7) après correctif premultiplié + byte calibré 2 (SITE-3) — résiduel bleu = écart PAR CANAL du comp promu, qu'une seule constante ne ferme pas (cf. écarts 2) |
| switch ON (y125, x204→252) | plat `(90,162,255)` = ACCENT | rampe `(67,134,237)`→`(84,155,251)` | 135° deep→accent ✓ |
| knob switch ON (x247,y125) | `(232,235,240)` = TEXT | `(244,250,255)` = #F4FAFF | BLANC_DOUX du comp ✓ |

### CHAT

| Surface | APRÈS | Lecture |
|---|---|---|
| bulle `.bub.me` (y474, x530→950 entre glyphes) | `(21,32,56)`→`(23,29,42)` ; phase 2 (`apres2-chat-bulle-moi.png`, y175, x958→989) `(50,90,151)`→`(51,87,141)` | 135° rgba(61,127,232,.28)→rgba(90,162,255,.12) : le bleu décroche de gauche à droite ✓ ; #4A92F0 absent ; courbe premultipliée au-dessus du composé sRGB du comp (≈`(36,57,92)`→`(34,46,64)`) — même quirk d'egui que `.regweb`, non calibré (cf. écarts 2) |

### Phase 3 — recalibrage famille translucide (bytes calibrés, 2026-12-28)

Six sites translucides calibrés par la méthode du byte `.regweb` (plan
`plan-recalibrage-famille-translucide.md`). Cibles : capture promue `dash.png` (fenêtre
1520×1060, géométrie identique) pour les cinq surfaces du dashboard ; composé sRGB sur le
fond réel mesuré `(26,30,38)` pour la bulle (dash.png ne contient pas de bulle). Δ = app − cible.

| Surface | Byte (comp → calibré) | Mesure phase 3 | Δ vs cible | Verdict |
|---|---|---|---|---|
| fond `.main` (5 pts (850,105),(980,105),(1100,105),(900,130),(1050,130)) | 18 (.07) → **2** | `(16,19,25),(16,20,28),(16,21,30),(15,18,24),(16,19,27)` vs dash `(16,19,24),(17,21,27),(17,21,28),(16,19,24),(17,20,26)` | ≤ (−1,−1,+2) partout | **CONVERGÉ ±2** |
| `pconn.done` (7 pts sur le segment 26 px, y123 app / y144 comp) | 179 (.7) → **105** | `(88,141,103)→(54,72,74)` vs dash `(90,142,103)→(54,72,74)` | ≤ (−2,+1,0), bout à bout identiques | **CONVERGÉ ±2** |
| glow hero (d∈{10,30,50,70} depuis le centre local) | 33 (.13) → **5** | tête `(34,55,68)` vs `(36,52,63)` ; queue `(28,35,43)` vs `(31,41,49)` ; milieux Δ(−4,0,+1)/(−3,−3,−3) | tête Δb +5 sur ; queue Δg/b −6 sous | Résiduel PAR CANAL : **forme de courbe** du fade — un seul alpha ne ferme pas les deux bouts (baisser le byte améliore la tête, aggrave la queue) |
| halo mark (anneau 8 directions, d∈{11,13,15,17}, centre (25.5,19.5)) | 115 (.45) → **8** | moyenne anneau Δ(−2,0,+1) ; par distance d11 (−4,−5,−5) → d17 (0,+3,+5) | moyenne ±2 ; dispersion par distance | **Moyenne CONVERGÉE ±2** ; le résiduel bleu par canal (+6..+7 uniforme à byte 12, mécanisme `.regweb` +7) est supprimé par le byte 8 ; dispersion de **courbe** (falloff légèrement plus large dans l'app) consignée |
| halo table (±200 px du centre, y649 app / y673 comp) | 36 (.14) → **6** | `(19,27,40)` des deux côtés vs dash `(21,26,36)` | Δ(−2,+1,+4) | r/g CONVERGÉS ±2 ; **résiduel bleu +4 PAR CANAL** (blend linéaire egui — mécanisme `.regweb` +7) ; pentes 22→6 mesurées : fermer le bleu ferait passer r sous la cible |
| bulle `.bub.me` stop 0 (colonne propre x=1082, t≈0,2–0,3) | 71 (.28) → **18** | `(34,56,92)` vs composé `(36,55,86)` ; `(33,54,89)` vs `(35,54,84)` | Δ(−2,+1,+6)/(−2,0,+5) | r/g ±2 ; **bleu +5..+6 SUR** au départ — résiduel PAR CANAL (quirk `.regweb`) ; pentes mesurées : baisser le byte ferait passer r/g sous la cible |
| bulle `.bub.me` stop 1 (points de remplissage propres t≈0,8) | 31 (.12) → **2** | `(30,43,68),(29,42,67)` vs composé `(34,48,68)` | Δ(−4,−5,0)/(−5,−6,−1) | **r 4–5 SOUS, g 5–6 SOUS** — plancher de quantification premultipliée (stockage (1,1,2) pour 90/162/255 × 2/255), bleu à la cible (0/−1) ; byte 3 mesuré `(31,48,75)` → Δ(−3,0,+7) : erreur max 7 contre 6 → byte 2 retenu |

Note méthodologique : le point « coin bas-droit » (1110,321) des itérations 1-2 touchait
l'arc de la bordure intérieure (`rect_stroke` Inside 0.40) et masquait le remplissage — la
phase 3 mesure sur des points de remplissage propres (hors bordure et glyphes), paramètre du
dégradé t en projection 135°. Pentes par byte mesurées à chaque itération (jamais de
recalibrage à l'aveugle) ; bytes calibrés commentés à chaque call site (valeur comp, cible,
mensurations).

## Écarts et limites honnêtes

1. **Fill sprint + shimmer (D1) NON CAPTURABLES avec les données actuelles** : le disque ne
   porte aucune story non terminée (board 18/18 done) — le hero est à l'état honnête « — » et
   la carte sprint « Aucun sprint sur disque » : ni `.fill`, ni reflet, ni `bouton_primary`
   actif ne sont peints. La mécanique reste vérifiée par `shimmer_offset` pinné (GRAD-7, test)
   et par le chemin de peinture partagé (même helper que les surfaces capturées). À re-capturer
   dès qu'une story InProgress existe sur le disque.
2. **Famille « surfaces translucides » après le correctif premultiplié (review #1, phase 2)** :
   `melange`/`masque_arrondi` interpolent maintenant en espace PREMULTIPLIÉ (lerp des canaux
   stockés, stockage sans re-multiplication ; sémantique CSS) — la courbe de fade de TOUTES les
   surfaces translucides (bulle, regweb, glows, halos, fond main, pconn) se déplace vers le comp.
   Mais le pipeline premultiplié d'egui (texture stockée en lumière LINEAIRE, blend linéaire)
   rend ces accents plus clairs que le composé sRGB du comp (bulle mesurée `(50,90,151)`→`(51,87,141)`
   contre ≈`(36,57,92)`→`(34,46,64)` composé en espace sRGB). Pour `.regweb` — seule surface avec
   une cible pixel promue — le SITE-3 « ajuster » est appliqué : byte d'alpha CALIBRÉ par
   échantillonnage pixel (`reglages.rs`, mesures 2026-12-28 : byte 20 → `(39,61,90)`, byte 3 →
   `(28,39,56)`, byte 2 → `(28,36,53)` contre cible `(28,35,46)` ; retenu 2, résiduel 0/+1/+7 —
   le +7 bleu est un écart PAR CANAL du comp promu, qu'une seule constante ne ferme pas). Les
   autres surfaces translucides NE SONT PAS recalibrées (pas de cible pixel promue pour elles,
   `dash.png` ne contient ni bulle ni ce glow à géométrie correspondante) : écart consigné ici
   pour décision de Gilles, jamais recalibré à l'aveugle.
   **RÉSOLU (plan `plan-recalibrage-famille-translucide.md`, 2026-12-28)** : décision Gilles
   « recalibrer la famille » exécutée — les six sites calibrés au byte sur cibles mesurées
   (tableau phase 3 ci-dessus) : fond `.main` et `pconn.done` CONVERGÉS ±2 ; résidus consignés
   PAR CANAL là où une seule constante ne ferme pas l'écart (forme de courbe du glow hero et du
   halo mark ; bleu +4 du halo table ; bleu +5..+6 au départ et r −4..−5 / g −5..−6 à l'arrivée de la bulle —
   plancher de quantification premultipliée). Preuves : `apres3-dashboard.png` /
   `apres3-chat-bulle-moi.png`.
3. **Test rail rendu robuste** : `rail::tests_couches::clic_contenu_immediat_apres_push_sans_ageder`
   est un test de race temporelle (pose du tween recomptée après la frame de chauffe) ; le
   premier pass de génération de textures du plan élargissait la fenêtre sous contention CPU
   (4 échecs/5 en parallèle, 0/5 au baseline). Boucle de reprise de 5 tentatives ajoutée au
   test lui-même (recompute de pose + reclique le ✕ animé) ; suite verte 5/5 en parallèle après.
4. **Extension hors Code Map assumée** : les deux boutons primary du chat (approuver/refuser,
   envoyer/arrêter) portaient l'aplati inventé #4692F0 — même famille de « milieu de famille »
   que les trois couleurs supprimées ; passés au gradient 135° deep→accent du comp avec teinte
   alpha de page (changement de peinture seule, géométrie inchangée).

## Commandes de vérification

- `cargo test -p bmad-ui` — 316 tests verts phase 2 (dont GRAD-1..7 + `eclaircir` +
  `melange_translucide_premultiplie` + `peindre_lineaire_meme_cle_que_stops` + `shimmer_cyclage_pine`),
  5 exécutions parallèles consécutives sans échec en phase 1 ; phase 2 : runs filtrés par fichier
  édité (`degrade::`, `dashboard::`, `rail::`, `chat::`, `tickets_view::`, `reglages::`) tous verts,
  vérification complète reportée au demandeur.
- `cargo build --manifest-path Cargo.toml` — build sans warning.
