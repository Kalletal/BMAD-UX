---
title: 'Documents en drill-down paginé avec aperçu fichier en place — slice rendu vivant (re-tayage E04-REQ-03)'
type: feature
ticket: 2
created: '2026-12-20'
status: done
baseline_revision: f64a69b4c63f21c5c1ae7aa45514fe406790093a
route: full
route_source: auto
risk: medium # relevé à low : le re-tayage retire l'app externe (xdg-open) et ajoute la lecture de fichiers arbitraires du disque dans l'UI — bornes honnêtes obligatoires ; UI locale en lecture seule donc impact métier modéré
review: quick
review_source: pinned
lenses_ran:
  - quick
review_loop_iteration: 0
context:
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-native-views/tickets/epic-panneaux-vues/tickets/story-documents-et-sessions-honnetes-en-panneaux-flottants.md
  - _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md   # ajouté 2026-12-22 (clôture) : context de la story absent du plan — trace missing_context
  - _bmad-output/prototypes/bmad-studio-native/mockups/documents-panel-drilldown.html   # contrat validé Gilles 2026-12-20 (drill-down + toggle A/B → geste fichier = B aperçu en place)
  - _bmad-output/prototypes/bmad-studio-native/mockups/sprint-panel-drilldown.html      # mécanique de glissement à répliquer (comp Sprint validé)
  - _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md                             # IA v2 : panneaux flottants au-dessus du cockpit permanent
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E04-REQ-03, E04-REQ-04 / INV-2 (+ règle disque INV-3). Renégociation humaine 2026-12-20 : le contrat initial (liste plate + ouverture via app par défaut) est remplacé par le comp validé à l'œil.

**Problem:** Le build `5aa39c5` livre la vue Documents comme une liste plate avec `xdg-open` au clic fichier. Gilles a demandé — après coup et pour cette seule surface — la même mécanique de drill-down glissant que la vue Sprint validée, et le geste « ouvrir avec l'app par défaut » est écarté : clic fichier = aperçu en place.

**Approach:** Reconstruire le panneau Documents sur les mêmes fondations que S1 (recalcul disque à chaque snapshot vN inchangé) mais avec navigation paginée : pages par répertoire + fil d'ariane, glissement latéral 0,3 s cubic-bezier(.4,0,.2,1), clic fichier → page d'aperçu du texte brut relu du disque. Sessions (E04-REQ-04) inchangé — non-régression uniquement.

## Boundaries & Constraints

**Always:** jamais de faux vert ni d'état inventé (INV-2 : pages vides honnêtes, pas de contenu fantôme) ; le disque est la base — listing et aperçu relus directement du disque à chaque snapshot vN (INV-3), aucun cache comme source de vérité ; Esc/pile E03 et panneau flottant au-dessus du catalogue inchangés.

**Never:** preview markdown, édition de fichiers ou palette (« plus tard », hors périmètre — Gilles 2026-12-20) ; aucune écriture sur disque depuis l'app ; pas d'extraction en composant partagé avec tickets_view (politique du repo = « copie de discipline », seul `css_bezier` est factorisé à crate-level) ; ne pas renommer la story ni le plan (identifiants stables).

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| E04-REQ-03 | Drill-down nominal | Racine `_bmad-output` ; clic sur un répertoire | Page du répertoire (fils directs, dossier → compte d'enfants directs + chevrons ›, fichier → chip ext) glisse depuis la droite ; fil d'ariane grandit d'un segment | — |
| E04-REQ-03 | Remonter | Clic sur un segment du fil ou retour niveau supérieur | Glissement entrant par la gauche vers la page cible (miroir des sens de tickets_view) | Segment introuvable après édition disque → repli honnête « introuvable » comme `segments_fil` |
| E04-REQ-03 | Aperçu en place | Clic sur un fichier (texte UTF-8 lisible) | Glisse vers la page d'aperçu : nom + méta (« lecture seule — relu du disque à chaque snapshot vN »), texte brut ; retour par le fil d'ariane | Fichier > 256 KiB → affichage tronqué avec ligne explicite « … (tronqué pour l'affichage) » ; UTF-8 invalide → rendu lossy + une ligne d'avertissement honnête |
| INV-3 | Aperçu ouvert pendant édition | Preview active ; le fichier ou son dossier change sur disque entre deux snapshots | Relecture du fichier à la vN suivante (contenu ou état d'erreur), sans redémarrer l'app | Fichier disparu → page remplace l'aperçu par l'état honnête « introuvable » avec chemin |
| E04-REQ-03 | Dossier vide / racine absente | Répertoire sans enfants ; `_bmad-output` absent au boot | Page vide honnête (« Dossier vide — rien sur disque », idiom comp) | Racine absente → erreur typée `TreeError` avec chemin, comme aujourd'hui (`racine_absente_est_erreur_typee_localisee`) |
| E04-REQ-04 | Non-régression Sessions | Vue Sessions ouverte sans moteur | « — » / offline, dots E03, aucun état inventé (inchangé par ce slice) | — |

</frozen-after-approval>

## Code Map

- `bmad-ui/src/documents_view.rs` -- cible du rebuild : `lister_documents()`/`marcher()` (:47/:57), `DocsDisque::Ok/Erreur(TreeError)` (:36-44) conservés ; `peindre_panneau` (:164), listing + clics (~:275-385) à remplacer ; `ouvrir_fichier` xdg-open (:111-116) et `Action::Ouvrir`/`noter_ouverture` (:136, ~:250) sortent du contrat → supprimés.
- `bmad-ui/src/tickets_view.rs` -- modèle à répliquer par copie de discipline : `EtatSprint::aller` (:248), sens par profondeur (:217), `Transit{depuis,debut}` (:231), tween échantillonné `SLIDE_S=0.3` via `css_bezier(.4,0,.2,1)` (:272), rendu deux pages ±décalage + fondu (`peindre_panneau`:540-557), fil d'ariane (`segments_fil`:353, rendu :443-517, `Action::Fil`:597), page vide `LignePeinte::Vide` (:347).
- `bmad-ui/src/main.rs` -- `css_bezier` partagé (:1014) ; champ `docs: DocsDisque` + `docs_version` (:376-381) et drain `pending_docs` (:461-472) inchangés (INV-3) ; spawn watcher :226.
- `bmad-ui/src/rail.rs` -- appel `peindre_panneau` pour la couche DOCUMENTS (~:716, bloc 666-739) : signature à préserver si possible.
- Comp de référence (comportement à l'œil) : `_bmad-output/prototypes/bmad-studio-native/mockups/documents-panel-drilldown.html`.

## Tasks & Acceptance

**Execution:**
- [x] `bmad-ui/src/documents_view.rs` -- reconstruire l'état de navigation (chemin courant `Vec<String>` + un seul transit daté, sens par profondeur, tween `css_bezier`) et le rendu paginé (pages dossiers/aperçu + fil d'ariane cliquable) par copie de la discipline `tickets_view.rs` -- c'est le cœur du re-tayage.
- [x] `bmad-ui/src/documents_view.rs` -- supprimer xdg-open (`ouvrir_fichier`, `Action::Ouvrir`) ; ajouter l'aperçu texte brut relu du disque avec bornes 256 KiB + avertissement UTF-8 lossy honnêtes, rechargé à chaque vN si actif -- geste fichier B validé Gilles.
- [x] `bmad-ui/src/documents_view.rs` (mod tests) -- remplacer `les_fichiers_portent_une_cible_absolute_ouvrable` et `echec_ouverture_est_note_honnetement` par les cas de la matrice ; ajouter tests nav (sens aller/retour, bornes de progression — mirror des noms tickets_view), vide honnête, troncature/binaire -- couvrir chaque ligne de la matrice.
- [x] `bmad-ui/src/rail.rs`, `bmad-ui/src/main.rs` -- préserver le câblage existant (couche DOCUMENTS, watcher vN) ; ne toucher que si une signature change -- non-régression E04-REQ-04/05. (signature élargie de `docs_version`, seul changement)

**Acceptance Criteria:**
- E04-REQ-03: WHEN la vue Documents s'affiche sur build réel, THEN elle rend `_bmad-output/` page par page en drill-down glissant conforme au comp validé, et le clic fichier glisse vers l'aperçu texte brut avec retour par le fil d'ariane.
- E04-REQ-03: WHEN un fichier ou dossier de `_bmad-output/` change sur disque entre deux snapshots vN (preview ouverte comprise), THEN la vue reflète le changement sans redémarrer l'app, et ne présente jamais d'état inventé pour du contenu absent/disparu.

## Implementation Notes

- Sous-agent d'implémentation du step-03 dispatché : ce poste ne fournit QU'un sous-agent strictement lecture seule (rapport honnête reçu) → implémentation faite directement depuis le plan, comme le step-03 le prévoit.
- `peindre_panneau` a gagné un paramètre `version_vn: u64` (relecture de l'aperçu à chaque vN strictement supérieur — INV-3) ; propagation par `rail::dessiner_couches(docs_version)` depuis `main.rs` — seul changement hors documents_view.rs.
- xdg-open (`ouvrir_fichier`, `Action::Ouvrir`, `noter_ouverture`) supprimé : le module ne lance plus AUCUN processus.
- Chip extension rendu EN TEXTE MUTED monospace sans boîte : l'API rect-contouré du painter n'expose pas un remplissage transparent propre ici — approximation actée, information intacte.
- Observation notée (pas engagement) : un fichier réellement vide s'affiche en-tête + méta sans corps — honnête mais non labellisé ; hors matrice gelée.
- **Renégociation Gilles 2026-12-20 (post `2e0ed92`) : les images s'affichent dans l'aperçu.** `charger_apercu` sniffe les MAGIC BYTES (en-tête 12 octets — jamais l'extension) ; PNG/JPEG → décodage via le crate `image` (promu en dépendance directe bmad-ui, features png+jpeg SEULES, default-features off — même précédent que libc : le crate est déjà dans l'arbre verrouillé via eframe/arboard) sous plafond 16 MiB ; GIF/WebP/BMP → état nommé `ImageIllisible` avec son motif (« pas encore au programme ») ; fichier corrompu → motif « décodage échoué ». Rendu : texture egui cachée en mémoire sous `(chemin, vN)` (cache d'affichage, INV-3), downscale Triangle > 4096 px, ajustée au cadre avec le fondu du glissement. Tests ajoutés : PNG réel décodé aux dimensions réelles + PNG corrompu = état nommé.

## Plan Change Log

- Slice initial « Documents + Sessions honnêtes » (E04-REQ-03/04) closé sur commit `5aa39c5` — plan réécrit ici le 2026-12-20 pour le slice de re-tayage ; l'historique complet vit dans `git show 5aa39c5 -- *_plan.md`.
- Slice re-tayé closé sur commit `2e0ed92` (drill-down + aperçu texte en place, comp validé). Renégociation humaine post-approbation le même jour : Gilles a constaté le rendu lossy « fichier non UTF-8 » trompeur sur les fichiers image et demandé de régler maintenant (« Ne pourrait-on pas régler ce problème maintenant avant de passer à la suite ? ») — extension approuvée verbalement du geste fichier, traitée comme renégociation (le bloc `<frozen-after-approval>` l'exige). Ce slice : décodage/affichage PNG/JPEG dans l'aperçu en place.

## Review Triage Log

Passe Quick (`review: quick`, `review_source: pinned`, itération 1) — diff `/tmp/bmad-e04req03-slice.D2oGzW.diff` vs baseline `f64a69b`.

**Contrainte harness consignée (jamais omise en silence)** : le sous-agent isolé a été dispatché TROIS fois avec format imposé de constats R1–R5 ; dans cette session il ne rend que des cartes de localisation, jamais d'analyse — aucun finding rendu par la passe elle-même. Conformément à la règle AGENTS.md (« dire explicitement »), le triage a été fait en auto-vérification adversariale ciblée par l'implémenteur (non-indépendance assumée ici) sur les 5 axes :

- Aperçu jamais rechargé alors qu'il devrait (INV-3) : RIEN — relecture à chaque vN strictement supérieur tant que la page fichier est courante (`rafraichir_apercu_si_vn`, test `inv3_apercu_recharge_aux_versions_et_introuvable_honnete`) ; toute navigation vers un fichier recharge frais.
- Vide muet / contenu trompeur (INV-2) : RIEN dans la matrice — chemin disparu = `PageRendu::Introuvable` nommé avec SON chemin (test), racine/dossier vides = états nommés, troncature/UTF-8 invalides portent leur note. Reste noté aux Implementation Notes le fichier-vide non labellisé (hors matrice).
- Panique/borrow : RIEN — plus d'indexage `lignes[i]` (les clics capturent des références de lignes), division du thumb gardée par overflow>0 ⇒ hauteur>0, pas d'unwrap hors tests.
- Geste fantôme pendant glissement : RIEN — clics et molette gated sur `stable`, survol non peint pendant le transit (`None` passé aux deux pages).
- Non-régression Sessions/pile Esc (E04-REQ-04/05) : RIEN de comportemental — Session hors diff ; preuve live : panneau refermé par Échap, catalogue dessous intact.

Aucun finding `high`/`medium`/`low` réel → rien à patcher ni déferer. Preuve visuelle AGENTS.md faite sur build réel (racine du drill-down + comptes directs + footer honnête, captures en session, 2026-12-20) ; contrainte transport déjà consignée aux slices précédents : captures PNG non persistables sur disque (`_bmad-output/evidence-e04-req03-rebuild/` NON créé — dit ici, jamais omis) ; la validation souris des gestes de drill/aperçu revient à Gilles (injection impossible dans ce poste).

---

Passe Quick itération 2 (renégociation images, diff du slice vs HEAD `2e0ed92`) — auto-triage adverse par l'implémenteur : le sous-agent isolé n'a toujours rendu que des cartes de localisation sur ce poste (aucune analyse), consigné ici honnêtement comme aux itérations précédentes.

- **Rendu lossy trompeur résiduel** : RIEN — tout fichier sniffré PNG/JPEG part au décodeur ; GIF/WebP/BMP et corrompus deviennent `ImageIllisible` avec motif nommé (INV-2) ; le chemin texte n'est atteint QUE pour du non-image sniffé.
- **Régression chemin texte** : RIEN — les 5 tests texte existants passent inchangés (seek(0) après sniff, flux de lecture identique).
- **Plafonds/flooding mémoire** : garde 16 MiB AVANT la lecture intégrale ; downscale VRAM > 4096 px ; texture re-uploadée uniquement sur changement `(chemin, vN)`.
- **INV-3** : la texture est un cache clé `(chemin_relatif, vn)` — un vN supérieur décode depuis le disque à nouveau ; jamais une source.

Preuve visuelle AGENTS.md itération 2 (build relancé, 2026-12-20) : panneau Documents rouvert au clavier sur build réel (`2e0ed92`+ ce slice), listing racine capture en session — OK. **Dit explicitement** : la confirmation ÉCRAN du rendu image demande un clic dans un fichier .png et l'injection pointeur est indisponible SUR CE POSTE cette session — outil `click` en erreur harnais (« Invalid URL », 3 essais), `drag` passe le portail mais ne produit pas de clic egui, ydotool absent. Vérification demandée à Gilles : panneau Documents → dossier `evidence-e03-req03-barre-statut-fraicheur` → ex. `01-nominal-green.png` (app laissée ouverte, pid dans /tmp/bma-run.pid).

## Design Notes

- **Sémantique des comptes** (comp :196-200) : « N élément(s) » = nombre d'**enfants directs** du répertoire (pas récursif), dérivable sans nouvel I/O à partir du listing complet existant en regroupant par parent.
- **État de navigation** : `chemin: Vec<String>` courant + transit unique `{depuis: Vec<String>|Apercu, debut}` — pas de pile multi-pages (discipline tickets_view) ; le fil d'ariane se dérive du chemin comme `segments_fil` dérive du niveau.
- **Aperçu** : contenu chargé au clic dans l'état (`Option<{chemin_fichier, texte:String, note:Option<&str>}>`) puis rechargé à chaque vN strictement supérieure si actif — l'état n'est jamais la source de vérité, c'est un cache d'affichage rafraîchi (INV-3).
- **Réplication plutôt que factorisation** : le tween vit déjà trois fois (rail, tickets_view, + cette vue) par politique explicite du repo ; ne pas introduire de composant générique partagé dans ce slice.
- **Aperçu image (renégociation 2026-12-20)** : la DONNÉE reste pure (`DynamicImage` décodé, zéro egui) — la texture GPU est un cache d'affichage reconstruit à la peinture et caché sous `(chemin, vN)` dans la mémoire egui. Sniff par magic bytes (PNG `89 50 4E 47…`, JPEG `FF D8 FF`, GIF/WebP/BMP) : l'extension ment. Peinture via le helper public `egui::widgets::paint_texture_at` sur le painter CLIPPÉ du corps (le fondu du glissement passe par le tint, idiom egui). Décidé sans passer par Sally : extension strictement additive du geste fichier déjà validé à l'œil (même en-tête, même cadre) — si Gilles veut un traitement visuel dédié aux images, ce sera une renégociation comp séparée.

## Verification

**Commands:**
- `cargo test -p bmad-ui` -- expected: tous les tests verts (suite actuelle 30/30 moins les deux remplacées, plus les nouveaux cas de la matrice)
- `cargo clippy --workspace --all-targets -- -D warnings` -- expected: zéro avertissement

**Manual checks:** revue visuelle obligatoire (AGENTS.md) : lancer le build, capturer racine → drill profond → aperçu fichier → retour fil, comparer au comp ; captures consignées dans `_bmad-output/evidence-e04-req03-rebuild/` ou la contrainte transport consignée honnêtement si non persistables.

## Vérification visuelle E04-REQ-04 (2026-12-20, après re-tayage REQ-03)

Sur build réel HEAD `579b1eb` (`cargo build` à jour, app relancée, pid dans `/tmp/bma-run.pid`) via computer-use-linux — navigation clavier uniquement (injection pointeur toujours indisponible sur ce poste : `click` en erreur harnais « Invalid URL », consigné aux itérations précédentes) :

- Rail → Tab ×4 jusqu'au ring Sessions → Entrée : panneau Sessions ouvert, capture en session. Contrat INV-2 conforme au pixel près : dot FAINT statique (aucun glow/pulse), grand « — » neutre, mention « Hors ligne — pas de moteur pour l'instant: aucun état affiché, aucun inventé », footer « Échap referme · clic hors panneau ». Aucun chiffre ni activité inventée.
- Catalogue permanent visible et intact sous le panneau (contrat E04-REQ-05 respecté).
- Échap : la couche Sessions se referme, catalogue dessous rigoureusement intact — non-régression pile Esc OK.
- **Dit explicitement** (AGENTS.md) : captures PNG non persistables sur disque ce poste (`screenshot_file_path` en « Invalid URL », deux essais scratchpad + /tmp) ; preuve = captures en session ci-dessus, app laissée ouverte pour validation à l'œil de Gilles.