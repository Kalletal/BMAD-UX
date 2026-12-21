---
title: 'La fenêtre Réglages rend le comp approuvé regfloat.png (S3)'
type: feature
ticket: 3
created: '2026-12-21'
status: built
baseline_revision: 085f680f3f25f799e8e9fd2e1fad5c065e4fdd63
route: full
route_source: auto
risk: low
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context:
  - _bmad-output/prototypes/bmad-studio-native/mockups/dashboard-native.html            # contrat interactif ?demo=regl (markup L383-435, CSS L135-156, JS showRegPane/toggleWeb L660-673)
  - _bmad-output/prototypes/bmad-studio-native/mockups/captures/regfloat.png            # comp approuvé (capture)
  - _bmad-output/solution-design-bmastudio-cockpit/sally-brief-connexion-inference.md   # contrat FIGÉ — ne pas rouvrir
  - _bmad-output/prototypes/bmad-studio/DESIGN.md                                       # tokens visuels transplantsés
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E05-REQ-08 — INV-1, INV-2

**Problem:** la fenêtre Réglages construite (3.1/3.2) s'écarte du comp flottante approuvé : chrome hérité de S1 (en-tête sans sous-titre ni ✕, pied d'aide), ligne web en bas au lieu d'en tête, pas de panneau explicatif droit, modèle en liste cliquable au lieu du dropdown du comp, timeout en contrôle étiré au lieu de la boîte numérique, libellés tronqués (finding daté 2026-12-21, `evidence-e05-req03-04-05-ping-connexion/NOTES.md`).

**Approach:** refaçonner la peinture de `reglages::peindre_panneau` au comp `regfloat.png` — en-tête sous-titre + ✕, ligne web en tête au-dessus des onglets, corps en deux colonnes avec le panneau droit explicatif, dropdown modèle au comp, timeout numérique, libellés entiers — sans toucher au comportement du ping (3.2) ni à la persistance (3.1).

**Decision (OQ1) :** 2026-12-21 — Gilles tranche la géométrie : suivre le comp — `min(1560px,98vw) × min(840px,90vh)` avec clamp écran d'après le CSS ; la branche `Couche::Reglages` de `geom_couche` porte cette taille, les autres panneaux gardent PANNEAU_W/H.

**Decision (OQ2) :** 2026-12-21 — le paragraphe d'intro du comp est une copie de démo (nomme LM Studio/Qwen4/Gilles ; le serveur qui sert réellement le modèle est Radiance) : remplacer par une formulation générique au même poste et même typographie que le comp — « Le serveur d'inférence sert le modèle des agents — en local ou en accès distant. Teste la connexion avant de lancer les agents. » ; la copie verbatim du comp n'est pas rendue.

## Boundaries & Constraints

**Always:**
- INV-1 : le refaçonnage n'ajoute AUCUN appel réseau ; le ping `GET /v1/models` (3.2) reste le seul appel du flux, inchangé.
- INV-2 : les trois états du ping restent ceux validés en 3.2 (wording figé par cas + Réessayer) ; jamais de faux vert.
- Contrat ping FIGÉ non rouvert : bouton unique, wording par cas, Réessayer (3.2, E05-REQ-03/04).
- Persistance `url`/`cle`/`timeout_s`/`modele` et parser sérialiseur intacts ; config jamais sous `_bmad/` (3.1, E05-REQ-07).
- Bandeau web inerte jusqu'au P5 : le switch ne fait que basculer le flag, aucun consommateur (E05-REQ-06).
- Choix du modèle uniquement dans la liste vérifiée, zéro saisie libre (E05-REQ-05) ; défaut persisté inerte sans ping réussi.
- Esc referme la couche du dessus (E05-REQ-01) ; le ✕ du comp referme pareil.
- Tokens DESIGN.md via `super::*` ; variantes translucides dérivées du token `RED` (finding #6 de 3.2).

**Never:**
- Ne pas modifier `ping.rs` (sémantique, wording, classification), ni `parser`/`serialiser`/`chemin_config`, ni l'EDIT_INVALIDATION.
- Pas de saisie libre d'un nom de modèle, pas de quatrième état, pas de nouvel appel réseau.
- Pas de changement aux autres couches (Sprint/Documents/Sessions/palette) hors propagation générique du signal de fermeture ; l'onglet « Serveurs MCP » reste posé vide honnêtement (P5).
- Ne pas rouvrir le contrat Sally FIGÉ ni les microcopy figées de la table « States and microcopy ».

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| E05-REQ-08 | HEADER | Fenêtre ouverte | En-tête : « Réglages » + sous-titre fp-role du comp (par onglet : Serveur d'inférence / Serveurs MCP) + ✕ à droite ; chrome S1 (pastille, pied d'aide) absent | Non attendu |
| E05-REQ-08 | INTRO | Onglet « Serveur d'inférence » affiché | Paragraphe d'intro générique (décision OQ2) au poste du comp ; copie verbatim LM Studio/Qwen4 absente | Non attendu |
| E05-REQ-08 | CLOSE_X | Clic sur ✕ | La couche Réglages se referme (même effet qu'Esc) ; pile dessous intacte | Non attendu |
| E05-REQ-08 | WEBTOP | Fenêtre affichée (les deux onglets) | Ligne « Recherche web des agents » en tête au-dessus des onglets : label micro gras + switch + état + mention droite « Moteur libre compatible SearXNG · aucune clé API requise » | Non attendu |
| E05-REQ-08 | RIGHTPANEL | Onglet « Serveur d'inférence » | Panneau droit : « Ce que fait le test » (3 étapes numérotées) + « Les trois états — pas un quatrième » (3 lignes dot Connecté/Injoignable/Test en cours) au comp | Non attendu |
| E05-REQ-08 | DROPDOWN_OK | Ping réussi | Défaut rendu en dropdown au comp (ligne + chevron) ; options = exactement les ids du ping ; sélection par clic ; défaut persisté pré-sélectionné s'il figure dans la liste | Non attendu |
| E05-REQ-08 | DROPDOWN_INERT | Aucun ping réussi | Le défaut persisté s'affiche inerte, sans sélection possible ; note d'honnêteté permanente affichée | Non attendu |
| E05-REQ-08 | TIMEOUT_BOX | Onglet affiché | Boîte numérique compacte affichant la valeur configurée (30 au premier affichage), libellé « Timeout (s) », à droite de la ligne clé ; édition persistée (3.1) | Bornes 1..=3600 (existant) |
| E05-REQ-08 | LABELS | Onglet affiché | « URL de base du serveur », « Clé API (optionnelle) », « Timeout (s) » et placeholder « Aucune clé requise en local — laisse vide » rendus entiers, sans troncature | Non attendu |
| E05-REQ-06 | WEB_INERT | Bascule du switch | Le flag bascule ; wording d'état du comp (Éteint/Activé) ; AUCUN effet ailleurs jusqu'au P5 | Non attendu |
| E05-REQ-04 / INV-2 | PING_REGRESSION | Trois scénarios ping après refonte | Les mêmes trois états + wording par cas + Réessayer que 3.2 ; boîte d'échec RED-dérivée intacte | Jamais d'impasse |
| INV-1 | ZERO_MODEL | Toute la surface refaçonnée | Aucun chemin modèle ni nouvel appel émis par le refaçonnage | Non attendu |

</frozen-after-approval>

## Code Map

- `bmad-ui/src/reglages.rs` -- toute la refonte peinture : `peindre_panneau` (en-tête comp + ligne web en tête + onglets + corps 2 colonnes ; retirer chrome S1 : pastille titre, pied « Échap referme · clic hors panneau », bandeau bas) ; `peindre_champs_serveur` (libellés comp, `rrowline` clé+timeout numérique, ligne d'action et boîte d'échec conservées telles quelles de 3.2) ; `peindre_section_modeles` → dropdown au comp ; `peindre_bandeau_searxng` → ligne en tête avec microcopy comp (Éteint/Activé + mention droite) ; nouveau panneau droit statique (3 étapes + 3 états, dot busy pulsé à l'idiome horloge murale existant). Retour étendu pour porter le clic ✕ en plus du clic ping. Persistance/tests purs inchangés.
- `bmad-ui/src/rail.rs` -- `dessiner_couches` branche `Couche::Reglages` (~L779) : propager le nouveau retour (clic ping + fermer) ; ✕ → `nav.pop_couche()` + repaint. `geom_couche` branche `Couche::Reglages` (~L609) : géométrie selon décision OQ1 (aujourd'hui PANNEAU_W/H 680×540 de `tickets_view.rs`, à lire seulement — ne pas changer ces constantes partagées).
- `bmad-ui/src/main.rs` -- dispatch (~L680) : consommer le signal fermer → pop de pile ; tokens existants suffisent (TEXT/MUTED/FAINT/LINE/PANEL/GREEN/RED/ACCENT) ; rien d'autre à toucher (snapshot ping/invalidation intacts).
- Comp sources (microcopy verbatim) : `dashboard-native.html` L383-435 (markup), L135-156 (CSS : `.regmodal` min(1560,98vw)×min(840,90vh), grille 1.35fr/1fr, labels micro uppercase), L660-673 (`showRegPane` sous-titre par onglet, `toggleWeb` wordings).
- Continuité (ne pas y toucher) : plan 3.1 (persistance idiomes), plan 3.2 (ping, EDIT_INVALIDATION, boîte RED-dérivée) ; tests existants `cargo test -p bmad-ui` 53 verts doivent rester verts.

## Tasks & Acceptance

**Execution:**
- [x] `bmad-ui/src/reglages.rs` -- refonte `peindre_panneau` : en-tête comp (h2 + fp-role par onglet + ✕), ligne web en tête, onglets conservés, corps deux colonnes (formulaire + panneau droit), intro générique (OQ2) ; retirer chrome S1 ; retour `{clic_ping, fermer}`.
- [x] `bmad-ui/src/reglages.rs` -- champs au comp : libellés entiers, `rrowline` (clé flex + boîte timeout numérique « Timeout (s) » sans suffixe), ligne d'action/boîte d'échec 3.2 conservées, panneau droit statique au comp.
- [x] `bmad-ui/src/reglages.rs` -- section modèles en dropdown au comp (options = liste vérifiée exacte, sélection par clic, défaut inerte sans ping réussi) ; tag « ✓ Vérifié par le ping » + note d'honnêteté conservés.
- [x] `bmad-ui/src/rail.rs` + `bmad-ui/src/main.rs` -- propager et consommer le signal ✕ (pop de pile) ; géométrie Reglages selon OQ1.
- [x] tests : non-régression des 53 verts (55 au total après les 2 nouveaux) ; test interaction rail pour le clic ✕ (idiome existant ~L1114 de `rail.rs`).

**Acceptance Criteria:**
- E05-REQ-08: WHEN la fenêtre s'ouvre, THEN en-tête avec sous-titre fp-role du comp et ✕ (ferme la couche), ligne web en tête au-dessus des onglets, panneau droit « Ce que fait le test » + « Les trois états — pas un quatrième », timeout en boîte numérique à droite de la ligne clé, libellés et placeholder entiers.
- E05-REQ-08: WHEN le ping rend la liste vérifiée, THEN le défaut se choisit dans un dropdown au comp (options exactement la liste) ; IF aucun ping réussi, THEN le défaut persisté s'affiche inerte sans sélection possible.
- E05-REQ-06 / E05-REQ-01 / INV-1 / INV-2: inertie du bandeau conservée ; Esc et ✕ referment ; zéro requête ajoutée ; trois états du ping identiques à 3.2.

## Implementation Notes

## Plan Change Log

## Review Triage Log

Revue quick (session Bionic indépendante `3d6a7e0c`, 2026-12-21) + observations live de l'orchestrateur (captures `live-0*`, échantillonnage pixels).

- F1 libellé URL recouvert par la saisie (`champ_texte`) — **medium** — preuve : crop live du binaire livré (`live-01`) montre le bas du libellé sous la boîte ; code : galley peinte à `cursor().min` sans avancer le curseur, `add_space(6.0)` seul, saisie 36 px posée dessus ; tous les autres sites label du fichier avancent le curseur. Route **patch**.
- F2 contradiction NOTES.md / journal stub — **low** — preuve : la ligne `REQU 14:15:13 /v1/models` du journal est le curl de vérification de l'orchestrateur au démarrage du stub (pas un ping de l'app) ; le paragraphe NOTES « 0 requêtes » est faux tel quel. Route **patch** (wording).
- F3 teinte de la ligne web sur-saturée — **medium** — preuve : rendu (46,75,114) contre comp (28,35,46) ; le code peint un seul `rect_filled` accent@20/255 ; rendu ≠ peinture (même quirk de blend que la boîte RED 3.2, F-C). Route **patch** (constante de teinte calée sur le comp, vérifiée par échantillonnage).
- F4 libellé web MUTED régulier contre comp TEXT + graisse 800 — **medium** — preuve : `dashboard-native.html` L395 `style="font-weight:800;color:var(--text)"` ; code : galley 10.5 `MUTED` régulier ; matrice WEBTOP « label micro gras ». Route **patch** (token TEXT ; graisse : une seule graisse embarquée — simuler le gras seulement si net au comp, sinon consigner l'écart).
- F5 exclusivité face-pop/couches surpromesse + inversion z-order — **low** — preuve : le handler Enter (main.rs) n'a pas la garde `facepop.opened_at.is_none()` que porte Ctrl+K ; depuis le refactor Area (Order::Middle) les couches peignent AU-DESSUS du face-pop (inversion nouvelle) ; le commentaire affirme le contraire. Route **patch** (garde Enter + commentaire correct).
- F6 trois états ping non rejoués sur le binaire livré — **maybe-false** (dommage non testable : injection pointeur hors service `click` → `Invalid URL`, dit explicitement) — ce qui trancherait : un rejeu live des trois états sur le binaire livré avec une route pointeur fonctionnelle (ou session interactive). Sévérité si vrai : medium. Route **defer**.
- F7 commentaire `interactable(false)` faux — **low** — preuve : egui 0.31.1 `area.rs` L455-465 — `interactable(false)` ne downgrade que le widget « move » de l'Area en `Sense::hover` ; les widgets enfants restent interactifs (c'est ce qui fait fonctionner CLOSE_X). Route **patch** (commentaire).
- F8 hauteurs nues 36.0 contre convention `* p` — **low** — preuve : nouveaux sites (`champ_texte`, `peindre_boite_inerte`, rangée rrowline) sans `* p` alors que les tailles dérivées du comp le portent ; identique à p=1, proportions décalées en HiDPI. Route **patch**.
- F-C blend translucide systémique sur-saturé — **medium** (réel, pré-existant) — preuve : boîte d'échec 3.2 (`loop1-03-injoignable-boite-rouge.png`, avant refactor Area) au même fill (101,66,73) que la capture 3.3 — le quirk précède le changement ; toutes les peintures translucides des couches rendent ~2-4× l'alpha codé. Route **defer** (pré-existant ; diagnostic de cause racine séparé).

## Design Notes

- **Dropdown** : `egui::ComboBox` dans la sous-UI `allocate_new_ui` (même idiome widget que `TextEdit`/`DragValue` déjà en place) — chevron + popup gérés par egui, désactivé tant que pas de liste vérifiée. Zéro saisie libre par construction.
- **Chrome S1 retiré** : pastille+titre de l'en-tête S1 et pied « Échap referme · clic hors panneau » absents du comp — le sous-titre fp-role porte l'info Esc ; clic backdrop inchangé.
- **Sous-titre par onglet** : les deux chaînes de `showRegPane` du comp (srv/mcp), pas inventées.
- **Panneau droit** : statique (texte du comp) ; dot « Test en cours » pulsé à l'idiome phase-mur déjà utilisé par la ligne d'action.
- **Géométrie (décision OQ1)** : `(1560*p).min(screen.width()*0.98) × (840*p).min(screen.height()*0.90)` dans la branche `Couche::Reglages` de `geom_couche` — isolée, élargir ne touche que cette fenêtre (cascade/backdrop size-agnostic).
- **Intro générique (décision OQ2)** : formulation ci-dessus figée ; la peinture ne cite aucun serveur/modèle nommé — le champ URL reste la seule source de vérité du serveur.

## Verification

**Commands:**
- `cargo build --workspace` -- expected: compile propre, 0 warning.
- `cargo test -p bmad-ui` -- expected: 53 verts existants + nouveau test ✕.

**Manual checks (if no CLI):**
- Revue visuelle obligatoire (AGENTS.md 2026-12-17) : build réel, fenêtre gardée ouverte ; côte à côte avec `regfloat.png` / `dashboard-native.html?demo=regl` : chrome, ligne web en tête, panneau droit, dropdown, timeout numérique, libellés entiers ; captures dans `evidence-e05-req08-*/` + NOTES.md.
- INV-2 : les trois états du ping rejoués après refonte (stub + port mort), captures consignées.
- INV-1 : journal stub = toujours exactement un `GET /v1/models` par clic, zéro chemin modèle.