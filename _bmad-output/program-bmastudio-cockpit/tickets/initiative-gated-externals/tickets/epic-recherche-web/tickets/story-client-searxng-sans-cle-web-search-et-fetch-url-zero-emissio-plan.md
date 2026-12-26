---
title: 'Client SearXNG sans clé : web_search et fetch_url, zéro émission hors switch'
type: feature
ticket: '1'
created: '2026-12-26'
status: ready-for-dev
baseline_revision: '03df0e37597b0edeb4be0a0a2e5b20f93ac001f1'
route: full
route_source: auto
risk: medium
review: thorough
review_source: pinned
lenses_ran: []
review_loop_iteration: 0
followup_review_recommended: false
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
- [ ] `bmad-engine/tests/integration.rs` -- AJOUTER les 5 gardes de régression VG-1..VG-5 (rétro E12, AI-1 priorité haute ; VG-1 d'abord : assertion du corps du POST sur `tools[]` publiés — protège le `specs.extend` que S1 modifie ; VG-2 relecture sélection en plein tour ; VG-3 chemin `disparus` avec processus vivant ; VG-4 `ghost__outil` → `schema_invalide` zéro spawn ; VG-5 coche périmée → `schema_invalide`) -- ces gardes pincent le câblage que S1 touche ; les ajouter AVANT le feat évite qu'une régression S1 passe verte
- [ ] `bmad-core/src/outils.rs` -- AJOUTER `OUTILS_WEB: [&str; 2] = ["web_search", "fetch_url"]` + `pub fn specs_web() -> Vec<ToolSpecWire>` (`web_search` : `requete` requis, `categories`/`language`/`pageno` optionnels ; `fetch_url` : `url` requis ; descriptions citant les bornes) + test unitaire `specs_web_deux_outils` -- source unique des schémas publiés, même discipline que `specs_outils()` (AD-11)
- [ ] `bmad-engine/src/searxng.rs` -- CRÉER le module client (fonctions pures testables + types d'erreurs typés) : `rechercher(url_base, requete, options) -> Result<BlocResultats, ErreurSearxng>` (GET `{url}/search?q=…&format=json`, timeout 15 s, ≤10 résultats + marqueur de troncature explicite, titre/URL/snippet tronqués + HTML retiré du snippet, bloc ≤32 KiB + marqueur) et `fetcher(url) -> Result<TexteFil, ErreurSearxng>` (schémas http/https seuls → `scheme_refuse`, redirections ≤3, content-type `text/*`+`application/json` seuls → `type_refuse`, corps ≤256 KiB + marqueur, lecture bornée chunk par chunk) ; 403/corps HTML → `searxng_format_json_desactive` avec message actionnable (ligne `search.formats`) ; AUCUN cookie/identifiant/en-tête traçable, zéro télémétrie -- bornes AD-22 pt 5 mot pour mot
- [ ] `bmad-engine/src/lib.rs` -- DÉCLARER `mod searxng;` et DANS `tour()` INSÉRER entre `specs.extend(specs_assemblees)` et `specs_est` : si `registre.mcp.recherche_web().actif` alors `specs.extend(bmad_core::outils::specs_web())` -- NIVEAU 1 du zéro émission ; les specs web comptent au budget AD-20/21 (elles sont dans `specs` avant la mesure)
- [ ] `bmad-engine/src/outils.rs` -- DANS `executer_appel`, APRÈS la voie MCP (étape 0) ET AVANT `valider_appel` : si `nom` ∈ {`web_search`, `fetch_url`} → lire `contexte.mcp.recherche_web()` ; si `!actif` OU `url_searxng` vide → `RefusGardeFou` cause `recherche_desactivee` (message actionnable : activer le switch « Recherche web des agents » / configurer l'instance) ; sinon déléguer au client searxng (arguments JSON validés engine-side, idiomme `executer_appel_mcp` : bornes arguments ≤256 KiB + objet JSON) ; succès → `SortieAppel { statut: Ok, externe: true, source: Some("searxng/web_search") | Some("searxng/fetch_url"), … }`, erreurs typées → causes citables -- le seam existant fait le RESTE tel quel : marqueur dur au fil, taint → approbation V8, ledger `externe`/`source` (E12 pt 4 consommé sans variante)
- [ ] `bmad-engine/tests/integration.rs` -- AJOUTER le harnais stub SearXNG (2e listener : compteur de connexions, canned JSON / 403 HTML / binaire / redirections / corps volumineux) + les tests de la matrice : 3 niveaux zéro émission, chemin heureux recherche (params + bornes + marqueurs), matrice fetch_url (scheme/type/redirections/256 KiB), 403 honnête, taint + `ApprobationRequise` avec resume searxng, réinit taint par tour utilisateur, ledger `externe`/`source` -- « zéro émission » devient une assertion

**Acceptance Criteria:**
- E13-REQ-01: WHEN l'app démarre sans configuration préalable (switch éteint par défaut), the system shall ne publier AUCUNE spec web et n'établir AUCUNE connexion sortante au-delà du serveur d'inférence configuré — prouvé par les trois niveaux de test (corps du POST, refus `recherche_desactivee` tracé + retourné au modèle, compteur stub à zéro).
- E13-REQ-02: WHEN le switch est activé avec instance configurée, the system shall exposer `web_search`+`fetch_url` et ne rendre au fil que des résultats bornés et tronqués avec marqueurs explicites — le HTML complet n'entre jamais au fil, `fetch_url` n'exécute ni n'écrit jamais.
- E13-REQ-03: WHEN un résultat web entre dans un tour, the system shall exiger l'approbation V8 de tout appel d'outil ultérieur du MÊME tour (`ApprobationRequise`, resume « enchaînement après contenu externe non fiable : searxng/… ») — mécanisme E12 consommé tel quel, taint réinitialisé à chaque tour utilisateur.
- INV-3: WHEN un résultat web est consigné, the system shall porter `externe:true` + `source: searxng/…` au ledger et aux événements, et le moteur shall jamais réécrire ni purger la config sur disque.
- Régression: WHEN `cargo test --workspace` est lancé, the system shall rester vert (baseline 422 + nouveaux) avec zéro warning, le system prompt inchangé octet pour octet, et aucune dépendance crate ajoutée.

## Implementation Notes

- 2026-12-26 — Gate READY-FOR-DEV passé : Actionable (6 tâches fichier+action), Logical (gardes VG d'abord, puis specs → client → câblage → seam → tests), Testable (AC EARS à IDs tracés), Surface-anchored (corps du POST capturé, fil, ledger, événements — surface la plus externe de S1, moteur seul), Complete/Sufficient/Coherent (matrice 11 lignes couvre REQ-01..03 + INV-3). Warning `oversized` assumé (~4k tokens — densité contrat AD-22 + matrice ; précédent E12 S1 faisait 30,6k caractères dans le même lane).

## Plan Change Log

## Review Triage Log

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