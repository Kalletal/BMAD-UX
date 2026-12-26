---
title: 'Client MCP stdio : les outils du serveur arrivent filtrés à la session, le défaut se persiste'
type: feature
ticket: '1'
created: '2026-12-26'
status: built
baseline_revision: 'df22321637566b1126e3286337210d1a4ace9529'
route: full
route_source: auto
risk: medium
review: thorough
review_source: pinned
lenses_ran: [blind-hunter, edge-case-hunter, verification-gap, intent-alignment]
review_loop_iteration: 0
context:
  - bmad-engine/src/lib.rs
  - bmad-engine/src/outils.rs
  - bmad-engine/tests/integration.rs
  - bmad-core/src/ledger.rs
  - bmad-core/src/outils.rs
  - bmad-ui/src/reglages.rs
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-gated-externals/tickets/epic-mcp-stdio/decision-record-externals-p5/decision-record-externals-p5.md
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E12-REQ-03, E12-REQ-04, E12-REQ-06 · INV-1, INV-3

**Problem:** P4 a borné la boucle d'outils sur la whitelist cœur (Annexe A) — rien d'externe n'entre
dans la boucle. P5 ouvre cette porte, gategardée : un serveur MCP stdio local doit apporter ses
outils à la session FILTRÉS par sélection, le défaut coché doit survivre au redémarrage (override
ponctuel jamais réécrit), et tout résultat externe doit être marqué non fiable + jamais déclencher
un enchaînement d'outils sans confirmation utilisateur.

**Approach:** client MCP stdio via `rmcp` 3.17.0 (features `client` + `transport-child-process`),
module `bmad-engine/src/mcp.rs` + parties pures dans `bmad-core` ; cycle de vie borné (sonde 30 s,
serveur de session paresseux, appel 120 s, arrêt SIGTERM borné 2 s + repli SIGKILL tracé au JSONL
`_bmad-output/mcp/serveurs.jsonl`) ; outils MCP dans le seam unique E08 (`executer_appel`) —
namespace `S__t`, collision `collision_nommage` à l'assemblage, filtrage `outil_non_selectionne` au
dispatch ; miroir config par `EngineCommand::ConfigurerMcp` (le moteur ne lit jamais la config) ;
garde-fou dur = marqueur `[CONTENU EXTERNE NON FIABLE — source: …]` au fil + champs `externe`/`source`
additifs ledger/événements + taint du tour via la surface d'approbation P4 existante (AD-13).

## Boundaries & Constraints

**Always:**
- INV-1 — zéro processus tiers ni appel modèle hors geste explicite ; ZÉRO spawn au lancement de
  l'app (le redémarrage ne fait que relire la config miroitée) ; sonde/test = gestes autorisés.
- INV-3 — la config app (possédée par l'UI) est miroitée, jamais lue ni écrite par le moteur depuis
  un lancement ; le ledger JSONL + `serveurs.jsonl` gardent la trace (rien n'est réécrit ni purgé) ;
  un processus tiers ne naît ni ne meurt sans sa ligne.
- Le seam unique E08/AD-11 tient : aucun autre chemin n'atteint un serveur MCP ; la boucle bornée
  garde ses garde-fous (≤ 16 appels/tour AD-10, écriture confinée, argv jamais shell AD-12).
- AD-14 : nouveaux champs additifs optionnels (`serde` default / `skip_serializing_if`) — les
  readers existants ne cassent pas ; variants inconnus ignorés (`_ => {}`).
- AD-20 inchangé : résultats MCP au fil, comptés au budget ; system prompt NON modifié.

**Never:**
- Pas de transport MCP distant, pas d'auth, pas de marketplace (spec gelé) ; pas d'installation de
  paquets depuis l'app ; pas de surface UI (S2), pas de mesure du seuil ~10 (S3).
- Pas de crate validateur JSON Schema — le serveur valide ses propres arguments (bornes + sélection
  + timeout + tracé garantis par le moteur).
- Pas de shell pour la commande (`sh -c` interdit) : tokenisation shell-words, expansion `~` initiale
  seule, argv tableau.
- Pas de réécriture de la config par un chemin de lancement (E12-REQ-04 structurel) ; l'override vit
  en mémoire seulement.
- Ne pas fermer le bug id 11 (SIGTERM engine) — ouvert séparément.
- E13 (`epic-recherche-web`) consomme le garde-fou tel quel après E12 : ne pas implémenter le client
  SearXNG ici ; les champs web de `ConfigurerMcp` existent mais ne déclenchent rien.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| E12-REQ-03 | Sonde bornée | Ajout/test serveur (geste) via faux serveur stdio fixture | spawn tracé `spawn{origine:"sonde"}` → `initialize` → `list_all_tools()` → arrêt gracieux tracé `stop{sonde_ok}` ; outils découverts mis en cache | Timeout 30 s ou échec → `stop{sonde_echec|timeout}` + état `Injoignable { cause }` (wording gelé rendu par l'UI) |
| E12-REQ-03 | Filtrage session | Sélection effective partielle (cochés seulement) | seuls les outils cochés publiés AUSSI qu'exécutables (`S__t`) | appel hors sélection = refus typé `outil_non_selectionne` tracé (tool_call+tool_result), retourné au modèle, JAMAIS exécuté |
| E12-REQ-03 | Collision nommage | Deux serveurs même nom d'outil, ou nom cœur réservé | refus typé `collision_nommage` À L'ASSEMBLAGE, serveur fautif tracé | jamais d'ombre silencieuse ; chips barrées tant que la collision tient (état exposé) |
| E12-REQ-04 | Défaut persisté | relecture config miroitée (redémarrage simulé) | défauts chargés, ZÉRO spawn (INV-1) ; override `OuvrirSession.selection_mcp` vit en mémoire | test de non-réécriture par relecture disque : aucun chemin n'écrit la config depuis un lancement |
| E12-REQ-06 | Taint du tour | résultat externe entrant au tour (appel k), puis appel ultérieur même tour | `ApprobationRequise { resume: "enchaînement après contenu externe non fiable : <source>" }` — attente annulable sans minuteur, décision `RepondreApprobation` → exécution ou refus typé | appel k et antérieurs NON concernés ; taint réinitialisé à chaque tour utilisateur ; refus = résultat typé au modèle |
| E12-REQ-06 | Marquage double | résultat externe MCP | message `role:"tool"` préfixé `[CONTENU EXTERNE NON FIABLE — source: <serveur>/<outil>] …` ; ledger/événements `externe:true` + `source` | contenu externe au ledger = extrait borné existant seulement |
| Bornes | Arguments > 256 KiB ; résultat texte > 64 KiB ; blocs non-texte ; erreur arguments serveur ; arrêt demandé | borne `PLAFOND_ARGUMENTS_OCTETS` ; extraction texte seule ≤ 64 KiB ; blocs non-texte ignorés avec note typée ; `tool_result statut:erreur` typé | arrêt = SIGTERM → attente bornée 2 s → repli SIGKILL, clôture tracée `stop{raison}` | timeout appel 120 s → kill + `stop{timeout}` ; `Annuler` en plein appel → kill + `stop{annule}` |
| INV-1 | Zéro spawn silencieux | `ConfigurerMcp` + `OuvrirSession` seuls (aucun geste serveur) | aucun processus tiers, `serveurs.jsonl` vierge/inexistant | aucune requête modèle hors geste |
| Régression | Tours outillés cœur E08/E09/E11 | suite existante inchangée | verte, zéro warning | — |

</frozen-after-approval>

## Code Map

- `Cargo.toml` (workspace, membres) — `bmad-engine/Cargo.toml` : dépendances ; tokio `process` déjà
  actif (AD-12) ; reqwest 0.12 conservé — NE PAS activer la feature `reqwest` de rmcp (pas de double version).
- `bmad-core/src/outils.rs` — whitelist cœur `OUTILS` (5 noms, L55), `PLAFOND_ARGUMENTS_OCTETS`
  256 KiB (L39), marqueurs troncature (L43-49), `RefusOutil` + codes citables (L150-188),
  `valider_appel` (L~400). RÉUTILISER les constantes/marqueurs ; ne pas y mettre de I/O.
- `bmad-core/src/ledger.rs` — enveloppe `{v,ts,kind}` (L22-35), `Details::ToolCall` (L82-94),
  `Details::ToolResult` (L95-110, pattern `skip_serializing_if`). Y ajouter `externe`/`source`
  additifs sur `ToolResult` ;idiome serde existant.
- `bmad-core/src/wire.rs` — `MessageWire::tool_result` (L48-50), `ToolSpecWire`/`FonctionWire`
  (L209-234, `parameters: serde_json::Value` — accepte un schéma MCP tel quel). RÉUTILISER tels quels.
- `bmad-engine/src/lib.rs` — `EngineCommand` (L103-146), `EngineEvent` (L177-228), `Session`
  (L359-416), `Registre` (L418-424), `knobs_assemblage` (L345-355, précédence override>config>défaut
  à répliquer pour la sélection MCP), `OptionsMoteur` (L232-268, pattern surcharges de test),
  assemblage specs `specs_outils()` (L1206) + POST `RequeteTour::avec_tools` (L1401), boucle
  dispatch (L1543-1700 : tool_call AVANT exécution, `executer_appel` L1628, tool_result APRÈS,
  `MessageWire::tool_result` L1670), `shutdown` (L620-660, chemin app_exit), `relacher_ancien`
  (L693-703) + retrait registre (L734), `maintenant_local`/`LedgerEcriture` (L449-483, idiome JSONL).
- `bmad-engine/src/outils.rs` — `executer_appel` (L501-510, LE point unique AD-11),
  `ContexteApprobation` (L485-494), `suspendre_si_destructeur` (L687+, seam AD-13 : émission
  `ApprobationRequise` id `appr_<tour>_<appel>`, attente biased annulation/décision, AUCUN minuteur),
  `lancer_script` (L310-370, idiom argv/kill_on_drop/select! annulation/timeout — modèle pour MCP),
  `SortieAppel`/`StatutAppel`/`texte_pour_modele` (L436-476). Y brancher la voie MCP + le taint.
- `bmad-engine/src/mcp.rs` — NOUVEAU : `RegistreMcp` (miroir serveurs, clients vivants + compte de
  références par session, cache inventaire), sonde bornée, serveur de session paresseux, discipline
  SIGTERM, writer `serveurs.jsonl`, extraction texte bornée.
- `bmad-engine/tests/integration.rs` — harnais : `stub` SSE (L126), `harnais`/`harnais_avec`
  (L35/L2288, racine temp), `configurer` (L102), `attendre`/`envoyer` (L51/L62), fixtures Python
  `uv run` (idiome L2704+, marqueurs fichiers). Section E08 S3 dès L2243. Y étendre la matrice.
- `bmad-ui/src/reglages.rs` — config app `$XDG_CONFIG_HOME/bma-studio/config.toml` (L286-296),
  parser plat défensif (L234-283), `serialiser` (L192-231) — RÉFÉRENCE pour la sémantique que S2
  étendra ; S1 n'y touche PAS (l'UI possède la config, AD-18/C-2).
- `bmad-ui/src/chat.rs` — `appliquer` + garde `_ => {}` (L511) : ignore les nouveaux variants
  (vérifié — S2 consommeront `ServeurMcpEtat`). S1 n'y touche PAS.
- `rmcp` 3.17.0 (vérifié au registre + source) — `TokioChildProcess::new(impl Into<CommandWrap>)`
  accepte `tokio::process::Command` ; `.id() -> Option<u32>` = pid AVANT `serve` ;
  `().serve(transport)` → `RunningService` (Deref → `Peer`) ; `list_all_tools() -> Vec<Tool>`
  (`Tool { name, description: Option, input_schema: Arc<JsonObject> }`) ;
  `call_tool(CallToolRequestParams { name, arguments }) -> CallToolResult` (`content: Vec<ContentBlock>`,
  `is_error: Option<bool>`) ; `ContentBlock::Text(TextContent)` pour l'extraction texte ;
  `Transport::close` = `graceful_shutdown` (EOF→SIGTERM→kill interne, attendes ~3 s — SUPÉRIEURE à
  BORNE_ARRET_MCP 2 s : d'où l'arrêt piloté engine par pid, Design Notes) ; `close_with_timeout`.

## Tasks & Acceptance

**Execution:**
- [x] `bmad-engine/Cargo.toml` -- ajouter `rmcp = { version = "3.17.0", default-features = false, features = ["client", "transport-child-process"] }` + commentaire de justification (AD-22 point 1) ; `cargo build -p bmad-engine` vert, aucune double version reqwest au lock -- TRACER BULLET : prouve crate+toolchain avant tout code.
- [x] `bmad-core/src/mcp.rs` -- NOUVEAU module pur : types config (`ServeurMcpMiroir { nom, commande, outils_coches, outils_decouverts }`, `OutilDecouvert { nom, description, schema }`, `SelectionMcp` serveur→outils cochés), `tokeniser_commande` (shell-words, `~` initial seul, pur), helpers namespace (`S__t`, noms réservés cœur+`web_search`+`fetch_url`, détection collision) -- tests unitaires dédiés.
- [x] `bmad-core/src/ledger.rs` -- champs additifs `externe: Option<bool>` + `source: Option<String>` sur `Details::ToolResult` (serde default + skip_serializing_if, AD-14) -- test : lignes anciennes relues intactes.
- [x] `bmad-engine/src/mcp.rs` -- NOUVEAU : `RegistreMcp` (miroir, clients vivants, refs par session, cache), writer `serveurs.jsonl` (enveloppe AD-4, kinds `spawn`/`stop`, engine seul writer), sonde bornée 30 s (spawn→pid→`initialize`→`list_all_tools`→arrêt), serveur de session paresseux (spawn au PREMIER appel, appel borné 120 s + select annulation), arrêt piloté engine (SIGTERM pid → 2 s → SIGKILL, trace `stop{raison}`), extraction texte seule ≤ 64 KiB + marqueur, blocs non-texte ignorés avec note typée, `is_error` → `statut:erreur` typé.
- [x] `bmad-engine/src/lib.rs` -- variants additifs : `EngineCommand::{ConfigurerMcp, ExplorerServeursMcp, TesterServeurMcp, AjouterServeurMcp, RetirerServeurMcp}` + `OuvrirSession.selection_mcp: Option<SelectionMcp>` (champ additif) ; `EngineEvent::ServeurMcpEtat { serveur, etat }` + champs `externe`/`source` sur `OutilAppele`/`OutilTermine` ; handlers ; intégration `tour()` : specs MCP à l'assemblage (relecture sélection à CHAQUE appel interne, précédence override>miroir>vide, collision `collision_nommage`), dispatch `S__t`→(S,t) avec refus `outil_non_selectionne` au dispatch, taint local au tour passé au seam d'approbation, hooks refs session (relâchement/reprise/shutdown → relâchement refs), `OptionsMoteur` : surcharges bornes MCP pour tests.
- [x] `bmad-engine/src/outils.rs` -- voie MCP DANS `executer_appel` (seam unique AD-11) : validation sélection+bornes avant exécution, exécution via `RegistreMcp` (timeout 120 s, annulation → kill), `suspendre_si_destructeur` classé destructeur dès que le taint du tour est posé (`resume: "enchaînement après contenu externe non fiable : <source>"`), marqueur `[CONTENU EXTERNE NON FIABLE — source: …]` au fil, champs `externe`/`source` au ledger/événements.
- [x] `bmad-engine/tests/integration.rs` -- fixture faux serveur stdio Python (JSON-RPC initialize/tools-list/tools-call, modes : sortie SIGTERM lente, erreur arguments, sortie > 64 KiB, bloc image) + matrice complète (I/O Matrix ci-dessus) : sonde tracée, filtrage, `outil_non_selectionne`, `collision_nommage`, défaut survit + override jamais réécrit, taint→approbation→exécution/refus, bornes 256/64 KiB, SIGTERM→2 s→SIGKILL tracé, zéro spawn silencieux, régression cœur verte.

**Acceptance Criteria:**
- E12-REQ-03: WHEN un outil MCP hors sélection effective est appelé, le moteur shall produire un refus typé `outil_non_selectionne` tracé (couple tool_call+tool_result), retourné au modèle comme résultat d'outil, sans jamais exécuter l'outil.
- E12-REQ-03: WHEN deux serveurs configurés exposent le même nom namespaceé ou un nom cœur réservé, l'assemblage shall refuser par `collision_nommage` en traçant le serveur fautif, sans ombre silencieuse.
- E12-REQ-04: WHEN la config miroitée est rechargée (redémarrage simulé), les défauts cochés shall être repris avec zéro spawn, et WHEN un `OuvrirSession.selection_mcp` est fourni, l'override shall vivre en mémoire sans qu'AUCUN chemin de code n'écrive la config.
- E12-REQ-06: WHEN un résultat externe entre dans un tour à l'appel k, tout appel d'outil ultérieur du MÊME tour shall être suspendu en `ApprobationRequise` avec le resume contracté jusqu'à décision `RepondreApprobation`, et le taint shall se réinitialiser à chaque tour utilisateur.
- E12-REQ-06: WHEN un résultat externe part au fil, il shall porter le préfixe `[CONTENU EXTERNE NON FIABLE — source: <serveur>/<outil>]` et être consigné `externe:true` + `source` au ledger et aux événements, sans modifier le system prompt.
- INV-1: WHEN l'app démarre ou qu'une session s'ouvre sans geste serveur, aucun processus tiers shall naître (`serveurs.jsonl` vierge).
- INV-3: WHEN un processus tiers naît ou meurt, `serveurs.jsonl` shall porter sa ligne `spawn`/`stop` avec raison typée ; rien n'est réécrit ni purgé.
- Bornes: WHEN les arguments dépassent 256 KiB ou la sortie texte 64 KiB, le moteur shall borner avec marqueur explicite ; WHEN le serveur renvoie une erreur d'arguments, le moteur shall produire un `tool_result statut:erreur` typé sans crash.
- Cycle de vie: WHEN la dernière session référenceuse meurt, `Quitter`, retrait ou annulation en plein appel, le processus shall être arrêté (SIGTERM borné 2 s, repli SIGKILL) et sa clôture tracée.

## Implementation Notes

## Plan Change Log

## Review Triage Log

Revue thorough — 4 lentilles indépendantes (sessions Bionic) : blind-hunter, edge-case-hunter,
verification-gap, intent-alignment. Vérification humaine + visuelle (règle AGENTS.md) : app lancée
(`cargo run -p bmad-ui`), fenêtre BMAStudio rendue intacte (capture `e12-s1-app-boot.png`),
`serveurs.jsonl` absent au boot (INV-1 dans l'app réelle), app refermée proprement — ce slice
n'a AUCUNE surface UI livrée (S2 la prouve visuellement), donc pas de vérification de rendu
spécifique au-delà du smoke boot.

| # | Lentille | Finding | Verdict | Preuve / routage |
|---|----------|---------|---------|------------------|
| 1 | blind-hunter | `appeler` coerce des arguments JSON non-objet en `{}` (`from_value::<JsonObject>.ok()` + `unwrap_or_default`) : le moteur mute les arguments du modèle avant que le serveur ne les voie | medium | Vérifié (`mcp.rs` appeler) : un tableau/scalar JSON valide passe la validation étape 4 puis devient `{}`. Refus typé `schema_invalide` attendu à la place. **patch** (groupe C) |
| 2 | edge-case-hunter | idem (#1) — doublon | carried | Même preuve ; même ligne de triage |
| 3 | blind-hunter + edge-case-hunter | Race check-then-spawn-then-insert dans `assurer_client` : deux premiers appels concurrents spawnent tous les deux, le second `insert` écrase le premier `Arc` → le perdant meurt via le drop guard SANS ligne `stop` (INV-3) | medium | Vérifié : l'await du handshake (jusqu'à 30 s) tient entre le `clients.get` et l'`insert`. **patch** (groupe D) |
| 4 | blind-hunter + edge-case-hunter | Sondes/arrêts awaités INLINE dans `boucle_commandes` : un serveur hung fige Annuler/Envoyer/Quitter jusqu'à ~32 s par serveur | medium | Vérifié : les handlers MCP attendent `sonder`/`arreter` dans la boucle de commandes séquentielle (contrairement aux tours, spawnés en tâche). **patch** (groupe E) |
| 5 | blind-hunter | Noms serveur/outils jamais validés ; `__` dans un nom de serveur rend le namespace irréversible (publié mais injouable) ; noms non contraints au pattern OpenAI | low | Rejeté : en S1 aucun appelant UI (latent) ; le correctif ajoute des garde-fous de validation (au-delà d'une correction directe) et la surface viendra en S2 avec ses contraintes. Pas de rencontre quotidienne en S1 |
| 6 | blind-hunter | `spawn.commande` loggué en `argv.join(" ")` — perte d'information pour l'audit | false | Réfuté : le contrat GELÉ impose exactement « l'argv validé est logué en texte joiné (spawn.commande) » (story, AD-12 étendue). Le comportement cité EST le contrat |
| 7 | blind-hunter | `TraceurServeurs` dégrade en `eprintln!` si écriture impossible → spawn/kill possible sans ligne | low | Rejeté : panne disque = cas dégénéré hors contrat ; idiomme dégradé-consistent des writers JSONL du dépôt (esprit AD-4) ; le correctif transformerait toute erreur d'IO trace en échec de geste |
| 8 | blind-hunter | `vivant()` compte les zombies comme vivants → `tuer_borne` peut brûler la borne pleine | low | Rejeté : le reaper tokio réap en millisecondes ; pire cas = temps mort borné dans une fermeture déjà bornée ; correctif = complexité /proc |
| 9 | blind-hunter | `ExplorerServeursMcp` ne pousse jamais `SondeEnCours` (incohérent avec `TesterServeurMcp`) | low | Survit : correctif direct de 2 lignes (même idiomme que Tester). **patch** (groupe F) |
| 10 | blind-hunter | Matrice d'intégration incomplète vs « matrice complète » : doublon e2e, retrait, session_release, désélection en plein tour, Explorer | medium | Vérifié par greps (aucun test `retrait`/`session_release`/`borne_appel_mcp`/Explorer). **patch** (groupe A, avec les gaps verification-gap) |
| 11 | blind-hunter | Fichiers neufs sans newline final (`bmad-core/src/mcp.rs`, `bmad-engine/src/mcp.rs`) | low | Survit : correctif direct. **patch** (groupe F) |
| 12 | blind-hunter | `arreter_tous` séquentiel : N×2 s au shutdown | low | Rejeté : borné et N faible en usage quotidien ; correctif = restructuration concurrence du shutdown |
| 13 | blind-hunter | `configurer` laisse verdicts/etats_pousses/refs fantômes pour les serveurs disparus | low | Survit : nettoyage miroir de `retirer()` — correctif direct. **patch** (groupe F) |
| 14 | blind-hunter | `NOMS_RESERVES_MCP` = seconde source de vérité des noms cœur | false | Réfuté : `est_nom_reserve` OR avec `OUTILS` à chaque appel — toute dérive du littéral est masquée ou sur-réserve (direction sûre) ; aucun mauvais résultat atteignable |
| 15 | blind-hunter | `tokeniser_commande` expand `~` dans guillemets ; test dur-dépendant de `HOME` | low | Rejeté : expansion bénigne (aucun angle sécurité) ; correctif = provenance-guillemets (état neuf) ; pas de CI sanitize-HOME dans ce dépôt |
| 16 | blind-hunter | `OutilAppele` peut porter `externe:true` pour un appel jamais externe (refus avant exécution), incohérent avec la ligne `tool_call` sans champ | low | Rejeté : l'événement est l'annonce PRÉ-dispatch (contrat « mêmes champs sur OutilAppele/OutilTermine ») ; correctif = réordonnancement ou champ additif hors forme gelée ; UI ne consomme pas encore |
| 17 | edge-case-hunter | `cache_outils` ne recalcule PAS les collisions : une sonde découvrant un nom réservé/doublonné après Ajout/Test laisse l'état collision périmé → serveur fautif PUBLIÉ | medium | Vérifié : `sonder` réussie → `cache_outils` sans `recalculer_collisions` → `specs_assemblees` publie `srv__read_file`. Correctif direct 1 ligne. **patch** (groupe B) |
| 18 | edge-case-hunter | `TesterServeurMcp` sur serveur inconnu : verdict bloqué `EnCours` à jamais (dot pulsé infini) | low | Survit : `sonder` doit poser `Injoignable` sur le chemin `ServeurInconnu` — correctif direct. **patch** (groupe F) |
| 19 | edge-case-hunter | `ajouter`/`configurer` changent `commande` sans redémarrer le client vivant | low | Rejeté : le vocabulaire `stop{raison}` GELÉ n'a pas de valeur pour « changement de config » ; déclencheur étroit post-S2 ; la question de vocabulaire relève de l'intent, pas d'un patch trivial |
| 20 | edge-case-hunter | `parties.join` avant plafond : réponse serveur arbitrairement volumineuse bufferée en RAM avant troncature 64 KiO | low | Rejeté : processus stdio local de confiance ; allocation transitoire bornée par la sortie serveur ; correctif = garde-fou neuf |
| 21 | edge-case-hunter | Client d'un serveur crashed jamais évacué/respawné (pill Actif faux, appels Transport répétés) | low | Rejeté : échec typé honnête retourné au modèle, nettoyage au relâchement de session ; respawn propre exigerait une raison `stop` hors vocabulaire gelé (question d'intent) |
| 22 | edge-case-hunter | Borne sonde appliquée deux fois (handshake + listing) → pire cas ~60 s au lieu de 30 s | low | Rejeté : le ticket marque les bornes « PROPOSÉES — recalibrage pilote » (AD-10) ; les deux phases restent bornées et honnêtes ; correctif = restructuration du timeout |
| 23 | verification-gap | Taint du tour JAMAIS exercé sur la voie MCP (chaîne MCP→MCP après résultat externe) : retirer le bloc taint d'`executer_appel_mcp` ne casse AUCUN test — le garde-fou E12-REQ-06 sur l'enchaînement MCP serait silencieusement mort | high | Pre-verified (evidence filed) : les 3 tests taint utilisent `read_file` (branche cœur) comme appel ultérieur. **patch** (groupe A — test chaîne MCP→MCP) |
| 24 | verification-gap | `stop{session_release}` + kill réel sur relâchement de session jamais testés avec client vivant | medium | Pre-verified : `refs_session_protection` tourne sans client vivant ; aucun test integration `session_release`. **patch** (groupe A) |
| 25 | verification-gap | `stop{retrait}` (RetirerServeurMcp + ConfigurerMcp disparus) jamais testé | medium | Pre-verified : greps « retrait »/`RetirerServeurMcp` vides dans integration.rs. **patch** (groupe A) |
| 26 | verification-gap | Timeout d'appel MCP (`borne_appel_mcp` → kill + `stop{timeout}` + `statut:timeout`) : knob existe, fixture `lent` existe, aucun test | medium | Pre-verified : grep `borne_appel_mcp` vide dans integration.rs. **patch** (groupe A) |
| 27 | verification-gap | Champs additifs `externe`/`source` des ÉVÉNEMENTS `OutilAppele`/`OutilTermine` jamais assertés alors que le doc du test claiment la couverture | medium | Pre-verified : assertions ledger seules ; retirer les champs de l'émission ne casse aucun test. **patch** (groupe A) |
| 28 | verification-gap | Chemin d'échec handshake post-spawn `stop{sonde_echec}` jamais exercé (aucun mode fixture) | medium | Pre-verified : modes fixture = défaut/muet/survit/lent ; aucun échec post-spawn. **patch** (groupe A) |
| 29 | verification-gap | « Tous les outils découverts cochés par défaut » à l'ajout (`cocher_tout`) jamais observé | medium | Pre-verified : aucun test n'appelle un outil d'un serveur ajouté par geste ; retirer `cocher_tout` ne casse rien. **patch** (groupe A) |
| 30 | intent-alignment | Matrice E12-REQ-04 : « test de non-réécriture par relecture disque » absent (argument structurel seul ; aucun fichier config dans les tests) | medium | Divergence réelle vs matrice gelée ; le test est faisable (le test écrit lui-même un fichier config, lance le cycle moteur, asserte les octets inchangés). **patch** (groupe A) |
| 31 | intent-alignment | « Redémarrage simulé » = re-miroir même moteur, pas une instance neuve relisant le miroir | low | Survit : un test moteur-frais ajoute la confiance manquante à coût nul. **patch** (groupe A) |
| 32 | intent-alignment | Collision « serveur fautif tracé » : trace persistante absente (état poussé éphémère + ledger seulement si le modèle tente l'appel) | false | Réfuté : le vocabulaire JSONL gelé est `spawn`/`stop` uniquement — un kind collision changerait le contrat de trace gelé ; l'état `Collision` poussé + refus ledger tentés SONT la trace compatible contrat |
| 33 | intent-alignment | Branches cycle de vie retrait/session_release/sonde_echec implémentées mais non testées (= #24/#25/#28) | carried | Mêmes preuves ; mêmes lignes |
| 34 | intent-alignment | Timeout d'appel non testé (= #26) | carried | Même preuve |
| 35 | intent-alignment | `ExplorerServeursMcp`/`RetirerServeurMcp` sans test ; ouverture d'onglet = geste de spawn (lecture large de l'INV-1) | medium | La partie « sans test » rejoint le groupe A (test Explorer : états poussés + sondes). La lecture « onglet = geste » est défendable (INV-1 « sonde/test = gestes autorisés ») — pas un finding |
| 36 | intent-alignment | Critères d'acceptation au niveau app vacuils en S1 (l'UI n'émet aucune commande MCP) | false | Réfuté par le contrat gelé « pas de surface UI (S2) » ; la preuve bout-en-bout appartient à S3 (hitl serveur réel) |
| 37 | intent-alignment | Resume contracté du taint non appliqué aux kinds déjà destructeurs (write_artifact/update_state gardent leur resume propre) | low | Rejeté : l'acceptation (« tout appel ultérieur suspendu en ApprobationRequise ») est satisfaite — chaque appel tainté suspend ; réécrire le resume des kinds destructeurs toucherait le contrat AD-13 gelé |
| 38 | intent-alignment | Un résultat `is_error` du serveur taint le tour (choix interprétatif non écrit) | false | Choix sur le côté sûr (marquage + taint d'un contenu serveur même en erreur) ; aucun mauvais résultat |
| 39 | intent-alignment | `Injoignable { cause }` porte la cause brute, pas le wording gelé « Injoignable — vérifie la commande » | false | Réfuté : le wording gelé est explicitement « rendu par l'UI » (matrice + spec) ; le moteur fournit la cause typée |
| 40 | intent-alignment | Commentaire du seam : « nom namespaceé inconnu → schema_invalide » vs `outil_non_selectionne` quand le serveur est configuré ; branche `ServeurInconnu` morte | low | Rejeté : la branche est atteignable si un retrait concurrent survient entre le check appelant et le dispatch (défensive, garder) ; la nuance de commentaire n'a aucun dommage comportemental |

Groupes survivors → routage : **A** (couverture tests matrice/branches cycle-de-vie : #10, #23–#31, #33–#35 — plus haut high) ; **B** (#17 collisions après sonde) ; **C** (#1 arguments non-objet) ; **D** (#3 race spawn) ; **E** (#4 boucle de commandes figée) ; **F** (#9, #11, #13, #18 hygiène d'état + newline). Aucun `intent_gap`/`bad_plan` → pas de loopback ; aucun defer (aucun finding pré-existant ni maybe-false medium+).

## Design Notes

- **Fixture de test** : faux serveur stdio Python écrit sous la racine temp par les tests (idiome
  `tickets_test.py`/`uv run` existant), zéro dépendance Rust neuve, déterministe — choix autorisé par
  le ticket (« fixture au choix du build »). Modes pilotés par arguments du script : latence SIGTERM,
  erreur d'arguments, sortie volumineuse, bloc non-texte.
- **Arrêt piloté engine (pas la voie interne rmcp)** : l'attente interne de `graceful_shutdown`
  (~3 s avant SIGTERM) dépasse `BORNE_ARRET_MCP = 2 s`. Séquence contractuelle déterministe : pid
  capté AVANT `serve` (`transport.id()`) → `libc::kill(pid, SIGTERM)` → attente bornée 2 s (poll
  `kill(pid,0)`, libc déjà dépendance directe) → `libc::kill(pid, SIGKILL)` si vivant → drop du
  `RunningService` → ligne `stop{raison}`. `Annuler` en plein appel : kill direct (idiome AD-12/AD-15),
  raison `annule`. Unix seul — cible de l'app.
- **Taint** : variable LOCALE au tour (`Option<String>` source) posée dès qu'un résultat externe est
  poussé au fil ; portée au seam via `ContexteApprobation` ; `suspendre_si_destructeur` classe
  destructeur dès taint présent (quel que soit le kind), resume contracté. Nouveau tour = nouvelle
  locale → réinitialisation structurelle. L'appel k qui PRODUIT le résultat n'est pas concerné.
- **Sélection effective** : précédence override session > défaut miroité > vide, relecture À CHAQUE
  assemblage (idiome `knobs_assemblage` AD-21) — un `ConfigurerMcp` en plein tour vaut au prochain
  appel interne ; désélection en cours de tour = refus `outil_non_selectionne` au dispatch, pas de
  silence. Collision vérifiée à l'assemblage (serveurs ↔ serveurs, ↔ noms réservés).
- **`ConfigurerMcp` porte déjà l'état web** (switch + URL SearXNG) conformément au contrat point 3 —
  miroité, consommé à partir de E13 ; le moteur n'émet RIEN côté réseau pour ça en S1.
- **Refs session** : compte de références (session clé → serveurs référencés) dans `RegistreMcp` ;
  relâchement aux mêmes points que les sessions meurent : `relacher_ancien` (reprise), retrait du
  registre, `shutdown` (raison `app_exit` vs `session_release`). Zéro respawn au redémarrage.

## Verification

**Commands:**
- `cargo build --workspace` -- expected: succès, ZÉRO warning
- `cargo test -p bmad-engine` -- expected: baseline E08/E09/E11 intacte + nouveaux cas MCP verts
- `cargo test --workspace` -- expected: vert, zéro warning (régression UI/core)
- `grep -n "rmcp" Cargo.lock` -- expected: UNE entrée rmcp 3.17.0 ; reqwest toujours en 0.12 unique