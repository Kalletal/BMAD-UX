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

## Revues par sous-agents : sessions Bionic indépendantes (correction Gilles, 2026-12-21)

Quand un workflow BMad (`bmad-build` step-04, `bmad-code-review`, …) exige des reviewers/lenses
**indépendants**, les lancer comme sessions Bionic indépendantes — `session_control.create_session`
(pour ce projet, modèle par défaut de l'appareil, sans `--model`) puis
`introspection.wait_for_session` et `introspection.read_session`. **Ne jamais prétendre « ce harnais
n'a pas d'outil de sous-agent » ni halter avec un prompt autonome destiné à un humain externe** :
le garde-fou « accord explicite » du skill session-control est satisfait par un workflow BMad approuvé
+ cette règle. Règle complète et historique des occurrences : basic-memory
`main/regle-revue-code-sous-agents-bionic` — la chercher avant tout halt de ce genre.