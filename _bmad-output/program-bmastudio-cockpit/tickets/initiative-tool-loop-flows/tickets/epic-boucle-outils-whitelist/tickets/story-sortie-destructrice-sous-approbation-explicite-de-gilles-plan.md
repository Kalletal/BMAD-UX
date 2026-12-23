---
title: "Sortie destructrice sous approbation explicite de Gilles (E08 S4)"
type: feature
ticket: '4'
created: '2026-12-22'
status: built
baseline_revision: 'b1223fe'
route: full
route_source: auto
risk: medium
review: thorough
review_source: pinned
lenses_ran:
  - blind-hunter
  - edge-case-hunter
  - verification-gap
  - intent-alignment
review_loop_iteration: 1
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
- `bmad-ui/src/chat.rs` -- `appliquer` l.292-344 : arm `ApprobationRequise` CONSOMMÉ (garde `_ => {}` additive conservée pour le reste) ; retrait du bandeau sur `TourAnnule`/`TourFini`/`TourErreur` ; `EtatChat` l.163-190 (+= `approbation: Option<...>` + `ligne_refus: Option<String>`) ; wordings figés l.24-59 (+= `W_ATTENTE_ACCORD`, titre/boutons/ligne d'honnêteté/ligne FAINT de refus V8) ; hint composer l.961 (`W_HINT_COMPOSER` → `W_ATTENTE_ACCORD` pendant l'attente) ; bouton composer l.995-1026 (phase `Attente` → « ■ Arrêter » déjà — gelé pendant l'attente) ; emplacement bandeau : `peindre_chat` l.527-549 (`fil_rect` au-dessus du composer = slot du bandeau) ; idiomes boutons l.999-1012 (primaire aplati `0x46,0x92,0xF0`, fantôme P2+LINE) ; TEST V6 l.1509-1540 à scinder (`OutilAppele`/`OutilTermine` ignorés ; `ApprobationRequise` consommé). **Clavier bandeau (V8 gelé)** : anneau de focus 2 px accent sur le bouton de décision FOCUSÉ (idiome `FOCUS_RING_W`) + état pressé scale .98 (`PRESSED_SCALE`) sur les deux boutons ; le gate `Entrée` du composer l.1153-1159 (E06) DOIT céder quand le focus clavier est sur un bouton bandeau (le bouton focusé gagne — « Entrée n'active que le bouton focusé »).
- `bmad-ui/src/pont.rs` -- `traduire_gestes_chat` l.54-89 (+= bras décision : `RepondreApprobation{SESSION_CLE, id reçu, decision}` + retrait bandeau + `ligne_refus` sur refus) ; `pomper_evenements` l.110-115 inchangé (consume via `chat::appliquer`).
- `bmad-ui/src/rail.rs` -- `GestesPile` l.892-917 (+= `approuver: bool`, `refuser: bool`) ; merge `GestesChat`→`GestesPile` dans `dessiner_couches` l.1364-1375 ; pile `Couche` l.124-136 + Esc main.rs l.825-834 GELÉS (aucune couche). **Clavier bandeau (V8 gelé)** : `Stop` l.141-144 (+= DEUX variantes boutons de décision — l'énum `Stop` n'est PAS la pile `Couche` ni le vocabulaire des dots, tous deux gelés) ; `NavState` (flag attente pendante + setter depuis le shell) ; `ordre_stops`/`avancer_focus` l.257-266 (+= les deux stops QUAND attente pendante ET panneau chat ouvert, APRÈS les stops rail, `ChampPalette` en dernier) ; test cycle l.1621-1658 à réaligner ; anneau = idioome `FOCUS_RING_W` l.23 (2 px accent, `StrokeKind::Middle`).
- `bmad-ui/src/main.rs` -- dispatch l.958-964 : `pont::traduire_gestes_chat` déjà branché (la décision passe par le pont). **Clavier bandeau (V8 gelé)** : dispatch `Entrée` l.812-817 (n'agit aujourd'hui que sur `Stop::Rail` — un focus stop-bandeau doit router vers le MÊME geste que le clic : `approuver`/`refuser` des `GestesChat`) ; branchement par frame nav↔approbation (le `NavState` doit savoir si une attente pendante + panneau chat ouvert) ; idiomes pressé à RÉUTILISER : `PRESSED_SCALE`/`pressed_scale`/`press_anim_scale` l.1464-1504 (scale .98 figé, EXPERIENCE « États cliquables »).
- `bmad-engine/tests/integration.rs` -- harnais stub `TcpListener` + `frames_sse` + surcharges `OptionsMoteur` (idiom S3) ; scripts factices sous racine temp.
- Contrats : arch-epic AD-13/AD-14 [ADOPTED] ; EXPERIENCE.md V8 [ADOPTED] (wordings figés + 3 captures) ; DESIGN.md (button-primary, « pas d'action destructive au clic nu », red = destructif only).

## Tasks & Acceptance

**Execution:**
- [x] `bmad-core/src/outils.rs` -- `ArgumentsValidees::MettreAJour` ; `update_state` validé (plus de refus en core) ; retrait `RefusOutil::ApprobationRequise` ; `resume: Option<String>` sur `ArgsWriteArtifact`/`ArgsUpdateState` + spec (décision B) ; `ArgumentsValidees` porte le `resume` vu ; tests réalignés (604-636).
- [x] `bmad-engine/src/outils.rs` -- le seam l.486-499 devient suspension : classifier destructeur post-validation → émettre `ApprobationRequise` (id `appr_<tour>_<appel>`, cible, resume) → enregistrer l'attente sur la session → `select!` biased décision vs `annulation_pose` ; `decision false` → `SortieAppel{RefusUtilisateur, texte « refusé par l'utilisateur — l'appel n'a pas été exécuté »}` ; `true` → exécution (`ecrire_artefact` existante / `lancer_script` tickets.py mark argv fixé) ; annulation → `tool_result{statut:"annule"}` puis `None` ; `StatutAppel` += 2 variants ; `OptionsMoteur.script_tickets_py`.
- [x] `bmad-engine/src/lib.rs` -- `RepondreApprobation` (variante + arm id-match + no-op honnête sinon) ; `ApprobationRequise` += champ id ; `Session.approbation` ; passer le contexte d'approbation à `executer_appel` ; `OptionsMoteur.script_tickets_py` propagé.
- [x] `bmad-engine/tests/integration.rs` -- matrice S4 : suspension write_artifact (événement + payload verbatim) ; approuver → exécution + `tool_result ok` relu ; refuser → `role:"tool"` typé au re-POST + `refus_utilisateur` + boucle reprend ; annuler en attente → partiel K3a + `tool_result annule` ; update_state approuvé → argv `tickets.py mark` capturé par script factice ; id inconnu ignoré ; non destructeurs sans approbation (matrice S3 conservée, `write_artifact_neuf_execite_existante_refuse` scindé neuf=ok / existant=suspension) ; `v:1`.
- [x] `bmad-ui/src/chat.rs` -- état `approbation` + `ligne_refus` ; `appliquer` consomme (remplacement, jamais empilement ; retrait aux fins d'attente) ; ligne honnête INV-2 ; wordings V8 constants ; hint + gel composer ; peinture du bandeau (slot fil/composer, skin V8, boutons nommés, pas d'auto-focus) + ligne FAINT de refus dans le fil ; `GestesChat` += approuver/refuser ; tests : consommation, remplacement, INV-2, fin d'attente, hint/bouton en attente, V6 scindé, aucune bulle ajoutée par le bandeau.
- [x] `bmad-ui/src/rail.rs` -- `GestesPile` += `approuver`/`refuser` + merge dans `dessiner_couches` (pile Esc intacte).
- [x] `bmad-ui/src/pont.rs` -- bras décision : commande avec l'id reçu, retrait du bandeau, `ligne_refus` au refus ; tests port injecté (commande exacte, id, zéro commande si pas de bandeau, chat fermé).
- [x] `bmad-ui/src/rail.rs` + `bmad-ui/src/main.rs` + `bmad-ui/src/chat.rs` -- **Clavier du bandeau (ligne GELÉE V8 — matrice « V8 surface », finding IA-1)** : `Stop` += deux variantes (boutons de décision) ; le cycle clavier les inclut QUAND attente pendante ET panneau chat ouvert, après les stops rail (`ChampPalette` en dernier) ; anneau de focus 2 px accent (idiome `FOCUS_RING_W`) sur le bouton focusé ; `Entrée` n'active QUE le bouton focusé (même geste que le clic → mêmes `GestesChat` → pont), le gate composer E06 cède à ce focus ; pressé scale .98 (idiome `PRESSED_SCALE`) sur les deux boutons ; PAS d'auto-focus (inchangé) ; les stops disparaissent à toute fin d'attente (décision, `TourFini`/`TourAnnule`/`TourErreur`) ; pile Esc, backdrop, vocabulaire des dots GELÉS intacts. Tests : cycle nav réaligné + stops présents seulement en attente+ouvert, absents aux fins d'attente.
- [x] `bmad-engine/tests/integration.rs` -- **Test repli `resume` vide/whitespace (VG-1)** : le modèle envoie `"resume": ""` (et `"   "`) sur un appel destructeur → `ApprobationRequise.resume` émis = la synthèse honnête par kind (pince le trim filter : le repli doit partir d'un `resume` vide, pas seulement absent).
- [x] `bmad-engine/src/outils.rs` -- **Garde argv `update_state` (EC-3)** : rejeter `dossier`/`ticket`/`etat` vides ou commençant par `-` AVANT `lancer_script` (`erreur` typée tracée — jamais l'aide argparse `tickets.py mark -h` en sortie 0 = faux vert) ; test d'intégration dédié.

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

- **Revue thorough itération 2 + passe de patch (2026-12-23, step-04)** : 4 lentilles relancées comme sessions Bionic neuves (`6f0a677b`/`d414f511`/`5fe7f010`/`d2dd111a`) — 0 intent_gap, 0 bad_plan (pas de loopback #2, `review_loop_iteration` reste 1) ; 11 lignes `carried` (verdicts itération 1 maintenus), 7 survivants `patch` appliqués par l'implémenteur step-03 (session `95337e7d`, re-engagée) et re-vérifiés à la main : confinement `dossier` hors racine absolu/`..` (EC-r2-2, medium), tests routage clics bandeau + table de vérité `decision_entree` (VG-r2-1/2, medium), `octets` idiome refus (BL-r2-3), arithmétique README réconciliée sur 273 (BL-r2-4), doublon de preuve `redet-2-01-hires.png` supprimé (BL-r2-5), docstring `non_destructeurs` corrigé (VG-r2-3). Rien différé (`deferred-work.md` non touché). Vérification finale orchestratrice : `cargo test --workspace` **274/274 verts** (273 + `table_de_verite_decision_entree`), engine 90/90, ui 111/111, `cargo build --workspace` (après touch des fichiers changés) **0 warning / 0 erreur**. La passe de patch n'introduit AUCUNE surface de rendu nouvelle (extraction `decision_entree` = préservation de comportement pincée par sa table de vérité ; garde côté engine) — la revue visuelle AGENTS.md reste BLOQUÉE environnement comme consigné ci-dessus, sans changement de périmètre.

- **Première dérivation S4 (2026-12-23) — implémentée puis REVERTÉE (bad_plan, voir Plan Change Log)** :
  l'implémentation était complète et vérifiée (`cargo test --workspace` 270 verts — baseline 255 + 15 S4,
  0 warning ; matrice moteur S4 + chat V8 + pont décision), mais la revue thorough (4 lentilles Bionic
  indépendantes) a établi que la ligne GELÉE de la matrice « V8 surface » — « boutons atteignables au Tab
  (focus ring accent) ; `Entrée` n'active que le bouton focusé » — n'était portée par AUCUNE tâche du plan
  (finding IA-1, medium, bad_plan) : les boutons de décision étaient peints en rectangles cliquables
  souris seule (`ui.interact` + `Sense::click`), hors du cycle clavier de l'app (`NavState::ordre_stops`
  = `Stop::Rail` + `Stop::ChampPalette` uniquement), sans anneau de focus ni activation par `Entrée`.
  Code reverté vers HEAD (`0a855fc`) ; re-dérivation depuis le plan amendé (Tasks += clavier du bandeau,
  test repli `resume` vide, garde argv `update_state`).
- **Deux micro-findings routés patch, embarqués dans la loopback** (les entrées patch sont moot dès
  qu'il y a bad_plan — la re-dérivation les porte en tâches) : VG-1 (repli `resume` vide/whitespace non
  pincé par aucun test) et EC-3 (valeurs `-`-préfixées de `dossier`/`ticket`/`etat` → aide argparse
  `tickets.py` en sortie 0 = faux vert possible).
- **Re-vérification orchestratrice round 2 (2026-12-23, step-03)** : `cargo test --workspace` relancé moi-même — **273 passed / 0 failed** (core 68, engine 90 dont integration 60, ui 110, watch 5) ; `cargo build --workspace` après `touch` des 8 fichiers changés — **0 warning, 0 erreur** ; `cargo test -p bmad-engine` (90/90) et `-p bmad-ui` (110/110) confirmés. Audit matrice : chaque ligne gelée portée par un test exécuté — dont la ligne clavier V8 (`stops_bandeau_approbation_cycle_et_fin_attente` + routage main.rs:837-838 gardé `!focus_compositeur` + gate composer `focus_bandeau` cédant + hint verbatim pincé chat.rs:1944), VG-1 (`approbation_resume_vide_ou_blanc_repli_synthese_honnete`) et EC-3 (`update_state_approuve_garde_argv_pas_de_faux_vert`). Diff r2 régénéré et comparé : identique (`git diff b1223fe` ≡ `{diff_file}`).
- **Revue visuelle (AGENTS.md) — BLOQUÉE environnement (finding daté 2026-12-23, REMPLACÉ le jour
  même par la 3e passe live — voir l'entrée ci-dessous)** :
  première dérivation — app lancée avec succès contre stub SSE local + réglages isolés
  (`XDG_CONFIG_HOME`), mais injection d'entrée indisponible dans CETTE session : `click` du MCP
  computer-use-linux échoue sur toute cible (`Invalid URL`), touches portal muettes (8 tentatives,
  captures identiques), ni uinput/xdotool/ydotool en secours — consigné explicitement conformément à
  AGENTS.md ; preuves dans `_bmad-output/evidence-e08-s4-approbation/README.md`. NOTE : le `doctor()`
  MCP de la session orchestratrice annonce `can_send_development_input: true` (portail RemoteDesktop
  pointer+clavier) — l'injection doit être RETESTÉE réellement pendant la passe visuelle de la
  re-dérivation ; si elle reste bloquée, le consigner à nouveau explicitement.
- **Revue visuelle (AGENTS.md) — ACHEVÉE live, 3e passe (2026-12-23, bac à sable Xvfb :2 + XTEST)** :
  routes portail/MCP mortes (F1/F2/F3 consignés), l'entrée est injectée sur un écran virtuel Xvfb (:2)
  avec XTEST (clics + touches réels, captures XGetImage, focus posé à la main sans WM). Vérifié live :
  bandeau `write_artifact` verbatim (wordings V8) + approbation souris (fichier « NOUVEAU VISUEL »,
  ledger `ok`) ; refus par la ligne clavier V8 (anneau accent Tab sur les deux boutons de décision,
  `Entrée` sur bouton focusé → FAINT « Refus transmis au modèle — l'appel n'a pas été exécuté. », ledger
  `refus_utilisateur`, fichier intact, re-POST `role:"tool"`) ; branche `update_state` (« Approuver la
  mise à jour », cible « epic-x #3 → done », résumé synthétisé honnête) ; « ■ Arrêter » en attente
  (bandeau retiré, ledger `annule` + `turn_abort`). Findings datés consignés dans
  `_bmad-output/evidence-e08-s4-approbation/README.md` (section « 3e passe ») : **F7** (live, périmètre
  S4 — le composeur garde le focus egui après envoi, le premier `Entrée` sur bouton focusé est avalé,
  le second déclenche la décision ; impact sûreté nul, INV-1 tient, mais la ligne gelée « `Entrée`
  n'active que le bouton focusé » ne tient qu'après un `Entrée` inerte) + observations (K3a non portée
  sur partiel vide, cohérent E06) ; F1–F6 (env/tooling/hors périmètre S4) consignés. La revue visuelle
  AGENTS.md n'est plus bloquée : elle est tenue, preuves en captures `f2-*`/`f3-*`/`v5-28`/`v5-29`.
- **Correctif F7 + re-vérification visuelle (2026-12-23, après la revue live 3e passe)** : finding F7
  (le composeur garde le focus egui après envoi ; le PREMIER `Entrée` sur un bouton de décision
  focusé est avalé — captures f2-06→f2-07) **CORRIGÉ** sur décision Gilles (« correctif définitif,
  racine, pas pansement »). Forme retenue = réconciliation bidirectionnelle des deux systèmes de
  focus : Tab = geste de l'anneau → `tab_cycle_anneau` (main.rs) relâche le focus egui du composeur
  (`surrender_focus`) pour que le signal `has_focus("chat_composer")` redevienne honnête — le garde
  `focus_compositeur` d'INV-1 reste INTACT et le PREMIER `Entrée` route ; miroir : composeur focusé
  ⟹ `NavState::relacher_focus_decision()` chaque frame, donc « pas d'auto-approbation pendant la
  saisie » devient structurel. Candidat B (router `Entrée` malgré le garde) rejeté : il inverserait
  le garde « saisie gagne » et reste invivable seul (voir README evidence, section F7). Tests :
  table de vérité `decision_entree` étendue + `reconciliation_anneau_composeur_avant_routage`,
  `composeur_engage_relache_le_focus_decision` (rail.rs), harnais egui headless
  `tests_f7_premier_entree` (premier appui + miroir INV-1 sur le focus egui réel) —
  `cargo test --workspace` **278/278** (baseline 274 + 4), **0 warning** ; pinning vérifié (retirer
  `surrender_focus` fait échouer les tests F7). Re-vérification visuelle sur la route prouvée de la
  3e passe (Xvfb :2 + XTEST) : envoi → bandeau verbatim → Tab ×9 → anneau sur « Refuser » → UN SEUL
  `Entrée` → ledger `refus_utilisateur` + FAINT nommé + cible intacte ; captures `f7fix-01..04` dans
  `_bmad-output/evidence-e08-s4-approbation/`. Revue indépendante (session Bionic `b16e5802`, modèle
  défaut) : **ADOPTABLE**, 2 points documentaires appliqués (frame transitoire au bloc de câblage ;
  Tab composeur focusé n'insère plus `\t` — effet de bord assumé). Constat hors périmètre consigné :
  le panneau Sessions se rouvre seul en fin de tour (f7fix-04). Statut du plan inchangé (`built`) ;
  le store dérive du plan → S4 reste en état `review`, adoption = Gilles.

## Plan Change Log

### 2026-12-23 — loopback #1 `bad_plan` (revue thorough, itération 1)

**Finding déclencheur (IA-1, medium, vérifié)** : la ligne GELÉE de la matrice I/O « V8 surface —
Attente / focus / clavier » exige « Pas d'auto-focus ; boutons atteignables au Tab (focus ring
accent) ; `Entrée` n'active que le bouton focusé ». La première dérivation a livré des boutons de
décision souris-seule : le cycle clavier de l'app (`NavState::ordre_stops`, rail.rs) ne contient que
`Stop::Rail`/`Stop::ChampPalette` ; aucun anneau de focus (l'idiome `FOCUS_RING_W` 2 px accent ne
s'applique qu'aux `Stop`) ; `Entrée` ne peut pas activer (main.rs n'agit que sur `Stop::Rail`, et le
gate composer E06 avale `Entrée` en phase `Attente`). Racine : le plan a dérivé ses tâches sans
porter cette ligne gelée — le Code Map disait même de main.rs « rien d'autre à changer ». Le correctif
exige des décisions au niveau plan (design des `Stop`, ordre du cycle, coordination avec le gate
composer, réutilisation des idiomes `FOCUS_RING_W`/`PRESSED_SCALE`) → `bad_plan`, pas `patch`
(surface publique `Stop` étendue, fix multi-fichiers non trivial).

**Amendé (sections non gelées)** : (1) Code Map — entrées `rail.rs` (`Stop`/`NavState::ordre_stops`/
avancer_focus + test cycle l.1621-1658 + `FOCUS_RING_W` l.23), `main.rs` (dispatch `Entrée` l.812-817,
branchement nav↔approbation, idiomes `PRESSED_SCALE`/`pressed_scale` l.1464-1504), `chat.rs` (anneau
focus + pressé ; gate composer l.1153-1159 cède au focus bandeau). (2) Tasks — trois tâches
ajoutées : clavier du bandeau (ligne gelée V8), test repli `resume` vide/whitespace (VG-1), garde
argv `update_state` contre valeurs vides/`-`-préfixées (EC-3). (3) Design Notes — nouveau bullet
« Clavier du bandeau (V8) » ; phrase « Scénarios capturés » de la note visuelle reformulée en
« Scénarios à capturer » (prescription, non relevé — évite la lecture contradictoire du finding BL-1).
(4) Implementation Notes — réécrit en relevé de loopback.

**Known-bad state évité** : boutons de décision souris-seule sur la surface du geste destructeur
(ligne gelée ADOPTED) ; repli `resume` non pincé (régression → bandeau perdu silencieusement pour un
modèle envoyant `resume:""` → Gilles prive de sa surface de décision) ; faux vert possible via
`tickets.py mark -h` (aide argparse, sortie 0) si `dossier`/`ticket`/`etat` portent un `-`.

**KEEP (préservation positive — première dérivation vérifiée, 270 tests verts, ne pas régresser)** :
- Moteur : seam `suspendre_si_destructeur` + `ContexteApprobation` ; id `appr_<tour>_<appel>` ; slot
  unique `Session.approbation` effacé sous garde d'id ; `select!` biased décision vs `annulation_pose`,
  AUCUN minuteur ; `StatutAppel` += `RefusUtilisateur`/`Annule` ; texte refus « refusé par l'utilisateur
  — l'appel n'a pas été exécuté » ; annulation tracée `tool_result{annule}` PAR la suspension puis
  `None` → l'appelant acquitte (K3a) ; argv fixé `--project-root <racine> mark <dossier> <ticket> <etat>`
  via `lancer_script` (sortie non nulle = `erreur` typée `exit_<code>`, jamais faux vert) ;
  `OptionsMoteur.script_tickets_py` ; `EngineCommand::RepondreApprobation` id-match + no-op honnête ;
  champ `approbation` (id) sur `EngineEvent::ApprobationRequise`.
- Core : `RefusOutil::ApprobationRequise` RETIRÉ ; `update_state` valide en `ArgumentsValidees::MettreAJour`;
  `resume: Option<String>` sur les deux specs destructrices (hors `required`, décision B) ; validation
  schéma-d'abord conservée ; `deny_unknown_fields` conservé.
- UI : bandeau entre fil et composer (slot `fil_rect`, jamais scrollé) ; slot `Option` unique
  (remplacement, jamais empilement) ; payload verbatim + drapeau `complet` (INV-2 : ligne honnête
  `W_APPROBATION_INDISPONIBLE`, jamais de bouton fabriqué) ; les NEUF wordings V8 verbatim (vérifiés
  mot pour mot contre EXPERIENCE.md § « Approbation destructrice » pendant cette revue) ; hint
  `W_ATTENTE_ACCORD` pendant l'attente ; ligne FAINT `W_REFUS_TRANSMIS` dans le fil (effacée au
  prochain envoi) ; pont : commande avec l'id ÉMIS + retrait immédiat + `ligne_refus` au refus ;
  `GestesChat`/`GestesPile` += `approuver`/`refuser` ; V6 scindé (`OutilAppele`/`OutilTermine` toujours
  ignorés) ; matrice refus S3 6→5 appels ; test `write_artifact` scindé neuf/existant.
- Tests : matrice S4 moteur complète (suspension + payload verbatim/repli, approbation → exécution +
  `tool_result ok`, refus → `role:"tool"` typé + boucle reprend, annulation → K3a + `annule`, argv capturé
  par script factice, sortie non nulle ≠ faux vert, id inconnu ignoré, non-destructeurs sans friction) +
  tests chat/pont ; assertions ledger brut (couples corrélés, statuts citables, contenu absent).
- Approche revue visuelle AGENTS.md : stub SSE + config isolée ; dire explicitement si l'injection est
  bloquée (ne jamais omettre en silence).

## Review Triage Log

Revue thorough — 4 lentilles Bionic indépendantes (blind-hunter `3cdd379c`, edge-case-hunter `9f8d6a3a`,
verification-gap `cf482e6b`, intent-alignment `cc6c68cd`), diff `.tmp-review/bmad-e08-s4-impl-change.diff`
(baseline `b1223fe`). Verdicts rendus par l'orchestrateur après vérification au code (2026-12-23).

| # | Lentille | Finding (résumé) | Verdict | Evidence / routage |
|---|----------|------------------|---------|--------------------|
| BL-1 | blind | Design Notes « Scénarios capturés » vs preuve « BLOQUÉE » — contradiction supposée | `false` | Design Notes = prescription au moment du plan (ce QUI doit être capturé) ; Implementation Notes/evidence = relevé du réel. Deux registres, pas de contradiction. Libellé clarifié (« Scénarios à capturer ») dans cette loopback. |
| BL-2 | blind | État du plan non réconcilié (cases `[ ]`, statut, logs vides) | `false` | Bookkeeping du workflow ; aucun défaut de code nommé (règle : finding plan sans défaut code = rejeté). Statut/log pilotés par le build (in-review → ready-for-dev ici). |
| BL-3 | blind | `Some(0) \| None => Ok` dans l'arm MettreAJour = faux vert possible (code de sortie manquant) | `low` → rejeté | Idioome ÉTABLI du arm `run_script` préexistant (S3, adopté) — même traitement ; l'annulation (voie courante de kill) passe par `select!` biased → `Err(Annule)` typé ; tuer tickets.py par signal = exotique ; corriger casserait l'idiome uniforme ou créerait une asymétrie entre arms. |
| BL-4 | blind | Échec `tickets.py mark` : stderr perdu du `texte_modele` (code seul) | `low` → rejeté | Contrat uniforme run_script : stderr reliné en SUCCÈS, `erreur` typée + cause citable en échec — ce que la matrice exige et ce qui est livré ; le modèle reçoit l'échec typé ; changer = contrat d'erreur engine-wide ou asymétrie. |
| BL-5 | blind | Slot enregistré avant la garde `relache` → attente indécidable + slot périmé | `false` | Vérifié : `relacher_ancien` (lib.rs:591-595) pose TOUJOURS l'annulation juste après `relache` ; shutdown idem (`arret_app` + annulation) ; `select!` biased → branche Annule → `tool_result{annule}` tracé + slot effacé sous garde d'id. Pas de hang, pas de slot périmé. |
| BL-6 | blind | `rx_decision => d.ok()` confond canal fermé (bug) et annulation utilisateur | `false` | L'émetteur ne peut être dropé sans envoi : l'arm commande fait take+send sous le MÊME lock ; le slot n'est écrasé que par une nouvelle suspension — impossible pendant l'attente (boucle séquentielle, AD-10) ; shutdown → annulation gagne (biased). |
| BL-7 | blind | Course décision-vs-annulation : UI retire le bandeau + émet, ledger peut tracer `annule` | `false` | La course se résout honnêtement : biased select donne l'annulation la priorité (design documenté), le tour finit en partiel K3a (règle d'or VISIBLE), ledger `annule` (INV-3) ; l'UI ne fait que retirer la question (V8 « immédiatement »), ne prétend jamais avoir « approuvé ». |
| BL-8 | blind | Rangée de boutons déborde sur panneau étroit (pas de clamp) | `false` | Géométrie panneau GELÉE 720 px de large ; « Approuver la mise à jour » + « Refuser » + paddings tiennent avec marge ; non atteignable. |
| BL-9 | blind | Maths de layout dupliquées mesure/peinture (30p vs 28p d'écarts) | `false` | Mesuré ≥ peint (marge dans le sens SÛR — aucun clipping possible) ; risque de dérive sans préjudice nommé → règle « messy sans harm nommé = false ». |
| BL-10 | blind | Payload INV-2 incomplet garde le hint idle (« Entrée envoie ») | `false` | Non atteignable depuis le moteur réel : le repli garantit un événement COMPLET (id/nom/cible non vides par construction, `resume` synthétisé non vide) ; la branche `complet:false` est défensive contre un événement malformé — chaîne de hint cosmétique là-dedans. |
| BL-11 | blind | `sleep(200ms)` dans `repondre_approbation_id_inconnu_ignore` = assertion flaky | `false` | Un sleep trop court ne peut faire ÉCHOUER une assertion négative (elle ne peut que la faible) ; la vivacité de l'attente est prouvée par les assertions suivantes (vraie décision → fichier NOUVEAU + TourFini). Note pour le registre seulement. |
| BL-12a | blind | Pas de test shutdown pendant l'attente | `false` | Garantie structurelle vérifiée : `relacher_ancien`/shutdown appariant annulation ; biased select → Annule → acquit borné. Note de couverture, pas de mauvais outcome. |
| BL-12b | blind | Relais verbatim `resume` de `update_state` non testé e2e | `false` | Code de relais PARTAGÉ entre les deux kinds ; verbatim testé e2e via write_artifact (test refus, « je rafraîchis la note ») ; repli `update_state` asserté. |
| BL-12c | blind | Remplacement seconde approbation non testé au niveau moteur | `false` | La ligne défensive de la matrice porte sur le BANDEAU (état UI) — testée là où elle vit (`appliquer`, Option unique) ; le moteur ne peut pas émettre deux attentes en concurrence (boucle séquentielle, AD-10). |
| BL-12d | blind | Surface clavier sans test | — | Recouvert par IA-1 (le vrai finding). |
| BL-13 | blind | Pas de borne sur le `resume` modèle (bandeau non borné) | `false` | Le relais VERBATIM est le contrat (INV-2 « jamais reformuler ») ; borner/tronquer le enfreindrait ; croissance bornée par le budget d'arguments ; cas pathologique = groupe EC-2. |
| BL-14 | blind | Nits format : numérotation captures 00→08, newlines de fin manquantes, reformat JSON spec `update_state` | `false` | Numérotation expliquée par le nettoyage documenté (captures 01–07 identiques supprimées, README les référence) ; reformat = espaces seuls (sémantique schéma identique — `required`/`additionalProperties` inchangés) ; newlines cosmétiques sans harm nommé. |
| BL-15 | blind | `Session` promue `pub(crate)` — couplage élargi | `false` | Design sanctioned par le plan (Code Map prescrit le slot `Session.approbation` + contexte à `executer_appel`) ; champs privés ; invariant « un seul slot, gardé par id » documenté et testé ; harm non démontré. |
| EC-1 | edge-case | `relache` suppress l'émission mais l'attente est inconditionnelle → hang tenant `verrou_tour` | `false` | Identique à BL-5 : `relacher_ancien` apparie TOUJOURS annulation (lib.rs:591-595) ; shutdown idem ; biased select → Annule → slot effacé. Pas de hang. |
| EC-2 | edge-case | Hauteur bandeau non bornée : `resume` long → `haut` au-dessus de `corps_haut`, `fil_rect` inversé | `low` → rejeté | Exige un `resume` pathologique (multi-Ko ; borné par budget ; les modèles ne l'envoient pas) ; egui clippe au panneau (dégradation d'affichage, pas la troncature silencieuse visée par la ligne gelée — politique de rendu respectée : jamais de coupure par omission) ; l'idiome « scroll interne >40 % » d'EXPERIENCE.md n'est pas dans la matrice gelée ; fix (scroll overlay) > correction directe. |
| EC-3 | edge-case | `dossier`/`ticket`/`etat` en `-`-préfixe → aide argparse `tickets.py mark` en sortie 0 = faux vert | `low` → patch (embarqué loopback) | Vérifié : argparse `mark -h …` imprime l'aide et sort en 0 → `tool_result{ok}` alors que rien n'a été marké. Fix direct : garde dans l'arm MettreAJour (rejeter vide/`-`-préfixe → `erreur` typée) + test. |
| EC-4 | edge-case | `cible_existante` canonicalize Err → `false` → écriture destructrice sans approbation (symlink pendu) | `false` | Vérifié : `ecrire_artefact` re-canonicalise via `dans_racine` (« défense en profondeur au disque : symlinks compris ») — un chemin que `cible_existante` ne peut canonicaliser échoue aussi `dans_racine` → `HorsRacine` typé → RIEN n'est écrit. Évasion par symlink bloquée à l'écriture. |
| VG-1 | verification-gap | Repli `resume` vide/whitespace non pincé par aucun test (trim filter) | `medium` → patch (embarqué loopback) | Pré-vérifié par la lentille : si le `.filter(!trim().is_empty())` disparaissait, un modèle envoyant `resume:""` recevrait un événement à `resume` vide → UI `complet:false` → ligne honnête AU LIEU du bandeau → Gilles n'a plus de boutons de décision ; les 270 tests resteraient verts. Fix : un test d'intégration moteur avec `"resume": ""` (et `"   "`) assertant la synthèse par kind. |
| VG-2 | verification-gap | Assertion `sleep(200ms)` (note pour le registre) | `false` | Identique à BL-11 — ne peut pas échouer de façon flaky ; la lentille elle-même l'a déclassée en note. |
| VG-3 | verification-gap | Duplication mesure hauteur / peinture bandeau (risque de dérive) | `false` | Identique à BL-9 — marge sûre aujourd'hui, aucun clipping ; pas de harm nommé. |
| IA-1 | intent-alignment | Ligne gelée V8 clavier (« boutons atteignables au Tab (focus ring accent) ; Entrée n'active que le bouton focusé ») non implémentée — boutons peints souris-seule, hors cycle `NavState`, sans anneau, `Entrée` inopérante | `medium` → **bad_plan** (loopback #1) | Vérifié au code : `ordre_stops` = `Stop::Rail`+`Stop::ChampPalette` seulement (rail.rs, test cycle l.1621-1658) ; `ui.interact(...Sense::click())` non focusable ; `FOCUS_RING_W` dessiné que pour les `Stop` ; main.rs:812 n'active que `Stop::Rail` ; gate composer avale `Entrée` en `Attente` (chat.rs:1153-1159). Le plan n'a pas porté la ligne gelée en tâches et a orienté away de main.rs (« rien d'autre à changer »). Fix non trivial (surface publique `Stop`, coordination gate composer, décisions d'ordre/pressé) → bad_plan. |
| IA-2 | intent-alignment | « Composer gelé : Entrée ignorée » résolu par simple swap de hint, gating absent du diff | `false` | Vérifié chat.rs:1153-1159 : `Entrée` avalée tant que phase ∈ {Attente, Streaming, ArretEnCours} — l'attente d'approbation vit sous `Attente` (posé par `TourDemarre`, `ApprobationRequise` ne mute pas la phase) ; test existant pince l'Entrée-ignorée. La ligne gelée est satisfaite structurellement. |
| IA-3 | intent-alignment | Tests UI au niveau état seulement ; aucune peinture testée ; vérification visuelle bloquée | `false` | Posture uniforme du codebase (aucun idiom de test de rendu dans bmad-ui) ; le complément visuel AGENTS.md a été tenté et son blocage explicitement consigné (sortie autorisée par la règle). Pas un défaut de ce changement. |
| IA-4 | intent-alignment | Équivalence wordings ↔ EXPERIENCE.md = affirmation d'evidence, pas mécanique rejouable | `false` | Vérifiée DIRECTEMENT dans cette revue : les NEUF constantes comparées mot pour mot à EXPERIENCE.md § « Approbation destructrice » — concordance totale (titre, deux boutons primaire + repli, Refuser, ligne d'honnêteté, ligne FAINT de refus, hint d'attente, ligne INV-2). |

### Revue thorough — itération 2 (2026-12-23, post-loopback #1)

4 lentilles relancées comme sessions Bionic indépendantes neuves (blind-hunter `6f0a677b`, edge-case-hunter `d414f511`, verification-gap `5fe7f010`, intent-alignment `d2dd111a` — modèle par défaut de l'appareil, conformes AGENTS.md), diff `.tmp-review/bmad-e08-s4-impl-change-r2.diff` (baseline `b1223fe`). Verdicts rendus par l'orchestrateur après vérification au code ; les findings `verification-gap` arrivent pré-vérifiés (evidence filed trustée). Les lignes dont la claim et l'emplacement reprennent une ligne de l'itération 1 avec code inchangé portent `carried` et reprennent le verdict logged.

| # | Lentille | Finding (résumé) | Verdict | Evidence / routage |
|---|----------|------------------|---------|--------------------|
| BL-2 (carried) | blind | Plan non réconcilié (status, cases `[ ]`) | `carried` `false` | Bookkeeping piloté par le build (status passé `in-review` par step-04 pendant cette itération) ; aucun défaut de code nommé. |
| BL-9/VG-3 (carried) | blind | Écart mesure/peinture espacements bandeau non pincé | `carried` `false` | Marge sûre aujourd'hui (mesuré ≥ peint), aucun harm nommé ; inchangé depuis l'itération 1. |
| BL-10 (carried) | blind | Hint idle sur branche défensive INV-2 (`complet:false`) | `carried` `false` | Non atteignable depuis le moteur réel (repli garantit un événement complet) ; chaîne cosmétique sur branche défensive. |
| BL-11/VG-2 (carried) | verification-gap | Assertion négative `sleep(200ms)` | `carried` `false` | Ne peut échouer de façon flaky (risque = faux PASS, pas faux échec) ; note pour le registre. |
| BL-12a (carried) | blind | Pas de test shutdown pendant l'attente | `carried` `false` | Garantie structurelle vérifiée itération 1 (`relacher_ancien`/shutdown appariant annulation ; biased select → acquit borné). |
| BL-12c (carried) | blind | Remplacement slot sans garde d'id côté moteur, non pincé | `carried` `false` | La ligne défensive de la matrice porte sur le BANDEAU (état UI) — testée là où elle vit ; boucle séquentielle (AD-10) rend deux attentes concurrentes impossibles. |
| BL-14 (carried) | blind | Newline final manquant au plan | `carried` `false` | Nit cosmétique. |
| BL-14 (carried) | blind | Churn formatage JSON spec `update_state` | `carried` `false` | Espaces seuls dans le schéma publié, sémantique inchangée. |
| IA-3 (carried) | blind | Bandeau V8 jamais capturé ; aucun repli tenté (debug-flag suggéré) | `carried` `false` | Blocage consigné avec preuve pixel aux DEUX dériviions (injection re-testée round 2 : `click` `Invalid URL`, press_key muet, captures identiques) — l'explicitation est la sortie autorisée par AGENTS.md ; un hook de rendu debug serait une invention de périmètre que ni l'intent ni la règle n'exigent. |
| IA-4 (carried) | intent-alignment | Wordings pincés sur littéraux de test, pas contre EXPERIENCE.md | `carried` `false` | Équivalence vérifiée DIRECTEMENT itération 1 (9/9 verbatim) ; risque de dérive = maintenabilité sans harm nommé ; aucun idiom de parsing markdown dans le repo. |
| EC-2 (carried) | edge-case | Hauteur bandeau non bornée → `fil_rect` inversé sur `resume` pathologique | `carried` `low` → rejeté | Même claim/routage itération 1 : `resume` multi-Ko hors contrat (borné par budget), géométrie panneau gelée, egui clippe ; fix (scroll overlay) > correction directe. |
| BL-r2-1 | blind | Indentation cassée dans l'arm MettreAJour (corps `else` non re-indented) | `false` | Vérifié au code (l'anomalie est réelle) mais aucun bad outcome nommé : AUCUN gate rustfmt dans le repo — `cargo fmt --check` dresse le baseline lui-même (ledger.rs etc.) —, build 0 warnings, compilation propre. Cosmétique seul (précédent BL-14). |
| BL-r2-2 | blind | Garde EC-3 après approbation → cycle de décision consumé sur args poubelle | `false` | Le plan épinglait la garde « AVANT lancer_script » — l'implémentation l'honore exactement ; pas de faux vert (erreur typée avant tout lancement, vérifié) ; un cycle de décision consumé = la surface d'approbation qui fait son travail (`cible`+`resume` exposent les args, Gilles peut refuser) ; déplacer le refus dans la validation core = changement de design au-delà du diff. |
| BL-r2-3 | blind | `octets: 0` sur le refus `argument_invalide` vs idiome documenté | `low` → patch | Doc `SortieAppel` (l.464) : « taille des arguments pour un refus » ; `RefusGardeFou` utilise `arguments.len()` — la garde dévie → colonne ledger incohérente pour cette classe. Fix direct : `arguments.len() as u64`. |
| BL-r2-4 | blind | Arithmétique README : décomposition totalise 274, total annoncé 273 | `low` → patch | Vérifié README:78-79 : « 255 + matrice S4 16 + test clavier bandeau 1 + VG-1 + EC-3 » = 274 ≠ 273 (total revérifié par l'orchestrateur : 273, delta = 18 tests neufs). La preuve du registre doit être cohérente — recount + correction de la ligne. |
| BL-r2-5 | blind | `redet-2-01-hires.png` = doublon boot mal étiqueté, non documenté | `low` → patch | Vérifié : même blob que `redet-2-00-boot.png` (fcaab9a, 47083 B) — une capture « hires » ne peut être identique au boot ; seule capture absente de la README. Supprimer le fichier (boot + plein écran documentent déjà le blocage). |
| BL-r2-6 | blind | `executer_appel` passé `pub` → `pub(crate)` sans note | `false` | Vérifié : ZÉRO consommateur hors bmad-engine (grep workspace) ; crate interne au workspace ; encapsulation dans le refactor de seam sanctionné par le plan ; harmhypothétique non démontré. |
| BL-r2-7 | blind | Ligne d'honnêteté figée vs bouton repli « Approuver » nu | `false` | Le classificateur destructeur est un ensemble FERMÉ (seuls `write_artifact`/`update_state` atteignent le bandeau) — `_ => W_APPRUVER` est du code défensif mort aujourd'hui ; `W_APPROBATION_HONNETETE` est le wording V8 figé verbatim (IA-4). Incohérence non atteignable depuis le moteur réel. |
| EC-r2-1 | edge-case | `evt_tx.send` ignoré (`let _ =`) → attente invisible, hang jusqu'annulation | `false` | Vérifié : `std::sync::mpsc` ILLIMITÉ (`publier` synchrone — send n'échoue que si le receiver est dropé = app morte, idioome documenté lib.rs:759 partagé par TOUTES les émissions moteur) ; shutdown apparie l'annulation → acquit borné (BL-5/EC-1 vérifiés itération 1). Pas de hang. |
| EC-r2-2 | edge-case | `dossier` non confiné : absolu ou `..`-préfixe → mutation hors racine | `medium` → patch | Vérifié au code : `tickets.py locate_dir` emploie le dossier TEL QUEL s'il existe ou est absolu (cwd = racine via `lancer_script`) ; le payload d'approbation (`cible` = « {ticket} → {etat} ») N'EXPOSE PAS le dossier — Gilles ne peut pas voir l'échappatoire ; `write_artifact` a sa confiance disque (`dans_racine`) mais pas ce chemin. `ticket` sûr (lookup d'arbre `resolve_ticket`, jamais de jointure de chemin), `etat` borné par `choices=STATUSES` argparse. Fix : étendre la garde EC-3 (rejeter absolu / composants `..` dans `dossier`, erreur typée avant `lancer_script`) + test d'intégration. |
| VG-r2-1 | verification-gap | Routage clic → geste des boutons de décision V8 non testé (peinture → `GestesPile`) | `medium` → patch (pré-vérifié) | Evidence filed trustée : aucun test ne pend `etat.approbation` et ne clawe les deux boutons ; supprimer `clicked()`→gestes ou les `|=` rail.rs ne fait échouer RIEN — l'approbation explicite (E08-REQ-15, INV-1) mourrait silencieusement dans l'app réelle. Fix : étendre le harnais existant `peindre_chat_routage_des_gestes` (cas par bouton + cas `complet:false` sans geste). |
| VG-r2-2 | verification-gap | Routage `Entrée` sur bouton focusé (main.rs) sans couverture de test | `medium` → patch (pré-vérifié) | Evidence filed trustée : retirer le garde `!focus_compositeur` routerait `Entrée` vers une décision destructrice PENDANT la saisie composer (violation INV-1 « geste délibéré ») ; retirer les bras `Stop::Bouton*` désactive le comportement V8 figé — aucun test n'observe l'un ni l'autre. Fix : extraire le routage en fonction pure + table de vérité dans main.rs. |
| VG-r2-3 | verification-gap | Docstring `non_destructeurs_sans_approbation` surpromet (« script whitelisté ») | `low` → patch | Vérifié : le test ne soumet que `read_file` + `glob` ; l'invariant script-whitelisté-sans-approbation est pincé indirectement par les tests S3 (une suspension intempestive les ferait échouer). Corriger la docstring. |
| IA-r2-1 | intent-alignment | Divergence de surface de VÉRIFICATION (fenêtre vs état) — audit descriptif | `false` | Audit strictement descriptif : AUCUNE clause gelée violée sur les surfaces touchées ; les divergences rapportées se réduisent à VG-r2-1/2 (patch ci-dessus), au blocage visuel consigné (IA-3 carried) et au lien wordings↔EXPERIENCE.md (IA-4 carried). Aucun bad outcome supplémentaire. |

**Survivants (0 intent_gap, 0 bad_plan — pas de loopback #2, `review_loop_iteration` reste 1)** : 7 entrées routées `patch` — EC-r2-2 (confinement dossier), VG-r2-1 (test clics), VG-r2-2 (test routage Entrée), BL-r2-3 (`octets`), BL-r2-4 (arithmétique README), BL-r2-5 (doublon preuve), VG-r2-3 (docstring). Re-engage de l'implémenteur step-03 (session `95337e7d`) avec un unique message de patch.

## Design Notes

- **Suspension sans restructuration** : le seam S3 (`executer_appel` l.486-499) devient le point de suspension — validation pure inchangée, puis classificateur destructeur (cible existante / `update_state`) → émission + attente. La boucle de dispatch, les écritures `tool_call`/`tool_result`, `OutilAppele`/`OutilTermine` et l'acquit `None` restent exactement en place : `None` = annulation (chemin script déjà testé S1), la suspension réutilise le même idiome (`select!` biased sur `annulation_pose`).
- **Attente** : `Session.approbation: Mutex<Option<(String, oneshot::Sender<bool>)>>` — un seul slot (borne AD-10 : la boucle suspend un appel à la fois). L'arm `RepondreApprobation` compare l'id et envoie la décision ; id inconnu / attente déjà consumée = no-op honnête (jamais d'exécution fantôme). Shutdown pose `arret_app` + annulation → la branche annulation gagne (biased) → acquit partiel, jamais de hang.
- **Vocabulaire ledger additif** : `StatutAppel::RefusUtilisateur` (« refusé par l'utilisateur » au modèle) et `StatutAppel::Annule` (`tool_result{statut:"annule"}` quand l'appel suspendu est annulé — V8 : « son annulation est tracée au ledger comme les kinds outils »). Readers inchangés (kinds/statuts non parsés).
- **`update_state` médiatisé** : argv `["--project-root", racine, "mark", dossier, ticket, etat]` sur le script FIXÉ (`_bmad/method/scripts/tickets.py`, surcharge `OptionsMoteur.script_tickets_py` pour les tests temp) via `lancer_script` (uv run, kill_on_drop, timeout, bornes réutilisés). Le modèle ne choisit jamais le script ni le chemin ; `run_script` reste lecture seule. Sortie non nulle = `erreur` typée (INV-2).
- **`resume` (décision B)** : présent dans les arguments → relaé verbatim au payload ; absent → synthèse honnête par kind (ci-dessus, Intent) ; la struct typée porte `resume: Option<String>` (`deny_unknown_fields` conserve le refus des champs inconnus). Le repli garantit qu'un événement complet est toujours émis ; la branche INV-2 (ligne honnête) reste gardée côté UI pour un payload malformé.
- **Surface V8** : état `Option` du bandeau = unicité par construction ; remplacement jamais empilement ; payload verbatim ; INV-2 testée au niveau `appliquer` (événement malformé → ligne honnête, pas de boutons). Hint composer et bouton « ■ Arrêter » pendant l'attente = gel E06 tel quel (phase `Attente`) + hint V8 ajouté. Ligne FAINT de refus : champ `ligne_refus` rendu dans le fil (peindre_fin_fil), surface seule — le registre est le ledger.
- **Clavier du bandeau (V8 — ajouté par la loopback #1, finding IA-1)** : la ligne gelée « boutons atteignables au Tab (focus ring accent) ; `Entrée` n'active que le bouton focusé » s'implémente via la navigation clavier EXISTANTE de l'app (`NavState`/`Stop` — ni la pile `Couche`, ni le vocabulaire des dots, tous deux gelés ; `Stop` n'est aucun des deux). Design : deux variantes `Stop` (affirmer/infirmer), présentes dans `ordre_stops` uniquement pendant l'attente pendante et panneau chat ouvert, positionnées après les stops rail (`ChampPalette` en dernier) ; `Entrée` sur un stop focusé = le MÊME geste que le clic (mêmes champs `GestesChat` → pont), donc le gate `Entrée` du composer (E06, phase `Attente`) cède quand le focus clavier est sur un bouton bandeau ; anneau = idioome `FOCUS_RING_W` 2 px accent (rail.rs) ; pressé = idioome `PRESSED_SCALE` .98 (main.rs). Pas d'auto-focus (inchangé) ; Tab+Entrée sur focus DÉLIBÉRÉ n'est pas un « raccourci global » — la ligne Never est respectée (pas d'Entrée par défaut, pas de hotkey, la décision reste un geste délibéré). Stops retirés à toute fin d'attente.
- **Revue visuelle (AGENTS.md, obligatoire)** : app lancée contre un stub serveur SSE local (même forme que le harnais `integration.rs` : POST `/v1/chat/completions` renvoyant des frames `tool_calls`), réglages pointés via `~/.config/bma-studio/config.toml` (url + modele non vides). Scénarios À CAPTURER : attente `write_artifact` écrasant, branche `update_state`, refus (ligne FAINT + K1), annulation (K3a) — wordings comparés mot pour mot à V8, écarts consignés comme findings datés. Si l'injection pointeur est indisponible (constrainte S2), opérer au clavier (Tab/Enter/Esc) et le consigner. (Précision loopback #1 : cette note est une PRESCRIPTION au moment du plan, pas un relevé d'exécution — le relevé vit dans Implementation Notes.)

## Verification

**Commands:**
- `cargo test --workspace` -- expected: baseline 255 verts + tests S4 neufs ; matrice E06/E08 S1–S3 intacte ; zéro warning.
- `cargo test -p bmad-engine` -- expected: matrice S4 (suspension, décision, annulation, tickets.py mark médiatisé) verte ; refus S3 non destructeurs conservés.
- `cargo test -p bmad-ui` -- expected: surface V8 (bandeau, wordings, INV-2, gel composer) + pont décision verts ; V6 scindé propre.
- `cargo build --workspace` -- expected: compilation propre.
- Relecture ledger brute (`cat` + jq sur un ledger de test) : couples `tool_call`/`tool_result` corrélés, décision citable, contenu d'artefact absent, `v:1`.

**Manual checks (revue visuelle AGENTS.md — obligatoire) :**
- App lancée contre le stub ; captures des états attente / approbation / refus (+ annulation) dans le scratchpad puis référencées au plan ; wordings comparés mot pour mot à la section V8 ; pile Esc et composer gelés vérifiés ; tout écart consigné comme finding daté et localisé.