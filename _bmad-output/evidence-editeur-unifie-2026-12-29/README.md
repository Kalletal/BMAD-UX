# Preuve — éditeur unifié du composer (2026-12-29)

## Bugs signalés par Gilles

1. Espace entre le curseur et la pastille image insérée, quel que soit son emplacement.
2. Le curseur ne démarre pas au début de la ligne (retrait parasite).
3. Image insérée au milieu d'une phrase puis supprimée : curseur bloqué, le début de
   la phrase ne se supprime plus.
4. Suppression du texte : l'espace vide au début du champ grandit.
5. Collage presse-papiers (image) ne fonctionne plus du tout.

## Cause racine

Un `TextEdit` par segment, dans un `ui.horizontal` : chaque widget porte une marge
interne de 4 px (défaut egui 0.31) et le layout ajoute des espacements — d'où le
décalage. Surtout, plusieurs curseurs widget = aucune traversée de frontière :
Backspace dans un segment vide après une pastille ne pouvait jamais atteindre le
texte d'avant, et le focus restait sur l'ancien segment après insertion.

Collage : egui-winit intercepte Ctrl/Cmd+V sur Linux et ne produit que
`Event::Paste` (texte). Avec un presse-papiers image seul, **aucun événement**
n'arrive — toute détection sur `key_pressed`/`i.modifiers` est structurellement
aveugle. Seuls le `Paste` (texte présent) et le relâchement de V avec Ctrl sont
observables.

## Correctif (`bmad-ui/src/chat.rs`)

- **Éditeur unifié** : un seul curseur logique (`curseur_segment`,
  `curseur_caractere`), texte et pastilles dessinés contiguëment par le painter
  (un seul retrait de 12 px). Fonctions pures de déplacement/suppression qui
  franchissent les frontières image/texte et fusionnent les segments.
- **Collage image** dans la boucle d'événements : `Event::Paste` ou relâchement
  de V avec Ctrl → pixels d'abord, sinon chemin de fichier chargé (jamais collé
  en texte). Focus repris après le dialogue de fichiers.
- Tests : `curseur_unifie_frontieres_image_texte`, repli chemin presse-papiers,
  aller-retour arboard Wayland.

## Preuve visuelle (cas exacts signalés)

- `04-texte-saisi.png` — saisie « Analyse cette image », curseur juste après le texte.
- `06b-pastille.png` — image jointe au curseur : pastille collée au texte, sans espace.
- `07b-saisie-apres-pastille.png` — « suite » saisi **après** la pastille.
- `08-backspace-8.png` — 8× Backspace : « suite » + pastille + « e » supprimés,
  le texte d'avant continue de s'effacer (aucun blocage).
- `09-champ-vide-curseur-debut.png` — champ vidé : hint revenu, curseur au début.
- `12-ctrl-v-texte.png` — Ctrl+V texte : « Colle TEXTE_COLLE ».
- `15-ctrl-v-image-v2.png` — Ctrl+V image (presse-papiers image seul, détenteur
  persistant) : pastille insérée au curseur, sans texte parasite.
- `11-ctrl-v.png`, `13-ctrl-v-image-reessai.png`, `14-ctrl-v-image.png` — tentatives
  avant le diagnostic egui-winit (aucune insertion : preuve de la cause racine).

Méthode : build `cargo build -p bmad-ui`, captures via helper stdio `/tmp/cu.sh`.
`cargo test --workspace` vert (341 tests bmad-ui).

## Correctif suivant — croix de suppression inopérante (2026-12-29)

Reproduction : `16-pastille-repro.png` (pastille jointe), `17-apres-clic-croix.png`
(clic sur la croix : pastille toujours là). Cause : l'`interact` du champ entier
était enregistré APRÈS les `interact` des croix ; egui tranche les chevauchements
au profit du widget enregistré en dernier (« In tie, pick last = topmost »,
`hit_test.rs`) — le champ avalait le clic. Correctif : champ enregistré d'abord,
croix ensuite. Preuve : `18-pastille-avant-croix.png` → `19-apres-clic-croix-fix.png`
(pastille supprimée, hint revenu) et `20-saisie-apres-croix.png` (clic champ +
saisie toujours OK).

## Correctif suivant — vignette dépassant le liseré (2026-12-29)

La vignette occupait toute la hauteur de la pastille et était dessinée après le
liseré : elle le recouvrait en haut et en bas. Correctif (unique site de
peinture des pastilles, valable pour toutes les images) : vignette réduite de
4 px sur tous les côtés et liseré retracé après la vignette. Preuve :
`21-pastille-lisere.png` et zoom `21b-zoom-pastille.png` — liseré visible sur
les quatre côtés.

## Correctif suivant — latence de frappe (2026-12-29)

Oui, introduite par les modifications : `vignette_texture` redédecodait le PNG
depuis les octets à chaque cadre. Banc headless `bench_cadre_composer` :
**14,15 ms/cadre avec une pastille contre 0,73 ms sans**. Correctif : cache des
textures décodées (clé = hash des octets + variante de taille, pastilles et
bulles) et `request_repaint_after` cadencé sur le clignotement au lieu d'un
repaint continu. Après : **0,76 ms/cadre avec pastille**. Preuve visuelle :
`22-saisie-fluide.png`.