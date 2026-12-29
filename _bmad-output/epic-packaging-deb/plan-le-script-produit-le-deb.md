---
title: 'Le script produit le .deb'
type: feature
ticket: '1'
created: '2026-12-29'
status: built
baseline_revision: '20cf1f40365a9cd148588b88a20f3cd144472e18'
route: full
route_source: auto
risk: high
review: thorough
review_source: pinned
lenses_ran: [blind-hunter, edge-case-hunter, verification-gap, intent-alignment]
review_loop_iteration: 0
context:
  - '_bmad-output/epic-packaging-deb/tickets/story-le-script-produit-le-deb.md'
  - '_bmad-output/epic-packaging-deb/epic-packaging-deb.md'
  - '_bmad-output/epic-packaging-deb/tech-evaluation-packaging.md'
  - 'bmad-ui/Cargo.toml'
  - 'packaging/icons/BMas_logo_256.png'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** REQ-01, REQ-02, REQ-03, REQ-04, REQ-08, REQ-09, INV-1, OKR-1

**Problem:** Aucun paquetage n'existe : `bmad-ui` n'est qu'en `target/debug/`, sans `.desktop`, sans icône installée. Le repackaging est une procédure manuelle, pas une commande.

**Approach:** Un script maison `packaging/build-deb.sh` (pas `cargo-deb`, refusé) construit le binaire release, stage le paquet dans un répertoire temporaire, et produit le `.deb` via `dpkg-deb --build`, version lue depuis `bmad-ui/Cargo.toml`.

## Boundaries & Constraints

**Always:** INV-1 — un seul raccourci de build produit le `.deb` depuis le code source ; REQ-08 — `Depends: libc6` et aucune autre dépendance ; échec de `dpkg-deb --build` ⇒ sortie non nulle, aucun artefact présenté comme produit.

**Never:** aucune dépendance d'outillage nouvelle (`cargo-deb` refusé) ; le paquet ne modifie pas les favoris du poste ; pas de signature GPG ; pas de REQ-05/06/07/10 (preuve d'installation GNOME = story 2, HITL) ; pas d'AppImage/Flatpak/Snap ; aucun ticket-ref ni métadonnée de workflow dans le code source.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|---------------|---------------------------|----------------|
| REQ-01 | Chemin nominal | `packaging/build-deb.sh` depuis la racine | `.deb` produit, code de sortie 0 | — |
| REQ-01 | Échec `dpkg-deb --build` | Build cassé simulé | Code de sortie non nul, aucun artefact « prêt » | `set -euo pipefail`, pas de masquage d'erreur |
| REQ-02 | Version | `version` dans `bmad-ui/Cargo.toml` | Version du paquet = version de `Cargo.toml` (`dpkg-deb -f`) | Échec visible si la version n'est pas lisible |
| REQ-03 | Contenu | `.deb` produit | `/usr/bin/bmad-ui` + `bmadstudio.desktop` (`Name=BMAStudio`, `Exec=/usr/bin/bmad-ui`, `Icon=bmadstudio`, `Categories=Development;`) | — |
| REQ-04 | Icônes | `.deb` produit | `bmadstudio.png` en 48, 256 et 512 sous `/usr/share/icons/hicolor/<size>x<size>/apps/` | Échec visible si une icône source manque |
| REQ-08 | `control` | `control` extrait | `Depends: libc6` uniquement | — |
| REQ-09 | Métadonnées | `.deb` produit | `bmadstudio.metainfo.xml` sous `/usr/share/metainfo/` | — |

</frozen-after-approval>

## Code Map

- `packaging/build-deb.sh` — **à créer** : point d'entrée unique (REQ-01). `set -euo pipefail`, racine du repo dérivée de la position du script, `cargo build --release -p bmad-ui`, staging dans `mktemp -d` avec `trap` de nettoyage, `dpkg-deb --build`.
- `packaging/bmadstudio.desktop` — **à créer** : source versionnée du `.desktop` (REQ-03), copié en staging vers `/usr/share/applications/`.
- `packaging/bmadstudio.metainfo.xml` — **à créer** : source versionnée AppStream (REQ-09), copié en staging vers `/usr/share/metainfo/`.
- `bmad-ui/Cargo.toml:2-3` — `name = "bmad-ui"`, `version = "0.1.0"` ; source de vérité de la version (REQ-02). Aucune `[[bin]]` : le binaire s'appelle `bmad-ui` (nom du package).
- `Cargo.toml` (racine) — workspace `bmad-ui` + `[profile.release] lto = true` ; build via `-p bmad-ui` depuis la racine.
- `packaging/icons/BMas_logo_{48,256,512}.png` — sources des icônes (REQ-04), tailles vérifiées par PIL (48/256/512, RGBA). Copiées en staging sous le nom `bmadstudio.png`.
- `target/release/bmad-ui` — déjà présent (18 Mo) ; `ldd` ne montre que `libc`/`libm`/`libgcc_s`/`ld-linux` ⇒ `Depends: libc6` seul (REQ-08, confirmé par tech-evaluation).
- Outils présents sur le poste : `cargo` 1.100, `dpkg-deb` 1.23.7, `desktop-file-validate`, `appstreamcli`. `cargo-deb`, `lintian`, `shellcheck` : absents — ne pas en dépendre.
- `_bmad-output/epic-packaging-deb/tech-evaluation-packaging.md` — décision Winston : script maison + `dpkg-deb`, layout du paquet (table). Ne pas changer : pas de `cargo-deb`, pas de signature GPG.

## Tasks & Acceptance

**Execution:**
- [x] `packaging/bmadstudio.desktop` — créer le `.desktop` versionné (`Type=Application`, `Name=BMAStudio`, `Exec=/usr/bin/bmad-ui`, `Icon=bmadstudio`, `Categories=Development;`, `Terminal=false`) — source unique, validée par `desktop-file-validate` avant staging.
- [x] `packaging/bmadstudio.metainfo.xml` — créer le metainfo AppStream minimal valide (`id=bmadstudio`, `name=BMAStudio`, `summary`, `description`, `launchable`/`provides` cohérents) — REQ-09 ; validé par `appstreamcli validate`.
- [x] `packaging/build-deb.sh` — créer le script : dériver la racine du repo, lire la version depuis `bmad-ui/Cargo.toml` (échec visible si illisible), `cargo build --release -p bmad-ui`, staging dans `mktemp -d` (binaire, `.desktop`, 3 icônes hicolor, metainfo, `DEBIAN/control` avec `Package=bmadstudio`, `Version=<Cargo.toml>`, `Architecture=$(dpkg --print-architecture)`, `Depends: libc6`), `dpkg-deb --build`, sortie vers `dist/bmadstudio_<version>_<arch>.deb`, `chmod +x`, `set -euo pipefail`.
- [x] Vérification CLI complète (voir `## Verification`) : production du `.deb`, `dpkg-deb --contents`, `dpkg-deb -f` (version + `Depends`), `ldd` du binaire release, et test d'échec (staging cassé ⇒ sortie non nulle).

**Acceptance Criteria:**
- REQ-01: WHEN `packaging/build-deb.sh` est invoqué depuis la racine, the script shall produire un `.deb` et quitter avec le code 0.
- REQ-01: IF `dpkg-deb --build` échoue, THEN le script shall quitter avec un code non nul et ne pas présenter d'artefact comme produit.
- REQ-02: WHEN le script s'exécute, the script shall lire la version du paquet depuis `bmad-ui/Cargo.toml` (la version du `.deb` suit `Cargo.toml`).
- REQ-03: WHEN le `.deb` est construit, il shall contenir `/usr/bin/bmad-ui` et `bmadstudio.desktop` avec `Name=BMAStudio`, `Exec=/usr/bin/bmad-ui`, `Icon=bmadstudio`, `Categories=Development;`.
- REQ-04: WHEN le `.deb` est construit, il shall contenir les icônes `bmadstudio` en 48, 256 et 512 sous `/usr/share/icons/hicolor/`.
- REQ-08: WHEN le `control` du paquet est écrit, il shall déclarer `Depends: libc6` et aucune autre dépendance.
- REQ-09: WHEN le `.deb` est construit, il shall contenir `bmadstudio.metainfo.xml` sous `/usr/share/metainfo/`.

## Implementation Notes

- Metainfo : le croquis du plan (`id=bmadstudio`, `type="desktop-app"`) est rejeté par `appstreamcli` de ce poste (type invalide, id non rDNS, licence manquante). Livré : `type="desktop-application"`, id `org.bmadstudio.BMAStudio`, `<metadata_license>CC0-1.0</metadata_license>` (licence de métadonnées uniquement ; aucune licence de projet inventée — le repo n'en a pas), validation avec `--override=url-homepage-missing=info` (aucune URL de projet inventée). Critères d'acceptance inchangés (présence + champs + validation).
- Correctif post-implémentation : `mktemp -d` crée la racine du staging en `0700`, qui ressortait en `drwx------` dans le paquet ; `chmod 0755 "$STAGE"` ajouté.
- Vérifié par l'orchestrateur : build rc=0, `dpkg-deb --contents`/`-f` conformes, validateurs rc=0, `ldd` libc/libm/libgcc_s seul ; test d'échec (icône renommée) rc=1 sans `.deb` ; version suit `Cargo.toml` (0.1.0 → 9.9.9 → restauration 0.1.0, `git diff` vide sur `Cargo.toml`).

## Plan Change Log

## Review Triage Log

Passe thorough (4 lenses indépendantes, sessions Bionic) — verdicts : high 0 / medium 0 / low 14 (5 patchés, 9 rejetés) / false 6 / maybe-false 0. Patches appliqués puis vérification complète relancée par l'orchestrateur.

| Lens | Finding | Verdict | Route / evidence |
|---|---|---|---|
| blind-hunter | Metainfo `id`/`type` différents du croquis du plan | false | Rejeté : l'intent est muet sur id/type ; `appstreamcli` rejette le croquis, écart documenté en Implementation Notes, critères d'acceptance inchangés. |
| blind-hunter | Note plan « `dist/` non ignoré » obsolète | false | Rejeté : défaut du plan seul, pas du code ; `dist/` est bien ajouté à `.gitignore`. |
| blind-hunter | Metainfo sans `<releases>`/`<developer>`/`<project_license>`/`<content_rating>`/`<screenshots>`/`<url>` | low | Rejeté : enrichissement spéculatif, intent muet ; le metainfo minimal passe `appstreamcli validate`. |
| blind-hunter | `control` sans `Section`/`Priority`/`Homepage`/`Installed-Size` | low | Rejeté : champs optionnels, `dpkg-deb` accepte ; aucun dommage nommé pour l'utilisateur. |
| blind-hunter | `.desktop` sans `Comment`/`StartupWMClass`/localisations | low | Rejeté : REQ-03 fixe 4 champs, `desktop-file-validate` passe. |
| blind-hunter | Icônes limitées à 48/256/512 | false | Rejeté : REQ-04 fixe exactement ces trois tailles ; d'autres tailles exigeraient des assets inexistants. |
| blind-hunter + edge-case + verification-gap | Validateurs `desktop-file-validate`/`appstreamcli` silencieusement ignorés si absents | low | **Patch** : avertissement stderr explicite dans les deux branches `else` ; vérifié avec PATH réduit (2 avertissements, build continue). |
| blind-hunter | Aucun contrôle de présence de `dpkg`/`cargo` | low | Rejeté : `set -e` fait échouer visiblement (commande introuvable) ; seul le message est moins soigné. |
| blind-hunter + edge-case | Seul l'`OUT` exact purgé, `.deb` périmés conservés | low | **Patch** : `rm -f "$ROOT"/dist/bmadstudio_*.deb` avant build. |
| blind-hunter | Fichiers sans newline final | low | **Patch** : newline final ajouté aux 3 fichiers (vérifié octet `0a`). |
| blind-hunter | Pas de `postinst`/`prerm` / rafraîchissement des caches | low | Rejeté : aucun script de maintenance requis par l'intent ; les caches d'icônes/applications sont gérés par le système à l'installation. |
| blind-hunter + edge-case | Version non validée (malformée / injection `control`) | false | Vérifié : une version malformée est rejetée bruyamment par `dpkg-deb` (testé : rc=2, pas de fichier) ; un `Cargo.toml` semver ne contient ni slash ni newline. |
| edge-case | Icônes existantes mais corrompues / mauvaise taille | low | Rejeté : correctif = décodage PNG + contrôle de dimensions (outillage nouveau) ; sources versionnées et tailles vérifiées à la planification. |
| edge-case | `dpkg-deb --build` en échec laissant un fichier partiel au chemin produit | low | **Patch (orchestrateur)** : build vers `OUT.tmp` + `mv` en succès, `rm -f OUT.tmp` + `exit 1` en échec ; vérifié avec `tar` masqué : rc=1, `dist/` vide. |
| edge-case | Invocation via symlink → `ROOT` erroné | false | Vérifié : un `ROOT` erroné fait échouer visiblement (`--manifest-path` absent) ; aucun artefact silencieusement faux. |
| edge-case | Claim plan : metainfo `id=bmadstudio` + `<provides>` | false | Rejeté : défaut du texte du plan (Tasks), pas du code ; l'écart est documenté et imposé par le validateur. |
| verification-gap | Aucun test automatisé des contenus/version/`Depends` | low | Rejeté : le contrat de vérification de la story est CLI (`dpkg-deb -f`/`--contents`), exécuté par l'orchestrateur ; un harness de test serait un livrable nouveau hors intent. |
| verification-gap | Chemins d'échec non couverts par un test automatisé | low | Rejeté : échecs prouvés en CLI (icône renommée rc=1, `tar` masqué rc=1 sans partiel, version suit `Cargo.toml`) ; `set -euo pipefail` garantit la propagation. |
| intent-alignment | `.deb` et tests absents du diff, preuves documentaires seulement | low | Rejeté : le `.deb` est un artefact généré (gitignoré par design) ; les preuves CLI relancées par l'orchestrateur sont consignées en Implementation Notes. |
| intent-alignment | Cas d'échec `dpkg-deb --build` non exercé (seule l'icône manquante l'a été) | low | **Patch (orchestrateur)** : exercé avec `tar` masqué (rc=1, `dist/` vide) après correctif `OUT.tmp`/`mv`. |

## Design Notes

- **Sortie** : `dist/bmadstudio_<version>_<arch>.deb` à la racine du repo (tech-evaluation muet sur l'emplacement ; `dist/` n'est pas ignoré par git — vérifier au moment du commit que seul le script/assets sont committés, pas le `.deb` généré ; sinon ajouter `dist/` à `.gitignore`).
- **Staging éphémère** : `mktemp -d` + `trap 'rm -rf "$STAGE"' EXIT` — jamais de répertoire de staging persistant dans le repo.
- **Architecture** : `dpkg --print-architecture` (pas de `amd64` codé en dur) ; `dpkg-deb --build --root-owner-group` pour des fichiers `root:root` propres.
- **`Maintainer`** : `BMAStudio` (aucun contact inventé ; `dpkg-deb` n'impose pas de format d'email).
- **Metainfo minimal** : `id` `bmadstudio`, `type="desktop-app"`, `name`/`summary`/`description` en français, `<launchable type="desktop-id">bmadstudio.desktop</launchable>` ; pas d'URL de projet inventée.
- **Permissions** : binaire `0755`, fichiers `0644`, répertoires `0755` au staging.
- **Aucune question ouverte bloquante** : les défauts ci-dessus sont documentés ici, pas dans le bloc figé.

## Verification

**Commands:**
- `packaging/build-deb.sh` -- expected: code 0, `dist/bmadstudio_0.1.0_<arch>.deb` créé.
- `dpkg-deb --contents dist/bmadstudio_*.deb` -- expected: `./usr/bin/bmad-ui`, `./usr/share/applications/bmadstudio.desktop`, 3 icônes `hicolor/{48x48,256x256,512x512}/apps/bmadstudio.png`, `./usr/share/metainfo/bmadstudio.metainfo.xml`.
- `dpkg-deb -f dist/bmadstudio_*.deb` -- expected: `Version: 0.1.0` (= `bmad-ui/Cargo.toml`), `Depends: libc6` uniquement.
- `desktop-file-validate packaging/bmadstudio.desktop` et `appstreamcli validate packaging/bmadstudio.metainfo.xml` -- expected: aucune erreur.
- `ldd target/release/bmad-ui` -- expected: uniquement `libc`/`libm`/`libgcc_s`/`ld-linux`.
- Test d'échec : renommer temporairement une icône source, relancer le script, puis restaurer -- expected: code non nul, pas de nouveau `.deb` présenté comme produit.