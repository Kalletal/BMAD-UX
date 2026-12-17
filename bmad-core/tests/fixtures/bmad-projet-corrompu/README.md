# Fixture dédiée — cas négatif d'isolation par artefact (slice E02-REQ-04)

Données **synthétiques**, écrites pour ce test uniquement (2026-12-17). Ce dossier n'est PAS le
corpus épinglé des 31 skills réels : celui-ci vit dans `../bmad-project/` et sa liste de 31 reste
figée (`tests/corpus_fixtures.rs`) — le cas malformé ne doit jamais y entrer.

Projet miroir minimal d'un « projet ouvert » BMad (INV-3 : tout est lu directement du disque) :

| Skill | Rôle dans le cas E02-REQ-04 |
| --- | --- |
| `skill-alpha` | sain (quote simple + escape `''`) — avant l'artefact malformé, doit parser Ok |
| `skill-beta-malforme` | **malformé volontairement** : scalaire replié `>-` hors contrat v7.2.1 → `Err(ScalaireHorsContrat{cle: "description"})` porté par ce fichier seul |
| `skill-gamma` | sain (scalaire simple) — APRÈS l'artefact malformé, doit parser quand même : c'est la preuve « continue les autres sans s'arrêter » |

Le scan est attendu exactement au premier niveau : ce dossier ne contient volontairement ni asset
imbriqué ni fichier parasite à la racine de `.agents/skills/`.
