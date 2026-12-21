---
title: 'Une conversation live, annulable à tout moment'
type: feature
ticket: 1
created: '2026-12-21'
status: built
baseline_revision: b365dbd79a15d177781587af84b544c442991560
route: full
route_source: auto
risk: high
review: thorough
review_source: pinned
lenses_ran: [blind-hunter, edge-case-hunter, verification-gap, intent-alignment]
review_loop_iteration: 0
context:
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/ux-epic-chat-natif/EXPERIENCE.md
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/arch-epic-chat-moteur-texte/arch-epic-chat-moteur-texte.md
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/winston-proposition-roster-p3.md
  - _bmad-output/prototypes/bmad-studio/DESIGN.md
  - _bmad/scripts/roster.py
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E06-REQ-01, E06-REQ-02, E06-REQ-05 · INV-1, INV-2, INV-3 (okrs : aucun)

**Problem:** Le cockpit n'a ni moteur ni chat : `bmad-engine` est une coquille vide et le panneau Sessions reste son placeholder honnête « — hors ligne » (E04-REQ-04). Gilles ne peut pas parler à son modèle local dans la fenêtre.

**Approach:** Faire naître `bmad-engine` v1 (AD-1…AD-6 : runtime tokio current-thread, client SSE OpenAI-compatible avec idle timeout par frame, gestionnaire de sessions à handles, ledger JSONL AD-4, vivacité AD-5) avec ses parsers purs dans `bmad-core` (AD-1), puis ouvrir la surface chat native au contrat EXPERIENCE.md : sélecteur d'agent inline dans Sessions (roster P3 option A — membres à `skill` des `roster.toml` lus en direct), panneau chat 720×min(600,84vh) empilé au-dessus, états K0–K4, règle d'or **le texte partiel ne disparaît jamais**. UI↔moteur : `std::sync::mpsc` typé (`EngineCommand`/`EngineEvent`), pompage chaque frame (idiome `ping.rs`).

## Boundaries & Constraints

**Always:** INV-1 (zéro token hors geste explicite ; exactement un `POST /v1/chat/completions` SSE par envoi, zéro retry auto) · INV-2 (dot live ⇔ handle moteur ouverte ; l'UI ne devine jamais la vivacité — événements `Vivacite` seuls) · INV-3 (ledger JSONL en clair `_bmad-output/chat/<session-id>.jsonl`, engine seul writer, flush par ligne, aucune rotation P3) · contrat Réglages/connexion FIGÉ (vocabulaire dots + wordings réutilisés mot pour mot, jamais modifiés) · catalogue/rail/pile Esc hérités E03/E04 sans régression · `bmad-core` : zéro dépendance, std seul, pas d'I/O en écriture · aucun nouveau token hors DESIGN.md.

**Never:** boucle tool-calling (P4) · multimodal (AD-8 différé — composer texte seul) · preview markdown (P4) · surface de latence UI (mesure ledger seulement) · lignes Sessions avec dots/coût/totaux et « · X % du contexte » (E06-REQ-03/04 = S2 — le moteur émet les seams `Vivacite`/usage dès S1, l'affichageSessions attend S2) · changement du comportement Sessions « — »/offline et du dot rail FAINT avant S2 (sauf le bouton « ＋ Nouvelle conversation » + sélecteur inline) · retry automatique · appel modèle à l'ouverture du chat · édition/suppression de messages (immuables P3) · rotation/purge du ledger.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| E06-REQ-01 | Sélecteur inline | Clic « ＋ Nouvelle conversation » dans Sessions | Corps de Sessions remplacé sur place par le sélecteur ; « ← Sessions » revient ; aucune couche OS | Roster vide : microcopy contractuelle (EXPERIENCE § sélecteur), pas d'impasse rouge |
| E06-REQ-01 | Roster depuis le disque | Ouverture du sélecteur | Scan `.agents/skills/*/roster.toml` en direct (INV-3) ; membres à `skill` dont le répertoire skill existe ; ligne 40 px avatar hue + name(800) + title caption ; ↑↓/Entrée/Esc | `roster.toml` corrompu : module écarté isolément (esprit EDGE_CORRUPT), les autres restent listés |
| E06-REQ-01 | Ouverture au-dessus | Clic ou Entrée sur un agent | Chat 720×min(600,84vh) clamp min(94vw), au-dessus de Sessions (cascade +30,+26), tween 120–180 ms SANS face-pop ; Esc referme chat puis Sessions ; backdrop = referme le haut | Clamp écran, jamais de hors-écran |
| E06-REQ-01 | Zéro appel à l'ouverture | Chat ouvert, aucun message | Aucun POST ; en-tête « rien n'est envoyé avant ton premier message » ; salutation canned + cartes-suggestions, dot FAINT statique | Jamais de génération à l'ouverture (INV-1) |
| E06-REQ-01 | Composer qui pousse | Composition > 2 lignes | pill→`rounded.md`, pousse vers le haut jusqu'à 6 lignes (~150 px) puis scroll interne ; le fil réduit (flex), panneau stable | Entrée ignorée en streaming ; Maj+Entrée = saut de ligne |
| E06-REQ-01 | Presse-papiers honnête | Collage texte riche/multi-lignes | Inséré tel quel en texte brut (richi stripé), jamais d'envoi | Image/fichier collé : ligne muted contractuelle, s'efface à la prochaine saisie réelle, jamais de dot rouge |
| E06-REQ-01 | Carte conditionnelle | Agent choisi sans skill sur disque | Carte « Lancer ton skill habituel » masquée | Filtre roster P3 garantit le skill : condition implémentée honnêtement quand même |
| E06-REQ-02 | Attente 1er token | Premier message envoyé | Ledger `session_start` + `message{user}` ; trois points accent pulsés (1.6 s) ; « ■ Arrêter » disponible | — |
| E06-REQ-02 | Streaming live | Frames SSE arrivent | Bulle grossit au vrai flux + caret accent pulsant en fin ; micro-caption tokens (estimation `ceil(car/3)`) compte en en-tête, masqué tant que 0 token | `data:{"error":…}` en milieu de flux → `ErreurFlux{code,msg}` |
| E06-REQ-02 | Annulation demandée | Clic « ■ Arrêter » en plein flux | « Arrêt en cours… » jusqu'à l'acquit `TourAnnule` ; puis partiel conservé + ligne FAINT « Réponse interrompue à ta demande. » ; composer actif ; ledger `message{partiel:true}` + `turn_abort` | `select!(stream, signal)` droppe la réponse (ferme le TCP) — aucun retry |
| E06-REQ-02 | Coupe milieu de flux | Connexion coupée en pleine réponse | Ligne rouge famille connexion (wording EXPERIENCE § états, mot pour mot) sous la bulle partielle + Réessayer ; ledger `turn_error` ; partiel jamais effacé | Wording figé réutilisé tel quel |
| E06-REQ-02 | Timeout par frame | Aucune frame dans les 30 s précédentes (remis à zéro à chaque frame) | « Pas de réponse du serveur depuis 30 s — Réessayer » ; ledger `turn_error` ; partiel conservé | Timeout connexion = `timeout_s` Réglages ; pas de timeout total |
| E06-REQ-02 | Erreur serveur typée | HTTP ≠ 200 avant stream, ou code d'erreur serveur | Ligne rouge citant le code (famille `CasEchec` + `ErreurFlux`, `CoupeInattendue`) + Réessayer ; partiel conservé | — |
| E06-REQ-02 | Réessayer même tour | Clic Réessayer | Même `tour` relancé (`tentative`+1), message utilisateur JAMAIS dupliqué au ledger ; bulle partielle précédente garde FAINT « première tentative interrompue » ; ligne d'erreur effacée | Un geste = un appel (INV-1) |
| E06-REQ-02 | Bloc vide re-évalué | Aucun modèle choisi (`modele` vide) | Bloc centré « Aucun modèle n'est encore choisi… » + « Ouvrir les Réglages », composer désactivé ; re-évalué au retour de focus (fermeture Réglages) | Pas d'impasse périmée |
| E06-REQ-02 | Scroll ancré | Flux qui défile | Suit le flux tant qu'on est en bas ; scroller vers le haut pause, revenir en bas reprend ; caret dans la dernière bulle | Jamais de rappel brutal |
| E06-REQ-05 | Arc d'honnêteté | États de session | En-tête : « rien n'est envoyé avant ton premier message » → « session en cours · suivie dans Sessions » ; 3e temps à la relecture (S2) | Voix française chaude verbe-first |
| INV-1 | Un geste, un appel | Observation réseau après envoi | Exactement un `POST /v1/chat/completions` SSE (`stream:true`, `stream_options.include_usage`) ; zéro retry auto | — |
| INV-3 | Ledger écrit à chaque tour | Fin/abort/erreur de tour | Kinds AD-4 : `session_start`, `message`, `turn_done{usage,tokens_est,ttft_ms,tok_s}`, `turn_abort`, `turn_error` ; session-id `<YYYYMMDD-HHMMSS>-<4hex>` ; envelope `{"v":1,"ts",kind}` | Usage serveur absent (T1) → estimation-seule : `tokens_est` seul, jamais de faux usage |
| INV-2/AD-5 | Shutdown propre | Fermeture app avec session ouverte | `Quitter` → `session_end{raison:"app_exit"}` par session ouverte puis arrêt ; redémarrage → plus de handle, plus de live | Mort sans session_end → « non clôturée » (affiché en S2) |

</frozen-after-approval>

## Code Map

- `bmad-engine/src/lib.rs` -- coquille vide : le moteur v1 naît ici (AD-1 : transport HTTP/SSE, gestionnaire de sessions, assemblage, budget, writer ledger).
- `bmad-engine/Cargo.toml` -- promouvoir tokio (rt/time/macros/sync/net), reqwest (async, json+stream, default-features=false, pas de TLS), serde, serde_json — versions déjà dans `Cargo.lock` (AD-2/Stack).
- `bmad-core/src/lib.rs` -- accueillir les modules purs : `sse` (parseur frames), `wire` (types OpenAI serde), `roster` (parseur `[[members]]`), `ledger` (enregistrements AD-4). Zéro dep, std seul.
- `bmad-core/src/ticket_tree.rs` -- précédent du sous-ensemble TOML maison (réutiliser la discipline pour `roster.toml`, zéro dep).
- `bmad-core/src/skill.rs` -- `read_skill` (ligne 74) résout le SKILL.md de l'agent = system prompt ; `scan_skills_dir` = idiom scan premier niveau pour le filtre « skill présent sur disque ».
- `bmad-ui/src/main.rs` -- câblage : spawn moteur au boot, pont mpsc std, pompage `EngineEvent` chaque frame (idiome `ping_rx` lignes 551–579), touches Esc/Entrée (lignes 619–637), `Quitter` à la fermeture.
- `bmad-ui/src/rail.rs` -- `Couche` (ligne 123) + `geom_couche` (ligne 597) + `dessiner_couches` (ligne 685) : ajouter `Couche::Chat` (géométrie dédiée, precedent `Couche::Reglages`) ; `peindre_panneau_sessions` (ligne 629) gagne le bouton « ＋ Nouvelle conversation » + l'état sélecteur inline. Constantes SESSIONS=4, cascade 30/26, PANNEAU_W/H 680×540 (tickets_view.rs:300) non touchées.
- `bmad-ui/src/ping.rs` -- idiom canal mpsc typé + `CasEchec` (lignes 12–27) étendu par le moteur (+`ErreurFlux`, `CoupeInattendue`) ; wordings figés (ligne 100) réutilisés tels quels ; `classer_err` comme modèle.
- `bmad-ui/src/reglages.rs` -- `EtatReglages{url,cle,timeout_s,modele}` (ligne 56) = config effectif du moteur ; `charger()`/`enregistrer()` (lignes 167–174). Attention : `timeout_s = 1` traîné sur disque (résidu tests E05) — remise à 30 avant démo réelle.
- `.agents/skills/*/roster.toml` -- source roster P3 (4 modules installés ; `[[members]]` code/skill/name/icon/title/intro/persona) ; `_bmad/scripts/roster.py` (lignes 191–198) = sémantique `installed` de référence.
- `_bmad-output/prototypes/bmad-studio/DESIGN.md` -- tokens : chat-bubble-me/ai (lignes 75–76), panel-2-dark, accent-soft, rounded.md/lg, motion hors signature.

## Tasks & Acceptance

**Execution:**
- [x] (curl LM Studio réel) -- vérifier SSE + `stream_options.include_usage` + formes de frames d'erreur sur `http://100.122.213.77:1234/v1` ; consigner dans Implementation Notes ; absence d'usage → mode estimation-seule (AD-6 survit) -- touch point approuvé par l'arch-epic, une requête explicite = INV-1 respecté.
- [x] `bmad-core/src/sse.rs` + `wire.rs` -- parseur de frames SSE pur (lignes `data:`, `[DONE]`, defensif) + types wire serde (request/stream chunk/usage/error) -- tests fixtures, zéro réseau.
- [x] `bmad-core/src/roster.rs` -- parseur `[[members]]` + filtre installed (skill présent sur disque) + scan `.agents/skills/*/roster.toml` -- module corrompu écarté isolément ; hue avatar = hash déterministe du `code` (memo Winston pt 3, confirmé au build).
- [x] `bmad-core/src/ledger.rs` -- enregistrements AD-4 typés (envelope v:1, kinds, session-id) -- purs, tests fixtures.
- [x] `bmad-engine` -- module moteur : pont `EngineCommand`/`EngineEvent` (mpsc std borné 32), thread runtime tokio current-thread, gestionnaire sessions (registre handles = seule preuve INV-2, `Souscrire`→snapshot `Vivacite`), pipeline de tour (assemblage system=`read_skill` + historique session, gate budget `ceil(car/3)` ≤ 16 384, POST SSE timeout connexion `timeout_s` + idle 30 s PAR frame, `select!(stream, annulation)`, mesure ttft_ms/tok_s, correction usage), writer ledger AD-4 (flush par ligne), `Quitter`→`session_end` -- AD-2/AD-3/AD-4/AD-5.
- [x] `bmad-engine/tests` -- intégration sans réseau vrai : stub SSE (TcpListener 127.0.0.1) couvrant flux nominal+usage, annulation en plein flux, timeout frame, erreur milieu de flux, HTTP≠200, retry même tour (pas de duplication user), shutdown -- chaque cas de la matrice au niveau moteur.
- [x] `bmad-ui/src/main.rs` -- spawn moteur au boot (aucun appel réseau au boot), pompage événements + repaint (idiome wake des watchers), commandes Envoyer/Annuler/Souscrire/OuvrirSession, `Quitter` à la fermeture -- logique métier interdite dans bmad-ui : le shell transmet des intentions.
- [x] `bmad-ui/src/rail.rs` -- `Couche::Chat` + géométrie 720×min(600,84vh) clamp 94vw + tween 120–180 ms sans face-pop ; Sessions : bouton « ＋ Nouvelle conversation » + sélecteur inline (roster en direct, ↑↓/Entrée/Esc, « ← Sessions », état vide contractuel) -- Esc/chat/backdrop : chat d'abord puis Sessions.
- [x] `bmad-ui/src/chat.rs` (nouveau module) -- panneau chat : en-tête (avatar hue hash(code), nom, rôle, arc d'honnêteté, micro-caption tokens vivante masquée à 0, ✕), fil (bulles chat-bubble-me/ai, salutation canned + cartes-suggestions avec cartes conditionnelles, caret pulsé, trois points 1.6 s, lignes FAINT/rouge typées, Réessayer), composer (pousse 1→6 lignes, pill→rounded.md, Entrée/Maj+Entrée, collage brut + refus non-texte muted, focus ring accent), « ■ Arrêter »/« Arrêt en cours… », bloc vide « Ouvrir les Réglages » re-évalué au focus, scroll ancré -- sémantique testable dans le module (discipline reglages/rail).
- [x] tests purs UI -- parse/statuts du chat (états, wordings réutilisés, estimation tokens) sans egui réseau -- extension de la discipline `#[cfg(test)]` des modules.

**Acceptance Criteria:**
- E06-REQ-02: WHEN l'app est fermée avec une session ouverte, le moteur shall avoir écrit `session_end{raison:"app_exit"}` avant l'arrêt (ledger vérifiable par `cat`).
- INV-1: WHEN le chat s'ouvre et qu'aucun geste n'a lieu, le système shall n'émettre aucune requête modèle (observable : pas de POST au boot ni à l'ouverture).
- Global: WHEN la suite de tests workspace est lancée, elle shall être verte (nouvellement ajoutés inclus), sans régression des tests existants.
- Global (AGENTS.md 2026-12-17): la revue shall inclure la vérification visuelle et fonctionnelle du rendu réel — captures K0–K4 + sélecteur + pile, tour réel contre LM Studio, annulation en plein flux, serveur coupé en pleine réponse.

## Implementation Notes

### 2026-12-21 — implémentation S1 (agent)

**Vérification curl LM Studio (tâche 1, geste explicite INV-1)** — `http://100.122.213.77:1234/v1` joignable ; `stream_options.include_usage` supporté : chunk final `choices:[]` portant `usage{prompt_tokens,completion_tokens,total_tokens}`, terminaison `data: [DONE]`, frames `data: {…}`. Le modèle émet aussi `delta.reasoning_content`/`reasoning` → le client ne consomme QUE `delta.content` (wire.rs). Usage serveur présent → mode nominal ; l'estimation-seule (AD-6) survit quand même (chemin couvert aux tests).

**Déviations de la pile (documentées, non renegotiées avec l'humain)** :
1. `serde`/`serde_json` ajoutés à `bmad-core` — le plan exige « types wire serde » dans `bmad-core/src/wire.rs` alors que la frontière gelée dit « zéro dépendance, std seul » ; tranché pour serde (crates de données pures déjà dans l'arbre verrouillé ; la règle dure « pas de dépendance UI, pas d'I/O en écriture » tient).
2. `libc` promu dans `bmad-engine` pour `localtime_r` (ts ISO 8601 LOCAL du ledger, contrat AD-4) — précédent bmad-ui ; le stack du plan disait « aucun autre paquet ».
3. `futures-util` promu dans `bmad-engine` (`StreamExt::next` pour le `select!` d'annulation) — déjà dans l'arbre verrouillé.
4. `EngineCommand::Configurer { url, cle, timeout_s }` : variante AJOUTÉE (absente de la table arch) car le moteur ne doit pas lire la config app lui-même ; envoyée au boot + à chaque édition Réglages (`cle_config` ne couvre que url/clé/timeout_s). `Envoyer { texte: Option<String> }` : `None` = « Réessayer » même tour (tentative+1, message utilisateur jamais dupliqué).

**Ratification post-build (Gilles, 2026-12-21)** — Q2 : la déviation #1 (`serde`/`serde_json` dans `bmad-core`) est ratifiée ; les déviations #2–#4 (`libc`, `futures-util`, variante `Configurer`) demeurent consignées, sans objection.

**Choix techniques consignés** :
- `GestesPile` (rail.rs) remplace le retour `reglages::Gestes` de `dessiner_couches` (champs `clic_ping`/`fermer` conservés + chat/sessions).
- Hue avatar : FNV-1a du `code`, valeurs figées aux tests.
- Détection collage non-texte : snapshot du composer au Ctrl+V, verdict au relâchement des modificateurs (heuristique pragmatique — egui ne donne pas le type du presse-papiers).
- Bulle utilisateur poussée par le shell au geste d'envoi (aucun event moteur ne porte le texte envoyé) ; « Réessayer » n'en pousse jamais une deuxième.
- Shutdown : eframe 0.31 n'a pas de hook `on_close` — `impl Drop for BmaStudioApp` envoie `Quitter` puis attend l'acquit `fini` (3 s).

**Revue visuelle obligatoire AGENTS.md (2026-12-21, captures dans `_bmad-output/evidence-e06-s1-conversation-live/`)** — app lancée via `cargo run`, pilotage clavier/pointeur via MCP computer-use-linux : K0 (salutation + cartes conditionnelles, carte skill présente pour Winston), sélecteur roster 9 agents (hue avatar + name 800 + title), pile chat au-dessus de Sessions (cascade), arc d'honnêteté (« rien n'est envoyé avant ton premier message » → « session en cours · suivie dans Sessions »), micro-caption tokens (241 tok = usage serveur, AD-6 visible), tour réel contre LM Studio (ledger AD-4 : session_start/message/turn_done, ttft_ms 65, tok_s 165), annulation en plein flux prouvée contre un stub SSE local lent (partiel conservé « règle d'or » + ligne FAINT « Réponse interrompue à ta demande. » + TCP fermé côté serveur + ledger `message{partiel:true}`/`turn_abort`), bloc vide sans modèle + « Ouvrir les Réglages » qui empile la vraie fenêtre Réglages, Esc referme chat puis Sessions, fermeture fenêtre → `session_end{raison:"app_exit"}` écrit avant arrêt (acceptation E06-REQ-02 vérifiée par `cat`). `timeout_s` remis à 30 avant démo réelle (résidu E05 = 1).

**Findings de la revue visuelle (datés, localisés)** :
- F1 (CORRIGÉ pendant l'implémentation) — `chat.rs` `peindre_fil` : le ScrollArea naissait au curseur de l'ui plein écran de l'Area `couches_overlay` ; `stick_to_bottom` ancrait salutation+cartes en bas à l'écran, hors panneau. Corrigé : fil alloué dans `fil_rect` via `allocate_new_ui(UiBuilder::new().max_rect(fil_rect))` + `max_height`.
- F2 (CORRIGÉ) — `chat.rs` `peindre_carte` : les cartes ne réservaient pas leur place (pas d'allocation de curseur) → les 3 cartes se superposaient. Corrigé : `ui.allocate_rect(rect, Sense::hover())` avant l'interact.
- F3 (CORRIGÉ) — bulle utilisateur absente du fil (aucun event moteur ne renvoie le texte envoyé) ; le shell pousse `Bulle { moi: true }` au dispatch d'`Envoyer`.
- F4 (NON CORRIGÉ — follow-up) — polices embarquées : glyphes `←` (U+2190), `＋` (U+FF0B), `→`, `▍` (caret U+258D) rendus en carrés « tofu » sur cet écran (wordings corrects dans le code, dégradation d'affichage). Suivi suggéré : couverture de fonte (egui extra fonts) — hors boundary S1.
- F5 (non reproduit) — deux saisies clavier perdues via le presse-papiers/portal MCP juste après un échec de frappe U+00C9 du portal GNOME ; avec clic préalable sur le composer, la saisie est fiable. Probablement environnemental (portal), pas l'app — à surveiller.

**Vérifications** — `cargo build --workspace` propre (zéro warning) ; `cargo test --workspace` : 129 tests verts (58 avant ce travail : +22 core, +4 engine unit, +10 engine intégration stub, +13 chat pur, +2 rail ajustés) ; ledger lisible en clair (`cat _bmad-output/chat/*.jsonl`) ; aucun appel modèle au boot ni à l'ouverture du chat (le handle/`session_start` naît au PREMIER envoi — testé et observé).

**Follow-up audit matrice E06 S1 step-03 (2026-12-21 ≈ 21:45, agent) — ligne « E06-REQ-01 — Presse-papiers honnête »** — vérification visuelle/functionnelle menée selon AGENTS.md sur l'app relancée (`./target/debug/bmad-ui`,Sessions → ＋ Nouvelle conversation → Winston). **Collage TEXTE : VÉRIFIÉ.** Presse-papiers alimenté (process GTK survivant) avec texte riche multi-lignes (accents, puce •, tiret, tab, `<b>`, markdown, backticks). Capture `24-chat-avant-collage.png` (composer vide, Envoyer grisé) puis `25-collage-texte.png` : le texte est inséré TEL QUEL — 3 lignes, sauts de ligne et tab conservés, `<b>`/backticks/markdown laissés en littéraux (richi stripé), accents intacts ; fil toujours K0 (salutation + cartes, AUCUNE bulle utilisateur) et `ls _bmad-output/chat/` identique avant/après → aucun envoi (INV-1 OK). `24b`/`24c-composer-nettoye.png` consignent le nettoyage du composer entre les deux collages. **Finding F6 (nouveau, NON corrigé — follow-up suggéré)** — l'app lit le presse-papiers **X11**, pas le presse-papiers Wayland de la session : `egui-winit` dépend d'`arboard` avec `features = ["image-data"]` SEULEMENT (Cargo.lock : arboard 3.7.0), or `wayland-data-control` n'est pas dans les features → sur Linux arboard retombe sur X11 (`x11rb`, `DISPLAY=:0`). Premier essai de collage : le composer a reçu une entrée X11 résiduelle (« Donne moi une liste exhaustive des harness existants ») au lieu du presse-papiers préparé ; résolu en alimentant le presse-papiers via `GDK_BACKEND=x11`. Suggéré : promouvoir la feature `wayland-data-control` d'arboard (ou documenter la dépendance XWayland) pour que le collage suive le presse-papiers Wayland natif. **Collage IMAGE : HORS D'ATTEINTE dans cet environnement (dit explicitement, jamais en silence).** Le chord MCP `Ctrl+V` (voie RemoteDesktop portal) ne délivrait plus l'événement V à l'app après les premiers succès de session : journal debug temporaire posé puis retiré — touche « v » seule livrée et loggée par `peindre_chat` (`V pressé — actif=true modele_vide=false`), chord `Ctrl+V` jamais loggé (2 relances d'app, plusieurs essais) ; la voie alternative `Shift+Insert` du handler est hors grammaire MCP (« Unsupported key ») ; aucun repli ydotool/xdotool/uinput disponible (`doctor`). La ligne muted `W_COLLAGE_MUTE` n'a donc jamais été observée en live — et jamais de dot rouge non plus (rien ne s'affichait). Capture d'état après essais : `26-collage-image-INACCESSIBLE-portal-chord.png`. Le chemin du verdict (snapshot → relâchement des modificateurs → `ligne_mutee`) reste donc couvert uniquement par inspection de `chat.rs` (pas de test unitaire sur cette branche — écart à combler en follow-up, même famille que la ligne matrice). **Nettoyage** : app et process presse-papiers tués (aucun résidu `ps`), `timeout_s = 30` revérifié dans `~/.config/bma-studio/config.toml`.

### 2026-12-21 — Lot de correctifs step-04 + revérification (agent Amelia, sous-agent 07fc8ca7)

**Triage thorough** → 41 lignes au Review Triage Log ; 16 items patchés (P1–P14, re-engage du sous-agent 07fc8ca7 avec le message exact du step-04, rapport `3778b889`) ; 2 différés D1/D2 (`deferred-work.md`) ; 15 rejets motivés ; 2 questions ouvertes pour Gilles (Q1 re-sélection en conversation vivante, Q2 ratification serde bmad-core — aucune ne déclenche de loopback : surface unique non couverte, revert + re-dérivation complets disproportionnés, décision consignée au log de triage).

**Lots du patch (rapport complet en session 07fc8ca7)** :
- `chat.rs` — « 0 tok » masqué (garde `> 0`) ; `Delta` tardif ne revert plus la phase pendant `ArretEnCours` ; compteur corrigé avec `completion_tokens` (même quantité que l'estimation live, AD-6 préservée) ; causes locales (`budget`, `modele_non_choisi`, `ledger_inaccessible`) rendues honnêtement avec le vocabulaire existant ; wording timeout = littéral « 30 s » de l'EXPERIENCE figée (ligne 117) ; collage exige le focus du composer ; code mort supprimé (`let _ = Instant::now();`, `hue_de`).
- `bmad-engine` — échec d'ouverture du ledger → `TourErreur{ErreurFlux{code:"ledger_inaccessible"}}` (plus d'avale silencieuse) ; arm `Client::builder` via `echouer()` (`turn_error` écrit, AD-4) ; commentaires corrigés (canal std non borné, le « borné 32 » est le canal tokio interne).
- `bmad-core` — buffer `sse.rs` borné `LIGNE_SSE_MAX = 4 MiB` + test pur ; commentaire `Cargo.toml` corrigé.
- `rail.rs` — sélection bornée aux lignes visibles.
- Tests +9 (138 au total workspace) : harnais headless `peindre_chat_routage_des_gestes`, `selecteur_sessions_gestes`, intégration engine ×4 (zéro requête au boot INV-1, transitions `Vivacite`, `Annuler` sans tour, effet `Configurer`), ligne démesurée sans `\n`, tour fini vide, delta tardif.

**Vérification (Amelia, arbre patché)** — `cargo test --workspace` : **138 verts, 0 échec, 0 warning** ; `cargo build --workspace` propre ; ledger lisible en clair (`cat _bmad-output/chat/*.jsonl` : kinds AD-4 dont `turn_abort` + `session_end{raison:"app_exit"}`).

**Revérification AGENTS.md post-patch (live, sous-agent 07fc8ca7, rapport `b4673b8c`)** — build patché démarre proprement (capture `27-boot-patche.png`) ; panneau Sessions au rendu intact par navigation clavier (capture `28-sessions-placeholder-patche.png`). Sélecteur → chat → tour réel → « ■ Arrêter » **hors d'atteinte** : l'input du portal MCP s'est dégradée en pleine session (`click` = `Invalid URL`, `drag` ok mais frames pixel-identiques, puis plus aucun événement n'atteint l'app ; aucun repli `xdotool`/`ydotool`/`uinput`) — dit explicitement, jamais en silence (AGENTS.md) ; la capture `29` trompeuse (identique à `28`) a été retirée plutôt que consignée comme preuve, paragraphe daté au README. Les surfaces chat patchées restent couvertes par les harnais headless + tests stub engine, pas par cette passe visuelle. Aucune régression de rendu constatée sur ce qui était observable. Nettoyage : 0 process résidus, `timeout_s = 30` préservé.

## Plan Change Log

- 2026-12-21 (reprise step-03, Amelia) — statut `in-progress` posé avant réimplémentation ; le sous-agent d'implémentation (session Bionic 07fc8ca7) a livré le code, la vérification visuelle AGENTS.md et le follow-up matrice « presse-papiers » (consigné dans Implementation Notes). Diff de revue `.review-e06-s1.diff` : tout ce qui suit `b365dbd`, non suivis inclus (captures PNG en placeholders binaires) ; **exclusions assumées** : `_bmad-output/chat/` (données runtime du ledger, pas une modification du dépôt — sera gitignoré au commit) et aucun texte de diff collé dans les prompts des lenses.
- 2026-12-21 (step-04, Amelia) — revue `thorough` épinglée ; 4 lenses lanches en sessions Bionic indépendantes (33bca1bc, ab2bbb20, 9aa71d94, 414f9b04) ; triage complet ci-dessous ; différés D1/D2 consignés dans `deferred-work.md` ; deux questions ouvertes pour Gilles (Q1 re-sélection/modèle en conversation vivante, Q2 ratification serde bmad-core) — aucune ne déclenche de loopback (revert + re-dérivation disproportionnés pour une seule surface non couverte) ; les patches P1–P14, sans surface commune avec Q1/Q2, partent en parallèle vers le sous-agent d'implémentation (07fc8ca7).
- 2026-12-21 (lot de correctifs step-04, Amelia) — 16 items patchés via le sous-agent 07fc8ca7 (message exact du step-04), puis revérification de mon côté : `cargo test --workspace` 138 verts / 0 warning, build propre, ledger AD-4 lisible ; revérification live post-patch partielle (boot + Sessions intacts, captures 27/28 ; flux chat hors d'atteinte — input portal MCP dégradée, dit explicitement, paragraphe daté au README). Diff `.review-e06-s1.diff` réécrit sur l'arbre patché (48 fichiers, `_bmad-output/chat/` exclu — données runtime du ledger, ajoutées au `.gitignore`) ; diff de revue supprimé en fin de revue. Statut → `built`.
- 2026-12-21 (décisions post-build, Gilles via Amelia) — Q1/Q2 tranchées selon les recommandations : **Q1** re-sélection d'agent/modèle en conversation vivante → option (a), comportement P3 courant conservé (re-sélection ignorée ; l'en-tête affiche l'agent vivant), décision consignée au Design Notes pour S2 — aucun code à changer ; **Q2** déviation serde `bmad-core` ratifiée (la règle dure « pas de dépendance UI, pas d'I/O en écriture » tient) — aucun code. Déviations pile #2–#4 (`libc`, `futures-util`, variante `Configurer`) demeurent consignées, sans objection.

## Review Triage Log

Revue `thorough` (pinned) du 2026-12-21 — 4 lenses indépendantes (blind-hunter, edge-case-hunter, verification-gap, intent-alignment), chaque claim vérifié contre le code lu en entier avant verdict. Les findings F1–F5 de la revue visuelle vivent dans Implementation Notes ; ceux-ci concernent le diff de code.

| # | Lens | Finding | Verdict | Route | Preuve |
|---|------|---------|---------|-------|--------|
| 1 | blind-hunter | Ordre du ledger au shutdown : un tour en vol écrirait après `session_end` | `false` | — | Dès que `boucle_commandes` rend sur `Quitter`, le runtime current-thread ne poll plus aucune tâche : elles sont gelées puis droppées au drop du runtime — aucune écriture possible après `shutdown()`. |
| 2 | blind-hunter | Pas de garde de tour concurrent par session (`Envoyer` spawn sans contrôle) | `low` | rejeté | Inatteignable par l'UI livrée (phase `Repos` + composer non vide + un geste par frame) ; seul un mauvais appelant API l'atteindrait ; le correctif ajouterait un état par session non démontré cassé. |
| 3 | blind-hunter | « Réessayer » non validé contre l'état du tour | `low` | rejeté | Le bouton Réessayer n'est peint que sous `etat.erreur` (chat.rs `peindre_fin_fil`) ; un tour sain ne propose jamais Réessayer. |
| 4 | blind-hunter + edge-case | Échec d'ouverture du ledger au premier envoi → commande avalée en silence, UI bloquée en Attente puis ArretEnCours sans acquit | `medium` | patch (P5, avec P4) | `preparer_envoi` : `LedgerWriter::ouvrir(chemin).ok()?` sans aucun `EngineEvent` ; la bulle utilisateur est déjà poussée par le shell → impasse silencieuse contre l'éthique « jamais silencieusement ». |
| 5 | blind-hunter | Wording trompeur pour échecs locaux (budget, modèle non choisi) rendus comme erreurs serveur | `medium` | patch (P4) | `wording_cause` mappe toute `ErreurFlux` sur la phrase serveur figée ; le budget (> ~49 k caractères en un message) et `modele_non_choisi` sont des conditions locales. |
| 6 | blind-hunter + edge-case + intent-alignment | Wording timeout cite `timeout_s` Réglages alors que l'idle par frame est figé 30 s | `medium` | patch (P7) | EXPERIENCE.md ligne 117 figée : « Pas de réponse du serveur depuis 30 s — Réessayer » (même phrase-racine pour les deux timeouts) ; matrice gelée idem ; `w_timeout(timeout_s)` cite la valeur live → nombre faux dès que `timeout_s ≠ 30`. |
| 7 | blind-hunter + edge-case | Modèle figé à l'ouverture ; re-sélection d'un autre agent en conversation vivante ignorée en silence | `medium` | tranchée Q1 — Gilles 2026-12-21, option (a) | `chat.is_none()` (main.rs) + `modele` porté par `OuvrirSession` seul ; EXPERIENCE § Sessions P3 fige « une seule session pilote » mais ne dit pas ce que devient un second choix — lectures plurielles, intent non inférable. **Résolution (Gilles, option (a)) :** comportement P3 conservé (re-sélection ignorée, en-tête = agent vivant), décision consignée au Design Notes ; aucun code. |
| 8 | blind-hunter + verification-gap | « Arrêt en cours… » sans échappatoire si l'acquit ne vient jamais | `low` | rejeté | Les chemins d'acquit manquant identifiables sont #4 (fermé par P5) et la mort du process moteur (hors contrat P3) ; un watchdog UI ajouterait un état non démontré. |
| 9 | blind-hunter | Un `Delta` tardif pendant ArretEnCours fait repasser la phase en Streaming | `low` | patch (P2) | `appliquer` pose `Phase::Streaming` sans garde ; le bouton redevient « ■ Arrêter » jusqu'à l'acquit — contre « jusqu'à l'acquit » du contrat ; garde d'une ligne. |
| 10 | blind-hunter + edge-case | Compteur tokens : estimation du completion en flux, puis `usage.total` (prompt+completion) à TourFini — saut et quantité mélangée | `medium` | patch (P3) | Matrice S1 : estimation `ceil(car/3)` du texte reçu ; `TourFini` pose `u.total_tokens` (ledgers réels : 24 tok en flux puis « 241 tok ») — la correction serveur doit garder la même quantité (`completion_tokens`). |
| 11 | blind-hunter | https sans TLS classé `ServeurEteint` | `low` | rejeté | Contrat P3 = cibles http LAN (décision actée bmad-ui/engine) ; le correctif ajouterait détection de schéma + microcopy neuve. |
| 12 | blind-hunter | `localtime_r` nul → ts « - » et session-id cassé en silence | `low` | rejeté | Inatteignable en pratique (libc sain) ; le correctif ajouterait une branche de repli non démontrée. |
| 13 | blind-hunter | `est_tokens` dupliqué engine/chat | `low` | rejeté | Risque latent de dérive, aucun tort présent ; la formule est figée par des tests dans les deux copies. |
| 14 | blind-hunter | Avatar/wording « Échap referme… » dupliqués rail/chat | `low` | rejeté | Coût développeur uniquement, aucun tort utilisateur présent. |
| 15 | blind-hunter | Entrée pendant le streaming : composer + bouton absents une frame | `low` | rejeté | Glissement cosmétique d'une frame sur un geste déjà avalé par contrat ; le correctif refond l'allocation du widget. |
| 16 | blind-hunter | Code mort embarqué (`let _ = Instant::now();`, `hue_de`) | `low` | patch (P11) | Suppressions directes, aucune surface ajoutée. |
| 17 | blind-hunter + intent-alignment | Incohérences du dossier preuves : `00-boot.png` référencé mais absent, `e06-test-image.png` orphelin, « Windows 1920×1200 » sur machine Linux, capture 15 non mappée | `low` | patch (P14) | Corrections documentaires directes du README preuves. |
| 18 | blind-hunter | Frontmatter du plan périmé / Plan Change Log vide | rejeté | — | Finding sans défaut de code ; frontmatter remis à jour par le build (status/review/lenses_ran) et ce Change Log comblé. |
| 19 | blind-hunter + edge-case | Commentaire « mpsc std borné 32 » / « zéro dépendance tient toujours » contredits par le code | `low` | patch (P13) | Canal std non borné (le borné 32 est le canal tokio interne, backpressure réelle via blocage du pont) ; commentaire core contradictoire — corrections de commentaires directes. |
| 20 | blind-hunter + verification-gap + intent-alignment | Couverture de test manquante : gestes sélecteur (rail), gestes chat (`peindre_chat` jamais exécutée), zéro-POST au boot compté au fil, transitions `Vivacite`, `Annuler` sans tour en vol, effet `Configurer` | `medium` | patch (P12) | Gaps verification-gap pré-vérifiés (harnais `tests_couches` n'ouvre jamais SESSIONS ; `peindre_chat` sans test) ; harnais stub déjà porteur d'un compteur de requêtes. |
| 21 | blind-hunter | Entrées `AttenteSession` jamais évacuées | `low` | rejeté | Fuite bornée à la durée de vie du process, une entrée par ouverture de panneau ; négligeable. |
| 22 | edge-case | Échec du client reqwest → `TourErreur` sans ligne `turn_error` au ledger | `medium` | patch (P6) | L'arm `Client::builder` publie l'événement sans passer par `echouer()` — contre « ledger écrit à chaque tour » (AD-4). |
| 23 | edge-case | `Quitter` en plein flux : le tour tué n'écrit aucune ligne terminale | `low` | rejeté | Rare (fermer l'app en pleine réponse) ; écran non affecté (partiel visible) ; le correctif exigerait suivi de vivacité par session + attente d'acquit au shutdown. |
| 24 | edge-case | Tour fini vide sans usage → « 0 tok » affiché | `medium` | patch (P1) | `TourFini` pose `Some(0)` → la peinture affiche « 0 tok » ; matrice : masqué tant que 0 token. |
| 25 | edge-case | (claim) bornes std « 32 » fausses | `low` | patch (P13) | Voir #19. |
| 26 | edge-case | `ParseurSse` : buffer non borné si le serveur débite sans jamais de `\n` (l'idle ne peut plus tirer) | `low` | patch (P10) | Garde de longueur directe + test. |
| 27 | edge-case | Sélecteur : `Entrée` peut lancer une ligne hors écran (sélection non bornée aux lignes visibles) | `low` | patch (P9) | Boucle de peinture qui `break` sous le bas du corps sans borner `selection`. |
| 28 | edge-case | Détection collage sans contrôle de focus du composer → ligne muted fausse sur un Ctrl+V ailleurs | `low` | patch (P8) | Condition `collagepresse` sans `has_focus` du champ. |
| 29 | edge-case | Re-sélection d'agent ignorée en silence | `medium` | tranchée Q1 — voir #7 | Option (a) : comportement P3 conservé, décision consignée au Design Notes ; aucun code. |
| 30 | verification-gap | E06-REQ-01 sélecteur sans aucune vérification automatisée (gestes nouvelle/agent/retour, gate `actif`) | `medium` | patch (P12) | Gap pré-vérifié : grep `sessions_nouvelle|nouvelle_conversation|agent_choisi` = zéro test ; harnais existant ouvre uniquement Réglages. |
| 31 | verification-gap | E06-REQ-02 gestes de sortie du chat non couverts (Entrée en streaming, envoi, ■→annuler, carte→prefill sans envoi) | `medium` | patch (P12) | Gap pré-vérifié : `peindre_chat` jamais appelée par un test ; la permutation des bras de phase partirait un second POST sans que rien ne rougisse. |
| 32 | verification-gap | Diff de revue tronqué en fin de rail.rs | rejeté | — | Artefact de revue : zone vérifiée contre le fichier de travail (`rail.rs:1583-1597`), cohérente ; pas un défaut de code. |
| 33 | intent-alignment | Acceptation E06-REQ-02 au niveau fenêtre : `Drop` non testé | rejeté | — | Contrat moteur testé (`shutdown_ecrire_session_end_avant_arret`) ; fermeture ✕ vérifiée visuellement + `cat` (AGENTS.md) ; un harness egui ne peut pas dropper l'app eframe. |
| 34 | intent-alignment | INV-1 : zéro-POST observé au fil, pas seulement artefacts | `low` | patch (P12) | Le compteur du stub existe déjà : assert `== 0` après boot + ouverture, trivial. |
| 35 | intent-alignment | Divergence wording timeout | `medium` | patch (P7) | Voir #6. |
| 36 | intent-alignment | Transitions `Vivacite` post-création non assertées | `low` | patch (P12) | Seuls les snapshots boot/ouverture sont assertés. |
| 37 | intent-alignment | « Serveur coupé en pleine réponse » : preuve visuelle non mappée au README (capture 15) | `low` | patch (P14) | Voir #17. |
| 38 | intent-alignment + follow-up | Collage image hors d'atteinte dans cet environnement (chord portal) + presse-papiers X11 vs Wayland (finding F6) | — | différé D1 | Dit explicitement (AGENTS.md) : capture 26 `INACCESSIBLE`, F6 consigné ; preuve visuelle à faire quand le chord sera délivrable. |
| 39 | intent-alignment | Déviation serde dans `bmad-core` vs frontière gelée « zéro dépendance, std seul » | — | tranchée Q2 — ratifiée | Le plan exige « types wire serde » au core et la frontière gelée dit std seul : contradiction d'intent tranchée unilatéralement par l'implémentation (notes #1) — ratification humaine requise. **Résolution (2026-12-21) :** serde ratifiée par Gilles ; aucun code. |
| 40 | intent-alignment | « Suite verte » non évidencée dans le diff | résolu | — | Exécuté par Amelia sur l'arbre final : `cargo test --workspace` 129 verts, 0 échec (et build propre). |
| 41 | intent-alignment | `turn_done` porte `budget` ; raison `"user"` permise jamais écrite | `low` | rejeté | Additif documenté (lecture R4b) ; aucune sortie fausse. |

**Groupes racine et routage :** G-a honnêteté des échecs locaux (#4,22,5 + P4/P5/P6) → patch · G-b compteur tokens (#10,24) → patch · G-c wording timeout (#6,25→P7,35) → patch · G-d phase arrêt (#9) → patch · G-e identité/modèle de session (#7,29) → tranchée Q1 (a) — décision consignée, pas de code · G-f couverture tests (#20,30,31,34,36) → patch (P12) · G-h hygiène/comments/preuves (#16,17,19,25,37) → patch (P11/P13/P14) · G-i gardes triviales (#26,27,28) → patch (P8/P9/P10). Rejets motivés : #1,2,3,8,11,12,13,14,15,18,21,23,32,33,41. Différés : D1 (F6 + preuve collage image), D2 (F4 couverture de fonte).

**Cascade step-04 :** Q1/Q2 étaient des questions ouvertes pour Gilles (le build halte pour l'humain sur ce que l'intent ne peut trancher) ; aucune ne constituait une entrée intent_gap/bad_plan déclenchant un loopback — le gap est une seule surface non couverte (re-sélection en conversation vivante) et le revert + re-dérivation complets seraient disproportionnés. Les patches P1–P14 ne touchaient aucune surface Q1/Q2 : envoyés au sous-agent d'implémentation (07fc8ca7), appliqués et revérifiés. **Résolution 2026-12-21 (Gilles suit les recommandations) :** Q1 option (a) — comportement P3 conservé, décision consignée au Design Notes ; Q2 — serde ratifiée. Aucun code à changer.

## Design Notes

- **Runtime et pont (AD-2)** : un thread dédié possède un runtime tokio current-thread ; les commandes arrivent du thread UI par `std::sync::mpsc` (borné 32) et sont relayées dans le runtime ; les événements repartent par un autre mpsc std + `request_repaint()` — exactement le mécanisme de réveil des watchers (`main.rs` lignes 285–293). L'UI reste synchrone, jamais d'async dans bmad-ui.
- **Annulation réelle (AD-3)** : `Annuler` pose un signal par session ; la boucle de lecture est `select!(stream.next(), signal)` — à la réception : drop de la réponse (ferme le TCP), écriture du partiel (`message{partiel:true}` + `turn_abort`), émission `TourAnnule` = l'acquit. Le bouton ne revient à « Envoyer » qu'à l'acquit.
- **Timeouts (AD-3)** : timeout de connexion = `timeout_s` ; puis `tokio::time::timeout(30s)` REMIS À ZÉRO à chaque frame (pas de timeout total — une génération longue saine est normale). Wording figé « Pas de réponse du serveur depuis 30 s » cité tel quel.
- **Usage vs estimation (AD-6)** : compteur live = estimation `ceil(caractères/3)` ; `TourFini` corrige avec l'`usage` serveur si le chunk final le porte (résidu T1) ; sinon ledger en estimation-seule, jamais de faux usage.
- **Hue avatar (open question story, tranchée au build)** : hash déterministe FNV-1a du `code` membre → hue [0,360), saturation/luminosité fixes — couleur-data (comme les couleurs de données DESIGN.md), pas un nouveau token UI ; reproductible d'une session à l'autre.
- **Salutation canned** : gabarit « {Name} est là — pose ta question ou choisis une carte ci-dessous. » + cartes comp v1 (« ▶ Lancer ton skill habituel », « Où en es-tu exactement ? », « Faire autre chose… » → focus composer) ; clic carte = pré-remplit + focus, JAMAIS d'envoi auto (INV-1). Wordings connection/Réglages : réutilisation mot pour mot, jamais de variante.
- **Réessayer (sémantique ledger)** : même `tour`, `tentative`+1 ; le message utilisateur n'est pas réécrit ; la bulle partielle précédente garde sa ligne FAINT « première tentative interrompue » à la relecture ; la ligne d'erreur disparaît.
- **Ce que S2 hérite sans rupture** : les événements `Vivacite`, l'`usage` par tour et le ledger AD-4 sont déjà écrits par S1 ; S2 n'ajoute que l'affichage (lignes Sessions, dots, totaux, relecture). Ne pas câbler d'affichage sessions en S1.
- **Re-sélection en conversation vivante (décision Gilles 2026-12-21, Q1)** : une seule session pilote en P3 — choisir un autre agent (ou changer de modèle) pendant une conversation active ne la remplace pas : le choix est ignoré et l'en-tête continue d'afficher l'agent vivant (honnêteté par affichage, pas par blocage). S2 hérite de cette décision ; la changer serait une décision programme.

## Verification

**Commands:**
- `cargo test --workspace` -- expected: tous les tests verts (parsers purs, engine stub, UI), zéro régression.
- `cargo build --workspace` -- expected: build propre sans warning bloquant.
- `cat _bmad-output/chat/*.jsonl` -- expected: ledger lisible en clair, kinds AD-4 présents après un tour réel (session_start, message, turn_done/turn_abort/turn_error).

**Manual checks:**
- Démo réelle (règle AGENTS.md + captures consignées dans un dossier `evidence-e06-s1-*`) : `cargo run` → Sessions → « ＋ Nouvelle conversation » → roster → choix d'un agent → envoi d'un message contre LM Studio réel : trois points pulsés puis bulle streamée + caret, compteur tokens ; « ■ Arrêter » en plein flux : « Arrêt en cours… » → partiel + ligne FAINT ; serveur coupé en pleine réponse (ou stub) : ligne rouge + Réessayer sur le même tour ; bloc vide sans modèle ; Esc referme chat puis Sessions ; pile chat au-dessus de Sessions sans face-pop.
- Remettre `timeout_s = 30` dans Réglages avant la démo (valeur 1 = résidu des tests E05, ferait timeout immédiatement).
- Vérifier qu'aucun appel modèle ne part au boot ni à l'ouverture du chat (logs/journal stub ou observation réseau).