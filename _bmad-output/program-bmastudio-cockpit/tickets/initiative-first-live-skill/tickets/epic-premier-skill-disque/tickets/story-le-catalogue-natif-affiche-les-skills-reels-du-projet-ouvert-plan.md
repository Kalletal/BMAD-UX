---
title: 'Catalogue écran depuis le vrai disque — slice E02-REQ-06 (preuve de style)'
type: feature
ticket: 1
created: '2026-12-17'
status: built
baseline_revision: 79db2ad9157a6d7160b64867f04cd29db1fe3984
route: full
route_source: auto
risk: medium
review: quick
review_source: pinned
lenses_ran: ["quick", "quick-slice5", "quick-slice6"]
review_loop_iteration: 1
context:
  - _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md
  - _bmad-output/prototypes/bmad-studio/DESIGN.md
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E02-REQ-01 (story 2.1 couvre les REQ 01..06 ; **ce run ne construit que E02-REQ-01** — les REQ 02..06 restent des slices ultérieurs du même plan)

**Problem:** Aucun workspace cargo n'existe dans le dépôt : la story exige quatre crates (`bmad-core`, `bmad-watch`, `bmad-engine` en coquille, `bmad-ui` = shell eframe issu de l'epic idiomes), mais seul un projet autonome `bma-studio/` est là — rien qui compile depuis la racine du projet root.

**Approach:** Monter le workspace cargo à la racine : manifeste `[workspace]`, porter le code des idiomes dans la crate `bmad-ui` (git mv de `bma-studio/`, aucun changement de rendu), et créer les trois autres crates en coquilles lib sans logique métier — la compilation du projet root passe pour les quatre.

**Décisions OQ du slice E02-REQ-05 (Gilles, 2026-12-19) :**

Decision: OQ1 tranché par Gilles : option (b), argument CLI optionnel avec repli sur le cwd — la question est fermée, ne pas re-demander au build.
Decision: OQ2 tranché par Gilles : option (b), ligne d'erreur visible portant la cause typée ; composition avec les tokens DESIGN.md existants (aucun token erreur dédié) — la question est fermée, ne pas re-demander au build.

**Décision OQ du slice E02-REQ-06 (Gilles, 2026-12-19) :**

Decision: OQ1 tranché par Gilles : option B — preuve contractuelle PUIS Visuals centralisé ; `transplanted_visuals()` unique nourri exclusivement du bloc const tokens DESIGN.md, appliqué une fois dans la closure run_native (`cc.egui_ctx.set_visuals`), rendu écran attendu pixel-identique prouvé par diff avant/après — la question est fermée, ne pas re-demander au build.
</frozen-after-approval>

## Tasks & Acceptance

**Execution:**
- [ ] `/Cargo.toml` -- créer le manifeste workspace racine : `[workspace] members = ["bmad-ui", "bmad-core", "bmad-watch", "bmad-engine"]`, `resolver = "2"`, et `[profile.release] lto = true` repris de `bma-studio/Cargo.toml` (le profil vit à la racine du workspace) -- E02-REQ-01
- [ ] `bmad-ui/` (`git mv bma-studio bmad-ui`) -- renommer le package `bma-studio` → `bmad-ui` dans son Cargo.toml, code source et comportement **inchangés** (titre de fenêtre « BMAStudio » conservé) ; le lock du projet autonome est supprimé au profit d'un lock racine généré par la compilation du workspace -- E02-REQ-01
- [ ] `bmad-core/Cargo.toml` + `bmad-core/src/lib.rs` -- crate lib en coquille sans AUCUNE dépendance (règle dure du solution design : aucun type UI, parseurs purs arriveront au slice suivant), doc de module annonçant le rôle -- E02-REQ-01
- [ ] `bmad-watch/Cargo.toml` + `bmad-watch/src/lib.rs` -- crate lib en coquille sans dépendances (le watcher notify arrive à l'initiative native-views, Decision 2026-12-16) -- E02-REQ-01
- [ ] `bmad-engine/Cargo.toml` + `bmad-engine/src/lib.rs` -- crate lib en coquille sans dépendances (le moteur arrive aux P3/P4) -- E02-REQ-01
- [ ] `/.gitignore` -- créer à la racine avec `/target` (le workspace construit dans target/ racin ; aucun .gitignore racine n'existe aujourd'hui) -- E02-REQ-01

**Acceptance Criteria:**
- E02-REQ-01: WHEN la compilation du projet root est lancée (`cargo build` à la racine), THEN le workspace cargo des quatre crates passe sans erreur.
- Garde-fils hors REQ (non contractuel) : le binaire porté s'exécute et rend l'identique au repos validé de l'épic idiomes — aucun changement de rendu avec ce slice.

**Slice 2 — execution (E02-REQ-02, corpus fixtures réel) :**

Traces : **E02-REQ-02** + invariant **INV-3** (story 2.1 couvre les REQ 01..06 ; ce run ne construit que E02-REQ-02 — le parser typé est le slice E02-REQ-03, l'erreur isolée E02-REQ-04, le catalogue écran E02-REQ-05).

**Execution:**

- [x] `bmad-core/tests/fixtures/bmad-project/.agents/skills/<31 skills>/` -- reproduire dans le repo une install BMad réelle : copie intégrale de `.agents/skills/` du disque (les 31 skills, SKILL.md + fichiers compagnons, ~5,2 Mo), sous la forme d'un arborescence-projet miroir (`bmad-project/.agents/skills/`) que les slices suivants pointeront comme « projet ouvert » -- E02-REQ-02
- [x] `bmad-core/tests/fixtures/bmad-project/README.md` -- provenance datée du corpus : source exacte (`.agents/skills/`, commit d'où la copie provient), effectif épinglé 31, et la note « un SKILL.md imbriqué existe sous `bmad-toolsmith/shapes/plain-skill/assets/sample-skill/` — les scans de catalogue doivent compter au premier niveau » -- E02-REQ-02
- [x] `bmad-core/tests/corpus_fixtures.rs` -- test d'intégrité du corpus, **std-only** (règle dure : bmad-core sans dépendance) : la liste épinglée des 31 noms de skills est présente exactement (aucun manquant, aucun surplus), chaque répertoire contient un `SKILL.md` dont le frontmatter commence par `---` et porte des champs non vides `name:`/`description:` ; lecture directe du disque via `std::fs` depuis `CARGO_MANIFEST_DIR` (INV-3 : jamais de store interne) -- E02-REQ-02

**Acceptance Criteria:**

- E02-REQ-02: WHEN les tests tournent sur `tests/fixtures/`, THEN ils lisent une install BMad réelle reproduite dans le repo, jamais un store interne (INV-3).

**Slice 3 — plan & execution (E02-REQ-03, parsing typé résolu) :**

Traces : **E02-REQ-03** + invariant **INV-3** (story 2.1 couvre les REQ 01..06 ; ce run ne construit que E02-REQ-03 — la boucle d'isolation corpus est le slice E02-REQ-04, catalogue écran E02-REQ-05/06).

**Boundaries & Constraints (figées à l'approbation) :**

Always : lecture directe du disque via `std::fs` (INV-3 — jamais de store interne) ; `bmad-core` reste sans AUCUNE dépendance (règle dure solution design, aucun type UI) ; parser épinglé contre le format BMad v7.2.1 (module method, `.agents/skills/bmod-method/bmod.toml`) — l'assumption du story exige de noter ce numéro à la livraison.

Never : pas de parseur YAML général ni de support des scalaires repliés/multilignes (`>` `|` `+`) hors contrat v7.2.1 (Err documenté plutôt que silence) ; pas de boucle scan/isolation multi-artefacts (contrat E02-REQ-04, slice suivant) ; aucun type egui/rendu dans bmad-core ; ni les tests existants du corpus, ni `bmad-ui`/`bmad-watch`/`bmad-engine` ne sont touchés.

**I/O & Edge-Case Matrix :**

| ID | Scénario | Entrée / État | Sortie attendue | Gestion d'erreur |
|----|----------|---------------|-----------------|------------------|
| E02-REQ-03 | HAPPY_PATH — SKILL.md valide des 31 fixtures lus en direct du disque | frontmatter `name:`/`description:` (scalaire simple ou entre quotes simples avec escape `''`) + corps markdown | `Ok(Skill { name, description })` résolu : quotes retirées, `''`→`'`, scalaires simples tels quels | Aucune erreur attendue sur le corpus 31/31 (prouvé par test) |
| E02-REQ-03 | HAPPY_PATH — INV-3 sur disque réel : `.agents/skills` de CE projet lu en direct | mêmes fichiers réels hors fixtures | même modèle typé, lu sans copie ni store | Échec = finding (le contrat dit lecture directe) |
| E02-REQ-03 | ERROR_CASE — artefact hors contrat v7.2.1 isolé | ouvreuse `---` absente / frontmatter non clôturé / champ manquant ou vide / scalaire replié-multiligne inconnu | `Err(ParseError)` porté par CE fichier seulement ; le Result par artefact est livré ici — la boucle qui continue sur les autres est E02-REQ-04 | Variante typée distincte par cause, avec contexte (ligne/champ) |

**Execution:**

- [x] `bmad-core/src/skill.rs` -- modèle typé `Skill { name: String, description: String }`, enum `ParseError` (Io, OuvreuseAbsente, FrontmatterNonCloture, LigneMalformee{ligne}, ChampVide{champ}, ScalaireHorsContrat{cle}), et parser pur documenté `parse_skill(&str) -> Result<Skill, ParseError>` : sous-ensemble YAML v7.2.1 uniquement (scalaire simple | quote simple avec escape `''`), résolution = valeur déquotée non vide pour name/description -- E02-REQ-03
- [x] `bmad-core/src/skill.rs` -- lecteur disque public `read_skill(path) -> Result<Skill, ParseError>` : `std::fs::read_to_string` puis parse ; erreurs IO wrappées en `ParseError::Io` — lecture directe, aucun store (INV-3) -- E02-REQ-03
- [x] `bmad-core/src/lib.rs` -- doc de module mise à jour (rôle parser livré) + re-export `Skill`, `ParseError`, `parse_skill`, `read_skill` ; toujours zéro dépendance -- E02-REQ-03
- [x] `bmad-core/tests/parse_skill_corpus.rs` -- test d'intégration : les 31 SKILL.md des fixtures parsés EN DIRECT DU DISQUE (read_skill) rendent un modèle typé ; name résolu exactement égal au nom du dossier/liste épinglée, description sans quote brute ni `''` résiduel ; cas unitaires négatifs sur chaînes (chaque variante d'erreur atteinte au moins une fois) -- E02-REQ-03
- [x] `bmad-core/tests/read_real_project.rs` -- preuve INV-3 « et du vrai _bmad/ » : chaque SKILL.md du `.agents/skills/` réel de ce repo parse Ok en lecture directe (parse seul, pas d'effectif épinglé — l'install ne doit pas casser le test) -- E02-REQ-03

**Acceptance Criteria:**

- E02-REQ-03: WHEN le parser lit un SKILL.md valide du disque, THEN `bmad-core` rend un modèle `Skill` typé avec frontmatter résolu, en lecture directe du fichier.
- Garde-fils hors REQ (non contractuel) : les 31 fixtures ET les skills réels de ce repo parsent sans erreur — preuve que l'épinglage v7.2.1 tient ; toute variante d'erreur est typée et porte son contexte (la boucle d'isolation corpus arrive au slice E02-REQ-04).

**Slice 4 — plan & execution (E02-REQ-04, erreur de parse isolée) :**

Traces : **E02-REQ-04** + invariant **INV-3** (lecture directe du disque par le scan ; story 2.1 couvre les REQ 01..06 — ce run ne construit que E02-REQ-04, le catalogue écran est le slice E02-REQ-05/06).

**Boundaries & Constraints (figées à l'approbation) :**

Always : lecture directe du disque via `std::fs` (INV-3 — jamais de store interne) ; `bmad-core` reste sans AUCUNE dépendance, aucun type egui/rendu ; scan AU PREMIER NIVEAU uniquement (piège README fixture : l'asset imbriqué bmad-toolsmith ferait compter 32 au lieu de 31) ; un `Result` typé par artefact — la boucle ne s'arrête JAMAIS sur un `Err`.

Never : ne pas toucher le corpus épinglé 31, ni les tests existants (`corpus_fixtures.rs`, `parse_skill_corpus.rs`, `read_real_project.rs`) ; pas de scan récursif ; pas de logique d'affichage du catalogue (contrat E02-REQ-05/06, slice suivant) ; sémantique du parser v7.2.1 figée (`parse_skill`/`read_skill` inchangés).

**I/O & Edge-Case Matrix :**

| ID | Scénario | Entrée / État | Sortie attendue | Gestion d'erreur |
|----|----------|---------------|-----------------|------------------|
| E02-REQ-04 | HAPPY_PATH — scan du projet fixture mixte (1 artefact malformé parmi 3 skills) | dossier `.agents/skills/` fixture : alpha Ok, beta-malformé Err, gamma Ok (ordre alphabétique : le mauvais est ENTRE deux bons) | `Vec<EntryScan>` de 3 entrées triées par nom ; beta = `Err` typée, alpha et gamma = `Ok(Skill)` résolus | la boucle continue jusqu'au bout — l'entrée suivant l'Err existe et parse (preuve « sans s'arrêter ») |
| E02-REQ-04 | ERROR_CASE — isolation par artefact | SKILL.md avec scalaire replié `>-` en description | `Err(ParseError::ScalaireHorsContrat{cle:"description"})` porté par CE fichier seulement | les autres artefacts restent Ok ; l'erreur porte son contexte (clé) |
| E02-REQ-04 | GUARD — scan du corpus épinglé 31 au premier niveau | `.agents/skills/` des fixtures bmad-project (asset imbriqué présent en profondeur) | exactement 31 entrées, toutes Ok, aucun panic | décompte premier niveau prouvé par le code (pas 32) |
| E02-REQ-04 | ERROR_CASE — dossier de scan illisible | chemin absent ou non-dossier | `Err(ParseError::Io{path})` au niveau du retour racine, aucune entrée, aucun panic | seule cause d'échec global ; les erreurs par artefact restent dans les entrées |

**Execution:**

- [x] `bmad-core/src/skill.rs` -- API de scan catalogue : `pub struct EntryScan { path: PathBuf, result: Result<Skill, ParseError> }` et `pub fn scan_skills_dir(dir) -> Result<Vec<EntryScan>, ParseError>` : lit `.agents/skills/`-like au premier niveau (`read_dir`, tri par nom de dossier pour l'ordre déterministe), une entrée par skill (dossier contenant un `SKILL.md`) ; dossiers sans SKILL.md et fichiers ignorés (même convention que le test disque réel REQ-03) ; chaque artefact parse via `read_skill` et son `Result` vit dans SON entrée — la boucle ne s'interrompt jamais sur Err ; le `Result` racine porte uniquement l'échec IO du dossier lui-même -- E02-REQ-04
- [x] `bmad-core/src/lib.rs` -- re-export `EntryScan`, `scan_skills_dir` + ligne de doc module (rôle scan livré) ; zéro dépendance préservée -- E02-REQ-04
- [x] `bmad-core/tests/fixtures/bmad-projet-corrompu/.agents/skills/{skill-alpha,skill-beta-malforme,skill-gamma}/SKILL.md` + README -- données synthétiques dédiées au cas négatif d'isolation (deux SKILL.md valides minimaux v7.2.1 ; beta : scalaire replié `>-` en description) ; README explique la provenance dédiée et qu'il NE SONT PAS le corpus épinglé 31 -- E02-REQ-04
- [x] `bmad-core/tests/scan_isolation.rs` -- tests d'intégration std-only : (1) scan du projet-corrompu → 3 entrées triées, beta seule Err(`ScalaireHorsContrat{description}`), gamma Ok malgré l'Err précédent ; (2) scan du corpus épinglé 31 → exactement 31 entrées toutes Ok ; (3) dossier absent → `Err(Io)` sans panic -- E02-REQ-04

**Acceptance Criteria:**

- E02-REQ-04: IF un artefact du corpus est malformé, THEN le parser retourne une erreur `Result` pour cet artefact seul et continue les autres sans s'arrêter.
- Garde-fils hors REQ (non contractuel) : `cargo test --workspace` vert (non-régression des tests REQ-02/03 inchangés), `cargo clippy -p bmad-core --all-targets` zéro warning, lock racine inchangé (aucune nouvelle dépendance).

**Slice 5 — plan & execution (E02-REQ-05, catalogue écran depuis le vrai disque) :**

Traces : **E02-REQ-05** + invariant **INV-3** (story 2.1 couvre les REQ 01..06 ; ce run ne construit que E02-REQ-05 — la preuve contractuelle E02-REQ-06 reste le slice suivant de cette story, même si la passe visuelle de ce run produira une première evidence de style).

**Boundaries & Constraints (figées à l'approbation) :**

Always : scan `.agents/skills/` via `bmad-core::scan_skills_dir` au démarrage — lecture directe du disque, INV-3 ; décompte premier niveau hérité tel quel (piège asset imbriqué clos en REQ-04) ; noms résolus affichés dans la liste native egui avec les tokens UNIQUES du shell (`--bg/--line/--text/...`) ; idiomes validés au gate P1 réutilisés tels quels — scrollbar overlay 8 px, tooltip ~150 ms, état pressé .98/60 ms, chip face-pop.

Never : pas de fraîcheur live (watcher notify + recompute vN = non-goal epic, Decision 2026-12-16 → initiative native-views) ; pas de barre de statut ni welcome surface (frontière P2 du story) ; ne PAS toucher la sémantique parser/scan `bmad-core` (REQ-03/04 figées), les tests existants, ni le corpus épinglé 31 ; zéro dépendance préservée dans `bmad-core/Cargo.toml` — la nouvelle liaison est bmad-ui → bmad-core, jamais l'inverse ; aucune crate externe ajoutée.

**I/O & Edge-Case Matrix :**

| ID | Scénario | Entrée / État | Sortie attendue | Gestion d'erreur |
|----|----------|---------------|-----------------|------------------|
| E02-REQ-05 | HAPPY_PATH — app lancée sur la racine du projet BMad courant (build réel, root = repo) | `.agents/skills/` réel scanné au premier niveau via `scan_skills_dir` | une ligne par skill (style de ligne démo réemployé : 36 px, séparateur `--line`) avec le nom résolu exact du dossier/SKILL.md — 31 lignes sur ce repo à date | aucune ; lu en direct, aucun store |
| E02-REQ-05 | HAPPY_PATH — description résolue au survol | ligne skill survolée ≥ TOOLTIP_DELAY_S (150 ms) | tooltip custom validé du shell affichant la `description` résolue du skill (frontmatter résolu visible, done-when epic) | pas de nouveau mécanisme : idiome tooltip réutilisé |
| E02-REQ-05 | ERROR_CASE — artefact malformé dans le projet ouvert | entrée `Err(ParseError)` renvoyée par le scan | ligne d'erreur VISIBLE marquant la cause typée du skill concerné ; les autres lignes s'affichent quand même (isolation REQ-04 observable à l'écran, jamais de sous-comptage silencieux) — arbitrage OQ2 | l'app ne panique pas ; une Err d'entrée reste dans son entrée |
| E02-REQ-05 | ERROR_CASE — racine illisible ou `.agents/skills/` absent | `Err(Io)` au scan root | message visible explicite dans la zone de contenu, fenêtre intacte et fermable | aucune panic ; le chrome reste opérationnel |
| GUARD | non-régression du chrome validé (hors REQ) | titlebar, scrollbar overlay, chip face-pop + panneau, boutons fenêtre | rendu identique au repos P1 — seule la liste passe des lignes démo aux skills réels | capture avant/après à la passe visuelle AGENTS.md |

**Execution:**

- [x] `bmad-ui/Cargo.toml` -- ajouter `[dependencies] bmad-core = { path = "../bmad-core" }` ; le Cargo.lock racine gagne l'entrée de liaison workspace-member (aucune crate externe, `bmad-core/Cargo.toml` inchangé sans dépendance) -- E02-REQ-05
- [x] `bmad-ui/src/main.rs` -- résolution du root « projet ouvert » au démarrage : premier argument CLI optionnel (`std::env::args().nth(1)`), sinon le cwd — arbitrage OQ1 ; appel unique `scan_skills_dir(root/.agents/skills)` dans `main()` avant `run_native`, résultat stocké dans l'état de `BmaStudioApp` (l'erreur IO racine est portée dans l'état, jamais paniquée) -- E02-REQ-05
- [x] `bmad-ui/src/main.rs` -- remplacer la liste démo (`caption « Démo du shell P1 »` + 48 lignes placeholder) par le catalogue réel : une ligne de 36 px avec séparateur `--line` par entrée, nom résolu en TEXT ; survol ≥ 150 ms → tooltip custom affichant la description résolue ; entrée Err dessinée comme ligne d'erreur visible à la cause typée (OQ2) -- E02-REQ-05
- [x] `bmad-ui/src/main.rs` -- conserver intacts : titlebar, scrollbar overlay (`content_h` désormais porté par la vraie liste ; thumb min déjà borné), chip face-pop et panneau, boutons fenêtre ; clamp du scroll sur la nouvelle hauteur de contenu -- E02-REQ-05

**Acceptance Criteria:**

- E02-REQ-05: WHEN l'app démarre sur la racine du projet ouvert, THEN le catalogue natif egui liste les skills réels du disque avec leur nom résolu (INV-3).
- Garde-fils hors REQ (non contractuel) : `cargo test --workspace` vert ; passe visuelle AGENTS.md — build réel lancé sur ce repo, décompte visible à l'écran == `ls .agents/skills | wc -l`, captures au repos dans un dossier evidence de ce slice.

**Slice 6 — plan & execution (E02-REQ-06, rendu au style transplanté — preuve contractuelle) :**

Traces : **E02-REQ-06** + GUARD chrome P1 inchangé (story couvre les REQ 01..06 ; ce run ne construit que la preuve contractuelle E02-REQ-06, dernier slice du plan).

Boundaries & Constraints (figées à l'approbation ; OQ1 tranchée option B — cf. décisions dans le bloc figé) :

Always : source unique de style = les tokens transplantés `DESIGN.md` consommés depuis le bloc const de `bmad-ui/src/main.rs` ; fenêtre frameless (`with_decorations(false)`), zéro WebView/crate web dans l'arbre ni le lock (décision solution design v2.0.0 « rendu natif sans WebView shippée ») ; passe visuelle AGENTS.md obligatoire — builds réels via computer-use-linux, captures au repos et échantillonnage pixel des couleurs contre les hex `DESIGN.md` (`#0F1115`, `#E8EBF0`, `#2A2F3B`, …).

Never : ne PAS toucher `bmad-core` (parser/scan figés REQ-03/04), les tests existants, le corpus épinglé 31 ; ne pas modifier la géométrie ni les valeurs des tokens du chrome validé P1/REQ-05 ; zéro nouvelle dépendance ; aucun chrome OS ou web ajouté.

**I/O & Edge-Case Matrix :**

| ID | Scénario | Entrée / État | Sortie attendue | Gestion d'erreur |
|----|----------|---------------|------------------|-------------------|
| E02-REQ-06 | HAPPY_PATH — rendu du catalogue au style transplanté (build réel sur ce repo) | app lancée sur la racine, fenêtre 1280×800 ouverte | échantillonnage PIL des captures == hex DESIGN.md transposés (fond `#0F1115`, texte `#E8EBF0`, séparateurs/ligne `#2A2F3B`) ±AA ; chrome P1 visible et conforme | aucune — preuve par capture + pixels |
| E02-REQ-06 | GUARD — aucun chrome web/OS | fenêtre frameless, dépendances cargo auditées (grep `webview`/`tauri` dans lock et manifests) | zéro crate web ; cadre dessiné par l'app uniquement (`with_decorations(false)` conservé) | finding si détection |
| E02-REQ-06 | GUARD — non-régression du rendu validé (hors REQ, sous option B) | diff pixels capture avant/après le changement | rendu écran inchangé (tout est peint à la main depuis les tokens ; `set_visuals` ne doit rien changer visuellement) — toute différence = finding | stop & triage |
| E02-REQ-06 | GARDE-FOUILS hors REQ (non contractuel) | `cargo test --workspace`, `cargo build` racine, lock | SUCCESS ; lock inchangé (aucune nouvelle crate) | échec = blocant |

**Execution (conditionné à OQ1 — tranchée avant d'exécuter) :**

Sous **option A (preuve seule)** : aucune ligne de code — inspection du code (source unique de style : bloc const tokens ; grep des widgets egui au rendu par défaut) + passe visuelle builds réels et vérification pixels.

- [x] Inspection `bmad-ui/src/main.rs` -- constater et consigner : tokens consumed depuis le bloc const unique (l. 14–30, mappés 1/1 aux hex DESIGN.md), zéro widget egui rendu au style par défaut (`ui.label` du titlebar porte sa couleur explicite via RichText) — trace écrite de la preuve « style unique nourri des tokens » -- E02-REQ-06
- [x] Passe visuelle AGENTS.md -- builds réels lancés et capturés via computer-use-linux dans `_bmad-output/program-bmastudio-cockpit/evidence-e02-req06-style-transplante/` ; échantillonnage PIL des pixels contre les hex DESIGN.md ; audit frameless + absence crate web consigné -- E02-REQ-06

Sous **option B (preuve + Visuals centralisé)** : l'inspection et la passe visuelle ci-dessus, PLUS :

- [x] `bmad-ui/src/main.rs` -- une fonction unique `transplanted_visuals()` construisant un `egui::Visuals` nourri EXCLUSIVEMENT du bloc const tokens existants (mappage livré : window_fill/extreme_bg = BG_DARK, panel_fill = PANEL, override_text_color = TEXT, hyperlink/selection = ACCENT/-accent-soft, warning = RISK ; FAINT et les états widgets non mappés — arbitrages consignés en notes d'implémentation, revue slice 6 F1/F2), appliquée UNE fois dans la closure `run_native` avant création de l'app — le « style/Visuals eframe unique » devient littéral et aucun widget egui futur ne peut fuiter en gris par défaut -- E02-REQ-06
- [x] Preuve pixel avant/après du rendu écran inchangé (capture repos vs capture après patch) dans le dossier evidence du slice -- GUARD

**Acceptance Criteria:**

- E02-REQ-06: WHEN le catalogue s'affiche, THEN il utilise le style/Visuals eframe unique nourri des tokens `DESIGN.md`, sans aucun chrome web.
- Garde-fils hors REQ (non contractuel) : `cargo test --workspace` SUCCESS ; lock racine inchangé ; captures au repos dans un dossier evidence de ce slice ; chrome P1 inchangé à la passe visuelle.

## Code Map

- `bmad-core/src/lib.rs` -- coquille actuelle : doc de module + rien d'autre, zéro dépendance ; seul point de re-export public du crate.
- `bmad-core/Cargo.toml` -- `[dependencies]` vide à préserver (règle dure) ; aucun changement attendu dans ce slice.
- `bmad-core/tests/corpus_fixtures.rs` + fixture README -- corpus épinglé 31 sous `tests/fixtures/bmad-project/.agents/skills/` (slice E02-REQ-02) : c'est le disque que les tests de parsing pointent ; NE PAS modifier (l'intégrité est un contrat séparé).
- Format de référence vérifié dans le corpus réel : frontmatter exactement `name:` + `description:` sur 31/31 ; description presque partout en quote simple YAML (`'...'`), 5 fichiers avec escape `''`→`'` (ex. bmad-agent-dev: « says ''how should I build this''' »), 5 scalaires simples non quotés ; aucun scalaire replié/multiligne dans v7.2.1.
- Version à épingler : module method **7.2.1** d'après `.agents/skills/bmod-method/bmod.toml` (`version = "7.2.1"`) — notée via `tickets.py note` à la livraison (assumption du story).
- Piège hérité du slice précédent : SKILL.md imbriqué sous bmad-toolsmith (asset) — les tests de ce slice ne scannent PAS en récursif, ils lisent des chemins directs (fixtures listés / premier niveau pour le repo réel).

**Code Map Slice 4 (E02-REQ-04) :**

- `bmad-core/src/skill.rs` -- surface publique existante réutilisée telle quelle : `read_skill(path)` (IO wrappé en `ParseError::Io{path,source}` puis `parse_skill`) et l'enum `ParseError` à 6 variantes ; NE PAS modifier la sémantique du parser — le slice ajoute un module de scan à côté.
- `bmad-core/src/lib.rs` -- point de re-export public unique (`pub use skill::{...}`) ; doc de module déjà structurée par livraison (ajouter la ligne slice 4).
- Convention « premier niveau » établie dans `tests/read_real_project.rs` : scanner = lister les dossiers d'entrée, ignorer fichiers et dossiers sans `SKILL.md`. Le scan produit la MÊME convention en library (pas seulement en test) pour que REQ-05 hérite du décompte juste.
- Corpus épinglé : `tests/fixtures/bmad-project/.agents/skills/` reste INTOUCHÉ (test d'effectif exactement-31). Le cas malformé vit dans un NOUVEAU dossier fixture sibling `tests/fixtures/bmad-projet-corrompu/` — aucun impact sur l'ancre REQ-02.
- Cause d'erreur déterministe pour beta : scalaire replié `>-` → `ScalaireHorsContrat{cle}` (variante déjà prouvée unitairement en REQ-03 ; pas de nouvelle variante à inventer).
- `bmad-core/Cargo.toml` -- `[dependencies]` vide à préserver (règle dure) ; aucun changement attendu.

**Code Map Slice 5 (E02-REQ-05) :**

- `bmad-ui/src/main.rs` (1022 lignes, fichier unique) — la liste démo vit dans `draw_demo_surface` (~l. 173–455) : caption + `ROWS = 48`, lignes 36·p en TEXT 13.5 avec séparateurs LINE — c'est exactement le style de ligne à réemployer pour les skills ; le tooltip custom (`TipState`/`hovered_now`/rects déclencheur moins la fente SB_SLOT) et le chip face-pop alloué APRÈS les lignes sont indépendants du contenu listé. `BmaStudioApp { scroll_offset, tip, facepop }` — c'est ici que vit l'état de scan ajouté.
- Surface publique `bmad-core` consommée telle quelle (REQ-03/04) : `scan_skills_dir(dir) -> Result<Vec<EntryScan>, ParseError>` (tri par nom, premier niveau, un `Result` par artefact), `EntryScan { path, result }`, `Skill { name, description }` résolus — re-exportés dans `bmad-core/src/lib.rs`. À consommer SANS modification.
- Aucun argument n'est lu aujourd'hui : `main()` construit directement `ViewportBuilder` + closure `eframe::run_native(...)` → le scan peut avoir lieu dans `main()`, moved dans la struct de l'app capturée par la closure. Lecture des arguments = `std::env` pur, zéro crate.
- Effectif démo attendu (constat du jour, PAS à épingler en dur) : 31 skills dans `.agents/skills/` de ce repo — même effectif que le corpus fixtures ; la passe visuelle compare l'écran au `ls` réel, pas à un nombre figé.
- Scrollbar overlay pilotée par `content_h = caption + ROWS·row_h` (~l. 291) : remplacer ce calcul par la hauteur de la vraie liste sans toucher la logique du thumb (`SB_THUMB_MIN_LEN` garantit déjà la saisissabilité même si la liste est courte — à 31 lignes × 36 px le contenu dépasse encore la vue ~730 px).
- Tokens hérités du shell existant (rien à définir) : `BG_DARK/SOFT/LINE/P2/TEXT/FAINT/ACCENT/PANEL` ; une couleur dédiée ligne d'erreur n'existe pas dans les tokens DESIGN.md transposés — la ligne Err doit se composer avec les tokens existants (arbitrage OQ2).

**Code Map Slice 6 (E02-REQ-06) :**

- `bmad-ui/src/main.rs` l. 14–30 — bloc const des tokens transplantés, mappé 1/1 aux hex `DESIGN.md` vérifié contre le doc : BG_DARK `#0F1115`=bg-dark, SOFT `#14171D`=bg-soft-dark, LINE `#2A2F3B`=line-dark, P2 `#20242E`=panel-2-dark, TEXT `#E8EBF0`=text-dark, FAINT `#5F6878`=faint-dark, ACCENT `#5AA2FF`=accent, PANEL `#1A1E26`=panel-dark, RISK `#E5C07B`=yellow-risk. C'est la SEULE source de couleur du rendu — c'est ce que « style transplanté » veut dire dans le code.
- Deux couleurs hors DESIGN.md assumées et documentées au slice 1 : CLOSE_HOVER_BG/TEXT (hover `.wbtn.close:hover` du comp) — pas un finding, provenance comp consignée en commentaire.
- Constat grep (2026-12-19) : AUCUN widget egui rendu au style par défaut aujourd'hui — `CentralPanel` avec Frame custom, tout le reste peint à la main ; seul `ui.label` du titlebar porte RichText `.color(TEXT)` explicite. Le gris egui par défaut ne peut donc pas fuiter SUR L'ÉCRAN actuel (constat = preuve option A) ; l'option B verrouille ce constat pour les widgets futurs.
- Closure `run_native` (`main.rs:120`) : point d'application unique du Visuals sous option B (`cc.egui_ctx.set_visuals(...)` avant `Box::new(BmaStudioApp::new(catalog))`).
- Audit « pas de chrome web » : aucun `webview`/`tauri` dans les manifests ni le lock racine (renderer = wgpu natif) ; fenêtre frameless via `with_decorations(false)` — re-vérifier à la passe visuelle, ne pas s'en tenir au grep.
- Baseline du run : `79db2ad` (HEAD slice 5, déjà revu quick-slice5) — l'arbre est propre ; sous option A le diff de revue sera vide côté code (preuve = evidence + notes).
- Dossier evidence modèle à suivre : `_bmad-output/program-bmastudio-cockpit/evidence-e02-req05-disque-ecran/` (captures numérotées, nommage français).

## Implementation Notes

Oneshot : plan court par design du run ; les décisions d'implémentation viendront s'y greffer en append-only ci-dessous. Point d'attention relevé à la planification : le dépôt est sale hors périmètre (suppressions/docs `_bmad-output/prototypes/*`) — même situation que l'épic idiomes, consignée là-bas ; commits de ce run bornés aux chemins listés ci-dessus.

- Implémentation E02-REQ-01 (2026-12-17) :
  - Portage : `git mv bma-studio → bmad-ui`, package renommé, `src/main.rs` déplacé SANS modification (rename git à similarité 100 %, zéro hunk de contenu). Les dépendances eframe/egui et les features plateforme (`wgpu`,`x11`,`wayland`) inchangées ; `[profile.release] lto` remonté au manifeste racine (dans un workspace, seuls les profils racines s'appliquent — le bloc du crate serait silencieusement ignoré).
  - Lock : lock autonome de `bma-studio/` supprimé, lock racine régénéré par la compilation (`Cargo.lock` versionné comme avant). Dérive observée et actée (finding F3) : `toml_edit 0.25.21 → 0.25.22+spec-1.1.0` — résolution fraîche d'un patch de chaîne de build transitive, hors périmètre fonctionnel du slice ; aucun impact runtime direct.
  - Coquilles : `bmad-core`, `bmad-watch`, `bmad-engine` sans AUCUNE dépendance (règle dure solution design pour bmad-core respectée par construction), doc de module annonçant rôle et horizon d'arrivée (parser slice suivant ; watch initiative native-views Decision 2026-12-16 ; engine P3/P4).
  - `bma-studio/.gitignore` (`/target`) porté avec le move, conservé : protège d'un `cargo build` accidentel DANS le crate (lock/target dupliqués) pendant que le workspace construit à la racine.

- Vérification plan exécutée (2026-12-17) :
  - Pré-revue : `cargo build --manifest-path Cargo.toml` SUCCESS, zéro erreur, zéro warning ; `cargo test --workspace` ok sur les sept cibles de test. Lock racine régénéré sans réseau bloquant (cache registre).
  - Passe visuelle AGENTS.md (règle « revue visuelle obligatoire ») : build réel lancé (`target/debug/bmad-ui`, pid 1334824, GNOME/Wayland), fenêtre « BMAStudio » 1280×800 ouverte et rendue ; capture au repos `_bmad-output/program-bmastudio-cockpit/evidence-e02-req01-workspace/00-repose-apres-portage.png` — comparaison PIL contre la baseline du slice REQ-07 (`evidence-slice-req07/03-repose-final-build-pointeur-hors.png`) : **bbox de différence None, md5 identique `28fdb13ea69be403e6a17073b9b9a59e`** — portage au rendu zéro régression. Gestes idiomatiques non rejoués (chip/Échap/drag) : le code rendu est bit-pour-bit inchangé, l'équivalence pixel couvre l'ensemble du contrat de rendu ; instance de vérification fermée après capture.
  - Post-triage (newline F5) : newline final ajouté aux 8 fichiers neufs ; `cargo test --workspace` re-joué SUCCESS, zéro warning — aucun effet sémantique attendu ni observé (changements purement terminaux).

- Slice 2 (E02-REQ-02), 2026-12-17 :
  - Route oneshot auto : données dominantes (copie `cp -a` vérifiée identique via `diff -rq`, 5,2 Mo / 571 fichiers) + un seul fichier de test uniforme (~135 lignes std-only), pas de conception à arbitrer.
  - Arborescence-miroir retenue : les fixtures vivent sous `bmad-core/tests/fixtures/bmad-project/.agents/skills/` (miroir d'un « projet ouvert » BMad) pour que les slices REQ-03..05 pointent la même racine sans réaménagement ; provenance + effectif épinglé consignés dans le README du dossier fixture.
  - Piège corpus documenté au bon endroit : un second `SKILL.md` imbriqué existe (asset modèle de bmad-toolsmith) — tout scan catalogue doit compter au premier niveau, sinon vrai disque ET fixtures comptent 32. Consigné README + cette note pour le slice E02-REQ-05.
  - Test d'intégrité std-only assumé : aucun parsing YAML ici (contrat du slice REQ-03) — vérification structurelle (ouvreuse `---`, clôture, champs `name:`/`description:` non vides) + liste épinglée des 31 noms comme ancre contre la dérive BMad (risque « dérive du format » du solution design).
  - Vérification plan exécutée : `cargo test -p bmad-core` SUCCESS (2 tests), `cargo test --workspace` SUCCESS ; revue quick sans finding (triage ci-dessous) ; diff de revue au repos `/tmp/bmad-e02req02-review.diff` (corpus en manifeste + preuve d'intégrité plutôt qu'en diff inline — 5 Mo hors contexte).

- Slice 3 (E02-REQ-03), 2026-12-17 :
  - **Version épinglée à la livraison (assumption du story) : BMad Method v7.2.1** — relue dans `.agents/skills/bmod-method/bmod.toml` (`version = "7.2.1"`). La consignation demandée via `tickets.py note` a été tentée et **refusée par l'outil** (ticket avec plan/statut : « its build has already read the ticket ») — la note est donc portée ici, dans le log append-only du story.
  - Arbre livré sous le Code Map : `bmad-core/src/skill.rs` (modèle `Skill`, enum `ParseError` à 6 variantes exactement comme figé au plan, parser pur + lecteur disque), re-export dans `lib.rs`, deux fichiers de test d'intégration (`parse_skill_corpus.rs` 8 tests, `read_real_project.rs` 1 test). `bmad-core/Cargo.toml` non touché (dépendances toujours vides — vérifié : lock racine inchangé, zéro nouvelle entrée).
  - Décisions de résolution documentées dans la doc du module : champ requis **absent OU résolu vide → même variante** `ChampVide` (le contrat v7.2.1 ne les distingue pas) ; valeurs hors sous-ensemble (`>`/`|`, `&`/`*`, `{`/`[`) → `ScalaireHorsContrat{cle}` ; quote simple : fermante = dernier caractère, `''` → `'` en résolution ; CRLF toléré, lignes blanches du bloc frontmatter tolérées. `ParseError::Io` porte `{ path, source }` (le plan listait la variante sans champs — le chemin ajouté sert au contexte exigé par la matrice d'erreurs).
  - Sémantique « première cause gagne » assumée et testée : dans un frontmatter non clôturé dont une ligne interne est hors `cle: valeur`, `LigneMalformee` est rendu avant `FrontmatterNonCloture` (le contrat exige une erreur typée par artefact, pas de priorité entre causes).
  - Scans confirmés au survol du corpus : 26/31 descriptions en quote simple avec escapes `''` (dont bmad-agent-dev), 5 scalaires simples non quotés (`bmad-brainstorming`, `bmad-forge-idea`, les 3 `bmod-*`), names tous non quotés — conforme au Code Map, aucun scalaire replié.

- Vérification plan exécutée (2026-12-17) :
  - `cargo test -p bmad-core` SUCCESS : corpus fixtures 31/31 parsés en direct du disque (`read_skill`), skills réels du repo tous Ok, les 6 variantes d'erreur atteintes au moins une fois ; `corpus_fixtures.rs` inchangé et toujours vert (2 tests).
  - `cargo test --workspace` SUCCESS — zéro échec, aucune cible workspace touchée par ce slice.
  - `cargo build --manifest-path Cargo.toml` SUCCESS à la racine. `cargo clippy -p bmad-core --all-targets` : 0 warning après correction d'un `needless_borrow` (le `cargo build` seul ne le signalait pas ; consigné ici car les warnings sont « tolérés mais à signaler »).
  - Passe visuelle AGENTS.md : **non applicable** — aucun code de rendu touché par ce slice (crate lib pure std + tests) ; dit explicitement, la règle impose de le dire plutôt que de l'omettre en silence.

- Slice 4 (E02-REQ-04), 2026-12-17 : `baseline_revision` repositionnée sur 41be025 (HEAD au lancement du nouveau périmètre) — les slices 1–3 ont chacun déjà eu leur revue depuis leur propre baseline ; la diff de ce run ne porte donc que le travail E02-REQ-04.

- Implémentation slice 4 (E02-REQ-04), 2026-12-17 :
  - Arbre livré : `EntryScan` + `scan_skills_dir` ajoutés dans `bmad-core/src/skill.rs` (sémantique du parser inchangée — le bloc existant est intact, re-testé ci-dessous), re-export + doc de module dans `lib.rs`, fixture dédiée `tests/fixtures/bmad-projet-corrompu/` (3 SKILL.md synthétiques + README de provenance), `tests/scan_isolation.rs` (3 tests).
  - Décision d'API : le `Result` racine ne porte que les échecs IO du parcours/listage du répertoire ; toute erreur d'artefact vit dans SON entrée — la boucle ne s'interrompt jamais sur un Err de parse. Ordre déterministe par tri des noms de dossier (OsString, aucune perte non-UTF-8).
  - Convention premier niveau portée en LIBRARY (pas seulement test) : dossiers sans SKILL.md et fichiers ignorés — REQ-05 hérite du décompte juste (piège asset imbriqué bmad-toolsmith clos par le garde-test « exactement 31 »).

- Vérification plan exécutée (2026-12-17) :
  - `cargo test --workspace` SUCCESS : `scan_isolation.rs` 3/3 vert (isolation beta entre deux bons, corpus épinglé exactement 31 entrées Ok au premier niveau, dossier absent et non-répertoire en `Err(Io)` sans panic) ; non-régression REQ-02/03 intacte (`corpus_fixtures.rs` 2 tests, `parse_skill_corpus.rs` 8 tests, `read_real_project.rs` 1 test).
  - `cargo clippy -p bmad-core --all-targets` : 0 warning. Lock racine inchangé (aucune entrée nouvelle — `bmad-core/Cargo.toml` non touché, `[dependencies]` toujours vide).
  - Post-patch revue F1 (2026-12-17) : échecs de métadonnées d'entrées (`file_type`, stat du SKILL.md hors NotFound) désormais remontés en `Err(Io)` racine au lieu d'être avalés ; re-test complet SUCCESS après patch, clippy 0 warning.
  - Passe visuelle AGENTS.md : **non applicable** — aucun code de rendu touché par ce slice (crate lib pure std + fixtures + tests) ; dit explicitement, la règle impose de le dire plutôt que de l'omettre en silence.

- Slice 5 (E02-REQ-05), 2026-12-19 :
  - Arbre livré : liaison `bmad-ui → bmad-core` dans `bmad-ui/Cargo.toml` (lock racine : seule évolution = l'arête `"bmad-core"` ajoutée à `bmad-ui`, zéro crate externe) ; `main()` scanne une fois au démarrage et porte le résultat dans un nouvel état `Catalog { Entries | RootErr }` sur `BmaStudioApp` (plus de `Default` — constructeur explicite recevant le scan déplacé par la closure `run_native`) ; liste démo remplacée par le catalogue réel dans `draw_catalog_surface` (ex-`draw_demo_surface`).
  - OQ2 porté à l'écran : ligne d'erreur = nom du dossier en TEXT + cause typée (`ParseError: Display`, français, troncature à 140 caractères SEPAREUR INCLUS — la cause affichée max ~137 + « … » ; le budget inclut le séparateur « — », revue slice 5 F5) en token `--yellow-risk` (`const RISK`) — aucun token erreur dédié n'existant dans DESIGN.md transposés (décision Gilles « composition avec les tokens existants ») ; le rouge reste au destructif et l'ambre au statut data. Les lignes Err n'ont pas de déclencheur tooltip : la cause est déjà affichée dans la ligne.
  - Tooltip = description résolue (`Skill.description`), troncature à 170 caractères (« … ») — le popup custom ne retourne pas à la ligne ; idiome E01-REQ-05 réutilisé tel quel (fonction `draw_demo_tooltip` renommée `draw_tooltip_custom`, corps inchangé).
  - RootErr : message « Catalogue indisponible — {cause} » dans la zone de contenu, zéro ligne, chrome et chip opérationnels ; scroll clampé sur `content_h = n_rows·row_h` (décompte vient du disque, jamais épinglé) ; caption « Démo du shell P1 » supprimée avec les 48 lignes placeholder.
  - Identifiants internes de widgets conformes au code livré (revue slice 5 F1) : seul l'id de ligne a été renommé (`demo_row` → `skill_row`) ; `demo_surface` et `demo_scrollbar_thumb` sont CONSERVÉS tels quels — clés runtime sans effet visuel, chrome inchangé.

- Vérification plan exécutée (2026-12-19) :
  - `cargo build --manifest-path Cargo.toml` SUCCESS à la racine ; `cargo test --workspace` SUCCESS — non-régression REQ-02/03/04 intacte (`corpus_fixtures.rs` 2, `parse_skill_corpus.rs` 8, `scan_isolation.rs` 3, `read_real_project.rs` 1) ; lock racine : seule l'arête bmad-ui→bmad-core.
  - `cargo clippy -p bmad-ui --all-targets` : 6 warnings RESTANTS, tous préexistants à la baseline vérifiés au même comptage sur HEAD (needless_borrow face-pop ×5 + deref immédiat titlebar) — hors périmètre du slice, non touchés ; le seul warning introduit par ce run (needle-range sur `&entries[i]`) corrigé par itération `.iter().enumerate()`.
  - Passe visuelle AGENTS.md (s'applique à ce slice, premier avec code de rendu) : builds réels lancés et capturés via computer-use-linux dans `_bmad-output/program-bmastudio-cockpit/evidence-e02-req05-disque-ecran/` — `01-repose-catalogue-reel.png` (repo ouvert sur cwd : lignes 36 px de noms résolus, chrome P1 inchangé, puce + thumb présents vérifiés au pixel) ; `02-fond-liste.png` / `03-tooltip-description-resolue.png` (scroll molette jusqu'au bas puis survol immobile ≥ 150 ms : popup custom affichant la description résolue) ; `04-projet-corrompu-isolation.png` (argument CLI sur `bmad-core/tests/fixtures/bmad-projet-corrompu` : alpha Ok, beta en ligne d'erreur cause typée ambre — pixels #E5C07B confirmés ±AA — gamma Ok malgré l'Err précédent : isolation REQ-04 observable à l'écran, OQ2-b prouvé) ; `05-racine-sans-skills.png` (`/tmp` en argument : « Catalogue indisponible — lecture impossible de /tmp/.agents/skills : … » visible, fenêtre intacte).
  - Décompte écran == disque : les 31 dossiers de `.agents/skills/` portent chacun un SKILL.md (bouche shell) et le scan premier niveau ne retient que ceux-là → `entries.len()` = 31 affiché une ligne par entrée ; première ligne du repo = `bmad`, dernière = `bmod-toolsmith` (ordre trié).
  - Limite d'outillage consignée : les clics press/release injectés via le portail n'ont pas atteint l'app sur cette session (diagnostic : minimize non plus, alors que hover et scroll passent) — la fermeture par bouton fenêtre n'a donc pas été rejouée au geste ; le chrome est inchangé par ce slice (code titlebar/boutons intact dans le diff) et sa validité remonte au gate sensoriel P1. Dit explicitement conformément à la règle AGENTS.md.

## Plan Change Log

Append-only; vide jusqu'au premier loopback de review.

- 2026-12-19 — reprise du plan pour le slice E02-REQ-05 : `baseline_revision` repositionnée sur 6c65c9d (HEAD au lancement du nouveau périmètre, même convention que la slice 4) ; OQ1/OQ2 tranchées par Gilles repris dans le bloc figé en tant que décisions, section Open Questions supprimée. Code Map slice 5 revérifié contre l'arbre : exports `scan_skills_dir`/`EntryScan`/`Skill` présents (`bmad-core/src/lib.rs:19`), liste démo dans `draw_demo_surface` (ROWS=48, `content_h = caption + ROWS·row_h`), aucun argument CLI lu aujourd'hui ; effectif réel du repo constaté à 31 skills.
- 2026-12-19 — reprise du plan pour le slice E02-REQ-06 : `baseline_revision` repositionnée sur 79db2ad (HEAD au lancement du nouveau périmètre, même convention que les slices 4 et 5) ; status repassé en draft tant qu'OQ1 n'est pas tranchée. Constats d'investigation consignés dans le Code Map slice 6 (tokens mappés 1/1 aux hex DESIGN.md ; zéro widget egui au style par défaut aujourd'hui).

- Slice 6 (E02-REQ-06), 2026-12-19 : OQ1 tranchée Gilles → option B.
  - Arbre livré : `transplanted_visuals()` ajoutée dans `bmad-ui/src/main.rs` (+38 lignes, un seul fichier) et posée UNE fois via `cc.egui_ctx.set_visuals(...)` en tête de la closure `run_native`. Mapping champ par champ documenté en place ; zéro nouvelle dépendance (lock inchangé — vérifié `git diff Cargo.lock` vide).
  - **Écart mineur Assumé vs lettre du plan** : le texte d'execution listait « panel_fill = SOFT » ; livré `panel_fill = PANEL` — la règle DESIGN.md « panels always sit one step lighter » et le token littéralement nommé `panel-dark` (#1A1E26) commandent ce mappage ; SOFT est le fond titlebar dessiné par l'app, pas un panneau egui. Le bloc figé n'impose aucun mapping champ-par-champ (seulement « exclusivement les tokens »), donc pas de renégociation.
  - **États `widgets` laissés au défaut, délibérément** : aucun widget egui rendu au style par défaut aujourd'hui ; mapper noninteractive/inactive/hovered/active sans consommateur serait spéculatif — consigné dans la doc de la fonction, à faire au premier slice native-views qui introduira un widget. Le verrou couvre déjà texte (override_text_color), liens, fenêtre, panneaux, warnings et sélection.
  - Preuves pixels : md5 avant-patch == après-patch (`8abbb31a…`) ET **== la capture evidence REQ-05 validée visuellement** (`evidence-e02-req05-disque-ecran/01-repose-catalogue-reel.png`, même md5) — non-régression au plus haut niveau (identité binaire). Échantillonnage : bg `#0F1115` 928 670 px, soft `#14171D` 48 083 px, line `#2A2F3B` 29 913 px, panel `#1A1E26` 3 301 px — tous exactement les hex DESIGN.md ; texte/glyphes en AA (cluster le plus clair `(213,216,221)` dans un crop de ligne, atténuation normale de gamma sur tracés fins — identité avec la capture REQ-05 validée à l'œil par Gilles).
  - Audit « pas de chrome web » : `grep -i "webview|tauri|wry|servo"` vide sur `Cargo.toml`, manifests de crates et `Cargo.lock` ; fenêtre frameless (`with_decorations(false)`) visible sur captures.

- Vérification plan exécutée (2026-12-19) :
  - `cargo build --manifest-path Cargo.toml` SUCCESS à la racine ; `cargo test --workspace` SUCCESS — non-régression REQ-02/03/04/05 intacte (corpus 2, parse_skill 8, scan_isolation 3, read_real_project 1).
  - `cargo clippy -p bmad-ui --all-targets` : 6 warnings RESTANTS = exactement les 6 préexistants de la baseline REQ-05 (needless_borrow face-pop ×5 + deref immédiat titlebar) — zéro warning introduit par ce run.
  - Passe visuelle AGENTS.md (obligatoire, code rendu touché) : builds réels lancés depuis le workspace racine et capturés via computer-use-linux dans `evidence-e02-req06-style-transplante/` — `00-repose-avant-patch.png` (baseline 79db2ad) puis `01-repose-apres-patch.png` ; diff PIL : bbox None, md5 identiques avant/après ET égaux à la capture REQ-05 validée. Gestes non rejoués (chip/tooltip/drag) : le code rendu est inchangé par construction (seul `set_visuals` ajouté, preuve pixel d'identité) — équivalence binaire couvre l'ensemble du contrat de rendu ; dit explicitement conformément à la règle.
  - Post-triage revue slice 6 (2026-12-19), après les findings F1–F4 :
    - F2 patché en code : docstring de `transplanted_visuals()` reformulée — le verrou est décrit exactement pour sa couverture réelle (texte par défaut, liens, sélection, warnings, fonds fenêtre/panneau/en retrait) et renonce à la promesse « jamais du gris d'epaint » pour les champs non posés ; sémantique TEXT précèdent-explicite documentée (vérifiée relectrice contre widget_text.rs egui 0.31.1). Rebuild + `cargo test --workspace` re-joués SUCCESS après patch.
    - F1/F4 patchés aux texte/notes : item d'execution option B réaligné sur le mappage livré (plus de mention fantôme « faint_bg_fill ») ; en-tête Slice 6 sans renvoi mort vers une section Open Questions supprimée ; commentaire inline dans la fonction consignant le non-mappage FAINT et son arbitrage.
    - F3 complété en evidence : captures après-patch des DEUX états de preuve REQ-05 ajoutées — `02-projet-corrompu-isolation-apres-patch.png` (alpha Ok, beta en ligne d'erreur cause typée ambre visible à l'écran, gamma Ok malgré l'Err précédent) et `03-racine-sans-skills-apres-patch.png` (**md5 identique au bit près** à la capture REQ-05 validée, `4a8294d6…`). La comparaison corrompu vs référence du 17 diverge uniquement dans une zone de tooltip : le pointeur de la session était posé sur la ligne alpha au moment de la capture → popup custom « Skill sain de fixture d'isolation — quote simple avec escape '.' » (description résolue, idiom E01-REQ-05 intact post-patch) ; la ligne ambre beta est présente dans les DEUX captures. Aucune régression de style sur ces états.
    - Matrix audit : les lignes HAPPY_PATH/GUARD du slice 6 sont des contrats d'écran — couvertes par captures + audits PIL/md5 (sorties consignées ci-dessus et en triage) ; la ligne GARDE-FOUILS est couverte par `cargo test --workspace` / build / lock, tous rejoués verts. Aucune régression Rust unitaire n'est requise par ces lignes.

## Review Triage Log

### Slice E02-REQ-01 : passe « quick » (lens unique, sous-agent session 3820017f du projet BMAD-UX ; modèle Qwen4 35B A3B — même niveau que la session)

- **F1 `AGENTS.md:13` prescribe `cargo run --manifest-path bma-studio/Cargo.toml`, chemin supprimé par ce slice** — `medium`, vrai : vérifié au grep (ligne 13 d'`AGENTS.md` intacte, les 4 fichiers de `bma-studio/` renommés vers `bmad-ui/`). Correctif évident mais classé **defer** selon la règle workflow « un diff ne modifie pas AGENTS.md/règles » : entrée ajoutée à deferred-work.md (proposer à Gilles le passage à `cargo run --manifest-path Cargo.toml`) ; signalé dans la présentation du run.
- **F2 index git : rename pur stage vers `bmad-ui/Cargo.lock` orphelin, un commit en l'état omettrait les fichiers neufs** — vrai à l'instant de la revue (état de staging transitoire de mon propre workflow : `git add -N` + renames du move). Résolu : commit final avec add explicite borné aux chemins du slice et vérification `git status` avant/après ; aucun fichier du slice oublié dans les commits suivants.
- **F3 lock racine : dérive `toml_edit 0.25.21→0.25.22` hors périmètre, non consignée** — `low`, vrai (vérifié dans le diff du lock). Patché par consignation : note Implementation Notes ci-dessus (résolution fraîche attendue d'un lock workspace régénéré ; chaîne de build transitive).
- **F4 aucune trace datée des builds/tests ni référence de la capture au plan** — `low`, vrai à l'instant T, mécanique identique aux findings F1/F3 des revues quick antérieures : résolu dans cette finalisation (section « Vérification plan exécutée » ci-dessus, datée, avec md5 de comparaison pixel).
- **F5 huit fichiers neufs sans newline final** — `low`, vrai (xxd sur les 8). Correctif trivial balaillé : newline ajouté ; re-test workspace SUCCESS.

Verdicts : 0 high / 1 medium différé (F1, règle AGENTS.md) / 2 low patchés-par-documentation (F3/F4) / 1 low staging résolu au commit (F2) / 1 low patché code (F5). Rien d'autre dans deferred-work.md pour ce slice.

### Slice E02-REQ-02 : passe « quick » (lens unique, sous-agent session 7a200a4f du projet BMAD-UX ; modèle Qwen4 35B A3B — même niveau que la session)

**Aucun finding.** La relectrice a vérifié de façon indépendante contre le disque : intégrité octet-pour-octet (`diff -rq` muet entre `.agents/skills/` et les fixtures), liste épinglée des 31 présente exactement, frontmatter `---` + champs non vides sur chaque SKILL.md, arborescence sans fichiers parasites au premier niveau, bmad-core toujours sans dépendance (règle dure respectée), INV-3 satisfaite par construction (lecture directe via `std::fs`, aucun store interne). Elle a noté l'absence de newline final sur les deux fichiers neufs en le jugeant hors finding — balayé quand même ici selon la convention F5 du slice précédent : newline ajouté aux deux fichiers, `cargo test --workspace` re-joué SUCCESS (2 tests corpus + cibles workspace, zéro échec). Rien ajouté à deferred-work.md pour ce slice.

Passe visuelle AGENTS.md : non applicable — aucun code de rendu touché par ce slice (corpus données + test) ; la règle impose de le dire explicitement plutôt que d'omettre en silence.

### Slice E02-REQ-03 : passe « quick » (lens unique, sous-agent session 4fafc102 du projet BMAD-UX ; modèle Qwen4 35B A3B — même niveau que la session)

- **F1 `bmad-core/src/skill.rs` `resoudre_valeur` : scalaire entre guillemets doubles hors contrat v7.2.1 résolu silencieusement** — `medium`, vrai, vérifié dans le code (le discriminant HorsContrat ne listait que `>`/`|`/`&`/`*`/`{`/`[` ; un leading `"` retombait en scalaire simple avec la quote littérale dans la valeur) : violait le Never figé « Err documenté plutôt que silence » et affaiblissait la détection de dérive BMad, seul intérêt du parser épinglé à erreurs typées — portée en fail-open mais hors périmètre du corpus actuel (0 occurrence sur 31/31). Route **patch**, appliqué par re-mise en relation de l'implémenteur (session fc229fa0) : `"` ajouté au discriminant + énumération de la doc mise à jour + cas dans la boucle ScalaireHorsContrat du test ; vérifié dans l'arbre et re-testé (`cargo test --workspace` SUCCESS, clippy 0 warning). Corpus toujours vert : aucune fixture v7.2.1 n'utilise de quotes doubles.

Verdicts : 0 high / 1 medium patché (F1) / rien d'autre ; aucun deferred ajouté pour ce slice. Points vérifiés sans problème par la relectrice : diff == disque sur les 4 chemins, épinglage v7.2.1 confirmé dans bmod.toml, escape `''` vérifié à la main contre bmad-agent-dev.

Passe visuelle AGENTS.md : non applicable — crate lib pure sans rendu ; dit explicitement (règle AGENTS).

### Slice E02-REQ-05 : passe « quick » (lens unique, sous-session 733ecb85 du projet BMAD-UX-revue-e02req05 ; modèle Qwen4 35B A3B — même niveau que la session)

- **F1 note d'implémentation claiming des renommages d'id widgets non livrés** (`demo_surface`/`demo_scrollbar_thumb` conservés dans le code, seuls les ids de ligne renommes) — `low`, vrai (vérifié grep main.rs:232/425). Route **patch** par correction de ma propre note (entrée du log écrite pendant ce run, avant commit) : la note décrit désormais fidèlement l'arbre livré. Aucun renommage de code : les ids conservés sont des clés runtime sans effet ; renommer le thumb/surface n'apporte rien au chrome GUARD.
- **F2 message racine « Catalogue indisponible » non borné alors que les causes d'artefacts passent par `tronquer`** — `low`, vrai (main.rs, branche RootErr : format! nu, coupe silencieuse possible au clip-rect sans indicateur ; capture 05 montre un court message qui tient, mais un chemin racine long couperait). Route **patch**, appliqué : message enveloppé dans `tronquer(…, MAX_CAUSE_CHARS)` + doc de la constante élargie. Re-test complet SUCCESS après patch.
- **F3 `.agents/skills/` existant mais vide → zone de contenu blanche sans message** — `low`, vrai dans le code (`Ok(vec![])` → n_rows=0, aucun affichage) mais état pathologique : Gilles 2026-12-19 « Comment il ne pourrait y avoir aucun skill ? » — un vrai projet BMad porte toujours des skills ; le cas réaliste (dossier sans `.agents/skills/`) est déjà couvert par le message racine. Route **clos** : blanc consigné comme état légitime (l'app liste ce qui est sur le disque — zéro skill, zéro ligne), aucune UI ajoutée.
- **F4 dossier evidence `evidence-e02-req05-disque-ecran/` non suivi, risque d'oubli au commit** (piège F2 du slice 1) — vrai (status `??`, tous les dossiers evidence antérieurs sont suivis). Résolu par finalisation : `git add` explicite des captures avec le commit feat de ce run.
- **F5 budget de troncature inclut le séparateur « — »** (cause affichée ~137 + « … » vs note « borné à 140 ») — `low`, vrai. Route **patch** par correction documentaire : la note d'implémentation précise désormais que le budget inclut le séparateur ; comportement écran inchangé.

Verdicts : 0 high / 3 low patchés (F1/F2/F5 — F2 en code, F1/F5 aux notes) / 1 résolution au commit (F4) / 1 clos par décision Gilles (F3). Rien ajouté à deferred-work.md pour ce slice.

Points vérifiés sans finding par le relecteur : surface publique bmad-core consommée telle quelle, zéro-dépendance préservée, INV-3 respectée (scan direct unique), OQ1/OQ2 conformes aux décisions figées, math du scroll/thumb sûre à la division (`overflow > 0.5`, `travel.max(1.0)`), décompte écran == disque confirmé sur les 31 dossiers.

### Slice E02-REQ-04 : passe « quick » (lens unique, sous-session bf9446b7 du projet BMAD-UX ; modèle Qwen4 35B A3B — même niveau que la session)

- **F1 `bmad-core/src/skill.rs` `scan_skills_dir` : échecs de métadonnées par entrée avalés en silence (fail-open), troisième classe d'échec hors contrat** — `medium`, vrai, vérifié dans le code (`file_type().map(...).unwrap_or(false)` avale EACCES et coquins ; `!is_file()` confond absent et inaccessible) : un skill sous erreur de stat disparaissait du catalogue sans signal ni racine Err ni entrée Err — contredisait le doc de contrat et la convention héritée (`read_real_project.rs` utilise `.expect`) ; risque portés sur REQ-05 (sous-comptage silencieux). Route **patch**, appliqué dans cette session : `file_type` en erreur → `Err(Io)` racine ; présence du SKILL.md via `fs::metadata` avec NotFound ignoré normalement et toute autre erreur remontée. Vérifié après patch (`cargo test --workspace` SUCCESS, clippy 0 warning).
- **F2 plan slice 4 : cases Execution non cochées ni log daté de vérification/décisions malgré `status: in-review`, contre le pattern des slices 1–3** — `low`, vrai (traces absentes au moment de la revue ; les gardes-fils tests/clippy/lock n'étaient consignés nulle part dans le story). Résolu par finalisation : cases cochées, entrée Implementation Notes datée + bloc « Vérification plan exécutée » ajoutés ci-dessus — même traitement que F4 du slice 1.

Verdicts : 0 high / 1 medium patché (F1) / 1 low patché-par-finalisation (F2) ; rien d'autre, aucun deferred ajouté pour ce slice. La relectrice a vérifié sans finding : diff == disque sur les chemins du slice, corpus épinglé et tests existants intouchés, règle dure zéro-dépendance respectée, INV-3 satisfaite (std::fs direct), déterminisme beta→`ScalaireHorsContrat{description}` confirmé à la trace.

Passe visuelle AGENTS.md : non applicable — crate lib pure sans rendu ; dit explicitement (règle AGENTS).

### Slice E02-REQ-06 : passe « quick » (lens unique, sous-session b3759faf du projet BMAD-UX-revue-e02req05 ; modèle Qwen4 35B A3B — même niveau que la session)

- **F1 item d'execution coché [x] mentionnant un mappage `faint_bg_fill` jamais livré, sans note d'écart (contrairement au panel_assumé documenté)** — `low`, vrai : vérifié grep du corps de fonction (champs posés = window_fill, extreme_bg_color, panel_fill, override_text_color, hyperlink_color, warn_fg_color, selection.bg_fill ; FAINT non consommé). Route **patch** par correction documentaire (précédent F1/F5 slice 5) : item réaligné sur le mappage livré, commentaire inline dans la fonction consignant le non-mappage FAINT et son arbitrage spéculatif, note d'implémentation ajoutée.
- **F2 la docstring annonce « jamais du gris par défaut d'epaint » au-delà de sa couverture réelle (états `widgets` laissés au défaut → fonds gris survivraient à un futur widget)** — `low`, vrai : vérifié contre egui 0.31.1 (`Visuals::dark()` conserve les fills widgets par défaut ; seul le texte est verrou globalement). Promesse sur-annoncée dans du code ajouté par ce changement. Route **patch**, appliqué en code : docstring reformulée pour décrire exactement la couverture livrée et renoncer à la promesse non tenue ; re-test SUCCESS après patch.
- **F3 la preuve d'identité pixel ne couvre que l'état repose tout-Ok — pas de capture après-patch des états corrompu/RootErr utilisés comme preuve écran au slice 5** — `low`, vrai au moment de la revue (la relectrice confirme elle-même inspection + disclosures : aucun chemin de régression démontré). Route **patch** par compléments d'evidence : captures 02 (corrompu) et 03 (/tmp RootErr) après patch — 03 **identique md5** à la référence REQ-05 ; divergence 02 expliquée zone par zone = tooltip de survol due au pointeur, ligne ambre beta présente des deux côtés (détail en note post-triage). GUARD désormais couvert sur les trois états d'écran contractuels.
- **F4 texte de plan périmé dans le contenu ajouté par ce diff : renvoi mort « voir Open Questions OQ1 » + liste de champs divergente du code livré** — `low`, vrai. Route **patch** : en-tête et item réalignés (même correction que F1, même édition).

Verdicts : 0 high / 4 low patchés (F2 en code ; F1/F3/F4 aux notes, texte de plan et evidence) ; aucun deferred ajouté pour ce slice. Points vérifiés sans finding par la relectrice : tokens mappés 1/1 aux hex DESIGN.md (α accent-soft = 33 conforme), zéro crate web manifests+lock, lock inchangé, bmad-core/tests/corpus intouchés, `set_visuals` posé une fois avant création de l'app (décision figée OQ1 respectée), frameless conservé, md5 des captures vérifiés sur disque.

## Verification

**Commands:**
- `cargo build --manifest-path Cargo.toml` (racine du dépôt) -- expected: SUCCESS, quatre crates compilées (`bmad-ui`, `bmad-core`, `bmad-watch`, `bmad-engine`), zéro erreur ; warnings tolérés mais à signaler
- `cargo test --workspace` -- expected: SUCCESS (aucun test encore ; garantit que les cibles de test des coquilles ne cassent rien)

**Manual checks (if no CLI):**
- Passe visuelle AGENTS.md : lancer le binaire porté, capture d'écran au repos à comparer au hash de repos de l'épic idiomes (`6d6e5240…`, evidence-slice-req07) — rendu inchangé attendu ; toute différence est un finding.

**Slice 2 (E02-REQ-02) :**
- `cargo test -p bmad-core` -- expected: SUCCESS, les tests d'intégrité du corpus passent sur les fixtures de `tests/fixtures/`
- `cargo test --workspace` -- expected: SUCCESS (non-régression workspace)
- Passe visuelle AGENTS.md : non applicable à ce slice — aucun code de rendu touché (données de fixture + tests) ; dit explicitement ici, la règle exige de le dire plutôt que de l'omettre en silence.

**Slice 3 (E02-REQ-03) :**
- `cargo test -p bmad-core` -- expected: SUCCESS, les tests corpus + disque réel du parser passent (31/31 fixtures typés, skills réels parsés)
- `cargo test --workspace` -- expected: SUCCESS (non-régression, zéro nouvelle dépendance dans le lock de bmad-core)
- Passe visuelle AGENTS.md : non applicable à ce slice — aucun code de rendu touché (crate lib pure + tests) ; dit explicitement ici.

**Slice 4 (E02-REQ-04) :**
- `cargo test -p bmad-core` -- expected: SUCCESS, les tests `scan_isolation.rs` passent : beta malformée seule en Err typée, gamma parsé malgré l'Err précédent, corpus épinglé exactement 31 entrées Ok, dossier absent → `Err(Io)`
- `cargo test --workspace` -- expected: SUCCESS (non-régression des tests REQ-02/03 inchangés)
- `cargo clippy -p bmad-core --all-targets` -- expected: 0 warning ; lock racine inchangé
- Passe visuelle AGENTS.md : non applicable à ce slice — crate lib pure sans rendu (même convention que les slices 2 et 3) ; dit explicitement ici.

**Slice 5 (E02-REQ-05) :**
- `cargo test --workspace` -- expected: SUCCESS, non-régression des tests REQ-02/03/04 inchangés
- `cargo build --manifest-path Cargo.toml` -- expected: SUCCESS ; seule évolution du lock = liaison bmad-ui → bmad-core (aucune crate externe)
- Passe visuelle AGENTS.md : **s'applique à ce slice** — premier slice avec code de rendu. Lancer le build réel sur la racine de ce repo, vérifier fenêtre + liste des skills réels (décompte == `ls .agents/skills`), captures dans `_bmad-output/program-bmastudio-cockpit/evidence-e02-req05-disque-ecran/` ; chrome comparé au repos P1 (inchangé attendu)

**Slice 6 (E02-REQ-06) :**
- `cargo test --workspace` -- expected: SUCCESS, non-régression des tests REQ-02/03/04/05 inchangés
- `cargo build --manifest-path Cargo.toml` -- expected: SUCCESS ; lock racine inchangé (`git diff Cargo.lock` vide)
- `cargo clippy -p bmad-ui --all-targets` -- expected : uniquement les 6 warnings préexistants de la baseline REQ-05, zéro nouveau
- Passe visuelle AGENTS.md : **s'applique à ce slice** — captures avant/après patch dans `_bmad-output/program-bmastudio-cockpit/evidence-e02-req06-style-transplante/` ; diff pixels attendu NIL (rendu inchangé, identité même avec la capture REQ-05 validée) ; échantillonnage PIL des hex DESIGN.md ; audit frameless + zéro crate web consigné
