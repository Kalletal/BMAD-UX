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
SearXNG tranchée au run arch (auto-hébergée sur le PC fixe ou publique — open question de
l'initiative) : `web_search`/`fetch_url` rapportent leurs résultats à la session **marqués non
fiables**, et aucun enchaînement d'outils n'est déclenché par le contenu web sans confirmation. Dans
la même session : preuve **« zéro recherche émise » switch éteint** (logs/listings — aucun appel
sortant). Captures avant/pendant/après au plan (AGENTS.md) + relecture ledger (résultats web marqués,
historique intégral — INV-3).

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

- Binding invariants : `INV-1` — chaque phase est un geste explicite de Gilles (activation, recherche) ;
  éteint = zéro émission prouvée ; `INV-2` — les états affichés disent la vérité pendant le test ;
  `INV-3` — ledger relu après test : résultats web marqués non fiables, historique intégral intact.
- Must not change : l'instance de Gilles n'est jamais pilotée (instance dédiée, SIGTERM propre —
  discipline E11/bug id 11) ; aucune preuve fabriquée ni capture inexistante revendiquée.
- Non-goal : code (story de test — repli backlog des écarts, jamais de patch ad hoc hors story) ;
  renégocier le spec ou l'AC.

## Verification

- Preuve rien de fabriqué : chaque capture citée existe sur disque dans un dossier d'evidence daté
  (idiom `_bmad-output/evidence-e13-s3-recherche-web/`) ; ledger relu `cat` + jq : résultats web
  marqués non fiables, historique intégral (INV-3).
- Preuve zéro-émission : listing des appels sortants (ou logs moteur) vide hors activation explicite.
- Garde-fou observé live : aucun enchaînement d'outils déclenché par le contenu web sans confirmation
  (observation consignée, captures).
- SIGTERM propre de l'instance dédiée après toutes les captures ; config re-diffée identique.
- Raffinage : ce draft ne devient `refined: true` qu'après le record du run arch E12 [ADOPTED] et la
  décision d'instance SearXNG (Gilles + run arch), contrat replié mot pour mot.