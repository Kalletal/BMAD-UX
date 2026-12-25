---
id: 3
type: story
title: "Preuve hitl : serveur stdio réel, défaut survit au redémarrage, seuil ~10 mesuré"
parent: epic-mcp-stdio
covers: [E12-REQ-03, E12-REQ-04, E12-REQ-06]
invariants: [INV-1, INV-2, INV-3]
context: [_bmad-output/evidence-e11-s3-survie-compactage/README.md, bmad-engine/src/lib.rs]
after: [1, 2]
refined: false
hitl: true
risk: medium
---

# Preuve hitl : serveur stdio réel, défaut survit au redémarrage, seuil ~10 mesuré

## Description

Story de preuve (geste hitl) — idiom E08 S5 / E09 S3 / E11 S3 : Gilles mène la démo sur son LM Studio
réel. Un **vrai serveur MCP stdio** est ajouté via l'app (commande réelle, ex. `npx -y` d'un serveur
officiel du protocole) : ses outils découverts arrivent cochés par défaut, exposés à une session et
**filtrés par chips** (décocher un outil le retire de la session). **Redémarrage de l'app** → le
défaut coché survit (relu du disque, pas d'état en mémoire). **Override ponctuel** au lancement →
ne réécrit pas le défaut. Dans la même session : **mesure du seuil d'outils actifs** (~10 visé,
assumption solution-design l.193) selon la méthode du contrat arch — données brutes consignées pour
Gilles + le run arch ; le spec gelé ne se rouvre que par sa décision produit. Captures
avant/pendant/après au plan (AGENTS.md) + relecture ledger : résultats d'outils externes marqués non
fiables (INV-3), historique intégral intact.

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

- Binding invariants : `INV-1` — rien ne naît sans geste (chaque phase de la démo est un geste de
  Gilles) ; `INV-2` — les états affichés disent la vérité pendant toute la démo (« Connecté »,
  chips, pill) ; `INV-3` — ledger complet relu après démo, résultats externes marqués, rien réécrit.
- Must not change : l'instance de Gilles n'est jamais pilotée (instance dédiée, SIGTERM propre —
  discipline E11/bug id 11) ; aucune preuve fabriquée ni capture inexistante revendiquée.
- Non-goal : renégocier le spec gelé (le seuil mesuré est une donnée, pas un changement de contrat) ;
  code (story de preuve — repli backlog des écarts, jamais de patch ad hoc hors story).

## Verification

- Preuve rien de fabriqué : chaque capture citée existe sur disque dans un dossier d'evidence daté
  (idiom `_bmad-output/evidence-e12-s3-…/`) ; ledger relu `cat` + jq : appels outils MCP tracés,
  résultats externes marqués non fiables, historique intégral (INV-3).
- Redémarrage réel de l'app entre les phases défaut (défaut relu du disque) ; override ponctuel
  vérifié sans réécriture (config re-diffée avant/après).
- Mesure du seuil ~10 consignée au plan avec les chiffres bruts + méthode du contrat arch ;
  interprétation laissée à Gilles + run (spec non rouvert sans sa décision).
- SIGTERM propre de l'instance dédiée après toutes les captures ; config re-diffée identique.
- Raffinage : ce draft ne devient `refined: true` qu'après le record du run arch [ADOPTED] (méthode
  de mesure du seuil), contrat replié mot pour mot.