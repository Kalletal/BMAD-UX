---
id: 12
type: bug
title: "Lancement de bmad-ui sans argv[1] : racine projet vide — le confinement moteur refuse les outils chemin"
parent: none
covers: []
invariants: []
context:
  - bmad-ui/src/main.rs
  - _bmad-output/evidence-e09-s3-demo-concurrence/README.md
after: []
assignee: ""
refined: true
hitl: false
risk: low
severity: P3
---

# Lancement de bmad-ui sans argv[1] : racine projet vide — le confinement moteur refuse les outils chemin

## Description

Finding F-DEMO-01 de la démo concurrence E09 S3 (2026-12-23 23:11) : lancer `target/debug/bmad-ui`
sans argv[1] donne une racine `PathBuf` vide (`bmad-ui/src/main.rs:246`) — le confinement moteur
refuse alors les outils chemin en typés `hors_racine` / `uv_absent`, tandis que les chemins
CWD-relatifs (catalogue, watchers, ledgers) « marchent » quand même : l'app paraît vivante avec un
périmètre d'outils cassé en silence. Atteint aussi l'instance ouverte par Gilles (pid 174202).
Préexistant — hors périmètre de la story de preuve, consigné ici.

## Reproduction

1. `target/debug/bmad-ui` sans argument, contre un serveur modèle joignable.
2. Lancer un tour portant un outil chemin (`read_file`) → refus typé `hors_racine`/`uv_absent` ;
   le catalogue et le watch répondent malgré tout (racine vide ≠ état nommé visible).
3. Preuve : `_bmad-output/evidence-e09-s3-demo-concurrence/premiere-tentative-racine-vide/`
   (captures 00-boot→06 + ledger orphelin) et README finding F-DEMO-01.

## Ce qui trancherait

Un état nommé au boot quand la racine est vide (refus explicite ou repli sur la racine projet
résolue), jamais un silence assorti d'outils cassés ; test discriminant boot-sans-argv.
## Triage sweep 2026-12-26 (mandat global Gilles — best-effort, sous clôture programme)

- Disposition : **defer → ticket robustesse lancement** (P2). Lancement sans argv[1] = racine vide, confinement moteur refuse les outils chemin — échec HONNÊTE par conception (jamais muet), mais UX de repli manquante (dialog choix racine ?). Candidat UX+robustesse ; risque faible de patch mais périmètre confinement à mesurer.
