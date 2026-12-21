---
title: "Chat natif (E06) — conception technique du moteur texte : contrats streaming, ledger, gate capacité"
template: arch-epic
version: 1.0.0
category: delivery
status: final
created: 2026-12-21
updated: 2026-12-21
sources:
  - ../../../../../../solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md   # parent liant v2.0.0 — P3, INV-1/2/3, crate bmad-engine, gate capacité
  - ../ux-epic-chat-natif/EXPERIENCE.md                                                       # contrat UX chat (final, Sally) — états, règle d'or, sessions honnêtes, tokens
  - ../ux-epic-chat-natif/ux-epic-chat-natif.md                                               # résumé/router du run UX E06
  - ../../../initiative-engine-text-chat.md                                                   # initiative engine-text-chat (INIT-03), Decision 2026-12-21
  - ../tickets.toml                                                                           # slicing DRAFT Sofia — epic 1 (E06) + epic 2 (gate capacité)
  - ../../../sally-brief-chat-natif.md                                                        # brief de handoff UX chat
  - ../../../../program-bmastudio-cockpit.md                                                  # programme — INIT-03, pas d'OKR numérique en source
---

# Chat natif (E06) — conception technique du moteur texte

Conception technique de l'epic `epic-chat-streaming-fenetre` (handle **E06**, id 1 du `tickets.toml` DRAFT) contre le code vivant du workspace. Ce doc fixe les contrats que les stories d'E06 partagent : frontière de crates, canaux mpsc typés UI↔moteur, sémantique SSE, machine à états + annulation, ledger JSONL, assemblage + budget, mesure de latence. Sa section « AI and probabilistic boundaries » fixe aussi le contrat du **gate capacité** (epic id 2, `epic-gate-capacite-modele`) qui consomme le client OpenAI-compatible d'E06 — à héberger dans un doc propre si Sofia en ouvre un au slicing.

Toutes les décisions ci-dessous sont **validées Gilles le 2026-12-21** (whiteboard Winston → 5 points : runtime tokio, budget provisoire + destination de calibration, chemin/fields du ledger, persistance + bouton du gate, multimodal différé). Les `AD-n` sont donc `[ADOPTED]`.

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

**Conteneurs.** Epic E06 `epic-chat-streaming-fenetre` (id 1) + epic gate `epic-gate-capacite-modele` (id 2) sous l'initiative [engine-text-chat](../../../initiative-engine-text-chat.md), capacité **INIT-03** du programme. Done when de l'initiative : « conversation fluide dans la fenêtre contre LM Studio, annulation fonctionnelle ; gate capacité passé avant configuration du modèle ». `tickets.toml` encore DRAFT (approval Sofia en attente) — ce doc ne le bloque pas, il le nourrit.

**Contrats hérités (binding, verbatim).**

| Réf | Contrainte | Source |
|---|---|---|
| INV-1 | Zéro token au browsing/lancement ; chaque appel modèle derrière un geste explicite. Le gate capacité consomme des tokens → son évaluation est une action explicite. | solution-design v2.0.0 + EXPERIENCE.md v2 |
| INV-2 | Jamais de faux vert : « en cours » exige une preuve. Définition déterministe actée ici : dot live ⇔ le moteur tient un handle de session ouverte (AD-5). | EXPERIENCE.md v2 + [contrat UX E06](../ux-epic-chat-natif/EXPERIENCE.md), section « Sessions honnêtes en P3 » |
| INV-3 | Le filesystem est la base de données : ledger en clair sous `_bmad-output/`, relecture directe, jamais de store interne. | solution-design v2.0.0 |
| C-2 | La configuration modèles appartient à bmad-method : on lit `_bmad/config.toml` + `_bmad/custom/config.user.toml`, on n'invente pas de système parallèle. | solution-design v2.0.0 |
| E06-REQ-01…05 | Contrat UX chat final : panneau 720×min(600,84vh), états de conversation, sessions honnêtes P3, affichage tokens, microcopy. Règle d'or : **le texte partiel ne disparaît jamais**. | [EXPERIENCE.md du run UX](../ux-epic-chat-natif/EXPERIENCE.md) |

**Pas d'arch-spine parent** (premier `arch-epic` du repo, vérifié 2026-12-21). Paradigme posé en ligne : workspace Cargo 4 crates (`bmad-core`, `bmad-watch`, `bmad-engine`, `bmad-ui`), UI et moteur dans un process unique, canaux mpsc internes — le [solution-design v2.0.0](../../../../../../solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md) reste le doc parent liant ; ce doc affine sa phase P3 sans contradiction. **Hook de télémétrie** : le ledger JSONL (AD-4) rend chaque tour mesurable sans aucune télémétrie réseau.

**Bornes numériques** (le programme n'a pas d'OKR numérique — `okrs: []`, les critères P1–P6 tiennent lieu de cibles) : timeout serveur 30 s (config Réglages, `timeout_s`) · gate capacité ≥ 32k tokens de contexte utile · budget de contexte provisoire 16 384 tokens par tier (AD-6, calibré fin P3). Tout `AD-n` est vérifié contre ces bornes et INV-1/2/3.

## Codebase grounding

Modules vivants inspectés le 2026-12-21 sur quoi E06 bâtit :

| Module / fichier | État livré | Ce qu'E06 en reuse |
|---|---|---|
| `bmad-core` (`skill.rs`, `ticket_tree.rs`) | Parsers purs, **zéro dépendance** (`std` seul), `Result` typé par artefact, isolation des artefacts malformés. Sous-ensemble TOML maison déjà écrit pour le ticket tree. | Discipline du parseur SSE + lecteur `[core.models]` : pur, fixtures, zéro dep. `read_skill` résout déjà le SKILL.md de l'agent choisi (system prompt). |
| `bmad-ui/src/ping.rs` | Thread std + canal mpsc **typé** (jamais de serde dans le flux), classification `CasEchec` (ServeurEteint/Timeout/ModeleNonCharge/Http), pompage UI chaque frame. | Idiom du canal événements moteur→UI ; famille `CasEchec` réutilisée pour les erreurs de flux ; `classer_err` comme modèle. |
| `bmad-ui/src/reglages.rs` | Config app persistée `$XDG_CONFIG_HOME/bma-studio/config.toml` (Decision 2026-12-20, option A) : `url`, `cle` (jamais sérialisée), `timeout_s` (défaut 30), `modele` (choix dans la liste vérifiée `/v1/models`, survit au redémarrage). | `modele` = modèle effectif du P3 ; `timeout_s` = timeout de connexion ET d'idle par frame (AD-3) ; destination de la calibration budget (AD-6). |
| `bmad-ui/src/rail.rs` | Panneau Sessions + primitive overlay E03 + pile Esc. | Le panneau chat se pousse au-dessus (E06-REQ-01) ; les dots live lisent la vivacité moteur (AD-5), pas le watcher. |
| `bmad-watch` | PollWatcher + debounce, snapshots vN complets. | Rien sur le chemin chat — rappel : la fraîcheur des données projet ne fait pas la vivacité d'une session (INV-2). |
| `_bmad/scripts/config_utils.py` | `MODEL_TIERS = ("quick","standard","deep","router")` ; résolution avec replace-per-tier et chaîne de repli : `standard` vide → `[]` (modèle de session actif) ; `quick`/`deep`/`router` vides → `standard` → `[]`. | Chaîne de repli à portée en Rust dans `bmad-core` (lecteur `[core.models]`). |

**Vérifié 2026-12-21 :** ni `_bmad/config.toml` ni `_bmad/custom/config.user.toml` ne contiennent de `[core.models]`. Le P3 tourne donc **sans tiers configurés** : modèle effectif = le choix persisté de Réglages ; budget = constante provisoire (AD-6). Le lecteur `[core.models]` livre la mécanique, pas une dépendance bloquante.

**Versions du lock vérifiées** (`Cargo.lock`, 2026-12-21) : `tokio 1.54.2`, `reqwest 0.12.28`, `serde 1.0.230`, `serde_json 1.0.157` — déjà dans l'arbre (tirés par eframe/reqwest blocking) ; E06 les promeut en dépendances directes d'engine sans introduire de paquet neuf.

## Story seam contracts

**Le contrat canonique est l'API Rust publique de `bmad-engine`** — pas de `contract.yaml` : les contrats sont des enums typés intra-process, les deux extrémités vivent dans le workspace (`bmad-ui` consomme les événements ; l'epic gate consomme le module client). Zéro sérialisation entre UI et moteur (décision v2 du solution-design respectée à la lettre).

### Commandes UI → moteur (`EngineCommand`, channel borné 32)

| Variante | Payload | Sémantique |
|---|---|---|
| `OuvrirSession` | agent (slug disque), `modele` effectif | Prépare la session du panneau ; le handle et `session_start` ne naissent qu'**au premier envoi** (flux UX étape 5) — l'ouverture du panneau ne crée rien (INV-1). |
| `Envoyer` | session, texte | Un tour : assemblage → gate budget → POST SSE. |
| `Annuler` | session | Demande d'arrêt ; agit sur le stream (AD-3) ; acquitté par `TourAnnule`. |
| `Souscrire` | — | Le moteur émet immédiatement le snapshot complet de vivacité, puis les transitions (AD-5). |
| `Quitter` | — | Shutdown propre : `session_end` écrit pour chaque session ouverte, puis arrêt (AD-5). |

### Événements moteur → UI (`EngineEvent`, pompage chaque frame — idiom `ping.rs`)

| Variante | Payload | Consommé par |
|---|---|---|
| `SessionCreee` | id session, agent | Lignes Sessions, dot live. |
| `Delta` | session, fragment de texte | Bulle assistant en streaming (coalescence naturelle au rythme des frames). |
| `TourDemarre` | session, tour | État « trois points en attente du 1er token » (E06-REQ-02). |
| `TourFini` | session, tour, `usage{prompt,completion,total}`, `tokens_est`, `ttft_ms`, `tok_s` | `turn_done` au ledger ; compteur tokens corrigé (E06-REQ-04). |
| `TourAnnule` | session, texte partiel conservé | Acquit « Arrêt en cours… » → bulle partielle + ligne FAINT (règle d'or). |
| `TourErreur` | session, cause typée (`CasEchec` étendu : + `ErreurFlux{code,msg}`, `CoupeInattendue`) | Ligne rouge famille connexion + Réessayer (E06-REQ-02). |
| `Vivacite` | `Vec<id session>` ouvertes | Dots live partout (Sessions, rail) — **seule source de vérité INV-2** ; l'UI ne devine jamais. |

### Surface client réutilisée par le gate (epic id 2)

Le client OpenAI-compatible est exposé comme un appel unique réutilisable sans session ni chat : `tour_unique(reqwest::Request-ish, on_frame) -> Result<Usage, CasEchec>` — c'est lui que les prompts d'évaluation du gate envoient (décision Sofia : « le gate capacité réutilise le client OpenAI-compatible de l'epic 1 »). Le gate persiste ses propres résultats (section Data schema), jamais via le ledger de chat.

## Data schema and migrations

### Ledger de chat — un fichier JSONL par session

Chemin : `_bmad-output/chat/<session-id>.jsonl`. Session-id lisible sans dépendance : `<YYYYMMDD-HHMMSS>-<4 hex>` (SystemTime nanos + compteur de process — zéro dep uuid). Append-only, UTF-8, LF, flush par ligne. **Un seul writer : `bmad-engine`** ; lecteurs : l'UI relit via le parser pur de `bmad-core` (idiom `documents_view`). Rétention : **aucune rotation ni purge en P3** (INV-3 : filesystem = DB) ; un fichier par session garde le listing bon marché.

Envelope : `{"v":1,"ts":"<ISO 8601 local>","kind":"…"}` — le champ `v` garantit une migration v2 propre (parts multimodales, AD-8) sans rupture.

| `kind` | Champs | Écrit quand |
|---|---|---|
| `session_start` | `agent`, `modele`, `tier?` | Premier envoi — handle créé (AD-5). |
| `message` | `role` (user/assistant), `contenu`, `tour`, `tentative?`, `partiel?`, `interrompu?` (`"user"`/`"erreur"`) | Chaque message ; l'assistant avec son partiel à `TourAnnule`/`TourErreur` (`partiel:true`). |
| `turn_done` | `usage{prompt,completion,total}` (réel serveur), `tokens_est`, `ttft_ms`, `tok_s`, `tier?`, `budget` | Fin de tour saine — la preuve chiffrée du tour. |
| `turn_abort` | `texte_recu` (longueur) | Annulation acquittée. |
| `turn_error` | `cause` (code citable), `texte_recu` | Échec de tour — le texte partiel est déjà dans sa ligne `message`. |
| `session_end` | `raison` (`"app_exit"`/`"user"`) | Shutdown propre uniquement. |

**Sémantique « Réessayer » (E06-REQ-02)** : `tour` inchangé (c'est le même tour), `tentative` incrémenté ; le message utilisateur n'est **jamais dupliqué** ; la bulle partielle précédente garde sa ligne FAINT « première tentative interrompue » à la relecture.

**Crash en plein flux** : le partiel en cours n'est pas écrit (écriture seulement à abort/erreur/fin) — il est perdu, et la session sans `session_end` s'affiche « non clôturée » (FAINT). C'est le signal honnête, documenté, pas un bug.

### Résultat du gate capacité

`_bmad-output/gate-capacite/<modele-slug>.json` : `{modele, date, chemin: "natif"|"json-2-passes", tests: [{id, type: "outil"|"long-contexte", pass}], verdict}`. Écrasé à chaque évaluation (le dernier verdict fait foi) ; l'historique vit dans git si quelqu'un le veut.

### Migrations

Aucune en P3 (première écriture de schéma). La trajectoire multimodal (v2 : `contenu` en parts `[{type:"text"},{type:"image",ref}]`, images stockées par référence sous `_bmad-output/chat/`, jamais inline) est **différée** — voir AD-8 et [deferred-work.md](../../../../deferred-work.md).

## Component and state flows

### Machine à états d'une session

```mermaid
stateDiagram-v2
    [*] --> Ouverte: premier envoi (session_start, handle né)
    Ouverte --> Streaming: Envoyer (assemblage + gate budget OK)
    Streaming --> Ouverte: TourFini (turn_done + usage réel)
    Streaming --> Ouverte: TourAnnule (partiel + turn_abort)
    Streaming --> Ouverte: TourErreur (partiel + turn_error)
    Ouverte --> [*]: Quitter (session_end) — mort du process ⇒ « non clôturée »
```

« Réessayer » repart de `Ouverte` vers `Streaming` sur le même `tour` (tentative += 1). Le handle survit à la fermeture du panneau chat ; il ne meurt que sur `Quitter` ou la mort du process — d'où la définition déterministe d'INV-2 (AD-5).

### Un tour nominal

```mermaid
sequenceDiagram
    participant UI as bmad-ui (frame)
    participant M as bmad-engine (tokio)
    participant LS as LM Studio (LAN)
    participant L as ledger JSONL
    UI->>M: Envoyer{text}
    M->>L: session_start si 1er tour + message{role:user}
    M->>M: assemblage (system = SKILL.md résolu) + gate budget (est)
    M->>LS: POST /v1/chat/completions (SSE, stream_options.include_usage)
    LS-->>M: frames data: {…} — Delta → canal → bulle live
    Note over M,LS: idle timeout 30 s PAR FRAME (AD-3) — une génération longue saine est normale
    LS-->>M: chunk usage final + data: [DONE]
    M->>L: message{role:assistant} + turn_done{usage, ttft_ms, tok_s}
    M-->>UI: TourFini{usage, tokens_est, ttft_ms, tok_s}
```

### Annulation

`Annuler` pose le signal de la session ; la boucle de lecture est un `select!(stream.next(), signal)` — à la réception : drop de la réponse (ferme le TCP), écriture du partiel au ledger (`message` + `turn_abort`), émission de `TourAnnule` = l'acquit qui rend le composer actif. Le bouton reste « Arrêt en cours… » tant que l'acquit n'est pas reçu. **Le partiel ne disparaît jamais** (règle d'or E06).

### Timeout et échecs honnêtes

- Timeout de **connexion** = `timeout_s` des Réglages (30 s).
- Puis **idle timeout par frame** : chaque frame doit arriver dans les 30 s de la précédente, remise à zéro à chaque frame. Pas de timeout total — correspond mot pour mot au wording figé « Pas de réponse du serveur depuis 30 s ».
- HTTP ≠ 200 avant streaming → famille `CasEchec` de `ping.rs` (`Http(code)`, `ServeurEteint`…) ; frame `data: {"error":…}` en milieu de flux → `ErreurFlux{code,msg}`.
- **Aucun retry automatique** (INV-1 : un geste = un appel). Une tentative, cause typée, partiel préservé, « Réessayer » = nouvelle commande `Envoyer` du même tour.

### Shutdown et redémarrage

`Quitter` → le moteur écrit `session_end{raison:"app_exit"}` pour chaque session ouverte puis s'arrête. Au redémarrage : plus de handle → plus de live ; les sessions du ledger se relisent « terminée » (avec `session_end`) ou « non clôturée » (sans) — vocabulaire E06-REQ-03 mot pour mot.

### Assemblage et budget (P3)

System prompt = SKILL.md de l'agent résolu via `bmad-core` (+ templates pertinents quand ils existeront) ; historique = ledger relu + messages de la session courante. **Aucune récupération de fichiers projet en P3** (c'est P4 — pas de structure spéculative). Débordement : on lâche les paires d'historique les plus anciennes d'abord ; le system prompt et le message courant ne sont jamais lâchés ; system prompt seul au-dessus du budget → erreur honnête (cas quasi impossible en P3).

### Latence LAN — mesure et consignation

Mesure par tour : **TTFT** (POST → premier `Delta`) et **tokens/s** (`usage.completion` ÷ durée réelle du stream). Consignée dans `turn_done` (`ttft_ms`, `tok_s`) — le ledger est l'inspectable. **Aucune surface UI de latence en P3** : le contrat E06 n'en crée pas, on n'en invente pas une ; une note de synthèse chiffrée clôt P3 et alimente la mesure P6 « avant toute promesse de latence ».

## AI and probabilistic boundaries

**Déterministe vs probabiliste** (posture du solution-design, appliquée) :

| Composant | Nature | Garde-fou |
|---|---|---|
| Parsing SSE, états de session, vivacité, budget, ledger, gate | Déterministe | Tests sur fixtures ; `Result` typé ; l'UI ne devine jamais (INV-2 via `Vivacite`). |
| Génération du modèle | Probabiliste | Bornée derrière INV-1 (geste explicite), annulable à tout moment, budget par tour, texte partiel jamais perdu. |

**Mesure des tokens — deux nombres, honnêtement séparés :**

1. **Estimation avant envoi** (gate de budget) : `ceil(caractères / 3)` — conservative, zéro dépendance tokenizer. Constante calibrée fin P3 contre les réels (voir ci-dessous).
2. **`usage` serveur après coup** (vérité) : `stream_options.include_usage` → chunk final avec `prompt/completion/total`. À **vérifier par curl sur le LM Studio réel en première story P3** ; si absent, le mode estimation-seule survit (le ledger garde `tokens_est` seul, sans faux `usage`).

Le compteur live pendant le stream est l'estimation ; `TourFini` le corrige avec l'`usage` réel. Les deux vivent au ledger (`tokens_est` + `usage`).

**Budgets par tier** : le lecteur `[core.models]` (port de la chaîne de repli de `config_utils.py`) accepte un `budget_tokens` optionnel par tier. Absent aujourd'hui partout (vérifié 2026-12-21) → **constante provisoire 16 384 tokens** (AD-6), sous les 32k que le gate valide. **Calibration fin P3** : ~10 tours réels, comparer `(tokens_est, usage)` depuis le ledger, figer la constante ; le résultat s'écrit dans la **config app BMAStudio** (XDG), pas dans le schéma bmad-method (C-2 respecté — Decision 2026-12-21).

**Gate capacité — contrat (epic id 2, `epic-gate-capacite-modele`) :**

| Élément | Contrat |
|---|---|
| Corpus | Fixtures sous `bmad-engine/tests/fixtures/` : (a) probes outil — 2–3 prompts par schéma qui forcent un appel ; (b) long contexte — doc fixture ~40k tokens avec needle facts enfouis en profondeur + prompt de résumé/question. |
| Chemin évalué | Celui que le modèle prend : probe avec `tools` → si `tool_calls` natif, chemin natif ; sinon repli JSON contraint deux passes (passe 1 « JSON strictement », passe 2 parse ; le constrained decoding par grammaire de LM Studio est à vérifier au build). |
| « Passé » — déterministe, pas de juge LLM | Outil : **3/3 probes** avec JSON valide + nom de fonction correct + args conformes au schéma. Long contexte : **needles présents** dans le résumé (match de chaînes) et doc ≥ 32k → passer prouve ≥ 32k utiles. |
| Persistance | `_bmad-output/gate-capacite/<modele-slug>.json` (section Data schema). |
| Affichage Réglages | Carte au vocabulaire des dots figés : vert « Conforme » / rouge « Non conforme » / FAINT « Jamais testé ». **Bouton explicite « Évaluer le modèle »** — le gate consomme des tokens, donc jamais automatique (INV-1). |
| Règle produit | Jamais de configuration silencieusement inapte : un modèle non évalué ou non conforme est signalé, jamais utilisé comme si de rien n'était. |

**Bornes dures du P3** : pas d'outils (texte seul — la boucle tool-calling et ses garde-fous anti-injection sont P4, Annexe A du solution-design) ; pas de retry auto ; budget par tour ; annulation toujours disponible.

## Invariants and decisions

`AD-n` alloués à partir de AD-1 (premier arch-epic du repo — aucun `AD-n` existant, vérifié 2026-12-21). Chacun validé contre INV-1/2/3 et les bornes numériques (30 s · ≥ 32k · 16 384) ; le programme n'a pas d'OKR numérique (`okrs: []`).

### AD-1 — Frontière de crates : parsers purs dans core, exécution dans engine — [ADOPTED]
- **Binds:** toutes les stories d'E06 et du gate.
- **Prevents:** logique métier dans `bmad-ui` ; I/O ou dépendances dans `bmad-core` ; duplication du parsing SSE entre stories.
- **Rule:** `bmad-core` porte les types wire OpenAI, le parseur de frames SSE pur, le lecteur `[core.models]` et les enregistrements de ledger — purs, zéro dépendance, testés sur fixtures. `bmad-engine` porte le transport HTTP/SSE, le gestionnaire de sessions, l'assemblage, le budget, l'écriture du ledger et le gate. `bmad-ui` rend et transmet des intentions. Seule arête neuve : `bmad-ui → bmad-engine` (jamais l'inverse).
- **Why:** la règle dure du solution-design (« aucune dépendance UI dans bmad-core », « seule crate qui exécute ») tient sans nouvelle crate.

### AD-2 — Runtime : tokio dans engine, UI synchrone, contrats mpsc std — [ADOPTED]
- **Binds:** stories client SSE, annulation, gestionnaire de sessions.
- **Prevents:** annulation approximative (un thread blocking ne peut pas aborter un read possédé par un autre — pire cas : attendre le timeout) ; runtime qui fuit dans l'UI.
- **Rule:** `bmad-engine` fait tourner un runtime tokio current-thread ; reqwest y est async. `bmad-ui` reste synchrone ; les deux côtés se parlent en `std::sync::mpsc` typé (bridge interne au moteur). Le pompage UI chaque frame reprend l'idiom `ping.rs`.
- **Why:** `select!(stream, signal)` donne une annulation propre et des timeouts natifs par frame ; P4 (`rmcp` async) réutilise le même runtime. Coût : une dépendance déjà dans l'arbre verrouillé (`tokio 1.54.2`, tirée par reqwest). Decision Gilles 2026-12-21.

### AD-3 — Sémantique SSE : usage inclus, idle 30 s par frame, zéro retry auto — [ADOPTED]
- **Binds:** stories client, erreurs, annulation, mesure.
- **Prevents:** faux « en cours » ; retry automatique qui consomme des tokens sans geste explicite (INV-1) ; timeout total qui tuerait une génération longue saine.
- **Rule:** `stream:true` + `stream_options:{include_usage:true}`. Timeout de connexion = `timeout_s` (30 s) ; puis idle timeout **par frame**, remis à zéro à chaque frame ; pas de timeout total. `data: [DONE]` clôt le tour. Frames `data:{"error":…}` typées `ErreurFlux`. Une tentative par geste utilisateur ; l'échec garde le texte partiel (règle d'or E06) et propose « Réessayer » = même tour.
- **Why:** c'est la traduction exacte du wording figé « Pas de réponse du serveur depuis 30 s » et de la règle d'or du contrat UX. Decision Gilles 2026-12-21.

### AD-4 — Ledger : un fichier par session, engine seul writer, zéro rotation en P3 — [ADOPTED]
- **Binds:** stories chat, sessions P3, métrique tokens, gate (persistance séparée).
- **Prevents:** store interne (INV-3) ; writers multiples ; ledger monolithique ingérable.
- **Rule:** `_bmad-output/chat/<session-id>.jsonl`, envelope `{"v":1,"ts",kind}`, append-only, flush par ligne. Kinds : `session_start`, `message`, `turn_done`, `turn_abort`, `turn_error`, `session_end` (champs : section Data schema). `bmad-engine` est le seul writer ; l'UI relit via le parser pur de core. Aucune rotation ni purge en P3.
- **Why:** inspectable en clair, relisible par ouverture (E06-REQ-03), et le champ `v` garde la trajectoire multimodal propre. Decision Gilles 2026-12-21.

### AD-5 — Vivacité INV-2 : le handle du gestionnaire est la seule preuve — [ADOPTED]
- **Binds:** dots Sessions/rail/chat, annulation, shutdown, relecture au redémarrage.
- **Prevents:** faux vert (« panneau ouvert » ou « message envoyé » pris pour session vivante) ; dérive entre ce que l'affiche et ce que le moteur sait.
- **Rule:** dot live ⇔ le registre du gestionnaire tient un handle ouverte pour cet id. Le handle naît au premier envoi (`session_start`), meurt sur `Quitter` (`session_end` écrit) ou sur la mort du process (→ « non clôturée »). L'UI connaît la vivacité uniquement par événements moteur : snapshot au `Souscrire`, puis `Vivacite` à chaque transition.
- **Why:** c'est la définition déterministe qu'exige le doc (« l'app demande au moteur, le moteur répond »). Decision Gilles 2026-12-21.

### AD-6 — Tokens : estimation pour gouverner, usage pour dire vrai — [ADOPTED]
- **Binds:** stories budget, compteur E06-REQ-04, calibration fin P3.
- **Prevents:** compteur affiché inventé ; overflow de contexte silencieux ; dépendance tokenizer non calibrée au premier jet.
- **Rule:** gate de budget avant envoi sur estimation conservative `ceil(caractères/3)` ; vérité = `usage` serveur (`include_usage`), consignée à `turn_done` avec `tokens_est`, `ttft_ms`, `tok_s`. Budget effectif : `budget_tokens` optionnel par tier si présent, sinon constante provisoire **16 384**. Calibration fin P3 sur ~10 tours réels ; le résultat s'écrit dans la config app BMAStudio (XDG), jamais dans le schéma bmad-method.
- **Why:** deux nombres aux deux rôles — l'estimation protège le portefeuille local, l'usage informe l'utilisateur sans faux. Le mode estimation-seule survit si LM Studio n'émet pas d'usage (à vérifier au build). Decision Gilles 2026-12-21.

### AD-7 — Gate capacité : critères déterministes, geste explicite, verdict persisté — [ADOPTED]
- **Binds:** epic gate (id 2), écran Réglages, confiance accordée au modèle.
- **Prevents:** configuration silencieusement inapte ; évaluation automatique qui consomme des tokens (INV-1) ; verdict LLM non reproductible.
- **Rule:** corpus fixtures (probes outil + doc ≥ 32k avec needles) ; chemin évalué = celui que le modèle prend (natif ou JSON deux passes) ; « passé » = 3/3 probes outil conformes au schéma ET needles présents dans le résumé ; verdict persisté `_bmad-output/gate-capacite/<modele-slug>.json` ; carte Réglages au vocabulaire des dots + bouton « Évaluer le modèle ».
- **Why:** la conformité outil et les ≥ 32k utiles doivent être prouvés avant que le modèle mérite confiance — rejouable, pas jugé au feeling. Decision Gilles 2026-12-21.

### AD-8 — Multimodal différé au-delà de P3 — [ADOPTED]
- **Binds:** contrat UX E06 (frontière honnête du composer), trajectoire produit.
- **Prevents:** porter du poids vision dans un P3 qui doit prouver la chaîne texte ; schéma de ledger spéculeux.
- **Rule:** P3 texte seul — le composer n'accepte que `text/plain` ; image/vidéo collée ou déposée → ligne muted honnête (contrat E06, jamais un dot rouge). Le multimodal (images d'abord, pas vidéo) reste une décision programme : modèle vision servi côté LM Studio, gate étendu avec probes vision, stockage par référence, surface Sally. L'envelope `v:1` du ledger garde la migration v2 (parts) propre.
- **Why:** Gilles, 2026-12-21 — consigné dans [deferred-work.md](../../../../deferred-work.md) pour ne pas être oublié.

## Stack

Dépendances neuves de `bmad-engine` — versions vérifiées dans `Cargo.lock` le 2026-12-21 (toutes déjà dans l'arbre verrouillé, promovues en dépendances directes) :

| Name | Version | Rôle |
|---|---|---|
| tokio | 1.54.2 | Runtime current-thread d'engine (AD-2) — déjà tiré par reqwest. |
| reqwest | 0.12.28 | Client HTTP async + SSE (`features = ["json", "stream"]`, `default-features = false`) — pas de TLS au premier jet (cibles http LAN, même décision que `bmad-ui` ; à rouvrir si une cible HTTPS apparaît). |
| serde | 1.0.230 | Types wire dérivés (`Serialize`/`Deserialize`). |
| serde_json | 1.0.157 | Frames SSE, ledger JSONL, JSON du gate. |

Aucun autre paquet : session-id en `std` (SystemTime), SSE parsé par le parser pur de core (pas de crate `eventsource-*` — le format OpenAI est un sous-ensemble trivial de 4 lignes).

## Spine impact and deferred

**Spine :** pas d'arch-spine parent à mettre à jour (premier arch-epic). Le solution-design v2.0.0 reste le parent liant — ce doc n'introduit aucune contradiction ; son open question « budgets de contexte mesurés par tier » et celle du run UX E06 « méthode exacte de comptage » trouvent leur réponse en AD-6 (à annoter à leur prochaine révision, non bloquant).

**Deferred vers `bmad-build`** (plans de stories contre le code au build) : liste fichiers/tâches par story ; vérification curl de la compatibilité LM Studio (SSE + `include_usage` + frames d'erreur) en première story ; constantes de calibration après tours réels ; contenu du corpus fixtures du gate (doc needles) ; micro-passe Sally pour la carte gate des Réglages (non bloquant — vocabulaire dots existant) ; source unique de la hue avatar agent (E06 open question, Amelia).

**Deferred vers le programme :** multimodal → entrée [deferred-work.md](../../../../deferred-work.md) posée le 2026-12-21 (AD-8).

**Au slicing Sofia :** les IDs E06-REQ-01…05 se replient dans le fichier epic (open question du run UX) ; la section gate de ce doc peut être hébergée dans un doc propre si l'epic id 2 en ouvre un.

## Open questions

| Question | Owner | Bloquant ? |
|---|---|---|
| **Roster P3 du sélecteur d'agent — réglée 2026-12-21** : option A validée par Gilles — roster = membres à `skill` des `roster.toml` des modules installés, contrat en 7 points dans le [memo](../../../winston-proposition-roster-p3.md). Reste au slicing : replier la story du sélecteur (E06-REQ-01) avec ce contrat. | Sofia (slicing) | Non — question résolue, plus rien de bloquant. |
| Compatibilité LM Studio : `stream_options.include_usage`, formes des frames d'erreur, constrained decoding (grammaire) pour le repli JSON du gate. | Amelia/Winston — curl en première story P3 | Non — le design survit en mode estimation-seule et chemin natif seul. |
| Microcopy de la carte gate dans l'onglet Réglages figé. | Sally (micro-passe) | Non — vocabulaire dots existant réutilisable tel quel. |
| Constante de calibration budget (fin P3, ~10 tours réels). | Winston | Non — provisoire 16 384 en place (AD-6). |