---
title: "AD-22 — Externes gategardés P5 : client MCP stdio (rmcp 3.17), cycle de vie SIGTERM tracé, défaut persisté + override, garde-fou dur (marquage non fiable + taint du tour), client SearXNG, mesure du seuil ~10"
template: decision-record
version: 1.1.0
category: decisions
description: "Contrat P5 (E12/E13) : intégration rmcp et cycle de vie des processus tiers, outils MCP dans la boucle bornée E08 + révision Annexe A, persistance du défaut en config app, mécanisme du garde-fou dur, client SearXNG zéro émission, protocole de mesure du seuil ~10, mise en place de l'instance auto-hébergée."
not_for: "La surface UI des écrans MCP (spec gelé mcp-settings-spec.md — non rouvert) ; l'implémentation (les builds suivent le raffinage) ; le chiffrage par tier ; la surface du bouton d'approbation (surface V8 existante)."
agents: [bmad-agent-architect]
mode: fast
status: final   # [ADOPTED] Gilles 2026-12-25 — raffinage P5 débloqué
created: "2026-12-25"
updated: "2026-12-25"
sources:
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-gated-externals/winston-brief-externals-p5.md
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-gated-externals/initiative-gated-externals.md
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-gated-externals/tickets/epic-mcp-stdio/epic-mcp-stdio.md
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-gated-externals/tickets/epic-recherche-web/epic-recherche-web.md
  - _bmad-output/prototypes/bmad-studio-native/mcp-settings-spec.md
  - _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-boucle-outils-whitelist/arch-epic-boucle-outils-whitelist/arch-epic-boucle-outils-whitelist.md
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-compactage-contexte/decision-record-compactage-contexte/decision-record-compactage-contexte.md
  - _bmad-output/backlog/bug-sigterm-handles-idles-sans-session-end.md
  - bmad-engine/src/lib.rs
  - bmad-core/src/outils.rs
  - bmad-ui/src/reglages.rs
  - https://crates.io/api/v1/crates/rmcp
  - https://docs.rs/crate/rmcp/latest/source/Cargo.toml
  - https://github.com/modelcontextprotocol/rust-sdk
  - https://docs.searxng.org/dev/search_api.html
  - https://docs.searxng.org/admin/installation-docker.html
  - https://gannet.dbhq.uk/searxng-search-api
---

# AD-22 — Externes gategardés P5 : contrat rmcp, cycle de vie, persistance, garde-fou dur, SearXNG, seuil ~10

## Status

**[ADOPTED] — Gilles, 2026-12-25 (« je valide »), record validé dans son ensemble, sans
modification.** Le raffinage des 6 stories P5 (E12/E13) est débloqué : les raffinages replient ce
contrat mot pour mot (précédent E11/AD-21). Les sept questions du brief
[`winston-brief-externals-p5.md`](_bmad-output/program-bmastudio-cockpit/tickets/initiative-gated-externals/winston-brief-externals-p5.md)
sont tranchées une à une ci-dessous (points 1 à 7 de la Decision). La révision de l'Annexe A
(question 2 — retenue) est fournie en texte exact dans la section dédiée et stampée en amendment
additif du solution-design le jour même. Aucun code dans ce run ; le spec gelé
`mcp-settings-spec.md` n'est pas rouvert.

Numérotation : `AD-22`, au-dessus du plus haut ID des siblings (AD-21, record compactage E11).
Contrôle contre les AD parents : AD-1..AD-8 (doc E06) et AD-9..AD-20 (doc boucle-outils-whitelist)
sont respectés point par point — aucune contradiction (détail dans les points ci-dessous) ; AD-21
(amendement AD-6/AD-20) est étendu sans rien retirer à ses rôles (le budget et le compactage
gouvernent les tours qui portent des outils externes, exactement comme les tours outillés P4).

## Context

P4 a borné la boucle d'outils sur la whitelist Annexe A cœur (E08, AD-9..AD-20) ; P5 ouvre la porte
des externes, gategardée. Forces en présence :

| Réf | Contrainte |
|---|---|
| E12-REQ-01..06 / E13-REQ-01..04 | Le WHAT observable est contracté (épopées P5) ; ce record produit le HOW |
| `mcp-settings-spec.md` (GELÉ, validé Gilles 2026-12-16, wording 2026-12-21) | Cartes, détection « Connecté »/« Injoignable — vérifie la commande », chips cochables, défaut persisté + override sans réécriture, retrait derrière confirmation — non rouvert |
| INV-1 (lecture E12 de l'initiative) | « ajouter/lister/tester un serveur est local (stdio) ; le spawn d'un serveur suivi d'un geste explicite (ajout, sélection devenue défaut) ; un override ponctuel reste un geste » — zéro requête modèle hors geste |
| INV-2 / INV-3 | États réels (dots/pills sans devinette) ; filesystem = DB (config sur disque, ledger JSONL, rien purgé) |
| solution-design l.192 | « Les outils restent la whitelist de l'Annexe A — tout ajout passe par une révision du doc, pas dans le code » |
| solution-design l.193 | Risque « explosion d'outils MCP dégradant un modèle local » — ASSUMPTION seuil ~10 mesurée en P5 |
| solution-design l.168 | Réseau : SearXNG opt-in, zéro télémétrie, token seulement si URL publique au-delà du LAN |
| bug backlog id 11 | Discipline SIGTERM : une clôture de processus géré doit laisser une trace typée, jamais un arrêt silencieux |
| Instance SearXNG | **Tranchée par Gilles 2026-12-25 : auto-hébergée sur le PC fixe** — l'open question est réglée ; le point 7 contracte la MISE EN PLACE, plus le choix |

Code vivant inspecté le 2026-12-25 (HEAD `0602717`) : `bmad-engine/src/lib.rs` (boucle E08 avec
dispatch séquentiel des appels d'outils, point d'exécution unique `crate::outils::executer_appel`,
`shutdown` borné `BORNE_ACQUIT_SHUTDOWN`, miroir `Configurer` des knobs AD-21, `OuvrirSession` à 4
champs), `bmad-core/src/outils.rs` (whitelist cœur 5 outils, plafonds AD-12, refus typés),
`bmad-ui/src/reglages.rs` (config app `$XDG_CONFIG_HOME/bma-studio/config.toml`, parser plat,
décision Gilles 2026-12-20 option A), `bmad-ui/src/pont.rs` (surface d'approbation AD-13/V8
PRÉSENTE : `ApprobationRequise` émise / `RepondreApprobation` rendue — vérifié). Toolchain locale :
rustc 1.100.0 (vérifié). Dépendances verrouillées : tokio 1.54.2 (feature `process` déjà active
dans `bmad-engine`), reqwest 0.12 (pas de TLS — cibles http LAN).

Versions externes vérifiées ce run (jamais de mémoire) : `rmcp` **3.17.0** sur crates.io (publié
2026-12-22, Apache-2.0, SDK MCP officiel, runtime tokio) ; SearXNG : API `/search?format=json` et
mise en place Docker d'après docs.searxng.org (2026.12.23) + captures publiques d'octobre 2026.

## Decision drivers

1. INV-1 respectée : aucun processus tiers ni appel sortant hors geste explicite ; la lecture E12 de
   l'initiative (sondes locales autorisées sur geste d'affichage/ajout/test) est honorée mot pour mot.
2. Le garde-fou dur est le cœur du risque P5 (injection indirecte via contenu externe) — il doit être
   DÉTERMINISTE, testable, et ne jamais dépendre du bon comportement du modèle.
3. Aucun contournement de la boucle E08 : les externes entrent par le seam unique (AD-9/AD-11), la
   whitelist s'élargit par révision DOC (l.192), pas par code seul.
4. Discipline SIGTERM (bug id 11) : tout processus tiers né sous l'app laisse une trace de clôture
   typée ; l'app ne laisse jamais de processus orphelin ni de clôture silencieuse.
5. Complexité assortie aux enjeux réels : mono-utilisateur local → pas de limiter SearXNG, pas de
   TLS, pas de crate de validation JSON Schema en plus, pas de marketplace ni de transport distant.
6. Le spec gelé prime sur tout ce qui touche la surface ; ce record ne contracte que le HOW moteur
   et les amendements doc que l.192 impose.

## Options considered

| Question | Options | Verdict |
| --- | --- | --- |
| Client MCP | A — crate `rmcp` (SDK officiel, tokio, déjà nommé par le contrat P5 gelé) ; B — implémentation JSON-RPC maison sur stdio ; C — attendre un futur harness | **A** — nommé par le spec et le solution-design ; B réinvente ce qui est testé en amont ; C impossible (P5 contractée) |
| Cycle de vie des processus | A — spawn paresseux au premier appel d'outil + compte de références sessions ; B — spawn eager à l'ouverture de session ; C — spawn/kill par appel | **A** — B paie des processus pour des tours qui n'utilisent jamais MCP ; C paierait le démarrage (froid npx : secondes) à CHAQUE appel ; A ne fait naître un processus que sur un geste qui en a besoin |
| Garde-fou dur | A — taint du tour : tout appel ultérieur à un résultat externe passe par l'approbation P4 ; B — approbation seulement des outils « à risque » (écriture/mutation) après contenu externe ; C — confiance au marquage seul (le modèle juge) | **A** — B laisse une voie d'exfiltration par enchaînement de lectures/recherches ; C contredit « jamais déclencheur sans confirmation » (le garde-fou serait probabiliste) ; A est déterministe et réutilise la surface AD-13 existante |
| Marquage non fiable | A — préfixe au fil envoyé (visible modèle) + champ ledger (visible humain/UI) ; B — l'un des deux | **A** — le brief demande explicitement « les deux, lisibles par le modèle et par l'UI » ; le système prompt n'est PAS touché (assemblage inchangé, coût borné par message) |
| Nommage des outils MCP | A — namespace `<serveur>__<outil>` ; B — noms bruts + détection de collision au refus ; C — refuser l'ajout en cas de collision | **A** — les noms OpenAI sont plats et deux serveurs peuvent exposer `read_file` ; B/C laissent une ombre silencieuse ou bloquent un légitime ; A est déterministe, le mapping arrière est mécanique |
| Validation des arguments MCP | A — bornes de taille + délégation du schéma au serveur (design MCP) ; B — crate validateur JSON Schema côté core | **A** — B ajoute une dépendance pour rejouer ce que le serveur fait déjà ; les bornes AD-12 (256 KiB) tiennent le fil maniable |
| SearXNG : limiter/valkey | A — conteneur seul, `limiter: false` ; B — compose officiel core+valkey | **A** — le limiter est fait des instances publiques (vérifié docs) ; instance privée mono-utilisateur = complexité non assortie aux enjeux ; B reste le chemin officiel si Gilles veut un limiter un jour |
| Mesure du seuil | A — batterie de prompts fixée + N croissant, métriques depuis les ledgers réels ; B — benchmark synthétique hors app ; C — pas de mesure (garder ~10 comme cible) | **A** — mesure le chemin RÉEL (tools[] publiés, Qwen4 LM Studio, budget 16 384) ; B ne mesure pas la dégradation du modèle local ; C laisse une ASSUMPTION vivante |

## Decision

Nous enregistrons les contrats P5 comme suit (nouveau numéro **AD-22**, amendement Annexe A dans la
section dédiée) :

### Point 1 — Intégration `rmcp` + cycle de vie des processus tiers

- **Crate et version : `rmcp` 3.17.0** (crates.io, publié 2026-12-22 — vérifié ce run), déclaré dans
  `bmad-engine/Cargo.toml` avec `default-features = false, features = ["client",
  "transport-child-process"]` : pas de machinerie serveur, pas de macros, pas de TLS. La feature
  `transport-child-process` tire `process-wrap` 11 (tokio1) et `tokio/process` — **déjà activé dans
  `bmad-engine`** (AD-12) — plus `tokio-util`/`indexmap`/`jiff` (déjà dans l'arbre via serde/tokio).
  La feature `reqwest` de rmcp (0.13, optionnelle) N'EST PAS activée : `bmad-engine` garde son
  reqwest 0.12 existant, aucune double version. Exigence toolchain : rustc ≥ 1.88 — locale 1.100.0,
  vérifiée. Surface API consommée : `TokioChildProcess::new(Command)` + `ServiceExt::serve` →
  handle de service ; `list_all_tools()` (découverte) ; `call_tool(CallToolRequestParams)` (exécution).
- **Lieu : `bmad-engine/src/mcp.rs`** (nouveau module) — le point d'exécution reste UNIQUE
  (AD-9/AD-11) : aucun autre chemin n'atteint un serveur MCP. Parties pures (types de config,
  tokenization argv, validation) dans `bmad-core` (AD-1 : zéro I/O d'écriture). Un `RegistreMcp`
  miroité depuis la config app tient : serveurs configurés, clients vivants (spawnés), compte de
  références par session, cache d'inventaire d'outils.
- **Cycle de vie — deux modes, naissances et morts toutes sur geste ou sur cleanup d'un geste :**
  1. **Sonde bornée** (test de connexion + découverte) : spawn → handshake MCP `initialize` →
     `list_all_tools()` → arrêt gracieux. Borne `BORNE_SONDE_MCP = 30 s` (PROPOSÉE — discipline
     AD-10 : recalibrage pilote ; couvre un démarrage npx à froid dans le cas courant). Timeout ou
     échec → « Injoignable — vérifie la commande » (wording gelé, INV-2 : la sonde EST la preuve).
     Les outils découverts (nom, description, schéma d'entrée tels que publiés par le serveur) sont
     mis en cache en config app (INV-3) — la publication au modèle n'exige jamais de respawn.
  2. **Serveur de session** : un processus tiers naît au PREMIER APPEL d'un de ses outils dans un
     tour lancé (geste = « Parler à X » puis le tour lui-même) ; spawn + initialize bornés par
     `BORNE_SONDE_MCP`, puis `call_tool` borné par `BORNE_APPEL_MCP = 120 s` (PROPOSÉE — même valeur
     que le timeout script AD-12). Le processus vit tant qu'au moins une session vivante le référence
     (compte de références — E09 gère déjà N sessions par clé). Morts autorisées : relâchement/fin de
     dernière session référenceuse, `Quitter`/shutdown (chemin `app_exit` existant), retrait explicite
     du serveur (après confirmation — spec gelé), `Annuler` en plein appel (kill du processus, idiom
     AD-12/AD-15). **Zéro spawn au lancement de l'app** (INV-1) : le redémarrage ne fait que relire
     la config.
- **Discipline SIGTERM + trace de clôture (bug id 11 traité de front).** Arrêt gracieux = SIGTERM —
  c'est ce que fait le transport child-process de rmcp à l'shutdown gracieux (vérifié : commentaire
  Cargo.toml amont, `libc` sous unix) → attente bornée `BORNE_ARRET_MCP = 2 s` (PROPOSÉE) → repli
  SIGKILL si le processus ne meurt pas. **Toute clôture est tracée** : nouveau fichier
  `_bmad-output/mcp/serveurs.jsonl` (engine seul writer, idiome AD-4 ; relecture brute `cat` + jq
  fait foi, INV-3), enveloppe et `ts` ISO 8601 local comme le ledger chat. Kinds :
  - `spawn {serveur, pid, origine: "sonde"|"session", commande: argv joiné en texte}` — avant tout
    handshake (citability « every command leaves as text ») ;
  - `stop {serveur, pid, raison: "sonde_ok"|"sonde_echec"|"session_release"|"app_exit"|"retrait"|"annule"|"timeout"}` —
    après SIGTERM ou kill de repli. Un processus tiers ne naît ni ne meurt sans sa ligne.
  Le bug id 11 (session engine) reste ouvert SÉPARÉMENT — ce point ne le ferme pas, il applique sa
  leçon aux processus MCP.
- **État visible par l'UI sans polling inventé (INV-2).** `EngineEvent` gagne un variant additif
  `ServeurMcpEtat { serveur, etat }` — `etat ∈ { SondeEnCours, Connecte { outils: usize },
  Injoignable { cause }, Actif { pid }, Arrete { raison } }` — poussé à CHAQUE changement (idiome
  push `Vivacite`, zéro polling, zéro état deviné). Rendu des cartes (spec gelé) : **dot** = verdict
  de la dernière sonde (vert « Connecté » / rouge « Injoignable — vérifie la commande » / accent
  pulsé « SondeEnCours », même langage que l'inférence) ; **pill Actif/Inactif** = état réel du
  processus (Actif = processus spawné vivant, Inactif = configuré sans processus vivant — la sonde
  terminée rend le pill à Inactif honnêtement, le dot garde le verdict). `chat::appliquer` et
  consommateurs existants ignorent les variants inconnus (garde `_ => {}`, discipline AD-14).
- **Commandes (UI → moteur), additives :** `ExplorerServeursMcp` (premier affichage de l'onglet :
  listing config sans spawn puis sondes — geste autorisé par la lecture E12 de l'INV-1),
  `TesterServeurMcp { serveur }` (re-sonde manuelle), `AjouterServeurMcp { nom, commande }`
  (sonde immédiate + cache des outils découverts, spec gelé : « test de connexion immédiat »),
  `RetirerServeurMcp { serveur }` (UI derrière confirmation explicite ; le moteur tue le processus
  vivant s'il y en a un, trace `stop{raison:"retrait"}`, puis la config est réécrite par l'UI).
- **argv jamais shell (AD-12 étendue) :** la commande saisie au formulaire est tokenizée en tableau
  d'argv (découpage type shell-words, expansion du `~` initial uniquement), JAMAIS passée à un
  shell (pas de `sh -c`) ; l'argv validé est logué en texte joiné (`spawn.commande`).

**Why** : rmcp est le crate nommé par les contrats gelés ; le spawn paresseux ne fait naître un
processus que pour un geste qui en a besoin (INV-1) ; la sonde bornée produit la preuve du dot
(INV-2) ; le JSONL de cycle de vie donne au bug id 11 sa leçon appliquée aux tiers.
**Coût** : un module engine neuf + un fichier JSONL de plus sous `_bmad-output/` ; le premier appel
MCP d'une session paie le démarrage du serveur (borné, tracé) ; les valeurs 30 s / 120 s / 2 s sont
proposées et recalibrables au pilote (discipline AD-10/AD-21).

### Point 2 — Outils MCP dans la boucle bornée + révision Annexe A

- **Même seam, zéro contournement (AD-9/AD-11 étendus)** : les outils MCP sont publiés dans le
  `tools[]` des POST et dispatchés depuis la boucle interne de `tour()` vers le point d'exécution
  unique — aucun chemin alternatif (gate hors chemin d'exécution, UI sans surface outil, commande
  sans intention d'outil). E12-REQ-03 « mêmes garde-fous » est structurel : c'est la même boucle.
- **Nommage** : un outil MCP du serveur `S` nommé `t` est exposé au modèle sous
  **`S__t`** (double underscore). Noms cœurs (`read_file`, `glob`, `write_artifact`, `run_script`,
  `update_state`) + `web_search` + `fetch_url` RÉSERVÉS. Collision entre serveurs ou avec un nom
  cœur = refus typé `collision_nommage` À L'ASSEMBLAGE (jamais d'ombre silencieuse) : le serveur
  fautif est tracé et ses chips restent barrées tant que la collision tient. Le dispatch mappe
  `S__t` → (S, t) mécaniquement. Au ledger, `tool_call.nom` porte le nom namespaceé (visible modèle)
  et `cible` porte serveur + outil original.
- **Filtrage par sélection effective (E12-REQ-03, « jamais tout-en-um »)** : seuls les outils cochés
  de la sélection effective de la session sont publiés AUSSI bien qu'exécutables. Un appel vers un
  outil MCP hors sélection (hallucination ou tool désélecté en cours de tour) = refus typé
  **`outil_non_selectionne`** — tracé (`tool_call` + `tool_result`), retourné au modèle comme
  résultat d'outil typé (idiome E08-REQ-09), jamais exécuté. Le garde-fou vit au DISPATCH, pas
  seulement dans l'UI.
- **Spécifications publiées** : les specs MCP passent TELLES QUELLES (nom/description/`inputSchema`
  tels que le serveur les publie — il est la source de son propre schéma) ; la double maintenance
  AD-11 ne vise que les 5 outils cœur. Bornes : arguments ≤ `PLAFOND_ARGUMENTS_OCTETS` (256 KiB,
  valeur cœur existante) ; résultat = **extraction texte seule** (blocs `text` concaténés), borné
  64 KiB avec marqueur de troncature explicite (même valeur que stdout script, AD-12) ; blocs
  non-texte (images, ressources) ignorés avec note typée — aucun traitement binaire en P5.
  Timeout par appel `BORNE_APPEL_MCP = 120 s` (PROPOSÉE), `Annuler` tue l'appel en vol (AD-15).
- **Validation** : pas de crate validateur JSON Schema ajouté — le serveur valide ses propres
  arguments (design MCP) ; le moteur garantit bornes, sélection, timeout, tracé. Un serveur qui
  renvoie une erreur d'arguments produit un `tool_result statut:erreur` typé, pas un crash.
- **Révision Annexe A (l.192 : révision du doc, pas dans le code)** — question 2 RETENUE : texte
  exact fourni dans la section [Révision Annexe A](#révision-annexe-a--catégorie-outils-externes) ;
  amendment additif proposé du solution-design, marqué PROPOSÉ jusqu'au stamp.
- **Contrôle AD parents** : AD-9 (seam) respecté et étendu ; AD-10 (borne d'appels ≤ 16/tour)
  couvre les appels MCP comme les autres ; AD-11 (point unique) respecté ; AD-12 (plafonds, argv
  jamais shell, kill en plein vol) étendu aux processus MCP ; AD-14 (variants/kinds additifs) suivi
  ; AD-20 (budget sous outils) inchangé — les résultats MCP entrent au fil et comptent au budget.

**Why** : « l'ensemble filtré atteint la boucle bornée du moteur (E08) : mêmes garde-fous » est
littéralement satisfait par le seam existant ; le namespace rend les collisions impossibles sans
bloquer un serveur légitime ; la délégation du schéma au serveur évite une dépendance pour rejouer
ce que le serveur fait déjà.
**Coût** : les noms namespaceés diffèrent de ce que des UI MCP tierces afficheraient (mapping
documenté au ledger) ; un serveur mal nommé se retire de fait tant que la collision n'est pas
résolue — typé et tracé, pas silencieux.

### Point 3 — Persistance du défaut par session

- **Où : la config app existante** — `$XDG_CONFIG_HOME/bma-studio/config.toml` (chemin actuel,
  décision Gilles 2026-12-20 option A ; jamais dans `_bmad/` — C-2). INV-3 : tout sur disque,
  inspectable, rien en état caché.
- **Quoi, par serveur** : `nom`, `commande` (telle que saisie, tokenizée à l'usage),
  `outils_coches` (le défaut — tous les outils découverts cochés à l'ajout, spec gelé),
  `outils_decouverts` (cache d'inventaire : nom/description/schéma, rafraîchi à chaque sonde).
  Côté recherche web : état du switch + URL SearXNG, dans la même config. **Format : idiome plat du
  parser existant** (`reglages.rs`) — la syntaxe exacte (une clé par serveur, listes séparées par
  `;` ou `,`…) est laissée au build S2 DANS cet idiome (non lieuse) ; la sémantique ci-dessus est
  ce qui lie.
- **Miroir moteur : commande dédiée, discipline AD-21.** `EngineCommand::ConfigurerMcp` porte l'état
  MCP + recherche web complet (serveurs, défauts, switch, URL) — renvoyée à chaque édition (même
  discipline d'identité que `cle_config`/`Configurer`, tests d'identité étendus). Le moteur ne lit
  JAMAIS la config lui-même (idiome AD-18/C-2 : l'UI possède la config, le moteur la miroite).
  Précedence EFFECTIFS d'une session (même forme que `knobs_assemblage`, AD-21) : override de
  session > défaut miroité > vide.
- **Redémarrage** : l'app relit la config au boot → défauts chargés → **zéro spawn** (INV-1). Le
  premier affichage de l'onglet MCP ou un tour qui appelle un outil MCP fait vivre la chaîne de
  naissances du point 1, rien d'autre.
- **Override ponctuel au lancement (E12-REQ-04)** : `OuvrirSession` gagne un champ ADDITIF optionnel
  `selection_mcp: Option<SelectionMcp>` (même forme que la sélection effective : serveur → outils
  cochés). L'override vit en MÉMOIRE dans la session, **jamais réécrit en config** — aucun chemin de
  code n'écrit la config depuis un lancement de session : E12-REQ-04 tient structurellement. Sans
  override, la session suit le défaut ; les chips éditées en Réglages pendant qu'une session vit
  s'appliquent à cette session au PROCHAIN appel interne (relecture à chaque assemblage, idiome
  AD-21) — jamais rétroactivement (un outil déjà publié et désélectché en cours de tour devient un
  refus `outil_non_selectionne` typé, pas un silence).
- **État en mémoire pendant la session** : sélection effective + compte de références serveurs (pour
  le relâchement du point 1). Rien d'autre — le ledger et la config restent les seules traces.

**Why** : config app + miroir `ConfigurerMcp` = zéro store parallèle, idiomes E06/E11 respectés ;
l'override en champ additif rend « ne réécrit jamais le défaut » prouvable par revue (absence de
chemin) plutôt que par vigilance.
**Coût** : la syntaxe plate de la config devient plus riche (à valider au build S2 dans l'idiome
existant) ; un défaut périmé face à un serveur dont les outils ont changé se rafraîchit à la sonde
suivante — honnête (le dot dit la vérité, le cache est daté par la dernière sonde).

### Point 4 — Garde-fou dur : marquage « non fiable » + taint du tour (le cœur P5)

- **Marquage — aux DEUX endroits, lisibles par le modèle et par l'UI :**
  - *Au contexte envoyé (visible modèle)* : tout résultat d'outil externe (outils MCP ET
    `web_search`/`fetch_url`) part au fil comme message `role:"tool"` préfixé par un marqueur
    déterministe :
    `[CONTENU EXTERNE NON FIABLE — source: <serveur>/<outil> | source: searxng/web_search|fetch_url] …`
    Le modèle est averti message par message. **Le system prompt n'est pas modifié** (assemblage
    inchangé ; coût : quelques tokens par résultat externe, comptés au budget AD-20).
  - *Au ledger et aux événements (visible humain/UI)* : `Details::ToolResult` gagne deux champs
    ADDITIFS optionnels `externe: Option<bool>` + `source: Option<String>` (serde `default` — les
    readers existants ne cassent pas, discipline AD-14 vérifiée ligne à ligne) ; `OutilTermine`/
    `OutilAppele` gagnent les mêmes champs additifs. Le CONTENU externe ne va pas plus loin au
    ledger que l'extrait borné existant (règle AD-14 : cible + tailles + extrait une ligne).
- **Confirmation — TAINT DU TOUR, via la surface d'approbation P4 existante :** dès qu'un résultat
  externe entre dans un tour (à l'appel k), **tout appel d'outil ultérieur du MÊME tour** est classé
  destructeur → `ApprobationRequise { …, resume: "enchaînement après contenu externe non fiable :
  <source>" }` (surface AD-13/V8 — vérifiée PRÉSENTE côté UI : `pont.rs`) → attente annulable, pas
  de minuteur (AD-13) → décision par `RepondreApprobation` existante → exécution ou refus typé
  retourné au modèle. L'appel qui PRODUIT le résultat externe (k) n'est pasConcerné — il n'est pas
  déclenché par du contenu externe ; les appels antérieurs non plus. **Le taint se réinitialise à
  chaque tour utilisateur** (nouveau `Envoyer` = nouveau geste = nouvelle autorisation) ; les
  échanges en vol restent entiers (AD-20).
- **Ce que deviennent exactement E12-REQ-06 / E13-REQ-03** : E12-REQ-06 = « résultats MCP marqués
  non fiables (préfixe au fil + `externe` au ledger/événements) et jamais déclencheurs d'un
  enchaînement sans confirmation — mécanisme : taint du tour + approbation surface AD-13 » ;
  E13-REQ-03 = le MÊME mécanisme appliqué tel quel aux résultats SearXNG (`source: searxng`), sans
  variante (l'épopée E13 le consomme mot pour mot).
- **Pas de surface neuve** : le garde-fou réutilise le bandeau d'approbation V8 (existe), le marqueur
  vit dans les messages (aucun écran), la trace vit au ledger + événements (aucun écran). Aucun
  addendum Sally requis par la question 4.

**Why** : le contrat gelé dit « jamais déclencheur d'un enchaînement d'outils sans confirmation
utilisateur » — le taint du tour est la traduction DÉTERMINISTE de cette phrase (le modèle ne joue
aucun rôle dans la décision de confirmer) ; l'option « approbation seulement des outils à risque »
laisse une voie d'exfiltration documentée (enchaînement lectures → recherche → exécution via un
serveur MCP) ; réutiliser AD-13 = zéro mécanisme neuf sur la lane moteur.
**Coût** : friction assumée — après un appel MCP ou web, chaque appel ultérieur du tour demande un
clic (borné par AD-10 : ≤ 16 appels/tour) ; pour un cockpit mono-utilisateur gategardé, c'est le
prix du garde-fou dur, pas un bug à contourner. Alternative écartée au-dessus (option B) gardée
documentée : si la friction devenait intolérable en usage réel, Gilles peut redémarrer le débat —
le taint se resserre alors sur les classes à risque par décision produit explicite, jamais par code
silencieux.

### Point 5 — Client SearXNG

- **Config** : `url_searxng` (URL sans clé — contrainte gelée) + état du switch « Recherche web des
  agents » (wording figé 2026-12-21), persistés en config app, miroités au moteur par
  `ConfigurerMcp` (point 3). Switch éteint par défaut (E13-REQ-01) — la détection du switch ne
  déclenche RIEN (INV-1).
- **Client** : reqwest existant (0.12, pas de TLS — cibles http LAN), `GET <url>/search?q=<requête>
  &format=json` (+ paramètres optionnels `categories`, `language`, `pageno` — rien d'autre). Aucun
  cookie, aucun identifiant, **zéro télémétrie** (l.168) : les seules destinations sortantes de
  l'app restent le serveur d'inférence configuré et l'instance SearXNG opt-in.
- **Bornes (PROPOSÉES — discipline AD-10/AD-12, recalibrage pilote)** : timeout recherche 15 s ;
  résultats retenus ≤ 10 (au-delà, marqueur explicite de troncature, jamais silencieux) ; par
  résultat : titre, URL, snippet tronqué — le HTML complet n'entre jamais au fil ; bloc de
  résultats sérialisé borné 32 KiB avec marqueur. `fetch_url` : schémas `http`/`https` uniquement
  (`file://` et autres refusés typés `scheme_refuse`), redirections ≤ 3, types de contenu texte
  seulement (`text/*`, `application/json` — binaire refusé typé `type_refuse`), corps borné 256 KiB
  (même plafond que `read_file`), **jamais d'exécution, jamais d'écriture** (le résultat est du texte
  au fil, point) — et résultat marqué non fiable + taint (point 4) comme tout externe.
- **Zéro émission switch éteint — vérifiable en test (E13-REQ-01/04)** : trois niveaux :
  (1) les specs `web_search`/`fetch_url` ne sont publiées QUE switch activé ; (2) le dispatch refuse
  tout appel web hors activation par refus typé **`recherche_desactivee`** (tracé, retourné au
  modèle) ; (3) test d'intégration sur le harnais existant : switch éteint + stub HTTP qui échoue
  sur QUELCONQUE requête → tour tentant les outils web → zéro connexion établie + refus tracé au
  ledger. Le « zéro recherche émise » devient une assertion, pas une promesse.
- **Échec honnête (INV-2)** : une instance sans `format=json` activé répond 403 (corps HTML) →
  cause typée **`searxng_format_json_desactive`** avec message actionnable (la recette du point 7,
  ligne `search.formats`) — jamais un échec muet ni un faux « Connecté ».

**Why** : SearXNG est le seul moteur réellement sans clé (fait vérifié du spec gelé) ; les bornes
reprennent les plafonds AD-12 existants au lieu d'inventer ; la triple preuve du zéro émission
transforme l'AC programme INIT-05 en test reproductible.
**Coût** : snippets + fetch_url borné peuvent manquer de profondeur pour certaines recherches —
assumé en v1 (pas de crawl intégral) ; une destination sortante de plus documentée dès activation.

### Point 6 — Méthode de mesure du seuil ~10 outils actifs (assumption l.193)

Protocole rejouable, exécuté en E12 S3 sur le LM Studio réel (geste hitl de Gilles — INV-1
respectée : la mesure émet des appels modèle dans des tours qu'il lance) :

- **Variable** : nombre d'outils exposés N ∈ {0, 5, 10, 15, 20}. Outils factices publiés par un
  serveur MCP de fixture (au choix du build : petit serveur stdio Python servi par `uv` — zéro
  dépendance Rust neuve — ou `@modelcontextprotocol/server-everything` pour un point réel), schémas
  plausibles et descriptions distinctes.
- **Batterie fixe** : ~12 prompts couvrant : choix du bon outil parmi N, arguments corrects, refus
  de déclencher un outil quand aucun ne convient, enchaînement simple. Même batterie pour chaque N.
- **Conditions fixées** : boucle réelle (tools[] publiés), Qwen4 servi par LM Studio, budget 16 384,
  knobs AD-21 par défaut (le compactage peut se déclencher — c'est mesuré, pas masqué), une passe
  par point.
- **Données brutes à consigner** (par ligne : `{N, prompt_id, tour, appel, outil_choisi,
  outil_attendu, valide, refus_cause, usage_prompt, ttft_ms, tok_s}`) — issues des REGISTRES RÉELS
  (`tool_call`/`tool_result`, `turn_done.usage` = vérité serveur, discipline AD-21) : justesse de
  sélection, validité des arguments (taux `schema_invalide`/`outil_non_selectionne`), coût en tokens
  prompt des N schémas, latence (TTFT, tok/s), arrêts typés.
- **Sortie** : dossier `_bmad-output/evidence-e12-s3-seuil-outils/` — données brutes + courbes
  (métrique vs N) horodatées. **L'interprétation est laissée à Gilles** : la donnée brute suffit à
  confirmer ou infirmer « ~10 » ; si la mesure déplace le nombre cible, c'est une décision produit
  de Gilles — l'ASSUMPTION l.193 est amendée par décision, jamais par un chiffre inventé ici. Le
  spec gelé ne se rouvre pas (il ne fixe aucun nombre d'outils).
- **Limite nommée** : les outils factices n'ont pas la qualité sémantique d'outils réels — la
  mesure porte sur la CHARGE du catalogue au modèle, pas sur la difficulté sémantique des choix.

**Why** : l.193 fait du seuil une ASSUMPTION à mesurer ; un protocole à N croissant sur le chemin
réel (pas un benchmark synthétique) mesure exactement la dégradation crainte ; les métriques vient
des ledgers = zéro instrumentation spécifique à inventer.
**Coût** : effort hitl S3 (Gilles mène la batterie par point) ; cinq passes au minimum.

### Point 7 — Instance SearXNG : mise en place (instance tranchée par Gilles le 2026-12-25)

L'open question est RÉGLÉE : **auto-hébergée sur le PC fixe** (vs instance publique — Notes de
l'initiative, 2026-12-25). Le run ne tranche plus : il contracte la recette, vérifiée contre la doc
officielle (2026.12.23) et des captures publiques d'octobre 2026. L'installation est un GESTE de
Gilles sur le PC fixe, avant E13 S3 ; **E13 S1/S2 ne sont pas bloquées** (switch éteint, tests sur
stub).

- **Conteneur (choix retenu : conteneur seul, pas le compose core+valkey — le limiter est fait des
  instances publiques, complexité non assortie aux enjeux) :**

  ```sh
  mkdir -p ~/searxng/config ~/searxng/data
  # secret_key à générer : openssl rand -hex 32
  docker run --name searxng -d --restart unless-stopped \
    -p 8888:8080 \
    -v ~/searxng/config:/etc/searxng \
    -v ~/searxng/data:/var/cache/searxng \
    docker.io/searxng/searxng:latest
  ```

  `--restart unless-stopped` = redémarrage au boot. Port hôte 8888 → conteneur 8080 (doc officielle) ;
  changer le port hôte si 8888 est pris (l'URL de config app suit).
- **`~/searxng/config/settings.yml` — LE POINT DÉCISIF :** `format=json` répond **403 tant que le
  format n'est pas listé** (vérifié : docs.searxng.org « Requesting an unset format will return a
  403 » + captures). Minimal :

  ```yaml
  use_default_settings: true
  server:
    secret_key: "<openssl rand -hex 32>"   # le défaut expédié est jetable
    limiter: false                          # instance privée
  search:
    formats:
      - html
      - json                                # ← active l'API consommée par BMAStudio
  ```

- **Réseau** : accès local/LAN uniquement (le poste de travail joint le PC fixe comme pour LM
  Studio) → **pas de token requis** (l.168). Le token ne redevient sujet QUE si une exposition
  publique au-delà du LAN apparaît — alors décision produit (token + https), jamais par défaut.
- **Config app** : `url_searxng = "http://<ip-pc-fixe>:8888"` (sans clé) ; le switch reste éteint
  par défaut jusqu'à E13 S2 + geste explicite de Gilles.
- **Vérification de disponibilité ( readiness E13 S3)** :
  `curl 'http://<ip-pc-fixe>:8888/search?q=test&format=json'` → HTTP 200 avec tableau `results`.
  Un 403 ici = la ligne `formats` manque (cause typée `searxng_format_json_desactive`, point 5).

**Why** : décision Gilles consignée ; recette vérifiée à la source ; le piège 403 du format JSON est
contracté ici pour qu'E13 S3 ne le redécouvre pas à la dure.
**Coût** : un service de plus à vivre sur le PC fixe (politique de restart + un settings.yml) ;
l'image `latest` dérive — épingler par digest au choix de Gilles à l'installation (option, pas
contrat).

## Révision Annexe A — catégorie « outils externes »

Question 2 du brief : RETENUE. La règle l.192 impose la révision du doc — voici le texte exact,
appliqué en amendment ADDITIF du solution-design (section Annexe A, sous la table P5 existante),
stampé `[ADOPTED]` Gilles le 2026-12-25 avec ce record :

> **Révision AD-22 ([ADOPTED] Gilles 2026-12-25 — record externals-p5) : contrat de dispatch des
> outils externes.** Les externes gategardés entrent dans la boucle bornée E08 par le seam unique
> (AD-9/AD-11) — aucun contournement possible. Détail du contrat :
> [decision-record-externals-p5.md](_bmad-output/program-bmastudio-cockpit/tickets/initiative-gated-externals/tickets/epic-mcp-stdio/decision-record-externals-p5/decision-record-externals-p5.md)
> (AD-22).
>
> - **Nommage** : les outils MCP sont exposés au modèle sous `<serveur>__<outil>` ; les noms cœurs,
>   `web_search` et `fetch_url` sont réservés ; une collision est un refus typé `collision_nommage`
>   à l'assemblage — jamais d'ombre silencieuse.
> - **Filtrage** : seuls les outils de la sélection effective de la session sont publiés ET
>   exécutables ; tout appel hors sélection est un refus typé `outil_non_selectionne`, tracé au
>   ledger, jamais exécuté (« jamais tout-en-um » tenu au dispatch).
> - **Marquage non fiable** : tout résultat externe (MCP, SearXNG) part au fil préfixé
>   `[CONTENU EXTERNE NON FIABLE — source: …]` et est consigné `externe: true` + `source` au ledger
>   et aux événements (champs additifs AD-14).
> - **Taint du tour** : dès qu'un résultat externe entre dans un tour, tout appel d'outil ultérieur
>   du même tour exige l'approbation explicite (`ApprobationRequise`, surface AD-13) — le contenu
>   externe n'est jamais déclencheur d'un enchaînement sans confirmation utilisateur ; le taint se
>   réinitialise à chaque tour utilisateur.
> - **Bornes** : arguments ≤ 256 KiB ; résultats texte ≤ 64 KiB avec marqueur de troncature ;
>   sondes MCP 30 s, appels MCP 120 s, recherche SearXNG 15 s, arrêt SIGTERM borné 2 s — valeurs
>   PROPOSÉES, recalibrage pilote (discipline AD-10).
> - **Cycle de vie** : spawn uniquement sur geste (sonde, premier appel d'un tour) ; arrêt SIGTERM
>   borné + repli SIGKILL ; toute clôture tracée au JSONL `_bmad-output/mcp/serveurs.jsonl`
>   (discipline bug id 11 appliquée aux processus tiers).
> - **Seuil ~10 outils actifs** : ASSUMPTION l.193 mesurée en E12 S3 sur le LM Studio réel (protocole
>   AD-22 point 6) ; l'interprétation du résultat appartient à Gilles.

## Notes non lieuses

**Pour Sofia (raffinages E12/E13 — après stamp `[ADOPTED]` de ce record)** :
- Les 6 stories se rafinent en repliant CE contrat mot pour mot (précédent E11/AD-21). Répartition
  implicite : E12 S1 = points 1–4 côté moteur (`bmad-engine/src/mcp.rs`, seam dispatch,
  `ConfigurerMcp`, `OuvrirSession.selection_mcp`, garde-fou taint + approbation, JSONL cycle de vie,
  tests : faux serveur stdio, refus `outil_non_selectionne`/`collision_nommage`, zéro spawn silencieux) ;
  E12 S2 = spec gelé + consommation des événements `ServeurMcpEtat` (push, zéro polling) + formulas
  d'ajout/retrait avec confirmation ; E12 S3 = preuve hitl + protocole de mesure point 6.
- E13 consomme les points 4–5 tels quels (garde-fou partagé, aucune variante web) + point 7 pour la
  recette d'installation ; ordre sériel E12 → E13 respecté (même lane `bmad-engine/src/lib.rs`).
- Stack : UNE dépendance neuve — `rmcp` 3.17.0 (`default-features = false`, features `client` +
  `transport-child-process`) ; reqwest 0.12 existant pour SearXNG ; aucune autre crate.

**Pour Sally (addendum surface — uniquement si Gilles le demande)** : la question 4 ne révèle AUCUNE
surface neuve (approbation = bandeau V8 existant, marqueur = messages, trace = ledger). Deux points
adjacents, non contractés par le spec gelé, laissés à l'appréciation de Gilles :
1. **Surface de l'override ponctuel au lancement** : le spec gelé nomme le comportement (« un
   override ponctuel est possible au lancement de session ») sans contracter son écran. Le moteur
   porte le mécanisme (champ additif `OuvrirSession.selection_mcp`) ; si Gilles veut l'exposer,
   traitement minimal proposed : édition des chips dans le geste de lancement — sinon le mécanisme
   reste prêt sans surface en v1 (défaut seul exploitable).
2. **Placement du champ URL SearXNG** en Réglages : non couvert par le spec gelé (qui ne contracte
   que le switch). Traitement minimal proposed : champ inline au bandeau commun, à côté du switch.
Aucun de ces deux points ne bloque E12/E13.

## Consequences

- **Gagné** : les sept questions du brief tranchées avec des mécanismes déterministes et testables ;
  le garde-fou dur devient une assertion (taint + refus typés) et non une vigilance ; la discipline
  SIGTERM du bug id 11 est appliquée aux processus tiers avec trace ; l'Annexe A reçoit sa révision
  par le chemin imposé (doc, l.192) ; le seuil ~10 obtient un protocole mesurable au lieu d'une
  croyance ; la mise en place SearXNG est prête avec son piège 403 documenté.
- **Perdu / assumé** : friction d'approbation après tout contenu externe dans un tour (point 4 —
  prix du garde-fou dur, borné par AD-10) ; premier appel MCP d'une session paie le démarrage du
  serveur (borné, tracé) ; friction de revue : un serveur en collision de noms est inactif tant que
  résolu (typé, pas silencieux).
- **Travail induit au stamp `[ADOPTED]` — FAIT le 2026-12-25** : amendment Annexe A du
  solution-design figé (marqueur PROPOSÉ retiré) ; open question « Instance SearXNG retenue »
  clôturée dans la table Open questions du solution-design (tranchée Gilles 2026-12-25) ; note de
  décision ajoutée à l'épopée E12. Restent du côté Sofia : note d'ordre E12→E13 dans E13 si elle le
  demande, et le raffinage des 6 stories — ce contrat replié mot pour mot.
- **Différé, non re-flaggé ici** : bug id 11 (chemin shutdown engine) reste ouvert séparément — ce
  record ne le ferme pas ; surface UI de l'activité d'outils MCP au-delà des chips (relève du run
  Sally sur les surfaces P4, inchangé).

## Confirmation

- Matrice d'intégration `bmad-engine` étendue (harnais stub existant) : faux serveur stdio → spawn,
  listing, sonde, kill tracés (`serveurs.jsonl` complet) ; appels hors sélection refusés et tracés ;
  collision de noms refusée à l'assemblage ; taint → `ApprobationRequise` puis exécution ou refus
  typé selon la décision ; override de session jamais réécrit en config (test de non-réécriture par
  relecture disque) ; défaut survit à une relecture config simulée (redémarrage).
- Zéro émission SearXNG : test stub-qui-échoue + refus `recherche_desactivee` tracé (point 5).
- Preuve hitl E12 S3 : serveur stdio réel (LM Studio), défaut au redémarrage, captures datées
  (règle visuelle AGENTS.md), protocole de mesure point 6 consigné dans
  `_bmad-output/evidence-e12-s3-seuil-outils/` ; relecture ledger (`cat` + jq) : résultats externes
  marqués, traces de clôture complètes (INV-3).
- Recalibrage des bornes PROPOSÉES (30/120/15/2 s) sur les mesures réelles du pilote — même
  discipline que la borne AD-10 et le facteur AD-21.

## Links

- Brief : [winston-brief-externals-p5.md](_bmad-output/program-bmastudio-cockpit/tickets/initiative-gated-externals/winston-brief-externals-p5.md)
- Épopées : [epic-mcp-stdio.md](../epic-mcp-stdio.md) (E12-REQ-01..06) · [epic-recherche-web.md](../epic-recherche-web/epic-recherche-web.md) (E13-REQ-01..04)
- Initiative : [initiative-gated-externals.md](../../initiative-gated-externals.md) (INV-1 lecture E12, instance SearXNG tranchée 2026-12-25, assumption seuil ~10)
- Contrat écran GELÉ : [mcp-settings-spec.md](_bmad-output/prototypes/bmad-studio-native/mcp-settings-spec.md) (non rouvert par ce record)
- Parent liant : [solution-design-bmastudio-cockpit.md](_bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md) (Annexe A, l.162/168/192/193)
- Précédents : [arch-epic-boucle-outils-whitelist.md](_bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-boucle-outils-whitelist/arch-epic-boucle-outils-whitelist/arch-epic-boucle-outils-whitelist.md) (AD-9..AD-20) · [decision-record-compactage-contexte.md](_bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-compactage-contexte/decision-record-compactage-contexte/decision-record-compactage-contexte.md) (AD-21 — précédent de record + knobs)
- Bug : [bug-sigterm-handles-idles-sans-session-end.md](_bmad-output/backlog/bug-sigterm-handles-idles-sans-session-end.md) (id 11 — discipline SIGTERM appliquée aux tiers au point 1 ; le bug engine reste ouvert)
- Code : [bmad-engine/src/lib.rs](bmad-engine/src/lib.rs) (boucle E08, `shutdown`, `Configurer`) · [bmad-core/src/outils.rs](bmad-core/src/outils.rs) (whitelist cœur, plafonds) · [bmad-ui/src/pont.rs](bmad-ui/src/pont.rs) (surface d'approbation V8)
- Externes vérifiés ce run : [rmcp 3.17.0 — crates.io](https://crates.io/crates/rmcp) · [rust-sdk GitHub](https://github.com/modelcontextprotocol/rust-sdk) · [SearXNG Search API](https://docs.searxng.org/dev/search_api.html) · [SearXNG installation Docker](https://docs.searxng.org/admin/installation-docker.html) · [capture 403 format=json](https://gannet.dbhq.uk/searxng-search-api)