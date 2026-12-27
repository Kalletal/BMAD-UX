# Revue visuelle backlog 16 — « Ouvrir / créer / clôturer un projet » (2026-12-27)

Règle du dépôt (AGENTS.md, décision Gilles 2026-12-17) : revue visuelle et fonctionnelle du
rendu réel via le MCP computer-use-linux, captures avant/après comme preuve.

**Contexte d'exécution.** Build debug `./target/debug/bmad-ui` (pid 2142401, window_id
785695049) lancé depuis le workspace racine ; l'instance release préexistante (pid 2065522,
window:922) tourne sur du code pré-story et est laissée intacte. Input : helper persistant
`/tmp/cu.sh` (recette E12 S3 — clics `relative:true`, captures `screenshot_file_path` png).
Méthode : chaque geste est suivi d'une capture de la fenêtre cible ; l'état disque est revérifié
entre les phases (`find ~/demo-projet`, `ls ~/.config/bma-studio/`).

## Index des captures

| # | Fichier | Exigence vérifiée | Constat |
|---|---------|-------------------|---------|
| 01 | `01-premier-lancement-bloquant.png` | REQ-03, REQ-22, D2 | Panneau strictement bloquant sans ✕ ; titlebar sans chip ni bouton ; légende « Aucun projet ouvert — choisissez un dossier » dans la zone contenu |
| 02 | `02-navigation-clavier.png` | REQ-10 (edge) | ↓ sélectionne `.agents` ; Entrée sur un dossier sans sous-dossier = dépliage seul, la sélection ne bouge pas (`~/.agents` ne contient qu'AGENTS.md) |
| 03 | `03-tab-focus-pied.png` | REQ-25 | Tab déplace le focus vers « Ouvrir ce dossier » (anneau de focus visible) |
| 04 | `04-champ-creation-demo-projet.png` | REQ-12, REQ-13 | Champ de création exactement « demo-projet » |
| 05 | `05-creation-validee-selection.png` | REQ-13, REQ-15 | `~/demo-projet` créé sur disque et sélectionné pour les actions du pied |
| 06 | `06-creer-le-projet-ici-cockpit.png` | REQ-16, REQ-17, REQ-20, REQ-21 | Cockpit sur demo-projet : chip + « Clôturer le projet ✕ » en titlebar ; watcher ambre « Watcher inactif — données du … » (INV-2 honnête : root dégénéré sans ledger) |
| 07 | `07-catalogue-indisponible-ctrl-k.png` | REQ-19 | Palette : « Catalogue indisponible — lecture impossible de /home/gilles/demo-projet/.agents/skills : No such file or directory (os error 2) » — erreur E02-REQ-05 portée par la cockpit, pas de double garde |
| 08 | `08-relance-ouverture-directe.png` | REQ-02 | Relance avec mémoire lisible : réouverture directe sans panneau |
| 09 | `09-mode-cloturer-panneau.png` | REQ-23 | Panneau mode Cloturer au-dessus du projet chargé : miettes « gilles › demo-projet », ✕ en haut à droite, pied « ~/demo-projet (root) » ; `projet.toml` absent du disque |
| 10 | `10-session-preservee-apres-x.png` | REQ-24 | Clic ✕ → panneau fermé, session préservée : cockpit + chip + bouton « Clôturer le projet » restent en titlebar |

## Cycle disque (REQ-01, REQ-15 + critère d'acceptation)

- `~/demo-projet` reste **vide** pendant tout le cycle (seule écriture demandée : le mkdir du
  dossier créé lui-même) ; supprimé après revue (artefact de test).
- `~/.config/bma-studio/config.toml` **inchangé** (mtime 26 déc. 13:40, antérieur au test).
- Seule la mémoire change : `projet.toml` présent pendant la session (`racine =
  /home/gilles/demo-projet`, `projet_nouveau = true`), absent après « Clôturer » — état initial
  de Gilles restauré, rien à remettre en place.

## Findings datés et localisés

- **F1 — 2026-12-27 — `bmad-ui/src/panneau_projet.rs`, `gerer_clavier` (branche création)** —
  bug capté par la revue visuelle : sur le build réel, Entrée/Échap ne répondent pas dans le
  champ de création. Cause racine mesurée headless : le garde `has_focus(Id::new(
  "projet_champ_creation"))` vaut vrai en fin de frame d'échauffement mais **faux pendant la
  frame Entrée** (cycle de focus egui) → la branche ne se déclenche jamais. Correctif : garde
  structurelle `creation.is_some()` seule — l'indice « Entrée : créer · Échap : annuler » s'affiche
  tant que le champ est ouvert, les touches appartiennent donc au champ ouvert ; la saisie passe
  toujours par le TextEdit focalisé. Régression pinée par le test
  `creation_champ_focus_egui_et_touches`. Re-vérifié visuellement : captures 04 → 05.
- **F2 — 2026-12-27 — `bmad-ui/src/main.rs`, `update()` (gardes clavier)** — trou tracé : Ctrl+K
  et Ctrl+B sont bloqués globalement tant que le panneau est au-dessus (lecture conservative du
  « strictement bloquant » de REQ-03). Les artefacts UX sont silencieux sur ces deux raccourcis ;
  la décision est tracée en commentaire de code et reprise dans les Design Notes du plan.
- **F3 — 2026-12-27 — captures 02/03** — la bande faint sur la ligne `.cargo` est un hover pointeur
  honnête (état hover de l'arborescence, pastille accent translucide du comp), pas un défaut de
  rendu.
- **F4 — 2026-12-27 — outillage de revue** — le pont Bionic `screenshot` renvoie « Invalid URL »
  même en png + `screenshot_file_path` ; les captures passent par le helper persistant
  `/tmp/cu.sh screenshot` (recette prouvée AGENTS.md, exception « helpers réutilisés tels quels »).

## Nettoyage

`~/demo-projet` supprimé (vérifié vide avant) ; instance debug 2142401 tuée ; instance release
2065522 laissée intacte. Mémoire hors repo revenue à son état initial (absente).
## Addendum — re-vérification visuelle post-patch (revue step-04, 2026-12-27)

Les correctifs de triage touchent des chemins d'erreur et d'animation : re-vérification
visuelle des deux comportements neufs, build debug reconstruit, instance lancée avec
`XDG_CONFIG_HOME` **en lecture seule** depuis le cwd du repo (pire cas pour F-D) :

- **11** `11-premier-lancement-xdg-refuse.png` — premier lancement (mémoire absente, chemin
  config illisible) : panneau bloquant, titlebar sans chip ni bouton (REQ-22), légende D2 — et
  barre de statut « Watcher inactif » alors que le cwd du repo contient `.agents/skills` :
  l'état dégénéré est réellement inerte (correctif F-D — l'ancien code liait watchers et
  catalogue au cwd par chemins relatifs).
- **12** `12-ecriture-memoire-refusee-panneau-intact.png` — clic « Créer le projet ici » avec
  écriture mémoire impossible : ligne d'erreur typée en tête de liste (« Mémoire projet :
  écriture impossible (Permission denied (os error 13)) — panneau intact, le projet n'est pas
  ouvert. »), panneau intact, aucun root ouvert — matrice gelée REQ-01 délivrée (F-A).

Instance de test tuée après captures ; répertoire XDG factice supprimé ; mémoire réelle
(`~/.config/bma-studio/`) intacte (seul `config.toml` présent, comme avant la story).

## Addendum — bug « la scrollbar ne fonctionne pas » (signalé Gilles 2026-12-27)

Re-vérification visuelle du scrollbar de l'arborescence du panneau projet après correctif.
Deux défauts constatés à l'inspection, corrigés dans `peindre_liste` (`panneau_projet.rs`) selon
les idiomes éprouvés du dépôt (`documents_view.rs` thumb drag ~744-770 ; catalogue `main.rs`
~2075-2085 + ~2205-2225) :

1. **Drag du thumb absent** — le thumb était purement décoratif (`geometrie_thumb` + `peindre_thumb`,
   sans `interact`) ; même classe de bug que celle corrigée 2026-12-22 dans Documents. Correctif :
   `ui.interact(thumb_rect, Id, Sense::drag())` gated par `actif`, `scroll += drag_delta.y ×
   (overflow / travel)` clampé, zone de préhension = le slot entier 8 px.
2. **Signe molette inversé** — le panneau faisait `scroll + raw_scroll_delta.y` alors que l'idiome
   catalogue soustrait (`offset -= raw_scroll_delta.y` ; egui : delta négatif au défilement vers le
   bas). Correctif : `scroll - delta`.

Captures (build debug reconstruit, 0 warning ; instance lancée sans mémoire → panneau bloquant sur
`$HOME`, arborescence longue → overflow + thumb visibles) :

- **13** `13-scrollbar-etat-initial.png` — état initial : thumb en haut du slot, entrées débutantes
  (`.agents` → `.gemini`).
- **14** `14-scrollbar-molette-down.png` — molette vers le bas (1 page, pointeur sur l'arborescence)
  : entrées suivantes visibles (`.config` → `.opencode`) et thumb descendu — sens conforme au
  catalogue (avant correctif, la molette remontait la liste).
- **15** `15-scrollbar-drag-thumb-bas.png` — drag du thumb +80 px vers le bas : l'arborescence suit
  (`.local` → `Applications`), thumb descendu. Le portail remote-desktop délivre un mouvement partiel
  par geste (rapport mesuré cohérent avec `Δscroll = mouvement × overflow/travel`) ; le geste est
  réel — avant correctif le thumb ne bougeait pas du tout.
- **16** `16-scrollbar-drag-thumb-suite.png` — second drag +120 px : contenu plus bas encore
  (`Backups` → `Téléchargements`), thumb près du bas du slot — le drag suit le pointeur proportionnellement.

Régression headless pinée : `panneau_projet::tests::molette_et_thumb_defilent_l_arborescence`
(molette `Event::MouseWheel { unit: Point, delta: (0,-100) }` → scroll > 0 ; press/move/release du
thumb sur frames séparées → scroll augmente). Workspace : **500 tests verts, 0 warning**.

Nettoyage : instance debug 2161118 tuée après captures ; mémoire hors repo toujours absente
(panneau bloquant au prochain lancement, comme constaté en capture 13).

## Addendum — chevauchement hover/sélection des lignes voisines (signalé Gilles 2026-12-27)

Finding Gilles : « quand un répertoire est sélectionné et que l'on survole l'élément du dessous —
et sûrement celui du dessus aussi — les deux camps se chevauchent » (capture utilisateur).

**Cause racine** — le comp `modal-ouverture-projet.html` fixe `.row.t-row{height:32px;
margin:1px 8px}` : pas de 34 px, bande de 32 px, jour de 2 px entre bandes voisines. Le Rust
peignait des tuiles contiguës de 32 px (pas sans marge) : les bandeaux hover/sélection se
touchaient, et l'anneau de focus 2 px (`FOCUS_RING_W`, StrokeKind::Middle → débord extérieur
1 px) de la ligne sélectionnée était avalé par le bandeau hover de la ligne suivante (peint
après). Corrigé dans `panneau_projet.rs` : `MARGE_LIGNE = 1.0` / `PAS_LIGNE = 34.0`, helper pur
`rect_ligne_arbre` (bande 32 px inset de la marge), et tous les consommateurs du pas alignés
(`fenetre_lignes`, `rendre_visible`, `defilement_max`, `peindre_liste`, hauteur de contenu du
thumb). Les lignes de création/erreur (`.new-input`/`.row{height:36px}`, sans marge au comp)
gardent leur pas 36.

**Régression pinée** : `panneau_projet::tests::les_bandes_de_lignes_ne_se_chevauchent_pas` —
jour de 2×1 px entre bandes consécutives et anneau de focus logé dans la marge. `fenetrage_lignes_
visibles_seules` réaligné sur le pas 34. Workspace : **501 tests verts, 0 warning**.

**Re-vérification visuelle** (build debug, panneau bloquant sur `$HOME`, sélection `.cargo` par
clic, focus `Arbre` par défaut donc anneau visible) :

- **17** `17-survol-ligne-dessous-selection.png` — survol de la ligne du dessous (`.claude`) :
  mesuré colonne droite : bande sélection 355–386, anneau bas 388 (logé dans la marge), bande
  hover 389–420 — jour de 2 px, anneau complet, plus aucun contact.
- **18** `18-survol-ligne-dessus-selection.png` — survol de la ligne du dessus (`.cache`) :
  hover termine 351, anneau haut 352–353, sélection 355–386 — séparées également.

Nettoyage : instance de vérification 2165719 tuée ; instance debug de Gilles (2162102, lancée
pour reproduire le bug) laissée intacte ; mémoire hors repo toujours absente.

## Addendum — création en place dans le sous-dossier choisi (signalé Gilles 2026-12-27)

Finding Gilles : « quand on crée un nouveau répertoire dans un sous dossier, l'édition du nom
se fait tout le temps à la racine de l'arborescence ; il faut que l'édition se fasse en place,
dans le sous dossier choisi » (capture utilisateur : champ pinné en tête de liste alors que la
miettes portaient sur un sous-dossier profond).

**Décision (Gilles, 2026-12-27, message direct)** — l'édition du nom du nouveau dossier se fait
EN PLACE dans le sous-dossier choisi. Le comp `modal-ouverture-projet.html` place le champ
« en tête » mais crée déjà dans le dossier SÉLECTIONNÉ (`base = curKey`) ; la décision de
Gilles va plus loin visuellement : le champ s'insère dans l'arborescence juste après la ligne
du parent. La tête de liste du comp ne reste que pour une création à `$HOME` (sans sélection).

**Correctif** (`panneau_projet.rs`) :

- `index_creation(lignes)` — index du champ = position du dossier choisi + 1 ; `None` sans
  sélection (tête de liste, comp).
- `y_slot(i, k, …)` — les lignes `i ≥ k` se décalent de la hauteur du champ (36 px, créneau
  propre) ; `rect_ligne_arbre`, `fenetre_lignes` (scan fenêtré), `rendre_visible`,
  `defilement_max` et la hauteur de contenu du thumb alignés.
- `prefixe_h` — plus que la ligne d'erreur (le champ n'est plus un préfixe).
- Saut one-shot `saute_vers_champ` — à l'ouverture, la vue amène sur le champ en place.
- `valider_creation` succès : `deplier(cible)` en plus de la chaîne d'ancêtres — la cible est
  re-lue et dépliée, la nouvelle ligne apparaît en place sous le parent.

**Régression pinée** : `creation_en_place_dans_le_sous_dossier_choisi` (champ après la ligne du
parent ; saut de vue ; création DEDANS jamais à la racine ; cible dépliée ; neuf sélectionné et
listé sous le parent). Fenêtrage réaligné. Workspace : **502 tests verts, 0 warning**.

**Re-vérification visuelle** (build debug, HOME fixture hors repo — le `$HOME` réel n'est pas
écrit) : sélection d'un dossier NESTÉ (`.cache › mesa_shader_cache`, créé au lancement par le
shader cache de l'app, donc pire cas qu'un sous-dossier profond) puis « ＋ Nouveau dossier » :

- **19** `19-creation-champ-en-place-sous-dossier-choisi.png` — le champ « nouveau-dossier » s'ouvre
  EN PLACE juste sous la ligne du dossier choisi, indenté comme enfant — plus à la racine.
- **20** `20-creation-validee-en-place.png` — Entrée : dossier créé DANS le sous-dossier choisi
  (vérifié disque : présent dans `.cache/mesa_shader_cache/`, absent de la racine fixture),
  cible dépliée, neuf sélectionné en place, miettes et pied qui suivent
  (`~/.cache/mesa_shader_cache/nouveau-doss…`).

Nettoyage : instance de vérification 2171658 tuée ; HOME fixture supprimé ; instances debug de
Gilles laissées intactes.

## Addendum — ligne vide après la ligne sélectionnée (bug d'affichage, signalé Gilles 2026-12-27)

Régression introduite le même jour par le correctif « création en place » : `index_creation`
renvoyait `Some(k)` même champ FERMÉ → toutes les lignes `≥ k` se décalaient de la hauteur du
champ (36 px), laissant un créneau VIDE juste après la ligne sélectionnée (capture utilisateur :
bande blanche entre `ProjetsAI` sélectionné et `SKD-review`).

**Correctif** : garde `creation.is_none() → None` dans `index_creation` — champ fermé, aucune
ligne insérée, lignes contiguës. Régression `creation_en_place_dans_le_sous_dossier_choisi`
étendue : champ fermé → `None` ; ouvert → `Some(parent+1)`. Workspace : **502 tests verts,
0 warning**.

**Re-vérification visuelle** : **21** `21-selection-sous-dossier-sans-ligne-vide.png` — HOME
fixture, `Documents` déplié, `ProjetsAI` sélectionné, champ fermé : aucune ligne vide, pas
uniforme 34 px (`Codex` → `ProjetsAI` → `bmad-build`), pied `~/Documents/ProjetsAI (root)`.

Nettoyage : instance de vérification 2175393 tuée ; fixture supprimée ; instances debug de
Gilles intactes.

## Addendum — Échap quitte l'application depuis le panneau bloquant (demande Gilles 2026-12-27)

Gilles : « quand la fenêtre de création de projet est ouverte, on ne peut pas quitter
l'application ; il faut pouvoir sortir si l'on ne souhaite pas créer de projet — la touche
Échap devrait pouvoir fermer l'application ».

**Décision (Gilles, 2026-12-27)** — la lecture « inerte » de REQ-03 cède pour cette touche :
panneau bloquant au-dessus + champ fermé → Échap QUITTE l'app. Hiérarchie en deux crans :
champ de création ouvert → Échap annule le champ (REQ-12, inchangé) ; champ fermé + bloquant →
`ViewportCommand::Close` (la fenêtre drop → `Drop` envoie `EngineCommand::Quitter` + acquit
moteur, idiom existant du ✕ titlebar) ; Clôturer → annuler (REQ-24, inchangé).

**Correctif** (`main.rs`) : fonction pure `decision_echap_panneau(mode, creation_ouverte)` +
branche du shell ; table pinnée `decision_echap_panneau_table_2026_12_27` (5 cas : bloquant+clos
→ Quitter ; clôturer+clos → Annuler ; champ ouvert → Rien ×2 ; pas de panneau → Rien).
Workspace : **503 tests verts, 0 warning**.

**Re-vérification visuelle** (HOME fixture) : champ ouvert puis Esc#1 → champ fermé, app
vivante (**22** `22-echap-1-champ-ferme-app-vivante.png`) ; Esc#2 → le PROCESSUS SORT
(vérifié `ps`).

Nettoyage : fixture supprimée ; l'instance de vérification s'est terminée par le geste lui-même
(pas de kill) ; instances debug de Gilles intactes.

## Addendum — polish visuel du champ de création + glyphes « + » / « ← » (demande Gilles 2026-12-27)

Gilles : « problème d'indentation et de police de "nouveau-dossier". Il ne devrait pas y avoir
de tiré, non plus entre "nouveau" et "dossier". Il y a également un carré, à gauche de
"nouveau-dossier"… le carré apparaît également quand on veut créer une nouvelle conversation
avec un agent. »

**Décisions (Gilles 2026-12-27, reportées)** : nom par défaut « nouveau dossier » SANS tiré
(le comp `value="nouveau-dossier"` cède pour ce wording) ; le carré est indésirable.

**Correctifs** (`panneau_projet.rs`, `rail.rs`, `dashboard.rs`) :

- **Indentation champ = colonne ENFANT** : `content_x = rect.left+6p+indent` avec
  `indent=(profondeur_parent+1)*LARGEUR_GUIDE*p`, `x_saisie = content_x+(LARGEUR_TWISTY+13+8)*p`
  (twist 20 + icône 13 + jour 8) → le texte s'aligne sur la colonne NOM des enfants du dossier
  sélectionné. Vérifié contre les enfants de profondeur 2 (~408-412 px), PAS contre les lignes
  profondeur 1 (Codex/bmad-build à 392) ; la tête de liste du comp ne reste que pour
  `$HOME`/sans sélection.
- **Police du champ 13.0** (les noms d'arbre rendent à 13 ; le comp `.row{font-size:.8rem}`).
- **« ＋ » U+FF0B → « + » ASCII** à tous les sites de rendu : champ de création, bouton
  Sessions + état vide contractuel (`W_SESSIONS_VIDE`), pill dashboard. Preuve fc-scan : la
  police proportionnelle embarquée (`Ubuntu-Light.ttf`, défaut egui 0.31) ne couvre PAS U+FF0B →
  carré ; aucun fallback ne le résout (constaté visuellement).
- **Nouveau finding même classe (sélecteur Sessions)** : le bouton retour « ← Sessions »
  (U+2190, absent d'Ubuntu-Light) rendait un carré — visible sur le chemin « créer une nouvelle
  conversation ». Correctif : flèche VECTORIELLE au trait (corps + deux barbes, MUTED 1.4p) +
  galley « Sessions » ; le wording contractuel survit mot pour mot (flèche dessinée, non typée).
  Geste retour re-vérifié (état identique à celui d'avant l'entrée dans le sélecteur).

**Re-vérification visuelle** (HOME fixture) :

- **23** `23-champ-en-place-indentation-plus.png`, **24** `24-champ-en-place-aligne-noms.png` —
  champ indenté dans la colonne enfant, « + » sans carré, nom aligné sur les enfants.
- **25** `25-sessions-plus-ascii.png` — panneau Sessions via rail : bouton d'en-tête
  « + Nouvelle conversation » ASCII ; état vide contractuel « … avec « + Nouvelle conversation ». ».
- **26** `26-selecteur-fleche-vectorielle.png` — sélecteur : flèche vectorielle « ← Sessions »,
  aucun carré ; roster vide = microcopy contractuelle.

**Findings latents (NON corrigés ce tour, tracés)** : même classe de tofu sur les surfaces chat
et hub dashboard — ▶ (cartes suggestion `chat.rs`), ■ (Arrêter), ▍ (caret streaming), →
(`W_BLOC_VIDE`), ✕ (en-tête chat), ● (`hub_stat`, visible seulement si session existe). La
surface chat n'est pas dans cette chaîne de bugs (pas re-vérifiée ce tour) ; tranche dédiée ou
décision produit sur une police embarquée plus complète → tracer au ticket.

Workspace : **503 tests verts, 0 warning** (`cargo test --workspace` après le dernier ajustement
de rendu).

Nettoyage : instance de vérification 2191335 tuée ; fixture `verify-home4` supprimée ;
instances debug de Gilles intactes.

## Addendum — entrées cachées masquées dans l'explorateur de création de projet (demande Gilles 2026-12-27)

Gilles : « je voudrais que les fichiers cachés n'apparaissent pas dans la fenêtre d'exploration
de fichier de la création de projet. il n'y a pas d'intérêt à ce qu'ils soient visible et cela
améliorera la visibilité. »

**Décision (Gilles, 2026-12-27)** — les comps sont silencieux sur le sujet (aucune mention des
dotfiles) : le trou se comble par cette décision. Les entrées cachées (préfixe « . », dossiers
comme fichiers) sont MASQUÉES à l'arborescence. La vacuité `vide` reste la vérité DISQUE (toutes
entrées comprises) : un dossier à contenu exclusivement caché ne porte ni twisty ni « (vide) » —
même idiom que « fichiers seuls ».

**Correctif** (`panneau_projet.rs`) : filtre `nom.starts_with('.')` dans `lire_dossier` +
régression pinnée `fichiers_caches_masques_a_l_arborescence` (cachés masqués / visibles montrés ;
contenu exclusivement caché = contenu disque, rien à dérouler). Workspace : **504 tests verts,
0 warning**.

**Re-vérification visuelle** (HOME fixture `.cache`/`.ssh`/`Documents/ProjetsAI`) : l'arborescence
ne montre que « Documents » — `.cache` (y compris `mesa_shader_cache` créé par l'app au lancement)
et `.ssh` masqués (**27** `27-arborescence-sans-fichiers-caches.png`).

Nettoyage : instance de vérification terminée ; fixture supprimée ; instances debug de Gilles
intactes.

## Addendum — « + » aligné au milieu de la cellule + majuscule « Nouveau dossier » (demande Gilles 2026-12-27)

Gilles : « alignes horizontalement le "+" avec le texte "nouveau dossier". Qu'ils soient aligné au
milieu de la cellule… et que tu mettes une majuscule à "nouveau" ».

**Correctifs** (`panneau_projet.rs`) :

- **Centrage cellule de saisie** : la cellule du TextEdit reçoit une hauteur = `row_height` de la
  police 13 px, centrée sur `rect.center().y` (egui pose le widget EN HAUT de la ui — et
  `vertical_centered` centre horizontalement, pas verticalement : piège documenté en commentaire).
  Le « + » (déjà centré sur `rect.center().y`) et le texte partagent donc le milieu de la cellule.
- **`W_NOM_DEFAUT` = « Nouveau dossier »** (majuscule — demande Gilles ; le comp cédait déjà pour
  le tiré).
- **Bug découvert en vérification** : cas TÊTE de liste (aucune sélection, création à $HOME) — le
  champ se peignait CHEVAUCHANT la ligne 0 (`index_creation` = None → aucun créneau réservé).
  Corrigé : `Some(0)` quand le champ est ouvert → le créneau pousse les lignes (comp `.new-input`),
  jamais de chevauchement ; régression pinnée dans `creation_en_place_dans_le_sous_dossier_choisi`.

**Re-vérification visuelle** (HOME fixture) : mesures pixel — tête : bande 252-287 (centre 269.5),
texte 266-275 (centre 270.5) ; en place sous Documents sélectionné : bande 288-321 (centre 304.5),
texte 300-309 (centre 304.5 — exact). « + » aligné sur le texte dans les deux cas.
**28** `28-champ-tete-centre-sans-chevauchement.png`, **29** `29-champ-en-place-plus-aligne-texte.png`.

Workspace : **504 tests verts, 0 warning**. Nettoyage : instance de vérification terminée ; fixture
supprimée ; instances debug de Gilles intactes.

## Addendum — vue immobile à l'ouverture du champ + re-sélection annule la création (demande Gilles 2026-12-27)

Gilles : « dès que je clique sur le bouton, l'affichage descend et "Nouveau dossier" s'affiche en
bas de la fenêtre. Il ne faut pas qu'il bouge. » + « si je sélectionne un autre dossier [avec le
champ ouvert], je voudrais que cette action annule tout simplement la création du répertoire. »

**Décisions (Gilles, 2026-12-27)** :

1. L'ouverture du champ de création ne bouge PAS la vue : plus de `scroll = 0` dans
   `lancer_creation`, plus de saut one-shot vers le champ (`saute_vers_champ` supprimé de
   `Creation`). Le champ s'insère en place ; si sa ligne est hors vue, l'utilisateur défile —
   la vue reste où elle est.
2. Changer la sélection avec le champ OUVERT annule la création (`selectionner`) — pas de
   re-ciblage silencieux dans le nouveau dossier ; un clic sur la même ligne ne fait rien ;
   `valider_creation` prend le champ AVANT de sélectionner → jamais d'auto-annulation après
   création. Tous les chemins de sélection (clic, ↑↓, Entrée, miettes) passent par
   `selectionner` → comportement cohérent.

**Tests** : `reselection_annule_la_creation` (même ligne survit / autre dossier annule / valider
après annulation = no-op) ; assertions scroll inchangé mises à jour dans les deux tests
d'ouverture. Workspace : **505 tests verts, 0 warning**.

**Re-vérification visuelle** (fixture 12 dossiers, vue scrollée en bas) : ouverture du champ —
lignes du haut aux MÊMES y (252/281 avant et après), seul le créneau du champ s'insère après la
ligne sélectionnée (**30** `30-champ-ouvert-vue-immobile.png`) ; re-sélection — champ disparu,
lignes contiguës, nouvelle sélection active (**31** `31-reselection-annule-creation.png`).

Nettoyage : instance de vérification terminée ; fixture supprimée ; instances debug de Gilles
intactes.

## Addendum — puce du hub en carré : cercle vectoriel (finding latent tracé, confirmé Gilles 2026-12-27)

Gilles : « Un carré apparaît encore ici » (capture annotée de la ligne d'état du hub,
« ● 0 travaillent · 0 à la table »). C'est le finding latent tracé à l'addendum « glyphes » :
le « ● » U+25CF est absent d'Ubuntu-Light (police proportionnelle embarquée d'egui).

**Correctif** (`dashboard.rs`) : `hub_stat` ne contient plus le glyphe (« N travaillent · M à la
table » + « — complète ») ; la puce du comp `.hub .d` est PEINTE AU VECTOR (`circle_filled`,
rayon 2.6 px) — même décision que la flèche « ← Sessions » et le « + » ASCII : le wording du comp
survit sans dépendance de glyphe. Le miroir INV-2 est conservé : puce FAINT au repos, ACCENT ssi
`en_cours > 0`. Le groupe [puce + jour + texte] reste centré sur le hub. Wording pinné mis à
jour (`hub_stat_wording`). Workspace : **505 tests verts, 0 warning**.

**Re-vérification visuelle** (HOME réel, cockpit) : rond gris net devant « 0 travaillent · 0 à la
table », aucun carré (**32** `32-hub-puce-vectorielle.png`).

Nettoyage : instance de vérification terminée ; instances debug de Gilles intactes.
