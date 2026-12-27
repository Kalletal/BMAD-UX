---
title: '« Créer le projet ici » installe BMAD de bout en bout (E15 S1)'
type: feature
ticket: '1'
created: '2026-12-27'
status: ready-for-dev
baseline_revision: 'e9953fab5444bcba901b9dcf60ea39b252d04015'
route: full
route_source: auto
risk: medium # réseau sortant à la création + écriture dans le root (staging inclus) + surface neuve (fenêtre AD-36) ; mais atomique, périmètre minimal, aucun droit d'exécution ajouté, tous les AD adopted
review: thorough
review_source: pinned
lenses_ran: []
review_loop_iteration: 0
context:
  - bmad-ui/src/panneau_projet.rs
  - bmad-ui/src/memoire_projet.rs
  - bmad-core/src/lib.rs
  - _bmad-output/epic-bootstrap-projet-neuf/arch-epic-bootstrap-projet-neuf/arch-epic-bootstrap-projet-neuf.md
  - _bmad-output/prototypes/bmad-studio-native/mockups/modal-confirmation-dossier-non-vide.html
  - _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E15-REQ-01, E15-REQ-02, E15-REQ-02b, E15-REQ-03, E15-REQ-04, E15-REQ-09, E15-REQ-10, E15-REQ-11 · INV-1, INV-2, INV-3

**Problem:** « Créer le projet ici » ne pose qu'une intention (backlog 16) : le projet naît vide et le catalogue affiche l'erreur RootErr. AD-26 + AD-36 ([ADOPTED]) demandent que l'app installe elle-même la dernière release stable de BMAD-METHOD — téléchargement vérifié, pose atomique (skills, `_bmad/`, verrou), projet vivant — précédée du prévol « dossier non vide ».

**Approach:** nouveau module `bmad-ui/src/bootstrap.rs` (cœur pur + `SourceAmont` injectable + `installer` à hook d'interruption), thread worker + canal mpsc typé (idiome `ping.rs`), panneau : fenêtre de confirmation à copy figée du comp + bouton occupé « Installation… » ; au succès, consommation `projet_nouveau` puis le switch existant (`valider_racine` étapes 2-8).

## Boundaries & Constraints

**Always:** INV-1 — HTTP GitHub seul, zéro requête modèle, zéro token. INV-2 — occupé/succès honnêtes ; toute cible finale absente ou complète (jamais d'arbre à moitié posé) ; échec = ligne typée (idiome REQ-14), jamais de faux vert. INV-3 — l'arbre posé est lu directement par parser + watcher ; verrou et mémoire = fichiers `cat`-ables, verrou JAMAIS relu par l'app. Écriture 100 % dans le root (staging `.bmad-telechargement/` inclus) ; mémoire app hors repo, format gelé. Copy de la fenêtre = celle du comp validée, reprise telle quelle.

**Never:** toucher le chemin « Ouvrir ce dossier » (REQ-18/19) ni les idiomes du panneau (arborescence, breadcrumb, clavier, ligne d'erreur REQ-14) ; changer le contrat E02-REQ-05, la whitelist Annexe A (AD-12/13) ou `bmad-watch` ; exécuter du code amont (ni npx, ni uv, ni Python, ni git à l'installation — AD-26 Q2) ; reprise partielle (retry = cycle complet) ; hardcoder le nom de la racine du tarball (il porte le sha) ; poser `custom/`, `render/`, docs, tests, tools (AD-30) ; domaine S2 (E15-REQ-05..08 : échec typé dédié + bouton « Réessayer », reprise, relance honnête, whitelist) — en S1 l'échec du worker retombe sur la ligne typée existante + bouton au repos (re-clic = relance complète) ; dépendances hors `tar`, `sha2`, `flate2` (promotion), feature `rustls-tls` de reqwest.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|---------------|---------------------------|----------------|
| E15-REQ-10 | Cas A — projet BMAD présent | root avec `_bmad/bmad.lock.toml` OU `.agents/skills/` | refus typé `EmplacementOccupe` dans le panneau ; mémoire non écrite ; compteur source = 0 | panneau intact (INV-2) |
| E15-REQ-10 | Cas B — non vide sans projet | contenu utilisateur ; variante `_bmad/` résiduel sans verrou ; staging app seul exclu | fenêtre de confirmation (copy figée ; payloads présents nommés) | Échap/✕ → rien d'écrit, panneau intact |
| E15-REQ-11 | Cas B → OK (ou Entrée) | confirmation ouverte, payload existant | copy du comp rendue à l'identique ; payloads existants supprimés puis posés ; état Occupé « Installation… » | — |
| E15-REQ-10 | Cas C — dossier vide | root vide (staging résiduel exclu) | pas de fenêtre ; flux direct | — |
| E15-REQ-01 | Clic, réseau OK | source réelle ou factice valide | dernière release stable téléchargée, intégrité vérifiée AVANT toute pose (AD-29) | `Reseau`/`SourceInvalide`/`ArchiveIncomplete`/`ArchiveInvalide` typés, zéro écriture finale |
| E15-REQ-02 | Archive vérifiée | commit AD-31 | lu DU DISQUE : `.agents/skills/<skill>/SKILL.md` (30 skills aplaties), `_bmad/scripts/` = 11 SHARED_SCRIPTS, `_bmad/<code>/scripts/` (bmod.toml), `_bmad/config.toml` (`{directory_name}` substitué, `{project-root}` intact), verrou version+date | contrat de charge KO → `PayloadIncomplet { detail }`, zéro pose |
| E15-REQ-02b | Kill en pleine pose | hook avorte entre chaque étape du commit | chaque cible finale ABSENTE ou COMPLÈTE ; garde RootErr tant que `.agents/` absent ; verrou écrit en tout dernier (« verrou présent ⇒ arbre complet ») | `Disque` typé, staging purgé, retry = cycle complet |
| E15-REQ-03 | Installation en cours | état Occupe | bouton « Créer le projet ici » désactivé, accent pulsé 1,6 s, libellé « Installation… » ; boutons du pied désactivés ; arborescence intacte ; repaint chaque frame ; clic pendant le vol = no-op (garde anti double-thread) | — |
| E15-REQ-04 | Installation réussie | worker → Ok | panneau refermé, tableau de bord affiché ; catalogue illuminé via le watcher existant (E02-REQ-05), zéro code bmad-watch | — |
| E15-REQ-09 | Succès — mémoire relue du disque | après commit | `projet_nouveau = false`, `racine` intacte, fichier non supprimé | échec de réécriture = log + poursuite du switch (AD-33 — jamais de faux rouge) |
| INV-2 | Échec à toute étape | worker → Err | ligne d'erreur typée dans le panneau (REQ-14), bouton au repos, re-clic = relance complète ; aucune écriture dans les chemins finaux | jamais d'arbre à moitié posé ni de faux vert |

</frozen-after-approval>

## Code Map

- `bmad-ui/src/panneau_projet.rs` -- état + peinture du panneau : `EtatPanneauProjet` (gestes stashiés, drainés frame suivante), `GestesPanneauProjet {ouvrir, creer, annuler}`, `peindre_pied`/`peindre_bouton_pied` (boutons accent/ghost), `gerer_clavier` (priorité création ouverte), wordings `W_*` FIGÉS, constantes comp (H_*, tokens). C'est ici que vivent confirmation + bouton occupé.
- `bmad-ui/src/main.rs` -- shell : `update()` draine les gestes (~1268) via `intention_du_geste` (~2989, table pinée en test) → `valider_racine` (~885 : mémoire D'ABORD puis switch étapes 2-8) ; pompage mpsc + repaint chaque frame en vol (idiome ping ~1408-1433, gate ~1445) ; `decision_echap_panneau` (~2975) ; garde RootErr `ligaturer_racine` (~329) et son test module (~3912) ; `heure_locale`/`localtime_r` (~2560).
- `bmad-ui/src/memoire_projet.rs` -- `enregistrer_de(chemin, racine, projet_nouveau)` pur+testé ; consommation = réécriture `false` (AD-33), format gelé.
- `bmad-ui/src/ping.rs` -- idiome worker à répliquer : garde EnCours, thread std, reqwest blocking, `tx.send` + `ctx.request_repaint()` (~116-129).
- `bmad-ui/src/reglages.rs` -- idiomes occupé : `peindre_dot_busy` phase-mur (~1214), bouton désactivé = accent×0.40 sans interaction (~1163-1166).
- `bmad-core/src/skill.rs` -- `parse_skill`/`read_skill`/`scan_skills_dir` (exportés par `bmad-core/src/lib.rs`) : le parser du catalogue réutilisé pour la vérification de charge, zéro nouvelle couche.
- `bmad-core/src/outils.rs` -- idiom constants `PLAFOND_*` (~28-49) pour les bornes AD-27 ; `WHITELIST_SCRIPTS` intouché.
- `bmad-ui/Cargo.toml` -- reqwest 0.12 `blocking`+`json` SANS TLS (ajouter `rustls-tls`, additif — le ping http LAN continue) ; `libc` déjà présent ; `tar`/`sha2` absents du lock, `flate2` 1.1.11 transitive.
- Contrats : [arch-epic](../arch-epic-bootstrap-projet-neuf/arch-epic-bootstrap-projet-neuf.md) (AD-27…AD-36 : mapping payload, verrou, atomicité, matrice de tests), [comp fenêtre](../../../prototypes/bmad-studio-native/mockups/modal-confirmation-dossier-non-vide.html) (copy figée 2 variantes), [EXPERIENCE.md](../../../prototypes/bmad-studio-native/EXPERIENCE.md) (« Installation à la création » + « Prévol dossier non vide »).

## Tasks & Acceptance

**Execution:**
- [ ] `bmad-ui/Cargo.toml` -- ajouter `tar`, `sha2`, promouvoir `flate2`, feature `rustls-tls` sur reqwest ; `cargo build` vert ; consigner le delta `Cargo.lock` dans Implementation Notes (idiome E08 S3) -- AD-27/Stack : pur Rust, rien à imposer sur le PC.
- [ ] `bmad-ui/src/bootstrap.rs` (nouveau, cœur pur) -- taxonomie d'erreurs citable (une ligne française par code, idiom arch-epic), mapping payload `(entrée tar → cible)` + refus `..`/absolus/symlinks/spéciaux, vérification de charge AD-29 (`bmad_core::skill::parse_skill` sur l'anchor + chaque SKILL.md posé + scripts déclarés + template), sérialiseur verrou 4 champs + en-tête commenté (idiome `memoire_projet::serialiser`), date ISO 8601 locale (libc `localtime_r` + décalage calculé à la main — pur, aller-retour testé), classification prévol A/B/C (staging `.bmad-telechargement/` exclu du contenu), bornes `PLAFOND_*` AD-27 -- tests unitaires fixtures en mémoire, zéro I/O.
- [ ] `bmad-ui/src/bootstrap.rs` (shell I/O) -- trait `SourceAmont` (release JSON fixture en test) + implémentation réelle (UA `bma-studio/<version>`, `Accept` GitHub, contrôles défensifs draft/prerelease, bornes 15 s API / 10 s+90 s tarball / 64 Mi archive / 256 Mi décompressé / 20 000 entrées) ; `installer(root, source, hook_apres_etape)` : purges staging → résolution → téléchargement → extraction sélective → vérification → commit ordonné (`_bmad` puis `.agents` puis verrou temp+rename+`sync_all`), suppression des payloads confirmés AU COMMIT avec re-prévol TOCTOU (`EmplacementOccupe` si un vrai projet est apparu), purge staging -- tests bout en bout `temp_dir()` + mini tar.gz écrit par les encodeurs `tar`+`flate2` ; hook d'interruption par étape (REQ-02b).
- [ ] `bmad-ui/src/panneau_projet.rs` -- état `confirmation` (variante 1/2) + fenêtre au comp (second scrim, 440 px centré 46 %, zéro titre, chemin mono FAINT, copy figée des deux variantes, indice « Entrée : installer · Échap : annuler », OK accent focus ring 2 px, ✕) + gestes `confirmer`/`annuler_confirmation` ; prévol au clic `creer` (A → `erreur` typée ; B → fenêtre ; C → direct) ; état occupé sur le bouton (libellé « Installation… », pulsation brightness 1,6 s phase-mur, désactivé, pied désactivé, arborescence intacte) ; clavier : confirmation capture Entrée/Échap en priorité ; `decision_echap_panneau` mise à jour (confirmation ouverte → consommer) -- tests glue idiome module.
- [ ] `bmad-ui/src/main.rs` -- routage création : geste `creer` → prévol → (OK) → mémoire `true` (matrice gelée REQ-01 inchangée) → Occupe + thread worker + canal `ResultatInstallation` ; pompage chaque frame + repaint tant qu'Occupe ; succès → consommation `enregistrer_de(false)` (échec = log + poursuite) → switch : extraire les étapes 2-8 de `valider_racine` en méthode réutilisée AS-IS ; échec → ligne typée + repos ; geste `ouvrir` inchangé -- tests : mémoire consommée relue du disque, matrice REQ-01 verte, non-régression `ouvrir` (test `intention_du_geste` piné conservé).
- [ ] Revue visuelle AGENTS.md -- build réel lancé, projet créé dans un dossier vide jetable hors repo via computer-use-linux : captures avant / occupé / après (tableau de bord + catalogue illuminé) + fenêtre de confirmation sur dossier non vide ; captures consignées dans Implementation Notes. hitl : Gilles valide.

**Acceptance Criteria:**
- E15-REQ-04: WHEN l'installation réussit, l'app shall afficher le tableau de bord avec le catalogue illuminé par le mécanisme watcher EXISTANT, sans aucune modification de `bmad-watch`.
- E15-REQ-09: WHEN la mémoire est relue du disque après succès, elle shall porter `projet_nouveau = false` et `racine` intacte, fichier non supprimé.
- INV-1: WHEN la création s'exécute, l'app shall n'émettre aucun appel autre que les requêtes HTTP GitHub (résolution + tarball), sans requête modèle.
- E15-REQ-02: WHEN le commit réussit, l'arbre posé shall être tel que le scan catalogue du root (`scan_skills_dir`) le rende vivant sans manipulation manuelle.
- Revue visuelle: WHEN le build réel tourne, les captures avant/pendant/après shall être consignées au plan (règle AGENTS.md) et la copy de la fenêtre shall être identique au comp.

## Implementation Notes

## Plan Change Log

## Review Triage Log

## Design Notes

- **Échec en S1** : worker Err → ligne typée (champ `erreur` existant, REQ-14) + bouton au repos ; re-clic = cycle complet. Le bouton « Réessayer » dédié et les tests du domaine d'échec appartiennent à S2 (E15-REQ-05, découpe approuvée Gilles — note epic « domaines de vérification séparés »). L'enum d'état peut porter la variante `Echec` (contrat seam 4) sans être câblée en S1.
- **Suppression cas B au commit** : après vérification de charge, juste avant les renommages, avec re-prévol TOCTOU (AD-36 « garde de dernier recours ») — une fenêtre de suppression minimale, jamais de vraie destruction sur un projet apparu après le OK.
- **Date du verrou** : `libc::localtime_r` (idiome existant) + décalage local calculé à la main (`libc::tm` Linux n'a pas `tm_gmtoff`) : fonction pure (epoch → format ±HH:MM), test par identité d'aller-retour ; pas de chrono (Stack AD-27 : « aucune autre dépendance »).
- **Scripts modules** : parser minimal pur de `code` + `scripts` dans chaque `skills/<bundle>/<module>/bmod.toml` ; SHARED_SCRIPTS = les 11 noms figés v7.3.0 (liste arch-epic) ; `{directory_name}` substitué, `{project-root}` token runtime jamais substitué.
- **Refactor `valider_racine`** : extraire étapes 2-8 (quit moteur borné → `ligaturer_racine` → config → remises à zéro → fermeture) en méthode privée réutilisée telle quelle par le succès d'installation ; l'étape mémoire reste dans `valider_racine` — matrice gelée REQ-01 intouchée.
- **Occupé** : pulsation brightness 0,7↔1 période 1,6 s échantillonnée au mur (comp `.btn-primary.busy`) + repaint chaque frame tant qu'Occupe (idiome `main.rs:1430`) ; garde structurelle anti double-thread (idiome `ping.rs:120`).
- **Où vit l'état** : confirmation + indicateur occupé dans `EtatPanneauProjet` (la sémantique vit dans l'état, la peinture dessine — discipline E03) ; thread worker + canal propriété du shell (routage `update()`). Découpe interne fine laissée au build (délégué arch-epic).

## Verification

**Commands:**
- `cargo test --workspace` -- expected: tout vert, 0 warning (baseline actuelle : 505 tests verts) — inclut les nouveaux tests bootstrap/panneau/main
- `cargo clippy --workspace --all-targets` -- expected: 0 warning (idiome du repo)
- `cargo run` -- expected: fenêtre ouverte ; scénario hitl : dossier vide jetable hors repo → « Créer le projet ici » → Installation… → tableau de bord vivant ; captures avant/après consignées (règle AGENTS.md, MCP computer-use-linux)

**Manual checks (if no CLI):**
- Revue visuelle hitl (Gilles) : projet naissant + fenêtre de confirmation (copy figée) comparés aux comps `modal-ouverture-projet.html` / `modal-confirmation-dossier-non-vide.html`.