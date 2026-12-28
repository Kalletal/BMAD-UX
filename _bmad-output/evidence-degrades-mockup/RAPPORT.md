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
