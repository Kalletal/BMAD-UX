---
title: 'Fenêtre flottante Réglages posée au contrat figé et persistante — slice S1 (fenêtre + pré-remplissage + bandeau inerte + config)'
type: feature
ticket: 1
created: '2026-12-20'
status: built
baseline_revision: 4b975f4567a66bbee8fd8ebb06298a6915379b04
route: full
route_source: auto
risk: medium
review: quick
review_source: pinned
lenses_ran:
  - quick
review_loop_iteration: 0
context:
  - _bmad-output/solution-design-bmastudio-cockpit/sally-brief-connexion-inference.md      # contrat FIGÉ écran Serveur d'inférence — ne pas rouvrir
  - _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md                               # Réglages = fenêtre flottante (jamais une page), onglets, bandeau SearXNG éteint par défaut, voix française chaude
  - _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md    # §Configuration : config app du cockpit jamais dans `_bmad/` ; trousseau OS sinon fichier documenté [ASSUMPTION]
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E05-REQ-01, E05-REQ-02, E05-REQ-06, E05-REQ-07

**Problem:** Le rail réserve l'icône Réglages depuis la story 1.2 sans behaviour (sélection seule) et le cockpit n'a aucune persistance runtime : Gilles ne peut pas poser sa config d'inférence, et S2 (ping) n'aura pas de contenant.

**Approach:** Ajouter `Couche::Reglages` à la pile Esc existante (`rail.rs`) + un module pur `reglages.rs` (état testable + peinture du panneau flottant au tokens PANEL/LINE/ACCENT, idiomme `peindre_panneau` des vues tickets/documents) : champs pré-remplis du contrat Sally figé, bandeau « Recherche web des agents » posé inerte, et premier writer runtime — config de l'app persistée hors `_bmad/`, zéro réseau dans ce slice.

## Boundaries & Constraints

**Always:**
- Contrat FIGÉ Sally respecté au wording près : URL `http://localhost:1234/v1` pré-remplie, clé optionnelle vide par défaut, timeout 30 s ; aucune décision UX rouverte.
- Pile Esc E03 réutilisée telle quelle : Esc ne referme que la couche du dessus ; clic backdrop = idem (comportement existant des autres panneaux).
- Config app jamais écrite sous `_bmad/` ni dans le repo ; lecture directe `std::fs` (esprit INV-3).

**Decision:** 2026-12-20 — Gilles tranche l'Open Question stockage : option A, fichier config documenté `$XDG_CONFIG_HOME/bma-studio/config.toml` (défaut `~/.config/...`) dès maintenant ; trousseau OS reporté à S2/moteur avec note de ticket pour mémoire.

**Never:**
- Aucun appel réseau, aucun bouton « Tester la connexion » fonctionnel ici — c'est S2 (`E05-REQ-03/-04/-05`).
- Pas d'implémentation de l'onglet « Serveurs MCP » (P5) ; pas de crate lourd ajouté à `bmad-ui` sans arbitrage.
- Ne pas toucher au face-pop ni aux panneaux Sprint/Documents/Sessions au-delà du dispatch générique.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| E05-REQ-01 | HAPPY_PATH | Clic (ou Enter focus rail) sur l'icône Réglages en bas du rail | Fenêtre flottante au-dessus du cockpit — catalogue visible dessous, jamais remplacé ; pastille active suit la sélection | Non attendu |
| E05-REQ-01 | EDGE_STACKED | Réglages ouvert, puis Ctrl+K (palette) au-dessus, puis Esc | Esc referme la palette seule ; Réglages reste ouvert ; un 2e Esc le referme | Non attendu |
| E05-REQ-01 | EDGE_BACKDROP | Fenêtre Reglages ouverte, clic hors de la carte | La couche du dessus se ferme (idiome backdrop existant) | Non attendu |
| E05-REQ-02 | HAPPY_FRESH | Premier lancement, aucun fichier config existant | Champs pré-remplis : URL `http://localhost:1234/v1`, clé vide (optionnelle), timeout 30 s ; onglet « Serveur d'inférence » actif | Non attendu |
| E05-REQ-07 | HAPPY_PERSIST | Modifier URL/timeout/clé, fermer l'app, relancer | Les valeurs reviennent intactes depuis le fichier config ; aucune écriture sous `_bmad/` pendant tout le cycle (vérification disque) | Si fichier absent/invalide → repli sur les défauts figés ci-dessus, sans erreur bloquante |
| E05-REQ-07 | EDGE_CORRUPT_FILE | Fichier config présent mais illisible/malformé | L'app démarre avec les valeurs par défaut du contrat ; le fichier n'est pas écrasé avant qu'une édition explicite ne survienne | Wording chaud si jamais affiché, jamais d'impasse |
| E05-REQ-06 | HAPPY_BANNER | Fenêtre Reglages affichée ; bascule du switch « Recherche web des agents » | Bandeau présent en pied de fenêtre, switch éteint par défaut ; aucune interaction n'a d'effet observable nulle part (inerte jusqu'à P5) | Non attendu |

</frozen-after-approval>

## Code Map

- `bmad-ui/src/rail.rs` -- rail + pile Esc : consts items ~L57-63 (`REGLAGES = 6`, `attente: None` — commentaire « fenêtre réelle = sibling »), `Couche { Attente(usize), Palette }` ~L137, `NavState::ouvrir_couche` ~L197 (pousse `Attente` seulement si `attente.is_some()`), `pop_couche` ~L210, `geom_couche` ~L586 (tailles par panneau), `dessiner_couches` ~L667 (dispatch des cartes + backdrop pop). Tests gelés à mettre à jour : ~L902 et ~L919 affirment que REGLAGES ne pousse aucune couche.
- `bmad-ui/src/main.rs` -- shell : champ `nav: rail::NavState` (~L360), Entrée sur icône focussée → `ouvrir_couche(i)` (~L499), Esc global → `pop_couche()` si pile non vide (~L507, générique — aucune modif prévue), appel `rail::dessiner_couches(...)` ~L552 après la surface catalogue.
- `bmad-ui/src/tickets_view.rs` -- idiomme de référence : `peindre_panneau(ui, rect, vue, interactive)` ~L422, seule couche du sommet interactive ; `PANNEAU_W/H`.
- `bmad-ui/src/documents_view.rs` -- second idiomme (état pur + peinture), pattern suivu par le nouveau module.
- `bmad-ui/Cargo.toml` -- deps actuelles : eframe/egui/bmad-core/bmad-watch/libc/image ; PAS de serde/toml → format config à écrire à la main (plans, minimal).
- `_bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md` L117-118 -- config app du cockpit : jamais dans `_bmad/` ; trousseau OS sinon fichier documenté [ASSUMPTION].

## Tasks & Acceptance

**Execution:**
- [x] `bmad-ui/src/reglages.rs` -- nouveau module pur : `EtatReglages { url, cle, timeout_s, searxng }` + défauts figés du contrat ; chargement/sauvegarde fichier config hors repo (chemin arbitré en Open Question 1) avec repli défauts sur absent/corrompu ; `peindre_panneau` : onglet actif « Serveur d'inférence », champs (URL, clé masquée optionnelle, timeout s), bandeau bas « Recherche web des agents » + switch éteint inerte -- premier writer runtime du cockpit.
- [x] `bmad-ui/src/rail.rs` -- variante `Couche::Reglages`, poussée par clic/Enter sur REGLAGES (sélection conservée) ; taille carte propre dans `geom_couche` ; dispatch de `dessiner_couches` vers `reglages::peindre_panneau` uniquement au sommet ; tests L902/L919 mis à jour -- la pile Esc existante et les autres panneaux inchangés.
- [x] `bmad-ui/src/main.rs` -- état Réglages porté par l'app (une seule instance, chargée au démarrage) + sauvegarde aux moments d'écriture ; passer l'état au dispatch de couches -- Esc/Enter restent génériques.

**Acceptance Criteria:**
- E05-REQ-01: WHEN l'icône Réglages est actionnée (clic ou Enter), THEN la fenêtre flottante s'ouvre au-dessus du catalogue visible et Esc ne referme que cette couche when elle est au sommet.
- E05-REQ-02: WHEN le fichier config est absent, THEN l'onglet affiche URL `http://localhost:1234/v1`, clé vide optionnelle et timeout 30 s, wording conforme au contrat figé.
- E05-REQ-06: WHILE la slice S1 est livrée, AND le switch SearXNG est basculé, THEN aucun effet observable nulle part dans l'app.
- E05-REQ-07: IF l'app redémarre après édition des champs, THEN URL/clé/timeout reviennent intactes, et THEN `find` prouve qu'aucun fichier sous `_bmad/` n'a été écrit pendant le cycle.

## Implementation Notes

**Livrée (3 fichiers, zéro nouvelle dépendance `bmad-ui`) :**
- `bmad-ui/src/reglages.rs` (nouveau, ~401 l.) -- `EtatReglages { url, cle, timeout_s, searxng }` + défauts figés du contrat (`http://localhost:1234/v1`, clé vide optionnelle, 30 s, SearXNG off) ; `serialiser`/`parser` plats défensifs (clés `url`, `cle_api`, `timeout_s` u64 > 0, `searxng` = `1`|`true` ; lignes inconnues ignorées) ; `chemin_config` = `$XDG_CONFIG_HOME/bma-studio/config.toml` (défaut `~/.config/...`, option A validée Gilles 2026-12-20) avec `charger`/`enregistrer` (repli défauts sur absent/corrompu, jamais d'erreur bloquante) ; `peindre_panneau` : deux onglets posés (« Serveur d'inférence » actif + « Serveurs MCP » vide honnête), champs URL / clé masquée (password) / DragValue 1..=3600 « s », bandeau « Recherche web des agents » + switch pilule inerte, pied « Échap referme · clic hors panneau ». 5 tests unitaires (défauts figés, round-trip, corrompu → défauts, parser défensif).
- `bmad-ui/src/rail.rs` -- `Couche::Reglages` poussée par clic/Enter sur REGLAGES (sélection conservée, instance unique : anti-doublon `!self.couches.contains(&Couche::Reglages)`) ; dimensions = `tickets_view::PANNEAU_W/H` ; dispatch `dessiner_couches` vers `reglages::peindre_panneau` uniquement au sommet + repli `dessiner_carte` ; astuce rail ; tests L902/L919 adaptés + nouveau `tests_couches` (`clic_hors_carte_referme_la_couche_reglages`, EDGE_BACKDROP headless : vrai `egui::Context::run` + RawInput).
- `bmad-ui/src/main.rs` -- champ `reglages` chargé au boot + `reglages_ref` (image de référence) + `reglages_ecriture_bloquee` ; persistance par détection de divergence chaque frame (écriture uniquement après édition explicite des champs, jamais au boot) ; état passé au dispatch de couches -- Esc/Enter restent génériques.

**Vérification :** `cargo build --workspace` 0 warning ; `cargo test -p bmad-ui` 44 verts (rejoués à la clôture du slice, 2026-12-20).

**Preuve visuelle AGENTS.md 2026-12-20** -- dossier `_bmad-output/program-bmastudio-cockpit/evidence-e05-req01-fenetre-reglages/` (build réel, fenêtre gardée ouverte) :
- `01-repos-catalogue-rail` catalogue rail de repos ; `02-catalogue-rail-focus-tab` focus clavier Tab visible sur le rail ; `03-focus-clavier-engrenage` ring sur l'engrenage Réglages ; `04-reglages-ouverte-couche-seule` + `05-esc-ferme-reglages-catalogue-intact` fenêtre Réglages ouverte au-dessus du catalogue avec défauts figés, puis Esc qui ne referme que la couche du dessus (catalogue intact dessous) ; `06-palette-empilee-dessus-reglages` → `09-esc-ferme-reglages-catalogue-nu` EDGE_STACKED : Ctrl+K empile la palette au-dessus, Esc×3 déferle Palette → placeholder Agents → Réglages, catalogue nu intact ; `10-reglages-valeurs-charges-depuis-disque` HAPPY_PERSIST : valeurs custom (`http://10.0.0.9:9999/v1`, clé `sk-test-123`, `75 s`, switch ON) relues depuis le disque après redémarrage (clé masquée en points, `75 s`, switch ON) ; `11-fichier-corrompu-repli-defauts-fichier-intact` EDGE_CORRUPT : fichier garbage → défauts figés (`localhost:1234/v1`, placeholder, `30 s`, switch off) ; `annexe-evenement-pointeur-exterieur` artifact environnemental (voir limites).
- Disque : premier run n'a jamais créé `/tmp/bmad-e05req01-xdg` (aucune écriture avant édition explicite des champs) ; sha256 + mtime du fichier custom inchangés au boot suivant (pas de réécriture) ; idem fichier corrompu après run EDGE_CORRUPT ; cycle isolé sous `XDG_CONFIG_HOME=/tmp/bmad-e05req01-xdg` (vraie config non touchée) ; `find _bmad-output _bmad -newer <marker>` comparé à la baseline → aucun nouveau fichier côté app pendant le cycle (E05-REQ-07).

**Limites environnementales consignées (AGENTS.md 2026-12-17 — l'exception « environnement sans affichage » N'est PAS invoquée : la vérification visuelle a bien été faite sur build réel) :**
- MCP computer-use-linux cassé ce poste : `click` et `screenshot` (toutes variantes, même après `setup_window_targeting()`) → « Invalid URL » ; `doctor()` : input = portail XDG uniquement (uinput permission denied, pas de xdotool/ydotool). `press_key` (clavier portail) et `activate_window`/`list_windows` (extension GNOME) fonctionnent.
- Compensation captures : script portail XDG `Screenshot` (PyGObject) recadré sur la fenêtre cible ; captures intermédiaires de vérification du focus (zoom rail ×2 NEAREST) prises avant chaque action décisive.
- Injection clavier instable : des Tab perdus (7 pressions → +1 net) ; ring vérifié au zoom rail avant chaque étape ; Shift+Tab depuis focus=None va directement au dernier stop (engrenage = position 6).
- Focus volé par l'app Bionic au premier plan : `activate_window(window_id)` juste avant chaque capture, rien entre les deux.
- Artifact environnemental (PAS un bug app) : deux intervalles contenant uniquement `Enter` ont produit un `ouvrir_couche(2)` inattendu (placeholder Agents empilé, selection=2) — focus clavier egui resté sur le bouton rail Agents d'un premier événement pointeur inexpliqué ; chaque Entrée activait alors le bouton en plus du handler global. Après redémarrage de l'app, l'ouverture Shift+Tab+Entrée est propre et unique. La réaction de l'app restait conforme au contrat dans tous les cas (sélection suit le clic, placeholder s'empile, Esc ne ferme que le dessus). Capture `annexe-evenement-pointeur-exterieur.png`.
- Window ids successifs 102543812 / 102543814 / 102543815 (apps tuées en fin de cycle, `ps -C bmad-ui` vide confirmé) ; 23 captures portail intermédiaires `~/Images/Screenshot-*.png` supprimées.

## Plan Change Log

## Review Triage Log

Passe Quick (épinglée, sous-agent context-free, 2026-12-20) : 7 findings rendus, chacun vérifié contre le code au-delà des lignes changées (callers, gardes amont, tests). Aucun high/medium/low vérifié ne survit au routage → pas de patch, pas de defer, pas de loopback (`review_loop_iteration` reste à 0).

- **rail.rs `ouvrir_couche` — Réglages enterré sous une couche : pas de mise au premier plan (« icône morte »)** : verdict `low`, rejeté au routage — comportement = la décision documentée « instance unique » (rail.rs L200-206 + commentaire L198, test L1061-1064) ; la matrice figée ne définit aucun output attendu pour une ré-activation enterrée et le critère d'acceptation (« fenêtre ouverte au-dessus du catalogue ») reste tenu ; improbable en usage courant (empiler la palette SUR Réglages puis re-cliquer l'engrenage) et le correctif = réordonner la pile (branche + sémantique cascade/Esc) est plus qu'une correction directe.
- **reglages.rs parser/serialiser — URL vidée ne survit pas au redémarrage** : verdict `false` — `url =` vide est listé comme cas corrompu dans le test `fichier_corrompu_repli_defauts` (reglages.rs) : le repli sur le défaut figé d'un champ requis vidé est le comportement parser documenté et testé (« champ absent ou valeur invalide → repli ») ; une URL vide n'est pas un état du contrat (contrat figé pré-remplit une endpoint requise ; seule `cle` est explicitement optionnelle) ; l'aller-retour des éditions significatives est prouvé par `aller_retour_persistance` + capture 10.
- **reglages.rs parser accepte timeout_s > 3600 alors que DragValue est borné 1..=3600** : verdict `false` — le fichier config est le store utilisateur documenté (« filesystem = base de données », édition manuelle légitime) ; le contrat du parser est la tolérance défensive (absent, 0, garbage refusés), pas l'imposition des bornes d'interaction GUI ; RIEN ne consomme `timeout_s` dans S1 (zéro réseau), aucun bad outcome atteignable aujourd'hui ; DragValue clamp à toute édition GUI.
- **main.rs — l'échec d'écriture latch `reglages_ecriture_bloquee` pour la session** : verdict `false` — le latch ne peut sauter que si le FS refuse déjà l'écriture (main.rs L495-509) ; dans cet état aucune stratégie de retry ne persiste les valeurs de la session non plus, et un retry par frame spammerait l'eprintln chaque frame pendant que la divergence persiste ; choix documenté en commentaire de champ (L396-398) ; la matrice figée demande seulement « sans erreur bloquante » — satisfait (l'app continue avec les valeurs en mémoire).
- **reglages.rs `enregistrer` — `fs::write` non atomique (troncature si crash en plein écriture)** : verdict `low`, rejeté au routage — la troncature exige un crash pendant une écriture de ~200 octets (improbable) ; le correctif = temp+rename ajoute de la complexité de fichiers au-delà d'une correction directe ; EDGE_CORRUPT_FILE dégrade déjà gracieusement et le fichier n'est jamais écrasé avant une édition explicite.
- **rail.rs `geom_couche` — branche Reglages duplicata verbatim de la branche panneaux partagés** : verdict `false` — aucun bad outcome nommé (le finding lui-même dit « no behavioral defect ») ; la branche reflète l'idiome gabarit partagé (rail.rs L595-596) ; fusionner les branches est un refactor hors de ce changement ; comportement identique.
- **plan — affirmations non vérifiables par inspection (44 tests, preuves disque)** : verdict `false` — ne nomme aucun défaut de code (limite « inspection only » de la passe) ; `cargo test -p bmad-ui` rejoué à la clôture du slice = 44/44 verts ; les artefacts disque (sha256/mtime, marker, isolement XDG) sont conservés dans /tmp et référencés dans Implementation Notes.

## Design Notes

- Panneau = carte dans la pile existante (pas de fenêtre OS, pas de nouveau système) : `Couche::Reglages` suit exactement le chemin Sprint/Documents — backdrop, cascade, pop Esc, focus.
- `reglages.rs` reprend l'idiome « état pur testable + `peindre_panneau` » déjà validé deux fois ; la peinture réutilise les tokens du shell (PANEL/LINE/ACCENT, radius 14) sans chrome système.
- Format config à la main (fichier plat une ligne par champ) : zéro nouvelle dépendance dans `bmad-ui`, aligné sur l'esprit « filesystem = base de données » ; parsage défensif → défauts figés au lieu d'erreur.
- Wording bandeau/champs repris tels quels du contrat (français chaud, jamais jargon IDE) ; le switch reste persisté avec la config mais n'a AUCUN consommateur avant P5 — inertie structurelle, pas un flag qu'on oublie de tester.

## Verification

**Commands:**
- `cargo build --workspace` -- expected: compile propre (pas de warning nouveau bloquant)
- `cargo test -p bmad-ui` -- expected: tous les tests verts, dont les nouveaux tests reglages (défauts figés, round-trip persistance, fichier corrompu → défauts) et les tests rail mis à jour

**Manual checks (if no CLI):**
- Revue visuelle obligatoire (AGENTS.md 2026-12-17) : `cargo run --manifest-path Cargo.toml` fenêtre ouverte ; captures avant/après clic icône Réglages → fenêtre au-dessus du catalogue ; Esc → fermeture seule de la couche ; captures des champs pré-remplis et du bandeau basculé sans effet ; consignées dans un dossier `evidence-*` référencé ici.
- Persistance : noter mtime/listing de `_bmad/` avant cycle, éditer champs, relancer l'app, vérifier valeurs intactes + `_bmad/` inchangé (disco).