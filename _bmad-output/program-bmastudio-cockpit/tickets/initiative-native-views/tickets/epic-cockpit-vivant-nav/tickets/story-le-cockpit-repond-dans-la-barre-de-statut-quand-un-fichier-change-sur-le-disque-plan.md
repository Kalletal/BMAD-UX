---
title: 'Le cockpit répond dans la barre de statut quand un fichier change sur le disque'
type: feature
ticket: 1
created: '2026-12-19'
status: built
baseline_revision: 01e7b576291e140104d05e239a25130d8f625ae5
route: full
route_source: auto
risk: medium
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context:
  - _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md   # flux lecture live + table des crates (bmad-watch)
  - _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md                              # barre de statut 26 px contractuelle
  - _bmad-output/prototypes/bmad-studio/DESIGN.md                                         # tokens transplantés (--line, RISK…)
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E03-REQ-01, E03-REQ-02, E03-REQ-03 / INV-2, INV-3

**Problem:** Le catalogue écran est figé : le scan `.agents/skills/` n'a lieu qu'au démarrage
(E02-REQ-05) ; `bmad-watch` n'est qu'une coquille. Éditer un fichier sur disque ne change rien à
l'écran — l'app ne « respire » pas, contrat central du P2.

**Approach:** Remplir `bmad-watch` conformément au contrat du solution design : notify + debounce
300 ms, recompute complet via le scan bmad-core en snapshots vN (`{version, état complet,
horodatage}`) livrés par channel mpsc interne — jamais de diffs, lecture directe du disque.

## Boundaries & Constraints

**Always:** INV-2 — jamais de faux vert (un dot « vivant » exige une preuve ; la fraîcheur horodatée fait foi). INV-3 — le filesystem est la base : chaque snapshot est recomputé depuis le disque à chaque rafale, jamais recopié ni dérivé d'un état antérieur.

**Never:** Barre de statut basse / horodatage affiché / dot ambre « Watcher inactif » = slice E03-REQ-03 (EARS figée — pas d'anticipation dans ce plan). Tests chaos « event perdu → réparation » dédiés = slice E03-REQ-02. Rail, overlay, nav clavier = story S2. Pas de diffs incrémentaux ni de file à rejouer : la seule politique est le remplacement intégral par vN plus récent (idempotence structurelle), sans logique additive entre snapshots.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| E03-REQ-01 | HAPPY_PATH (slice 1) | App lancée sur un projet, édition d'un fichier sous `.agents/skills/` surveillé | Rafale d'events notify consolidée en UN seul recompute complet ~300 ms après le dernier event ; `Snapshot{vN+1, état complet, horodatage}` livré par le channel mpsc interne ; l'affichage montre le nouveau snapshot (édition visible à l'écran) | Pas d'erreur attendue sur chemin nominal |
| E03-REQ-01 / INV-3 | RAFALE_MULTI_EVENTS | Écritures multiples en moins de 300 ms | Un seul recompute pour toute la rafale — jamais un recompute par event ; version strictement croissante, état toujours complet (re-scan disque) | — |
| E03-REQ-01 | ERREUR_RACINE (slice 1) | `.agents/skills/` absent ou illisible au spawn du watcher | Le watcher ne plante pas ni ne panique ; le catalogue de démarrage existant reste affiché inchangé ; log explicite sur stderr — la dégradation visible est E03-REQ-03, jamais silencieuse côté logs | RootErr portée dans l'état (déjà modélisé), aucune perte d'affichage |
| E03-REQ-01 | BOOTSTRAP | Spawn du watcher avant tout event | Un snapshot vN émis au démarrage : le recompute complet initial répare un éventuel état périmé (pas de file à rejouer) | — |

</frozen-after-approval>

## Code Map

- `bmad-watch/src/lib.rs` -- coquille actuelle (doc seule) ; c'est ici que vit notify + debounce + vN.
- `bmad-watch/Cargo.toml` -- zéro dépendance aujourd'hui ; ajoute `notify`, dev-dep pour tests (`tempfile`).
- `bmad-ui/src/main.rs` -- `main()` scanne `.agents/skills/` au démarrage (L~128, garde ce scan comme v0 d'affichage immédiat) ; `BmaStudioApp.catalog: Catalog` est l'état à remplacer ; `update()` doit drainer le channel et `request_repaint`.
- `bmad-ui/Cargo.toml` -- dépendance bmad-core déjà posée ; ajoute bmad-watch (sens UI→watch autorisé, cf. solution design : canaux internes au process).
- `_bmad-output/solution-design-bmastudio-cockpit/...md` L90–139 -- contrat exact : `Snapshot{version vN, etat complet, horodatage}`, « recompute snapshot via bmad-core », idempotence par remplacement.

## Tasks & Acceptance

**Execution:**
- [x] `bmad-watch/Cargo.toml` -- ajouter `notify` (8.x ; posé en 9.0.1, cf. Implementation Notes) + dev-dep `tempfile`.
- [x] `bmad-watch/src/lib.rs` -- API générique : `Snapshot<T>{version: u64, taken_at: SystemTime, state: T}` ; `spawn(watch_dir, recompute: impl Fn()->T + Send+'static, debounce) -> Receiver<Snapshot<T>>` ; thread notify avec consolidation par fenêtre de 300 ms de quiétude (`recv_timeout`) puis recompute + envoi vN+1 ; snapshot initial au spawn ; log stderr sobre par rafale (« watch v N — M event(s) ») ; chemin absent → pas de panic, `spawn` signale l'inactivité. Tests unitaires sur les lignes de la matrice : rafale→un seul recompute (compteur dans la closure), versions croissantes complètes depuis le disque, racine absente inerte.
- [x] `bmad-ui/Cargo.toml` + `bmad-ui/src/main.rs` -- câblage minimal : spawn du watcher sur `<root>/.agents/skills` avec recompute = `scan_skills_dir` (même résolution root que `main()` existante) ; dans `update()`, drainer le receiver, remplacer `catalog` si version > courante, `ctx.request_repaint()` à chaque remplacement.

**Acceptance Criteria:**
- E03-REQ-01: WHEN un fichier surveillé change sur le disque et que l'app tourne, THEN la rafale ne déclenche qu'un recompute complet ~300 ms après quiétude et UN snapshot vN (version, état complet, horodatage) traverse le channel mpsc interne — affichage remplacé en conséquence (démo réelle : ligne/erreur ajoutée ou disparue à l'écran sans relance).
- E03-REQ-01: WHEN `.agents/skills/` est absent au démarrage, THEN le watcher reste inerte sans panic et un log stderr explicite est émis.

## Implementation Notes

- 2026-12-19 — slice E03-REQ-01 implémenté. `bmad-watch` : API générique `spawn(dir, debounce, recompute) -> Receiver<Snapshot<T>>`, snapshot vN BOOTSTRAP au spawn, consolidation par fenêtre de quiétude, logs stderr sobres par rafale. `notify` 9.0.1 posé (plan disait « 8.x » — dérive mineure de version, API identique pour l'usage).
- Décision backend : **PollWatcher** (intervalle 250 ms) au lieu du RecommendedWatcher/inotify — strace sur build réel montre que l'inotify récursif de notify 9 ne pose des watches QUE sur les répertoires : une édition du CONTENU d'un fichier existant n'émet aucun event, silencieusement. Le polling émet Create/Modify/Remove réels pour tout l'arbre ; contrat « crate notify + debounce » respecté. Budget latence : ~250 ms (détection) + 300 ms (quiétude) ≪ 1 s AC.
- Bug racine découvert et corrigé en cours de route : `Err(Timeout)` (veille normale) confondu avec la déconnexion du channel → le watcher « se suicidait » au premier délai de quiétude après bootstrap, invisible aux tests unitaires (timing chanceux). Corrigé par le branchement explicite des deux variantes ; assertion de veille prolongée ajoutée à `rafale_un_seul_recompute_…` comme régression dédiée.
- Garde-fous conservés : les events d'ACCÈS ne comptent jamais dans une rafale (`is_signal`) et une rafale sans event significatif ne recompute rien — coupe l'auto-excitation observée avec le backend inotify (le recompute ouvrait les fichiers, générant des Access qui relançaient la boucle).
- `bmad-ui` : drain direct du Receiver remplacé par **thread de réveil** — un snapshot reçu dépose une entrée en file (`Arc<Mutex<Vec<…>>>`) et arme `egui::Context::request_repaint()` immédiatement (Context Clone+Send) ; sans lui, aucune frame ne suivait un event disque en veille (constaté sur build réel : v2 livré au channel, écran figé). `update()` consomme la file par remplacement idempotent si version > courante.
- Vérification visuelle AGENTS.md faite sur build réel avec root de démo jetable hors repo (`/tmp/bmad-demo-projet`) : captures avant/après + log de rafale consignés dans `_bmad-output/evidence-e03-req01-watch-vivant/` (README inclus). La nouvelle ligne apparaît à l'écran sans relance.
- Scaffolding de debug (examples probe/rawpoll/relay, eprintln temporaires) supprimé avant remise à niveau du diff.

## Plan Change Log

## Review Triage Log

- 2026-12-19 — passe quick exécutée EN SESSION (relecture en session par l'implémentatrice elle-même, inspection à œil neuf sur le diff + contrats figés ; ce harnais n'a pas de sous-agent relecteur indépendant). Verdicts : 1 low patché, rien de high/medium. Vérifications sans finding : deadlock file/rendu (lock relarguée avant peinture), sauvegarde atomique des éditeurs rename-over (couvert par Modify+Create récursif), racine disparue en vol (event Err loggé, dégradation visible = slice REQ-03), latence budget ≤ ~550 ms ≪ AC 1 s.

| Finding | Verdict | Route | Evidence |
|---|---|---|---|
| Test rafale : la « troisième écriture » est un remove d'un fichier jamais créé — l'event sans effet visible annoncé n'est pas produit, commentaire faux | low | patch (correction directe appliquée) | `bmad-watch/src/lib.rs` bloc de rafale : `remove_file(...).ok()` sur chemin inexistant = no-op silencieux ; corrigé par write+remove réels — tests re-passent 3/3, diff réécrit |

## Design Notes

- `spawn` prend une closure de recompute (pas d'appel direct à bmad-core) : `bmad-watch` reste général (« recomput du modèle d'app », contrat solution design) et les tests pilotent le compteur d'appels sans I/O ; c'est `bmad-ui` qui passe `scan_skills_dir`.
- Debounce par fenêtre de quiétude (recv_timeout réarmé à chaque event), pas par minuterie fixe : garantit « un seul recompute après ~300 ms » même sur rafales continues, et le snapshot initial au spawn répare tout état périmé sans file.
- Le scan de démarrage existant reste tel quel (premier paint immédiat) ; les snapshots arrivent ensuite par remplacement — découper ces deux sources d'état ne se justifie pas avant la barre de statut (REQ-03).

## Verification

**Commands:**
- `cargo test -p bmad-watch` -- expected: SUCCESS — tests debounce/rafale/vN/racine-absente verts. **FAIL → PASS** le 2026-12-19 : 3/3 verts (+ suite workspace entière verte, zéro warning nouveau clippy).
- `cargo build --workspace` -- expected: SUCCESS, zéro warning nouveau dans les crates touchées. ✓ (les 6 warnings clippy existants sont du code P1 hors périmètre).

**Manual checks:**
- `cargo run --manifest-path Cargo.toml` (règle visuelle AGENTS.md) : éditer un SKILL.md sous `.agents/skills/`, constater la réponse à l'écran en < 1 s + logs de rafale ; captures avant/après consignées. ✓ fait le 2026-12-19 — preuve dans `_bmad-output/evidence-e03-req01-watch-vivant/` (README protocole, `avant-final.png` / `apres-final.png`, `log-rafale-live.txt`) : rafale externe → `[bmad-watch] v2 — 3 event(s) consolidé(s)` → nouvelle ligne à l'écran sans relance.