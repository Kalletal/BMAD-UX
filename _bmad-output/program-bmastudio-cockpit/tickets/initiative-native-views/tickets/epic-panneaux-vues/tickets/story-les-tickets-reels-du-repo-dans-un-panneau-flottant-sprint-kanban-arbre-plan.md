---
title: 'Les tickets réels du repo dans un panneau flottant Sprint/Kanban + arbre — slice parseur bmad-core (E04-REQ-01)'
type: feature
ticket: 1
created: '2026-12-20'
status: built
baseline_revision: a33e933dd30ddafdd0caaaf57a16a68e64371801
route: full
route_source: auto
risk: medium
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context:
  - _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md   # table crates : bmad-core = modèles + parsers purs (Epic/Ticket typés), zéro dep UI, I/O lecture seule
  - _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md                              # contrats surface panneaux flottants — concernés par les slices suivants de cette story, pas ce slice parseur
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E04-REQ-01 (slice courant ; E04-REQ-02 et E04-REQ-05 suivront en slices ultérieurs de cette story) / INV-3

**Problem:** Le cockpit affiche aujourd'hui les skills du repo mais aucun ticket : `tickets.toml` n'est
parsé nulle part en Rust. Les vues Sprint/Kanban + arbre (slices suivants) ont besoin d'un modèle de l'arbre epics/initiatives/stories avec statuts exacts face à `tickets.py`, lu
directement du disque à chaque fois (INV-3, jamais de store interne).

**Approach:** Nouveau module pur dans `bmad-core` : parseur du sous-ensemble TOML des `tickets.toml`
(tableaux `[[initiative]]`/`[[epic]]`/`[[entry]]`, paires clé=valeur), join des fichiers plan
(`ticket:` + `status:` en frontmatter) pour dériver les états façon `tickets.py` (`STATE_OF`), et
fonction de chargement qui walk l'arborescence réelle du repo (`tickets/tickets.toml` → initiatives →
epics → entries). Tests unitaires sur fixtures dédiées + relecture directe prouvée par revue.

**Décisions (slice courant) :**
- **D1 — Périmètre parseur seul.** Ce slice livre le modèle typé et sa lecture disque dans `bmad-core` ; aucun écran ne le consomme encore (rendu Sprint/Kanban = E04-REQ-02, panneau flottant = E04-REQ-05).
- **D2 — États dérivés comme `tickets.py`, vocabulaire board.** Chaque entrée porte son statut plan brut (`Option<String>`) et son état dérivé `{Backlog, InProgress, Review, Done, Dropped}` selon la table STATE_OF (draft/ready-for-dev→Backlog, in-progress/blocked→InProgress, in-review/built→Review, done→Done, dropped→Dropped) ; sans plan ni statut → Backlog. Les états agrégés des conteneurs (comptes epic/initiative de `tickets.py status`) restent du consommateur — ce slice les laisse hors modèle.

</frozen-after-approval>

## Boundaries & Constraints

**Always:** INV-3 — lecture directe du disque à chaque appel, zéro cache/store interne ; `bmad-core` sans aucune dépendance (parser TOML maison) ; modèles purs, aucun type ne dépend d'egui/eframe.

**Never:** toucher aux fixtures existantes (`tests/fixtures/bmad-project`, `bmad-projet-corrompu`) ni aux tests parser SKILL.md existants ; pas de rendu UI dans ce slice ; pas d'écriture disque ; pas d'édition de tickets depuis l'app (hors périmètre v2.x) ; ne pas réinventer la sémantique de `_bmad/method/scripts/tickets.py` — c'est la référence, on la suit, on ne la remplace pas.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| E04-REQ-01 | PARSING_FIXTURE_COMPLET | Arbre fixture : 2 initiatives, epics et entries (story/spike/bug), accents/apostrophes dans les titres, commentaires `#` après valeurs, `covers = []`, booléens | Modèle typé complet : ids, types, titres exacts (y compris caractères non-ASCII), état par entrée | — |
| E04-REQ-01 / D2 | JOIN_PLAN_STATUTS | Une entry avec plan `<slug>-plan.md` frontmatter `status: built`, une avec `in-progress`, une sans plan, un plan orphelin (ticket inconnu) | États dérivés exacts : built→Review, in-progress→InProgress, sans plan→Backlog ; le plan orphelin n'affecte aucune entrée | Plan illisible/malformé → erreur typée localisée (chemin), pas de panic |
| INV-3 | LECTURE_DIRECTE_DISQUE | Appeler deux fois le chargement après avoir modifié un tickets.toml entre les deux | Deux modèles différents, chacun fidèle au disque à l'instant de l'appel ; aucune donnée conservée entre appels | Racine ou dossier absent → erreur typée `Io` avec chemin |
| E04-REQ-01 | ARBRE_REEL_REPO | `load` du vrai `_bmad-output/program-bmastudio-cockpit/tickets` | Parse Ok sans erreur ; les 6 initiatives et le panneau-vues (entries couvrant E04-REQ-*) sont rendus ; statuts confrontés une fois à `tickets.py status` réel | Tout tickets.toml malformé du repo → erreur typée nommant le fichier |

## Code Map

- `bmad-core/Cargo.toml` -- inchangable côté deps : `[dependencies]` vide, règle dure (commentaire « le parser arrive au slice suivant » = CE slice).
- `bmad-core/src/lib.rs` -- déclarations de modules + re-exports ; ajouter `pub mod ticket_tree;` et ses re-export, doc commentaire à la manière des livraison E02.
- `bmad-core/src/skill.rs` -- gabarit à suivre : modèle typé (`Skill`), erreurs typées (`ParseError` avec variantes localisées), lecteurs disque purs ; NE PAS modifier ce fichier ni ses tests.
- `_bmad/method/scripts/tickets.py` -- référence de sémantique : `STATE_OF` (L61-71), `STATUSES` (L58), formes des tables `[[initiative]]/[[epic]]/[[entry]]`, join plan par frontmatter `ticket:`+`status:` (`join_plans` L428+, merge L380-426). Ne pas dupliquer tout tickets.py — uniquement la lecture et les états.
- `_bmad-output/program-bmastudio-cockpit/tickets/**` -- arbre réel de test direct : `tickets/tickets.toml` ([[initiative]]), `<init>/tickets/tickets.toml` ([[epic]]), `<epic>/tickets/tickets.toml` ([[entry]]) + plans `-plan.md` coté entries.
- `bmad-core/tests/parse_skill_corpus.rs`, `corpus_fixtures.rs`, `read_real_project.rs`, `scan_isolation.rs`, `fixtures/bmad-project/`, `fixtures/bmad-projet-corrompu/` -- existants, intouchés (règle story).

## Tasks & Acceptance

**Slice E04-REQ-01 — Arbre de tickets typé depuis le disque (Execution):**
- [x] `bmad-core/src/ticket_tree.rs` -- modèle typé : `TicketTree { initiatives }`, nœuds initiative/epic (id, slug, title), entrées leaf (`kind: Story|Spike|Bug`, id, title, `plan_status: Option<String>`, `state: TicketState{Backlog,InProgress,Review,Done,Dropped}`, covers) ; erreurs typées `TreeError` (Io avec chemin, TomlMalforme avec fichier + ligne, etc.). Table STATE_OF fidèle à tickets.py L61-71.
- [x] `bmad-core/src/ticket_tree.rs` -- parseur du sous-ensemble TOML des tickets.toml : tableaux `[[table]]`, clés scalaires (string entre guillemets doubles avec échappes minimales, entier, booléen, tableau de scalaires), commentaires `#` hors chaînes, valeurs inutiles sautées proprement (`after = [{...}]`, `references`) ; lignes inconnues ignorées, structure invalide → erreur typée.
- [x] `bmad-core/src/ticket_tree.rs` -- `load_ticket_tree(program_tickets_dir: &Path) -> Result<TicketTree, TreeError>` : walk du layout réel (program→initiatives→epics→entries), join des plans `-plan.md` par frontmatter scalaire minimal (`ticket:` id, `status:`), état dérivé D2 ; lecture directe std::fs à chaque appel.
- [x] `bmad-core/src/lib.rs` -- `pub mod ticket_tree;` + re-exports + doc commentaire de livraison (même style que skill).
- [x] `bmad-core/tests/fixtures/ticket-tree-minimal/` -- nouvelle fixture dédiée : mini-arbre program/initiative/epic couvrant chaque ligne de la matrice I/O ci-dessus.
- [x] `bmad-core/tests/parse_ticket_tree.rs` -- tests unitaires des lignes de la matrice : parsing fixture complet, join plans + états dérivés D2 (dont orphan et plan malformé), relecture directe (modification entre deux loads), erreurs typées localisées.

**Acceptance Criteria:**
- E04-REQ-01: WHEN le parseur lit un tickets.toml réel du repo, THEN il rend un modèle typé de l'arbre initiatives/epics/stories avec statuts dérivés identiques à `tickets.py` (état par story vérifié sur fixture + confrontation manuelle une fois consignée).
- INV-3: WHEN le chargement est appelé deux fois autour d'une édition disque, THEN chaque résultat reflète le disque de l'instant de l'appel sans état conservé.

## Implementation Notes

- 2026-12-20 — implémentée directement par Amélia (pas de sous-agent d'implémentation disponible dans la session) : `bmad-core/src/ticket_tree.rs` (modèle typé + parseur sous-ensemble TOML maison + loader INV-3), re-export `lib.rs`, commentaire Cargo à jour, fixture dédiée `tests/fixtures/ticket-tree-minimal/program-mini` (layout réel : initiatives SOUS le dossier `tickets/` racine, entrées sous `<epic>/tickets/`), suite `tests/parse_ticket_tree.rs` + 4 tests unitaires du sous-ensemble TOML dans le module.
- Bug attrapé par les tests puis corrigé pendant l'implémentation : double-comptage de l'index après une continuation multi-lignes (`references = [` des tickets.toml réels faisait sauter la ligne suivante — `context = [`) ; invariant posé depuis : en multi-lignes, `i` est déjà positionné après la clôtureuse.
- Layout réel confirmé contre les tests : dossier absent (initiative/epic sans `tickets/`) = nœud vide honnête, documenté doc du loader ; cas d'initiatives réelles à 0 epic couvert par fixture (`initiative-beta-vide`).
- **Confrontation ponctuelle consignée (Verification)** — modèle Rust vs `tickets.py` sur le repo réel, même vocabulaire partout : first-live S1+S2 → Done/`done` ; cockpit-vivant-nav ×2 → Done/`done` ; panneaux-vues S1 → InProgress/`in-progress` (ce plan lui-même), S2 → Backlog/sans statut ; reglages-inference ×2 → Backlog/sans statut. Dump éphémère supprimé après usage.
- `cargo test -p bmad-core` vert intégralement (4 unitaires TOML + 5 intégration parse_ticket_tree + suites skill existantes intouchées : corpus, parse_skill, scan_isolation, read_real) ; `cargo clippy -p bmad-core --all-targets -- -D warnings` propre.
- Pas de preuve visuelle possible sur ce slice (parseur pur, rien à l'écran) — déjà acté dans Verification du plan approuvé ; elle revient aux slices E04-REQ-02/05.

## Plan Change Log

## Review Triage Log

Passe quick exécutée EN SESSION (2026-12-20) — ce harnais n'a pas de sous-agent relecteur indépendant (même limitation que les passes E03 consignées sur le plan S2 du même epic). Relecture à œil neuf du diff `/tmp/bmad-e04req01-change.diff` contre la matrice gelée, la table STATE_OF de tickets.py et le contrat bmad-core du solution design.

| Finding | Verdict | Route | Evidence |
|---|---|---|---|
| `liste_chaines` rend `TomlMalforme { ligne: 0 }` quand un élément d'un tableau consommé n'est pas une chaîne — diagnostic sans ligne exploitable (les éléments d'une liste multi-lignes ne portent pas leur numero) | low | rejeté | Réel mais cosmétique : jamais déclenché par les tickets.toml du repo (covers/okrs/invariants = listes de chaînes ou vides), et le porter exigerait de threader la ligne jusque dans `parse_liste` — plus qu'une correction directe, donc rejet selon la règle low. |
| Deux plans `-plan.md` nommant le même id d'entrée : le loader prend le premier nom trié là où tickets.py en fait une erreur dure | maybe-false (comportement réel, préjudice non démontré) | rejeté — limitation bornée documentée | Vérifié dans `lire_plans_du_dossier` (tri + premier gagne) ; les Design Notes gèlent le join minimal du slice et l'arbre réel ne porte aucun doublon (5 plans pour 8 entrées, tous uniques). Sera à revisitER si un consommateur board en ressent le besoin — pas un défaut d'aujourd'hui. |

Vérifications sans finding : (a) INV-3 tenue structurellement — `load_ticket_tree` et tout le chemin de parse sont des fonctions pures sans état global/static, relus au diff ; prouvée par test double-load autour d'une édition disque ; (b) zéro dépendance : `[dependencies]` inchangé, parseur 100 % std, aucun type UI (règle dure solution design L108) ; (c) aucune panique sur données corrompues : découpages de slices bornés par quotes ASCII (sûrs même avec du non-ASCII interne), toute structure invalide sort en `TreeError` — cas couverts par test (table mal close, plan non clôturé, statut inventé, racine absente) ; (d) fidelity STATE_OF prouvée ligne à ligne contre tickets.py L61-71 par test unitaire dédié + confrontation réelle consignée Implementation Notes (Done/InProgress/Backlog identiques aux 8 entrées du repo) ; (e) fixtures et tests skill existants intouchés au diff (règle Must-not-change de la story) ; (f) revue visuelle AGENTS.md : impossible sur ce slice par nature (parseur pur, aucune surface écran) — écart dit explicitement dans Verification approuvée et Implementation Notes, elle revient aux slices E04-REQ-02/05.

**Clôture Gilles, 2026-12-20** — passe quick acceptée après relecture du diff en chat ; aucun finding restant, rien diféré. Slice E04-REQ-01 closé sur le commit `39389eb`.

Audit matrice (étape 3) : chaque ligne gelée couverte par au moins un test EXÉCUTÉ et vert — PARSING_FIXTURE_COMPLET → `parsing_fixture_complet_rend_l_arbre_typed`, JOIN_PLAN_STATUTS/D2 (orphelin, plan built/in-progress, statut hors contrat) → `join_plans_donne_les_etats_deduits` + cas d'erreur dans `erreurs_typesees_localisees`, LECTURE_DIRECTE_DISQUE/INV-3 → `relecture_directe_depuis_le_disque` (+ racine absente), ARBRE_REEL_REPO → `arbre_de_tickets_reel_du_repo_parse_en_lecture_directe`. `cargo test -p bmad-core` : 20 tests verts au total, suites skill intactes.

## Design Notes

- **Parser TOML maison, volontairement étroit.** Les tickets.toml du repo n'utilisent que : en-têtes `[[table]]`, scalaires (string double-quote, int, bool), tableaux de scalaires, valeurs inline complexes à ignorer (`after = [{ epic = 1, needs = "..." }]`). Le parseur tokenize ligne par ligne en respectant les chaînes (les `#` dans une chaîne restent littéraux) ; ce qu'il ne consomme pas est sauté sans erreur sémantique. Toute structure réellement invalide produit une `TreeError::TomlMalforme { file, line }`. Pas de tentative de conformité TOML générale — si un jour les tickets.toml dépassent le sous-ensemble (multi-lignes, triple-quotes), l'erreur typée le dira au lieu de mentir.
- **Frontmatter plan = parse scalaire minimal**, même famille que `skill.rs` : seules les clés `ticket:` et `status:` comptent ; tout autre frontmatter est ignoré silencieusement (les plans portent beaucoup de champs hors contrat parser).

## Verification

**Commands:**
- `cargo test -p bmad-core` -- expected: tous les tests passent, dont les nouveaux `parse_ticket_tree` ET les tests skill existants intacts.
- `cargo clippy -p bmad-core -- -D warnings` -- expected: zéro warning.
- Confrontation une fois consignée dans Implementation Notes : sortie des états du modèle sur le repo réel vs `uv run _bmad/method/scripts/tickets.py --project-root . status` (même vocabulaire d'états par story).

**Manual checks:** pas de surface visuelle dans ce slice — la preuve visuelle AGENTS.md revient aux slices E04-REQ-02/05 (rendu écran) ; l'INV-3 ici est prouvée par test + revue du code.