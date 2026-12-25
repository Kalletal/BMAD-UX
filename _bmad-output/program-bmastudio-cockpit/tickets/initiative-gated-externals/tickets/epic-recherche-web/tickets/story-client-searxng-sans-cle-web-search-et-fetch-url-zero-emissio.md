---
id: 1
type: story
title: "Client SearXNG sans clé : web_search et fetch_url, zéro émission hors switch"
parent: epic-recherche-web
covers: [E13-REQ-01, E13-REQ-02, E13-REQ-03]
invariants: [INV-1, INV-3]
context: [bmad-engine/src/lib.rs, bmad-engine/tests/integration.rs, bmad-core/src/ledger.rs]
after: []
refined: false
hitl: false
risk: medium
---

# Client SearXNG sans clé : web_search et fetch_url, zéro émission hors switch

## Description

Côté moteur, la recherche web gategardée : un client **SearXNG sans clé** — l'instance est
configurée par l'utilisateur (URL en config app ; aucun fournisseur à clé : Tavily/Brave/Exa exclus
par la contrainte posée par Gilles). Contrat AD-22 points 4–5, repliés :

- **Config** : `url_searxng` (URL sans clé — contrainte gelée) + état du switch « Recherche web des
  agents » (wording figé 2026-12-21), persistés en config app, miroités au moteur par
  `ConfigurerMcp` (miroir E12 point 3). **Switch éteint par défaut** (E13-REQ-01) — la détection du
  switch ne déclenche RIEN (INV-1).
- **Client** : reqwest existant (0.12, pas de TLS — cibles http LAN), `GET <url>/search?q=<requête>
  &format=json` (+ paramètres optionnels `categories`, `language`, `pageno` — rien d'autre). Aucun
  cookie, aucun identifiant, **zéro télémétrie** (l.168) : les seules destinations sortantes de l'app
  restent le serveur d'inférence configuré et l'instance SearXNG opt-in.
- **Bornes PROPOSÉES** (discipline AD-10/AD-12, recalibrage pilote) : timeout recherche 15 s ;
  résultats retenus ≤ 10 (au-delà, marqueur explicite de troncature, jamais silencieux) ; par
  résultat titre, URL, snippet tronqué — le HTML complet n'entre jamais au fil ; bloc sérialisé borné
  32 KiB avec marqueur. `fetch_url` : schémas `http`/`https` uniquement (`file://` et autres refusés
  typés `scheme_refuse`), redirections ≤ 3, types de contenu texte seulement (`text/*`,
  `application/json` — binaire refusé typé `type_refuse`), corps borné 256 KiB (même plafond que
  `read_file`), **jamais d'exécution, jamais d'écriture** (le résultat est du texte au fil, point).
- **Zéro émission switch éteint — vérifiable en test, trois niveaux** : (1) les specs
  `web_search`/`fetch_url` ne sont publiées QUE switch activé ; (2) le dispatch refuse tout appel web
  hors activation par refus typé **`recherche_desactivee`** (tracé, retourné au modèle) ; (3) test
  d'intégration sur le harnais existant : switch éteint + stub HTTP qui échoue sur QUELCONQUE requête
  → tour tentant les outils web → zéro connexion établie + refus tracé au ledger. Le « zéro recherche
  émise » devient une assertion, pas une promesse.
- **Échec honnête** (INV-2) : une instance sans `format=json` activé répond 403 (corps HTML) → cause
  typée **`searxng_format_json_desactive`** avec message actionnable (recette point 7 du contrat,
  ligne `search.formats`) — jamais un échec muet ni un faux « Connecté ».
- **Garde-fou — point 4 consommé tel quel, sans variante web** : tout résultat SearXNG part au fil
  préfixé `[CONTENU EXTERNE NON FIABLE — source: searxng/web_search|fetch_url]` ; **taint du tour** —
  dès qu'un résultat externe entre dans un tour, tout appel d'outil ultérieur du MÊME tour exige
  l'approbation V8 (`ApprobationRequise`, resume « enchaînement après contenu externe non fiable :
  searxng/… ») ; taint réinitialisé à chaque tour utilisateur ; `externe`/`source` additifs au ledger
  et aux événements (AD-14) ; contenu externe borné à l'extrait existant.

Quand le switch est **activé**, `web_search` + `fetch_url` sont exposés à la boucle bornée E08
(mêmes garde-fous, whitelist élargie par la révision Annexe A stampée AD-22). Lane
`bmad-engine/src/lib.rs` — série E12 (même lane, gate d'épopée).

## Requirements

- **E13-REQ-01 — Switch éteint par défaut :** le switch « Recherche web des agents » (bandeau commun
  de Réglages, visible tous onglets — wording figé 2026-12-21) shall être éteint par défaut ; dans cet
  état, zéro recherche émise et zéro appel sortant — rien de sortant ne s'active sans geste explicite.
- **E13-REQ-02 — Outils web activés :** switch activé, l'app shall exposer `web_search` + `fetch_url`
  via l'instance SearXNG configurée par l'utilisateur (sans clé) ; les résultats shall être marqués
  non fiables dans la boucle bornée E08 (mêmes garde-fous, whitelist élargie par la révision Annexe A).
- **E13-REQ-03 — Garde-fou dur appliqué :** le contenu web shall jamais déclencher un enchaînement
  d'outils sans confirmation utilisateur — le mécanisme E12 (marquage non fiable + confirmation)
  s'applique tel quel aux résultats SearXNG, sans variante.

## Invariants & Boundaries

- Binding invariants : `INV-1` — éteint = zéro émission, zéro appel sortant, zéro requête modèle hors
  geste (la détection du switch ne déclenche rien) ; `INV-3` — résultats web consignés au ledger
  marqués non fiables, config (instance, état du switch) sur disque, rien n'est réécrit ni purgé.
- Must not change : la boucle bornée E08 garde ses garde-fous durs ; le mécanisme garde-fou E12 est
  consumed tel quel — pas de variante web ; le system prompt n'est pas modifié ; aucune destination
  sortante au-delà du serveur d'inférence configuré et de l'instance SearXNG opt-in (l.168).
- Non-goal : fournisseurs à clé ; écran/onglet dédié (S2 pose le seul switch) ; télémétrie ; promesse
  de débit ; surface UI (S2) ; test réel sur instance (S3) ; crawl intégral (assumé en v1).

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| [E13-REQ-01] | Switch éteint (défaut), tour tentant les outils web | Trois niveaux : specs non publiées ; refus typé `recherche_desactivee` au dispatch tracé + retourné au modèle ; intégration : stub HTTP échouant sur QUELCONQUE requête → zéro connexion établie + refus tracé — assertion, pas promesse | Tests harnais existant (3 niveaux) |
| [E13-REQ-02] | Switch activé, instance configurée (`url_searxng` sans clé) | `GET <url>/search?q=…&format=json` (+ categories/language/pageno optionnels uniquement) ; ≤ 10 résultats avec marqueur de troncature au-delà ; titre/URL/snippet tronqué par résultat ; bloc ≤ 32 KiB avec marqueur ; timeout 15 s ; HTML complet jamais au fil ; aucun cookie/identifiant/télémétrie | Tests + stub HTTP |
| [E13-REQ-02] | `fetch_url` sur cibles variées | `http`/`https` uniquement (`file://` → `scheme_refuse`) ; redirections ≤ 3 ; types texte seuls (`text/*`, `application/json` — binaire → `type_refuse`) ; corps ≤ 256 KiB ; jamais d'exécution, jamais d'écriture | Négatifs testés typés |
| [E13-REQ-03] | Résultat web entrant dans un tour, puis appel d'outil ultérieur du même tour | `ApprobationRequise` (resume « enchaînement après contenu externe non fiable : searxng/… ») — mécanisme E12 consommé tel quel ; message préfixé `[CONTENU EXTERNE NON FIABLE — source: searxng/…]` ; ledger/événements `externe`/`source` ; taint réinitialisé à chaque tour utilisateur | Matrice d'intégration étendue |
| Échec honnête | Instance sans `format=json` (réponse 403 corps HTML) | Cause typée `searxng_format_json_desactive` avec message actionnable (recette point 7, ligne `search.formats`) — jamais d'échec muet ni faux « Connecté » | Négatif testé |
| Régression | Tours outillés E08/E12 inchangés hors activation | Suite existante verte, zéro warning ; zéro télémétrie (seules destinations : inférence configurée + SearXNG opt-in) | `cargo test --workspace` |

- Aucune surface UI (S2 le prouve visuellement).
- Raffinage : livré 2026-12-25 (Sofia) — contrat AD-22 [ADOPTED] (points 4–5) replié mot pour mot ;
  ce draft passe `refined: true` sur approbation Gilles (pattern E11).

Verify : `cargo test -p bmad-engine` vert (baseline intacte + trois niveaux zéro émission) ;
`cargo build --workspace` propre zéro warning ; revues thorough step-04 épinglées.

## References

- parent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-gated-externals/tickets/epic-recherche-web/epic-recherche-web.md, Requirements E13-REQ-01..03 + Done when
- contrat — AD-22 livrée [ADOPTED] Gilles 2026-12-25 : _bmad-output/program-bmastudio-cockpit/tickets/initiative-gated-externals/tickets/epic-mcp-stdio/decision-record-externals-p5/decision-record-externals-p5.md (point 5 — client SearXNG, bornes PROPOSÉES 15 s / ≤ 10 résultats / 32 KiB / fetch_url 256 KiB http(s) only, refus typés `scheme_refuse`/`type_refuse`/`recherche_desactivee`/`searxng_format_json_desactive`, zéro émission en trois niveaux ; point 4 — garde-fou consommé tel quel, taint du tour `source: searxng`)
- precedent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-gated-externals/tickets/epic-mcp-stdio/tickets/story-client-mcp-stdio-les-outils-du-serveur-arrivent-filtres-a-la.md (E12 S1 — même lane, garde-fou consumed tel quel)
- contract — _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md, table P5 + réseau l.168 (destination sortante opt-in, zéro télémétrie, token si URL publique au-delà du LAN)

## Notes

- Raffinage livré 2026-12-25 (Sofia) : verify replié sur AD-22 points 4–5 — le « zéro émission » est
  une assertion testée à trois niveaux, les bornes reprennent les plafonds AD-12 existants au lieu
  d'inventer.
- Note: bornes PROPOSÉES (recherche 15 s, ≤ 10 résultats, bloc 32 KiB, fetch_url 256 KiB) —
  recalibrage sur les mesures réelles du pilote (discipline AD-10/AD-12).
- Note: l'instance SearXNG est auto-hébergée sur le PC fixe (décision Gilles 2026-12-25) ; recette de
  mise en place au point 7 du contrat AD-22 — installation = geste Gilles AVANT E13 S3 ; cette story
  et S2 ne sont pas bloquées (switch éteint par défaut, tests sur stub).