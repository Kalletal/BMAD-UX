---
title: "BMAStudio — Solution Design : cockpit BMAD full Rust natif (egui)"
template: solution-design
version: 2.0.0
category: decisions
status: final
created: 2026-12-16
updated: 2026-12-25   # annotation additive Annexe A : révision AD-22 [ADOPTED] Gilles 2026-12-25 (record externals-p5) ; open question instance SearXNG clôturée
revision_note: "v2.0.0 — passe d'architecture post-UX v2 (handoff-winston-v2). Décision 1 inversée : rendu Rust natif, aucune WebView shippée ; décision moteur = egui/eframe + wgpu actée et validée Gilles 2026-12-16 ; couche IPC Tauri supprimée ; navigation rail 64 px + panneaux flottants en overlays intra-fenêtre (évolutivité multi-viewport notée) ; recherche web = switch SearXNG sans clé ; MCP stdio local seul."
companions:
  - sally-brief-connexion-inference.md         # brief one-page UX pour Sally — contrat connexion inférence, figé et inchangé en v2
sources:
  - ../prototypes/bmad-studio-native/handoff-winston-v2.md   # handoff UX v2 → Winston (contrats gelés)
  - ../prototypes/bmad-studio-native/EXPERIENCE.md           # experience spine v2 natif — gagne sur les autres docs en conflit surface
  - ../prototypes/bmad-studio-native/ux-quick-bmastudio-rust-native.md   # spec UX complète v2 (final)
  - ../prototypes/bmad-studio-native/mcp-settings-spec.md    # contrat clos écran MCP (stdio local, sélection par session persistée)
  - ../prototypes/bmad-studio/DESIGN.md        # tokens visuels — subsistent, transplantés tels quels dans le moteur natif
  - _bmad/scripts/config_utils.py              # système de tiers modèles BMad existant
  - _bmad/custom/config.user.toml              # couche utilisateur éditable
---

# BMAStudio — Solution Design : cockpit BMAD full Rust natif (egui)

## Table of Contents

- [Executive summary](#executive-summary)
- [Problem and constraints](#problem-and-constraints)
- [Options considered](#options-considered)
- [Proposed solution](#proposed-solution)
- [Integration and data flows](#integration-and-data-flows)
- [Operational and security posture](#operational-and-security-posture)
- [Rollout and risks](#rollout-and-risks)
- [Cost and effort](#cost-and-effort)
- [Open questions](#open-questions)

## Executive summary

BMAStudio est un cockpit plein écran, mono-fenêtre, qui lit un projet BMAD existant sur le disque (`_bmad/`, `.agents/skills/`, `_bmad-output/**`) **et exécute lui-même les agents** : moteur d'agent embarqué parlant directement au serveur d'inférence local. Trois décisions structurantes actées par Gilles : **Tauri 2** (cœur Rust + prototype HTML, 2026-12-15 — **inversée le même jour-là par la validation de l'UX v2**), **harness intégré** (le cockpit est une application complète, pas un habillage de CLI externes, D-1 2026-12-16), et **rendu natif Rust sans WebView shippée** (UX v2 validée sur comps le 2026-12-16). Le moteur de rendu est tranché : **egui/eframe** (décision 3, ci-dessous).

Design recommandé : **workspace Cargo, cœur en 4 crates — `bmad-core`, `bmad-watch`, `bmad-engine`, `bmad-ui`** — UI et logique dans un process unique. La suppression de Tauri supprime du même coup la couche IPC typée serde au profit de canaux internes (mpsc) : le surface de sérialisation entre UI et cœur disparaît, ce qui simplifie le build sans rien retirer au produit. Le poste le plus lourd reste `bmad-engine` — client OpenAI-compatible en streaming, boucle tool-calling bornée, gestion des sessions concurrentes ; deuxième poste apparu en v2 : **le craft des idiomes natifs** (titlebar dessinée, scrollbars overlay 8 px, tooltips custom, tween face-pop) dans `bmad-ui`.

Compromis accepté : le prototype HTML de validation est mort (supprimé le 2026-12-16 après validation, récupérable git `99a31d8`) — seuls ses tokens (`DESIGN.md`) subsistent, transplantsés dans le moteur natif ; contrepartie favorable — chrome OS, scrollbars système et focus rings web disparaissent de l'équation, et les contrats UX v2 (rail d'activités 64 px, Réglages en fenêtre flottante, trois états serveur uniques) se traduisent presque mot pour mot. Validation demandée : adoption de ce document, slicing tickets par Sofia après validation.

## Problem and constraints

**Driver.** Un projet BMAD réel existe sur le disque ; les vues existantes (viewers HTML) ne couvrent ni la lecture live, ni l'exécution. L'utilisateur veut une application complète : exécution des agents depuis la fenêtre, en **modèle local** — **Qwen4 servi par LM Studio sur le PC fixe de Gilles**, joint depuis le poste de travail via accès distant (LM Link). Modèle acté le 2026-12-16 ; sa conformité tool-calling reste à prouver au gate capacité (P3). L'UX v2 a ajouté la contrainte structurante : **l'app dessine elle-même son chrome** — aucun rendu WebView shippé, idiomes natifs contractuels dans [EXPERIENCE.md v2](../prototypes/bmad-studio-native/EXPERIENCE.md).

**Utilisateurs concernés.** Gilles — utilisateur solo, développeur, UI française. [ASSUMPTION: l'app reste mono-utilisateur et locale ; aucun serveur mutualisé n'est visé.]

**Contrats hérités à respecter (binding).**

| Réf | Contrainte | Source |
|---|---|---|
| INV-1 | **Zéro token au browsing/lancement** : aucun token consommé sans action explicite ; l'exécution vit derrière le bouton « Parler à X ». Le ping `/v1/models` est gratuit et n'enfreint pas ce principe. | EXPERIENCE.md v2 |
| INV-2 | **Jamais de faux vert** : un statut « en cours » exige une preuve (session moteur vivante, endpoint joignable) ; sinon « —/offline ». | EXPERIENCE.md v1/v2 |
| INV-3 | **Le filesystem est la base de données** : `_bmad/`, `.agents/skills/`, `_bmad-output/**` parsés directement, jamais recopiés dans un store interne. | EXPERIENCE.md v2 |
| C-1 | Les contrats visuel et comportemental priment sur ce document en cas de conflit surface ; en pratique **EXPERIENCE.md v2 gagne** (il gagne lui-même sur la spec du run). Le prototype CSS ne sert plus que de comps d'exploration — le prototype shipped sera dans le moteur natif, jamais en CSS. | décision projet + handoff-winston-v2 |
| C-2 | La configuration modèles BMad appartient à bmad-method : on lit `_bmad/config.toml` + `_bmad/custom/config.user.toml`, on n'invente pas de système parallèle. | `_bmad/scripts/config_utils.py` (vérifié) |
| C-3 | **Contrats UX v2 gelés** (non rouvrables sans décision produit nouvelle) : rail d'activités 64 px avec tooltips obligatoires ; Réglages = fenêtre flottante au-dessus du cockpit, jamais une page ; écran connexion inférence à 3 états uniques et zéro saisie libre ; MCP stdio local seul, sélection d'outils par session persistée, pas d'auth distante ni marketplace ; recherche web = switch simple SearXNG sans clé, éteint par défaut. | [EXPERIENCE.md v2](../prototypes/bmad-studio-native/EXPERIENCE.md) + [mcp-settings-spec.md](../prototypes/bmad-studio-native/mcp-settings-spec.md) |

**Hors périmètre v2.x initial** : analytics de latence, multi-serveurs d'inférence, auth MCP distante, marketplace de serveurs — la table ronde monte à 12 sièges (9 personas réels du repo + invitation), au-delà « Table complète ». Deux clarifications actées avec Gilles le 2026-12-16 subsistent : le chat streaming est cœur produit (D-1 harness intégré) ; l'outillage étendu (recherche web, serveurs MCP, multi-agents parallèle réel) reste planifié en phases P5/P6 (§ Rollout) borné par la whitelist de l'Annexe A. La preview markdown depuis toute surface entre au périmètre produit (P4).

## Options considered

**Décision 1 — framework UI (historique ; option A inversée le 2026-12-16).**

| Option | Strengths | Costs & risks | Issue |
|---|---|---|---|
| A — Tauri 2 : cœur Rust + frontend web | Prototype HTML et DESIGN.md réutilisés tels quels ; écosystème mûr, mono-binaire. | Webview (~10–30 Mo) shippée dans le binaire ; « full Rust » = cœur seulement. | ❌ **Inversée** : UX v2 gèle « pas de WebView shipped » (Gilles a validé les comps natifs 2026-12-16). |
| B — UI native pure (egui / slint) | Vrai mono-langage, un seul artefact plus petit ; chrome et motion 100 % app-drawn = exactement l'idioome UX v2. | Rejouer le design validé en code natif : coût de craft des idiomes. C'est devenu la décision 3 — arbitrage moteur tranché ci-dessous. | ✅ Retenue via décision 3 (egui/eframe). |
| C — Statu quo : terminal + viewers existants | Zéro build ; aucun risque. | Pas d'expérience cockpit ; le produit n'existerait pas. | ❌ |

**Décision 2 — modèle d'exécution des agents.**

| Option | Strengths | Costs & risks | Verdict |
|---|---|---|---|
| A — Moteur embarqué | Expérience unifiée : tout dans la fenêtre, zéro terminal ; sessions pilotées et visibles nativement ; pas de dépendance à un CLI tiers. Depuis la v2 native : UI et moteur dans le même process, IPC disparu. | `bmad-engine` devient le plus gros composant du build (boucle tool-calling, budget contexte, streaming). Risque qualité outillage des modèles locaux. | ✅ Décision D-1 Gilles 2026-12-16 : « vraie application complète ». Inchangée par la v2. |
| B — Délégation à un harness CLI (opencode…) | Moteur d'outils déjà testé ; P3 réduité à du spawn process. | Dépendance externe et son cycle de release ; expérience éclatée (sessions hors fenêtre). Rejet produit explicite. | ❌ Rejetée par le propriétaire produit, pas par necessity technique. |
| C — Statu quo terminal | Rien à construire côté exécution. | Incompatible avec l'intent « application complète ». | ❌ |

**Décision 3 — moteur de rendu natif (nouvelle, 2026-12-16 ; versions vérifiées au moment de la décision).** Critères imposés par les contrats UX v2 : chrome app-drawn intégral (titlebar + boutons fenêtre dessinés, zone drag), scrollbars overlay fines 8 px rail transparent, tooltips custom 150 ms, motion tween 120–180 ms avec le face-pop signature (.58s overshoot scale 1.075 + settle) ré-implémenté.

| Option | Strengths | Costs & risks | Verdict |
|---|---|---|---|
| **A — egui/eframe** (retenu ; [0.38.1, 2026-12-14](https://github.com/emilk/egui/blob/main/crates/eframe/CHANGELOG.md), cadence mensuelle) | Immediate-mode : chaque idiome v2 est du code direct — titlebar frameless + drag via interaction sur la zone dessinée, scrollbars overlay par peinture manuelle, tooltips et popups comme n'importe quel widget. Un seul langage de bout en bout ; rendu identique tous OS (le DESIGN.md définit déjà un style unique). Précédent : ArtCraft Native cite egui pour cet idioome. | Les trois idiomes signature sont à **crafter** soi-même — effort compté, pas risque. Sensation du face-pop en tween immediate-mode à valider sur le premier build vivant (rachat via comps jetable avant d'engager les vues). Typographie Inter via fonte chargée, moins « prête » que sur une stack web mais suffisante pour des tokens déjà définis. | ✅ Actée Gilles 2026-12-16, avec gate P1 : le premier comp vivant (titlebar + face-pop) est validé sensoriellement avant toute vue. |
| B — slint ([1.19, 2026-11-16](https://slint.dev/blog/slint-1.19-released)) | Animations déclaratives riches (spring intégrés), exemple officiel de titlebar custom + `WindowMoveArea`, blur panels récents (Skia/FemtoVG). | Une seconde langue (.slint markup) et une étape compileur dans le build ; le toolkit vise plutôt les contrôles native-looking alors que notre design est 100 % app-drawn. Chaque idiome v2 traverse la DSL : plus de friction craft au quotidien pour un gain d'animations dont egui n'a pas besoin ici. | ❌ Repli documenté : si la sensation du face-pop déçoit en P1 sur build vivant, la bascule slint reste envisageable — les contracts UI ne dépendent pas du moteur. |
| C — Tauri-crafté (après tout) | Réutiliserait le prototype HTML validé v1. | Contredit directement la décision UX v2 « aucune WebView shippée » — la v1 CSS est un comps d'exploration, jamais le prototype shipped. | ❌ Exclu par contrat produit. |

Le prix de D-1 et celui du craft natif sont assumés et documentés en « Cost and effort » : ce sont les échanges explicites confort produit ↔ volume de build, arbitrés par Gilles.

## Proposed solution

**Décision d'architecture : workspace Cargo, découpage par frontière de responsabilité — UI et logique dans un process unique.**

```mermaid
graph TD
    UI[bmad-ui<br/>egui/eframe + wgpu — vues, rail 64 px, overlays] <--> |canaux internes mpsc / events| APP[État app<br/>orchestration routes UI]
    W[bmad-watch<br/>notify + debounce] --> |snapshot vN (channel)| APP
    APP --> CORE[bmad-core<br/>modèles + parsers purs]
    APP --> ENG[bmad-engine<br/>boucle agent + sessions]
    FS[(filesystem projet BMAD)] --> CORE & W
    ENG --> |lecture bornée / écriture sous whitelist| FS
    LS[Serveur inférence local<br/>/v1/models, /v1/chat/completions streaming] <--> ENG
```

| Crate | Responsabilité | Règle dure |
|---|---|---|
| `bmad-core` | Modèles typés (Skill, Agent, Epic, Ticket, Session) + parsers purs : frontmatter SKILL.md, ticket tree, sprint-status.yaml, couches TOML `[core.models]`. Aucun type de ce crate ne dépend d'egui ni du moteur de rendu. | Aucune dépendance UI ni I/O write ; chaque artefact parse en `Result` typé. |
| `bmad-watch` | Watcher (crate `notify`) + debounce ; recomput complet du modèle d'app ; horodatage de fraîcheur. | Émet des **snapshots versionnés** (vN complets), jamais des diffs incrémentaux — l'état affiché ne peut pas diverger. Livrés par channel interne, plus d'event IPC sérialisé. |
| `bmad-engine` | Client OpenAI-compatible en streaming (reqwest + SSE) ; assemblage de contexte (system prompt = SKILL.md résolu + templates pertinents, fichiers projet récupérés sous budget tokens mesuré) ; boucle tool-calling : outils bornés — lire/écrire dans le périmètre autorisé du projet, exécuter `_bmad/scripts/*.py` via `uv run`, serveurs MCP stdio (Annexe A) ; gestionnaire de sessions concurrentes avec annulation ; ledger JSONL. | Outils en **liste blanche fixe** (jamais d'outil shell générique) ; écriture limitée à la whitelist de chemins ; toute sortie destructrice passe un bouton explicite de l'utilisateur. Seule crate qui exécute. |
| `bmad-ui` *(remplace le shell Tauri)* | Vues natives eframe : chrome app-drawn (titlebar + boutons fenêtre + drag zone), rail d'activités 64 px, barre de statut basse 26 px, scrollbars overlay 8 px, tooltips/popups custom 150 ms, tweens motion. **Une seule fenêtre OS** : « Réglages » et les panneaux de vues (Skills, Documents…) sont des overlays dessinés au-dessus du cockpit — le contrat UX (« jamais une page qui remplace la vue », « panneau flottant au-dessus du cockpit ») est satisfait visuellement sans viewports multiples. | Logique métier interdite ici ; uniquement rendu + intention utilisateur transmise par canal. Tokens transplantsés de `DESIGN.md` en style/Visuals eframe unique. Overlay intra-fenêtre acté (Gilles 2026-12-16) ; évolution multi-viewport notée en Open questions. |

La suppression du shell Tauri supprime la **surface IPC** : plus de contrat serde UI↔cœur à maintenir ; les événements (snapshots vN, fin de session, résultat ping) circulent par canaux mpsc typés dans le process. Le binaire devient un mono-artefact sans Webview embarquée (~10–30 Mo économisées).

**Configuration modèles — deux fichiers, deux propriétaires :**

1. `_bmad/custom/config.user.toml` (propriétaire : bmad-method) — tiers sémantiques `[core.models] quick/standard/deep/router`. Le moteur du cockpit consomme ces tiers directement pour ses sessions ; l'écran Réglages → Serveur d'inférence écrit uniquement dans cette couche utilisateur. [Note : les surcharges par harness `[core.models.<harness>]` restent supportées en lecture si un projet les utilise, mais le cockpit est lui-même le runtime — il résout d'abord le standard global.]
2. Config app du cockpit (propriétaire : BMAStudio) — connexion au serveur d'inférence : URL de base (`http://localhost:1234/v1` par défaut), clé API optionnelle, timeout 30 s ; serveurs MCP configurés (nom + commande stdio) et sélection d'outils par session (le défaut persistant selon [mcp-settings-spec.md](../prototypes/bmad-studio-native/mcp-settings-spec.md)) ; instance SearXNG pour la recherche web. Jamais dans `_bmad/`. [ASSUMPTION: clé stockée dans le trousseau OS si disponible, sinon fichier config documenté.]

**Contrôle capacité des modèles locaux.** Tous les skills BMad exigent du tool-calling fiable et ≥ 32k de contexte utile. Chaque modèle configuré passe un **gate d'évaluation minimal** (conformité au format d'outil + résumé long-contexte), rejoué depuis le corpus fixtures ; pour un modèle sans function-calling natif, repli sur un protocole JSON contraint à deux passes. Résultat du gate affiché dans les Réglages — jamais de configuration silencieusement inapte.

## Integration and data flows

**Flux lecture live (chemin nominal + dégradation) :**

```mermaid
sequenceDiagram
    participant FS as Fichiers projet
    participant W as bmad-watch
    participant A as État app (process UI)
    participant UI as Vues eframe
    FS->>W: événement notify (write atomique, debounce 300 ms)
    W->>W: recomput snapshot via bmad-core (Result par artefact)
    W->>A: Snapshot{version vN, etat complet, horodatage} — channel interne
    A->>UI: événement d'état → remplacement total de l'état affiché
    Note over UI: erreur de parse isolée → dot ambre barre de statut + horodatage des données affichées (INV-2)
```

Idempotence : la version vN remplace toujours l'état ; un event perdu se répare au prochain event ou au recompute complet au démarrage. Pas de file à rejouer, pas d'ordre critique — et depuis la v2 native, plus de sérialisation IPC entre les deux extrémités du channel.

**Flux exécution d'un agent :**

```mermaid
sequenceDiagram
    participant UI as Vues eframe
    participant ENG as bmad-engine
    participant LS as Serveur inférence local
    UI->>ENG: commande « Parler à X » / lancer le skill (action explicite, INV-1)
    ENG->>ENG: session ouverte + ledger JSONL ; contexte assemblé sous budget
    loop boucle agent (streaming)
        ENG->>LS: POST /v1/chat/completions (SSE) avec outils bornés
        LS-->>ENG: tokens streamés → canal interne → bulles de chat live
        ENG->>ENG: outil appelé ? lecture/écriture whitelist, uv run script, ou serveur MCP stdio coché pour la session
    end
    ENG-->>UI: fin de session : artefacts écrits, watch recompute le snapshot vN+1
```

Conséquence directe sur INV-2 : « session en cours » = session du moteur vivante en mémoire — définition désormais déterministe. Annulation disponible à tout moment depuis l'UI ; sessions concurrentes gérées par le gestionnaire (le badge Sessions et les dots pulsants lisent cet état, pas des devinettes).

**Flux de connexion au serveur d'inférence (contrat figé Sally, inchangé en v2) :** icône Réglages du rail → fenêtre flottante au-dessus du cockpit → onglet « Serveur d'inférence » pré-rempli (URL `http://localhost:1234/v1`, clé optionnelle, timeout 30 s) → bouton unique « Tester la connexion » → ping réel `GET /v1/models` côté Rust — seul appel réseau du flux, gratuit. Trois états uniques réutilisant les dots (`Test en cours` accent pulsé + bouton désactivé / `Connecté` vert + latence / `Injoignable` rouge avec wording par cas et Réessayer). Le modèle par défaut se choisit **uniquement dans la liste vérifiée** des modèles réellement chargés — zéro saisie libre, zéro requête modèle implicite.

**Flux serveurs MCP (contrat clos [mcp-settings-spec.md](../prototypes/bmad-studio-native/mcp-settings-spec.md)) :** au premier affichage de l'onglet, BMAStudio liste les serveurs stdio configurés sur la machine et teste chaque connexion avec le même langage que l'inférence (« Connecté » / « Injoignable — vérifie la commande »). Sélection d'outils **par session** : chips cochables par serveur (défaut = tout coché à l'ajout), la sélection devient le défaut des prochaines sessions, un override ponctuel au lancement ne réécrit pas le défaut. Chaque serveur stdio est un processus tiers affiché clairement en carte ; retrait toujours derrière confirmation explicite. Transport : **stdio local uniquement** — [ASSUMPTION: les transports distants MCP (HTTP/SSE) existent dans l'écosystème mais sont hors périmètre sans besoin réel ; réouverture du contrat uniquement sur demande explicite.]

## Operational and security posture

- **Exécution** : seule surface à risque = `bmad-engine`. Garde-fous durs : outils en whitelist fixe (pas d'outil shell générique), écriture confinée aux chemins autorisés du projet, scripts limités à `_bmad/scripts/*.py`, aucune concaténation de commande depuis l'UI ou le modèle. Chaque serveur MCP stdio est un processus tiers isolé dans sa carte et listé explicitement ; la sélection par session plafonne le nombre d'outils exposés (~10 visé).
- **Déterministe vs probabiliste** : parsing, résolution d'état et recommandation next-action (hero) restent déterministes. Le seul composant probabiliste est la boucle agent, bornée derrière INV-1 (action explicite), annulable, et dont les sorties ne s'exécutent jamais automatiquement hors whitelist (« Every command leaves as text »). Sans modèle joignable ou sans gate capacité passé : app 100 % fonctionnelle en lecture — fallback non-AI natif.
- **Réseau** : la cible v1 est un serveur sur le réseau de Gilles (LM Studio du PC fixe, joint via LM Link) — le contexte projet part donc sur le réseau local vers sa propre machine ; documenté pour l'utilisateur dans les Réglages. **Nouvelle destination sortante en P5** : l'instance SearXNG configurée par Gilles (auto-hébergée ou publique) reçoit la requête de recherche uniquement quand le switch est activé — éteint par défaut, « zéro recherche émise », cohérent zéro-token. Pas de télémétrie ; aucun autre appel sortant que le serveur d'inférence configuré et l'instance SearXNG opt-in. Si l'accès distant expose une URL publique au-delà du LAN : token d'authentification obligatoire côté serveur LM Studio et jamais d'exposition par défaut.
- **Sécurité locale** : données du projet jamais transmises hors du poste, sauf le serveur d'inférence configuré et la recherche SearXNG opt-in (le contexte part donc au modèle — documenté pour l'utilisateur) ; ledger sessions en clair dans `_bmad-output/` pour rester inspectable.
- **Coût maîtrisé côté tokens locaux** : budget de contexte par tier respecté par l'assemblage ; pas d'appel modèle implicite — la spec zéro-token survit à D-1, elle protège désormais le portefeuille d'inférence locale comme les quotas cloud.

## Rollout and risks

| Phase | Contenu | Critère de sortie |
|---|---|---|
| P1 — Chaîne verticale + comps vivants | Workspace 4 crates (`bmad-ui` = egui/eframe + wgpu), fixtures (`tests/fixtures/` = vraie install `_bmad/`), parser skills + vue catalogue bout en bout. **Premier lot d'idiomes natifs** : titlebar app-drawn + drag zone, scrollbar overlay 8 px, tooltip custom — et le **face-pop tween** sur un comp vivant (gate sensoriel validation UX v2). | Un skill affiché depuis le vrai disque, testé sur fixtures ; idiomes chrome P1 fonctionnels ; Gilles valide la sensation du face-pop sur build réel. [ASSUMPTION: échec de sensation → repli slint avant d'engager les vues.] |
| P2 — Vues cœur natives | Rail d'activités 64 px (icônes + tooltips obligatoires, dot live Sessions) ; Sprint/Kanban, ticket tree, Documents, Sessions en panneaux flottants au-dessus du cockpit permanent ; Réglages fenêtre flottante avec onglet Serveur d'inférence (contrat figé ci-dessus) et bandeau SearXNG posé. | 5 vues live + dégradation watcher visible dans la barre de statut ; navigation clavier complète (Ctrl+K, Ctrl+B, Esc, focus ring). |
| P3 — Moteur texte | `bmad-engine` v1 : chat streaming avec un agent pilote, sans outils ; budget contexte mesuré ; gate capacité sur le modèle local choisi. | Conversation fluide dans la fenêtre contre LM Studio, annulation fonctionnelle. |
| P4 — Boucle outils | Tool-calling borné (Annexe A cœur), exécution réelle d'un flux BMAD complet de bout en bout ; preview markdown cliquable depuis chat/Documents ; gestionnaire multi-sessions avec annulation ; palette Ctrl+K opérationnelle sur skills/agents réels. | Un skill exécute ses scripts et écrit ses artefacts dans `_bmad-output/`, vus live par le watch. |
| P5 — Outils externes gategardés | Recherche web : switch SearXNG sans clé en Réglages (éteint par défaut) ; client MCP (`rmcp`) **stdio local seul** : ajout de serveurs, chips d'outils par session avec persistance du défaut, garde-fou anti-injection. | Un serveur MCP stdio ajouté apporte ses outils filtrés à une session et le défaut survit au redémarrage ; recherche web testée derrière activation explicite du switch. |
| P6 — Multi-agents parallèle réel | N sessions concurrentes du gestionnaire (déjà prévue), vues parallèles et annulation groupée dans la table ronde (ellipse auto-extensible jusqu'à 12 sièges) ; mesure débit Qwen4/serving local avant engagement de latence. | Deux agents tournent en concurrence, dots pulsant indépendamment, annulation globale fonctionnelle. |

Rollback : chaque phase est additive ; régresser = revenir au tag précédent, aucun état migré (filesystem = DB). [ASSUMPTION: tags git par phase.] La v1 HTML/CSS supprimée reste récupérable (git `99a31d8`) comme référence de design tant que `DESIGN.md` pilote les tokens.

| Risque | Mitigation |
|---|---|
| Craft des idiomes natifs sous-estimé (titlebar, scrollbars overlay, tooltips à peindre soi-même) | Lot d'idiomes isolé en tête de P1 et validé avant toute vue ; budget explicité dans « Cost and effort ». [ASSUMPTION: chiffrage Sofia au slicing.] |
| Sensation du face-pop (.58s overshoot + settle) en tween immediate-mode | Gate comps vivant en sortie P1 — validation sensorielle Gilles sur build réel avant d'engager les vues ; repli documenté slint (contrats UI moteur-indépendants). |
| Tool-calling peu fiable selon le modèle local | Gate d'évaluation avant configuration ; protocole JSON contraint en repli ; P3 prouve la chaîne texte avant d'engager les outils. |
| Pression sur le contexte (templates BMAD volumineux) | Assemblage sous budget mesuré par tier, récupération sélective des fichiers plutôt que déversement intégral ; métrique de tokens visibles dans l'UI. [ASSUMPTION: budgets chiffrés après mesure réelle.] |
| Dérive du format BMad casse les parsers | Corpus fixtures + tests de régression ; parsing défensif `Result`/artefact ; parser épinglé contre une version de bmad-method. |
| Périmètre moteur en croissance | Les outils restent la whitelist de l'Annexe A — tout ajout passe par une révision du doc, pas dans le code. |
| Explosion d'outils MCP dégradant un modèle local | Sélection serveurs/outils par session avec persistance ; budget ~10 outils actifs visé. [ASSUMPTION: seuil mesuré en P5.] |
| Latence multi-agents : inférence sérialisée côté LM Studio | Concurrence = orchestration réelle, débit borné par le serving ; mesurer avec Qwen4 avant toute promesse de latence. |
| Injection via contenu web (SearXNG) ou MCP stdio dans la boucle agent | Contenu externe marqué non fiable ; jamais déclencheur d'un outil enchaîné sans confirmation utilisateur (garde-fou dur P5). |

**Relectures :**

| Approver | Area | Status |
|---|---|---|
| Gilles | Produit, décisions : Tauri 2026-12-15 → **inversée par l'UX v2 validée le même jour** ; harness intégré D-1 (inchangé) ; rendu natif sans WebView + moteur egui/eframe (actés 2026-12-16) ; validation de la relecture finale du doc v2.0.0 (points overlays, chiffrage UI, gate P1) | ✅ actées — ✅ doc validé Gilles le 2026-12-16 |
| Sally | Contrats écran connexion inférence (figé, inchangé en v2) et onglet MCP ([mcp-settings-spec.md](../prototypes/bmad-studio-native/mcp-settings-spec.md), status `final` validé par Gilles le 2026-12-16) | ✅ contrats remis et clos ; ⏳ comp vivant des idiomes en P1 (conjointement avec Winston) |
| Sofia | Slicing tickets du programme depuis ce doc — périmètre P3/P4 révisé à la hausse par D-1, P1 augmenté du lot d'idiomes natifs | ✅ doc validé — slicing prêt à lancer |

## Cost and effort

- **Moteur d'effort n° 1** : `bmad-engine` (P3 + P4), premier poste du build devant parsers et vues — inchangé par la v2.
- **Nouveau poste apparu en v2** : le craft UI natif dans `bmad-ui` — idiomes signature (titlebar, scrollbars overlay, tooltips, tweens) puis chaque vue rejouée sans prototype CSS réutilisable. Lot d'idiomes P1 ≈ 1 semaine, vues natives ≈ 2 semaines pour un seul développeur à outillage Rust maîtrisé — chiffrage relu et accepté par Gilles le 2026-12-16 ; Sofia reste propriétaire du re-chiffrage au slicing ; l'estimation v1 « Tauri + HTML » n'est plus valable.
- **Coût d'infra** : zéro service hébergé ; coût variable = électricité/GPU du poste local. L'instance SearXNG opt-in est auto-hébergeable à coût nul ou une instance publique gratuite — aucun fournisseur payant depuis la décision sans-clé. La mesure de tokens par session dans l'UI rend le coût visible plutôt que caché.
- **Dépendances externes** : egui/eframe 0.38 (wgpu) ; LM Studio sur le PC fixe avec streaming SSE et function-calling actif pour Qwen4 (parseur d'outils à vérifier dans la config de serving) ; latence réseau LAN à mesurer en P3 ; `rmcp` pour le client MCP stdio en P5 ; `uv` présent pour les scripts BMad — déjà requis par l'écosystème.

## Open questions

| Question | Owner | Needed by |
|---|---|---|
| Évolution possible : passer Réglages et panneaux de vues en vraies fenêtres OS (multi-viewport eframe, détachables/déplaçables) — écarté pour l'instant au profit des overlays intra-fenêtre (Gilles 2026-12-16) ; à rouvrir seulement si un besoin réel de fenêtre détachable apparaît. | Gilles + Winston | non bloquant |
| Sensation du face-pop et des tweens sur le premier comp vivant (gate sortie P1) — si échec, bascule slint avant d'engager les vues. Le choix retenu reste egui ; ce gate ne réouvre que cet unique point. | Gilles + Winston + Sally | fin P1 |
| Thème light : conservé ou abandonné en v2 natif ? [ASSUMPTION: abandonné — dark-first renforcé par l'absence de chrome système à contrôler.] | Gilles | avant P2, non bloquant |
| Instance SearXNG retenue : auto-hébergée sur le PC fixe ou instance publique ? — **RÉGLÉE 2026-12-25 : auto-hébergée sur le PC fixe** (décision Gilles ; recette de mise en place + piège `format=json`/403 au record AD-22 point 7). Le switch reste éteint par défaut dans les deux cas. | Gilles + Winston | ~~début P5~~ — closée 2026-12-25 |
| Faire passer le gate capacité à Qwen4 (tool-calling conforme + contexte utile ≥ 32k tel que servi par LM Studio, params de serving inclus) et le surmonter si échec. Modèle choisi : ✅ Qwen4/LM Studio (2026-12-16). | Gilles + Winston | début P3 |
| Budgets de contexte mesurés par tier après premières sessions réelles sur LM Studio. | Winston | fin P3 |
| Clé API serveur d'inférence : trousseau OS vs fichier config selon la plateforme retenue en P1. | Winston | fin P1 |
| Débit réel multi-agents avec Qwen4 sur le serving LM Studio du PC fixe (batching/VRAM). | Winston | début P6 |

## Annexe A — Inventaire d'outils moteur (contrat whitelist)

Dérivé du scan des 31 skills installés et des scripts `_bmad/scripts/` (2026-12-16), révisé pour la v2 native : les capacités de `bmad-engine`, en union de ce que l'écosystème BMad appelle réellement. Tout ajout ultérieur passe par une révision ici.

**Cœur P4 — décompté sur les appels réels des skills actuels :**

| Outil | Périmètre autorisé | Preuve d'usage dans les skills |
|---|---|---|
| `read_file` / `glob` | racine projet : `.agents/`, `_bmad/`, `_bmad-output/**`, docs ; garde de taille max | SKILL.md, templates, docs projets |
| `write_artifact` | `_bmad-output/**` uniquement | artefacts de facilitation (docs, PRD…) |
| `run_script` | `uv run _bmad/scripts/*.py` + scripts des modules, arguments validés par schéma | resolve_customization ×24, resolve_config ×18, knowledge.py ×10, render_skill/list_templates/progress, tickets.py, roster/party/personas, ideas.py |
| `update_state` | états tickets + ledger sessions, chemins whitelistés | ticket tree, vue Sessions |

**P5 — externes gategardés (contrats v2) :**

| Outil | Condition d'activation | Garde-fou dur |
|---|---|---|
| `web_search` + `fetch_url` | **switch simple « Recherche web des agents »** en Réglages, moteur SearXNG sans clé (instance configurée par l'utilisateur) ; éteint par défaut — zéro recherche émise. Tavily/Brave/Exa exclus : clés requises. | contenu marqué non fiable, jamais déclencheur d'un enchaînement d'outils sans confirmation utilisateur |
| outils MCP (serveurs **stdio local** via crate `rmcp`) | ajout explicite du serveur en Réglages (nom + commande stdio) ; pas de transport distant, pas d'auth, pas de marketplace | sélection serveurs/outils par session avec persistance du défaut (~10 outils actifs visé) ; chaque processus tiers affiché clairement en carte |

**Révision AD-22 ([ADOPTED] Gilles 2026-12-25 — record externals-p5) : contrat de dispatch des outils externes.** Les externes gategardés entrent dans la boucle bornée E08 par le seam unique (AD-9/AD-11) — aucun contournement possible. Détail du contrat : [decision-record-externals-p5.md](../program-bmastudio-cockpit/tickets/initiative-gated-externals/tickets/epic-mcp-stdio/decision-record-externals-p5/decision-record-externals-p5.md) (AD-22).

- **Nommage** : les outils MCP sont exposés au modèle sous `<serveur>__<outil>` ; les noms cœurs, `web_search` et `fetch_url` sont réservés ; une collision est un refus typé `collision_nommage` à l'assemblage — jamais d'ombre silencieuse.
- **Filtrage** : seuls les outils de la sélection effective de la session sont publiés ET exécutables ; tout appel hors sélection est un refus typé `outil_non_selectionne`, tracé au ledger, jamais exécuté (« jamais tout-en-um » tenu au dispatch).
- **Marquage non fiable** : tout résultat externe (MCP, SearXNG) part au fil préfixé `[CONTENU EXTERNE NON FIABLE — source: …]` et est consigné `externe: true` + `source` au ledger et aux événements (champs additifs AD-14).
- **Taint du tour** : dès qu'un résultat externe entre dans un tour, tout appel d'outil ultérieur du même tour exige l'approbation explicite (`ApprobationRequise`, surface AD-13) — le contenu externe n'est jamais déclencheur d'un enchaînement sans confirmation utilisateur ; le taint se réinitialise à chaque tour utilisateur.
- **Bornes** : arguments ≤ 256 KiB ; résultats texte ≤ 64 KiB avec marqueur de troncature ; sondes MCP 30 s, appels MCP 120 s, recherche SearXNG 15 s, arrêt SIGTERM borné 2 s — valeurs PROPOSÉES, recalibrage pilote (discipline AD-10).
- **Cycle de vie** : spawn uniquement sur geste (sonde, premier appel d'un tour) ; arrêt SIGTERM borné + repli SIGKILL ; toute clôture tracée au JSONL `_bmad-output/mcp/serveurs.jsonl` (discipline bug id 11 appliquée aux processus tiers).
- **Seuil ~10 outils actifs** : ASSUMPTION l.193 mesurée en E12 S3 sur le LM Studio réel (protocole AD-22 point 6) ; l'interprétation du résultat appartient à Gilles.

**P6 — orchestration :** N sessions concurrentes du gestionnaire (mêmes outils, contextes séparés), annulation groupée. Débit borné par l'inférence locale sérialisée.

**Hors périmètre même après P6 sans nouvelle décision** : agents sur d'autres machines, écriture hors racine projet, outils shell génériques, MCP distant avec auth et marketplace de serveurs.