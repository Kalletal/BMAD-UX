# Preuve visuelle — pastille image à liseré blanc, sans espace parasite (2026-12-29)

Demandes Gilles : (1) supprimer le gros espace entre le curseur et la miniature
introduit par le flux horizontal ; (2) liseré blanc autour du champ image inséré,
comme dans Bionic.

## Cause de l'espace
Le minimum de largeur de 180 px (pour l'hint) était appliqué à TOUS les segments
texte, y compris le segment vide créé par le découpage au curseur : il réservait
180 px avant/après la vignette.

## Correctif (`bmad-ui/src/chat.rs`)
- Minimum 180 px seulement pour le premier segment ; 12 px pour les suivants.
- Pastille : vignette + ✕ dans un cadre arrondi (rayon 6) à liseré blanc
  (`BLANC_DOUX`), fond P2 — ✕ toujours dessiné et enregistré.

## Captures (helper stdio `/tmp/cu.sh`, fenêtre BMAStudio 1280×800)
- `01-pastille-lisere-blanc.png` — « Regarde cette image » + pastille collée au texte.
- `01b-zoom.png` — zoom : liseré blanc, vignette et ✕ dans la pastille.
- `04-apres-suppression.png` — clic ✕ : pastille retirée, texte intact.

## Vérification
`cargo test --workspace` vert (16 suites, 621 tests).