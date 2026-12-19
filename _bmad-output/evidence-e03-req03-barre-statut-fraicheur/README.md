# Preuve visuelle E03-REQ-03 — barre de statut basse 26 px (fraîcheur + dégradation)

Règle du dépôt (`AGENTS.md`, 2026-12-17) : revue visuelle et fonctionnelle du rendu réel,
build lancé via `cargo run --manifest-path Cargo.toml` avec roots de démo jetables hors repo.
Date : 2026-12-19, app frameless 1280×800 (wm_class nulle, wayland), captures MCP computer-use-linux.

## Protocole et résultats

| Capture | Scénario | Contrat vérifié à l'écran |
|---|---|---|
| `01-nominal-green.png` | Root `/tmp/bmad-demo-req03` (skill-alpha, skill-beta), app au démarrage | Barre basse 26 px présente : dot **vert** + « Watcher actif — données du 17:56:44 » à gauche ; chips `Ctrl K` · `Ctrl B`, puis `Esc** toujours visibles à droite. Catalogue P1 intact au-dessus. |
| `02-nominal-live-apres-edition.png` | Édition disque EN PLEINE VIE : création de skill-gamma depuis le shell, ~2 s d'attente | Rafale consolidée (`v2 — 3 event(s)` dans `log-nominal-live.txt`) → ligne `skill-gamma` affichée **sans relance** et horodatage qui **avance** (17:56:44 → 17:57:03) : la fraîcheur porte le snapshot appliqué, pas une horloge déconnectée. Dot toujours vert. |
| `03-erreur-isolee-ambre.png` | Ajout en pleine vie d'un artefact cassé (skill-casse sans champ `description`) | Dot **ambre** + « 1 artefact illisible — données du 17:57:13 » (décision OQ1-b : jamais le mot « inactif » sur watcher vivant) ; la ligne d'erreur typée par artefact (E02-REQ-05/OQ2 slice 5) reste affichée. |
| `04-watcher-inactif-literal.png` | Root `/tmp/bmad-demo-req03-absent` **sans** `.agents/skills/` au démarrage | Watcher jamais armé (`spawn` → None ; log explicite dans `log-watcher-inactif.txt`) : dot **ambre** + chaîne littérale EARS « **Watcher inactif — données du 17:57:24** » portant l'instant du scan de boot ; « Catalogue indisponible » affiché au centre, chrome intact, aucune panic (INV-2 : aucun faux vert possible). |

## Notes

- Les horodatages affichés sont l'heure LOCALE machine (Europe/Paris) via `libc::localtime_r`.
- Chips `Ctrl K` · `Ctrl B`, `Esc` dessinées mais **inertes** par conception — câblage clavier =
  story S2 / E03-REQ-06 (contrat EXPERIENCE.md « toujours visibles — idioome outil pro »).
- Les captures portent la barre entière en pied de fenêtre ; le catalogue P1 au-dessus n'est pas
  modifié par ce slice (vérification : mêmes lignes qu'avant, seul l'ajout live attendu ci-dessus).