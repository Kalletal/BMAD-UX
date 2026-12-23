---
title: "Démo concurrence : Gilles lance deux sessions de front, annule l'une — dots et badge sur preuve (E09 S3)"
type: feature
ticket: '3'
created: '2026-12-23'
status: done
baseline_revision: 'c8fe592f9e58d22a7ca48ee797db26a168c18bee' # capturé au step-03 avant tout changement
route: full
route_source: auto
risk: medium
review: thorough
review_source: pinned
lenses_ran: [blind-hunter, edge-case-hunter, verification-gap, intent-alignment]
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
- [x] Harnais -- `cargo build --workspace` + `cargo test --workspace` verts, zéro warning ; snapshot config + `ls _bmad-output/chat/` AVANT démo (attendu 8 fichiers) ; re-vérifier `GET /v1/models` (`tools:true`).
- [x] Route visuelle -- instance dédiée `bmad-ui` lancée sur :0 (MCP computer-use-linux, précédents S4/S5) ; screenshot de vérification d'abord ; NE PAS toucher une instance ouverte par Gilles.
- [x] Boot + INV-1 -- navigation Sessions puis Documents sans aucun geste pilote ; `ls _bmad-output/chat/` inchangé ; captures.
- [x] Session A (neuve) -- « ＋ Nouvelle conversation » → skill `bmad-agent-po` (Sofia) → prompt porteur d'outils E08 (proposition au runbook, long : le tour doit encore streamer au geste d'annulation) → dot A pulsé sur preuve.
- [x] Session B (reprise) -- panneau Sessions → clic sur la ligne `20261223-143341-838a` → `Reprendre` → prompt porteur d'outils E08 → SECOND dot pulsé ; rail pulsé + astuce « 2 sessions en cours » ; capture dots multiples + badge.
- [ ] Annulation croisée -- **preuve partielle** : cross au niveau ledger en t14 (abort pendant le stream B ; `turn_done` B après abort ; aucun abort côté B) ; K3a + partiel à l'écran non obtenus (F-DEMO-10) ; voir Matrix Test Audit. Clic sur la ligne VIVANTE de l'une (Relier : relecture + liaisons ; attendre que le flux reparte → « ■ Arrêter » visible) → « ■ Arrêter » pendant que l'autre streame → acquit `TourAnnule` partiel (K3a note FAINT, partiel préservé) → l'autre continue sans rupture (ledger qui grossit, `TourFini`, rescan) ; captures avant/pendant/après.
- [x] Relecture ledgers -- `cat` + jq sur les deux fichiers : JSONL distincts, lignes cloisonnées par session, `v:1` partout, `turn_abort` côté annulée, couples `{tour,appel}` côté outil.
- [x] Consignation -- captures + README déroulé daté dans `_bmad-output/evidence-e09-s3-demo-concurrence/` ; findings éventuels (écart visuel ou comportemental) datés et localisés AU PLAN ; écart moteur/UI révélé → repli sur les plans S1/S2 (en revue) ou entrée backlog — jamais de patch hors story.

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

- 2026-12-23 (avant 23:00) — tentatives 1 à 3 (reprise du handoff step-03) : racine vide au lancement sans argv[1] (F-DEMO-01), gate `flux_budget` tuant les tours lisant un doc > ~16k tokens (F-DEMO-02), fenêtres de stream manquées (tour achevé trop tôt). Archives : `premiere-tentative-racine-vide/`, `tentative2-gate-budget/`, captures 00–07+09 racine ; instance 2 (pid 183469) morte proprement ~17:30:45 (`session_end app_exit` sur les deux ledgers — pas un crash, F-DEMO-08).
- 2026-12-23 ~23:05 — Décisions de maires : implémentation directe dans la session (precedent E08 S5 ; démo hitl + MCP temps réel) ; **option A** approuvée par Gilles (« je suis ta recommandation ») : prompts prose seule au moment de l'annulation, aucun changement de config, aucun code.
- 2026-12-23 23:11–23:21 — tentative 4a (instance dédiée pid 315154, fenêtre 785694249) : INV-1 re-vérifiée ; B (reprise 838a) refuse **cinq fois** le prompt « récapitulatif V6/watch » (contrat absent de son contexte ; lecture interdite par le prompt ; lecture des docs gros bloquée par F-DEMO-02) — le modèle propose lui-même sa sortie #3 ; contournement retenu : confirmation écrite de l'opérateur + récap ancré dans l'historique de B → B cède et écrit 22 730 caractères étiquetés (40 s). Fenêtre manquée : B achève avant la danse de retour (round-trips agent ≈ 12–20 s/geste, F-DEMO-04). Captures `tentative4/08b`, `08c`.
- 23:26–23:31 — tentative 4b (ordre inversé B→A) : fenêtre B 44 s (23:26:43→23:27:23, 22 730 car.) < distance danse-retour-annulation (~70–80 s). Manquée. A1 clos 23:29:46 (42 185 car.).
- 23:32–23:35 — tentative 5 (A d'abord @6000 mots = fenêtre max observée 77 s / 56 032 car. 23:32:37→23:33:54 ; puis B à 8 énoncés confirmés = 52 s / 32 980 car. 23:36:25→23:37:17) : la danse de retour + capture 09 arrive après la fin des deux tours. Manquée. Captures `tentative4/09`, `10` → `essais-intermediaires/`.
- 23:38–23:41 — tentatives 6–8 (annulation SOLO, clic au 2ᵉ/3ᵉ appel après envoi) : fenêtres 43 s (23 730 car.), 21 s (11 876 car.), 12 s (5 973 car.) — longueur auto-limitée par le modèle, erratique à prompt identique ; latence du clic 15–20 s/appel → hors fenêtre à chaque fois. **Aucun `turn_abort` dans aucun ledger à ce jour.**
- 23:42 — tentative 9 (Entrée+capture 09 et clic+capture 10 groupés dans un même bloc) : composeur non cliqué avant frappe → focus champ perdu → texte jamais saisi, Entrée no-op, aucun tour créé. Ordre intra-bloc non testé.
- 23:45 — **Conclusion structurelle + arbitrage Gilles** : danse croisée (≥ 6 gestes ≈ 70–160 s) > fenêtre honnête maximale (77 s) ; annulation solo ne tombe que si la fenêtre ≥ ~25–45 s (~½ des essais). Expériences arrêtées (9 tentatives). Options remises à Gilles : (i) il mène la séquence live (il est l'acteur nommé de tous les critères d'acceptation) — fichiers de prompts préparés, détection par poll des ledgers, captures avant/après ; (ii) renegotiation des lignes gelées 3–4 de la matrice (preuve affaiblie) — exige son feu explicite (frozen-after-approval) ; (iii) session dédiée ultérieure. Ticket maintenu `in-progress` ; step-04 suspendu à l'arbitrage. Backlog proposé : « gate budget provisoire ↔ contrat de démo hitl » + « latence agent MCP ↔ fenêtres de tours modèle » (passe Sofia).
- 23:5x — **Rectification de l'entrée 23:45 (mandat Gilles)** : « Non, je veux que ce soit entièrement autonome. » — l'agent mène la démo de bout en bout sans session interactive ; options (i) et (iii) écartées ; option (ii) (renegotiation des lignes gelées 3–4) **non approuvée** → la matrice reste telle quelle ; chorégraphies et replis de maires à l'agent ; seule l'acceptation finale (`built`) revient à Gilles.
- 00:07–00:08 — tentative 14 (choréographie dense B→A→clic, ancrages captures à chaque geste) : **cross au niveau ledger** — `turn_abort` A à 00:08:26 (`texte_recu: 0`) pendant que B streame ; `turn_done` B à 00:08:31 (12 021 tok) APRÈS l'abort ; aucun abort côté B. `texte_recu: 0` → pas de partiel → pas de K3a à l'écran (`10-cross5` : composer Repos, fil intact). Captures `09-cross5`, `10-cross5`, `tmp-b-send-cross5` (archivée).
- 00:14–00:16 — tentative 15 (+ capture de contrôle du partiel avant clic) : fenêtre A 10 s (1 688 tok, refus court) achevée avant le contrôle ; B-16 énoncés = 32 s avec `prompt: 2157` → **compactage = historique ancré supprimé** (F-DEMO-11). Manquée ; **pas de clic « ■ Arrêter » en t15** (tour achevé avant le contrôle du partiel — la capture `10-cross6` citée par la revue step-04 (finding E1) n'a jamais existé). Captures `09-cross6`, `tmp-15-*` (intermédiaires archivés), `prompt-t15-a/b`.
- 00:18–00:21 — tentative 16 (voie 2 proposée par le modèle lui-même : checklist trace par énoncé) : fenêtres 34 s (B) / 32 s (A) < Δ choré 91 s ; clics tombés après turn_done ; aucun abort. Manquée. Captures `09-cross7`, `10-cross7`, `tmp-16-*`, `prompt-t16-a/b`.
- 00:22 — tentative 17 (renvoi verbatim du prompt A) : fatigue de répétition assumée par le modèle (« renvoi verbatim… rien n'a changé ») → fenêtre 14 s (2 563 tok) ; clic trop tard — `09-cross8` montre le bouton présent, `10-cross8` le tour achevé. Manquée.
- 00:23–00:24 — tentative 18 (nouvelle formulation extra-long + double file de clics ancrée) : fenêtre 20 s (3 557 tok) ; les deux clics hors fenêtre ; aucun `turn_abort` nouveau. **Arrêt des essais live** (cap dépassé, F-DEMO-04/-10 ; rapport honnête plutôt qu'une 19ᵉ loterie). Captures `09-cross9`, `10-cross9`, `tmp-18-*`, `prompt-t18-a`.
- 00:24–00:25 — danse finale + clôture : `11-b-intact.png` (fil B intact, Partie C honnête en cinq points), `12-dots-apres-annulation.png` (deux dots ACCENT post-annulation = AD-5 contracté) ; SIGTERM pid 315154 propre après captures ; relecture ledgers complète → `tentative4/relecture-ledgers.txt` (v:1 partout, INV-3, trois `turn_done` B post-abort A, 12 couples tool_call/tool_result côté B) ; `config-apres.toml` == `config-avant.toml` ; `tmp-*.png` racine archivés dans `essais-intermediaires/` (et, à la clôture step-04, les intermédiaires t10–t18 + `tmp-b-send-cross5` + `tmp-check-0012`, plus le manifeste sha256 `tentative4/manifest-cloture.txt`).
- 2026-12-24 00:4x — step-05 exécuté à l'exception du passage à `built` : l'acceptation finale est réservée à Gilles (mandat « entièrement autonome » + boundary gelée ; note « Sortie du ticket » ci-dessus) ; statut maintenu `in-review` ; commit local des evidence + plan uniquement (zones d'autres workstreams laissées intactes), poussée exclue.

## Review Triage Log

Revue step-04 `thorough`, 4 lenses en sessions Bionic indépendantes (2026-12-24 00:28–00:31) ; verdicts rendus par l'implémenteuse (moi, Amelia en session), un par finding :

- **blind-hunter · statut `in-review` vs lignes « partiel » (F-b1)** — `false` : `in-review` est l'état imposé par step-04 ; l'acceptation (`built`) est explicitement réservée à Gilles et actée (rectification Change Log 23:5x + note « Sortie du ticket ») ; l'option (ii) n'a pas été renegotiée (matrice gelée intacte).
- **blind-hunter · Review Triage Log vide (F-b2)** — `false` : ce log est la sortie de cette étape (rempli ci-dessous) ; F-DEMO-05/-09/-12 sont routées dans Findings avec territoire + passe Sofia.
- **blind-hunter · pas de sortie de ticket explicite (F-b3)** — `low` → patch : note « Sortie du ticket » ajoutée après la Matrix Test Audit.
- **blind-hunter · captures hors diff, vérifiabilité (F-b4)** — `low` → patch : `tentative4/manifest-cloture.txt` (sha256 de clôture) créé et référencé au README.
- **blind-hunter · kinds/turn_done/session_start incohérents (F-b5)** — `false` : les handles courants de B ont été ouverts ce soir à la reprise (session_start du run) ; INV-2 prouvé par captures (roster ACCENT = handles vivantes) ; l'absence de session_end de ce run = F-DEMO-12, documenté.
- **blind-hunter · tableau README mal formé / non monotone (F-b6)** — `low` → patch : ligne 23:45 ramenée à 4 cellules ; t13 horodaté « avant 00:07 ».
- **blind-hunter · identifiants README (F-b7)** — `false` : le README porte les lignes Story + Plan (identifiants résolubles) ; captures listées sous des puces de dossiers explicites.
- **blind-hunter · coquilles françaises (F-b8)** — `low` → patch : « La mécanique reste couverte », « remplacées », « précédent », « Territoire S2 » corrigés dans mes artefacts.
- **blind-hunter · garantie instance Gilles (F-b9)** — `low` → patch : reformulée (jamais pilotée par MCP ; affectée indirectement en t1, fermée avant le run).
- **blind-hunter · latences 12–20 vs 4–20 s (F-b10)** — `low` → patch : deux fourchettes réconciliées au README par plage de tentatives.
- **blind-hunter · moitié A du critère tour d'outils non couverte (F-b11)** — `medium` → patch : ligne 1 de la Matrix Test Audit renforcée (A = zéro tour d'outils ce run ; capacité E08 démontrée sur B via historique + suite S1/S2 ; substitution assumée et datée).
- **blind-hunter · baseline non reproductible (F-b12)** — `low` → patch : commande zéro-code reproductible ajoutée au README.
- **blind-hunter · prompts sans métadonnées (F-b13)** — `false` : ts d'envoi consignés par tentative au Change Log (lignes user du ledger) ; hashes fixés par le manifeste.
- **blind-hunter · backlog non créé (F-b14)** — `false` : créer des entrées backlog violerait la boundary d'écriture gelée (evidence + chat uniquement) ; propositions consignées au plan, passe Sofia après acceptation.
- **blind-hunter · « Rien de fabriqué » sans mécanisme (F-b15)** — `low` → patch : couvert par le manifeste sha256 (même entrée que F-b4).
- **edge-case-hunter · `10-cross6` cité mais inexistant (E1)** — `medium` → patch : citation corrigée au README + Change Log (aucun clic « ■ Arrêter » en t15 ; la capture n'a jamais existé — erreur d'archivage de ma part, pas une preuve fabriquée).
- **edge-case-hunter · localisation essais-intermediaires (E2)** — `medium` → patch : intermédiaires t10–t18 + `tmp-b-send-cross5` + `tmp-check-0012` réellement déplacés dans `essais-intermediaires/` à la clôture ; puces README réécrites pour correspondre au disque.
- **edge-case-hunter · fenêtre Run vs t1 17:2x (E3)** — `low` → patch : ligne Run du README élargie (résidu de handoff).
- **verification-gap** — aucun finding : diff documentation-only ; screening conforme (aucun changement de comportement à tracer).
- **intent-alignment** — audit descriptif, aucun finding de défaut : les divergences de surface sur les deux lignes « partiel » (fenêtre live vs ledger ; tour d'outils live vs historique) sont disclose et datées ; l'acceptation de ce trade-off revient à Gilles seul. Aucun patch requis au-delà de F-b11/F-b3.

Pas d'entrée `intent_gap` ni `bad_plan` → pas de loopback (`review_loop_iteration` reste 0) ; tous les patchs sont des corrections directes d'artefacts de preuve/plan (zéro code).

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

## Matrix Test Audit (2026-12-24 00:30, post-run t18 — la matrice EST le contrat de la démo)

| Ligne de matrice | Statut | Preuve |
|---|---|---|
| Deux sessions de front, chacune un tour d'outils E08 | **partiel** | B porte 12 couples tool_call/tool_result au ledger (pilote E08-S5 dans sa reprise) ; A en prose seule par option A (gate F-DEMO-02 sur les tours d'outils lisant un doc > 16k tok ; contract prose au geste d'annulation) — **la moitié A du critère n'est pas couverte ce run** : A n'a porté aucun tour d'outils ; capacité E08 démontrée sur B via l'historique + la suite testée S1/S2 (substitution assumée et datée ; revue step-04, finding F-b11) |
| Dots multiples sur preuve (un dot pulsé par ligne vivante) | **prouvé** | `tentative4/08c`, `tmp-15-01b-roster-hd.png` : ACCENT sur A (ad72) et B (838a), verts/FAINT ailleurs ; dot rail pulsé + badge |
| « ■ Arrêter » pendant que l'autre streame → acquit partiel K3a ; l'autre continue | **partiel** | Cross au niveau ledger t14 (`turn_abort` 00:08:26 pendant le stream B ; `turn_done` B 00:08:31 après abort) ; K3a + partiel à l'écran non obtenus (F-DEMO-10 ; captures `09-cross8`/`10-cross8` documentent l'échec de fenêtre) |
| L'autre continue sans rupture | **prouvé** | Trois `turn_done` B après l'abort A (00:08:31, 00:15:23, 00:19:31) ; aucun abort côté B ; `11-b-intact.png` ; ledger B qui grossit |
| Badge cohérent avec les lignes vivantes | **prouvé** | Comptes de lignes montés en plein stream (B 20→22→24→26, t4a) ; aucune déviation badge↔panneau observée ; `12-dots-apres-annulation.png` |
| Revue visuelle consignée (AGENTS.md) | **prouvé** | Ce dossier + README daté + captures avant/pendant/après + omissions honnêtes énoncées (K0, astuce V9, K3a écran) |
| INV-1 zéro token au repos | **prouvé** | `inv1-listings.txt` (boot + navigation avant tout geste) |
| INV-2 dots sur preuve | **prouvé** | Un dot par handle ouverte de SA ligne ; FAINT/vert ailleurs (`tmp-15-01b-roster-hd.png`) |
| INV-3 ledgers séparés | **prouvé** | `tentative4/relecture-ledgers.txt` : deux JSONL distincts, v:1 partout, cloisonnement par session |

**Sortie du ticket (post-revue step-04, 2026-12-24)** : l'acceptation (`built`) revient à Gilles seul — trois voies honnêtes : (a) accepter tel quel (preuve partielle actée ; écarts repliés plans S1/S2 + backlog) ; (b) ordonner une re-démo humaine (option (i) du 23:45, libre de contrainte depuis le mandat autonome) ; (c) faire passer Sofia le tri backlog (F-DEMO-09 relink mid-stream, F-DEMO-12 SIGTERM/session_end, gate budget ↔ contrat de démo hitl). Aucune de ces voies n'est décidée ici.

## Findings datés — démo live (2026-12-23, tentatives 4 à 18)

- **F-DEMO-01 · racine vide au lancement** (23:11, `bmad-ui/src/main.rs:246`) : lancer `target/debug/bmad-ui` sans argv[1] donne une racine `PathBuf` vide → confinement moteur en refus typés `hors_racine` / `uv_absent` sur les outils chemin ; les chemins CWD-relatifs (catalogue, watchers, ledgers) « marchent » quand même. Atteint aussi l'instance ouverte par Gilles (pid 174202, fermée 17:30). Préexistant — hors périmètre de cette story de preuve.
- **F-DEMO-02 · `flux_budget` vs tours d'outils** : `budget_calibre = 16384` ; un tour lisant un doc > ~16k tokens (EXPERIENCE.md 65 936 o) meurt mid-turn (`CauseEchec::ErreurFlux{code:"budget"}`) ; les tours prose passent le gate au POST #1 (compactage par paires anciennes, `bmad-engine/src/lib.rs:787`) et streament proprement. **Aucun compactage automatique plus profond (résumé) n'existe ni n'est prévu** (question Gilles, réponse code-groundée). Backlog : « gate budget ↔ contrat de démo hitl ».
- **F-DEMO-03 · limites du portail MCP** : clics avalés ~50 % s'ils suivent immédiatement un autre geste — fiables après une capture screenshot ; `gnome-screenshot` inutilisable (interface GNOME Shell indisponible, fallback X11 cassé en Wayland) → la capture MCP est l'unique voie d'enregistrement ; `type_text` refuse U+003E via le portail GNOME (niveau shift non frappable) — **aucun texte envoyé** dans ce cas ; `click` cassé (« Invalid URL ») → drag à distance nulle = clic effectif (précédent S5).
- **F-DEMO-04 · latence agent ↔ fenêtres de tours** : round-trip agent ≈ 12–20 s/geste ; fenêtres de tours prose mesurées 12–77 s (médiane ~35–40 s, erratique à prompt identique : 44/38/77/31/43/21/12 s), longueur auto-limitée par le garde-fou d'honnêteté du modèle. Danse croisée ≥ 6 gestes ≈ 70–160 s > fenêtre maximale → annulation croisée **infaisable en chorégraphie agent mono-session** ; l'annulation solo ne tombe que si la fenêtre ≥ ~25–45 s (~½ des essais). C'est l'écart remis à Gilles (23:45).
- **F-DEMO-05 · draft non persisté au Relier** : le texte tapé au composeur disparaît quand le face-pop se referme et se rouvre par clic de ligne (`Relier`) — constaté 23:28 sur A. UI mineure, territoire S2.
- **F-DEMO-06 · focus champ requis** : `type_text` exige un clic explicite au composeur d'abord (focus fenêtre ≠ focus champ) ; sans lui la frappe ne part nulle part et l'Entrée est un no-op (tentative 9).
- **F-DEMO-07 · garde-fou d'honnêteté du modèle (pas un défaut)** : 5 refus consécutifs du « récapitulatif V6/watch » quand la source est absente du contexte et la lecture interdite ; le modèle propose trois voies et cède via la voie #3 (confirmation écrite de l'opérateur), étiquetant son texte « issu de ta confirmation, non vérifié par lecture » ; il a déjà ancré une Partie A dans ses propres observations (pilote E08-S5). Le script de démo doit donc fournir de la matière ancrée — fait depuis tentative 4a.
- **F-DEMO-08 · repris du handoff** : K0 absente en tentative 2 ; astuce V9 au survol non atteignable en pointeur MCP (limite consignée, précédent S2) ; instance 2 sortie propre (`session_end app_exit` sur les deux ledgers).
- **F-DEMO-09 · relink mid-stream dégrade le panneau** (t13, capture `tentative4/09-cross4`) : cliquer Relier sur une ligne vivante dont la session est en plein tour laisse le panneau relié en Repos : Envoyer désactivé, pas de « ■ Arrêter » → annulation impossible depuis ce panneau. Observé une fois ; choréographie adaptée (A idle au relink, arrêt depuis SON propre panneau). Territoire S2 ; entrée backlog proposée, non créée (boundary d'écriture gelée : evidence + chat uniquement ; passe Sofia après acceptation).
- **F-DEMO-10 · K3a + partiel non capturés à l'écran** (t14–t18) : aucune annulation avec `texte_recu > 0` n'a atterri — fenêtres de tours modèle 10–77 s **décroissantes avec la fatigue de répétition** (38–77 s à 23:16–23:41 ; 10–34 s à 00:14–00:24) contre un round-trip de clic de 10–25 s ; Δ chorégraphie croisée 55–102 s contre fenêtres B ≤ 62 s ; aucun raccourci clavier d'annulation ; ordre inversé bloqué par F-DEMO-09. Mécanique couvert par la suite testée existante (S1/S2 : `annulation_partiel_conserve`, `acquitter_annulation`) — preuve live de la conjonction non obtenue ce soir ; rien n'est fabriqué.
- **F-DEMO-11 · compactage ↔ fenêtre ancrée** : plus le prompt neuf est long et plus le ledger grossit, moins l'historique ancré est conservé (`prompt` mesuré : 10 197 tok en t14 → 2 157 en t15 → 7 071 en t16 → 8 071 en t17 → 10 373 en t18) ; privé de source, le modèle refuse (« préambule honnêteté ») et ses fenêtres s'effondrent. Corrélation observée ce soir, pas une loi ; aucun compactage profond (résumé) n'existe (F-DEMO-02).
- **F-DEMO-12 · SIGTERM sur handles idles : pas de `session_end`** (00:25) : l'arrêt de l'instance 315154 avec handles A et B ouverts mais idles n'a écrit aucune ligne `session_end` ; la trace `session_end raison app_exit` de B porte ts 17:30:45 (instance précédente 183469). Observation, pas une déviation actée : le « relâchement propre » du contrat (13) ne couvre pas forcément SIGTERM ; à confirmer par lecture code.
- **Prouvé live ce soir** : INV-1 (listings boot+navigation inchangés, zéro ligne modèle au log app — tentatives 2/3, re-synthétisé au README) ; INV-2 (`tentative4/08c` : deux dots ACCENT sur preuve + dot rail pulsé, un dot par ligne) ; badge/roster mis à jour EN plein stream (B : 20→22→24→26 messages entre captures) ; `Relier` à zéro appel moteur (relink panneau sans ligne ledger) ; cloisonnement `v:1` des ledgers (relecture provisoire) ; tours prose A avec mise au point d'honnêteté ; structure Partie A/B/C étiquetée de B.
- **Non prouvé live (état au 2026-12-24 00:30)** : la note K3a + partiel à l'écran sur l'annulée, dans le même geste que « l'autre streame » — t14 a atterri la cross au niveau ledger (abort pendant le stream B + `turn_done` B après abort) mais `texte_recu: 0` ; t15–t18 n'ont pas réussi l'abort avec partiel (F-DEMO-10). Les mécanismes restent couverts par la suite testée existante (S1/S2) ; mandat autonome acté, acceptation finale à Gilles.

- Note (Sofia, 2026-12-24) : **acceptation Gilles — voie (a) (« a »)** : preuve partielle actée (cross au niveau ledger t14 ; K3a + partiel à l'écran non obtenus en 18 tentatives — mécanisme couvert par la suite testée S1/S2 et par la preuve live antérieure E06) ; écarts repliés : backlog ids 9 (F-DEMO-01 racine vide), 10 (F-DEMO-09 relink mid-stream), 11 (F-DEMO-12 SIGTERM/session_end) + notes datées aux plans S1/S2 ; F-DEMO-02/11 → E11 `epic-compactage-contexte` ; statut du plan passé `done` via `tickets.py mark` à l'acceptation.
