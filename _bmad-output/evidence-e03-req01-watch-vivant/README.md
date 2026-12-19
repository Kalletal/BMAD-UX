# Preuve visuelle E03-REQ-01 — recompute disque versionné (slice 1, story S1)

Règle du repo (`AGENTS.md`, 2026-12-17) : revue visuelle sur build réel, captures avant/après.

## Protocole

- Build `cargo run` équivalent : `./target/debug/bmad-ui /tmp/bmad-demo-projet` (root de démo jetable
  hors repo, 5 skills `.agents/skills/` : bienvenue, categorie-vivante, nouveau-skill-live, outils, quinzieme-skill).
- Fenêtre BMAStudio ciblée via `list_windows` + `screenshot` (MCP computer-use-linux), Wayland.

## Résultat

1. `avant-final.png` — catalogue affiché au démarrage : 5 lignes, chrome app-drawn intact.
2. Édition DISQUE pendant que l'app tourne (création du dossier `evidence-vivante/` + son SKILL.md,
   depuis un shell séparé) → log de rafale : `[bmad-watch] v2 — 3 event(s) consolidé(s), recompute complet livré`
   (`log-rafale-live.txt`).
3. `apres-final.png` — la ligne `evidence-vivante` apparaît **sans relance**, tri alphabétique, tokens inchangés.

## Constats consignés pendant le slice (détaillés dans le plan)

- Bug « suicide au premier timeout » : le watcher s'endormait 300 ms après le bootstrap
  (`Err(Timeout)` confondu avec déconnexion). Corrigé + régression unitaire dédiée.
- notify 9 inotify récursif ne pose des watches que sur les répertoires (strace) → backend
  `PollWatcher` retenu, contrat « notify + debounce » respecté au crate près.
- Un thread de réveil bmad-ui armait le repaint à chaque vN reçu — sans lui aucune frame ne suivait
  un event disque en veille.