---
title: 'Échec typé et relance honnête (E15 S2)'
type: feature
ticket: '2'
created: '2026-12-28'
status: built
baseline_revision: '1c64f2bc55e9b0fc499de3e370f6f48690b98dc5'
route: full
route_source: auto
risk: medium # domaine d'échec du bootstrap : faux vert ou impasse si mal borné — mais périmètre de bordure (état + bouton + tests), zéro dépendance neuve, zéro changement core/engine
review: thorough
review_source: pinned
lenses_ran: [blind-hunter, edge-case-hunter, verification-gap, intent-alignment]
review_loop_iteration: 0
context:
  - bmad-ui/src/panneau_projet.rs
  - bmad-core/src/lib.rs
  - bmad-ui/src/main.rs
  - bmad-ui/src/bootstrap.rs
  - bmad-ui/src/memoire_projet.rs
  - _bmad-output/epic-bootstrap-projet-neuf/arch-epic-bootstrap-projet-neuf/arch-epic-bootstrap-projet-neuf.md
  - _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E15-REQ-05, E15-REQ-05b, E15-REQ-06, E15-REQ-07, E15-REQ-08 · INV-2, INV-3

**Problem:** en S1, l'échec du worker retombe sur la ligne typée existante + bouton au repos (la seam `Echec` du panneau est posée mais non câblée, `#[allow(dead_code)]` motivé) : pas de « Réessayer » dédié, et le domaine d'échec (réseau coupé, archive corrompue, relance, bord relance, whitelist) n'a pas ses tests S2.

**Approach:** câbler l'état `Echec` (ligne typée REQ-14 + bouton « Réessayer » idiome Réglages, panneau intact) ; la relance rejoue le cycle complet d'installation sur le root pinné avec les options mémorisées ; border par tests le domaine d'échec, piner la non-régression « Ouvrir ce dossier », prouver le bord relance via la garde E02-REQ-05 EXISTANTE (AD-34 — zéro code nouveau), vérifier la whitelist statique (REQ-08).

## Boundaries & Constraints

**Always:** INV-2 — échec = ligne typée + « Réessayer », jamais d'impasse ni de faux vert ; worker mort inclus. INV-3 — la garde relit le DISK (`.agents/skills/`), jamais un état interne ; mémoire = fichiers `cat`-ables, format gelé. Panneau intact (arborescence, pied, breadcrumb, clavier gelés). Copy figée : « Réessayer », « Installation… », lignes françaises de la taxonomie. Retry = cycle COMPLET (jamais de reprise partielle — seam 2). Écriture 100 % dans le root. Relance = mêmes root + options que la tentative échouée (consentement déjà donné ; le prévol interne de `installer` garde toujours le cas A).

**Never:** toucher « Ouvrir ce dossier » (REQ-18/19), le contrat E02-REQ-05, la whitelist Annexe A (AD-12/13), `bmad-watch`, `bmad-engine`, `bmad-core` ; refaire le prévol au retry (pas de re-confirmation — le bruit contre l'échec réseau) ; domaine S1 (prévol, confirmation, atomicité — cette story ne fait que borner l'échec) ; cycle Tab clavier gelé (Arbre→Ouvrir→Créer — décision Gilles 2026-12-27) : « Réessayer » est souris seule, le chemin clavier existant étant « Créer le projet ici » ; dépendances neuves.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|---------------|---------------------------|----------------|
| E15-REQ-05 | Réseau coupé (API ou tarball) | source factice → `Err(Reseau)` | état `Echec` + ligne « Réseau : … » + « Réessayer » ; zéro écriture finale ; staging purgé | panneau intact (INV-2) |
| E15-REQ-05 | Archive corrompue | octets poubelle / gzip tronqué / anchor absent / entrée `../evil` | `ArchiveIncomplete`/`PayloadIncomplet`/`ArchiveInvalide` → idem ; zéro pose dans le root | tests S1 existants pinés, domaine Reseau ajouté en S2 |
| E15-REQ-05b | « Réessayer » après rétablissement | source factice échec-puis-succès (compteurs) | cycle complet relancé : `resoudre` + `telecharger` = 2 chacun, aucune reprise partielle, succès final (arbre + verrou + mémoire consommée) | — |
| E15-REQ-06 | « Ouvrir ce dossier » sur projet existant | geste `ouvrir` routé | dossier chargé tel quelle ; ZÉRO appel source, zéro écriture dans le root | suites REQ-18/19 vertes (non-régression) |
| E15-REQ-07 | Redémarrage après installation interrompue | mémoire (`racine`, `projet_nouveau = true`) + root SANS skills (staging seul, ou `_bmad` sans `.agents`) | boot → `Catalog::RootErr` « Catalogue indisponible » — jamais `Entries` ; verrou absent toléré | la garde E02-REQ-05 fait tout (AD-34, zéro code nouveau) ; garde relisant le disque (INV-3) |
| E15-REQ-08 | Après installation BMAD | statique | `WHITELIST_SCRIPTS` inchangé ; code d'installation sans contact `bmad-engine`/whitelist | tests `whitelist_production_saine` + engine verts ; revue du diff |
| INV-2 | Worker mort sans envoyer (panic/kill) | canal `Disconnected` | `Echec` + ligne typée + « Réessayer » (même relance) — jamais « Installation… » figé | tests S1 mis à jour (le dédié était le domaine S2) |
| INV-2 | Sélection d'un autre dossier pendant `Echec` | geste de sélection | `Echec` effacé (→ Repos) : la cible pinnée de la relance n'est plus atteignable | idiom « tout geste de sélection efface la ligne typée » étendu à l'état |

</frozen-after-approval>

## Code Map

- `bmad-ui/src/panneau_projet.rs` -- `EtatInstallation` (~216) : `Echec(String)` à câbler (dead_code retiré) ; `GestesPanneauProjet` (~723) : ajouter `reessayer: bool` ; `selectionner` (~435) : efface `erreur` — étendre à `Echec` ; `peindre_liste` (~1172) : ligne d'erreur REQ-14 — y poser le bouton outline « Réessayer » quand `Echec` ; constantes W_* (~82) : ajouter `W_REESSAYER` ; `gerer_clavier` (~1716) : garde Occupe seule — `Echec` reste au clavier normal (rien à changer) ; `peindre_pied` (~1499) : `Echec` → pied normal actif (rien à changer).
- `bmad-ui/src/main.rs` -- `pomper_installation` (~1104) : Err/Disconnected → `Echec` + ligne typée + `installation_courante` CONSERVÉE (cible pinnée) ; `demarrer_installation` (~1049) : mémoriser les options ; `update()` (~1443) : routage geste `reessayer` ; helpers purs à côté d'`intention_du_geste` (~3218)/`plan_confirmer` (~3232) : `plan_reessayer` (idiome table pinée) ; `decision_echap_panneau` (~3192, appelant ~1835) : `Echec` ≠ Occupe → comportement normal, AUCUN changement ; garde ~4156 ; tests E15 ~4244-4460 (2 tests S1 à mettre à jour + 3 littéraux `GestesPanneauProjet` ~4186) ; boot `main()` (~455) : `charger_valide` → `ligaturer_racine` — `projet_nouveau` JAMAIS relu au boot (AD-33/34).
- `bmad-ui/src/bootstrap.rs` -- `ErreurInstallation` (~35, `message()` ~55) ; `installer` (~669) : prévol propre + purge staging sur erreur — retry sûr tel quel (rien à changer) ; `SourceAmont` (~491) ; tests : `SourceFactice` (~1187, compteurs `resolutions`/`telechargements`) à étendre en injection d'échec + wrapper `Arc` pour compter à travers deux tentatives ; `archives_corrompues_typpees` (~1781) couvre déjà le domaine archive.
- `bmad-ui/src/memoire_projet.rs` -- `enregistrer_de` (~128), `charger_de` (~98), `charger_valide_de` (~114) : aller-retour mémoire des tests REQ-06/07 (chemin injecté — jamais la mémoire réelle).
- `bmad-core/src/outils.rs` -- `WHITELIST_SCRIPTS` (~381) + `whitelist_production_saine` (~817) : REQ-08 — INTOUCHÉ, exécuter.
- Contrats : [arch-epic](../arch-epic-bootstrap-projet-neuf/arch-epic-bootstrap-projet-neuf.md) (seams 2/4, AD-31/34/35, table d'interruption, matrice de tests), [EXPERIENCE.md](../../../prototypes/bmad-studio-native/EXPERIENCE.md) « Installation à la création » (état Échec), plan S1 (`story-creer-le-projet-ici-installe-bmad-de-bout-en-bout-plan.md`, seams laissés à S2).

## Tasks & Acceptance

**Execution:**
- [x] `bmad-ui/src/bootstrap.rs` -- étendre `SourceFactice` (tests) : injection d'échecs typés `Reseau` comptés avant succès (`echecs_resolution`/`echecs_telechargement`) + wrapper `Arc` partageant les compteurs à travers deux tentatives ; tests domaine réseau : `Reseau` sur l'API et sur le tarball → `Err` typé, zéro écriture finale, staging purgé -- matrice E15-REQ-05 (réseau) ; le domaine archive est déjà piné (`archives_corrompues_typpees`).
- [x] `bmad-ui/src/panneau_projet.rs` -- câbler `Echec` (doc contrat S2, dead_code retiré) ; `W_REESSAYER = "Réessayer"` (EXPERIENCE.md) ; geste `gestes.reessayer` ; bouton outline « Réessayer » à droite de la ligne REQ-14 quand `Echec` (idiome Réglages : contour LINE, rayon 7 px, hauteur 26 px, hover teinte ; largeur réservée, message wrappé à la largeur restante) ; `selectionner` efface aussi `Echec` -- EXPERIENCE.md état Échec ; tests glue : bouton absent hors `Echec`, geste levé au clic, sélection vide l'état.
- [x] `bmad-ui/src/main.rs` -- `pomper_installation` : Err ET Disconnected → `Echec(message)` + ligne typée + `installation_courante` conservée + `scroll = 0` (unité d'échec visible) ; `demarrer_installation` mémorise `OptionsInstallation` ; helper pur `plan_reessayer(installation, courante)` + routage `update()` → `demarrer_installation(racine, options, None)` (cycle complet, mémoire réécrite idempotente) ; mettre à jour les 2 tests S1 (`installation_echec…`, `worker_mort…`) + les 3 littéraux gestes ; NOUVEAUX tests : `reessayer` échec→succès (compteurs 2/2, arbre + verrou + mémoire consommée), REQ-06 `ouvrir` zéro installation (racine inchangée, `installation_rx` None), REQ-07 boot interrompu (mémoire+`true` sans skills → `RootErr` ; variante avec skills → `Entries` — la garde lit le disque), table `plan_reessayer` -- matrice E15-REQ-05b/06/07 + INV-2.
- [x] `bmad-core` + `bmad-engine` -- AUCUNE modification (REQ-08) : exécuter `whitelist_production_saine` + tests outils engine ; le diff doit rester vide sur ces crates -- AD-12/13.
- [x] Revue visuelle AGENTS.md -- build réel (`cargo run`) avec MCP computer-use-linux, helper `/tmp/cu.sh` : (a) root en lecture seule → échec `Disque` typé + « Réessayer » (captures) → droits restaurés + « Réessayer » → succès (capture) ; (b) kill réel (SIGKILL) en pleine installation puis relance → « Catalogue indisponible » honnête + récupération Clôturer→Créer (captures — REQ-07 process réel) ; (c) réseau coupé via `unshare -Un` si le namespace utilisateur passe dans la session — sinon le dire explicitement au log de revue (règle AGENTS.md). Captures consignées dans Implementation Notes + dossier preuves `_bmad-output/`. hitl : Gilles valide les états d'échec.

**Acceptance Criteria:**
- E15-REQ-05: WHEN le worker d'installation échoue (réseau ou archive), THEN le panneau shall porter l'état `Echec` avec ligne typée REQ-14 et bouton « Réessayer », arborescence et pied intacts.
- E15-REQ-05b: WHEN « Réessayer » est cliqué, THEN l'app shall rejouer le cycle complet sur le root pinné (résolution + téléchargement + vérification + commit), sans reprise partielle.
- E15-REQ-06: WHEN le geste « Ouvrir ce dossier » est routé, THEN l'app shall émettre ZÉRO appel source et écrire ZÉRO chose dans le root.
- E15-REQ-07: WHEN l'app redémarre avec mémoire (`racine`, `projet_nouveau = true`) et un root sans `.agents/skills/`, THEN le catalogue shall être `RootErr` « Catalogue indisponible » — jamais `Entries`.
- E15-REQ-08: WHEN la story est livrée, THEN `WHITELIST_SCRIPTS`, `bmad-core` et `bmad-engine` shall être strictement identiques au baseline `1c64f2b` (revue du diff).
- Revue visuelle: WHEN le build réel tourne, THEN les captures des états d'échec shall être consignées au plan et validées par Gilles (règle AGENTS.md, hitl).

## Implementation Notes

- **Code — `bmad-ui/src/panneau_projet.rs`** : `Echec(String)` câblé (dead_code retiré, contrat S2 documenté) ; `W_REESSAYER = "Réessayer"` ; geste `GestesPanneauProjet.reessayer` ; `selectionner` + `clic_miette` effacent `Echec`→`Repos` (Occupe intact) — idiom « tout geste de sélection efface la ligne typée » étendu à l'état. Ligne REQ-14 en `Echec` : message wrappé à la largeur restante + bouton outline « Réessayer » aligné à droite (idiome Réglages : contour LINE, rayon 7 px, hauteur 26 px, hover `TEXT.gamma_multiply(0.10)` ; constantes `REESSAYER_PAD_X`/`GAP_REESSAYER`/`H_SAISIE_REESSAYER` ; helpers purs `rect_bouton_reessayer` + `peindre_bouton_reessayer`). Tests glue : `selection_efface_etat_echec`, `bouton_reessayer_echec_seulement_et_clic` (mesure de police après la première frame `ctx.run` — piège consigné).
- **Code — `bmad-ui/src/main.rs`** : champ `installation_options: Option<OptionsInstallation>` mémorisé à `demarrer_installation`, effacé à `basculer_vers_racine` ; `pomper_installation` : Err ET Disconnected → `Echec(message)` + ligne typée + `scroll = 0`, `installation_courante` CONSERVÉE (cible pinnée de la relance) ; copy Disconnected mentionne « Réessayer » ; helper pur `plan_reessayer(installation, courante)` (exige `Echec` + racine pinnée) ; `update()` route `gestes.reessayer` → `demarrer_installation(racine, options, None)` — cycle complet, jamais de reprise partielle (seam 2). 2 tests S1 mis à jour (`worker_mort_sans_envoyer_etat_echec_et_ligne_tipee`, `installation_echec_etat_echec_cible_pinnée`) + 3 littéraux gestes ; NOUVEAUX : `plan_reessayer_table_2026_12_28`, `reessayer_apres_reseau_retabli_cycle_complet_puis_succes` (compteurs partagés 2/2 via `Arc` ; la relance est pilotée par `demarrer_installation` — même seam que le routage `update()` — pour ne pas toucher le réseau réel en test), `ouvrir_ce_dossier_zero_appel_source_zero_ecriture` (REQ-06), `boot_apres_installation_interrompue_rooterr_jamais_entries` (REQ-07, 3 variantes).
- **Code — `bmad-ui/src/bootstrap.rs` (tests seulement)** : `SourceFactice` restructuré sur `Arc<EtatSourceFactice>` (compteurs atomiques `resolutions`/`telechargements` + injection d'échec `Reseau` one-shot avant succès) ; `OptionsInstallation` : `PartialEq, Eq`. NOUVEAUX : `reseau_coupe_api_ou_tarball_typed_zero_ecriture`, `reseau_retabli_relance_cycle_complet_compteurs_partages`.
- **Revue visuelle AGENTS.md (captures `_bmad-output/evidence-e15-s2-revue-visuelle/`)** :
  - (a) root en lecture seule → « Disque : Permission denied (os error 13) — installation annulée, staging purgé. » + « Réessayer », panneau intact, scroll remis à 0 (captures 01–04) ; droits restaurés + clic « Réessayer » → succès réel : `.agents`/`_bmad`/verrou sur disque, dashboard chip + Watcher actif (capture 05).
  - (b) SIGKILL en pleine installation (root laissé avec `.bmad-telechargement` seul) → relance : boot ouvre le root (D1/AD-34), Skills = « Catalogue indisponible — lecture impossible de …/.agents/skills » (captures 07–08, REQ-07 process réel — la garde E02-REQ-05 fait tout, zéro code nouveau) ; récupération : « Clôturer le projet » → panneau avec root pré-sélectionné (capture 11) → « Créer le projet ici » → succès (capture 12 : table ronde 9 agents, Watcher actif, `.agents`+`_bmad` posés, mémoire réécrite `projet_nouveau = false` — intention consommée).
  - (c) réseau coupé réel via `unshare -Un` (namespace utilisateur PASSANT dans la session) → « Réseau : error sending request for url (https://api.github.com/repos/bmad-code-org/BMAD-METHOD/releases/latest) — installation annulée, rien n'a été posé. » + « Réessayer », panneau intact (capture 13).
  - hitl RESTANT : Gilles doit valider les états d'échec (critère d'acceptation « validées par Gilles ») — captures consignées, validation humaine en attente.
- **Interférences de session parallèle (tracées, hors périmètre)** : une autre session fait tourner ses propres instances `bmad-ui` (travail `dashboard.rs` agent_clic) : elle a écrasé/effacé le fichier mémoire partagé pendant la revue et tué ma première instance de récupération ; le chemin de consommation mémoire est piné par le test unitaire `installation_succes_memoire_consommee_et_switch` + REQ-09 ; les captures ont été reprises après re-`activate_window`. Le dialogue « Bureau à distance » du serveur computer-use-linux frais a été opéré au clavier pont (space, Tab×3 avec focus « Partager » vérifié, Entrée) — le 1er clic d'un processus serveur frais bloque jusqu'au consentement (recette AGENTS.md confirmée).
- **Nettoyage** : roots de test supprimés (`projet-e15s2-preuve`, `projet-e15s2-kill`, `projet-e15s2-net`) ; mémoire restaurée depuis `memoire-projet-avant-test.bak` ; instances bmad-ui de la revue tuées.

## Plan Change Log

## Review Triage Log

Revue thorough — 4 lentilles (blind-hunter, edge-case-hunter, verification-gap, intent-alignment), 2026-12-28. Chaque finding vérifié au fichier/ligne cité avant verdict.

**Blind hunter :**
- BH1 overflow galley wrappée > hauteur 36 px de la ligne REQ-14 — `low`, rejeté : la Design Notes gèle la ligne à 36 px + clip inchangé (contrat du plan) ; la capture 13 (vraie cause `reqwest` longue) tient sur 2 lignes dans la bande ; le débordement résiduel exige ≥3 lignes et tout correctif (hauteur dynamique ou troncature) dévie du contrat gelé sans harm quotidien démontré.
- BH2 pas de repaint à la transition Err/Disconnected→Echec — `false` : `pomper_installation` tourne AVANT le repaint du frame et avant sa peinture — le frame de bascule peint déjà `Echec` ; `Echec` est statique (Design Notes), aucun repaint ultérieur requis.
- BH3 sonde `SourceFactice` jamais câblée dans `ouvrir_ce_dossier_zero_appel_source_zero_ecriture` (assertions tautologiques) — `low` → **patch** (voir ci-dessous ; fusionné avec VG-other « sonde » et IA-c).
- BH4 `unwrap_or_default()` sur `installation_options` au retry — `false` : options posées à `demarrer_installation` (main.rs:1137) et effacées SEULEMENT avec la cible pinnée à `valider_racine` (main.rs:1056) — `Echec` ⟹ `installation_options == Some(..)` par construction ; le fallback est inatteignable.
- BH5 `ouvrir_discussion_agent` ne commute pas d'agent (`chat.is_none()`) — **defer** : hunk du travail parallèle dashboard (agent_clic), pas causé par ce changement ; son propre build/portail de revue le traitera.
- BH6 hover lift peint 3 px hors du hit rect (`dashboard.rs`) — **defer** : idem travail parallèle.
- BH7 `cursor:pointer` absent des cartes agent — **defer** : idem.
- BH8 test source-text `clic_carte_agent_cable_de_bout_en_bout` fragile/aveugle au comportement — **defer** : idem (également porté par VG2).
- BH9 nom de test non-ASCII `installation_echec_etat_echec_cible_pinnée` — rejeté : cosmétique, harm non nommé au-delà d'une spéculation grep ; si réel = `low` → rejet avec note.
- BH10 paramètre `largeur_texte` recevant la largeur du label — `false` : le paramètre reçoit exactement ce que son nom dit (largeur texte du bouton → largeur bouton = texte + padding) ; aucune sortie incorrecte au site cité.
- BH11 id de clic du bouton keyé par profondeur seule — `false` : idiome du panneau (tous les widgets `Id::new(("projet_…", profondeur…))`, panneau_projet.rs:853-1465) ; instance unique + une seule ligne d'erreur à la fois.
- BH12 preuves visuelles absentes du changeset — `false` : captures 01–13 présentes sur disque (`_bmad-output/evidence-e15-s2-revue-visuelle/`, untracked) et référencées par le plan ; le diff texte exclut les binaires.
- BH13 bookkeeping plan (`status: built` avant revue/HITL) — rejeté : finding sur le fichier de plan sans défaut de code nommé ; statut géré par le workflow (passé `in-review` à la revue).
- BH14a branche `panneau_projet == None` de `entree_echec` gardant la cible — `false` : inatteignable en pratique — l'installation démarre du geste panneau et « l'état survit au pop » (main.rs:1503-1504), donc `panneau_projet` est `Some` dès qu'un worker tourne.
- BH14b `Echec` périmé survit fermeture/réouverture du panneau — `low`, rejeté : rare (fermer le panneau après échec puis rouvrir), la relance reste correcte (même root, rien de posé), l'intent ne couvre que les gestes de sélection ; tracé en Design Notes plutôt que patché (correctif non direct : transition non définie par l'intent).

**Edge case hunter :**
- EC1 « Réessayer » peint à côté d'une erreur de validation de création (`lancer_creation` efface `erreur` mais pas `Echec` ; `valider_creation` pose une nouvelle `erreur`) — `low` → **patch** : reachable en 3 gestes (Echec → ＋ Nouveau dossier → nom vide) ; le bouton se retrouve apparié à une erreur non-installation et le message d'échec d'origine est perdu. Correctif minimal : `effacer_echec()` dans `lancer_creation`.
- EC2 overflow wrappage — fusionné BH1.
- EC3 bouton peint mais inerte si `actif == false` — `false` : `actif = false` = couche au-dessus, panneau ENTEMENT inerte (règle E03, doc `peindre_panneau_projet`) — le bouton suit la règle de TOUS les widgets du panneau, pas un affordance morte spécifique.
- EC4 dérive roster entre peinture et clic (`agent_clic` indexaire) — **defer** : travail parallèle dashboard.
- EC5 claim hover lift (dashboard) — **defer** : fusionné BH6.

**Verification gap :**
- VG1 routage retry de `update()` (geste → `plan_reessayer` → lecture `installation_options`) exercé par AUCUN test ; un `false` codé en dur au site de lecture ne ferait échouer aucun test ; régression cas B = perte du consentement `remplacer_payloads` → boucle `EmplacementOccupe` invisible — `medium` → **patch** (gap pré-vérifié, trusted as filed ; fusionné IA-a).
- VG2 test source-text dashboard prétendant « bout-en-bout » sans couverture comportementale — **defer** : travail parallèle dashboard.
- VG-other staging « purgé » tautologique dans `reseau_coupe_api_ou_tarball…` — `false` : la purge vit dans le code `installer` INCHANGÉ, piné par les tests S1 (bootstrap.rs:1516/1543/1766) ; l'assertion redondante tient et documente l'invariant.
- VG-other copy « Réessayer » non-pinée en littéral (`W_REESSAYER`) — rejeté : parité avec la convention `W_*` existante (aucun `W_*` ne pin son littéral) ; la copy de la ligne Disconnected est pinée via `contains("Réessayer")`.

**Intent alignment :**
- IA-a REQ-05b testé en deux segments disjointes, pas through-test — fusionné VG1.
- IA-b REQ-07 asserté à la couche liaison, pas au boot — `false` : le test rejoue EXACTEMENT le chemin D1 que `main()` appelle (`charger_valide_de` + `ligaturer_racine`) ; la preuve process réel (SIGKILL → « Catalogue indisponible ») existe en captures 07–08.
- IA-c REQ-06 compteur de sonde structurellement vide — fusionné BH3.
- IA-d domaines archive/Echec répartis sur deux surfaces — `false` : chaque clause AC est couverte quelque part ; l'audit matrice (12 tests, tous exécutés et verts) passe.
- IA-e résidu pin « inatteignable » vs effacé — `false` : choix documenté (Design Notes « Cible pinnée »), conforme à la wording de la matrice (« n'est plus atteignable »).
- IA-f `unwrap_or_default()` — fusionné BH4.
- IA-g preuves hors diff — fusionné BH12.
- IA-h hunks hors intent (dashboard/GDS) — note de périmètre ; **defer** groupé ci-dessous.

**Routing — entrées survivantes :**
1. **patch** EC1 — `lancer_creation` doit effacer `Echec` (+ assertion glue).
2. **patch** VG1/IA-a — pinner la lecture des options mémorisées au routage retry (régression cas B invisible).
3. **patch** BH3/VG-other — retirer les assertions de sonde tautologiques du test REQ-06.
4. **defer** — findings du travail parallèle dashboard agent-card (BH5/BH6/BH7/BH8/EC4/VG2) : non causés par ce changement, à traiter par le build/revue de cette change-là.

Aucun `intent_gap` ni `bad_plan` : pas de loopback ; les 3 patchs sont renvoyés au sous-agent d'implémentation (session a8fd5401).

**Patches appliqués (implémentation, 2026-12-28) :**
1. EC1 — `self.effacer_echec()` dans `lancer_creation` (panneau_projet.rs) + assertion glue dans `selection_efface_etat_echec` (`Echec` → `Repos` + champ nommé ouvert).
2. VG1/IA-a — `reessayer_apres_reseau_retabli_cycle_complet_puis_succes` : tentative 1 en `remplacer_payloads = true`, assertion `installation_options == Some(OptionsInstallation { remplacer_payloads: true })`, relance qui repart avec cette option ; + test source-text `bloc_reessayer_lit_options_memorisees` pinant le bloc `gestes.reessayer` → `plan_reessayer` → `self.installation_options` de `update()` (un `false` codé en dur au site de lecture ferait échouer le test).
3. BH3/VG-other — sonde `SourceFactice` + assertions de compteurs tautologiques retirées de `ouvrir_ce_dossier_zero_appel_source_zero_ecriture` ; gardes réelles conservées (`installation_rx`/`installation_courante` absentes, root inchangé, mémoire correcte) ; doc-comment ajusté.
Vérification bornée : `cargo test -p bmad-ui` → 290 passed / 0 failed (seule la crate des fichiers édités).

## Design Notes

- **Placement du bouton « Réessayer »** : à droite de la ligne d'erreur REQ-14, dans la même unité visuelle — l'arch-epic délègue explicitement ce placement pixel au builder (« glu panneau — placement pixel du bouton « Réessayer » ») et le comp `modal-ouverture-projet.html` ne couvre pas les états d'installation (arch-epic, Spine impact). Idiom Réglages repris (`peindre_boite_echec`/`peindre_bouton_outline` : contour LINE, rayon 7 px, 26 px, hover teinte). Message wrappé à la largeur restante (causes `reqwest` longues) — la ligne garde sa hauteur 36 px, clip liste inchangé.
- **Divergence mermaid tracée** : le diagramme de l'arch-epic montre `Occupe --> Repos` à l'échec, mais la seam 4 (« visible en état Échec seulement ») et EXPERIENCE.md (Échec = l'un des QUATRE états validés) font de `Echec` un état à part entière — la variante `Echec(String)` existe depuis S1 précisément pour ce contrat. L'état `Echec` fait foi ; le bouton n'est peint que là.
- **Retry sans re-prévol** : REQ-05b énumère « re-téléchargement + vérification + pose » ; le consentement a été donné au clic initial, l'échec est réseau/archive — re-afficher la confirmation serait du bruit. Le prévol INTERNE de `installer` (étape 1) garde le cas A (projet apparu → refus typé). Les options (`remplacer_payloads`) sont mémorisées à `demarrer_installation` — le cas B (payloads non supprimés faute de commit) les retrouve tels quels au commit.
- **Worker mort → `Echec` aussi** : le test S1 `worker_mort_sans_envoyer_repos_et_ligne_tipee` portait la note « (S1 — Réessayer dédié = S2) » — incohérence évitée : Err du worker et Disconnected sont tous deux « rien n'a été posé, relançable » (INV-2), même état, même relance.
- **`scroll = 0` à l'entrée en `Echec`** : sans quoi l'unité d'échec peut être hors-champ sur un arbre défilé (l'utilisateur ne verrait ni ligne ni bouton — risque d'impasse INV-2). Les autres lignes typées S1 (prévol, mémoire) gardent leur comportement — constat consigné dans deferred-work, hors périmètre de cette story.
- **Cible pinnée** : `installation_courante` est CONSERVÉE à l'échec (S1 la consommait) ; elle ne se lit que via `plan_reessayer` qui exige l'état `Echec` — une sélection changeante l'efface (Repos) et la valeur résiduelle devient inatteignable. Un nouveau « Créer » ou « Réessayer » la réécrit.
- **Échap en `Echec`** : comportement normal (Bloquant → Quitter, Clôturer → Annuler) — seul l'état Occupe est inerte (garde revue S1). Pas de repaint requis en `Echec` (état statique).
- **Fermeture du panneau en `Echec` (tracé revue 2026-12-28)** : l'état `Echec` survit à la fermeture/réouverture du panneau (l'état survit au pop) — une réouverture peut présenter la ligne « Réessayer » périmée. Décision tracée plutôt que patchée : la relance reste correcte (root pinné intact, rien n'a été posé), l'intent ne borne l'effacement qu'aux gestes de sélection, et un effacement à la fermeture serait une transition que l'intent ne définit pas (finding BH14b, `low` rejeté).

## Verification

**Commands:**
- `cargo test --workspace` -- expected: tout vert (baseline 529 ; 2 tests S1 mis à jour vers `Echec`, ~8 nouveaux tests S2), 0 warning rustc
- `cargo clippy --workspace --all-targets` -- expected: 0 warning NOUVEAU vs baseline `1c64f2b` (idiome S1 : la baseline porte des warnings préexistants hors périmètre — parité par diff des ensembles)
- `git diff 1c64f2bc55e9b0fc499de3e370f6f48690b98dc5 --stat -- bmad-core bmad-engine` -- expected: VIDE (REQ-08)
- `cargo run` -- expected: revue visuelle des états d'échec (tâche 5), captures consignées (règle AGENTS.md, MCP computer-use-linux)

**Résultats (2026-12-28) :**
- `cargo test --workspace` : 547 passed / 0 failed, 0 warning rustc. Les 8 nouveaux tests S2 sont ceux listés en Implementation Notes ; l'arbre contient en plus du travail parallèle hors périmètre (`dashboard.rs`, agent_clic) qui explique le delta au-delà de mes 8.
- `cargo clippy --workspace --all-targets` : parité avec la baseline `1c64f2b` vérifiée par diff trié des catégories de warnings (warning neuf causé par mes doc-comments à continuation `+`-prefix corrigés dans la foulée).
- `git diff 1c64f2bc55e9b0fc499de3e370f6f48690b98dc5 --stat -- bmad-core bmad-engine` : VIDE (REQ-08) ; `whitelist_production_saine` verte.
- Revue visuelle : captures 01–13 consignées (détail en Implementation Notes) ; hitl Gilles en attente.

**Manual checks (if no CLI):**
- Revue visuelle hitl (Gilles) : échec typé + « Réessayer » comparé à EXPERIENCE.md « Installation à la création » ; relance réussie ; « Catalogue indisponible » après kill + relance honnête.