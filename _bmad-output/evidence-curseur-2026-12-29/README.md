# Preuve visuelle — insertion au curseur + collage de fichier (2026-12-29)

Demandes Gilles : (1) l'image doit s'insérer au curseur clignotant, pas en tête de
ligne ; (2) coller une image copiée depuis un gestionnaire de fichiers doit insérer
sa miniature, pas son chemin en texte.

## Causes racines
- L'insertion ne connaissait que le segment focusé : l'image était ajoutée après tout
  le segment texte, et le bandeau la réaffichait en tête. La position dans le texte
  (curseur clignotant) n'était jamais lue.
- Le collage : le handler Ctrl+V lisait le presse-papiers mais ne le consommait pas —
  le TextEdit collait donc en plus le texte (chemin de fichier). Et le presse-papiers
  d'un fichier copié ne porte que l'URI du fichier, pas les pixels.

## Correctif (`bmad-ui/src/chat.rs`)
- `curseur_caractere` lu dans l'état du TextEdit focusé ; `inserer_image` découpe le
  segment texte à cet index et insère l'image entre les deux moitiés.
- Flux horizontal unique du champ : texte et vignettes défilent dans l'ordre des
  segments (hauteur fixe conservée, vignettes bornées au cadre).
- Collage : pixels d'abord, sinon première ligne du presse-papiers traitée comme un
  chemin d'image (PNG/JPEG/WebP, 16 MiB) ; Ctrl+V consommé quand une image est
  trouvée, avant l'allocation du TextEdit. Texte pur : collage normal inchangé.

## Captures (helper stdio `/tmp/cu.sh`, fenêtre BMAStudio 1280×800)
- `02-texte-saisi.png` — « Regarde cette image » saisi.
- `03-image-au-curseur.png` — curseur après « Regarde » : vignette insérée entre
  « Regarde » et « cette image ».
- `12-recapture.png` — copie de fichier dans Nautilus puis collage : miniature
  insérée au curseur (« Regarde cette | image »), aucun chemin collé.

Note : le harnais d'automation envoie les lettres en positions physiques US
(« v » → « c » sur AZERTY) ; la vérification du collage a donc utilisé un déclencheur
temporaire debug, retiré après la preuve. Le chemin Ctrl+V est celui d'un vrai
clavier AZERTY (keysym « v »).

## Vérification
`cargo test --workspace` vert (16 suites, 621 tests).