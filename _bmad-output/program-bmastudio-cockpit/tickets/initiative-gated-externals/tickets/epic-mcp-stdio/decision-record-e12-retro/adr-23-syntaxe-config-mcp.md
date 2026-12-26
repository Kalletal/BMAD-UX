---
title: "AD-23 — Syntaxe de config MCP : une ligne `mcp_serveur = <JSON>` par serveur, format persisté plat (E12 S2)"
template: decision-record
version: 1.0.0
category: decisions
description: "Décision de build E12 S2 consignée a posteriori par la rétro E12 : la config app persiste chaque serveur MCP sur une ligne TOML portant le JSON complet du ServeurMcpMiroir ; pourquoi des lignes plates plutôt qu'une table serde."
not_for: "Le cycle de vie des processus et le garde-fou (AD-22) ; la surface UI (spec gelé mcp-settings-spec.md)."
status: final   # [RECORDED A POSTERIORI] — décision de build E12 S2 (Design Notes plan S2, commit e6d33b5) sous latitude AD-22 (« syntaxe config plate laissée au build ») ; consignée par la rétro E12, reprise validée par délégation Gilles 2026-12-26
created: "2026-12-26"
updated: "2026-12-26"
sources:
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-gated-externals/tickets/epic-mcp-stdio/tickets/story-onglet-serveurs-mcp-cartes-chips-cochables-ajout-inline-et-r-plan.md   # Design Notes S2
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-gated-externals/tickets/epic-mcp-stdio/decision-record-externals-p5/decision-record-externals-p5.md   # AD-22 — persistance du défaut, syntaxe laissée au build
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-gated-externals/tickets/epic-mcp-stdio/epic-mcp-stdio.md   # E12-REQ-01, INV-3, Notes 2026-12-25
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-gated-externals/tickets/epic-mcp-stdio/epic-mcp-stdio-retrospective.md   # rétro E12 — ADR-1, AGG-2/AGG-4
  - bmad-ui/src/reglages.rs   # écriture/lecture `mcp_serveur`, helper cle_config_mcp
  - bmad-core/src/mcp.rs   # ServeurMcpMiroir (shape du JSON)
---

# AD-23 — Syntaxe de config MCP : une ligne `mcp_serveur = <JSON>` par serveur

## Contexte

AD-22 contracte la persistance du défaut MCP en config app (INV-3) mais laisse explicitement la
syntaxe au build (« syntaxe config plate dans l'idiome `reglages.rs` laissée au build » — Notes
épopée 2026-12-25). E12 S2 doit choisir le format persisté des serveurs MCP : nom, commande stdio,
sélection cochée, outils découverts avec leurs schemas.

## Décision

Une ligne TOML par serveur : `mcp_serveur = <JSON>` — le `ServeurMcpMiroir` complet sérialisé en une
ligne (`nom`, `commande`, `outils_coches`, `outils_decouverts` avec schemas). Écrit et relu par
`reglages.rs` (helper `cle_config_mcp` mirroitant `cle_config` — duplication d'idiome volontaire,
Design Notes S2) ; jamais réécrit au boot (test S1 `config_disque_non_reecrite_au_boot`).

## Pourquoi

- **Trade-off réel** : ligne plate (fragile à l'édition manuelle, une ligne peut être longue) vs table
  serde structurée (plus riche, mais schéma implicite et ripple sur le parser plat existant). Choix :
  lignes plates — zéro ripple, idiome déjà en place dans `reglages.rs`.
- **Difficile à inverser** : format persisté dans la config utilisateur dès le premier ajout ; tout
  changement de syntaxe est une migration.
- **Surprenant** : du JSON dans un fichier TOML plat — assumé, consigné ici pour que personne ne le
  « répare » par erreur.

## Ce que ça gouverne

E12-REQ-01 (ajout inline → persistance), INV-3 (config app = source de vérité du défaut ;
`serveurs.jsonl` n'est qu'une trace auxiliaire best-effort). Toute évolution du format = décision
produit neuve avec plan de migration.