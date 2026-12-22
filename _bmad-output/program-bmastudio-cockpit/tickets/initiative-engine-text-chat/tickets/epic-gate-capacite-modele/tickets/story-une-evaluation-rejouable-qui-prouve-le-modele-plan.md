---
title: 'Une évaluation rejouable qui prouve le modèle'
type: feature
ticket: 1
created: '2026-12-22'
status: ready-for-dev
baseline_revision: 92fbe7888ba5a362ab58b408d6f580c808beb1f4
route: full
route_source: auto
risk: medium
review: ''
review_source: ''
lenses_ran: []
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
- [ ] `bmad-core/src/wire.rs` + `lib.rs` -- types gate additifs (schéma d'outil, deltas `tool_calls`, requête avec `tools`, fusion pure par index) -- AD-1 pur/fixtures, chat au byte près inchangé.
- [ ] `bmad-engine/tests/fixtures/gate-capacite/*` -- corpus versionné : UN schéma fictif non exécutable + 3 probes qui forcent l'appel + doc ~40k tokens (est_tokens ≥ 32k) avec needles alphanumériques uniques enfouis dans la moitié profonde + prompt exigeant la citation verbatim -- E07-REQ-01, AD-7.
- [ ] `bmad-engine/src/gate.rs` -- client appel-unique SSE (AD-3 : idle par frame, `[DONE]`, `CauseEchec`, accumulation `tool_calls`) + harnais : détection chemin sur la probe 1, critères déterministes, verdict au schéma exact écrasé (`date` = horodatage ISO 8601 local, idiome ledger ; `verdict` figé `"conforme"|"non conforme"` ; `tests[]` = 2 entrées stables `outil` + `long-contexte`) + lecteur config plat pur `lire_config_plate` -- E07-REQ-02/03/05.
- [ ] `bmad-engine/src/bin/gate-capacite.rs` -- binaire explicite (config app en défaut via `lire_config_plate`, surcharges CLI, un `evaluer()`, stderr honnête, exit codes) -- INV-1 + démo build réel de la verification du ticket.
- [ ] `bmad-engine/tests/gate.rs` -- stubs : natif, repli deux passes, critères dorés (nom faux/args invalides/needles absents), écrasement re-run, INV-1 (compteur = 0 sans geste), échec transport sans verdict ; lecteur config sur fixture au format EXACT du fichier E05 (réel + absent + corrompu) ; régression corpus (taille ≥ 32k, profondeur des needles) -- toute la matrice.
- [ ] vérification build (open question du ticket) -- curl du serveur réel de Gilles : supported constrained decoding (grammaire) pour le repli JSON ? Consigner le résultat en Implementation Notes ; AUCUNE dépendance de code (le design survit chemin natif seul).

**Acceptance Criteria:**
- E07-REQ-01: WHEN le corpus est chargé, THEN les 3 probes + doc + needles viennent de `bmad-engine/tests/fixtures/gate-capacite/` et une régression prouve doc ≥ 32k tokens estimés avec needles profonds.
- E07-REQ-02: WHEN un probe avec `tools` renvoie `tool_calls`, THEN le verdict porte `chemin: "natif"` ; WHEN le stub n'en renvoie aucun, THEN le repli JSON deux passes est exercé et tracé `"json-2-passes"`.
- E07-REQ-03: WHEN les réponses arrivent, THEN le verdict exige 3/3 probes conformes (JSON valide + nom + schéma) ET needles verbatim au résumé — sans aucun juge LLM dans le code.
- E07-REQ-05: WHEN l'évaluation se termine, THEN `_bmad-output/gate-capacite/<modele-slug>.json` porte le schéma exact `{modele, date, chemin, tests[], verdict}` et le re-run l'écrase proprement.
- INV-1: WHEN aucune invocation explicite n'a lieu (app lancée, binaire non lancé), THEN zéro appel modèle n'est émis (compteur stub prouvant).
- Global: WHEN `cargo test --workspace` et `cargo build --workspace` sont lancés, THEN verts (157 existants + nouveaux) / zéro warning, sans régression E06.

## Implementation Notes

## Plan Change Log

## Review Triage Log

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
