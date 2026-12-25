---
id: 1
type: story
title: "Client MCP stdio : les outils du serveur arrivent filtrés à la session, le défaut se persiste"
parent: epic-mcp-stdio
covers: [E12-REQ-03, E12-REQ-04, E12-REQ-06]
invariants: [INV-1, INV-3]
context: [bmad-engine/src/lib.rs, bmad-engine/tests/integration.rs, Cargo.toml, bmad-core/src/ledger.rs]
after: []
refined: false
hitl: false
risk: medium
---

# Client MCP stdio : les outils du serveur arrivent filtrés à la session, le défaut se persiste

## Description

Côté moteur, la voie externe de P5 : un client MCP **stdio local uniquement** (crate `rmcp`, contrat
du run arch) pilote des processus tiers — spawn, test de connexion, kill, discipline SIGTERM (précédent
bug backlog id 11). Les outils découverts d'un serveur sont exposés à la boucle bornée E08 (mêmes
garde-fous, whitelist élargie par la révision Annexe A du run arch), **filtrés par la sélection de
session** (cochés exposés, décochés exclus — jamais tout-en-um). La sélection cochée devient le défaut
persisté en config app : il survit au redémarrage, et un override ponctuel au lancement ne le réécrit
jamais. Le garde-fou dur s'applique aux résultats d'outils MCP : contenu externe marqué non fiable,
jamais déclencheur d'un enchaînement d'outils sans confirmation utilisateur — mécanisme tranché par le
contrat arch (marquage à l'assemblage + surface de confirmation, approbation P4 ou neuve).

Lane `bmad-engine/src/lib.rs` — mêmes lane que la boucle E08, le gestionnaire E09 et le compactage
E11 ; série avec E13 (voie partagée).

## Requirements

- **E12-REQ-03 — Sélection d'outils par session :** des chips cochables par serveur shall exposer à
  la session uniquement les outils cochés (décoché = barré) — jamais tout-en-um ; l'ensemble filtré
  atteint la boucle bornée du moteur (E08) : mêmes garde-fous, même whitelist élargie par la révision
  Annexe A du run arch.
- **E12-REQ-04 — Défaut persistant :** la sélection cochée shall devenir le défaut des prochaines
  sessions (persistée, survit au redémarrage) ; un override ponctuel au lancement de session shall ne
  jamais réécrire le défaut.
- **E12-REQ-06 — Garde-fou dur :** les résultats d'outils MCP (contenu externe) shall être marqués
  non fiables et jamais déclencher un enchaînement d'outils sans confirmation utilisateur — le
  mécanisme exact (marquage à l'assemblage, surface de confirmation : approbation P4 ou neuve) est
  tranché par le contrat du run arch.

## Invariants & Boundaries

- Binding invariants : `INV-1` — zéro processus tiers ni appel modèle hors geste explicite (spawn
  suivi d'un geste : ajout, sélection devenue défaut ; override = geste) ; `INV-3` — config app sur
  disque pour serveurs et défauts, ledger JSONL garde les appels avec résultats externes marqués,
  rien n'est réécrit ni purgé.
- Must not change : la boucle bornée E08 garde ses garde-fous durs (pas d'outil shell générique,
  écriture confinée à la racine projet, sortie destructrice derrière bouton explicite) — les outils
  MCP passent par elle, ils ne la contournent pas.
- Non-goal : transport MCP distant, auth, marketplace (spec gelé) ; install de paquets depuis l'app ;
  surface UI (S2) ; mesure du seuil ~10 (S3).

## Verification

- Tests glue purs sur un faux serveur stdio : spawn → listing outils → test de connexion → kill ;
  ensemble d'outils filtré selon la sélection (cochés exposés, décochés exclus) ; persistance config
  → lue à chaque assemblage de session ; override ponctuel ne réécrit pas le défaut ; redémarrage
  (relecture disque) préserve le défaut.
- Garde-fou : un appel outil déclenché par un résultat externe marqué non fiable = refusé sans
  confirmation utilisateur (test), confirmé selon le mécanisme du contrat arch.
- Zéro spawn silencieux : ajouter/lister/tester est local, zéro requête modèle hors geste (INV-1).
- `cargo test --workspace` vert, zéro warning ; aucun changement UI (S2 le prouve visuellement).
- Raffinage : ce draft ne devient `refined: true` qu'après le record du run arch [ADOPTED], contrat
  replié mot pour mot (précédent E11/AD-21).