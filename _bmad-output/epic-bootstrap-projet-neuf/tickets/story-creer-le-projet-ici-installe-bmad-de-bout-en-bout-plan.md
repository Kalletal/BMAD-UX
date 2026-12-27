---
title: '« Créer le projet ici » installe BMAD de bout en bout (E15 S1)'
type: feature
ticket: '1'
created: '2026-12-27'
status: built
baseline_revision: 'e9953fab5444bcba901b9dcf60ea39b252d04015'
route: full
route_source: auto
risk: medium # réseau sortant à la création + écriture dans le root (staging inclus) + surface neuve (fenêtre AD-36) ; mais atomique, périmètre minimal, aucun droit d'exécution ajouté, tous les AD adopted
review: thorough
review_source: pinned
lenses_ran: [blind-hunter, edge-case-hunter, verification-gap, intent-alignment]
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
- [x] `bmad-ui/Cargo.toml` -- ajouter `tar`, `sha2`, promouvoir `flate2`, feature `rustls-tls` sur reqwest ; `cargo build` vert ; consigner le delta `Cargo.lock` dans Implementation Notes (idiome E08 S3) -- AD-27/Stack : pur Rust, rien à imposer sur le PC.
- [x] `bmad-ui/src/bootstrap.rs` (nouveau, cœur pur) -- taxonomie d'erreurs citable (une ligne française par code, idiom arch-epic), mapping payload `(entrée tar → cible)` + refus `..`/absolus/symlinks/spéciaux, vérification de charge AD-29 (`bmad_core::skill::parse_skill` sur l'anchor + chaque SKILL.md posé + scripts déclarés + template), sérialiseur verrou 4 champs + en-tête commenté (idiome `memoire_projet::serialiser`), date ISO 8601 locale (libc `localtime_r` + décalage calculé à la main — pur, aller-retour testé), classification prévol A/B/C (staging `.bmad-telechargement/` exclu du contenu), bornes `PLAFOND_*` AD-27 -- tests unitaires fixtures en mémoire, zéro I/O.
- [x] `bmad-ui/src/bootstrap.rs` (shell I/O) -- trait `SourceAmont` (release JSON fixture en test) + implémentation réelle (UA `bma-studio/<version>`, `Accept` GitHub, contrôles défensifs draft/prerelease, bornes 15 s API / 10 s+90 s tarball / 64 Mi archive / 256 Mi décompressé / 20 000 entrées) ; `installer(root, source, hook_apres_etape)` : purges staging → résolution → téléchargement → extraction sélective → vérification → commit ordonné (`_bmad` puis `.agents` puis verrou temp+rename+`sync_all`), suppression des payloads confirmés AU COMMIT avec re-prévol TOCTOU (`EmplacementOccupe` si un vrai projet est apparu), purge staging -- tests bout en bout `temp_dir()` + mini tar.gz écrit par les encodeurs `tar`+`flate2` ; hook d'interruption par étape (REQ-02b).
- [x] `bmad-ui/src/panneau_projet.rs` -- état `confirmation` (variante 1/2) + fenêtre au comp (second scrim, 440 px centré 46 %, zéro titre, chemin mono FAINT, copy figée des deux variantes, indice « Entrée : installer · Échap : annuler », OK accent focus ring 2 px, ✕) + gestes `confirmer`/`annuler_confirmation` ; prévol au clic `creer` (A → `erreur` typée ; B → fenêtre ; C → direct) ; état occupé sur le bouton (libellé « Installation… », pulsation brightness 1,6 s phase-mur, désactivé, pied désactivé, arborescence intacte) ; clavier : confirmation capture Entrée/Échap en priorité ; `decision_echap_panneau` mise à jour (confirmation ouverte → consommer) -- tests glue idiome module.
- [x] `bmad-ui/src/main.rs` -- routage création : geste `creer` → prévol → (OK) → mémoire `true` (matrice gelée REQ-01 inchangée) → Occupe + thread worker + canal `ResultatInstallation` ; pompage chaque frame + repaint tant qu'Occupe ; succès → consommation `enregistrer_de(false)` (échec = log + poursuite) → switch : extraire les étapes 2-8 de `valider_racine` en méthode réutilisée AS-IS ; échec → ligne typée + repos ; geste `ouvrir` inchangé -- tests : mémoire consommée relue du disque, matrice REQ-01 verte, non-régression `ouvrir` (test `intention_du_geste` piné conservé).
- [x] Revue visuelle AGENTS.md -- build réel lancé, projet créé dans un dossier vide jetable hors repo via computer-use-linux : captures avant / occupé / après (tableau de bord + catalogue illuminé) + fenêtre de confirmation sur dossier non vide ; captures consignées dans Implementation Notes. hitl : Gilles valide.

**Acceptance Criteria:**
- E15-REQ-04: WHEN l'installation réussit, l'app shall afficher le tableau de bord avec le catalogue illuminé par le mécanisme watcher EXISTANT, sans aucune modification de `bmad-watch`.
- E15-REQ-09: WHEN la mémoire est relue du disque après succès, elle shall porter `projet_nouveau = false` et `racine` intacte, fichier non supprimé.
- INV-1: WHEN la création s'exécute, l'app shall n'émettre aucun appel autre que les requêtes HTTP GitHub (résolution + tarball), sans requête modèle.
- E15-REQ-02: WHEN le commit réussit, l'arbre posé shall être tel que le scan catalogue du root (`scan_skills_dir`) le rende vivant sans manipulation manuelle.
- Revue visuelle: WHEN le build réel tourne, les captures avant/pendant/après shall être consignées au plan (règle AGENTS.md) et la copy de la fenêtre shall être identique au comp.

## Implementation Notes

**Build (2026-12-27) — implémentation E15 S1.**

- `bmad-ui/Cargo.toml` : ajout `tar = "0.4"`, `sha2 = "0.10"`, `flate2 = "1"` (promu direct) ; feature `rustls-tls` ajoutée à reqwest 0.12 (additif, le ping http LAN inchangé).
- **Delta `Cargo.lock`** (idiome E08 S3) : 30 paquets ajoutés (333 lignes +) — chaîne tar/sha2/digest (`tar 0.4.47`, `sha2 0.10.9`, `digest 0.10.7`, `block-buffer`, `crypto-common`, `generic-array`, `typenum`, `cpufeatures`, `subtle`, `zeroize`) et chaîne TLS rustls (`rustls 0.23.49`, `rustls-webpki`, `rustls-pki-types`, `webpki-roots`, `ring`, `untrusted`, `hyper-rustls`, `tokio-rustls`, `quinn`/`quinn-proto`/`quinn-udp`, `lru-slab`, `chacha20`, `getrandom 0.2.17`, `rand 0.10.5`/`rand_core`/`rand_pcg`, `filetime`, `xattr`). Aucun paquet retiré, aucune version existante bumpée.
- **Écart arch-epic consigné** : l'arch citait « sha2 0.11.3 » — cette version n'existe pas sur crates.io (seule 0.10.9 est publishesheet) ; `sha2 = "0.10"` utilisé. API identique pour l'usage (`Sha256`, `update`, `finalize`).
- `bmad-ui/src/bootstrap.rs` (nouveau, ~1 530 lignes) : taxonomie `ErreurInstallation` (7 codes + ligne française figée par code), `PLAFOND_*` AD-27, `SHARED_SCRIPTS` (11), `cible_depuis_chemin`/`chemin_relif_sur`/`est_bmod_module`/`substituer_directory_name`, parser `bmod.toml` minimal, sérialiseur verrou 4 champs, date ISO 8601 locale (localtime_r + offset calculé à la main), `classer_prevol` A/B/C (staging exclu), `verifier_charge` AD-29 (anchor dérivé du mapping AD-30 — zéro hardcode), trait `SourceAmont` + `SourceGitHub` réelle (UA `bma-studio/<version>`, bornes 15 s/10 s/90 s/64 Mi/256 Mi/20 000), `installer` avec hook d'interruption par étape, commit ordonné `_bmad` → `.agents` → verrou (temp+rename+`sync_all`), purge staging sur toute erreur, re-prévol TOCTOU au commit si `remplacer_payloads`. 16 tests unitaires + fixtures réutilisables (`archive_factice_complet`, `construire_archive`, `SourceFactice`).
- `bmad-ui/src/panneau_projet.rs` : état `Confirmation { payloads }` + `EtatInstallation { Repos, Occupe, Echec(String) }` (seam S2, `Echec` non câblé en S1 — `#[allow(dead_code)]` motivé) ; gestes `confirmer`/`annuler_confirmation` ; copy figée du comp `modal-confirmation-dossier-non-vide.html` (2 variantes : payloads nommés / variante 1) ; peinture `peindre_confirmation` (scrim rgba(5,7,10,.38), fenêtre 440 px centrée 46 %, chemin mono, corps LayoutJob mono pour les payloads, pied SOFT, OK accent + ring 2 px, ✕) ; `peindre_pied_occupe` (pulsation 1,6 s = 0,85 + 0,15·cos, libellé « Installation… », pied désactivé) ; clavier : confirmation en priorité (Entrée/Échap), garde Occupe. 3 nouveaux tests.
- `bmad-ui/src/main.rs` : `mod bootstrap` ; champs `installation_rx`/`installation_courante` ; `valider_racine` refactorée — étapes 2-8 extraites dans `basculer_vers_racine` (AS-IS + reset installation) ; `prevol_creation` (A → erreur typée `EmplacementOccupe`, B → confirmation, C → direct) ; `demarrer_installation` (mémoire D'ABORD `true`, état Occupe, thread std + canal — idiome `ping.rs`) ; `pomper_installation` (succès → consommation `enregistrer_de(false)` échec=log+poursuite AD-33 → `basculer_vers_racine` ; échec → repos + ligne typée REQ-14) ; routage `update()` : `créer` → prévol, `ouvrir` inchangé (test `intention_du_geste` piné conservé), pompage + repaint chaque frame en vol, garde anti double-thread ; `decision_echap_panneau` : 3e paramètre `confirmation_ouverte` → consommer. 4 nouveaux tests E15 (prévol A, prévol B, succès complet source factice, archive corrompue).

**Vérification :**

- `cargo test --workspace` : **529 tests verts** (baseline 505 + 24 nouveaux : 17 bootstrap, 3 panneau, 4 main — comptage corrigé en revue, l'ancienne note annonçait 16/23/528), **0 warning rustc**.
- `cargo clippy --workspace --all-targets` : **0 warning NOUVEAU** vs baseline HEAD — parité démontrée par diff des ensembles de warnings (worktree HEAD vs arbre courant, mêmes extraction/tri). NOTE : le plan expectation « 0 warning » est literallement injoignable — la baseline HEAD porte déjà 51 lignes de summary clippy (warnings préexistants dans `rail.rs`, `reglages.rs`, `documents_view.rs`, `main.rs`, `bmad-core`, `bmad-engine` hors périmètre E15). Ce slice n'en ajoute aucun ; les siens (7 détectés pendant le build) ont tous été corrigés (dont 2 constantes AD-29 recâblées en usage production : `ANCHOR_SKILL` dérive le chemin de l'anchor via le mapping AD-30, `TEMPLATE_CONFIG` comparé tel quel dans `cible_depuis_chemin`).


**Revue visuelle AGENTS.md (2026-12-27) — build réel, install RÉELLE GitHub v7.3.0.**

- Preuves consignées : `_bmad-output/evidence-e15-s1-revue-visuelle/` (captures fenêtre via MCP computer-use-linux, helper natif `/tmp/cu.sh`) : `cas-c-01-avant-selection.png` (sélection `e15-s1-vide`, dossier vide) · `cas-c-02-occupe.png` + `cas-c-03-occupe-pulsation.png` (bouton accent « Installation… », pied désactivé, arborescence intacte) · `cas-c-04-apres-tableau-de-bord-catalogue.png` (panneau refermé, tableau de bord, catalogue illuminé — agents posés rendus, « Watcher actif ») · `cas-b-01-avant-selection.png` · `cas-b-02-confirmation-copy-figee.png` (copy identique au comp, variante 1 : `notes.txt` = contenu utilisateur, pas un payload résiduel BMAD → copy « à côté — rien d'existant ne sera touché » ; la variante payloads-nommés ne s'applique qu'aux résidus `.agents/`/`_bmad/`) · `cas-b-03-apres-annulation-panneau-intact.png` (Échap → confirmation consumée, panneau intact).
- Cas B annulation : `notes.txt` intact sur disque, rien d'écrit dans `e15-s1-nonvide` (matrice E15-REQ-10/11).
- E15-REQ-09 vérifié du disque : après succès, mémoire `projet_nouveau = false`, `racine` intacte.
- **Quatre trous du tarball GitHub RÉEL trouvés par la revue visuelle, corrigés** (les fixtures fichiers-seules ne les portaient pas — l'install réelle échouait ; tous tracés + régression) :
  1. entrée DOSSIER RACINE `<racine>/` en première position → `rel` vide après privation du préfixe = SAUT (jamais « dangereux ») ;
  2. entête pax `pax_global_header` (type `g`) en tout premier → entêtes MÉTADONNÉES de nommage (`XGlobalHeader`/`GNULongName`/`GNULongLink`) sautées AVANT le calcul de racine ;
  3. symlink HORS payload (`docs-site/src/content/docs -> ../../../docs`) → le refus de type (AD-29) ne vise que les entrées qui SERAIENT posées ou capturées ; hors payload (AD-30) l'entrée est sautée avant le refus — AD-29 intact pour tout ce qui est posé ;
  4. `bmod.toml` de niveau SKILL (`[skill]`, ex. `skills/core-tools/bmad-advanced-elicitation/bmod.toml`) à la même profondeur que les manifests de module → sans section `[bmod]` : ignoré silencieusement (ce n'est pas un manifeste) ; `[bmod]` présent mais imparsable = toujours `PayloadIncomplet` (AD-29 #6).
  En prime : flux d'entrée tar relu deux fois (capture script de module + copie intégrale du skill) → la seconde lecture rendait un fichier VIDE ; lecture UNIQUE, copie posée avec son contenu réel.
- Régression : fixture `archive_factice_avec_entree_racine` reproduit la structure réelle (pax global + dossier racine + fichiers) ; test `entree_dossier_racine_sautee_non_refusee` ; assertion de CONTENU (`setup.py` = « # setup amont ») ajoutée à `installation_complete_arbre_posu_et_verrou`.
- Install réelle validée deux fois : hors app (source réelle, `temp_dir`, `#[ignore]` temporaire retiré après usage : `OK v7.3.0` + sha256) et dans l'app (cas C ci-dessus). Le risque arch-epic `spec_lint.py` du handoff précédent est tranché : le contrat de charge AD-29 passe sur la source réelle.
- **Finding PRÉEXISTANT hors périmètre S1 (tracé, non corrigé)** : Tab×2 + Entrée dans le panneau → le focus widgets egui atterrit sur le ✕ titlebar et Entrée le clique → l'app se ferme proprement (diagnostiqué 2026-12-27 par traces temporaires « Close via bouton ✕ titlebar », retirées). Le chemin clavier du panneau est gelé par le plan en S1 — à tracer en ticket dédié.


## Plan Change Log

- 2026-12-27 (build) : `sha2 0.11.3` (arch-epic) → `sha2 0.10` (seule version publiée) — see Implementation Notes. Critère clippy « 0 warning » lu comme « 0 warning nouveau vs baseline » (baseline non conforme, hors périmètre) — see Implementation Notes.
- 2026-12-27 (revue visuelle) : quatre trous du tarball GitHub réel corrigés (entrée racine vide, entête pax global, symlink hors payload, `bmod.toml` de skill à profondeur module) + lecture unique du flux d'entrée ; fixture de régression à structure réelle — see Implementation Notes.

## Review Triage Log

- 2026-12-27 (revue de l'implémentation E15 S1, post-revue-visuelle) — neuf correctifs, chacun piné par un test :
  1. `pomper_installation` : `TryRecvError::Disconnected` (worker mort sans envoyer) mappé explicitement → Repos + ligne typée (REQ-14) ; `Empty` reste no-op. Test `worker_mort_sans_envoyer_repos_et_ligne_tipee`.
  2. `classer_prevol`/`purger_staging` : staging app reconnu par marque (`pose/` ou `archive.tar.gz`) — un dossier utilisateur nommé `.bmad-telechargement` est du contenu (cas B), jamais purgé ni recyclé (garde typée au step 2). Test `dossier_utilisateur_nom_staging_cas_b_non_purge`.
  3. geste `confirmer` : consommation gate sur `confirmation.is_some()` via le helper pur `plan_confirmer` (annuler + clic dans le même frame = aucune installation). Tests `plan_confirmer_table_2026_12_27` + routage `update()` sur le helper.
  4. `decision_echap_panneau` : 4e paramètre état d'installation → `Rien` pendant Occupe (Échap ne ferme plus l'app en pleine pose). Table pinée étendue.
  5. `parser_bmod` : suivi de section (clés acceptées uniquement dans `[bmod]`) + tableau `scripts` multi-lignes = imparsable (None → PayloadIncomplet), jamais de liste vide silencieuse.
  6. `plan_confirmer` extrait et piné en table (idiome `intention_du_geste`) ; payloads non vides → remplacer true ; confirmation None → None.
  7. AD-33 (réécriture mémoire impossible au succès) exercé par test chmod 555 sur le fichier : switch poursuit, projet ouvert, aucune ligne typée depuis ce chemin, permissions restaurées. Test `ad33_consommation_impossible_switch_poursuit`.
  8. Bornes AD-27 franchies en test : entrée un octet au-dessus du plafond décompressé → ArchiveInvalide (pas de troncature) + borne exacte intégrale ; archive > PLAFOND_ENTREES → ArchiveInvalide.
  9. Trous réels #3/#4 régressionnés : symlink hors payload sauté (install OK) / symlink dans le payload refusé ArchiveInvalide / `bmod.toml` de niveau skill ignoré silencieusement.

Revue thorough 2026-12-27 — lenses : blind-hunter, edge-case-hunter, verification-gap, intent-alignment (audit descriptif seul, sans finding actionnable au-delà des entrées ci-dessous). Verdicts rendus sur le diff depuis `e9953fa`.

| Lens | Finding | Verdict | Evidence / route |
|------|---------|---------|------------------|
| blind-hunter | Échap en mode Bloquant pendant Occupe → `decision_echap_panneau` renvoie Quitter : l'app se ferme en pleine installation, worker tué | medium | patch — `decision_echap_panneau` ignore l'état Occupe (nouvel état introduit par ce changement) ; garde trivial |
| blind-hunter | `demarrer_installation` ne referme pas le champ « Nouveau dossier » ouvert : champ résiduel inert en vol | low | rejected — cosmétique/transitoire : au succès le panneau se referme (champ emporté), à l'échec le clavier reprend ; encounter quotidien improbable |
| blind-hunter | Trous tarball réel #3 (symlink hors payload) et #4 (`bmod.toml` de skill sans `[bmod]`) corrigés sans test de régression (« tous tracés + régression » faux pour ces deux) | medium | patch — fixtures absentes du module de tests ; une régression rouvrirait l'échec d'install réelle |
| blind-hunter | `parser_bmod` ignore les boundaries de section (`code =` sous une autre section parsé comme manifeste) | medium | patch — fusionné avec edge-case multi-ligne (même cause : parser trop permissif/silencieux) |
| blind-hunter | Divergence placement (`file_name()` aplati) vs vérification (`trim_start_matches("scripts/")`) des scripts de module si sous-répertoire déclaré | low | rejected — latent : l'amont v7.3.0 déclare des chemins plats ; le fix refactorerait deux prédicats pour un état non démontré |
| blind-hunter | Collision de noms de skill entre bundles : écrasement silencieux via `ecrire_pose` | low | rejected — état non démontré (noms uniques en amont) ; garde = complexité nouvelle |
| blind-hunter | Comptage de tests « 16 bootstrap / 23 nouveaux / 528 » contredit par le diff (17 / 24 / 529) | false | pas un défaut de code ; note du plan corrigée (529 = 505 + 24) |
| blind-hunter | `pomper_installation` : `installation_courante.take().unwrap_or_default()` masquerait un switch sur «"" | false | invariant tient : `rx` et `courante` sont posés et consommés ensemble dans `demarrer_installation`/`pomper_installation` ; aucun chemin ne produit Ok sans courante |
| blind-hunter | `telecharger_vers_fichier` mappe toute coupure de corps en ArchiveIncomplete en jetant la cause | false | contrat de l'enum : `ArchiveIncomplete` = « flux coupé avant la fin, gzip CRC KO, tar illisible » — la classification est celle définie ; la ligne affichée reste honnête |
| blind-hunter | `tarball_url` suivi sans contrôle schéma/hôte (INV-1) | low | rejected — l'app n'émet elle-même que vers api.github.com ; l'allowlist serait fragile (CDN GitHub change) et la réponse arrive par TLS déjà authentifié |
| blind-hunter | `classer_prevol` : `read_dir` synchrone sur le thread UI (gel sur mount lent) | low | rejected — FS local sur desktop ; mounts réseau exotiques hors contrat |
| blind-hunter | Repli de date `format!("{secs:?}")` si `localtime_r` échoue : entier brut dans le champ `date` | low | rejected — `localtime_r` échoue seulement sur epoch invalide ; champ diagnostique, honnête |
| blind-hunter | Template de config passé par `from_utf8_lossy` : U+FFFD silencieux si non-UTF8 | low | rejected — template ASCII par contrat amont |
| blind-hunter | Duplication `getrandom` 0.2/0.4 dans le lock non consignée dans le delta | false | détail documentaire ; le delta `Cargo.lock` du diff est l'enregistrement ; note déjà ample |
| blind-hunter | Fuite de répertoires temp sur panic dans les tests (pas de garde RAII) | low | rejected — hygiène de test ; la garde ajoute une abstraction pour un risque nul en usage courant |
| verification-gap | Branche d'échec de consommation mémoire (AD-33 « log + poursuite ») jamais exécutée par un test | medium | patch — gap pré-vérifié : idiom chmod 0o555 disponible, aucun test ne pompe avec mémoire en échec |
| verification-gap | Routage `gestes.confirmer` → `demarrer_installation(remplacer = !payloads.is_empty())` dans `update()` non exercé (cas B avec payloads livré cassé suite verte) | medium | patch — gap pré-vérifié : aucun test ne drove `update()` ; idiom table pure comme `intention_du_geste` |
| verification-gap | Bornes AD-27 (décompression-bombe, nb d'entrées, 64 Mi) jamais franchies par un test | medium | patch — gap pré-vérifié : aucun test ne référence les PLAFOND ; off-by-one silencieusement possible |
| verification-gap | `unwrap_or_default()` sur `installation_courante` | false | doublon du finding blind-hunter homologue ; invariant non enfreignable |
| verification-gap | `texte_confirmation` omet les noms intermédiaires si >2 payloads | false | inatteignable : `classer_prevol` ne produit que `.agents/` et `_bmad/` (max 2) |
| edge-case-hunter | Worker mort/panique : `try_recv().ok()` mappe Disconnected → None ; Occupe « Installation… » bloqué à jamais, pas de relance | medium | patch — garde trivial : matcher TryRecvError::Disconnected → ligne typée + Repos |
| edge-case-hunter | Dossier utilisateur nommé `.bmad-telechargement/` : exclu du contenu (cas C) puis purgé sans confirmation → perte de données silencieuse | medium | patch — purger/classer ne reconnaissent l'appropriation app par aucun marqueur ; garde trivial (marqueur `pose/` ou `archive.tar.gz`) |
| edge-case-hunter | `tarball_url` sans contrôle hôte | low | rejected — doublon du finding blind-hunter homologue |
| edge-case-hunter | Collision de skills entre bundles | low | rejected — doublon du finding blind-hunter homologue |
| edge-case-hunter | Interpolation non échappée dans `serialiser_verrou` (tag avec guillemet) | low | rejected — tags GitHub bien formés (vX.Y.Z) ; état non démontré |
| edge-case-hunter | Tableau `scripts = [...]` multi-ligne parsé en vide silencieusement (déclarations jamais posées ni vérifiées) | medium | patch — fusionné avec la section `[bmod]` (même cause parser_bmod/tableau_quotes) ; forme TOML valide plausible |
| edge-case-hunter | `draft`/`prerelease` non booléens (string «true») passés | low | rejected — l'API GitHub est typée bool ; garde contre un JSON impossible |
| edge-case-hunter | Geste `confirmer` drainé avec confirmation déjà None (annuler+click même frame) démarre l'installation quand même, `remplacer=false` | low | patch — garde trivial : exiger `p.confirmation.is_some()` avant de consommer confirmer |
| edge-case-hunter | `reponse.text()` sans borne sur le corps de résolution | low | rejected — corps d'API borné en pratique par TLS+GitHub ; garde = complexité non démontrée |
| edge-case-hunter | Backtick non fermé dans la copy : caractère perdu au layout | low | rejected — cosmétique ; la copy figée du comp ne porte pas de backtick non apparié |
| edge-case-hunter | Claim « 528 tests verts / 23 nouveaux » contredit (529 / 24) | false | doublon du finding blind-hunter homologue ; note corrigée |

Note d'orchestration (constat étape 03) : les captures `cas-c-03-occupe-pulsation.png` et `cas-c-04-apres-tableau-de-bord-catalogue.png` sont identiques au bit près (MD5 commun) — la preuve « pulsation » est un doublon de la preuve « après » ; l'AC avant/pendant/après reste satisfaite par 01/02/04. À re-capturer si Gilles le demande lors de sa validation hitl.

Aucun finding `high`, aucun `intent_gap`, aucun `bad_plan` — pas de loopback. Entrées patch ci-dessus envoyées au sous-agent d'implémentation (reprise `ed78e0c7`). Finding préexistant hors périmètre S1 (Tab×2+Entrée → ✕ titlebar ferme l'app) : tracé dans `deferred-work.md`.

## Design Notes
- **Copy confirmation — adaptation grammaticale (tracé, decision build)** : le comp fige deux variantes ; la variante 2 nomme les payloads existants. En S1, `texte_confirmation` accorde le groupe nominal au nombre de payloads (1 payload → formulation singulière) — le comp ne fige que la forme pluriel ; l'écart minimal est tracé ici, pas deviné en silence (règle mockups AGENTS.md). Ordre des payloads = tri lexical (déterminisme de la copy).

- **Échec en S1** : worker Err → ligne typée (champ `erreur` existant, REQ-14) + bouton au repos ; re-clic = cycle complet. Le bouton « Réessayer » dédié et les tests du domaine d'échec appartiennent à S2 (E15-REQ-05, découpe approuvée Gilles — note epic « domaines de vérification séparés »). L'enum d'état peut porter la variante `Echec` (contrat seam 4) sans être câblée en S1.
- **Suppression cas B au commit** : après vérification de charge, juste avant les renommages, avec re-prévol TOCTOU (AD-36 « garde de dernier recours ») — une fenêtre de suppression minimale, jamais de vraie destruction sur un projet apparu après le OK.
- **Date du verrou** : `libc::localtime_r` (idiome existant) + décalage local calculé à la main (`libc::tm` Linux n'a pas `tm_gmtoff`) : fonction pure (epoch → format ±HH:MM), test par identité d'aller-retour ; pas de chrono (Stack AD-27 : « aucune autre dépendance »).
- **Scripts modules** : parser minimal pur de `code` + `scripts` dans chaque `skills/<bundle>/<module>/bmod.toml` ; SHARED_SCRIPTS = les 11 noms figés v7.3.0 (liste arch-epic) ; `{directory_name}` substitué, `{project-root}` token runtime jamais substitué.
- **Refactor `valider_racine`** : extraire étapes 2-8 (quit moteur borné → `ligaturer_racine` → config → remises à zéro → fermeture) en méthode privée réutilisée telle quelle par le succès d'installation ; l'étape mémoire reste dans `valider_racine` — matrice gelée REQ-01 intouchée.
- **Extraction sélective vs gardes AD-29/AD-30** : hors payload, l'entrée est sautée AVANT le refus de type (le tarball réel porte un symlink hors payload ; rien ne peut être posé depuis une entrée non mappée) ; les entêtes pax/GNU (`g`/`L`/`K`) sont des métadonnées de nommage, sautées avant le calcul de racine. Traçé revue visuelle 2026-12-27.
- **Occupé** : pulsation brightness 0,7↔1 période 1,6 s échantillonnée au mur (comp `.btn-primary.busy`) + repaint chaque frame tant qu'Occupe (idiome `main.rs:1430`) ; garde structurelle anti double-thread (idiome `ping.rs:120`).
- **Où vit l'état** : confirmation + indicateur occupé dans `EtatPanneauProjet` (la sémantique vit dans l'état, la peinture dessine — discipline E03) ; thread worker + canal propriété du shell (routage `update()`). Découpe interne fine laissée au build (délégué arch-epic).

## Verification

**Commands:**
- `cargo test --workspace` -- expected: tout vert, 0 warning (baseline actuelle : 505 tests verts) — inclut les nouveaux tests bootstrap/panneau/main
- `cargo clippy --workspace --all-targets` -- expected: 0 warning (idiome du repo)
- `cargo run` -- expected: fenêtre ouverte ; scénario hitl : dossier vide jetable hors repo → « Créer le projet ici » → Installation… → tableau de bord vivant ; captures avant/après consignées (règle AGENTS.md, MCP computer-use-linux)

**Manual checks (if no CLI):**
- Revue visuelle hitl (Gilles) : projet naissant + fenêtre de confirmation (copy figée) comparés aux comps `modal-ouverture-projet.html` / `modal-confirmation-dossier-non-vide.html`.