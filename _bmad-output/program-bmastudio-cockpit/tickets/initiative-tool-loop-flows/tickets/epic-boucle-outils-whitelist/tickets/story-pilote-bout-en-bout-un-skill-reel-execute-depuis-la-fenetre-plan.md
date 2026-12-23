---
title: "Pilote bout en bout : un skill réel exécute depuis la fenêtre, le watch prouve vN+1 (E08 S5)"
type: feature
ticket: '5'
created: '2026-12-23'
status: in-progress
baseline_revision: '216ec73'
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
- [x] Approbation (incluse — décision OQ 3a) -- message n°3 sur cible existante → bandeau V8 verbatim capturé (`20`) → anneau accent sur « Approuver l'écrasement » Tab×8 (`21`) → UN SEUL Entrée → `tool_result ok` (110 octets) + fichier écrasé avec le contenu demandé ; bandeau retiré, composer dégelé (`22`, `23`).
- [x] Relecture ledger -- `cat` + jq sur `20261223-143341-838a.jsonl` : 26 lignes `v:1` ; 8 couples `{tour, appel}` corrélés ; argv joiné en `cible` (dont `_bmad/scripts/render_skill.py test`) ; contenu d'artefact absent en payload ; `turn_done` ×3 avec usage serveur + budget (+ `appels` au schéma).
- [x] Preuve au plan -- captures datées + findings S5-F1…S5-F8 dans la section « Preuve visuelle » ci-dessous et le README `_bmad-output/evidence-e08-s5-pilote/` (AGENTS.md) ; commit local, jamais poussé.
- [ ] Revue thorough -- 4 lentilles sessions Bionic indépendantes (AGENTS.md) sur le diff depuis `216ec73` ; triage ; plan → `built`. Adoption = Gilles.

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

## Plan Change Log

## Review Triage Log

## Preuve visuelle (revue AGENTS.md) — pilote live 2026-12-23

Démo bout en bout menée live sur le build réel, instance dédiée sur :0, modèle réel
`qwen4-35b-a3b` : INV-1 tenue (chat/ 7 → 7 sur boot+navigation) ; skill pilote Sofia exécute ses
outils dans la whitelist et écrit `_bmad-output/pilote-s5/synthese.md` vu live par le watch
(Documents vN+1, ligne `pilote-s5`, compteur de pied 76→77 dossiers) ; hors-whitelist
`render_skill.py` refusé typé (`script_non_whiteliste`) sans exécution ; sortie destructrice sur
cible existante suspendue sous bandeau V8 verbatim puis approuvée au clavier (UN seul Entrée sur
l'anneau) → écrasement + `tool_result ok` ; chat muet pendant l'activité d'outils (V6).
Captures datées `00`…`23` + findings S5-F1…S5-F8 + relecture ledger : README
`_bmad-output/evidence-e08-s5-pilote/README.md`. Aucun code modifié pendant la démo ;
garde-fous moteur intacts ; empreinte démo confinée à `_bmad-output/pilote-s5/` + ledger de
session ; config isolée non quotée ; instance dédiée terminée après capture finale
(`session_end{app_exit}` non écrit — SIGTERM court-circuite le Drop, constat harnais consigné).

## Plan Change Log

- 2026-12-23 — pilote live exécuté bout en bout depuis la fenêtre (route MCP :0, instance dédiée) ;
  cases Exécution cochées sauf revue ; section « Preuve visuelle » ajoutée ; findings S5-F1…S5-F8
  consignés (dont S5-F3 : anneau Rail périmé hijack `Entrée` en saisie composeur — cousin F7 côté
  rail, non corrigé ici, plan sans code) ; commit local attendu après revue.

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
- `cat _bmad-output/chat/<ledger-demo>.jsonl | jq .` -- expected: couples corrélés, argv joiné, contenu absent, `v:1`.

**Manual checks (revue visuelle AGENTS.md — obligatoire) :**
- Captures datées au plan : boot / navigation INV-1 / lancement session pilote / chat muet en activité d'outils / Documents vN+1 + fraîcheur / refus hors-whitelist (ledger) / bandeau V8 + décision / état final.
- Wordings et géométrie contre EXPERIENCE.md (V6/V8) et DESIGN.md ; tout écart = finding daté localisé, jamais omis.