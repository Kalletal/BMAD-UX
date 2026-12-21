# Revue visuelle E05-REQ-08 — fenêtre Réglages au comp regfloat.png (story 3.3, S3)

Date : 2026-12-21 — build `cargo build --workspace` propre (0 warning), `cargo test -p bmad-ui` :
**55 verts** (53 existants + `rect_fermer_dans_l_entete_du_comp` + `clic_x_referme_la_couche_reglages`).

## Méthode et contrainte d'environnement (AGENTS.md 2026-12-17)

Revue visuelle faite sur le **build réel** (fenêtre gardée ouverte, captures ci-dessous).
Contrainte constatée : dans cette session, l'injection clavier/souris du MCP computer-use-linux
est **refusée** (`RemoteDesktop … AccessDenied: Invalid session`, pas d'`/dev/uinput`, ni
`xdotool`/`ydotool`) — `doctor()` le confirme ; les captures d'écran, elles, fonctionnent.
Les interactions live (clic ✕, clic « Tester la connexion », ouverture par l'icône rail) sont
donc **impossibles à rejouer ici** ; elles sont couvertes par :

- le test headless rail `clic_x_referme_la_couche_reglages` (clic synthétique sur le rect du ✕,
  signal `fermer` + pop de pile identique à Esc) ;
- le non-régression des 53 tests existants (backdrop, pile Esc, persistance) ;
- pour la peinture, un **build instrumenté temporaire** (injection d'état par variables
  d'environnement `BMAD_E05_*` : ouverture de la couche, états ping semés, onglet, switch web,
  défaut modèle). Ce code temporaire a été **retiré** avant la capture finale
  (`grep BMAD_E05 bmad-ui/src` vide ; build + tests rejoués après retrait). Les captures
  01–07 proviennent de ce build instrumenté ; la 00 du build final livré.

## Captures et ce qu'elles prouvent

| Capture | Preuve |
|---|---|
| `00-cockpit-avant.png` | Build final, sans couche : catalogue/rail/barre de statut intacts après la restructuration Area (pas de régression du chrome). |
| `01-reglages-srv-initial.png` | Comp : en-tête « Réglages » + sous-titre fp-role + ✕ (tracé à la main) ; ligne web en tête (label micro gras, switch éteint, état « Éteint — … », mention droite) ; onglets pilule ; corps 2 colonnes ; intro générique OQ2 (aucun serveur/modèle nommé) ; libellés entiers (« URL DE BASE DU SERVEUR », « CLÉ API (OPTIONNELLE) », « TIMEOUT (S) ») ; placeholder « Aucune clé requise en local — laisse vide » ; boîte numérique Timeout = 30 ; dropdown inerte « — » sans ping ; panneau droit « CE QUE FAIT LE TEST » (3 étapes numérotées) + « LES TROIS ÉTATS — PAS UN QUATRIÈME » (dot « Test en cours » pulsé). Chrome S1 (pastille, pied « Échap referme ») absent. |
| `02-reglages-srv-ping-ok.png` | DROPDOWN_OK : « Connecté — serveur joignable » + subline latence/nombre ; tag « Vérifié par le ping » (crochet tracé à la main) ; ComboBox activé (options = ids du ping, sélection par clic — géré par egui). |
| `03-reglages-srv-echec-eteint.png` | INV-2 : dot rouge + « Injoignable » + boîte RED-dérivée avec wording figé 3.2 + « Réessayer ». Jamais d'impasse. |
| `04-reglages-srv-timeout.png` | INV-2 : wording timeout citant le champ configuré (« Pas de réponse en 2 s — … », config isolée timeout_s=2). Boîte numérique affichant la valeur configurée. |
| `05-reglages-web-actif.png` | E05-REQ-06 : switch activé (accent, knob clair) + wording « Activé — les agents peuvent chercher sur le web (SearXNG, sans clé). » ; inertie conservée (aucun consommateur du flag avant P5). |
| `06-reglages-mcp.png` | Sous-titre fp-role par onglet (« Serveurs MCP · sélection des outils par session ») ; ligne web présente sur les deux onglets ; corps MCP vide honnêtement (borne epic P5). |
| `07-reglages-modele-inerte.png` | DROPDOWN_INERT : défaut persisté « mixte-8b-cpu » affiché inerte (boîte peinte sans interaction), note d'honnêteté permanente. (Le switch web « Activé » ici reflète la persistance 3.1 : l'état semé du scénario 5 avait été écrit dans la config isolée — aller-retour disque intact.) |

## Findings corrigés pendant la revue visuelle

1. **Carte tronquée à gauche** : la géométrie OQ1 (min(1560,98vw)×min(840,90vh)) dépasse le
   panneau central (le rail l'occupe) ; le painter `ui` était rogné au panneau → bord gauche
   coupé. Corrigé : les couches sont peintes depuis une `egui::Area` plein écran non
   interactive au-dessus des panneaux (`Order::Middle` > `Background`) ; face-pop et couches
   restent mutuellement exclusifs (chaque backdrop bloque le déclencheur de l'autre).
2. **Tofu de glyphe** : « ✕ » (U+2715) et « ✓ » (U+2713) tombent en carrés manquants dans la
   police embarquée → tracés à la main (deux traits croisés ; crochet vert), indépendants de la
   fonte.

## INV-1 / INV-2 / contrat

- INV-1 : la refonte n'ajoute aucun appel réseau — aucun chemin modèle, aucun `reqwest` dans
  `reglages.rs` ; `ping.rs` intact (wording/classification non touchés). Le replay réseau live
  (stub + port mort) n'a pas pu être rejoué par clic dans cette session (injection refusée) ;
  les trois états affichés proviennent des mêmes valeurs `EtatPing` que 3.2 et du même
  `ping::wording` — l'invariance est structurelle (code ping non modifié, tests 3.2 verts).
- INV-2 : les trois états + wording par cas + Réessayer conformes aux captures 02/03/04.
- Persistance/parser intacts (tests 3.1 verts ; capture 07 montre l'aller-retour disque).
- Esc et ✕ referment la couche du dessus ; pile dessous intacte (tests rail verts).

## Reste ouvert / risque connu

- Le bouton du dropdown (egui `ComboBox`) garde le frame widget par défaut du style transplanté
  (fond plus clair que les champs de saisie) — le plan imposait `egui::ComboBox` comme idiome
  widget ; l'écart visuel avec le comp est mineur et documenté ici.
- Interaction live non rejouée dans cette session (contrainte environment, dit explicitement
  ci-dessus) : clic ✕ couvert par test headless ; sélection d'option du dropdown et clic ping
  reposent sur les widgets egui (popup/sélection gérés par egui) et sur le dispatch inchangé.

## Rejeu live par la session orchestrateuse (2026-12-21, après step-03)

Environnement : cette session possède le MCP computer-use-linux. `doctor()` confirme l'entrée
**clavier** via le portal RemoteDesktop (`can_send_development_input: true`), mais la route
**pointeur** est cassée ici aussi (`click` → `Invalid URL`, identique avec pid, window_id et
relative) — le rejeu pointer live reste impossible, dit explicitement (AGENTS.md).

Rejeu live sur le **binaire livré** (config isolée `XDG_CONFIG_HOME=/tmp/bmad-e05req08-live`,
stub `stub_modeles.py fast` sur le port 1234) :

| Capture | Preuve |
|---|---|
| `live-00-cockpit.png` | Build livré, sans couche : cockpit intact (refactor Area : pas de régression du chrome). |
| `live-01-reglages-ouvert.png` | Ouverture clavier (Shift+Tab → icône Réglages, Entrée) : le binaire livré rend le comp — en-tête + fp-role + ✕, ligne web en tête, onglets pilule, intro générique OQ2, panneau droit (3 étapes + 3 états), boîte modèle inerte « — », géométrie OQ1. |
| `live-02-esc-ferme.png` | Esc referme la couche (E05-REQ-01), catalogue intact dessous. |

Observations sur le binaire livré (envoyées à la revue) :
1. **Libellé URL à moitié caché** (`champ_texte` : le curseur n'avance pas après la galley, la
   saisie 36 px recouvre le bas du libellé) — ligne LABELS non conforme au comp.
2. **Bande web sur-saturée** : (46,75,114) contre comp (28,35,46) ; identique dans la capture
   instrumentée 01 — le tint au code est accent@20/255 mais le rendu montre une alpha effective
   ~0,33 (double dessin / double blend à diagnostiquer) — ligne WEBTOP non conforme au comp.

Journal stub (`log-live-inv1-stub.txt`) : la ligne unique « REQU 14:15:13 /v1/models » est le
curl de vérification de l'orchestrateur au démarrage du stub — pas un ping de l'app. Zéro
requête émise par l'app elle-même (route pointeur hors service, aucun clic « Tester la
connexion » possible) ; INV-1 reste couvert structurellement (ping.rs inchangé, dispatch
inchangé, tests headless verts).

## Correctifs post-revue (2026-12-21, second passage)

1. **Libellé recouvert** (`champ_texte`) : le curseur avance maintenant au-delà du rect de la
   galley du libellé (même idiome que les sites intro/note) avant l'espacement de 6 px — la
   saisie 36 px ne recouvre plus le bas du libellé. Vérifié sur capture fraîche :
   `cal-urllabel.png` (« URL DE BASE DU SERVEUR » entier au-dessus du champ).
2. **Teinte de la ligne web** : constante `TEINTE_WEB` (canaux du token ACCENT) calibrée par
   échantillonnage pixel de captures fraîches contre `regfloat.png` (médianes des lignes propres
   de la bande, hors texte/switch) : codé 20/255 → (46,75,114) [finding] ; codé 2 → (29,39,60)
   (`cal-01-web-band.png`) ; codé 1 → (27,35,51) contre comp (28,33,43) (`cal-02-teinte1.png`).
   Choix : 1/255, plus petit alpha non nul de ce chemin de blend — R/G conformes, le reliquat
   +8 sur B est le plancher du quirk systémique de blend (suivi séparément) ; un alpha 0
   supprimerait totalement la teinte. Captures de calibration conservées dans ce dossier.
3. **Label web au token TEXT + gras simulé** : second tracé décalé de 0,5 px gardé après jugement
   de netteté sur zoom ×4 d'une capture fraîche (`cal-label-zoom.png` : traits nets, pas de
   ghosting) — aucune fonte embarquée.
4. **Convention `* p`** : les hauteurs nues 36.0 (champ_texte, peindre_boite_inerte, rangée
   rrowline) sont multipliées par `pixels_per_point` (rendu identique à p=1).
5. **main.rs** : commentaire de l'Area corrigé (la garantie réelle : `interactable(false)` ne
   downgrade que le widget « move » propre de l'Area en `Sense::hover` ; les widgets enfants des
   couches restent interactifs — c'est ce qui porte le clic ✕) ; garde `facepop.opened_at.is_none()`
   ajoutée au handler Enter en miroir de Ctrl+K (les couches peignent au-dessus du face-pop).
6. **Paragraphe Journal stub** corrigé plus haut (la ligne REQU = curl de l'orchestrateur).

Tests : `cargo test -p bmad-ui` (crate des fichiers édités) — 55 verts ; `cargo build --workspace`
0 warning ; hook d'instrumentation temporaire de calibration retiré (`grep BMAD_E05` vide).
## Régression post-7b2aa14 — « plus rien n'est cliquable quand j'ouvre l'application »

Date : 2026-12-21 — signalée par Gilles après le commit livré `7b2aa14` ; corrigée le même jour.

### Symptôme

Au boot de l'application, plus aucun élément cliquable : ni le catalogue, ni le rail, ni la
titlebar ne recevaient la souris de Gilles (vraie souris, hors session du harnais).

### Cause racine (confirmée)

L'`egui::Area` plein écran `"couches_overlay"` qui peint les couches au-dessus des panneaux
(introduite par la story 3.3 pour la géométrie OQ1) était créée **à chaque frame, même quand
aucune couche n'est ouverte**. Le hit-test d'egui 0.31.1 (`hit_test.rs`) itère les widgets
front-à-back et s'arrête dès qu'un widget dont l'`interact_rect` couvre la zone de recherche du
pointeur est trouvé — « nothing behind this layer could ever be interacted with » —
**indépendamment de son `sense`** : le widget « move » plein écran de l'Area (même avec
`interactable(false)`, qui ne downgrade QUE ce widget propre en `Sense::hover`,
`containers/area.rs`) excluai donc tous les panneaux dessous pour le pointeur, au boot comme
d'habitude. Preuve headless (module `tests_area_couche_clic`, forme diagnostique) : témoin sans
Area = clic passe ; Area telle que main.rs = bloqué ; Area avec `sense` vide = **toujours** bloqué.

### Correctif

Le dispatch de `main.rs` ne crée l'Area QUE tant qu'une couche est ouverte
(`if !nav.couches.is_empty()`). Aucune couche ouverte : rien n'est peint, les panneaux gardent
le pointeur. Couche ouverte : le backdrop plein viewport bloque le chrome dessous comme
contractuel, et les widgets peints DANS l'Area (✕, « Tester la connexion », switch…) reçoivent
leurs clics — même couche, ajoutés après le widget « move » de l'Area (le filtrage « hidden »
d'egui n'exige pas des couches différentes pour masquer un widget).

### Tests

Module `tests_area_couche_clic` (`bmad-ui/src/main.rs`), deux tests sous le nouveau contrat :

- `au_boot_sans_couche_les_panneaux_dessous_recoivent_le_clic` — boot sans Area : clic sur le
  panneau dessous = true ;
- `couche_ouverte_le_backdrop_bloque_le_dessous_l_area_garde_ses_widgets` — Area présente : clic
  sur le panneau dessous = false (contrat backdrop) ET clic sur un widget dans le contenu de
  l'Area = true.

Contraintes du banc respectées : deux frames de chauffe par scénario (egui route les clics avec
les rects du pass précédent) ; capture des résultats par `Cell<bool>` (`ctx.run` renvoie
`FullOutput`, sans chemin de retour). `cargo test -p bmad-ui` : **57 verts** (55 + 2 nouveaux) ;
`cargo build --workspace` : 0 warning.

### Revue visuelle sur le build réel, correctif compris (AGENTS.md 2026-12-17)

Fenêtre gardée ouverte pendant la vérification ; captures dans ce dossier :

| Capture | Preuve |
|---|---|
| `regfix-boot.png` | Boot du build corrigé : catalogue/rail/titlebar/barre de statut intacts, aucun artefact d'overlay — l'Area n'existe pas au boot. |
| `regfix-ctrlb-rail.png` | `Ctrl+B` : le rail se replie — l'app réagit bien à l'injection synthétique (route clavier portal valide). |
| `regfix-reglages-ouvert.png` | `Shift+Tab` + `Enter` : la couche Réglages s'ouvre et peint au comp au-dessus du cockpit avec backdrop — l'Area conditionnelle fonctionne couche ouverte (en-tête + ✕, ligne web, onglets, 2 colonnes, panneau droit). |
| `regfix-esc-ferme.png` | `Esc` : la couche se referme, cockpit restauré — l'Area disparaît avec la pile. |

**Limite énoncée explicitement (AGENTS.md)** : la route pointeur du MCP computer-use-linux reste
cassée dans cette session (`click` → « Invalid URL », re-testé le 2026-12-21) — la vérification
live à la souris du régression (cliquabilité catalogue/rail au boot) est **impossible à rejouer
ici**. Elle est couverte par les tests headless ci-dessus (machinerie de hit-test d'egui elle-même)
et le rejeu à la vraie souris est délégué à Gilles.

## Champs URL / Clé API / Timeout non conformes au comp — signalés Gilles 2026-12-21, corrigés le même jour

### Symptôme

Les trois champs de l'onglet « Serveur d'inférence » ne rendaient pas le comp approuvé
`regfloat.png` : champs presque noirs sans contour (`extreme_bg_color` egui = --bg), hauteur
36 px au lieu de 41 px, placeholder « Aucune clé requise en local — laisse vide » en texte plain
clair (le hint d'egui est peint en `weak_text_color`, sans italique) au lieu de l'italique FAINT
du comp, et Timeout en bouton DragValue gris centré au lieu de la boîte numérique alignée à
gauche du comp. Constat par comparaison côte à côte par Gilles (app + regfloat.png ouverts).

### Contrat ré-échantillonné au pixel dans regfloat.png (capture 1:1, carte 1560×840 = OQ1)

Remplissage champ = --soft (#14171d) ; contour = 1 px --line (#2a2f3b) sur le bord extérieur
(border-box CSS) ; rayon 8 px ; hauteur extérieure 41 px (39 px de remplissage + 2×1 px de bord) ;
texte à 14 px du bord intérieur ; placeholder italique FAINT ; boîte Timeout même style que les
champs, valeur alignée à gauche.

### Correctifs (bmad-ui)

- `main.rs` : `extreme_bg_color` mappé sur --soft (token « fond d'édition » d'egui ; --bg reste
  le fond fenêtre).
- `reglages.rs` : `H_CHAMP = 41` ; `contour_champ` (1 px LINE, `StrokeKind::Inside`, rayon 8 px) ;
  `galley_italique` (shear synthétique d'epaint `TextFormat::italics` = haut décalé de 25 % de la
  hauteur — aucune fonte embarquée, même principe que le gras simulé de la revue 3.3) ; champs
  URL/clé/timeout à la hauteur et au contour du comp + marge texte 14 px ; placeholder de la clé
  peint à la main en italique FAINT quand vide (le hint d'egui inutilisable ici) ; DragValue
  remplacé par un champ numérique même conteneur, valeur alignée à gauche, édition + clamp
  1..=3600 à la perte du focus (`valider_timeout`, pure et testée ; état transitoire
  `timeout_brut` / `timeout_en_edition`, jamais sérialisés — même précédent que `voir_mcp`).

### Tests

`cargo test -p bmad-ui` : **58 verts** (57 + `valider_timeout_bornes_et_repli`) ;
`cargo build --workspace` : 0 warning. L'assertion de non-sérialisation de `voir_mcp_non_serialise`
couvre désormais les deux champs transitoires du timeout.

### Revue visuelle sur le build réel (AGENTS.md)

Capture `champs-reglages.png` (fenêtre gardée ouverte, couche Réglages ouverte au clavier) :
ré-échantillonnage pixel — rangées bordure/remplissage/bordure = LINE / SOFT (39 rangées) / LINE,
41 px extérieurs, identiques au comp ; placeholder italique FAINT ; Timeout aligné à gauche.
L'intro reste générique conformément à OQ2 (la copie démo LM Studio/Qwen4 présente dans le comp
n'est pas rendue — décision consignée 2026-12-21). Route pointeur du MCP toujours cassée : le
rejeu souris est délégué à Gilles.

## Seconde passe champs : contour au bord extérieur + centrage vertical (capture Gilles 2026-12-21)

La capture de Gilles montrait deux défauts résiduels après la première passe : le contour était
dessiné **14 px dedans** le champ (bande de remplissage SOFT hors contour, chaque côté), et le
texte/valeur posé **en haut** de la boîte au lieu d'être centré verticalement comme au comp.

Causes racines côté egui 0.31 (`widgets/text_edit/builder.rs`) : `margin` est la marge intérieure
et `response.rect` = rect INTÉRIEUR (`inner_rect = outer - margin`, puis `response.rect =
inner_rect`) — le contour partait donc du rect intérieur ; et le placement vertical par défaut du
texte dans le widget est haut (`vertical_align` existe mais n'était pas posé). La première revue
avait échantillonné les rangées de bordure (présentes) sans vérifier contre quel rect le contour
était posé ni le centrage vertical du texte — la lacune de vérification est consignée ici.

Correctifs : `outer_champ` ré-élargit le rect de réponse de la marge texte (14 px gauche/droite,
0 haut/bas) avant le contour ; `.vertical_align(Align::Center)` sur les trois champs ; placeholder
repositionné au bord extérieur + 14 px. Capture `champs2-reglages.png` : contour collé au
remplissage SOFT ; centre du texte URL 299,5 vs centre champ 299 ; « 1 » du timeout centré ;
placeholder italique centré. 58 tests verts ; build 0 warning.

## Troisième passe champs : coins, bord droit, boîte modèle (captures Gilles 2026-12-21)

La capture des coins de Gilles montrait un chevron de remplissage hors contour ; il signalait
aussi un désalignement vertical entre URL / Timeout / modèle par défaut. Mesures contre
regfloat.png (1:1) :

- **Coins** : comp = remplissage immédiatement DANS l'arc LINE (aucun chevron) ; nous = chevron
  SOFT hors arc — le frame du TextEdit d'egui est un rect arrondi 4 px + liseré propre, jamais
  conforme au rayon 8 du comp.
- **Bord droit du timeout** : +8 px sur celui du champ URL — l'`item_spacing` par défaut d'egui
  (8 px) dans `horizontal()` s'ajoutait à `add_space(13)`.
- **Boîte modèle** : 36 px / BG_DARK / rayon 9 / StrokeKind::Middle, alors que le comp = 40 px /
  SOFT / rayon 8 / contour sur le bord extérieur (bordures 624..663).

Correctifs (`reglages.rs`) : `boite_champ` — conteneur unifié des champs de saisie : remplissage
SOFT + contour 1 px --line rayon 8 px, alloué au curseur puis TextEdit posé dessus avec
`frame(false)` (le frame egui ne se superpose plus) ; retour d'état de focus non défini au comp :
liseré accent sur la boîte focalisée. `item_spacing` remis à zéro dans la ligne clé/timeout.
`peindre_boite_inerte` alignée sur le même conteneur, hauteur comp `H_CHAMP_DROP = 40`.
Re-mesure (`champs4-reglages.png`) : coin = arc LINE puis SOFT dedans (motif identique au comp) ;
bord droit timeout = bord droit URL (706), écart clé/timeout 14 px = comp ; dropdown 512..551 =
40 px, remplissage SOFT. 58 tests verts ; build 0 warning.

Écarts résiduels connus, hors périmètre de cette passe : copie d'intro générique (décision OQ2) ;
dropdown modèle ACTIF (egui::ComboBox après ping réussi) non restylé au comp — pré-existant de
3.3, à revalider quand le ping réussi sera rejoué en live.

## Quatrième passe — dropdown modèle ACTIF au comp (capture Gilles 2026-12-21)

### Symptôme

Quand un modèle était sélectionné (ping réussi), le champ ne rendait pas le comp : bouton au fond
gris (frame du style transplanté, plus clair que les champs), chevron en triangle PLEIN (icône par
défaut d'egui) et hauteur non pilotable (hauteur du contenu + `button_padding`) — capture côte à
côte de Gilles (« ce qui s'affiche dans l'application » / « ce qui devrait s'afficher »). C'était
l'écart résiduel signalé en fin de 3ᵉ passe (dropdown ACTIF pré-existant de 3.3), revalidé dès que
la branche active a pu être rendue.

### Cause racine

L'API publique d'`egui::ComboBox` (0.31, `containers/combo_box.rs`) n'expose ni hauteur pilotable,
ni frame, ni chevron remplaçable : le bouton impose son frame de style, son triangle plein
(`paint_default_icon`) et une hauteur = contenu + paddings. Impossible de l'aligner au comp sans
réécrire le widget — même décision que les passes précédentes (« tout est peint à la main »).

### Correctif (`reglages.rs`)

- `peindre_boite_inerte` → **`peindre_face_select`** : face comp PARTAGÉE par la boîte inerte et le
  dropdown ACTIF — conteneur identique aux champs de saisie (remplissage SOFT + contour 1 px --line
  rayon 8 px), texte de la sélection à 14 px centré, chevron fin MUTED tracé à la main, hauteur comp
  `H_CHAMP_DROP = 40` ; la fonction alloue sa hauteur au curseur et renvoie son rect.
- Branche active : `ui.interact(rect, …, Sense::click())` sur la face ; clic (si `interactive`) →
  `Memory::open_popup` puis `egui::popup_below_widget` (`PopupCloseBehavior::CloseOnClick`) avec la
  boucle de sélection existante : options = exactement les ids du ping, choix UNIQUEMENT par clic,
  `close_popup()` après sélection. Aucune saisie libre possible (inchangé).

### Vérification

Build instrumenté temporaire (même précédent que les captures 01–07) : `BMAD_E05_PING_OK=1` sème un
ping réussi + un modèle sélectionné pour rendre la branche active visible. Le hook était inerte sur
la config réelle de Gilles (il ne seedait que si le champ modèle était vide — or elle contient
`qwen4-35b-a3b`) et la persistance ne se déclenche que sur diff de sérialisation (main.rs) : config
non polluée dans tous les cas. Capture `inst-modele-actif.png` : conteneur comp sur le dropdown
actif, texte à 14 px, chevron fin, tag « ✓ Vérifié par le ping » et ligne ping
« · 61 ms · 2 modèle(s) chargés » intacts (zoom vérifié). Hook RETIRÉ après capture
(`grep BMAD_E05 bmad-ui/src` vide ; build + tests rejoués après retrait).
`cargo test -p bmad-ui` : **58 verts** ; `cargo build --workspace` : 0 warning.

**Limite énoncée explicitement (AGENTS.md)** : la route pointeur du MCP computer-use-linux reste
cassée dans cette session (`click` → « Invalid URL ») — l'ouverture/fermeture de la popup et le
choix par clic ne sont pas rejoués en live ici ; délégués à Gilles. La logique de sélection est
inchangée (même boucle `selectable_label` que 3.3) ; seule la forme du bouton change.

Écart résiduel connu, hors périmètre : copie d'intro générique (décision OQ2 — la copie démo
LM Studio/Qwen4 du comp n'est pas rendue).
