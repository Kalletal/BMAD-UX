# Preuve visuelle — composer : hauteur fixe, bouton hors champ, suppression (2026-12-29)

Demandes Gilles : (1) ajouter une image ne doit pas changer la hauteur du textarea ;
(2) la suppression d'image cassée depuis le changement de police ; (3) le bouton joindre
doit être **hors** du champ, comme dans le mockup `chat-image-attachment.html`
(`.crow` : bouton rond 38 px, champ, Envoyer).

## Causes racines trouvées
- Hauteur : `hauteur_composer_segments` ajoutait +36 px par image.
- Suppression : le ✕ n'était dessiné/enregistré que sous `resp_x.hovered()` et la rangée
  image sortait du cadre visible (métriques Inter plus hautes que Ubuntu-Light) → ✕
  inatteignable. De plus, le ScrollArea ne clippe pas la rangée (clip hérité du panneau).
- Bouton : peint à l'intérieur du champ depuis le fix « bouton visible » de la 4.2.

## Correctif (`bmad-ui/src/chat.rs`)
- Hauteur = `hauteur_composer(lignes de texte)` uniquement ; les vignettes vivent en
  bandeau horizontal peint en absolu à gauche de la première ligne, bornées à la hauteur
  interne du cadre ; les TextEdit sont décalés de la largeur du bandeau.
- ✕ toujours dessiné et toujours enregistré (`ui.interact` inconditionnel).
- Rangée `.crow` du mockup : cercle joindre 38 px à gauche du champ, Envoyer à droite.

## Captures (helper stdio `/tmp/cu.sh`, fenêtre BMAStudio 1280×800)
- `02-chat-sans-image.png` — bouton hors champ, champ 33 px.
- `07-vignette-et-x.png` — image jointe : hauteur inchangée, vignette + ✕ dans le champ.
- `08-apres-suppression.png` — clic ✕ : image retirée, champ vide, hauteur identique.

## Vérification
`cargo test --workspace` vert (16 suites, 621 tests).