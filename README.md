# BMAStudio

Cockpit natif mono-fenêtre pour piloter et exécuter des agents BMad depuis une seule fenêtre Rust (egui/eframe, rendu wgpu, aucune WebView). BMAStudio lit un projet BMAD directement sur le disque (`_bmad/`, `.agents/skills/`, `_bmad-output/**`) et exécute les agents via un harness intégré (`bmad-engine`).

## Installer (Ubuntu)

Télécharger le `.deb` depuis les [releases GitHub](https://github.com/Kalletal/BMAD-UX/releases), puis :

```bash
sudo dpkg -i bmastudio_0.1.0_amd64.deb
```

L'app est retrouvable dans la recherche GNOME Shell (« BMAStudio »), se lance depuis le dock et s'y épingler. Dépendance runtime : `libc6` uniquement. Le paquet n'est pas signé GPG dans cette version.

## Compiler depuis les sources

Prérequis : Rust (cargo) et, pour le paquetage, `dpkg-deb`.

```bash
# Lancer l'app en développement
cargo run --manifest-path Cargo.toml -p bmad-ui

# Construire le .deb (une commande, version lue depuis bmad-ui/Cargo.toml)
packaging/build-deb.sh
# → dist/bmastudio_<version>_<arch>.deb
```

Le harnais de preuve d'installation (recherche GNOME, dock, épinglage, mise à jour par-dessus, désinstallation) est `packaging/verify-install.sh` — à exécuter par l'humain dans son propre terminal (sudo + gestes visuels).

## Architecture

Workspace Rust à 4 crates, séparées par frontière de responsabilité :

| Crate | Rôle |
|---|---|
| `bmad-ui` | Shell eframe/egui du cockpit ; rendu et intentions utilisateur uniquement (aucune logique métier). |
| `bmad-core` | Modèles typés et parsers purs des artefacts BMAD ; aucune dépendance UI, aucun store interne. |
| `bmad-watch` | Watcher disque (`notify`) et snapshots live vers l'UI. |
| `bmad-engine` | Harness intégré : chat streaming, boucle tool-calling whitelist, sessions. |

Invariants directeurs : zéro token involontaire, jamais de faux vert (un statut exige une preuve), le filesystem est la base de données.

## État

Initiatives INIT-01 à INIT-05 closes (premier skill vivant, vues natives, chat, boucle d'outils, externes gategardés — MCP stdio, recherche web opt-in). INIT-06 (table ronde parallèle) reste ouverte/déferrable. Paquetage Ubuntu prouvé : epic `epic-packaging-deb`, release `v0.1.0`.

## Développement BMad

Ce dépôt est piloté avec BMad (skills dans `.agents/skills/`, arbre de tickets dans `_bmad-output/`). Le programme et ses initiatives sont dans `_bmad-output/program-bmastudio-cockpit/` ; les règles de revue visuelle et de vérification sont dans `AGENTS.md`. Les instructions agent du dépôt s'appliquent à tout contributeur (humain ou IA).