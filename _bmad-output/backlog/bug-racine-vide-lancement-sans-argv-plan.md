---
title: "Lancement de bmad-ui sans argv[1] : racine projet vide — le confinement moteur refuse les outils chemin"
ticket: 12
status: done
---

# Racine vide sans argv — triage 2026-12-28 : SUPERSEDED par le backlog 16

## Contexte

Finding F-DEMO-01 de la démo concurrence E09 S3 (2026-12-23) : lancer `bmad-ui` sans argv[1]
donnait une racine `PathBuf` vide — l'app paraissait vivante avec un périmètre d'outils cassé en
silence (confinement moteur : refus typés `hors_racine` / `uv_absent`).

## Correctif existant

**Commit `2471138`** (story backlog 16 « ouvrir/créer/clôturer un projet ») : l'argv[1] a disparu
au profit d'une mémoire du root hors repo (`~/.config/bma-studio/projet.toml`) ; premier
lancement sans mémoire = panneau projet BLOQUANT au sommet de pile (aucun état dégénéré
atteignable), reprise directe si mémoire trouvable ; état dégénéré rendu inerte + tests pinnés ;
revue thorough 4 lenses + revue visuelle AGENTS.md 12 captures. La configuration décrite au
ticket (racine vide silencieuse) n'est plus atteignable par conception.

## Disposition

Clos **done** le 2026-12-28 (sync board du lot « tous les bugs du backlog ») — superseded par la
story 16 livrée avant resynchronisation du board ; aucun code de ce cycle. Référence : commit
`2471138`, plan `story-ouvrir-creer-cloturer-un-projet-plan.md`.