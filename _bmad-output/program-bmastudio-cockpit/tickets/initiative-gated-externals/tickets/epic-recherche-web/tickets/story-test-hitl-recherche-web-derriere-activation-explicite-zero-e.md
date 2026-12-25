---
id: 3
type: story
title: "Test hitl : recherche web derrière activation explicite, zéro émise quand éteint"
parent: epic-recherche-web
covers: [E13-REQ-01, E13-REQ-02, E13-REQ-04]
invariants: [INV-1, INV-2, INV-3]
context: [_bmad-output/evidence-e11-s3-survie-compactage/README.md, bmad-engine/src/lib.rs]
after: [1, 2]
refined: false
hitl: true
risk: low
---

# Test hitl : recherche web derrière activation explicite, zéro émise quand éteint

## Description

Story de test hitl — idiom E08 S5 / E09 S3 / E11 S3 / E12 S3 : cette story **teste l'AC programme
INIT-05** (« recherche web testée derrière activation explicite du switch SearXNG »). Gilles active
explicitement le switch « Recherche web des agents », mène une recherche réelle sur l'instance
SearXNG **auto-hébergée sur son PC fixe** (décision Gilles 2026-12-25) : `web_search`/`fetch_url`
rapportent leurs résultats à la session **marqués non fiables** (`source: searxng` au fil +
`externe`/`source` au ledger), et aucun enchaînement d'outils n'est déclenché par le contenu web sans
confirmation — le taint du tour est observé live (après un résultat externe, tout appel ultérieur du
même tour passe par l'approbation V8). Dans la même session : preuve **« zéro recherche émise » switch
éteint** (logs/listings — aucun appel sortant ; tout appel tenté hors activation porte le refus typé
`recherche_desactivee`). Captures avant/pendant/après au plan (AGENTS.md) + relecture ledger
(résultats web marqués, historique intégral — INV-3).

**Avant la démo — installation SearXNG (geste Gilles sur le PC fixe, recette AD-22 point 7)** :
conteneur seul (pas le compose core+valkey — le limiter est fait des instances publiques), port hôte
8888 → conteneur 8080, volumes `~/searxng/config` et `~/searxng/data`, `--restart unless-stopped`.
**Point décisif** : `~/searxng/config/settings.yml` minimal — `use_default_settings: true`,
`server.secret_key` (`openssl rand -hex 32` — le défaut expédié est jetable), `server.limiter: false`,
`search.formats: [html, json]` : `format=json` répond **403 tant que le format n'est pas listé**.
Accès local/LAN uniquement → **pas de token** (l.168) ; config app :
`url_searxng = "http://<ip-pc-fixe>:8888"`. **Readiness avant démo** :
`curl 'http://<ip-pc-fixe>:8888/search?q=test&format=json'` → HTTP 200 avec tableau `results` ; un 403
= la ligne `formats` manque (cause typée `searxng_format_json_desactive`). L'installation est un geste
de Gilles AVANT cette story — E13 S1/S2 n'étaient pas bloquées (switch éteint, tests sur stub).

## Requirements

- **E13-REQ-01 — Switch éteint par défaut :** le switch « Recherche web des agents » (bandeau commun
  de Réglages, visible tous onglets — wording figé 2026-12-21) shall être éteint par défaut ; dans cet
  état, zéro recherche émise et zéro appel sortant — rien de sortant ne s'active sans geste explicite.
- **E13-REQ-02 — Outils web activés :** switch activé, l'app shall exposer `web_search` + `fetch_url`
  via l'instance SearXNG configurée par l'utilisateur (sans clé) ; les résultats shall être marqués
  non fiables dans la boucle bornée E08 (mêmes garde-fous, whitelist élargie par la révision Annexe A).
- **E13-REQ-04 — Testé derrière activation explicite :** la recherche web shall être testée derrière
  activation explicite du switch (AC programme INIT-05) — preuve datée (captures + ledger) ; l'état
  éteint shall prouver zéro recherche émise.

## Invariants & Boundaries

- Binding invariants : `INV-1` — chaque phase est un geste explicite de Gilles (installation,
  activation, recherche) ; éteint = zéro émission prouvée ; `INV-2` — les états affichés disent la
  vérité pendant le test (instance injoignable ou format JSON désactivé = échec honnête typé, jamais
  un faux « Connecté ») ; `INV-3` — ledger relu après test : résultats web marqués non fiables,
  historique intégral intact.
- Must not change : l'instance de Gilles n'est jamais pilotée (instance dédiée, SIGTERM propre —
  discipline E11/bug id 11) ; aucune preuve fabriquée ni capture inexistante revendiquée.
- Non-goal : code (story de test — repli backlog des écarts, jamais de patch ad hoc hors story) ;
  renégocier le spec ou l'AC ; exposition publique au-delà du LAN (alors décision produit token +
  https — jamais par défaut).

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| Readiness | `curl 'http://<ip-pc-fixe>:8888/search?q=test&format=json'` avant démo | HTTP 200 avec tableau `results` — un 403 = ligne `search.formats` manquante (recette AD-22 point 7, cause typée `searxng_format_json_desactive`) | Curl consigné au plan |
| [E13-REQ-02] | Switch activé (geste explicite), recherche réelle | `web_search`/`fetch_url` rapportent leurs résultats marqués non fiables : préfixe `[CONTENU EXTERNE NON FIABLE — source: searxng/…]` au fil, ≤ 10 résultats, snippets tronqués, HTML complet jamais au fil ; captures avant/pendant/après | Démo hitl + captures AGENTS.md |
| [E13-REQ-03 via REQ-02] | Contenu web dans un tour, puis appel d'outil ultérieur du même tour | Approbation V8 demandée (« enchaînement après contenu externe non fiable : searxng/… ») — taint observé live, exécution ou refus selon la décision de Gilles ; observation consignée | Démo hitl + captures |
| [E13-REQ-01] | Switch éteint | Listing des appels sortants (ou logs moteur) vide hors activation explicite — zéro recherche émise ; tout appel tenté hors activation = refus `recherche_desactivee` tracé | Logs/listings + ledger relu |
| [E13-REQ-04] | Fin de test | Preuve datée (captures + ledger) : résultats web marqués `externe`/`source`, historique intégral intact (INV-3) — AC programme INIT-05 testée | `cat` + jq + captures au plan |
| Propreté | Fin de test | SIGTERM propre de l'instance dédiée après toutes les captures ; config re-diffée identique | Diff + processus vérifiés |

- Preuve rien de fabriqué : chaque capture citée existe sur disque dans un dossier d'evidence daté
  (`_bmad-output/evidence-e13-s3-recherche-web/`, idiom `_bmad-output/evidence-e11-s3-…/`).
- Raffinage : livré 2026-12-25 (Sofia) — contrat AD-22 [ADOPTED] (points 5 et 7) + décision instance
  repliés mot pour mot ; ce draft passe `refined: true` sur approbation Gilles (pattern E11).

Verify : dossier d'evidence daté complet (readiness curl + captures + ledger relu) ; AC programme
INIT-05 testée derrière activation explicite — rien de fabriqué.

## References

- parent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-gated-externals/tickets/epic-recherche-web/epic-recherche-web.md, Requirements E13-REQ-01/02/04 + Done when
- contrat — AD-22 livrée [ADOPTED] Gilles 2026-12-25 : _bmad-output/program-bmastudio-cockpit/tickets/initiative-gated-externals/tickets/epic-mcp-stdio/decision-record-externals-p5/decision-record-externals-p5.md (point 7 — recette d'installation : conteneur seul, settings.yml décisif `search.formats: [html, json]`, piège 403, readiness curl, pas de token sur LAN ; point 5 — zéro émission et échec honnête `searxng_format_json_desactive`)
- contract — AC programme _bmad-output/program-bmastudio-cockpit/program-bmastudio-cockpit.md l.68 (« recherche web testée derrière activation explicite du switch SearXNG »)
- precedent — _bmad-output/evidence-e11-s3-survie-compactage/README.md (runbook démo hitl + evidence datée)
- decision — instance SearXNG auto-hébergée sur le PC fixe : Gilles 2026-12-25 (Notes de l'initiative ; open question réglée)

## Notes

- Raffinage livré 2026-12-25 (Sofia) : verify replié sur AD-22 points 5/7 — la recette d'installation
  et son piège 403 sont contractés ici pour que la démo ne les redécouvre pas à la dure.
- Note: installation SearXNG = geste Gilles sur le PC fixe AVANT cette story (recette point 7) ;
  E13 S1/S2 n'étaient pas bloquées (switch éteint par défaut, tests sur stub).
- Note: l'image `latest` dérive — épinglage par digest au choix de Gilles à l'installation (option,
  pas contrat — AD-22 point 7).