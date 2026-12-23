---
title: 'Panneau Sessions honnête à N : dots par preuve, rescan et reprise par clé, chat lié à sa session'
type: feature
ticket: '2'
created: '2026-12-23'
status: ready-for-dev
baseline_revision: '' # capturé au step-03 avant tout changement de code
route: 'full'
route_source: 'auto'
risk: 'medium'
review: 'thorough'
review_source: 'pinned'
lenses_ran: []
review_loop_iteration: 0
context:
  - bmad-ui/src/rail.rs
  - bmad-ui/src/chat.rs
  - bmad-ui/src/main.rs
  - bmad-ui/src/pont.rs
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-boucle-outils-whitelist/arch-epic-boucle-outils-whitelist/arch-epic-boucle-outils-whitelist.md
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/EXPERIENCE.md
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/ux-epic-chat-natif/EXPERIENCE.md
  - _bmad-output/prototypes/bmad-studio/DESIGN.md
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E09-REQ-07, E09-REQ-08, E09-REQ-09, E09-REQ-10, E09-REQ-11, E09-REQ-12 · Invariants : INV-1, INV-2, INV-3 · OKR : aucun (okrs: []).

**Problem:** L'état affiché ne tient qu'UNE session vivante : `EtatSessions.vivante: Option<String>` (clé pilote unique) et toute la glu route sur `chat::SESSION_CLE = "principale"` — dots, badge, astuce boolean, rescan, reprise et chat ne peuvent pas distinguer deux sessions ; le moteur, lui, tient déjà N sessions en clés seules (AD-18). Le panneau ment par construction dès la deuxième session vivante.

**Approach:** Généralisation UI sans redesign moteur (AD-18) : `EtatSessions` porte N entrées `SessionVivante { cle, id }` alimentées PAR PREUVE (`SessionCreee`/`Vivacite` uniquement — INV-2) ; chaque dot lit sa propre clé ; `astuce_sessions(n)` pure au wording figé V9 ; rescan par clé d'événement (AI-6) ; la reprise lie la ligne à SA clé (l'id de sa ledger) ; le panneau chat porte sa clé (commandes + filtre d'événements — V8 généralisée). Glu généralisée dans `pont.rs`/`rail.rs`, call sites gardés par tests (AD-19).

## Boundaries & Constraints

**Always:** INV-1 (zéro token : `OuvrirSession` et la relecture ne créent rien ; ligne vivante = ZÉRO appel moteur) · INV-2 (dot/badge/compte = handles ouverts seulement, seule source les événements moteur ; JAMAIS de décrément optimiste) · INV-3 (la reprise relit le ledger sur disque) · vocabulaire des dots E06 + wordings figés K0–K4 + contrat chat E06 (règle d'or `chat::appliquer` inchangé, géométrie 720 × min(600, 84 vh)) + pile Esc E03 gelés · wording V9 figé f(0)/f(1)/f(N≥2), sans queue, sans plafond, séparateur `miles` · AD-19 : retirer/inverser un bras de la glu doit rendre la suite rouge · `bmad-engine` en LECTURE SEULE (lane S1 parallèle) · matrice E06/S1 moteur verte.

**Never:** aucune modification `bmad-engine` (S1 possède ce lane — commit.parallel à ce plan) · aucun nouveau geste chat (« nouvelle conversation » panneau ouvert garde la sémantique CONTINUE E06 — le geste deux-neuves-conversations simultanées appartient à S3/Sofia) · aucun ajout `EngineEvent`/`EngineCommand` · aucun token neuf · pas d'annulation groupée ni vues parallèles (P6/INIT-06) · pas de scroll Sessions au-delà du viewport (dette AI-8 différée) · ne pas toucher les autres épopées, le conteneur, les companions ni les fichiers ticket.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| E09-REQ-07 | Deux clés vivantes injectées | `SessionCreee{K_A,I_A}` + `SessionCreee{K_B,I_B}` au pompage | Les deux lignes suivies par clé ; plus de clé pilote dans l'état | — |
| E09-REQ-08 | A vivante, B non | `vivantes = [{K_A,I_A}]` | Seul le dot de la ligne A s'allume ; B garde vert/FAINT selon ledger — chaque dot lit sa clé | — |
| E09-REQ-08/09 | Annulation de A, B vivante | `TourAnnule{K_A}` puis `Vivacite{[K_B]}` | A s'éteint SUR PREUVE (retrait de clé) ; B reste allumé ; badge = 1 ; rescan levé | Jamais de décrément avant preuve |
| E09-REQ-09 | Lecture du rail | N vivantes injectées | Dot rail pulsé ⇔ N≥1 + astuce = même état que le panneau (source unique) | — |
| E09-REQ-09 V9 | N=0, panneau non vide | `astuce_sessions(0)` | « Sessions · aucune session en cours » ; dot FAINT — jamais « 0 session » | — |
| E09-REQ-09 V9 | N=1 ; N=3 ; N=47 ; N=1024 | `astuce_sessions(n)` | « 1 session en cours » / « {N} sessions en cours » — nombre tel quel, pas de plafond, aucune queue | — |
| E09-REQ-10 | `TourAnnule`/`TourErreur`/`TourFini` (quelle clé) | Événements au prédicat | `predicat_rescan` = true — comptes non périmés (AI-6) ; `SessionCreee` toute clé aussi | — |
| E09-REQ-10 | Relâchement d'une clé | `Vivacite` sans la clé | Entrée retirée → rescan imposé (E5/Q1a par clé) ; snapshot portant la clé = conservé, jamais réinstallé | — |
| E09-REQ-11 | Reprise ligne B, A vivante | Clic ligne B (ledger mort) | `OuvrirSession{session: I_B, reprise: Some(I_B)}` — SA clé, JAMAIS le fil de A ; relecture = B | — |
| E09-REQ-12 | Événements de B, chat de A ouvert | `Delta`/`TourDemarre`/`ApprobationRequise{K_B}` | Zéro effet sur le panneau de A (bulles/phase/bandeau) ; les siens s'appliquent | Test négatif |
| AD-19 | Bras retiré/inversé | Mutation d'un call site de la glu | La suite devient rouge — preuve négative consignée | — |

</frozen-after-approval>

## Code Map

- `bmad-ui/src/rail.rs` -- `EtatSessions` (l.865-879 : `vivante: Option<String>` → `vivantes: Vec<SessionVivante>` + struct `SessionVivante { cle, id }`) ; `statut_session` (l.386-394 : lit la liste, id de la ligne) ; `astuce_sessions` (l.467-474 : `bool → n: usize`, `String`, `miles`) ; `mapping_evenement_vivante`+`VivanteApres` (l.~2255-2290) → `maj_vivantes(&mut Vec<SessionVivante>, &EngineEvent) -> bool` (true = retrait) ; `predicat_rescan` (l.2296 : paramètre clé supprimé, `SessionCreee` toute clé) ; `dispatch_clic_ligne` (l.~2310-2327) → `decision_clic_ligne(vivantes, id, agent, modele) -> DecisionClicLigne { Rouvrir{cle} | Reprendre{cle, commande} }` ; peinture : dot rail (l.~721-735 pulsé ⇔ `!vivantes.is_empty()`), tooltip (l.~766-779 `astuce_sessions(vivantes.len())`), `peindre_lignes_sessions` (l.1046-1142 : dots + `vivante_live` via nouvelle signature) ; `rescanner_ledgers` (l.497-530) INCHANGÉ ; tests `tests_glue_pures` (l.2328-2523) + `astuce_sessions_honnete_sans_chiffre_invente` (l.1803-1810) généralisés.
- `bmad-ui/src/pont.rs` -- `EtatPompage.vivante` → `vivantes: &mut Vec<rail::SessionVivante>` (l.~110-120) ; `pomper_evenements` (l.124-158 : `maj_vivantes` → rescan si retrait, `predicat_rescan(event)` sans clé) ; `traduire_gestes_chat` (l.54-107 : `chat.session_cle` au lieu de `SESSION_CLE` ; chat `None` → ZÉRO commande) ; `tests_pont` (l.160-420) généralisés + cas N.
- `bmad-ui/src/chat.rs` -- `SESSION_CLE` (l.20 : doc = clé des NOUVELLES conversations, plus « clé unique ») ; `EtatChat::nouveau` (l.248 : paramètre `session_cle`) ; `appliquer` (l.346-448) INCHANGÉ (déjà filtré par `etat.session_cle` — REQ-12) ; `appliquer_relecture` (l.321-342) INCHANGÉ ; test `correlation_session` (l.1576-1584) étendu (`ApprobationRequise` croisée — V8) ; ~15 call sites de `nouveau` en tests (paramètre ajouté).
- `bmad-ui/src/main.rs` -- pompage (l.693-709 : borrow `&mut self.sessions.vivantes`) ; `agent_choisi` (l.1061-1090 : `nouveau(…, SESSION_CLE)` — sémantique CONTINUE E06 conservée) ; clic ligne (l.1095-1158 : via `decision_clic_ligne` — `Rouvrir` : si le panneau est lié ailleurs, relecture + `session_creee` sur preuve, sinon simple réouverture ; `Reprendre` : relecture + commande + liaison) ; bloc rescan (l.717-729) INCHANGÉ ; champ `App.sessions` (l.543) inchangé.
- `bmad-engine/src/lib.rs` -- LECTURE SEULE : tout `EngineEvent` porte `session: String` (clé de panneau) ; `Vivacite` porte les CLÉS ouvertes ; handles : naissance premier `Envoyer` (`SessionCreee{session, id}` + `Vivacite`), mort sur `Quitter` ou remplacement `reprise` (`relacher_ancien` → `session_end{raison:"user"}` + `Vivacite`) — les deux publient `Vivacite` ; lane S1 parallèle (commit `cd6454f` : plan S1 ready-for-dev).
- Contrats -- arch-epic AD-18 (généralisation UI sans redesign moteur) + AD-19 (glu testable, call sites gardés) [ADOPTED] ; EXPERIENCE surfaces-p4 § « Sessions vivantes à N » (V9 : `astuce_sessions(n)` pure, compte = handles ouverts, pas de plafond) ; EXPERIENCE chat-natif § « Sessions honnêtes en P3 » (dot = handle ouverte, relâchement Q1a) ; DESIGN.md tokens en lecture seule.

## Tasks & Acceptance

**Execution:**
- [ ] `bmad-ui/src/rail.rs` -- état + décisions pures à N : `SessionVivante`, `vivantes`, `statut_session` par liste, `astuce_sessions(n)` V9, `maj_vivantes` (retrait → bool), `predicat_rescan` sans clé pilote, `decision_clic_ligne` ; peinture (dot rail, tooltip, dots de lignes) depuis `vivantes` ; tests des matrices REQ-07/08/09/10/11 (dont relecture ledger B sur fixtures temp — idiom `rescanner_ledgers_comptes_frais_partiel_et_erreur`).
- [ ] `bmad-ui/src/pont.rs` -- pompage par clé d'événement (`maj_vivantes` + rescan retrait + `predicat_rescan`) ; gestes traduits avec LA clé du panneau (ZÉRO commande chat fermé) ; tests call site : deux clés vivantes, annulation n'éteint que le sien, aucun événement croisé au panneau, commandes à la clé du panneau.
- [ ] `bmad-ui/src/chat.rs` -- `nouveau(…, session_cle)` ; doc `SESSION_CLE` = clé des nouvelles conversations ; test corrélation étendu à l'approbation croisée (V8 : le bandeau appartient à la session qui l'a émis).
- [ ] `bmad-ui/src/main.rs` -- câblage : borrow `vivantes` au pompage ; clic ligne via `decision_clic_ligne` + relecture/liaison du panneau (ligne vivante déjà liée = simple réouverture, E06 conservatif) ; `agent_choisi` inchangé hors signature.
- [ ] Tests -- preuve négative par mutation (chaque mutation restaurée) : retirer l'appel `maj_vivantes` du pompage ; retirer le flag rescan du retrait ; inverser la clé de `decision_clic_ligne` (`reprise: None` ou id d'une autre ligne) ; figer `SESSION_CLE` au lieu de la clé du panneau dans `traduire_gestes_chat` ; retirer le bras `SessionCreee` de `predicat_rescan`. Chaque mutation → rouge consigné.

**Acceptance Criteria:**
- E09-REQ-07: WHEN deux clés vivantes sont injectées, THEN le panneau suit les deux clés — plus de clé pilote unique dans l'état affiché.
- E09-REQ-08: WHEN une session détient un handle ouverte, THEN seul son dot s'allume — chaque dot ne lit que sa clé ; l'annulation d'une session n'éteint que le sien.
- E09-REQ-09: WHEN le rail est lu, THEN dot + astuce reflètent le comptage des handles ouverts au wording V9 figé — jamais en déviation du panneau, jamais de « 0 session », pas de plafond.
- E09-REQ-10: WHEN `TourAnnule`/`TourErreur`/`TourFini` surviennent, THEN le rescan est levé par clé d'événement ; WHEN une snapshot `Vivacite` ne porte plus une clé, THEN son dot s'éteint sur preuve + rescan — jamais de décrément optimiste.
- E09-REQ-11: WHEN Gilles reprend une ligne, THEN la commande porte la clé de LA ligne (son id) — le ledger relu est celui de cette ligne, jamais celui d'une autre.
- E09-REQ-12: WHEN le panneau chat est ouvert pour une session, THEN seuls ses événements s'appliquent et seules ses commandes sont émises (bandeau V8 compris).
- OBSERVABLE: WHEN la revue a lieu, THEN `cargo test -p bmad-ui` vert, mutations rouges documentées, et revue visuelle AGENTS.md (rail N=0 + flux session simple inchangés ; dots multiples prouvés par les tests purs — les handles vivants réels arrivent avec la démo S3).

## Implementation Notes

## Plan Change Log

## Review Triage Log

## Design Notes

- **Sémantique des clés** : le moteur clé par clé de panneau (`Vivacite` porte des clés, `SessionCreee` le couple clé→id ledger). Côté UI : une NOUVELLE conversation garde la clé `SESSION_CLE = "principale"` (sémantique CONTINUE E06 — un seul handle sous cette clé, né au premier envoi) ; une ligne REPRISE adopte l'id de son ledger comme clé (`OuvrirSession{session: I, reprise: Some(I)}` → `SessionCreee{I, I}`). `SessionVivante { cle, id }` fait le pont des deux mondes : les dots lisent `id`, la vivacité et les snapshots lisent `cle`. Deux conversations neuves simultanées hors périmètre S2 (geste E06 « continuer » conservé — nommé à S3/Sofia) ; la démo S3 a sa voie : neuve + reprise (clés distinctes, handles côte à côte).
- **Lisibilité REV-10 (interprétation tracée)** : les handles survivent aux tours (moteur gelé AD-5 ; S1 garde la sémantique d'acquit) et meurent sur `Quitter` ou remplacement `reprise` — les deux publiant `Vivacite`. Donc « s'éteindre sur preuve » = extinction UNIQUEMENT quand une preuve retire la clé (« Jamais de décrément optimiste », V9). `TourAnnule` seul ne ferme pas un handle : le dot reste allumé tant que la preuve dit ouvert, le rescan gardant les comptes frais (AI-6). Si la sémantique moteur évolue un jour, l'UI suit seule (source unique d'évidence).
- **Clic ligne vivante** : si le panneau est lié À CETTE session → simple réouverture (comportement conservatif E06 intact) ; sinon relecture du ledger (INV-3) + liaison à la clé du handle + `session_creee` posé sur preuve (`vivantes`), ZÉRO appel moteur (INV-1). Nécessaire pour que « ■ Arrêter » agisse sur la session cliquée (démo S3) et que REQ-12 tienne quand le panneau change de session. Limite acceptée : une relecture en plein stream montre l'état committed du disque, les Delta suivants s'ajoutent à l'arrivée (règle d'or).
- **Chat fermé + geste → ZÉRO commande** (change la parité E08 S2 testée `chat_ferme_commande_emise_quand_meme`) : sans panneau il n'y a pas de clé — émettre sur `SESSION_CLE` agirait sur une session que personne ne regarde (contre REQ-12 « ni y agir ») ; idiome « jamais d'exécution fantôme » déjà posé (`decision_sans_bandeau_zero_commande`). Inatteignable en production (les gestes chat naissent de la peinture du panneau). Test mis à jour en conséquence.
- **V8 généralisée** : `chat::appliquer` filtre déjà par `etat.session_cle` — inchangé ; `RepondreApprobation` embarque désormais la clé du panneau (l'id émis toujours rejoué tel quel). Le bandeau appartient à la session qui l'a émis.
- **`astuce_sessions` retourne `String`** (nombre dynamique, séparateur `miles` V9) ; le champ statique `RailItemDef.astuce` de SESSIONS reste non consommé (wording N=0 encore exact en repli).
- **Lane parallèle** : une session S1 commit simultanément sur `bmad-engine` (même repo, branch `main`) — le diff stagé/reviewé de ce plan est borné à `bmad-ui/` + ce fichier plan ; `cargo test -p bmad-engine` n'est PAS un critère de ce plan (lane S1), seul `cargo build`/`test -p bmad-ui` (qui compile le moteur en dépendance — un breaker transitoire de S1 serait rapporté, pas imputé).

## Verification

**Commands:**
- `cargo test -p bmad-ui` -- expected: suite verte — glue E08 généralisée + cas N (deux clés, annulation croisée, astuce V9, reprise par clé, corrélation chat) ; chaque ligne de matrice couverte par un test qui TOURNE.
- `cargo build --workspace` -- expected: compilation propre, zéro warning.
- Mutations (preuves négatives AD-19, restaurées après chacune) : les cinq du task Tests → chaque mutation rend la suite rouge, consigné en Implementation Notes.

**Manual checks (revue visuelle AGENTS.md, step-04):**
- Build réel lancé, fenêtre ouverte : rail Sessions à N=0 → dot FAINT + astuce « Sessions · aucune session en cours » ; ouverture du panneau Sessions (lignes relues, vocabulaire dots inchangé) ; flux une session simple inchangé (ouverture chat, composer). Captures avant/après consignées au plan. Les dots multiples (N≥2 sur handles réels) sont prouvés par les tests purs ici — la preuve vue live avec deux sessions appartient à la démo S3 (story hitl dédiée).