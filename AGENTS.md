# Instructions agent — BMAD-UX

## Revue visuelle obligatoire pour les projets graphiques

Règle du dépôt (décision Gilles, 2026-12-17) : **pour tout projet graphique/UI de rendu**
(ce repo : `bma-studio` et ses successeurs), une revue de code qui s'arrête à l'inspection
statique est **incomplète**. Elle doit être complétée par une vérification visuelle et
fonctionnelle du rendu réel, via le serveur MCP **computer-use-linux**.

Concrètement, lors d'une revue (`bmad-build`/`bmad-build-auto`, `bmad-code-review`, passe
manuelle) portant sur du code qui affiche ou anime de l'interface :

1. **Lancer le build concerné** (ex. `cargo run --manifest-path Cargo.toml`, workspace racine) en
   gardant la fenêtre ouverte pendant la vérification.
2. **Vérifier l'affichage** — `list_windows` + `screenshot` sur la fenêtre cible ; comparer
   au contrat visuel du ticket (tokens DESIGN.md, comps mockups) : couleurs, dimensions,
   polices, bordures, absence de chrome non voulu.
3. **Vérifier le fonctionnement** — `click`, `drag`, `scroll`, `press_key` selon les actions
   livrées par le slice ; confirmer l'effet observable attendu (action OS, état hover/pressé,
   animation, etc.) avec captures d'écran avant/après comme preuve.
4. **Consigner la preuve** — joindre ou référencer les captures dans le plan du ticket /
   le rapport de revue ; noter tout écart visuel constaté comme finding daté et localisé.

Seul cas autorisé sans vérification visuelle : environnement sans affichage/compositeur,
ou app non lançable dans la session — alors **le dire explicitement** dans le log de revue,
jamais ne l'omettre en silence.

Cette règle s'ajoute aux revues par inspection existantes ; elle ne les remplace pas.