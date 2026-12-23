---
title: "Deux tours porteurs d'outils en parallèle : annulation croisée indépendante, fils et ledgers intacts"
type: feature
ticket: '1'
created: '2026-12-23'
status: ready-for-dev
baseline_revision: '981199ef2aca1c7ccff4667b2dbce426f697bc8b'
route: full
route_source: auto
risk: medium
review: thorough
review_source: pinned
lenses_ran: []
review_loop_iteration: 0
context:
  - bmad-engine/src/lib.rs
  - bmad-engine/tests/integration.rs
  - bmad-core/src/ledger.rs
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-boucle-outils-whitelist/arch-epic-boucle-outils-whitelist/arch-epic-boucle-outils-whitelist.md
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E09-REQ-01, E09-REQ-02, E09-REQ-03, E09-REQ-04, E09-REQ-05, E09-REQ-06 · Invariants : INV-1, INV-3 · OKR : aucun (`okrs: []`).

**Problem:** La machinerie E08 (annulation par tour AD-15, boucle bornée AD-9, registre clé-é AD-18) est prouvée MONO-session. Rien ne prouve que deux tours porteurs d'outils concurrents restent indépendants : pas de signal qui fuit, pas de course EC-1 perdue sous concurrence, pas de contamination de ledger, shutdown borné avec N tours en vol.

**Approach:** Étendre le harnais stub existant (connexions concurrentes) et ajouter la matrice d'intégration E09 S1 : deux sessions aux tours d'outils de front, annulation croisée à chaque pas, course EC-1 sous concurrence, zéro appel implicite, shutdown borné. Correctif moteur uniquement si la concurrence révèle un bug — même lane `lib.rs` (note story 2026-12-22), chacun gardé par test discriminant.

## Boundaries & Constraints

**Always:** INV-1 (la concurrence ne crée aucun appel implicite — seul un geste lance) · INV-3 (chaque session écrit SON ledger JSONL sous `_bmad-output/chat/`) · règle d'or E06 : le partiel ne disparaît jamais · sémantique d'acquit inchangée (`TourAnnule`, `turn_abort`, marqueur `arret_app`/`user`) · shutdown sériel borné sous concurrence — pire cas N × 1 s par session (AD-18), aucun hang · matrice E06+E08 existante reste verte (baseline `cargo test -p bmad-engine` = 90 : 8 unit + 22 gate + 60 intégration) · envelope ledger `v:1` · watch frais par tour AD-15 non redesigné.

**Never:** aucune modification `bmad-ui` (S2 possède `rail.rs`/`EtatSessions` à N) · aucune démo hitl (S3) · aucun chemin d'exécution neuf ni dupliqué — les tours concurrents passent par la boucle E08 telle quelle (REQ-05) · aucun redesign moteur (AD-18 : « généralisation sans redesign moteur attendu ») · aucune nouvelle dépendance · ne pas toucher les autres épopées, le conteneur de l'initiative ni les companions ; le plan vit dans `story-<slug>-plan.md` ; la mise à jour de statut du store fait partie du commit.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| E09-REQ-01 | Deux tours d'outils concurrents (barrier stub : les deux POST reçus avant toute réponse) | `Envoyer` A + `Envoyer` B, marqueurs corps distincts | Deux fils (tâches tour) et deux ledgers DISTINCTS ; chaque tour mène jusqu'à son arrêt typé ; exactement 2 JSONL sous `_bmad-output/chat/` | Arrêt typé si borne/serveur — jamais un hang |
| E09-REQ-05 | Mêmes tours portant `tool_calls` | Frames `tool_calls` pour A et B | Boucle E08 par session ; `tool_call`/`tool_result` corrélés `{tour,appel}` AU ledger de CHAQUE session | — |
| INV-3 | Relecture des deux ledgers après les tours | `lire_ledger` (équivalent `cat`+jq) | Chaque fichier ne porte que les lignes de sa session (session_start, messages marqueurs, tools) | — |
| E09-REQ-02 | « Annuler » sur A pendant que B tourne son tour d'outils | `Annuler` A plein flux partiel | A : `TourAnnule` + `turn_abort` partiel honnête ; B : `TourFini`, fil et ledger intacts, AUCUN abort | — |
| E09-REQ-03 | Annulation posée sur A pendant que B streame | `Annuler` A | Aucun signal sur B — le tour de B finit NORMALEMENT (texte complet) | Signal cloisonné par session par construction |
| E09-REQ-04 | « Annuler » à CHAQUE pas du tour concurrent : flux / script / attente approbation | A streamé lentement / script factice qui dort / `ApprobationRequise` suspendu, B en parallèle | Annulation efficace à tout pas + partiel honnête ; script tué (`kill_on_drop`) ; `tool_result{annule}` tracé, fichier INTACT ; B achevé | Acquit borné, jamais un hang |
| E09-REQ-04 | Course EC-1 : « Annuler » AVANT le premier poll des DEUX tours concurrents | `Envoyer`×2 + `Annuler`×2 dos-à-dos, stub muet | Signal non perdu : `TourAnnule` partiel vide ×2, `turn_abort{texte_recu:0}` ×2 | Discriminant : signal perdu → `TourErreur{Timeout}` au lieu d'acquit |
| E09-REQ-06 | Boot + `OuvrirSession` ×2 sans aucun geste | `Souscrire` ×2 | Zéro requête modèle par session ; zéro ledger nouveau ; vivacité vide ×2 | — |
| E09-REQ-06 | A tourne, B ouverte sans geste ; « Annuler » A | `Annuler` A | Zéro POST au marqueur B ; aucun ledger B — seul un geste lance, jamais via une autre session | — |
| AD-18 | `Quitter` avec DEUX sessions en vol (tours d'outils, streams vivants) | `Quitter` | Acquit sériel borné : `fini` < 5 s (pire cas 2 × 1 s + marge) ; par ledger ordre partiel → `turn_abort` → `session_end{app_exit}` | Aucun hang — dégradation honnête |
</frozen-after-approval>

## Code Map

- `bmad-engine/tests/integration.rs` -- SEUL fichier étendu. `stub()` (l.78) : appelle `f` EN LIGNE dans la boucle d'acceptation → une connexion bloquante sérialise les suivantes ; passer `f` par thread par connexion (signature inchangée) — un stub sériel ne peut pas prouver la simultanéité honnêtement. Réutilisés TELS QUELS : `reponse_200` (l.127, `connection: close`), `frames_sse`, `reponse_tool_calls`/`data_tool_call` (l.1579/1595), `reponse_texte`, `harnais_avec` (l.1611), `kinds` (l.1623), `attendre` (l.50, fenêtre 5 s), `lire_ledger` (moteur, l.1378). Idiom 2 sessions déjà posé par `shutdown_deux_sessions_partiel_de_la_streamee_seul` (l.594) : `OuvrirSession` inline + discrimination stub par marqueur du corps (« salut-rapide »/« salut-lent »). Idiom annulation plein script : `annulation_en_plein_script_acquit_borne` (l.2519, marqueur fichier avant sommeil, attente ≤ 20 s). Idiom approbation : `approbation_annulee_acquit_partiel_et_resultat_annule` (l.1982).
- `bmad-engine/src/lib.rs` -- LECTURE SEULE sauf correctif si la concurrence révèle un bug (même lane, note story). Ancres vérifiées : `Registre` clé-é (l.324), watch frais par tour + génération (l.286, l.472), `Annuler` pose l'émetteur de la session visée (l.479), `shutdown` sériel borné `BORNE_ACQUIT_SHUTDOWN` (l.518, l.62), `annulation_pose` canal fermé ≠ annulation (l.1276), garde RAII génération-pinnée (l.1262).
- `bmad-core/src/ledger.rs` -- LECTURE SEULE : `Details::TurnAbort/TurnError/ToolCall/ToolResult`, `v:1` — assertions de relecture.
- arch-epic AD-15 (watch par tour), AD-18 (clés seules, garantie N sessions construite en E08), AD-5 (vivacité seule source) [ADOPTED] -- contrat contraignant ; plans continuité : S1 E08 (`story-un-tour-…-plan.md`, garde de génération revue quick) et S3 E08 (`story-boucle-d-outils-…-plan.md`, harnais outils + corrélation ledger).

## Tasks & Acceptance

**Execution:**
- [ ] `bmad-engine/tests/integration.rs` -- harnais : `stub()` délègue `f` à un thread par connexion (lecture requête inchangée en ligne, signature et compteur `requetes` préservés) ; helper `ouvrir_session(moteur, cle)` minimal pour les tests 2 sessions. PREUVE IMMÉDIATE : matrice existante rejouée verte (90 tests) avant d'ajouter quoi que ce soit. Repli documenté : si un test existant rougit sur le timing, ajouter `stub_concurrent()` séparé plutôt que forcer — consigné au Plan Change Log.
- [ ] `bmad-engine/tests/integration.rs` -- matrice E09 S1 (section dédiée en tête de fichier, idiome français existant) : `deux_sessions_tours_outils_concurrents_ledgers_distincts` (REQ-01+05+INV-3, barrier stub par canaux : les deux premiers POST reçus AVANT toute réponse — preuve déterministe que les deux tours sont en vol de front ; couples `tool_call`/`tool_result` relus par fichier) · `annuler_l_une_l_autre_tour_intact` (REQ-02 : A acquitté partiel honnête, B `TourFini` complet, ledger B sans abort) · `annuler_a_signal_ne_fuit_pas_vers_b` (REQ-03 : B finit normalement, texte complet) · `annulation_a_chaque_pas_flux_script_attente_concurrents` ×3 (REQ-04 : flux lent / script factice `lent.py`+marqueur / suspension approbation `write_artifact` cible existante — chacun avec B en parallèle achevé) · `course_ec1_deux_tours_signal_non_perdu` (REQ-04 EC-1 : stub muet, dos-à-dos ×2, double acquit partiel vide) · `boot_deux_sessions_zero_appel_zero_ledger` (REQ-06 négatif) · `annulation_a_ne_declenche_aucun_appel_de_l_autre_session` (REQ-06 « jamais via une autre session ») · `quitter_deux_sessions_tours_en_vol_acquit_serial_borne` (AD-18).
- [ ] `bmad-engine/src/lib.rs` -- CORRECTIF SEULEMENT si un test de la matrice révèle un bug de concurrence (note story 2026-12-22) : correction minimale même lane + test discriminant rouge-sans-fix ; sinon AUCUNE modification (AD-18 : isolation par construction vérifiée).

**Acceptance Criteria:**
- E09-REQ-01: WHEN Gilles lance deux sessions, THEN le moteur shall les exécuter en concurrence — chacune avec son contexte, son historique et son ledger JSONL séparés.
- E09-REQ-02: WHEN l'une des sessions concurrentes est annulée, THEN le moteur shall laisser l'autre tourner — son tour, son fil et son ledger intacts.
- E09-REQ-03: WHEN « Annuler » vise une session, THEN le moteur shall poser le signal d'annulation sur le tour courant de cette seule session.
- E09-REQ-03: IF une session est annulée, THEN le moteur shall poser aucun signal d'annulation sur une autre session.
- E09-REQ-04: WHEN deux sessions tournent en parallèle, THEN chaque annulation shall rester efficace à tout pas de son tour — avec partiel honnête.
- E09-REQ-04: IF « Annuler » précède le premier poll d'un tour concurrent, THEN le moteur shall ne pas perdre le signal — l'acquit reste efficace.
- E09-REQ-05: WHEN une session concurrente exécute un tour porteur d'outils, THEN le moteur shall le mener par la boucle E08 — aucun chemin neuf ni dupliqué.
- E09-REQ-06: IF aucun geste explicite n'a lancé une session, THEN le moteur shall lancer aucun appel modèle pour cette session.
- E09-REQ-06: WHEN deux sessions tournent, THEN le moteur shall lancer aucun appel d'une session vers l'autre — seul un geste lance.

## Implementation Notes

## Plan Change Log

## Review Triage Log

## Design Notes

- **Stub concurrent par thread/connexion** : la boucle d'acceptation lit la requête en ligne (timeout 5 s inchangé) puis spawn `f` — le lecteur continue d'accepter la connexion suivante sans attendre. Signature de `stub()` préservée → zéro appelant à retoucher ; un panic de `f` ne tue plus que SA connexion (strictement plus robuste). La simultanéité des tests est prouvée par BARRIÈRE (canaux `mpsc` : le stub retient la première réponse de chaque session jusqu'à RECEVOIR les deux premiers POST), pas par des sleeps — les sleeps ne restent que là où l'idiome existant les emploie (script marker ≤ 20 s, acquits).
- **Discrimination par marqueur de corps** : chaque session envoie un texte utilisateur marqueur (« alpha-… »/« beta-… ») ; le stub dispatche sur `corps.contains(marqueur)` — idiom `shutdown_deux_sessions` existant. Les re-POSTs portent aussi le marqueur (historique), la discrimination tient à chaque appel interne.
- **« Fil » = tâche autonome** : AD-2 runtime current-thread + AD-18 « chaque tour = tâche autonome » — pas de thread OS par session. La preuve observable d'« intact » est le terminus typé (acquit/`TourFini`) + le ledger complet de l'autre session, pas un compteur de threads ; c'est ce que la matrice asserte.
- **EC-1 déterministe** : stub muet (TCP accepté, aucune en-tête) — si le signal se perdait, les tours tomberaient en `TourErreur{Timeout}` (timeout_s=3) au lieu d'acquitter : le test est discriminant par construction, pas par chance d'ordonnancement.
- **Zéro modification attendue de `lib.rs`** : AD-18 garantit l'isolation par construction (registre clé-é, watch par tour, verrou par session, writer par session) ; la story PROUVE sous concurrence. Un correctif n'entre que si un test rougit — avec son test discriminant.

## Verification

**Commands:**
- `cargo test -p bmad-engine` -- expected: baseline 90 tests TOUS verts (matrice E06+E08 intacte) + nouveaux tests E09 S1 verts ; zéro warning.
- `cargo build --workspace` -- expected: compilation propre.
- Relecture ledger brute : les tests assertent via `lire_ledger` (équivalent `cat` + jq, INV-3) — deux fichiers JSONL distincts, lignes cloisonnées par session.

**Manual checks:**
- Revue visuelle AGENTS.md : story moteur pur (`bmad-engine`) — AUCUNE surface rendue ni animée ; vérification visuelle NON APPLICABLE, déclaré explicitement au log de revue (jamais omis en silence), comme pour S1/S3 E08. La démo concurrence vue live appartient à S3 (E09-REQ-13).