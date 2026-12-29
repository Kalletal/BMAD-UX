---
title: 'La preuve d''installation GNOME'
type: feature
ticket: '2'
created: '2026-12-29'
status: built
baseline_revision: '353fd7548cecc5eb17c6e4d134dfc5a03ed1dd10'
route: full
route_source: auto
risk: high
review: thorough
review_source: pinned
lenses_ran: [blind-hunter, edge-case-hunter, verification-gap, intent-alignment]
review_loop_iteration: 0
context:
  - '_bmad-output/epic-packaging-deb/tickets/story-la-preuve-d-installation-gnome.md'
  - '_bmad-output/epic-packaging-deb/epic-packaging-deb.md'
  - '_bmad-output/epic-packaging-deb/tech-evaluation-packaging.md'
  - '_bmad-output/epic-packaging-deb/plan-le-script-produit-le-deb.md'
  - 'packaging/build-deb.sh'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** REQ-05, REQ-06, REQ-07, REQ-10, INV-2, INV-3, OKR-1

**Problem:** La story 1 produit un `.deb` vérifié par inspection (`dpkg-deb --contents/-f`), mais aucun humain n'a encore prouvé qu'il s'installe sur un poste Ubuntu, se retrouve dans la recherche GNOME, se lance, s'épingle au dock, et se laisse dépasser par une version plus récente sans casse. Sans cette preuve, le paquet n'est pas « prêt » (INV-2).

**Approach:** Un harnais de preuve `packaging/verify-install.sh` qui installe le `.deb` produit par la story 1, asserte l'état installé (paquet, fichiers, découvrabilité, favoris inchangés, données intactes) et installe par-dessus un `.deb` plus récent ; complété par la vérification visuelle/fonctionnelle réelle sous GNOME faite par Gilles seul (recherche « BMAStudio », lancement, dock, épinglage), attestée dans le harnais par un point de contrôle humain. Le harnais ne produit le rapport de preuve que si toutes les assertions passent, sinon il échoue bruyamment (REQ-10).

**Decisions (Gilles, 2026-12-29, réponses aux Open Questions) :** (1) Exceptionnellement, la revue visuelle de cette story est faite par Gilles seul : l'agent n'utilise pas computer-use, ne pilote pas de terminal GUI et ne saisit pas de mot de passe sudo ; Gilles exécute le harnais dans son propre terminal et fait les gestes visuels. (2) Le `.deb` « plus récent » est produit par bump temporaire de `bmad-ui/Cargo.toml` (0.1.0 → 0.1.1) avec restauration par `trap` et contrôle `git diff` vide ; aucune surcharge de version dans `build-deb.sh`. (3) État final : le paquet est désinstallé à la fin de la preuve (`dpkg -r bmadstudio`), les données `~/.config/bma-studio/` sont conservées.

## Boundaries & Constraints

**Always:** INV-2 — jamais de faux vert : preuve en échec ⇒ sortie non nulle, aucun rapport « prêt », le `.deb` n'est pas présenté comme vérifié ; INV-3 — la mise à jour par-dessus préserve données (`~/.config/bma-studio/`) et raccourcis (`.desktop`, icônes, favoris) ; REQ-06 — le paquet ne modifie pas les favoris du poste (épinglage = geste utilisateur uniquement) ; REQ-05 — recherche GNOME par `Name=BMAStudio` + icône `bmadstudio` déjà livrés par la story 1.

**Never:** pas de signature GPG dans cette story ; pas de modification de `favorite-apps` par le paquet ou le harnais ; pas de modification de `packaging/build-deb.sh` ; pas d'AppImage/Flatpak/Snap ; pas de claim de preuve visuelle sans attestation de Gilles ; ne jamais écrire le mot de passe sudo dans le repo ni dans les captures ; l'agent ne fait aucune revue visuelle sur cette story (décision 1).

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|---------------|---------------------------|----------------|
| REQ-05 | Recherche GNOME | `.deb` 0.1.0 installé, recherche « BMAStudio » dans GNOME Shell | Entrée avec icône, choix ouvre l'app (fenêtre BMAStudio) | Attestation de Gilles au point de contrôle ; échec ⇒ harnais/plan non « prêt » |
| REQ-05 | Découvrabilité CLI | Paquet installé | `gio app-info show bmadstudio.desktop` retourne Name/Exec/Icon ; `/usr/share/applications/bmadstudio.desktop` présent | Assertion harnais, sortie non nulle si absent |
| REQ-06 | Dock + épinglage | App lancée, puis clic droit dock → « Épingler au Dock » (geste de Gilles seul) | App visible dans le dock, épinglable ; Gilles atteste au point de contrôle du harnais | Le harnais ne touche pas `favorite-apps` ; échec d'attestation ⇒ pas de rapport « prêt » |
| REQ-06 | Favoris non modifiés | Avant/après installation (sans épinglage) | `gsettings get org.gnome.shell favorite-apps` inchangé par l'installation | Assertion harnais sur snapshot avant/après |
| REQ-07 | Mise à jour sans casse | `.deb` plus récent installé par-dessus 0.1.0 | Installation réussit, version = nouvelle, `.desktop`/icônes présents, données `~/.config/bma-studio/` intactes (somme de contrôle), app lançable | Assertion harnais ; échec ⇒ REQ-10 |
| REQ-10 | Preuve volontairement en échec | Harnais lancé avec une attente délibérément fausse | Sortie non nulle, aucun rapport de preuve « prêt » produit | Test négatif consigné dans le plan |
| REQ-10 | Installation impossible (pas de root) | `sudo` indisponible dans le shell agent (`NoNewPrivs`) | Harnais refuse bruyamment, ne simule pas une installation | Prérequis HITL explicite, pas de faux vert |

</frozen-after-approval>

## Code Map

- `packaging/build-deb.sh` — point d'entrée story 1 (committé `353fd75`) : `cargo build --release -p bmad-ui`, staging `mktemp -d`, `dpkg-deb --build`, sortie `dist/bmadstudio_<version>_<arch>.deb`. Version lue depuis `bmad-ui/Cargo.toml` (`0.1.0`). À réutiliser tel quel pour la preuve ; ne pas modifier sauf décision Open Questions.
- `packaging/bmadstudio.desktop` — `Name=BMAStudio`, `Exec=/usr/bin/bmad-ui`, `Icon=bmadstudio`, `Categories=Development;` : seul vecteur de recherche GNOME (tech-evaluation : le `.desktop` dans `/usr/share/applications` suffit).
- `packaging/bmadstudio.metainfo.xml` — AppStream `org.bmadstudio.BMAStudio`, valide `appstreamcli`.
- `dist/bmadstudio_0.1.0_amd64.deb` — déjà produit, `dpkg-deb --contents/-f` conformes (story 1). `bmadstudio` **non installé** (`dpkg-query` vide).
- `bmad-ui/src/main.rs:595,604` — fenêtre `eframe` titrée « BMAStudio » : cible observable du lancement, vérifiée visuellement par Gilles seul (décision 1).
- `bmad-ui/src/reglages.rs:408-425`, `bmad-ui/src/memoire_projet.rs` — données utilisateur dans `$XDG_CONFIG_HOME/bma-studio/` (`config.toml`, `projet.toml`), déjà présents sur le poste : sentinel REQ-07 (somme de contrôle avant/après upgrade).
- Poste de preuve : Ubuntu 26.04.1 LTS, GNOME/Wayland (`XDG_CURRENT_DESKTOP=ubuntu:GNOME`), `gnome-shell`, `dpkg`/`dpkg-deb` 1.23.7, `gio`, `gtk-launch`, `appstreamcli` présents. `sudo -n` échoue dans le shell agent (`NoNewPrivs: 1`) ⇒ installation root = geste HITL (décision 1).
- `gsettings get org.gnome.shell favorite-apps` — 9 favoris actuels, aucun `bmadstudio` : baseline REQ-06.
- Revue visuelle : exception décision 1 — Gilles seul, sans computer-use de l'agent. Le harnais s'arrête sur un point de contrôle `read` après l'installation pour ses gestes (recherche, lancement, épinglage), puis reprend.

## Tasks & Acceptance

**Execution:**
- [x] `packaging/verify-install.sh` — créer le harnais (nouveau) : prérequis `sudo`/`dpkg` explicite, snapshot favoris + sommes `~/.config/bma-studio/`, installation du `.deb` 0.1.0, assertions `dpkg -s` / fichiers installés / champs + `desktop-file-validate` du `.desktop` installé / favoris inchangés, point de contrôle humain pour les gestes visuels de Gilles (recherche, lancement, épinglage), puis build du `.deb` 0.1.1 par bump temporaire de `Cargo.toml` (restauration `trap`, `git diff` contrôlé), installation par-dessus, assertions version/données/raccourcis, désinstallation finale (`dpkg -r`, données conservées) ; rapport de preuve écrit uniquement en succès total, sortie non nulle sinon (REQ-05, REQ-06, REQ-07, REQ-10, INV-2, INV-3).
- [x] Test négatif REQ-10 : harnais avec attente fausse (`BMAD_VERIFY_FORCE_FAIL=1`) ⇒ sortie non nulle et aucun rapport « prêt » ; consigné dans le plan.
- [x] Exécution de la preuve par Gilles dans son terminal (agent : vérifications sans root — syntaxe, prérequis, test négatif, `dpkg-deb` du `.deb` 0.1.0) ; attestation visuelle consignée dans le rapport de preuve.

**Acceptance Criteria:**
- REQ-05: WHEN « BMAStudio » est tapé dans la recherche GNOME Shell après installation, l'entrée avec icône shall apparaître et son choix shall ouvrir l'app.
- REQ-06: WHEN l'app est lancée, elle shall apparaître dans le dock et l'épinglage (clic droit → « Épingler au Dock ») shall être possible ; l'installation shall ne pas modifier `favorite-apps`.
- REQ-07: WHEN un `.deb` plus récent s'installe par-dessus, l'installation shall réussir, les données et raccourcis existants shall être présents, et l'app shall être lançable.
- REQ-10: IF la preuve d'installation échoue, THEN le harnais shall quitter avec un code non nul et ne livrera pas de rapport de preuve « prêt ».

## Implementation Notes

- Implémenté directement par l'orchestrateur (un seul script, plan déjà chargé) ; les 4 revues indépendantes restent en sessions Bionic à l'étape 4.
- Découvrabilité CLI : le `gio` de ce poste n'a pas de sous-commande `app-info` (vérifié : `gio help` ne la liste pas) — le harnais asserte donc les champs du `.desktop` installé + `desktop-file-validate`, et la recherche réelle reste l'attestation de Gilles au point de contrôle. Critères d'acceptance inchangés.
- Vérifié côté agent (sans root) : `bash -n` OK ; `BMAD_VERIFY_FORCE_FAIL=1` ⇒ rc=1, aucun rapport ; sans force ⇒ échec bruyant au `sudo -v` (`NoNewPrivs`), rc=1, aucun rapport ; `git status` propre hors plan + harnais. La preuve complète (install/upgrade/désinstall) reste à exécuter par Gilles dans son terminal — le plan ne passera pas `built` sans son rapport de preuve.
- Bug HITL trouvé par Gilles (2026-12-29, installation manuelle 0.1.0) : recherche GNOME OK et lancement OK, mais dock sans icône et sans option d'épinglage, et nom de paquet `bmadstudio` au lieu de `bmastudio`. Causes : absence de `StartupWMClass=BMAStudio` (l'app_id `run_native` de `bmad-ui/src/main.rs:604` ne rattachait pas la fenêtre au `.desktop`) et absence de `DEBIAN/triggers`. Correctif : renommage `bmadstudio` → `bmastudio` (paquet, `.desktop`, icônes, metainfo `org.bmastudio.BMAStudio`), `StartupWMClass=BMAStudio`, triggers `interest-noawait` sur `/usr/share/icons/hicolor` et `/usr/share/applications` ; harnais mis à jour (assertion `StartupWMClass`). Binaire inchangé : `/usr/bin/bmad-ui`. Le paquet `bmadstudio` installé doit être désinstallé avant d'installer le nouveau `bmastudio` (nom différent, pas une mise à jour).
- Second correctif HITL (2026-12-29, capture de Gilles) : `StartupWMClass` seul n'a pas suffi — la fenêtre restait « Inconnu » sans icône ni épinglage. Cause racine : `ViewportBuilder::with_app_id` jamais appelé, donc aucun app_id Wayland posé par winit/egui-winit ; GNOME Shell ne rattache alors la fenêtre à aucun `.desktop`. Correctif : `.with_app_id("bmastudio")` dans `bmad-ui/src/main.rs` (build release OK, 2m30s) et `StartupWMClass=bmastudio` ; le harnais asserte la nouvelle valeur. Le paquet installé doit être réinstallé (même nom `bmastudio`, `dpkg -i` par-dessus) pour que le nouveau binaire prenne effet.
- Preuve exécutée par Gilles le 2026-12-29 : rapport `_bmad-output/evidence-packaging-deb/proof-report.md` (install 0.1.0, attestation visuelle, upgrade 0.1.1 par-dessus, données intactes, paquet désinstallé). Correctif post-preuve : le bump temporaire modifiait aussi `Cargo.lock` (version `bmad-ui`) — le harnais sauvegarde/restaure désormais `Cargo.lock` en plus de `Cargo.toml` et contrôle `git diff` sur les deux.
## Plan Change Log

## Review Triage Log

Passe thorough (4 lenses indépendantes, sessions Bionic) — 23 findings triés : high 0 / medium 4 / low 16 / false 3 / maybe-false 0. Patches appliqués puis vérification relancée par l'orchestrateur (stale report purgé sur échec forcé, `sed` limité à `[package]`, préflight bruyant).

| Lens | Finding | Verdict | Route / evidence |
|---|---|---|---|
| blind-hunter | Snapshot de base `data-before.txt` jamais comparé | low | **Patch** : snapshot initial supprimé ; la baseline utile est celle prise juste avant l'upgrade, après le lancement de base. |
| blind-hunter + edge-case + verification-gap | `snapshot_data` masqué par `\|\| true`, fichiers seuls | medium | **Patch** : échec bruyant (`fail`), inventaire de tous les entrées (`%y %m %p -> %l`) + sommes des fichiers réguliers. |
| blind-hunter + edge-case + verification-gap | `UPGRADE_VERSION` 0.1.1 sans garde `BASE < UPGRADE` | medium | **Patch** : `dpkg --compare-versions "$BASE_VERSION" lt "$UPGRADE_VERSION"` en prérequis. |
| blind-hunter + edge-case + verification-gap | Rapport périmé survivant à un échec | high→medium (INV-2) | **Patch** : `cleanup` purge `$REPORT` sur tout échec ; `BMAD_VERIFY_FORCE_FAIL` déplacé après le trap. Vérifié : rapport semé puis force-fail ⇒ purgé, rc=1. |
| blind-hunter | `gio` requis mais jamais utilisé ; Design Notes obsolètes | low | **Patch** : `gio` retiré des prérequis ; Design Notes corrigées (substitut documenté). |
| blind-hunter + edge-case + verification-gap | Lançabilité post-upgrade jamais observée | medium | **Patch** : second point de contrôle humain (relance depuis le dock/recherche) après l'installation de la mise à jour, avant le snapshot post-upgrade. |
| blind-hunter | Metainfo seulement existant, pas `appstreamcli` | false | Rejeté : `build-deb.sh` valide le metainfo à chaque build ; le harnais n'a qu'à en vérifier la présence installée. |
| blind-hunter + edge-case | Installation préexistante détruite par `dpkg -r` final | low | **Patch** : prérequis refuse si `bmadstudio` est déjà installé (poste de preuve sans le paquet), au lieu de le supprimer silencieusement. |
| blind-hunter + edge-case | Bump `sed` sur la première ligne `version` | low | **Patch** : `sed` limité à la section `[package]` ; vérifié sur copie (seule la ligne 3 change). |
| blind-hunter | Arguments extra ignorés ; `ARCH=unknown` | low | **Patch** : `$# -le 1` et échec si `dpkg --print-architecture` vide. |
| blind-hunter | Attestation `ok` sans preuve capturée ; contrôle épinglage par sous-chaîne | low | Rejeté (attestation) : décision 1 — gestes de Gilles seul, sans capture agent. **Patch** (contrôle) : épinglage exigé exactement une fois. |
| edge-case | `dpkg -s` absent des assertions | low | **Patch** : `dpkg -s` + `Status: install ok installed` dans `check_installed_files`. |
| edge-case | `dpkg -r` laissant l'état `config-files` | low | **Patch** : contrôle final par `dpkg-query -W` (présence = échec) au lieu de version vide. |
| edge-case | Trap `EXIT` seul, SIGKILL/SIGINT | low | Rejeté : SIGKILL est ingardable ; SIGINT fait exécuter le trap `EXIT` de bash. |
| edge-case | `read` non interactif / EOF | false | Vérifié : `read ... \|\| true` puis contrôle `ok` ⇒ échec bruyant, comportement voulu. |
| verification-gap | `DATA_DIR` jamais créé ⇒ contrôle final en échec | low | **Patch** : contrôle final conditionné à l'existence du répertoire avant la preuve. |
| verification-gap | `favorite-apps` post-épinglage non unique | low | **Patch** : occurrence unique exigée (voir ci-dessus). |
| intent-alignment | Divergence surface GNOME vs fichiers + `ok` | low | Rejeté comme défaut : lecture harnais (R1) décidée (décision 1) ; la preuve complète reste à exécuter par Gilles, plan non `built` sans son rapport. |
| intent-alignment | `gio app-info` non exercé | low | **Patch** : substitué et documenté (voir ci-dessus). |
| intent-alignment | Test négatif pré-effets seulement | low | Rejeté : tous les chemins d'échec passent par `fail()`/`set -e` + trap qui purge le rapport ; le force-fail couvre le contrat « pas de rapport sur échec ». |
| intent-alignment | Preuve elle-même absente du diff | false | Rejeté : le diff livre le harnais ; l'exécution par Gilles est la tâche non cochée, explicitement hors `built` sans rapport. |
| intent-alignment | Contrôle final `DATA_DIR` précondition machine | low | **Patch** : conditionné à l'existence préalable (voir ci-dessus). |
| intent-alignment | Favoris post-épinglage unidirectionnels | low | **Patch** : occurrence unique exigée. |

## Design Notes

- **Harnais, pas extension de `build-deb.sh`** : le build ne doit pas exiger root ; la preuve est une étape distincte qui consomme le `.deb` produit. REQ-10 porte sur la preuve (« le build de paquetage shall être marqué en échec ») : en pratique, le plan ne passe pas `built`/`done` et aucun rapport « prêt » n'est écrit tant que le harnais n'a pas réussi.
- **Sentinel de données** : somme de contrôle (`sha256sum`) des fichiers existants de `~/.config/bma-studio/` avant et après l'upgrade — l'app n'écrit rien au seul lancement de preuve, donc toute différence est une casse (INV-3).
- **Découvrabilité** : champs du `.desktop` installé + `desktop-file-validate` (le `gio` de ce poste n'a pas de sous-commande `app-info` — substitué, documenté en Implementation Notes) ; la recherche réelle reste la preuve visuelle HITL.
- **Épinglage jamais automatisé par le harnais** : `gsettings set favorite-apps` est interdit dans le harnais ; l'épinglage est capturé comme geste humain, puis les favoris sont relus pour consigner l'état.

## Verification

**Commands:**
- `packaging/build-deb.sh` — expected: code 0, `dist/bmadstudio_0.1.0_<arch>.deb` (préalable à la preuve).
- `packaging/verify-install.sh dist/bmadstudio_0.1.0_<arch>.deb` (exécuté par Gilles) — expected: code 0, assertions installées + upgrade + favoris/données inchangés + désinstallation finale, rapport de preuve écrit.
- `BMAD_VERIFY_FORCE_FAIL=1 packaging/verify-install.sh` (agent, sans root) — expected: code non nul, aucun rapport « prêt ».
- `dpkg-query -W -f='${Package} ${Version}\n' bmadstudio` et `gsettings get org.gnome.shell favorite-apps` — expected: version installée puis paquet absent à la fin, favoris consignés avant/après.

**Manual checks (Gilles seul, décision 1) :**
- Recherche « BMAStudio » dans GNOME Shell : entrée avec icône, lancement ouvre la fenêtre « BMAStudio ».
- Dock : app visible au lancement, épinglable par clic droit.
