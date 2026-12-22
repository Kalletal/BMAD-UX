---
title: 'Glu UI testable : pont extrait de main.rs, gestes verrouillés par tests, rescan frais'
type: feature
ticket: '2'
created: '2026-12-22'
status: built
baseline_revision: '3a8d2e4'
route: 'full'
route_source: 'auto'
risk: 'medium'
review: 'quick'
review_source: 'pinned'
lenses_ran: ['quick']
review_loop_iteration: 0
context:
  - bmad-ui/src/main.rs
  - bmad-ui/src/rail.rs
  - bmad-ui/src/chat.rs
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-boucle-outils-whitelist/arch-epic-boucle-outils-whitelist/arch-epic-boucle-outils-whitelist.md
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/EXPERIENCE.md
  - _bmad-output/prototypes/bmad-studio/DESIGN.md
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/mockups/captures/approbation-attente.png
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/mockups/captures/approbation-update-state.png
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/mockups/captures/approbation-refus.png
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E08-REQ-25, E08-REQ-26 · Invariants : INV-1, INV-2 · OKR : aucun (okrs: []).

**Problem:** La glu moteur↔UI E06 vit inline dans `main.rs` (pompage + routage vivacité/rescan dans `update()`, dispatch envoyer/annuler/réessayer) : aucun test ne verrouille un bras (rétro VF-1/VF-2 — retirer ou inverser un bras ne casse aucune suite), et le rescan Sessions ne se déclenche que sur `TourFini`/`SessionCreee` — annulation et erreur laissent des comptes périmés (AI-6/VF-9).

**Approach:** AD-19 [ADOPTED] : la glu est extraite en module testable `bmad-ui/src/pont.rs` à canaux injectables — pompage ordonné des événements (règle d'or `chat::appliquer` + mapping vivacité + flag rescan) et traduction gestes→commandes (Envoyer → bulle utilisateur poussée exactement une fois, Réessayer → zéro bulle, Annuler → `Phase::ArretEnCours`) ; AI-6 fondu dans `rail::predicat_rescan` (`TourAnnule`/`TourErreur` → rescan). Comportement observable de l'app strictement inchangé — prouvé par captures avant/après.

## Boundaries & Constraints

**Always:** INV-1 (zéro token : le pont ne fait que traduire des gestes — aucune commande sans geste) · INV-2 (vivacité = handle moteur ouverte via `rail::mapping_evenement_vivante`, jamais déviée) · règle d'or E06 : `chat::appliquer` inchangé, aucune branche n'efface une bulle · rescan existant `TourFini`/`SessionCreee` identique · contrat chat E06 (wordings figés, géométrie 720 × min(600, 84 vh)) · pile Esc E03 gelée · matrice d'intégration E06+S1 verte (59 tests moteur) · requête chat byte-identique quand `tools` absent (wire.rs intact — discipline additive E07).

**Never:** aucun geste d'approbation destructeur (S4/AD-13 — le pont l'accueillera, pas ici ; V8 [ADOPTED] fige wordings et états) · aucune boucle ni événement outils (S3) · aucun ajout à `EngineEvent`/`EngineCommand`/`wire.rs` · aucun nouveau token DESIGN.md · navigation de pile non-glu (ping, gate, sélecteur Sessions, `ligne_session`, prefill, fermer) reste dans `main.rs` — hors couverture REQ-25/26 · aucune généralisation multi-sessions (E09/AD-18) · ne pas toucher le conteneur de l'initiative, les autres épopées, ni les companions.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| E08-REQ-25 | « Envoyer » via le pont | `GestesPile{envoyer: Some(t)}`, chat ouvert, port de test | Bulle utilisateur poussée EXACTEMENT une fois (moi) + `Envoyer{Some(t)}` émise | — |
| E08-REQ-25 | « Réessayer » | `reessayer: true`, bulles existantes | ZÉRO bulle poussée + `Envoyer{None}` émise (même tour, AD-3) | — |
| E08-REQ-25 | « Annuler » | `annuler: true` | `Phase::ArretEnCours` + `Annuler` émise (jusqu'à l'acquit) | — |
| E08-REQ-25 | Chat fermé + geste | `chat: None`, gestes posés | Aucune bulle/phase ; commande émise quand même (parité dispatch E06) | Jamais de panic |
| E08-REQ-25 | Bras retiré/inversé | Mutation d'un bras du pont | Suite rouge (preuve négative documentée) — régression visible | — |
| E08-REQ-25 | Claims gardés (AGG-7) | Commentaires de garantie du pont | Chaque claim cite le test qui le garde ou est reformulé | Revue de code |
| E08-REQ-26 | `TourAnnule`/`TourErreur` | Événements (quelle que soit la session) | `predicat_rescan` = true ; le pompage lève le flag rescan | — |
| E08-REQ-26 | Comptes frais | Rescan d'un ledger porteur de partiel + `turn_abort`/`turn_error` | Comptes affichés incluent les lignes partielles et d'erreur | Ligne honnête, jamais de panic |
| INV-2 | Mapping vivacité via pompage | `SessionCreee` pilote / `Vivacite` sans clé | Vivante = handle ouverte ; Tuer → vivante None + rescan (E5/Q1a) | Jamais déviée |

</frozen-after-approval>

## Code Map

- `bmad-ui/src/main.rs` -- glu à extraire : pompage `pending_events` + routage (`update()`, l.~645-676) ; dispatch chat envoyer/annuler/réessayer (l.~968-990). INTACTS : thread réveil moteur (l.~351-362), bloc rescan IO (l.~687-697), `Drop` (l.~1112-1120), dispatch non-glu (ping/gate/ligne_session…), `mod chat;`/`mod rail;` (déclarer `mod pont;` à côté).
- `bmad-ui/src/pont.rs` -- NOUVEAU module : port de commandes injectable (`PorteeCommandes` + `PorteeMoteur` prod), `traduire_gestes_chat`, `EtatPompage` + `pomper_evenements`, tests de call sites.
- `bmad-ui/src/rail.rs` -- `predicat_rescan` (l.2152) : bras `TourAnnule`/`TourErreur` (AI-6 fondu, match `{ .. }` comme `TourFini`) ; `mapping_evenement_vivante` (l.2133) et `dispatch_clic_ligne` (l.2165) INCHANGÉS ; `tests_glue_pures` étendus.
- `bmad-ui/src/chat.rs` -- LECTURE SEULE : `appliquer` (règle d'or, garde `_ => {}`), `Phase`, `SESSION_CLE`, `Bulle`, `EtatChat::nouveau`.
- `bmad-engine/src/lib.rs` -- LECTURE SEULE : `EngineCommand::{Envoyer, Annuler}`, `EngineEvent::{SessionCreee, Vivacite, TourAnnule, TourErreur}`.
- arch-epic AD-19 [ADOPTED] -- contrat contraignant (extraction `pont.rs`, claims gardés, AI-6 fondu ; S4 accueillera le geste d'approbation).

## Tasks & Acceptance

**Execution:**
- [x] `bmad-ui/src/pont.rs` -- créer le module : trait `PorteeCommandes` (+ `PorteeMoteur` production sur le canal std), `traduire_gestes_chat` (3 gestes, ordre bulle/phase→commande), `EtatPompage` + `pomper_evenements` (pompage ordonné : `chat::appliquer` + `rail::mapping_evenement_vivante` + `rail::predicat_rescan`) ; tests : envoyer une bulle + commande, réessayer zéro bulle, annuler `ArretEnCours`, chat fermé, pompage vivacité/rescan/règle d'or.
- [x] `bmad-ui/src/main.rs` -- `mod pont;` ; remplacer le bloc inline du pompage par `pont::pomper_evenements` ; remplacer le dispatch chat (envoyer/annuler/réessayer) par `pont::traduire_gestes_chat` -- comportement strictement inchangé.
- [x] `bmad-ui/src/rail.rs` -- `predicat_rescan` : bras `TourAnnule`/`TourErreur` + tests (prédicat pur + assertion de fraîcheur via `rescanner_ledgers` sur un ledger temporaire porteur de partiel/`turn_abort`/`turn_error`).

**Acceptance Criteria:**
- E08-REQ-25: WHEN un commentaire de garantie du pont est écrit, THEN il cite le test qui le garde ou est reformulé (AGG-7).
- E08-REQ-25: IF un bras du pont est retiré ou inversé, THEN `cargo test -p bmad-ui` échoue (preuve négative consignée au plan).
- E08-REQ-26: WHEN Sessions est rescanné après annulation ou erreur, THEN les comptes affichés incluent les lignes partielles et d'erreur écrites au ledger.
- OBSERVABLE: WHEN l'app tourne après extraction, THEN le rendu est strictement identique à avant (captures avant/après — revue visuelle AGENTS.md).

## Implementation Notes

- 2026-12-22 — Implémentation directe (pas de sous-agent step-03 : Gilles a scopé les sous-agents à la revue ; repli « implémenter depuis le plan » du skill) : `bmad-ui/src/pont.rs` créé (`PorteeCommandes` + `PorteeMoteur`, `traduire_gestes_chat`, `EtatPompage` + `pomper_evenements`, 7 tests) ; `main.rs` délègue (pompage + gestes chat) ; `rail.rs` : `predicat_rescan` + bras `TourAnnule`/`TourErreur` (AI-6) et 2 tests (prédicat + comptes frais via `rescanner_ledgers`). Aucun écart de design.
- 2026-12-22 — Vérifs : `cargo test -p bmad-ui` 99 verts (90 existants + 9 nouveaux), zéro warning ; `cargo test -p bmad-engine` 59 verts (matrice E06+S1 intacte — S2 ne la touche pas) ; `cargo build --workspace` propre.
- 2026-12-22 — Preuve négative par mutation (chaque mutation restaurée après coup) : M1 bras `annuler` retiré du pont → 2 rouges (`annuler_passe_arret_en_cours_puis_commande`, `chat_ferme_commande_emise_quand_meme`) ; M2 bras bulle de `envoyer` retiré → 1 rouge (`envoyer_pousse_une_bulle_moi_puis_commande`) ; M3 bras `TourAnnule` retiré de `predicat_rescan` → 2 rouges (`predicat_rescan_annulation_et_erreur`, `pompage_tour_annule_ou_erreur_leve_rescan`). Suite verte après restauration.
- 2026-12-22 — Revue visuelle AGENTS.md (obligatoire) : build réel AVANT (baseline `3a8d2e4`) et APRÈS ; captures `computer-use-linux` (boot, focus rail, panneau Sessions) dans le scratchpad `e08-s2-captures/` ; comparaison pixel des 3 paires : 79 pixels différents, bbox (193,783)-(214,792) = horodatage de fraîcheur de la barre de statut (« données du HH:MM:SS », contractuel, propre à chaque run) ; ZÉRO différence hors barre de statut → rendu strictement inchangé. CONTRAINTE déclarée : la route d'injection pointeur est indisponible dans cette session (toutes variantes de `click` → « Invalid URL » ; l'app n'expose aucun arbre AT-SPI) — navigation faite au clavier (Tab/Enter/Esc) ; les surfaces mouse-only (sélecteur d'agents, panneau chat) ne sont pas capturées ; leur code de rendu est intouché par S2 (`chat.rs` en lecture seule, peinture `rail.rs` inchangée hormis le prédicat).
- 2026-12-22 — Mésange clavier du run « après » (4 Tabs au lieu de 5 → couche Sprint ouverte au lieu de Sessions) : récupérée par Esc+Tab+Enter ; la capture méscomptée est conservée sous `…-after-sprint-miscompte.png` (hors paire) ; les captures « focus » des deux runs sont en réalité le même état (Rail(3)) — paire valide.
- 2026-12-22 — Patches de la revue quick (findings 1, 3, 4, 6) : nouveau test `portee_moteur_sender_mort_ne_panic_pas` (port de production : sender mort → jamais de panic — AGG-7) ; commentaires rewordés (ordre bulle→commande non observable depuis un port ; garde exacte du test de fraîcheur des comptes) ; newline final de `pont.rs`. Suite après patch : 100 tests UI verts.
- 2026-12-22 — Preuve négative complétée (finding 2) : M4 bras `reessayer` retiré → 2 rouges ; M5 bras `TourErreur` retiré du prédicat → 2 rouges ; M6 flag rescan du bras Tuer retiré → D'ABORD VERT : lacune de sensibilité réelle exposée (flag contaminé par le `SessionCreee` précédent du même test) → correctif du test (`rescan = false` entre les pompages) → M6 rouge. Chaque bras du pont est désormais sensible à un retrait.

## Plan Change Log

## Review Triage Log

- 2026-12-22 — Passe quick (reviewer Bionic indépendant `a4b42105`, projet `c8db0cfa`, modèle défaut appareil — règle AGENTS.md ; session idle après inspection seule) : 6 findings ; verdicts tous `low` (0 high / 0 medium / 0 false) ; rien différé.
- Finding 1 — `bmad-ui/src/pont.rs`, doc du trait `PorteeCommandes` + commentaire de `PorteeMoteur::emettre` : le claim « mort moteur tolérée silencieusement » ne cite aucun test et le port de production n'a aucune couverture (les tests injectent `PorteeTest`). Vérifié vrai. Verdict `low`, route `patch`. Action : test `portee_moteur_sender_mort_ne_panic_pas` ajouté (sender sans receiver → aucun panic) + citation dans les deux commentaires.
- Finding 2 — preuve négative M1–M3 partielle au regard du critère (2) « retiré OU inversé » : bras `reessayer`, prédicat `TourErreur`, bras `Tuer`→rescan et ordre non consignés. Vérifié vrai. Verdict `low`, route `patch`. Action : M4→2 rouges, M5→2 rouges, M6→d'abord VERT (lacune de sensibilité : flag contaminé par le `SessionCreee` précédent) → test corrigé (reset du flag entre pompages) → M6 rouge. Consigné en Implementation Notes.
- Finding 3 — ordre bulle→commande présenté comme « gardé par `envoyer_pousse_une_bulle_moi_puis_commande` » alors que le port injecté ne peut pas observer l'entrelacement. Vérifié vrai (le collecteur de commandes vit à part de l'état chat). Verdict `low`, route `patch`. Action : commentaires rewordés — le test garde le CONTENU des effets ; l'entrelacement n'est pas observable (mpsc ne réentre jamais dans l'UI).
- Finding 4 — moitié « erreur » de `rescanner_ledgers_comptes_frais_partiel_et_erreur` décorative : `resume_session` ignore `turn_abort`/`turn_error` (AD-4), aucune assertion n'en dépend. Vérifié vrai. Verdict `low`, route `patch`. Action : commentaire rewordé vers la garde exacte (partiels comptés + `NonCloturee` sans `session_end`) + renvoi aux tests de prédicat pour la fraîcheur d'erreur ; fixture conservée pour le réalisme.
- Finding 5 — AGENTS.md étape 3 (vérification fonctionnelle par clic) : le panneau chat — surface qui héberge le dispatch déplacé — n'a été ouvert dans aucun des deux runs ; route d'injection pointeur indisponible (« Invalid URL » sur toutes variantes ; app sans arbre AT-SPI), contrainte déclarée. Vérifié vrai ; non patchable en code (harnais). Verdict `low`, route `consigné` (log + rapport). Mitigations : 3 paires avant/après pixel-identiques hors horodatage de barre de statut ; code de peinture inchangé ; dispatch gardé par 10 tests unitaires.
- Finding 6 — `bmad-ui/src/pont.rs` sans newline final. Vérifié vrai. Verdict `low`, route `patch`. Action : newline ajouté.
- Groupes → routes : les 6 findings `low` → 5 patches appliqués par le constructeur lui-même (implémentation directe, pas de sous-agent step-03 à réengager) + 1 consigné (finding 5, contrainte harnais) ; vérification rejouée après patch : `cargo test -p bmad-ui` 100 verts, `cargo test -p bmad-engine` 59 verts, `cargo build --workspace` propre.

## Design Notes

- **Découpe exacte** : le pont porte ce que REQ-25 nomme — les 3 gestes chat + le pompage d'événements (routage vivacité/rescan). Le reste du dispatch (`prefill`, `ouvrir_reglages`, sélecteur, `agent_choisi`, `ligne_session`, ping, gate, `fermer`) reste dans `main.rs` : navigation de pile, pas glu moteur, aucune couverture REQ-25/26 ; `ligne_session` garde son appel `OuvrirSession` inline (le déplacer n'ajoute aucune testabilité sans réécrire la relecture ledger).
- **Forme du port** : `trait PorteeCommandes { fn emettre(&mut self, commande: EngineCommand); }` ; prod = `PorteeMoteur(&mut Sender)` préservant le `let _ = send` actuel (mort moteur tolérée silencieusement — contrat E06 inchangé) ; tests = collecteur `Vec<EngineCommand>`. Le pompage est PUR (pas de port) : il applique des événements.
- **Ordre préservé** : par geste, bulle/phase AVANT la commande ; entre gestes, ordre envoyer→annuler→réessayer (parité exacte avec le dispatch E06). Un seul geste ne peut pas se poser par frame (peinture), mais l'ordre est tenu pour la parité.
- **Emprunts** : `EtatPompage<'a>` porte `chat: Option<&'a mut EtatChat>`, `vivante: &'a mut Option<String>`, `a_rescanner: &'a mut bool` — champs disjoints de `self`, assemblés en un littéral dans `update()` (field-splitting du borrow checker).
- **Verrouillage des call sites** : précédent E8 assumé — la suite garde la fonction PURE réelle que `main.rs` appelle (plus de copie décorative possible) ; `main.rs` délègue en un appel par préoccupation. La preuve « bras retiré/inversé → rouge » est une mutation documentée (discipline discrimination S1), pas un test automatique de `update()`.
- **Fraîcheur sans nouvelle dépendance** : pas de `tempfile` dans l'arbre — dossier unique sous `std::env::temp_dir()` (pid + horloge), ledger écrit à la main, `rescanner_ledgers` asserté, nettoyage en sortie de test.
- **Mockups V8** (approbation-*.png) : hors périmètre S2 — ils figent les états que le pont accueillera en S4, rien à en tirer pour l'extraction.

## Verification

**Commands:**
- `cargo test -p bmad-ui` -- expected: suite du pont verte + 90 tests existants toujours verts.
- `cargo test -p bmad-engine` -- expected: 59 tests E06+S1 verts — matrice intacte (S2 ne la touche pas).
- `cargo build --workspace` -- expected: compilation propre.
- Mutations (preuves négatives, restaurées après chacune) : retirer le bras annuler du pont → rouge ; inverser la garde bulle de envoyer → rouge ; retirer le bras `TourAnnule` de `predicat_rescan` → rouge.

**Manual checks:**
- Revue visuelle AGENTS.md (obligatoire) : build réel AVANT (baseline `3a8d2e4`) et APRÈS — `cargo run`, fenêtre ouverte, captures `computer-use-linux` (list_windows + screenshot) ; rendu strictement inchangé ; tout écart consigné comme finding daté et localisé.