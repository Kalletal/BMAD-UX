---
title: 'Un tour moteur qui ne se fige ni ne meurt : annulation à tout pas, connexion bornée, session réutilisable'
type: feature
ticket: '1'
created: '2026-12-22'
status: built
baseline_revision: 'ec21e2d'
route: 'full'
route_source: 'auto'
risk: 'medium'
review: 'quick'
review_source: 'pinned'
lenses_ran: ['quick']
review_loop_iteration: 0
context:
  - bmad-engine/src/lib.rs
  - bmad-engine/tests/integration.rs
  - bmad-core/src/ledger.rs
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-boucle-outils-whitelist/arch-epic-boucle-outils-whitelist/arch-epic-boucle-outils-whitelist.md
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E08-REQ-22, E08-REQ-23, E08-REQ-24 · Invariants : INV-2 · OKR : aucun (okrs: []).

**Problem:** Trois correctifs fix-now de la rétro E06 sont encore vivants dans `bmad-engine/src/lib.rs` : EC-1 (le prologue `send(false)` de `tour()` écrase un `Annuler` traité avant le premier poll), AE-4 (`requete.send().await` sans enveloppe timeout ni `select!` annulation — un serveur muet après l'acceptation TCP fige le tour), AE-3 (l'attente est consommée avant l'ouverture du writer ; l'échec `ledger_inaccessible` tue la session à vie). Les branches VF-8/VF-3/VF-10 ne sont exercées nulle part.

**Approach:** Contrat arch-epic [ADOPTED] : AD-15 watch FRAIS par tour créé au spawn (plus aucun `send(false)` ; la session porte l'émetteur du tour courant ; pas de tour = no-op honnête), AD-16 enveloppe `tokio::time::timeout(timeout_s)` + `select!` annulation autour de chaque `requete.send()`, AD-17 attente réinjectée avec `texte_en_attente` pour que « Réessayer » rouvre le ledger puis écrive le message. Châssis hérité par S3 (boucle) et S4 (approbation).

## Boundaries & Constraints

**Always:** INV-2 (vivacité = handle ouverte — inchangée) · règle d'or E06 : le texte partiel ne disparaît jamais · sémantique d'acquit existante (`TourAnnule`, `turn_abort`, marqueur `arret_app`/`user`/`app_exit`) conservée à l'identique · shutdown borné `BORNE_ACQUIT_SHUTDOWN` conservé · envelope ledger `v:1` conservée · matrice d'intégration E06 existante (22 tests) reste verte.

**Never:** aucune boucle d'outils ni événement outil (S3) · aucune approbation (S4) · aucune modification de `bmad-ui` (glu = lane S2) · aucun ajout à `EngineEvent`/`EngineCommand`/`Details` (discipline additive testée en S3 ; `RequeteTour`/wire.rs intacts — requête chat byte-identique, discipline E07) · aucun retry automatique (INV-1) · ne pas toucher les companions, autres épopées ou conteneur de l'initiative.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| E08-REQ-22 | Annulation plein flux (régression) | `Annuler` en plein stream | `TourAnnule` + partiel conservé, `turn_abort` | Existant, verrouillé par test E06 |
| E08-REQ-22 | EC-1 : `Annuler` avant premier poll | `Envoyer`+`Annuler` dos-à-dos, stub nominal | `TourAnnule` partiel vide, `turn_abort{texte_recu:0}` ; sans fix : signal écrasé → `TourFini` | Signal jamais écrasé par construction |
| E08-REQ-22 | VF-8 : no-op honnête | `Annuler` session vivante sans tour, puis `Envoyer` | Aucun acquit fantôme, puis tour nominal | Pas d'émetteur = no-op |
| E08-REQ-22 | Aucun signal résiduel | Tour annulé/fini puis `Envoyer` suivant | Tour 2 nominal (watch frais par tour) | — |
| E08-REQ-23 | AE-4 : serveur muet en-têtes lents | Stub acceptant TCP puis muet, `timeout_s=1` | `TourErreur{Timeout}` ≈ timeout_s + `turn_error{cause:"timeout"}` | Timeout typé, jamais un hang |
| E08-REQ-23 | Annulation avant en-têtes | `Annuler` pendant la phase connexion | Acquit partiel vide (`texte_recu: 0`), réponse droppée | `select!` biased : annulation d'abord |
| E08-REQ-24 | AE-3 : retry succès | `_bmad-output/chat` saboté (fichier) → déposé → `Envoyer{None}` | `TourErreur{ledger_inaccessible}` puis réouverture + message en attente écrit, tour nominal | Attente réinjectée, session jamais morte |
| E08-REQ-24 | AE-3 : retry échec répétable | Sabotage maintenu, `Envoyer{None}` ×2 | `TourErreur{ledger_inaccessible}` à chaque tentative | Réinjecté à chaque échec |
| E08-REQ-24 | VF-10 : reprise fichier absent/corrompu | `reprise` sur id inexistant / fichier corrompu | Repli sans panne, historique rechargé, tour nominal | `lire_lignes` écarte les lignes corrompues |
| E08-REQ-23+24 | VF-3 : branches budget et modele_non_choisi | Message > budget 16 384 estimés / `modele:""` | `TourErreur{ErreurFlux{code:"budget"|"modele_non_choisi"}}` + `turn_error` | Quatre branches VF-3 toutes testées |

</frozen-after-approval>

## Code Map

- `bmad-engine/src/lib.rs` -- SEUL fichier moteur touché. `Session.annulation` (watch sender par session → émetteur du tour courant), `AttenteSession` (+`texte_en_attente`), `boucle_commandes` (branches `Envoyer` : watch frais au spawn ; `Annuler` : pose l'émetteur courant), `shutdown` + `relacher_ancien` (mêmes émetteurs, marqueurs inchangés), `tour()` (prologue `send(false)`+`subscribe()` supprimés — l.~693 ; enveloppe connexion autour de `requete.send()` — l.~745 ; garde RAII qui efface l'émetteur en sortie), `preparer_envoi` (échec d'ouverture : réinjection de l'attente + `TourErreur` — l.~542-576 ; chemin « Réessayer » après `ledger_inaccessible`).
- `bmad-engine/tests/integration.rs` -- harnais existant réutilisé tel quel : `stub()` (TcpListener SSE), `attendre()` (5 s), `configurer()` (timeout_s 3), `harnais(idle)`. Les 22 tests E06 doivent rester verts ; ~9 tests ajoutés (matrice ci-dessus).
- `bmad-core/src/ledger.rs` -- LECTURE SEULE : `Details::TurnAbort{texte_recu}` / `TurnError{cause,texte_recu}` pour les assertions ; `v:1`, kinds inchangés.
- arch-epic AD-15/AD-16/AD-17 [ADOPTED] -- contrat contraignant (watch par tour, enveloppe connexion, attente réinjectée) ; `shutdown_serveur_muet_fermeture_bornee` existant doit rester vert avec l'enveloppe (l'annulation biased gagne avant le timeout).

## Tasks & Acceptance

**Execution:**
- [x] `bmad-engine/src/lib.rs` -- AD-15 : `Session.annulation` → `Mutex<Option<watch::Sender<bool>>>` ; watch créé au spawn dans `boucle_commandes`, émetteur stocké sur la session ; `Annuler`/`shutdown`/`relacher_ancien` posent l'émetteur courant ; prologue `send(false)`+`subscribe()` de `tour()` supprimé (récepteur passé en paramètre) ; garde RAII effaçant l'émetteur en sortie de tour -- EC-1/VF-8/résiduels réglés par construction.
- [x] `bmad-engine/src/lib.rs` -- AD-16 : `requete.send()` enveloppé dans `tokio::time::timeout(timeout_s)` ET `select!` biased avec l'annulation ; timeout → `CauseEchec::Timeout` via `echouer` ; annulation avant en-têtes → `acquitter_annulation` partiel vide -- AE-4.
- [x] `bmad-engine/src/lib.rs` -- AD-17 : `AttenteSession.texte_en_attente` ; échec d'ouverture du writer → réinjection de l'attente (texte preserve) + `TourErreur{ledger_inaccessible}` ; `Envoyer{None}` sur session non ouverte avec attente en texte → rejeu du premier envoi (tour 1, tentative 1, message écrit) -- AE-3/VF-10.
- [x] `bmad-engine/tests/integration.rs` -- tests de la matrice I/O sur le stub existant : EC-1 dos-à-dos, VF-8 après tour fini, résiduel inter-tours, en-têtes lents (timeout typé), annulation avant en-têtes, retry succès/échec répétable, reprise absent/corrompu, branches budget + modele_non_choisi -- chaque test rouge sans le fix correspondant quand applicable.

**Acceptance Criteria:**
- E08-REQ-22: WHEN « Annuler » arrive à n'importe quel pas d'un tour, THEN le moteur shall acquitter par `TourAnnule` et écrire `turn_abort` avec le partiel préservé.
- E08-REQ-22: IF « Annuler » est traitée avant le premier poll du tour, THEN le signal shall rester efficace (acquit rendu).
- E08-REQ-22: IF la session n'a aucun tour en vol, THEN « Annuler » shall rester un no-op honnête — aucun acquit fantôme.
- E08-REQ-22: WHEN un tour se termine, THEN aucun signal d'annulation shall subsister entre deux tours.
- E08-REQ-23: WHEN le moteur envoie une requête, THEN la phase connexion shall être bornée par `timeout_s` et annulable.
- E08-REQ-23: IF la phase connexion dépasse `timeout_s`, THEN le moteur shall émettre `CauseEchec::Timeout` et tracer `turn_error`.
- E08-REQ-23: IF le tour est annulé avant les en-têtes, THEN l'acquit shall porter un partiel vide (`turn_abort`, zéro texte reçu).
- E08-REQ-24: IF l'ouverture du ledger échoue, THEN le moteur shall réinjecter l'attente et émettre `TourErreur{ledger_inaccessible}`.
- E08-REQ-24: WHEN « Réessayer » suit `ledger_inaccessible`, THEN le moteur shall réessayer l'ouverture puis écrire le message en attente.
- E08-REQ-24: WHEN la reprise tombe sur un fichier absent ou corrompu, THEN le moteur shall recharger l'historique par repli sans panne.

## Implementation Notes

- 2026-12-22 — AD-15/16/17 implémentés tels que planifiés, aucun écart de design. Surprises mineures :
  - `texte` (paramètre) : résolution du texte en attente faite au niveau fonction (peek sur l'attente) plutôt que dans le bloc `!deja_ouverte` — sinon conflit de move avec le `match texte` final.
  - `attente.reprise` cloné dans le `match` pour garder `attente` entier et pouvoir le réinjecter tel quel sur échec d'ouverture.
  - Résultat d'envoi en match imbriqué `Ok(Ok)/Ok(Err)/Err` (timeout enveloppe ≠ erreur reqwest).
- 2026-12-22 — Discrimination des tests vérifiée par `git stash` de `lib.rs` : 5 tests nouveaux sur 6 rouges sans le fix (EC-1, timeout connexion, annulation avant en-têtes, retry succès, retry échec) ; `annuler_session_vivante_sans_tour_puis_envoyer` (VF-8) vert dans les deux cas — verrou de contrat par design, pas un discriminant.
- 2026-12-22 — Matrice E06 intacte : 22/22 tests d'intégration existants verts + 4 unitaires + 22 gate ; `cargo build --workspace` propre. rustfmt non portail dans ce repo (non-conformité préexistante générale) — style suivant le code existant.
- 2026-12-22 — Revue visuelle AGENTS.md : S1 est moteur pur (`bmad-engine`), aucune surface rendue — dire explicitement au log de revue (pas de build d'app à capturer).
- 2026-12-22 — PATCH revue quick (findings 1-2, medium) : émetteur d'annulation désormais identifié par GÉNÉRATION (`annulation_tour: Mutex<Option<(u64, Sender)>>` + `generation_annulation`) ; la garde RAII n'efface que SON émetteur ; `annulation_pose()` traite un canal FERMÉ (tour remplacé) comme « pas de signal » — le tour remplacé se termine honnêtement (sémantique séquentielle E06 préservée via le verrou), jamais d'acquit fantôme. Finding 3 (low) : doc `relacher_ancien` alignée sur l'API réelle. Test de démonstration `second_envoyer_pendant_tour_pas_acquit_fantome` ; discrimination prouvée par deux mutations d'une ligne (garde inconditionnelle → rouge phase 2 ; canal fermé = annulation → rouge phase 1). Suite après patch : 59 tests verts (4 unit + 22 gate + 33 intégration), `cargo build --workspace` propre.

## Plan Change Log

## Review Triage Log

- 2026-12-22 — Passe quick (reviewer Bionic indépendant `0f4faec3`, modèle défaut appareil — règle AGENTS.md) : 4 findings ; verdicts medium / medium / low / false.
- Finding 1 — `bmad-engine/src/lib.rs` branche `Envoyer` + les deux `select!` d'annulation : un second `Envoyer` sur une session dont un tour est en vol écrase l'émetteur ; le drop de l'ancien émetteur ferme le canal et `changed()` résout `Err` — la branche biased tire comme sur une annulation → `TourAnnule` fantôme + `turn_abort{interrompu:"user"}` sans geste. Vérifié vrai (mécanisme relu dans le code) ; atteignable via la course « Réessayer » ×2 (fenêtre ~1 frame avant que `TourDemarre` ne mute la phase UI) et tout appelant direct — châssis hérité par S3/S4. Harm nommé : fausse trace ledger + événement UI fantôme (classe interdite par VF-8/E08-REQ-22). Verdict `medium`, route `patch`.
- Finding 2 — `GardeEmetteurAnnulation::drop` efface `annulation_tour` sans vérifier que c'est SON émetteur : dans l'enchaînement du finding 1, la sortie du tour 1 efface l'émetteur gen2 → tour 2 vivant incontrôlable (`Annuler`/`shutdown`/relâchement no-op). Verdict `medium`, route `patch`, même groupe que finding 1 (cause racine commune : écrasement sans garde de génération).
- Finding 3 — doc de `relacher_ancien` (:507) : « émettre `annulation.send(true)` » — API renommée par ce diff. Verdict `low`, route `patch` (correction directe ; discipline commentaire-gardé AD-19/AGG-7).
- Finding 4 — `texte_en_attente` écrasé par un second `Envoyer{Some}` échoué : verdict `false`. Réfutation : E08-REQ-24 exige la réinjection de l'attente ÉCHOUÉE avec SON texte (fait et testé) ; un `Envoyer{Some}` ultérieur est un geste neuf dont le texte devient l'attente courante (dernière intention non livrée) ; aucune exigence ne fait coexister deux textes en attente ; la règle d'or E06 protège le partiel assistant, pas les intentions utilisateur en file — et avant le diff les deux textes étaient perdus malgré tout.
- Groupes → routes : [1+2] `medium` → patch (garde de génération + « canal fermé ≠ annulation », test de démonstration ajouté) ; [3] `low` → patch (commentaire) ; [4] `false` → rejeté. Patch appliqué par le constructeur lui-même (implémentation directe, pas de sous-agent step-03 à réengager) ; vérification rejouée après patch.
- Revue visuelle (AGENTS.md 2026-12-17) : S1 = moteur pur `bmad-engine`, AUCUNE surface rendue ni animée — pas de build d'app ni de capture possible dans cette story ; vérification visuelle NON APPLICABLE, déclaré explicitement ici (jamais omis en silence). La preuve visuelle de rendu revient à S2 (glu UI : comportement observable inchangé à prouver par captures avant/après).

## Design Notes

- **Forme du watch par tour** : `Mutex<Option<watch::Sender<bool>>>` sur `Session`, posé synchronement dans la boucle de commandes AU traitement de `Envoyer` (avant le premier poll possible de la tâche — c'est ça qui ferme EC-1), effacé par une garde `Drop` en sortie de `tour()`. Pas d'epoch (AD-15 : le canal par tour supprime la classe des résiduels, plus simple qu'un compteur).
- **Enveloppe connexion** : le futur `requete.send()` est créé puis couru dans un `select! { biased; annulation.changed(), timeout(borne, send) }` — la branche annulation gagne toujours si les deux sont prêtes (shutdown en plein envoi reste acquitté vite, comme le test EDGE-hang existant l'exige). `connect_timeout` du builder conservé (couvre l'établissement TCP, sous-ensemble honnête).
- **Sémantique du « Réessayer » après `ledger_inaccessible`** : la première tentative n'écrit RIEN (échec avant création du handle) — le rejeu est donc un premier envoi complet : tour 1, tentative 1, un seul `message{user}`. Pas de duplication possible.

## Verification

**Commands:**
- `cargo test -p bmad-engine` -- expected: tous les tests verts (22 E06 existants + nouveaux E08) ; matrice étendue verte.
- `cargo build --workspace` -- expected: compilation propre (bmad-ui/bmad-core intacts, consommation inchangée).