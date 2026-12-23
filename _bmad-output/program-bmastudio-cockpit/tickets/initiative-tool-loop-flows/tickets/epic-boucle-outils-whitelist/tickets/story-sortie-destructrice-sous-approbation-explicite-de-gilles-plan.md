---
title: "Sortie destructrice sous approbation explicite de Gilles (E08 S4)"
type: feature
ticket: '4'
created: '2026-12-22'
status: ready-for-dev
baseline_revision: 'b1223fe'
route: full
route_source: auto
risk: medium
review: thorough
review_source: pinned
lenses_ran: []
review_loop_iteration: 0
context:
  - bmad-engine/src/lib.rs
  - bmad-engine/src/outils.rs
  - bmad-core/src/outils.rs
  - bmad-ui/src/chat.rs
  - bmad-ui/src/pont.rs
  - bmad-ui/src/rail.rs
  - bmad-ui/src/main.rs
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/EXPERIENCE.md
  - _bmad-output/prototypes/bmad-studio/DESIGN.md
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/mockups/captures/approbation-attente.png
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/mockups/captures/approbation-update-state.png
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/mockups/captures/approbation-refus.png
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E08-REQ-14, E08-REQ-15, E08-REQ-16, E08-REQ-17, E08-REQ-18 · Invariants : INV-1, INV-2, INV-3 · OKR : aucun (`okrs: []`).

**Problem:** En S3, tout appel destructeur (`write_artifact` sur cible existante, tout `update_state`) est refusé typé `approbation_requise`, tracé, jamais exécuté — le seam S4. Le mécanisme d'approbation AD-13 (suspension, `RepondreApprobation`, refus-comme-résultat, attente annulable sans minuteur) n'existe côté moteur, et la surface V8 (bandeau entre fil et composer) n'existe côté UI : Gilles ne peut ni approuver ni refuser un geste destructeur depuis la fenêtre.

**Approach:** AD-13/AD-14 [ADOPTED] + addendum V8 [ADOPTED] : le point de refus S3 devient une suspension — `ApprobationRequise{id, nom, cible, resume}` émis, tour suspendu (handle + `verrou_tour` tenus, annulable à tout instant, sans minuteur), décision par `EngineCommand::RepondreApprobation{session, approbation, decision}` : approuver exécute (`write_artifact` écrasant ; `update_state` médiatisé via `tickets.py mark`, argv fixé par le moteur), refuser rend « refusé par l'utilisateur » au modèle et la boucle reprend sous les mêmes bornes. Côté UI, `chat::appliquer` consomme l'événement en un bandeau V8 unique par session (payload verbatim, wordings figés, ligne FAINT de refus nommée) ; `pont.rs` traduit le geste en commande ; V6 (`OutilAppele`/`OutilTermine` ignorés) et la pile Esc gelée restent intacts.

**Décision (Gilles 2026-12-23 — Open Question 1, option B) :** les deux specs destructrices exposent un argument `resume` OPTIONNEL (additif au schéma publié, hors `required`) ; le modèle peut expliquer son geste destructeur, le moteur relaie ce texte VERBATIM dans `ApprobationRequise.resume` ; en son absence le moteur synthétise un résumé honnête par kind (`write_artifact` : « Le fichier `{cible}` existe déjà — l'appel l'écraserait. » ; `update_state` : « {ticket} passerait à « {etat} » — la mutation passe par tickets.py, médiatisée par le moteur. »). L'UI rend `resume` tel qu'émis — jamais reformulé (INV-2).

## Boundaries & Constraints

**Always:** INV-1 — zéro token : l'approbation EST le geste explicite ; aucune commande UI ni reprise n'exécute d'outil (invariant gardé par test) · INV-2 — jamais de faux vert : payload rendu tel quel (`nom`/`cible`/`resume` verbatim), payload incomplet = ligne honnête à la place du bandeau, jamais un bouton fabriqué ; dot pulsé = handle ouverte · INV-3 — filesystem = base de données : décision tracée au ledger (`tool_result` statut `ok`/`refus_utilisateur`/`annule`), jamais en surface seule · règle d'or E06 : partiel écrit à l'interruption, K3a « Réponse interrompue à ta demande. » mot pour mot, wording K3a figé intact · pile Esc E03 gelée — aucune couche nouvelle (le bandeau est un état du panneau chat) · V6 inchangé : `OutilAppele`/`OutilTermine` restent ignorés par `chat::appliquer` · discipline additive : readers ledger intacts, `v:1` conservé, événements additifs · aucun shell jamais (argv array) · géométrie panneau gelée 720 × min(600, 84 vh), skin idioomes DESIGN.md (`panel-2-dark` + hairline `line-dark`, `button-primary` aplati, fantôme) · wordings V8 figés mot pour mot (section « Approbation destructrice » d'EXPERIENCE.md).

**Never:** toucher S5 (pilote bout en bout), les autres épopées (E09/E10), le conteneur ni les companions · aucun minuteur automatique sur l'attente (l'annulation est la seule sortie) · aucun raccourci global vers « Approuver » (pas d'Entrée par défaut, pas de hotkey) · ni bulle d'approbation dans le fil, ni modal, ni ✕ sur le bandeau, ni auto-focus sur un bouton de décision · ne jamais reformuler `nom`/`cible`/`resume` émis · ne jamais exécuter un destructeur sans décision explicite (approbation automatique « par confort » interdite — INV-1) · le modèle n'écrit jamais directement le ledger de session (AD-4 engine seul writer) — `update_state` passe uniquement par `tickets.py mark` médiatisé ; le chemin `run_script` reste lecture seule (sous-commandes mutation = `mutation_interdite`, inchangé S3) · ne pas restructurer la boucle S3 (le seam est le point de refus seul, contrat S3) · ne pas étendre la pile `Couche` ni le vocabulaire des dots.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| E08-REQ-14 | `write_artifact` cible existante | Appel validé destructeur | Suspension : `ApprobationRequise{id, tour, appel, nom, cible, resume}` émis, tour attend (handle tenu → dot pulsé), bandeau V8 entre fil et composer | Annulable sans minuteur ; pas d'exécution avant décision |
| E08-REQ-14 | `update_state` appelé | Arguments schéma-valides | Suspension + bouton primaire « Approuver la mise à jour » (branche capture dédiée) | Idem |
| E08-REQ-14 | Second `ApprobationRequise` (défensif) | Bandeau déjà pendu | Le bandeau REMPLACE son contenu — jamais s'empiler (état `Option`) | — |
| E08-REQ-14 | Wording / surface | Bandeau affiché | Titre « Sortie destructrice — l'agent attend ton accord », `nom` mono 11 accent + `cible` mono 11 muted, `resume` prose verbatim, ligne d'honnêteté FAINT figée, boutons nommés — mot pour mot V8 | Pas de pulsation du bandeau ; pas de troncature silencieuse |
| E08-REQ-15 | Clic « Approuver l'écrasement » | `decision: true` | Exécution de l'appel + `tool_result{statut:"ok"}` au ledger + boucle reprend | — |
| E08-REQ-15 | Clic « Refuser » | `decision: false` | Résultat typé « refusé par l'utilisateur » rendu au modèle (`role:"tool"`), boucle reprend sous mêmes bornes/annulation, `OutilTermine{statut:"refus_utilisateur"}`, ligne FAINT « Refus transmis au modèle — l'appel n'a pas été exécuté. » dans le fil, bandeau retiré immédiatement | Pas de retry (« Réessayer » absent) |
| E08-REQ-15 | `RepondreApprobation` id inconnu | id ≠ attente pendante | Ignoré honnêtement — aucune exécution, aucun effet fantôme | — |
| E08-REQ-16 | « ■ Arrêter » pendant l'attente | `Annuler` pose le watch du tour | Acquit avec partiel (règle d'or, K3a mot pour mot) + `tool_result{statut:"annule"}` tracé ; bandeau retiré | Aucun minuteur n'a cou (pas de timer par construction) |
| E08-REQ-17 | `update_state` approuvé | Decision true | Mutation via `uv run <tickets.py> --project-root <racine> mark <dossier> <ticket> <etat>` (script FIXÉ par le moteur, argv array) + `tool_result ok` | Sortie non nulle (etat invalide…) = `erreur` typée tracée, jamais un faux vert |
| E08-REQ-17 | Modèle tente `run_script tickets.py mark` | Sous-commande mutation | `mutation_interdite` tracé — chemin lecture S3 inchangé ; ledger sessions intact côté modèle (AD-4) | — |
| E08-REQ-18 | Lecture, glob, script whitelisté, `write_artifact` fichier neuf | Appels non destructeurs | Exécutés sans approbation — aucun `ApprobationRequise`, aucune friction ajoutée | — |
| INV-2 | Payload incomplet (`nom`/`cible`/`resume` vide) | Événement malformé au chat | Ligne honnête « approbation indisponible — le moteur a émis un appel incomplet » à la place du bandeau — jamais un bouton fabriqué | — |
| INV-3 | Décision (approuver/refuser/annuler) | Toute fin d'attente | `tool_result` au ledger porte la décision (statut citable) — registre sur disque | — |
| V8 surface | Attente / focus / clavier | Bandeau pendu | Pas d'auto-focus ; boutons atteignables au Tab (focus ring accent) ; `Entrée` n'active que le bouton focusé ; Esc/backdrop gardent le sens gelé (décision pendante, dot pulsé) ; composer gelé : saisie permise, `Entrée` ignorée, hint « Le tour attend ton accord — l'envoi reviendra à la décision du bandeau. », bouton « ■ Arrêter » | Pas de nouvelle couche `Couche` |
| V6 | `OutilAppele`/`OutilTermine` | Événements outils au chat | Toujours ignorés — aucune bulle/chip (V6 inchangé) ; phase et compteur inchangés | — |
</frozen-after-approval>

## Code Map

- `bmad-engine/src/lib.rs` -- `EngineCommand` (l.69-88, += `RepondreApprobation{session, approbation, decision}`) ; `EngineEvent::ApprobationRequise` (l.154, += champ `approbation` id — additif, l'arch exige « id émis par ApprobationRequise ») ; boucle `cmd_rx` (l.405-470, += arm décision : lookup attente + id match → `oneshot::Sender<bool>` ; sinon no-op honnête) ; `Session` (l.243-283, += `approbation: Mutex<Option<(String, oneshot::Sender<bool>)>>`) ; `tour()` dispatch (l.1071-1149 : `tool_call` écrit AVANT, `executer_appel` l.1103, `None` → `acquitter_annulation` l.1106-1109, `tool_result` l.1114-1127, `en_vol.push(tool_result)` l.1141-1143) ; `OptionsMoteur` (l.163-181, += `script_tickets_py`) ; `annulation_pose` l.1230-1237 / `acquitter_annulation` l.1281-1320 RÉUTILISÉS tels quels.
- `bmad-engine/src/outils.rs` -- SEAM S3 à remplacer : classificateur destructeur l.486-499 (`cible_existante` l.270-275) ; `executer_appel` l.463+ (validation pure → exécution) ; `StatutAppel` l.415-430 (+= `RefusUtilisateur` « refus_utilisateur » + `Annule` « annule » — vocabulaire additif, readers n'parser pas le statut) ; `SortieAppel`/`texte_pour_modele` l.438-456 ; `lancer_script` l.296-361 (`uv run` argv, `kill_on_drop`, timeout, bornes — RÉUTILISÉ pour `tickets.py mark` médiatisé) ; `ecrire_artefact` l.249-275.
- `bmad-core/src/outils.rs` -- `valider_appel` « update_state » l.457-470 : refus `ApprobationRequise` → `Ok(ArgumentsValidees::MettreAJour{dossier,ticket,etat})` (nouvelle variante l.248-260) ; `RefusOutil::ApprobationRequise` l.148-203 devient mort → retirer ; specs l.60-155 (`write_artifact`/`update_state` : += `resume` optionnel — décision B, hors `required`) ; `ArgsWriteArtifact` l.218-223 / `ArgsUpdateState` l.236-244 ; `SUBCOMMANDES_TICKETS_LECTURE` l.376 INCHANGÉ (chemin `run_script` lecture seule) ; tests l.604-636 à réaligner.
- `bmad-ui/src/chat.rs` -- `appliquer` l.292-344 : arm `ApprobationRequise` CONSOMMÉ (garde `_ => {}` additive conservée pour le reste) ; retrait du bandeau sur `TourAnnule`/`TourFini`/`TourErreur` ; `EtatChat` l.163-190 (+= `approbation: Option<...>` + `ligne_refus: Option<String>`) ; wordings figés l.24-59 (+= `W_ATTENTE_ACCORD`, titre/boutons/ligne d'honnêteté/ligne FAINT de refus V8) ; hint composer l.961 (`W_HINT_COMPOSER` → `W_ATTENTE_ACCORD` pendant l'attente) ; bouton composer l.995-1026 (phase `Attente` → « ■ Arrêter » déjà — gelé pendant l'attente) ; emplacement bandeau : `peindre_chat` l.527-549 (`fil_rect` au-dessus du composer = slot du bandeau) ; idiomes boutons l.999-1012 (primaire aplati `0x46,0x92,0xF0`, fantôme P2+LINE) ; TEST V6 l.1509-1540 à scinder (`OutilAppele`/`OutilTermine` ignorés ; `ApprobationRequise` consommé).
- `bmad-ui/src/pont.rs` -- `traduire_gestes_chat` l.54-89 (+= bras décision : `RepondreApprobation{SESSION_CLE, id reçu, decision}` + retrait bandeau + `ligne_refus` sur refus) ; `pomper_evenements` l.110-115 inchangé (consume via `chat::appliquer`).
- `bmad-ui/src/rail.rs` -- `GestesPile` l.892-917 (+= `approuver: bool`, `refuser: bool`) ; merge `GestesChat`→`GestesPile` dans `dessiner_couches` l.1364-1375 ; pile `Couche` l.124-136 + Esc main.rs l.825-834 GELÉS (aucune couche).
- `bmad-ui/src/main.rs` -- dispatch l.958-964 : `pont::traduire_gestes_chat` déjà branché — rien d'autre à changer (la décision passe par le pont).
- `bmad-engine/tests/integration.rs` -- harnais stub `TcpListener` + `frames_sse` + surcharges `OptionsMoteur` (idiom S3) ; scripts factices sous racine temp.
- Contrats : arch-epic AD-13/AD-14 [ADOPTED] ; EXPERIENCE.md V8 [ADOPTED] (wordings figés + 3 captures) ; DESIGN.md (button-primary, « pas d'action destructive au clic nu », red = destructif only).

## Tasks & Acceptance

**Execution:**
- [ ] `bmad-core/src/outils.rs` -- `ArgumentsValidees::MettreAJour` ; `update_state` validé (plus de refus en core) ; retrait `RefusOutil::ApprobationRequise` ; `resume: Option<String>` sur `ArgsWriteArtifact`/`ArgsUpdateState` + spec (décision B) ; `ArgumentsValidees` porte le `resume` vu ; tests réalignés (604-636).
- [ ] `bmad-engine/src/outils.rs` -- le seam l.486-499 devient suspension : classifier destructeur post-validation → émettre `ApprobationRequise` (id `appr_<tour>_<appel>`, cible, resume) → enregistrer l'attente sur la session → `select!` biased décision vs `annulation_pose` ; `decision false` → `SortieAppel{RefusUtilisateur, texte « refusé par l'utilisateur — l'appel n'a pas été exécuté »}` ; `true` → exécution (`ecrire_artefact` existante / `lancer_script` tickets.py mark argv fixé) ; annulation → `tool_result{statut:"annule"}` puis `None` ; `StatutAppel` += 2 variants ; `OptionsMoteur.script_tickets_py`.
- [ ] `bmad-engine/src/lib.rs` -- `RepondreApprobation` (variante + arm id-match + no-op honnête sinon) ; `ApprobationRequise` += champ id ; `Session.approbation` ; passer le contexte d'approbation à `executer_appel` ; `OptionsMoteur.script_tickets_py` propagé.
- [ ] `bmad-engine/tests/integration.rs` -- matrice S4 : suspension write_artifact (événement + payload verbatim) ; approuver → exécution + `tool_result ok` relu ; refuser → `role:"tool"` typé au re-POST + `refus_utilisateur` + boucle reprend ; annuler en attente → partiel K3a + `tool_result annule` ; update_state approuvé → argv `tickets.py mark` capturé par script factice ; id inconnu ignoré ; non destructeurs sans approbation (matrice S3 conservée, `write_artifact_neuf_execite_existante_refuse` scindé neuf=ok / existant=suspension) ; `v:1`.
- [ ] `bmad-ui/src/chat.rs` -- état `approbation` + `ligne_refus` ; `appliquer` consomme (remplacement, jamais empilement ; retrait aux fins d'attente) ; ligne honnête INV-2 ; wordings V8 constants ; hint + gel composer ; peinture du bandeau (slot fil/composer, skin V8, boutons nommés, pas d'auto-focus) + ligne FAINT de refus dans le fil ; `GestesChat` += approuver/refuser ; tests : consommation, remplacement, INV-2, fin d'attente, hint/bouton en attente, V6 scindé, aucune bulle ajoutée par le bandeau.
- [ ] `bmad-ui/src/rail.rs` -- `GestesPile` += `approuver`/`refuser` + merge dans `dessiner_couches` (pile Esc intacte).
- [ ] `bmad-ui/src/pont.rs` -- bras décision : commande avec l'id reçu, retrait du bandeau, `ligne_refus` au refus ; tests port injecté (commande exacte, id, zéro commande si pas de bandeau, chat fermé).

**Acceptance Criteria:**
- E08-REQ-14: WHEN `write_artifact` vise une cible existante, THEN le moteur shall suspendre le tour et attendre la décision explicite de Gilles.
- E08-REQ-14: WHEN `update_state` est appelé, THEN le moteur shall suspendre le tour et attendre la décision explicite de Gilles.
- E08-REQ-14: WHEN `ApprobationRequise` arrive, THEN le chat shall afficher un bandeau entre le fil et le composer — ni bulle, ni modal, aucune couche nouvelle.
- E08-REQ-14: WHEN le bandeau s'affiche, THEN l'UI shall rendre `nom`, `cible` et `resume` tels qu'émis — jamais reformulés.
- E08-REQ-14: WHEN une seconde approbation pendante arriverait, THEN le bandeau shall remplacer son contenu — jamais s'empiler.
- E08-REQ-14: l'UI shall rendre les wordings figés de la section V8 — titre, boutons nommés, ligne d'honnêteté.
- E08-REQ-14: l'UI shall exposer aucun raccourci global vers « Approuver » — la décision reste un geste délibéré.
- E08-REQ-15: WHEN Gilles refuse, THEN le moteur shall rendre au modèle un résultat typé « refusé par l'utilisateur ».
- E08-REQ-15: WHEN le refus est rendu, THEN le moteur shall reprendre le tour sous les mêmes bornes et l'annulation.
- E08-REQ-15: WHEN le refus est émis, THEN le fil shall afficher la ligne FAINT nommée de la section V8 — jamais rouge.
- E08-REQ-16: WHEN l'attente d'approbation est annulée, THEN le moteur shall acquitter le tour avec son partiel — la règle d'or tient.
- E08-REQ-16: le moteur shall poser aucun minuteur automatique sur l'attente d'approbation — l'annulation est la seule sortie.
- E08-REQ-17: le moteur shall médiatiser `update_state` via `tickets.py mark` plus approbation explicite — interprétation AD-13 ratifiée.
- E08-REQ-17: le modèle shall jamais écrire directement le ledger de session — écriture engine seule (AD-4).
- E08-REQ-18: le moteur shall exécuter sans approbation lectures, scripts whitelistés et `write_artifact` sur fichier neuf.
- INV-2: IF un payload d'approbation est incomplet, THEN l'UI shall afficher une ligne honnête à la place du bandeau — jamais un bouton fabriqué.
- INV-3: le moteur shall tracer la décision d'approbation au ledger (`tool_result`) — registre sur disque, jamais en surface seule.

## Implementation Notes

## Plan Change Log

## Review Triage Log

## Design Notes

- **Suspension sans restructuration** : le seam S3 (`executer_appel` l.486-499) devient le point de suspension — validation pure inchangée, puis classificateur destructeur (cible existante / `update_state`) → émission + attente. La boucle de dispatch, les écritures `tool_call`/`tool_result`, `OutilAppele`/`OutilTermine` et l'acquit `None` restent exactement en place : `None` = annulation (chemin script déjà testé S1), la suspension réutilise le même idiome (`select!` biased sur `annulation_pose`).
- **Attente** : `Session.approbation: Mutex<Option<(String, oneshot::Sender<bool>)>>` — un seul slot (borne AD-10 : la boucle suspend un appel à la fois). L'arm `RepondreApprobation` compare l'id et envoie la décision ; id inconnu / attente déjà consumée = no-op honnête (jamais d'exécution fantôme). Shutdown pose `arret_app` + annulation → la branche annulation gagne (biased) → acquit partiel, jamais de hang.
- **Vocabulaire ledger additif** : `StatutAppel::RefusUtilisateur` (« refusé par l'utilisateur » au modèle) et `StatutAppel::Annule` (`tool_result{statut:"annule"}` quand l'appel suspendu est annulé — V8 : « son annulation est tracée au ledger comme les kinds outils »). Readers inchangés (kinds/statuts non parsés).
- **`update_state` médiatisé** : argv `["--project-root", racine, "mark", dossier, ticket, etat]` sur le script FIXÉ (`_bmad/method/scripts/tickets.py`, surcharge `OptionsMoteur.script_tickets_py` pour les tests temp) via `lancer_script` (uv run, kill_on_drop, timeout, bornes réutilisés). Le modèle ne choisit jamais le script ni le chemin ; `run_script` reste lecture seule. Sortie non nulle = `erreur` typée (INV-2).
- **`resume` (décision B)** : présent dans les arguments → relaé verbatim au payload ; absent → synthèse honnête par kind (ci-dessus, Intent) ; la struct typée porte `resume: Option<String>` (`deny_unknown_fields` conserve le refus des champs inconnus). Le repli garantit qu'un événement complet est toujours émis ; la branche INV-2 (ligne honnête) reste gardée côté UI pour un payload malformé.
- **Surface V8** : état `Option` du bandeau = unicité par construction ; remplacement jamais empilement ; payload verbatim ; INV-2 testée au niveau `appliquer` (événement malformé → ligne honnête, pas de boutons). Hint composer et bouton « ■ Arrêter » pendant l'attente = gel E06 tel quel (phase `Attente`) + hint V8 ajouté. Ligne FAINT de refus : champ `ligne_refus` rendu dans le fil (peindre_fin_fil), surface seule — le registre est le ledger.
- **Revue visuelle (AGENTS.md, obligatoire)** : app lancée contre un stub serveur SSE local (même forme que le harnais `integration.rs` : POST `/v1/chat/completions` renvoyant des frames `tool_calls`), réglages pointés via `~/.config/bma-studio/config.toml` (url + modele non vides). Scénarios capturés : attente `write_artifact` écrasant, branche `update_state`, refus (ligne FAINT + K1), annulation (K3a) — wordings comparés mot pour mot à V8, écarts consignés comme findings datés. Si l'injection pointeur est indisponible (constrainte S2), opérer au clavier (Tab/Enter/Esc) et le consigner.

## Verification

**Commands:**
- `cargo test --workspace` -- expected: baseline 255 verts + tests S4 neufs ; matrice E06/E08 S1–S3 intacte ; zéro warning.
- `cargo test -p bmad-engine` -- expected: matrice S4 (suspension, décision, annulation, tickets.py mark médiatisé) verte ; refus S3 non destructeurs conservés.
- `cargo test -p bmad-ui` -- expected: surface V8 (bandeau, wordings, INV-2, gel composer) + pont décision verts ; V6 scindé propre.
- `cargo build --workspace` -- expected: compilation propre.
- Relecture ledger brute (`cat` + jq sur un ledger de test) : couples `tool_call`/`tool_result` corrélés, décision citable, contenu d'artefact absent, `v:1`.

**Manual checks (revue visuelle AGENTS.md — obligatoire) :**
- App lancée contre le stub ; captures des états attente / approbation / refus (+ annulation) dans le scratchpad puis référencées au plan ; wordings comparés mot pour mot à la section V8 ; pile Esc et composer gelés vérifiés ; tout écart consigné comme finding daté et localisé.