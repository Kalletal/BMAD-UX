---
title: 'Corpus fixtures réel — slice E02-REQ-02'
type: feature
ticket: 1
created: '2026-12-17'
status: built
baseline_revision: 244029c6de4220021ab5e45eded45192d4f29b59
route: oneshot
route_source: auto
risk: medium
review: quick
review_source: pinned
lenses_ran: ["quick"]
review_loop_iteration: 0
context:
  - _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md
  - _bmad-output/prototypes/bmad-studio/DESIGN.md
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E02-REQ-01 (story 2.1 couvre les REQ 01..06 ; **ce run ne construit que E02-REQ-01** — les REQ 02..06 restent des slices ultérieurs du même plan)

**Problem:** Aucun workspace cargo n'existe dans le dépôt : la story exige quatre crates (`bmad-core`, `bmad-watch`, `bmad-engine` en coquille, `bmad-ui` = shell eframe issu de l'epic idiomes), mais seul un projet autonome `bma-studio/` est là — rien qui compile depuis la racine du projet root.

**Approach:** Monter le workspace cargo à la racine : manifeste `[workspace]`, porter le code des idiomes dans la crate `bmad-ui` (git mv de `bma-studio/`, aucun changement de rendu), et créer les trois autres crates en coquilles lib sans logique métier — la compilation du projet root passe pour les quatre.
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

## Plan Change Log

Append-only; vide jusqu'au premier loopback de review.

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