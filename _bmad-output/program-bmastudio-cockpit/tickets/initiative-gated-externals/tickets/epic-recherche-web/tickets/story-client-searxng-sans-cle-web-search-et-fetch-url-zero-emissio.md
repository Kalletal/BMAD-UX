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

Côté moteur, la recherche web gategardée : un client **SearXNG sans clé** (l'instance est configurée
par l'utilisateur — URL en config app ; aucun fournisseur à clé : Tavily/Brave/Exa exclus par la
contrainte posée par Gilles). Quand le switch « Recherche web des agents » est **activé**, les outils
`web_search` + `fetch_url` sont exposés à la boucle bornée E08 (mêmes garde-fous, whitelist élargie
par la révision Annexe A du run arch E12). **Éteint (défaut) : zéro recherche émise, zéro appel
sortant** — la détection du switch ne déclenche rien (INV-1).

Les résultats web sont du contenu externe : marqués non fiables au ledger (INV-3), jamais
déclencheurs d'un enchaînement d'outils sans confirmation utilisateur — le **mécanisme garde-fou
d'E12 s'applique tel quel**, sans variante. Timeouts et plafonds de taille selon le contrat du run
arch E12. Lane `bmad-engine/src/lib.rs` — série E12 (même lane, gate d'épopée).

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
  geste ; `INV-3` — résultats web consignés au ledger marqués non fiables, config (instance, état du
  switch) sur disque, rien n'est réécrit ni purgé.
- Must not change : la boucle bornée E08 garde ses garde-fous durs ; le mécanisme garde-fou E12 est
  consumed tel quel — pas de variante web.
- Non-goal : fournisseurs à clé ; écran/onglet dédié (S2 pose le seul switch) ; télémétrie ; promesse
  de débit ; surface UI (S2) ; test réel (S3).

## Verification

- Tests : switch éteint = **zéro appel sortant** (mock/capture réseau — aucun hit HTTP) ; activé =
  `web_search`/`fetch_url` via l'instance configurée, résultats plafonnés (taille/timeouts du contrat
  arch) et marqués non fiables ; garde-fou : un enchaînement déclenché par du contenu web = refusé
  sans confirmation (mécanisme E12, test) ; `fetch_url` borné (pas d'écriture hors racine, pas
  d'exécution).
- Zéro télémétrie : aucun autre appel sortant que le serveur d'inférence configuré et l'instance
  SearXNG opt-in (solution-design l.168).
- `cargo test --workspace` vert, zéro warning ; aucune surface UI (S2 le prouve visuellement).
- Raffinage : ce draft ne devient `refined: true` qu'après le record du run arch E12 [ADOPTED]
  (client SearXNG + mécanisme garde-fou), contrat replié mot pour mot.