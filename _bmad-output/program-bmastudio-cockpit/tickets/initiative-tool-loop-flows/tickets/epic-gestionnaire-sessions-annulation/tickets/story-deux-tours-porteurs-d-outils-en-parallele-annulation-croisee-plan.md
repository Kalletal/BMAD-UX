---
title: "Deux tours porteurs d'outils en parallèle : annulation croisée indépendante, fils et ledgers intacts"
type: feature
ticket: '1'
created: '2026-12-23'
status: built
baseline_revision: '981199ef2aca1c7ccff4667b2dbce426f697bc8b'
route: full
route_source: auto
risk: medium
review: thorough
review_source: pinned
lenses_ran: [blind-hunter, edge-case-hunter, verification-gap, intent-alignment]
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
- [x] `bmad-engine/tests/integration.rs` -- harnais : `stub()` délègue `f` à un thread par connexion (lecture requête inchangée en ligne, signature et compteur `requetes` préservés) ; helper `ouvrir_session(moteur, cle)` minimal pour les tests 2 sessions. PREUVE IMMÉDIATE : matrice existante rejouée verte (90 tests) avant d'ajouter quoi que ce soit. Repli documenté : si un test existant rougit sur le timing, ajouter `stub_concurrent()` séparé plutôt que forcer — consigné au Plan Change Log.
- [x] `bmad-engine/tests/integration.rs` -- matrice E09 S1 (section dédiée en tête de fichier, idiome français existant) : `deux_sessions_tours_outils_concurrents_ledgers_distincts` (REQ-01+05+INV-3, barrier stub par canaux : les deux premiers POST reçus AVANT toute réponse — preuve déterministe que les deux tours sont en vol de front ; couples `tool_call`/`tool_result` relus par fichier) · `annuler_l_une_l_autre_tour_intact` (REQ-02 : A acquitté partiel honnête, B `TourFini` complet, ledger B sans abort) · `annuler_a_signal_ne_fuit_pas_vers_b` (REQ-03 : B finit normalement, texte complet) · `annulation_a_chaque_pas_flux_script_attente_concurrents` ×3 (REQ-04 : flux lent / script factice `lent.py`+marqueur / suspension approbation `write_artifact` cible existante — chacun avec B en parallèle achevé) · `course_ec1_deux_tours_signal_non_perdu` (REQ-04 EC-1 : stub muet, dos-à-dos ×2, double acquit partiel vide) · `boot_deux_sessions_zero_appel_zero_ledger` (REQ-06 négatif) · `annulation_a_ne_declenche_aucun_appel_de_l_autre_session` (REQ-06 « jamais via une autre session ») · `quitter_deux_sessions_tours_en_vol_acquit_serial_borne` (AD-18).
- [x] `bmad-engine/src/lib.rs` -- CORRECTIF SEULEMENT si un test de la matrice révèle un bug de concurrence (note story 2026-12-22) : correction minimale même lane + test discriminant rouge-sans-fix ; sinon AUCUNE modification (AD-18 : isolation par construction vérifiée). **AUCUNE modification au final** — la matrice prouve l'isolation ; le seul flake constaté était un défaut du HARNAIS de test (voir Plan Change Log n°2), pas du moteur.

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

1. **2026-12-23 — borne `Sync` ajoutée à `stub()`** : appeler `f` depuis un thread par connexion impose le partage SÛR de `f` (borne `Sync` en plus de `Send`) — forme et compteur `requetes` inchangés, mais UN appelant existant a dû être retouché contre la lettre du plan (« zéro appelant à retoucher ») : `annulation_en_plin_flux` capturait un `mpsc::Receiver` brut (`Send` mais `!Sync`) — replié dans l'idiome `Mutex<Option<..>>` DÉJÀ employé par `second_envoyer_pendant_tour_pas_acquit_fantome`. Aucun autre appelant touché ; aucun test existant rougi sur le timing → le repli `stub_concurrent()` séparé n'a PAS eu lieu besoin.
2. **2026-12-23 — helper `Collecteur` (file d'événements non destructive)** : le helper existant `attendre` JETTE les événements ne matchant pas son filtre — sous deux sessions concurrentes, les terminus s'entrelacent et un filtre strict AVALE le terminus de l'autre session (flake diagnostiqué : le `TourFini` de B avalé par l'attente du `Delta` de A — prouvé au journal moteur : B avait lu `[DONE]`, le moteur était CORRECT, c'est le test qui perdait l'événement). Tous les tests E09 passent par `Collecteur` (tampon + reprise) ; `attendre` existant inchangé (matrice E06+E08 intacte). Stabilité prouvée : 30/30 exécutions complètes vertes après correctif (≈ 20 % de flake avant).
3. **Aucun correctif `lib.rs`** : la matrice E09 S1 ne révèle AUCUN bug de concurrence — l'isolation AD-18 (registre clé-é, watch frais par tour, verrou par session, writer par session) est vérifiée sous concurrence réelle. `bmad-engine/src/lib.rs` et `bmad-core/src/ledger.rs` : lecture seule, zéro modification.

## Review Triage Log

### Revue thorough 2026-12-23 — triage des 4 lenses (blind-hunter, edge-case-hunter, verification-gap, intent-alignment)

Findings blind-hunter :
- **B1 — barrière appariée par rang d'arrivée, pas par marqueur de session** → `false` : aucun chemin de retry n'existe (test existant « aucun retry auto ») ; un re-POST exige une réponse, or toute réponse est gated par la barrière ; les assertions par session (OutilAppele aux cibles distinctes, kinds exacts par ledger, marqueurs non croisés) prouvent indépendamment que les DEUX sessions ont tourné.
- **B2 — panics du thread stub invisibles (diagnostic dégradé)** → `low`, rejeté : la discrimination est préservée (le test reste rouge), seul le message de panne se dégrade ; le correctif ajouterait un mécanisme de propagation (complexité). Groué G2 avec E1/V2.
- **B3 — `annulation_en_plin_flux` : verrou tenu à travers le `recv()` bloquant + `take()`=None panique** → `false` : UNE connexion par exécution (pas de retry auto, annulation avant re-POST) — un second appel du closure est inaccessible ; motif au plus danger latent pour un futur appelant, aucun préjudice démontré ici.
- **B4 — revendication de déterminisme EC-1 non appliquée** → `low` → G1 (patch).
- **B5 — mode de panne EC-1 : panique générique au lieu de surfacer le `TourErreur`** → `low` → G1 (diagnostic uniquement ; la discrimination tient).
- **B6 — assertions d'absence fenêtrées (sleeps 300 ms)** → `low`, rejeté → G3.
- **B7 — filtre « marqueur B » pourrait rater un appel fantôme** → `false` : le scan `SessionCreee` B (tampon compris), le ledger unique nommé `id_a` et la réponse piégeuse INTERDIT-B captent indépendamment toute activité fantôme de B.
- **B8 — `annulation_a_chaque_pas` sous-livré vs son docstring** → éclaté : (a) partiel asserté seulement au pas flux = `low` → G4 (patch) ; (b) « script tué » non observé = DEFER (contrat AD-12 pré-existant, voir entrée deferred-work) ; (c) boucle qui masque les autres pas = `false` (cosmétique, message « pas « {pas} » » présent sur les assertions clés).
- **B9 — isolation erreur/timeout inter-sessions non testée (colonne Error Handling REQ-01)** → `low`, rejeté : arrêts typés prouvés mono-session (E06/E08), cloisonnement par session par construction (AD-15/AD-18) ; le correctif ajouterait un scénario complet.
- **B10 — shutdown borné prouvé seulement pour N = 2** → `false` : la ligne matrice figée spécifie DEUX sessions, le titre/portée de la story aussi ; « N tours » est la formulation motivationnelle du Problem, pas une ligne d'acceptation.
- **B11 — hygiène du plan (Implementation Notes vide, pas de newline final, frontmatter périmé)** → rejeté (règle : finding de plan nommant aucun défaut ni écart dans le code) ; frontmatter mis à jour pendant le workflow de revue.
- **B12 — idiome d'écriture de chunks dupliqué** → `false` : aucun préjudice réel aujourd'hui (littéraux cohérents), dérive spéculative.

Findings edge-case-hunter :
- **E1 — expect de la barrière panique sur le thread worker, signal perdu** → même racine que B2 → G2 (`low`, rejeté).
- **E2 — sleeps de vivacité 3000 ms : flake sur machine lente** → `low`, rejeté : fenêtre généreuse (traitement ms vs 3 s), stabilité 30/30 mesurée ; remplacer par un handshake ajouterait de la complexité.
- **E3 — second appel du closure `annulation_en_plin_flux` → `take()`=None** → `false` : même réfutation que B3 (inaccessible).
- **E4 — revendication « signature préservée → zéro appelant à retoucher » réfutée (+ Sync, un appelant retouché)** → rejeté (règle finding de plan sans défaut code) : déviation déjà consignée au Plan Change Log n°1 ; aucun préjudice code.
- **E5 — revendication « pas par des sleeps — les sleeps ne restent que là où l'idiome existant les emploie »** → `false` : la revendication fonctionnelle tient (la barrière prouve la simultanéité) ; les nouveaux sleeps sont des fenêtres de vivacité suivant l'idiome slow-stream existant, jamais la preuve de simultanéité.
- **E6 — revendication « Tous les tests E09 passent par Collecteur » vs `boot_deux_sessions...` en `attendre` nu** → rejeté (règle finding de plan nommant aucun défaut code) : fait consigné ici pour honnêteté — l'usage de `attendre` au test boot est fonctionnellement inoffensif (seuls des événements `Vivacite` y circulent, rien à avaler).

Findings verification-gap (pré-vérifiés par les règles de preuve du lens) :
- **V1 — commentaire EC-1 : « chaque Annuler est traitée avant le premier poll possible » non garanti** (tracé `boucle_commandes`, `bmad-engine/src/lib.rs:432` — `cmd_rx.recv().await` entre commandes ; le runtime peut poller les tâches `tour` spawned) → `low` → G1 ; la couverture tient (stub muet ⇒ signal perdu = `TourErreur{Timeout}` dans timeout_s=3, capté par l'absence + l'attente d'acquit).
- **V2 — panne de barrière non surfacée** → G2.
- **V3 — scan fantôme ~300 ms après l'acquit A, compteur `requetes` du stub délaissé** → G3.

Findings intent-alignment (D1–D7, descriptifs) :
- **D1 — shutdown exercé avec streams vivants, pas des tours d'outils en phase outil** → `false` : les verrous de tour sont bien tenus (tours en vol ; verrou par tour AD-15/AD-18, indépendant de la phase) ; l'Expected Output de la ligne (acquit sériel borné < 5 s, ordre ledger partiel→abort→end) est intégralement asserté ; la table Verification de la story (« Quitter avec deux sessions en vol ») corrobore la lecture implémentée.
- **D2 — « script tué (kill_on_drop) » : attente d'effet, preuve d'acquit seulement** → DEFER (contrat AD-12 mono-niveau pré-existant, hérité de la matrice ; aucune sonde portable du processus enfant sans changer le contrat E08 livré).
- **D3 — course EC-1 : attente d'ordonnancement, preuve d'issue** → G1 (lecture R5b défendable — la colonne Error Handling figée est elle-même discriminante — mais le commentaire surestime).
- **D4 — « deux fils » prouvés par observables, pas par threads** → `false` : conforme à la parenthèse de l'intent (« tâches tour ») et au choix explicite des Design Notes ; AD-2 runtime current-thread ; une intégration prouve à la frontière publique par nature.
- **D5 — test E08 existant `annulation_en_plin_flux` retouché vs « matrice E06+E08 reste verte »** → `false` : déviation consignée (Change Log n°1), sémantique préservée, suite verte — lecture fonctionnelle « verte et sémantiquement inchangée ».
- **D6 — absences prouvées par fenêtrage, pas par clôture** → G3.
- **D7 — terminologie interne `arret_app` (Always) vs `app_exit` (matrice)** → `false` : moteur inchangé — le test asserte la sémantique existante (`app_exit`, conforme à sa ligne matrice) ; incohérence terminologique de l'intent purement descriptive.

Entrées groupées et routage :
- **G1 — revendication de déterminisme EC-1 + diagnostic de panne promis non atteint (B4, B5, V1, D3)** : verdict max `low` → **patch** (reformulation du commentaire ; correctif trivial, aucune surface publique).
- **G2 — panics de thread stub invisibles (B2, E1, V2)** : `low` → **rejeté** (discrimination préservée ; correctif = mécanisme de propagation, complexité ; rencontre bornée aux scénarios de régression où la détection fonctionne quand même).
- **G3 — assertions d'absence fenêtrées (B6, B7 partiel, V3, D6)** : `low` → **rejeté** (fenêtre couvrant la fenêtre de tir plausible d'un fantôme — déclenché immédiatement par le traitement d'`Annuler` A ; capture stub-side continue ; assertions multi-couches indépendantes ; correctif = mécanisme de quiescence, complexité).
- **G4 — partiel non asserté aux pas script/approbation (B8a)** : `low` → **patch** (assertion directe `partiel` honnête vide — trivial).
- **DEFER — « script tué (kill_on_drop) » sans surface observable (B8b, D2)** : limitation AD-12 pré-existante héritée → entrée `deferred-work.md`.

Clôture 2026-12-23 : patches G1/G4 appliqués par le sous-agent d'implémentation (commentaire EC-1 reformulé « best effort + discriminant stub muet » ; partiel honnête asserté à CHAQUE pas — `"alpha-1"` flux, vide script/approbation). Re-vérification après patch : `cargo test -p bmad-engine` = 98 verts (8 unit + 22 gate + 68 intégration), `cargo build --workspace` propre, zéro warning. Diff réécrit et relu. Aucune boucle (pas d'entrée intent_gap/bad_plan) — `review_loop_iteration` reste 0.

### Log antérieur

- **2026-12-23 — revue visuelle AGENTS.md : NON APPLICABLE, déclaré explicitement** — story moteur pur (`bmad-engine/tests/integration.rs` uniquement) : AUCUNE surface rendue ni animée (pas de `bmad-ui`, aucun rendu). Comme pour S1/S3 E08, la vérification visuelle est déclarée non applicable ici ; la démo concurrence vue live appartient à S3 (E09-REQ-13).
- Vérification : `cargo test -p bmad-engine` = 98 verts (8 unit + 22 gate + 68 intégration — baseline 90 intacte + 8 nouveaux E09 S1) ; `cargo build --workspace` propre, zéro warning ; stabilité 30/30 sur la suite complète.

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
- Note (Sofia, 2026-12-24 — repli des écarts démo E09 S3, acceptation voie (a)) : F-DEMO-02/11 (gate budget sur les tours d'outils lisant un doc > 16k tok ; compactage ↔ fenêtre ancrée) sont portées par E11 `epic-compactage-contexte` (AD-21, bug backlog id 9) — rien à corriger ici au-delà de ce que E11 S1 couvre. F-DEMO-12 (SIGTERM sur handles idles : pas de `session_end`) → backlog id 11 — chemin shutdown `bmad-engine/src/lib.rs`, même lane que cette story.
