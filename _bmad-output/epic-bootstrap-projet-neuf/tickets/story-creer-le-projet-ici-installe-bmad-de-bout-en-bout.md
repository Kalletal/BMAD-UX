---
tracker_id: ""
id: 1
type: story
title: "« Créer le projet ici » installe BMAD de bout en bout"
parent: epic-bootstrap-projet-neuf
covers: ["E15-REQ-01", "E15-REQ-02", "E15-REQ-03", "E15-REQ-04", "E15-REQ-09", "E15-REQ-10", "E15-REQ-11"]
okrs: []
invariants: ["INV-1", "INV-2", "INV-3"]
context:
  - bmad-ui/src/panneau_projet.rs
  - bmad-ui/src/memoire_projet.rs
  - bmad-core/src/lib.rs
after: []
refined: true
hitl: true
risk: medium
---

# « Créer le projet ici » installe BMAD de bout en bout

## Description

Le chemin heureux du bootstrap (E15) : un clic sur « Créer le projet ici » passe d'abord par le
prévol « dossier non vide » (AD-36) — refus typé si projet BMAD déjà présent, fenêtre de confirmation
à copy figée si dossier non vide sans projet, direct si vide — puis installe la dernière release
stable de BMAD-METHOD et livre un projet vivant : panneau refermé, tableau de bord, catalogue
illuminé par le watcher existant. Gilles valide visuellement le projet naissant et la fenêtre de
confirmation (règle visuelle AGENTS.md).

## Requirements

- **E15-REQ-01 — Téléchargement + vérification :** WHEN « Créer le projet ici » est cliqué, l'app shall télécharger la dernière release stable de BMAD-METHOD et vérifier l'intégrité de l'archive avant toute pose.
- **E15-REQ-02 — Pose atomique minimale :** WHEN la vérification réussit, l'app shall poser les skills dans `.agents/skills/`, le runtime `_bmad/` (scripts + config) et un verrou (version + date) par temporaire puis déplacement.
- **E15-REQ-02b — Jamais d'arbre à moitié :** IF l'installation est interrompue, THEN l'app shall ne laisser aucun arbre à moitié posé dans le root (temporaire + déplacement — INV-2).
- **E15-REQ-03 — État occupé :** WHILE l'installation tourne, le panneau shall afficher l'état occupé existant sur le bouton (accent pulsé, désactivé, « Installation… » — idiome Réglages « Test en cours »), panneau intact.
- **E15-REQ-04 — Succès → tableau de bord vivant :** WHEN l'installation réussit, l'app shall refermer le panneau et afficher le tableau de bord — le catalogue s'illumine via le watcher (E02-REQ-05 satisfait).
- **E15-REQ-09 — Consommation de l'intention :** WHEN l'installation réussit, la mémoire shall ne plus porter l'intention `projet_nouveau`.
- **E15-REQ-10 — Prévol « dossier non vide » :** WHEN « Créer le projet ici » est cliqué, l'app shall inspecter le dossier avant toute écriture : refus, confirmation ou direct (AD-36).
- **E15-REQ-11 — Fenêtre de confirmation (copy figée) :** WHEN la fenêtre s'affiche, l'app shall reprendre la copy validée du comp : bouton OK unique, Entrée confirme, Échap-✕ annule sans rien écrire (AD-36).

## Invariants & Boundaries

- Binding invariants : `INV-1` (zéro token involontaire — le téléchargement ne consomme aucun jeton), `INV-2` (jamais de faux vert — occupé/succès honnêtes, jamais d'arbre à moitié posé), `INV-3` (filesystem base de données — l'arbre posé est lu directement par parser + watcher).
- Must not change : le chemin reprise « Ouvrir ce dossier » (REQ-18) ; les idiomes existants du panneau (arborescence, breadcrumb, clavier, ligne d'erreur REQ-14) ; le contrat catalogue E02-REQ-05 ; la whitelist Annexe A (AD-12/13).

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E15-REQ-01 | Clic dans un dossier vide, réseau OK | Téléchargement de la dernière release stable, intégrité vérifiée | Test automatisé (téléchargement simulé au niveau HTTP) |
| E15-REQ-02 | Archive vérifiée | `.agents/skills/` + `_bmad/` + verrou présents dans le root | Test automatisé (arborescence posée lue du disque) |
| E15-REQ-02b | Kill en pleine pose | Aucun arbre à moitié posé dans le root | Test négatif (interruption injectée) |
| E15-REQ-03 | Installation en cours | Bouton « Installation… » pulsé + désactivé ; panneau intact | Test glue UI + capture AGENTS.md |
| E15-REQ-04 | Installation réussie | Panneau refermé, tableau de bord affiché, catalogue vivant | Test automatisé + revue visuelle AGENTS.md |
| E15-REQ-09 | Après succès | Mémoire sans `projet_nouveau` (relu du disque) | Test automatisé |
| E15-REQ-10 | Clic sur dossier portant un projet BMAD (`_bmad/bmad.lock.toml` OU `.agents/skills/`) | Refus typé `EmplacementOccupe` dans le panneau ; ni mémoire ni réseau (compteur source = 0) | Test automatisé (root factice) |
| E15-REQ-10 | Clic sur dossier non vide sans projet BMAD (variante : `_bmad/` résiduel sans verrou) | Fenêtre de confirmation (copy figée) ; Échap/✕ → rien d'écrit, panneau intact | Test glue UI + capture AGENTS.md |
| E15-REQ-10 | Clic sur dossier vide (staging résiduel app exclu) | Pas de fenêtre ; flux direct | Test automatisé |
| E15-REQ-11 | Fenêtre → OK (ou Entrée) | Copy du comp rendue à l'identique ; payloads existants supprimés puis posés ; état Occupé « Installation… » | Test automatisé + capture AGENTS.md |

Verify: créer un projet depuis le panneau dans un dossier vide → le catalogue E02 affiche les skills installés ; verrou présent (version + date) ; prévol démontré : refus sur projet BMAD présent, fenêtre de confirmation (copy figée, Échap = rien d'écrit) sur dossier non vide sans projet, direct sur dossier vide ; captures avant/après consignées au plan.

## References

- parent — _bmad-output/epic-bootstrap-projet-neuf/epic-bootstrap-projet-neuf.md, section Requirements
- decision — _bmad-output/program-bmastudio-cockpit/decision-record-bootstrap-projet-neuf/decision-record-bootstrap-projet-neuf.md (AD-26, section Decision)
- design — _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md, sections « Panneau projet — ouvrir / clôturer » → « Installation à la création » + « Prévol dossier non vide »
- design — _bmad-output/epic-bootstrap-projet-neuf/arch-epic-bootstrap-projet-neuf/arch-epic-bootstrap-projet-neuf.md (AD-36, prévol + matrice cas A/B/C)
- design — _bmad-output/prototypes/bmad-studio-native/mockups/modal-confirmation-dossier-non-vide.html (copy figée validée Gilles 2026-12-27)
- story — _bmad-output/backlog/story-ouvrir-creer-cloturer-un-projet.md (REQ-16/17 réécrites par cette story ; chemin création de `panneau_projet.rs`)

## Notes

- Assumption: client HTTPS natif Rust, sans Node ni binaire git (décision AD-26 Q2) — crate exact au design d'epic (Winston).
- Assumption: format du verrou — miroir de `skills-lock.json` v2 ou enregistrement minimal (version + date) ; propriétaire Winston, au design d'epic.
- Assumption: atomicité temporaire + déplacement (tag [ASSUMPTION] de AD-26) — confirmée au design d'epic.