---
title: 'Switch Recherche web des agents au bandeau commun, éteint par défaut'
type: feature
ticket: '2'
created: '2026-12-26'
status: done
baseline_revision: 'ae0307e549281f0d25ad123dc76fceece55ce77f'
route: oneshot
route_source: auto
risk: low
review: thorough
review_source: pinned
lenses_ran: [blind-hunter, edge-case-hunter, verification-gap, intent-alignment]
review_loop_iteration: 0
followup_review_recommended: false
context:
  - bmad-ui/src/reglages.rs
  - bmad-ui/src/main.rs
  - bmad-ui/src/rail.rs
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-gated-externals/tickets/epic-mcp-stdio/decision-record-externals-p5/decision-record-externals-p5.md
warnings: []
deferred:
  - "Surface du champ URL SearXNG en Réglages — différée à décision Gilles (story : « la surface
    URL ne suit que sur décision » ; spec gelé + comp regfloat.png sans champ URL). Follow-up
    trivial si reprise : rendu inline au bandeau + tests ; persistance/miroir/identité existent
    déjà (cle_config_mcp_pince_chaque_edition pincent url_searxng). Tracé Implementation Notes."
  - "Famille BUG-01 backlog (bug-parser-config-guillemets-url-invalide) : scalaire brut vs vrai
    lecteur TOML (`#`, guillemets, sauts de ligne) — hors périmètre S2, sweep. Le round-trip app
    est pincé par url_searxng_aller_retour (identité brute + trim normalisé pincé tel quel)."
---

<intent-contract>

## Intent

**Traces:** E13-REQ-01 · INV-1, INV-2

**Problem:** Le switch contracté « Recherche web des agents » est rendu au bandeau commun (depuis
E05-REQ-06, au-dessus des onglets — tous onglets), persisté et miroité par `ConfigurerMcp` (E12 S2),
et S1 vient de lui donner son consommateur moteur — mais trois choses manquent pour que
E13-REQ-01 soit PROUVÉ : le round-trip disque de `url_searxng` n'est pincé par aucun test, deux
commentaires du code disent le FAUX (« inerte par construction jusqu'à P5 — aucun code ne lit
searxng », « le client SearXNG appartient à epic-recherche-web »), et la preuve visuelle obligatoire
(AGENTS.md + Done when épopée « captures dans le plan ») n'existe pas.

**Approach:** pincer le round-trip `url_searxng` (identité brute→brute, cas spéciaux `=`/préfixe de
chemin), mettre les commentaires à la vérité du jour (S1 consomme ; surface URL différée), puis
mener la revue visuelle complète au build réel : premier lancement en `XDG_CONFIG_HOME` neuf
(éteint par défaut, wording figé), switch visible sur les DEUX onglets, bascule → wording d'état,
redémarrage → état relu du disque — captures consignées dans ce plan. Surface du champ URL :
**différée à décision Gilles** (la story la gaste explicitement — « la surface URL ne suit que sur
décision », Notes : « l'URL vit en config app jusqu'à décision de surface » ; Done when épopée ne
nomme que le switch ; comp `regfloat.png` approuvé sans champ URL). L'interim est sanctuarisé par la
story : config app documentée (`$XDG_CONFIG_HOME/bma-studio/config.toml`), S3 l'utilise. Décision
tracée ici pour revue a posteriori — si Gilles la désapprouve, le follow-up est petit (persistance +
miroir + identité existent déjà : seul le rendu + tests manquent).

## Implementation Notes

- 2026-12-26 — POURQUOI oneshot (investigation step-02) : la chaîne complète existe déjà — rendu
  (`peindre_ligne_web` reglages.rs:756, ligne web AU-DESSUS des pilules d'onglets l.667-682 → visible
  tous onglets), défaut éteint (+test `defauts_figés_contrat`), persistance (sérialisation chaque
  frame sur divergence, main.rs:1137-1152), miroir `ConfigurerMcp { recherche_web, url_searxng }` au
  boot + à CHAQUE édition par identité `cle_config_mcp` (main.rs:649-655, 1173-1187 ; tests
  `cle_config_mcp_pince_chaque_edition` pincent switch ET url). Le diff de S2 = commentaires (vérité)
  + tests glue manquants (<100 LOC, ≤2 fichiers) + la preuve visuelle — aucun changement de
  comportement de production. Route oneshot assumée.
- 2026-12-26 — Décision URL field (mandat Gilles « choices les plus adaptés », tracée pour revue
  a posteriori) : DIFFÉRÉE à décision Gilles. Raisons : (1) la story gaste la surface — « cette story
  livre le switch contracté, la surface URL ne suit que sur décision » (AD-22 notes non lieuses,
  point laissé à sa discrétion) ; (2) le spec gelé ne contracte QUE le switch et le comp approuvé
  `regfloat.png` n'a pas de champ URL — Gilles fige étroitement les surfaces visuelles (wording figé,
  « jamais d'écran dédié ») ; étendre un comp gelé sans son décision serait le choix le moins adapté ;
  (3) S3 n'est pas bloqué : l'interim sanctuarisé par la story est la config app documentée
  (`url_searxng =` clé scalaire existante, l.292/352) — S3 (agent-mené) l'y écrit ; (4) le message de
  refus S1 « configure ton instance SearXNG » reste actionnable : recette AD-22 pt 7 + une ligne dans
  LE fichier documenté du contrat. La décision d'inclure le champ inline minimal reste ouverte —
  follow-up trivial si Gilles la prend (miroir/persistance/identité pincent déjà `url_searxng`).
- 2026-12-26 — Interaction bug backlog `bug-parser-config-guillemets-url-invalide` (P2) VÉRIFIÉE :
  le serializer écrit `url_searxng` BRUT (l.292) et le parser le lit littéral (l.352) → round-trip
  app = identité, NON impacté par l'asymétrie guillemets (qui concerne les configs ÉCRITES entre
  guillemets à la main — BUG-01 du backlog, correctif séparé sous sweep). Pas de correctif sous S2.

- 2026-12-26 — REVUE VISUELLE MENÉE AU TERME (AGENTS.md, obligation épopée) : app `target/debug/bmad-ui` lancée en
  `XDG_CONFIG_HOME=/tmp/e13-s2-vcfg` neuf (config jamais touchée hors dossier temp), captures png via
  `screenshot_file_path` uniquement (recette AGENTS.md), clics via helper `/tmp/cu.sh`. Séquence consignée dans
  `_bmad-output/evidence-e13-s2-switch-web/` : `00` premier lancement cockpit ; `01` + zoom Réglages ouvert —
  switch ÉTEINT au bandeau commun AU-DESSUS des onglets, wording figé 2026-12-21 vérifié au pixel (« RECHERCHE WEB
  DES AGENTS », « Éteint — zéro recherche émise, le modèle joue sans web. », « Moteur libre compatible SearXNG ·
  aucune clé API requise ») ; `02` onglet « Serveurs MCP » — même ligne web visible (bandeau commun confirmé tous
  onglets) ; `03` + zoom clic switch → bleu/Activé, « Activé — les agents peuvent chercher sur le web (SearXNG,
  sans clé). », et `/tmp/e13-s2-vcfg/bma-studio/config.toml` écrite par l'app avec `searxng = 1` (+ `url_searxng`
  vide, miroir complet) ; `04` + zoom app tuée puis relancée MÊME XDG_CONFIG_HOME → switch relu ACTIVÉ (INV-3).
  Écart constaté : premier clic switch à la bordure gauche de la pilule (x=190 natif) → no-op ; re-recadrage au
  pixel (pilule x≈185-250) puis clic centre (215,122) → bascule immédiate. Aucun autre écart visuel : wording,
  couleurs, placement conformes au comp gelé `regfloat.png`. App tuée en fin de revue — aucun watcher laissé.

## Plan Change Log

- 2026-12-26 — Note précision round-trip (triage BH1) : « le round-trip DISQUE de url_searxng n'est
  pincé par aucun test » était imprécis au plan-time — un round-trip MÉMOIRE simple existait déjà
  (`serveurs_mcp_persistance_aller_retour`, reglages.rs:2659, `http://192.168.1.9:8080`) ; la
  couche disque est clé-agnostique (fs::write/read_to_string du fichier ENTIER, reglages.rs:394/405)
  → aucune asymétrie I/O propre à url_searxng ne peut exister. Le test S2 pince les CAS SPÉCIAUX
  (`=`, préfixe, vide) + second `=` + trim normalisé (patch G1).
- 2026-12-26 — Note onglets (triage IA-c) : la story énumère « (Serveur d'inférence, MCP,
  Compactage) » dans sa ligne de verify — la surface réelle est DEUX onglets (« Serveur d'inférence »
  + « Serveurs MCP », `peindre_onglets`) ; « Compactage » est une SECTION du premier onglet. La revue
  visuelle couvre les deux onglets réels (captures 01/02). Inacité de raffinage (Sofia) notée pour la
  rétro E13 — story refined laissée intacte hors refactor.

## Review Triage Log

### 2026-12-26 — Review pass (thorough, 4 lentes Bionic indépendantes : `ad74f5f5` blind-hunter, `038cb41b` edge-case-hunter, `798e0fb1` verification-gap, `8c990b3b` intent-alignment)
- verdicts: 15 findings — high 0, medium 0, low 8, false 7, maybe-false 0
- findings:
  - `[low]` `[patch]` BH1 — « round-trip disque non pincé par AUCUN test » : inacité de formulation au plan-time — round-trip MÉMOIRE simple déjà pincé (`serveurs_mcp_persistance_aller_retour` reglages.rs:2659) ; couche disque clé-agnostique (fichier entier, reglages.rs:394/405) → pas d'asymétrie I/O propre à la clé possible — FIXÉ : note de précision au Plan Change Log + cas spéciaux pincés par G1.
  - `[low]` `[patch]` BH2+EC1 (groupé G1) — test « identité » pincé seulement sur entrées propres : parser TRIME (reglages.rs:315-316), serializer mono-ligne ; second `=`, espaces, `#`/guillemets/sauts de ligne non couverts — FIXÉ : cas second `=` (identité) + espaces en tête/queue (trim normalisé pincé TEL QUEL, jamais prétendu identité) ; `#`/guillemets/sauts de ligne LAISSÉS à la famille BUG-01 (scalaire brut vs vrai lecteur TOML — backlog, sweep) et tracés au commentaire du test + frontmatter `deferred:`.
  - `[false]` `[reject]` BH3 — « acceptance promet un test glue absent du diff » : PAS un défaut — les glue tests nommés par l'acceptance existent : miroir bascule `cle_config_mcp_pince_chaque_edition` (main.rs:804-836, cité au plan) + round-trip url ajouté par le slice + capture fichier config (revue visuelle 03) ; l'acceptation est satisfaite collectivement.
  - `[false]` `[reject]` BH4 — « dossier evidence non nommé au plan » : résolu post-diff dans la même run — chemin `_bmad-output/evidence-e13-s2-switch-web/` + séquence datée 00→04 consignés au Plan (revue visuelle menée au terme, AGENTS.md).
  - `[low]` `[patch]` BH5 — différé surface URL absent du frontmatter machine-readable — FIXÉ : entrée `deferred:` (surface URL + famille BUG-01) avec follow-up trivial tracé.
  - `[low]` `[patch]` BH6 — `context:` omet rail.rs modifié par le diff — FIXÉ : rail.rs ajouté au context.
  - `[low]` `[patch]` BH7 — « zéro warning » asserted sans mécanisme de vérification — FIXÉ : Verification précise le comptage des lignes `warning` de la sortie cargo (attendu 0, consigné au Auto Run Result) ; `-D warnings` écarté (dep-warnings hors périmètre).
  - `[low]` `[patch]` BH8 — coquille « aucune état intermédiaire » dans la ligne EARS INV-2 — FIXÉ : « aucun état ».
  - `[false]` `[reject]` BH9 — « métadonnées lifecycle périmées (ready-for-dev, lenses_ran []) » : PAS un défaut — état transitoire AU DIFF (plan pré-implémentation) ; champs avancés post-diff selon le workflow (status in-progress, lenses_ran renseigné, review_loop_iteration 0 = première passe).
  - `[false]` `[reject]` BH10 — « commentaire UI embarque sémantique moteur » : PAS un défaut — idiome du dépôt (citations file:line partout) ; le commentaire cite déjà `bmad-engine/src/searxng.rs` ; recopie mineure assumée au commentaire de champ.
  - `[false]` `[reject]` BH11 — « wording figé invérifiable depuis le diff » : résolu post-diff — revue visuelle au pixel (captures 01/03 + zooms) a pincé les trois chaines de wording contre le contrat gelé 2026-12-21 ; plan cite `peindre_ligne_web` (reglages.rs:756).
  - `[false]` `[reject]` IA-a — « le test ajouté couvre la surface dé-contractée, les glue cases nommés reposent sur l'existant » : PAS un écart — confusion surface/trace : la surface dé-contractée est le CHAMP URL en Réglages, pas la persistance `url_searxng` (AD-22 pt 3 replié mot pour mot dans la story) ; les cases bascule/relu-disque sont pincés par les tests existants cités au plan.
  - `[false]` `[reject]` IA-b — « revue visuelle planifiée mais non evidencée dans l'artefact » : résolu post-diff — revue menée au terme (captures datées + dossier evidence + note plan) ; le diff est un instantané antérieur à la preuve.
  - `[low]` `[patch]` IA-c — dérive de nombre d'onglets : story énumère trois onglets, surface réelle = deux (Compactage = section du premier) — FIXÉ par note au Plan Change Log (revue visuelle couvre les deux onglets réels) ; inacité de raffinage notée pour la rétro E13, story refined intacte.
  - `[—]` `[reject]` VG — verification-gap : « No verification gaps found. » (clean line, pré-vérifié par la lente) — rien à trier.
- groupes patch : G1 test (BH2+EC1), G2 frontmatter (BH5+BH6), G3 wording/vérification (BH1 note+BH7+BH8), G4 note onglets (IA-c). Patchés soi-même (route oneshot).
- re-vérif post-patch : voir Verification + Auto Run Result.

## Verification

**Commands:**
- `cargo test -p bmad-ui` -- expected: verts (baseline + nouveau round-trip `url_searxng`)
- `cargo build --workspace` -- expected: exit 0 et zéro warning — vérifié en comptant les lignes
  `warning` de la sortie cargo (attendu : 0), nombre consigné au Auto Run Result (pas de
  `RUSTFLAGS=-D warnings` : clippier/dep-warnings hors périmètre du slice).

**Manual checks (revue visuelle OBLIGATOIRE — AGENTS.md, code qui affiche de l'UI) :**
- Build réel lancé (`cargo run` workspace), fenêtre Réglages ouverte pendant la vérification ;
  captures **png via `screenshot_file_path`** (recette AGENTS.md), helper `/tmp/cu-helper.py`+`/tmp/cu.sh`.
- Premier lancement : `XDG_CONFIG_HOME` neuf (dossier temp) → switch ÉTEINT par défaut au bandeau
  commun, wording figé 2026-12-21 (« RECHERCHE WEB DES AGENTS », « Éteint — zéro recherche émise… »),
  capture.
- Visibilité tous onglets : capture onglet « Serveur d'inférence » + onglet « Serveurs MCP » (ligne web
  au-dessus des pilules dans les deux cas).
- Bascule (geste explicite, clic via helper) : wording « Activé — les agents peuvent chercher sur le
  web (SearXNG, sans clé). », capture ; config disque écrite (`searxng = 1`), capture ledger/fichier.
- Redémarrage app : état relu du disque (switch toujours Activé — persistance INV-3/E05-REQ-07),
  capture. Zéro émission tant que pas de geste : garanti moteur (tests S1) — ici on capture l'état.
- Captures référencées dans ce plan (Done when épopée : « captures dans le plan ») + dossier evidence.
- Si la revue visuelle bute sur l'environnement : INSISTER selon le mandat (recettes alternatives,
  re-probes) ; seul cas autorisé sans elle = l'énoncer explicitement ici — jamais en silence.

**Acceptance (EARS) :**
- E13-REQ-01: WHEN l'app est lancée sans config préalable, the system shall afficher le switch éteint
  au bandeau commun, visible sur chaque onglet, wording figé — prouvé par captures datées.
- E13-REQ-01: WHEN l'utilisateur bascule le switch, the system shall persister `searxng = 1` ET miroiter
  l'état COMPLET au moteur par `ConfigurerMcp` — prouvé par test glue + capture fichier config.
- INV-2: WHEN l'app relit la config au redémarrage, the system shall afficher l'état réel persisté —
  aucune divergence switch/moteur (miroir à chaque édition), aucun état intermédiaire deviné.
- Régression: WHEN `cargo test -p bmad-ui` et `cargo build --workspace` tournent, the system shall rester
  vert/zéro warning et les onglets existants intacts (captures avant/après).
## Auto Run Result

- Status: built
- Route: oneshot — aucun changement de comportement de production (commentaires de vérité + test
  round-trip `url_searxng` + preuve visuelle) ; chaîne runtime préexistante (E05/E12) vérifiée existante
  par les lentes avant conclusion.
- Implémentation : commits `105a4cc` + `43fdb5e` (commentaires + test glue) ; patchs revue G1-G4
  (test second `=` + trim normalisé, frontmatter `deferred:`/context, wording/vérification, note
  onglets) — commit de finalisation ci-dessous.
- Revue thorough step-04 : 4 lentes Bionic indépendantes (`ad74f5f5` blind-hunter, `038cb41b`
  edge-case-hunter, `798e0fb1` verification-gap clean, `8c990b3b` intent-alignment) — 15 findings :
  high 0 / medium 0 / low 8 / false 7 ; triage complet au Review Triage Log ; patchés soi-même
  (route oneshot) ; pas de loopback (`review_loop_iteration: 0`).
- Revue visuelle OBLIGATOIRE (AGENTS.md + Done when épopée) : MENÉE AU TERME — captures datées
  `_bmad-output/evidence-e13-s2-switch-web/` 00→04 + zooms ; wording figé 2026-12-21 pincé au pixel
  sur les deux états ; switch visible au bandeau commun au-dessus des DEUX onglets réels ; bascule →
  `searxng = 1` écrit par l'app ; relance même `XDG_CONFIG_HOME` → relu Activé (INV-3) ; un écart de
  clic consigné (bordure pilule → no-op, re-recadrage pixel) ; app tuée, aucun watcher laissé.
- Vérification : `cargo test --workspace` → **450 passed / 0 failed** (baseline 450 intacte, cas
  ajoutés dans le test existant) ; `cargo build --workspace` → exit 0 ; lignes `warning` comptées :
  **0**.
- Dérrés tracés (frontmatter `deferred:`) : surface champ URL SearXNG → décision Gilles (follow-up
  trivial si reprise : rendu + tests, persistance/miroir/identité existants) ; famille BUG-01
  (scalaire brut vs vrai lecteur TOML : `#`, guillemets, sauts de ligne) → sweep backlog.
- followup_review_recommended: false — aucun risque résiduel nommé au-delà des dérrés tracés ci-dessus.
- Board — mark done sous mandat : statut final du workflow = `built` (ligne Status ci-dessus) ; marqué
  `done` sur le board sous le mandat global Gilles 2026-12-26 (« enchaîne toutes les story… jusqu'à la
  fin, ne me pose aucune question ») — revue thorough passée + vérification verte 450/0 + revue visuelle
  au terme ; validation a posteriori disponible pour Gilles (décision d'orchestration n°3 du handoff).
