---
title: 'Test hitl : recherche web derrière activation explicite, zéro émise quand éteint'
type: feature
ticket: '3'
created: '2026-12-26'
status: done
baseline_revision: 'c639921'
route: oneshot
route_source: auto
risk: low
review: thorough
review_source: pinned
lenses_ran: []
review_loop_iteration: 0
followup_review_recommended: false
context:
  - _bmad-output/evidence-e11-s3-survie-compactage/README.md
  - bmad-engine/src/lib.rs
  - _bmad-output/evidence-e12-s3-seuil-outils/README.md
warnings: []
deferred: []
---

<intent-contract>

## Intent

**Traces:** E13-REQ-01 · E13-REQ-02 · E13-REQ-04 · INV-1, INV-2, INV-3 · AC programme INIT-05.

**Problem:** la chaîne moteur (S1) et la surface UI (S2) sont livrées et pincées par tests, mais
l'AC programme INIT-05 (« recherche web testée derrière activation explicite du switch SearXNG »)
n'est pas TESTÉE bout en bout contre une instance SearXNG réelle : aucun test stub ne prouve qu'un
vrai moteur répond, que les résultats arrivent marqués non fiables au fil et au ledger, que le taint
du tour déclenche l'approbation V8 sur l'appel d'outil suivant, et que l'état éteint n'émet RIEN.

**Approach:** story de PREUVE hitl, zéro code app. Sous le mandat global Gilles 2026-12-26
(« enchaîne… ne me pose aucune question »), l'AGENT mène la démo via computer-use-linux sur une
instance SearXNG DÉDIÉE auto-hébergée sur cette machine (recette AD-22 pt 7, install native car
docker/sudo bloqués — décision d'orchestration n°4 du handoff), modèle réel
`http://100.122.213.77:1234/v1` (`qwen4-35b-a3b`, resident, `capabilities.tools: true` — même
endpoint que la preuve E12 S3), config app DEDIÉE (`XDG_CONFIG_HOME=/tmp/e13-s3-vcfg`, jamais la
config réelle de Gilles). Gestes explicites (INV-1) effectués par l'agent au nom du mandat :
activation/désactivation du switch, requêtes de recherche, décisions V8. Preuve datée
captures + ledger relu dans `_bmad-output/evidence-e13-s3-recherche-web/` — RIEN de fabriqué.

## Implementation Notes

- 2026-12-26 — Décisions d'orchestration tracées pour revue a posteriori Gilles (mandat) :
  (1) instance DÉDIÉE sur cette machine (native, uv+venv Python 3.12, port 8888 bindé 127.0.0.1) —
  l'instance de Gilles sur le PC fixe n'est JAMAIS pilotée (Must not change de la story) ; docker
  daemon actif mais user hors groupe docker + sudo bloqué `no_new_privileges` → install native ;
  (2) démo agent-menée via computer-use-linux (idiome E11 S3 / E12 S3 + recette input définitive
  AGENTS.md) — les gestes « de Gilles » (activation, recherche, décision V8) sont posés par l'agent
  au nom du mandat total, chaque geste capturé ;
  (3) endpoint modèle réel = 100.122.213.77:1234 (vérifié vivant avant démo : resident + tools) ;
  le serveur LM Studio LOCAL (port 1235) démarré pour la session est ARRÊTÉ en propreté finale ;
  (4) config démo seedée avant lancement (`url`, `modele`, `url_searxng = http://127.0.0.1:8888`,
  switch éteint par défaut) — interim sanctuarisé par S2 : l'URL vit en config app documentée ;
  (5) décisions V8 : les DEUX issues documentées (refus puis approbation exécutée), idiomme E12 S3 ;
  (6) « zéro émission » éteint — formulation exacte post-triage (EC1) : preuves LIVE = zéro
  `tool_call` au ledger (specs web non publiées — gate niveau 1) + réponse honnête du modèle ; le
  refus typé `recherche_desactivee` (garde niveau 2) n'est pas exercé live (impossible tant que le
  gate niveau 1 tient) et reste pincé par les tests unitaires moteur S1 ; le silence du log d'accès
  SearXNG (access log off) n'est pas une preuve indépendante. Détails au README d'evidence.

- 2026-12-26 — RUN MENÉ AU TERME (23:46→23:56) : instance SearXNG dédiée native UP (readiness
  HTTP 200 / 20 résultats), démo agent-menée complète captures 01→21 + ledger relu
  (`_bmad-output/evidence-e13-s3-recherche-web/README.md`) : phase OFF zéro émission (zéro tool_call
  + refus honnête modèle) ; geste ACTIVÉ ; web_search réel marqué `externe: true` au ledger ;
  dialogue V8 « enchaînement après contenu externe non fiable : searxng/web_search » avec les DEUX
  issues documentées (refus puis approbation exécutée) ; fetch_url chemin heureux prouvé sur boucle
  locale (17811 octets, marqué externe) ; phase OFF-2 zéro émission. Propreté : SIGTERM instance,
  serveur LM Studio local arrêté, app tuée, config réelle et instance de Gilles jamais touchées.
- 2026-12-26 — Findings datés au README d'evidence (jamais patchés hors story) : F1 anchoring
  modèle qwen4 (specs pourtant exposées — contrat app intact, qualité modèle) ; F2 sortant HTTPS
  externe bloqué côté process app dans cet environnement (erreur typée honnête, fetcher prouvé en
  boucle locale — finding d'environnement) ; F3 cause `transport_searxng` portée aussi par le
  fetcher vers cible non-SearXNG (vocabulaire S1 trié — candidat renommage au sweep) ; F4 access
  log SearXNG off → probe zéro émission = ledger + horodatages moteur (méthode consignée).

## Plan Change Log

## Review Triage Log

### 2026-12-26 — Review pass (thorough, 4 lentes Bionic indépendantes : `35d0018e` blind-hunter, `4cbe4e9e` edge-case-hunter, `24005a5a` verification-gap, `a156d1ff` intent-alignment)
- verdicts: 13 findings — high 0, medium 0, low 7, false 6, maybe-false 0
- findings:
  - `[low]` `[patch]` BH1+BH2 (groupé G1) — captures probes `04`/`08`/`19` mal labellisées : `04` octet-identique à `02` (clic avalé par le backdrop Sessions), `08`/`19` = vue base — la preuve « pas de changement d'état » n'était pas nommée — FIXÉ : section « Probes intermédiaires » du README + index re-labelé (octet-identique = clic avalé, documenté honnêtement).
  - `[low]` `[patch]` BH3 — la sonde curl shell qui étaye F2 (github HTTP 200, pas de proxy) n'était pas archivée dans l'evidence — FIXÉ : `sonde-sortant-shell-2026-12-26.txt` ajouté + référencé au README F2.
  - `[low]` `[patch]` BH5 — README et readiness JSON sans newline de fin — FIXÉ : newline ajouté au README (le JSON curl est une sortie machine telle quelle — laissé tel quel).
  - `[low]` `[patch]` BH6 — `turn_done` des tours 2-3 (probes) non mentionnés au chronologique — FIXÉ : note « Probes intermédiaires » (le ledger fait foi).
  - `[low]` `[patch]` BH8 — recette d'installation/run de l'instance absente de l'evidence (reproductibilité) — FIXÉ : section « Recette d'installation / run » du README (uv venv 3.12, requirements + msgspec, SEARXNG_SETTINGS_PATH, `python -m searx.webapp`, SIGTERM).
  - `[false]` `[reject]` BH4 — « ledger intégral absent du diff » : PAS un défaut — le ledger vit dans l'arbre repo (`_bmad-output/chat/…`) et l'extrait + sha256 l'attachent ; vérifiable depuis la machine de run.
  - `[false]` `[reject]` BH7 — « IP tailscale en clair dans le README » : PAS un défaut — endpoint LAN interne déjà présent dans l'evidence E12 (config démo) ; rien de secret n'est exposé (pas de token, LAN seul).
  - `[false]` `[reject]` BH9 — « pas de capture réseau pour zéro émission » : PAS un défaut — méthode documentée F4 + formulation exacte EC1 (les preuves live sont ledger + refus honnête ; la preuve réseau live exigerait une instrumentation absente du contrat).
  - `[false]` `[reject]` BH10 — « captures pas datées visiblement » : PAS un défaut — datage = en-tête run du README (23:46→23:56) + horodatages ledger + commit git ; les PNG n'embarquent pas de timestamp par conception du pont de capture.
  - `[low]` `[patch]` EC1 — sur-claim « zéro émission » : le refus typé `recherche_desactivee` présenté comme preuve live n'a jamais été exercé (gate niveau 1 empêche tout appel) ; « trois preuves » au lieu de deux live — FIXÉ : reformulation exacte au README (bloc « Preuve zéro émission » + F4) et à la décision (6) du plan ; ancrage code = tests S1, nommé comme tel.
  - `[false]` `[reject]` IA-a — substitutions tracées du mandat (gestes agent-menés au lieu de gestes Gilles, instance dédiée au lieu du PC fixe, les deux issues V8 documentées au lieu d'une décision Gilles) : PAS des écarts — décision d'orchestration n°2/5 du handoff, tracées aux décisions du plan et au README ; l'AC INIT-05 reste testée derrière activation explicite (geste réel du switch, capturé).
  - `[false]` `[reject]` IA-b — surface expectations vs surface diff : la lente elle-même confirme que les clauses « must not change » (instance de Gilles jamais pilotée, config réelle intacte, rien de fabriqué) sont honorées sur toutes les surfaces que le diff expose ; l'evidence EST l'artefact d'une story de preuve (zéro code attendu).
- groupes patch : G1 probes/labels (BH1+BH2+BH6), G2 sonde archivée (BH3), G3 newline (BH5), G4 recette run (BH8), G5 reformulation zéro émission (EC1). Patchés soi-même (route oneshot, story de preuve — zéro code).
- re-vérif : aucun code touché par les patches ; `cargo test --workspace` inchangé 450/0 (rappel post-S2).

## Verification

**Commands:**
- Readiness (avant démo) : `curl 'http://127.0.0.1:8888/search?q=test&format=json'` -- expected:
  HTTP 200 avec tableau `results` (un 403 = ligne `search.formats` manquante, cause typée
  `searxng_format_json_desactive`) — consigné ci-dessous avec la date.
- `cargo test -p bmad-ui` + `cargo test --workspace` -- expected: verts (story de preuve : aucun code
  touché ; la suite reste le garde-fou de non-régression pendant la run).
- Ledger relu après démo : `cat` + extraction jq des lignes web -- expected: résultats marqués
  `externe`/`source: searxng…`, historique intégral intact (INV-3).

**Manual checks (revue visuelle OBLIGATOIRE — AGENTS.md, démo UI live) :**
- Séquence captures datées `_bmad-output/evidence-e13-s3-recherche-web/` : switch ÉTEINT au premier
  lancement (wording figé) → requête web hors activation = refus typé `recherche_desactivee` au fil →
  geste switch ACTIVÉ (clic explicite) → recherche réelle : résultats au fil préfixés
  « CONTENU EXTERNE NON FIABLE — source: searxng… », ≤ 10 résultats, snippets tronqués → appel
  d'outil suivant du même tour = approbation V8 (dialogue capturé, puis REFUSÉ, puis ré-émis et
  APPROUVÉ — deux issues) → switch ÉTEINT de nouveau = refus typé → log d'accès SearXNG sans
  requête pendant les phases éteintes → SIGTERM propre de l'instance + settings re-diffé identique +
  serveur LM Studio local arrêté.
- Chaque capture citée existe sur disque (dossier evidence daté) — RIEN de fabriqué.

**Acceptance (EARS) :**
- E13-REQ-02: WHEN le switch est activé et une recherche demandée, the system shall rapporter les
  résultats de l'instance réelle marqués non fiables au fil ET au ledger (source searxng), bornés
  (≤ 10 résultats, snippets tronqués, HTML complet jamais au fil) — prouvé par captures datées +
  ledger relu.
- E13-REQ-03 (via REQ-02): WHEN un contenu web est dans le tour et qu'un outil est rappelé ensuite,
  the system shall passer par l'approbation V8 (taint observé live) — les deux issues documentées.
- E13-REQ-01/04: WHEN le switch est éteint, the system shall n'émettre aucune recherche (refus typé
  `recherche_desactivee` + zéro requête au log moteur) ; WHEN la démo finit, the system shall laisser
  une preuve datée complète (captures + ledger) testant l'AC programme INIT-05.
- Propreté: WHEN la démo finit, the system shall avoir tué l'instance dédiée par SIGTERM propre,
  re-diffé la settings identique, et n'avoir touché NI la config réelle de Gilles NI son instance.

<EOF>
## Auto Run Result

- Status: built
- Story de PREUVE hitl — zéro code app touché (diff = plan + dossier d'evidence daté uniquement).
- Run 2026-12-26 23:46→23:56, agent-mené sous mandat global Gilles (idiome E11/E12 S3) : instance
  SearXNG dédiée native UP (readiness HTTP 200 / 20 résultats), démo complète captures 01→21,
  ledger relu (`externe: true` + `source: searxng/…`, refus utilisateur tracé, historique intact),
  les DEUX issues V8 documentées (refus puis approbation exécutée), zéro émission prouvé phases OFF
  (formulation exacte post-triage EC1), propreté : SIGTERM instance dédiée, serveur LM Studio local
  arrêté, app tuée, config réelle et instance de Gilles jamais touchées.
- Revue thorough step-04 : 4 lentes Bionic indépendantes (`35d0018e`, `4cbe4e9e`, `24005a5a` clean,
  `a156d1ff`) — 13 findings : high 0 / medium 0 / low 7 / false 6 ; triage complet au Review Triage
  Log ; patches narrative G1-G5 (probes labellisées honnêtement, sonde sortant archivée, newline,
  recette run, reformulation zéro émission) ; pas de loopback.
- Findings d'environnement tracés (jamais patchés hors story) : F1 anchoring modèle qwen4 (specs
  pourtant exposées), F2 sortant HTTPS externe bloqué côté process app dans cet environnement
  (fetcher prouvé en boucle locale), F3 cause `transport_searxng` portée aussi vers cible non-
  SearXNG (candidat renommage au sweep), F4 access log SearXNG off (méthode probe consignée).
- Vérification : aucun code touché — `cargo test --workspace` inchangé **450/0 zéro warning**
  (rappel post-S2, commit c639921).
- followup_review_recommended: false — les quatre findings F1-F4 sont tracés datés au README
  d'evidence ; F2/F3 candidats sweep backlog, F1 candidat rétro (prompting).
- Board — mark done sous mandat : statut final du workflow = `built` ; marqué `done` sur le board
  sous le mandat global Gilles 2026-12-26 — preuve hitl menée au terme + revue thorough passée ;
  validation a posteriori disponible pour Gilles.
