---
tracker_id: ""
type: initiative
title: "Les outils externes arrivent gategardés, jamais silencieusement"
parent: program-bmastudio-cockpit
covers: ["INIT-05"]
okrs: []
sources:
  - _bmad-output/program-bmastudio-cockpit/program-bmastudio-cockpit.md
  - _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md   # P5, Annexe A externes, flux serveurs MCP
  - _bmad-output/prototypes/bmad-studio-native/mcp-settings-spec.md                       # contrat écran MCP — status final (validé Gilles 2026-12-16) : stdio local seul, sélection par session persistée
companions: []
after: [initiative-tool-loop-flows, initiative-native-views]
status: done
risk: medium   # garde-fous anti-injection durs (contenu externe jamais déclencheur sans confirmation) ; transport remote exclu
---

# Les outils externes arrivent gategardés, jamais silencieusement (P5)

## Description

Client MCP stdio via crate `rmcp`, local uniquement : au premier affichage de l'onglet MCP, listing et test des serveurs configurés avec le même langage que l'inférence (« Connecté » / « Injoignable — vérifie la commande »), chaque processus tiers affiché en carte ; chips d'outils cochables par serveur, sélection par session qui devient le défaut persistant (override ponctuel au lancement sans réécriture du défaut), retrait derrière confirmation explicite, ~10 outils actifs visé. Recherche web : switch SearXNG sans clé en Réglages, éteint par défaut — zéro recherche émise ; contenu externe marqué non fiable, jamais déclencheur d'un enchaînement d'outils sans confirmation utilisateur (garde-fou dur).

## Outcome

Un serveur stdio ajouté apporte ses outils filtrés à la session et le défaut survit au redémarrage ; rien de sortant n'est activé sans geste explicite de Gilles.

## References

- [contract — _bmad-output/prototypes/bmad-studio-native/mcp-settings-spec.md (final, ne pas rouvrir sans décision produit)]
- [solution-design — section Integration (flux serveurs MCP) + Annexe A (P5)]

## Notes

- Decision: 2026-12-25 — instance SearXNG tranchée par Gilles : **auto-hébergée sur le PC fixe** (plutôt qu'une instance publique) — l'open question était réglée par le run arch + Gilles, elle est tranchée directement : le switch « Recherche web des agents » reste éteint par défaut dans tous les cas ; accès local/LAN uniquement → pas de token requis (solution-design l.168) ; installation (conteneur Docker) + URL en config app = détails au run arch (question 7 du brief, resserrée sur la mise en place). E13 S3 débloquée de ce côté.
- Assumption: seuil d'outils actifs mesuré en P5 (~10 visé).
- Decision: 2026-12-25 — package P5 approuvé par Gilles (« oui ») : découpe en E12 `epic-mcp-stdio` (client MCP stdio rmcp, chips par session, défaut persisté + override, retrait derrière confirmation, garde-fou dur sur les résultats MCP — 3 stories dont preuve hitl avec mesure du seuil ~10) + E13 `epic-recherche-web` après E12 (switch « Recherche web des agents » bandeau commun éteint par défaut, client SearXNG sans clé, web_search/fetch_url, test hitl = AC programme — 3 stories). Run arch Winston intégré à E12 (brief `winston-brief-externals-p5.md` — rmcp/cycle de vie/persistance/garde-fou/révision Annexe A/mesure seuil + instance SearXNG tranchée avec Gilles) ; raffinage des 6 stories après son record [ADOPTED]. Pas de run Sally : mcp-settings-spec gelé (2026-12-16) + switch décidé (2026-12-21) — addendum seulement si le run révèle une surface neuve. E13 série E12 (même lane moteur + garde-fou partagé, jamais en parallèle). Numéros globaux E12/E13 (P6 = E14+ au découpage). Conteneurs ouverts, stories `refined: false` en attente du record arch.
- Decision: 2026-12-25 — raffinage P5 approuvé par Gilles (« oui ») : les 6 Refined Stories validées (`refined: true`) — contrat AD-22 [ADOPTED] replié mot pour mot ; E12 entre en build (S1 moteur buildable, aucun gate dans l'initiative ; S2 UI après S1 ; S3 preuve hitl après S1+S2), E13 après la fermeture d'E12 (même lane moteur + garde-fou partagé) ; geste Gilles : installation Docker SearXNG sur le PC fixe avant E13 S3 (recette point 7 du record) ; check : status/trace clean.
- Decision: 2026-12-26 — **Initiative CLOS** sous mandat global Gilles (« enchaîne… jusqu'à la fin ») :
  E12 `epic-mcp-stdio` et E13 `epic-recherche-web` tous deux `done` avec rétros `accepted-with-open-
  items` (items ouverts tracés aux rétros, aucun bloquant) ; Outcome atteint — rien de sortant
  s'active sans geste explicite (preuve hitl E12 S3 défaut-survit-redémarrage + E13 S3 zéro émission
  / activation explicite / V8 deux issues) ; bookkeeping programme : case INIT-05 cochée avec preuves.
  Validation a posteriori disponible pour Gilles (décisions d'orchestration tracées aux plans/évidence).
