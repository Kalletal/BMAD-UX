---
tracker_id: ""
id: 2
type: story
title: "Échec typé et relance honnête"
parent: epic-bootstrap-projet-neuf
covers: ["E15-REQ-05", "E15-REQ-06", "E15-REQ-07", "E15-REQ-08"]
okrs: []
invariants: ["INV-2", "INV-3"]
context:
  - bmad-ui/src/panneau_projet.rs
  - bmad-core/src/lib.rs
after: [1]
refined: true
hitl: true
risk: medium
---

# Échec typé et relance honnête

## Description

Le domaine d'échec du bootstrap (E15), après la story 1 (même lane de code) : réseau coupé ou
archive corrompue donnent une erreur typée + « Réessayer » dans le panneau intact ; une
installation interrompue ne survit jamais comme faux vert — au redémarrage, la garde honnête
existante s'applique. La reprise « Ouvrir ce dossier » reste sans installation et la whitelist
Annexe A inchangée. Gilles valide visuellement les états d'échec (règle AGENTS.md).

## Requirements

- **E15-REQ-05 — Échec typé + relance :** IF le téléchargement échoue ou l'archive est corrompue, THEN le panneau shall afficher une ligne d'erreur typée (idiome REQ-14) + « Réessayer », panneau intact (INV-2).
- **E15-REQ-05b — Relance :** WHEN « Réessayer » est cliqué, l'app shall relancer l'installation depuis le début (re-téléchargement + vérification + pose).
- **E15-REQ-06 — Reprise sans installation :** WHEN « Ouvrir ce dossier » est cliqué, l'app shall charger le dossier tel quelle et n'installer rien (contrats REQ-18/19 inchangés).
- **E15-REQ-07 — Relance honnête :** IF l'app redémarre après une installation interrompue, THEN l'app shall appliquer la garde existante (root mémorisé sans skills → erreur E02-REQ-05) — jamais de faux vert (INV-2).
- **E15-REQ-08 — Whitelist statique :** WHEN BMad est installé, l'app shall laisser la whitelist Annexe A inchangée — aucune extension des droits d'exécution moteur (AD-12/13).

## Invariants & Boundaries

- Binding invariants : `INV-2` (jamais de faux vert — chaque échec a un message chaud + Réessayer, jamais d'impasse), `INV-3` (filesystem base de données — la garde relit le disque, pas un état interne).
- Must not change : le chemin reprise « Ouvrir ce dossier » (REQ-18/19) ; les idiomes existants du panneau ; le contrat catalogue E02-REQ-05 ; la whitelist Annexe A ; la story 1 (elle livre le mécanisme — cette story ne fait que le borner).

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E15-REQ-05 | Réseau coupé au téléchargement | Ligne d'erreur typée + « Réessayer », panneau intact | Test négatif + capture AGENTS.md |
| E15-REQ-05 | Archive corrompue (hash/intégrité KO) | Idem — aucune pose dans le root | Test négatif |
| E15-REQ-05b | « Réessayer » après rétablissement réseau | Installation relancée depuis le début, succès | Test automatisé |
| E15-REQ-06 | « Ouvrir ce dossier » sur projet existant | Dossier chargé tel quelle, zéro installation, zéro réseau | Test de non-régression REQ-18/19 |
| E15-REQ-07 | Kill en pleine installation puis redémarrage | Erreur honnête E02-REQ-05 sur root sans skills — jamais de faux vert | Test automatisé (kill + relance) |
| E15-REQ-08 | Après installation BMAD | `WHITELIST_SCRIPTS` inchangé (aucun script ajouté) | Test statique / revue du diff |

Verify: réseau coupé → erreur typée + « Réessayer » ; retry après rétablissement → installation réussie ; kill en pleine installation → redémarrage sur erreur honnête ; non-régression REQ-18/19 verte.

## References

- parent — _bmad-output/epic-bootstrap-projet-neuf/epic-bootstrap-projet-neuf.md, section Requirements
- decision — _bmad-output/program-bmastudio-cockpit/decision-record-bootstrap-projet-neuf/decision-record-bootstrap-projet-neuf.md (AD-26, sections Decision + Consequences)
- design — _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md, section « Installation à la création » (états Échec + Bord)
- story — _bmad-output/backlog/story-ouvrir-creer-cloturer-un-projet.md (REQ-14 idiome erreur typée ; REQ-18/19 reprise inchangée)

## Notes

- Assumption: traitement exact du bord relance (re-panneau vs erreur E02 seule) — choix au design d'epic (Winston) ; la garde existante E02-REQ-05 fait défaut (REQ-19 story 16).
- Assumption: le retry relance un téléchargement complet (pas de reprise partiel) — défaut honnête simple ; arbitrage au design d'epic si coût réseau jugé trop élevé.