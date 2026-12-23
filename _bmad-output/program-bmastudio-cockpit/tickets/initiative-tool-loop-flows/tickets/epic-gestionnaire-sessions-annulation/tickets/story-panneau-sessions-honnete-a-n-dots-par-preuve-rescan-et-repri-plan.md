---
title: 'Panneau Sessions honnête à N : dots par preuve, rescan et reprise par clé, chat lié à sa session'
type: feature
ticket: '2'
created: '2026-12-23'
status: built
baseline_revision: '8fcff642c532077cedb79d5594f7d36454cd6219' # capturé au step-03 avant tout changement de code
route: 'full'
route_source: 'auto'
risk: 'medium'
review: 'thorough'
review_source: 'pinned'
lenses_ran: [blind-hunter, edge-case-hunter, verification-gap, intent-alignment]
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
- [x] `bmad-ui/src/rail.rs` -- état + décisions pures à N : `SessionVivante`, `vivantes`, `statut_session` par liste, `astuce_sessions(n)` V9, `maj_vivantes` (retrait → bool), `predicat_rescan` sans clé pilote, `decision_clic_ligne` ; peinture (dot rail, tooltip, dots de lignes) depuis `vivantes` ; tests des matrices REQ-07/08/09/10/11 (dont relecture ledger B sur fixtures temp — idiom `rescanner_ledgers_comptes_frais_partiel_et_erreur`).
- [x] `bmad-ui/src/pont.rs` -- pompage par clé d'événement (`maj_vivantes` + rescan retrait + `predicat_rescan`) ; gestes traduits avec LA clé du panneau (ZÉRO commande chat fermé) ; tests call site : deux clés vivantes, annulation n'éteint que le sien, aucun événement croisé au panneau, commandes à la clé du panneau.
- [x] `bmad-ui/src/chat.rs` -- `nouveau(…, session_cle)` ; doc `SESSION_CLE` = clé des nouvelles conversations ; test corrélation étendu à l'approbation croisée (V8 : le bandeau appartient à la session qui l'a émis).
- [x] `bmad-ui/src/main.rs` -- câblage : borrow `vivantes` au pompage ; clic ligne via `decision_clic_ligne` + relecture/liaison du panneau (ligne vivante déjà liée = simple réouverture, E06 conservatif) ; `agent_choisi` inchangé hors signature.
- [x] Tests -- preuve négative par mutation (chaque mutation restaurée) : retirer l'appel `maj_vivantes` du pompage ; retirer le flag rescan du retrait ; inverser la clé de `decision_clic_ligne` (`reprise: None` ou id d'une autre ligne) ; figer `SESSION_CLE` au lieu de la clé du panneau dans `traduire_gestes_chat` ; retirer le bras `SessionCreee` de `predicat_rescan`. Chaque mutation → rouge consigné.

**Acceptance Criteria:**
- E09-REQ-07: WHEN deux clés vivantes sont injectées, THEN le panneau suit les deux clés — plus de clé pilote unique dans l'état affiché.
- E09-REQ-08: WHEN une session détient un handle ouverte, THEN seul son dot s'allume — chaque dot ne lit que sa clé ; l'annulation d'une session n'éteint que le sien.
- E09-REQ-09: WHEN le rail est lu, THEN dot + astuce reflètent le comptage des handles ouverts au wording V9 figé — jamais en déviation du panneau, jamais de « 0 session », pas de plafond.
- E09-REQ-10: WHEN `TourAnnule`/`TourErreur`/`TourFini` surviennent, THEN le rescan est levé par clé d'événement ; WHEN une snapshot `Vivacite` ne porte plus une clé, THEN son dot s'éteint sur preuve + rescan — jamais de décrément optimiste.
- E09-REQ-11: WHEN Gilles reprend une ligne, THEN la commande porte la clé de LA ligne (son id) — le ledger relu est celui de cette ligne, jamais celui d'une autre.
- E09-REQ-12: WHEN le panneau chat est ouvert pour une session, THEN seuls ses événements s'appliquent et seules ses commandes sont émises (bandeau V8 compris).
- OBSERVABLE: WHEN la revue a lieu, THEN `cargo test -p bmad-ui` vert, mutations rouges documentées, et revue visuelle AGENTS.md (rail N=0 + flux session simple inchangés ; dots multiples prouvés par les tests purs — les handles vivants réels arrivent avec la démo S3).

## Implementation Notes

**2026-12-23 — implémentation (lane S2, bornée `bmad-ui/` + ce plan).**

Changements : `EtatSessions.vivante: Option<String>` → `vivantes: Vec<SessionVivante { cle, id }>`
(RQ-07, plus de clé pilote dans l'état) ; `statut_session(ligne, &[SessionVivante])` — chaque dot
lit l'id de SA ligne (RQ-08) ; `astuce_sessions(n: usize) -> String` au wording V9 figé — f(0)
« aucune session en cours » (jamais « 0 session »), f(1) « 1 session en cours », f(N≥2)
« {N} sessions en cours », séparateur `miles`, sans plafond ni queue (RQ-09) ;
`mapping_evenement_vivante`/`VivanteApres` remplacés par `maj_vivantes(&mut Vec<…>, &EngineEvent)
-> bool` — `SessionCreee` toute clé installe/remplace clée `cle`, `Vivacite` retire les clés
absentes et retourne le retrait ; `predicat_rescan(event)` sans clé pilote, `SessionCreee` toute
clé (RQ-10) ; `dispatch_clic_ligne` → `decision_clic_ligne(vivantes, id, agent, modele) ->
DecisionClicLigne { Rouvrir{cle} | Reprendre{cle, commande} }` — la reprise porte SA clé (l'id de
son ledger), JAMAIS la clé pilote (RQ-11) ; peinture rail (dot pulsé ⇔ `!vivantes.is_empty()`,
tooltip `astuce_sessions(vivantes.len())`) et dots de lignes depuis `vivantes` ; `pont.rs` —
`EtatPompage.vivantes`, pompage par clé d'événement (`maj_vivantes` + rescan au retrait +
`predicat_rescan`), `traduire_gestes_chat` émet sur `chat.session_cle` et ZÉRO commande chat
fermé ; `chat.rs` — `nouveau(…, session_cle)` (15 call sites de tests mis à jour), doc
`SESSION_CLE` = clé des NOUVELLES conversations, `correlation_session` étendu à l'approbation
croisée (V8) ; `main.rs` — pompage `&mut self.sessions.vivantes`, clic ligne via
`decision_clic_ligne` (+ helper `chat_li_a_son_ledger` : relecture INV-3 + liaison du panneau à
SA clé, `session_creee` posé sur preuve pour `Rouvrir` lié ailleurs), `agent_choisi` conservé sur
`SESSION_CLE` (CONTINUE E06).

Preuve négative par mutation (AD-19) — chaque mutation appliquée puis RESTAURÉE ; rouge consigné
le 2026-12-23 (`cargo test -p bmad-ui`) :

| # | Mutation | Suite |
|---|----------|-------|
| M1 | retirer l'appel `maj_vivantes` du pompage (`pont.rs`) | ROUGE — `pompage_deux_cles_vivantes_annulation_n_exteint_que_le_sien` + `pompage_vivacite_sans_cle_tue_et_rescanne` (118 pass / 2 fail) |
| M2 | retirer le flag rescan du retrait (`if maj_vivantes(…) { rescan }` → sans le drapeau) | ROUGE — `pompage_vivacite_sans_cle_tue_et_rescanne` (119 pass / 1 fail) |
| M3 | inverser la clé de `decision_clic_ligne` (clé pilote figée `SESSION_CLE` au lieu de SA clé) | ROUGE — `decision_clic_ligne_chaque_ligne_porte_sa_cle` + `reprise_ligne_b_relit_le_ledger_de_b_a_vivante` (118 pass / 2 fail) |
| M4 | figer `SESSION_CLE` au lieu de `chat.session_cle` dans `traduire_gestes_chat` | ROUGE — `commandes_a_la_cle_du_panneau` (119 pass / 1 fail) |
| M5 | retirer le bras `SessionCreee` de `predicat_rescan` | ROUGE — `predicat_rescan_tour_fini_et_session_creee_toute_cle` (119 pass / 1 fail) |

Après restauration des cinq : `cargo test -p bmad-ui` VERT (120 passed / 0 failed) ;
`cargo build --workspace` propre, zéro warning. `bmad-engine` en lecture seule (non touché).

Revue visuelle AGENTS.md (partie implémentation, 2026-12-23, build réel lancé via
`cargo run -p bmad-ui --bin bmad-ui`, captures dans le scratchpad de session
`bmad-ui-rail-n0.png` / `bmad-ui-sessions-panel.png`) : rail Sessions à N=0 → dot FAINT statique,
catalogue et chrome inchangés ; ouverture du panneau Sessions au clavier (Tab/Entrée) → lignes
relues du disque, vocabulaire des dots inchangé (vert statique « terminée » / FAINT « non
clôturée », AUCUNE ligne pulsée — correct : zéro handle, INV-2) ; Esc referme la pile (E03 gelé).
Aucun ledger créé par l'ouverture du panneau (INV-1 vérifié live — aucun nouveau `.jsonl`).
Limite consignée : l'entrée pointer du MCP computer-use-linux renvoie « Invalid URL » dans cette
session (clavier/portal OK) — le geste « ＋ Nouvelle conversation → agent → composer » n'a pas
pu être rejoué au pointeur ; la astuce V9 au survol non vérifiée live non plus (couverts par les
tests purs `astuce_sessions_honnete_a_n_dots_par_preuve` et la suite chat/pont). Dots multiples
sur handles réels = démo S3 (périmètre du plan).

## Plan Change Log

## Review Triage Log

Revue thorough 2026-12-23 — 4 lentilles (blind-hunter, edge-case-hunter, verification-gap, intent-alignment), sessions Bionic indépendantes. Verdicts rendus sur vérification au code citée.

| # | Finding (lens) | Verdict | Evidence / route |
|---|----------------|---------|------------------|
| T1 | `chat_li_a_son_ledger` avale l'échec de lecture (`unwrap_or_default`) → panneau vide silencieux même avec `session_creee = true` (blind-hunter + edge-case-hunter) | low — rejeté | Dommage réel mais rare (ledger supprimé en plein vol entre rescan et clic) ; l'idiome précède le change (ancien code Reprendre identique, déplacé non introduit) ; le correctif = surfacer une erreur = ajout de garde au-delà d'une correction directe. Rejet règle low. |
| T2 | `session_creee = true` forcé sans recoupement avec le fil relu (blind-hunter) | false | La preuve = appartenance à `vivantes`, installée uniquement par événements moteur (`SessionCreee`) — INV-2 ; `Rouvrir` n'est atteignable que si l'id ∈ `vivantes`. Prescription littérale du Code Map gelé (« `session_creee` sur preuve »). |
| T3 | Le clic de ligne remplace `*chat` et jette un brouillon composer / état streaming (blind-hunter) | false | Reprendre remplaçait déjà le chat à la baseline ; le rebind Rouvrir-lié-ailleurs est prescrit par le Code Map gelé ; E06 n'a jamais promis de conservation de brouillon entre sessions. |
| T4 | Asymétrie `chat_ouvert_at` : posé par Rouvrir, pas par Reprendre (blind-hunter) | false | Identique à la baseline (ancien dispatch : branche vivante = oui, branche reprise = non) — parité conservée par le change. |
| T5 | Bras shell Rouvrir « lié ailleurs → relecture + re-liaison + `session_creee = true` » sans aucune suite : inverser le test de liaison ou retirer `session_creee = true` garde les 120 suites vertes ; `chat_li_a_son_ledger` non testé ; AD-19 asymétrique (aucune mutation M1–M5 sur ce bras) (verification-gap pré-vérifié + blind-hunter + intent-alignment) | medium → **patch** | Vérifié : la décision de liaison vit dans `main.rs` (non testable), consommer `decision_clic_ligne` n'est pas gardé. Correction bornée, idiome E8 du dépôt : extraire la décision de liaison en fonction pure testée (rail.rs), shell consommateur. |
| T6 | Aucun test ne prouve que `maj_vivantes` ignore `TourAnnule` seul (pas de retrait, retour `false`) — un futur bras « TourAnnule ⇒ retirer » installerait un décrément optimiste interdit par INV-2 sans qu'aucune suite ne rouge (verification-gap pré-vérifié) | medium → **patch** | Vérifié : `maj_vivantes_deux_cles_a_la_prouve` n'invoque jamais `TourAnnule` ; `pompage_deux_cles…` injecte `TourAnnule{A}` puis `Vivacite{[B]}` dans le même pompage — état final et rescan identiques avec ou sans bras optimiste. Assertion à ajouter dans `tests_glue_pures`. |
| T7 | Rescan roster disque à chaque clic alors que `sessions.roster` le tient déjà (blind-hunter) | low → **defer** | Idiome préexistant (ancien Reprendre scannait aussi) ; I/O négligeable par clic ; passer `sessions.roster` figerait la vérification skill sur disque — à peser avant de toucher. |
| T8 | Pas de garde d'unicité id↔clé dans `SessionVivante` (blind-hunter) | false | Deux handles sur le même id de ledger (nom de fichier) est impossible sous le contrat moteur (lane S1) ; invariant moteur, pas UI. |
| T9 | Revue visuelle limitée à N=0, dots multiples différés S3 sans finding daté (blind-hunter) | false | OBSERVABLE gelé : « dots multiples prouvés par les tests purs — les handles vivants réels arrivent avec la démo S3 ». Prescrit tel quel. |
| T10 | `Plan Change Log` vide malgré la rupture de parité E08 (blind-hunter) | false | La décision est consignée là où le plan la place : Design Notes + doc `pont.rs` + Implementation Notes. Le Plan Change Log sert aux amendements en cours d'exécution, pas aux décisions de planning. |
| T11 | `chat_ferme_zero_commande` n'exerce pas approuver/refuser chat fermé (blind-hunter) | false | Un seul early-return garde TOUS les gestes uniformément ; le retirer = erreur de compilation (`etat` usé dans chaque branche) — gardé structurellement. |
| T12 | Le fixture temp fuite son dossier si un assert échoue (blind-hunter) | low — rejeté | Test seul, chemin nominal propre (cleanup déjà avant les deux derniers asserts) ; restructurer = au-delà d'une correction directe, rencontre improbable en usage normal. Rejet règle low. |
| T13 | Le test pompage conflate clé et id (`SessionCreee{session: cle_b, id: cle_b}`) (blind-hunter) | false | Contrat moteur figé (Design Notes) : la reprise émet `SessionCreee{I, I}` — le test est fidèle, pas une hypothèse flottante. |
| T14 | Reprendre embarque agent/modele au clic sans recoupement avec le `SessionStart` du ledger (blind-hunter) | false | Idiome préexistant (ancien dispatch identique) ; sémantique de reprise = propriété moteur (lane S1), hors surface bmad-ui. |
| T15 | (edge-case-hunter) vérifications de suppression : parité E08 rompue intentionnellement, `mapping_evenement_vivante`/`dispatch_clic_ligne` remplacés sans orphelins, wording V9 remplaçant l'astuce S2 | false | Tous intentionnels et documentés ; rien à router. |
| T16 | (verification-gap « Other ») assert rescan non isolé dans `pompage_deux_cles…` ; wording V9 vs EXPERIENCE | false | Le drapeau retrait→rescan est pris par `pompage_vivacite_sans_cle_tue_et_rescanne` (reset avant snapshot seule — M2 rouge) ; wording vérifié cohérent avec la matrice gelée. |
| T17 | (intent-alignment) R5(b) rebind au-delà de l'intention, E06 penchait en sens inverse | false | Prescription littérale du Code Map gelé : « Rouvrir : si le panneau est lié ailleurs, relecture + `session_creee` sur preuve, sinon simple réouverture ». |
| T18 | (intent-alignment) R6(b) renégocie un test de contrat antérieur (E08) | false | Règle d'or gelée respectée (`chat::appliquer` inchangé) ; zéro-fermé découle de REQ-12 (« seules ses commandes sont émises ») ; documenté Design Notes. |
| T19 | (intent-alignment) « badge = 1 » asserté comme longueur de vecteur seulement | false | Pas de widget badge au vocabulaire de l'app ; la surface de compte = dot rail + astuce, toutes deux lues depuis `vivantes` (source unique testée). |
| T20 | (intent-alignment) extinction dépendant d'une snapshot `Vivacite` ultérieure | false | La ligne de matrice gelée injecte `TourAnnule{K_A}` PUIS `Vivacite{[K_B]}` ; lecture INV-2 stricte (Approach : « SessionCreee/Vivacite uniquement »). |
| T21 | (intent-alignment) preuve de mutations/revue en prose seulement | false | Lentilles en inspection seule par construction ; les artefacts sont consignés au plan comme prescrit (AGENTS.md). |
| T22 | (intent-alignment) « chaque dot lit sa clé » implémenté comme lecture de l'id | false | Code Map gelé : « les dots lisent `id`, la vivacité et les snapshots lisent `cle` » — split AD-18 cohérent, documenté. |

**Routes :** patch = T5, T6 (renvoi au sous-agent d'implémentation, puis revérification) · defer = T7 (entrée ajoutée à `deferred-work.md`) · tous les autres rejetés sur leur réfutation ci-dessus.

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
- Note (Sofia, 2026-12-24 — repli des écarts démo E09 S3, acceptation voie (a)) : F-DEMO-09 (relink mid-stream : panneau en Repos, Envoyer désactivé, pas de « ■ Arrêter ») touche la glu de relink extraite par cette story (`rail.rs` / dispatch `main.rs`) → backlog id 10. F-DEMO-06 (focus composeur via MCP) et F-DEMO-08 (astuce V9 non atteignable en pointeur, K0 absente) = environnement/outillage, consignés au README evidence — rien à changer dans cette story.
