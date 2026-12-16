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

- Open question: instance SearXNG retenue — auto-hébergée sur le PC fixe ou publique ? (Gilles + Winston, début P5 ; switch éteint par défaut dans les deux cas.)
- Assumption: seuil d'outils actifs mesuré en P5 (~10 visé).