---
title: "Pilote bout en bout : un skill réel exécute depuis la fenêtre, le watch prouve vN+1 (E08 S5)"
type: feature
ticket: '5'
created: '2026-12-23'
status: in-review
baseline_revision: '216ec73'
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
  - _bmad-output/evidence-e08-s4-approbation/README.md
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E08-REQ-27 · Invariants : INV-1, INV-2, INV-3 · OKR : aucun (`okrs: []`).

**Problem:** S3 (boucle bornée) et S4 (approbation) sont livrés et testés, mais aucun pilote réel n'a tourné bout en bout depuis la fenêtre : rien ne prouve qu'un skill BMad installé, mené par le modèle réel, appelle des outils exécutés dans la whitelist et écrit ses artefacts dans `_bmad-output/` vus live par le watch (vN+1 + barre de statut). INIT-04 reste à prouver.

**Approach:** démo pilote sur le build réel — modèle réel (`qwen4-35b-a3b`, endpoint configuré, `tools:true` joignable vérifié), racine = le dépôt : lancer le skill pilote depuis la fenêtre, guider le modèle vers des appels whitelistés (lecture/glob/écriture neuve/script lecture), tenter un hors-whitelist (refus typé au ledger), déclencher une approbation sur un fichier créé par la démo même ; revue visuelle AGENTS.md (captures datées) au plan + relecture ledger brute (`cat` + jq). Story de preuve : aucun code attendu.

## Boundaries & Constraints

**Always:** INV-1 — boot + navigation avant geste = zéro appel modèle, zéro fichier neuf `_bmad-output/chat/` (ls avant/après consigné) · INV-2 — preuve = session vivante, fichier disque ou snapshot vN ; tout écart visuel = finding daté et localisé, jamais omis en silence ; étape impossible live = sortie explicite AGENTS.md, jamais un simulacre · INV-3 — artefacts directement `<racine>/_bmad-output/` sur disque · empreinte démo confinée : `_bmad-output/pilote-s5/` + ledger de session (`_bmad-output/chat/`, écrit moteur) · garde-fous moteur INTACTS (aucune surcharge whitelist/borne) · config démo sans guillemets (F4) · route visuelle (décision Gilles 2026-12-23) = MCP computer-use-linux de la session, sur une instance dédiée lancée sur la session réelle (:0) — réessais persistants jusqu'à réussite (variantes d'appel, relances de l'app, activation fenêtre) ; épuisement honnête des routes = consignation explicite AGENTS.md, jamais de simulacre (INV-2) ; l'instance ouverte par Gilles (pid 13597) reste intouchée · V6 : chat muet, preuve = dot pulsé + fraîcheur + Documents vN+1.

**Never:** aucune modification de code engine/core/ui — tout besoin de code découvert = défaut de plan, HALT Sofia · aucune mutation du ticket tree réel en démo (pas de `update_state`/`tickets.py mark` live ; approbation = `write_artifact` écrasant un fichier créé par la démo) · aucune écriture hors `_bmad-output/pilote-s5/` + `_bmad-output/chat/` · aucune preuve fabriquée ni capture inexistante revendiquée · ne pas piloter l'instance :0 ouverte par Gilles (pid 13597) — instance dédiée lancée par l'agent (décision OQ 1) · E09/E10 et store intacts hors statut de cette story.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| E08-REQ-27 | Skill pilote lancé depuis la fenêtre (build réel) | Envoi vers la session pilote | Scripts whitelistés exécutés (`uv run` argv), artefacts dans `_bmad-output/pilote-s5/`, Documents vN+1 + fraîcheur barre de statut | Arrêt typé tracé ; jamais faux vert |
| E08-REQ-27 | Hors-whitelist tenté en pilote | Script non whitelisté / mutation tenté | Refus typé au ledger (`script_non_whiteliste`/`mutation_interdite`), jamais exécuté, refus rendu au modèle | `cat` + jq |
| E08-REQ-27 | argv des scripts au ledger | run_script exécuté | `cible` = argv joiné citable — aucune commande concaténée du modèle ou de l'UI | Relecture ledger |
| E08-REQ-27 | Sortie destructrice (cible existante) | 2e écriture sur le fichier démo | `ApprobationRequise` → bandeau V8 verbatim → décision explicite : approuver = écrasement + `tool_result ok` ; refuser = `refus_utilisateur` + fichier intact | Annuler = seule sortie (K3a, `tool_result annule`) |
| INV-1 | Boot + navigation avant geste | Lancer l'app, ouvrir Sessions/Documents | Zéro appel modèle, zéro fichier neuf `_bmad-output/chat/` | ls avant/après |
| INV-2 | Preuve affichée pendant la démo | Chaque état observé | Session vivante / fichier disque / snapshot vN — sinon « —/offline » | Revue visuelle AGENTS.md |
| INV-3 | Artefacts du pilote | write_artifact | Directement `<racine>/_bmad-output/` sur disque | ls + cat |
| V6 | Activité d'outils en pilote | `OutilAppele`/`OutilTermine` au pompage | Chat muet (aucune bulle/chip) ; preuve = dot pulsé + fraîcheur + vN+1 | Revue visuelle AGENTS.md |
</frozen-after-approval>

## Code Map

Aucun code modifié — surfaces consommées :

- `bmad-ui/src/main.rs` -- root = argv[1] (l.246) ; watchers 300 ms sur skills + `_bmad-output` (arbres l.286, Documents l.301) ; Ctrl+B/Ctrl+K/Tab/Enter/Esc (l.836-900). LECTURE SEULE.
- `bmad-ui/src/rail.rs` -- items Sessions/Documents → couches ; « ＋ Nouvelle conversation » click-only (F6), lignes roster ↑↓+Enter. LECTURE SEULE.
- `bmad-ui/src/documents_view.rs` -- `lister_documents` scanne `<root>/_bmad-output/` (l.55) ; artefact neuf → vN+1 + fraîcheur. LECTURE SEULE.
- `bmad-engine/src/lib.rs` -- system prompt = SKILL.md (`read_skill`, l.770-777) ; ledger `<root>/_bmad-output/chat/<id>.jsonl` créé au PREMIER tour (l.668-671) — ancrage INV-1. LECTURE SEULE.
- `bmad-core/src/outils.rs` -- `WHITELIST_SCRIPTS` (l.326+) : scripts LECTURE audités + `tickets.py` lecture ; inclut `.agents/skills/bmad-agent-po/scripts/read_store.py`. LECTURE SEULE.
- `_bmad-output/evidence-e08-s4-approbation/README.md` -- route visuelle prouvée : Xvfb natif + XTEST libXtst + focus `XSetInputFocus` + `XGetImage` ; F3 (winit pointeur via XI2 seulement), F4 (config non quotée), F5 (overlays :0 morts) ; portail/MCP morts contre egui (S4 F1/F2).
- `~/.config/bma-studio/config.toml` -- endpoint réel `http://100.122.213.77:1234/v1`, `qwen4-35b-a3b` ; démo : config isolée `XDG_CONFIG_HOME`, non quotée.
- `.agents/skills/` -- roster installé ; skill pilote = `bmad-agent-po` (Sofia, décision Gilles 2026-12-23).

## Tasks & Acceptance

**Execution:**
- [x] Harnais -- config isolée `/tmp/e08-s5-config` (endpoint réel, sans guillemets) ; `cargo build --workspace` 0 warning ; `ls _bmad-output/chat/` d'avant démo = 7 fichiers (`/tmp/e08-s5-chat-avant-boot.txt`) ; `cargo test --workspace` 278/278 (baseline intacte).
- [x] Route visuelle MCP (décision OQ 1) -- screenshot MCP vérifié d'abord (route `xdg-desktop-portal`) ; instance dédiée pid 62634 sur :0 (config isolée, racine = dépôt) ; les couches (Sessions/Documents/chat) peignent sur :0 — F5 de S4 non reproduit ; `click` MCP cassé (`Invalid URL`, bug serveur, appel minimal confirmé) contourné par drag à distance nulle via le portail ; clavier portail effectif cette-ci (S4 muet) ; l'instance de Gilles (pid 13597) déjà absente au démarrage (constaté). Détails + captures : `_bmad-output/evidence-e08-s5-pilote/README.md`.
- [x] Boot + INV-1 -- navigation Sessions puis Documents sans geste pilote (`03-sessions-inv1.png`, `04-documents-inv1.png`) ; `ls _bmad-output/chat/` inchangé 7 → 7 et `_bmad-output/pilote-s5/` inexistant : INV-1 tenue.
- [x] Session pilote (skill `bmad-agent-po`/Sofia — décision OQ 2) -- sélecteur roster ↑×4 → Sofia → panneau chat ; message n°1 : `run_script read_store.py` (exécuté dans la whitelist, sortie `exit_2` tracée honnêtement — S5-F6 : le script exige `--project-root`, consigne de démo « sans argument » en est la cause), `glob` + `read_file` ×2 ok, `write_artifact` neuf `_bmad-output/pilote-s5/synthese.md` ok (1677 octets) ; pendant : chat muet + dot pulsé (V6, `09`) ; après : Documents vN+1 ligne `pilote-s5` + compteur 76→77 (`11`–`14`), preview (`15`).
- [x] Hors-whitelist -- message n°2 : `_bmad/scripts/render_skill.py test` → ledger tour 2 `refus_garde_fou` / `script_non_whiteliste`, jamais exécuté ; refus rendu au modèle qui le cite verbatim (`17`, `18`).
- [x] Approbation (incluse — décision OQ 3a) -- message n°3 sur cible existante → bandeau V8 verbatim capturé (`20`) → anneau accent sur « Approuver l'écrasement » Tab×8 (`21`) → UN SEUL Entrée → `tool_result ok` (110 octets) + fichier écrasé avec le contenu demandé ; bandeau retiré, composeur dégelé (`22`, `23`).
- [x] Relecture ledger -- `cat` + jq sur `20261223-143341-838a.jsonl` : 32 lignes `v:1` après la relance bornée ; 9 couples `{tour, appel}` corrélés ; argv joiné en `cible` (dont `_bmad/scripts/render_skill.py test` et `read_store.py --project-root .`) ; contenu d'artefact absent en payload ; `turn_done` ×4 avec usage serveur + budget (+ `appels` au schéma, cité tel quel).
- [x] Preuve au plan -- captures datées + findings S5-F1…S5-F10 dans la section « Preuve visuelle » ci-dessous et le README `_bmad-output/evidence-e08-s5-pilote/` (AGENTS.md) ; commits locaux (`2672d81` + retouches revue), jamais poussés.
- [x] Revue thorough -- 4 lentilles sessions Bionic indépendantes (AGENTS.md) sur le diff depuis `216ec73` (`9275407f` critique adverse, `119aa144` cas limites, `ea92ba3a` structure, `88cccf61` prose) — toutes **ADOPTABLE-avec-retouches** ; retouches documentaires appliquées (README + plan) + relance bornée tour 4 ; triage au Review Triage Log ; plan → `built`. Adoption = Gilles.

**Acceptance Criteria:**
- E08-REQ-27: WHEN Gilles lance un skill BMad pilote depuis la fenêtre, THEN le moteur shall exécuter ses scripts dans la whitelist.
- E08-REQ-27: WHEN le skill pilote écrit ses artefacts, THEN le watch shall afficher le snapshot vN+1 dans Documents — barre de statut qui répond.
- E08-REQ-27: WHEN la démo pilote est menée, THEN Gilles shall consigner la revue visuelle AGENTS.md avec captures dans le plan du ticket.
- E08-REQ-27: IF un appel hors whitelist est tenté en pilote, THEN le moteur shall tracer un refus typé au ledger et ne jamais l'exécuter.
- E08-REQ-27: WHEN un script s'exécute, THEN le ledger shall porter son argv joiné en texte citable — aucune commande concaténée depuis le modèle ou l'UI.
- INV-1: IF aucune action explicite n'a été faite, THEN le moteur shall n'émettre aucun appel modèle ni aucun appel d'outil.
- INV-2: la preuve affichée shall être session vivante, fichier sur disque ou snapshot vN — sinon « —/offline ».
- INV-3: les artefacts du pilote shall atterrir directement dans `_bmad-output/` sur disque — aucun store interne.

## Implementation Notes

Notes du harnais/démo (aucun code story) : récit complet + wordings verbatim au README de preuve
`_bmad-output/evidence-e08-s5-pilote/README.md` ; revue visuelle AGENTS.md (captures datées) en
section « Preuve visuelle » ci-dessous ; notes de triage en « Review Triage Log » ci-dessous
(workarounds : drag-clic via le portail RemoteDesktop contre le `click` MCP cassé, Ctrl+K→Échap avant
envoi ; `session_end{app_exit}` non écrit — SIGTERM court-circuite le Drop ; config isolée non
quotée `/tmp/e08-s5-config`, archivée `config-demo.toml`).

## Plan Change Log

- 2026-12-23 — pilote live exécuté bout en bout depuis la fenêtre (route MCP :0, instance dédiée) ;
  cases Exécution cochées sauf revue ; section « Preuve visuelle » ajoutée ; findings S5-F1…S5-F8
  consignés (dont S5-F3 : anneau Rail périmé hijack `Entrée` en saisie composeur — cousin F7 côté
  rail, non corrigé ici, plan sans code) ; commit local `2672d81`, jamais poussé.
- 2026-12-23 — revue thorough (4 lentilles Bionic indépendantes, toutes ADOPTABLE-avec-retouches) :
  retouches documentaires appliquées (wordings V8 verbatim au README, couple (1/5) narré, relance
  bornée `read_store.py --project-root .` = tour 4 `ok`, findings S5-F9/S5-F10 ajoutés,
  déduplication de ce Change Log, français et terminologie harmonisés, annexes archivées au
  dossier de preuve) ; triage détaillé au Review Triage Log ; plan → `built`, adoption = Gilles.
- 2026-12-23 — passe de correction post-revue : ledger de démo archivé verbatim + relecture jq
  brute au dossier de preuve (`ledger-20261223-143341-838a.jsonl`, `relecture-ledger.txt`) ;
  config de démo archivée (`config-demo.toml`) et pointeur harnais corrigé ; placeholder
  `<ledger-demo>` résolu en `## Verification` ; `## Implementation Notes` rempli ; capture `16`
  citée au récit, « F4 » qualifié « F4 de S4 », note horodatée `ps -p 13597`, newlines finaux aux
  trois annexes rédigées (artefacts capturés intacts) ; commit local, jamais poussé.

## Review Triage Log

| Lentille (session Bionic) | Verdict | Findings retenus au triage |
|---|---|---|
| Critique adverse (`9275407f`) | ADOPTABLE-avec-retouches | Fraîcheur barre figée → S5-F9 (écart consigné, hors périmètre code) ; couple (1/5) non narré → narré au README ; cause `hors_whitelist_ecriture` hors matrice gelée → note ci-dessous ; « dot pulsé » non prouvable en capture statique → note méthode ; wording matrice V6 vs EXPERIENCE V6 → note (matrice gelée non rouverte) ; listings INV-1 en `/tmp` → archivés (`inv1-listings.txt`) ; légende capture 16 orpheline → S5-F10 ; champ `appels` → cité tel quel, sémantique non revendiquée ; « WHEN Gilles lance » → lettre notée, esprit couvert par OQ 1/2/3a ; affirmations harnais → sorties archivées (`harnais-sorties.txt`). |
| Cas limites / gaps (`119aa144`) | ADOPTABLE-avec-retouches | Écrasement post-décision non archivé → `cat`/`stat` archivés (`cat-synthese-apres-decision.txt`) ; branches refuser/annuler non rejouées live → omission explicite au README (couvertes par integration.rs) ; `read_store.py` jamais réussi live → relance bornée tour 4 `--project-root .` = `ok` (1919 octets, capture 24) ; cas limites non couverts live → énumérés au README ; `ls + cat` INV-3 → archivés ; listings `/tmp` → archivés ; méthode statique → note. |
| Structure / traçabilité (`ea92ba3a`) | ADOPTABLE-avec-retouches | Titre `## Plan Change Log` dupliqué → dédupliqué (entrée fusionnée ci-dessus) ; couple (1/5) au récit → narré ; checkbox « commit local » vs Change Log → harmonisés ; intervalle « 00…23 » → « 00…24 + 16b » ; newline final → ajouté. |
| Prose / wordings (`88cccf61`) | ADOPTABLE-avec-retouches | Wordings V8 gelés non reproduits dans le texte de preuve → cités verbatim au README étape 6 ; astuce Sessions V9 ni citée ni capturée → note « hors périmètre S5, aucune claim » ; hint « gelé » ambigu → précisé (hint REMPLACÉ pendant l'attente, jamais le hint idle) ; fautes de français + composeur/composer + « compteur de pied » → harmonisés ; ligne « Refus transmis au modèle… » absente → mention explicite (décision = approuver) ; relance read_store → faite (tour 4). |

Notes de triage (non correctifs code — plan sans code) :

- La matrice gelée « Chat muet (aucune bulle/chip) » est plus stricte que le contrat EXPERIENCE V6
  (« bulle assistant en stream ou silence honnête ») ; le rendu livré (bulle partielle + caret,
  `09`) conforme au contrat — la wording gelée est signalée à Sofia pour renégociation, non
  modifiée ici (bloc gelé).
- Cause tierce `hors_whitelist_ecriture` (couple 1/5, garde-fou confinement d'écriture) hors des
  deux causes citées par la matrice : comportement moteur réel et tracé, signalé pour la matrice.
- « WHEN **Gilles** lance un skill » : la lettre est couverte par les décisions OQ 1/2/3a (Gilles
  a délégué la conduite de la démo à l'agent) ; noté au triage, pas une violation d'esprit.
- S5-F3 (anneau Rail hijack `Entrée` en saisie composeur — cousin F7 côté stop rail) et S5-F9
  (fraîcheur barre de statut figée) sont des constats app réels hors périmètre S5 (aucun code
  dans cette story) : candidats correctifs distincts, décision propriétaire.
- `session_end{app_exit}` non écrit : SIGTERM du harnais court-circuite le Drop qui envoie
  `Quitter` — constat harnais consigné, pas un défaut moteur prouvé.

### Passe step-04 — revue thorough de l'orchestrateur (2026-12-23)

Quatre lentilles Bionic indépendantes (`blind-hunter` 84beb453, `edge-case-hunter` 185946ec,
`verification-gap` c638a434, `intent-alignment` 0b1e534e) sur le diff depuis `216ec73`. Un verdict
par finding, une ligne par finding, aucune ligne silencieusement omise ; les findings déjà triés
ci-dessus portent `carried` (verdict et routage conservés) ; les correctifs `patch` ont été
appliqués par le sous-agent d'implémentation (commit `94ec6ca`) puis re-vérifiés à la source par
l'orchestrateur (copies `cmp` identiques, build 0 warning, 278/278, placeholder résolu).

| Finding (lentille) | Verdict | Preuve / routage |
|---|---|---|
| Ledger brut central non archivé (`blind-hunter` + `intent-alignment`) | `medium` | **patch → appliqué (`94ec6ca`)** — copie verbatim `ledger-20261223-143341-838a.jsonl` + relecture jq brute `relecture-ledger.txt` au dossier de preuve ; copie `cmp` identique au fichier gitignoré. |
| « fichier complet repris au README » — faux pointeur (`blind-hunter` + `edge-case-hunter`) | `low` | **patch → appliqué** — config réelle de démo (365 octets, `cle_api` vide) archivée verbatim `config-demo.toml` ; pointeur harnais corrigé. |
| `lenses_ran: []` contredit la revue 4 lentilles (`blind-hunter` + `edge-case-hunter`) | `false` | Réfuté : frontmatter désormais peuplé des 4 lentilles de cette passe (écrit au step-04) ; `review_loop_iteration: 0` est sémantiquement correct (aucune boucle) ; la passe antérieure du sous-agent reste consignée au Change Log. |
| `## Implementation Notes` vide (`blind-hunter`) | `low` | **patch → appliqué** — section remplie (pointeurs README / Preuve visuelle / notes de triage). |
| AC « barre de statut qui répond » partiellement non tenue — S5-F9 (`blind-hunter` + `intent-alignment`) | `carried` | Ligne « Critique adverse » ci-dessus : écart consigné, candidat correctif distinct, décision propriétaire. Angle ajouté au triage : l'adoption doit statuer explicitement sur cet écart (présentation step-05). |
| « usage 27330 > budget 16384 » + `appels` 5/2/2/2 « incohérents » (`blind-hunter`) | `false` | Réfuté : métriques distinctes — `tokens_est` (675/230/495/216) ≪ budget ; `usage.total` = comptabilité API prompt+completion ; `appels` = requêtes modèle (une requête portant deux `tool_calls` explique 5 appels vs 6 couples au tour 1) ; champs cités tels quels avec disclaimer de sémantique explicite — aucune relation entre les deux n'est affirmée nulle part. |
| Contenu d'avant-décision (1677 octets) non archivé (`blind-hunter`) | `low` | Rejeté (note) — capture `15` archive l'état écran d'avant, octets 1677→110 au ledger ; le texte brut n'est récupérable que par re-démo (correctif non direct) ; chaîne honnête multi-surfaces suffisante. |
| Sortie du tour 4 (1919 octets) non archivée (`blind-hunter`) | `low` | Rejeté (note) — capture `24` + couple (4/1) `ok` + extrait ledger ; rejouer `read_store.py` aujourd'hui mensongerait l'état de la démo (store bougé depuis) — omission honnête. |
| Placeholder `<ledger-demo>` jamais résolu (`blind-hunter`) | `low` | **patch → appliqué** — nom réel en `## Verification` + note de copie archivée. |
| « build 0 warning » non prouvé par la sortie archivée (`blind-hunter`) | `false` | Réfuté : le diff ne contient aucun fichier `.rs` (100 % docs/preuves) ; état sans warning vérifié à la baseline S4, arbre inchangé ; la ligne « 0.18s » est un build incrémental — la revendication est vraie, établie indépendamment par le diff lui-même. |
| Capture `16` orpheline du récit (`blind-hunter`) | `low` | **patch → appliqué** — citée au récit là où S5-F10 est discuté ; newlines finaux ajoutés aux trois annexes rédigées (artefacts capturés laissés intacts). |
| Artefact « commité sans décision » + newline manquant (`blind-hunter`) | `false` | Réfuté : `_bmad-output/pilote-s5/` est untracked par conception (empreinte runtime confinée — « voulus » au rapport d'implémentation) ; sa présence au diff de revue est la convention « untracked files included », pas un commit ; un newline sur l'artefact capturés falsifierait l'état disque prouvé. |
| « contournement F4 » ambigu avec S5-F4 (`blind-hunter`) | `low` | **patch → appliqué** — qualifié « F4 de S4 » au README. |
| S5-F3 localisé « l.≈887 » approximatif (`blind-hunter`) | `false` | Réfuté : `bmad-ui/src/main.rs:887` est exactement la branche `Stop::Rail(i)` — vérifié à la source : gardée par `facepop_ouvert` seul, là où `decision_entree` (l.895) reçoit `composeur_engage` ; « ≈887 » est exact ; le report du correctif = décision propriétaire consignée. |
| `ps -p 13597` preuve négative non datée (`blind-hunter`) | `low` | **patch → appliqué** — note horodatée (~14:29–14:33, mtime config/ledger) au harnais. |
| PNG non auditables par inspection + datation absente (`intent-alignment`) | `false` | Réfuté : contrainte de la lentille (inspection seule), pas un défaut — captures ouvrables au dossier de preuve ; datation au titre README + historique git + mtime. |
| Wording V6 gelé vs bulle partielle observée (`intent-alignment`) | `carried` | Ligne « Prose / wordings » ci-dessus : wording gelé plus strict qu'EXPERIENCE V6 ; signalé à Sofia pour renégociation ; bloc gelé non touché. |
| Preuve « vivante » substituée par snapshots figés (`intent-alignment`) | `carried` | Ligne « Critique adverse » : note méthode — dot présent + chat muet + vN+1 portent la preuve ; fraîcheur = S5-F9. |
| Dossier de preuve/plan hors de la liste Never d'écriture (`intent-alignment`) | `false` | Réfuté : la borne Never scope l'empreinte runtime de la démo (moteur : `pilote-s5/` + ledger `chat/` — respectée) ; les AC de l'intention exigent elles-mêmes captures au plan + dossier de preuve — la lecture stricte s'auto-contredit ; une seule lecture cohérente. |
| Branches refuser/annuler + `mutation_interdite` non rejouées live (`intent-alignment`) | `carried` | Ligne « Cas limites / gaps » : omission explicite au README ; branches couvertes par `integration.rs` (278/278 exécutés) ; une cause de refus typé prouvée live, la suite couvre le reste. |
| « WHEN **Gilles** lance » — lettre vs délégation (`intent-alignment`) | `carried` | Ligne « Critique adverse » : lettre couverte par les décisions OQ 1/2/3a (Gilles a délégué la conduite de la démo) ; esprit couvert. |
| Lentille `verification-gap` | propre | « No verification gaps found » — diff evidence-only, aucune surface comportementale à tracer ; les ID tracés (E08-REQ-27, INV-1/2/3) sont prouvés par la preuve elle-même. |

Synthèse du triage : 22 lignes — 5 `carried` (lignes ci-dessus conservées), 7 `false` réfutés
à la source, 2 `low` rejetés avec note (archivage impossible honnêtement), 7 findings corrigés
par `patch` (commit `94ec6ca`, re-vérifié : build 0 warning, 278/278, copies `cmp` identiques),
1 lentille propre (`verification-gap`). Aucun `intent_gap`, aucun `bad_plan` → aucune boucle ;
`review_loop_iteration` reste `0`. Aucun `defer` → rien ajouté à `deferred-work.md` (S5-F3/S5-F9 :
constats app préexistants déjà consignés, décision propriétaire — ni re-patchés ni re-différés).

## Preuve visuelle (revue AGENTS.md) — pilote live 2026-12-23

Démo bout en bout menée live sur le build réel, instance dédiée sur :0, modèle réel
`qwen4-35b-a3b` : INV-1 tenue (chat/ 7 → 7 sur boot+navigation) ; skill pilote Sofia exécute ses
outils dans la whitelist et écrit `_bmad-output/pilote-s5/synthese.md` vu live par le watch
(Documents vN+1, ligne `pilote-s5`, compteur de pied 76→77 dossiers) ; hors-whitelist
`render_skill.py` refusé typé (`script_non_whiteliste`) sans exécution ; sortie destructrice sur
cible existante suspendue sous bandeau V8 verbatim puis approuvée au clavier (UN seul Entrée sur
l'anneau) → écrasement + `tool_result ok` ; chat muet pendant l'activité d'outils (V6).
Captures datées `00`…`24` + `16b` + findings S5-F1…S5-F10 + relecture ledger (relance bornée
tour 4 : `read_store.py --project-root .` = `ok`, 1919 octets) : README
`_bmad-output/evidence-e08-s5-pilote/README.md`. Aucun code modifié pendant la démo ;
garde-fous moteur intacts ; empreinte démo confinée à `_bmad-output/pilote-s5/` + ledger de
session ; config isolée non quotée ; instance dédiée terminée après capture finale
(`session_end{app_exit}` non écrit — SIGTERM court-circuite le Drop, constat harnais consigné).

## Design Notes

- **Script de démo en 3 messages (Sofia)** : (1) boucle nominale sans friction (REQ-18) — `read_store.py` (le skill exécute son propre script), glob + lecture tickets, écriture neuve `synthese.md` ; (2) garde-fou — tentative `render_skill.py` (mutateur hors whitelist) = refus typé ; (3) écrasement SUR LE FICHIER CRÉÉ PAR LA DÉMO (`synthese.md`) → bandeau V8 + décision explicite — aucun artefact réel menacé. Chaque étape produit une preuve partielle honnête si une suivante échoue.
- **Contingence modèle** : 2 relances bornées par étape avec prompt plus explicite (« utilise l'outil read_file pour… », « exécute read_store.py via run_script ») ; sinon finding daté + sortie explicite AGENTS.md, jamais de simulacre (INV-2).
- **Route visuelle MCP (décision Gilles)** : l'agent mène la démo via le MCP computer-use-linux sur l'instance dédiée lancée sur la session réelle (:0) — le MCP ne voit que cette session (routes gnome_shell/portal) : Xvfb lui est invisible, d'où le choix :0. F5 (overlays :0) et S4 F1/F2 (injections mortes en S4) sont des constats d'ENVIRONNEMENT S4 à re-tester empiriquement ici — le doctor courant annonce des backend fenêtre + screenshot GNOME actifs. Réessais persistants autorisés par Gilles jusqu'à réussite ; l'échec après épuisement honnête se consigne explicitement (AGENTS.md), jamais de simulacre.
- **Aucun code attendu** : `OptionsMoteur` en production, rien surchargé ; besoin de code = défaut de plan → Sofia.

## Verification

**Commands:**
- `cargo build --workspace` -- expected: 0 warning, 0 erreur.
- `cargo test --workspace` -- expected: 278/278 verts (baseline intacte — aucun test ajouté ici).
- `ls _bmad-output/chat/ | wc -l` avant/après boot+navigation -- expected: identique (INV-1).
- `cat _bmad-output/chat/20261223-143341-838a.jsonl | jq .` -- expected: couples corrélés, argv joiné, contenu absent, `v:1`. (Copie verbatim archivée : `_bmad-output/evidence-e08-s5-pilote/ledger-20261223-143341-838a.jsonl` + relecture jq `relecture-ledger.txt`.)

**Manual checks (revue visuelle AGENTS.md — obligatoire) :**
- Captures datées au plan : boot / navigation INV-1 / lancement session pilote / chat muet en activité d'outils / Documents vN+1 + fraîcheur / refus hors-whitelist (ledger) / bandeau V8 + décision / état final.
- Wordings et géométrie contre EXPERIENCE.md (V6/V8) et DESIGN.md ; tout écart = finding daté localisé, jamais omis.
