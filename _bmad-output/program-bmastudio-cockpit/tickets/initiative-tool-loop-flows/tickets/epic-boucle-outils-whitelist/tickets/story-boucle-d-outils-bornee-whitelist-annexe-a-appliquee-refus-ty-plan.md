---
title: "Boucle d'outils bornée : whitelist Annexe A appliquée, refus typés tracés jamais exécutés, budget par appel interne"
type: feature
ticket: '3'
created: '2026-12-22'
status: built
baseline_revision: 'f785c28'
route: full
route_source: auto
risk: high
review: thorough
review_source: pinned
lenses_ran: [blind-hunter, edge-case-hunter, verification-gap, intent-alignment]
review_loop_iteration: 0
context:
  - bmad-core/src/wire.rs
  - bmad-core/src/ledger.rs
  - bmad-engine/src/lib.rs
  - bmad-engine/src/gate.rs
  - bmad-engine/tests/integration.rs
  - bmad-ui/src/chat.rs
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/EXPERIENCE.md
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-boucle-outils-whitelist/arch-epic-boucle-outils-whitelist/arch-epic-boucle-outils-whitelist.md
  - _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E08-REQ-01, E08-REQ-02, E08-REQ-03, E08-REQ-04, E08-REQ-05, E08-REQ-06, E08-REQ-07, E08-REQ-08, E08-REQ-09, E08-REQ-10, E08-REQ-11, E08-REQ-12, E08-REQ-13, E08-REQ-19, E08-REQ-20, E08-REQ-21 · Invariants : INV-1, INV-2, INV-3 · OKR : aucun (`okrs: []`).

**Problem:** Le moteur S1 mène un tour = UN POST SSE : le modèle ne peut appeler aucun outil, la whitelist Annexe A n'existe nulle part dans le code, aucune trace d'outil au ledger. La boucle bornée sur laquelle S4 (approbation) et S5 (pilote) poseront n'existe pas encore.

**Approach:** AD-9/11/12/14/20 [ADOPTED] : validation pure dans `bmad-core/src/outils.rs` (whitelist des 5 outils, structs d'arguments typées, confinement chemins, whitelist scripts audité), point d'exécution unique `bmad-engine/src/outils.rs` (fs borné, `uv run` argv, `kill_on_drop`), `tour()` devient une boucle interne bornée (≤16 appels d'outils/tour, budget fil complet par appel interne, usage cumulé), refus typés tracés `tool_call`/`tool_result` et rendus au modèle — jamais exécutés hors whitelist ; événements additifs `OutilAppele`/`OutilTermine`/`ApprobationRequise` ; chat muet sur les outils (V6).

## Boundaries & Constraints

**Always:** INV-1 — zéro token : un outil ne naît que d'un tour lancé par geste ; aucune commande UI ne porte d'intention d'outil (invariant gardé par test) · INV-2 — jamais de faux vert : refus typés, événements à payload réel · INV-3 — le filesystem est la base de données : trace d'outil écrite directement au ledger JSONL sur disque · discipline additive E07 : requête `RequeteTour` sans `tools` byte-identique (test de non-régression porté) · `gate.rs` n'exécute jamais d'outil (comportement existant préservé tel quel) · readers ledger E06 intacts (kinds inconnus ignorés — `resume_session`, `relire_fil`, `charger_historique`) · règle d'or : le partiel est écrit à l'interruption/erreur, jamais perdu · matrice E06+S1+S2 verte (baseline 216 tests workspace) · envelope ledger `v:1` conservée · aucun shell invoqué jamais (argv array, pas de `sh -c`) · aucune sortie destructrice exécutée sans approbation explicite.

**Never:** toucher S4 (mécanisme d'approbation, `EngineCommand::RepondreApprobation`, surface UI V8) ou S5 (pilote bout en bout) — en S3, un appel destructeur (`write_artifact` sur cible existante, tout `update_state`) est refusé typé `approbation_requise`, tracé, JAMAIS exécuté · aucun outil shell générique, aucune concaténation de commande depuis le modèle ou l'UI · aucune surface outil dans `bmad-ui` (aucun geste neuf, `chat.rs`/`pont.rs`/`main.rs` en lecture seule hormis tests) · compteur UI inchangé (« completion seule ») · aucune troncature silencieuse (marqueur explicite toujours) · échanges outils en vol jamais tronqués (AD-20) · pas de consolidation du transport gate/boucle (note AD-9 : le gate garde sa duplicité) · ne pas toucher les autres épopées, le conteneur, ni les companions ; le plan de build vit dans `story-<slug>-plan.md` ; la mise à jour de statut du store fait partie du commit.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| E08-REQ-01/13 | Tour stub avec frames `tool_calls` | Appel → résultat `role:"tool"` au fil → texte final | `turn_done` porte usage cumulé + nombre d'appels | Arrêt typé si borne/budget |
| E08-REQ-02 | Commande UI ou reprise hors tour gesture | Aucun tour geste | Aucun appel d'outil exécuté (test négatif) | — |
| E08-REQ-03/06 | Outil hors whitelist ; arguments à champ inconnu | Appel soumis au dispatch | Refus typé `schema_invalide` tracé, jamais exécuté | Refus rendu au modèle (REQ-09) |
| E08-REQ-04/05 | Chemin hors racine ; `write_artifact` hors `_bmad-output/**` | Arguments de chemin piégés | Refus `hors_racine` / `hors_whitelist_ecriture` tracés, jamais exécutés | Matrice de refus + relecture ledger |
| E08-REQ-07/08 | `run_script` mutation (`tickets.py mark`) ; script hors whitelist | argv soumis | Refus `mutation_interdite` / `script_non_whiteliste` ; exécutions saines en `uv run` argv array | Scripts factices sous racine temp |
| E08-REQ-09 | Refus de garde-fou sur un appel | Garde-fou refuse | Refus typé rendu au modèle comme résultat d'outil — jamais un silence | Protocole intact (tool message suit tool_calls) |
| E08-REQ-10 | Lecture, glob ou sortie de script au-delà des plafonds | 256 KiB / 500 entrées / 64 KiB dépassés | Troncature avec marqueur explicite — jamais silencieuse | Bornes par outil |
| E08-REQ-11 | Tour dépassant la borne 16 | Surcharge `OptionsMoteur` | Arrêt typé `limite_outils` + `turn_error` tracé | Jamais un hang |
| E08-REQ-12 | Fil complet sous 16 384 avec échanges outils en vol | Vérification par appel interne | Arrêt typé `budget` tracé ; échanges en vol conservés entiers | Jamais tronqués |
| E08-REQ-19 | Appel soumis au dispatch | `tool_call` + `tool_result` corrélés | Contenu d'artefact absent du ledger ; `v:1` tenu | Relecture brute (`cat` + jq) fait foi |
| E08-REQ-20 | Événements émis pendant un tour | `OutilAppele`/`OutilTermine`/`ApprobationRequise` | Readers et consommateurs existants intacts (discipline additive testée) | `_ => {}` gardée |
| E08-REQ-21 | `OutilAppele`/`OutilTermine` reçus par le chat | Événements tool au pompage | Bulles ignorées, aucune chip affichée ; requête chat byte-identique sans `tools` | Test chat + test wire |

</frozen-after-approval>

## Code Map

- `bmad-core/src/wire.rs` -- `RequeteTour` (l.41, SANS `tools`) gagne `tools: Option<Vec<ToolSpecWire>>` en `skip_serializing_if` (discipline déjà prouvée par `RequeteGate.avec_tools`) ; `MessageWire` (role+content) gagne champs outils optionnels (`tool_calls`, `tool_call_id`) — additif, byte-identique quand absents ; `ToolSpecWire`/`ToolCallDeltaWire`/`fusionner_tool_calls` réutilisés TELS QUELS (E07).
- `bmad-core/src/ledger.rs` -- `Details` (tag `kind` snake_case) : += variantes `ToolCall`/`ToolResult` + `TurnDone.appels: Option<u32>` ; readers défensifs (`resume_session` `_ => {}`, `relire_fil` filtre `message`) : AUCUN changement — kinds inconnus déjà ignorés (vérifié l.173/226).
- `bmad-core/src/outils.rs` -- NOUVEAU module PUR (AD-11) : specs `ToolSpecWire` des 5 outils Annexe A + schémas JSON, structs d'arguments typées (`deny_unknown_fields`), validations pures (confinement canonique racine + `_bmad-output/**`, whitelist scripts chemins relatifs exacts + sous-commandes tickets.py lecture), `RefusOutil` typé ; zéro I/O d'écriture ; matrice de refus sur fixtures.
- `bmad-engine/src/outils.rs` -- NOUVEAU : SEUL point d'exécution (AD-11), atteint uniquement depuis la boucle de `tour()` — lectures bornées 256 KiB, glob 500 entrées, écriture `_bmad-output/**` (contenu JAMAIS loggé), `uv run` spawn async (tokio `process`, `kill_on_drop`, timeout 120 s, stdout 64 KiB + stderr 16 KiB marqueurs de troncature, causes `timeout_script`/`uv_absent`) ; classification destructeur (cible existante / `update_state`).
- `bmad-engine/src/lib.rs` -- `tour()` (l.734) : un POST → boucle interne bornée ; `assembler` (l.716) : les paires anciennes se tronquent, les échanges en vol restent ENTIERS ; `OptionsMoteur` (l.146) : surcharges de test (borne appels, timeout script, whitelist scripts de test) — idiom `idle_par_frame` ; `EngineEvent` (l.120) : += 3 variants additifs ; `echouer`/`acquitter_annulation` : arrêtés typés `limite_outils`/`budget` via `CauseEchec::ErreurFlux` (idiome existant).
- `bmad-engine/tests/integration.rs` -- harnais stub `TcpListener` + `frames_sse` réutilisés tel quel ; forme des frames `tool_calls` = fixture `frames_tool_call_conforme` de `tests/gate.rs` (l.116) ; scripts factices sous racine temp + surcharge whitelist `OptionsMoteur`.
- `bmad-engine/src/gate.rs` -- LECTURE SEULE : n'exécute jamais d'outil, transport non consolidé (AD-9) — ne pas toucher.
- `bmad-ui/src/chat.rs` -- LECTURE SEULE côté rendu : `appliquer` garde `_ => {}` (l.~345) ; seuls des TESTS ajoutés (V6 : événements outil ignorés).
- `bmad-engine/Cargo.toml` -- tokio += feature `"process"` (1.54.2 déjà dans `Cargo.lock` — zéro paquet neuf, lock inchangé).
- Contrats : arch-epic AD-9..AD-14/AD-20 [ADOPTED] ; solution-design Annexe A cœur + posture (« every command leaves as text ») ; EXPERIENCE.md V6 [ADOPTED] (watch seul — chat muet).

## Tasks & Acceptance

**Execution:**
- [x] `bmad-core/src/outils.rs` -- créer le module pur : 5 specs Annexe A (`read_file`, `glob`, `write_artifact`, `run_script`, `update_state`) avec schémas JSON publiés au modèle ; structs d'arguments typées (champs inconnus refusés) ; validations pures — confinement (racine projet canonisée, `_bmad-output/**` pour l'écriture), whitelist scripts (chemins relatifs exacts des 3 racines, extension `.py`), sous-commandes tickets.py lecture seules (`next`/`status`/`trace`/`find`/`body` ; `pull`/`mark`/`move`/`add`/`note`/`mirror` → `mutation_interdite`), plafonds (256 KiB / 500 / 64 KiB+16 KiB) ; `RefusOutil` avec codes citables (`hors_racine`, `hors_whitelist_ecriture`, `schema_invalide`, `script_non_whiteliste`, `mutation_interdite`, `trop_gros`, `approbation_requise`) ; matrice de refus complète sur fixtures.
- [x] AUDIT scripts (AD-12, contrôle au-delà des critères — risk high) -- lire CHAQUE script candidat une fois sous `_bmad/scripts/`, `_bmad/method/scripts/`, `.agents/skills/*/scripts/` ; verdict LECTURE / MUTATEUR consigné par script en Implementation Notes (tableau complet) ; whitelist = scripts LECTURE audités + `tickets.py` (schéma sous-commandes lecture) ; tout script à effet d'écriture EXCLU (`render_skill.py`, `list_templates.py`, `detect_env.py`, `setup.py`, `migrate_v6.py`… attendus mutateurs — tranchés à la lecture, cas `render_skill.py` explicité) ; TOUT mutateur trouvé dans la whitelist BLOQUE la story.
- [x] `bmad-core/src/wire.rs` -- additif : `RequeteTour.tools` (`skip_serializing_if`) + champs outils de `MessageWire` + constructeurs (`assistant_outils`, `tool_result`) ; test de non-régression : sérialisation SANS `tools` identique à E06 (aucune clé fantôme) ; fixtures de frames `tool_calls` fusionnées.
- [x] `bmad-core/src/ledger.rs` -- `Details::ToolCall { tour, appel, tentative?, id?, nom, cible, octets? }` + `Details::ToolResult { tour, appel, tentative?, nom, statut, cause?, octets, extrait? }` (corrélation `{tour, appel}`) + `TurnDone.appels: Option<u32>` ; tests vocabulaire + preuves que `resume_session`/`relire_fil` ignorent les kinds outil (readers intacts).
- [x] `bmad-engine/src/outils.rs` -- point d'exécution unique : lectures bornées avec marqueur de troncature, glob borné 500, `write_artifact` confiné `_bmad-output/**` (contenu jamais loggé — cible + octets), `run_script` en `uv run` argv array (`kill_on_drop`, timeout script surchargeable, stdout/stderr bornés marqueurs explicites, `Annuler` tue le processus), causes typées `timeout_script`/`uv_absent` ; destructeurs (cible existante, `update_state`) → refus `approbation_requise` en S3.
- [x] `bmad-engine/src/lib.rs` -- `tour()` → boucle interne bornée (AD-9) : chaque POST porte `tools[]` (5 specs) ; `tool_calls` fusionnés dispatchés SÉQUENTIELLEMENT en ordre de venue ; avant chaque appel interne : gate budget fil complet (system + historique tronqué par paires + échanges en vol ENTIERS) → dépassement = arrêt typé `budget` ; compteur d'appels d'outils ≤ 16 (surcharge `OptionsMoteur`) → `limite_outils` + `turn_error` ; refus et résultats rendus au modèle comme `role:"tool"` (jamais un silence) ; `tool_call`+`tool_result` écrits au ledger pour CHAQUE appel soumis ; `OutilAppele`/`OutilTermine` émis (garde `relache` conservée) ; fin de tour : `message{assistant}` texte accumulé + `turn_done{usage cumulé, appels}` + `TourFini` (usage cumulé — compteur UI « completion seule » inchangé) ; `ttft_ms` = premier token du tour, `tok_s` = completion cumulée ÷ durée totale.
- [x] `bmad-engine/Cargo.toml` -- tokio += `"process"` ; vérifier `Cargo.lock` inchangé après build (feature seulement, zéro paquet neuf).
- [x] `bmad-engine/tests/integration.rs` -- matrice S3 sur le harnais existant : tour stub `tool_calls` → résultat `role:"tool"` au fil → texte final, `turn_done` usage cumulé + appels ; test négatif REQ-02 (commande UI/reprise = zéro outil) ; matrice de refus bout en bout (schéma, hors_racine, hors_whitelist_ecriture, script_non_whiteliste, mutation_interdite, approbation_requise) avec relecture ledger ; refus rendu au modèle ; plafonds + marqueurs ; borne 16 et budget via surcharges `OptionsMoteur` ; scripts factices `uv run` sous racine temp (uv présent) + annulation en plein script (kill) ; couples `tool_call`/`tool_result` corrélés relus (`lire_ledger`) ; contenu d'artefact ABSENT du ledger ; `v:1`.
- [x] `bmad-ui/src/chat.rs` -- tests seuls : `appliquer` ignore `OutilAppele`/`OutilTermine`/`ApprobationRequise` (aucune bulle, aucune chip, phase inchangée — V6 watch seul) ; pompage `pont.rs` inchangé (arms `_ =>` existants).

**Acceptance Criteria:**
- E08-REQ-01: WHEN un geste explicite lance un tour, THEN le moteur shall mener appels internes et exécutions d'outils bornés jusqu'au texte final ou arrêt typé.
- E08-REQ-02: IF aucun geste explicite n'a lancé le tour, THEN le moteur shall n'exécuter aucun appel d'outil.
- E08-REQ-02: WHEN une commande UI ou une reprise est émise, THEN le moteur shall n'exécuter aucun outil — seuls les `tool_calls` du modèle ouvrent un appel.
- E08-REQ-03: le moteur shall exposer au modèle uniquement `read_file`, `glob`, `write_artifact`, `run_script` et `update_state` — jamais d'outil shell générique.
- E08-REQ-04: IF un chemin d'appel résout hors de la racine projet, THEN le moteur shall refuser typé `hors_racine`, tracer au ledger et ne jamais exécuter.
- E08-REQ-05: IF `write_artifact` cible hors `_bmad-output/**`, THEN le moteur shall refuser typé `hors_whitelist_ecriture`, tracer et ne jamais exécuter.
- E08-REQ-06: WHEN un appel d'outil est soumis, THEN le moteur shall le valider par struct d'arguments typée avant toute exécution.
- E08-REQ-06: IF les arguments portent un champ inconnu ou un schéma invalide, THEN le moteur shall refuser typé `schema_invalide` et tracer.
- E08-REQ-07: le moteur shall exécuter `run_script` uniquement en `uv run` sur scripts whitelistés, argv array validé.
- E08-REQ-07: le moteur shall jamais concatérer de chaîne shell depuis le modèle ni l'UI — aucun shell invoqué.
- E08-REQ-08: IF `run_script` vise une mutation (`tickets.py` hors sous-commandes lecture), THEN le moteur shall refuser `mutation_interdite` et tracer.
- E08-REQ-09: WHEN un garde-fou refuse un appel, THEN le moteur shall rendre le refus typé au modèle comme résultat d'outil — jamais un silence.
- E08-REQ-10: le moteur shall borner lectures, glob et sorties de scripts, avec marqueur explicite de troncature — jamais silencieuse.
- E08-REQ-11: WHEN un tour dépasse sa borne d'appels d'outils (16), THEN le moteur shall s'arrêter typé `limite_outils` et tracer `turn_error`.
- E08-REQ-12: WHEN chaque appel interne est émis, THEN le moteur shall vérifier le budget 16 384 du fil complet.
- E08-REQ-12: le moteur shall conserver entiers les échanges outils en vol — jamais tronqués.
- E08-REQ-12: IF le budget est dépassé, THEN le moteur shall s'arrêter typé `budget` et tracer au ledger.
- E08-REQ-13: WHEN un tour finit, THEN le ledger shall porter l'usage cumulé et le nombre d'appels de tous ses appels internes.
- E08-REQ-13: le compteur UI shall garder la quantité « completion seule » — inchangée.
- E08-REQ-19: WHEN un appel d'outil est soumis, THEN le moteur shall tracer `tool_call` + `tool_result` corrélés par tour et appel.
- E08-REQ-19: le ledger shall porter cible et octets d'un artefact — jamais son contenu ; envelope `v:1` conservée.
- E08-REQ-20: le moteur shall émettre `OutilAppele`, `OutilTermine` et `ApprobationRequise` — additifs, readers et consommateurs existants intacts.
- E08-REQ-21: le chat shall afficher aucune bulle ni chip d'outil en P4 — la preuve reste le watch.
- INV-3: le moteur shall écrire la trace d'outils directement au ledger JSONL sur disque — filesystem, base de données.

## Implementation Notes

**Livraison 2026-12-22 (implémentation directe, sans `bmad-build`) — 245 tests workspace verts
(baseline 216 + 29 neufs), zéro warning.

### Fichiers livrés

- `bmad-core/src/outils.rs` (NOUVEAU, pur) : 5 specs Annexe A + schémas JSON, structs d'arguments
  typées (`deny_unknown_fields`), confinement lexical (`confiner`/`confiner_ecriture`), whitelist
  `WHITELIST_SCRIPTS` (const auditable), sous-commandes `tickets.py` lecture seules, `RefusOutil`
  (codes : `hors_racine`, `hors_whitelist_ecriture`, `schema_invalide`, `script_non_whiteliste`,
  `mutation_interdite`, `trop_gros`, `approbation_requise`), `valider_appel`, `cible_pour_ledger`.
  12 tests de matrice de refus sur fixtures (zéro I/O).
- `bmad-core/src/wire.rs` (additif) : `RequeteTour.tools` (`skip_serializing_if`, test de
  non-régression byte-identique E06), champs outils optionnels de `MessageWire`
  (`tool_calls`/`tool_call_id`) + `MessageToolCallWire`/`MessageFonctionWire` + constructeurs
  `assistant_outils`/`tool_result`. `ToolSpecWire`/`fusionner_tool_calls` réutilisés tels quels.
- `bmad-core/src/ledger.rs` (additif) : `Details::ToolCall`/`Details::ToolResult`
  (corrélation `{tour, appel}`, `tentative`/`id`/`cause`/`extrait` optionnels), `TurnDone.appels`.
  Tests vocabulaire + preuve que `resume_session`/`relire_fil` ignorent les kinds outil.
- `bmad-engine/src/outils.rs` (NOUVEAU) : SEUL point d'exécution — `executer_appel` (validation
  pure → classificateur destructeur S3 → exécution bornée), lectures 256 KiB + marqueur, glob
  500 entrées + marqueur (matching `*`/`**` maison, déterministe), écriture `_bmad-output/**`
  (contenu jamais loggé), `uv run` argv array (`kill_on_drop`, timeout surchargeable 120 s,
  stdout 64 KiB/stderr 16 KiB bornés + marqueurs, causes `timeout_script`/`uv_absent`),
  défense en profondeur : re-canonisation disque + `starts_with(racine)` partout.
- `bmad-engine/src/lib.rs` : `tour()` = boucle interne bornée (AD-9) — chaque POST porte
  `tools[]` (5 specs) ; `tool_calls` fusionnés dispatchés séquentiellement ; gate budget
  `assembler_tour` à CHAQUE appel interne (échanges en vol ENTIERS, paires anciennes tronquées) ;
  borne 16 surchargeable → `limite_outils` + `turn_error` ; refus et résultats rendus au modèle
  en `role:"tool"` ; `tool_call`+`tool_result` écrits au ledger pour CHAQUE appel soumis ;
  `OutilAppele`/`OutilTermine` émis (gardes `relache` conservées) ; fin de tour : une seule
  `message{assistant}` accumulée + `turn_done{usage cumulé, appels}` + `TourFini` (compteur UI
  « completion seule » inchangé) ; `OptionsMoteur` += `borne_appels_outils`, `timeout_script`,
  `whitelist_scripts`, `budget_tokens` ; `EngineEvent` += `OutilAppele`/`OutilTermine`/
  `ApprobationRequise` (ce dernier ADDITIF mais NON ÉMIS en S3 — doc du variant : « émis par S4 »).
  Destructeurs S3 : `write_artifact` cible existante + tout `update_state` → refus typé
  `approbation_requise`, tracé, jamais exécuté (seam S4 : CE point de refus seul changera).
- `bmad-engine/Cargo.toml` : tokio += feature `"process"` (voir écart Cargo.lock ci-dessous).
- `bmad-engine/tests/integration.rs` : +10 tests S3 sur le harnais stub existant (nominal avec
  usage cumulé + appels ; matrice de refus bout en bout à 6 appels ; write_artifact neuf/existant ;
  plafond 256 KiB + marqueur ; borne 16 ; budget + échanges entiers ; `uv run` sain sous racine
  temp ; annulation en plein script ; négatif REQ-02 zéro outil). Ajustement harnais :
  `connection: close` dans la réponse stub (N POST par tour ; reqwest ne poolerait plus la
  connexion fermée du stub — test only, production inchangée).
- `bmad-ui/src/chat.rs` : TEST SEUL (+1) — `appliquer` ignore les 3 événements outil (aucune
  bulle, phase et compteur inchangés — V6 watch seul). `pont.rs`/`main.rs` intacts (bras `_ =>`).
- `bmad-engine/src/gate.rs` : NON TOUCHÉ (AD-9, duplicité du transport préservée).

### Audit AD-12 — verdict LECTURE / MUTATEUR par script (chaque script lu/scané une fois)

Méthode : scan systématique des indicateurs d'écriture (`open(w/a/x)`, `write_text/bytes`,
`mkdir`, `rmtree`, `unlink`, `os.rename/replace`, `shutil.copy*`, `touch`, `urlopen`,
`subprocess`) sur les 3 racines, puis LECTURE ciblée des cas ambigus (dont `render_skill.py`,
explicité au plan). Verdicts :

| Racine | Script | Verdict | Justification (indice) |
|---|---|---|---|
| `_bmad/scripts/` | `bmod_utils.py` | LECTURE | aucun indicateur d'écriture |
| `_bmad/scripts/` | `config_utils.py` | LECTURE | lookups purs (INI/TOML), zéro écriture |
| `_bmad/scripts/` | `detect_env.py` | **MUTATEUR — EXCLU** | `_atomic_write_text` + `mkdir` (attendu mutateur du plan) |
| `_bmad/scripts/` | `frontmatter.py` | LECTURE | `yaml.dump` → chaîne retournée, zéro écriture fichier |
| `_bmad/scripts/` | `knowledge.py` | LECTURE | aucun indicateur |
| `_bmad/scripts/` | `list_templates.py` | **EXCLU** | `subprocess gh api` + `urlopen` : effets réseau/gh, pas une lecture racine (attendu du plan) |
| `_bmad/scripts/` | `render_skill.py` | **MUTATEUR — EXCLU** | cas explicité au plan : `mkdir` staging + écritures rendues (rendu de skill = mutation disque) |
| `_bmad/scripts/` | `resolve_config.py` | LECTURE | aucun indicateur |
| `_bmad/scripts/` | `resolve_customization.py` | LECTURE | aucun indicateur |
| `_bmad/scripts/` | `roster.py` | LECTURE | aucun indicateur |
| `_bmad/scripts/` | `setup_check.py` | LECTURE | stderr seul |
| `_bmad/method/scripts/` | `frontmatter.py` | LECTURE | idem `_bmad/scripts/` |
| `_bmad/method/scripts/` | `spec_lint.py` | LECTURE | aucun indicateur |
| `_bmad/method/scripts/` | `tickets.py` | **WHITELIST SPÉCIALE** | mutateur global, mais sous-commandes `next`/`status`/`trace`/`find`/`body` de LECTURE autorisées par schéma ; `pull`/`mark`/`move`/`add`/`note`/`mirror` (+ toute inconnue) → `mutation_interdite` |
| `.agents/skills/bmad/scripts/` | `bmod_utils`/`config_utils`/`frontmatter`/`knowledge`/`resolve_config`/`resolve_customization`/`roster`/`setup_check` | LECTURE | mêmes fichiers que `_bmad/scripts/` |
| `.agents/skills/bmad/scripts/` | `detect_env.py`, `render_skill.py`, `setup.py` (34 indicateurs), `migrate_v6.py` (14), `modules.py` (`rmtree_force`), `stamp_release.py` (`write_bytes`), `startup_check.py` (`os.fdopen "w"`), `validate_manifests.py` (`shutil.copytree` — même derrière un chemin rare, EXCLU) | **MUTATEURS — EXCLUS** | effets d'écriture constatés |
| `.agents/skills/bmad/scripts/` | `list_templates.py` | **EXCLU** | idem `_bmad/scripts/` |
| `.agents/skills/bmad-advanced-elicitation/` | `pick_methods.py` | LECTURE | aucun indicateur |
| `.agents/skills/bmad-agent-po/` | `frontmatter.py`, `read_store.py` | LECTURE | stderr seul / lecture store |
| `.agents/skills/bmad-agent-po/` | `memlog.py` | **MUTATEUR — EXCLU** | `open(tmp,"wb")` + write |
| `.agents/skills/bmad-brainstorming/` | `frontmatter.py` | LECTURE | idem |
| `.agents/skills/bmad-brainstorming/` | `brain.py` | **MUTATEUR — EXCLU** | `out.parent.mkdir` (rendu HTML) |
| `.agents/skills/bmad-brainstorming/` | `ideas.py` | **MUTATEUR — EXCLU** | `os.replace` + `write_text` |
| `.agents/skills/bmad-creative-agent-director/` | `creative_lint.py`, `frontmatter.py` | LECTURE | aucun indicateur |
| `.agents/skills/bmad-customize/` | `frontmatter.py`, `list_customizable_skills.py` | LECTURE | aucun indicateur |
| `.agents/skills/bmad-deep-recon/` | `frontmatter.py` | LECTURE | idem |
| `.agents/skills/bmad-deep-recon/` | `recon_kit.py` | **MUTATEUR — EXCLU** | `os.replace` + `os.write` |
| `.agents/skills/bmad-eval/` | `aggregate_benchmark.py`, `frontmatter.py` | LECTURE | agrège et imprime, zéro écriture |
| `.agents/skills/bmad-eval/` | `convert_cases.py`, `eval_common.py`, `run_evals.py` (`copytree`), `run_matrix.py`, `run_triggers.py` | **MUTATEURS — EXCLUS** | mkdir/write/copytree (harnais d'éval écrit ses sorties) |
| `.agents/skills/bmad-facilitate/` | `frontmatter.py`, `progress.py` | LECTURE | aucun indicateur |
| `.agents/skills/bmad-forge-idea/` | `resolve_personas.py` | LECTURE | délègue en subprocess aux résolveurs LECTURE audités (`resolve_config`/`resolve_customization`) |
| `.agents/skills/bmad-founder-agent-advisor/` | `founder_numbers.py` | **MUTATEUR — EXCLU** | `out.open("w")` |
| `.agents/skills/bmad-party-mode/` | `resolve_party.py` | LECTURE | idem délégation `resolve_personas` |
| `.agents/skills/bmad-party-mode/` | `party_memory.py` | **MUTATEUR — EXCLU** | `open(path,"ab")` + `os.replace` |
| `.agents/skills/bmad-retrospective/` | `git_evidence.py` | LECTURE | subprocess git en LECTURE SEULE (`git log`) ; JSON stdout |
| `.agents/skills/bmad-shard-pro/` | `frontmatter.py` | LECTURE | idem |
| `.agents/skills/bmad-shard-pro/` | `shard_tool.py` | **MUTATEUR — EXCLU** | 19 indicateurs d'écriture |
| `.agents/skills/bmad-toolsmith/` | `count_tokens.py`, `cut_check.py`, `frontmatter.py`, `prepass.py`, `registry.py`, `scan_config_reads.py`, `scan_legacy_module.py`, `scan_paths.py`, `scan_scripts.py`, `validate_bmod.py` | LECTURE | aucun indicateur d'écriture |
| `.agents/skills/bmad-toolsmith/` | `init_skill.py`, `process_template.py` | **MUTATEURS — EXCLUS** | écritures de sorties |
| `.agents/skills/bmod-method/` | `frontmatter.py`, `spec_lint.py` | LECTURE | idem `_bmad/method/scripts/` |
| `.agents/skills/bmod-method/` | `tickets.py` | **WHITELIST SPÉCIALE** | idem `_bmad/method/scripts/tickets.py` |

**Aucun mutateur dans `WHITELIST_SCRIPTS`** — gardé par test
(`whitelist_production_saine` : entrées exactes des 3 racines, `.py`, confinées, sans doublon,
mutateurs attendus absents).

### Discrimination (preuves négatives, mutations restaurées après chacune)

| Garde retirée | Test devenu ROUGE |
|---|---|
| confinement racine (`confiner` au dispatch `read_file`) | `bmad-core::outils::tests::refus_hors_racine` FAILED |
| préfixe `_bmad-output/` (`confiner_ecriture`) | `refus_hors_whitelist_ecriture` FAILED |
| whitelist scripts (`valider_appel`) | `refus_script_non_whiteliste` FAILED |
| sous-commandes `tickets.py` | `refus_tickets_py_mutation` FAILED |
| gate budget (`assembler_tour`) | `budget_depassement_arret_type` + `branche_budget_tour_echoue_type` FAILED |
| borne 16 (`limite_outils`) | `borne_appels_arret_type_limite_outils` FAILED |

Restauration vérifiée après chaque mutation : suites core (46) et integration (43) de nouveau
vertes. Bug réel attrapé au passage par les tests d'intégration : `dans_racine` ré-attachait le
nom du PARENT au lieu du fichier pour les cibles inexistantes (écriture fantôme sous
`_bmad-output/_bmad-output`) — corrigé (`write_artifact_neuf_execite_existante_refuse` le garde).

### Écarts consignés pour la revue

1. **Cargo.lock** : le plan prévoyait « lock inchangé » — la feature tokio `process` ajoute UN
   paquet transitif (`signal-hook-registry 1.4.8`, déjà dans l'arbre de l'écosystème via d'autres
   crates) : +11 lignes de lock, AUCUN paquet de premier niveau neuf. Feature seulement, comme
   prescrit par AD-12/Stack.
2. **Risque résiduel AD-12** (déjà consigné au plan) : pas de confinement chemin au niveau des
   ARGUMENTS de `run_script` — un script LECTURE peut lire hors racine via un argument de chemin ;
   l'audit exclusif des scripts LECTURE ferme le côté mutation, la sortie reste bornée et tracée.
   Soumis au jugement de la revue au regard de l'Annexe A.
3. **Revue visuelle AGENTS.md** : S3 est côté moteur — AUCUN rendu neuf, comportement observable
   de l'app inchangé (chat muet V6 gardé par test `evenements_outils_ignores_par_le_chat_v6`).
   La vérification visuelle du build app (comportement inchangé + watch) reste à faire à la revue
   (`bmad-code-review`), conformément à la règle du dépôt — déclarée ici, pas omise en silence.
4. Statut du store : laissé `in-progress` — la passe de revue (lenses) n'a pas été execiée dans
   cette session ; le statut passera à la valeur de workflow à l'issue de la revue.

### Audit matrice E08 (build — 2026-12-22, après livraison de l'implémenteur)

- Ligne E08-REQ-10 : la matrice de l'implémenteur ne couvrait que le marqueur READ 256 KiB.
  Ajoutés `plafond_glob_marqueur_explicite` (501 fichiers → plafond 500 + marqueur explicite
  rendu au modèle) et `plafond_sortie_script_marqueur_explicite` (100 000 octets stdout →
  64 KiB + marqueur, `uv run` sous racine temp).
- **Bug réel attrapé par l'audit** : `globber` matchait la chaîne entière du chemin relatif
  comme UN SEUL composant — les motifs multi-segments (`_bmad-output/**`, `docs/*.md`, ceux
  que le schéma de l'outil publie au modèle) ne matchaient JAMAIS ; `peut_descendre`
  élagait en outre les sous-répertoires avec le PREMIER segment du motif à chaque profondeur
  (motif profond `docs/**` élagué dès `docs/sub`). Correction : matching par COMPOSANTS +
  descente tenant compte des segments consommés ; gardé par `globber_motifs_profonds`
  (unitaire) et `plafond_glob_marqueur_explicite` (bout en bout).
- Test symlink fugueur AJOUTÉ à `confinement_disque_et_lecture_bornee` (le docstring le
  promettait sans le tester) : lien sous la racine pointant `/etc/passwd` → `hors_racine`
  à la canonisation disque.
- Résultat : `cargo test --workspace` = **248 verts** (baseline 216 + 32 neufs), zéro warning ;
  `cargo build --workspace` propre ; `git diff --stat Cargo.lock` = +11 (écart 1 ci-dessus).

### Revue thorough (2026-12-22) — issue, plan porté `built`

- 4 lenses Bionic indépendantes (Blind Hunter `04e272fc`, Edge Case Hunter `bcf81622`, Verification Gap `455f61ed`, Intent Alignment `2a7eaaa1`) — rapports intégraux lus avant tout verdict ; triage complet au « Review Triage Log » : 2 `high`, 6 `medium`, 6 `low` patchés ; 2 `low` rejetés (fix non direct) ; 12 `false` réfutés ; **0 `intent_gap` / 0 `bad_plan`** → pas de loopback (`review_loop_iteration` = 0).
- 14 patches appliqués par l'implémenteur (session `8007bcc5`, réengagement step-04, UN message) : gate budget incluant les `arguments` des tool calls (AD-20/REQ-12) ; reset `compteur_appels` déplacé sous `verrou_tour` (conditionné `tentative == 1`) ; drain-and-discard du tube après troncature `lire_borne` + test discriminant 4 Mio ; fallback `cible_pour_ledger` masqué pour `write_artifact` (REQ-19/AD-14) ; 6 tests nouveaux (sortie non nulle `exit_2`, timeout borné, reprise de ledger-portant-lignes-outil, cycle de vie compteur, id déterministe sans id serveur, drain tube) ; commentaire Cargo.toml réconcilié (écart 1) ; docs `lire_borne`/`Details::ToolCall.cible` + typo `turn-independent` ; `octets` lus avant marqueur ; rename test `plein` ; newlines finaux des 4 fichiers du build.
- **Bug réel trouvé en patchant** (hors lenses) : au timeout, un petit-enfant Python orphelin peut tenir le tube ouvert (kill mono-niveau, limitation AD-12 documentée) et `lecteur_stdout.await` bloquait ~30 s → lecteurs désormais bornés par `TOLERANCE_LECTEURS_APRES_TIMEOUT` (250 ms), cause typée immédiate. Risque résiduel signalé par l'implémenteur : un script mourant proprement APRÈS le timeout avec sortie non lue la perd — comportement contractuel déjà (le script a dépassé son budget).
- Id au ledger : la ligne `tool_call` consigne désormais l'id EFFECTIF (`ids[i]`, repli `call_<tour>_<appel>` compris) — sans quoi le repli sans id serveur aurait tracé `None`.
- Vérification rejouée par la revue après patch : `cargo test --workspace` = **255 passed / 0 failed** (baseline 216 + 39 neufs), `cargo build --workspace` = 0 warning / 0 erreur (recompilation forcée des crates touchées). `{diff_file}` réécrit sur l'arbre patché (`.tmp-review/bmad-e08-s3-review.diff`, 3 845 lignes) et relu.
- Rien différé (0 entrée `deferred-work.md`) : tout finding survivant est patché ; les 2 `low` rejetés et les 12 `false` sont réfutés au log, pas reportés.
- Revue visuelle AGENTS.md : non applicable à S3 (moteur seul — aucun rendu neuf ; chat muet V6 gardé par `evenements_outils_ignores_par_le_chat_v6`) — déclarée au Review Triage Log, jamais omise en silence ; la vérification visuelle du build app reste du ressort de la passe `bmad-code-review`.
- Statut store : porté `built` via `tickets.py mark` au commit (écart 4 des Notes ci-dessus résolu) ; la story ne passera `done` que sur décision de Gilles.

## Plan Change Log

## Review Triage Log

- 2026-12-22 — Passe thorough (route full, risk high). 4 lenses Bionic indépendantes lancées en parallèle puis rapportées ; rapports INTÉGRALS lus avant tout verdict (règle AGENTS.md — sessions `session_control` projet `self`, modèle par défaut de l'appareil, chacune idle après inspection seule) : Blind Hunter `04e272fc` — plancher N = min(floor(√196,3)+1, 10) = 10 (diff 201,1 kB), 14 findings ; Edge Case Hunter `bcf81622` — 5 findings + vérification de claims contre le plan ; Verification Gap `455f61ed` — 4 gaps pré-vérifiés (règle : trusted as filed) + 3 autres findings ; Intent Alignment `2a7eaaa1` — audit strictement descriptif : 9 lectures défendables (R-A..R-I), lecture implémentée, 10 divergences de surfaces. Diff `.tmp-review/bmad-e08-s3-review.diff` (201 058 B, 3 466 lignes, baseline `f785c28`) ; claims_file = le plan. Chaque claim non pré-vérifié re-vérifié au code aux lignes citées pendant ce triage. Tally : 2 `high`, 6 `medium`, 6 `low` → `patch`, 2 `low` rejetés (fix non direct), 12 `false`, 0 `maybe-false` — **0 `intent_gap`, 0 `bad_plan`** → pas de loopback, `review_loop_iteration` reste `0`.
- 2026-12-22 — Revue visuelle AGENTS.md : déclarée explicitement, jamais omise en silence. S3 est côté moteur — AUCUN rendu neuf ; le silence du chat sur les événements outil est gardé par `evenements_outils_ignores_par_le_chat_v6`. La vérification visuelle du build app (comportement observable inchangé + watch) reste du ressort de la passe `bmad-code-review` — écart 3 déjà consigné au plan ; non-applicabilité motivée ici conformément à la règle du dépôt.

### Blind Hunter (`04e272fc`)

- BH-1 — `bmad-engine/src/lib.rs:748-757` (`assembler_tour`) : l'estimation `est = est_tokens(&m.content)` ne mesure que le `content` ; les `arguments` des `tool_calls` (jusqu'à 256 KiB chacun ≈ 87k tokens pour `write_artifact`) n'entrent jamais dans `total` — le gate « fil complet » AD-20/REQ-12 est aveugle sur son plus gros contributeur possible ; l'arrêt typé `budget` ne se déclenchera que côté serveur (4xx) ou jamais. Vérifié vrai (closure et gate relus ; aucun test de dépassement imputable aux arguments seuls). Verdict `high`, route `patch` — regroupé avec EC-5. Action : P1.
- BH-2 — l'interrupteur `limite_outils` refusant un lot ne trace aucun couple `tool_call`/`tool_result` (REQ-19 « refus compris »). Faux : AD-10 est un interrupteur dur qui fire AVANT dispatch — les appels d'un lot refusé ne sont jamais « soumis au dispatch », périmètre que REQ-19 scope (« WHEN un appel d'outil est soumis ») ; l'arrêt lui-même est tracé (`turn_error` + `TourErreur` porteur du code exact `limite_outils`). La moitié « lot partiellement licite abandonné » découle de la même sémantique interrupteur-dur — comportement documenté, pas un défaut. Verdict `false`.
- BH-3 — I/O bloquante `std::fs` dans le runtime current-thread (AD-2) : une lecture 256 KiB ou un glob 500+ figerait l'engine. Vérifié : réel mais borné ms-échelle sur fs local (plafonds durs 256 KiB/500 entrées) ; la correction minimale serait une restructuration `spawn_blocking` (pas directe) et la rencontre quotidienne à cette échelle est improbable. Verdict `low`, REJETÉ (règle low + fix non direct).
- BH-4 — l'`extrait` du ledger embarque la première ligne du fichier lu, en tension avec « contenu JAMAIS au ledger ». Faux : l'invariant scope le CONTENU d'artefact ÉCRIT (`write_artifact` — testé absent au ledger) ; l'extrait de LECTURE est le vocabulaire borné « une ligne, 200 chars » d'AD-14 (citability), pas du contenu d'artefact. Verdict `false` — regroupé avec VG-o2.
- BH-5 — la doublure disque `ecrire_artefact` (engine) renverrait `hors_racine` là où le core refuse `hors_whitelist_ecriture`. Faux : l'arm engine est INATTEIGNABLE pour cette condition — `confiner_ecriture` (core) garantit le préfixe `_bmad-output/` avant dispatch ; la doublure ne peut attraper qu'une fuite de racine, qui est correctement `hors_racine` (défense en profondeur, pas une incohérence atteignable). Verdict `false`.
- BH-6 — marqueur glob faux à exactement 500 entrées matchantes (« 500 atteintes » sans troncature réelle). Vérifié : réel, bornes rares (dossier de exactement 500) ; la correction (drapeau poussé par `globber` lui-même) dépasse une correction directe. Verdict `low`, REJETÉ (fix non direct).
- BH-7 — commentaire `bmad-engine/Cargo.toml:20` « zéro paquet neuf » contredit le lock (+11 lignes, `signal-hook-registry` transitif de tokio `process`) : deux sources de vérité qui se contredisent. Vérifié vrai (lock relu ; écart 1 déjà consigné mais commentaire jamais réconcilié). Verdict `low`, route `patch` — regroupé avec EC-4. Action : P8.
- BH-8 — comportements documentés sans test : (a) id déterministe `call_<tour>_<appel>` quand le serveur n'émet pas d'`id` (`lib.rs:1044`) — vérifié : toutes les fixtures portent `id` (`integration.rs:1585`), le repli n'est jamais exercé ; (b) survie du compteur à travers « Réessayer » — regroupé avec VG-g1 (même coin de corrélation `{tour, appel}`, même harnais). (a) : verdict `low`, route `patch` (test direct — le repli reste cohérent par construction, mais la corrélation ledger mérite d'être gardée). Action : P7 + assertion id déterministe.
- BH-9 — doc `lire_borne` « Le tube est remis en tête après lecture » (faux : le code casse et lâche le tube) + doc `Details::ToolCall` `cible` = « chemin canonisé » (faux : tracé AVANT exécution depuis les arguments bruts — chemin relatif confiné lexicalement ou argv joiné). Vérifié vrai aux lignes citées (`engine/outils.rs:355`, `core/ledger.rs:78`, `core/outils.rs:479`). Verdict `low`, route `patch` — regroupé avec IA-6/R-H. Action : P9.
- BH-10 — `lire_fichier` enregistre `octets = texte.len()` APRÈS ajout du marqueur (`engine/outils.rs:131-134`) : la colonne ledger dépasse les octets réellement lus quand troncature ; le test compense `+64`, masquant l'écart. Vérifié vrai. Verdict `low`, route `patch`. Action : P10.
- BH-11 — tâches de lecture détachées sur le chemin d'annulation de script (JoinHandles droppés). Faux : tâches bornées — l'enfant est tué au drop (`kill_on_drop`), les tubes se ferment, les lecteurs terminent d'eux-mêmes ; pas de fuite sans borne. Le `expect("stdout piped")` : la configuration `Stdio` est fixée dans le module, ne peut pas dériver. Verdict `false`.
- BH-12 — typos : test `annulation_en_plin_script_acquit_borne` (« plin »), doc `turn-indepndant` (`core/outils.rs:147`), plan « la seule comportement ». Vérifié vrai (les trois localisés). Verdict `low`, route `patch` : P11 (rename) + P9 (doc) ; le typo du plan est corrigé silencieusement dans cette édition (finding de plan sans défaut de code — règle), déjà fait.
- BH-13 — rien ne teste que le moteur N'ÉMET PAS `ApprobationRequise` en S3. Faux : le contrat S3 EST le refus typé (`refus_garde_fou`/`approbation_requise`, gardé par la matrice bout-en-bout) ; l'émission appartient à S4 — un test de silence pinerait le mauvais contrat. Verdict `false` — regroupé avec VG-o1 et IA-1/R-C.
- BH-14 — hygiène : `\ No newline at end of file` flaggé sur 6 fichiers du diff (mappe faite). Verdict `low`, route `patch` pour les 4 fichiers où le build écrit l'EOF (`bmad-core/src/outils.rs`, `bmad-engine/src/outils.rs`, `bmad-engine/tests/integration.rs` — newline RETIRÉ par le build — et `bmad-ui/src/chat.rs`, test collé à l'EOF) ; newline du plan ajouté silencieusement par la revue (artefact build) ; `bmad-core/src/lib.rs` LAISSÉ selon l'arbitrage déjà pris : état EOF intégralement hérité de HEAD, le hunk du build n'ajoute aucun contenu en fin de fichier. Action : P12.

### Edge Case Hunter (`bcf81622`)

- EC-1 — `lire_borne` cesse de drainer le tube au plafond : un script produisant plus que ~128 KiB (capacité du tube + ce que le lecteur a consommé) se bloque en écriture sur un tube plein → `timeout_script` FAUX après 120 s alors que le script sortirait vite — REQ-10 attend troncature + marqueur explicite, pas un timeout. Vérifié vrai : le test existant (100 000 octets) passe parce que 100 000 < 128 KiB ; au-delà le blocage est inéluctable (chunks 8 192, `break` à `plafond` sans drain). Verdict `medium`, route `patch`. Action : P3 (drain-and-discard jusqu'à EOF + test discriminant 4 000 000 octets).
- EC-2 — le fallback `cible_pour_ledger` trace les arguments BRUTS (200 premiers chars) quand `chemin` est absent ou le JSON illisible : un `write_artifact` à chemin manquant (JSON valide `{contenu}`) ou malformé FAIT FUITE de fragments de contenu au ledger, en contradiction directe avec REQ-19 (« jamais son contenu ») — et avec le commentaire `lib.rs:1064-1065` sitôt au-dessus du point d'écriture. Vérifié vrai (`core/outils.rs:486,511-518`) ; atteignable par erreur modèle ordinaire (le couple est tracé « refus compris »). Verdict `high`, route `patch`. Action : P4.
- EC-3 — le reset `compteur_appels` dans `preparer_envoi` (`lib.rs:693`) court-circuite un tour en vol : un second `Envoyer` texte pendant un tour outil remet la compta de borne à zéro en plein tour → borne 16 esquivable et corrélation `{tour,appel}` rompue. Vérifié vrai : scénario supporté par le test S1 `second_envoyer_pendant_tour_pas_acquit_fantome` (`integration.rs:1491`) ; le reset s'exécute avant tout verrou de tour (`verrou_tour` acquis seulement en `tour()`, `lib.rs:801`). Verdict `medium`, route `patch`. Action : P2.
- EC-4 — claims : « Cargo.lock inchangé / zéro paquet neuf » (Tasks + Verification du plan) contredit par le diff lui-même (+11 lignes `signal-hook-registry`). Vérifié vrai — écart 1 documenté en Implementation Notes, mais le claim et la section Verification jamais réconciliés. Verdict `low`, route `patch` — regroupé avec BH-7. Action : P8 (commentaire de code) ; la ligne de Verification du plan est réalignée sur l'écart 1 silencieusement dans cette édition.
- EC-5 — claims : « budget fil complet » — `est_tokens` ne compte que le `content`, les `arguments` des tool_calls échappent à l'estimation. Vérifié vrai — même racine que BH-1 (même défaut : le gate ignore la charge des tool calls). Verdict groupé `high`, route `patch`. Action : P1.

### Verification Gap (`455f61ed`) — gaps pré-vérifiés par la lens (evidence filed), trusted as filed

- VG-g1 — cycle de vie `compteur_appels` (reset par tour, conservation à travers les tentatives) sans test : tous les tests S3 d'outils sont mono-tour/mono-tentative ; si le reset sautait ou se déplaçait mal, tours légitimes coupés `limite_outils` OU borne AD-10 esquivable par tentatives successives + couples `{tour,appel}` dupliqués — silencieusement. Verdict `medium`, route `patch` — regroupé avec BH-8(b). Action : P7.
- VG-g2 — sortie de script non nulle jamais classée en erreur côté tests (INV-2 « jamais de faux vert ») : l'armature `Some(0)|None → Ok` (`engine/outils.rs:530-545`) n'est exercée que sur du code 0 ou tué ; renverser les bras ferait passer un script en échec pour `statut: "ok"` au ledger et au modèle sans qu'aucun test ne rouge. Verdict `medium`, route `patch`. Action : P5.
- VG-g3 — le chemin `timeout` de `run_script` (enveloppe `tokio::time::timeout` + surcharge `OptionsMoteur::timeout_script`) n'est exercé par aucun test : retirer l'enveloppe laisserait un script bloquant suspendre le tour au-delà des 120 s prévus — le hang que la story interdit explicitement — sans qu'aucun test ne le voie. Verdict `medium`, route `patch` — même racine que VG-g2 (« terminaisons non-saines de `run_script` sans test »), regrouppé pour la route. Action : P5.
- VG-g4 — le négatif E08-REQ-02 n'exerce ni commande UI ni reprise : `commande_ui_hors_tour_geste_zero_outil` annonce « commande UI / reprise » mais n'émet qu'un tour texte ; la reprise d'un ledger PORTANT des lignes `tool_call`/`tool_result` n'est testée nulle part — élargir la whitelist de `charger_historique` ferait remonter des messages `role:"tool"` orphelins au fil re-POSTé (protocole OpenAI cassé côté serveur). Verdict `medium`, route `patch` — regroupé avec IA-2. Action : P6.
- VG-o1 — REQ-20 littéral « le moteur shall émettre … `ApprobationRequise` » vs diff (variante ajoutée, non émis). Faux comme défaut : la boundary Never figée (S4 possède le mécanisme d'approbation) + le plan approuvé tranchent en faveur de la lecture « variante ajoutée, émise par S4 » ; émettre sans responder S4 créerait un événement non-actionnable ; le contrat S3 est le refus typé tracé (gardé par la matrice), doc du variant « émis par S4 ». Verdict `false` — regroupé avec BH-13 et IA-1/R-C.
- VG-o2 — `extrait` = première ligne du texte rendu (donc du fichier lu) vs REQ-19 littéral « Contenu d'artefact absent du ledger ». Faux — même réfutation que BH-4 : l'invariant scope le contenu d'artefact écrit ; l'extrait de lecture est le vocabulaire borné d'AD-14. Verdict `false`.
- VG-o3 — écart résiduel AD-12 déjà consigné (écart 2) : ARGUMENTS de `run_script` non confinés chemin (un script LECTURE peut lire hors racine via un argument). Faux comme défaut : toutes les gardes ÉNUMÉRÉES par AD-12 (schéma typé, whitelist exacte du script, audit lecture/écriture, sous-commandes tickets.py) sont implémentées — vérifiées contre l'arch-epic AD-12 et l'Annexe A ; le confinement au niveau des arguments n'est énuméré nulle part dans les contrats figés ; la mutation est scellée (audit exclusif des scripts LECTURE), la lecture reste bornée + tracée. L'étendre serait une décision d'arch futures (le pilote S5 pourra la surface) — l'écart 2 du plan le documente pour la revue ; juge rendu : CONFORME aux contrats figés. Verdict `false`.

### Intent Alignment (`2a7eaaa1`) — audit strictement descriptif ; verdicts rendus sur ses divergences

- IA-1 / R-C — divergence 1 : `ApprobationRequise` attendue à la surface de l'émission (REQ-20 verbatim), implémentée en existence-de-variante documentée. Regroupé avec VG-o1/BH-13 → `false` (boundary Never figée + plan approuvé — réfutation VG-o1 ci-dessus).
- IA-2 — divergence 2 : négatif REQ-02 attendu à la surface commande-UI/reprise, exercé à la surface tour-texte. Regroupé avec VG-g4 → `medium`, `patch` (P6).
- IA-3 / R-F — divergence 3 : `TourFini.usage` cumulatif vs « compteur UI inchangé ». Faux : REQ-13 clause 1 mandate l'usage CUMULÉ au `turn_done` et à l'événement ; « completion seule » désigne la QUANTITÉ comptée (tokens de completion — décision E06 n°3), pas la valeur par appel interne ; la sémantique du compteur est inchangée, seule sa quantité par tour devient la somme du tour. Verdict `false`.
- IA-4 / R-G — divergence 4 : causes ledger `flux_limite_outils`/`flux_budget` vs codes nus attendus par REQ-11/12. Faux : idiom existant `CauseEchec::ErreurFlux` (préfixe `flux_` au ledger), les ÉVÉNEMENTS portant les codes exacts `limite_outils`/`budget` ; choice documenté. Verdict `false`.
- IA-5 — divergence 5 : `turn_done.appels` = appels modèle internes, ambigu « nombre d'appels » (outils ?). Faux comme défaut : la terminologie propre du plan résout l'ambigu — REQ-12 appelle « appel interne » le POST interne ÉMIS, donc REQ-13 « le nombre d'appels de tous ses appels internes » = ces POST ; la lecture « appels d'outils » contredirait REQ-12 et contredirait le fixture (2 POST, 1 outil). Aucun défaut de code. Verdict `false`.
- IA-6 / R-H — divergence 6 : `cible` tracée « avant exécution, lexicale » vs posture « chemin canonisé ». Pas de défaut de code (tracer AVANT exécution est le seul sens possible — la ligne `tool_call` précède l'exécution ; la canonisation disque vient plus tard et peut refuser `hors_racine`) ; le DOC overpromise → regroupé avec BH-9, `low`, `patch` (P9 : doc `Details::ToolCall` réécrit).
- IA-7 / IA-8 — divergences 7-8 (matrice de refus alignée aux deux surfaces ; REQ-21 couvert « test chat + test wire ») : observations POSITIVES d'alignement, pas des findings — pas de ligne de verdict requise.
- IA-9 (#18) — statut du store : frontmatter plan `in-review` vs Notes « laissé `in-progress` ». Rejeté selon la règle (finding de plan, aucun défaut ni écart de code nommé) ; l'incohérence est résolue par le commit final (statut store porté à la valeur de workflow — écart 4 des Notes l'annonçait).
- IA-10 — risques résiduels auto-déclarés : (a) argv `run_script` non confiné = VG-o3 ci-dessus → `false` comme défaut ; (b) lien audit↔whitelist non machine-checkable au-delà de `whitelist_production_saine` — descriptif, l'audit AD-12 complet est consigné en Implementation Notes (tableau par script) ; (c) règle visuelle AGENTS.md — déclarée en tête de ce log, pas omise.

### Regroupements → routes

- 0 `intent_gap`, 0 `bad_plan` → PAS de loopback (`review_loop_iteration` reste `0`).
- P1 = BH-1 + EC-5 (gate budget aveugle aux arguments) → patch `bmad-engine/src/lib.rs`.
- P2 = EC-3 (reset compteur sous verrou de tour) → patch `bmad-engine/src/lib.rs`.
- P3 = EC-1 (drain `lire_borne` + test discriminant) → patch `bmad-engine/src/outils.rs` + test.
- P4 = EC-2 (fallback cible masqué + test) → patch `bmad-core/src/outils.rs` + test.
- P5 = VG-g2 + VG-g3 (tests sortie/timeout script — même racine « terminaisons non-saines sans test ») → tests.
- P6 = VG-g4 + IA-2 (test reprise ledger-outil, surface REQ-02) → test.
- P7 = VG-g1 + BH-8(b) (test cycle de vie compteur) + BH-8(a) (assertion id déterministe, même harnais/même coin de corrélation) → tests.
- P8 = BH-7 + EC-4 (commentaire Cargo.toml réconcilié) → patch doc.
- P9 = BH-9 + IA-6 + BH-12 (docs `lire_borne`/`ToolCall.cible`/typo `indepndant`) → patch doc.
- P10 = BH-10 (octets avant marqueur) → patch `bmad-engine/src/outils.rs`.
- P11 = BH-12 (rename test `plin` → `plein`) → test.
- P12 = BH-14 (newlines finaux des 4 fichiers où le build écrit l'EOF ; plan corrigé par la revue ; `lib.rs` core laissé selon arbitrage BH-14).
- Rejetés sans patch : BH-3, BH-6 (`low`, fix non direct) ; faux : BH-2, BH-4, BH-5, BH-11, BH-13, VG-o1, VG-o2, VG-o3, IA-1/R-C, IA-3/R-F, IA-4/R-G, IA-5, IA-9.
- Les 14 patches partent dans UN seul message à l'implémenteur `8007bcc5` (réengagement step-03 — même session, pas de relance neuve) ; vérification complète (`cargo test --workspace` + `cargo build --workspace`) rejouée par la revue après son retour ; `{diff_file}` réécrit sur l'arbre patché.

## Design Notes

- **Forme de la boucle interne** : un `Envoyer` = un tour utilisateur = N POST bornés. À chaque pas : assemblage (system + historique tronqué par paires anciennes — idiom `assembler` existant — + échanges en vol TOUJOURS entiers) → gate budget → POST avec `tools[]` → flux SSE (idle par frame, annulation biased — châssis S1 inchangé) → si `tool_calls` : dispatch séquentiel (ordre de venue, déterminisme ledger — coût assumé AD-9), sinon texte final = fin du tour. Le texte visible s'accumule à travers les appels internes (règle d'or : une seule ligne `message{assistant}` en fin de tour avec tout le texte accumulé ; un partiel interrompu garde l'idiome `partiel:true` existant).
- **Destructeurs refusés en S3, seam S4 propre** : AD-13 classe `write_artifact` sur cible EXISTANTE et tout `update_state` destructeurs → approbation explicite. Le mécanisme d'approbation EST la story S4 ; en S3 il n'existe pas — le seul comportement conforme est le refus typé `approbation_requise` (tracé `tool_result`, rendu au modèle, jamais exécuté). S4 remplace CE point de refus par la suspension `ApprobationRequise` — aucune restructuration de la boucle. Le variant `EngineEvent::ApprobationRequise` est AJOUTÉ en S3 (REQ-20 verbatim + surface AD-14) mais non émis (doc du variant : « émis par S4 »).
- **Whitelist scripts statique + seam de test** : la whitelist = chemins relatifs exacts des scripts LECTURE audités (const en `bmad-core/src/outils.rs`) + `tickets.py` avec schéma de sous-commandes. Les tests d'intégration (racine temp) surchargent la whitelist via `OptionsMoteur` (idiom `idle_par_frame`) ; la production passe par `demarrer()` → `OptionsMoteur::default()` → liste statique auditable en revue. Audit AD-12 : tout script à effet d'écriture (même derrière un flag) est EXCLU — la mutation passe par `update_state` (S4) ou `write_artifact` ; verdicts consignés en Implementation Notes, relecture croisée en revue contre l'Annexe A.
- **Corrélation et protocole** : `appel` croît dans le tour à travers les tentatives ; `tentative` regroupe par essai ; `tool_call_id` serveur consigné si présent, sinon id déterministe `call_<tour>_<appel>` (le protocole OpenAI exige un `tool_call_id` par appel — un refus produit quand même son message `role:"tool"`, donc le fil re-POSTé reste valide). `cible` au ledger = chemin relatif confiné lexicalement (tracé AVANT exécution — la canonisation disque vient au point d'exécution et peut refuser `hors_racine`) ou argv joiné en texte (citability « every command leaves as text ») ; `octets` = taille des arguments validés / sortie retenue — le CONTENU d'artefact n'y entre jamais.
- **Usage cumulé honnête (AD-20/REQ-13)** : chaque POST interne renvoie son usage ; `turn_done.usage` = somme, `appels` = nombre d'appels modèle internes ; `ttft_ms` = premier token content du tour (premier appel interne inclus) ; `tok_s` = completion cumulée ÷ durée totale. `TourFini.usage` porte la somme — la sémantique du compteur UI (« completion seule », décision E06 n°3) est inchangée.
- **Risque résiduel consigné pour la revue** : AD-12 ne liste PAS de confinement chemin au niveau des ARGUMENTS de `run_script` (les gardes sont : schéma typé, whitelist exacte du script, audit lecture-écriture, sous-commandes tickets.py). Un script LECTURE peut lire hors racine via un argument de chemin — l'audit exclusif des scripts LECTURE ferme le côté mutation, la sortie reste bornée et tracée. Consigné ici pour que la revue le juge au regard de l'Annexe A.

## Verification

**Commands:**
- `cargo test --workspace` -- expected: baseline 216 tests (matrices E06/S1/S2) TOUS verts + nouveaux tests S3 ; zéro warning.
- `cargo build --workspace` -- expected: compilation propre ; `git diff --stat Cargo.lock` = +11 lignes (`signal-hook-registry`, paquet transitif de la feature tokio `process` — écart 1 consigné en Implementation Notes ; AUCUN paquet de premier niveau neuf).
- Discrimination (risk high — preuve négative, mutations restaurées après chacune) : retirer chaque garde (confinement racine, préfixe `_bmad-output`, whitelist scripts, sous-commandes tickets.py, gate budget, borne 16) → le test correspondant devient ROUGE ; proof consignée en Implementation Notes.
- Relecture ledger brute : les tests d'intégration assertent les couples `tool_call`/`tool_result` corrélés via `lire_ledger` (équivalent `cat` + jq) ; contenu d'artefact absent.

**Manual checks:**
- Aucun rendu neuf en S3 (côté moteur) — la revue visuelle AGENTS.md s'applique au build de l'app : comportement observable inchangé (chat muet V6), à déclarer explicitement au log de revue si non applicable.
