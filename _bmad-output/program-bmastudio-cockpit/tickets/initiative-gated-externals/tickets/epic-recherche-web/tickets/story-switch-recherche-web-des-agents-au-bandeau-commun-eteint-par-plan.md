---
title: 'Switch Recherche web des agents au bandeau commun, éteint par défaut'
type: feature
ticket: '2'
created: '2026-12-26'
status: ready-for-dev
baseline_revision: 'ae0307e549281f0d25ad123dc76fceece55ce77f'
route: oneshot
route_source: auto
risk: low
review: thorough
review_source: pinned
lenses_ran: []
review_loop_iteration: 0
followup_review_recommended: false
context:
  - bmad-ui/src/reglages.rs
  - bmad-ui/src/main.rs
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-gated-externals/tickets/epic-mcp-stdio/decision-record-externals-p5/decision-record-externals-p5.md
warnings: []
deferred: []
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

## Plan Change Log

## Review Triage Log

## Verification

**Commands:**
- `cargo test -p bmad-ui` -- expected: verts (baseline + nouveau round-trip `url_searxng`)
- `cargo build --workspace` -- expected: exit 0, zéro warning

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
  aucune divergence switch/moteur (miroir à chaque édition), aucune état intermédiaire deviné.
- Régression: WHEN `cargo test -p bmad-ui` et `cargo build --workspace` tournent, the system shall rester
  vert/zéro warning et les onglets existants intacts (captures avant/après).