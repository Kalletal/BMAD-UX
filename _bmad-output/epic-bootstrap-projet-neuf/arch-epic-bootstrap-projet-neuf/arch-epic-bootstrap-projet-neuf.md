---
title: "Bootstrap BMad à la création (E15) — téléchargement vérifié, pose atomique, verrou, matrice de tests"
template: arch-epic
version: 1.1.0
category: delivery
status: final
created: "2026-12-27"
updated: "2026-12-27"
sources:
  - _bmad-output/epic-bootstrap-projet-neuf/epic-bootstrap-projet-neuf.md
  - _bmad-output/epic-bootstrap-projet-neuf/tickets/story-creer-le-projet-ici-installe-bmad-de-bout-en-bout.md
  - _bmad-output/epic-bootstrap-projet-neuf/tickets/story-eche-typhe-et-relance-honnete.md
  - _bmad-output/program-bmastudio-cockpit/decision-record-bootstrap-projet-neuf/decision-record-bootstrap-projet-neuf.md
  - _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md
  - _bmad-output/backlog/story-ouvrir-creer-cloturer-un-projet.md
  - _bmad-output/program-bmastudio-cockpit/program-bmastudio-cockpit.md
  - _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md
  - bmad-ui/src/panneau_projet.rs
  - bmad-ui/src/memoire_projet.rs
  - bmad-ui/src/main.rs
  - bmad-ui/src/reglages.rs
  - bmad-ui/src/ping.rs
  - bmad-core/src/outils.rs
  - bmad-core/src/skill.rs
  - skills-lock.json
  - "https://api.github.com/repos/bmad-code-org/BMAD-METHOD/releases/latest"
  - "https://github.com/bmad-code-org/BMAD-METHOD (arbre git du tag v7.3.0, setup.py, bmod.toml, config.template.toml — inspectés le 2026-12-27)"
---

# Bootstrap BMad à la création (E15) — design d'epic

Design technique de l'épopée [epic-bootstrap-projet-neuf](../epic-bootstrap-projet-neuf.md) (**E15**, epic autonome coupé hors programme sur décision AD-26). Ce doc fixe les contrats que les deux stories consomment : mécanisme de téléchargement et de vérification amont, mapping du payload tarball → root, protocole d'atomicité (temporaire puis déplacement), format et position du verrou, sémantique de consommation de l'intention `projet_nouveau`, bord « installation interrompue », et la matrice de tests avec ses seams d'injection. Les décisions `AD-27`…`AD-36` sont allouées au-dessus du plus haut ID en jeu dans le programme (`AD-26`, record bootstrap) — E15 étant autonome (pas d'`arch-spine` parent), le paradigme est posé inline au Contexte.

**Statut : écrit par Winston le 2026-12-27.** Les trois décisions que l'epic délègue au design d'epic (format du verrou, atomicité + bord « installation interrompue », consommation `projet_nouveau`) sont tranchées ici — `AD-31`, `AD-32`, `AD-33`, `AD-34` portent le statut `[ADOPTED]` par délégation epic ; la curation des modules (`AD-30`) est tranchée par Gilles le 2026-12-27 (option A) ; Gilles a validé les cinq AD restants (`AD-27`, `AD-28`, `AD-29`, `AD-35`, `AD-36`) le 2026-12-27 — `AD-36` amendé le même jour avec sa sémantique « dossier non vide » (refus si projet BMAD en cours, fenêtre de confirmation sinon). **Tous les AD sont `[ADOPTED]`.** Aucun OKR numérique en source (l'epic le dit) : chaque AD est vérifié contre INV-1/INV-2/INV-3 et les `Done when` de l'epic.

Code vivant inspecté le 2026-12-27 ; faits amont vérifiés le même jour contre l'API GitHub (release courante), l'arbre git du tag `v7.3.0`, un téléchargement réel d'en-tête de tarball, et les fichiers `setup.py` / `bmod.toml` / `config.template.toml` du tag. Chaque fait daté est citable ; rien ici ne vient de mémoire.

## Table of Contents

- [Context and inherited spine](#context-and-inherited-spine)
- [Codebase grounding](#codebase-grounding)
- [Story seam contracts](#story-seam-contracts)
- [Data schema and migrations](#data-schema-and-migrations)
- [Component and state flows](#component-and-state-flows)
- [AI and probabilistic boundaries](#ai-and-probabilistic-boundaries)
- [Invariants and decisions](#invariants-and-decisions)
- [Stack](#stack)
- [Spine impact and deferred](#spine-impact-and-deferred)
- [Open questions](#open-questions)

## Context and inherited spine

**Epic porteur** : [epic-bootstrap-projet-neuf](../epic-bootstrap-projet-neuf.md) — Requirements `E15-REQ-01`…`E15-REQ-09` (+ `E15-REQ-02b` et `E15-REQ-05b` au niveau stories), invariants `INV-1`/`INV-2`/`INV-3`, stories [S1 « Créer le projet ici » installe BMAD de bout en bout](../tickets/story-creer-le-projet-ici-installe-bmad-de-bout-en-bout.md) puis [S2 « Échec typé et relance honnête »](../tickets/story-eche-typhe-et-relance-honnete.md) — même lane de code, ordre figé S1 → S2.

**Pas d'`arch-spine` parent** : E15 est un epic autonome à la racine des sorties — AD-26 l'a coupé hors du slicing v2.0.0 du programme (« le programme range des initiatives, toutes closes ou différées »). Le paradigme hérité est celui du programme ([program-bmastudio-cockpit.md](../../program-bmastudio-cockpit/program-bmastudio-cockpit.md)), posé inline :

- **INV-1 — Zéro token involontaire :** un téléchargement ne consomme aucun jeton ; aucune requête modèle n'est déclenchée par la création.
- **INV-2 — Jamais de faux vert :** occupé = preuve d'opération en cours ; échec = erreur typée + Réessayer ; jamais d'arbre à moitié posé sans signe.
- **INV-3 — Le filesystem est la base de données :** l'arbre posé est lu directement par le parser et le watcher — jamais recopié dans un store interne.

**Borne opérationnelle** (programme) : l'installation n'écrit que dans le root (non-goal « écriture hors racine projet », précédent mkdir REQ-15 étendu à la pose complète). La mémoire app hors repo (`~/.config/bma-studio/projet.toml`) est un précédent existant — inchangé par ce doc.

**AD parents liants (lecture seule, non re-dérivés)** :

| Parent | Ce que ce doc en hérite |
|---|---|
| **AD-26** [ACCEPTED Gilles 2026-12-27] | Q1 toujours la dernière release stable ; Q2 téléchargement HTTPS direct + vérification ; Q3 périmètre minimal (skills + runtime `_bmad/` + verrou) ; flux synchrone (le panneau reste jusqu'à la fin). Son `[ASSUMPTION]` « installation atomique — temporaire, vérification, puis déplacement ; détail à confirmer au design d'epic » est **confirmée et détaillée** par AD-31 ci-dessous. |
| **AD-12 / AD-13** | Whitelist Annexe A statique ; installer BMAD n'étend aucun droit d'exécution (E15-REQ-08) ; toute mutation moteur passe par approbation — hors périmètre ici. |
| **AD-2** (doc E06) | Contrats mpsc typés intra-process, UI synchrone, jamais d'async/tokio dans `bmad-ui` : le seam thread d'installation les réutilise (AD-35). |
| **E02-REQ-05** | Garde catalogue : root sans `.agents/skills/` → `Catalog::RootErr` « Catalogue indisponible — … ». C'est la garde que le bord relance réapplique telle quelle (AD-34). |
| **REQ-14…19** (story backlog 16, built) | Idiome ligne d'erreur typée (REQ-14) ; mkdir encadré à demande explicite (REQ-15) ; intention `projet_nouveau` posée à la création (REQ-17) ; « Ouvrir ce dossier » recharge le dossier tel quelle sans installation (REQ-18/19). |

**Ce que ce doc ne décide pas** : la surface — les quatre états (occupé, succès, échec, bord) sont validés Gilles dans [EXPERIENCE.md](../../prototypes/bmad-studio-native/EXPERIENCE.md), section « Panneau projet — ouvrir / clôturer » → « Installation à la création » (2026-12-27) ; le découpe stories (fait par Sofia) ; la répartition fichier par fichier (niveau `bmad-build`).

## Codebase grounding

### Côté app (inspecté le 2026-12-27)

| Fait vérifié | Emplacement |
|---|---|
| Le panneau porte déjà une ligne d'erreur typée visible (`erreur: Option<String>`, idiome REQ-14, « panneau intact, jamais de dialog OS ») ; tout geste de sélection l'efface. | `bmad-ui/src/panneau_projet.rs:165`, `:219-220`, `:372` |
| Le geste « Créer le projet ici » existe déjà comme zone de focus + geste typé (`ZoneFocus::BoutonCreer`, `gestes.creer = Some(cible)`). | `bmad-ui/src/panneau_projet.rs:139`, `:1436` |
| La validation d'un root écrit la mémoire **D'ABORD** (matrice gelée REQ-01 : échec disque → panneau intact + ligne typée, aucun switch), puis enchaîne le switch complet (quit moteur borné, `ligaturer_racine`, config, remises à zéro). | `bmad-ui/src/main.rs:878-905` (`valider_racine`) |
| La mémoire porte `racine` + `projet_nouveau` ; parser défensif, sérialiseur brut lisible d'un `cat`, `enregistrer_de(chemin, racine, projet_nouveau)` existant et testé ; D1 : root inexistant → pas de mémoire, panneau bloquant gagne. | `bmad-ui/src/memoire_projet.rs:18`, `:47-65`, `:85-93`, `:128-133` |
| La garde honnête existe et est testée : root sans `.agents/skills/` → `Catalog::RootErr`, watcher non armé (« ambre honnête »), paint « Catalogue indisponible — {err} ». Test module : `ligaturer_root_sans_skills_catalog_rooterr`. | `bmad-ui/src/main.rs:2105-2115`, `:3912-3920` |
| L'idioome « état occupé » existe : dot pulsé phase-mur + bouton désactivé + spinner (« Test en cours… », wording figé), repaint chaque frame tant que l'opération vit. | `bmad-ui/src/reglages.rs:1187`, `:1212`, `:1552-1554`, `:1666` ; `bmad-ui/src/main.rs:1430-1433` |
| L'idioome « I/O réseau hors thread UI » existe : thread std + `reqwest::blocking` + canal mpsc typé, garde structurelle anti double-thread par clic. | `bmad-ui/src/ping.rs:116-129` (`lancer_ping`) |
| La whitelist moteur est une constante statique (`WHITELIST_SCRIPTS`) ; l'exécution va par `uv run` en argv array, jamais de shell ; script absent ou `uv` absent = erreur typée existante. Installer du contenu n'étend donc aucun droit. | `bmad-core/src/outils.rs:381` ; `bmad-engine/src/outils.rs:306-317`, `:47`, `:74` |
| Le parser SKILL.md est PUR et testé (`parse_skill`, `read_skill`, `scan_skills_dir`) — réutilisable comme vérification de charge, sans nouvelle couche de parsing. | `bmad-core/src/skill.rs:74`, `:85`, `:207` |
| `reqwest` 0.12 est déjà une dépendance de `bmad-ui` avec features `blocking` + `json` et **aucun TLS** (« pas de TLS au premier jet — cibles http LAN »). `flate2` 1.1.11 est déjà dans l'arbre verrouillé (transitif) ; `tar` et `sha2` y sont absents. | `bmad-ui/Cargo.toml` ; `Cargo.lock` |
| Les tests bmad-ui n'utilisent PAS de crate tempfile : idiome `std::env::temp_dir()` + compteur, cœurs purs testés + fonctions disque à chemin injecté. | `bmad-ui/src/memoire_projet.rs:1-12` (en-tête de module) |

### Côté amont BMAD-METHOD (vérifié le 2026-12-27)

| Fait vérifié | Preuve |
|---|---|
| Dernière release stable = **v7.3.0**, publiée 2026-12-23, `prerelease: false`, `draft: false`. L'endpoint `releases/latest` exclut pré-releases et drafts par construction. | API GitHub `releases/latest` |
| La release ne porte **aucun asset binaire ni checksum** — seul un PNG (bande dessinée) y est uploadé (avec son `digest`). Les tarballs source auto-générés de GitHub n'ont donc **aucune somme de contrôle publiée**. | API GitHub `releases/latest`, champ `assets` |
| Le tarball a **une entrée racine unique** nommée `bmad-code-org-BMAD-METHOD-<sha>/` — le `<sha>` change à chaque release : le nom ne doit jamais être hardcodé. Taille mesurée : **3 220 376 octets (≈ 3,1 Mi)**, téléchargé en 1,9 s, décompression gzip CRC valide de bout en bout. | Téléchargement réel complet du tarball `v7.3.0` le 2026-12-27 |
| Le tarball ne contient **pas** `_bmad/` à la racine. L'arbre = `.agents/` (hooks only), `skills/`, `tools/`, `docs/`, `docs-site/`, `evals/`, `tests/`, manifests. 1762 entrées, arbre non tronqué. | Arbre git du tag `v7.3.0` (API `git/trees`, `truncated: false`) |
| `skills/` = 5 bundles, **30 dossiers de skill, chacun avec un `SKILL.md`** : core-tools 12, method 13, toolsmith 3, creative 1, founder 1. | Arbre git du tag `v7.3.0` (comptage direct) |
| Le runtime `_bmad/` est matérialisé par `/bmad setup` (`setup.py`), pas livré dans le tarball : `_bmad/scripts/` = liste figée `SHARED_SCRIPTS` (11 scripts : bmod_utils, config_utils, detect_env, frontmatter, knowledge, list_templates, render_skill, resolve_config, resolve_customization, roster, setup_check) depuis `skills/core-tools/bmad/scripts/` ; `_bmad/<code>/scripts/` = scripts déclarés dans le `bmod.toml` de chaque module ; `_bmad/config.toml` depuis `assets/config.template.toml` ; `custom/` et `render/` (+ gitignores). | `setup.py` du tag `v7.3.0` (`SHARED_SCRIPTS`, `materialize_bmad`, `stage_bmad`, `payload`) |
| Le module `method` déclare `scripts = ["scripts/tickets.py", "scripts/frontmatter.py"]` (code module `method`) → `_bmad/method/scripts/`. | `skills/method/bmod-method/bmod.toml` du tag |
| Le template de config porte `project_name = "{directory_name}"` (substitué à l'installation — le repo lui-même a `project_name = "BMAD-UX"`, nom de son dossier) et `output_folder = "{project-root}/_bmad-output"` (token runtime, JAMAIS substitué à l'installation). | `skills/core-tools/bmad/assets/config.template.toml` du tag ; `_bmad/config.toml` du repo |
| **Divergence notée** : `spec_lint.py` (cité par la whitelist Annexe A et par le lint des templates) **n'existe pas dans v7.3.0** ; il est présent dans ce repo depuis un bootstrap antérieur. Une installation neuve ne le posera pas → son exécution donnerait l'erreur typée « script absent » existante, jamais une panne d'installation. E15-REQ-08 garde la whitelist statique : aucun correctif ici. | Arbre git `v7.3.0` (aucune occurrence) ; `_bmad/method/scripts/spec_lint.py` du repo (commit bootstrap `99a31d8`) |

**Conséquence de design majeure** : le tarball amont est un dépôt source, pas un paquet d'installation. « Poser le runtime `_bmad/` » signifie **reproduire la matérialisation que `setup.py` fait**, par mapping déterministe dans l'app (AD-30) — jamais en exécutant du code amont (ni `npx`, ni `uv`, ni Python à l'installation : AD-26 Q2, « rien imposer sur le PC »).

## Story seam contracts

**Le contrat canonique reste l'API Rust du nouveau module `bmad-ui/src/bootstrap.rs`** — pas de `contract.yaml` : les contrats sont intra-process, consommés par `panneau_projet.rs`/`main.rs` dans le même workspace (précédent explicite des docs E06/E08). Choix de place : `bmad-ui` porte déjà le réseau par thread std (`ping.rs`) et le couple cœur-pur + fonctions-disque-à-chemin-injecté (`memoire_projet.rs`) ; aucun nouveau crate — les 4 crates du workspace tiennent, la règle dure bmad-core « pas d'I/O en écriture » et bmad-engine « seul point d'exécution moteur » restent intactes.

### Seam 1 — Cœur pur (testé zéro I/O)

- **Mapping du payload** : fonction pure `(entrée tar → chemin cible)` couvrant la table [Data schema](#data-schema-and-migrations) ; refus des entrées `..`, absolues, symlinks et fichiers spéciaux.
- **Vérification de charge** : prédicats purs sur l'arbre extrait — contrat requis (AD-29) + chaque `SKILL.md` parsé par `bmad_core::skill::parse_skill` (réutilisation du parser du catalogue, zéro nouvelle couche).
- **Sérialiseur du verrou** : `serialiser_verrou(version, date, commit, sha256_archive) -> String` — pur, idiom `memoire_projet::serialiser` (en-tête commenté, lisible d'un `cat`, INV-3).
- **Taxonomie d'erreurs** : enum typé citable (table ci-dessous), idiom `RefusOutil` d'E08.
- **Bornes contractuelles** : constantes `PLAFOND_*` (idiome `outils.rs:28-49`) — valeurs proposées, calibrage au premier build réel.

### Seam 2 — Source amont (`SourceAmont`, injectable)

| Fonction | Implémentation réelle | Implémentation test |
|---|---|---|
| `resoudre_release()` → `Release { tag, tarball_url, commit }` | GET `https://api.github.com/repos/bmad-code-org/BMAD-METHOD/releases/latest`, en-têtes `User-Agent: bma-studio/<version>` + `Accept: application/vnd.github+json` (User-Agent : recommandation de la doc REST GitHub — testé le 2026-12-27, l'endpoint répond aussi sans ; on l'envoie pour la traçabilité) ; contrôles défensifs `draft == false` et `prerelease == false` ; champs lus : `tag_name`, `tarball_url`, `target_commitish`. | Fixture JSON (tag v7.3.0 factice). |
| `telecharger(url, destination) -> Result<Sha256Archive>` | `reqwest::blocking` avec feature TLS (AD-27) ; flux vers fichier de staging avec comptage d'octets (plafond archive) ; sha256 calculé au fil de l'eau. | Octets de fixture : archive valide construite en test (`tar` + `flate2` savent écrire), octets poubelle, gzip tronqué. |

Un seul appel API + un seul téléchargement par installation (limite GitHub déconnectée mesurée le 2026-12-27 : `x-ratelimit-limit: 60`/heure par IP — largement suffisant ; aucun token utilisateur, INV-1). Le retry « Réessayer » refait le cycle complet (E15-REQ-05b — pas de reprise partielle : la reprise ajouterait une machine à états pour quelques mégaoctets, l'honnêteté simple gagne).

### Seam 3 — Pose (`installer`, avec point d'interruption)

`installer(root, source, hook_apres_etape) -> Result<VerrouPose, ErreurInstallation>` orchestre : prévol (AD-36 — cas A refus typé / cas B confirmation / cas C direct) → staging `<root>/.bmad-telechargement/` (purgé s'il traîne) → téléchargement → extraction sélective du payload uniquement → vérification de charge → **commit** (renommages ordonnés AD-31) → écriture du verrou (temp + renommage) → purge du staging. `hook_apres_etape` est le point d'injection des tests d'interruption (matrice ci-dessous) : chaque état intermédiaire du root est asserté sans avoir besoin d'un vrai `kill -9`.

### Seam 4 — UI (panneau)

`EtatInstallation { Repos, Occupe, Echec(EchecInstallation) }` — machine à états pure, consommée par le panneau : `Occupe` = bouton « Créer le projet ici » en état occupé Réglages « Test en cours » (accent pulsé, désactivé, libellé **« Installation… »**) + repaint chaque frame (idiome `main.rs:1430`) ; `Echec` = ligne d'erreur typée dans le champ `erreur` existant (REQ-14) + bouton **« Réessayer »** — le seul widget neuf des quatre états EXPERIENCE.md (« ligne d'erreur typée … plus bouton « Réessayer » (idiome Réglages) »), visible en état Échec seulement. Le prévol cas B ajoute une surface : **fenêtre de confirmation simple** (flottante au-dessus du cockpit atténué, idiome panneau ; texte court nommant les chemins payload remplacés le cas échéant + bouton OK accent ; Échap/✕ annule — idiome champ « Nouveau dossier ») — seule surface ajoutée au-delà des quatre états, décision Gilles explicite 2026-12-27 (AD-36) ; EXPERIENCE.md à synchroniser (run Sally). Le résultat du thread arrive par canal mpsc typé (AD-2/AD-35), pompé chaque frame.

### Seam 5 — Mémoire (existante, inchangée dans son format)

À la validation : `enregistrer_de(chemin, racine, true)` — étape gelée « mémoire D'ABORD » (REQ-17). Au succès de la pose : `enregistrer_de(chemin, racine, false)` — consommation de l'intention (AD-33/E15-REQ-09). Aucun nouveau format, aucun nouveau fichier côté mémoire.

### Taxonomie d'erreurs (chaque code porte une ligne française courte pour le panneau)

| Code | Déclencheur | Domaine story |
|---|---|---|
| `Reseau { cause }` | DNS, connexion, timeout, HTTP non-200 (dont rate-limit GitHub), redirect cassé | S2 — réseau coupé |
| `SourceInvalide { detail }` | Release JSON inattendu : draft/prerelease vrai, `tarball_url` absent, tag vide | S2 |
| `ArchiveIncomplete` | Flux coupé avant la fin, gzip CRC KO, tar illisible | S2 — archive corrompue |
| `ArchiveInvalide { detail }` | Entrée `..`/absolue/symlink/fichier spécial dans le tarball | S2 — archive corrompue |
| `PayloadIncomplet { detail }` | Contrat de charge AD-29 violé (anchor absent, `SKILL.md` imparsable listé, script déclaré manquant, template config absent) — `detail` nomme le dossier/fichier manquant | S2 — archive corrompue |
| `EmplacementOccupe { chemin }` | projet BMAD déjà présent — `_bmad/bmad.lock.toml` OU `.agents/skills/` (prévol cas A, AD-36) | AD-26 confirmation « dossier non vide » |
| `Disque { cause }` | Échec d'écriture, de renommage ou de purge staging | S2 |
| `Memoire { cause }` | Échec d'écriture mémoire (matrice gelée REQ-01 — inchangée) | existant |

### Matrice de tests (seams → injection → assertion)

Les cas reprennent les tables de vérification des deux stories ; le design ajoute la seam et l'injection qui les rendent déterministes.

**Cœur pur (unitaires, zéro I/O, fixtures en mémoire)**

| Cas | Injection | Assertion |
|---|---|---|
| Mapping payload | chemins tar synthétiques (dont `../evil`, `/absolu`, symlink) | cibles conformes à la table Data schema ; entrées dangereuses refusées (`ArchiveInvalide`) |
| Sérialiseur verrou | valeurs quelconques | TOML lisible d'un `cat`, 4 champs, en-tête commenté ; relecture à la main possible (INV-3) |
| Vérification de charge | fixtures : anchor absent ; `SKILL.md` frontmatter invalide ; `tickets.py` déclaré manquant ; template config absent | `PayloadIncomplet` avec le nom du dossier/fichier dans `detail` ; zéro pose |
| Prévol cas A — projet BMAD présent | root factice avec `_bmad/bmad.lock.toml` OU `.agents/skills/` | `EmplacementOccupe` ; aucun téléchargement déclenché (compteur source = 0) ; mémoire non écrite |
| Prévol cas B — dossier non vide sans projet | root factice avec contenu utilisateur ; variante avec `_bmad/` résiduel sans verrou | fenêtre de confirmation ; OK → pose (chemins payload existants remplacés) ; Échap/✕ → rien d'écrit, panneau intact |
| Prévol cas C — dossier vide | root factice vide, staging résiduel app seul | pas de confirmation ; flux direct |

**Bout en bout module (vrai filesystem via idiome `temp_dir()`, source injectée)**

| Cas story | Injection | Assertion |
|---|---|---|
| E15-REQ-01 téléchargement + vérification | `SourceAmont` factice : release JSON fixture + mini tar.gz construit en test | payload staged = mapping attendu ; sha256 archive capturé ; **aucune écriture dans les chemins finaux avant commit** |
| E15-REQ-02 pose | source factice valide, root temporaire vide | lu DU DISQUE (INV-3) : `.agents/skills/<skill>/SKILL.md` pour chaque skill du bundle factice ; `_bmad/scripts/` = les 11 SHARED_SCRIPTS ; `_bmad/method/scripts/{tickets.py,frontmatter.py}` ; `_bmad/config.toml` avec `project_name` substitué et `{project-root}` intact ; verrou présent (version + date) |
| E15-REQ-02b kill en pleine pose | `hook_apres_etape` avorte entre chaque étape du commit | à chaque point d'avortement : chaque cible finale est **absente ou complète** (jamais partielle — table d'interruption Component flows) ; garde = `RootErr` tant que `.agents/` n'est pas posé ; staging seul avant commit |
| E15-REQ-03 état occupé | glue UI (machine à états panneau, idiome glue existant `panneau_projet.rs`) | bouton désactivé + libellé « Installation… » + drapeau pulsation ; panneau intact ; garde anti double-thread (idiome `ping.rs:120`) |
| E15-REQ-04 succès → tableau de bord | source factice valide, flow complet jusqu'à la transition | état Succès → consommation mémoire → intention de switch + fermeture panneau ; **revue visuelle hitl** : captures avant/après consignées au plan (règle AGENTS.md) |
| E15-REQ-05 réseau coupé | source factice → `Err` transport sur l'API ou le tarball | `Reseau` → ligne typée (REQ-14) + « Réessayer » ; zéro écriture finale ; panneau intact |
| E15-REQ-05 archive corrompue | source factice : octets poubelle / gzip tronqué / tar valide mais anchor absent | `ArchiveIncomplete` / `ArchiveInvalide` / `PayloadIncomplet` → idem ci-dessus ; zéro écriture finale |
| E15-REQ-05b relance | source factice : échec puis succès | « Réessayer » → cycle complet relancé (2 passages source comptés), pas de reprise partielle, succès final |
| E15-REQ-06 reprise sans installation | geste « Ouvrir ce dossier » + source à compteur d'appels | **zéro appel source**, zéro écriture dans le root hormis la mémoire existante ; suites REQ-18/19 vertes (non-régression) |
| E15-REQ-07 relance honnête | root avec mémoire (`racine` + `projet_nouveau = true`) et sans skills → chemin boot | `Catalog::RootErr` (réutilise le test module `main.rs:3912`) — jamais de faux vert ; verrou absent toléré (diagnostic) |
| E15-REQ-08 whitelist statique | statique | diff `WHITELIST_SCRIPTS` inchangé ; le code d'installation ne touche ni `bmad-engine` ni la whitelist (revue du diff) ; tests existants `bmad-engine/src/outils.rs` verts |
| E15-REQ-09 consommation | mémoire relue du disque après succès | `projet_nouveau = false`, `racine` intacte, fichier non supprimé (supprimer = sémantique Clôturer) |

**Intégration app (kill réel, une fois par story)** : kill du binaire pendant l'installation réelle (fenêtre ouverte, règle visuelle AGENTS.md) puis relance → l'état du root correspond à la table d'interruption et la garde honnête s'affiche. Les tests par hook couvrent l'exhaustivité ; ce test prouve le comportement process réel (SIGKILL sans hook).

## Data schema and migrations

### Mapping du payload — le contrat canonique de la pose

Source = contenu de l'entrée racine unique du tarball (nom jamais hardcodé — il porte le sha de la release). Cible = root du projet.

| Source (tarball `v7.3.0` vérifié) | Cible (root) | Règle |
|---|---|---|
| `skills/<bundle>/<skill>/…` (30 skills, 5 bundles : core-tools, method, creative, founder, toolsmith) | `.agents/skills/<skill>/…` | Copie intégrale du dossier de skill, **aplatie par nom de skill** (le niveau bundle disparaît — idiom du repo et de `skills-lock.json` : `skillPath: skills/method/bmad-agent-architect/SKILL.md` → `.agents/skills/bmad-agent-architect/`). Tous les bundles du tarball sont posés (AD-30 ; curation éventuelle = Open question). |
| `skills/core-tools/bmad/scripts/{bmod_utils,config_utils,detect_env,frontmatter,knowledge,list_templates,render_skill,resolve_config,resolve_customization,roster,setup_check}.py` | `_bmad/scripts/…` | Liste figée = `SHARED_SCRIPTS` de `setup.py` (11 noms — vérifiée égale au `_bmad/scripts/` de ce repo). Les autres scripts du dossier (`migrate_v6.py`, `modules.py`, `setup.py`, `stamp_release.py`, `startup_check.py`, `validate_manifests.py`) ne sont PAS posés : ils servent à `/bmad setup` et à l'auteur de skills, pas au runtime (driver 3 AD-26 « projet propre »). |
| `skills/method/bmod-method/scripts/{tickets.py,frontmatter.py}` (déclarés dans `bmod.toml` `scripts = [...]`) | `_bmad/method/scripts/…` | Règle générale : pour chaque module installé, lire son `bmod.toml` (champ `code` + `scripts`) et poser les scripts déclarés sous `_bmad/<code>/scripts/`. Méthode identique à `read_module_scripts` de `setup.py` — sans l'exécuter. |
| `skills/core-tools/bmad/assets/config.template.toml` | `_bmad/config.toml` | Substitution de `{directory_name}` uniquement (nom du dossier root — vérifié : repo = `project_name = "BMAD-UX"`). `{project-root}` reste un **token runtime** (résolu par `resolve_config.py`, jamais substitué à l'installation). Pas de réponses interactives : seules les valeurs par défaut non interactives de `setup.py` ; les questions de config (`/bmad setup`) restent hors périmètre — l'utilisateur les posera dans son outil IA le cas échéant. |
| — (aucune source) | `_bmad/bmad.lock.toml` | Verrou — voir ci-dessous (AD-32). Écrit en dernier, jamais copié depuis le tarball. |
| — | `_bmad/custom/`, `_bmad/render/` | **Non posés** (AD-30) : REQ-02 dit « scripts + config » ; `setup.py` les crée à la demande (`/bmad setup`), l'app ne pré-empte pas ce flux. |
| `docs/`, `docs-site/`, `tests/`, `evals/`, `tools/`, `.github/`, manifests, images | — | **Jamais posés** (AD-26 Q3 option (c) écartée : « dépôt entier = pollue le dossier »). Extraction sélective : seules les entrées mappées sont décompressées — le dépôt entier ne traverse jamais le root, même temporairement. |

### Contrat de charge requis (vérification avant commit — AD-29)

1. Une entrée racine unique dans le tarball.
2. `skills/core-tools/bmad/SKILL.md` présent et parsable (`parse_skill`).
3. Chaque `skills/<bundle>/<skill>/SKILL.md` posé parsable — un seul frontmatter cassé = `PayloadIncomplet`, zéro pose (le catalogue ne montrera jamais un skill cassé à cause de l'installation).
4. `skills/core-tools/bmad/assets/config.template.toml` présent.
5. Les 11 SHARED_SCRIPTS présents dans `skills/core-tools/bmad/scripts/`.
6. Pour chaque module : son `bmod.toml` parsable, ses scripts déclarés présents à la source.

### Verrou — `_bmad/bmad.lock.toml` (AD-32)

Enregistrement **minimal app-local**, lisible d'un `cat` (INV-3), écrit en tout dernier, **jamais relu par l'app** (diagnostic humain/agent uniquement — aucune porte logicielle ne s'appuie dessus) :

```toml
# BMAStudio — verrou d'installation BMad (E15). Diagnostic : trace la pose, ne conditionne
# aucun droit ni aucun affichage. La garde honnêteté vit dans .agents/skills/ (E02-REQ-05).
version = "v7.3.0"                                    # tag de release amont (releases/latest)
date = "2026-12-27T14:03:11+01:00"                    # horodatage ISO 8601 local de la pose
commit = "8ab4695d53138a554fb473030fd11cfb47c6dafc"   # target_commitish déclaré par la release
archive_sha256 = "…"                                  # sha256 de l'archive téléchargée (diagnostic corruption)
```

**Option écartée — miroir de `skills-lock.json` v2** (commit + hash par skill) : schéma possédé par la CLI externe `skills` (npm), sans consommateur dans l'app ; répliquer ses sémantiques de hash (`computedHash`) serait inventer un contrat qu'aucun lecteur n'a (principe : jamais de schéma pour un travail stubbé). AD-26 driver 4 demande « version, date … pour diagnostiquer » : les 4 champs ci-dessus y répondent au minimum coût, le sha256 pinçant les octets exacts posés.

### Migrations

Aucune. Fichiers nouveaux (`_bmad/bmad.lock.toml`, payload) — aucun format existant à convertir. Un projet existant rouvert par « Ouvrir ce dossier » ne déclenche aucune installation ni aucune écriture de payload (REQ-06, contrat inchangé). La mémoire `projet.toml` garde son format gelé (`racine`, `projet_nouveau`).

## Component and state flows

### États du panneau (flux synchrone — décision Gilles 2026-12-27)

```mermaid
stateDiagram-v2
    [*] --> Repos
    Repos --> Precheck: clic « Créer le projet ici »
    Precheck --> Repos: Cas A — projet BMAD déjà présent (ligne typée, mémoire non écrite)
    Precheck --> Confirmation: Cas B — dossier non vide sans projet BMAD
    Confirmation --> Repos: Échap/✕ — annuler (rien d'écrit, panneau intact)
    Confirmation --> Memoire: OK explicite (payload existant remplacé)
    Precheck --> Memoire: Cas C — root vide (flux direct)
    Memoire --> Repos: Echec — Memoire (matrice gelée REQ-01, aucun switch)
    Memoire --> Occupe: intention posée (REQ-17), thread worker spawné
    Occupe --> Occupe: téléchargement → vérification → staging (hook)
    Occupe --> Repos: Echec typé + « Réessayer » (panneau intact, INV-2)
    Repos --> Occupe: « Réessayer » (REQ-05b — relance depuis le début)
    Occupe --> Commit: charge vérifiée, staging complet
    Commit --> Consommation: renommages _bmad puis .agents puis verrou
    Consommation --> TableauDeBord: mémoire projet_nouveau=false (REQ-09) + switch existant
    TableauDeBord --> [*]: panneau refermé, catalogue vivant (E02-REQ-05)
```

Le thread worker porte tout le I/O (AD-35, idiome `ping.rs`) : l'UI reste synchrone, la pulsation « Installation… » se redessine chaque frame, le résultat transite par canal mpsc typé. Pas de bouton annuler : hors des quatre états validés EXPERIENCE.md ; quitter l'app en plein vol = domaine d'interruption (table ci-dessous), jamais un faux vert.

### Séquence de la création (chemin heureux)

1. Clic « Créer le projet ici » sur le dossier F sélectionné (panneau bloquant premier lancement, ou mode Clôturer en session).
2. **Prévol** (AD-36) : projet BMAD déjà présent (verrou OU `.agents/skills/`) ? → `EmplacementOccupe`, ligne typée, rien d'autre (ni mémoire ni réseau). Dossier non vide sans projet BMAD ? → fenêtre de confirmation simple (OK / Échap-✕) ; annuler = rien d'écrit ; OK = poursuite (payload existant remplacé). Dossier vide (staging résiduel app exclu) → direct.
3. **Mémoire D'ABORD** (gel REQ-01/REQ-17) : `enregistrer_de(F, projet_nouveau=true)`. Échec disque → ligne typée, aucun switch, pas d'installation.
4. **Staging** : purge éventuelle de `<F>/.bmad-telechargement/` (résidu d'une tentative tuée), puis téléchargement de l'archive (seam 2), extraction sélective du payload, vérification de charge (AD-29). Tout échec → typé, zéro écriture finale, staging purgé ou laissé pour diagnostic — purgé (le retry re-télécharge de toute façon).
5. **Commit** (AD-31) : renommage `<F>/_bmad` puis `<F>/.agents` puis verrou (temp + renommage dans `_bmad/`). Purge du staging.
6. **Consommation** (AD-33) : `enregistrer_de(F, projet_nouveau=false)`. Échec ici = log + poursuite (l'arbre sur disque est la vérité — INV-3 ; un faux rouge après une pose réussie serait menteur).
7. **Switch existant** (`valider_racine` étapes 2-7 : quit moteur borné, `ligaturer_racine`, config, remises à zéro) — le scan catalogue du nouveau root voit l'arbre déjà posé : le catalogue s'illumine immédiatement, le watcher s'arme ensuite normalement (REQ-04 « via le watcher existant » = mécanisme E02/E03 tel quel, zéro code nouveau dans bmad-watch).
8. Panneau refermé, tableau de bord affiché.

### Table d'interruption (kill à n'importe quel point — REQ-02b/REQ-07)

Chaque renommage est atomique (rename(2), même filesystem par construction — le staging vit DANS le root). Une cible finale est donc toujours **absente ou complète** ; seul l'ensemble {`_bmad`, `.agents`, verrou} peut être partiel.

| Point d'interruption | État du root au redémarrage | Garde existante | Honnêteté |
|---|---|---|---|
| Téléchargement / vérification / staging | Staging seul (`.bmad-telechargement/`, ≤ 3,1 Mi d'archive), aucun chemin final touché | `.agents/skills/` absent → `RootErr` « Catalogue indisponible » (E02-REQ-05) | ✓ REQ-07 littéral |
| Après renommage `_bmad`, avant `.agents` | `_bmad/` posé, skills absents, verrou absent (il vit dans `_bmad/` mais est écrit en dernier — voir ci-dessous) | `RootErr` | ✓ |
| Après renommage `.agents`, avant verrou | Arbre fonctionnel complet, verrou absent | Catalogue vivant — projet réellement installé et fonctionnel ; seul le record de diagnostic manque (fenêtre = deux syscalls, µs) | ✓ accepté — consequence bornée : version inconnue, jamais un faux état fonctionnel |
| Commit complet (staging en cours de purge) | Arbre + verrou + staging résiduel éventuel | Catalogue vivant ; staging purgé à la prochaine installation | ✓ |

Le verrou est écrit **en tout dernier** (temp + renommage dans `_bmad/`) : invariant « verrou présent ⇒ arbre complet » — un verrou ne ment jamais sur la complétude. La fenêtre « arbre complet sans verrou » est la seule état intermédiaire toléré ; sa consequence (record de diagnostic manquant) est bornée et visible, pas un faux vert. Le staging résiduel après kill est invisible au catalogue (pas `.agents/skills/`), au watcher (répertoires écoutés : `_bmad/`, `.agents/skills/`, `_bmad-output/**`) et à la reprise (REQ-06 « tel quelle » — la reprise n'écrit rien) ; il est purgé au démarrage de chaque tentative d'installation (nom fixe, propriété app).

### Bord « relance après installation interrompue » (REQ-07 — décision AD-34)

Redémarrage avec mémoire (`racine = F`, `projet_nouveau = true`) et F sans skills : D1 (`charger_valide`) ouvre F directement (root existant = mémoire valide), le scan catalogue donne `RootErr` — **la garde existante fait tout, zéro code nouveau**. Pas de re-panneau automatique, pas de ré-installation au boot : le contrat REQ-18/19 (« Ouvrir ce dossier » recharge tel quelle) et « rien de neuf à l'écran » l'interdisent, et la garde est déjà honnête. Chemin de récupération, avec les surfaces existantes seulement : **« Clôturer le projet »** (chrome titlebar) → panneau → re-sélection de F → « Créer le projet ici » → ré-installation complète (staging purgé, mémoire réécrite idempotente).

### Ce qui ne bouge pas

`bmad-watch` (aucun changement — le watcher s'arme au switch, le scan initial suffit), `bmad-engine` (hors chemin d'installation ; whitelist statique), `bmad-core` (parser réutilisé en lecture seule), le chemin « Ouvrir ce dossier » (REQ-18/19), les idiomes du panneau (arborescence, breadcrumb, clavier, ligne d'erreur).

## AI and probabilistic boundaries

**Sans objet pour cet epic** — aucune composante LLM, RAG ou probabiliste : l'installation est déterministe (HTTP + filesystem) et ne déclenche aucune requête modèle (INV-1) ; le moteur de chat et la whitelist d'outils (AD-12/13) restent hors du chemin. La « vérification d'intégrité » est entièrement déterministe (TLS + décodage + contrat structurel, AD-29) : aucune inference, aucun seuil, aucune dérive possible.

## Invariants and decisions

`AD-27`…`AD-36` alloués au-dessus du plus haut ID en jeu dans le programme (AD-26 — record bootstrap ; les docs d'epic sœurs s'arrêtent à AD-20). E15 étant autonome, pas d'index de contrat parent à mettre à jour. Vérification de chaque AD contre INV-1/INV-2/INV-3 et les `Done when` de l'epic (pas d'OKR numérique en source). Contrôle contre les AD parents : aucun conflit — AD-26 (arbitrages Q1/Q2/Q3 respectés à la lettre), AD-12/13 (whitelist intouchée), AD-2 (mpsc/UI synchrone réutilisés), E02-REQ-05 (garde réappliquée, non dupliquée).

### AD-27 — Transport : HTTPS direct via `reqwest` blocking + TLS rustls, bornes contractuelles — [ADOPTED Gilles 2026-12-27]
- **Binds:** seam 2 (`SourceAmont`) des stories S1 et S2 ; toute évolution du téléchargement.
- **Prevents:** dépendance runtime surprise (Node, git, OpenSSL — driver 2 AD-26) ; MITM sur le tarball ; téléchargement infini ou décompression-bombe ; regression du ping LAN existant (le http reste supporté).
- **Rule:** WHEN l'app télécharge, THEN elle utilise `reqwest::blocking` avec la feature `rustls-tls` (pur Rust — rien à imposer sur le PC), un en-tête `User-Agent` explicite, et respecte les bornes : API 15 s ; tarball connexion 10 s + transfert total 90 s ; archive ≤ 64 Mi ; payload décompressé ≤ 256 Mi ; entrées ≤ 20 000. Dépassement = `Reseau`/`ArchiveInvalide` typé, jamais un hang.
- **Why:** GitHub impose HTTPS ; rustls évite la dépendance système OpenSSL ; les bornes reprennent l'idiome `PLAFOND_*` d'E08 (valeurs PROPOSÉES, calibrage pilote — AD-12). Mesure du jour : tarball v7.3.0 = 3,1 Mi — le plafond archive a ~20× de marge, le calibrage reste ouvert.
- **INV:** INV-1 (aucun jeton — le transport ne parle qu'à GitHub) ; INV-2 (chaque dépassement produit une erreur typée, pas un état flou).

### AD-28 — Source de vérité amont : `releases/latest`, jamais d'URL fabriquée — [ADOPTED Gilles 2026-12-27]
- **Binds:** résolution de version de S1/S2 ; tout futur changement de source.
- **Prevents:** installation d'une pré-release ou d'un draft (Q1 « toujours la dernière release stable ») ; dérive d'URL codée en dur.
- **Rule:** WHEN l'installation démarre, THEN l'app lit `https://api.github.com/repos/bmad-code-org/BMAD-METHOD/releases/latest` et n'utilise que les champs `tag_name`, `tarball_url`, `target_commitish` de la réponse ; elle refuse une réponse `draft` ou `prerelease` vraie (`SourceInvalide`). Aucun token utilisateur ; un appel API + un téléchargement par installation.
- **Why:** l'endpoint exclut pré-releases et drafts par construction (vérifié v7.3.0) ; les contrôles défensifs coûtent trois comparaisons. Le `tarball_url` fourni par l'API suit le tag résolu — pas de reconstruction d'URL.
- **INV:** INV-1 (requête HTTP déconnectée, zéro compte GitHub utilisateur).

### AD-29 — Intégrité vérifiée = TLS + décodage complet + contrat de charge ; le checksum amont n'existe pas — [ADOPTED Gilles 2026-12-27]
- **Binds:** seam 1 (vérification) et seam 3 (porte avant commit) ; les tests « archive corrompue » de S2.
- **Prevents:** poser une archive tronquée, corrompue ou structurellement invalide (INV-2) ; promettre une vérification cryptographique que la source ne permet pas.
- **Rule:** AVANT tout commit, l'app vérifie : (1) transport TLS vérifié par GitHub ; (2) décodage intégral — gzip CRC32 en fin de flux + structure tar complète ; (3) contrat de charge (section Data schema : anchor `skills/core-tools/bmad/SKILL.md`, chaque `SKILL.md` posé parsé par `bmad_core::skill::parse_skill`, scripts déclarés présents, template config présent). ÉCHEC À UN MAILLON = erreur typée, **zéro écriture dans les chemins finaux**. Le sha256 de l'archive est calculé et consigné au verrou, jamais comparé : la release v7.3.0 ne publie aucun checksum pour son tarball auto-généré (assets = un PNG — vérifié le 2026-12-27) ; s'il en publie un jour, un AD amendra ce doc.
- **Why:** c'est la frontière honnête de « vérifier l'intégrité » (E15-REQ-01) avec la source réelle : transport + bien-forme + structure, plus un hash diagnostique. Promettre plus serait du faux vert documentaire.
- **INV:** INV-2 (aucune pose douteuse, aucun faux « vérifié ») ; INV-3 (le hash vit dans un fichier lisible, pas en store interne).

### AD-30 — Mapping du payload : table canonique, extraction sélective, 30 skills — [ADOPTED Gilles 2026-12-27 — option A]
- **Binds:** seam 1 (mapping pur) et seam 3 (extraction) ; S1 pose, S2 tests de charge ; toute release future (le mapping est un contrat, pas une liste figée de fichiers).
- **Prevents:** dépôt entier posé dans le root (AD-26 Q3-c écarté) ; divergence S1/S2 sur « quoi pose l'app » ; nom de racine tarball hardcodé (il porte le sha — vérifié changeant).
- **Rule:** WHEN l'app extrait, THEN elle ne décompresse que les entrées mappées : `skills/<bundle>/<skill>/` → `.agents/skills/<skill>/` (aplati, tous bundles) ; les 11 SHARED_SCRIPTS → `_bmad/scripts/` ; scripts déclarés par `bmod.toml` → `_bmad/<code>/scripts/` ; template de config → `_bmad/config.toml` (`{directory_name}` substitué). L'entrée racine du tarball = l'entrée unique quel que soit son nom. `custom/`, `render/`, docs, tests, evals, tools : jamais posés.
- **Why:** reproduit la matérialisation de `setup.py` (contrat vérifié du tag v7.3.0) sans exécuter de code amont ; « ne poser que ce dont l'app a besoin » (driver 3). Les 30 skills allument le catalogue complet — l'état de ce repo lui-même. Curation tranchée par Gilles le 2026-12-27 (**option A**) : les 5 bundles du repo principal, pas de sous-ensemble curé. Les modules externes de l'écosystème BMad (Game Dev Studio, Test Architect, BMad Loop) vivent dans des repos séparés — absents du tarball v7.3.0 (arbre vérifié le 2026-12-27) : hors périmètre **par source, pas par choix** ; leur prise en charge serait un epic distinct (GDS attend d'ailleurs son module v7 — ligne v6.12 aujourd'hui).
- **INV:** INV-3 (l'arbre posé EST l'arbre lu par parser/watcher — aucun store intermédiaire) ; bornes « projet propre » d'AD-26 respectées.

### AD-31 — Atomicité : staging dans le root, commit par renommages ordonnés, verrou en dernier — [ADOPTED — délégation epic E15, Winston 2026-12-27 ; confirme l'[ASSUMPTION] d'AD-26]
- **Binds:** seam 3 (`installer`) ; REQ-02/REQ-02b de S1 ; table d'interruption de S2 ; tout futur outil de mise à jour.
- **Prevents:** arbre à moitié posé (INV-2) ; écriture hors root (non-goal programme) ; renommage inter-filesystem impossible (EXDEV) ; résidu de staging permanent.
- **Rule:** L'installation stage tout dans `<root>/.bmad-telechargement/` (même filesystem que le root → rename(2) atomique ; écriture 100 % dans le root). Le commit renommé dans l'ordre : `_bmad/` puis `.agents/` puis verrou (temp + renommage dans `_bmad/`, après `sync_all`). Chaque cible finale est absente ou complète — jamais partielle. Le staging est purgé à chaque démarrage d'installation et après commit ; JAMAIS sur le chemin « Ouvrir ce dossier » (REQ-06). En cas d'échec de renommage : purge du staging, erreur typée `Disque`, retry = cycle complet.
- **Why:** l'ordre `_bmad` → `.agents` garantit « skills présents ⇒ runtime présent » (le catalogue ne s'allume jamais sur un projet moteur manquant) ; le verrou en dernier garantit « verrou présent ⇒ arbre complet » (le record ne ment jamais). Les états intermédiaires restants sont couverts par la garde E02-REQ-05 existante (table d'interruption, Component flows).
- **INV:** INV-2 (chaque état d'interruption est honnête ou fonctionnel complet — jamais de demi-vivant) ; non-goal « écriture hors racine » respecté (staging inclus).

### AD-32 — Verrou : enregistrement minimal `_bmad/bmad.lock.toml`, write-only — [ADOPTED — délégation epic E15, Winston 2026-12-27]
- **Binds:** seam 1 (sérialiseur pur) ; step 5 du flux ; diagnostic humain/agent ; REQ-02 (« un verrou version + date »).
- **Prevents:** réinvention d'un schéma externe sans consommateur (miroir `skills-lock.json` v2 écarté) ; verrou consulté comme source de vérité fonctionnelle (la garde vit dans `.agents/skills/`, E02-REQ-05).
- **Rule:** LE verrou est un fichier TOML de 4 champs (`version`, `date` ISO 8601 local, `commit` = `target_commitish`, `archive_sha256`) avec en-tête commenté, écrit en tout dernier par temp + renommage. L'app ne le relit JAMAIS : aucune porte logicielle ne dépend de son contenu.
- **Why:** tranche l'option ouverte d'AD-26 au minimum qui sert le driver 4 (traçabilité « version posée pour diagnostiquer ») ; le sha256 pinçant les octets exacts permet de diagnostiquer un « archive corrompue » rapporté a posteriori. Lisible d'un `cat` (INV-3).
- **INV:** INV-3 (record inspectable, jamais un store opaque) ; INV-2 (le verrou ne peut pas produire de faux vert — il n'est jamais lu comme preuve d'état).

### AD-33 — Consommation de l'intention : réécriture `projet_nouveau = false`, jamais de suppression — [ADOPTED — délégation epic E15, Winston 2026-12-27]
- **Binds:** seam 5 ; E15-REQ-09 de S1 ; test « mémoire relue du disque ».
- **Prevents:** confusion consommation/clôture (supprimer le fichier = sémantique « Clôturer », REQ-23) ; faux rouge après une pose réussie.
- **Rule:** APRÈS commit réussi, l'app réécrit la mémoire via `enregistrer_de(racine, false)` — `racine` conservée, `projet_nouveau = false` explicite (le parser défaut déjà `false`, l'écriture explicite garde le fichier auto-documenté). Si cette réécriture échoue : log explicite + poursuite du switch (l'arbre sur disque est la vérité ; un intention périmée `true` est neutre — rien d'autre ne la lit aujourd'hui que le chantier scaffolding futur).
- **Why:** la REQ dit « ne plus porter l'intention », pas « effacer la mémoire » ; la réécriture réutilise le chemin pur+testé existant, zéro nouveau format.
- **INV:** INV-3 (la mémoire reste le fichier `cat`-able hors repo, format gelé) ; INV-2 (un switch affiché après pose réussie est vrai).

### AD-34 — Bord relance : la garde existante fait foi, aucun surface nouvelle — [ADOPTED — délégation epic E15, Winston 2026-12-27]
- **Binds:** E15-REQ-07 de S2 ; test « kill + relance » ; toute évolution du boot.
- **Prevents:** double garde (panneau + cockpit — idiome REQ-19 « pas de double garde dans deux surfaces ») ; ré-installation automatique au boot (SURFACE nouvelle + écriture sans geste explicite) ; faux vert.
- **Rule:** SI l'app redémarre après une installation interrompue, ALORS elle applique la garde existante : mémoire valide (root existant) → ouverture directe du root → scan catalogue → `RootErr` « Catalogue indisponible » tant que `.agents/skills/` est absent. Aucun re-panneau automatique, aucune ré-installation au boot. Récupération par les surfaces existantes : « Clôturer le projet » → panneau → « Créer le projet ici » (ré-installation complète).
- **Why:** tranche l'option laissée au design (« re-panneau vs erreur E02 seule ») : la garde E02-REQ-05 est déjà honnête, testée (`main.rs:3912`) et citée par la REQ ; ajouter une surface serait contre « rien de neuf à l'écran » et contournerait REQ-18/19.
- **INV:** INV-2 (l'interruption se relit honnêtement — jamais de faux vert) ; REQ-18/19 inchangés.

### AD-35 — Flux synchrone sur thread worker : idiome ping, mpsc typé, pas d'annuler — [ADOPTED Gilles 2026-12-27]
- **Binds:** seam 4 (UI) ; S1 états occupé/succès ; S2 état échec.
- **Prevents:** gel de l'UI pendant le téléchargement (panneau figé = fausse mort) ; async/tokio dans bmad-ui (règle dure AD-2) ; double thread par clic (garde structurelle) ; annulation mi-parcours hors contrat.
- **Rule:** TANT QUE l'installation tourne, le panneau affiche l'état occupé Réglages « Test en cours » (accent pulsé, bouton désactivé, libellé « Installation… ») et repaint chaque frame ; l'I/O vit dans un thread std spawné au clic, le résultat revient par canal mpsc typé pompé chaque frame ; les boutons du pied sont désactivés en état Occupe, l'arborescence reste visible (panneau intact) ; aucun bouton annuler (hors des quatre états validés — quitter l'app = domaine d'interruption AD-31).
- **Why:** réutilise intégralement les idiomes prouvés (`ping.rs:116-129`, `reglages.rs:1187`, `main.rs:1430`) — « rien de neuf à l'écran » hors du bouton Réessayer déjà validé EXPERIENCE.md.
- **INV:** INV-2 (occupé = preuve d'opération en cours, pulsation réelle) ; AD-2 respecté.

### AD-36 — Prévol « dossier non vide » : refus si projet BMAD en cours, fenêtre de confirmation sinon — [ADOPTED Gilles 2026-12-27 — amendé]
- **Binds:** seam 3 (première étape) ; seam 4 (surface de confirmation cas B) ; l'état « dossier non vide » de la confirmation AD-26 ; le bord relance AD-34 (résidus de commit interrompu).
- **Prevents:** écrasement ou fusion destructive d'un projet BMAD existant ; installation dans le dossier de l'utilisateur sans son accord explicite ; impasse (cancel toujours disponible ; résidu de commit interrompu ré-installable — INV-2 « jamais d'impasse ») ; TOCTOU résiduel (le renommage vers cible existante échouerait en `Disque` typé — garde de dernier recours).
- **Rule:** trois cas au clic « Créer le projet ici » (règle Gilles 2026-12-27 + opérationnalisation Winston) :
  - **Cas A — projet BMAD déjà présent** : `_bmad/bmad.lock.toml` présent OU `.agents/skills/` présent → refus `EmplacementOccupe` typé (« ce dossier est déjà un projet BMAD — ouvre-le avec « Ouvrir ce dossier » »), panneau intact, ni mémoire ni réseau. Jamais de remplacement ni de ré-installation par « Créer ».
  - **Cas B — dossier non vide sans projet BMAD** : fenêtre de confirmation simple — surface flottante au-dessus du cockpit atténué (idiome panneau), texte court nommant les chemins payload déjà présents qui seront remplacés s'il y en a, bouton **OK** (accent) ; **Échap/✕ annule** (idiome champ « Nouveau dossier » : Entrée active / Échap annule). OK → suite du flux (mémoire puis pose ; pose du payload tarball — pas `git clone`, Q2 AD-26 ; les chemins payload existants `.agents/`/`_bmad/` sont supprimés après le OK explicite, puis pose AD-31 sur cibles propres — atomicité intacte). Annuler → rien d'écrit, panneau intact.
  - **Cas C — dossier vide** : pas de confirmation, flux direct (S1 chemin heureux).
  - Le staging app `.bmad-telechargement/` ne compte PAS comme contenu (propriété app, purgé au démarrage de l'installation).
  - Opérationnalisation du « projet en cours » de Gilles : verrou OU `.agents/skills/` — pas `.agents/` nu (un `.agents/hooks.json` sans skills n'est pas un projet BMAD) ; le résidu `_bmad/` d'un commit interrompu sans verrou retombe en cas B → ré-installation possible, jamais d'impasse sur le bord AD-34.
- **Why:** règle Gilles 2026-12-27 (« un dossier non vide est un projet en cours si les sources de BMAD y sont déjà présentes ; sinon fenêtre simple de confirmation avec un bouton OK et le repo se pose à l'intérieur »). L'opérationnalisation Winston ferme deux trous d'honnêteté : le résidu de commit interrompu (fenêtre µs d'AD-31) reste ré-installable sans impasse ; un `.agents/` nu n'est pas un projet. La fenêtre de confirmation est la SEULE surface ajoutée au-delà des quatre états EXPERIENCE.md — décision Gilles explicite ; EXPERIENCE.md à synchroniser (run Sally, noté en Spine impact).
- **INV:** INV-2 (refus recoverable OU accord explicite nommé avant toute écriture dans le dossier de l'utilisateur ; cancel toujours disponible) ; non-destructivité (cas A jamais touché ; cas B remplacé uniquement sur OK explicite nommant les chemins).

## Stack

Dépendances neuves vérifiées sur crates.io le 2026-12-27 ; les pins exacts vivent dans `Cargo.lock` au build (écart consigné au plan de ticket — idiom E08 S3).

| Nom | Version vérifiée | Rôle |
|---|---|---|
| `tar` | 0.4.47 | Décodage tar du tarball — pur Rust, pas de binaire système `tar`. |
| `flate2` | 1.x (1.1.11 déjà dans l'arbre verrouillé, transitif) | Décompression gzip — promotion en dépendance directe (idiome libc/serde_json : promouvoir, n'ajouter rien de neuf). |
| `sha2` | 0.11.3 | sha256 de l'archive (verrou + diagnostic) — pur Rust. |
| `reqwest` (existant) | 0.12 + feature `rustls-tls` | HTTPS — aucun paquet de premier niveau neuf : rustls/ring/webpki arrivent en transitifs ; le delta `Cargo.lock` est consigné au plan (idiome E08 S3 « feature ajoute UN paquet transitif, écart consigné »). Le ping LAN http existant continue de fonctionner (TLS additif). |

Aucune autre dépendance : parser SKILL.md réutilisé depuis `bmad-core` ; sérialisation verrou à la main (idiome `memoire_projet::serialiser`) ; mémoire via `memoire_projet` existant.

## Spine impact and deferred

**Impact spine : aucun** — E15 est autonome (pas d'`arch-spine` parent, pas d'index de contrats programme à enregistrer ; le touchpoint GitHub est déjà tracé dans les Boundaries de l'epic). Trois notes de cohérence :

- L'[ASSUMPTION] d'AD-26 (« installation atomique — détail à confirmer au design d'epic ») est confirmée par AD-31 ; le record AD-26 peut être annoté à la livraison de l'epic (pas maintenant — un décision record se rude à la livraison, pas au design).
- Le mockup [modal-ouverture-projet.html](../../prototypes/bmad-studio-native/mockups/modal-ouverture-projet.html) ne porte pas les états d'installation (aucune occurrence « Installation » — vérifié) : il précède AD-26. La référence validée et plus récente est EXPERIENCE.md (contrat des quatre états, 2026-12-27) ; la sync du mockup est un run Sally, pas un prérequis de build.
- La fenêtre de confirmation (AD-36 cas B, décision Gilles 2026-12-27) ajoute une surface au-delà des quatre états « Installation à la création » d'EXPERIENCE.md ; EXPERIENCE.md et le comp [`modal-confirmation-dossier-non-vide.html`](../../prototypes/bmad-studio-native/mockups/modal-confirmation-dossier-non-vide.html) synchronisés par Sally le 2026-12-27 (run UX) ; copy des textes validée par Gilles le 2026-12-27. L'intégration des modules externes (Game Dev Studio, TEA, BMad Loop) est différée au [deferred-work du programme](../../program-bmastudio-cockpit/deferred-work.md) (hors périmètre par source — AD-30).

**Délégué à `bmad-build` (niveau inférieur — rien de statique ici ne le décide)** : découpe interne de `bootstrap.rs` (cœur pur vs shell I/O) ; calibrage des bornes AD-27 au premier install réel ; construction des fixtures tar.gz (le crate `tar` sait écrire — test sans fichier externe) ; pins `Cargo.lock` + delta consigné ; glu panneau (placement pixel du bouton « Réessayer » contre le comp validé) ; captures de la revue visuelle hitl (règle AGENTS.md : build lancé, fenêtre ouverte, captures avant/après consignées au plan des tickets).

**Divergence portée sans action** : `spec_lint.py` (whitelist + lint templates) absent de v7.3.0 — une installation neuve ne le pose pas ; son exécution donnerait l'erreur typée « script absent » existante. E15-REQ-08 fige la whitelist : aucun correctif dans cet epic ; à rouvrir seulement si un jour le moteur en a besoin (decision record dédié).

## Open questions

1. ~~Curation des modules~~ **TRANCHÉE 2026-12-27 par Gilles (option A)** — les 5 bundles du repo principal (30 skills), pas de sous-ensemble curé ; modules externes (Game Dev Studio, TEA, BMad Loop) hors périmètre par source (repos séparés, hors tarball v7.3.0). Consigné en AD-30.
2. ~~Lecture de « dossier non vide »~~ **TRANCHÉE 2026-12-27 par Gilles** — projet BMAD déjà présent (verrou OU `.agents/skills/`) = refus typé `EmplacementOccupe` ; dossier non vide sans projet = fenêtre de confirmation simple (OK → le payload se pose à l'intérieur ; Échap/✕ annule) ; dossier vide = direct. Consigné en AD-36 (amendé) — l'opérationnalisation Winston (résidu de commit interrompu retombé en cas B, jamais d'impasse) reste à valider au build.
3. **Calibrage des bornes AD-27** (owner : builder) — 64 Mi / 256 Mi / 20 000 entrées / timeouts : valeurs PROPOSÉES dans l'idiome AD-12, recalées au premier install réel. Fait mesuré le 2026-12-27 : tarball v7.3.0 = 3,1 Mi téléchargé en 1,9 s — la marge est volontairement large (~20×), le calibrage n'est pas urgental.