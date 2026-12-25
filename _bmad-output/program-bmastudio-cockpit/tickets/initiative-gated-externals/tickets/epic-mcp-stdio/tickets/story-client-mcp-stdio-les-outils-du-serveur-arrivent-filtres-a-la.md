---
id: 1
type: story
title: "Client MCP stdio : les outils du serveur arrivent filtrés à la session, le défaut se persiste"
parent: epic-mcp-stdio
covers: [E12-REQ-03, E12-REQ-04, E12-REQ-06]
invariants: [INV-1, INV-3]
context: [bmad-engine/src/lib.rs, bmad-engine/tests/integration.rs, Cargo.toml, bmad-core/src/ledger.rs]
after: []
refined: false
hitl: false
risk: medium
---

# Client MCP stdio : les outils du serveur arrivent filtrés à la session, le défaut se persiste

## Description

Côté moteur, la voie externe de P5 : un client MCP **stdio local uniquement** — crate **`rmcp`
3.17.0** déclaré dans `bmad-engine/Cargo.toml` avec `default-features = false, features = ["client",
"transport-child-process"]` (pas de machinerie serveur, pas de TLS ; exigence rustc ≥ 1.88 — locale
1.100.0 ; le reqwest 0.12 existant est conservé, aucune double version). Nouveau module
`bmad-engine/src/mcp.rs` ; le **point d'exécution reste UNIQUE** (AD-9/AD-11) : aucun autre chemin
n'atteint un serveur MCP ; parties pures (types de config, tokenization argv, validation) dans
`bmad-core`. Un `RegistreMcp` miroité depuis la config app tient : serveurs configurés, clients
vivants, compte de références par session, cache d'inventaire d'outils.

**Cycle de vie — deux modes, naissances et morts toutes sur geste** (AD-22 point 1) :
1. **Sonde bornée** : spawn → handshake MCP `initialize` → `list_all_tools()` → arrêt gracieux, bornée
   `BORNE_SONDE_MCP = 30 s` (PROPOSÉE — recalibrage pilote, discipline AD-10). Timeout ou échec →
   « Injoignable — vérifie la commande » (wording gelé, INV-2 : la sonde EST la preuve). Les outils
   découverts (nom, description, schéma tels que publiés par le serveur) sont mis en cache en config
   app (INV-3) — la publication au modèle n'exige jamais de respawn.
2. **Serveur de session** : un processus tiers naît au **PREMIER APPEL d'un de ses outils dans un tour
   lancé** ; spawn + initialize bornés par `BORNE_SONDE_MCP`, puis `call_tool` borné par
   `BORNE_APPEL_MCP = 120 s` (PROPOSÉE — même valeur que le timeout script AD-12). Le processus vit
   tant qu'au moins une session vivante le référence (compte de références). Morts autorisées :
   relâchement/fin de dernière session référenceuse, `Quitter`/shutdown (chemin `app_exit`), retrait
   explicite (après confirmation), `Annuler` en plein appel (kill, idiom AD-12/AD-15). **Zéro spawn au
   lancement de l'app** (INV-1) : le redémarrage ne fait que relire la config.

**Discipline SIGTERM + trace de clôture** (bug id 11 appliqué aux processus tiers) : arrêt gracieux =
SIGTERM → attente bornée `BORNE_ARRET_MCP = 2 s` → repli SIGKILL. **Toute clôture est tracée** :
JSONL `_bmad-output/mcp/serveurs.jsonl` (engine seul writer, idiome AD-4), kinds `spawn {serveur, pid,
origine: "sonde"|"session", commande}` et `stop {serveur, pid, raison: "sonde_ok"|"sonde_echec"|
"session_release"|"app_exit"|"retrait"|"annule"|"timeout"}`. Un processus tiers ne naît ni ne meurt
sans sa ligne.

**Outils MCP dans la boucle bornée** (AD-22 point 2) : publiés dans le `tools[]` des POST et
dispatchés depuis la boucle interne vers le point d'exécution unique — mêmes garde-fous E08, zéro
contournement. Nommage **`S__t`** (double underscore) ; noms cœurs (`read_file`, `glob`,
`write_artifact`, `run_script`, `update_state`) + `web_search` + `fetch_url` RÉSERVÉS ; collision =
refus typé `collision_nommage` À L'ASSEMBLAGE (serveur tracé, chips barrées tant que la collision
tient) ; dispatch `S__t` → (S, t) mécanique ; ledger : `tool_call.nom` namespaceé + `cible` serveur +
outil original. **Filtrage** : seuls les outils cochés de la sélection effective sont publiés AUSSI
bien qu'exécutables ; appel hors sélection = refus typé **`outil_non_selectionne`** au DISPATCH
(tracé, retourné au modèle comme résultat typé, jamais exécuté). **Specs publiées TELLES QUELLES**
(pas de crate validateur JSON Schema — le serveur valide ses propres arguments) ; bornes : arguments
≤ `PLAFOND_ARGUMENTS_OCTETS` (256 KiB cœur existant), résultat = extraction texte seule bornée
64 KiB avec marqueur de troncature, blocs non-texte ignorés avec note typée ; erreur d'arguments
serveur = `tool_result statut:erreur` typé, pas de crash.

**Persistance du défaut** (AD-22 point 3) : la config app existante
`$XDG_CONFIG_HOME/bma-studio/config.toml` (décision Gilles 2026-12-20 option A ; jamais `_bmad/`).
Par serveur : `nom`, `commande` (telle que saisie, tokenizée à l'usage), `outils_coches` (le défaut —
tous cochés à l'ajout), `outils_decouverts` (cache rafraîchi à chaque sonde). Syntaxe plate du parser
existant (`reglages.rs`) — la syntaxe exacte est laissée au build S2 dans cet idiome (non lieuse) ; la
sémantique lie. Miroir moteur : `EngineCommand::ConfigurerMcp` porte l'état MCP + recherche web
complet à chaque édition (discipline identité AD-21) ; le moteur ne lit JAMAIS la config lui-même
(AD-18/C-2 : l'UI possède la config). Précedence d'une session : override > défaut miroité > vide.
**Override ponctuel** : champ ADDITIF optionnel `OuvrirSession.selection_mcp: Option<SelectionMcp>`,
vit en MÉMOIRE, **jamais réécrit en config** — aucun chemin de code n'écrit la config depuis un
lancement : E12-REQ-04 tient structurellement. Les chips éditées en cours de session s'appliquent au
PROCHAIN appel interne (relecture à chaque assemblage, idiome AD-21), jamais rétroactivement (outil
désélecté en cours de tour = refus `outil_non_selectionne` typé, pas de silence).

**Garde-fou dur** (AD-22 point 4) : marquage aux DEUX endroits — (a) au fil envoyé (visible modèle) :
tout résultat d'outil externe part en message `role:"tool"` préfixé du marqueur déterministe
`[CONTENU EXTERNE NON FIABLE — source: <serveur>/<outil>] …` ; system prompt NON modifié. (b) au
ledger + événements (visible humain/UI) : `Details::ToolResult` gagne les champs additifs optionnels
`externe: Option<bool>` + `source: Option<String>` (serde default, AD-14) ; mêmes champs sur
`OutilTermine`/`OutilAppele` ; le contenu externe ne va pas plus loin au ledger que l'extrait borné
existant. **Taint du tour** via la surface d'approbation P4 existante : dès qu'un résultat externe
entre dans un tour (appel k), tout appel d'outil ULTÉRIEUR du MÊME tour est classé destructeur →
`ApprobationRequise { …, resume: "enchaînement après contenu externe non fiable : <source>" }`
(surface AD-13/V8, présente dans `pont.rs`) → attente annulable sans minuteur → décision par
`RepondreApprobation` existante → exécution ou refus typé au modèle. L'appel k et les antérieurs ne
sont pas concernés ; le taint se réinitialise à chaque tour utilisateur ; échanges en vol intacts
(AD-20). **Aucune surface neuve** — pas d'addendum Sally requis. Friction assumée (après un appel
externe, chaque appel ultérieur du tour demande un clic — borné AD-10 ≤ 16/tour) ; échappatoire
documentée : si friction intolérable en usage réel, Gilles peut rouvrir le débat — resserrement par
décision produit explicite uniquement.

**argv JAMAIS shell** (AD-12 étendue) : la commande saisie est tokenizée en tableau d'argv
(découpage type shell-words, expansion du `~` initial uniquement), jamais passée à un shell (pas de
`sh -c`) ; l'argv validé est logué en texte joiné (`spawn.commande`).

Lane `bmad-engine/src/lib.rs` — mêmes lane que la boucle E08, le gestionnaire E09 et le compactage
E11 ; série avec E13 (voie partagée).

## Requirements

- **E12-REQ-03 — Sélection d'outils par session :** des chips cochables par serveur shall exposer à
  la session uniquement les outils cochés (décoché = barré) — jamais tout-en-um ; l'ensemble filtré
  atteint la boucle bornée du moteur (E08) : mêmes garde-fous, même whitelist élargie par la révision
  Annexe A du run arch.
- **E12-REQ-04 — Défaut persistant :** la sélection cochée shall devenir le défaut des prochaines
  sessions (persistée, survit au redémarrage) ; un override ponctuel au lancement de session shall ne
  jamais réécrire le défaut.
- **E12-REQ-06 — Garde-fou dur :** les résultats d'outils MCP (contenu externe) shall être marqués
  non fiables et jamais déclencher un enchaînement d'outils sans confirmation utilisateur — le
  mécanisme exact (marquage à l'assemblage, surface de confirmation : approbation P4 ou neuve) est
  tranché par le contrat du run arch.

## Invariants & Boundaries

- Binding invariants : `INV-1` — zéro processus tiers ni appel modèle hors geste explicite (spawn
  suivi d'un geste : ajout, sélection devenue défaut ; override = geste) ; `INV-3` — config app sur
  disque pour serveurs et défauts, ledger JSONL garde les appels avec résultats externes marqués,
  rien n'est réécrit ni purgé.
- Must not change : la boucle bornée E08 garde ses garde-fous durs (pas d'outil shell générique,
  écriture confinée à la racine projet, sortie destructrice derrière bouton explicite) — les outils
  MCP passent par elle, ils ne la contournent pas. Le system prompt n'est pas modifié par le
  marquage (assemblage inchangé). AD-20 inchangé : les résultats MCP entrent au fil et comptent au
  budget ; AD-10 : ≤ 16 appels/tour couvre les appels MCP.
- Non-goal : transport MCP distant, auth, marketplace (spec gelé) ; install de paquets depuis l'app ;
  surface UI (S2) ; mesure du seuil ~10 (S3) ; fermer le bug id 11 engine (ouvert séparément).

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| [E12-REQ-03] | Faux serveur stdio (fixture au choix du build : serveur Python stdio via `uv` ou `@modelcontextprotocol/server-everything`) ; sélection effective partielle | Spawn → `initialize` → `list_all_tools()` → arrêt gracieux tracés (`serveurs.jsonl` complet) ; seuls les outils cochés publiés AUSSI qu'exécutables ; appel hors sélection = refus typé `outil_non_selectionne` tracé (tool_call + tool_result), retourné au modèle, jamais exécuté | Matrice d'intégration étendue (harnais stub existant) |
| [E12-REQ-03] | Deux serveurs exposant le même nom d'outil, ou un nom cœur réservé | Refus typé `collision_nommage` À L'ASSEMBLAGE, serveur fautif tracé, chips barrées tant que la collision tient — jamais d'ombre silencieuse | Négatif testé |
| [E12-REQ-04] | Défaut écrit en config app ; relecture disque simulée (redémarrage) ; override ponctuel via `OuvrirSession.selection_mcp` | Défaut survit à la relecture (relu du disque, zéro spawn) ; l'override vit en mémoire et n'est JAMAIS réécrit en config — test de non-réécriture par relecture disque (aucun chemin de code n'écrit la config depuis un lancement) | Test de non-réécriture + relecture |
| [E12-REQ-06] | Résultat d'outil externe entrant dans un tour (appel k), puis appel d'outil ultérieur du même tour | `ApprobationRequise { resume: "enchaînement après contenu externe non fiable : <source>" }` — attente annulable, décision par `RepondreApprobation` → exécution ou refus typé ; appel k et antérieurs non concernés ; taint réinitialisé à chaque tour utilisateur ; message `role:"tool"` préfixé `[CONTENU EXTERNE NON FIABLE — source: …]` ; ledger/événements `externe` + `source` (additifs AD-14) | Matrice d'intégration étendue |
| Bornes & SIGTERM | Arguments > 256 KiB ; résultat texte > 64 KiB ; blocs non-texte ; erreur d'arguments serveur ; arrêt demandé | Arguments bornés 256 KiB ; extraction texte seule ≤ 64 KiB avec marqueur de troncature ; blocs non-texte ignorés avec note typée ; erreur serveur = `tool_result statut:erreur` typé, pas de crash ; arrêt = SIGTERM → attente bornée 2 s → repli SIGKILL, clôture tracée `stop{raison}` | Tests dédiés |
| Régression | Tours outillés cœur E08/E09/E11 inchangés | Suite existante verte, zéro warning | `cargo test --workspace` |

- Zéro spawn silencieux : ajouter/lister/tester est local ; zéro spawn au lancement de l'app ; zéro
  requête modèle hors geste (INV-1).
- `cargo test --workspace` vert, zéro warning ; aucun changement UI (S2 le prouve visuellement).
- Raffinage : livré 2026-12-25 (Sofia) — contrat AD-22 [ADOPTED] replié mot pour mot ; ce draft passe
  `refined: true` sur approbation Gilles (pattern E11).

Verify : `cargo test -p bmad-engine` vert (baseline intacte + nouveaux cas) ; `cargo build --workspace`
propre zéro warning ; revues thorough step-04 épinglées.

## References

- parent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-gated-externals/tickets/epic-mcp-stdio/epic-mcp-stdio.md, Requirements E12-REQ-03..06 + Done when
- contrat — AD-22 livrée [ADOPTED] Gilles 2026-12-25 : _bmad-output/program-bmastudio-cockpit/tickets/initiative-gated-externals/tickets/epic-mcp-stdio/decision-record-externals-p5/decision-record-externals-p5.md (points 1–4 — rmcp 3.17.0 `client` + `transport-child-process`, cycle de vie sonde/serveur de session bornés, SIGTERM tracé `serveurs.jsonl`, namespace `S__t` + `collision_nommage`, filtrage `outil_non_selectionne` au dispatch, specs telles quelles + bornes 256/64 KiB, marquage non fiable aux deux endroits + taint du tour via `ApprobationRequise` AD-13, persistance config app + `ConfigurerMcp` + override `OuvrirSession.selection_mcp`, argv jamais shell)
- precedent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-boucle-outils-whitelist/arch-epic-boucle-outils-whitelist/arch-epic-boucle-outils-whitelist.md (AD-9..AD-20 — seam unique, surface d'approbation AD-13, plafonds AD-12, variants additifs AD-14)
- precedent — _bmad-output/backlog/bug-sigterm-handles-idles-sans-session-end.md (id 11 — discipline SIGTERM sur processus gérés ; le bug engine reste ouvert séparément)
- contract — _bmad-output/prototypes/bmad-studio-native/mcp-settings-spec.md (GELÉ — wording « Injoignable — vérifie la commande », chips cochables, défaut persisté, override sans réécriture, stdio local seul)

## Notes

- Raffinage livré 2026-12-25 (Sofia) : critères et verify repliés sur AD-22 [ADOPTED] — mécanismes
  déterministes et testables, zéro dépendance du bon comportement du modèle. Le COMPORTEMENT
  observable reste contracté ici ; l'algorithme vit au decision-record.
- Note: bornes PROPOSÉES (sonde 30 s, appel 120 s, arrêt 2 s) — recalibrage sur les mesures réelles
  du pilote (discipline AD-10, même discipline que le facteur AD-21).
- Note: bug id 11 (SIGTERM engine) reste ouvert séparément — AD-22 applique sa leçon aux processus
  MCP, ne le ferme pas.
- Note: syntaxe plate exacte de la config laissée au build dans l'idiome du parser existant
  (`reglages.rs`) — non lieuse (AD-22 point 3) ; la sémantique par serveur lie.