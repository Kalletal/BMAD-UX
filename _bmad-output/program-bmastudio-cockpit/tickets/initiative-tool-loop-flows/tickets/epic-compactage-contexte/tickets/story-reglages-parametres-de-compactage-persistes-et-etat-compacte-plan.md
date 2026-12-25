---
title: 'Réglages : knobs de compactage persistés + état compacté affiché honnêtement (AD-21 / V10)'
type: feature
ticket: 2
created: '2026-12-24'
status: built
baseline_revision: 'f91c2f66ae970cb7f2a9c157fa3f0d789de753aa'
route: full
route_source: auto
risk: medium
review: thorough
review_source: pinned
lenses_ran: [blind-hunter, edge-case-hunter, verification-gap, intent-alignment]
review_loop_iteration: 0
context:
  - bmad-ui/src/reglages.rs
  - bmad-ui/src/chat.rs
  - bmad-ui/src/main.rs
  - bmad-engine/src/lib.rs
  - bmad-core/src/ledger.rs
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/EXPERIENCE.md
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-compactage-contexte/decision-record-compactage-contexte/decision-record-compactage-contexte.md
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E11-REQ-04, E11-REQ-05, INV-1, INV-2

**Problem:** les quatre knobs du contrat V10 (AD-21 [ADOPTED]) existent côté moteur (défets +
surcharges `OptionsMoteur` de test) mais ne sont réglables nulle part : la config app ne porte que
`budget_calibre` (optionnel, écrit par la calibration), et l'état compacté du tour — événement typé
`compactage` au ledger depuis S1 — n'est affiché nulle part (caption/bar E10 muettes, fil muet).

**Approach:** contrat V10 replié mot pour mot — section « Compactage du contexte » en bout de
colonne gauche de Réglages (4 knobs idiomes existants, colonne défilante overlay 8 px, fenêtre
gelée), persistance config app lue par le moteur À CHAQUE assemblage via `Configurer` étendu ;
affichage greffé sur l'événement typé seulement (suffixe caption « · compacté » par tour compacté,
ligne FAINT au fil sur méthode `resume`, une note par tour) — jamais deviné, jamais résiduel.

## Boundaries & Constraints

**Always:**
- INV-1 — réglater n'émet AUCUNE commande modèle : les knobs ne voyagent que par `Configurer`
  (aucun POST, aucun résumé hors d'un tour lancé par un geste).
- INV-2 — l'affichage compacté repose UNIQUEMENT sur l'événement typé `compactage` (payload
  verbatim) ; aucun événement → aucun suffixe ni note ; une baisse de compteur ne produit jamais
  de note résiduelle ; le suffixe et la note s'attachent AU TOUR qui les a reçus, jamais à la
  session entière (table de recoupement V10).
- Wordings figés V10 mot pour mot : micro-labels « BUDGET DE CONTEXTE (TOKENS) » ·
  « SEUIL DE COMPACTAGE (% DU CONTEXTE) » · « MÉTHODE DE COMPACTAGE » · « COMPACTAGE
  AUTOMATIQUE », intro de section, « Activé »/« Éteint », « · compacté », et la note « Historique
  résumé pour tenir dans le budget — le modèle voit un résumé ; tout reste au ledger. »
- Défets du contrat quand config absente/invalide : 16 384 / 93,75 / Hybride / Activé — clamp
  silencieux à la perte du focus, jamais de boîte rouge, jamais de crash.
- Géométrie de la fenêtre gelée E05-REQ-08 (min(1560,98vw) × min(840,90vh)) ; barre/caption E10
  garde son contrat (greffe additive, V5 inchangée) ; zéro géométrie/couleur/token neufs.

**Never:**
- Onglet/vue neufs ; champ texte libre pour un knob ; redimensionner la fenêtre pour avaler la
  section (c'est la colonne qui défile) ; réécrire la barre E10 ou les wordings V5/V8/V9.
- Toucher le noyau de compactage de S1 (`delestage`, `appliquer_resume`, calibration, point de
  coupe) ni `est_tokens` ; purge/rotation de ledgers ; compactage inter-sessions.
- Modifier un fichier de ticket ou un document de contrat (Sofia/Winston/Sally en sont propriétaires).

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| E11-REQ-04 | Knob « Budget de contexte » écrit dans Réglages | valeur entière > 0, focus perdu | `budget_calibre` persisté (option A), effectif à l'assemblage suivant sans redémarrage ; séparateur de milliers « 16 384 » ; caption + barre toujours affichées (budget résolu) | entier ≤ 0 ou non parseable : clamp ≥ 1 / valeur précédente, silencieux |
| E11-REQ-04 | Seuil hors domaine (49 / 101 / non numérique), focus perdu | édition brute | clamp 50–100 décimales virgule (« 93,75 »), silencieux ; défaut 93,75 si config absente/invalide | idem timeout : repli valeur précédente, jamais de panique |
| E11-REQ-04 | Méthode + automatisme réglés | clic sélecteur / switch | `Délestage seul`/`Hybride` (défaut Hybride) + « Activé »/« Éteint » (défaut Activé), persistés, lus à chaque assemblage | valeur fichier inconnue → défaut du contrat |
| E11-REQ-04 | Contenu de section dépassant la hauteur 90 vh | colonne gauche débordante | colonne défilante (scrollbar overlay 8 px, thumb draggable, bornage par frame), quatre knobs atteignables, padding bas identique, fenêtre et bordure intacts | contenu court → pas de scrollbar, rien ne bouge |
| E11-REQ-05 | Événement `compactage` méthode `resume` pour le tour affiché | `EngineEvent::Compactage{methode:"resume"}` au tour courant | suffixe caption « · compacté » + ligne FAINT au fil au mot figé, une note par tour (répétitions au ledger seulement) ; suffixe retiré au TourDemarre suivant | — |
| E11-REQ-05 | Événement `compactage` méthode `delestage_seul` | idem methode delestage | suffixe caption affiché, PAS de ligne au fil | — |
| INV-2 | Aucun événement / automatisme Éteint / baisse de compteur | pas de `compactage` au tour | aucun suffixe ni note résiduelle ; le dépassement garde le comportement V5 ; le knob ne crée pas d'état ; panneau relu : note relue du ledger, jamais devinée | ligne `compactage` corrompue au ledger → ignorée (parser défensif) |
</frozen-after-approval>

## Code Map

- `bmad-ui/src/reglages.rs` -- `EtatReglages` (+`budget_calibre: Option<usize>` existant L71) ;
  `serialiser`/`parser` plat « clé = valeur » (L~115-170) ; `peindre_champs_serveur` (colonne
  gauche, `allocate_new_ui` bornée `interne` = zone shrink 26×20) — intro, rrowline clé+Timeout
  (boîte 110 px `to_w`, `valider_timeout` clamp perte-de-focus L~330), `peindre_section_modeles`
  (sélecteur face+chevron `peindre_face_select`), `peindre_carte_gate` en bout — la section
  compactage se greffe APRÈS elle ; `miles` (séparateur milliers) vit privé dans rail.rs L470.
- `bmad-ui/src/chat.rs` -- `EtatChat` (L~215 : `tokens_affiches`, `tour_courant`) ; `Bulle`
  (L~186) ; `micro_caption(tok, budget)` L326 (gate % + `barre_visible` L353) ; `appliquer` L385
  (bras par événement, filtré `session_cle` ; `TourDemarre` L391 pose `tour_courant`) ;
  `appliquer_relecture` L360 ; `peindre_entete` L918 (caption en en-tête) ; barre 3 px dans
  `peindre_chat` L~806 ; `peindre_bulle` L~1060 (note FAINT dessous via `NoteBulle`) ;
  `peindre_fin_fil` L~1180 (idiome ligne FAINT `ligne_refus` L1201 — modèle de la note V10).
- `bmad-ui/src/main.rs` -- `cle_config` L670 (identité `Configurer`) ; deux sites `Configurer`
  (boot L633, édition L912 — renvoyée à chaque édition) ; `chat_args` L1089 (passe
  `reglages.budget_calibre` à `peindre_chat`) ; `chat_li_a_son_ledger` L647 (relecture ledger).
- `bmad-engine/src/lib.rs` -- `EngineCommand::Configurer{url,cle,timeout_s}` L~100 ; `Config`
  L296 ; `boucle_commandes` L471 (bras `Configurer` L479 ; `Envoyer` clone la config au tour
  L511) ; `tour()` L1089 (knobs résolus AVANT la boucle L1126-1142 — à relire À CHAQUE appel
  interne ; écriture ligne `compactage` L1291 — point d'émission de l'événement) ;
  `OptionsMoteur` L212 (surcharges de test : `budget_tokens`, `seuil_compactage`,
  `methode_compactage`, `automatisme_compactage`) ; `SEUIL_COMPACTAGE_DEFAUT`/`BUDGET_TOKENS`
  L51-68 ; `MethodeCompactage` L90 ; validation seuil (0 ; 1] existante L1140.
- `bmad-core/src/ledger.rs` -- `Details::Compactage` (S1) ; `RelectureLigne` L214 +
  `relire_fil` L284 (filtre `kind=="message"` ; les lignes `message` portent `tour`) ;
  `lire_lignes` défensif.
- `bmad-engine/tests/integration.rs` -- 14 sites construisent `Configurer` (L103, 700, 1463,
  1485, 1555-1556, 1604, 1898, …) — mise à jour mécanique des champs ajoutés ; harnais `stub()`
  L126, `harnais_avec` L2288, cas E11 L3662+ ; idiome « config appliquée au tour suivant » L1537.
- À NE PAS TOUCHER : noyau compactage S1 (`delestage`/`appliquer_resume`/`recalibrer_facteur`),
  `est_tokens`, wordings figés, géométrie fenêtre (rail.rs L876-878), barre E10.

## Tasks & Acceptance

**Execution:**
- [x] `bmad-core/src/ledger.rs` -- `RelectureLigne.resume_note: bool` ; `relire_fil` dresse les
  tours ayant un `compactage{methode:"resume"}` et marque la DERNIÈRE ligne `message{assistant}`
  de chaque tel tour (le fait est nommé une fois par tour) ; tests : resume → note sur la
  dernière ligne assistant du tour, `delestage_seul` → aucune, deux resumes → une note, lignes
  corrompues ignorées, readers intacts.
- [x] `bmad-engine/src/lib.rs` -- `Config` + champs knobs (`budget_calibre: Option<usize>`,
  `seuil_compactage_pct: Option<f64>`, `methode_compactage: Option<MethodeCompactage>`,
  `automatisme_compactage: Option<bool>`) ; `EngineCommand::Configurer` étendu des mêmes champs ;
  bras `Configurer` les stocke ; helper PUR `knobs_assemblage(&Config, &OptionsMoteur)` —
  précédence surcharges test > config > défauts AD-21, seuil %/100 validé (0 ; 1] sinon défaut,
  budget ≥ 1 sinon défaut ; `tour()` relit les knobs À CHAQUE itération de la boucle interne via
  le registre (url/clé/timeout restent capturés au tour — idiome E06 inchangé) ;
  `EngineEvent::Compactage { session, tour, methode }` émis AU MÊME point que l'écriture ledger
  (payload verbatim, INV-2) ; tests : knobs effectifs au tour suivant sans redémarrage,
  événement émis avec payload exact, automatisme Éteint via `Configurer` → zéro POST résumé +
  methode `delestage_seul`, précédence du helper.
- [x] `bmad-engine/tests/integration.rs` -- mise à jour mécanique des 14 sites `Configurer`
  (champs ajoutés = valeurs non réglées) + cas E11 S2 ci-dessus le cas échéant.
- [x] `bmad-ui/src/reglages.rs` -- champs d'état : `seuil_compactage: f64` (93,75),
  `methode_compactage: MethodeCompactage` (Hybride), `compactage_automatique: bool` (true) +
  états d'édition transitoires (`budget_brut`/`budget_en_edition`, `seuil_brut`/`seuil_en_edition`,
  jamais sérialisés) ; clamps PURS testés `valider_budget` (≥ 1, séparateurs retirés) et
  `valider_seuil` (50–100, virgule ou point) + formats d'affichage (`miles` promu `pub(crate)`
  dans rail.rs et réutilisé — consolidation plutôt que duplication ; seuil « 93,75 ») ;
  `parser`/`serialiser` : clés `seuil_compactage` (point au fichier, virgule à l'écran),
  `methode_compactage`, `compactage_automatique`, `budget_calibre` refusé ≤ 0 (contrat entier > 0) ;
  `budget_effectif(&EtatReglages) -> usize` = `unwrap_or(bmad_engine::BUDGET_TOKENS)` (source
  unique du défaut) ; section « Compactage du contexte » en bout de colonne après la carte gate :
  séparateur + micro-label de section, intro figée MUTED 10.5, rrowline budget (boîte 110 px à
  droite), rrowline seuil, sélecteur méthode (face+chevron, deux valeurs cliquables), rangée
  automatisme (switch 54×29 + « Activé »/« Éteint ») — le TOUT dans un `egui::ScrollArea` vertical
  borné à la colonne, scrollbar overlay 8 px par échange de style scoped autour de la peinture du
  panneau (chatgelé non touché), padding bas de colonne identique ; tests : round-trip persistance,
  défauts sur absent/invalide, clamps, formats, `est_defaut` étendu.
- [x] `bmad-ui/src/chat.rs` -- `EtatChat.compacte: bool` + `note_resume_tour: Option<u32>` ;
  `Bulle.note_resume: bool` ; `W_RESUME_NOTE` figé ; bras `appliquer` pour
  `EngineEvent::Compactage` (pose `compacte`, note `resume` une fois par tour : directe si la
  réponse a déjà commencé, sinon pendante) ; `TourDemarre` retire `compacte` (le tour suivant
  repart d'un contexte non compacté — suffixe par tour, jamais résiduel) ; `Delta` à création de
  bulle assistant consume la note pendante ; `micro_caption(tok, budget, compacte)` suffixe
  « · compacté » ; `peindre_bulle` peint la ligne FAINT 10.5 au-dessus de la bulle (idiome
  `ligne_refus`) ; `appliquer_relecture` mappe `resume_note` → `note_resume` (signature inchangée) ;
  tests : suffixe par méthode, une note par tour, retrait au tour suivant, relecture, INV-2 aucun
  résiduel sans événement, caption masquée à 0 token.
- [x] `bmad-ui/src/main.rs` -- `cle_config` inclut les knobs (renvoi à chaque édition) ; les deux
  sites `Configurer` portent les knobs ; `chat_args` passe `Some(budget_effectif(&reglages))`
  (option A : caption + barre toujours affichées, gate 0-token existant conservé) ; tests de glu
  pont : `Compactage` d'une autre clé ne touche pas le panneau.

**Acceptance Criteria:**
- E11-REQ-04: WHEN un knob est réglé dans Réglages, THEN la valeur shall être persistée en config
  app (option A pour `budget_calibre`) et lue par le moteur à chaque assemblage suivant sans
  redémarrage, et WHEN la config est absente ou invalide, THEN les défauts du contrat (16 384 /
  93,75 / Hybride / Activé) shall s'appliquer sans crash ni champ texte libre.
- E11-REQ-05: WHEN un événement typé `compactage` existe pour le tour affiché, THEN la caption
  shall porter le suffixe « · compacté » et, si la méthode est `resume`, le fil shall porter UNE
  ligne FAINT au mot figé au-dessus de la réponse du tour ; WHEN aucun événement n'existe, THEN
  aucun suffixe ni note résiduelle shall apparaître.
- Régression: les suites bmad-core/bmad-engine/bmad-ui existantes shall rester vertes et
  `cargo build --workspace` shall rester propre zéro warning.

## Implementation Notes

(vides à la planification — append-only pendant l'implémentation)

- 2026-12-24 — implémentation livrée (session Bionic indépendante `769cb84c`, dispatch step-03) :
  les six tâches du plan exécutées telles quelles — `RelectureLigne.resume_note` + `relire_fil` par
  tour ; `Configurer` étendu des 4 knobs + helper PUR `knobs_assemblage` (précédence surcharges >
  config > défauts AD-21) + relecture À CHAQUE itération de la boucle interne de `tour()` via le
  registre + `EngineEvent::Compactage` émis au point d'écriture ledger (payload verbatim) ; section
  « Compactage du contexte » en bout de colonne (ScrollArea scoped, style 8 px échangé puis restauré)
  + clamps purs + persistance plat ; affichage greffé sur l'événement seulement (suffixe par tour,
  note FAINT une fois par tour, relecture ledger) ; `cle_config` étendu, `chat_args` en option A
  (`Some(budget_effectif)`). Tests : core `relire_fil_note_resume_par_tour` ; engine
  `knobs_assemblage_precedence_et_clamps` + `e11_s2_knobs_configurer_effectifs_sans_redemarrage` ;
  UI 6 tests chat/reglages dédiés. Revue visuelle AGENTS.md faite par l'implémenteur (captures
  datées `revues/e11s2/` + log `revue-visuelle.md`) ; suffixe live et scrollbar éphémère consignés
  comme non vérifiables en direct sans modèle réel, couverts par tests purs.
- 2026-12-24 — revue thorough (4 lenses Bionic indépendants) → 4 groupes patch renvoyés à
  l'implémenteur ( voir Review Triage Log) : troncature `u32` de `relire_fil`, commentaires
  contredits par le slice livré, identité `cle_config` non pincée, relecture mi-tour non pincée.
  Aucun patch ne touche le rendu — les preuves visuelles `revues/e11s2/` restent valides.
- 2026-12-24 — correction post-build (report visuel Gilles : scrollbar de Réglages →
  « Serveur d'inférence » décalée du liseré séparateur et passant sur les bords droits des
  champs/menu déroulant ; capture « avant » `revues/e11s2/postbuild-20261224-avant-report-gilles.png`).
  Trois causes racines, corrigées et vérifiées en direct (computer-use-linux ; captures après
  `revues/e11s2/postbuild-20261224-idle-seam.png` / `-scroll-seam.png` / `-compactage-bas.png`) :
  1. le `ScrollArea` était borné à `interne` (26 px intérieur du filet) → thumb flottant au milieu
     de la colonne ; il s'étale désormais sur `zone` entière (bord droit au filet), l'inset du comp
     étant reappliqué AUTOUR du contenu (espace vertical avant le `ScrollArea`, coussin horizontal
     26 px dans sa fermeture).
  2. `Ui::vertical` dans une rangée horizontale prend TOUTE la largeur restante → le coussin droit
     passait hors clip (champs débordant jusqu'au bord du `ScrollArea`) ; largeur du contenu
     contrainte explicitement (`set_width(zone.width − 52 px)`).
  3. l'Area plein écran `couches_overlay` portait `interactable(false)` → egui ne suivait pas le
     pointeur sur cette couche : `rect_contains_pointer` (gate molette du `ScrollArea`, idem drag
     du thumb) toujours faux dans la couche — colonne non défilante et widgets de la boîte de
     dialogue inertes au pointeur. Flag retiré ; molette + hover revérifiés en direct et le test
     `couche_ouverte_le_backdrop_bloque_le_dessous_l_area_garde_ses_widgets` reste vert (le backdrop
     bloque toujours le dessous, contrat modal intact).
  Mesures après correction (fenêtre 1280×800, liseré x=1086) : champs terminés à 1059 (contour),
  coussin PANEL 1060–1085, thumb collé au liseré (bord droit 1085) sans chevauchement (26 px entre
  bord des champs et thumb) ; scroll molette fonctionnel (offset confirmé, 47 % de contenu déplacé)
  et bout de colonne atteignable (quatre knobs compactage — capture dédiée). Largeur du thumb =
  `show_factor` × 8 px (fade natif d'egui, repaint piloté par l'app) : les 8 px du contrat V10 sont
  posés en style scoped (`bar_width`/`floating_width`) et la barre éphémère est le comportement
  natif accepté par les Design Notes ; `AlwaysVisible` écarté (contrat E11-REQ-04 « contenu court →
  pas de scrollbar »). `cargo test -p bmad-ui` : 181 verts. Note d'environnement : le binaire qui
  tournait était plus ancien que la source (fingerprint cargo périmé) — rebuild forcé ; vérification
  faite sur une instance dédiée, tuée en fin de session, instance de Gilles intacte.
- 2026-12-25 — correction post-build n°2 (report Gilles : en fenêtre maximisée — son « plein écran » —
  monter/descendre la scrollbar fait sortir l'app en mode fenêtre ; en mode fenêtré normal, aucun
  souci). Cause racine dans `draw_titlebar` (main.rs) : le gate du `StartDrag`
  (`moved_enough && !sent && !double_clic`) ne vérifiait pas que le pressage courant originait dans la
  zone drag. `moved_enough` lit `press_origin`/`button_down` — valables pour n'importe quel pressage —
  et `sent` (armé faux par tout pressage de la zone, remis à vrai seulement par l'envoi d'un StartDrag)
  pouvait rester faux après un simple clic titlebar sans mouvement ≥ 3 px. Un pressage + déplacement
  > 3 px AILLEURS (thumb d'une scrollbar, slider, corps du catalogue…) suffisait alors à envoyer
  `StartDrag` ; mutter dégage une fenêtre maximisée déplacée interactivement → « la scrollbar fait
  sortir du plein écran ». Mécanisme indépendant du widget visé (tout drag hors zone après armement) ;
  le maximisé n'en est que la manifestation la plus visible. Correctif : `moved_enough` exige que le
  pressage originaire soit dans la zone (`origin.distance(now) > 3.0 && drag_zone.contains(origin)`).
  `press_origin` persiste tant que le bouton est enfoncé (remis à `None` au relâchement, jamais sur un
  mouvement — contrairement à `potential_click_id`, effacé dès `max_click_dist`) : signal persistant
  qui confine le déplacement à la titlebar sans casser le drag légitime. Approche écartée en route :
  ajouter `down` (`is_pointer_button_down_on`) au gate — ce flag tombe à faux dès que `max_click_dist`
  (6 px) efface `potential_click_id`, soit pendant tout vrai drag
  (`mouvement_sous_pression_declenche_start_drag` rougi avec `[]`). Vérification : nouveau test
  `clic_zone_puis_drag_hors_zone_pas_de_start_drag` (clic zone puis drag hors zone) — ROUGE pré-correctif (`[StartDrag]` émis),
  VERT après ; 4 tests titlebar + `cargo test -p bmad-ui` (182 verts)
  verts. Revue fonctionnelle computer-use-linux sur instances dédiées via bornes `list_windows` :
  pré-correctif — clic titlebar + drag corps → dégagement (67,32,1853,1168 → 340,290,1280,800) ;
  corrigé — même geste → reste maximisé (67,32,1853,1168) ; drag titlebar légitime du build corrigé →
  StartDrag envoyé, fenêtre dégagée/déplacée (pas de régression). Instances de test tuées en fin de
  session, instance de Gilles non touchée. Limite d'environnement (AGENTS.md, dite ici) : la route
  capture d'image du MCP computer-use-linux est en échec cette session (« Invalid URL » sur
  `screenshot`/`click`, même via `screenshot_file_path` ; `doctor` : capture « unverified ») — captures
  d'écran impossibles ; vérification fonctionnelle donc sur les bornes de fenêtre (`list_windows`),
  qui observent directement l'effet du bug, app lancée et pilotée en direct
  (drag/press_key/activate_window).

## Plan Change Log

(vide — peuplé par step-04)

## Review Triage Log

Lanes lancées 2026-12-24 (thorough, sessions Bionic indépendantes) : blind-hunter (15 findings),
edge-case-hunter (3), verification-gap (2 gaps + 3 observations), intent-alignment (audit descriptif
R1–R6, 6 divergences/notes). Vérifié contre le code à chaque verdict — pas contre le seul rapport.

### Survivants → patch (auto-fix, renvoi à l'implémenteur `769cb84c`)

| Finding | Vérdit | Preuve / routage |
|---|---|---|
| EC-1 + BH-12 — `relire_fil` tronque le tour `u64 → u32` en silence (`t as u32`, trois sites : `tours_resumes`, `derniere_assistant_par_tour`, contrôle `resume_note`) ; un `tour` corrompu > `u32::MAX` se replie et collisionne avec un tour légitime → note `resume` attribuée au mauvais tour | low | Chemin ledger corrompu uniquement, mais déviation du contrat figé « ligne `compactage` corrompue → ignorée (parser défensif) » (matrice INV-2) : la troncature n'est pas un ignorage. Dommage nommé : relecture qui marque un tour qui n'a pas été résumé. **Patch** : `u32::try_from(t).ok()` aux trois sites + cas de test (tour immense ignoré). |
| BH-3 + BH-9a + BH-9b (+ VG obs. b) — commentaires contredits par le comportement livré : doc `budget_calibre` (« la calibration Winston peut toujours l'écrira » — fautif) ; commentaire `peindre_entete` (« le « · X % du contexte » n'apparaît QUE via `budget_calibre` chiffré (AD-6) — masqué par construction tant que la calibration Winston n'a pas eu lieu » — faux depuis l'option A V10 : `chat_args` passe toujours `Some(budget_effectif)`) ; commentaire `turn_done.budget` (« budget EFFECTIF du dernier assemblage » alors que la relecture du registre a lieu en FIN de tour) | low | Dommage nommé : le lecteur futur croit le % masqué sur une installation neuve — le contraire est livré ; le typo sème le doute sur la doc du contrat budget. Aucun consommateur UI de `turn_done.budget` tracé (VG) — champ diagnostique. **Patch** : resynchroniser les trois commentaires avec ce que le code fait ; zéro changement de comportement. |
| VG-1 — `cle_config` (main.rs L675) inclut les 4 knobs mais AUCUN test ne pince l'identité : le test moteur construit `Configurer` à la main et court-circuite l'identité ; retirer un knob du `format!` ferait sauter le renvoi à l'édition silencieusement (moteur au knob périmé), tous les tests verts | medium | Pré-vérifié par le lens (règles de preuves) : recherche `cle_config`/`config_envoyee` = définition + 2 sites d'appel, zéro test. Critère E11-REQ-04 (« lu par le moteur à chaque assemblage suivant ») sans garde régression. **Patch** : test pur — deux `EtatReglages` ne différant que d'un knob → identités distinctes ; états identiques → même chaîne. |
| VG-2 + BH-4 (+ IA-3.2/3.3) — la relecture des knobs À CHAQUE itération de la boucle interne de `tour()` (promesse du commentaire de code + « À CHAQUE assemblage » figé) n'est pincée par aucun test : `e11_s2_...` bascule la config ENTRE deux tours, où une résolution en début de tour suffirait ; remonter la résolution hors de la boucle ferait passer TOUTE la suite | medium | Pré-vérifié par le lens : aucune recherche `knobs_assemblage` dans tests/. Le contrat littéral régresserait silencieusement sans qu'aucun test ne rougisse. **Patch** : cas d'intégration sur le modèle de `e11_compactage_a_chaque_appel_interne_au_dela_du_seuil` — `Configurer` entre deux appels internes d'un MÊME tour multi-appels, assertion sur l'assemblage suivant (POST résumé ou methode ledger). |

### Rejetés (faux ou low rejeté — raison en une phrase chacun)

| Finding | Vérdit | Réfutation |
|---|---|---|
| BH-1 — `EngineEvent::Compactage { session: cle.clone() }` fuiterait la clé d'API et casserait la corrélation UI | false | `cle` est la CLÉ DE SESSION : tous les événements de `tour()` émettent `session: cle` (`TourDemarre` L1179, `Delta` L1509, `OutilAppele` L1611, `TourErreur` L1804, `TourAnnule` L1845, `TourFini` L1727) — idoine E06 préexistant ; la clé d'API vit dans `config.cle` (Bearer). Corrélation `session == etat.session_cle` qui tient depuis E06 ; le test E11 S2 asserte `session == CLE` (clé de session). |
| BH-2 — double source de vérité config dans `tour()` (config capturé + registre) | false | Aucun dommage présent : le `config` capturé porte url/clé/timeout (idoine E06 « un tour ne change pas de serveur en plein vol »), les knobs sont relus du registre et le site de relecture documente la précédence — données mortes invisibles, pas de comportement faux. |
| BH-5 — `methode: String` non typé sur l'événement | false | Le plan tache le payload VERBATIM (même chaîne `methode_fin` écrite au ledger ET émise) ; vocabulaire pincé par les tests schéma + comparaisons UI ; précédent S1 (BH-11) : idiome `Details`, enum rejeté — surface publique sans dommage démontré. |
| BH-6 — borne haute absente sur le knob budget (saisir « 1 » → % absurde) | false | Le contrat V10 fige le budget « entier > 0 » (matrice) — le domaine 50–100 ne vise que le seuil. UI/moteur/parser implémentent exactement ça ; le % affiché reste HONNête contre le budget configuré (pas de faux état). |
| BH-7 — échange de style 8 px non protégé contre les panics | false | Un panic dans la peinture de panneau tue le processus (eframe/winit ne captent pas) : aucune « frame suivante » où le chat hériterait du 8 px — le mauvais résultat exige un catch_unwind inexistant. |
| BH-8 (+ VG obs. c, IA-3.5) — reset du scroll de la colonne après clic sur l'interrupteur automatisme | maybe-false | Observé deux fois en direct par l'implémenteur (consigné daté dans `revue-visuelle.md`) mais AUCUN mécanisme trouvé à l'inspection (`id_salt` stable, offset persistant — le scroll fonctionne) ; aucune capture. Si vrai : cosmétique (knobs atteignables en re-défilant) → low. Ce qui trancherait : reproduction déterministe + capture de l'offset avant/après toggle (computer-use). Rejeté selon la règle maybe-false → low. |
| BH-10 (+ EC-3) — `note_resume_tour` jamais nettoyé ; note pendante « fuitée » sur « Réessayer » | false | Sémantique PAR TOUR figée par les Design Notes du plan (« « Réessayer » (même tour) : une seule note par tour — les répétitions restent au ledger ») et par la matrice (« s'attachent AU TOUR qui les a reçus »). Le scénario « erreur entre l'événement et le premier Delta puis Réessayer sans resume » consomme la pendante sur la bulle du MÊME tour T — exactement ce que fait la relecture ledger (dernière ligne assistant du tour T portant un `compactage{resume}`) : live et relu concordent, note adossée à l'événement typé du tour (INV-2 respecté). Les gardes d'égalité avec `tour_courant` rendent l'état stale inoffensif ailleurs (nouveau tour ≠ numéro). |
| BH-11 — politique de clamp divergente budget (UI 0→1, moteur <1→défaut, parser ≤0→None) | false | Chaque couche implémentée SON contrat stipulé : matrice « clamp ≥ 1 / valeur précédente » (UI), Design Notes « refuse ≤ 0 comme le timeout refuse 0 » (parser), « budget ≥ 1 sinon défaut » (helper moteur) — défense en couches divergente par conception ; l'UI n'écrit jamais < 1, le parser ne stocke jamais ≤ 0 : aucun chemin où la divergence produit un mauvais résultat. |
| BH-13 — nouveaux fichiers sans newline final (plan, revue-visuelle.md) | false | Aucun défaut ni déviation de code nommés — règle « finding sur le fichier de plan sans défaut de code → rejeter » ; artefacts de workflow, cosmétique. |
| BH-14 — numérotation captures 01/03/05 sans 02/04 ; état « Éteint » non archivé | false | L'enregistrement de preuves est honnête et complet au sens AGENTS.md : 3 captures datées + consignations explicites des deux points non vérifiables + note que les captures inline n'ont pas été sauvegardées. La numérotation n'est pas un défaut. |
| BH-15 — lignes de commentaire `#` injectées dans le fichier plat config | false | Le parser de l'app saute les lignes sans `=` (round-trip testé : `parser(serialiser(...))` vert) ; aucun consommateur externe démontré (l'outil de calibration n'existe pas encore) ; les commentaires documentent la convention point/virgule. |
| EC-2 — `derniere_assistant_par_tour` pointerait sur une ligne écartée de la sortie | false | La boucle de sortie N'ÉCARTE JAMAIS une ligne `message{assistant}` : `contenu` absent/non-textuel donne `texte = ""` et la ligne EST émise (`Some(RelectureLigne)`) ; le filtre de sortie (role non vide) est plus permissif que celui de la carte (role == "assistant") — ensembles carte ⊆ sortie, la note ne peut pas viser une ligne disparue. |
| VG obs. a — commit à la perte de focus des deux boîtes non testé (seuls les validateurs purs le sont) | low | Le branchage existe et fonctionne (vérifié en direct par l'implémenteur : saisie « 0 » → « 1 ») ; le correctif serait un NOUVEAU harnais d'input egui pour reglages (lourd, sans précédent dans ce module) — pas une correction directe ; improbable en usage courant. Rejeté selon la règle low. |
| IA-3.1 — la branche V5 « masquée sans budget » supprimée (caption % toujours affichée) vs « greffe additive, V5 inchangée » | false | Divergence interprétative DANS le texte figé : la matrice E11-REQ-04 exige « caption + barre toujours affichées (budget résolu) » et l'option A (clé budget unique) est la décision nommée de Gilles ; les Design Notes qualifient l'amende (« la branche V5 devient un repli inutilisé »). Le contrat de la barre E10 n'est pas réécrit — seul son gate budget change, comme contracté. |
| IA-3.2 / IA-3.3 — coutures pipeline non testées (suffixe live event→caption ; glu main.rs knob→Configurer) | regroupé | Classe VG-1/VG-2 : les deux coutures sont pincées par les patches VG-1 (identité `cle_config`) et VG-2 (relecture mi-tour) ; le suffixe live reste couvert par les tests purs chat — le plan l'autorise explicitement (« couvert par les tests purs — le consigner au log de revue »). |
| IA-3.4 — suffixe non reconstruit en relecture | false | La matrice exige uniquement la note relue (« note relue du ledger, jamais devinée ») ; le silence du contrat sur le suffixe relu est respecté ; le test `relecture_porte_la_note_resume` documente le choix (`!compacte`). |
| IA-3.6 — parser refuse `budget_calibre = 0` où la baseline l'acceptait | false | Aligné sur le contrat « entier > 0 » (Design Notes : « comme le timeout refuse 0 ») — changement de comportement stipulé, pas une déviation. |
| IA-3.6 — boîtes TextEdit vs « jamais champ texte libre » | false | Lecture défendable supportée par la matrice elle-même (« édition brute », clamp perte-de-focus) : l'idiome boîte numérique Timeout est le contrat V10, pas un champ libre. |
| IA-3.6 — champ `tour` de l'événement inerte côté UI | false | Sémantique par tour portée par le point d'émission + le retrait au `TourDemarre` suivant, compatibles avec les deux lectures ; aucun dommage. |

**Routage :** aucun `intent_gap` ni `bad_plan` → pas de loopback (`review_loop_iteration` reste 0).
4 groupes patch envoyés à l'implémenteur (même session `769cb84c`), vérification complète relancée
côté build ensuite. Aucun patch ne touche le rendu (parser défensif, commentaires, tests) — les
preuves visuelles `revues/e11s2/` restent valides ; la reproduction du reset de scroll (BH-8) est
consignée au log comme point à trancher par capture si quelqu'un le rencontre.

## Design Notes

- **Option A — une seule clé budget** : le knob écrit `budget_calibre` (amende nommée V10) ;
  l'affichage résout via `budget_effectif` (défaut = la constante moteur `BUDGET_TOKENS`, source
  unique — pas de dupliqué 16 384 côté UI). La branche V5 « masquée sans budget » devient un repli
  inutilisé en opération normale (gate 0-token conservé : la barre reste masquée sans compteur).
- **Lecture à CHAQUE assemblage** (contrat littéral) : les knobs sont relus du registre à chaque
  itération de la boucle interne de `tour()` (lock bref, pas d'await tenu). url/clé/timeout
  restent capturés au tour (idiome E06 : un tour ne change pas de serveur en plein vol) — seuls
  les quatre knobs vivent le cycle « chaque assemblage ».
- **`Configurer` étendu plutôt qu'une commande parallèle** : S1 nomme cette extension comme la lane
  S2 ; une seule identité de config (`cle_config`) garde le renvoi-à-chaque-édition honnête. Le
  coût est mécanique : ~14 sites de tests + 2 sites main mise à jour.
- **Scrollbar 8 px scoped** : `egui::ScrollArea` natif (molette, drag du thumb, bornage par frame,
  popups et focus sûrs) + `bar_width = 8.0` posé temporairement sur le style du contexte pendant la
  peinture du panneau Réglages puis restauré — le chat (surface gelée, scrollbar native 10 px au
  survol) n'est PAS touché. Alternative écartée : style global 8 px (toucherait le fil chat) ou
  thumb dessiné à la main documents_view (impossible avec de vrais widgets dedans).
- **Note au fil — attachement** : le slot « sous la bulle utilisateur / au-dessus de la réponse »
  est porté par la bulle ASSISTANTE (`note_resume` peinte au-dessus d'elle, idiome `ligne_refus`).
  Événement avant le premier Delta → note pendante par tour, consommée à la création de la bulle ;
  événement après (boucle outil longue) → attachée directement. `Réessayer` (même tour) : une seule
  note par tour — les répétitions restent au ledger. Relecture : dernière ligne assistant du tour
  resume (la réponse que l'utilisateur lit), jamais devinée.
- **Suffixe par tour** : la table de recoupement V10 dit que suffixe et note « s'attachent au tour
  qui les a reçus, jamais à la session entière » — `compacte` est posé par l'événement du tour et
  retiré au `TourDemarre` suivant (un contexte frais non compacté ne prétend pas l'être). En
  relecture la caption est masquée (0 token) : aucun état de suffixe à reconstruire.
- **Persistance seuil** : point au fichier (`93.75`, machine), virgule à l'écran (`93,75`) ; le
  parser accepte les deux. `budget_calibre` refuse ≤ 0 (contrat entier > 0) comme le timeout refuse
  0 — repli défaut/honnête, jamais de panique.

## Verification

**Commands:**
- `cargo test -p bmad-core` -- expected: vert (rélecture `resume_note`, readers intacts).
- `cargo test -p bmad-engine` -- expected: baseline S1 + nouveaux cas E11 S2 (knobs effectifs,
  événement émis, automatisme Éteint via config).
- `cargo test -p bmad-ui` -- expected: vert (clamps, persistance, suffixe, note, INV-2).
- `cargo build --workspace` -- expected: propre, zéro warning.

**Manual checks (revue visuelle AGENTS.md obligatoire — captures datées au plan) :**
- Lancer l'app ; Réglages → Serveur d'inférence : défauts du contrat visibles en bout de colonne
  (16 384 / 93,75 / Hybride / Activé), scrollbar overlay 8 px en 90 vh, rien ne touche la bordure.
- Éditer budget/seuil hors domaine → clamp silencieux + séparateurs (« 16 384 », « 93,75 ») ;
  rouvrir Réglages → valeurs persistées ; `Configurer` renvoyé (aucun appel modèle — INV-1).
- Surfaces 2/3 sans modèle réel : ledger synthétique `_bmad-output/chat/<id>.jsonl`
  (session_start, message user, `compactage{methode:"resume"}`, message assistant, turn_done,
  session_end) puis Sessions → Reprendre : suffixe « · compacté » après un nouveau tour + ligne
  FAINT au mot figé ; variante `delestage_seul` : suffixe seul, pas de ligne au fil. Le suffixe
  LIVE (événement en plein tour) est couvert par les tests purs — le consigner au log de revue.