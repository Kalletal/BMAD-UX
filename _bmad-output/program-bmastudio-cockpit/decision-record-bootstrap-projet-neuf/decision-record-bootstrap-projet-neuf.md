---
title: "AD-26 — Bootstrap d'un projet neuf : installer la dernière release stable de BMAD-METHOD (skills + runtime `_bmad/` + verrou) par téléchargement direct vérifié"
template: decision-record
version: 1.4.0
category: decisions
status: final   # [ACCEPTED] Gilles 2026-12-27 — décisions Q1/Q2/Q3 + source confirmées ; close facilitation
created: "2026-12-27"
updated: "2026-12-27"
sources:
  - _bmad-output/backlog/story-ouvrir-creer-cloturer-un-projet.md
  - _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md
  - _bmad-output/program-bmastudio-cockpit/program-bmastudio-cockpit.md
  - _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md
  - skills-lock.json
  - bmad-core/src/outils.rs
  - bmad-ui/src/memoire_projet.rs
  - https://github.com/bmad-code-org/BMAD-METHOD
---

# AD-26 — Bootstrap BMad à la création d'un projet

## Status

**Accepted.** Décidé par Gilles le 2026-12-27, en revue avec Winston (réponses aux trois questions posées + confirmation de la source). Le contrat de la story backlog 16 reste en vigueur jusqu'à la livraison de ce chantier ; les REQ concernées seront réécrites par les stories issues du slicing de Sofia.

## Context

- Le panneau projet (story backlog 16, built) gèle « Créer le projet ici » comme marqueur d'intention : seul mkdir est autorisé (REQ-15), l'app n'installe rien, et l'intention `projet_nouveau` vit hors repo (REQ-17). Un root sans `.agents/skills/` affiche l'erreur honnête E02-REQ-05, sans garde double (REQ-19).
- Gilles veut que l'application installe BMad elle-même : dès que le répertoire est choisi, l'app pose la dernière version stable de BMAD dans le dossier, puis scanne le résultat pour mettre agents et skills en place.
- Fait vérifié le 2026-12-27 : l'amont est [BMAD-METHOD](https://github.com/bmad-code-org/BMAD-METHOD). La dernière release est v7.3.0, marquée non pré-release. L'endpoint `releases/latest` de GitHub exclut les pré-releases.
- Fait vérifié : le scan existe déjà dans l'app — parser + watcher + catalogue (E02-REQ-05) lisent `_bmad/`, `.agents/skills/`, `_bmad-output/**` en direct. Seule la moitié écriture manque.
- Fait vérifié : ce dépôt lui-même est tenu par `skills-lock.json` — chaque skill y est épinglé à un commit avec un hash calculé. L'installeur officiel de l'amont est `npx skills`, qui exige Node.
- Fait vérifié : le moteur n'exécute que la whitelist statique (`WHITELIST_SCRIPTS`, scripts de lecture audités + `tickets.py` ; toute mutation passe par approbation, AD-13). Installer du contenu n'étend donc aucun droit d'exécution.
- Contraintes gouvernantes : zéro token involontaire (INV-1 — un téléchargement ne consomme aucun jeton), jamais de faux vert (INV-2), le filesystem est la base de données (INV-3). Le non-goal programme « écriture hors racine projet » n'est pas heurté : l'installation pose dans le root.

## Decision drivers

1. **Fraîcheur** — Gilles veut toujours la dernière version publiée (Q1). Raison donnée : les versions publiées sont des releases stables, pas des bêtas.
2. **Zéro dépendance surprise** — rien imposer sur le PC (Node, git) au moment de la création.
3. **Projet propre** — ne poser dans le dossier que ce dont l'app a besoin.
4. **Traçabilité** — noter ce qui a été posé (version, date), même si la version choisie est « la dernière ».
5. **Honnêteté (INV-2)** — téléchargement en cours, vérifié, échec typé ; jamais un arbre à moitié posé sans signe.

## Options considered

| Facette | Options et arbitrages | Verdict |
|---|---|---|
| Version posée | (a) version épinglée par release du cockpit + bouton « mettre à jour » : reproductible, modèle lock+hash de l'amont, mais les projets dateraient en silence. (b) toujours la dernière release stable : fraîcheur, mais dérive entre projets créés à des dates différentes. (c) ne rien faire : statu quo manuel. | **(b)** — décision Gilles (Q1), raisons tracées ; la dérive est un coût accepté |
| Mécanisme | (a) téléchargement HTTPS direct du tarball de release + vérification : natif, aucune dépendance runtime, mais réseau requis. (b) installeur officiel `npx skills` : officiel, mais exige Node au runtime. (c) `git clone` via git2 : souple, mais dépendance lourde pour un besoin de lecture seule. (d) snapshot embarqué dans l'app : offline, mais binaire gonflé et mise à jour = mise à jour de l'app. | **(a)** — validé Gilles (Q2) |
| Périmètre posé | (a) minimal : skills → `.agents/skills/` + runtime `_bmad/` (scripts + config) + fichier de verrou : l'app fonctionne, dossier propre. (b) skills seuls : casse le moteur, car les scripts whitelistés vivent dans `_bmad/`. (c) dépôt entier : complet, mais pollue le dossier projet (docs, tests, CI amont). | **(a)** — validé Gilles (Q3, après la correction « skills seuls » expliquée et acceptée) |
| Ne rien faire | Garder le contrat « intention seulement » de la story 16 : zéro travail, mais rien ne change pour l'utilisateur. | écarté — Gilles demande l'installation native |

## Decision

L'application installera la dernière release stable de BMAD-METHOD pour tout projet neuf créé depuis le panneau. Elle téléchargera le tarball directement depuis GitHub et vérifie son intégrité. Elle posera ensuite le périmètre minimal : les skills dans `.agents/skills/`, le runtime `_bmad/` (scripts + config), et un fichier de verrou notant la version et la date. [ASSUMPTION: installation atomique — téléchargement dans un temporaire, vérification, puis déplacement ; une interruption ne laisse jamais d'arbre à moitié posé. Détail à confirmer au design d'epic.] La whitelist Annexe A reste statique : installer BMAD n'étend aucun droit d'exécution du moteur (AD-12/13 inchangés).

## Consequences

**Ce qui devient facile :**

- Un projet neuf naît vivant : le catalogue s'illumine sans manipulation manuelle, car le watcher voit la pose.
- Aucune dépendance à installer sur le PC — ni Node, ni git.
- Le dossier projet reste propre : pas de docs, ni tests, ni intégration continue de l'amont.

**Ce qui devient plus dur, coûts assumés :**

- Créer un projet neuf exige le réseau — nouveau touchpoint programme, à tracer dans Boundaries au slicing.
- Des projets créés à des dates différentes porteront des versions différentes. C'est le coût accepté du « toujours la dernière » (décision Gilles). Le verrou note la version posée pour diagnostiquer.
- L'atomicité devient une exigence : une interruption ne doit jamais laisser d'arbre à moitié posé sans signe (INV-2).
- Le contrat de la story 16 change : REQ-16/17 passent de « marqueur d'intention seulement » à « installation réelle », et le chemin création de REQ-19 change (un projet neuf ne peut plus finir en erreur « pas de skills » ; « Ouvrir ce dossier » garde sa garde). Une ligne `Decision:` datée + EXPERIENCE.md mis à jour par Sally précèdent le build.

**Travail suivi que ça crée :**

1. Sally : flux post-création — états téléchargement, vérifié, échec typé + Réessayer, dossier non vide, hors-réseau (contrat UX).
2. Sofia : epic « bootstrap projet neuf » sous le programme, stories découpées.
3. Winston : design d'epic (arch-epic) dans le dossier de l'epic — mécanisme, verrou, atomicité, tests.
4. bmad-build : implémentation + preuve visuelle (règle du dépôt, AGENTS.md).

## Confirmation

- Test fonctionnel : créer un projet dans un dossier vide → le catalogue E02 affiche les skills installés ; le verrou est présent avec version et date.
- Tests : les états d'installation (succès, réseau coupé, archive corrompue, dossier non vide) sont couverts par la matrice de stories.
- Preuve visuelle : captures avant/après création, consignées au plan du ticket (règle du dépôt).
- Revue à la livraison de l'epic : si « la dernière » cause une régression amont, rouvrir ce record — un nouveau record supersédera AD-26.

## Links

- [Story backlog 16 — Ouvrir / créer / clôturer un projet](../../backlog/story-ouvrir-creer-cloturer-un-projet.md) — le contrat actuel que ce record fait évoluer (REQ-15/16/17/19).
- [EXPERIENCE.md — section « Panneau projet — ouvrir / clôturer »](../../prototypes/bmad-studio-native/EXPERIENCE.md) — contrat UX à mettre à jour après le design d'epic.
- [Programme — program-bmastudio-cockpit.md](../program-bmastudio-cockpit.md) — INV-1/2/3, Boundaries, non-goals.
- [Solution design v2.0.0](../../solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md) — Annexe A (whitelist moteur), phases P1–P6.
- [skills-lock.json](../../../skills-lock.json) — modèle amont lock + hash par skill.
- [bmad-core/src/outils.rs](../../../bmad-core/src/outils.rs) — `WHITELIST_SCRIPTS` (AD-12/13).
- [BMAD-METHOD (amont)](https://github.com/bmad-code-org/BMAD-METHOD) — source confirmée par Gilles ; dernière release v7.3.0 vérifiée le 2026-12-27.

## Open questions

- ~~Installation synchrone ou asynchrone~~ **TRANCHÉE 2026-12-27 par Gilles** : synchrone — le panneau reste jusqu'à la fin de l'installation, puis le tableau de bord s'affiche simplement ; rien d'autre ne s'affiche en plus de l'existant. Les états occupés (occupé, échec) sont à consolider par Sally au contrat EXPERIENCE.md en réutilisant les idiomes existants.
- Format du fichier de verrou : miroir de `skills-lock.json` v2 (commit + hash par skill) ou enregistrement app-local minimal (version + date) ? — Winston, au design d'epic.