# Preuve — pastille image dans un champ vide (2026-12-29)

## Bug signalé par Gilles

Dans le textarea du chat, la pastille image (vignette + ✕, liseré blanc) apparaît au
milieu du champ avec un gros espace avant elle, alors qu'elle doit être collée à
gauche / au curseur. Le cas reproduit est le **champ vide** : image jointe sans texte.

## Cause racine

`peindre_composer` (`bmad-ui/src/chat.rs`) appliquait une largeur minimale de 180 px
(hint complet) à tous les segments texte. Avec un champ vide + image, le segment
texte vide **avant** la pastille réservait 180 px → pastille poussée au milieu.

## Correctif

Minimum de largeur par segment texte :

- **180 px** si `nb_segments == 1` (hint complet) ;
- **120 px** si c'est le dernier segment (`idx + 1 == nb_segments`) — cible de clic
  pour continuer la saisie après une pastille (12 px rendait ce segment quasi
  non cliquable) ;
- **12 px** sinon.

## Preuve visuelle (revue dans le cas exact du bug)

- `03-champ-vide-pastille.png` — image jointe (dialogue de fichiers, `probe-vision.png`)
  dans un champ vide : pastille collée à gauche, aucun espace parasite.
- `04-saisie-apres-pastille.png` — clic dans le champ puis saisie « salut » :
  le texte apparaît **après** la pastille, pas avant.
- `01-champ-vide-pastille-a-gauche.png`, `01b-zoom.png`, `02-texte-apres-pastille.png` —
  prises intermédiaires de la même passe (zoom sur la rangée du composer).

Méthode : build `cargo build -p bmad-ui`, app relancée, chat ouvert, capture via
helper stdio `/tmp/cu.sh` (pont Bionic : `screenshot` renvoie « Invalid URL »).

## Vérification

- `cargo build -p bmad-ui` : vert.
- `cargo test --workspace` : vert.