---
title: 'Sessions honnêtes et coût visible'
type: feature
ticket: 2
created: '2026-12-21'
status: built

## Decision Gilles

- Q1 (collision reprise) : **(a) relâchement honnête** confirmé — `session_end{raison:"user"}` + annulation tour en vol + garde contamination.
- Q2 (débordement Sessions) : **P3 accepté** (consigné, scroll P4).
baseline_revision: 732331e001a77c7354924a5691de2d727487ff64
route: full
route_source: auto
risk: medium
review: thorough
review_source: pinned
lenses_ran: [blind-hunter, edge-case-hunter, verification-gap, intent-alignment]
review_loop_iteration: 0
context:
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/ux-epic-chat-natif/EXPERIENCE.md
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/arch-epic-chat-moteur-texte/arch-epic-chat-moteur-texte.md
  - _bmad-output/prototypes/bmad-studio/DESIGN.md
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/ux-epic-chat-natif/mockups/captures/sessions.png
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E06-REQ-03, E06-REQ-04 · INV-2, INV-3 (okrs : aucun)

**Problem:** Le panneau Sessions est encore le placeholder honnête d'E04 (« — hors ligne — pas de moteur ») alors que le moteur existe (S1) : aucun dot ne prouve un handle ouverte, aucune ligne ne relit le ledger, aucun coût par session n'est visible. Gilles ne voit pas l'état honnête de ses sessions ni ce qu'elles coûtent.

**Approach:** Relire le ledger JSONL avec des parsers purs de `bmad-core` (résumé de session + reconstruction du fil), en faire la preuve du panneau Sessions et du dot rail (vivacité = événements `Vivacite` seuls), relire le fil du chat depuis le ledger à l'ouverture (y compris après redémarrage — état K4 + 3e temps de l'arc d'honnêteté), afficher les totaux par ligne corrigés par l'`usage` serveur à `TourFini`, et garder la micro-caption en-tête avec « · X % du contexte » masqué tant que le budget du tier n'est pas chiffré.

**Decisions (Gilles, 2026-12-22) :** Q1 option (a) — contrat COMPLET pour « Reprendre » : le clic sur une ligne terminée/non clôturée rouvre le chat en K4 relu (fil depuis le ledger, 3e temps de l'arc, ligne FAINT, composer actif) ; le premier envoi CONTINUE le même fichier ledger (ré-attach moteur : historique chargé des lignes `message`, append au fichier, `session_start` à la renaissance du handle, zéro appel modèle avant `Envoyer` — INV-1). Q2 option (a) — le message vide honnête E06-REQ-03 (« Aucune session pour l'instant — ouvre-en une avec « ＋ Nouvelle conversation ». ») REMPLACE le placeholder E04-REQ-04 (« — hors ligne — pas de moteur », faux depuis S1) ; la ligne « must not change » du ticket se lit comme principe d'honnêteté (aucun chiffre ni état inventé), que le nouveau message respecte.

## Boundaries & Constraints

**Always:** INV-2 (dot live ⇔ handle moteur ouverte, connu uniquement par événements `Vivacite`/`SessionCreee` — l'UI ne devine jamais) · INV-3 (ledger en clair `_bmad-output/chat/<session-id>.jsonl` = base de données : relues directes via le parser pur de `bmad-core`, engine seul writer, zéro store mémoire ; latence consignée au ledger, jamais affichée) · INV-1 (reprise d'une session terminée : zéro appel modèle avant `Envoyer` explicite) · wordings EXPERIENCE réutilisés MOT POUR MOT (tableaux « États de la conversation », « Sessions honnêtes en P3 », « Métrique de tokens ») · vocabulaire dots E03 + convention vert = done de DESIGN.md · aucun nouveau token hors DESIGN.md · `bmad-core` pur (std + serde ratifiée, zéro I/O dans le module) · `bmad-ui` transmet des intentions, aucune logique métier · config Réglages figée (E05) — ajout de champ OPTIONNEL uniquement, valeurs existantes jamais modifiées.

**Never:** gestionnaire multi-sessions au-delà de la session pilote (P4) · boucle tool-calling, preview markdown (P4) · surface UI de latence (ledger seulement) · barre de progression / barre de budget (P4, après chiffrage Winston) · métrique tokens dans la barre de statut · rotation/purge du ledger · faux `usage` quand le serveur ne l'émet pas (AD-6 : estimation-seule honnête) · retry automatique · édition/suppression de messages · régression des états de conversation et du fil livrés par S1 · afficher « · X % du contexte » avant budget chiffré · réinventer le vocabulaire des dots.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| E06-REQ-03 | Dot = preuve moteur | Moteur tient un handle (Vivacite contient la clé pilote) | Ligne Sessions + dot rail pulsent accent ; en-tête chat « session en cours · suivie dans Sessions » | Pas de handle → FAINT « — » ; seul `Vivacite` fait basculer |
| E06-REQ-03 | Vivacité par événements | Transition `Vivacite` (création handle, `Quitter`) | Dots mis à jour PAR l'événement ; repaint armé ; pulsation échantillonnée au mur | Aucun autre signal ne produit de dot live |
| E06-REQ-03 | Lignes du ledger | Ouverture du panneau, N fichiers `.jsonl` | Une ligne par fichier : live (accent pulsé) / terminée (vert statique + « Session terminée ») / non clôturée (FAINT) selon `session_end` APRÈS le dernier `session_start` ; « N messages · X tok » à droite | Ligne JSON corrompue écartée isolément (EDGE_CORRUPT) ; fichier illisible : ligne honnête, jamais de panic |
| E06-REQ-03 | Relecture, pas état mémoire | Ouverture du chat sur une session (live ou relue) | Fil RELU depuis le JSONL du ledger (partials → note FAINT) ; l'état mémoire ne fait pas foi | Pas de fichier (aucun premier envoi) : K0 canned, rien à relire |
| E06-REQ-03 | Redémarrage honnête | Fermer l'app (`session_end` écrit), relancer | Plus aucun dot live ; lignes relues « Session terminée » (vert) ou « non clôturée » (FAINT) | — |
| E06-REQ-03 | Dot du rail | ≥ 1 session vivante (Vivacite non vide) | Dot du rail pulsé accent ; sinon FAINT « — » ; astuce honnête selon l'état réel | — |
| E06-REQ-03 | Sessions vide honnête | Moteur présent, ledger vide | « Aucune session pour l'instant — ouvre-en une avec « ＋ Nouvelle conversation ». » ; aucun chiffre | — |
| E06-REQ-04 | Micro-caption en-tête | Tokens consommés | « X tok » compte pendant le streaming (comportement S1 conservé), masqué à 0 ; correction `TourFini` sur completion_tokens | Usage serveur absent → estimation-seule, jamais de faux usage |
| E06-REQ-04 | Pourcentage conditionnel | Budget du tier NON chiffré (état courant) | « · X % du contexte » JAMAIS affiché (masqué par construction) | Budget chiffré présent (config) → affiché |
| E06-REQ-04 | Totaux par ligne | Fin de tour (`TourFini`) | Ligne « N messages · X tok » ; X = cumul session complété par l'`usage` serveur à chaque TourFini | Tour en estimation-seule → `tokens_est`, aucune invention |
| E06-REQ-04 | Place de la métrique | Toute session | Rien dans la barre de statut ; aucune barre de progression en P3 | — |
| INV-3 | Latence consignée | Tour sain | `turn_done` porte `usage` réel (si émis), `tokens_est`, `ttft_ms`, `tok_s` ; compteur corrigé à `TourFini` | Aucune surface UI de latence |
| E06-REQ-03 | Reprise (« Reprendre ») | Clic sur ligne terminée/non clôturée → chat relu (K4) | Fil relu + 3e temps « session terminée · relisible depuis Sessions » + ligne FAINT ; composer actif ; premier envoi CONTINUE le même fichier ledger (handle reattaché) | Zéro appel avant `Envoyer` (INV-1) ; fichier absent/corrompu → message honnête, jamais de duplication |
</frozen-after-approval>

## Code Map

- `bmad-core/src/ledger.rs` -- `lire_lignes`/`kind`/`Details` existent (Serialize seul) ; AJOUTER le résumé pur : `ResumeSession { id, agent, modele, date, nb_messages, tokens, close }` depuis `Vec<Value>` + reconstruction du fil (`RelectureLigne { role, texte, note }`). Zéro I/O, fixtures.
- `bmad-core/src/lib.rs` -- exporter les nouveaux types purs.
- `bmad-engine/src/lib.rs` -- `Session.id` (`#[allow(dead_code)]`, ~ligne 180) devient vivant : reprise d'un ledger existant (charger l'historique depuis ses lignes `message`, append au MÊME fichier, `session_start` à la renaissance du handle, Vivacite inchangée) ; `preparer_envoi` (~ligne 330) gagne le chemin « fichier existant ».
- `bmad-ui/src/rail.rs` -- `EtatSessions` (ligne 635) gagne lignes+vivacité ; `peindre_panneau_sessions` (729) : corps placeholder (802) remplacé par les lignes + état vide ; `couleur_dot_sessions` (312) devient d'état ; dot rail SESSIONS (503–510) pulsé si vivant ; astuce Sessions (ligne 92) honnête. Sélecteur inline et wordings S1 INTACTS.
- `bmad-ui/src/chat.rs` -- `EtatChat::honnetete()` (~ligne 170) gagne le 3e temps ; relecture du fil à l'ouverture (builder depuis le ledger) ; gate « · X % du contexte » ; compteur en-tête S1 CONSERVÉ (completion du tour courant).
- `bmad-ui/src/main.rs` -- pompage événements (629–646) : router `Vivacite`/`SessionCreee`/`TourFini` vers l'état Sessions MÊME sans chat ouvert ; rescanner le ledger à l'ouverture du panneau et à chaque fin de tour ; dispatch clic ligne (ouvrir/reprendre) ; `Souscrire` déjà envoyé au boot (528).
- `bmad-ui/src/reglages.rs` -- champ OPTIONNEL `budget_calibre: Option<usize>` (défaut None, non sérialisé si None) = destination de la calibration AD-6 ; le gate du pourcentage le lit.
- `_bmad-output/chat/*.jsonl` -- 4 fichiers réels des démos S1 (3 sans `session_end` → non clôturées, 1 avec → terminée) : fixtures réelles pour les tests + preuve redémarrage ; copier des copies sous `bmad-core/tests/fixtures/`.

## Tasks & Acceptance

**Execution:**
- [x] `bmad-core/src/ledger.rs` -- résumé de session pur + reconstruction du fil (partials → note) -- relecture INV-3 sans I/O dans le module ; tests fixtures (y compris ledger corrompu, session reprise).
- [x] `bmad-engine/src/lib.rs` -- reprise d'un ledger existant : historique chargé des lignes `message`, append au même fichier, `session_start` à la renaissance du handle, zéro appel avant `Envoyer` -- AD-5/INV-1 ; test stub.
- [x] `bmad-ui/src/rail.rs` -- lignes Sessions (dot + nom agent + sous-ligne d'état/date + « N messages · X tok »), état vide contractuel, dot rail pulsé, astuce honnête -- contrat mockup `sessions.png`.
- [x] `bmad-ui/src/chat.rs` -- relecture du fil à l'ouverture, 3e temps de l'arc, gate pourcentage -- EXPERIENCE § états + § tokens.
- [x] `bmad-ui/src/main.rs` -- routage événements → Sessions, rescans ledger, dispatch clic ligne/reprise -- le shell traduit, il ne décide pas.
- [x] `bmad-ui/src/reglages.rs` -- champ optionnel `budget_calibre` -- AD-6 : le pourcentage naîtra avec la calibration, pas avant.
- [x] tests purs UI + harnais headless -- lignes/dots/gestes (idiome `tests_couches`), relecture chat, reprise moteur sans réseau.
- [ ] revue visuelle AGENTS.md -- captures : lignes (live/terminée/non clôturée), dot rail pulsé en session vivante, cycle fermeture/relance, ledger vide, K4 + 3e temps, micro-caption en-tête ; dossier `evidence-e06-s2-*`.

**Acceptance Criteria:**
- E06-REQ-03: WHEN le moteur tient un handle ouverte pour une conversation, THEN son dot et le dot du rail shall pulser accent, FAINT « — » sinon.
- E06-REQ-03: WHEN l'app redémarre avec des sessions au ledger, THEN les lignes shall se relire « Session terminée » (vert) ou « non clôturée » (FAINT) selon `session_end`, sans dot live.
- E06-REQ-03: WHEN aucune session n'existe au ledger, THEN « Aucune session pour l'instant — ouvre-en une avec « ＋ Nouvelle conversation ». » shall s'afficher sans chiffre inventé.
- E06-REQ-04: WHEN des tokens sont consommés, THEN « X tok » shall compter en en-tête pendant le streaming et les lignes shall afficher « N messages · X tok » corrigés par l'`usage` serveur à `TourFini`.
- E06-REQ-04: WHEN le budget du tier n'est pas chiffré, THEN « · X % du contexte » shall rester masqué.
- INV-3: WHEN un tour se termine sainement, THEN `turn_done` shall porter `usage` (si émis), `tokens_est`, `ttft_ms`, `tok_s`, sans surface UI de latence.
- Global: WHEN `cargo test --workspace` et `cargo build --workspace` sont lancés, THEN ils shall être verts/sans warning bloquant, sans régression S1.
- Global (AGENTS.md 2026-12-17): la revue shall inclure vérification visuelle et fonctionnelle du rendu réel (captures avant/après consignées dans le plan).

## Implementation Notes

- 2026-12-22 : implémentation complète des 7 tâches d'exécution + tests. `cargo test --workspace` : 153 passés / 0 échoués (baseline S1 : 138) ; `cargo build --workspace` propre, zéro warning.
- Écart constaté vs plan : 5 fichiers ledger au lieu de 4 (`_bmad-output/chat/`) : 3 non clôturées, 2 terminées. Les 5 sont épinglés comme fixtures (`bmad-core/tests/fixtures/chat/`).
- Décision d'implémentation (non approuvée utilisateur, documentée dans le code) : quand une reprise cible un fichier différent pendant qu'un autre handle est vivant, le moteur écrit `session_end{raison:"user"}` sur l'ancien handle avant de relâcher. À confirmer ou révoquer.
- Wording du tri des lignes : plus récent d'abord ; séparateur de milliers = espace simple ; nom d'agent affiché « Name — Title » avec repli sur le code.

## Plan Change Log

## Review Triage Log

- 2026-12-22 (revue visuelle AGENTS.md, PARTIELLE — limitation consignée explicitement) : captures consignées dans `_bmad-output/evidence-e06-s2-sessions-cout/` (README.md inclus). Faits : `01-boot-cockpit.png` (dot rail FAINT au boot) ; `02-sessions-lignes.png` (panneau Sessions ouvert par clic réel : 5 lignes relues du ledger, 2 vertes « terminée », 3 FAINT « non clôturée », sous-lignes d'état/date, « N messages · X tok », placeholder E04 remplacé).
- Bloqué : captures interactives (K4 reprise, pulsation dot live, ledger vide, micro-caption, cycle fermeture/relance). Causes : injection d'entrée du MCP computer-use-linux morte (`click` → « Invalid URL », `press_key` → AccessDenied portail) ; trois dialogues de consentement « Bureau à distance » résiduels (xdg-desktop-portal-gnome, pid 5935) qui avalent les clics écran et ne sont pas fermables depuis cette session ; Xvfb :99 rend noir (wgpu/lavapipe) ; XWayland :0 n'a livré que le premier clic XTEST.
- Couverture compensatoire : états non capturés couverts par le harnais egui headless + tests d'intégration moteur (`cargo test --workspace` vert).

### Revue thorough — 2026-12-22 (lenses : blind-hunter, edge-case-hunter, verification-gap, intent-alignment ; diff `732331e`..arbre)

Méthode : chaque finding revérifié à l'endroit cité (code lu au-delà du diff, appelants/gards suivis) ; les findings verification-gap arrivent pré-vérifiés (preuve déposée, verdict rendu dessus). Verdicts : high/medium/low = mauvais outcome réel · false = réfuté · maybe-false = indécidable. Aucun high.

- E1 · `date_courte` panique sur un `ts` multioctet (blind-hunter + edge-case-hunter + claim « jamais de panic » falsifiée) — **medium**. Une ligne JSON valide avec `ts` non-ASCII (ex. 11 × `é`) passe `ts.len() < 10`, puis `ts[5..7]`/`ts[8..10]` tranchent en pleine frontière de caractère → panic dans la peinture UI. La matrice promet « fichier illisible : ligne honnête, jamais de panic ». Correction directe : `get(5..7)`/`get(8..10)` + contrôle de frontière caractère. → **patch** (E1).
- E2 · `charger_historique` sans validation des champs (blind-hunter whitelist rôle + edge-case-hunter `contenu` vide) — **low**. Une ligne corrompue avec `role:"system"` ou `contenu` absent/non-textuel entre dans l'historique envoyé au modèle (le rôle contourne « system prompt exclu » ; contenu vide possibilitynellement rejeté serveur). Les écritures du moteur n'émettent jamais ces valeurs — edge fichier corrompu seulement. Correction directe : whitelist `user`/`assistant`, ignorer les lignes sans `contenu` textuel. → **patch** (E2).
- E3 · `attente.reprise` périmée détourne « Nouvelle conversation » (blind-hunter) — **medium**. Vérifié main.rs:950-960 : `agent_choisi` n'agit que si `chat.is_none()`. Après un clic sur une ligne terminée (K4 relu, `attente{reprise:Some(x)}` en attente), ouvrir le sélecteur et choisir un agent est silencieusement ignoré ; le prochain `Envoyer` reprend le fichier x au lieu d'une conversation neuve. Correction : dans l'état relu (`relue && !session_creee`), un choix d'agent vaut intention de nouvelle conversation — reconstruire un `EtatChat` neuf + envoyer `OuvrirSession{reprise:None}`. → **patch** (E3).
- E4 · « fichier absent/corrompu → message honnête » non implémenté (blind-hunter + claim edge-case-hunter) — **medium**. La matrice (ligne Reprise, colonne erreur) promet un message honnête ; au lieu : `unwrap_or_default()` silencieux côté main.rs ET moteur → reprise vide sans signal utilisateur. Atteignable : un fichier illisible rend une ligne « 0 messages · 0 tok » ; y cliquer donne un K4 vide sans explication. Correction : distinguer échec de lecture / fil vide au dispatch et surfacer une ligne honnête (mécanisme `erreur` existant). → **patch** (E4).
- E5 · Reprise pendant qu'un autre handle est vivant — collision sous-spécifiée (blind-hunter « décision non approuvée » + edge-case-hunter tour en vol + contamination constatée à l'orchestration) — **medium**. Trois mauvais outcomes vérifiés : (1) le chemin de relâchement (`preparer_envoi`) n'envoie jamais `true` sur le `annulation` watch de l'ancien handle → un tour en vol continue d'appendre messages/`turn_done` au vieux ledger APRÈS `session_end{raison:"user"}` ; (2) l'UI bascule le chat en K4 relu AU CLIC pendant que l'ancien handle stream encore → ses `Delta` (même clé pilote « principale ») s'appendent aux bulles relues ; (3) la sémantique livrée est celle que l'implémenteur elle-même flag « à confirmer ou révoquer ». L'intent figé est muet sur la collision (intent-alignment R3 : lectures (a) relâcher / (b) refuser / (c) second handle — l'intent n'en choisit aucune). → **intent_gap** — loopback : HALT, question à Gilles (Q1 ci-dessous). Pas de revert : rien n'est committé ; sa réponse décide d'un petit patch (confirmer (a) + annulation + garde de contamination) ou d'une renégociation.
- E6 · `relire_fil` catch-all invente « première tentative interrompue » (blind-hunter + edge-case-hunter) — **low**. Tout partiel avec `interrompu` absent/inconnu (et tout partiel de `tentative` ≥ 2 avec `interrompu:"erreur"`) est labelé « première tentative interrompue » — wording EXPERIENCE réservé à la première tentative ; état inventé hors de l'ensemble fixe {user, erreur}. Correction directe : bras explicites `Some("user")`/`Some("erreur")`, sinon `None`. → **patch** (E6).
- E7 · Le gard de naissance de `resume_session` clé sur `agent.is_empty()` (edge-case-hunter + autre finding verification-gap) — **low**. Un premier `session_start` sans `agent` laisse un start de renaissance ultérieur écraser agent/modele/date — le résumé rapporte la renaissance au lieu de la naissance (fichiers corrompus/reprise seulement). Correction directe : clé sur la première occurrence (`!vu_session_start`). → **patch** (E7).
- E8 · Glu shell non testée — trois critères tracés en dépendent (verification-gap ×3, pré-vérifiés ; intent-alignment concord) — **medium**. (1) Routage `SessionCreee`/`Vivacite` → `sessions.vivante` (contrat dot INV-2) : supprimer/inverser un bras et le dot ment avec la suite verte ; (2) câblage `TourFini` → flag rescan (E06-REQ-04 totaux corrigés) : le supprimer et les lignes gardent des comptes périmés toute la session ; (3) dispatch clic ligne → `OuvrirSession{reprise:Some(id)}` + `appliquer_relecture` (continuation même fichier Q1) : envoyer `None` et « Reprendre » frappe SILLECIEUSEMENT un NOUVEAU fichier. Les trois vivent dans la glu binaire `main.rs` ; les tests moteur fournissent eux-mêmes `reprise`, les tests rail s'arrêtent au geste. Correction selon l'idiome du dépôt : extraire mapping événement→vivante, prédicat de rescan et décision de dispatch en fonctions pures testées. → **patch** (E8).
- E9 · Débordement silencieux au-delà du viewport du panneau (blind-hunter) — **low**. Les lignes au-delà de ~8 sont larguées par `break` sans signal « +N » ; 5 sessions existent déjà, 9+ est à proximité ; la matrice figée dit « une ligne par fichier ». Le plan a tracé la ligne (« scroll en P4 ») où l'intent ne l'a pas fait → route intent_gap, jamais patch/defer. → **intent_gap** — replié dans le halt (question Q2 ci-dessous).
- E10 · Le test fixture ne filtre pas `.jsonl` (blind-hunter) — **low**. `ledger_reel.rs` itère chaque entrée de `tests/fixtures/chat/` alors que le code production filtre l'extension ; ajouter un README au dossier fixtures casse l'assertion de compte / panique au `read_to_string`. Correction directe : filtrer `.jsonl`. → **patch** (E10).
- E11 · Saut de ligne final manquant dans trois fichiers ajoutés par ce changement (blind-hunter) — **low**. `_bmad-output/evidence-e06-s2-sessions-cout/README.md`, ce plan, `bmad-core/tests/ledger_reel.rs` (vérifié xxd). Correction directe : ajouter le newline. → **patch** (E11).
- E12 · `bmad-core/src/ledger.rs` sans newline final (blind-hunter) — **low**, PRÉEXISTANT. Vérifié : la baseline 732331e se termine aussi `}` sans `0a` — non introduit par ce changement. → **defer** (consigné dans deferred-work.md).
- E13 · Bruit de test `lire_lignes("".to_owned().as_str())` (blind-hunter) — **low**. La signature reste `fn lire_lignes(brut: &str)` (vérifié) — reliquat d'une expérience abandonnée ; bruit pur. Correction directe : revenir à `""`. → **patch** (E13).
- E14 · Wording mort « Panneau à venir » + commentaire périmé pour SESSIONS (autre finding verification-gap) — **low**. `items()[SESSIONS]` porte encore `VueAttente.corps` « Panneau à venir… » et une astuce statique ; `Couche::Attente(SESSIONS)` route vers `peindre_panneau_sessions` (rail.rs:1300) — les deux sont inatteignables aujourd'hui, mais si le repli était atteint il rendrait un texte malhonnête au-dessus d'un panneau fonctionnel, et le commentaire « le corps placeholder survit INTACT » est désormais faux. Correction directe : mettre à jour/supprimer. → **patch** (E14).
- E15 · Rescan synchrone à chaque `TourFini`/`SessionCreee`, panneau fermé ou non (blind-hunter) — **false** à l'échelle actuelle. Mesuré : 5 ledgers, ~200 KB au total — un rescan complet + scan roster est sous la milliseconde par fin de tour ; le tort nommé (à-coups de frame) exigerait des tailles de ledger que ce build ne contient pas. À réévaluer quand les sessions P4 s'accumuleront. Sans action.
- E16 · Traversée de chemin via l'id `reprise` non assaini (edge-case-hunter) — **false**. Les ids proviennent de `file_stem()` de fichiers énumérés DANS `_bmad-output/chat` par `rescanner_ledgers` ; une racine de fichier ne peut pas contenir de séparateur de chemin, et le seul appelant de `OuvrirSession` est bmad-ui dans ce workspace. Aucun appelant externe n'existe.
- E17 · Les partiels nourissent l'historique modèle comme messages complets (blind-hunter) — **false**. Le wording figé est « historique chargé des lignes `message` » — les partiels SONT des lignes `message` ; le ledger est la vérité (la conversation a réellement atteint ce point) ; la note FAINT sert le lecteur humain. Implémenté comme écrit, Design Notes d'accord.
- E18 · `appliquer_relecture` ne sème jamais `tour_courant` (blind-hunter) — **false**. Vérifié : `tour_courant` n'est rendu nulle part (grep : champ + constructeur + affectation `TourDemarre` seulement) ; le `TourDemarre` moteur porte le vrai numéro de tour et resynchronise au premier tour de la session reprise. Aucun désync observable.
- E19 · Deux sources de roster peuvent diverger (blind-hunter) — **false**. Vérifié : le sélecteur (`entrer_selecteur`, rail.rs:836) et l'appelant du rescan (main.rs) utilisent tous deux `bmad_core::scanner_roster` sur `.agents/skills` — même fonction, même dossier. Les noms ne peuvent pas diverger.
- E20 · `date_courte` ne valide pas le jour (« 99 déc ») (edge-case-hunter) — **low, rejeté**. Exige un champ jour corrompu ; texte de sous-ligne cosmétique ; la correction ajoute des gardes de validation (au-delà d'une correction directe) et la rencontre quotidienne est peu probable.
- E21 · Wording périmé « 4 fichiers… 1 terminée » dans la section Verification du plan (blind-hunter) — **false** en tant que finding code : plan-file seul, ne nomme aucun défaut ni écart dans le code (règle : rejeter). Les Implementation Notes documentent déjà 4→5. Wording corrigé sur place pour l'exécutabilité de la checklist (section non figée).
- E22 · La pulsation live n'a pas de surface testable ; capture pulsation bloquée (intent-alignment) — **false**. La pulsation est un échantillon `sin` à la peinture ; aucune surface automatique n'existe par design (les tests assertent le mapping couleur) ; la capture manquante fait partie de la limitation d'environnement AGENTS.md explicitement déclarée avec couverture compensatoire.
- E23 · Champs `turn_done` vérifiés par artefact plutôt qu'assertion exécutée (intent-alignment) — **false**. Comportement S1 préservé — ce changement ne touche aucun code writer ; les tests d'intégration S1 couvrent l'émission `TourFini` (usage/tokens_est/ttft_ms/tok_s) et le `cat` de cette exécution a vérifié que les 9 vraies lignes `turn_done` portent les quatre champs.
- E24 · Le cycle redémarrage n'a aucune preuve rendue (intent-alignment) — **false**. Les captures 01/02 SONT l'état post-redémarrage (lancement neuf de l'app sur les 5 ledgers démo : dot rail FAINT + lignes relues 2 vert/3 FAINT) ; la règle de clôture (session_end écrit à la sortie) est couverte par S1 et `resume_session_reprise` couvre le crash en pleine reprise.
- E25 · Sous-ligne « Session du <date> · terminée » vs matrice « Session terminée » (intent-alignment) — **false**. Les Design Notes approuvées + mockup `sessions.png` prescrivent la sous-ligne datée ; le « Session terminée » nu existe quand la date manque (les deux wordings testés dans `sous_titres_et_comptes_des_lignes`).
- E26 · Claim verbatim de la ligne FAINT K4 invérifiable depuis le diff (intent-alignment) — **false**, le claim TIENT : vérifié contre EXPERIENCE.md:120 — « Session terminée — le transcript est relu depuis le ledger à chaque ouverture. » correspond exactement à `W_SESSION_TERMINEE_FIL`.
- E27 · Un fichier ILLISIBLE rend une ligne non clôturée au nom vide (intent-alignment) — replié dans E4 (surface ligne panneau : honnête au « jamais de panic » ; surface clic = E4).

**Regroupement et routes** : E1, E2, E3, E4, E6, E7, E8, E10, E11, E13, E14 → **patch** (un lot unique au sous-agent d'implémentation step-03, après résolution des questions tienne). E12 → **defer** (deferred-work.md). E5 (Q1 confirmation collision reprise), E9 (Q2 accept P3 sans débordement) → traités à la décision Gilles. Findings false rejetés sur leur réfutation (E15–E27). Aucun high.

### Session correctifs post-build — 2026-12-22 (deux bugs signalés par Gilles + compléments E5/E8 ; revue visuelle reprise)

Contexte : build livré puis deux bugs signalés par Gilles : « la fenêtre de session ne s'ouvre plus du tout » et « la barre de scrolling vertical est décalée dans la fenêtre Documents ». Rien n'était committé (baseline `732331e`). État à l'arrivée : correctifs E1–E14 patchés mais non vérifiés visuellement, test bmad-ui en échec, 3 warnings « never used ».

- **Bug 1 — Sessions inopenable (régression introduite par le patch E14)** — **medium, corrigé**. Cause racine : E14 a mis `attente: None` pour SESSIONS dans `items()` (rail.rs) alors que `ouvrir_couche` utilisait `attente.is_some()` comme déclencheur de push de `Couche::Attente(i)` → le clic/Entrée ne poussait plus aucune couche. Correction : bras dédié `else if i == SESSIONS { self.couches.push(Couche::Attente(i)); }` dans `ouvrir_couche` (même idiome que Réglages), commentaires alignés, test de non-régression `icone_rail_selection_et_placeholder_selon_matrice` (+ assertion structurelle `items[SESSIONS].attente.is_none()` dans `rail_structure_selon_comp`). Le bug de TEST qui masquait la vérification (pile non vidée avant l'assertion SESSIONS) a aussi été corrigé. Vérifié visuellement : panneau Sessions ouvert via le chemin clavier (Tab + Entrée → même `ouvrir_couche` que le clic) — captures `fix-04`/`fix-09`.
- **Bug 2 — thumb Documents décalé (finding NOUVEAU, préexistant depuis E04/S1)** — **medium, corrigé**. Cause racine : `peindre_thumb` centre la pilule (`Rect::from_center_size`) mais le call site (`documents_view.rs`) lui passait `y_thumb` = bord HAUT → thumb peint décalé de moitié vers le haut, à cheval hors du panneau (mesuré pixels : pilule y 0→394 traversant titlebar et backdrop, alors que le corps commence à 176). Correction : géométrie pure `geometrie_thumb(hauteur_corps, hauteur_contenu, scroll, p)` avec invariant « thumb dans le corps » + test `geometrie_thumb_tient_dans_le_corps` ; call site recentre (`y_thumb + thumb_len/2`). Vérifié visuellement : thumb [176→612] dans la carte, titlebar propre — captures `fix-15` (avant) / `fix-17` (après).
- **E5 complété (décision Gilles Q1a)** — les deux gardes promises manquaient. (1) Annulation du tour en vol : `relacher_ancien` pose `relache` puis émet `annulation.send(true)` AVANT le relâchement (`session_end{raison:"user"}` + retrait registre + snapshot Vivacite) — utilisé à la fois par `preparer_envoi` (filet de sécurité) et par le handler `OuvrirSession` (le clic « Reprendre » EST le geste : relâcher maintenant plutôt qu'au premier envoi, sinon les Delta de l'ancien handle contaminent le chat relu affiché). (2) Garde de contamination : champ `relache: AtomicBool` sur `Session` — un handle relâché n'émet plus AUCUN événement UI (Delta, TourDemarre, TourAnnule, TourFini, TourErreur gardés) ; son ledger continue tout (règle d'or : partiel + turn_abort + session_end). Côté UI : la branche `Tuer` du routage pose `sessions_a_rescanner` pour que la ligne relâchée relise honnêtement son état. Test d'intégration `reprise_pendant_tour_vivant_annule_sans_contamination` : tour en vol → clic reprise → silence moteur prouvé 300 ms + ledger vieux fichier honnête + ré-attach même fichier au premier envoi.
- **E8 complété (câblage réel)** — les trois fonctions pures du patch (« mapping_evenement_vivante », « predicat_rescan », « dispatch_clic_ligne ») étaient des copies MORTES (warnings « never used ») dont la sémantique divergeait de la production (Vivacite présent renvoyait la clé au lieu de conserver le handle ; prédicat rescan oubliait `SessionCreee` pilote ; commande de reprise avec agent/modele vides et `session: id_ligne` au lieu de `SESSION_CLE`). Réécrites fidèlement + CÂBLÉES : la boucle d'événements et le dispatch clic passent par elles (`main.rs`) — la suite garde désormais LE routage réel, conformément au finding (« supprimer/inverser un bras et le dot ment avec la suite verte » doit devenir impossible). Tests réalignés sur la sémantique fidèle.
- **Revue visuelle AGENTS.md — reprise partielle, limitations consignées** : injection d'entrée à nouveau vivante pour `press_key`/`scroll`/`drag` ; EN CHARGE le clic pointer direct (`click` → « Invalid URL » systématique, route pixelflux sans `PIXELFLUX_CU`, sans repli portail) — contourné par `drag` à distance nulle/micro (press+release) sachant que le portail injecte en coordonnées ÉCRAN globales (fenêtre posée à 353,216) et non crop fenêtre. Vérifié : ouverture Sessions (clavier), lignes relues du ledger, clic ligne → K4 relu (fil + caption honnête + composer actif), clic hors panneau → pop, cycle fermeture/relance, thumb Documents avant/après. NON vérifié visuellement (états non atteignables sans serveur d'inférence ni ledger vide — ne pas toucher aux données réelles) : pulsation dot live, état ledger vide — couverts par harnais headless + tests (`sessions_etat_vide_contractuel`, mapping couleur dot).
- **Comptes** : `cargo test --workspace` = 156 verts / 0 échec (baseline S1 : 138) ; `cargo build --workspace` = 0 warning (les 3 « never used » E8 disparaissent par le câblage).

## Design Notes

- **Deux sources, deux rôles** : le ledger prouve le PASSÉ (terminée/non clôturée, totaux, fil relu) ; `Vivacite`/`SessionCreee` prouvent le PRÉSENT (handle ouverte). Une ligne n'est « live » que si la vivacité contient le handle dont le `SessionCreee` a donné l'id du fichier. Règle d'état au ledger : `session_end` APRÈS le dernier `session_start` → terminée, sinon non clôturée (une reprise qui crash relit donc honnêtement « non clôturée »).
- **Quantité tokens cohérente partout** : complétion (même quantité que l'estimation live, correctif P3 de S1). En-tête = tour courant (S1 conservé, pas de régression) ; ligne = cumul session, corrigé à chaque `TourFini` (`usage.completion` si présent, sinon `tokens_est`). Le mockup égalité en-tête/ligne est un cas mono-tour.
- **Gate du pourcentage** : `budget_calibre` optionnel de la config app (XDG), défaut None → masqué par construction tant que la calibration Winston n'a pas eu lieu (AD-6) ; aucun code ne calcule un % sur le 16 384 provisoire.
- **Relecture du fil** : les bulles affichées viennent du ledger (partials → note FAINT `Interrompu`/`PremiereTentative`) ; la ligne rouge d'erreur est transitoire (elle ne survit pas à la relecture — le FAINT est la persistance honnête). Pendant un tour vivant, les événements streament PAR-DESSUS la relecture (même contenu : le ledger est écrit à chaque étape).
- **Reprise** : `OuvrirSession` porte un id de fichier optionnel ; au premier envoi, append au fichier existant + `session_start` (AD-5 : renaissance du handle) ; historique = lignes `message` du fichier (system prompt exclut, assemblé à chaque tour). Zéro appel réseau avant `Envoyer`.
- **Pulsation** : échantillonnage au mur + `request_repaint` tant qu'un dot vivante existe (idiome ping ring / caret chat) — jamais un timer caché.
- **Sous-lignes des lignes** : « Session en cours · suivie dans le ledger » / « Session du <date> · terminée » / « Session du <date> · non clôturée » (mockup `sessions.png`) ; date = `ts` du premier `session_start`. « N messages » = nombre de lignes `message` (partials compris — le ledger est la vérité).

## Verification

**Commands:**
- `cargo test --workspace` -- expected: tous les tests verts (nouveaux résumés/relecture/reprise inclus), zéro régression S1 (138 existants).
- `cargo build --workspace` -- expected: build propre, zéro warning bloquant.
- `cat _bmad-output/chat/*.jsonl` -- expected: ledger AD-4 lisible ; `turn_done` porte usage/tokens_est/ttft_ms/tok_s après un tour réel.

**Manual checks (revue visuelle AGENTS.md, captures dans `_bmad-output/evidence-e06-s2-*`):**
- `cargo run` → Sessions : lignes relues du ledger (les 5 fichiers des démos S1, figés le 2026-12-22 : 3 non clôturées FAINT, 2 terminées vert) + totaux ; dot rail FAINT « — ».
- Tour réel contre LM Studio : dot Sessions + dot rail pulsent accent pendant le handle ; « X tok » en en-tête ; ligne Sessions corrigée à la fin du tour.
- Fermer l'app puis relancer : plus de dot live ; lignes relues terminée/non clôturée ; clic sur une ligne terminée → chat relu K4 + 3e temps + composer actif ; envoi → continue le MÊME fichier ledger.
- Ledger vide (dossier déplacé provisoirement puis restauré — données runtime gitignorées) : « Aucune session pour l'instant… », aucun chiffre.
- Rien dans la barre de statut ; aucun « % du contexte » affiché (budget non chiffré).
