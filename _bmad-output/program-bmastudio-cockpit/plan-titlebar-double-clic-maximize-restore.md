---
title: 'Titlebar : double-clic sur la zone drag = bascule maximize/restore (déplacement au premier mouvement)'
type: feature
ticket: ''
created: '2026-12-24'
status: built
baseline_revision: '38bd436'
route: oneshot
route_source: user-direct
risk: low
review: none
review_source: user-direct
lenses_ran: []
context:
  - bmad-ui/src/main.rs
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** demande utilisateur 2026-12-24, verbatim : « Est ce qu'il serait facilement faisable de mettre en place l'agrandissement, et le fenêtrage de la fenêtre de l'application par double clic sur la barre de titre ? Car, actuellement, cette fonction ne se fait que par le clic sur le bouton associé de la barre de titre. » Le double-clic sur la titlebar (bascule maximize/restore) est la convention attendue des WM de bureau ; elle manquait.

**Approach:** branche double-clic sur la zone drag (`drag_resp.double_clicked()` → `ViewportCommand::Maximized(!maximized)`, la MÊME commande que le bouton maximize — pas de seconde source de vérité). La revue visuelle a exposé un **bug latent réel** : le StartDrag était envoyé au pressage — la session de déplacement Wayland prend un grab sur le pointeur et AVALE le relâchement (log app : pressages seuls, jamais de relâchements) → egui ne voyait aucun clic → le double-clic était impossible pour tout utilisateur réel. Correctif : StartDrag envoyé au **premier mouvement ≥ 3 px** depuis l'origine du pressage (cumulé, bouton primaire, une fois par pressage, uniquement pour un pressage tombant sur la zone drag).

**Est-ce un bug de régression ?** Non vis-à-vis du contrat figé : la ligne « Chrome fenêtre » d'EXPERIENCE.md ne listait que boutons + zone drag + alt+Enter, et le double-clic n'apparaît dans aucune spec ni maquette (vérifié par grep). Mais le bug de relâchement avalé est réel, latente, et est corrigé ici.

## Boundaries & Constraints

**Always:** les boutons fenêtre gardent la priorité au pointeur (un double-clic sur un bouton ne vient jamais à la zone drag) ; StartDrag cantonné aux pressages PRIMAIRES tombant sur la zone drag ; la bascule réutilise la commande viewport du bouton maximize ; wordings/geometry de la titlebar inchangés.

**Never:** maximiser sur un geste avec mouvement (≥ 3 px → déplacement seulement ; la tolérance de clic d'egui, 6 px `max_click_dist`, garantit que le relâchement ne compte plus comme clic) ; envoyer StartDrag sans pressage dans la zone (un pressage + mouvement ailleurs dans l'app n'ouvre jamais de session de déplacement).
</frozen-after-approval>

## Implementation Notes

- Fichier touché : `bmad-ui/src/main.rs` uniquement — `draw_titlebar`.
- Redesign StartDrag : temp `titlebar_drag_sent` démarre à VRAI ; armé (faux) à chaque pressage primaire dans la zone (flag widget `is_pointer_button_down_on` = filtre de priorité déjà éprouvé) ; déclenché par déplacement CUMULÉ `press_origin → latest_pos > 3 px` avec bouton primaire enfoncé (pas le delta frame-par-frame : un drag lent à 1 px/frame ne l'aurait jamais franchi) ; `!double_clic` en garde. Le ré-armement à chaque pressage est idempotent et survit à l'état « relâchement avalé » où egui croit encore le bouton enfoncé après une session de déplacement.
- 3 tests headless (`tests_titlebar`, séquences multi-frames sur un même ctx, commandes viewport capturées dans la closure `ctx.run`) : `double_clic_zone_drag_bascule_maximize`, `mouvement_sous_pression_declenche_start_drag`, `pressage_sans_mouvement_aucune_commande`.
- Note datée ajoutée à la ligne « Chrome fenêtre » d'EXPERIENCE.md (idiome décisions datées inline du dépôt).

## Review Triage Log

Aucune revue formelle lancée : slice micro-UI sur demande directe de l'utilisateur (précédent : `plan-caption-palette-explicative.md`, même route) ; couvert par les 172 tests headless + la vérification visuelle AGENTS.md ci-dessous. Aucun workflow BMad n'exigeait de reviewers indépendants pour ce slice.

## Verification

**Commands:**
- `cargo test -p bmad-ui` -- SUCCESS : 172 passés (169 + 3 `tests_titlebar`).
- `cargo build --workspace` -- SUCCESS.

**Revue visuelle AGENTS.md 2026-12-24 (backend computer-use-linux/portal, fenêtre BMAStudio) — preuves dans `preuves-visuelles/titlebar-double-clic/` de cet epic :**

Les gestes injectés par le portal ne tiennent pas les timing nominaux d'egui (aller-retour entre deux clics injectés ~1,6–6,4 s > fenêtre de double-clic 0,3 s ; durée pressé→relâchement d'un drag injecté ~0,7–1,0 s, parfois > 0,8 s = durée de validité du clic `max_click_duration`) — artefacts PURS du harnais de test : un double-clic humain réel tient en ~0,1 s par pression. La preuve de geste a donc été faite sur un **build TEMP** (fenêtre de double-clic 10 s + durée de clic valide 5 s + instrumentation `eprintln!` horodatée). Constanates TEMP et instrumentation **retirées avant commit** (build nominal = défauts egui 0,3 s / 0,8 s — vérifié grep RAS + tests verts).

- `01-apres-double-clic-maximize.png` — double-clic sur la zone drag à l'état fenêtré : log app `DOUBLE_CLIC maximized=false`, bounds 1280×800 @ (353,216) → **1853×1168 @ (67,32)** (maximisé, mêmes bounds que les autres fenêtres maximisées du bureau).
- Restore — second double-clic à l'état maximisé : log app `DOUBLE_CLIC maximized=true`, bounds de retour à **1280×800 @ (353,216)**.
- `02-apres-drag-40px-deplacement.png` — drag 40 px sur la titlebar : log `START_DRAG` ~70 ms après le pressage, bounds x 353 → **393** (+40 px, la fenêtre suit le pointeur) ; le geste simple ne maximise jamais.
- Fumage build nominal (après retrait des constantes TEMP) : lancement + drag 40 px → x 353 → 393 ✓ ; instances de revue terminées, aucune instance `bmad-ui` laissée en cours.

**Constat latente corrigée (finding daté):** StartDrag au pressage → grab de déplacement Wayland → relâchements avalés → tous les clics invisibles à egui (donc double-clic impossible, et tout clic de la titlebar sujet à l'habituel « premier clic mort »). Corrigé par le déclenchement au mouvement ; verrouillé par `pressage_sans_mouvement_aucune_commande`.

## Addendum — icône d'état du bouton maximize (demande utilisateur, même jour)

Gilles a demandé la modification de l'icône du bouton pour le passage en fenêtré : quand la
fenêtre est maximisée, le bouton affiche le glyphe « restore » (deux carrés arrondis
chevauchés — arrière haut-gauche, avant bas-droite — dans l'idiome filaire 12×12 stroke 1.4
du comp) ; à l'état fenêtré, le carré simple du comp figé. Sélection du kind par la MÊME
variable `maximized` que la commande envoyée au clic — l'icône ne peut pas diverger de l'action.

- `IconKind::Restore` + branche de peinture dans `draw_window_icon` ; choix du kind au site
  du bouton dans `draw_titlebar` ; aucun changement de commande ni de géométrie de bouton.
- Vérification visuelle (build TEMP durée de clic valide 5 s pour l'injection portal —
  constante retirée avant commit, grep RAS) :
  - `03-fenetre-icone-maximize-carre.png` — état fenêtré : carré simple (comp figé inchangé).
  - `04-fenetre-maximisee-icone-restore.png` — état maximisé (clic du bouton) : deux carrés
    chevauchés, lisibles au recadrage ×5.
  - `05-fenetre-restauree-icone-maximize-carre.png` — clic du bouton à l'état maximisé :
    retour fenêtré (bounds 1280×800 @ 353,216) et icône de nouveau au carré simple.
- `cargo test -p bmad-ui` -- SUCCESS : 172 passés. `cargo build --workspace` -- SUCCESS.
- Clause ajoutée à la ligne « Chrome fenêtre » d'EXPERIENCE.md.
<EOF>