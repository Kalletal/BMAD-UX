---
title: 'Une évaluation rejouable qui prouve le modèle'
type: feature
ticket: 1
created: '2026-12-22'
status: built
baseline_revision: 92fbe7888ba5a362ab58b408d6f580c808beb1f4
route: full
route_source: auto
risk: medium
review: 'thorough'
review_source: pinned
lenses_ran: ['blind-hunter', 'edge-case-hunter', 'verification-gap', 'intent-alignment']
review_loop_iteration: 0
context:
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/arch-epic-chat-moteur-texte/arch-epic-chat-moteur-texte.md
  - _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E07-REQ-01, E07-REQ-02, E07-REQ-03, E07-REQ-05 · INV-1, INV-3 (okrs : aucun)

**Problem:** Le gate capacité n'existe pas : la surface client réutilisable `tour_unique` promise au gate par le arch-epic n'a jamais été exposée par E06 (le transport SSE vit dans `tour()`, couplé session/ledger/événements) ; aucun corpus, aucun critère déterministe, aucun verdict sur disque. Gilles ne peut pas savoir si son modèle local tient un skill BMAD (tool-calling conforme + ≥ 32k de contexte utile) — risque produit du doc : « configuration silencieusement inapte ».

**Approach:** Harnais déterministe dans `bmad-engine` (AD-1/AD-7) : client appel-unique réutilisable (sémantique SSE AD-3, support `tools`/`tool_calls` via types wire ADDITIFS de `bmad-core`), corpus versionné `bmad-engine/tests/fixtures/gate-capacite/` (3 probes outil contre UN schéma fictif + doc ~40k tokens à needles enfouis + prompt de résumé), détection du chemin que le modèle prend (natif vs repli JSON deux passes), critères déterministes sans juge LLM (3/3 probes + needles), verdict écrasé `_bmad-output/gate-capacite/<modele-slug>.json`. Entrée explicite = binaire dédié dont la SOURCE PAR DÉFAUT est la config app (`$XDG_CONFIG_HOME/bma-studio/config.toml`, repli `~/.config/`) — le modèle configuré est évalué tel quel — avec arguments CLI en surcharge optionnelle ; le bouton de S2 réutilisera le même harnais.

## Boundaries & Constraints

**Always:** INV-1 (zéro appel modèle hors lancement explicite du harnais — ni boot, ni périodique, ni retry interne ; un geste = une série d'appels) · INV-3 (verdict JSON clair sur disque, écrasé à chaque évaluation terminée, zéro store interne ; le ledger de chat n'est jamais écrit par le gate) · sémantique AD-3 des appels du gate (timeout connexion, idle 30 s PAR frame, jamais de timeout total, échecs typés `CauseEchec`) · `bmad-core` pur (serde/serde_json données seules, zéro I/O en écriture, testé sur fixtures) · aucune régression E06 (157 tests verts au baseline `92fbe78`, zéro warning) · verdict 100 % déterministe : match de chaînes + conformité de schéma, aucun juge LLM · le lecteur de config du gate est PUR (chaîne → struct, fixture testée au format plat E05) ; le binaire lit la config app en LECTURE seule — jamais d'écriture, jamais `_bmad/`.

**Never:** carte Réglages + bouton « Évaluer le modèle » (E07 S2 — la carte lit le verdict produit ici) · exécuter des `tool_calls` de probe (P3 texte seul ; le harnais inspecte la conformité, jamais n'exécute — la whitelist d'outils est P4) · modifier la surface chat ou le transport d'E06 (`tour()`, `EngineCommand`/`EngineEvent`, ledger, `bmad-ui` : zéro diff) · multimodal/probes vision (AD-8) · surface de latence ou promesse de débit (P6) · historique de verdicts (le dernier fait foi) · évaluation automatique au boot (INV-1) · crate ou paquet neuf (arbre verrouillé tel quel) · écrire la config app depuis le gate · refacto du parser `reglages.rs` (contrat figé E05 — la duplication assumée des ~25 lignes du lecteur plat est consignée, la dérive échoue bruyamment).

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| E07-REQ-01 | Corpus rejouable | `evaluer()` lancé sur le corpus fixtures | 3 probes outil + doc + prompt résumé + needles lus depuis `bmad-engine/tests/fixtures/gate-capacite/` ; régression : doc ≥ 32k tokens estimés, needles enfouis dans la moitié profonde | Corpus absent/corrompu : erreur typée honnête, aucun verdict écrit |
| E07-REQ-02 | Chemin natif | Probe avec `tools` renvoie des deltas `tool_calls` | `chemin: "natif"` ; tool_calls accumulés (nom + args) évalués contre le schéma | Aucun `tool_calls` → repli JSON deux passes pour toute l'évaluation |
| E07-REQ-02 | Repli JSON deux passes | Stub sans `tool_calls` natif | Passe 1 : requête contrainte (schéma inliné + « strictement JSON ») ; passe 2 : parse déterministe + conformité ; `chemin: "json-2-passes"` tracé au verdict | JSON illisible = probe échouée — aucun retry interne (INV-1) |
| E07-REQ-03 | Critère outil | Réponses modèle/stub sur les 3 probes | Test « outil » passé ⇔ 3/3 : JSON args valide + nom de fonction correct + args conformes au schéma (requis présents, types) | Nom faux / args invalides / requis manquants = probe échouée, comptée |
| E07-REQ-03 | Critère long-contexte | Doc ~40k tokens + prompt de résumé | Test « long-contexte » passé ⇔ needles présents verbatim dans le résumé (match exact) ET doc ≥ 32k tokens estimés | Needles absents = échec ; usage serveur tracé en stderr s'il est émis, jamais inventé |
| E07-REQ-05 | Verdict persisté | Évaluation terminée | `<racine>/_bmad-output/gate-capacite/<modele-slug>.json` = `{modele, date, chemin, tests:[{id,type,pass}], verdict}` — schéma exact de l'arch-epic | Écrit seulement à complétion |
| E07-REQ-05 | Échec transport en cours d'évaluation | Serveur éteint / timeout / HTTP ≠ 200 | AUCUN verdict écrit (« jamais testé » reste jamais testé) ; cause typée en stderr, exit ≠ 0 | Fichier précédent intact — « l'évaluation se termine » n'a pas eu lieu |
| INV-1 | Aucun geste explicite | App lancée ; harnais non invoqué | Zéro POST au serveur (compteur stub = 0) — structurel : aucun chemin automatique n'existe | — |
| INV-1 | Source serveur/modèle | Binaire lancé sans `--url`/`--modele` | Config app lue en défaut : le modèle configuré y est évalué tel quel ; surcharges CLI optionnelles | Fichier absent/corrompu : défauts figés (URL `localhost:1234/v1`, timeout 30) ; `--modele` sans valeur résolue → erreur honnête exit ≠ 0, jamais d'évaluation aveugle |
| INV-3 | Re-run | Deuxième évaluation, résultat différent | Fichier écrasé, dernier fait foi ; aucun historique interne | — |

</frozen-after-approval>

## Code Map

- `bmad-core/src/wire.rs` -- types wire gate ADDITIFS (AD-1 : les types wire vivent ici, purs, fixtures) : `ToolSpecWire` (schéma fonction), `ToolCallDeltaWire` (deltas `delta.tool_calls`), requête gate avec `tools`, fusion pure des deltas par index. `RequeteTour`/`ChunkFlux::contenu`/`MessageWire` INTACTS (chat) ; `DeltaFlux` gagne `#[serde(default)] tool_calls` — additif à la désérialisation, chat non affecté.
- `bmad-core/src/lib.rs` -- exporter les nouveaux types (~L44 `pub use wire::{…}`).
- `bmad-engine/src/gate.rs` (NOUVEAU) -- le client appel-unique réutilisable (surface « tour_unique » de l'arch-epic, sans session ni chat) + le harnais déterministe : chargement corpus, détection de chemin, critères, écriture verdict. API publique : `evaluer(…).await -> Result<Verdict, CauseEchec>` + sous-fonctions pures testées + `lire_config_plate(brut) -> ConfigGate` (lecteur PUR ~25 lignes : `url`, `cle_api`, `timeout_s`, `modele` ; défaut par champ à la valeur invalide, esprit EDGE_CORRUPT_FILE).
- `bmad-engine/src/lib.rs` -- UNE ligne : `pub mod gate;`. `tour()`, `Moteur`, `CauseEchec` (réutilisé tel quel), `est_tokens` (public, réutilisé), ledger : INTACTS.
- `bmad-engine/src/bin/gate-capacite.rs` (NOUVEAU) -- entrée explicite (le geste INV-1) : résolution XDG/HOME (idiome `reglages::chemin_config`, L172-182) → `lire_config_plate` en DÉFAUT, surcharges `--url`/`--modele`/`--cle`/`--timeout-s`, `--racine`/`--corpus` ; un seul `evaluer()`, progression + verdict sur stderr, exit ≠ 0 sans verdict écrit en cas d'échec.
- `bmad-engine/tests/fixtures/gate-capacite/` (NOUVEAU) -- corpus versionné : `schema-outil.json`, `probes-outil.json` (3 prompts), `long-contexte.json` (prompt + needles), `doc-long-contexte.txt` (~40k tokens générés, needles profonds).
- `bmad-engine/tests/gate.rs` (NOUVEAU) -- matrice stub : idiomes `integration.rs` (`stub` L78, `frames_sse`, chunked HTTP) réutilisés ; + régression corpus. `integration.rs` en LECTURE seule (matrice chat immuable).
- `bmad-ui/src/reglages.rs` -- RÉFÉRENCE UNIQUEMENT (zéro diff) : format plat sérialisé (clés `url`, `cle_api`, `timeout_s`, `searxng`, `modele`, `budget_calibre?` — L115-134), défauts figés (`URL_DEFAUT` L26 = `http://localhost:1234/v1`, `TIMEOUT_DEFAUT_S` L27 = 30), chemin XDG (L172-182). Le Moteur in-process ne lit jamais la config app (règle `Configurer`) — c'est le binaire autonome, geste explicite, qui la lit en lecture seule via son propre lecteur pur.
- arch-epic-chat-moteur-texte.md -- contrat : « Surface client réutilisée par le gate » (L99-101), table « Gate capacité — contrat », AD-7, schéma verdict (section Data schema).

## Tasks & Acceptance

**Execution:**
- [x] `bmad-core/src/wire.rs` + `lib.rs` -- types gate additifs (schéma d'outil, deltas `tool_calls`, requête avec `tools`, fusion pure par index) -- AD-1 pur/fixtures, chat au byte près inchangé.
- [x] `bmad-engine/tests/fixtures/gate-capacite/*` -- corpus versionné : UN schéma fictif non exécutable + 3 probes qui forcent l'appel + doc ~40k tokens (est_tokens ≥ 32k) avec needles alphanumériques uniques enfouis dans la moitié profonde + prompt exigeant la citation verbatim -- E07-REQ-01, AD-7.
- [x] `bmad-engine/src/gate.rs` -- client appel-unique SSE (AD-3 : idle par frame, `[DONE]`, `CauseEchec`, accumulation `tool_calls`) + harnais : détection chemin sur la probe 1, critères déterministes, verdict au schéma exact écrasé (`date` = horodatage ISO 8601 local, idiome ledger ; `verdict` figé `"conforme"|"non conforme"` ; `tests[]` = 2 entrées stables `outil` + `long-contexte`) + lecteur config plat pur `lire_config_plate` -- E07-REQ-02/03/05.
- [x] `bmad-engine/src/bin/gate-capacite.rs` -- binaire explicite (config app en défaut via `lire_config_plate`, surcharges CLI, un `evaluer()`, stderr honnête, exit codes) -- INV-1 + démo build réel de la verification du ticket.
- [x] `bmad-engine/tests/gate.rs` -- stubs : natif, repli deux passes, critères dorés (nom faux/args invalides/needles absents), écrasement re-run, INV-1 (compteur = 0 sans geste), échec transport sans verdict ; lecteur config sur fixture au format EXACT du fichier E05 (réel + absent + corrompu) ; régression corpus (taille ≥ 32k, profondeur des needles) -- toute la matrice.
- [x] vérification build (open question du ticket) -- curl du serveur réel de Gilles : supported constrained decoding (grammaire) pour le repli JSON ? Consigner le résultat en Implementation Notes ; AUCUNE dépendance de code (le design survit chemin natif seul).

**Acceptance Criteria:**
- E07-REQ-01: WHEN le corpus est chargé, THEN les 3 probes + doc + needles viennent de `bmad-engine/tests/fixtures/gate-capacite/` et une régression prouve doc ≥ 32k tokens estimés avec needles profonds.
- E07-REQ-02: WHEN un probe avec `tools` renvoie `tool_calls`, THEN le verdict porte `chemin: "natif"` ; WHEN le stub n'en renvoie aucun, THEN le repli JSON deux passes est exercé et tracé `"json-2-passes"`.
- E07-REQ-03: WHEN les réponses arrivent, THEN le verdict exige 3/3 probes conformes (JSON valide + nom + schéma) ET needles verbatim au résumé — sans aucun juge LLM dans le code.
- E07-REQ-05: WHEN l'évaluation se termine, THEN `_bmad-output/gate-capacite/<modele-slug>.json` porte le schéma exact `{modele, date, chemin, tests[], verdict}` et le re-run l'écrase proprement.
- INV-1: WHEN aucune invocation explicite n'a lieu (app lancée, binaire non lancé), THEN zéro appel modèle n'est émis (compteur stub prouvant).
- Global: WHEN `cargo test --workspace` et `cargo build --workspace` sont lancés, THEN verts (157 existants + nouveaux) / zéro warning, sans régression E06.

## Implementation Notes

**2026-12-22 — implémentation (full route, plan seul source de vérité) :**

- `bmad-core/src/wire.rs` — types gate ADDITIFS : `ToolSpecWire`/`FonctionWire` (schéma fonction),
  `ToolCallDeltaWire`/`FonctionDeltaWire` (deltas `delta.tool_calls`), `ToolCallAccumule` +
  `fusionner_tool_calls` (fusion PURE par index — nom ET arguments concaténés dans l'ordre de
  venue, couvre le nom entier OpenAI comme les serveurs qui le fragmentent), `RequeteGate` (+`tools`
  optionnel `skip_serializing_if`). `DeltaFlux` gagne `#[serde(default)] tool_calls` — additif à la
  désérialisation, chat E06 inchangé (test dédié avec la fixture curl réelle 2026-12-21). 4 nouveaux
  tests wire ; `RequeteTour`/`ChunkFlux::contenu`/`MessageWire` intacts.
- `bmad-engine/src/gate.rs` (nouveau) — `tour_unique` (client appel-unique, sémantique AD-3 dupliquée
  ~60 lignes plutôt que de toucher `tour()` — consolidation reportée à P4, consignée) ; corpus
  versionné (`charger_corpus`, erreurs typées `ErreurGate`) ; détection chemin sur probe 1 ; repli
  JSON deux passes (passe 1 = schéma inliné + « strictement JSON », passe 2 = parse déterministe
  `extraire_appel_json` : JSON entier / bloc englobant / arguments double-encodés) ; critères purs
  (`conformite_arguments` requis+types, `reponse_probe_conforme`, `needles_presents` contains exact)
  ; verdict au schéma exact (`date` ISO 8601 locale idiome libc `localtime_r`, duplication mineure
  assumée plutôt que d'exposer un privé d'E06) ; `ecrire_verdict` écrasant ; lecteur PUR
  `lire_config_plate` + `config_app_lue` (lecture seule XDG/HOME, défauts figés E05).
- `bmad-engine/src/bin/gate-capacite.rs` (nouveau) — le geste INV-1 : config app en défaut, surcharges
  `--url/--modele/--cle/--timeout-s`, `--racine/--corpus`, un seul `evaluer()`, progression + usage
  serveur en stderr, verdict en stdout, exit 0/1/2 ; `--modele` non résolu → exit 2, jamais
  d'évaluation aveugle.
- Corpus `bmad-engine/tests/fixtures/gate-capacite/` — UN schéma fictif `inventorier_raccord`
  (requis source+cible, types string/integer/boolean), 3 probes forceuses, doc 109 043 caractères
  ≈ 36 348 tokens estimés (`est_tokens`, ≥ 32k pincé), 5 needles alphanumériques uniques enfouis à
  61/71/81/89/98 % du doc (moitié profonde), prompt exigeant la citation verbatim.
- `bmad-engine/tests/gate.rs` (nouveau) — 14 tests : natif, repli deux passes tracé (5 appels,
  zéro retry), critères dorés (nom faux / JSON invalide / requis manquant), needles absents,
  écrasement re-run + slug, INV-1 compteur = 0 sans geste, échec transport sans verdict (fichier
  précédent intact octet pour octet), timeout par frame, HTTP 503, lecteur config E05 (réel/absent/
  corrompu), régression corpus (taille + profondeur + unicité), corpus absent/corrompu, extraction
  passe 2, idle contractuel 30 s.
- **Open question « constrained decoding » (curl serveur réel, 2026-12-22) :** le serveur
  (Radiance 2.11.0 derrière l'API OpenAI-compatible de Gilles, `http://100.122.213.77:1234/v1`)
  déclare `capabilities.grammar: true` et ACCEPTA un POST `/v1/chat/completions` avec
  `response_format: {type:"json_object", json_schema:{…"strict":true…}}` → HTTP 200, schéma honoré
  (la réponse fut tronquée par `max_tokens:20` mangé par le reasoning, sans erreur de schéma).
  Conclusion : le constrained decoding par grammaire EXISTE côté serveur — il pourra renforcer la
  passe 1 du repli (ou la boucle outils P4) SANS changer le contrat. Aucune dépendance de code ici
  (le design survit chemin natif seul, comme prévu).
- **Run réel (vérification du ticket, LM Studio de Gilles, modèle configuré tel quel) :**
  `cargo run -p bmad-engine --bin gate-capacite` sans argument → verdict
  `_bmad-output/gate-capacite/qwen4-35b-a3b.json` = `{modele, date, chemin:"natif", tests:[outil
  true, long-contexte true], verdict:"conforme"}` en 9,4 s ; usage serveur tracé en stderr
  (long-contexte : `prompt_tokens=26321` — preuve vive, jamais inventé au verdict). Re-run avec
  surcharges explicites `--modele qwen4-35b-a3b --url …` → MÊME fichier ÉCRASÉ (seule la date
  diffère, un seul fichier au dossier — INV-3 « dernier fait foi »).
- **Revue visuelle AGENTS.md : non applicable à ce slice, dit explicitement** — zéro diff `bmad-ui`,
  aucun changement de rendu (l'app est identique à l'écran) ; la preuve de ce slice = verdict JSON
  inspectable + 14 stubs + runs réels consignés ci-dessus. INV-1 structurel : aucun câblage UI en S1,
  le harnais n'est invoquable que par le binaire (test stub compteur = 0).
- Vérifications : `cargo test --workspace` = 175 verts (157 existants + 4 wire + 14 gate), zéro
  régression E06 ; `cargo build --workspace` = zéro warning.
- **Revue thorough (2026-12-22) — 3 patches appliqués** : G1 deux tests stub couvrant les branches
  d'échec dupliquées de `tour_unique` (frame d'erreur en milieu de flux → `ErreurFlux` au code
  citable ; EOF sans `[DONE]` → `CoupeInattendue` + aucun artefact de verdict) ; G2 boucle args du
  binaire extraite dans `lire_surcharges` — surcharge manquante ou invalide → exit 2 honnête
  (plus aucun échange silencieux surcharge↔défaut app) ; G3 contrats de la passe 1 du repli
  réellement assertés dans le test (drapeaux `Arc` plutôt qu'asserts dans le thread stub).
  Re-run complet après patches : `cargo test --workspace` = **177 verts** (157 + 4 wire + 16 gate),
  zéro warning. 30 findings jugés `false` ou rejetés `low` avec réfutation au Review Triage Log ;
  aucun différé.

## Plan Change Log

## Review Triage Log

Revue thorough — 4 lentilles en sessions Bionic indépendantes (blind-hunter `811b8812`, edge-case-hunter `106b74cc`, verification-gap `bbc7af8d`, intent-alignment `f5770d70`) sur `/tmp/bmad-e07-s1-change.diff` depuis la baseline `92fbe78`. Itération 0. Légende BH = blind-hunter, EC = edge-case-hunter, VG = verification-gap (les gaps VG arrivent pré-vérifiés), IA = intent-alignment (audit descriptif).

| # | Finding (lentille) | Verdict | Evidence / réfutation | Route |
|---|--------------------|---------|------------------------|-------|
| 1 | `fusionner_tool_calls` épingle un `id` vide alors que le doc dit « premier fragment non vide » (BH1) | `false` | Le champ `ToolCallAccumule.id` n'est lu par aucun code de ce change (grep gate.rs + binaire : zéro consommateur ; les critères consomment nom + arguments) — un id épinglé ne peut affecter aucun verdict observable ; la politique d'id vide se décidera en P4 quand la boucle outils le consommera. | rejeté (false) |
| 2 | `--timeout-s` invalide avalé en silence → défaut config (BH2) | `low` | Réel : `.and_then(parse().ok())` → None → défaut 30 sans bruit, alors que drapeau inconnu et `--timeout-s 0` sortent en 2. Dommage nommé : une surcharge explicite échangée contre le défaut → verdict attribué au mauvais serveur/modèle. | G2 patch |
| 3 | Valeurs manquantes/invalides de `--url`/`--modele`/`--cle` silencieusement ignorées (EC2) | `low` | Même racine que #2 (boucle args : `next()` nu + parse tolérant). | G2 patch |
| 4 | Drapeau à valeur manquante/invalide ignoré, incohérent avec l'inconnu en exit 2 (VG-other-1) | `low` | Même racine que #2/#3. | G2 patch |
| 5 | Asymétrie de validation d'entrée : `--modele` honnête, `--timeout-s` silencieux (IA-D7) | `low` | Observation descriptive du même fait que #2–#4. | G2 patch |
| 6 | Écriture du verdict non atomique (`fs::write` direct) (BH3) | `low` | Réel mais : fenêtre = écriture de ~300 o ; ENOSPC/coupure pendant l'écriture — rencontre improbable au quotidien ; le harnais est rejouable par design (un re-run restaure l'enregistrement) ; temp+rename ajoute un chemin d'échec (nettoyage tmp) pour un gain négligeable. | rejeté (low : improbable + correctif > direct) |
| 7 | Écriture non atomique, « dernier fait foi » violé à mi-écriture (EC4) | `low` | Même fait que #6. | rejeté (même motif) |
| 8 | Résolution corpus cassée hors checkout (CARGO_MANIFEST_DIR compile-time ; corpus non embarqué) (BH4) | `false` | Les deux runs réels consignés (racine workspace, sans argument + surcharges) prouvent le chemin réel ; un binaire relocalisé échoue BRUYAMENT (exit 2, erreur typée) — aucune voie de distribution n'existe ni n'est promise ; la collision cwd exige un répertoire étranger portant exactement `bmad-engine/tests/fixtures/gate-capacite` avec un autre corpus — coïncidence absurde ; dans ce workspace ce chemin EST le corpus versionné. | rejeté (false) |
| 9 | Corps cwd étranger accepté sans validation → corpus obsolète évalué (EC6) | `false` | Même fait que #8 : le chemin cwd n'existe que dans le dépôt lui-même ; toute autre situation échoue ou prend le corpus versionné. | rejeté (false) |
| 10 | `charger_corpus` n'impose pas 3 probes ; entrées non-chaînes silencieusement retirées (BH5) | `low` | Réel mécaniquement mais : le corpus versionné est épinglé par la régression (3 probes, types) ; un corpus ≤ 2 probes n'arrive que par `--corpus` fait main — l'utilisateur a demandé ce corpus ; le libellé stderr « 3/3 » codé en dur aggrave le mal mais le booléen du verdict reste honnête pour le corpus donné. | rejeté (low : improbable + correctif = garde) |
| 11 | `assert!` dans le thread stub du test repli — ne peuvent pas faire échouer le test (BH6) | `low` | Réel : le routage du stub épingle indirectement « STRICTEMENT en JSON », mais « schéma inliné » et « pas de tools en passe 1 » ne sont vérifiés que par des asserts non contraignants — une régression les retirant passerait tous les tests. Correctif direct dans un test possédé par ce diff. | G3 patch |
| 12 | `modele_non_choisi` habillé en échec transport (`ErreurFlux`) (BH7) | `false` | Inatteignable depuis le binaire : `config.modele.is_empty()` → exit 2 AVANT `evaluer` (bin/gate-capacite.rs) ; aucun autre appelant n'existe (S2 lira l'`EtatReglages` en mémoire, modèle toujours résolu) — chemin défensif seul. | rejeté (false) |
| 13 | Variante transport pour une condition de config non-transport, future carte S2 (VG-other-2) | `false` | Même fait que #12 (« unreachable from the binary… defensive-only », preuve du propre rapport VG). | rejeté (false) |
| 14 | Collisions de slug (ponctuation variante) + slug vide → `.json` (BH8) | `low` | Réel mécaniquement sur entrées pathologiques (`--modele "---"`) ; aucune perte de verdict (le JSON porte le vrai `modele`) ; collision exige deux ids de modèles distincts sluggés identiques — les ids LM Studio sont stables ; décision S2/P4 si jamais réel. | rejeté (low : improbable + correctif = garde) |
| 15 | `date_locale_iso` → « - » si `localtime_r` échoue (BH9) | `low` | Réel mais : échec = env TZ cassé — rencontre quasi impossible ; le sentinelle est honnête ; un re-run restaure ; le repli gmtime UTC ajoute une branche pour un cas atteignable seulement par environnement mutilé. | rejeté (low : improbable + garde) |
| 16 | `date = "-"` viole l'ISO 8601 attendu par S2 (EC7) | `low` | Même fait que #15. | rejeté (même motif) |
| 17 | L'AIDE understate les codes de sortie (exit 1 ≠ seulement transport) (BH10) | `false` | La parenthèse « aucun verdict écrit » reste VRAIE sur toute voie exit 1 atteignable : échec transport → rien écrit ; échec d'écriture → l'écriture a échoué (c'est pourquoi exit 1) ; échec de sérialisation stdout → inatteignable (le même sérialiseur a réussi dans `ecrire_verdict`) ; stderr cite la cause exacte ; aucun consommateur CI n'existe pour cet outil local. | rejeté (false) |
| 18 | Aucun test du binaire lui-même (CLI, exit codes) (BH11) | `low` | Le mode de vérification conçu du geste est le run manuel — la section Verification du plan l'énonce ainsi, et les deux runs réels (défaut + surcharges) ont exercé le binaire de bout en bout ; toute régression de glue apparaîtrait au geste suivant ; un harnais spawn-binaire dépasse largement le correctif direct. | rejeté (low : improbable + correctif > direct) |
| 19 | Chaîne config→binaire (`config_app_lue`, précédence CLI, exit 1/2) sans test — surface matrice vs surface test (IA-D2) | `low` | Même fait que #18 ; l'intent sanctionne explicitement le test du lecteur pur (« lecteur PUR … testé au format plat E05 ») — la divergence est entre lignes de matrice et harnais de test, pas entre intent et AC. | rejeté (même motif) |
| 20 | Pas de borne `max_tokens` sur la requête long-contexte (BH12) | `false` | Aucune surface de contrat violée : verdict exact et déterministe quelle que soit la longueur du résumé ; nombre d'appels figé (4/5) ; l'intent ne fixe ni borne de sortie ni promesse de débit — la surface latence/débit est explicitement P6 (boundaries) ; les limites serveur s'appliquent. | rejeté (false) |
| 21 | Duplication du lecteur config sans garde de dérive (BH13) | `false` | Vérifié contre le code : une dérive de format laissant `modele` non résolu → exit 2 honnête AVANT toute évaluation ; une valeur citée → URL invalide → échec bruyant en requête ; les défauts figés sont le comportement documenté ; `modele` ne prend jamais un défaut non vide — aucune voie verdict-faux silencieux. | rejeté (false) |
| 22 | Newlines de fin manquantes sur les fichiers neufs (BH14) | `false` | Convention du dépôt vérifiée : `bmad-core/src/lib.rs`, `wire.rs`, `sse.rs`, `bmad-engine/src/lib.rs` n'ont PAS de newline final non plus — les fichiers neufs suivent la convention établie ; cargo : zéro warning (vérifié). | rejeté (false) |
| 23 | Clonage des deltas tool_calls + corps d'erreur non borné (BH15) | `false` | Aucun dommage observable : 1–3 deltas clonés par appel, corps d'erreur lus une fois ; même idiome que `tour()` d'E06 ; zéro impact warning/correctness. | rejeté (false) |
| 24 | `client.post(&url)` panique sur URL invalide au lieu d'une cause typée (EC1) | `false` | Identique à l'idiome E06 posé : `tour()` fait `format!(...) + client.post(&url)` sans garde (bmad-engine/src/lib.rs:692-693) — le plan impose le miroir des sémantiques AD-3, diverger ici briserait le miroir ; inatteignable hors `--url`/config explicites malformés ; échec bruyant citant l'URL ; toute validation d'URL appartiendra à la consolidation P4 des deux boucles. | rejeté (false) |
| 25 | `conformite_arguments` : `required` non vérifié si le schéma n'a pas `properties` (EC3) | `low` | Réel mécaniquement mais : la forme « required sans properties » n'arrive qu'avec un schéma fait main — le corpus versionné (properties + required) est épinglé par la régression (requis manquant → échec testé) ; avec le corpus conçu, le check complet tourne ; ajouter le garde = défendre une forme que le contrat ne produit pas. | rejeté (low : improbable + garde) |
| 26 | `prompt_resume` accepté sans placeholder `{doc}` → doc jamais injecté (EC5) | `low` | Le corpus versionné est épinglé (`corpus_regression` vérifie `contains("{doc}")`) ; hors là, échec mode honnête (long-contexte échoue, jamais verdict faux) ; correctif = garde au chargement. | rejeté (low : improbable + garde) |
| 27 | Branche frame d'erreur de `tour_unique` sans test — `ErreurFlux` citable peut se dégrader en CoupeInattendue/Timeout (VG1) | `medium` | Pré-vérifié (evidence rules lens) : aucun des 14 tests n'envoie `data: {"error":…}` (grep vérifié) ; la démo montre la perte du code serveur (ex. `context_length_exceeded` — exactement ce que le gate mesure) au profit d'une cause générique ; la matrice promet « cause typée en stderr ». | G1 patch |
| 28 | Garde de complétion `if !done` sans test — un flux tronqué peut écrire un verdict d'évaluation inachevée (VG2) | `medium` | Pré-vérifié : `frames()` ajoute toujours `[DONE]` ; aucun test EOF-sans-DONE ; la démo montre qu'une régression de la garde écrirait un verdict dérivé d'une demi-réponse — le mode d'échec même de l'epic, dans le fichier de verdict (INV-3/E07-REQ-05). | G1 patch |
| 29 | INV-1 prouvé au niveau bibliothèque, pas « app lancée » (IA-D1) | `false` | La ligne de matrice qualifie elle-même l'attente « structurel : aucun chemin automatique n'existe » — le diff la satisfait : zéro câblage (bmad-ui/tour intacts, vérifié liste de fichiers), gate exposé mais non appelable, test compteur = 0 sur opérations pures. Pas de déviation. | rejeté (false) |
| 30 | Verdict agrégé (2 entrées) vs « 3/3 … comptée » par probe (IA-D3) | `false` | Le contrat S2 figé au plan approuvé énonce « tests[] porte exactement 2 entrées stables » ; « comptée » est satisfaite par le critère 3/3 lui-même ; le détail par probe vit en stderr par design (documenté) — pas de déviation de l'intent tel qu'approuvé. | rejeté (false) |
| 31 | Repli : l'appel de détection probe 1 est jeté (5 appels) (IA-D4) | `false` | Choix documenté au Design Notes (« probe 1 de détection … re-posée en passe 1 contrainte ») et pincé au test (5 requêtes) ; « un geste = une série d'appels » satisfait (une série, zéro retry). | rejeté (false) |
| 32 | Conformité multi-tool-calls permissive (`.any()`) (IA-D5) | `false` | L'intent est silencieux (l'auditeur le confirme) ; la lecture retenue est épinglée au doc de `reponse_probe_conforme` (« AU MOINS UN tool call porte le bon nom ET des arguments conformes ») ; les tool_calls ne sont JAMAIS exécutés (P3) — un appel conforme présent = l'appel demandé a eu lieu. | rejeté (false) |
| 33 | Sémantiques AD-3 dupliquées, dérive non contrainte (IA-D6) | `false` | Dévoi documenté et assumé : Design Notes + Implementation Notes consignent « consolidation reportée à P4 » ; la frontière Never (`tour()` zéro diff) force la duplication ; la constante idle est pincée (`idle_contractuel_gate`). Pas une omission. | rejeté (false) |

**Entries survivantes (regroupement par racine commune) :**

- **G1 — branches d'échec dupliquées de `tour_unique` sans test gate** (membres #27 `medium` + #28 `medium` — même défaut : couverture de test manquante sur les branches d'échec de la boucle AD-3 dupliquée) → verdict groupé `medium` → **patch** : deux tests stub (frame d'erreur → `ErreurFlux` citable ; EOF sans `[DONE]` → `CoupeInattendue` + aucun fichier de verdict), idiome `stub`/`frames` existant.
- **G2 — la boucle args du binaire avale les surcharges malformées/manquantes** (membres #2–#5, tous `low` — même défaut : `.and_then(parse().ok())`/`next()` nu contre drapeau inconnu en exit 2) → verdict groupé `low` → **patch** : rejeter valeur manquante ou non parsable en exit 2 honnête (stderr), comme les drapeaux inconnus et `--timeout-s 0`.
- **G3 — asserts non contraignants dans le thread stub du test repli** (membre #11 `low`) → **patch** : capturer les faits du stub (drapeaux `Arc`) et les assertér après `evaluer`, pour que « schéma inliné » et « pas de tools en passe 1 » fassent réellement échouer le test.

Aucun `intent_gap` ni `bad_plan` → pas de loopback. Aucun `defer` (les rejets `low` sont des coins théoriques de l'outil, pas des problèmes préexistants).

## Design Notes

- **`tour_unique` naît ici, sans refacto d'E06 :** la frontière « must not change — le harnais ne modifie pas le transport d'E06 » est dure. La boucle SSE du gate duplique ~60 lignes de sémantique AD-3 plutôt que de toucher `tour()` ; la consolidation naturelle viendra avec la boucle tool-calling P4 (consigné, pas fait ici).
- **Détection de chemin = probe 1 avec `tools` ; un seul chemin pour toute l'évaluation.** Pas de bascule par probe : une probe non conforme dans le chemin détecté compte simplement échouée (3/3 honnête). Mixte natif/texte = non conforme, pas de mensonge permissif.
- **Repli deux passes, définition exacte :** passe 1 = requête contrainte (schéma inliné dans le prompt + consigne « réponds strictement en JSON : {"function", "arguments"} »), passe 2 = parse déterministe + conformité. Le constrained decoding par grammaire de LM Studio (open question du ticket) est vérifié au curl pendant le build et CONSIGNED — s'il existe, renforcera la passe 1 sans changer le contrat ; sinon le repli prompt-based tient (design survit chemin natif seul).
- **Échec transport = pas de verdict + exit ≠ 0 :** « WHEN l'évaluation se termine » n'est pas satisfait ; le verdict précédent reste la vérité (« dernier fait foi ») et le vocabulaire figé S2 {Conforme, Non conforme, Jamais testé} ne laisse place à aucune valeur « erreur ». L'échec est hurlé en stderr (cause typée citable).
- **Needles :** codes alphanumériques uniques (ex. `RX-4471-TANGO`, dates/chiffres précise) → match exact sensible à la casse, zéro ambiguïté ; le prompt de résumé exige la citation verbatim. « ≥ 32k » est prouvé de façon déterministe par `est_tokens(doc)` au baseline du corpus (régression versionnée) ; l'`usage.prompt_tokens` serveur, s'il est émis, est tracé en stderr comme preuve vive — jamais inventé au verdict (schéma exact respecté).
- **UN schéma × 3 probes** satisfait à la fois « 2–3 prompts par schéma » et « 3/3 probes » du contrat ; le schéma est fictif et le harnais n'exécute JAMAIS d'appel (P3 texte seul).
- **Doc fixture :** généré une fois (~120k caractères ≈ 40k tokens estimés), prose française cohérente (rapport de projet fictif), needles répartis dans la moitié profonde ; commité directement + régression qui épingle taille et profondeur (esprit `corpus_fixtures.rs` de bmad-core).
- **Contrat figé pour S2 :** `verdict` ∈ {`"conforme"`, `"non conforme"`} ; `tests[]` porte exactement 2 entrées stables — `{id:"outil", type:"outil", pass}` (agrégat 3/3) et `{id:"long-contexte", type:"long-contexte", pass}` ; `date` en ISO 8601 local. La carte S2 mappera ces valeurs sur le vocabulaire des dots sans réinterprétation.
- **Source config — résolution de l'open question 1 (question de Gilles « les réglages ne sont pas lisibles ? » → recommandation hybride, validée à l'approbation du checkpoint) :** défaut = config app en LECTURE seule (`$XDG_CONFIG_HOME/bma-studio/config.toml`, repli `~/.config/`) via un lecteur pur de ~25 lignes dans `gate.rs` ; surcharges CLI optionnelles. POURQUOI PAS zéro duplication : `bmad-ui` n'a pas de cible lib (crate binaire E05 figé — la transformer en lib+bin est un pire échange que 25 lignes) ; le lecteur vit donc dans engine, pur + fixture testée au format exact. DÉRIVE ASSUMÉE : si le format app évolue, le lecteur rate les clés → `--modele requis`, exit ≠ 0 — échec bruyant honnête, jamais d'évaluation aveugle. Consolidation vers `bmad-core` au prochain consommateur, pas maintenant. S2 n'aura AUCUN lecteur (le bouton lira l'`EtatReglages` en mémoire).
- **`modele-slug` :** minuscules, non-alphanumériques → `-`, trim — nom de fichier déterministe et lisible.
- **Revue visuelle AGENTS.md : non applicable à S1, dit explicitement** — zéro changement de rendu (aucun diff `bmad-ui`, l'app est identique à l'écran) ; la preuve de ce slice = verdict JSON inspectable + stubs + run réel consigné.

## Verification

**Commands:**
- `cargo test --workspace` -- expected: 157 existants + nouveaux verts, 0 échec (régression E06 pincée).
- `cargo build --workspace` -- expected: zéro warning.
- `cat _bmad-output/gate-capacite/<modele-slug>.json` -- expected: schéma exact `{modele, date, chemin, tests[], verdict}` après run réel.

**Manual checks (run réel + stub, verification du ticket) :**
- Lancer l'évaluation contre le LM Studio réel de Gilles SANS argument (`cargo run -p bmad-engine --bin gate-capacite`) → le modèle configuré (config app) est évalué ; verdict JSON inspectable ; re-run = écrasement propre. Surcharge `--modele`/`--url` exercée une fois pour prouver l'override.
- Forcer un stub sans `tool_calls` → repli deux passes exercé, `chemin: "json-2-passes"` tracé au verdict (couvert par test stub + démonstration binaire optionnelle).
- App lancée normalement → zéro appel du harnais (INV-1 structurel : aucun câblage UI en S1).
- Curl « constrained decoding » (grammaire) du LM Studio de Gilles → résultat consigné en Implementation Notes.
