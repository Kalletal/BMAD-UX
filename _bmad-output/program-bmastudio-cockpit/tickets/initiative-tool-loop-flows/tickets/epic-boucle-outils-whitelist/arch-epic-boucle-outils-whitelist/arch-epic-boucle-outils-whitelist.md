---
title: "Boucle d'outils (E08) et contrats moteur du gestionnaire N sessions (E09) — seams de dispatch, garde-fous, événements/ledger, robustesse"
template: arch-epic
version: 1.0.0
category: delivery
status: final
created: 2026-12-22
updated: 2026-12-22
sources:
  - ../epic-boucle-outils-whitelist.md                                                        # E08 — épopée porte (boucle + garde-fous + robustesse rétro E06)
  - ../../epic-gestionnaire-sessions-annulation/epic-gestionnaire-sessions-annulation.md      # E09 — contrats moteur partagés (mêmes lanes, décisions communes)
  - ../../../initiative-tool-loop-flows.md                                                    # initiative INIT-04 — Boundaries, touch points, Décisions 2026-12-22
  - ../../../../program-bmastudio-cockpit.md                                                  # programme — INV-1/2/3, Done when INIT-04, okrs: []
  - ../../../../../../solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md  # Annexe A cœur (whitelist), Operational and security posture, flux exécution, Rollout P4
  - ../../../../initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/epic-chat-streaming-fenetre-retrospective.md  # AE-3, AE-4, EC-1(+AE-5/VF-8), VF-1/2→AI-9, AI-6
  - ../../../../initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/arch-epic-chat-moteur-texte/arch-epic-chat-moteur-texte.md  # AD-1..AD-8 — seams réutilisés, lecture seule
companions: []
---

# Boucle d'outils P4 (E08) et contrats moteur du gestionnaire (E09) — conception technique contre le code vivant

Conception technique de l'épopée [epic-boucle-outils-whitelist](../epic-boucle-outils-whitelist.md) (**E08**, principale) **et des contrats moteur de son épopée sœur** [epic-gestionnaire-sessions-annulation](../../epic-gestionnaire-sessions-annulation/epic-gestionnaire-sessions-annulation.md) (**E09**) — mêmes lanes (`bmad-engine/src/lib.rs`, `bmad-core`, glu `bmad-ui`), décisions partagées, chaîne sérielle E08 → E09 → E10 (Decision: 2026-12-22 de l'initiative). Ce doc fixe les contrats que les stories des deux épopées consomment : seam de dispatch d'outils, point d'application des garde-fous, payloads d'événements + lignes ledger, machine à états du gestionnaire, glu testable, budget sous outils. La généralisation **UI** d'E09 (`EtatSessions` à N, dots multiples, annulation croisée) reste au raffinage d'E09 — ce doc pose les garanties moteur sur lesquelles elle appuie.

**Statut de ce doc : toutes les décisions `AD-9`…`AD-20` sont `[ADOPTED]` — validées Gilles le 2026-12-22 (« Je valide »), sans modification.** Le [doc E06](../../../../initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/arch-epic-chat-moteur-texte/arch-epic-chat-moteur-texte.md) (AD-1..AD-8 actés) reste la référence des seams réutilisés. Numérotation continue au-dessus du plus haut `AD-n` des siblings (AD-8). Les questions produit/UX (surface chat/outils) restent en Open questions — c'est le run Sally (`ux-epic`), jamais décidé ici. Ce doc ne réécrit aucune épopée ; les périmètres cités sont ceux des tickets, verbatim.

Code vivant inspecté le 2026-12-22 au HEAD `eeb0d25` (arbre propre) ; les bugs rétro clos depuis la rétro E06 sont vérifiés présents dans le code : AE-1 (`ac21cf3`, historique assistant poussé — `bmad-engine/src/lib.rs:863-872`), AE-2 (`cf7f913`, shutdown borné — `lib.rs:56-60`, `424-460`).

## Table of Contents

- [Context and inherited spine](#context-and-inherited-spine)
- [Codebase grounding](#codebase-grounding)
- [Story seam contracts](#story-seam-contracts)
- [Data schema and migrations](#data-schema-and-migrations)
- [Component and state flows](#component-and-state-flows)
- [AI and probabilistic boundaries](#ai-and-probabilistic-boundaries)
- [Invariants and decisions](#invariants-and-decisions)
- [Stack](#stack)
- [Spine impact and deferred](#spine-impact-and-deferred)
- [Open questions](#open-questions)

## Context and inherited spine

**Conteneurs.** Epic E08 `epic-boucle-outils-whitelist` (capacité **INIT-04** du programme, risque high) + contrats moteur d'E09 `epic-gestionnaire-sessions-annulation` (risque medium, `after: [epic-boucle-outils-whitelist]`). Done when du programme, INIT-04 : « un skill exécute ses scripts et écrit ses artefacts dans `_bmad-output/`, vus live par le watch ». Pas d'OKR numérique en source (`okrs: []` aux trois niveaux) — les critères de sortie P4 du solution-design v2.0.0 tiennent lieu de cibles, comme au doc E06.

**Contrats hérités (binding, verbatim).**

| Réf | Contrainte | Source |
|---|---|---|
| INV-1 | Zéro token involontaire : aucun appel modèle ni appel d'outil sans action explicite ; l'exécution vit derrière « Parler à X ». | programme + solution-design v2.0.0 |
| INV-2 | Jamais de faux vert : « en cours » exige une preuve (handle moteur ouverte) ; sinon « —/offline ». | programme + EXPERIENCE.md v2 |
| INV-3 | Le filesystem est la base de données : ledgers et artefacts écrits directement sur disque (`_bmad-output/`), jamais dans un store interne. | programme + solution-design v2.0.0 |
| AD-1..AD-8 (doc E06) | Frontière de crates (core purs / engine exécute / UI rend) ; runtime tokio current-thread + mpsc std ; sémantique SSE (usage inclus, idle 30 s par frame, zéro retry) ; ledger un fichier par session engine-seul-writer ; vivacité = handle ; estimation gouverne / usage dit vrai ; gate capacité déterministe ; multimodal différé. | [arch-epic-chat-moteur-texte.md](../../../../initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/arch-epic-chat-moteur-texte/arch-epic-chat-moteur-texte.md) — réutilisés **lecture seule**, aucun AD de ce doc ne les contredit (vérification ci-dessous) |

**Pas d'arch-spine parent** (second arch-epic du repo) : le solution-design v2.0.0 reste le doc parent liant — Annexe A cœur (whitelist P4), « Operational and security posture » (garde-fous durs, « Every command leaves as text »), « flux exécution d'un agent », Rollout P4. Ce doc n'introduit aucune contradiction avec ce parent (contrôle AD par AD en [Invariants and decisions](#invariants-and-decisions)).

**Bornes numériques** (le programme n'a pas d'OKR numérique) : timeout serveur `timeout_s` (30 s, config Réglages) · idle 30 s par frame (AD-3) · budget de contexte **16 384** tokens — constante conservée par la décision du spike chiffrage (2026-12-22), `budget_calibre = 16384` côté config app pour le « · X % du contexte » (E10) · gate capacité ≥ 32k tokens utiles (AD-7) · **nouvelles bornes proposées par ce doc** : appels d'outils par tour (AD-10), timeouts et gardes de taille d'outils (AD-12) — toutes des propositions à recaler, jamais des mesures.

**Périmètre garanti par les tickets** (verbatim des Done when E08) : boucle bornée prouvée par tests (hors whitelist = refus typé tracé au ledger, jamais exécuté) · `run_script` = `uv run` sur scripts whitelistés à arguments validés par schéma · sortie destructrice derrière bouton explicite · flux pilote bout en bout vu live par le watch (snapshot vN+1) · robustesse rétro E06 livrée et testée (AE-3, AE-4, EC-1, AI-9) · revue visuelle AGENTS.md.

## Codebase grounding

Modules vivants inspectés le 2026-12-22 (HEAD `eeb0d25`) sur quoi E08/E09 bâtit :

| Module / fichier | État livré (ancres vérifiées) | Ce qu'E08/E09 en réutilise |
|---|---|---|
| `bmad-engine/src/lib.rs` | `tour()` (l.685) : un POST SSE par appel, `select!` biased annulation/flux, règle d'or (partiel écrit à abort/erreur). `preparer_envoi` (l.511) : handle né au premier envoi, `message{user}`, tour/tentative. `Registre` (l.254) : `sessions`/`attente` **déjà indexés par clé** (`HashMap<String, …>`) — « principale » n'est qu'une clé d'UI. `shutdown` (l.424) : drain sériel, `arret_app`, attente bornée `BORNE_ACQUIT_SHUTDOWN` 1 s/session (l.60). `acquitter_annulation` (l.946) : marqueur `user`/`app_exit`. AE-1 clos (l.863-872), AE-2 clos (l.56-60, 424-460). | Le tour comme unité d'exécution ; le registre clé-é comme socle N-sessions ; les chemins terminaux (echouer/acquitter) étendus aux outils sans réécriture. |
| Trouvés rétro encore vivants | **AE-3** : l'attente est consommée avant d'ouvrir le writer (`remove(session)?`, l.542) ; l'échec émet `TourErreur{ledger_inaccessible}` (l.570) puis `return None` — session morte à vie. **AE-4** : `requete.send().await` (l.745) sans enveloppe timeout ni `select!` annulation — seul `connect_timeout` couvre l'établissement TCP. **EC-1/VF-8** : prologue `annulation.send(false)` + `subscribe()` (l.709-710) — une `Annuler` traitée avant le premier poll est écrasée. | Portés par AD-15/AD-16/AD-17 (fix now de la rétro, Done when E08). |
| `bmad-core/src/wire.rs` | Livré par E07 : `ToolSpecWire` (l.135), `ToolCallDeltaWire` (l.162), `ToolCallAccumule` (l.183), `fusionner_tool_calls` pure (l.192) — fusion par index, tests fixtures. `DeltaFlux.tool_calls` additif (`serde(default)`, l.118-127). **`RequeteTour` (l.41) ne porte PAS `tools`** — le chat E06 n'envoie jamais la clé. `RequeteGate.avec_tools` prouve la discipline additive (`skip_serializing_if`). | Les types wire tels quels ; l'ajout `tools` optionnel à `RequeteTour` reproduit la discipline additive déjà testée (chat inchangé au byte près quand absent). |
| `bmad-core/src/ledger.rs` | `Details` taggué `kind` snake_case (l.39) : `session_start`, `message`, `turn_done`, `turn_abort`, `turn_error`, `session_end`. Readers défensifs : `resume_session` ignore les kinds inconnus (l.173), `relire_fil` ne rend que `message` (l.226), `charger_historique` (lib.rs:462) idem. Envelope `v:1` (l.18). | Ajouter des kinds outils = additif pur : aucun reader E06 ne casse (vérifié ligne à ligne). |
| `bmad-engine/src/gate.rs` | `tour_unique` : surface client « appel unique » ; sémantique AD-3 dupiquée volontairement (« la frontière est dure »). En-tête : « la consolidation naturelle viendra avec la boucle tool-calling P4 (consigné, pas fait ici) ». Le gate n'exécute JAMAIS d'outil (probes = inspection de schéma). | Ce doc **respecte cette note** : aucune consolidation forcée du transport en P4 (coût/risque sans gain contrat) — le gate garde sa duplicité testée. |
| `bmad-ui/src/main.rs` | Glu E06 non testée (VF-1) : spawn moteur au boot (l.269-280), thread de réveil (l.351-362), pompage événements → `chat::appliquer` + `rail::mapping_evenement_vivante`/`predicat_rescan` (l.642-673), rescan ledgers (l.688-695), dispatch gestes → commandes (l.968-1095 : bulle utilisateur poussée au geste, `ArretEnCours` au clic Arrêter), `Drop` → `Quitter` + acquit 3 s (l.1112-1120). | Extraite en module testable par AD-19 (AI-9) — la glu devient la frontière testée, pas une surface captures-seules. |
| `bmad-ui/src/chat.rs` | `SESSION_CLE = "principale"` (l.20) ; `Phase` {Repos, Attente, Streaming, ArretEnCours} (l.125) ; `appliquer` pur avec garde `_ => {}` sur événements inconnus (l.292-347) — **ajouter des variants moteur ne casse pas la consommation courante** ; `est_tokens` dupliqué (l.241, AGG-5/AI-7 déferré) ; `micro_caption` gated par `budget_calibre` (l.251). | Les nouveaux événements d'outils sont ignorés par `appliquer` jusqu'au contrat Sally — testé, pas supposé. |
| `bmad-ui/src/rail.rs` | `EtatSessions.vivante: Option<String>` (l.840) — mono-session ; `mapping_evenement_vivante` (l.2133) et `predicat_rescan` (l.2152, seulement `TourFini`/`SessionCreee` — VF-9/AI-6) ; `dispatch_clic_ligne` (l.2165). | E09 généralise ce fichier (lane dédiée) ; AD-18 garantit le côté moteur, AD-19 porte le one-liner AI-6 dans la glu extraite. |
| Tests existants | `bmad-engine/tests/integration.rs` : harnais stub SSE `TcpListener` + matrice 22 tests (nominal+usage, deux tours même handle, annulation plein flux, timeout frame, erreur milieu flux, HTTP≠200, réessayer, 5 shutdowns, boot zéro requête, reprise×3…). `bmad-engine/tests/gate.rs` : harnais stub + `frames_tool_call_conforme`. `bmad-core/tests/` : fixtures corpus, ledger réel, isolation. | La matrice E08 étend ce harnais (stub qui renvoie des `tool_calls`, scripts factices sous racine temp) ; aucun nouveau harnais à inventer. |
| Surface scripts (Annexe A) | `_bmad/scripts/*.py` : 11 scripts (resolve_config, resolve_customization, knowledge, list_templates, render_skill, roster, frontmatter, detect_env, setup_check, bmod_utils, config_utils). `_bmad/method/scripts/` : tickets.py (sous-commandes lecture : next/status/trace/find/body/pull ; mutation : mark/move/add/note/mirror), spec_lint.py, frontmatter.py. `.agents/skills/<skill>/scripts/*.py` : scripts de modules (ex. bmad/scripts ×17 dont setup.py/migrate_v6.py — mutateurs, bmad-retrospective/scripts/git_evidence.py). | La whitelist `run_script` se construit sur ces trois racines ; l'audit lecture-écriture par script est une tâche de build (AD-12), verdict consigné. |

## Story seam contracts

**Le contrat canonique reste l'API Rust publique de `bmad-engine`** — pas de `contract.yaml` : les contrats sont des enums typés intra-process consommés par `bmad-ui` dans le même workspace (précédent explicite du doc E06, « Story seam contracts »). Les ajouts ci-dessous sont tous **additifs** — les variantes/kinds inconnus sont ignorés par les consommateurs existants (garde `_ => {}` de `chat::appliquer`, parse défensif du ledger).

### Ajouts `EngineCommand` (UI → moteur)

| Variante | Payload | Sémantique |
|---|---|---|
| `RepondreApprobation` | `session`, `approbation: String` (id émis par `ApprobationRequise`), `decision: bool` | La décision explicite de Gilles sur une sortie destructrice (AD-13). Aucune autre commande ne porte d'intention d'outil — invariant gardé par test (AD-11). |

Aucune variante de commande ne transporte un appel d'outil ni un texte de commande : les outils ne naissent que de la sortie du modèle **dans un tour lancé par geste** (INV-1 + « every command leaves as text »).

### Ajouts `EngineEvent` (moteur → UI)

| Variante | Payload | Consommé par |
|---|---|---|
| `OutilAppele` | `session`, `tour`, `appel: u32`, `nom`, `cible` (chemin ou argv textuel, une ligne) | Trace d'activité ; la barre de statut peut compter — le rendu bulles/chips est le run Sally (Open questions) ; `chat::appliquer` l'ignore pour l'instant (testé). |
| `OutilTermine` | `session`, `tour`, `appel`, `nom`, `statut` (`ok`/`refus_garde_fou`/`refus_utilisateur`/`erreur`/`timeout`), `extrait` (borne, une ligne) | Idem — la preuve minimale P4 reste le watch (snapshot vN+1, Done when E08). |
| `ApprobationRequise` | `session`, `tour`, `appel`, `nom`, `cible`, `resume` (tout en texte) | Le bouton explicite (surface = Sally) ; le tour attend, annulable (AD-13/AD-15). |

`Phase` du chat **inchangée en P4** (Repos/Attente/Streaming/ArretEnCours) : l'activité d'outils vit dans les événements, pas dans la machine à états UI — tant que le contrat Sally n'existe pas, inventer une phase serait spéculer sur la surface. Côté moteur, un tour en attente d'approbation détient son handle et son `verrou_tour` : la vivacité affichée reste honnête (INV-2/AD-5).

### Seam `bmad-core/src/outils.rs` (nouveau module PUR)

- La whitelist des 4 outils d'Annexe A cœur en `ToolSpecWire` (specs + schémas JSON publiés au modèle).
- Les validations pures : confinement de chemin (racine projet, `_bmad-output/**` pour l'écriture), appariement à la whitelist de scripts, structs d'arguments typées (`serde`, champs inconnus refusés) + garde-fous (extensions, sous-commandes tickets.py lecture seules).
- Sortie : `Result<ArgumentsValidees, RefusOutil>` avec codes typés citables (`hors_racine`, `hors_whitelist_ecriture`, `schema_invalide`, `script_non_whiteliste`, `mutation_interdite`, `trop_gros`, …). Zéro I/O d'écriture (règle dure du core, AD-1) ; matrice de refus testée sur fixtures.

### Côté `bmad-engine`

- Module `outils` : le SEUL point d'exécution (AD-11) — lecture/écriture fs bornées, spawn `uv run` async, chemin d'approbation ; atteint uniquement depuis la boucle de dispatch de `tour()`.
- `RequeteTour` gagne `tools: Option<Vec<ToolSpecWire>>` en `skip_serializing_if` — requête chat byte-identique quand absente (discipline additive E07, test de non-régression à porter).
- `OptionsMoteur` gagne les surcharges de test des nouvelles bornes (appels/tour, timeout script) — idiom `idle_par_frame` existant.

## Data schema and migrations

### Lignes ledger d'activité d'outils (kinds ajoutés, `v:1` conservé)

Deux kinds nouveaux dans `Details` (vocabulaire ledger en snake_case anglais, comme `session_start`/`turn_done` — les noms d'outils restent ceux d'Annexe A) :

| `kind` | Champs | Écrit quand |
|---|---|---|
| `tool_call` | `tour`, `appel`, `tentative?`, `id?` (tool_call_id serveur), `nom`, `cible` (chemin canonique ou argv textuel), `octets?` (arguments validés, taille — jamais le contenu d'artefact) | Chaque appel d'outil soumis au dispatch, avant exécution — y compris les appels refusés par les garde-fous : le couple `tool_call` + `tool_result` trace le refus, la corrélation `{tour, appel}` tient pour tout appel soumis. |
| `tool_result` | `tour`, `appel`, `tentative?`, `nom`, `statut` (`ok`/`refus_garde_fou`/`refus_utilisateur`/`erreur`/`timeout`), `cause?` (code citable), `octets` (sortie retenue), `extrait?` (une ligne bornée) | Après exécution, refus ou décision d'approbation — la trace complète d'un appel = ses deux lignes. |

Corrélation : session = le fichier ; `tour` = tour utilisateur (inchangé par « Réessayer ») ; `appel` = compteur croissant dans le tour, à travers les tentatives ; `tentative` regroupe par essai. Relecture honnête (INV-3) : `resume_session`, `relire_fil` et `charger_historique` ignorent déjà les kinds inconnus (vérifié ledger.rs:173/226, lib.rs:462) — **aucun reader E06 ne casse** ; la relecture structurée de l'activité outil (bulles/chips) appartient au contrat Sally, la relecture brute (`cat` + jq) fait foi en P4.

Règles de contenu : le contenu `write_artifact` **jamais au ledger** (l'artefact sur disque est la preuve — la ligne porte cible + octets) ; argv validé logué en texte joiné (citability « every command leaves as text ») ; bornes d'extrait conformes AD-12.

### `turn_done` enrichi (champ optionnel ajouté)

`appels: u32` optionnel (nombre d'appels modèle internes du tour) + `usage` = **somme** des usages de chaque appel interne (coût honnête : chaque POST renvoie son prompt). `ttft_ms` = premier token du tour (premier appel interne inclus) ; `tok_s` = completion cumulée ÷ durée totale du tour. Le compteur UI garde la quantité « completion seule » (décision E06 registée n°3) — la somme ne change pas cette sémantique.

### Migrations

Aucune. `v:1` tient : kinds et champs ajoutés sont optionnels ou ignorés défensivement par tous les readers existants. Pas de rotation ni purge en P4 (INV-3, confirmé E09). La trajectoire v2 multimodale (AD-8) reste indemne.

## Component and state flows

### Un tour porteur d'outils (nominal + chemins d'échec)

```mermaid
sequenceDiagram
    participant UI as bmad-ui (frame)
    participant M as bmad-engine — tour()
    participant O as bmad-engine — module outils (AD-11)
    participant LS as LM Studio (LAN)
    participant L as ledger JSONL
    UI->>M: Envoyer{text} — geste explicite (INV-1)
    M->>L: message{role:user} (+ session_start si 1er envoi)
    loop boucle interne bornée ≤ BORNE_APPELS_OUTILS (AD-10)
        M->>LS: POST /v1/chat/completions (SSE, tools[] whitelist)
        Note over M,LS: connexion bornée timeout_s + annulable (AD-16) ; idle 30 s par frame (AD-3) ; budget gate sur le fil complet (AD-20)
        LS-->>M: delta.content → Delta (règle d'or) + delta.tool_calls fusionnés (E07)
        alt tool_calls présents
            M->>O: valider (confinement + schéma + whitelist, AD-11/AD-12)
            M->>L: tool_call{tour,appel,nom,cible}
            alt destructeur (AD-13)
                M-->>UI: ApprobationRequise — le tour attend, annulable
                UI->>M: RepondreApprobation{decision}
            end
            O-->>M: résultat ou refus typé (jamais exécuté si refus)
            M->>L: tool_result{statut,cause?,octets}
            M->>M: ajouter role:"tool" (tool_call_id) au fil
        else texte final sans tool_calls
            M->>L: message{assistant} + turn_done{usage cumulé, appels}
            M-->>UI: TourFini
        end
    end
    Note over M,L: arrêts typés : limite_outils (AD-10) · budget (AD-20) · Annuler à tout pas (AD-15, règle d'or : partiel jamais perdu) · erreur transport (AD-3)
```

La preuve bout-en-bout P4 découle de là sans câblage neuf : `write_artifact` écrit sous `_bmad-output/**`, que le watch existant observe déjà (spawn sur `root/_bmad-output`, main.rs:255-259) — l'artefact écrit déclenche le snapshot vN+1, la barre de statut et Documents répondent (Done when E08 / INIT-04).

Exécution des appels **séquentielle dans l'ordre de venue** (déterminisme du ledger, pas de contention fs/process) — les appels parallèles d'une même réponse modèle sont exécutés un à un. Refus de garde-fou et refus utilisateur retournent au modèle comme résultat d'outil typé : le modèle peut corriger (chemin, arguments) ; la borne AD-10 coupe l'entêtement. Chaque pas de la boucle (flux, exécution de script, attente d'approbation) fait un `select!` sur le signal d'annulation du tour (AD-15).

### Annulation par tour — EC-1/VF-8 réglés par construction (AD-15)

Aujourd'hui : `Annuler` pose `true` sur un watch de session ; le prologue de `tour()` fait `send(false)` puis `subscribe()` (lib.rs:709-710) — une `Annuler` traitée avant le premier poll de la tâche est écrasée (EC-1), et le chemin « Annuler sur session vivante sans tour » n'est exercé nulle part (VF-8). Demain : `boucle_commandes` crée un watch **frais par tour** au spawn ; la session porte l'émetteur du tour courant ; `Annuler` le pose (pas de tour = pas d'émetteur = no-op honnête) ; plus aucun `send(false)` nulle part. `shutdown` et `relacher_ancien` (Q1a) passent par le même émetteur + marqueur `arret_app` inchangé. L'acquit (`TourAnnule`, partiel, `turn_abort`) garde sa sémantique AD-3 exactement.

### Phase connexion bornée et annulable — AE-4 (AD-16)

`requete.send().await` (lib.rs:745) est enveloppé dans `tokio::time::timeout(timeout_s, …)` **et** un `select!` avec l'annulation du tour — à chaque appel interne, pas seulement au premier. Timeout → `CauseEchec::Timeout` (wording figé « Pas de réponse du serveur depuis 30 s » déjà testé des deux côtés). Annulation avant en-têtes → `acquitter_annulation` avec partiel vide (`turn_abort`, `texte_recu: 0` — honnête). Les quatre branches d'échec sans test (VF-3 : `budget`, `modele_non_choisi`, `ledger_inaccessible`, timeout connexion) rejoignent la matrice d'intégration via le stub existant (stub « en-têtes lents » pour le timeout).

### Session réutilisable après `ledger_inaccessible` — AE-3/VF-10 (AD-17)

Aujourd'hui : l'attente est consommée (`remove(session)?`, lib.rs:542) avant d'ouvrir le writer ; l'échec émet `TourErreur{ledger_inaccessible}` (lib.rs:570) et l'attente est perdue — tout `Envoyer` suivant meurt en silence (AE-3, re-vérifié). Demain : l'échec d'ouverture **réinjecte l'attente** ; `AttenteSession` porte le texte en attente (`texte_en_attente`) pour que « Réessayer » (même tour) réessaie l'ouverture puis écrive le message — la session n'est plus morte à vie. Tests : échec → retry succès, échec → retry échec (répétable), reprise sur fichier absent/corrompu (le repli `unwrap_or_default`, lib.rs:548, exercé — VF-10).

### Gestionnaire N sessions — garanties posées en E08, généralisation en E09 (AD-18)

Le `Registre` est déjà indexé par clé (lib.rs:254) — E08 construit **sans état global de session courante** (invariant vérifié sur le code vivant) : chaque tour = tâche autonome avec son watch (AD-15), son `verrou_tour`, son historique, son ledger. `Vivacite{sessions}` reste la seule source INV-2 (AD-5). `shutdown` reste sériel borné (`BORNE_ACQUIT_SHUTDOWN` par session — pire cas N × 1 s documenté lib.rs:56-60). E09 hérite : généralisation UI (`EtatSessions.vivante: Option<String>` → N, rail.rs:840 ; mapping/rescan par clé), démo concurrence (deux sessions live, annulation croisée). Le runtime current-thread sérialise les portions CPU ; l'inférence et les scripts attendent en I/O sans bloquer le runtime → concurrence réelle, débit mesuré au gate P6 (jamais promis en P4).

## AI and probabilistic boundaries

**Déterministe vs probabiliste, étendu aux outils** (posture solution-design appliquée) :

| Composant | Nature | Garde-fou |
|---|---|---|
| Validation, confinement, whitelist, schémas, budget, ledger, approbation | Déterministe | Module `outils` unique (AD-11) ; matrice de refus testée sur fixtures ; refus typés jamais silencieux ; l'UI ne devine jamais (INV-2). |
| Génération du modèle (texte + choix d'appeler un outil + arguments) | Probabiliste | Bornée derrière INV-1 (geste explicite), annulable à tout pas (AD-15), borne d'appels par tour (AD-10), budget par appel interne (AD-20), exécution uniquement dans la whitelist (AD-12), sortie destructrice derrière bouton (AD-13). |

**Table de permission des outils** (Annexe A cœur, traduite en contrat — empêche l'escalade par injection indirecte : le modèle ne propose que des arguments structurés, jamais des chemins ni des commandes libres hors garde) :

| Outil | Data scope | Side effects | Vérification (pure, AD-11/12) | Approbation / idempotence |
|---|---|---|---|---|
| `read_file` | Racine projet (`.agents/`, `_bmad/`, `_bmad-output/**`, docs), garde 256 KiB proposé | Aucun (lecture) | Confinement canonique racine + taille bornée | Aucune — idempotent |
| `glob` | Racine projet, plafond 500 entrées proposé | Aucun (lecture) | Confinement canonique racine | Aucune — idempotent |
| `write_artifact` | `_bmad-output/**` uniquement | Écriture fichier | Confinement racine + préfixe `_bmad-output/` obligatoire | Fichier neuf : aucune. Écrasement existant : `ApprobationRequise` (AD-13) |
| `run_script` | Scripts whitelistés LECTURE des 3 racines, `uv run`, argv array | Spawn de processus | Schéma d'arguments + whitelist exacte + audit lecture-écriture consigné + sous-commandes tickets.py lecture seules | Aucune (périmètre lecture) — toute mutation par ce chemin = refus `mutation_interdite` |
| `update_state` | Chemins tickets whitelistés, via `tickets.py mark` médiatisé par le moteur | Mutation ticket tree | Schéma (dossier, id, état) + whitelist chemins | Toujours : `ApprobationRequise` (AD-13) |

**Interrupteurs durs (circuit breakers)** : appels d'outils par tour ≤ borne (AD-10) · budget 16 384 vérifié à chaque appel interne sur le fil complet (AD-6/AD-20) · timeout script + plafonds de sortie + gardes de taille (AD-12) · connexion `timeout_s` + idle 30 s par frame (AD-3/AD-16) · zéro retry automatique (AD-3 : un geste = un appel) · annulation efficace à tout pas, y compris plein script (kill du processus, AD-15) · arrêt typé tracé au ledger, jamais un hang.

**Capabilités et replis** : le modèle effectif vient des Réglages (config app, C-2 respecté — le moteur ne lit jamais la config lui-même, `Configurer` la miroite) ; la conformité tool-calling est gardée par le gate capacité (AD-7 : « jamais de configuration silencieusement inapte »). La boucle P4 prend le **chemin natif `tool_calls` uniquement** — le repli JSON deux passes appartient au gate, pas à la boucle de chat (un modèle non conforme ne serait pas configurable). Sans modèle joignable : l'app reste 100 % fonctionnelle en lecture (posture existante, inchangée). Les résultats d'outils retournés au modèle sont du texte borné (AD-12) — jamais rejoués comme commandes.

## Invariants and decisions

`AD-9`…`AD-20` alloués au-dessus du plus haut ID des siblings (AD-8, doc E06). Chacun est vérifié contre INV-1/INV-2/INV-3 et les bornes numériques du contexte (30 s · 32k · 16 384 · nouvelles bornes proposées) ; le programme n'a pas d'OKR numérique. **Statut de tous : [ADOPTED] — validés Gilles le 2026-12-22 (« Je valide »), sans modification.** Coût nommé pour chacun.

**Contrôle contre les AD parents (AD-1..AD-8, lecture seule)** : aucun conflit. AD-1 (crates) respecté — validation pure dans core, exécution dans engine, UI rend. AD-2 (runtime) respecté — mêmes tâches spawnées, même runtime. AD-3 (SSE) respecté — sémantique identique par appel interne, zéro retry. AD-4 (ledger) respecté — engine seul writer, kinds additifs, `v:1`. AD-5 (vivacité) respecté — handle toujours la seule preuve, y compris en attente d'approbation. AD-6 (tokens) respecté — estimation gouverne, usage dit vrai, 16 384 conservé. AD-7 (gate) respecté — gate hors chemin d'exécution. AD-8 (multimodal) intact — texte seul.

### AD-9 — Seam de dispatch : boucle interne bornée dans `tour()`, exécution engine seule — [ADOPTED]
- **Binds:** toutes les stories outil d'E08 ; contrat outil que E09 hérite ; entrée des outils MCP en P5 (même seam).
- **Prevents:** exécution d'outil hors `bmad-engine` (règle dure du solution-design) ; outil shell générique ; appels implicites (INV-1) ; divergence UI↔moteur sur « qui exécute ».
- **Rule:** les appels d'outil s'exécutent uniquement dans la tâche `tour()` de `bmad-engine`, sur le runtime tokio existant (AD-2). Un `Envoyer` = un tour utilisateur = N appels modèle internes bornés : POST avec `tools[]` → `tool_calls` ? valider (AD-11/12) → exécuter → ajouter le résultat `role:"tool"` au fil, clé par `tool_call_id` → re-POST. Le tour finit sur le texte final sans `tool_calls`, ou sur un arrêt typé (AD-10, budget AD-20, annulation AD-15, erreur AD-3). `RequeteTour` gagne `tools: Option<…>` en `skip_serializing_if` — requête chat inchangée au byte près quand absente. Chemin natif uniquement ; le repli JSON deux passes reste au gate (AD-7).
- **Why:** seul endroit où le solution-design place l'exécution (« seule crate qui exécute ») ; les seams AD-2/AD-3 (select!, règle d'or, timeouts) couvrent déjà chaque pas sans réécriture ; un geste (Envoyer) porte toute la boucle (INV-1).
- **Coût:** `tour()` grossit — mitigé par la découpe en modules (AD-19, `bmad-engine/src/outils.rs`). Exécution séquentielle des appels parallèles (ledger déterministe, latence légèrement supérieure) — choix assumé, à rouvrir si la mesure pilote le montre pesant.

### AD-10 — Borne d'appels d'outils par tour : interrupteur dur, recalibré après pilote — [ADOPTED]
- **Binds:** la boucle interne (AD-9) ; le coût du serving local sérialisé ; la concurrence E09 (N tours × borne).
- **Prevents:** boucle infinie sur un modèle qui insiste ; usure GPU sans plafond ; dépense tokens non mesurée.
- **Rule:** constante `BORNE_APPELS_OUTILS_PAR_TOUR = 16` (valeur PROPOSÉE — l'Annexe A ne donne aucun compteur mesuré par tour) : total des appels d'outils soumis par tour utilisateur, tous appels internes et refus compris. Borne atteinte → arrêt typé `ErreurFlux{code:"limite_outils"}` + `turn_error` au ledger + ligne rouge UI (idiome existant). Surcharge `OptionsMoteur` pour les tests. Recalibrage en fin de pilote sur les comptes mesurés — même discipline que la calibration budget (AD-6).
- **Why:** le solution-design exige des interrupteurs durs (« max turns, tool calls ») ; un chiffre inventé sans mesure doit être étiqueté comme tel et recalé, pas gelé.
- **Coût:** un flux légitime long peut toucher la borne → arrêt typé visible, jamais silencieux ; la valeur demande une confirmation mesure (Open questions, owner Winston, fin de pilote — non bloquant).

### AD-11 — Point d'application des garde-fous : module unique, validation pure dans core, zéro surface outil dans l'UI — [ADOPTED]
- **Binds:** tous les garde-fous (confinement, schémas, whitelist, approbation) ; E09 ; l'entrée MCP P5.
- **Prevents:** garde-fous dupliqués ou divergents entre stories ; contournement par commande UI, par le gate ou par la reprise ; dérive entre schéma publié au modèle et validation réelle.
- **Rule:** tous les garde-fous s'appliquent en un seul point : le module `outils` de `bmad-engine`, atteint uniquement depuis la boucle de dispatch (AD-9). La logique pure (confinement, whitelist scripts, structs d'arguments + validation) vit dans `bmad-core/src/outils.rs` — pur, fixtures, zéro I/O d'écriture (AD-1). `bmad-ui` n'a AUCUNE surface outil : aucune variante `EngineCommand` ne porte d'intention d'outil — invariant gardé par test. `gate.rs` n'exécute jamais d'outil (comportement existant, préservé).
- **Why:** « aucun point de contournement depuis modèle ou UI » devient structurel (absence de chemin) au lieu d'être une vigilance ; un point d'application = une surface auditable en revue.
- **Coût:** un module neuf dans `bmad-core` (pur, testé) ; la revue des garde-fous se concentre sur un seul module d'engine.

### AD-12 — Garde-fous durs : confinement racine, écriture `_bmad-output/**`, whitelist scripts LECTURE, argv jamais shell — [ADOPTED]
- **Binds:** `read_file`/`glob`, `write_artifact`, `run_script` ; la même structure recevant les outils P5.
- **Prevents:** écriture hors racine projet ou hors `_bmad-output/**` (Boundaries programme : non-goal même après P6) ; shell générique ; concaténation de commande depuis le modèle ou l'UI ; scripts débridés (temps, sortie).
- **Rule:** confinement — tout chemin est résolu contre la racine projet et canonisé ; hors racine → refus `hors_racine`, écriture hors `_bmad-output/**` → refus `hors_whitelist_ecriture` ; jamais exécuté, toujours tracé. Tailles — `read_file` borné 256 KiB (proposé), `glob` 500 entrées (proposé), troncature avec marqueur explicite jamais silencieuse. Scripts — whitelist = chemins relatifs exacts sous `_bmad/scripts/`, `_bmad/method/scripts/`, `.agents/skills/*/scripts/`, extension `.py`, fichier existant ; **audit lecture-écriture par script au build** (chaque script lu une fois, verdict consigné) ; les scripts à effet d'écriture sont EXCLUS — toute mutation passe par `update_state` (AD-13) ; `tickets.py` restreint aux sous-commandes lecture par schéma (`mark`/`move`/`add`/`note`/`mirror` → refus `mutation_interdite`). « Every command leaves as text » — argv = array, jamais une chaîne shell ; aucun shell invoqué (pas de `sh -c`) ; l'argv validé est logué en texte au ledger (`tool_call.cible`) ; le modèle ne fournit que des arguments structurés. Exécution — timeout par exécution 120 s proposé (`OptionsMoteur`), stdout 64 KiB + stderr 16 KiB bornés avec marqueur de troncature, `Annuler` tue le processus (`kill_on_drop`), causes typées `timeout_script`/`uv_absent`.
- **Why:** traduction vérifiable des garde-fous durs du solution-design et de l'Annexe A ; la whitelist lecture rend l'approbation destructrice (AD-13) étanche — aucun script ne glisse une mutation sous le bouton.
- **Coût:** la whitelist initiale exclut les scripts mutateurs — un skill pilote écrit par `write_artifact`/`update_state` (flux BMad nominal) ; l'audit des scripts est du travail de build une fois consigné ; le kill de l'arbre `uv`→python est mono-niveau (limitation documentée, à rouvrir si le pilote observe des orphelins).

### AD-13 — Sortie destructrice : approbation explicite, refus retourné comme résultat typé, annulable — [ADOPTED]
- **Binds:** `write_artifact` (écrasement), `update_state` ; le contrat événement/commande d'approbation (rendu = Sally/E10) ; E09 (annulation pendant l'attente).
- **Prevents:** destruction silencieuse d'un artefact existant ou du board ; contournement via `run_script` (whitelist lecture, AD-12) ; approbation automatique « par confort » (INV-1) ; hang non annulable.
- **Rule:** le moteur classe chaque appel validé : `write_artifact` sur cible EXISTANTE et tout `update_state` = destructeur. Un appel destructeur suspend la boucle → `ApprobationRequise{session, tour, appel, nom, cible, resume}` (tout en texte) → attente. La décision arrive par `EngineCommand::RepondreApprobation{session, approbation, decision}` → exécution ou refus typé. Le refus part au modèle comme résultat d'outil typé (« refusé par l'utilisateur ») — la boucle continue sous les mêmes bornes et l'annulation. L'attente est annulable (`Annuler` efficace, règle d'or) ; **pas de minuteur automatique** (l'annulation est la sortie). Les appels non destructeurs (lectures, scripts whitelistés, `write_artifact` fichier neuf) s'exécutent sans approbation. Interprétation `update_state` (d'Annexe A) : la mutation du ticket tree passe par `tickets.py mark` médiatisé par le moteur — un seul mécanisme audité ; l'écriture directe du ledger de session par le modèle est EXCLUE (contredirait AD-4, engine seul writer). Si Gilles entendait autrement, cet AD se retourne — signalé ici pour trancher au même moment.
- **Why:** la règle dure du solution-design (« toute sortie destructrice passe un bouton explicite de l'utilisateur ») ; l'approbation EST le geste explicite (INV-1) ; le refus-comme-résultat laisse le modèle s'adapter sans casser le protocole (un `tool` message doit suivre ses `tool_calls`).
- **Coût:** la boucle peut attendre Gilles indéfiniment — assumé (pas de minuteur ; annuler reste la sortie) ; la surface du bouton et son microcopy appartiennent au run Sally (Open questions) ; l'interprétation `update_state` ci-dessus demande un ok explicite.

### AD-14 — Événements et ledger outils : variants/kinds additifs, corrélation {tour, appel}, relecture honnête — [ADOPTED]
- **Binds:** le pompage d'événements (glu AD-19) ; la relecture ledger (INV-3) ; E09 ; toute surface d'activité future.
- **Prevents:** trace d'outil perdue ou falsifiable ; ledger gonflé au contenu des artefacts ; rupture des readers E06 (discipline additive) ; corrélation ambiguë entre tentatives.
- **Rule:** `EngineEvent` gagne `OutilAppele`, `OutilTermine`, `ApprobationRequise` (payloads : section Story seam contracts) — additifs, `chat::appliquer` les ignore jusqu'au contrat Sally (garde `_ => {}` existante, testée). Le ledger gagne `tool_call` + `tool_result` (champs : section Data schema), `v:1` conservé, kinds inconnus déjà ignorés par tous les readers. Corrélation : fichier = session, `tour` = tour utilisateur, `appel` croissant dans le tour à travers les tentatives, `tentative` pour regrouper, `tool_call_id` serveur consigné si présent. Le contenu `write_artifact` jamais au ledger ; argv logué en texte ; extraits bornés (AD-12). `turn_done` gagne `appels` optionnel + usage cumulé (AD-20).
- **Why:** l'activité d'outil est tracée comme tout le reste (filesystem = DB, INV-3) ; additif = zéro casse prouée ligne à ligne sur les readers existants ; chaque ligne se relit brute (`cat` + jq) sans surface dédiée.
- **Coût:** le ledger grossit par appel (borné par AD-10 × tentatives) ; pas de relecture structurée de l'activité en P4 — la relecture brute fait foi, la structure viendra avec le contrat Sally.

### AD-15 — Annulation par tour : watch créé au spawn — EC-1 et VF-8 réglés par construction — [ADOPTED]
- **Binds:** la boucle E08 (chaque pas) ; l'annulation indépendante d'E09 ; `shutdown` ; le relâchement Q1a.
- **Prevents:** l'annulation écrasée par le `send(false)` du prologue (EC-1, lib.rs:709) ; l'acquit fantôme sur session sans tour (VF-8) ; tout signal résiduel entre tours.
- **Rule:** chaque tour possède son signal : `boucle_commandes` crée un watch `false` FRAIS au spawn et passe le récepteur à `tour()` ; la session porte l'émetteur du tour courant ; `Annuler` le pose à `true` (pas de tour = pas d'émetteur = no-op honnête) ; plus aucun `send(false)` nulle part. `shutdown` (marqueur `arret_app` + borne `BORNE_ACQUIT_SHUTDOWN`) et `relacher_ancien` utilisent le même émetteur. Le `select!` biased de chaque pas — flux, exécution de script, attente d'approbation — voit le signal.
- **Why:** la rétro (AI-5) nommait « watch par tour ou epoch » ; le canal par tour règle la course par construction et supprime la classe des signaux résiduels — plus simple qu'un epoch (pas de compteur à comparer).
- **Coût:** le champ `annulation` de `Session` change de forme (émetteur du tour courant, posé par la commande `Annuler`) ; deux tests à porter : Annuler-sur-session-vivante-sans-tour-puis-Envoyer (VF-8) et Annuler-avant-premier-poll (course EC-1).

### AD-16 — Phase connexion bornée et annulable : enveloppe timeout + select! annulation — AE-4 — [ADOPTED]
- **Binds:** chaque appel interne de la boucle (chaque POST re-entre en phase connexion) ; les branches d'échec de VF-3.
- **Prevents:** un serveur qui accepte le TCP puis se tait figeant l'UI indéfiniment ; « ■ Arrêter » inefficace avant le flux (AE-4, re-vérifié lib.rs:745).
- **Rule:** chaque `requete.send()` est enveloppé dans `tokio::time::timeout(timeout_s, …)` ET dans un `select!` avec l'annulation du tour (AD-15) — à chaque appel interne. Timeout → `CauseEchec::Timeout` (wording figé existant, testé des deux côtés). Annulation avant en-têtes → acquit avec partiel vide (`turn_abort`, `texte_recu: 0`). Tests des quatre branches VF-3 ajoutés à la matrice : `budget`, `modele_non_choisi`, `ledger_inaccessible`, timeout connexion (stub « en-têtes lents » sur le harnais existant).
- **Why:** AD-3 promet « connexion = `timeout_s` » ; le code vivant ne couvre que l'établissement TCP (`connect_timeout`, lib.rs:733) — l'enveloppe tient la promesse mot pour mot.
- **Coût:** aucun coût structurel (enveloppe autour de l'appel existant) ; quatre stubs de test sur le harnais déjà en place.

### AD-17 — Session réutilisable après `ledger_inaccessible` : attente réinjectée + texte en attente — AE-3/VF-10 — [ADOPTED]
- **Binds:** `preparer_envoi` (lib.rs:511) ; « Réessayer » ; la reprise ; E09 (même chemin par session).
- **Prevents:** la session morte à vie après échec d'ouverture du ledger (AE-3) ; les `Envoyer` silencieux sur attente consommée (lib.rs:542) ; la reprise fichier absent/corrompu non testée (VF-10, repli lib.rs:548).
- **Rule:** l'échec d'ouverture du writer RÉINJECTE l'attente dans le registre ; `AttenteSession` porte le texte en attente (`texte_en_attente`) — « Réessayer » après `ledger_inaccessible` réessaie l'ouverture puis écrit le message utilisateur ; la session n'est jamais morte à vie. `TourErreur{ledger_inaccessible}` typé inchangé à chaque tentative (honnêteté préservée). Tests : échec → retry succès, échec → retry échec répétable, reprise sur fichier absent et sur fichier corrompu.
- **Why:** Done when E08 verbatim (« session réutilisable après `ledger_inaccessible`, plus de mort à vie ») ; finding rétro re-vérifié à la source.
- **Coût:** un champ dans `AttenteSession` ; trois cas de test moteur ; aucune surface UI nouvelle (la ligne rouge + Réessayer existent déjà).

### AD-18 — Gestionnaire N sessions : garanties moteur construites en E08, généralisation UI en E09 — [ADOPTED]
- **Binds:** la généralisation E09 ; la table ronde P6 ; la lane partagée `bmad-engine/src/lib.rs` (chaîne sérielle E08 → E09 → E10).
- **Prevents:** E08 introduisant un état global que E09 devrait défaire ; contamination entre sessions concurrentes (contextes/ledgers partagés) ; appels implicites sous concurrence (INV-1).
- **Rule:** E08 construit en clés seules : `Registre.sessions`/`attente` restent des `HashMap<clé, …>` — aucun « session courante » global dans le moteur (état vérifié conforme sur le code vivant, lib.rs:254). Chaque tour = tâche autonome : son watch (AD-15), son `verrou_tour`, son historique, son ledger — isolation par construction. `Vivacite{sessions}` reste la seule source INV-2 (AD-5). `shutdown` reste sériel borné (N × 1 s pire cas, documenté lib.rs:56-60). E09 porte la généralisation UI (`EtatSessions` → N, rail.rs:840 ; mapping/rescan par clé, rail.rs:2133/2152) sans redesign moteur attendu.
- **Why:** l'épopée E09 demande « mêmes outils, contextes et ledgers séparés, annulation indépendante » — les briques existent déjà indexées par clé ; le construire ainsi en E08 évite une seconde passe sur la même lane.
- **Coût:** rien d'ajouté en E08 (statu quo + discipline) ; E09 porte la démo concurrence et la mesure de débit (gate P6 — le runtime current-thread sérialise les portions CPU ; l'inférence et les scripts attendent en I/O sans bloquer le runtime).

### AD-19 — Glu testable (AI-9) : pont moteur↔UI extrait en module, claims gardés par tests — [ADOPTED]
- **Binds:** la glu `main.rs` (l.269-362, 642-695, 968-1120) ; le one-liner AI-6 ; la glu future d'E09/E10 ; la discipline de revue (AGG-7).
- **Prevents:** régressions de call sites sans test (VF-1/VF-2 : « supprimer/inverser un bras ne casse aucune suite ») ; commentaires de garantie non testés (AGG-7) ; comptes du panneau périmés après annulation/erreur (AI-6/VF-9).
- **Rule:** la glu E06 est extraite de `main.rs` en module `bmad-ui/src/pont.rs` : pompage ordonné des événements, traduction gestes → commandes (bulle utilisateur poussée exactement une fois à `Envoyer`, zéro à « Réessayer », `Phase::ArretEnCours` à `Annuler`), mapping vivacité, flag rescan — fonctions pures testables sans moteur (canaux injectables). Des tests de call sites verrouillent le comportement : retirer ou inverser un bras rend la suite rouge (critère VF-2). `predicat_rescan` gagne `TourAnnule`/`TourErreur` (one-liner AI-6, proposé au slicing Sofia dans la story de glu E08 — même module, assertion de fraîcheur jointe). Règle pour tout code extrait ou neuf : tout commentaire de garantie cite le test qui le garde, ou est reformulé (AGG-7).
- **Why:** Done when E08 verbatim (« glu extraite testable, chaque commentaire de garantie gardé par un test ou reformulé ») ; leçon racine de la rétro (VF-1/VF-2/AGG-7).
- **Coût:** `main.rs` maigrit d'environ 150-250 lignes de glu ; module `pont.rs` + sa batterie de tests ; l'AI-6 fondu dans la même story — routage à confirmer par Sofia.

### AD-20 — Budget sous outils : gate par appel interne sur le fil complet, échanges entiers conservés, usage cumulé — [ADOPTED]
- **Binds:** AD-6 (inchangé dans ses deux rôles) ; `budget_calibre = 16 384` côté app (E10) ; le flux pilote P4.
- **Prevents:** dépassement silencieux des 16 384 sous accumulation d'outils ; troncature coupant un `assistant{tool_calls}` de ses résultats `tool` (violation du protocole OpenAI) ; faux usage au ledger.
- **Rule:** le gate budget s'applique à CHAQUE appel interne sur le fil complet assemblé : system + historique (tronqué par paires anciennes, idiom existant lib.rs:665) + échanges outils en vol — les échanges en vol sont TOUJOURS conservés entiers (jamais tronqués) ; dépassement → arrêt typé `budget` (idiome existant, code déjà citable). Les plafonds par outil (AD-12 : 256 KiB lecture, 64 KiB script, 500 entrées glob) tiennent le fil maniable. `turn_done.usage` = somme des usages par appel interne, `appels` compté (AD-14) ; `ttft_ms` = premier token du tour ; `tok_s` = completion cumulée ÷ durée du tour. Le compteur UI garde « completion seule » (décision E06 registée n°3). L'estimation avant envoi (`est_tokens`, AD-6) gouverne ; l'usage serveur dit vrai — rôles inchangés. `BUDGET_TOKENS = 16 384` inchangé (décision spike 2026-12-22 : constante conservée, calibrée).
- **Why:** les résultats d'outils sont le premier consommateur de contexte en P4 ; AD-6 doit les couvrir sans renier son contrat deux-nombres ; l'usage cumulé est le coût honnête de N appels qui renvoient chacun leur prompt.
- **Coût:** `assembler` gagne la notion d'échanges en vol (ou un `assembler_tour` dédié) ; accumulation des usages dans `tour()` ; la duplication `est_tokens` (AI-7) reste déferrée — non re-flagrée ici, à promouvoir si Sofia la programme.

## Stack

Aucun paquet neuf. Une seule feature ajoutée à un paquet déjà dans l'arbre verrouillé :

| Name | Version | Rôle |
|---|---|---|
| tokio (feature `process`) | 1.54.2 (dans `Cargo.lock`) | Spawn async de `uv run` + `kill_on_drop` pour l'annulation en plein script (AD-12/AD-15) — feature ajoutée au paquet existant (`bmad-engine/Cargo.toml` porte déjà `rt`, `time`, `macros`, `sync`, `net`, `io-util`). |

`uv` reste l'outil externe déjà requis par l'écosystème BMad (dépendance documentée du solution-design) — absence = cause typée `uv_absent`, jamais un panic. Pas de crate JSON Schema : les schémas publiés (specs `ToolSpecWire`) et les structs de validation typée vivent côte à côte dans `bmad-core/src/outils.rs`, garantis par la même matrice de refus (coût de double maintenance assumé et testé, cf. AD-11).

## Spine impact and deferred

**Spine :** pas d'arch-spine parent à mettre à jour (second arch-epic). Le solution-design v2.0.0 reste le parent liant — deux annotations à poser à sa prochaine révision (non bloquantes) : l'interprétation `update_state` de l'Annexe A enregistrée ici (AD-13), et la note « consolidation du transport gate/boucle » de `gate.rs` tenue pour vrai en P4 (non consolidé, assumé AD-9). Pas de `contract.yaml` : contrats intra-process typés (précédent E06), rien à register.

**Deferred vers `bmad-build`** (plans de stories contre le code au build) : audit lecture-écriture de chaque script whitelisté avec verdict consigné (AD-12 — dont le cas `render_skill.py` à trancher à la lecture) ; les quatre schémas d'arguments + la matrice de refus (core) ; le découpage exact des modules engine (`outils`, boucle interne) ; la forme des tests stub « tool_calls » et « en-têtes lents » sur le harnais existant ; la vérification curl des frames `tool_calls` réelles de Qwen4 servi par LM Studio en première story pilote (la conformité est gardée par le gate AD-7, la forme des frames serveur au ledger) ; la découpe fichier de `pont.rs` (AD-19).

**Deferred vers d'autres owners :** généralisation UI d'E09 (`rail.rs`, dots multiples, annulation croisée) — raffinage E09 ; surface d'affichage de l'activité d'outils et surface du bouton d'approbation — run Sally (`ux-epic`) ; routage du one-liner AI-6 — Sofia (proposition AD-19) ; recalibrage de la borne d'appels — mesure fin de pilote (Winston, AD-10) ; outils MCP P5 par le même seam (nouvelles entrées whitelist + chips par session — initiative-gated-externals) ; table ronde P6 branchée sur AD-18.

**Différé assumé, non re-flaggé :** duplication `est_tokens` (AI-7), lot dette AI-8 de la rétro E06 (les 9 items tracés en action item AI-8 de la rétro) — hors périmètre E08/E09 par les Boundaries des épopées.

## Open questions

| Question | Owner | Bloquant ? |
|---|---|---|
| **Affichage de l'activité des outils dans le chat** — bulles/chips vs preuve watch seule. Les événements `OutilAppele`/`OutilTermine` existent dès E08 (AD-14) ; `chat::appliquer` les ignore. → **résolu 2026-12-22** : arbitrage Sally V6 [ADOPTED] — watch seul en P4, chips = slice différé nommé P5. | Sally (`ux-epic-surfaces-p4`, livré) | **Résolu (V6 [ADOPTED]).** |
| **Surface du bouton d'approbation destructrice** — où vit `ApprobationRequise` à l'écran (bandeau, bulle, modal), son wording, son état pendant l'attente. Le moteur émet le fait, l'UI le rend (AD-13). Gap constaté à l'adoption : le run `ux-epic-surfaces-p4` (livré en parallèle) ne contracte pas cette surface. | Sally (addendum **V8** au run `ux-epic-surfaces-p4`, proposé 2026-12-22 — en attente de lancement) | Non pour E08 moteur — la preuve P4 minimale (watch) n'en dépend pas ; bloquant pour la démo « bouton explicite » en surface riche. |
| **Interprétation `update_state`** — AD-13 propose : mutation via `tickets.py mark` médiatisé + approbation ; écriture directe du ledger par le modèle exclue (contredirait AD-4). → **[ADOPTED] Gilles 2026-12-22** (« Je valide »), sans modification. | Gilles | **Tranché — non bloquant pour le raffinage E08.** |
| **Valeur de la borne d'appels par tour** (16 proposé, non mesuré) — recaler en fin de pilote sur les comptes réels du skill pilote, même discipline que la calibration budget (AD-6). | Winston (mesure fin de pilote) | Non — la borne tient le pilote avec n'importe quelle valeur ≥ 8. |
| **Débit des N sessions concurrentes** (Qwen4 serving LM Studio) — mesure au gate P6, jamais promise en P4 (Boundaries E09 verbatim). | Winston (gate P6) | Non — hors périmètre P4. |