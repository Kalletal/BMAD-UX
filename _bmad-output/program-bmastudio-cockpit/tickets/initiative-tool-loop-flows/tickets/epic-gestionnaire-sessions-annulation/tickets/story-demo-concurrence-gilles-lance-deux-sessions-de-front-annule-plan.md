---
title: "Démo concurrence : Gilles lance deux sessions de front, annule l'une — dots et badge sur preuve (E09 S3)"
type: feature
ticket: '3'
created: '2026-12-23'
status: ready-for-dev
baseline_revision: '' # capturé au step-03 avant tout changement
route: full
route_source: auto
risk: medium
review: thorough
review_source: pinned
lenses_ran: []
review_loop_iteration: 0
context:
  - AGENTS.md
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/EXPERIENCE.md
  - _bmad-output/evidence-e08-s5-pilote/README.md
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E09-REQ-13 · Invariants : INV-1, INV-2, INV-3 · OKR : aucun (`okrs: []`).

**Problem:** La machinerie concurrence (S1, moteur) et le panneau honnête à N (S2, UI) sont livrés et testés, mais jamais exercés VUS LIVE depuis la fenêtre : rien ne prouve que deux sessions de front portent chacune un tour d'outils E08, que deux dots pulsés s'allument sur preuve, qu'une annulation croisée acquitte avec partiel sans toucher l'autre, et que le badge reste cohérent.

**Approach:** Story de preuve — démo sur le build réel (modèle réel `qwen4-35b-a3b`, endpoint configuré `tools:true` vérifié) : deux sessions de front par la voie S2 « neuve + reprise » (clés distinctes, handles côte à côte), annulation « ■ Arrêter » de l'une pendant que l'autre streame, revue visuelle AGENTS.md avec captures datées au plan + relecture ledger brute (`cat` + jq). **Aucun code attendu.**

**Décisions (Gilles, 2026-12-23)** : sessions de la démo = A nouvelle conversation skill `bmad-agent-po` (Sofia) + B reprise du ledger `20261223-143341-838a` ; démo menée par l'agent via MCP computer-use-linux (précédent E08 S5 — instance dédiée sur :0, clics par drag à distance nulle, clavier portail), Gilles tranche les écarts le cas échéant.

## Boundaries & Constraints

**Always:** INV-1 (boot + navigation avant tout geste = zéro appel modèle, zéro ledger nouveau) · INV-2 (chaque dot = handle moteur ouverte — jamais deviné) · INV-3 (ledger JSONL propre par session sous `_bmad-output/chat/`, aucun fichier partagé) · vocabulaires gelés : dots E06, wordings K0–K4 (« Réponse interrompue à ta demande. »), astuce V9 comptée f(0)/f(1)/f(N≥2) · build réel + modèle réel, racine = le dépôt · captures datées avant/pendant/après consignées au plan (AGENTS.md).

**Never:** aucune modification de code engine/core/ui — tout écart révélé par la démo se replie sur les plans S1/S2 (encore en revue, décision Gilles 2026-12-23) ou le backlog, jamais un patch ad hoc hors story · aucune mutation du ticket tree réel en démo · aucune écriture hors `_bmad-output/evidence-e09-s3-demo-concurrence/` + `_bmad-output/chat/` (artefacts de démo) · ne pas piloter l'instance ouverte par Gilles — instance dédiée lancée par l'agent (précédent E08 S5, OQ 1) · aucune preuve fabriquée ni capture inexistante revendiquée · pas d'annulation groupée ni vues parallèles (P6/INIT-06) · débit jamais promis en P4 (gate P6).

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| E09-REQ-13 | Deux sessions de front (build réel, modèle réel) | A neuve (clé « principale ») + B reprise (clé = id ledger), chacune avec prompt porteur d'outils E08 | Deux tours d'outils E08 — un par session, boucle héritée (REQ-05) | Arrêt typé si borne serveur — jamais un hang |
| E09-REQ-13 | Les deux sessions vivantes | `SessionCreee` ×2 clés distinctes au pompage | Panneau Sessions : un dot PULSÉ par ligne, chacun sur la preuve de SON handle ; rail pulsé + astuce « 2 sessions en cours » | Dot FAINT sinon (INV-2) |
| E09-REQ-13 | « ■ Arrêter » sur A pendant que B streame | Clic Annuler sur la session reliée à A, plein flux partiel | A : `TourAnnule` + partiel préservé (note K3a FAINT) ; B : `TourFini`, fil et ledger intacts, AUCUN abort | Acquit borné — jamais un hang |
| E09-REQ-13 | L'autre continue après l'annulation | B streame pendant l'acquit de A | B continue sans rupture : ledger B grossit, `TourFini` tracé, rescan UI levé | — |
| E09-REQ-13 | Badge pendant la démo | Deux lignes vivantes affichées | Dot rail + astuce = comptage des lignes vivantes — jamais en déviation du panneau | — |
| E09-REQ-13 | Revue visuelle consignée | Démo menée via MCP computer-use-linux | Captures datées avant/pendant/après + README déroulé dans le dossier evidence ; tout écart = finding daté localisé | Route pointer cassée : drag à distance nulle (précédent S5) |
| INV-1 | Boot + navigation avant tout geste | App lancée, navigation Sessions/Documents | Zéro requête modèle, zéro ledger nouveau (`ls` avant/après identique) | — |
| INV-2 | Dots sur preuve | Handles ouverts seulement | Chaque dot allumé = handle ouverte de SA ligne ; extinction sur preuve uniquement | Jamais de faux vert |
| INV-3 | Relecture après démo | `cat` + jq sur les deux ledgers | Deux fichiers JSONL DISTINCTS ; lignes cloisonnées par session ; `v:1` partout ; A porte `turn_abort`, B son `TourFini` | — |
</frozen-after-approval>

## Code Map

Zéro modification de code attendue — la démo CONSOMME la machinerie livrée. Ancres vérifiées 2026-12-23 (post-patches revue S1/S2) :

- `bmad-ui/src/main.rs` -- LECTURE SEULE. `agent_choisi` (l.1090-1119 : nouvelle conversation → clé `SESSION_CLE = "principale"` + `OuvrirSession{reprise: None}`) ; clic ligne (via `decision_clic_ligne` → `Relier` : relecture + `lier_panneau_vivant`, ou `Reprendre` : `OuvrirSession{session: id, reprise: Some(id)}`) ; pompage événements.
- `bmad-ui/src/rail.rs` -- LECTURE SEULE. `statut_session` (l.397, dot par id de ligne), `astuce_sessions` (l.484, V9), `maj_vivantes` (l.2298, preuve `SessionCreee`/`Vivacite`), `predicat_rescan` (l.2323), `decision_clic_ligne` (l.2355), `lier_panneau_vivant` (l.2385), `rescanner_ledgers` (l.517, roster `_bmad-output/chat/`).
- `bmad-ui/src/chat.rs` -- LECTURE SEULE. `appliquer_relecture` (l.330 : phase `Repos`) ; `appliquer` (`Delta` → `Streaming`, `TourAnnule` → note `Interrompu` K3a) ; `W_ARRETER = "■ Arrêter"` (l.45, phases Attente/Streaming) ; règle d'or : le partiel ne disparaît jamais.
- `bmad-engine/src/lib.rs` -- LECTURE SEULE. `OuvrirSession.reprise` (l.74-78, l.440-463 : reprise = MÊME fichier, append ; ne relâche qu'un handle de MÊME clé) ; `Envoyer` écrit le message utilisateur AU SENDING (l.729-745) ; acquit annulation (l.1355-1372 : `TourAnnule{partiel}` + `TurnAbort{texte_recu}` au ledger, UI toujours notifiée si non relâché) ; handles survivent aux tours (AD-5).
- `_bmad-output/evidence-e08-s5-pilote/README.md` -- runbook précédent : route visuelle MCP (instance dédiée :0, `click` cassé « Invalid URL » → drag à distance nulle = clic effectif, clavier portail effectif), INV-1 par listings, relecture ledger.
- `_bmad-output/chat/` -- 8 fichiers JSONL au 2026-12-23 ; le plus récent `20261223-143341-838a.jsonl` = ledger pilote E08 S5 — **reprise B confirmée par Gilles 2026-12-23**.
- Config app `~/.config/bma-studio/config.toml` -- déjà `qwen4-35b-a3b` @ `http://100.122.213.77:1234/v1` (serveur joignable, `tools:true` vérifié 2026-12-23) ; snapshot avant/après, pas d'XDG isolé nécessaire (config stable depuis S5).

## Tasks & Acceptance

**Execution:**
- [ ] Harnais -- `cargo build --workspace` + `cargo test --workspace` verts, zéro warning ; snapshot config + `ls _bmad-output/chat/` AVANT démo (attendu 8 fichiers) ; re-vérifier `GET /v1/models` (`tools:true`).
- [ ] Route visuelle -- instance dédiée `bmad-ui` lancée sur :0 (MCP computer-use-linux, précédents S4/S5) ; screenshot de vérification d'abord ; NE PAS toucher une instance ouverte par Gilles.
- [ ] Boot + INV-1 -- navigation Sessions puis Documents sans aucun geste pilote ; `ls _bmad-output/chat/` inchangé ; captures.
- [ ] Session A (neuve) -- « ＋ Nouvelle conversation » → skill `bmad-agent-po` (Sofia) → prompt porteur d'outils E08 (proposition au runbook, long : le tour doit encore streamer au geste d'annulation) → dot A pulsé sur preuve.
- [ ] Session B (reprise) -- panneau Sessions → clic sur la ligne `20261223-143341-838a` → `Reprendre` → prompt porteur d'outils E08 → SECOND dot pulsé ; rail pulsé + astuce « 2 sessions en cours » ; capture dots multiples + badge.
- [ ] Annulation croisée -- clic sur la ligne VIVANTE de l'une (Relier : relecture + liaisons ; attendre que le flux reparte → « ■ Arrêter » visible) → « ■ Arrêter » pendant que l'autre streame → acquit `TourAnnule` partiel (K3a note FAINT, partiel préservé) → l'autre continue sans rupture (ledger qui grossit, `TourFini`, rescan) ; captures avant/pendant/après.
- [ ] Relecture ledgers -- `cat` + jq sur les deux fichiers : JSONL distincts, lignes cloisonnées par session, `v:1` partout, `turn_abort` côté annulée, couples `{tour,appel}` côté outil.
- [ ] Consignation -- captures + README déroulé daté dans `_bmad-output/evidence-e09-s3-demo-concurrence/` ; findings éventuels (écart visuel ou comportemental) datés et localisés AU PLAN ; écart moteur/UI révélé → repli sur les plans S1/S2 (en revue) ou entrée backlog — jamais de patch hors story.

**Acceptance Criteria:**
- E09-REQ-13: WHEN Gilles lance deux sessions de front depuis la fenêtre, THEN chacune shall porter un tour d'outils E08.
- E09-REQ-13: WHEN les deux sessions sont vivantes, THEN le panneau Sessions shall afficher un dot allumé par session — chacun sur la preuve de son handle.
- E09-REQ-13: WHEN Gilles annule l'une des deux sessions vivantes, THEN le moteur shall acquitter ce tour avec son partiel préservé (K3a).
- E09-REQ-13: IF une session est annulée, THEN l'autre session shall continuer de tourner — sans rupture de flux, sans ledger touché.
- E09-REQ-13: WHEN les deux lignes sont affichées, THEN le badge Sessions shall rester cohérent avec les lignes vivantes — jamais en déviation du panneau.
- E09-REQ-13: WHEN la démo est menée, THEN la revue visuelle AGENTS.md shall être consignée avec captures datées dans le plan du ticket.
- INV-1: IF aucune action explicite n'a été faite, THEN le moteur shall n'émettre aucun appel modèle ni aucun appel d'outil — zéro ledger nouveau au boot et à la navigation.
- INV-2: IF un dot est affiché allumé, THEN il shall reposer sur un handle moteur ouverte de sa propre ligne — sinon FAINT, jamais deviné.
- INV-3: WHEN la démo est relue, THEN les deux sessions shall avoir écrit leur ledger JSONL propre sous `_bmad-output/chat/` — aucun fichier partagé.

## Implementation Notes

## Plan Change Log

## Review Triage Log

## Design Notes

- **Route `full` malgré zéro code attendu** : précédents E08 S5 (même forme : story de preuve hitl) + S1/S2 du même epic ; CHECKPOINT 1 donne à Gilles son feu avant de brûler de vrais tokens et d'écrire de vrais ledgers ; la matrice EST le contrat de la démo (supprimée en oneshot).
- **Voie de démo « neuve + reprise »** (Design Notes S2) : deux conversations neuves simultanées ne sont pas offertes par la fenêtre aujourd'hui (clé unique « principale », sémantique CONTINUE E06) ; la voie contractée = A neuve (clé « principale », fichier naît au premier envoi) + B reprise d'une ligne morte (clé = id de SON ledger, append au MÊME fichier) → deux clés distinctes, handles côte à côte.
- **Chaîne Relier → « ■ Arrêter »** : la relecture pose `Phase::Repos` ; les `Delta` en vol de la session visée (le panneau est désormais lié À SA clé, REQ-12) remettent `Streaming` → le bouton revient. Risque de timing : pendant une phase outil (pause script/approbation) le bouton peut être absent — règle du runbook : cliquer quand la bulle grossit ; si le tour s'est achevé trop tôt, relancer avec un prompt plus long (finding daté si répété).
- **Handles survivent aux tours** (AD-5/REV-10, interprétation tracée S2) : après l'annulation, le dot de l'annulée RESTE allumé (handle encore ouverte — honnête, INV-2) et le badge reste à 2. C'est le comportement contracté, pas une déviation : l'annulation acquitte un TOUR, pas une session.
- **Badge/astuce au survol** : la preuve live la plus robuste = dot rail pulsé + lignes du panneau ; l'astuce V9 au survol dépend du pointeur (cassé en MCP — drag à distance nulle seulement pour les clics) ; si non atteignable en MCP, le consigner comme limite et la laisser vérifier visuellement par Gilles (précédent S2).
- **Config réelle conservée** : le fichier `~/.config/bma-studio/config.toml` porte déjà la config de démo (écrit par l'app elle-même lors de S5) ; snapshot avant/après pour prouver qu'aucune réécriture surprise n'a lieu — pas d'XDG isolé (l'isolation S5 répondait à une config en cours d'écriture, plus d'actualité).

## Verification

**Commands:**
- `cargo test --workspace` -- expected: suite verte (baseline inchangée — la démo ne change aucun code).
- `cargo build --workspace` -- expected: compilation propre, zéro warning.
- `ls _bmad-output/chat/` avant démo puis après -- expected: identique au boot+navigation (INV-1) ; après la démo : +1 fichier (A neuve), B append à son fichier existant.
- Relecture `cat` + jq des deux ledgers de la démo -- expected: JSONL distincts, cloisonnement par session, `v:1`, `turn_abort` côté annulée.

**Manual checks (revue visuelle AGENTS.md — obligatoire, règle du dépôt):**
- Instance réelle lancée et gardée ouverte ; captures datées : boot/repos, dots multiples (deux lignes pulsées), badge/astuce cohérents, « ■ Arrêter » pendant que l'autre streame, acquit partiel K3a de l'annulée, l'autre achevé sans rupture. Si l'environement rend une étape impossible (pointeur MCP, serveur), le dire explicitement au plan — jamais l'omettre en silence.
