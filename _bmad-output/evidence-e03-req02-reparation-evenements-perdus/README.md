# Preuve visuelle — slice E03-REQ-02 (remplacement idempotent + réparation)

Date : 2026-12-19 · Règle du dépôt AGENTS.md (revue visuelle obligatoire, build réel).
Story : `initiative-native-views / epic-cockpit-vivant-nav / story 1.1` — trace E03-REQ-02 + INV-2/INV-3.

## Protocole

Root de démo jetable hors repo : `/tmp/bmad-demo-req02/.agents/skills/` (supprimé après la preuve).
Binaire : `cargo build` puis `./target/debug/bmad-ui /tmp/bmad-demo-req02` (DISPLAY=:0, Wayland/GNOME),
captures via le MCP computer-use-linux (`list_windows` + `screenshot`, fenêtre « BMAStudio » 1280×800).

Note de lecture : chaque skill du root de démo porte un SKILL.md sans champ `description`, donc les
lignes s'affichent en lignes d'erreur typées (comportement E02-REQ-04/05, hors périmètre du slice) —
seuls le NOM et le NOMBRE de lignes font foi pour cette preuve.

## Cycle 1 — état de départ (`cycle1-alpha-seul.png`)

App lancée sur un root ne contenant que `skill-alpha`. Log `log-cycle1.txt` :
`[bmad-watch] v1 — snapshot initial au démarrage`. Une seule ligne d'état à l'écran.

## Cycle 2 — chaos INTERRUPTION → réparation par le BOOTSTRAP (`cycle2-repare-alpha-beta.png`)

App quittée (SIGTERM), puis `skill-beta` créé AU SHELL pendant l'arrêt (éditions « perdues » pour
toute surveillance en place). Relance de l'app : log `log-cycle2.txt` repart à `v1 — snapshot initial`,
et l'écran affiche IMMÉDIATEMENT alpha + beta — le recompute complet du spawn répare sur la vérité
disque courante, sans file ni replay (AC « IF un event est perdu ou la surveillance interrompue »).

## Cycle 3 — live nominal re-capturé : remplacement idempotent vN (`cycle3-live-gamma-sans-relance.png`)

App toujours lancée ; `skill-gamma` créé au shell. Log `log-cycle2.txt` (suite) :
`[bmad-watch] v2 — 3 event(s) consolidé(s), recompute complet livré` en < 1 s, et la ligne gamma
apparaît à l'écran SANS relance (AC « WHEN le snapshot vN suivant arrive THEN il remplace l'état affiché »).

## Résultat

Les trois cas observés à l'écran concordent avec les deux tests chaos dédiés de `bmad-watch`
(`reparation_complete_apres_interruption_relanche`, `drain_tardif_remplace_par_le_dernier_vn_integral`).
Aucun écart visuel constaté : pas de faux état, pas de doublon, chrome inchangé.