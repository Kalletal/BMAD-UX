---
title: 'Le cockpit répond dans la barre de statut quand un fichier change sur le disque — slice E03-REQ-03 (fraîcheur + dégradation visibles)'
type: feature
ticket: 1
created: '2026-12-19'
status: built
baseline_revision: b3c2c8a
route: full
route_source: auto
risk: medium
review: quick
review_source: pinned
lenses_ran: [quick, quick-slice-req02, quick-slice-req03]
review_loop_iteration: 0
context:
  - _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md   # flux lecture live + table des crates (bmad-watch)
  - _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md                              # barre de statut 26 px contractuelle
  - _bmad-output/prototypes/bmad-studio-native/mockups/dashboard-native.html              # comp `.statusbar`/.sdot/.key — tokens exacts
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

**Slice E03-REQ-03 — périmètre ajouté 2026-12-19 (demande explicite Gilles, « continue sur E03-REQ-03 »).**
La barre de statut basse 26 px est livrée dans ce slice : à gauche le dot watcher + la fraîcheur horodatée des données affichées ; à droite les chips raccourcis `Ctrl K` · `Ctrl B`, puis `Esc`, TOUJOURS visibles mais non câblés (câblage = story S2 / E03-REQ-06 — contrat EXPERIENCE.md « idioome outil pro »). Dégradation honnête (INV-2) : dot ambre (`--yellow-risk`) + horodatage des données affichées dès que la chaîne casse — watcher jamais armé au démarrage, racine morte, ou erreur isolée dans les données. **Décision OQ1 (Gilles, 2026-12-19) : option (b)** — differentiation honnête. Chaînes figées du slice : watcher jamais armé / surveillance réellement morte → « Watcher inactif — données du {HH:MM:SS} » (littéral EARS) ; watcher vivant mais ≥ 1 artefact illisible dans l'état affiché → dot ambre + « {n} artefact(s) illisible(s) — données du {HH:MM:SS} » (singulier : « 1 artefact illisible — … »), jamais le mot « inactif » ; snapshot RootErr live (racine morte en vol) → « Projet illisible — données du {HH:MM:SS} ». Un faux statut est interdit dans tous les cas (INV-2).

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| E03-REQ-03 | FRAÎCHEUR_NOMINALE (slice 3) | App lancée, watcher armé, tout va bien ; puis rafale live appliquée | Barre de statut basse 26 px : dot vert (`--green`, comp `.sdot`) + horodatage des données affichées qui AVANCE au chaque snapshot vN appliqué (« données du {heure} » — jamais un libellé sans preuve) | — |
| E03-REQ-03 / INV-2 | WATCHER_INACTIF (slice 3) | `.agents/skills/` absent ou illisible au démarrage → `spawn` retourne None | Dot ambre + « Watcher inactif — données du {timestamp} » (chaîne littérale EARS) ; l'horodatage porte l'instant du scan de boot dont les données affichées proviennent — aucun faux vert possible | Le catalogue affiche déjà « Catalogue indisponible » (E02-REQ-05) : chrome intact, aucune panic |
| E03-REQ-03 / INV-2 | ERREUR_ISOLÉE_DANS LES DONNÉES (slice 3) | Snapshot vN appliqué dont l'état porte des entrées en erreur de parse, ou RootErr live | Dot ambre + horodatage toujours affiché ; wording différencié honnête (décision OQ1-b ci-dessus) : « {n} artefact(s) illisible(s) — données du {t} » / « Projet illisible — … » — jamais le mot « inactif » sur watcher vivant | La ligne d'erreur typée par artefact reste affichée (OQ2 slice 5 inchangé) |
| E03-REQ-04..06 | OUT_OF_SCOPE_RAILS_CHIPS | Rail 64 px, câblage clavier Ctrl+K/Ctrl+B/Esc, focus ring | Non touchés par ce slice — chips dessinées mais inertes ; rail hors périmètre (S2) | — |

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

**Slice E03-REQ-02 — Remplacement idempotent + réparation (Execution):**
- [x] `bmad-watch/src/lib.rs` -- tests chaos dédiés « event perdu → réparation » (la seule livraison de ce slice ; la mécanique de remplacement existe déjà depuis REQ-01, zéro code de production attendu) : (a) INTERRUPTION — spawn → snapshot v1 reçu, Receiver dropé (watcher interrompu), éditions disque pendant l'arrêt, re-spawn → le BOOTSTRAP du nouveau watcher délivre l'état COMPLET relu du disque courant, aucun état périmé ne persiste ; (b) SNAPSHOT PÉRIMÉ IGNORÉ — consumer qui retient plusieurs rafales sans les consommer (affichage figé simulé), drain tardif du dernier vN : state == listing disque courant intégral, versions strictement croissantes, remplacement intégral sans file ni replay de diffs (idempotence structurelle INV-3) — DONE 2026-12-19 : `reparation_complete_apres_interruption_relanche` + `drain_tardif_remplace_par_le_dernier_vn_integral`, 5/5 verts.
- [x] `bmad-ui/src/main.rs` -- AUCUNE modification attendue : vérifier par lecture que le drain dans `update()` ne remplace `catalog` que si `version > catalog_version` et prend l'état ENTIER du snapshot (recompute intégral only — ligne « revue du code » de la matrice story) ; toute divergence découverte ici est un finding, pas une modification silencieuse — DONE 2026-12-19 : vérifié par lecture (drain L283–297), conforme au contrat, zéro modification.
- [x] Vérification visuelle AGENTS.md sur build réel avec root de démo jetable hors repo : scénario chaos interruption/relance (quitter l'app, éditer un SKILL.md au shell pendant l'arrêt, relancer → état courant affiché immédiatement via v1 bootstrap) + re-capture du live nominal ; captures avant/après et log consignés dans `_bmad-output/evidence-e03-req02-reparation-evenements-perdus/` (README protocole inclus) — DONE 2026-12-19 : builds réels lancés, chaos interruption/relance prouvé à l'écran + live nominal re-capturé.

**Acceptance Criteria (slice E03-REQ-02):**
- E03-REQ-02: WHEN le snapshot vN suivant arrive, THEN il remplace l'état affiché — prouvé par test consumer : après rafales non consommées puis drain tardif, l'affichage porte l'état COMPLET du dernier vN (relu du disque à la prise), sans rattrapage par diffs ni replay de file.
- E03-REQ-02: IF un event est perdu ou la surveillance interrompue, THEN le recompute complet suivant répare l'affichage sur la vérité disque courante — prouvé par test chaos : éditions effectuées pendant l'arrêt du watcher sont présentes dès le BOOTSTRAP du watcher relancé ; et démontré sur build réel (captures avant/après consignées, règle AGENTS.md).

**Slice E03-REQ-03 — Fraîcheur et dégradation visibles (Execution):**
- [x] `bmad-ui/src/main.rs` -- état de fraîcheur : capturer l'instant du scan de boot (`SystemTime`) ; stocker côté app « watcher armé » (le `Option<Receiver>` de `spawn`) + le dernier horodatage appliqué (mis à jour au drain quand un vN remplace le catalogue) — la donnée affichée porte toujours un horodatage honnête, même avant le premier snapshot.
- [x] `bmad-ui/src/main.rs` -- barre de statut basse 26 px (`TopBottomPanel::bottom`, frame SOFT + bordure haute `--line` tracée à la main comme la titlebar) : à gauche dot 7 px (vert `--green #7ECF8E` sain / ambre `RISK #E5C07B` dégradé) + texte fraîcheur en MUTED (`--muted #9AA3B2`, ~10.5 pt) ; dégradation = chaînes de la décision OQ1-b (inactif littéral EARS / artefacts illisibles / projet illisible) ; à droite chips `.key` (fond P2, bordure LINE, radius 6, texte MUTED) `Ctrl K` · `Ctrl B`, puis `Esc` — dessinées, inertes (S2).
- [x] `bmad-ui/src/main.rs` -- formatage horodatage local HH:MM:SS de l'instant des données (mécanisme au Design Notes ; pas de dépendance nouvelle si possible).
- [x] Vérification visuelle AGENTS.md sur build réel : capture barre verte + fraîcheur qui avance après édition disque, puis scénario dégradation (root jetable sans `.agents/skills/` → ambre littéral EARS) — captures avant/après consignées dans `_bmad-output/evidence-e03-req03-barre-statut-fraicheur/` — DONE 2026-12-19 : 4 captures (nominal vert, live après édition, erreur isolée ambre OQ1-b, watcher inactif littéral) + README protocole + logs watch.

**Acceptance Criteria (slice E03-REQ-03):**
- E03-REQ-03: WHEN des données sont affichées, THEN la barre de statut 26 px porte leur horodatage — l'horodatage affiché est celui du snapshot vN appliqué et avance à chaque rafale live (démo build réel < 1 s après édition).
- E03-REQ-03: IF le watcher est inactif (racine absente au démarrage), THEN dot ambre + « Watcher inactif — données du {timestamp} » avec l'horodatage des données réellement affichées (INV-2, aucun faux vert) ; erreur isolée dans les données → dot ambre + horodatage avec wording différencié honnête (décision OQ1-b figée ci-dessus), jamais « inactif » sur watcher vivant.

## Implementation Notes

- 2026-12-19 — slice E03-REQ-03 implémentée dans `bmad-ui/src/main.rs` (+ `libc = "0.2"` direct, déjà verrouillé). État : `watcher_armed` (depuis `Option<Receiver>` de spawn) + `data_taken_at` (scan de boot puis `taken_at` du snapshot APPLIQUÉ au drain — la fraîcheur affichée est celle des données réellement à l'écran) ; logique PURE `statut_barre`/`libelle_statut` testée sur les 4 états OQ1-b + forme HH:MM:SS (5 tests unitaires `bmad-ui`, verts) ; rendu `draw_status_bar` (comp `.statusbar` : SOFT, bordure LINE haute tracée à la main depuis screen_rect — fenêtre frameless ; motif titlebar) + chips `.key` dessinées inertes. Zéro warning clippy nouveau (les 6 existants = code P1 hors périmètre). Vérification visuelle AGENTS.md sur builds réels avec roots jetables `/tmp/bmad-demo-req03{,-absent}` : les trois états prouvés à l'écran — vert « Watcher actif — données du … » dont la fraîcheur avance en live (17:56:44 → 17:57:03 sur rafale v2), ambre « 1 artefact illisible — … » (jamais « inactif » sur watcher vivant, ligne d'erreur typée conservée), ambre littéral EARS « Watcher inactif — données du … » sur racine absente ; preuves + README dans `_bmad-output/evidence-e03-req03-barre-statut-fraicheur/`.

- 2026-12-19 — slice E03-REQ-02 implémentée. Zéro code de production touché (constat du plan confirmé) : la réparation repose déjà sur l'architecture sans file ni diffs. Deux tests chaos dédiés ajoutés à `bmad-watch` :
  - INTERRUPTION/relance : Receiver dropé → éditions disque pendant l'arrêt → re-spawn, le BOOTSTRAP v1 de la nouvelle série délivre l'état COMPLET relu du disque (les séries de versions repartent à v1 par cycle — l'idempotence porte sur le contenu intégral, pas un compteur global ; documenté dans le test).
  - Drain tardif : trois rafales isolées par quiétude non consommées puis remplacées avec la politique du produit (`version > appliquée`, état ENTIER) → vérité disque courante entière ; chaque snapshot intermédiaire vérifié comme état complet à sa prise (v2 = listing après une seule écriture), versions strictement croissantes, exactement 4 recomputes (bootstrap + 3).
- Vérification visuelle AGENTS.md faite sur build réel avec root jetable `/tmp/bmad-demo-req02` : cycle 1 alpha seul → app quittée, skill-beta créé au shell pendant l'arrêt → relance affiche beta immédiatement via v1 bootstrap ; puis skill-gamma créé en pleine vie → ligne apparue sans relance (`v2 — 3 event(s) consolidé(s)`). Preuves + README dans `_bmad-output/evidence-e03-req02-reparation-evenements-perdus/`.
- Note : les SKILL.md du root de démo n'ont pas de champ `description`, d'où des lignes d'erreur typées à l'écran (comportement E02-REQ-04/05 hors périmètre) — seuls nom et nombre de lignes font foi, prévenu dans le README.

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

Passe quick slice E03-REQ-02 (2026-12-19) : EN SESSION ce harnais n'a pas de sous-agent relecteur indépendant (même limitation que la passe REQ-01 consignée ci-dessus). Relecture à œil neuf du diff `/tmp/bmad-e03req02-change.diff` contre les contrats figés et l'AC slice. **Aucun finding** — rien de high/medium/low à logger. Vérifications sans finding : (a) isolation des séries entre cycles d'interruption (channels + compteurs séparés, le thread de la série 1 meurt au send échoué sans impact sur rx2) ; (b) marge temporelle du test drain (quiétude 850 ms > budget détection+délivrance ~550 ms, même style que la suite existante, 5/5 verts avec marge réelle 2,75 s) ; (c) preuve visuelle concordante capture↔logs↔tests (3 lignes attendues = 3 capturées, v1 bootstrap après interruption, v2 live sans relance) ; (d) drain `update()` inchangé et conforme (`version >` + état entier) — la ligne « revue du code » de la matrice story est satisfaite.

Passe quick slice E03-REQ-03 (2026-12-19) : EN SESSION ce harnais n'a pas de sous-agent relecteur indépendant (même limitation que les passes REQ-01/02). Relecture à œil neuf du diff `/tmp/bmad-e03req03-review.diff` contre les contrats figés (comp `.statusbar` du mockup, EXPERIENCE.md, décision OQ1-b) et l'AC slice. **Aucun finding** — rien de high/medium/low à logger. Vérifications sans finding : (a) fraîcheur = `taken_at` du snapshot APPLIQUÉ uniquement (`version >` + même bloc que le remplacement catalogue — pas d'horloge déconnectée, INV-2/INV-3 respectées ; prouvé en live 17:56:44 → 17:57:03) ; (b) priorité Inactif sur données saines : sans surveillance armée il n'y a jamais eu de snapshot — aucun faux vert possible quel que soit le catalogue boot (test dédié + capture 04) ; (c) wording OQ1-b exact aux trois cas figés, « inactif » absent des chemins dégradés vivant (tests dédiés + captures 03/04) ; (d) chips inertes : `Sense::hover()` seul, aucun câblage clavier introduit — E03-REQ-06 intact pour S2 ; ordre visuel `Ctrl K` · `Ctrl B`, puis `Esc` conforme EXPERIENCE (captures) ; (e) layout : panneau bottom enregistré avant CentralPanel → surface catalogue redimensionnée sans toucher au code scroll (captures 01–04, rows identiques + seul l'ajout live attendu) ; bordure haute tracée depuis screen_rect (fenêtre frameless mono-viewport — le motif titlebar utilisait available_rect appelé en premier, non réutilisable ici, écart documenté) ; (f) `heure_locale` : buffer tm zeroed conforme au contrat C, garde sur retour nul, forme HH:MM:SS testée indépendamment du fuseau ; libc déjà verrouillé — zéro nouvelle compilation.

## Design Notes

- `spawn` prend une closure de recompute (pas d'appel direct à bmad-core) : `bmad-watch` reste général (« recomput du modèle d'app », contrat solution design) et les tests pilotent le compteur d'appels sans I/O ; c'est `bmad-ui` qui passe `scan_skills_dir`.
- Debounce par fenêtre de quiétude (recv_timeout réarmé à chaque event), pas par minuterie fixe : garantit « un seul recompute après ~300 ms » même sur rafales continues, et le snapshot initial au spawn répare tout état périmé sans file.
- Le scan de démarrage existant reste tel quel (premier paint immédiat) ; les snapshots arrivent ensuite par remplacement — découper ces deux sources d'état ne se justifie pas avant la barre de statut (REQ-03).

Slice E03-REQ-03 :

- Dot VERT quand sain : le comp `.sdot` du mockup porte `var(--green)` et DESIGN.md mappe green = « done / available » ; un watcher armé qui délivre des snapshots a sa preuve — INV-2 satisfaite. Libellé sain : « Watcher actif — données du {HH:MM:SS} » (comp v1 + horodatage exigé par l'AC).
- Horodatage local HH:MM:SS sans chrono/jiff : `SystemTime` → epoch secondes, puis `libc::localtime_r` (dépendance directe `libc`, déjà dans Cargo.lock via winit/x11 — zéro coût de compilation) ; ~20 lignes formatées à la main. Alternative écartée : UTC affiché tel quel (trompeur en cockpit FR).
- Géométrie comp `.statusbar` : 26 px exacts, padding horizontal 14 px, gap 8 px, fond SOFT, bordure haute 1 px LINE tracée à la main depuis `ui.ctx().available_rect()` (même pattern que la titlebar) ; texte ~10.5 pt MUTED (#9AA3B2 — nouveau token transposé) ; dot disque plein 7 px (`circle_filled`). Chips `.key` : pilule radius 6, fond P2 (gradient p2→#1a1d25 du comp aplati — approximation documentée comme le halo/ombre), stroke LINE, texte MUTED ~9.5 pt ; ordre `Ctrl K`, `Ctrl B`, puis `Esc`.
- Erreur isolée = dégradation : `entries.iter().any(|e| e.result.is_err())` sur l'état affiché + `Catalog::RootErr` → ambre ; le retour au vert ne vient que d'un snapshot meilleur (réparation REQ-02, pas de timer).
- Un seul `TopBottomPanel::bottom("statusbar")`, rendu depuis `update()` juste après la titlebar : le CentralPanel prend le restant automatiquement — aucun changement dans le code scroll/catalogue.

## Verification

**Commands:**
- `cargo test -p bmad-ui -p bmad-watch` -- expected: SUCCESS — suite bmad-watch 5/5 (REQ-01/02 inchangés) + 5 tests unitaires statut/fraîcheur du slice 3. ✓ re-passé le 2026-12-19 : **tous verts**.
- `cargo test -p bmad-watch` -- expected: SUCCESS — tests debounce/rafale/vN/racine-absente verts + 2 tests chaos REQ-02. ✓ re-passé le 2026-12-19 (slice E03-REQ-02) : **5/5 verts**, suite workspace entière verte.
- `cargo build --workspace` -- expected: SUCCESS, zéro warning nouveau dans les crates touchées. ✓ (les 6 warnings clippy existants sont du code P1 hors périmètre).

**Manual checks:**
- `cargo run --manifest-path Cargo.toml` (règle visuelle AGENTS.md) : éditer un SKILL.md sous `.agents/skills/`, constater la réponse à l'écran en < 1 s + logs de rafale ; captures avant/après consignées. ✓ fait le 2026-12-19 — preuve dans `_bmad-output/evidence-e03-req01-watch-vivant/` (README protocole, `avant-final.png` / `apres-final.png`, `log-rafale-live.txt`) : rafale externe → `[bmad-watch] v2 — 3 event(s) consolidé(s)` → nouvelle ligne à l'écran sans relance.
- Scénario chaos AGENTS.md slice E03-REQ-02 (build réel, root jetable hors repo) : ✓ fait le 2026-12-19 — preuve dans `_bmad-output/evidence-e03-req02-reparation-evenements-perdus/` (README protocole, 3 captures + logs des deux cycles) : interruption → éditions pendant l'arrêt → relance répare via v1 bootstrap affiché immédiatement ; puis édition en pleine vie → remplacement idempotent à l'écran sans relance.