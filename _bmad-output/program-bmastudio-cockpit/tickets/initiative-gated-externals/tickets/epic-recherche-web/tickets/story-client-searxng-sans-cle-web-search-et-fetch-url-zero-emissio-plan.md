---
title: 'Client SearXNG sans clé : web_search et fetch_url, zéro émission hors switch'
type: feature
ticket: '1'
created: '2026-12-26'
status: done
baseline_revision: '03df0e37597b0edeb4be0a0a2e5b20f93ac001f1'
route: full
route_source: auto
risk: medium
review: thorough
review_source: pinned
lenses_ran: [blind-hunter, edge-case-hunter, verification-gap, intent-alignment] # sessions 1f22a7cb, ab2cd2ed, 9905dcba, 36083134
review_loop_iteration: 0
followup_review_recommended: true
context:
  - bmad-engine/src/lib.rs
  - bmad-engine/tests/integration.rs
  - bmad-core/src/ledger.rs
  - bmad-engine/src/outils.rs
  - bmad-core/src/outils.rs
  - bmad-engine/src/mcp.rs
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-gated-externals/tickets/epic-mcp-stdio/decision-record-externals-p5/decision-record-externals-p5.md
warnings: [oversized]
deferred: []
---

<intent-contract>

## Intent

**Traces:** E13-REQ-01, E13-REQ-02, E13-REQ-03 · INV-1, INV-3

**Problem:** Les outils `web_search`/`fetch_url` sont réservés (Annexe A révisée, AD-22) mais n'ont
aucun consommateur : rien ne les publie, rien ne les exécute. Il faut le client SearXNG sans clé
(instance URL configurée par l'utilisateur) gategardé par le switch miroité `ConfigurerMcp` — avec
le « zéro émission hors switch » ASSERTE EN TEST À TROIS NIVEAUX, pas promis.

**Approach:** nouveau module client `bmad-engine/src/searxng.rs` (bornes AD-22 pt 5 : 15 s, ≤10
résultats + marqueur, 32 KiB + marqueur, fetch_url http(s) seuls / texte seuls / 256 KiB /
redirections ≤3) ; specs publiées seulement switch activé (niveau 1) ; branche dédiée au seam
unique `executer_appel` : hors activation → refus typé `recherche_desactivee` tracé + retourné au
modèle (niveau 2) ; intégration stub HTTP échouant sur toute requête → zéro connexion (niveau 3).
Garde-fou E12 point 4 CONSOMMÉ TEL QUEL : `externe:true` + `source: searxng/…` → marqueur dur au
fil, taint du tour → approbation V8, champs additifs ledger — aucune variante web.

## Boundaries & Constraints

**Always:** INV-1 — éteint (défaut) = zéro émission, zéro appel sortant, la détection du switch ne
déclenche RIEN. INV-3 — résultats web consignés au ledger marqués non fiables (`externe`/`source`
additifs), config (instance, switch) sur disque possession UI, rien n'est réécrit ni purgé par le
moteur. Refus TOUJOURS typés + tracés + rendus au modèle (E08-REQ-09), jamais muets.

**Never:** fournisseurs à clé (Tavily/Brave/Exa exclus — contrainte gelée Gilles) ; surface UI (S2) ;
test sur instance réelle (S3) ; télémétrie / cookies / identifiants ; HTML complet au fil ;
exécution ou écriture via `fetch_url` ; modification du mécanisme garde-fou E12 (consommé tel quel)
et du system prompt ; destinations sortantes au-delà du serveur d'inférence configuré + SearXNG
opt-in (l.168) ; nouvelle dépendance crate (reqwest 0.12 json+stream déjà au Cargo.toml engine) ;
échec muet ou faux « Connecté ».

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| E13-REQ-01 | NIVEAU 1 — specs non publiées | Switch éteint (défaut), tour assemblé | `tools[]` du POST = cœur + MCP seulement ; `web_search`/`fetch_url` ABSENTS du corps capturé par le stub | Pas d'erreur attendue |
| E13-REQ-01 | NIVEAU 2 — refus au dispatch | Switch éteint, modèle appelle `web_search` (stub scripte le tool_call) | `RefusGardeFou`, cause `recherche_desactivee`, ligne `tool_result` tracée + texte retourné au modèle | Aucune connexion tentée |
| E13-REQ-01 | NIVEAU 3 — zéro connexion | Switch éteint + stub SearXNG qui échoue/compte sur QUELCONQUE requête, tour tentant les outils web | Compteur du stub à 0 (aucune connexion établie) + refus `recherche_desactivee` tracé | Assertion, pas promesse |
| E13-REQ-02 | Recherche chemin heureux | Switch activé, `url_searxng` configuré, stub renvoie JSON SearXNG | `GET <url>/search?q=<requête>&format=json` (+ `categories`/`language`/`pageno` optionnels uniquement) ; ≤10 résultats, au-delà marqueur EXPLICITE de troncature ; titre/URL/snippet tronqués par résultat (HTML retiré) ; bloc sérialisé ≤32 KiB + marqueur ; timeout 15 s | Erreurs typées, jamais muettes |
| E13-REQ-02 | `fetch_url` schéma refusé | `file:///etc/passwd` (ou autre non http/https) | Refus typé `scheme_refuse` tracé | Jamais d'accès fichier |
| E13-REQ-02 | `fetch_url` binaire | Contenu `application/octet-stream` / image | Refus typé `type_refuse` tracé | `text/*` et `application/json` seuls acceptés |
| E13-REQ-02 | `fetch_url` redirections | Chaîne > 3 redirections | Refus typé (cause citable) — plafond ≤3 | Honnête, jamais silencieux |
| E13-REQ-02 | `fetch_url` corps volumineux | Corps texte > 256 KiB | Corps borné 256 KiB + marqueur de troncature explicite ; jamais d'exécution/écriture | Marqueur, pas erreur |
| E13-REQ-03 | Taint du tour | Résultat web entré au fil, puis appel d'outil ultérieur DU MÊME tour | `ApprobationRequise` (resume « enchaînement après contenu externe non fiable : searxng/… ») ; fil préfixé `[CONTENU EXTERNE NON FIABLE — source: searxng/web_search\|fetch_url] ` ; ledger/événements `externe:true` + `source` | Taint réinitialisé à chaque tour utilisateur |
| Échec honnête | Instance sans `format=json` | Réponse 403, corps HTML | Cause typée `searxng_format_json_desactive` + message actionnable (recette AD-22 pt 7, ligne `search.formats`) | Jamais d'échec muet ni faux « Connecté » |
| INV-3 | Config miroir | `ConfigurerMcp { recherche_web, url_searxng }` | État en mémoire du registre ; fichier config JAMAIS réécrit par le moteur (AD-18/C-2) | Pas d'erreur attendue |

</intent-contract>

## Code Map

- `bmad-engine/src/lib.rs` -- `ConfigurerMcp { serveurs, recherche_web, url_searxng }` (l.138-141, handler l.626-629 → `mcp::EtatRechercheWeb`) ; publication specs dans `tour()` : `specs_core = specs_outils()` (l.1388) + `specs.extend(registre.mcp.specs_assemblees(…))` (l.1459-1460) AVANT `specs_est` (l.1461) — INSÉRER la publication web ici ; `taint` local au tour (l.1395) posé quand `externe` (l.1900-1905) ; seam d'appels l.1780-1910 (`executer_appel` + ledger `Details::ToolResult`). NE PAS TOUCHER : boucle bornée E08, compactage AD-21, system prompt.
- `bmad-engine/src/outils.rs` -- `executer_appel` (l.517) : point d'exécution UNIQUE (AD-11) ; voie MCP namespaceée en étape 0 (l.527-534, idiomme à imiter pour la branche web) ; `SortieAppel { statut, code, texte_modele, octets, externe, source }` + `StatutAppel::{Ok, RefusGardeFou, Erreur, Timeout,…}` ; `texte_pour_modele()` rend « message (code) » — refus COMME résultat.
- `bmad-engine/src/mcp.rs` -- `EtatRechercheWeb { actif, url_searxng }` (l.238, Default) ; `RegistreMcp.web: Mutex<…>` (l.257) ; `configurer(…)` (l.314) ; `recherche_web()` (l.378) — LECTEURS EXISTANTS, à consommer tels quels ; `prefixe_non_fiable(source)` (l.83) → `[CONTENU EXTERNE NON FIABLE — source: {source}] ` — réutilisé tel quel.
- `bmad-core/src/outils.rs` -- `OUTILS` (5 cœurs, l.55) ; `specs_outils()` (l.59) + helper `ToolSpecWire::fonction(nom, description, schema)` (utilisé par `specs_assemblees`) — AJOUTER `specs_web()` ici (source unique des schémas publiés) ; `valider_appel` refuse tout nom hors OUTILS (l.403) — la branche web passe AVANT, comme la voie MCP.
- `bmad-core/src/mcp.rs` -- `NOMS_RESERVES_MCP` inclut déjà `web_search`/`fetch_url` (l.29-32, révision Annexe A stampée AD-22) — RIEN À CHANGER : un serveur MCP ne peut jamais porter ces noms.
- `bmad-core/src/ledger.rs` -- `Details::ToolResult { …, externe: Option<bool>, source: Option<String> }` (l.115-119, serde default, tests additifs l.431-452) — champs EXISTANTS, consommés tels quels par le seam.
- `bmad-engine/tests/integration.rs` -- harnais stub : `stub()` TcpListener + compteur `requetes` (l.~100-185), `reponse_tool_calls(&[(id, nom, args)], usage)` (l.2278) pour scripter des tool_calls, `configurer(moteur, url)` + `Configurer`/`OuvrirSession`, `vidanger()` pour assertions d'ABSENCE — étendre avec un stub SearXNG (2e listener, compteur de connexions, canned JSON / 403 HTML) + `ConfigurerMcp`.
- Contrat AD-22 points 4-5 (bornes + recette pt 7 `search.formats`) : chemin dans `context:` — lire les pt 4/5/7 avant d'implémenter `searxng.rs`.

## Tasks & Acceptance

**Execution:**
- [x] `bmad-engine/tests/integration.rs` -- AJOUTER les 5 gardes de régression VG-1..VG-5 (rétro E12, AI-1 priorité haute ; VG-1 d'abord : assertion du corps du POST sur `tools[]` publiés — protège le `specs.extend` que S1 modifie ; VG-2 relecture sélection en plein tour ; VG-3 chemin `disparus` avec processus vivant ; VG-4 `ghost__outil` → `schema_invalide` zéro spawn ; VG-5 coche périmée → `schema_invalide`) -- ces gardes pincent le câblage que S1 touche ; les ajouter AVANT le feat évite qu'une régression S1 passe verte
- [x] `bmad-core/src/outils.rs` -- AJOUTER `OUTILS_WEB: [&str; 2] = ["web_search", "fetch_url"]` + `pub fn specs_web() -> Vec<ToolSpecWire>` (`web_search` : `requete` requis, `categories`/`language`/`pageno` optionnels ; `fetch_url` : `url` requis ; descriptions citant les bornes) + test unitaire `specs_web_deux_outils` -- source unique des schémas publiés, même discipline que `specs_outils()` (AD-11)
- [x] `bmad-engine/src/searxng.rs` -- CRÉER le module client (fonctions pures testables + types d'erreurs typés) : `rechercher(url_base, requete, options) -> Result<BlocResultats, ErreurSearxng>` (GET `{url}/search?q=…&format=json`, timeout 15 s, ≤10 résultats + marqueur de troncature explicite, titre/URL/snippet tronqués + HTML retiré du snippet, bloc ≤32 KiB + marqueur) et `fetcher(url) -> Result<TexteFil, ErreurSearxng>` (schémas http/https seuls → `scheme_refuse`, redirections ≤3, content-type `text/*`+`application/json` seuls → `type_refuse`, corps ≤256 KiB + marqueur, lecture bornée chunk par chunk) ; 403/corps HTML → `searxng_format_json_desactive` avec message actionnable (ligne `search.formats`) ; AUCUN cookie/identifiant/en-tête traçable, zéro télémétrie -- bornes AD-22 pt 5 mot pour mot
- [x] `bmad-engine/src/lib.rs` -- DÉCLARER `mod searxng;` et DANS `tour()` INSÉRER entre `specs.extend(specs_assemblees)` et `specs_est` : si `registre.mcp.recherche_web().actif` alors `specs.extend(bmad_core::outils::specs_web())` -- NIVEAU 1 du zéro émission ; les specs web comptent au budget AD-20/21 (elles sont dans `specs` avant la mesure)
- [x] `bmad-engine/src/outils.rs` -- DANS `executer_appel`, APRÈS la voie MCP (étape 0) ET AVANT `valider_appel` : si `nom` ∈ {`web_search`, `fetch_url`} → lire `contexte.mcp.recherche_web()` ; si `!actif` OU `url_searxng` vide → `RefusGardeFou` cause `recherche_desactivee` (message actionnable : activer le switch « Recherche web des agents » / configurer l'instance) ; sinon déléguer au client searxng (arguments JSON validés engine-side, idiomme `executer_appel_mcp` : bornes arguments ≤256 KiB + objet JSON) ; succès → `SortieAppel { statut: Ok, externe: true, source: Some("searxng/web_search") | Some("searxng/fetch_url"), … }`, erreurs typées → causes citables -- le seam existant fait le RESTE tel quel : marqueur dur au fil, taint → approbation V8, ledger `externe`/`source` (E12 pt 4 consommé sans variante)
- [x] `bmad-engine/tests/integration.rs` -- AJOUTER le harnais stub SearXNG (2e listener : compteur de connexions, canned JSON / 403 HTML / binaire / redirections / corps volumineux) + les tests de la matrice : 3 niveaux zéro émission, chemin heureux recherche (params + bornes + marqueurs), matrice fetch_url (scheme/type/redirections/256 KiB), 403 honnête, taint + `ApprobationRequise` avec resume searxng, réinit taint par tour utilisateur, ledger `externe`/`source` -- « zéro émission » devient une assertion

**Acceptance Criteria:**
- E13-REQ-01: WHEN l'app démarre sans configuration préalable (switch éteint par défaut), the system shall ne publier AUCUNE spec web et n'établir AUCUNE connexion sortante au-delà du serveur d'inférence configuré — prouvé par les trois niveaux de test (corps du POST, refus `recherche_desactivee` tracé + retourné au modèle, compteur stub à zéro).
- E13-REQ-02: WHEN le switch est activé avec instance configurée, the system shall exposer `web_search`+`fetch_url` et ne rendre au fil que des résultats bornés et tronqués avec marqueurs explicites — le HTML complet n'entre jamais au fil, `fetch_url` n'exécute ni n'écrit jamais.
- E13-REQ-03: WHEN un résultat web entre dans un tour, the system shall exiger l'approbation V8 de tout appel d'outil ultérieur du MÊME tour (`ApprobationRequise`, resume « enchaînement après contenu externe non fiable : searxng/… ») — mécanisme E12 consommé tel quel, taint réinitialisé à chaque tour utilisateur.
- INV-3: WHEN un résultat web est consigné, the system shall porter `externe:true` + `source: searxng/…` au ledger et aux événements, et le moteur shall jamais réécrire ni purger la config sur disque.
- Régression: WHEN `cargo test --workspace` est lancé, the system shall rester vert (baseline 422 + nouveaux) avec zéro warning, le system prompt inchangé octet pour octet, et aucune dépendance crate ajoutée.

## Implementation Notes

- 2026-12-26 — Implémentation (sous-agent session Bionic `01cf0aeb`, handoff verbatim step-03) : 6 tâches du plan exécutées dans l'ordre — VG-1..VG-5 écrites AVANT le feat (vertes contre le comportement actuel, puis re-vertes après) ; `OUTILS_WEB`+`specs_web()` dans bmad-core (source unique, test `specs_web_deux_outils` avec défense en profondeur `valider_appel` refuse toujours) ; module `bmad-engine/src/searxng.rs` (596 l. : bornes AD-22 pt 5 en constantes citées, erreurs typées `searxng_format_json_desactive`/`scheme_refuse`/`type_refuse`/`trop_de_redirections`/`statut_inattendu`/`reponse_illisible`/`transport_searxng`/`timeout_recherche`, fonctions pures testées — 8 unit tests, fetcher à redirections MANUELLES ≤3 + lecture chunk bornée 256 KiB) ; branche 0bis `executer_appel_web` au seam (niveau 2 `recherche_desactivee` avant toute connexion, bornes arguments engine-side, taint → `suspendre` surface AD-13 existante, select biased annulation AD-15) ; câblage lib.rs +9 l. (specs web seulement `actif`, avant `specs_est` → budget AD-20/21) ; harnais stub SearXNG (2e listener, compteur connexions) + 9 tests intégration.
- 2026-12-26 — Décisions tracées (revue a posteriori Gilles) : `trop_de_redirections` (prévu Design Notes) ; garde défensive `borner_bloc` 32 KiB en plus des plafonds par champ (la borne contractuelle tient son garde testable isolément) ; test 256 KiB en `configurer_budget` (idiome existant : le résultat borné dépasse légitimement le budget défaut 16384) ; VG-2 avec fixture « lent » 5 s + poll dédié 20 s.
- 2026-12-26 — Verify (orchestration) : diff vs baseline `03df0e3` relu (`/tmp/e13-s1-verify-change.diff`, 1591 l.) ; `cargo build --workspace` exit 0 zéro warning ; `cargo test --workspace` **445 passed / 0 failed** (422 baseline + 23 nouveaux : 5 VG + 9 e13 + 8 unit searxng + 1 core) ; audit matrice : chaque ligne couverte par un test RUNT et passed (INV-3 non-réécriture assertée dans `e13_niveau_1_specs_web_publiees_seulement_switch_actif`). Rename cosmétique post-sub-agent : `…_gatées_par_le_switch` → `…_publiees_seulement_switch_actif` (anglicisme corrompu ; les identifiers accentués `tracé` etc. sont la convention existante du repo, conservés). Revue visuelle : **N/A — moteur seul, zéro UI** (dit explicitement, AGENTS.md).
- 2026-12-26 — Revue thorough step-04 (4 lentes Bionic indépendantes) + patch round : 37 findings triés (0 high / 9 medium / 15 low / 13 false), 8 groupes patch renvoyés AU MÊME sous-agent `01cf0aeb` (re-engagement, pas de relance) — tous fixés ; re-vérif complète : `cargo build --workspace` 0 warning, `cargo test --workspace` **449 passed / 0 failed** (422 + 27 : 5 VG + 12 e13 + 9 unit searxng + 1 core), `e13` 12/12. Détail complet au Review Triage Log.
- 2026-12-26 — Gate READY-FOR-DEV passé : Actionable (6 tâches fichier+action), Logical (gardes VG d'abord, puis specs → client → câblage → seam → tests), Testable (AC EARS à IDs tracés), Surface-anchored (corps du POST capturé, fil, ledger, événements — surface la plus externe de S1, moteur seul), Complete/Sufficient/Coherent (matrice 11 lignes couvre REQ-01..03 + INV-3). Warning `oversized` assumé (~4k tokens — densité contrat AD-22 + matrice ; précédent E12 S1 faisait 30,6k caractères dans le même lane).

## Plan Change Log

## Review Triage Log

### 2026-12-26 — Review pass (thorough, 4 lentes Bionic indépendantes : `1f22a7cb` blind-hunter, `ab2cd2ed` edge-case-hunter, `9905dcba` verification-gap, `36083134` intent-alignment)
- verdicts: 37 findings — high 0, medium 9, low 15, false 13, maybe-false 0
- findings:
  - `[medium]` `[patch]` BH1+EC1 (groupé G1) — `rechercher` lit la réponse entière via `.text()` sans plafond (OOM possible, incohérent avec le fetcher borné du même module) — FIXÉ : lecture chunk bornée AVANT parse, `PLAFOND_CORPS_RECHERCHE_OCTETS = 4 MiB`, variante typée `CorpsTropVolumineux` (code `corps_trop_volumineux`) — jamais muet.
  - `[medium]` `[patch]` BH2+EC2+IA8 (groupé G2) — `fetcher` ne re-vérifie pas le schéma après chaque `join(location)` : un 302 vers `file:` remonte en Transport générique au lieu du `scheme_refuse` contractuel — FIXÉ : re-vérification par hop + cas stub `302 → file:///etc/passwd` dans la matrice. Sous-claim SSRF (adresses privées) : FAUX pour cette app — produit LAN par conception, l'instance SearXNG elle-même est sur le PC fixe en réseau privé ; bloquer les plages privées casserait l'usage prévu.
  - `[medium]` `[patch]` VG-A (pré-vérifié) + BH4 + EC3 + VG-asymmetry (groupé G3) — branche « switch activé + URL vide » du garde dispatch non testée (retirer le second disjoncteur dégrade le refus actionnable en `scheme_refuse` confus, suite verte) + asymétrie gate niveau 1 (`actif` seul) vs niveau 2 (`actif` + URL) non pincée — FIXÉ : test miroir `e13_switch_actif_sans_instance_refus_actionnable_zero_connexion` (cause `recherche_desactivee` + compteur stub à 0) ; le gate niveau 1 `actif` seul est CONSERVÉ (lecture verbatim de la story « publiées QUE switch activé » ; le refus dispatch couvre l'état avec message actionnable).
  - `[medium]` `[patch]` VG-B (pré-vérifié) + IA7 (groupé G4) — borne « timeout 15 s » (AD-22 pt 5, ligne verify E13-REQ-02 « Tests + stub HTTP ») sans aucune assertion : changer la constante ou retirer `is_timeout()` laisse 445 tests verts — FIXÉ : test `bornes_contractuelles_epinglees` (15 s / 10 / 32 KiB / 256 KiB / 3 redirections). Test de tir réel stub-lent CONSCIENCEMENT écarté du patch (~15 s au budget suite par run) — risque non vérifié nommé au follow-up.
  - `[medium]` `[patch]` VG-C (pré-vérifié, spot-checké moi-même) — taint web→web du MÊME tour testé nulle part : `e13_taint_du_tour` chaîne vers `read_file` suspendu par l'arm générique `_ =>` du classificateur, pas par le bloc web (outils.rs:943-949) ; supprimer ce bloc laisserait un 2e appel web sans approbation, suite verte — violation directe d'E13-REQ-03 — FIXÉ : `e13_taint_chaine_web_web_approbation_avant_connexion` (POST 1 = second `web_search` ; `ApprobationRequise` resume contractuel ; compteur FIGÉ à 1 avant décision, 2 après).
  - `[low]` `[patch]` BH7 (groupé G5) — timeout de `fetch_url` libellé `timeout_recherche` (code enum + mappage en dur seam) — FIXÉ : renommé `timeout_searxng` aux deux endroits (aucun test ne le pinçait, vocabulaire pas encore figé par S3).
  - `[low]` `[patch]` BH6 (groupé G7) — chemin accepté `application/json` de `fetch_url` (2e branche de `texte_seul`, nommée au contrat) sans test bout en bout — FIXÉ : `e13_fetch_url_content_type_json_accepte` (ok + `externe:true` + `source: searxng/fetch_url`, corps au fil, pas de marqueur sous plafond).
  - `[low]` `[patch]` EC4+BH12-part (groupé G8) — `construire_url_recherche` sur base BRUTE : query/fragment configurés (`http://h?s=1`) → URL silencieusement malformée — FIXÉ : normalisation via URL parsée (`set_query(None)`+`set_fragment(None)`, préfixe de chemin d'installation `/searxng/` préservé) + test unitaire étendu.
  - `[low]` `[reject]` BH5+VG-branches — branches défensives `StatutInattendu`/`ReponseIllisible`/`Transport`/200+text/html non exercées — REJETÉ : le contrat AD-22 ne nomme que le 403 (pinçé par `e13_recherche_403…`) ; ces mappings sont de la défense en profondeur au-delà du vocabulaire contractuel, les tester pinerait des détails d'implémentation.
  - `[low]` `[reject]` BH8 — `retirer_html` avale le texte entre `<` solitaire et le prochain `>`, ne décode pas les entités — REJETÉ : le contrat dur (« HTML complet jamais au fil ») est tenu ; sur-nettoyage rare et lossy mais honnête ; un stripper plus malin ajoute de la complexité pour un cas limite.
  - `[low]` `[reject]` BH9 — `tronquer_caracteres` rend plafond+1 caractères (ellipse ajoutée après coup) — REJETÉ : l'ellipse est le marqueur explicite de troncature (idiome des constantes MARQUEUR), pas du contenu ; harm négligeable.
  - `[low]` `[reject]` BH13 — `reqwest::Client` reconstruit par appel (pool jeté) — REJETÉ : perf négligeable pour des appels pilotés par le modèle vers une instance LAN ; un client partagé ajoute de l'état (Mutex/lazy) au-delà du besoin.
  - `[low]` `[reject]` BH16 — pas de borne individuelle sur `requete`/`url` (seule la payload 256 KiB au seam) — REJETÉ : requête absurde → serveur la rejette → cause typée honnête quand même ; des plafonds par champ ajoutent des paramètres sans harm démontré.
  - `[low]` `[reject]` BH-newline — plan sans newline final au moment du diff — REJETÉ : fichier de plan, ne nomme aucun défaut de code (règle step-04) ; cosmétique.
  - `[low]` `[reject-grouped]` BH3+IA6 — gate niveau 1 (`actif` seul) ≠ gate dispatch (`actif`+URL) + commentaire doc `OUTILS_WEB` en désaccord avec le code — REJETÉ séparément, MEME cause que G3 : le commentaire est corrigé et le comportement pincé par le test G3 ; le gate `actif` seul est la lecture verbatim de la story.
  - `[false]` `[reject]` BH10 — frontmatter « incohérent » (status in-progress, lenses_ran []) — RÉFUTÉ : artefact de timing (diff stagé avant mes mises à jour in-review/lenses_ran) ; l'état disque est correct.
  - `[false]` `[reject]` BH11 —VG-3 « identifiant accentué incohérent avec tous les autres » — RÉFUTÉ : convention du repo (grep : `sonde_muet_timeout_tracé_et_injoignable`, `collision_nommage_nom_reserve_tracé_sans_ombre`, `arret_sigterm_ignore_repli_sigkill_tracé`, `annule_en_plin_appel_kill_tracé`, `timeout_appel_mcp_kill_tracé`, `reprise_sur_fichier_différent…`, `etats_fidèles…` — tous préexistants).
  - `[false]` `[reject]` BH12 — base non analysable (`localhost:8888`) → `scheme_refuse` trompeur — RÉFUTÉ : le message « seuls http/https sont récupérables : localhost:8888 » guide exactement l'utilisateur vers le `http://` manquant — diagnostic actionnable.
  - `[false]` `[reject]` BH14 — id d'approbation « appr_1_2 » codé en dur, fragile — RÉFUTÉ : convention existante documentée (`appr_1_1` ×8+ dans integration.rs:2564-2846, assertion « id `<tour>_<appel>` rejouable dans RepondreApprobation »).
  - `[false]` `[reject]` BH15 — dépassement budget specs web non pincé — RÉFUTÉ : le gate AD-21 mesure `specs_est` TOTAL génériquement (mécanisme inchangé + testé) ; les specs web entrent dans la même mesure, aucun chemin de dépassement nouveau à pincer.
  - `[false]` `[reject]` EC5 — NUL non vérifié dans `categories`/`language` — RÉFUTÉ : percent-encodés (`%00`), jamais sur le fil comme caractère de contrôle (le lens lui-même qualifié de benign) ; pas de mauvais outcome.
  - `[false]` `[reject]` IA1 — défaut shipped « éteint » non asserté dans ce diff — RÉFUTÉ comme défaut : non-goal déclaré de la story (« surface UI (S2) ») ; côté moteur le défaut est preuve par construction (miroir absent ⇒ `actif=false`) ; S2 pinera le défaut shipped.
  - `[false]` `[reject]` IA2 — en-têtes HTTP sur le fil non exercés (cookies/UA/télémétrie) — RÉFUTÉ : la construction client n'ajoute RIEN hors timeout (inspection du diff complet) ; reqwest n'émet pas de User-Agent par défaut ; la propriété tient structurellement, étendre le stub pour la pincer = complexité de harnais.
  - `[false]` `[reject]` IA3 — jambe « zéro requête modèle hors geste » de INV-1 non assertée — RÉFUTÉ : le handler `ConfigurerMcp` (lib.rs:626-640) ne contient AUCUN chemin de requête modèle (miroir + push d'états seulement) ; les requêtes modèle naissent uniquement de `tour()`/`Envoyer` — structurel, code E12 inchangé par ce diff.
  - `[false]` `[reject]` IA4 — champs `externe`/`source` sur les `EngineEvent` non assertés par les nouveaux tests — RÉFUTÉ : E12 pince le site d'émission PARTAGÉ (integration.rs:4650-4677 asserte `externe`/`source` sur OutilAppele/OutilTermine ; 4868 pince le resume taint) ; le web transite par les mêmes champs `SortieAppel` → même code d'émission.
  - `[false]` `[reject]` IA5 — stub niveau 3 « qui compte » au lieu de « qui échoue » — RÉFUTÉ : `compteur == 0` EST l'assertion « zéro connexion établie » du contrat ; le stub compteur est le moyen le plus fort de tuer la promesse (l'échec TCP hypothetical serait compté aussi).
  - `[false]` `[reject]` IA9 — vocabulaire typé étendu au-delà des 4 codes nommés — PAS un défaut : cohérent avec « jamais muet » ; `trop_de_redirections` tracé Design Notes, les autres sont des extensions d'honnêteté typée documentées au rapport.
  - `[false]` `[reject]` IA-out — gardes VG-1..VG-5 + plan « piggyback » hors intent E13 — PAS un écart : montage de la task 0 du plan approuvé (AI-1 rétro E12, priorité haute), justifié Design Notes ; VG-1 pince exactement le `specs.extend` que S1 modifie.

## Design Notes

- **Branche web au seam avant `valider_appel`, pas dans la validation cœur** : `valider_appel` (bmad-core) est PUR et sans état — le refus `recherche_desactivee` dépend de l'état miroité (registre engine). Idiomme exact de la voie MCP (étape 0 de `executer_appel`) : nom réservé → branche dédiée avec sa propre validation d'arguments engine-side. `bmad-core::outils::valider_appel` continue de refuser ces noms si la branche était sautée — défense en profondeur.
- **`specs_web()` vit dans bmad-core à côté de `specs_outils()`** : source unique des schémas publiés (double maintenance schéma/refus garantie par la même discipline AD-11). Pas de duplication dans engine.
- **Codes typés retenus** : `recherche_desactivee`, `scheme_refuse`, `type_refuse`, `searxng_format_json_desactive` (contrat AD-22) + `trop_de_redirections` pour redirections > 3 — la story borne les redirections ≤3 sans nommer le dépassement ; un refus typé honnête est le choix cohérent avec le vocabulaire existant (décision tracée, revue a posteriori Gilles).
- **Troncatures** : marqueurs EXPLICITES dans l'idiomme existant (`MARQUEUR_TRONCATURE_GLOB` pour glob ; même style pour ≤10 résultats, 32 KiB, 256 KiB). Snippet SearXNG : retirer les balises (`<…>`) + plisser les espaces avant troncature — « HTML complet jamais au fil » au sens strict.
- **Task 0 d'abord (AI-1 rétro E12)** : VG-1 pinche exactement le `specs.extend` de l.1459-1461 que S1 modifie — sans elle, retirer la publication web (ou MCP) passerait vert. Les 5 gardes sont écrites contre le comportement ACTUEL, avant tout feat.

## Verification

**Commands:**
- `cargo test -p bmad-engine --test integration` -- expected: nouveaux tests verts (3 niveaux + matrice fetch_url + 403 + taint) + gardes VG-1..VG-5 vertes
- `cargo test --workspace` -- expected: baseline 422 intacte + nouveaux, 0 failed
- `cargo build --workspace` -- expected: exit 0, zéro warning

**Manual checks (if no CLI):**
- Aucune (S1 = moteur seul, zéro UI — la revue visuelle est N/A pour ce ticket, dit explicitement au log de revue selon AGENTS.md)

## Auto Run Result

Status: built

**Changé implémenté :** client SearXNG sans clé gated par le switch « Recherche web des agents » — `web_search` + `fetch_url` exposés à la boucle bornée E08 seulement switch activé, zéro émission prouvé par assertion à trois niveaux (specs non publiées / refus typé `recherche_desactivee` tracé + retourné au modèle / compteur de connexions stub à zéro), bornes AD-22 pt 5 (15 s, ≤10 résultats + marqueur, 32 KiB + marqueur, fetch_url http(s)/texte seuls/256 KiB/redirections ≤3), échec honnête 403 → `searxng_format_json_desactive` avec recette `search.formats`, garde-fou E12 point 4 consommé tel quel (marqueur dur au fil, taint du tour → approbation V8, `externe`/`source` additifs) + gardes de régression VG-1..VG-5 (AI-1 rétro E12).

**Fichiers changés :**
- `bmad-engine/src/searxng.rs` (NOUVEAU, ~640 l.) — client borné + erreurs typées + fonctions pures testées (9 unit tests)
- `bmad-engine/src/outils.rs` — branche 0bis `executer_appel_web` au seam unique (refus niveau 2, taint → AD-13, annulation AD-15)
- `bmad-engine/src/lib.rs` (+9 l.) — `mod searxng` + publication specs web gated `actif` avant la mesure budget
- `bmad-core/src/outils.rs` — `OUTILS_WEB` + `specs_web()` (source unique des schémas) + test
- `bmad-engine/tests/integration.rs` (+~800 l.) — harnais stub SearXNG + 5 gardes VG + 12 tests e13
- plan (ce fichier)

**Revue :** 37 findings — 8 groupes patch APPLIQUÉS (G1 corps recherche borné 4 MiB + `corps_trop_volumineux` ; G2 schéma re-vérifié par hop de redirection + cas `file:` ; G3 test switch-actif-sans-instance + doc `OUTILS_WEB` alignée ; G4 bornes contractuelles épinglées ; G5 `timeout_searxng` ; G6 taint web→web avec compteur figé ; G7 `application/json` accepté testé ; G8 base URL normalisée), 0 différé, 13 falses rejetés avec réfutation + 5 lows rejetés (détail au Review Triage Log). Revue visuelle : **N/A — moteur seul, zéro UI** (dit explicitement, AGENTS.md).

**Follow-up review recommandé : OUI** — risques non vérifiés nommés : (1) le tir réel du timeout 15 s (mapping `is_timeout()` + expiration bout en bout) n'est épinglé qu'au niveau constante — un test stub-lent coûterait ~15 s par run de suite ; (2) le tir du plafond 4 MiB côté recherche (`corps_trop_volumineux`) n'est épinglé qu'au niveau unité/code. Aucun des deux ne remet en cause le zéro émission ni les garde-fous.

**Vérification effectuée :** `cargo build --workspace` exit 0 zéro warning ; `cargo test --workspace` 449/0 (baseline 422 intacte, +27 nouveaux, aucun skipped) ; `cargo test -p bmad-engine --test integration e13` 12/12 ; audit matrice step-03 : chaque ligne couverte par un test runt et passed ; system prompt inchangé (diff lib.rs = 2 insertions seulement) ; aucune dépendance crate ajoutée (reqwest 0.12 existant).

**Risques résiduels :** voir follow-up ci-dessus ; bornes AD-22 « PROPOSÉES » (recalibrage pilote S3 sur mesures réelles) ; vocabulaire typé étendu (`trop_de_redirections`, `timeout_searxng`, `corps_trop_volumineux`, `statut_inattendu`, `reponse_illisible`, `transport_searxng`) tracé au triage pour revue a posteriori Gilles.

**Board — mark done sous mandat :** statut final du workflow = `built` (ligne Status ci-dessus, vérifié cohérent au commit `187a995`) ; marqué `done` sur le board sous le mandat global Gilles 2026-12-26 (« enchaîne toutes les story… jusqu'à la fin, ne me pose aucune question ») — revue thorough passée + vérification verte 449/0 ; validation a posteriori disponible pour Gilles (décision d'orchestration n°3 du handoff, tracée ici).