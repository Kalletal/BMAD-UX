---
title: 'Ouvrir / créer / clôturer un projet — panneau au démarrage, root mémorisé hors repo'
type: feature
ticket: '16'
created: '2026-12-27'
status: ready-for-dev
baseline_revision: '602c17c5ba7e10b6106c902d2fc815c039b502a0'
route: full
route_source: auto
risk: medium
review: thorough
review_source: pinned
lenses_ran: []
review_loop_iteration: 0
context:
  - _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md
  - _bmad-output/prototypes/bmad-studio-native/mockups/modal-ouverture-projet.html
  - _bmad-output/prototypes/bmad-studio-native/handoff-sally-projet-ouvert.md
  - _bmad-output/prototypes/bmad-studio/DESIGN.md
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-first-live-skill/tickets/epic-premier-skill-disque/epic-premier-skill-disque.md
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** INV-2, INV-3

**Problem:** L'app démarre sur `argv[1]` sinon une racine vide silencieuse (backlog 12) : aucune façon de choisir ou mémoriser son projet dans l'interface, et Gilles ne veut jamais quitter l'app pour paramétrer ses projets.

**Approach:** Mémoire du root persistée hors repo dans `~/.config/bma-studio/projet.toml` ; navigateur d'arborescence egui maison en panneau flottant ~640 px (comp validé 2026-12-18) — strictement bloquant au premier lancement sans mémoire, réouverture directe sinon ; chip-info + bouton « Clôturer le projet » dans la titlebar en session ; « Créer le projet ici » (accent, marque l'intention) vs « Ouvrir ce dossier » (fantôme, reprise telle quelle).

## Boundaries & Constraints

**Always:**
- INV-2 — jamais de faux vert : états vides et erreurs typés honnêtes, rien d'inventé.
- INV-3 — le filesystem est la base : l'arborescence du navigateur est lue du disque (readdir à chaque dépliage), jamais recopiée dans un store interne.
- La chrome titlebar existante (mark, boutons fenêtre, zone drag StartDrag) et la pile Esc E03 + panneaux flottants existants ne changent pas.
- Le contrat E02-REQ-05 (catalogue écran + erreur « projet illisible » / « Catalogue indisponible ») reste porté par la cockpit — le panneau n'en ajoute pas de double garde.

**Never:**
- Dialog fichier natif OS ou navigateur système — le navigateur est construit dans egui (« maison », décision 5 coaching John 2026-12-17) ; aucune page ne remplace la vue du cockpit.
- Aucune validation « install BMad obligatoire » : tout dossier vaut root, y compris vide.
- Aucun argument de lancement côté produit : la mémoire gagne toujours (décision Gilles 2026-12-27).
- Aucune écriture dans le repo ouvert en dehors du mkdir à demande explicite (REQ-15, décision Gilles 2026-12-19) ; la marque « nouveau projet » vit hors repo (mémoire), jamais un fichier marqueur dans le projet.
- Pas de scaffolding d'arborescence : seul l'enregistrement de l'intention est livré (chantier séparé, décision 2 handoff).

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| REQ-01 | HAPPY_PATH | Projet ouvert/créé depuis le panneau | Root persisté dans `~/.config/bma-studio/projet.toml`, hors du repo ouvert | Écriture impossible (XDG absente, droits) → panneau intact, ligne d'erreur typée, mémoire non effacée |
| REQ-02 | HAPPY_PATH | Démarrage avec root mémorisé lisible | Ouverture directe sur ce root, sans panneau projet | — |
| REQ-03 | HAPPY_PATH | Démarrage sans root mémorisé | Panneau strictement bloquant : ni ✕ ni Échap interne, clic backdrop inerte ; seule sortie le bouton fenêtre | — |
| REQ-04 | HAPPY_PATH | Panneau ouvert | Flotte ~640 px au-dessus du cockpit atténué (scrim), zéro titre : breadcrumb première ligne | — |
| REQ-05 | HAPPY_PATH | Corps du panneau affiché | Arborescence moderne au comp : chevrons pivotants, guides 1 px, pastilles hover/sélection accent translucide, icônes dossier en trait, lignes 32 px, dossiers seuls | — |
| REQ-06 | HAPPY_PATH | Arborescence longue | Seules les lignes visibles sont rendues (fenêtrage sur le rect du scroll) | — |
| REQ-07 | HAPPY_PATH | Clic sur un nom de dossier | Le nom est sélectionné comme root candidat, sans naviguer | — |
| REQ-08 | HAPPY_PATH | Sélection changée | Breadcrumb la reflète ; clic sur une miette sélectionne cet ancêtre | — |
| REQ-09 | EDGE_EMPTY | Dossier vide parcouru | Reste sélectionnable, tag discret « (vide) » italique faint à droite | — |
| REQ-10 | HAPPY_PATH | Focus arborescence, ↑↓ / Entrée | ↑↓ déplace la sélection ; Entrée descend dans les sous-répertoires du dossier sélectionné (ne déclenche pas une action du pied) | Dossier sans sous-dossier → Entrée sans effet sur la sélection |
| REQ-11 | EDGE_EMPTY | Aucun dossier sélectionné | Les actions du pied portent sur le dossier courant de la navigation (base du breadcrumb) | — |
| REQ-12 | HAPPY_PATH | Clic « ＋ Nouveau dossier » | Première position de la liste = champ nommé (pré-rempli « nouveau-dossier ») : Entrée crée, Échap annule | — |
| REQ-13 | HAPPY_PATH | Entrée valide un nom | Dossier créé dans le dossier sélectionné (sinon courant) et sélectionné pour les actions du pied | — |
| REQ-14 | ERROR_CASE | Nom vide / collision / droits refusés | Ligne d'erreur typée visible, panneau intact | Wording typé par cas (créé/existe déjà/droits) |
| REQ-15 | HAPPY_PATH | Création validée | Seule écriture : création de répertoire, à demande explicite | Toute autre écriture silencieuse interdite |
| REQ-16 | HAPPY_PATH | Clic « Créer le projet ici » | Le dossier sélectionné s'ouvre comme root d'un nouveau projet | Root sans mémoire écrite → REQ-01 error handling |
| REQ-17 | HAPPY_PATH | Projet créé depuis le panneau | Intention d'établir l'arborescence initiale enregistrée (support : mémoire hors repo — Design Notes) | — |
| REQ-18 | HAPPY_PATH | Clic « Ouvrir ce dossier » | Le dossier sélectionné se charge comme racine telle quelle (reprise d'ancien projet) ; intention « nouveau » effacée | — |
| REQ-19 | ERROR_CASE | Root validé sans `.agents/skills/` | Panneau refermé ; la cockpit affiche l'erreur E02-REQ-05 existante, fenêtre intacte | Pas de double garde dans le panneau |
| REQ-20 | HAPPY_PATH | Session projet ouverte | Titlebar : chip-info muette (icône dossier + nom du projet courant) | — |
| REQ-21 | HAPPY_PATH | Session projet ouverte | Titlebar : bouton « Clôturer le projet » au repos (fond P2, liseré faint, semibold, icône sortie), hover rouge-foncé destructif | — |
| REQ-22 | EDGE_EMPTY | Premier lancement sans root mémorisé | Titlebar sans chip ni bouton — rien à clôturer | — |
| REQ-23 | HAPPY_PATH | Clic « Clôturer le projet » | Mémoire du root effacée immédiatement + panneau projet rouvert (mode Clôturer : ✕/Échap disponibles) | — |
| REQ-24 | HAPPY_PATH | Panneau « Clôturer » annulé (✕/Échap) | Projet chargé et contexte préservés ; chip + bouton restent en titlebar | — |
| REQ-25 | HAPPY_PATH | Focus sur « Ouvrir ce dossier » / « Créer le projet ici », Entrée | Le bouton visé est activé ; Tab circule les boutons de gauche à droite (décision 2026-12-27) | — |

## Decisions (Gilles, 2026-12-27 — réponses aux trois Open Questions du plan)

- **D1 — Root mémorisé introuvable** (dossier supprimé/déplacé depuis la dernière session) : traité comme « pas de mémoire » → panneau bloquant (REQ-03). L'app n'ouvre jamais un root inexistant ; la validation converge toujours vers une ouverture.
- **D2 — Derrière le panneau bloquant** : légende neutre dédiée dans la zone contenu de la cockpit — « Aucun projet ouvert — choisissez un dossier » (microcopy validée Gilles 2026-12-27) ; pas d'autre chrome neuf derrière le scrim, titlebar/barre de statut existantes inchangées.
- **D3 — Portée de navigation de l'arborescence** : enracinée à `$HOME` — chaque utilisateur Linux est enraciné dans son propre home ; aucune navigation au-dessus de `$HOME` (les miettes partent de `$HOME`) ; les projets hors `$HOME` sont hors de portée par conception (permissions Linux).

</frozen-after-approval>

## Code Map

- `bmad-ui/src/main.rs:259-274` -- boot : root depuis `argv[1]` (vide → cwd) + `scan_skills_dir` → `Catalog::Entries|RootErr` ; remplacé par la résolution mémoire seule.
- `bmad-ui/src/main.rs:304-343` -- watchers (skills, `_bmad-output` tickets, documents) + `bmad_engine::demarrer(root)` au boot ; à factorer en liaison réutilisable pour le changement de root.
- `bmad-ui/src/main.rs:506-508,634-673` -- `BmaStudioApp.racine_projet` + construit de ~30 champs (watchers, moteur, file pending) ; le switch remplace ces champs en bloc.
- `bmad-ui/src/main.rs:1204-1290` -- câblage Esc/Tab/Ctrl+K/Ctrl+B ; cas spéciaux panneau projet (Échap inertes en bloquant, Tab local aux boutons du pied).
- `bmad-ui/src/main.rs:1361` -- `Area` plein écran « couches_overlay » portant toute la pile flottante.
- `bmad-ui/src/main.rs:1653` -- idioome d'arrêt moteur existant : `Quitter` + `engine_fini.recv_timeout(3s)` ; réutilisé au changement de root.
- `bmad-ui/src/main.rs:1726-1738` -- rendu `Catalog::RootErr` (« Catalogue indisponible — {err} ») : l'erreur E02-REQ-05 que la cockpit garde (REQ-19).
- `bmad-ui/src/main.rs:2292-2454` -- `draw_titlebar` (mark, boutons fenêtre, drag StartDrag) ; chip + bouton « Clôturer » entre titre et boutons fenêtre ; `IconKind`/`window_button` 2476-2485.
- `bmad-ui/src/rail.rs:127-147` -- enum `Couche` ; ajouter la variante panneau projet.
- `bmad-ui/src/rail.rs:149-155,391-400` -- enum `Stop` + cycle Tab (`avancer_focus`) ; modèle des stops clavier (les stops du pied restent locaux au panneau).
- `bmad-ui/src/rail.rs:969-1019` -- `geom_couche` : gabarits dérivés (Chat 720×min(600,84vh) clamp 94vw) ; ajouter le gabarit projet ~640 px.
- `bmad-ui/src/rail.rs:1436-1520,1736-1785` -- `dessiner_couches` + backdrop `.55` + pop au clic backdrop ; le panneau projet ne se pop JAMAIS au backdrop (bloquant) ni au clic hors carte.
- `bmad-ui/src/reglages.rs:376-406` -- `chemin_config()` = `$XDG_CONFIG_HOME|~/.config` + `bma-studio/config.toml`, `serialiser` (cite les valeurs — bug backlog 5), `parser` (ne strippe pas les guillemets), `charger`/`enregistrer` ; réutiliser le RÉUTOIRE, pas le serializer plat pour la mémoire root.
- `bmad-core/src/skill.rs:207` -- `scan_skills_dir` : répertoire absent → `ParseError::Io` → `Catalog::RootErr` — c'est l'erreur E02-REQ-05 déjà en place pour un root sans skills (REQ-19 s'appuie dessus, aucun changement ici).
- `bmad-watch/src/lib.rs:55` -- `spawn` retourne `Option<Receiver<Snapshot<T>>>` ; « le thread détaché s'arrête quand le Receiver est dropé » — le switch droppe les anciens receivers, aucun changement bmad-watch.
- `bmad-engine/src/lib.rs:313-322` -- `Moteur {commandes, evenements, fini}` + `demarrer(racine)` ; second `demarrer` = nouveau runtime/thread, l'ancien doit être `Quitter`.
- `bmad-ui/src/palette.rs:513-556` -- idioome clavier ↑↓/Entrée + focus ring sur liste filtrée (modèle pour l'arborescence).
- `bmad-ui/src/documents_view.rs:637-652,1585` -- `peindre_thumb`/`geometrie_thumb` scrollbar overlay 8 px ; temporaire zéro-dépendance via `std::env::temp_dir()`+pid/cliclock (règle bmad-ui : pas de tempfile).
- `bmad-ui/src/chat.rs:1476-1489` -- `TextEdit` + `lock_focus(true)` : idioome du champ inline (réutilisé pour le champ « nouveau dossier »).
- Tests -- `mod tests*` in-crate + harnais egui headless (`rail.rs:2379`, `main.rs:3251` mesure()) ; `cargo test --workspace` (472 verts au baseline).

## Tasks & Acceptance

**Execution:**
- [ ] `bmad-ui/src/memoire_projet.rs` (nouveau) -- module mémoire : chemin `<config-dir>/bma-studio/projet.toml`, `charger`/`enregistrer`/`effacer` (clés `racine`, `projet_nouveau`), parser défensif (strippe guillemets), écriture brute sans guillemets -- REQ-01, REQ-17, REQ-23 ; tests unitaires sur répertoire temporaire zéro-dépendance.
- [ ] `bmad-ui/src/main.rs` -- boot : suppression de la résolution `argv[1]`/cwd, ouverture directe si mémoire lisible sinon panneau bloquant ; factorisation de la liaison racine (catalogue + 3 watchers + moteur + renvoi config) en fonction réutilisable par le changement de root -- REQ-02, REQ-03 ; tracé du trou backlog 12 dans les notes.
- [ ] `bmad-ui/src/panneau_projet.rs` (nouveau) -- le panneau : breadcrumb cliquable, barre d'outils « ＋ Nouveau dossier », arborescence lazy (lignes visibles seulement, dossiers seuls, géométrie comp 32 px/chevrons/guides/pastilles), sélection sans navigation, clavier (↑↓, Entrée descend, Tab pied gauche→droite, Entrée active), tag « (vide) », champ inline de création, ligne d'erreur typée, pied chemin mono faint + « Ouvrir ce dossier » fantôme / « Créer le projet ici » accent -- REQ-04..REQ-18, REQ-25 ; tests peints headless + tests du modèle d'arbre.
- [ ] `bmad-ui/src/rail.rs` -- variante `Couche::PanneauProjet` + gabarit ~640 px clamp écran + exceptions backdrop (jamais de pop) et Échap (inerte en bloquant, annule en Clôturer) -- REQ-03, REQ-04.
- [ ] `bmad-ui/src/main.rs` -- titlebar : chip-info muette + bouton « Clôturer le projet » (repos P2/faint/semibold/icône sortie, hover err-bg/err-tx) en session seulement ; absents sans projet -- REQ-20, REQ-21, REQ-22.
- [ ] `bmad-ui/src/main.rs` -- flux clôturer/changer : clic → `effacer()` immédiat + panneau rouvert en mode Clôturer ; annulation ✕/Échap → session préservée ; confirmation d'un nouveau root → switch complet (ancien moteur `Quitter`+acquit borné, drop des receivers watchers, re-liaison, renvoi config, remise à zéro chat/sessions) -- REQ-16, REQ-18, REQ-23, REQ-24.
- [ ] Tests -- cas limites de la matrice (mémoire absente/illisible, collision, droits, dossier vide, root sans skills, Tab/Entrée) + peinture headless du panneau dans ses deux modes.

**Acceptance Criteria:**
- WHEN le workspace est buildé, `cargo test --workspace` shall rester vert sans warning (baseline 472).
- WHEN la revue visuelle AGENTS.md est menée, les captures avant/après des deux modes (premier lancement bloquant / Clôturer) shall être consignées dans `_bmad-output/`.
- WHEN un projet est ouvert, le repo ouvert shall être intact (hash/mtime inchangés après un cycle ouvrir→clôturer) ; seule la mémoire `~/.config/bma-studio/projet.toml` change.

## Implementation Notes

## Plan Change Log

## Review Triage Log

## Design Notes

- **Support de la mémoire (REQ-01/17/23)** : fichier dédié `<config-dir>/bma-studio/projet.toml` — même répertoire que `config.toml` des Réglages (`chemin_config()` réutilisé), mais PAS le serializer plat : il cite les valeurs et son parser ne strippe pas les guillemets (bug backlog 5) — un chemin y serait corrompu ; et un `enregistrer()` des Réglages réécrirait `config.toml` sans le champ root. Clés : `racine = <chemin brut>` + `projet_nouveau = true|false`. Le parser strippe défensivement les guillemets environnants à la lecture.
- **Marque « nouveau projet » (REQ-17, support délégué au plan par la story)** : booléen `projet_nouveau` dans la mémoire hors repo — posé à « Créer le projet ici », effacé à « Ouvrir ce dossier ». Jamais de fichier marqueur dans le projet (interdit REQ-15/never). Sa consommation (scaffolding) est le chantier séparé de la décision 2 du handoff.
- **Changement de root en session** : idioomes existants réutilisés — moteur : `Quitter` sur l'ancien `commandes` + attente bornée `fini.recv_timeout(3s)` (déjà main.rs:1653), puis `demarrer(nouveau_root)` ; watchers : drop des anciens `Receiver` (arrêt documenté bmad-watch, aucun changement bmad-watch) + spawn des nouveaux ; chat/sessions remis à zéro (appartiennent au ledger de l'ancien root) ; config MCP/inférence renvoyée au nouveau moteur (flags `config_envoyee`/`mcp_envoyee` réarmés).
- **Boot sans argument (décision Gilles 2026-12-27)** : `argv[1]` et le repli cwd disparaissent de la résolution racine — la mémoire gagne toujours ; sans mémoire = panneau bloquant (état nommé), ce qui fait disparaître le chemin « racine vide silencieuse » du backlog 12 (sa clôture board reste une décision au moment de la livraison). Mémoire présente mais root introuvable → également panneau (D1) : le boot ne teste jamais l'ouverture d'un root avant de l'afficher comme candidat.
- **Arborescence enracinée à `$HOME` (D3)** : premier niveau = dossiers de `$HOME` ; miettes depuis `$HOME`, aucun ancêtre au-dessus ; readdir paresseux par répertoire déplié (cache de session, INV-3).
- **Derrière le panneau bloquant (D2)** : légende neutre dédiée « Aucun projet ouvert — choisissez un dossier » dans la zone contenu — microcopy validée Gilles 2026-12-27, seul wording neuf de la story ; le chemin `Catalog::RootErr` existant reste pour un root chargé devenu illisible en session.
- **Rendu paresseux (REQ-06)** : pas de virtualisation existante dans le repo — fenêtrage manuel sur le rect rendu du `ScrollArea` (offset × hauteur de ligne 32 px), géométrie thumb réutilisée de `documents_view` ; lecture disque par répertoire déplié (cache de session, re-readdir à chaque dépliage — INV-3).
- **Clavier (REQ-10/25, décisions 2026-12-27)** : focus arborescence par défaut ; Tab circule Arborescence → « Ouvrir ce dossier » → « Créer le projet ici » (ordre gauche→droite du pied) ; Entrée sur l'arborescence descend (déplie le sélectionné + sélectionne le premier sous-dossier ; dossier vide = dépliage seul) ; Entrée sur un bouton du pied l'active. Stops du pied locaux au panneau (le cycle Tab global reste inchangé).

## Verification

**Commands:**
- `cargo test --workspace` -- expected: tout vert (baseline 472 + nouveaux tests), 0 warning.
- `cargo build --workspace` -- expected: 0 warning.

**Manual checks (if no CLI):**
- Revue visuelle AGENTS.md (serveur MCP computer-use-linux, règle du dépôt) : effacer la mémoire → lancement → panneau bloquant sans ✕/Échap, titlebar sans chip ni bouton ; naviguer (↑↓, Entrée descend, Tab vers un bouton du pied) ; créer « demo-projet », « Créer le projet ici » → cockpit sur ce root en nouveau projet marqué (erreur E02-REQ-05 si pas de `.agents/skills/`) ; relancer → réouverture directe sans panneau ; « Clôturer le projet » → mémoire effacée + panneau rouvert ; ✕/Échap → session continue sur le projet chargé. Captures avant/après consignées dans `_bmad-output/`.
- Cycle disque (REQ-01) : hash/mtime du repo ouvert inchangés après ouvrir→clôturer ; `projet.toml` présent hors repo.