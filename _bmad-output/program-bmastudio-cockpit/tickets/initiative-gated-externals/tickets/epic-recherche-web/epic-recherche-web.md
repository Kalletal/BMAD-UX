---
tracker_id: ""
type: epic
title: "Recherche web derrière un switch explicite : zéro émission quand il est éteint"
parent: initiative-gated-externals
covers: ["INIT-05"]
okrs: []
invariants: ["INV-1", "INV-2", "INV-3"]
sources:
  - _bmad-output/program-bmastudio-cockpit/program-bmastudio-cockpit.md   # AC programme l.68 (« recherche web testée derrière activation explicite du switch SearXNG »)
  - _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md   # P5 contrats v2 (table « externes gategardés » : web_search + fetch_url), réseau l.168 (destination sortante SearXNG opt-in, zéro télémétrie)
  - _bmad-output/prototypes/bmad-studio-native/mcp-settings-spec.md   # section « Recherche web — décision associée » (switch simple, sans clé, éteint par défaut — décision Gilles 2026-12-21, comp regfloat.png)
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-gated-externals/tickets/epic-mcp-stdio/decision-record-externals-p5/decision-record-externals-p5.md   # AD-22 [ADOPTED] Gilles 2026-12-25 — points 4–5 (garde-fou + client SearXNG) + point 7 (recette instance) consommés par ce epic
companions: []
after: [epic-mcp-stdio]
refined: true
status: done
risk: medium   # première destination sortante de l'app (SearXNG) — mais opt-in strict : éteint par défaut, zéro émission prouvée
---

# Recherche web derrière un switch explicite : zéro émission quand il est éteint (P5 — E13)

## Description

P5 ouvre la première destination sortante de l'app au-delà du serveur d'inférence, sous la contrainte
posée par Gilles : **aucun fournisseur à clé API** — les seuls moteurs réellement sans clé sont
compatibles SearXNG (auto-hébergé ou instance publique). Un seul moteur réel ⇒ pas d'écran ni d'onglet
dédié : un **switch simple « Recherche web des agents »** au bandeau commun de Réglages (visible quel
que soit l'onglet actif — décision Gilles 2026-12-21, aligné sur le comp approuvé `regfloat.png`),
**éteint par défaut — zéro recherche émise**, cohérent zéro-token. Tavily/Brave/Exa sont exclus par la
contrainte sans-clé.

Activé, le moteur expose `web_search` + `fetch_url` via l'instance SearXNG configurée (sans clé) ; les
résultats sont du contenu externe : marqués non fiables (préfixe au fil + champs `externe`/`source` au
ledger et aux événements), jamais déclencheurs d'un enchaînement d'outils sans confirmation utilisateur
— le **mécanisme AD-22 point 4 (marquage aux deux endroits + taint du tour via la surface d'approbation
V8 existante) s'applique tel quel, sans variante**. Ce epic s'éxecute **après E12** (même lane
`bmad-engine/src/lib.rs` + mécanisme garde-fou partagé) — jamais en parallèle. L'instance SearXNG est
**auto-hébergée sur le PC fixe** (décision Gilles 2026-12-25) ; recette de mise en place au point 7 du
contrat AD-22 — installation = geste Gilles avant S3, S1/S2 non bloquées (switch éteint par défaut,
tests sur stub).

## Outcome

Rien de sortant n'est activé sans geste explicite : le switch éteint = zéro recherche émise (prouvé) ;
activé, une recherche réelle derrière activation explicite rapporte des résultats marqués non fiables,
jamais déclencheurs sans confirmation — et l'AC programme INIT-05 est testée.

## OKRs

Pas d'OKR numérique en source (`okrs: []`) ; le chiffrage réseau/latence SearXNG n'est pas contracté
en P5 (pas de promesse de débit — même posture que P4).

| ID | Measure | Baseline | Passable | Good | Excellent | How Measured | Owning Stories |
| --- | --- | --- | --- | --- | --- | --- | --- |
| — | Aucun (pas d'OKR en source) | — | Switch éteint = zéro émission prouvé | idem + recherche réelle derrière activation | idem + garde-fou observé live | Test hitl + preuves datées + relecture ledger | S1–S3 ; preuve : S3 |

## Invariants

- **INV-1 — Zéro token, zéro émission sans geste :** IF le switch est éteint (défaut), THEN aucune
  recherche n'est émise et aucun appel sortant vers SearXNG n'a lieu — la détection du switch ne
  déclenche rien ; une recherche exige le geste explicite d'activation puis le geste de demande.
- **INV-2 — Jamais de faux état :** le switch dit l'état réel (éteint = « zéro recherche émise »,
  jamais un état intermédiaire deviné) ; les résultats web sont honnêtement marqués non fiables —
  jamais présentés comme la vérité du projet.
- **INV-3 — Le filesystem est la base de données :** les résultats web consignés au ledger JSONL le
  restent marqués non fiables ; rien n'est réécrit ni purgé ; la config (instance SearXNG, état du
  switch) vit sur disque en config app.

## Requirements

<!-- Dérivées 2026-12-25 au slicing P5 : section « Recherche web » du spec gelé mcp-settings-spec
(décision Gilles 2026-12-16/2026-12-21), table P5 du solution design (web_search + fetch_url, SearXNG
sans clé), réseau l.168 (destination sortante opt-in, zéro télémétrie), AC programme INIT-05 (l.68).
Le HOW (client SearXNG, timeouts, plafonds, mécanisme garde-fou) vit dans le contrat du run arch E12
— ces lignes dirent le WHAT observable. -->

- **E13-REQ-01 — Switch éteint par défaut :** le switch « Recherche web des agents » (bandeau commun
  de Réglages, visible tous onglets — wording figé 2026-12-21) shall être éteint par défaut ; dans cet
  état, zéro recherche émise et zéro appel sortant — rien de sortant ne s'active sans geste explicite.
- **E13-REQ-02 — Outils web activés :** switch activé, l'app shall exposer `web_search` + `fetch_url`
  via l'instance SearXNG configurée par l'utilisateur (sans clé) ; les résultats shall être marqués
  non fiables dans la boucle bornée E08 (mêmes garde-fous, whitelist élargie par la révision Annexe A).
- **E13-REQ-03 — Garde-fou dur appliqué :** le contenu web shall jamais déclencher un enchaînement
  d'outils sans confirmation utilisateur — le mécanisme E12 (marquage non fiable + confirmation)
  s'applique tel quel aux résultats SearXNG, sans variante.
- **E13-REQ-04 — Testé derrière activation explicite :** la recherche web shall être testée derrière
  activation explicite du switch (AC programme INIT-05) — preuve datée (captures + ledger) ; l'état
  éteint shall prouver zéro recherche émise.

## Story Coverage Matrix

| Story | Chunky Vertical Slice | Requirements Covered | Binding Invariants | OKRs Moved |
| --- | --- | --- | --- | --- |
| **S1** | Client SearXNG moteur : instance configurée sans clé, `web_search`/`fetch_url` dans la boucle bornée, zéro émission hors switch, résultats marqués + garde-fou E12 appliqué — lane `bmad-engine/src/lib.rs` (série E12) | E13-REQ-01 à E13-REQ-03 | INV-1, INV-3 | — |
| **S2** | Switch « Recherche web des agents » au bandeau commun (wording figé 2026-12-21, comp regfloat.png), éteint par défaut, persisté — lane `bmad-ui/` après S1 (état moteur) | E13-REQ-01 | INV-1, INV-2 | — |
| **S3** | Test hitl : recherche réelle derrière activation explicite sur l'instance tranchée au run arch + preuve « zéro émise quand éteint » — captures + ledger (AC programme) | E13-REQ-01, E13-REQ-02, E13-REQ-04 | INV-1, INV-2, INV-3 | — |

## Done when

- [x] Switch éteint (défaut) : zéro recherche émise, zéro appel sortant — preuve (logs/listings), rien de sortant sans geste. — S1 : specs web NON publiées éteint (gate niveau 1, tests moteur) + refus typé niveau 2 pincé ; S3 : phases OFF zéro `tool_call` au ledger + refus honnête modèle (`evidence-e13-s3-recherche-web/README.md`, formulation exacte post-triage EC1).
- [x] Activé : `web_search` + `fetch_url` apportent leurs résultats à la session via l'instance SearXNG configurée (sans clé), résultats marqués non fiables. — S3 live : ledger `externe: true` + `source: searxng/web_search|fetch_url`, web_search réel « 10 résultats retenus sur 28 », fetch_url chemin heureux boucle locale (17811 octets) ; S1 : tests stub ; S2 : miroir `ConfigurerMcp`.
- [x] Garde-fou dur : contenu web jamais déclencheur d'un enchaînement sans confirmation — mécanisme E12 appliqué tel quel (test). — S3 live : dialogue V8 « enchaînement après contenu externe non fiable : searxng/web_search » capturé, DEUX issues documentées (refus `refus_utilisateur` au ledger puis approbation exécutée) ; mécanisme E12 consommé tel quel, aucun test skipped.
- [x] Recherche web testée derrière activation explicite du switch (AC programme INIT-05) — preuve datée, rien de fabriqué. — S3 : run 2026-12-26 23:46→23:56, captures 01→21 + ledger relu + sha256, geste switch réel capturé ; RIEN de fabriqué (probes octet-identiques documentées honnêtement).
- [x] Revue visuelle AGENTS.md : switch au bandeau commun visible tous onglets (wording figé 2026-12-21), captures dans le plan. — S2 : `evidence-e13-s2-switch-web/` (00→04 + zooms), wording pincé au pixel, plan S2 Implementation Notes.
- [x] Zéro télémétrie ; aucun autre appel sortant que le serveur d'inférence configuré et l'instance SearXNG opt-in (solution-design l.168). — S1 : « Aucun en-tête traçable (zéro télémétrie) » au fetcher/client ; S3 : sortants observés = inférence (100.122.213.77:1234) + SearXNG dédié 127.0.0.1:8888 uniquement ; finding F2 d'environnement tracé (sortant externe bloqué côté process app — pas un appel supplémentaire).

## Boundaries

- Non-goal : fournisseurs à clé API (Tavily/Brave/Exa exclus par la contrainte sans-clé) ; écran ou
  onglet dédié à la recherche (un seul switch au bandeau — décision 2026-12-21) ; télémétrie ;
  promesse de débit/latence (même posture que P4, gate P6).
- Non-goal : mécanisme garde-fou (construit dans E12 — consumed tel quel, pas de variante web).
- Touch point: boucle outil bornée (`bmad-engine/src/lib.rs` — mêmes lane qu'E12, série) ; bandeau
  commun de Réglages (`bmad-ui/src/reglages.rs`) ; instance SearXNG = destination sortante opt-in
  (config app, URL sans clé).

## Clôture

- 2026-12-26 — Epic CLOS sous mandat global Gilles 2026-12-26 : S1 (`ae0307e`/`187a995`), S2
  (`43fdb5e`/`c639921`), S3 (`dd10f81`) tous `done` sur le board (revue thorough 4 lentes chacun +
  revue visuelle S2 au terme + preuve hitl S3 au terme) ; Done when 6/6 cochées avec références de
  preuve ci-dessus. Réro E13 : voir `epic-recherche-web-retrospective.md`. Validation a posteriori
  disponible pour Gilles (décisions d'orchestration tracées aux plans S1-S3).

## References

- contract — _bmad-output/program-bmastudio-cockpit/tickets/initiative-gated-externals/tickets/epic-mcp-stdio/decision-record-externals-p5/decision-record-externals-p5.md (AD-22, [ADOPTED] Gilles 2026-12-25 — point 4 garde-fou consommé tel quel, point 5 client SearXNG + zéro émission en trois niveaux + bornes PROPOSÉES, point 7 recette d'installation instance)
- [contract — _bmad-output/prototypes/bmad-studio-native/mcp-settings-spec.md, section « Recherche web — décision associée » (GELÉ : switch simple, sans clé, éteint par défaut — décision Gilles 2026-12-16, wording 2026-12-21)]
- [contract — _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md, table P5 (web_search + fetch_url, SearXNG sans clé) + réseau l.168 (destination sortante opt-in, zéro télémétrie, token si URL publique au-delà du LAN)]
- [parent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-gated-externals/initiative-gated-externals.md, Description + Notes (open question instance SearXNG)]
- [precedent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-gated-externals/tickets/epic-mcp-stdio/epic-mcp-stdio.md (E12 — garde-fou dur + révision Annexe A consommés par ce epic)]

## Notes

- Decision: 2026-12-25 — package P5 approuvé par Gilles (« oui ») : ce epic E13 `epic-recherche-web` après E12 (voie partagée — jamais en parallèle, même lane moteur + garde-fou construit dans E12) ; 3 stories (S1 moteur client SearXNG, S2 switch bandeau commun, S3 test hitl = AC programme) ; raffinage après le record du run arch E12 [ADOPTED] (client SearXNG + mécanisme garde-fou repliés mot pour mot).
- Note: 2026-12-25 — open question de l'initiative RÉGLÉE par Gilles : instance SearXNG = **auto-hébergée sur le PC fixe** (vs publique). Le switch reste éteint par défaut ; E13 S1/S2 n'étaient pas bloquées par cette question, S3 (test réel) l'était — réglée. Accès local/LAN uniquement → pas de token requis (solution-design l.168) ; installation Docker + URL en config app : détails au run arch (question 7 du brief resserrée sur la mise en place).
- Decision: 2026-12-25 — raffinage livré (Sofia) : contrat AD-22 [ADOPTED] replié mot pour mot dans les trois stories — S1 moteur (point 5 : client reqwest 0.12 `GET <url>/search?format=json` sans clé/cookie/télémétrie, bornes PROPOSÉES 15 s / ≤ 10 résultats / bloc 32 KiB / `fetch_url` 256 KiB http(s) only + redirections ≤ 3 + types texte seuls, refus typés `scheme_refuse`/`type_refuse`/`recherche_desactivee`/`searxng_format_json_desactive`, zéro émission switch éteint prouvé en test trois niveaux ; point 4 consommé tel quel — taint du tour `source: searxng`) ; S2 UI (switch bandeau commun wording figé + persistance switch/`url_searxng` en config app miroitée `ConfigurerMcp` — placement du champ URL laissé à la discrétion de Gilles, minimal proposé champ inline au bandeau) ; S3 test hitl (AC programme INIT-05 ; recette installation point 7 : conteneur seul + `settings.yml` `search.formats: [html, json]` — piège 403 contracté, readiness curl 200 ; installation = geste Gilles avant S3). Epic `refined: true`, stories `refined: false` en attente d'approbation Gilles ; tickets.toml verify aligné sur les trois ; checks : status/trace clean.
- Decision: 2026-12-25 — raffinage approuvé par Gilles (« oui ») : les 3 Refined Stories validées, `refined: true` passé aux trois fichiers ; E13 entre en build après la fermeture d'E12 (S1 moteur, S2 UI après S1, S3 test hitl après S1+S2) ; installation SearXNG PC fixe = geste Gilles avant S3 (recette point 7). Check : status/trace clean.
