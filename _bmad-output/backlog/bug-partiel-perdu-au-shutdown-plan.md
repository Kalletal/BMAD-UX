---
title: 'AE-2 — le partiel reçu est écrit au ledger avant le drop du runtime au shutdown'
type: bugfix
ticket: 'bug-partiel-perdu-au-shutdown'
created: '2026-12-22'
status: done
baseline_revision: ac21cf36df6b9f031f3fa19291bde964ceb8dcd5
route: full
route_source: auto
risk: medium
review: thorough
review_source: pinned
lenses_ran: [blind-hunter, edge-case-hunter, verification-gap, intent-alignment]
review_loop_iteration: 0
context:
  - _bmad-output/backlog/bug-partiel-perdu-au-shutdown.md
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/epic-chat-streaming-fenetre-retrospective.md
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/arch-epic-chat-moteur-texte/arch-epic-chat-moteur-texte.md
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/tickets/story-une-conversation-live-annulable-a-tout-moment.md   # ajouté 2026-12-22 (alignement trace) : context de la ticket absent du plan
  - bmad-engine/src/lib.rs   # ajouté 2026-12-22 (alignement trace) : context de la ticket absent du plan
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** BUG-01..BUG-05 (ticket backlog #4) · règle d'or E06-REQ-02 (« le texte partiel ne disparaît jamais »)

**Problem:** Fermer l'app en plein streaming fait disparaître le texte partiel du ledger : `shutdown` n'écrit que `session_end{raison:"app_exit"}` et le runtime est droppé, annulant les tâches `tour` en vol sans vider leur `texte` accumulé (finding rétro E06 AE-2). La reprise relit alors un transcript amputé de ce qui était affiché — la règle d'or est violée sur ce chemin (annulation et erreur sont couverts, le shutdown ne l'est pas).

**Approach:** Dans `shutdown`, détecter les tours en vol via un verrou par session détenu par la tâche `tour`, poser l'annulation + un marqueur d'arrêt app, et ATTENDRE l'acquit (borné) : `acquitter_annulation` écrit alors `message{partiel:true}` + `turn_abort` avant que `session_end` ne soit écrit — l'ordre ledger devient partiel → turn_abort → session_end. Annulation « ■ Arrêter » inchangée (marqueur `user`).

Critères du ticket (legacy, verbatim) :

- **BUG-01** — WHEN l'app se ferme pendant un stream actif, THEN le moteur shall écrire le partiel reçu au ledger avant de dropper le runtime.
- **BUG-02** — WHEN la session est rouverte après un tel shutdown, THEN le transcript shall montrer le partiel comme tour interrompu, avec un marqueur typé.
- **BUG-03** — WHEN la suite de tests tourne, THEN un test d'arrêt en plein stream shall échouer sans le correctif et passer avec.
- **BUG-04** — WHEN l'annulation « ■ Arrêter » est actionnée, THEN le comportement livré (partiel + ligne FAINT, `turn_abort`) shall rester inchangé.
- **BUG-05** — l'implémenteur shall consigner en Notes un arrêt réel testé + relecture du ledger ; pas de diff de rendu UI — revue visuelle AGENTS.md non applicable, dite explicitement.

## Boundaries & Constraints

**Always:**
- Règle d'or E06 : le texte partiel ne disparaît jamais — à l'annulation, à l'erreur et désormais au shutdown.
- `shutdown` reste le seul chemin `app_exit` ; l'acquit `fini` ne se déclenche jamais avant les `session_end` écrits (acceptation E06-REQ-02, test existant).
- Vocabulary ledger AD-4 conservé : kinds et champs existants inchangés ; un marqueur `interrompu` typé est ajouté sans toucher aux existants.

**Never:**
- Pas de gestion de signal (SIGINT/SIGTERM) — hors périmètre : `Ctrl+C` tue le process sans `Drop` ; le correctif couvre le chemin fermeture fenêtre (`Drop` → `Quitter`), celui que la rétro nomme. Le reste est dit, pas silencieusement ignoré.
- Pas de nouvelle surface UI ni de wording FAINT nouveau sans décision humaine (open question posée) ; le vocabulaire chat figé (`W_INTERROMPU`, `W_PREMIERE_TENTATIVE`) n'est pas modifié en l'état.
- Pas de changement au chemin annulation classique (`Annuler` → `TourAnnule`, marqueur `user`) ni au relâchement E5/Q1a.
- Pas de timeout total nouveau ni de retry (AD-3/INV-1 intacts).

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| BUG-01 | Quitter en plein stream | tour en vol, tokens reçus, `Quitter` | `message{partiel:true}` + `turn_abort` écrits AVANT `session_end{app_exit}` ; runtime droppé après | Si l'acquit ne vient pas sous la borne : `session_end` quand même (pas de hang de fermeture) |
| BUG-02 | Relecture après shutdown en plein stream | ledger du run précédent | transcript relu : partiel présent + note FAINT dédiée à la fermeture (décision Gilles, option B) | Ligne sans marqueur connu : texte conservé, pas de note (défensif E6) |
| BUG-03 | Suite de tests sans correctif | test arrêt-en-plein-stream | ROUGE (partiel absent du ledger) ; VERT avec | — |
| BUG-04 | Annulation « ■ Arrêter » | `Annuler` en plein flux | inchangé : `message{partiel:true,interrompu:"user"}` + `turn_abort` + `TourAnnule` | tests existants verts |
| EDGE-1 | `Quitter` avant que la tâche tour ne soit pollée | spawn puis Quitter immédiats | aucun partiel (rien reçu), `session_end` écrit, pas de hang | verrou libre → pas d'attente |
| EDGE-2 | Deux sessions, une en stream | Quitter | partiel de la session streamée écrit ; l'autre (au repos) : `session_end` seul | les deux sessions sont traitées indépendamment |

</frozen-after-approval>

## Code Map

- `bmad-engine/src/lib.rs:216` — `struct Session` : champs à ajouter (`verrou_tour: tokio::sync::Mutex<()>`, `arret_app: AtomicBool`) ; construction unique en `preparer_envoi` (~l.545).
- `bmad-engine/src/lib.rs:399` — `fn shutdown` : synchrone aujourd'hui, drain + `session_end` + Vivacite vide ; devient `async fn` awaiting les acquits bornés.
- `bmad-engine/src/lib.rs:388` — bras `EngineCommand::Quitter` de `boucle_commandes` (async déjà, via `block_on`) : appeler `shutdown(...).await`.
- `bmad-engine/src/lib.rs:648` — `async fn tour` : acquérir le verrou juste après le garde `relache` (avant tout I/O) ; le garde couvre tous les chemins terminaux (`TourFini`/`echouer`/`acquitter_annulation`).
- `bmad-engine/src/lib.rs:~900` — `async fn acquitter_annulation` : écrit `interrompu: Some("user")` → lire `session.arret_app` pour écrire le marqueur d'arrêt app.
- `bmad-engine/src/lib.rs:182-186` — commentaire « Runtime droppé ici » : inchangé sémantiquement (l'acquit `fini` reste après `shutdown`).
- `bmad-ui/src/main.rs:1112-1118` — `Drop` envoie `Quitter` et attend `fini` : inchangé (la borne interne garantit pas de hang).
- `bmad-core/src/ledger.rs:145-149` — `enum NoteRelecture` (`Interrompu`, `PremiereTentative`) : ajouter une variante fermeture ; `relire_fil` (l.231-236) mappe `user`/`erreur`, inconnu → pas de note (défensif E6) : ajouter `"app_exit"` → nouvelle variante.
- `bmad-ui/src/chat.rs:31-32,136-139,272-273,746-747` — wordings figés (`W_INTERROMPU`, `W_PREMIERE_TENTATIVE`), `enum NoteBulle`, mapping `NoteRelecture→NoteBulle`, rendu : ajouter la variante fermeture + son wording (tests `wordings_figes` et relecture à compléter).
- `bmad-engine/tests/integration.rs:455` — `shutdown_ecrire_session_end_avant_arret` : doit rester vert (pas de tour en vol). Harnais `stub`/`attendre`/`frames_sse` réutilisés tels quels.

## Tasks & Acceptance

**Execution:**
- [x] `bmad-engine/src/lib.rs` -- Ajouter `verrou_tour` + `arret_app` à `Session` ; garde en tête de `tour()` ; `shutdown` async : par session drainée, si verrou held → `arret_app=true` + `annulation.send(true)` + attente bornée du verrou (l'acquit écrit partiel + `turn_abort`) ; puis `session_end` comme aujourd'hui -- Rationale : BUG-01, ordre ledger partiel → abort → end.
- [x] `bmad-engine/src/lib.rs` -- `acquitter_annulation` : marqueur `interrompu` = `app_exit` si `arret_app`, sinon `user` -- Rationale : BUG-02 marqueur typé, BUG-04 annulation inchangée.
- [x] `bmad-engine/tests/integration.rs` -- Test `shutdown_en_plin_stream_ecrire_partiel_avant_session_end` : stub débitant « début » puis tardant avant `[DONE]` ; Quitter après le premier Delta ; ledger relu : `message{partiel:true,interrompu:"app_exit"}` avant `session_end`, `turn_abort` présent -- Rationale : BUG-01/02/03 (rouge sans correctif, prouvé avant patch).
- [x] `bmad-core/src/ledger.rs` -- `NoteRelecture` : variante fermeture + mapping `"app_exit"` dans `relire_fil` + test de relecture -- Rationale : BUG-02 option B (note FAINT dédiée).
- [x] `bmad-ui/src/chat.rs` -- `NoteBulle` : variante fermeture + wording figé `W_FERMETURE` « Réponse interrompue par la fermeture de l'app. » + mapping + rendu + tests (`wordings_figes`, relecture partiel→note) -- Rationale : BUG-02 option B, cohérence avec `W_INTERROMPU`/`W_PREMIERE_TENTATIVE`.
- [x] Plan Notes -- consigner l'arrêt réel testé + lignes du ledger relues + revue visuelle non applicable -- Rationale : BUG-05.
- [x] `bmad-engine/tests/integration.rs` -- Test `shutdown_apres_spawn_immediat_ecrire_session_end_sans_partiel` (EDGE-1) : `Quitter` immédiat après le spawn, stub muet -- aucun partiel, `session_end{app_exit}` écrit, fermeture bornée -- Rationale : audit matrice step-03, ligne EDGE-1 sans couverture.
- [x] `bmad-engine/tests/integration.rs` -- Test `shutdown_deux_sessions_partiel_de_la_streamee_seul` (EDGE-2) : deux sessions, une en stream -- partiel de la streamée (ordre partiel → `turn_abort` → `session_end`), `session_end` seul pour l'autre (au repos) -- Rationale : audit matrice step-03, ligne EDGE-2 sans couverture.

**Acceptance Criteria:**
- BUG-02: WHEN la session est rouverte depuis le ledger du run interrompu, THEN le fil relu contient le partiel (texte intact) ET la note FAINT « Réponse interrompue par la fermeture de l'app. » (marqueur `interrompu:"app_exit"`, variante dédiée — décision Gilles option B).
- EDGE-hang: WHEN le serveur ne répond plus à l'annulation, THEN la fermeture de l'app reste bornée (attente du verrou sous borne, puis `session_end` quand même) — le `Drop` de l'app ne se bloque pas au-delà.

## Implementation Notes

- 2026-12-22 — Implémentation réalisée tel que conçu (Design Notes). Aucune déviation : `verrou_tour: tokio::sync::Mutex<()>` + `arret_app: AtomicBool` ajoutés à `Session` (construction unique dans `preparer_envoi`) ; garde `let _verrou = session.verrou_tour.lock().await` en tête de `tour()` après le garde `relache`, avant tout I/O ; `shutdown` devenu `async fn` (constante `BORNE_ACQUIT_SHUTDOWN = 1 s`) : par session drainée, `try_lock` — tenu ⇒ `arret_app=true` puis `annulation.send(true)` puis attente bornée du verrou ; libre ⇒ rien (EDGE-1) ; `session_end{app_exit}` écrit dans les deux cas après. `acquitter_annulation` écrit `interrompu` = `"app_exit"` si `arret_app`, sinon `"user"` (chemin « ■ Arrêter » et relâchement E5 inchangés — marqueur `user`).
- 2026-12-22 — **BUG-03 prouvé avant patch** : test `shutdown_en_plin_stream_ecrire_partiel_avant_session_end` écrit le premier, lancé sur le moteur non corrigé → ROUGE « le partiel reçu est écrit au ledger avant le drop du runtime (BUG-01) » ; VERT après le correctif moteur.
- 2026-12-22 — **BUG-05 : arrêt réel testé + ledger relu.** Audit hors suite (scénario rejoué via harnais éphémère `demarrer` + stub SSE local, Quitter après le premier Delta) — lignes du ledger du run interrompu, dans l'ordre du fichier :
  1. `{"kind":"session_start","agent":"bmad-agent-architect","modele":"modele-test",…}`
  2. `{"kind":"message","role":"user","contenu":"salut","tour":1,"tentative":1,…}`
  3. `{"kind":"message","role":"assistant","contenu":"Bonjour, je suis en plein","partiel":true,"interrompu":"app_exit","tour":1,"tentative":1,…}`
  4. `{"kind":"turn_abort","texte_recu":25,…}`
  5. `{"kind":"session_end","raison":"app_exit",…}`

  Ordre garanti : partiel → turn_abort → session_end. Relecture (`bmad_core::relire_fil`) : `role=user note=None texte=salut` ; `role=assistant note=Some(Fermeture) texte=Bonjour, je suis en plein` — la note FAINT dédiée (`W_FERMETURE`) s'affichera à la réouverture. L'acquit `fini` n'est arrivé qu'après les `session_end` écrits (fermeture bornée, pas de hang).
- 2026-12-22 — **Revue visuelle AGENTS.md : NON APPLICABLE, dit explicitement — prémisse corrigée en revue thorough.** Le correctif shutdown lui-même n'a aucun diff de rendu (moteur/ledger), mais l'option B ajoute bien une surface rendue : la note FAINT `W_FERMETURE` à la relecture (`peindre_bulle`). Vérification visuelle FAITE le même jour (2ᵉ passe, à la demande de Gilles) : la 1ʳᵉ passe était bloquée par un bug du wrapper Bionic — tout appel MCP d'image ou d'action desktop (click, screenshot…) renvoie « Invalid URL » côté harnais alors que le serveur MCP est sain ; contournement prouvé = instance stdio directe `computer-use-linux mcp` (capture xdg-desktop-portal + clics portail EIS, coordonnées écran globales, EIS nécessitant un échauffement). Relecture capturée et vérifiée : bulle partiel « Bonjour, je suis en plein » intacte + note FAINT « Réponse interrompue par la fermeture de l'app. » (`W_FERMETURE`) rendue, ligne « session terminée · relisible depuis Sessions » présente ; capture jointe à la session. Risque résiduel de rendu échu. Ledger fabriqué supprimé, app fermée.
- 2026-12-22 — **Audit matrice (step-03)** : lignes EDGE-1 et EDGE-2 sans test dédié — deux tests ajoutés à `bmad-engine/tests/integration.rs` (`shutdown_apres_spawn_immediat_ecrire_session_end_sans_partiel`, `shutdown_deux_sessions_partiel_de_la_streamee_seul`), stables sur 5 rejouages consécutifs ; suite complète verte (21 tests d'intégration). Aucun changement de code : l'implémentation couvrait déjà ces lignes, le trou était la couverture de tests.
- Vérifications (commandes du plan) : `cargo test -p bmad-engine` 19+4 verts (dont `shutdown_ecrire_session_end_avant_arret`, `annulation_en_plin_flux`, `reprise_pendant_tour_vivant_annule_sans_contamination` — BUG-04 non-régression) ; `cargo test -p bmad-core -p bmad-ui` verts (31 core lib incl. relecture `app_exit`, 90 ui dont `wordings_figes` + `arc_honnetete`) ; `cargo check --workspace` OK (aucune API publique changée — `W_FERMETURE`/`NoteBulle::Fermeture`/`NoteRelecture::Fermeture` ajoutés sans modifier l'existant).

## Plan Change Log

- 2026-12-22 — Audit matrice (step-03) : deux tâches de test ajoutées (EDGE-1, EDGE-2), aucune modification de l'intention ni du design — le code était conforme, la couverture de tests manquait.

## Review Triage Log

Revue thorough du 2026-12-22 — 4 lenses lancées comme sessions Bionic indépendantes (`blind-hunter` 17c2d7e2, `edge-case-hunter` 44574371, `verification-gap` 53ad092f, `intent-alignment` 5cc0e36b) ; diff `/tmp/bmad-ae2-partiel-shutdown-change.diff` relu contre la baseline `ac21cf3`. Une ligne par finding ; verdicts rendus après vérification ; patches appliqués par le sous-agent step-03 puis revérification complète (toute verte). Pas d'`intent_gap`/`bad_plan` → pas de loopback ; aucun defer.

| # | Finding (lens) | Verdict | Preuve → routage |
|---|---|---|---|
| 1 | L'assertion d'ordre `pos("message")` matche le message utilisateur, pas le partiel : `partiel → turn_abort` jamais réellement asserté (blind-hunter, edge-case-hunter) | medium | Vérifié — la première ligne `message` est le « salut » utilisateur ; la chaîne était vacue. → **patché** : `i_partiel` pinne LA ligne partiel (role assistant + partiel==true) dans les deux tests ; suites vertes |
| 2 | Critère d'acceptation EDGE-hang non testé : tous les stubs acquittent promptement ; retirer le wrapper `timeout(BORNE…)` ne ferait échouer aucun test ; branche atteignable (`requete.send().await` bloque avant le select! `'flux`, connect_timeout seul — un serveur muet sur les en-têtes tient le verrou en ignorant l'annulation) (verification-gap pré-vérifié, blind-hunter, intent-alignment) | medium | Preuve du lens + relecture du code confirmée. → **patché** : `shutdown_serveur_muet_fermeture_bornee` (stub signale puis stall 8 s ; `fini` < 3 s ; `session_end{app_exit}` présent) ; ROUGE prouvé sans wrapper, VERT après restauration |
| 3 | Écritures ledger après `session_end` sur chemins de dégradation/course : acquit tardif post-borne, fenêtre d'attente multi-sessions, invariant « verrou libre » vrai seulement à l'instant du `try_lock` (blind-hunter ×2, edge-case-hunter ×2, verification-gap) | low | Vérifié — chemin mono-session sûr (aucun await entre expiration de la borne et drop du runtime) ; l'inversion exige ≥2 sessions + récovery du serveur dans la fenêtre ; la perte du partiel à l'expiration de la borne est acceptée par l'intention gelée (« session_end quand même ») ; impact utilisateur ≈ nul (`relire_fil` position-indépendant). Correctif = drapeau de garde par écriture. → **rejeté** (low : improbable en usage courant ; correctif non direct) |
| 4 | « ■ Arrêter » en course avec `Quitter` étiquette le marqueur `app_exit` au lieu de `user` (blind-hunter, edge-case-hunter) | low | Vérifié — `arret_app` est un booléen par session posé avant l'annulation ; la course existe en principe mais l'app se ferme de toute façon et l'étiquette est défendable ; l'annulation normale est pinnée par les tests existants (« user »). Correctif = enum d'origine via le canal d'annulation (surface nouvelle). → **rejeté** (low, improbable ; correctif non direct) |
| 5 | Aucun test du diff ne pinne le marqueur « user » sous le code neuf (blind-hunter, intent-alignment) | false | `annulation_en_plin_flux` (integration.rs:323) + test de reprise (:1058) assertent `interrompu=="user"`, verts sur le code patché ; critère BUG-04 = « tests existants verts » |
| 6 | Consommateurs de `interrompu` hors `relire_fil` non audités (blind-hunter) | false | Grep workspace : lecteur unique = `relire_fil` (bmad-core) ; `resume_session`/Cloture clé sur `session_end` ; l'UI consomme via le mapping `NoteRelecture`. Rien à mettre à jour |
| 7 | Surface de réouverture testée seulement en relecture pure, pas de bout en bout (intent-alignment) | false | Chaîne du critère d'acceptation (marqueur → relire_fil → NoteRelecture → appliquer_relecture → NoteBulle → W_FERMETURE) couverte maillon par maillon (tests integration + chat.rs) ; la réouverture moteur consomme la même fonction pure ; aucun code non testé entre marqueur et note rendue |
| 8 | « Aucun diff de rendu UI » exagère : W_FERMETURE est une surface rendue ; bras de rendu Fermeture non testé directement (blind-hunter, intent-alignment) | low | Bras vérifié correct par lecture (`NoteBulle::Fermeture => W_FERMETURE`), présence obligatoire par le compilateur ; pas de harnais de test de rendu dans le repo (correctif non direct) → partiel test **rejeté**. Vérification visuelle COMPLÉTÉE le 2026-12-22 (2ᵉ passe à la demande de Gilles) : 1ʳᵉ passe bloquée par un bug du wrapper Bionic (« Invalid URL » sur tout appel MCP image/desktop — serveur MCP sain prouvé par instance stdio directe : capture xdg-desktop-portal + clics portail EIS en coordonnées globales). Relecture capturée et vérifiée : partiel intact + note FAINT W_FERMETURE rendue (capture jointe à la session) ; risque résiduel échu. Prémisse corrigée dans les Notes ; ledger fabriqué supprimé, app fermée |
| 9 | Partiel vide au shutdown : aucun marqueur `interrompu` persisté (blind-hunter) | false | Par design, identique au comportement d'annulation existant (`if !partiel.is_empty()` préexiste au correctif ; BUG-04 exige le même traitement) ; `session_end{raison:"app_exit"}` reste l'enregistrement typé ; rien reçu → rien visible à perdre |
| 10 | La matrice gelée n'a pas de ligne timeout (EDGE-hang seulement en AC) (blind-hunter) | false | Matrice gelée (humaine) ; aucun défaut de code nommé ; l'AC est le crochet opérant, désormais couvert par le test de la ligne 2 |
| 11 | Message d'assertion trompeur (test ledger) + newline final manquant (blind-hunter) | low | Correctif direct → **patché** : message réécrit pour nommer les trois scénarios ; newlines ajoutées (ledger.rs, ce plan) |
| 12 | Borne sérielle N×1 s par session non documentée (blind-hunter) | low | Correctif direct → **patché** : une ligne de doc sur `BORNE_ACQUIT_SHUTDOWN` |
| 13 | Cycle de vie du process vivant (Drop→Quitter→fini) asserté, non exercé (intent-alignment) | false | `main.rs` inchangé par ce diff ; garantie côté moteur (fini seulement après session_end écrits) pinnée par `shutdown_ecrire_session_end_avant_arret` existant (vert) ; nouveau comportement exercé via la même chaîne de commandes que Drop déclenche |

Revérification après patches (2026-12-22) : `cargo test -p bmad-engine` 4+22+22 verts (intégration 21→22, dont EDGE-hang) ; `cargo test -p bmad-core -p bmad-ui` verts (31 core lib, 90 ui) ; `cargo check --workspace` OK.

## Design Notes

- **Verrou par session plutôt qu'un compteur + poll :** la tâche `tour` détient un `tokio::sync::Mutex<()>` du début (après le garde `relache`) à la fin ; `shutdown` fait `try_lock` — échec = tour en vol Certain (le verrou est pris avant tout I/O réseau, donc « verrou libre ⇒ aucun token reçu ⇒ rien à écrire »). L'attente du verrou est une vraie attente async : le runtime current-thread continue de poller la tâche pendant ce temps (l'acquit s'écrit pendant que `shutdown` attend).
- **Borne anti-hang :** l'attente du verrou est enveloppée `tokio::time::timeout` (ordre de la seconde — l'annulation drop le TCP et acquitte au poll suivant ; une borne ne couvre qu'un pathology). Dépassée : `session_end` quand même — dégradation honnête vers le comportement actuel, jamais un hang de fermeture (le `Drop` de l'app attend `fini`).
- **Ordre ledger garanti :** partiel + `turn_abort` écrits par `acquitter_annulation` PENDANT que `shutdown` attend le verrou ; `session_end` après libération. Pas d'ordre à coordonner manuellement.
- **Marqueur :** `interrompu:"app_exit"` cohérent avec les `raison` de `session_end` (`app_exit`/`user`) ; décision Gilles option B — une note FAINT dédiée (`NoteRelecture`/`NoteBulle` + `W_FERMETURE`) complète le marqueur ; les wordings existants restent figés, on AJOUTE sans modifier.
- **Décision Gilles 2026-12-22 (option B) :** marqueur `app_exit` au ledger + nouvelle note FAINT « Réponse interrompue par la fermeture de l'app. » à la relecture — le plus clair pour l'utilisateur ; ajoute une 3ᵉ variante `NoteRelecture`/`NoteBulle` + wording + tests (au-delà du strict minimum du ticket, accepté).

## Verification

**Commands:**
- `cargo test -p bmad-engine --test integration shutdown_en_plin_stream` -- expected: ROUGE sans le correctif (BUG-03), VERT avec ; ledger relu : partiel avant `session_end`
- `cargo test -p bmad-engine` -- expected: suite moteur entière verte, dont `shutdown_ecrire_session_end_avant_arret`, `annulation_en_plin_flux`, `reprise_pendant_tour_vivant_annule_sans_contamination` (BUG-04)
- `cargo test -p bmad-core -p bmad-ui` -- expected: suites core (relecture `app_exit` → note fermeture) et ui (wordings figés + relecture) vertes
- `cargo check --workspace` -- expected: bmad-ui compile (aucune API publique changée)

**Manual checks (if no CLI):**
- Relecture des lignes du ledger du test d'arrêt réel (`--nocapture` ou dump) consignée en Notes : ordre `message{partiel}` → `turn_abort` → `session_end` (BUG-05).
- Revue visuelle AGENTS.md : NON APPLICABLE (BUG-05) — correctif moteur, aucun diff de rendu ; dit explicitement, jamais omis en silence.
