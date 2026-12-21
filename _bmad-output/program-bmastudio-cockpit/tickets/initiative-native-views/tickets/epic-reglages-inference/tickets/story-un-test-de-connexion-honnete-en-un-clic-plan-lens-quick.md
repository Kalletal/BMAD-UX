# Prompt d'enfant — lens « quick » — bmad-build step-04 — story 3.2 — itération 2 — À LANCER DANS UNE SESSION SÉPARÉE

> Généré par le fallback du step-04 de `bmad-build` : aucun outil de sous-agent n'est disponible
> dans la session de build. Cette session ne partage pas le système de fichiers : chaque fichier
> référencé par le prompt est inliné ci-dessous entre marqueurs `BEGIN/END FILE`, dans l'ordre de
> lecture du prompt. Mode d'emploi : lancer ce fichier tel quel dans une session séparée
> (idéalement un autre LLM), puis coller les constats obtenus dans la session de build.
> Résultat attendu : une liste Markdown de constats — localisation, problème, preuve — sans
> sévérité ni classement.
> Itération 2 (loopback EDIT_INVALIDATION, finding #2 de l'itération 1) : diff régénéré depuis la
> baseline `5fab0f6` sur l'arbre re-dérivé + delta loopback. Exclusions du diff : PNG binaires et
> ce prompt lui-même (`...-lens-quick.md`, artefact d'outillage de revue — itération 1 incluse).

===== BEGIN PROMPT =====

Read
===== BEGIN FILE: _bmad-output/program-bmastudio-cockpit/tickets/initiative-native-views/tickets/epic-reglages-inference/tickets/story-un-test-de-connexion-honnete-en-un-clic-plan.md =====
---
title: 'Un test de connexion honnête en un clic — ping /v1/models, trois états, liste vérifiée (S2)'
type: feature
ticket: 2
created: '2026-12-20'
status: in-review
baseline_revision: 5fab0f678f4b3a27aff93f26b59de7d4aa0afa44
route: full
route_source: auto
risk: medium
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 1
context:
  - _bmad-output/solution-design-bmastudio-cockpit/sally-brief-connexion-inference.md      # contrat FIGÉ écran Serveur d'inférence — ne pas rouvrir
  - _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md                               # Réglages → Serveur d'inférence : trois états, dots, zéro-token
  - _bmad-output/prototypes/bmad-studio-native/ux-quick-bmastudio-rust-native.md           # table « States and microcopy » : wordings figés des 5 cas
  - _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md    # §Intégration flux connexion (canaux mpsc typés) + §Configuration modèles
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E05-REQ-03, E05-REQ-04, E05-REQ-05 — INV-1, INV-2

**Problem:** S1 a posé la fenêtre et les champs, mais aucun test réel : Gilles ne peut pas vérifier que son serveur d'inférence répond, et S2 est le seul appel réseau du P2 — il doit être honnête (INV-1 zéro token, INV-2 jamais de faux vert).

**Approach:** ping `GET {url}/models` côté Rust (reqwest, thread std + canal mpsc typé dans le process, idiome solution design) au clic du bouton unique « Tester la connexion » ; trois états uniques réutilisant les dots avec la table « States and microcopy » figée ; liste des modèles réellement chargés affichée telle quelle, défaut choisi uniquement par clic dedans.

## Boundaries & Constraints

**Always:**
- INV-1 : exactement un `GET /v1/models` par clic, timeout = champ `timeout_s` ; aucune requête modèle (jamais `/v1/chat/completions` ni autre).
- INV-2 : « Connecté » = preuve du ping réussi + latence affichée ; échec = wording chaud par cas + Réessayer, jamais d'impasse.
- Contrat FIGÉ non rouvert : wordings de la table « States and microcopy » tels quels ; trois états, pas de quatrième ; bouton unique.
- Champs et persistance hérités de S1 sans modification : `url`/`cle`/`timeout_s`/`searxng`, format plat et parser défensif inchangés ; config jamais sous `_bmad/`.

**Never:**
- Aucune requête modèle ; aucune saisie libre d'un nom de modèle ; aucun état hors la table figée.
- Aucune écriture sous `_bmad/` (donc pas de `config.user.toml` ici) ; pas de runtime async (tokio) dans bmad-ui — thread std + reqwest blocking.
- SearXNG / Serveurs MCP restent inertes (P5) ; pas de nouvelle fenêtre OS ; face-pop / Sprint / Documents / Sessions intouchés hors dispatch générique.

**Decision:** 2026-12-20 — Gilles tranche les Open Questions : (1.b) le modèle par défaut choisi survit au redémarrage via un champ `modele =` ajouté au fichier config app — extension du format plat de S1 (parser forward-compatible déjà en place), champs et comportements de S1 intacts ; (2.a) les statuts HTTP hors des trois cas nommés (401/403/404/5xx) reçoivent un wording chaud dédié citant le code, toujours dot rouge Injoignable + Réessayer — pas de quatrième état.

**Décision (loopback itération 1) :** 2026-12-21 — Gilles tranche le gap d'intention soulevé par la revue (finding #2) : l'édition de `url`/`cle`/`timeout_s` après un ping réussi invalide le résultat — l'état ping revient à « jamais testé » (dot/wording/latence, tag « ✓ Vérifié par le ping » et liste vérifiée disparaissent ; le défaut persisté réapparaît inerte selon DEFAULT_PERSIST). Le vert ne prouve que la configuration affichée (INV-2 stricte). Pas de quatrième état : réutilisation de `JamaisTeste`.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| E05-REQ-03 | HAPPY_PING | Clic « Tester la connexion », serveur joignable avec modèles chargés | Exactement un `GET {url}/models` part avec timeout_s ; état Connecté + latence | Non attendu |
| INV-1 | ZERO_MODEL | Même clic, quel que soit le résultat | Aucune requête vers un chemin modèle n'est émise pendant le flux (INV-1) | Non attendu |
| E05-REQ-04 | TEST_RUNNING | Ping en vol (thread vivant) | « Test en cours… » : dot accent + anneau pulsé, bouton désactivé ; un 2e clic ne relance pas de ping | Non attendu |
| E05-REQ-04 / INV-2 | SUCCESS | HTTP 200 + ≥1 modèle | Dot vert plein + « Connecté — serveur joignable » + latence du ping en ms ; liste affichée | Non attendu |
| E05-REQ-04 / INV-2 | DOWN | Connexion refusée (serveur éteint) | Dot rouge + « LM Studio semble éteint — vérifie qu'il tourne, puis Réessayer » ; Réessayer re-ping | Jamais d'impasse |
| E05-REQ-04 | EMPTY | HTTP 200 + liste vide (modèle non chargé) | Dot rouge + « Le serveur répond mais aucun modèle n'est chargé — ouvre LM Studio et charge Qwen4. » + Réessayer | Jamais d'impasse |
| E05-REQ-04 | TIMEOUT | Rien ne répond au bout de timeout_s | Dot rouge + « Pas de réponse en {timeout} s — le PC fixe est-il joignable en accès distant ? Réessayer » (à défaut 30 s = wording figé) | Jamais d'impasse |
| E05-REQ-04 / INV-2 | HTTP_ERROR | Le serveur répond 4xx/5xx (ex. 401 mauvaise clé en accès distant) | Dot rouge + « Le serveur a répondu HTTP {code} — vérifie l'URL et la clé API, puis Réessayer » + Réessayer | Jamais d'impasse |
| E05-REQ-05 | LIST_DEFAULT | Ping réussi | Liste = ids rendus par le serveur tels quels, ordre rendu ; le défaut se choisit uniquement par clic — champ texte inexistant pour le modèle | Non attendu |
| E05-REQ-07 | PERSIST_UNCHANGED | Éditer URL/clé/timeout puis relancer | Les trois valeurs reviennent intactes (tests S1 verts) ; aucune écriture `_bmad/` | Repli défauts si fichier absent/corrompu (S1) |
| E05-REQ-05 | DEFAULT_PERSIST | Choisir un défaut dans la liste vérifiée, relancer l'app | Le défaut enregistré revient affiché tel quel (encore non vérifié avant ping) ; au ping réussi il est pré-sélectionné s'il figure dans la liste | Si le défaut n'est pas dans la liste vérifiée après ping : aucune sélection, jamais d'invalide muet ni de saisie libre |
| E05-REQ-04 / INV-2 | EDIT_INVALIDATION | Ping réussi (état `Repondu(Ok)`), puis édition de `url`/`cle`/`timeout_s` | L'état ping revient à « jamais testé » : dot/wording/latence, tag « ✓ Vérifié par le ping » et liste vérifiée disparaissent ; le défaut persisté s'affiche inerte (DEFAULT_PERSIST) ; un nouveau ping est requis pour retrouver le vert | Jamais de faux vert ; bouton « Tester la connexion » disponible |

</frozen-after-approval>

## Code Map

- `bmad-ui/Cargo.toml` -- deps actuelles : eframe/egui/bmad-core/bmad-watch/libc/image, PAS de reqwest ni serde_json ; ajouter reqwest (blocking + json) — seul crate réseau du workspace, nommé par le contrat.
- `bmad-ui/src/ping.rs` (nouveau) -- module pur : `EtatPing` (EnCours / repondu avec résultat typé), classification des échecs (refus connexion → serveur éteint ; timeout → Timeout ; 200+vide → modèle non chargé ; autre statut → Http(code)), parse défensif de `data[].id`, `lancer_ping` = thread std + reqwest::blocking + timeout_s + mpsc + `ctx.request_repaint()`. Tests unitaires de classification/parse SANS réseau.
- `bmad-ui/src/reglages.rs` -- `peindre_champs_serveur` (~L236) : retirer la note « Le test de connexion… viennent à l'étape suivante » ; ajouter bouton accent « Tester la connexion » (désactivé EnCours), ligne d'état (dot + wording + latence, ou rouge + Réessayer), liste vérifiée cliquable (ScrollArea si longue) + sélection du défaut par clic. Champ `modele` ajouté à `EtatReglages` et au sérialiseur/parser (décision 1.b) : survit au redémarrage. Réutiliser `galley`/tokens `super::*` et l'idiome `peindre_panneau`.
- `bmad-ui/src/main.rs` -- tokens ~L46-56 (GREEN existe ; ajouter RED = `#E07A7A` DESIGN.md, commenté comme le RISK) ; champs app ~L391-398 (`reglages`, `reglages_ref`) : ajouter récepteur mpsc ping + `EtatPing` ; `update()` ~L447 : pompage du récepteur (idiome `pending_*`), `request_repaint()` chaque frame tant qu'EnCours (pulse) ; passer l'état au dispatch ~L592. **Loopback 1 (EDIT_INVALIDATION) :** snapshot `(url, cle, timeout_s)` pris au lancement de chaque ping ; dans `update()`, si les champs divergent du snapshot et que l'état est `Repondu`, reset à `EtatPing::JamaisTeste`.
- `bmad-ui/src/rail.rs` -- `dessiner_couches` ~L686 : paramètre `Option<&mut reglages::EtatPing>` transmis à `reglages::peindre_panneau` (branche `Couche::Reglages` ~L775) ; dispatch générique des autres couches inchangé.
- Continuité : plan de la story 3.1 du même epic (`story-la-fenetre-...-plan.md`, `baseline 4b975f4`) — idiomes persistance par divergence, chemin XDG, carte de couche ; ne pas y toucher.

## Tasks & Acceptance

**Execution:**
- [x] `bmad-ui/Cargo.toml` -- ajouter reqwest (default-features désactivées, features `blocking` + `json`) -- réseau arbitréd par le contrat ; pas de TLS au premier jet (cibles http LAN, voir Design Notes).
- [x] `bmad-ui/src/ping.rs` -- module pur sémantique : EtatPing, classification des cas figés, parse `data[].id`, thread + canal -- la sémantique testable hors peinture (idiome reglages/documents_view).
- [x] `bmad-ui/src/reglages.rs` -- bouton unique, cinq cas au wording figé, liste vérifiée cliquable, défaut par clic ; champ `modele` persisté avec la config ; note S1 « étape suivante » remplacée -- contrat posé dans le panneau.
- [x] `bmad-ui/src/main.rs` -- token RED, récepteur mpsc pompé dans update(), repaint armé pendant le pulse, état passé au dispatch -- fil thread→UI sans async.
- [x] `bmad-ui/src/rail.rs` -- propager `Option<&mut EtatPing>` dans le dispatch -- reste générique pour les autres couches.
- [x] tests unitaires ping (classification des 5 cas : succès / serveur éteint / liste vide / timeout / HTTP autre + parse `data[].id`) et non-régression des 44 tests existants, incluant l'aller-retour du champ `modele`.
- [x] **Loopback 1** — `bmad-ui/src/main.rs` : EDIT_INVALIDATION — snapshot `(url, cle, timeout_s)` au lancement du ping, reset `EtatPing::JamaisTeste` sur divergence des champs dans `update()` ; test unitaire de la règle (succès → édition d'un champ → état jamais testé).
- [x] **Loopback 1** — `bmad-ui/src/reglages.rs` : finding revue #6 — dériver les variantes translucides de la boîte d'échec du token `super::RED` (plus de RGB en dur).

**Acceptance Criteria:**
- E05-REQ-03: WHEN « Tester la connexion » est actionné, THEN exactement un `GET {url}/models` part avec le timeout_s configuré et AUCUNE requête modèle n'est émise par le flux (INV-1).
- E05-REQ-04: WHEN le ping tourne, THEN « Test en cours… » avec dot accent pulsé + bouton désactivé ; WHEN succès, THEN dot vert + « Connecté — serveur joignable » + latence ; WHEN échec, THEN dot rouge + wording du cas + Réessayer opérationnel (INV-2) ; WHEN édition de `url`/`cle`/`timeout_s` après un ping réussi, THEN l'état ping revient à « jamais testé » — le vert ne prouve que la configuration affichée (EDIT_INVALIDATION, loopback 1).
- E05-REQ-05: WHEN le ping réussit, THEN la liste = ids rendus par le serveur tels quels et le défaut se choisit uniquement par clic dans la liste — aucune saisie libre possible ; le défaut choisi survit au redémarrage (champ `modele`, décision 1.b).
- E05-REQ-07: IF redémarrage après édition des champs, THEN url/clé/timeout reviennent intactes et `find` prouve aucune écriture sous `_bmad/` pendant le cycle.

## Implementation Notes

## Plan Change Log

- 2026-12-20 (run build S2) — `serde_json = "1"` ajouté en dépendance directe : le feature `json` de reqwest ne met pas `serde_json::Value` en portée pour le parse défensif `data[].id` ; crate déjà dans l'arbre verrouillé (tiré par serde/toml), promotion sans coût de compilation.
- 2026-12-20 (run build S2) — layout de la ligne d'action et de la liste d'après les comps de référence `mockups/captures/regl-ok.png` / `regl-err.png` : bouton accent + ligne d'état à droite (dot + label + subline FAINT), échec = boîte rouge translucide avec wording figé + bouton outline « Réessayer » dans la boîte, tag « ✓ Vérifié par le ping » GREEN après succès, note permanente « Liste issue de GET /v1/models — jamais de saisie libre d'un nom de modèle. » ; liste = lignes compactes cliquables (pastille accent = défaut choisi), ScrollArea bornée au reste du corps.
- 2026-12-20 (run build S2) — phase du pulse échantillonnée sur l'horloge murale std (`SystemTime`) : `InputState::unix_time` n'existe pas en egui 0.31 ; réservation de rangée via `allocate_rect(rect, Sense::empty())` (pas de `Sense::PASSIVE` en 0.31) ; handle `egui::Context` cloné dans le thread spawned (Send + Sync).
- 2026-12-21 (revue visuelle) — revue visuelle S1→S6 terminée sur build réel (`evidence-e05-req03-04-05-ping-connexion/` + NOTES.md) : un seul `GET /v1/models` par clic et zéro chemin modèle au journal (INV-1) ; cinq états capturés (jamais-testé, connecté + latence + liste + tag GREEN, « Test en cours… » pulsé, timeout, serveur éteint, HTTP 401, modèle non chargé) ; sélection par clic et écart du modèle fantôme vérifiés (1.b). Finding Gilles 2026-12-21 : la forme s'écarte du comp flottante `regfloat.png` (panneau explicatif droit absent, dropdown natif vs liste cliquable, ligne SearXNG en bas, libellés de champs tronqués, sous-ligne/croix d'en-tête absentes) — la plupart héritées de la fenêtre S1 ; le layout 3.2 s'était ancré sur regl-ok/regl-err (page standalone obsolète). Décision Gilles attendue : story de suivi d'alignement vs élargissement du périmètre 3.2.
- 2026-12-21 (outillage) — l'outil `click` du harnais MCP échoue (« Invalid URL ») dans cette session ; entrées routées par stdio direct vers le serveur `computer-use-linux` ; le portail RemoteDesktop ouvre un dialogue de consentement par lot (pas d'option « toujours autoriser »), approuvés par Gilles le 2026-12-21.
- 2026-12-21 (loopback itération 1 — intent_gap finding #2) — Revue « quick » exécutée par une session Bionic indépendante (`f44c9e4f`) : 7 constats, 1 medium confirmé (vert « Connecté » périmé après édition des champs — faux-vert INV-2). Gap d'intention tranché par Gilles : **lecture 1 — invalidation à l'édition** (décision + rangée EDIT_INVALIDATION insérées dans le bloc figé). **KEEP (re-dérivation) :** l'implémentation revue du 2026-12-20 reste valide — re-dérivation par réapplication du diff revu (`/tmp/bmad-32-review-change.diff`, snapshot du code reverté) + delta EDIT_INVALIDATION + finding #6 (token `RED`) ; ne pas réécrire ce qui a passé la revue visuelle S1→S6. **Regfloat :** alignement sur `regfloat.png` tranché par Gilles — story indépendante confiée à Sofia après clôture/commit de 3.2 (hors périmètre 3.2).
- 2026-12-21 (loopback itération 1 — ré-implémentation) — Re-dérivation effectuée : diff revu réappliqué aux 6 chemins de code (Cargo.lock, bmad-ui/Cargo.toml, main.rs, rail.rs, reglages.rs, ping.rs) puis delta EDIT_INVALIDATION (champ `ping_snapshot` au lancement, règle pure `ping_a_invalider`, reset `JamaisTeste` dans `update()`, 2 tests unitaires `tests_ping_invalidation`) + finding #6 (variantes translucides dérivées du token `RED` via `to_srgba_unmultiplied`, plus de RGB en dur). Fidélité vérifiée byte à byte contre un worktree temporaire reconstruit à la baseline `5fab0f6` + diff revu : seuls les deux deltas divergent. Diff stage : `/tmp/bmad-32-rederive-change.diff` (baseline `5fab0f6`, PNG binaires exclus). `cargo build --workspace` propre ; `cargo test -p bmad-ui` 53 verts (44 S1/E04 + 7 ping + 2 invalidation), 0 warning. Note : l'invalidation couvre `Repondu(_)` succès ET échec (Design Notes « état Repondu ») — pas seulement le cas Ok de la rangée gelée ; même principe d'honnêteté (wording périmé après édition), zéro quatrième état.
- 2026-12-21 (loopback itération 1 — revue visuelle) — EDIT_INVALIDATION prouvé sur build réel : ping stub → « Connecté » + liste vérifiée ; édition de l'URL → retour « jamais testé » (rangée gelée conforme) ; port mort → « Injoignable » + boîte rouge RED-dérivée identique au rendu précédent (finding #6 clos visuellement). Captures `loop1-01/02/03` + journal INV-1 dans `evidence-e05-req03-04-05-ping-connexion/` ; détail dans ## Verification.

## Review Triage Log

Revue step-04 — 2026-12-21 : lens « quick » exécuté par une session Bionic indépendante (`f44c9e4f`, modèle par défaut de l'appareil = même capacité que la session de build), prompt autonome inliné (`story-un-test-de-connexion-honnete-en-un-clic-plan-lens-quick.md`), diff `/tmp/bmad-32-review-change.diff` (baseline `5fab0f6`, untracked texte inclus, PNG binaires exclus). Sept constats rendus ; chacun vérifié contre le code avant verdict.

| # | Constat (lens quick) | Verdict | Preuve / déproof | Route |
|---|----------------------|---------|------------------|-------|
| 1 | `ping.rs` `ping_blocking` : erreur de lecture du corps (`text()` Err) classée `ServeurEteint` | low | Réel : coupure de connexion après en-têtes 200 → « LM Studio semble éteint » (`classer_err`, doc « pas de cas intermédiaire »). Aucun cas de la matrice gelée ne couvre ce scénario ; aucune correction directe juste n'existe (`ServeurEteint` et `ModeleNonCharge` sont tous deux faux là). | rejeté (low + rare en usage courant + correctif > correction directe) |
| 2 | `reglages.rs`/`main.rs` : état « Connecté » périmé après édition des champs (risque faux-vert INV-2) | medium | Confirmé : aucun reset d'`EtatPing` sur édition `url`/`cle`/`timeout_s` (`JamaisTeste` seulement dans l'enum et le match de peinture ; pompage `main.rs` L525 déclenché uniquement par résultat). Dot vert + « Connecté — serveur joignable » + tag « ✓ Vérifié par le ping » + liste vérifiée peints contre la config éditée → assurance de vérification fausse pour la config affichée. Racine dans le bloc figé : aucune rangée de matrice pour « édition des champs après succès », et lectures multiples possibles → intention à compléter par Gilles (voir loopback 2026-12-21). | **intent_gap** → loopback (itération 1) |
| 3 | test `lancer_pose_etat_en_cours` : I/O réseau réelle malgré « SANS réseau » | false | Déprouvé : le test assert `EnCours` de façon synchrone juste après `lancer_ping`, ne joint ni n'attend jamais le thread spawné → aucun hang/flake même si le port 1 était filtré au lieu d'être refusé ; la propriété « SANS réseau » du plan porte sur les tests de classification/parse (purs). Le mauvais résultat décrit (test qui traîne jusqu'au timeout) n'arrive pas. | rejeté (faux) |
| 4 | latence mesurée avant la lecture du corps (`debut.elapsed()` avant `text()`) | false | La table figée définit seulement « latence du ping en ms », sans point de mesure ; le temps jusqu'à la réponse serveur est la latence de ping conventionnelle ; écart infra-milliseconde sur les cibles du contrat (http LAN) ; aucun dommage nommé. | rejeté (faux) |
| 5 | wording timeout recalculé avec le champ courant (`reglages.rs` L288 `etat.timeout_s` relu à la peinture) | false | Mécanisme réel (`CasEchec::Timeout` est un variant unitaire ; champ relu à la peinture) mais aucune exigence de snapshot dans la table figée ; Design Notes documentent « cite le champ configuré » ; la valeur citée est toujours la config vivante → aucun tort utilisateur. | rejeté (faux) |
| 6 | rouge `0xe0,0x7a,0x7a` en dur (`reglages.rs` L406/L410) au lieu du token `super::RED` | low | Réel : les tokens `super::*` (MUTED/LINE/TEXT) sont déjà utilisés dans le fichier ; `RED` existe (`main.rs` L61) ; le RGB du token est re-encodé pour les variantes translucides (alpha 26/110). Dommage nommé : un retint DESIGN.md ferait dériver la boîte d'échec du dot. Correctif direct (dériver de `RED`). | patch — moot : loopback intent_gap (code re-dérivé) |
| 7 | `url_ping("")` → « LM Studio semble éteint » trompeur pour un champ URL vide | low | Réel et documenté (test `url_ping_colle_models` + doc `classer_err`) ; rare (il faut vider tout le champ URL) ; aucune correction possible dans la table figée (wording dédié = quatrième cas interdit) → correctif > direct. | rejeté (low + rare en usage courant + correctif > correction directe) |

Groupe survivant : #2 seul (medium, intention figée incomplète) → loopback **intent_gap** ; #6 consigné pour la re-dérivation. `review_loop_iteration` portée à 1. Revert des changements de code prescrit par le loopback : effectué le 2026-12-21 avec accord de Gilles (chemins de code ramenés à la baseline `5fab0f6`) ; snapshot du code d'origine conservé dans `/tmp/bmad-32-review-change.diff`. Gap intent résolu par Gilles (lecture 1, invalidation à l'édition) — steps 2–4 rejoués.

## Design Notes

- **Thread + mpsc, pas d'async :** reqwest::blocking vit dans un thread std par clic ; résultat envoyé par mpsc et pompé dans `update()` comme les files `pending_*` (idiome bmad-watch / solution design « canaux mpsc typés dans le process »). Le pulse « Test en cours » armé par `request_repaint()` chaque frame pendant EnCours ; un résultat qui tombe fenêtre fermée met à jour l'état silencieusement (affiché à la réouverture).
- **Wording timeout paramétré :** « Pas de réponse en {timeout} s » cite le champ configuré — à 30 s (défaut) la chaîne est exactement celle de la table figée.
- **Token rouge :** DESIGN.md réserve `#E07A7A` au destructif, mais la microcopy FIGÉE exige un dot rouge Injoignable — le contrat gagne ; commentaire de token comme pour RISK (composition documentée).
- **Pas de TLS au premier jet :** cibles du contrat sont http sur le LAN (LM Studio local / LM Link) ; reqwest sans default-tls garde l'arbre léger. Si un jour l'URL est https : réactiver une feature TLS (note de ticket pour mémoire).
- **Liste :** ids bruts dans l'ordre rendu par le serveur, lignes compactes cliquables (pastille accent = défaut choisi) ; ScrollArea-bornée au corps du panneau si la liste dépasse — jamais de champ texte pour le modèle.
- **Défaut persisté (1.b) :** `modele =` dans le fichier plat ; au boot il s'affiche comme dernier défaut enregistré, vérifié au prochain ping — pré-sélectionné s'il figure dans la liste vérifiée, sinon repli sans sélection (jamais d'invalide muet).
- **Wording HTTP autre (2.a) :** « Le serveur a répondu HTTP {code} — vérifie l'URL et la clé API, puis Réessayer » — même dot rouge Injoignable, pas de quatrième état.
- **Invalidation à l'édition (loopback 1, EDIT_INVALIDATION) :** snapshot `(url, cle, timeout_s)` pris au lancement de chaque ping (champ de snapshot côté `main.rs`) ; dans `update()`, divergence champ↔snapshot avec état `Repondu` → reset `JamaisTeste` (dot/wording/tag/liste disparaissent, défaut persisté inerte). Zéro quatrième état ni wording nouveau : réutilisation de l'état initial ; le vert ne signale plus qu'une configuration jamais testée.

## Verification

**Commands:**
- `cargo build --workspace` -- expected: compile propre, 0 warning nouveau bloquant.
- `cargo test -p bmad-ui` -- expected: 44 tests S1/E04 verts + nouveaux tests ping (classification serveur éteint / timeout / liste vide / HTTP autre ; parse data[].id).

**Manual checks (if no CLI):**
- Revue visuelle obligatoire (AGENTS.md 2026-12-17), trois scénarios sur build réel avec fenêtre gardée ouverte : LM Studio lancé → « Connecté » vert + latence + liste ; LM Studio arrêté → « Injoignable » rouge wording serveur éteint + Réessayer ; URL muette (serveur stub qui ne répond pas) → timeout au bout de timeout_s. Captures dans un dossier `evidence-e05-req0X-*` référencé ici.
- E05-REQ-03 « exactement une requête » : stub HTTP local (python) qui journalise méthodes/chemins, pointé par le champ URL → preuve au journal qu'un seul `GET /models` part et zéro chemin modèle.

**Revue visuelle 2026-12-21 — build réel, fenêtre gardée ouverte (AGENTS.md 2026-12-17) :**
- Dossier `_bmad-output/program-bmastudio-cockpit/evidence-e05-req03-04-05-ping-connexion/` (inventaire + provenance dans NOTES.md).
- S1 succès : `02` jamais-testé → `03` connecté (dot vert, « Connecté — serveur joignable », subline ping + latence + compte, tag GREEN « ✓ Vérifié par le ping », liste vérifiée) → `04` clic ligne = pastille accent → `05` Esc + réouverture : sélection conservée ; `modele =` écrit dans la config plate (1.b).
- S2 serveur éteint : `06b` (clic manuel de Gilles, 2026-12-21) dot rouge + « Injoignable » + boîte rouge wording figé + « Réessayer ». (`06` non valide : clics refusés par le portail, conservée comme trace du blocage.)
- S3 timeout : `07a` « Test en cours… » dot pulsé + bouton désactivé → `07c` « Pas de réponse en 5 s — le PC fixe est-il joignable en accès distant ? Réessayer ».
- S4 HTTP 401 : `08` « Le serveur a répondu HTTP 401 — vérifie l'URL et la clé API, puis Réessayer » (2.a, pas de quatrième état).
- S5 modèle non chargé : `09` « Le serveur répond mais aucun modèle n'est chargé — ouvre LM Studio et charge Qwen4. ».
- S6 fantôme : `10` liste sans sélection du modèle fantôme ; config réécrite `modele =` vide.
- INV-1 : journaux `journal-s1/s3/s4/s5/s6.log` = exactement un `GET /v1/models` par test, zéro chemin modèle.
- Commandes revalidées en fin de revue : `cargo build --workspace` propre ; `cargo test -p bmad-ui` 51 verts (44 + 7 ping).
- Finding clos : écart visuel vs comp `regfloat.png` — voir Plan Change Log 2026-12-21 ; tranché par Gilles le 2026-12-21 : story indépendante confiée à Sofia après clôture/commit de 3.2 (hors périmètre 3.2).

**Revue visuelle loopback 1 (EDIT_INVALIDATION) — 2026-12-21, build réel, fenêtre gardée ouverte (AGENTS.md 2026-12-17) :**
- Stub HTTP local (`/v1/models` → 2 modèles, journal de chaque requête) pointé par le champ URL ; captures dans `evidence-e05-req03-04-05-ping-connexion/` : `loop1-01-connecte-stub.png` (dot vert + « Connecté — serveur joignable » + latence + liste vérifiée + tag GREEN), `loop1-02-invalide-apres-edition-url.png` (édition de l'URL après succès → retour « jamais testé » : dot/wording/latence, tag et liste disparus, bouton disponible — rangée EDIT_INVALIDATION), `loop1-03-injoignable-boite-rouge.png` (port mort → dot rouge + « Injoignable » + boîte rouge wording figé + Réessayer — boîte dérivée du token RED, finding #6).
- INV-1 : `loop1-journal-stub.log` = exactement un `GET /v1/models` par clic (probe curl + ping app), zéro chemin modèle, aucune requête à l'édition des champs (invalidation purement locale).
- Outillage : l'outil `click` du harnais MCP échoue « Invalid URL » (même blocage que la revue S1→S6) ; entrées routées par stdio direct vers le serveur `computer-use-linux` (client scratchpad), coordonnées écran = origine fenêtre + pixels de capture ; portail RemoteDesktop déjà consenti (PERSIST=1). Config app restaurée à son état pré-test après la vérif.
===== END FILE =====

— the plan holding the acceptance criteria and intent — and the files its frontmatter `context:` lists. Those files are inlined here, in frontmatter order:

===== BEGIN FILE: _bmad-output/solution-design-bmastudio-cockpit/sally-brief-connexion-inference.md =====
---
title: "Brief UX — Écran connexion au serveur d'inférence (BMAStudio)"
status: final
created: 2026-12-16
updated: 2026-12-16
for: Sally — bmad-agent-ux-designer
parent: solution-design-bmastudio-cockpit.md (section « Flux de connexion au serveur d'inférence »)
---

# Brief UX — Écran connexion au serveur d'inférence

## Contexte en trois lignes

BMAStudio exécute ses agents contre **Qwen4 servi par LM Studio** sur le PC fixe de Gilles, joint via accès distant. Il faut un écran Réglages où l'utilisateur branche ce serveur et vérifie qu'il répond — avant P3 (moteur). Aucun pixel n'est encore designé : c'est ton terrain.

## Contrat technique figé (ce que la surface DOIT gérer)

- **Champs** : URL de base du serveur (`http://localhost:1234/v1` en défaut pré-rempli), clé API optionnelle, timeout.
- **Action unique** : bouton « Tester la connexion » → ping réel `GET /v1/models` côté Rust. Résultat attendu : **la liste des modèles réellement chargés s'affiche dans la surface** (choix dans une liste vérifiée — jamais de saisie libre d'un nom de modèle).
- **Trois états uniques**, réutilisant le système de dots/pills existant (DESIGN.md `status-presence-dot`) : `connecté` / `injoignable` / `test en cours`. Pas de quatrième état inventé.
- **Cas vide / erreur** à traiter obligatoirement (cohérence EXPERIENCE.md « State Patterns ») : serveur éteint, modèle non chargé, timeout — chaque cas a un message français chaud + une action récupérable (« vérifie que LM Studio est lancé », bouton réessayer).

## Contrats hérités qui te lient

- [DESIGN.md](../prototypes/bmad-studio/DESIGN.md) : dark-first, accent cool blue réservé au live/actionnable, radius/pill/typo conformes ; ombres = popups uniquement.
- [EXPERIENCE.md](../prototypes/bmad-studio/EXPERIENCE.md) : **la nav « Réglages » n'existe pas encore dans l'IA** — la créer proprement (sidebar), sans voler de place au dashboard ; fraîcheur visible plutôt qu'état périmé silencieux ; zéro-token → aucune requête modèle implicite depuis cet écran, le ping `/v1/models` est gratuit.

## Ce qui t'appartient (décisions UX)

Placement et forme de la section Réglages ; comportement exact des trois états ; wording des messages d'erreur/vide ; interaction entre liste des modèles chargés et sélection du modèle par défaut pour l'app.

## Hors périmètre pour CE brief (pas dans ce premier écran)

Édition des tiers `[core.models]` quick/standard/deep (écran séparé ultérieur — lit `_bmad/custom/config.user.toml`) ; analytics de latence ; multi-serveurs d'inférence.

**À anticiper dès la structure de la nav « Réglages » (P5, Annexe A du doc parent)** : le périmètre des Réglages va grossir — ajout de serveurs MCP avec sélection d'outils par session, activation optionnelle de la recherche web (fournisseur + clé). Concevoir l'écran connexion comme un sous-écran extensible (« Serveur d'inférence » parmi une liste de paramètres), pas comme LA page entière.
===== END FILE =====
===== BEGIN FILE: _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md =====
---
name: BMAStudio — v2 Rust natif
status: final — validée par Gilles, 2026-12-16
note: "v1 HTML/CSS supprimée le 2026-12-16 après validation de cette v2 (git 99a31d8) ; seuls DESIGN.md et ce spine pilotent désormais"
sources:
  - ux-quick-bmastudio-rust-native.md      # spec du run (cette EXPERIENCE gagne sur elle en conflit)
  - ../../solution-design-bmastudio-cockpit/sally-brief-connexion-inference.md   # contrat technique figé
updated: 2026-12-18
---

# BMAStudio v2 — Experience Spine (rendu natif)

Fenêtre desktop unique, UI dessinée par l'app Rust elle-même (egui/slint — moteur à trancher avec Winston). Tout ce qui est stack-agnostique est hérité de la v1 : **filesystem = base de données**, principe **zéro-token** (ping `/v1/models` gratuit ; aucune requête modèle implicite depuis les Réglages), voix française chaude et concise. Ce fichier ne décrit que le comportement ; les tokens visuels restent ceux du `DESIGN.md` v1 (`../bmad-studio/DESIGN.md`), transplantsés tels quels dans le moteur natif.

## Information Architecture (inchangée + Réglages créé)

| Surface | Reached from | Purpose |
|---|---|---|
| Dashboard | App open | Ribbon phases, hero prochaine action, table ronde, dock épics |
| Skills & Workflows · Agents · Sprint · Sessions · Documents | Sidebar / palette | Identiques à la v1 |
| **Panneau projet — ouvrir / clôturer** *(nouveau, validé Gilles 2026-12-18)* | Premier lancement sans root mémorisé → **bloquant** ; en session, bouton « Clôturer le projet » de la titlebar. Navigateur d'arborescence maison egui en panneau flottant au-dessus du cockpit — contrat complet dans la section dédiée ci-dessous |
| **Réglages** *(nouveau)* | Icône en bas du rail — ouvre une **fenêtre flottante** au-dessus du cockpit (décision Gilles 2026-12-16 : jamais une page qui remplace la vue) Onglets : Serveur d'inférence · **Serveurs MCP** — contrat de surface défini dans [mcp-settings-spec.md](mcp-settings-spec.md) (stdio local, sélection d'outils par session persistée). Bandeau commun bas : « Recherche web des agents » = **switch simple**, moteur SearXNG sans clé, éteint par défaut (décision Gilles 2026-12-16 — un seul moteur sans clé ⇒ pas d'écran dédié). Esc referme |
| Command palette `Ctrl+K` | Global | Fuzzy skills/agents ; Enter copie la commande |

**Navigation = rail d'activités de 64 px** (décision Gilles 2026-12-16, remplace la sidebar liens-texte pleine hauteur jugée trop web) : icônes SVG + tooltips dessinés par l'app (jamais `title=` navigateur), indicateur actif accent en pastille sous l'icône, dot live sur Sessions, Réglages ancré en bas. Les vues de liste (Skills, Documents) ouvrent un **panneau flottant au-dessus du cockpit** plutôt qu'une page complète — la table ronde reste le fond permanent.

## Comportements liés au rendu natif (le cœur de la v2)

| Élément | Comportement contractuel |
|---|---|
| Chrome fenêtre | Titlebar dessinée par l'app : mark + titre à gauche, boutons minimize/maximize/close à droite, zone drag centrale. Plein écran = titlebar masquée, alt+Enter pour basculer |
| Barre de statut basse (26 px) | Gauche : dot watcher + fraîcheur des données ; droite : chips raccourcis `Ctrl K` · `Ctrl B`, puis `Esc`. Les raccourcis sont **toujours visibles** — idioome outil pro |
| Icônes du rail | Tooltip dessiné par l'app au survol de chaque icône (nom + rôle) — une icône seule ne doit jamais être devinée ; les tooltips rail suivent la même règle 150 ms |
| Dock épics | Languette verticale fixe à droite ; **survol → panel glisse** (.3s motion.slide), sortie de souris → refermeture + table recentrée (contrat v1). Touch : tap-to-pin |
| Scrollbars | Overlay 8 px, rail transparent, thumb `line-dark` arrondi, jamais de scrollbar système. Au fullscreen, toute vue doit tenir sans scroll |
| Tooltips / popups | Aucun tooltip natif-OS ni `title=` navigateur : popup custom 150 ms (rail d'activités inclus). Existant porteur : watcher mort → « Watcher inactif — données du {timestamp} » (règle v1 conservée) |
| États cliquables | Tout élément cliquable a un état pressé (scale .98, ~60 ms) et un focus ring accent discret 2 px pour la navigation clavier complète de l'app |
| Motion | Tween explicites 120–180 ms hors signature ; face-pop conservé (.58s overshoot scale 1.075 + settle .982/.1.012) ré-implémenté en tween natif — à valider sensoriellement sur le premier build |
| Premier lancement | ~~Welcome surface « Aucun projet BMAD détecté ici »~~ **remplacée le 2026-12-18 par le panneau projet bloquant** (contrat ci-dessous) : tout dossier vaut root, aucune détection n'est faite — pas de welcome, pas de coquille vide |

## Panneau projet — ouvrir / clôturer (contrat validé Gilles 2026-12-17→18)

Comp de référence : [mockups/modal-ouverture-projet.html](mockups/modal-ouverture-projet.html). Décisions verrouillées consignées dans la note John [`handoff-sally-projet-ouvert.md`](handoff-sally-projet-ouvert.md) — elle amorce la future story n°2 de `epic-premier-skill-disque` (Sofia).

**Modèle.** Projet unique à la fois ; root mémorisé persisté dans `~/.config/…` — **jamais dans le repo du projet ouvert** (décision Gilles 2026-12-19, en phase avec le non-goal programme « écriture hors racine projet »). **Tout dossier vaut root**, y compris vide — zéro validation « install BMad obligatoire » ; la création de l'arborescence par les agents est un chantier séparé (« Créer le projet ici » ne fait que marquer l'intention).

**Chrome titlebar.** En session : chip-info muet du projet courant + **bouton explicite « Clôturer le projet »** présent au repos (fond P2 rempli, liseré renforcé, semibold, icône sortie ; hover teinte rouge-foncé destructif). Au premier lancement : ni chip ni bouton — rien à clôturer.

**Le panneau.** Flottant ~640 px au-dessus du cockpit atténué — jamais une page qui remplace la vue. **Zéro titre** (décision Gilles) : le breadcrumb est la première ligne ; fine barre d'outils portant un vrai bouton **« ＋ Nouveau dossier »** ; corps = arborescence moderne (variante retenue, liste-monter-into abandonnée) : chevrons SVG pivotants au dépliage (.16 s), guides d'indentation 1 px discrets, pastilles arrondies hover/sélection (fond accent translucide), icônes dossier en trait même famille que la chip, lignes compactes 32 px — dossiers seuls à l'écran. Pied : chemin mono FAINT + deux actions sur le dossier choisi — **« Créer le projet ici » en accent bleu** (geste principal) et « Ouvrir ce dossier » fantôme secondaire (charge la racine telle quelle).

**Interaction.** Clic sur un nom = **sélectionne** le root sans naviguer ; triangles déplient/replient ; breadcrumb reflète et sélectionne les ancêtres ; clavier ↑↓ / Entrée valide / Échap annule. Dossier vide sélectionnable sans détour (tag discret « (vide) »). « Nouveau dossier » crée dans la sélection : champ en tête de liste, Entrée crée / Échap annule ; collision ou droits refusés = ligne d'erreur typée visible, panneau intact — jamais de dialog OS. Le mkdir est autorisé (décision Gilles 2026-12-19) : création de répertoire uniquement et à la demande explicite de l'utilisateur ; aucune autre écriture silencieuse.

**Modes.** Premier lancement sans root mémorisé : **strictement bloquant** — pas de ✕ ni d'échapappement interne ; seule sortie le bouton fenêtre (quitte l'app) ; la validation converge toujours vers une ouverture puisque tout dossier vaut root. En session, « Clôturer le projet » ré-ouvre ce panneau et **efface immédiatement la mémoire du root** (« clôturer = on n'y revient plus », Gilles 2026-12-18) : au prochain lancement c'est de nouveau ce panneau ; dans la session courante, annuler (✕/Échap) laisse travailler sur le projet déjà chargé sans perte de contexte avant nouvelle confirmation.

**Après validation d'un dossier.** Root sans `.agents/skills/` → le panneau se referme et c'est la cockpit qui affiche l'erreur déjà spécifiée en E02-REQ-05 (message visible, fenêtre intacte) — pas de double garde dans deux surfaces. Perf : rendu paresseux des lignes visibles uniquement, jamais l'arbre entier.

## Réglages → Serveur d'inférence (contrat figé, transporté de la v1/brief)

- Champs : URL (`http://localhost:1234/v1` pré-rempli), clé API optionnelle, timeout (30 s).
- **Action unique** « Tester la connexion » → ping réel `GET /v1/models` côté Rust. La liste des modèles réellement chargés s'affiche dans la surface ; le modèle par défaut se choisit **uniquement** dans cette liste vérifiée — jamais de saisie libre.
- Trois états uniques, dots réutilisés : `Test en cours` (accent pulsé, bouton désactivé) / `Connecté` (vert + latence) / `Injoignable` (rouge). Wording par cas d'échec : voir la spec du run « States and microcopy » — chaque erreur a un message chaud + bouton **Réessayer**, jamais d'impasse.
- Zéro-token : ce flux ne déclenche aucune requête modèle.

## Voix (héritée de la v1, inchangée)

| Do | Don't |
|---|---|
| « Bonsoir, Gilles · 2 agents en cours de travail » | Jargon statut bar d'IDE |
| « ▶ Continuer » verbe-first | « Submit » / « OK » |
| Erreurs qui disent quoi faire (« vérifie que LM Studio tourne ») | Écrans vides sans issue |

## Ce que la v2 refuse (vs v1)

Chrome et scrollbars délégués au système · tooltips navigateur · raccourcis claviers cachés · HTML comme prototype de validation. L'interactif v2 se prototyppe **dans le moteur choisi**, pas en CSS.
===== END FILE =====
===== BEGIN FILE: _bmad-output/prototypes/bmad-studio-native/ux-quick-bmastudio-rust-native.md =====
---
title: "BMAStudio — UX v2, rendu Rust natif"
template: ux-quick
label: "Quick UX Spec"
status: final — validée par Gilles sur les comps, 2026-12-16
created: 2026-12-16
updated: 2026-12-16
mode: fast
companions: [EXPERIENCE.md]
sources:
  - ../bmad-studio/DESIGN.md          # subsiste — contrat de tokens vivant, transplanté dans le moteur natif
  - ../solution-design-bmastudio-cockpit/sally-brief-connexion-inference.md   # contrat technique figé de Winston
note_v1: "La v1 HTML/CSS (index.html + EXPERIENCE) a été supprimée le 2026-12-16 après validation de cette v2 — récupérable via git commit 99a31d8. Le dossier ../bmad-studio/ ne subsiste que pour DESIGN.md."
---

# BMAStudio — UX v2, rendu Rust natif

Spec compacte du **second UX complet** pour BMAStudio — la version retenue : même produit et IA que la v1, mais conçue pour un rendu **Rust natif** (UI dessinée par l'app elle-même, façon [ArtCraft Native](https://github.com/storytold/artcraft/blob/main/artcraft-native/README.md) — egui/slint sur Rust pur, pas de WebView). La v1 HTML/CSS a été supprimée le 2026-12-16 après validation par Gilles (récupérable : git `99a31d8`) ; seuls [`../bmad-studio/DESIGN.md`](../bmad-studio/DESIGN.md) (tokens) et ce dossier v2 pilotent désormais. En cas de conflit, le compagnon [EXPERIENCE.md](EXPERIENCE.md) gagne sur ce résumé.

## Table of Contents

- [Goal and surfaces](#goal-and-surfaces)
- [Key flow](#key-flow)
- [States and microcopy](#states-and-microcopy)
- [Visual direction and mockups](#visual-direction-and-mockups)
- [Open questions](#open-questions)

## Goal and surfaces

Même cockpit que la v1 — « agents autour de la table ronde, les skills sont ce qu'ils portent », filesystem = base de données, principe zéro-token. La différence : plus aucune surface navigateur (chrome OS, scrollbars système, focus ring web). Les 4 surfaces porteuses :

| Surface | Rôle | Comp |
|---|---|---|
| Dashboard cockpit (table ronde) | Qui travaille maintenant + prochaine action | [mockups/dashboard-native.html](mockups/dashboard-native.html) |
| Réglages → Serveur d'inférence (**fenêtre flottante** ouverte par l'icône Réglages du rail ; page standalone obsolète supprimée) | Brancher et vérifier le serveur LM Studio/Qwen4 avant P3 | [dashboard-native.html?demo=regl](mockups/dashboard-native.html?demo=regl) (connecté), [`?demo=regmcp`](mockups/dashboard-native.html?demo=regmcp) (onglet MCP) ; états d'erreur archivés dans `captures/regl-err.png` |
| Profil agent (face-pop, radius 20 « qui vient vers toi ») | Profiler + Parler → chat **en remplacement** du profil | [dashboard-native.html?demo=profile](mockups/dashboard-native.html?demo=profile), [chat](mockups/dashboard-native.html?demo=chat) |
| Palette `Ctrl+K` | Commande fuzzy skills/agents ; Enter copie la commande + toast | [dashboard-native.html?demo=palette](mockups/dashboard-native.html?demo=palette) |

**Densité de la table** (décision Gilles 2026-12-16, remplace les cartes vides) : aucun siège vide — les **9 personas réels du repo** (Mary, John, Winston, Sofia, Sally, Amelia, Clio, Nadia, Smithy), et **un seul bouton « Inviter un agent »** en bas-gauche de la scène. Chaque invitation fait entrer une tuile qui **agrandit l'ellipse automatiquement** (les sièges existants se réorganisent avec une courbe .45s) — jusqu'à la capacité 12 du DESIGN.md, au-delà : « Table complète », le repli en rangées restant le pattern v1. Les candidats de démo (Quinn/Rita/Leo, tagués `démo` dans le comp) seront remplacés par les modules communautaires réels.

Form-factor : fenêtre desktop plein écran ou redimensionnable, **chrome dessiné par l'app** (titlebar custom, boutons fenêtre dessinés, barre de statut basse). Moteur exact (egui vs slint) = décision Winston.

## Key flow

« Brancher le serveur d'inférence et rendre la table ronde live » — contrat technique de Winston inchangé :

1. Entrée : icône **Réglages** en bas du rail d'activités → la surface s'ouvre en **fenêtre flottante au-dessus du cockpit** (décision Gilles 2026-12-16), avec tabs extensibles « Serveurs MCP » / « Recherche web » déjà posés.
2. Onglet « Serveur d'inférence » pré-rempli : URL `http://localhost:1234/v1`, clé API optionnelle, timeout 30 s.
3. Clic sur **Tester la connexion** → ping réel `GET /v1/models` côté Rust — seul appel réseau du flux, gratuit (zéro-token). État « Test en cours » : bouton désactivé, spinner dessiné nativement.
4. **Climax** : liste des modèles réellement chargés apparaît dans le select — le modèle par défaut se choisit uniquement dans cette liste vérifiée, jamais de saisie libre. Dot vert + « Connecté — 2 modèles chargés · 42 ms ».
5. Le dashboard hérite du résultat : dots de présence alimentés par `/v1/models` et le watcher, sans aucune requête modèle implicite depuis les Réglages.

**Branche d'échec** (voir table ci-dessous) : chaque cas revient à l'étape 3 via un bouton Réessayer — jamais d'impasse.

## States and microcopy

Trois états serveur uniques, système de dots v1 réutilisé — pas de quatrième état.

| État | Traitement visuel | Microcopy (français chaud) |
|---|---|---|
| Test en cours | dot accent + anneau pulsé ; bouton désactivé | « Test en cours… » |
| Connecté | dot vert plein | « Connecté — serveur joignable » + latence du ping |
| Injoignable · serveur éteint | dot rouge | « LM Studio semble éteint — vérifie qu'il tourne, puis **Réessayer** » |
| Injoignable · modèle non chargé | dot rouge (même famille) | « Le serveur répond mais aucun modèle n'est chargé — ouvre LM Studio et charge Qwen4. » + Réessayer |
| Injoignable · timeout | dot rouge | « Pas de réponse en 30 s — le PC fixe est-il joignable en accès distant ? **Réessayer** » |

Premier lancement sans projet : welcome surface v1 reprise (« Aucun projet BMAD détecté ici »). Accessibility/clavier hérités de la v1 sans changement : `Ctrl+K`, `Ctrl+B`, `Esc` — et le rendu natif les rend **visibles en permanence** (chips kbd dans la sidebar + barre de statut), au lieu d'être des raccourcis cachés.

## Visual direction and mockups

Le DNA v1 est repris tel quel (il est stack-agnostique) : ink blues en 4 marches, accent cool blue réservé au live/actionnable, Inter, statuts couleur-data uniquement, radius ≤ pills. Ce qui change pour le natif — c'est toute la colonne vertébrale du doute de Gilles :

| Idioome web (v1) | Idioome natif (v2) |
|---|---|
| Chrome/fenêtre délégués au système ou absents | **Titlebar et boutons fenêtre dessinés par l'app** (zone de drag intégrée) |
| Scrollbars navigateur | Barres overlay fines 8 px dessinées, rail transparent ; contenu calibré pour ne pas scroller au fullscreen |
| Tooltips `title=` du navigateur | Popups custom 150 ms |
| Transitions CSS (.3s easings) | Motion immediate-mode : 120–180 ms courbes explicites ; le face-pop (scale .94→1.075 overshoot) reste la signature, ré-implémentée en tween natif |
| Menu latéral liens-texte pleine hauteur (registre site web) | **Rail d'activités 64 px** : icônes + tooltips custom, vues de liste en panneaux flottants, cockpit permanent derrière — décision Gilles 2026-12-16 |
| Raccourcis claviers invisibles | Chips `Ctrl K` / `Esc` persistants dans la barre de statut — un outil pro affiche ses raccourcis |
| États de survol uniquement | États pressés (`scale .98`) sur tout élément cliquable + focus ring accent discret pour la navigation clavier |

Aucun nouveau token, pas d'ambre, ombres = popups seulement (règles v1 en vigueur).

**Statut des comps (2026-12-16, validés par capture headless Firefox 1520×940 — zéro débordement)** : les deux écrans sont des comps HTML/CSS **hi-fi interactifs simulant les idiomes natifs** de la table ci-dessus (titlebar app-drawn, keycaps, scrollbars fines, focus rings, états pressés) — technologie d'exploration seulement. Premières versions SVG abandonnées (texte dessiné à l'aveugle → débordements). Le prototype v2 shipped sera construit **dans le moteur Rust choisi** ([open questions](#open-questions)), jamais en CSS. Captures de référence : `mockups/captures/`.

## Open questions

| Question | Propriétaire | Bloquant ? |
|---|---|---|
| Moteur de rendu : egui (proche ArtCraft Native) vs slint vs Tauri-crafté après tout | **Winston** | Oui — conditionne le prototype interactif v2 |
| Face-pop à .58s avec overshoot dans un contexte immediate-mode : gérable, mais l'échantillonnage des animations change la sensation — valider sur le premier comp vivant | Sally + Winston | Non |
| Light theme : conservé (v1) ou abandonné en v2 natif ? [ASSUMPTION: abandonné — dark-first renforcé par l'absence de chrome système à contrôler] | Gilles | Non |
| Placement Réglages bas-sidebar repris de la reco brief, jamais validé explicitement par Gilles [ASSUMPTION: validé par défaut pour la v2] | Gilles | Non |

---

**Bilan fast-mode :** 3 hypothèses taguées (light theme, placement Réglages, moteur rendu en attente Winston), aucune section réglée-out. La spec est prête à durcir en contrats `EXPERIENCE.md` finals dès que le doute sur la stack est tranché avec Winston — ou de revenir piocher dans la v1 gelée à tout moment.
===== END FILE =====
===== BEGIN FILE: _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md =====
---
title: "BMAStudio — Solution Design : cockpit BMAD full Rust natif (egui)"
template: solution-design
version: 2.0.0
category: decisions
status: final
created: 2026-12-16
updated: 2026-12-16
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
| Instance SearXNG retenue : auto-hébergée sur le PC fixe ou instance publique ? (le switch reste éteint par défaut dans les deux cas) | Gilles + Winston | début P5 |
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

**P6 — orchestration :** N sessions concurrentes du gestionnaire (mêmes outils, contextes séparés), annulation groupée. Débit borné par l'inférence locale sérialisée.

**Hors périmètre même après P6 sans nouvelle décision** : agents sur d'autres machines, écriture hors racine projet, outils shell génériques, MCP distant avec auth et marketplace de serveurs.
===== END FILE =====

Read the agent instruction files (`AGENTS.md`, `CLAUDE.md`, or equivalents) at the repository root and in the directories the diff touches; those are the rules. They are inlined here — the repository root `AGENTS.md`; this repository has no `CLAUDE.md` and no nested `AGENTS.md` (checked 2026-12-21):

===== BEGIN FILE: AGENTS.md =====
# Instructions agent — BMAD-UX

## Revue visuelle obligatoire pour les projets graphiques

Règle du dépôt (décision Gilles, 2026-12-17) : **pour tout projet graphique/UI de rendu**
(ce repo : `bma-studio` et ses successeurs), une revue de code qui s'arrête à l'inspection
statique est **incomplète**. Elle doit être complétée par une vérification visuelle et
fonctionnelle du rendu réel, via le serveur MCP **computer-use-linux**.

Concrètement, lors d'une revue (`bmad-build`/`bmad-build-auto`, `bmad-code-review`, passe
manuelle) portant sur du code qui affiche ou anime de l'interface :

1. **Lancer le build concerné** (ex. `cargo run --manifest-path Cargo.toml`, workspace racine) en
   gardant la fenêtre ouverte pendant la vérification.
2. **Vérifier l'affichage** — `list_windows` + `screenshot` sur la fenêtre cible ; comparer
   au contrat visuel du ticket (tokens DESIGN.md, comps mockups) : couleurs, dimensions,
   polices, bordures, absence de chrome non voulu.
3. **Vérifier le fonctionnement** — `click`, `drag`, `scroll`, `press_key` selon les actions
   livrées par le slice ; confirmer l'effet observable attendu (action OS, état hover/pressé,
   animation, etc.) avec captures d'écran avant/après comme preuve.
4. **Consigner la preuve** — joindre ou référencer les captures dans le plan du ticket /
   le rapport de revue ; noter tout écart visuel constaté comme finding daté et localisé.

Seul cas autorisé sans vérification visuelle : environnement sans affichage/compositeur,
ou app non lançable dans la session — alors **le dire explicitement** dans le log de revue,
jamais ne l'omettre en silence.

Cette règle s'ajoute aux revues par inspection existantes ; elle ne les remplace pas.
===== END FILE =====

Then read the unified diff at

===== BEGIN FILE: /tmp/bmad-32-rederive-change.diff =====
diff --git a/Cargo.lock b/Cargo.lock
index fc2a8c0..a0ef00e 100644
--- a/Cargo.lock
+++ b/Cargo.lock
@@ -125,6 +125,18 @@ version = "1.5.2"
 source = "registry+https://github.com/rust-lang/crates.io-index"
 checksum = "107d767ae7f210ff0fc54d5c3a5b82d419af40bac5d038cc0a8a85c1c9720d0c"
 
+[[package]]
+name = "base64"
+version = "0.22.1"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "72b3254f16251a8381aa12e40e3c4d2f0199f8c6508fbecb9d91f575e0fbb8c6"
+
+[[package]]
+name = "base64"
+version = "0.23.1"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "ac07cdecf99051d9a5238b80f35af32cdeba5b336e55d957b318b50137e18da5"
+
 [[package]]
 name = "bit-set"
 version = "0.8.0"
@@ -188,6 +200,8 @@ dependencies = [
  "egui",
  "image",
  "libc",
+ "reqwest",
+ "serde_json",
 ]
 
 [[package]]
@@ -230,6 +244,12 @@ version = "0.1.0"
 source = "registry+https://github.com/rust-lang/crates.io-index"
 checksum = "8f1fe948ff07f4bd06c30984e69f5b4899c516a3ef74f34df92a2df2ab535495"
 
+[[package]]
+name = "bytes"
+version = "1.12.2"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "776dfebd015e2d8732c684a2c71003674ccb49457b539b9e82151ba38e96dd7c"
+
 [[package]]
 name = "calloop"
 version = "0.13.0"
@@ -719,12 +739,34 @@ dependencies = [
  "percent-encoding",
 ]
 
+[[package]]
+name = "futures-channel"
+version = "0.3.34"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "b1f9e3d69d39e4862ffed03ed071a76f9a13ba1d9109d355b0f0aa6b15e393c4"
+dependencies = [
+ "futures-core",
+ "futures-sink",
+]
+
 [[package]]
 name = "futures-core"
 version = "0.3.34"
 source = "registry+https://github.com/rust-lang/crates.io-index"
 checksum = "92d699e522242e69e3003b94ecc1f960f3a5e015aa7c5d7486e65ad01dd94f5e"
 
+[[package]]
+name = "futures-io"
+version = "0.3.34"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "53c0fa8157de1303bfffdaa1cc2a673bfffb60102f76b0ef4441659124373fed"
+
+[[package]]
+name = "futures-sink"
+version = "0.3.34"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "1944426bf7d03f1d14f708785e4b33efd750b36d48a157b836b3efc15ede8e1d"
+
 [[package]]
 name = "futures-task"
 version = "0.3.34"
@@ -738,7 +780,10 @@ source = "registry+https://github.com/rust-lang/crates.io-index"
 checksum = "0d50a92467f8ba5dd6e3ee5d4bd04d73ab2e4e1c44474a0674821dfce14b79bc"
 dependencies = [
  "futures-core",
+ "futures-io",
+ "futures-sink",
  "futures-task",
+ "memchr",
  "pin-project-lite",
  "slab",
 ]
@@ -938,6 +983,89 @@ version = "0.2.1"
 source = "registry+https://github.com/rust-lang/crates.io-index"
 checksum = "dfa686283ad6dd069f105e5ab091b04c62850d3e4cf5d67debad1933f55023df"
 
+[[package]]
+name = "http"
+version = "1.6.0"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "a07dc2d082802d1782faa5b3c8ac252f3a4fc89f51e76c3f37dc2d1a5b857c05"
+dependencies = [
+ "bytes",
+ "itoa",
+]
+
+[[package]]
+name = "http-body"
+version = "1.1.0"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "ca2a8f2913ee65f60facd6a5905613afaa448497a0230cc41ce022d93290bc2c"
+dependencies = [
+ "bytes",
+ "http",
+]
+
+[[package]]
+name = "http-body-util"
+version = "0.1.5"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "23169fe34a5fbcdd3f3862e78fb9b6fccd5f02a6dc6f732547005d45631ce71c"
+dependencies = [
+ "bytes",
+ "futures-core",
+ "http",
+ "http-body",
+ "pin-project-lite",
+]
+
+[[package]]
+name = "httparse"
+version = "1.10.1"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "6dbf3de79e51f3d586ab4cb9d5c3e2c14aa28ed23d180cf89b4df0454a69cc87"
+
+[[package]]
+name = "hyper"
+version = "1.13.1"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "0b4103e2402359816f712c8d94e2258d6a1af36030e67bdec27448b22526eb0c"
+dependencies = [
+ "atomic-waker",
+ "bytes",
+ "futures-core",
+ "http",
+ "http-body",
+ "httparse",
+ "itoa",
+ "pin-project-lite",
+ "smallvec",
+ "tokio",
+ "want",
+]
+
+[[package]]
+name = "hyper-util"
+version = "0.1.22"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "94af64f0498600fb68aac31ebe9a148489f3f12b989fc22072be2b82368e268a"
+dependencies = [
+ "base64 0.23.1",
+ "bytes",
+ "futures-channel",
+ "futures-util",
+ "http",
+ "http-body",
+ "httparse",
+ "hyper",
+ "ipnet",
+ "libc",
+ "percent-encoding",
+ "pin-project-lite",
+ "socket2",
+ "sync_wrapper",
+ "tokio",
+ "tower-service",
+ "tracing",
+]
+
 [[package]]
 name = "icu_collections"
 version = "2.4.0"
@@ -1088,6 +1216,18 @@ dependencies = [
  "libc",
 ]
 
+[[package]]
+name = "ipnet"
+version = "2.12.3"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "007d6e6b91097094791302ccc6cd0588e0700ddac5c6829035bcd71eff4dc433"
+
+[[package]]
+name = "itoa"
+version = "1.0.19"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "3bd1574e617a9a6c1f8f8181bd7e841e1f20e4277607ef28945765188d6284d4"
+
 [[package]]
 name = "jni"
 version = "0.22.5"
@@ -2025,6 +2165,40 @@ version = "1.1.0"
 source = "registry+https://github.com/rust-lang/crates.io-index"
 checksum = "19b30a45b0cd0bcca8037f3d0dc3421eaf95327a17cad11964fb8179b4fc4832"
 
+[[package]]
+name = "reqwest"
+version = "0.12.28"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "eddd3ca559203180a307f12d114c268abf583f59b03cb906fd0b3ff8646c1147"
+dependencies = [
+ "base64 0.22.1",
+ "bytes",
+ "futures-channel",
+ "futures-core",
+ "futures-util",
+ "http",
+ "http-body",
+ "http-body-util",
+ "hyper",
+ "hyper-util",
+ "js-sys",
+ "log",
+ "percent-encoding",
+ "pin-project-lite",
+ "serde",
+ "serde_json",
+ "serde_urlencoded",
+ "sync_wrapper",
+ "tokio",
+ "tower",
+ "tower-http",
+ "tower-service",
+ "url",
+ "wasm-bindgen",
+ "wasm-bindgen-futures",
+ "web-sys",
+]
+
 [[package]]
 name = "rustc-hash"
 version = "1.1.0"
@@ -2078,6 +2252,12 @@ version = "1.0.23"
 source = "registry+https://github.com/rust-lang/crates.io-index"
 checksum = "cf54715a573b99ac80df0bc206da022bcd442c974952c7b9720069370852e21f"
 
+[[package]]
+name = "ryu"
+version = "1.0.23"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "9774ba4a74de5f7b1c1451ed6cd5285a32eddb5cccb8cc655a4e50009e06477f"
+
 [[package]]
 name = "same-file"
 version = "1.0.6"
@@ -2134,6 +2314,31 @@ dependencies = [
  "syn 3.0.10",
 ]
 
+[[package]]
+name = "serde_json"
+version = "1.0.157"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "debc07d7854b58dfc9e9b75c1ed833dbc8fa7e5a1458fc0c7e33d217567eb9cc"
+dependencies = [
+ "itoa",
+ "memchr",
+ "serde",
+ "serde_core",
+ "zmij",
+]
+
+[[package]]
+name = "serde_urlencoded"
+version = "0.7.1"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "d3491c14715ca2294c4d6a88f15e84739788c1d030eed8c110436aafdaa2f3fd"
+dependencies = [
+ "form_urlencoded",
+ "itoa",
+ "ryu",
+ "serde",
+]
+
 [[package]]
 name = "shlex"
 version = "2.0.1"
@@ -2254,6 +2459,16 @@ dependencies = [
  "serde",
 ]
 
+[[package]]
+name = "socket2"
+version = "0.6.7"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "6c82ecb6d3ec0fdcb95f7888314ae961077031c05fb6977ed0f27dab5433f17b"
+dependencies = [
+ "libc",
+ "windows-sys 0.61.2",
+]
+
 [[package]]
 name = "spirv"
 version = "0.3.0+sdk-1.3.268.0"
@@ -2319,6 +2534,15 @@ dependencies = [
  "unicode-ident",
 ]
 
+[[package]]
+name = "sync_wrapper"
+version = "1.0.3"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "38e2e59f9899319b8392d162b49e5c1aa92bea310f46378de43eba6e47f5aebb"
+dependencies = [
+ "futures-core",
+]
+
 [[package]]
 name = "synstructure"
 version = "0.14.0"
@@ -2422,7 +2646,11 @@ version = "1.54.2"
 source = "registry+https://github.com/rust-lang/crates.io-index"
 checksum = "f7702d3d4e86c25d85d951165f46c3ca888d603a63ed730268bec62f60d67312"
 dependencies = [
+ "libc",
+ "mio",
  "pin-project-lite",
+ "socket2",
+ "windows-sys 0.61.2",
 ]
 
 [[package]]
@@ -2455,6 +2683,51 @@ dependencies = [
  "winnow",
 ]
 
+[[package]]
+name = "tower"
+version = "0.5.3"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "ebe5ef63511595f1344e2d5cfa636d973292adc0eec1f0ad45fae9f0851ab1d4"
+dependencies = [
+ "futures-core",
+ "futures-util",
+ "pin-project-lite",
+ "sync_wrapper",
+ "tokio",
+ "tower-layer",
+ "tower-service",
+]
+
+[[package]]
+name = "tower-http"
+version = "0.6.11"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "4cfcf7e2740e6fc6d4d688b4ef00650406bb94adf4731e43c096c3a19fe40840"
+dependencies = [
+ "bitflags 2.13.2",
+ "bytes",
+ "futures-util",
+ "http",
+ "http-body",
+ "pin-project-lite",
+ "tower",
+ "tower-layer",
+ "tower-service",
+ "url",
+]
+
+[[package]]
+name = "tower-layer"
+version = "0.3.3"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "121c2a6cda46980bb0fcd1647ffaf6cd3fc79a013de288782836f6df9c48780e"
+
+[[package]]
+name = "tower-service"
+version = "0.3.3"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "8df9b6e13f2d32c91b9bd719c00d1958837bc7dec474d94952798cc8e69eeec3"
+
 [[package]]
 name = "tracing"
 version = "0.1.45"
@@ -2472,6 +2745,12 @@ version = "0.1.37"
 source = "registry+https://github.com/rust-lang/crates.io-index"
 checksum = "35ce68ad442924d0ecb5b35745e9f6c4acff2825ebb76cfccafacef9eed5315f"
 
+[[package]]
+name = "try-lock"
+version = "0.2.5"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "e421abadd41a4225275504ea4d6566923418b7f05506fbc9c0fe86ba7396114b"
+
 [[package]]
 name = "ttf-parser"
 version = "0.25.1"
@@ -2554,6 +2833,15 @@ dependencies = [
  "winapi-util",
 ]
 
+[[package]]
+name = "want"
+version = "0.3.2"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "ec4cdd0dd910afe868b7ef477227d8d538b46b3075031afee8a9f2acb0a2ed0b"
+dependencies = [
+ "try-lock",
+]
+
 [[package]]
 name = "wasi"
 version = "0.11.1+wasi-snapshot-preview1"
@@ -3348,6 +3636,12 @@ version = "0.6.10"
 source = "registry+https://github.com/rust-lang/crates.io-index"
 checksum = "7e4ed0bf7436019eef56a2c8f4a7a7b420b63852ef94040b93a82877682feb14"
 
+[[package]]
+name = "zmij"
+version = "1.0.23"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+checksum = "29666d0abbfad1e3dc4dcf6144730dd3a3ab225bbbdac83319345b1b44ccfc1b"
+
 [[package]]
 name = "zune-core"
 version = "0.5.5"
diff --git a/_bmad-output/program-bmastudio-cockpit/evidence-e05-req03-04-05-ping-connexion/NOTES.md b/_bmad-output/program-bmastudio-cockpit/evidence-e05-req03-04-05-ping-connexion/NOTES.md
new file mode 100644
index 0000000..190743d
--- /dev/null
+++ b/_bmad-output/program-bmastudio-cockpit/evidence-e05-req03-04-05-ping-connexion/NOTES.md
@@ -0,0 +1,54 @@
+# Notes de preuve — revue visuelle story 3.2 (E05-REQ-03/-04/-05)
+
+Inventaire au 2026-12-21 (Europe/Paris) :
+
+- `00-app-boot-catalogue.png` — boot app, catalogue sain (MCP screenshot).
+- `02-reglages-jamais-teste.png` — état initial « jamais testé », fenêtre Réglages (MCP).
+- `03-reglages-connecte.png` — S1 succès : dot vert, « Connecté — serveur joignable »,
+  subline ping + latence, tag GREEN, liste vérifiée. Journal stub : exactement un
+  `GET /v1/models`, zéro requête modèle (INV-1). (MCP screenshot + clic stdio.)
+- `04-reglages-modele-selectionne.png` — clic ligne modèle → pastille accent. (MCP.)
+- `05-reglages-rouverture-persistence.png` — Esc + réouverture : sélection conservée ;
+  `modele = qwen4-14b-gpu` persisté dans la config plate (décision 1.b). (MCP.)
+- `06-reglages-serveur-eteint.png` — NON VALIDE : clics refusés par le portail
+  « Bureau à distance » (dialogue de consentement), panneau jamais ouvert. Conservée
+  comme trace du blocage portail.
+- `06b-serveur-eteint-preuve-manuelle-gilles.png` — S2 validé par clic manuel de
+  Gilles (2026-12-21) : port mort 127.0.0.1:1 → dot rouge + « Injoignable »,
+  boîte rouge « LM Studio semble éteint — vérifie qu'il tourne, puis Réessayer » +
+  bouton outline « Réessayer ». Wording conforme à la table « States and microcopy »
+  du contrat (différente du regl-err.png obsolète, page standalone).
+- `07a-reglages-test-encours.png` — S3 en cours : « Test en cours… », dot accent
+  pulsé, bouton désactivé (stub muet 127.0.0.1:18235, timeout 5 s). (MCP stdio.)
+- `07c-reglages-timeout.png` — S3 après timeout : « Pas de réponse en 5 s — le PC
+  fixe est-il joignable en accès distant ? Réessayer » + Réessayer outline.
+  (`07b` supprimée : trame identique à `07a`, prise trop tôt.)
+- `08-reglages-http401.png` — S4 : « Le serveur a répondu HTTP 401 — vérifie l'URL
+  et la clé API, puis Réessayer » (décision 2.a). (MCP stdio.)
+- `09-reglages-modele-noncharge.png` — S5 : « Le serveur répond mais aucun modèle
+  n'est chargé — ouvre LM Studio et charge Qwen4. ». (MCP stdio.)
+- `10-reglages-fantome-ecarte.png` — S6 : seed `modele = modele-fantome` + stub ok →
+  après ping, liste sans sélection du fantôme ; config réécrite `modele =` vide.
+  (MCP stdio.)
+- Journaux stubs `journal-s1/s3/s4/s5/s6.log` — INV-1 : exactement un
+  `GET /v1/models` par test, zéro chemin modèle.
+
+## Findings datés
+
+- 2026-12-20 : outil `click` du harnais cassé (« Invalid URL ») ; contourné par appel
+  stdio direct au serveur MCP. Portail RemoteDesktop : dialogues de consentement en
+  série (spam signalé par Gilles) ; pas d'option « toujours autoriser » ; un lot
+  d'entrées = un dialogue, approuvé par Gilles le 2026-12-21.
+- 2026-12-21 : écart visuel constaté entre le build et le comp flottante approuvée
+  (`prototypes/bmad-studio-native/mockups/captures/regfloat.png`, comp contrat
+  `dashboard-native.html?demo=regl`) : panneau explicatif droit absent, dropdown
+  natif vs liste cliquable, ligne SearXNG en bas vs haut, libellés de champs tronqués,
+  slider vs champ numérique timeout, en-tête sans sous-ligne ni croix. La plupart de
+  ces écarts héritent de la fenêtre S1 (acceptée commit 57a0c50) ; le layout 3.2 s'était
+  ancré sur regl-ok/regl-err (page standalone obsolète). Décision Gilles attendue :
+  story de suivi d'alignement vs élargissement du périmètre 3.2.
+
+## Nettoyage
+
+- Config app restaurée depuis `/tmp/bma-config-backup.toml` (original : url défaut,
+  `timeout_s = 1`). App et stubs arrêtés après S6.
\ No newline at end of file
diff --git a/_bmad-output/program-bmastudio-cockpit/evidence-e05-req03-04-05-ping-connexion/journal-s1.log b/_bmad-output/program-bmastudio-cockpit/evidence-e05-req03-04-05-ping-connexion/journal-s1.log
new file mode 100644
index 0000000..2a4e7c3
--- /dev/null
+++ b/_bmad-output/program-bmastudio-cockpit/evidence-e05-req03-04-05-ping-connexion/journal-s1.log
@@ -0,0 +1 @@
+GET /v1/models
diff --git a/_bmad-output/program-bmastudio-cockpit/evidence-e05-req03-04-05-ping-connexion/journal-s3.log b/_bmad-output/program-bmastudio-cockpit/evidence-e05-req03-04-05-ping-connexion/journal-s3.log
new file mode 100644
index 0000000..2a4e7c3
--- /dev/null
+++ b/_bmad-output/program-bmastudio-cockpit/evidence-e05-req03-04-05-ping-connexion/journal-s3.log
@@ -0,0 +1 @@
+GET /v1/models
diff --git a/_bmad-output/program-bmastudio-cockpit/evidence-e05-req03-04-05-ping-connexion/journal-s4.log b/_bmad-output/program-bmastudio-cockpit/evidence-e05-req03-04-05-ping-connexion/journal-s4.log
new file mode 100644
index 0000000..2a4e7c3
--- /dev/null
+++ b/_bmad-output/program-bmastudio-cockpit/evidence-e05-req03-04-05-ping-connexion/journal-s4.log
@@ -0,0 +1 @@
+GET /v1/models
diff --git a/_bmad-output/program-bmastudio-cockpit/evidence-e05-req03-04-05-ping-connexion/journal-s5.log b/_bmad-output/program-bmastudio-cockpit/evidence-e05-req03-04-05-ping-connexion/journal-s5.log
new file mode 100644
index 0000000..2a4e7c3
--- /dev/null
+++ b/_bmad-output/program-bmastudio-cockpit/evidence-e05-req03-04-05-ping-connexion/journal-s5.log
@@ -0,0 +1 @@
+GET /v1/models
diff --git a/_bmad-output/program-bmastudio-cockpit/evidence-e05-req03-04-05-ping-connexion/journal-s6.log b/_bmad-output/program-bmastudio-cockpit/evidence-e05-req03-04-05-ping-connexion/journal-s6.log
new file mode 100644
index 0000000..2a4e7c3
--- /dev/null
+++ b/_bmad-output/program-bmastudio-cockpit/evidence-e05-req03-04-05-ping-connexion/journal-s6.log
@@ -0,0 +1 @@
+GET /v1/models
diff --git a/_bmad-output/program-bmastudio-cockpit/evidence-e05-req03-04-05-ping-connexion/loop1-journal-stub.log b/_bmad-output/program-bmastudio-cockpit/evidence-e05-req03-04-05-ping-connexion/loop1-journal-stub.log
new file mode 100644
index 0000000..2260cf3
--- /dev/null
+++ b/_bmad-output/program-bmastudio-cockpit/evidence-e05-req03-04-05-ping-connexion/loop1-journal-stub.log
@@ -0,0 +1,2 @@
+2026-12-21T10:46:45 GET /v1/models
+2026-12-21T10:48:05 GET /v1/models
diff --git a/_bmad-output/program-bmastudio-cockpit/tickets/initiative-native-views/tickets/epic-reglages-inference/tickets/story-la-fenetre-reglages-possee-pre-remplie-et-persistante-plan.md b/_bmad-output/program-bmastudio-cockpit/tickets/initiative-native-views/tickets/epic-reglages-inference/tickets/story-la-fenetre-reglages-possee-pre-remplie-et-persistante-plan.md
index 9c035e0..38f3121 100644
--- a/_bmad-output/program-bmastudio-cockpit/tickets/initiative-native-views/tickets/epic-reglages-inference/tickets/story-la-fenetre-reglages-possee-pre-remplie-et-persistante-plan.md
+++ b/_bmad-output/program-bmastudio-cockpit/tickets/initiative-native-views/tickets/epic-reglages-inference/tickets/story-la-fenetre-reglages-possee-pre-remplie-et-persistante-plan.md
@@ -3,7 +3,7 @@ title: 'Fenêtre flottante Réglages posée au contrat figé et persistante —
 type: feature
 ticket: 1
 created: '2026-12-20'
-status: built
+status: done
 baseline_revision: 4b975f4567a66bbee8fd8ebb06298a6915379b04
 route: full
 route_source: auto
diff --git a/_bmad-output/program-bmastudio-cockpit/tickets/initiative-native-views/tickets/epic-reglages-inference/tickets/story-un-test-de-connexion-honnete-en-un-clic-plan.md b/_bmad-output/program-bmastudio-cockpit/tickets/initiative-native-views/tickets/epic-reglages-inference/tickets/story-un-test-de-connexion-honnete-en-un-clic-plan.md
new file mode 100644
index 0000000..01bb8c0
--- /dev/null
+++ b/_bmad-output/program-bmastudio-cockpit/tickets/initiative-native-views/tickets/epic-reglages-inference/tickets/story-un-test-de-connexion-honnete-en-un-clic-plan.md
@@ -0,0 +1,161 @@
+---
+title: 'Un test de connexion honnête en un clic — ping /v1/models, trois états, liste vérifiée (S2)'
+type: feature
+ticket: 2
+created: '2026-12-20'
+status: in-review
+baseline_revision: 5fab0f678f4b3a27aff93f26b59de7d4aa0afa44
+route: full
+route_source: auto
+risk: medium
+review: quick
+review_source: pinned
+lenses_ran: [quick]
+review_loop_iteration: 1
+context:
+  - _bmad-output/solution-design-bmastudio-cockpit/sally-brief-connexion-inference.md      # contrat FIGÉ écran Serveur d'inférence — ne pas rouvrir
+  - _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md                               # Réglages → Serveur d'inférence : trois états, dots, zéro-token
+  - _bmad-output/prototypes/bmad-studio-native/ux-quick-bmastudio-rust-native.md           # table « States and microcopy » : wordings figés des 5 cas
+  - _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md    # §Intégration flux connexion (canaux mpsc typés) + §Configuration modèles
+---
+
+<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">
+
+## Intent
+
+**Traces:** E05-REQ-03, E05-REQ-04, E05-REQ-05 — INV-1, INV-2
+
+**Problem:** S1 a posé la fenêtre et les champs, mais aucun test réel : Gilles ne peut pas vérifier que son serveur d'inférence répond, et S2 est le seul appel réseau du P2 — il doit être honnête (INV-1 zéro token, INV-2 jamais de faux vert).
+
+**Approach:** ping `GET {url}/models` côté Rust (reqwest, thread std + canal mpsc typé dans le process, idiome solution design) au clic du bouton unique « Tester la connexion » ; trois états uniques réutilisant les dots avec la table « States and microcopy » figée ; liste des modèles réellement chargés affichée telle quelle, défaut choisi uniquement par clic dedans.
+
+## Boundaries & Constraints
+
+**Always:**
+- INV-1 : exactement un `GET /v1/models` par clic, timeout = champ `timeout_s` ; aucune requête modèle (jamais `/v1/chat/completions` ni autre).
+- INV-2 : « Connecté » = preuve du ping réussi + latence affichée ; échec = wording chaud par cas + Réessayer, jamais d'impasse.
+- Contrat FIGÉ non rouvert : wordings de la table « States and microcopy » tels quels ; trois états, pas de quatrième ; bouton unique.
+- Champs et persistance hérités de S1 sans modification : `url`/`cle`/`timeout_s`/`searxng`, format plat et parser défensif inchangés ; config jamais sous `_bmad/`.
+
+**Never:**
+- Aucune requête modèle ; aucune saisie libre d'un nom de modèle ; aucun état hors la table figée.
+- Aucune écriture sous `_bmad/` (donc pas de `config.user.toml` ici) ; pas de runtime async (tokio) dans bmad-ui — thread std + reqwest blocking.
+- SearXNG / Serveurs MCP restent inertes (P5) ; pas de nouvelle fenêtre OS ; face-pop / Sprint / Documents / Sessions intouchés hors dispatch générique.
+
+**Decision:** 2026-12-20 — Gilles tranche les Open Questions : (1.b) le modèle par défaut choisi survit au redémarrage via un champ `modele =` ajouté au fichier config app — extension du format plat de S1 (parser forward-compatible déjà en place), champs et comportements de S1 intacts ; (2.a) les statuts HTTP hors des trois cas nommés (401/403/404/5xx) reçoivent un wording chaud dédié citant le code, toujours dot rouge Injoignable + Réessayer — pas de quatrième état.
+
+**Décision (loopback itération 1) :** 2026-12-21 — Gilles tranche le gap d'intention soulevé par la revue (finding #2) : l'édition de `url`/`cle`/`timeout_s` après un ping réussi invalide le résultat — l'état ping revient à « jamais testé » (dot/wording/latence, tag « ✓ Vérifié par le ping » et liste vérifiée disparaissent ; le défaut persisté réapparaît inerte selon DEFAULT_PERSIST). Le vert ne prouve que la configuration affichée (INV-2 stricte). Pas de quatrième état : réutilisation de `JamaisTeste`.
+
+## I/O & Edge-Case Matrix
+
+| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
+|----|----------|--------------|---------------------------|----------------|
+| E05-REQ-03 | HAPPY_PING | Clic « Tester la connexion », serveur joignable avec modèles chargés | Exactement un `GET {url}/models` part avec timeout_s ; état Connecté + latence | Non attendu |
+| INV-1 | ZERO_MODEL | Même clic, quel que soit le résultat | Aucune requête vers un chemin modèle n'est émise pendant le flux (INV-1) | Non attendu |
+| E05-REQ-04 | TEST_RUNNING | Ping en vol (thread vivant) | « Test en cours… » : dot accent + anneau pulsé, bouton désactivé ; un 2e clic ne relance pas de ping | Non attendu |
+| E05-REQ-04 / INV-2 | SUCCESS | HTTP 200 + ≥1 modèle | Dot vert plein + « Connecté — serveur joignable » + latence du ping en ms ; liste affichée | Non attendu |
+| E05-REQ-04 / INV-2 | DOWN | Connexion refusée (serveur éteint) | Dot rouge + « LM Studio semble éteint — vérifie qu'il tourne, puis Réessayer » ; Réessayer re-ping | Jamais d'impasse |
+| E05-REQ-04 | EMPTY | HTTP 200 + liste vide (modèle non chargé) | Dot rouge + « Le serveur répond mais aucun modèle n'est chargé — ouvre LM Studio et charge Qwen4. » + Réessayer | Jamais d'impasse |
+| E05-REQ-04 | TIMEOUT | Rien ne répond au bout de timeout_s | Dot rouge + « Pas de réponse en {timeout} s — le PC fixe est-il joignable en accès distant ? Réessayer » (à défaut 30 s = wording figé) | Jamais d'impasse |
+| E05-REQ-04 / INV-2 | HTTP_ERROR | Le serveur répond 4xx/5xx (ex. 401 mauvaise clé en accès distant) | Dot rouge + « Le serveur a répondu HTTP {code} — vérifie l'URL et la clé API, puis Réessayer » + Réessayer | Jamais d'impasse |
+| E05-REQ-05 | LIST_DEFAULT | Ping réussi | Liste = ids rendus par le serveur tels quels, ordre rendu ; le défaut se choisit uniquement par clic — champ texte inexistant pour le modèle | Non attendu |
+| E05-REQ-07 | PERSIST_UNCHANGED | Éditer URL/clé/timeout puis relancer | Les trois valeurs reviennent intactes (tests S1 verts) ; aucune écriture `_bmad/` | Repli défauts si fichier absent/corrompu (S1) |
+| E05-REQ-05 | DEFAULT_PERSIST | Choisir un défaut dans la liste vérifiée, relancer l'app | Le défaut enregistré revient affiché tel quel (encore non vérifié avant ping) ; au ping réussi il est pré-sélectionné s'il figure dans la liste | Si le défaut n'est pas dans la liste vérifiée après ping : aucune sélection, jamais d'invalide muet ni de saisie libre |
+| E05-REQ-04 / INV-2 | EDIT_INVALIDATION | Ping réussi (état `Repondu(Ok)`), puis édition de `url`/`cle`/`timeout_s` | L'état ping revient à « jamais testé » : dot/wording/latence, tag « ✓ Vérifié par le ping » et liste vérifiée disparaissent ; le défaut persisté s'affiche inerte (DEFAULT_PERSIST) ; un nouveau ping est requis pour retrouver le vert | Jamais de faux vert ; bouton « Tester la connexion » disponible |
+
+</frozen-after-approval>
+
+## Code Map
+
+- `bmad-ui/Cargo.toml` -- deps actuelles : eframe/egui/bmad-core/bmad-watch/libc/image, PAS de reqwest ni serde_json ; ajouter reqwest (blocking + json) — seul crate réseau du workspace, nommé par le contrat.
+- `bmad-ui/src/ping.rs` (nouveau) -- module pur : `EtatPing` (EnCours / repondu avec résultat typé), classification des échecs (refus connexion → serveur éteint ; timeout → Timeout ; 200+vide → modèle non chargé ; autre statut → Http(code)), parse défensif de `data[].id`, `lancer_ping` = thread std + reqwest::blocking + timeout_s + mpsc + `ctx.request_repaint()`. Tests unitaires de classification/parse SANS réseau.
+- `bmad-ui/src/reglages.rs` -- `peindre_champs_serveur` (~L236) : retirer la note « Le test de connexion… viennent à l'étape suivante » ; ajouter bouton accent « Tester la connexion » (désactivé EnCours), ligne d'état (dot + wording + latence, ou rouge + Réessayer), liste vérifiée cliquable (ScrollArea si longue) + sélection du défaut par clic. Champ `modele` ajouté à `EtatReglages` et au sérialiseur/parser (décision 1.b) : survit au redémarrage. Réutiliser `galley`/tokens `super::*` et l'idiome `peindre_panneau`.
+- `bmad-ui/src/main.rs` -- tokens ~L46-56 (GREEN existe ; ajouter RED = `#E07A7A` DESIGN.md, commenté comme le RISK) ; champs app ~L391-398 (`reglages`, `reglages_ref`) : ajouter récepteur mpsc ping + `EtatPing` ; `update()` ~L447 : pompage du récepteur (idiome `pending_*`), `request_repaint()` chaque frame tant qu'EnCours (pulse) ; passer l'état au dispatch ~L592. **Loopback 1 (EDIT_INVALIDATION) :** snapshot `(url, cle, timeout_s)` pris au lancement de chaque ping ; dans `update()`, si les champs divergent du snapshot et que l'état est `Repondu`, reset à `EtatPing::JamaisTeste`.
+- `bmad-ui/src/rail.rs` -- `dessiner_couches` ~L686 : paramètre `Option<&mut reglages::EtatPing>` transmis à `reglages::peindre_panneau` (branche `Couche::Reglages` ~L775) ; dispatch générique des autres couches inchangé.
+- Continuité : plan de la story 3.1 du même epic (`story-la-fenetre-...-plan.md`, `baseline 4b975f4`) — idiomes persistance par divergence, chemin XDG, carte de couche ; ne pas y toucher.
+
+## Tasks & Acceptance
+
+**Execution:**
+- [x] `bmad-ui/Cargo.toml` -- ajouter reqwest (default-features désactivées, features `blocking` + `json`) -- réseau arbitréd par le contrat ; pas de TLS au premier jet (cibles http LAN, voir Design Notes).
+- [x] `bmad-ui/src/ping.rs` -- module pur sémantique : EtatPing, classification des cas figés, parse `data[].id`, thread + canal -- la sémantique testable hors peinture (idiome reglages/documents_view).
+- [x] `bmad-ui/src/reglages.rs` -- bouton unique, cinq cas au wording figé, liste vérifiée cliquable, défaut par clic ; champ `modele` persisté avec la config ; note S1 « étape suivante » remplacée -- contrat posé dans le panneau.
+- [x] `bmad-ui/src/main.rs` -- token RED, récepteur mpsc pompé dans update(), repaint armé pendant le pulse, état passé au dispatch -- fil thread→UI sans async.
+- [x] `bmad-ui/src/rail.rs` -- propager `Option<&mut EtatPing>` dans le dispatch -- reste générique pour les autres couches.
+- [x] tests unitaires ping (classification des 5 cas : succès / serveur éteint / liste vide / timeout / HTTP autre + parse `data[].id`) et non-régression des 44 tests existants, incluant l'aller-retour du champ `modele`.
+- [x] **Loopback 1** — `bmad-ui/src/main.rs` : EDIT_INVALIDATION — snapshot `(url, cle, timeout_s)` au lancement du ping, reset `EtatPing::JamaisTeste` sur divergence des champs dans `update()` ; test unitaire de la règle (succès → édition d'un champ → état jamais testé).
+- [x] **Loopback 1** — `bmad-ui/src/reglages.rs` : finding revue #6 — dériver les variantes translucides de la boîte d'échec du token `super::RED` (plus de RGB en dur).
+
+**Acceptance Criteria:**
+- E05-REQ-03: WHEN « Tester la connexion » est actionné, THEN exactement un `GET {url}/models` part avec le timeout_s configuré et AUCUNE requête modèle n'est émise par le flux (INV-1).
+- E05-REQ-04: WHEN le ping tourne, THEN « Test en cours… » avec dot accent pulsé + bouton désactivé ; WHEN succès, THEN dot vert + « Connecté — serveur joignable » + latence ; WHEN échec, THEN dot rouge + wording du cas + Réessayer opérationnel (INV-2) ; WHEN édition de `url`/`cle`/`timeout_s` après un ping réussi, THEN l'état ping revient à « jamais testé » — le vert ne prouve que la configuration affichée (EDIT_INVALIDATION, loopback 1).
+- E05-REQ-05: WHEN le ping réussit, THEN la liste = ids rendus par le serveur tels quels et le défaut se choisit uniquement par clic dans la liste — aucune saisie libre possible ; le défaut choisi survit au redémarrage (champ `modele`, décision 1.b).
+- E05-REQ-07: IF redémarrage après édition des champs, THEN url/clé/timeout reviennent intactes et `find` prouve aucune écriture sous `_bmad/` pendant le cycle.
+
+## Implementation Notes
+
+## Plan Change Log
+
+- 2026-12-20 (run build S2) — `serde_json = "1"` ajouté en dépendance directe : le feature `json` de reqwest ne met pas `serde_json::Value` en portée pour le parse défensif `data[].id` ; crate déjà dans l'arbre verrouillé (tiré par serde/toml), promotion sans coût de compilation.
+- 2026-12-20 (run build S2) — layout de la ligne d'action et de la liste d'après les comps de référence `mockups/captures/regl-ok.png` / `regl-err.png` : bouton accent + ligne d'état à droite (dot + label + subline FAINT), échec = boîte rouge translucide avec wording figé + bouton outline « Réessayer » dans la boîte, tag « ✓ Vérifié par le ping » GREEN après succès, note permanente « Liste issue de GET /v1/models — jamais de saisie libre d'un nom de modèle. » ; liste = lignes compactes cliquables (pastille accent = défaut choisi), ScrollArea bornée au reste du corps.
+- 2026-12-20 (run build S2) — phase du pulse échantillonnée sur l'horloge murale std (`SystemTime`) : `InputState::unix_time` n'existe pas en egui 0.31 ; réservation de rangée via `allocate_rect(rect, Sense::empty())` (pas de `Sense::PASSIVE` en 0.31) ; handle `egui::Context` cloné dans le thread spawned (Send + Sync).
+- 2026-12-21 (revue visuelle) — revue visuelle S1→S6 terminée sur build réel (`evidence-e05-req03-04-05-ping-connexion/` + NOTES.md) : un seul `GET /v1/models` par clic et zéro chemin modèle au journal (INV-1) ; cinq états capturés (jamais-testé, connecté + latence + liste + tag GREEN, « Test en cours… » pulsé, timeout, serveur éteint, HTTP 401, modèle non chargé) ; sélection par clic et écart du modèle fantôme vérifiés (1.b). Finding Gilles 2026-12-21 : la forme s'écarte du comp flottante `regfloat.png` (panneau explicatif droit absent, dropdown natif vs liste cliquable, ligne SearXNG en bas, libellés de champs tronqués, sous-ligne/croix d'en-tête absentes) — la plupart héritées de la fenêtre S1 ; le layout 3.2 s'était ancré sur regl-ok/regl-err (page standalone obsolète). Décision Gilles attendue : story de suivi d'alignement vs élargissement du périmètre 3.2.
+- 2026-12-21 (outillage) — l'outil `click` du harnais MCP échoue (« Invalid URL ») dans cette session ; entrées routées par stdio direct vers le serveur `computer-use-linux` ; le portail RemoteDesktop ouvre un dialogue de consentement par lot (pas d'option « toujours autoriser »), approuvés par Gilles le 2026-12-21.
+- 2026-12-21 (loopback itération 1 — intent_gap finding #2) — Revue « quick » exécutée par une session Bionic indépendante (`f44c9e4f`) : 7 constats, 1 medium confirmé (vert « Connecté » périmé après édition des champs — faux-vert INV-2). Gap d'intention tranché par Gilles : **lecture 1 — invalidation à l'édition** (décision + rangée EDIT_INVALIDATION insérées dans le bloc figé). **KEEP (re-dérivation) :** l'implémentation revue du 2026-12-20 reste valide — re-dérivation par réapplication du diff revu (`/tmp/bmad-32-review-change.diff`, snapshot du code reverté) + delta EDIT_INVALIDATION + finding #6 (token `RED`) ; ne pas réécrire ce qui a passé la revue visuelle S1→S6. **Regfloat :** alignement sur `regfloat.png` tranché par Gilles — story indépendante confiée à Sofia après clôture/commit de 3.2 (hors périmètre 3.2).
+- 2026-12-21 (loopback itération 1 — ré-implémentation) — Re-dérivation effectuée : diff revu réappliqué aux 6 chemins de code (Cargo.lock, bmad-ui/Cargo.toml, main.rs, rail.rs, reglages.rs, ping.rs) puis delta EDIT_INVALIDATION (champ `ping_snapshot` au lancement, règle pure `ping_a_invalider`, reset `JamaisTeste` dans `update()`, 2 tests unitaires `tests_ping_invalidation`) + finding #6 (variantes translucides dérivées du token `RED` via `to_srgba_unmultiplied`, plus de RGB en dur). Fidélité vérifiée byte à byte contre un worktree temporaire reconstruit à la baseline `5fab0f6` + diff revu : seuls les deux deltas divergent. Diff stage : `/tmp/bmad-32-rederive-change.diff` (baseline `5fab0f6`, PNG binaires exclus). `cargo build --workspace` propre ; `cargo test -p bmad-ui` 53 verts (44 S1/E04 + 7 ping + 2 invalidation), 0 warning. Note : l'invalidation couvre `Repondu(_)` succès ET échec (Design Notes « état Repondu ») — pas seulement le cas Ok de la rangée gelée ; même principe d'honnêteté (wording périmé après édition), zéro quatrième état.
+- 2026-12-21 (loopback itération 1 — revue visuelle) — EDIT_INVALIDATION prouvé sur build réel : ping stub → « Connecté » + liste vérifiée ; édition de l'URL → retour « jamais testé » (rangée gelée conforme) ; port mort → « Injoignable » + boîte rouge RED-dérivée identique au rendu précédent (finding #6 clos visuellement). Captures `loop1-01/02/03` + journal INV-1 dans `evidence-e05-req03-04-05-ping-connexion/` ; détail dans ## Verification.
+
+## Review Triage Log
+
+Revue step-04 — 2026-12-21 : lens « quick » exécuté par une session Bionic indépendante (`f44c9e4f`, modèle par défaut de l'appareil = même capacité que la session de build), prompt autonome inliné (`story-un-test-de-connexion-honnete-en-un-clic-plan-lens-quick.md`), diff `/tmp/bmad-32-review-change.diff` (baseline `5fab0f6`, untracked texte inclus, PNG binaires exclus). Sept constats rendus ; chacun vérifié contre le code avant verdict.
+
+| # | Constat (lens quick) | Verdict | Preuve / déproof | Route |
+|---|----------------------|---------|------------------|-------|
+| 1 | `ping.rs` `ping_blocking` : erreur de lecture du corps (`text()` Err) classée `ServeurEteint` | low | Réel : coupure de connexion après en-têtes 200 → « LM Studio semble éteint » (`classer_err`, doc « pas de cas intermédiaire »). Aucun cas de la matrice gelée ne couvre ce scénario ; aucune correction directe juste n'existe (`ServeurEteint` et `ModeleNonCharge` sont tous deux faux là). | rejeté (low + rare en usage courant + correctif > correction directe) |
+| 2 | `reglages.rs`/`main.rs` : état « Connecté » périmé après édition des champs (risque faux-vert INV-2) | medium | Confirmé : aucun reset d'`EtatPing` sur édition `url`/`cle`/`timeout_s` (`JamaisTeste` seulement dans l'enum et le match de peinture ; pompage `main.rs` L525 déclenché uniquement par résultat). Dot vert + « Connecté — serveur joignable » + tag « ✓ Vérifié par le ping » + liste vérifiée peints contre la config éditée → assurance de vérification fausse pour la config affichée. Racine dans le bloc figé : aucune rangée de matrice pour « édition des champs après succès », et lectures multiples possibles → intention à compléter par Gilles (voir loopback 2026-12-21). | **intent_gap** → loopback (itération 1) |
+| 3 | test `lancer_pose_etat_en_cours` : I/O réseau réelle malgré « SANS réseau » | false | Déprouvé : le test assert `EnCours` de façon synchrone juste après `lancer_ping`, ne joint ni n'attend jamais le thread spawné → aucun hang/flake même si le port 1 était filtré au lieu d'être refusé ; la propriété « SANS réseau » du plan porte sur les tests de classification/parse (purs). Le mauvais résultat décrit (test qui traîne jusqu'au timeout) n'arrive pas. | rejeté (faux) |
+| 4 | latence mesurée avant la lecture du corps (`debut.elapsed()` avant `text()`) | false | La table figée définit seulement « latence du ping en ms », sans point de mesure ; le temps jusqu'à la réponse serveur est la latence de ping conventionnelle ; écart infra-milliseconde sur les cibles du contrat (http LAN) ; aucun dommage nommé. | rejeté (faux) |
+| 5 | wording timeout recalculé avec le champ courant (`reglages.rs` L288 `etat.timeout_s` relu à la peinture) | false | Mécanisme réel (`CasEchec::Timeout` est un variant unitaire ; champ relu à la peinture) mais aucune exigence de snapshot dans la table figée ; Design Notes documentent « cite le champ configuré » ; la valeur citée est toujours la config vivante → aucun tort utilisateur. | rejeté (faux) |
+| 6 | rouge `0xe0,0x7a,0x7a` en dur (`reglages.rs` L406/L410) au lieu du token `super::RED` | low | Réel : les tokens `super::*` (MUTED/LINE/TEXT) sont déjà utilisés dans le fichier ; `RED` existe (`main.rs` L61) ; le RGB du token est re-encodé pour les variantes translucides (alpha 26/110). Dommage nommé : un retint DESIGN.md ferait dériver la boîte d'échec du dot. Correctif direct (dériver de `RED`). | patch — moot : loopback intent_gap (code re-dérivé) |
+| 7 | `url_ping("")` → « LM Studio semble éteint » trompeur pour un champ URL vide | low | Réel et documenté (test `url_ping_colle_models` + doc `classer_err`) ; rare (il faut vider tout le champ URL) ; aucune correction possible dans la table figée (wording dédié = quatrième cas interdit) → correctif > direct. | rejeté (low + rare en usage courant + correctif > correction directe) |
+
+Groupe survivant : #2 seul (medium, intention figée incomplète) → loopback **intent_gap** ; #6 consigné pour la re-dérivation. `review_loop_iteration` portée à 1. Revert des changements de code prescrit par le loopback : effectué le 2026-12-21 avec accord de Gilles (chemins de code ramenés à la baseline `5fab0f6`) ; snapshot du code d'origine conservé dans `/tmp/bmad-32-review-change.diff`. Gap intent résolu par Gilles (lecture 1, invalidation à l'édition) — steps 2–4 rejoués.
+
+## Design Notes
+
+- **Thread + mpsc, pas d'async :** reqwest::blocking vit dans un thread std par clic ; résultat envoyé par mpsc et pompé dans `update()` comme les files `pending_*` (idiome bmad-watch / solution design « canaux mpsc typés dans le process »). Le pulse « Test en cours » armé par `request_repaint()` chaque frame pendant EnCours ; un résultat qui tombe fenêtre fermée met à jour l'état silencieusement (affiché à la réouverture).
+- **Wording timeout paramétré :** « Pas de réponse en {timeout} s » cite le champ configuré — à 30 s (défaut) la chaîne est exactement celle de la table figée.
+- **Token rouge :** DESIGN.md réserve `#E07A7A` au destructif, mais la microcopy FIGÉE exige un dot rouge Injoignable — le contrat gagne ; commentaire de token comme pour RISK (composition documentée).
+- **Pas de TLS au premier jet :** cibles du contrat sont http sur le LAN (LM Studio local / LM Link) ; reqwest sans default-tls garde l'arbre léger. Si un jour l'URL est https : réactiver une feature TLS (note de ticket pour mémoire).
+- **Liste :** ids bruts dans l'ordre rendu par le serveur, lignes compactes cliquables (pastille accent = défaut choisi) ; ScrollArea-bornée au corps du panneau si la liste dépasse — jamais de champ texte pour le modèle.
+- **Défaut persisté (1.b) :** `modele =` dans le fichier plat ; au boot il s'affiche comme dernier défaut enregistré, vérifié au prochain ping — pré-sélectionné s'il figure dans la liste vérifiée, sinon repli sans sélection (jamais d'invalide muet).
+- **Wording HTTP autre (2.a) :** « Le serveur a répondu HTTP {code} — vérifie l'URL et la clé API, puis Réessayer » — même dot rouge Injoignable, pas de quatrième état.
+- **Invalidation à l'édition (loopback 1, EDIT_INVALIDATION) :** snapshot `(url, cle, timeout_s)` pris au lancement de chaque ping (champ de snapshot côté `main.rs`) ; dans `update()`, divergence champ↔snapshot avec état `Repondu` → reset `JamaisTeste` (dot/wording/tag/liste disparaissent, défaut persisté inerte). Zéro quatrième état ni wording nouveau : réutilisation de l'état initial ; le vert ne signale plus qu'une configuration jamais testée.
+
+## Verification
+
+**Commands:**
+- `cargo build --workspace` -- expected: compile propre, 0 warning nouveau bloquant.
+- `cargo test -p bmad-ui` -- expected: 44 tests S1/E04 verts + nouveaux tests ping (classification serveur éteint / timeout / liste vide / HTTP autre ; parse data[].id).
+
+**Manual checks (if no CLI):**
+- Revue visuelle obligatoire (AGENTS.md 2026-12-17), trois scénarios sur build réel avec fenêtre gardée ouverte : LM Studio lancé → « Connecté » vert + latence + liste ; LM Studio arrêté → « Injoignable » rouge wording serveur éteint + Réessayer ; URL muette (serveur stub qui ne répond pas) → timeout au bout de timeout_s. Captures dans un dossier `evidence-e05-req0X-*` référencé ici.
+- E05-REQ-03 « exactement une requête » : stub HTTP local (python) qui journalise méthodes/chemins, pointé par le champ URL → preuve au journal qu'un seul `GET /models` part et zéro chemin modèle.
+
+**Revue visuelle 2026-12-21 — build réel, fenêtre gardée ouverte (AGENTS.md 2026-12-17) :**
+- Dossier `_bmad-output/program-bmastudio-cockpit/evidence-e05-req03-04-05-ping-connexion/` (inventaire + provenance dans NOTES.md).
+- S1 succès : `02` jamais-testé → `03` connecté (dot vert, « Connecté — serveur joignable », subline ping + latence + compte, tag GREEN « ✓ Vérifié par le ping », liste vérifiée) → `04` clic ligne = pastille accent → `05` Esc + réouverture : sélection conservée ; `modele =` écrit dans la config plate (1.b).
+- S2 serveur éteint : `06b` (clic manuel de Gilles, 2026-12-21) dot rouge + « Injoignable » + boîte rouge wording figé + « Réessayer ». (`06` non valide : clics refusés par le portail, conservée comme trace du blocage.)
+- S3 timeout : `07a` « Test en cours… » dot pulsé + bouton désactivé → `07c` « Pas de réponse en 5 s — le PC fixe est-il joignable en accès distant ? Réessayer ».
+- S4 HTTP 401 : `08` « Le serveur a répondu HTTP 401 — vérifie l'URL et la clé API, puis Réessayer » (2.a, pas de quatrième état).
+- S5 modèle non chargé : `09` « Le serveur répond mais aucun modèle n'est chargé — ouvre LM Studio et charge Qwen4. ».
+- S6 fantôme : `10` liste sans sélection du modèle fantôme ; config réécrite `modele =` vide.
+- INV-1 : journaux `journal-s1/s3/s4/s5/s6.log` = exactement un `GET /v1/models` par test, zéro chemin modèle.
+- Commandes revalidées en fin de revue : `cargo build --workspace` propre ; `cargo test -p bmad-ui` 51 verts (44 + 7 ping).
+- Finding clos : écart visuel vs comp `regfloat.png` — voir Plan Change Log 2026-12-21 ; tranché par Gilles le 2026-12-21 : story indépendante confiée à Sofia après clôture/commit de 3.2 (hors périmètre 3.2).
+
+**Revue visuelle loopback 1 (EDIT_INVALIDATION) — 2026-12-21, build réel, fenêtre gardée ouverte (AGENTS.md 2026-12-17) :**
+- Stub HTTP local (`/v1/models` → 2 modèles, journal de chaque requête) pointé par le champ URL ; captures dans `evidence-e05-req03-04-05-ping-connexion/` : `loop1-01-connecte-stub.png` (dot vert + « Connecté — serveur joignable » + latence + liste vérifiée + tag GREEN), `loop1-02-invalide-apres-edition-url.png` (édition de l'URL après succès → retour « jamais testé » : dot/wording/latence, tag et liste disparus, bouton disponible — rangée EDIT_INVALIDATION), `loop1-03-injoignable-boite-rouge.png` (port mort → dot rouge + « Injoignable » + boîte rouge wording figé + Réessayer — boîte dérivée du token RED, finding #6).
+- INV-1 : `loop1-journal-stub.log` = exactement un `GET /v1/models` par clic (probe curl + ping app), zéro chemin modèle, aucune requête à l'édition des champs (invalidation purement locale).
+- Outillage : l'outil `click` du harnais MCP échoue « Invalid URL » (même blocage que la revue S1→S6) ; entrées routées par stdio direct vers le serveur `computer-use-linux` (client scratchpad), coordonnées écran = origine fenêtre + pixels de capture ; portail RemoteDesktop déjà consenti (PERSIST=1). Config app restaurée à son état pré-test après la vérif.
+
diff --git a/bmad-ui/Cargo.toml b/bmad-ui/Cargo.toml
index a3f33ff..197293a 100644
--- a/bmad-ui/Cargo.toml
+++ b/bmad-ui/Cargo.toml
@@ -30,4 +30,13 @@ libc = "0.2"
 # default-features désactivées : ni rayon, ni pile default-formats complète — png + jpeg seulement.
 image = { version = "0.25", default-features = false, features = ["png", "jpeg"] }
 
+# Slice S2 (E05-REQ-03/04/05) — le SEUL appel réseau du P2 : ping GET /v1/models côté Rust.
+# reqwest nommé par le contrat figé ; features blocking + json seulement — pas de TLS au premier
+# jet (cibles http LAN : LM Studio local / LM Link, Design Notes du plan) ; pas d'async dans
+# bmad-ui : reqwest::blocking vit dans un thread std par clic (décision solution design).
+reqwest = { version = "0.12", default-features = false, features = ["blocking", "json"] }
+# Décodage défensif du corps de réponse `data[].id` (E05-REQ-05) — crate déjà dans l'arbre
+# verrouillé (tiré par serde/toml) ; on ne fait que le promouvoir en dépendance directe.
+serde_json = "1"
+
 # Le profil release du workspace vit dans le Cargo.toml racine.
diff --git a/bmad-ui/src/main.rs b/bmad-ui/src/main.rs
index b2281b0..7e0d8ac 100644
--- a/bmad-ui/src/main.rs
+++ b/bmad-ui/src/main.rs
@@ -32,6 +32,11 @@ mod documents_view;
 // documentée hors `_bmad/` — décision Gilles 2026-12-20). La sémantique testable vit dans le module.
 mod reglages;
 
+// Slice S2 (E05-REQ-03/04/05) : ping `GET /v1/models` — SEUL appel réseau du P2 (INV-1 zéro
+// token). Le module porte la sémantique testable (classification des cas figés, parse défensif
+// `data[].id`, thread std + canal mpsc typé) ; le shell ne fait que câbler clic → ping → pompage.
+mod ping;
+
 // Tokens transplantés tels quels depuis `_bmad-output/prototypes/bmad-studio/DESIGN.md`
 // (valeurs confirmées par le comp v2 `dashboard-native.html`).
 const BG_DARK: Color32 = Color32::from_rgb(0x0f, 0x11, 0x15); // --bg
@@ -50,6 +55,10 @@ const MUTED: Color32 = Color32::from_rgb(0x9a, 0xa3, 0xb2); // --muted (texte st
 // « à risque » (data display) porte le signal ; la convention DESIGN.md garde le rouge au
 // destructif et les statuts aux données.
 const RISK: Color32 = Color32::from_rgb(0xe5, 0xc0, 0x7b); // --yellow-risk
+// Slice S2 (E05-REQ-04) — dot rouge « Injoignable » : DESIGN.md réserve le rouge au destructif,
+// mais la microcopy FIGÉE de la table « States and microcopy » l'exige pour l'état échec — le
+// contrat gagne ; même commentaire de composition documentée que RISK (décision du plan).
+const RED: Color32 = Color32::from_rgb(0xe0, 0x7a, 0x7a); // red (DESIGN.md)
 
 // Hover du bouton close : `.wbtn.close:hover` du comp.
 const CLOSE_HOVER_BG: Color32 = Color32::from_rgb(0x5a, 0x2b, 0x2b);
@@ -236,6 +245,11 @@ fn main() -> eframe::Result {
     let pending_docs: std::sync::Arc<std::sync::Mutex<Vec<bmad_watch::Snapshot<documents_view::DocsDisque>>>> =
         std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
 
+    // Slice S2 (E05-REQ-03/04) — canal mpsc typé du ping : thread std → UI, un résultat par clic.
+    // Créé ici dans `main()` ; l'app tient les deux extrémités (Sender pour lancer, Receiver pour
+    // pomper dans update()). Jamais d'async : reqwest::blocking vit dans le thread spawned par clic.
+    let (ping_tx, ping_rx) = std::sync::mpsc::channel();
+
     let viewport = egui::ViewportBuilder::default()
         .with_decorations(false) // frameless : aucun chrome OS visible
         .with_title("BMAStudio")
@@ -316,6 +330,8 @@ fn main() -> eframe::Result {
             root.clone(),
             docs_boot,
             pending_docs,
+            ping_tx,
+            ping_rx,
         )))
     }))
 }
@@ -396,6 +412,20 @@ struct BmaStudioApp {
     /// E05-REQ-07 — l'écriture disque a déjà échoué une fois (log une seule fois, pas de spam
     /// par frame ; l'app continue avec les valeurs en mémoire).
     reglages_ecriture_bloquee: bool,
+    /// Slice S2 (E05-REQ-03/04) — état du ping « Tester la connexion » (trois états figés) ;
+    /// la sémantique vit dans `ping`, le shell ne fait que pomper et peindre.
+    ping: ping::EtatPing,
+    /// Slice S2 — extrémité émettrice du canal mpsc typé thread ping → UI (un Sender par clic,
+    /// cloné dans `ping::lancer_ping`) ; l'autre extrémité est pompée dans `update()`.
+    ping_tx: std::sync::mpsc::Sender<ping::ResultatPing>,
+    /// Slice S2 — extrémité réceptrice : le résultat du ping en vol y attend d'être pompé
+    /// (idiome `pending_*` — sans pompage aucune frame ne suivrait la réponse en veille).
+    ping_rx: std::sync::mpsc::Receiver<ping::ResultatPing>,
+    /// Loopback 1 (EDIT_INVALIDATION) — snapshot `(url, cle, timeout_s)` pris au lancement du
+    /// ping : un résultat ne prouve que la configuration d'au moment du clic. Divergence
+    /// champs↔snapshot avec état `Repondu` → retour « jamais testé » (INV-2 stricte : pas de
+    /// faux vert périmé ; réutilisation de `JamaisTeste`, pas de quatrième état).
+    ping_snapshot: Option<(String, String, u64)>,
 }
 
 impl BmaStudioApp {
@@ -410,15 +440,35 @@ impl BmaStudioApp {
         racine_projet: std::path::PathBuf,
         docs: documents_view::DocsDisque,
         pending_docs: std::sync::Arc<std::sync::Mutex<Vec<bmad_watch::Snapshot<documents_view::DocsDisque>>>>,
+        ping_tx: std::sync::mpsc::Sender<ping::ResultatPing>,
+        ping_rx: std::sync::mpsc::Receiver<ping::ResultatPing>,
     ) -> Self {
         // E05-REQ-07 — config chargée au boot (fichier absent/corrompu → défauts figés du contrat) ;
         // la référence « dernier écrit » est la sérialisation de CET état.
         let reglages = reglages::charger();
         let reglages_ref = reglages::serialiser(&reglages);
-        Self { scroll_offset: 0.0, tip: TipState::default(), facepop: FacePopState::default(), catalog, pending_snapshots, catalog_version: 0, watcher_armed, data_taken_at: boot_taken_at, nav: rail::NavState::default(), arbres, pending_arbres, arbres_version: 0, sprint: tickets_view::EtatSprint::default(), racine_projet, docs, pending_docs, docs_version: 0, etat_docs: documents_view::EtatDocs::default(), reglages, reglages_ref, reglages_ecriture_bloquee: false }
+        Self { scroll_offset: 0.0, tip: TipState::default(), facepop: FacePopState::default(), catalog, pending_snapshots, catalog_version: 0, watcher_armed, data_taken_at: boot_taken_at, nav: rail::NavState::default(), arbres, pending_arbres, arbres_version: 0, sprint: tickets_view::EtatSprint::default(), racine_projet, docs, pending_docs, docs_version: 0, etat_docs: documents_view::EtatDocs::default(), reglages, reglages_ref, reglages_ecriture_bloquee: false, ping: ping::EtatPing::default(), ping_tx, ping_rx, ping_snapshot: None }
     }
 }
 
+/// Loopback 1 (EDIT_INVALIDATION) — cœur pur de la règle : un résultat de ping affiché ne prouve
+/// que la configuration vécue au lancement (INV-2 stricte). Divergence champs↔snapshot avec état
+/// `Repondu` (succès OU échec — même principe d'honnêteté) → « jamais testé » : le vert ne signale
+/// plus qu'une configuration jamais testée ; pas de quatrième état, `JamaisTeste` est réutilisé.
+fn ping_a_invalider(
+    snapshot: Option<&(String, String, u64)>,
+    etat: &ping::EtatPing,
+    url: &str,
+    cle: &str,
+    timeout_s: u64,
+) -> bool {
+    let Some((s_url, s_cle, s_timeout)) = snapshot else {
+        return false; // jamais de ping lancé : rien à invalider.
+    };
+    matches!(etat, ping::EtatPing::Repondu(_))
+        && (url != s_url.as_str() || cle != s_cle.as_str() || timeout_s != *s_timeout)
+}
+
 /// État du panneau face-pop (E01-REQ-06) : None = retiré de l'écran ; sinon horodatage
 /// d'ouverture, et éventuellement début de fermeture + pose instantanée au déclenchement
 /// (continuité même si Échap arrive en pleine ouverture).
@@ -491,6 +541,40 @@ impl eframe::App for BmaStudioApp {
             }
         }
 
+        // Slice S2 (E05-REQ-03/04) — pompage du canal ping : le résultat du ping en vol remplace
+        // l'état (un 2e clic ne relance jamais de ping — garde EnCours dans `ping::lancer_ping`).
+        // Au succès, si le défaut persisté ne figure pas dans la liste vérifiée la sélection est
+        // vidée ici (matrice gelée DEFAULT_PERSIST : jamais d'invalide muet ni de saisie libre).
+        while let Ok(resultat) = self.ping_rx.try_recv() {
+            if let Ok(rep) = &resultat {
+                if !self.reglages.modele.is_empty()
+                    && !rep.modeles.iter().any(|m| m == &self.reglages.modele)
+                {
+                    self.reglages.modele.clear();
+                }
+            }
+            self.ping = ping::EtatPing::Repondu(resultat);
+        }
+        // Loopback 1 (EDIT_INVALIDATION) — édition de url/clé/timeout_s après une réponse (succès
+        // ou échec) : l'état ping revient à « jamais testé » (dot/wording/latence, tag « ✓ Vérifié
+        // par le ping » et liste vérifiée disparaissent ; le défaut persisté réapparaît inerte).
+        // Jamais de faux vert : le vert ne prouve que la configuration affichée (INV-2 stricte).
+        if ping_a_invalider(
+            self.ping_snapshot.as_ref(),
+            &self.ping,
+            &self.reglages.url,
+            &self.reglages.cle,
+            self.reglages.timeout_s,
+        ) {
+            self.ping = ping::EtatPing::JamaisTeste;
+            self.ping_snapshot = None;
+        }
+        // Pulse « Test en cours… » : redessiner chaque frame tant que le ping est en vol
+        // (l'anneau pulsé est échantillonné au mur côté peinture).
+        if matches!(self.ping, ping::EtatPing::EnCours) {
+            ctx.request_repaint();
+        }
+
         // E05-REQ-07 — persistance de la config (premier writer runtime du cockpit) : l'état
         // Réglages est sérialisé chaque frame ; écriture disque UNIQUEMENT quand il diverge de
         // la référence chargée — aucune écrasature avant une édition explicite, et jamais sous
@@ -570,7 +654,7 @@ impl eframe::App for BmaStudioApp {
             .frame(egui::Frame::new().fill(BG_DARK))
             .show(ctx, |ui| {
                 let rect = ui.available_rect_before_wrap();
-                let Self { scroll_offset, tip, facepop, catalog, nav, arbres, sprint, docs, etat_docs, racine_projet, reglages, .. } = self;
+                let Self { scroll_offset, tip, facepop, catalog, nav, arbres, sprint, docs, etat_docs, racine_projet, reglages, ping, ping_tx, ping_snapshot, .. } = self;
                 // Contractuel : toute couche ouverte neutralise le drag du thumb dessous — un
                 // geste derrière le voile modifierait la liste hors champ de vision (même raison
                 // que le blocage face-pop E01, finding F3 slice REQ-06).
@@ -587,7 +671,27 @@ impl eframe::App for BmaStudioApp {
                 // propagée au panneau Documents pour la relecture honnête de l'aperçu en place.
                 // Slice S1 (E05-REQ-01) : la couche Réglages peinte par le même dispatch — l'état
                 // vit dans l'app (persistance), le panneau ne fait que le peindre + porter les gestes.
-                rail::dessiner_couches(ui, ctx.screen_rect(), nav, Some(&mut vue_sprint), Some(etat_docs), docs, self.docs_version, racine_projet, Some(reglages));
+                // Slice S2 (E05-REQ-03) : le dispatch remonte le clic sur « Tester la connexion » /
+                // « Réessayer » — exactement UN GET {url}/models part alors, timeout du champ
+                // `timeout_s` (INV-1 : aucun autre chemin n'est jamais ouvert par le flux).
+                let clic_test = rail::dessiner_couches(
+                    ui,
+                    ctx.screen_rect(),
+                    nav,
+                    Some(&mut vue_sprint),
+                    Some(etat_docs),
+                    docs,
+                    self.docs_version,
+                    racine_projet,
+                    Some(reglages),
+                    Some(ping),
+                );
+                if clic_test {
+                    // Loopback 1 (EDIT_INVALIDATION) — snapshot de la configuration au lancement :
+                    // toute édition ultérieure de url/clé/timeout_s invalide le résultat affiché.
+                    *ping_snapshot = Some((reglages.url.clone(), reglages.cle.clone(), reglages.timeout_s));
+                    ping::lancer_ping(ctx, ping_tx, ping, &reglages.url, &reglages.cle, reglages.timeout_s);
+                }
                 // Le panneau face-pop couvre TOUT le viewport (backdrop rgba .55 par-dessus
                 // la zone titlebar comme dans le comp `.ovl{inset:0}`) : peint en dernier,
                 // painter rogné au screen_rect. L'overlay est alloué après toute l'UI, il
@@ -1766,3 +1870,42 @@ mod tests_statut_barre {
         }
     }
 }
+
+#[cfg(test)]
+mod tests_ping_invalidation {
+    use super::*;
+
+    fn snapshot(url: &str, cle: &str, timeout_s: u64) -> (String, String, u64) {
+        (url.to_owned(), cle.to_owned(), timeout_s)
+    }
+
+    fn ping_ok() -> ping::EtatPing {
+        ping::EtatPing::Repondu(Ok(ping::ReponsePing {
+            modeles: vec!["qwen4".to_owned()],
+            latence: std::time::Duration::from_millis(42),
+        }))
+    }
+
+    /// Loopback 1 (EDIT_INVALIDATION, matrice gelée) — succès puis édition d'un champ → l'état
+    /// revient « jamais testé » : le vert ne prouvait que la configuration au lancement (INV-2
+    /// stricte). Sans édition, le résultat reste valable.
+    #[test]
+    fn reponse_puis_edition_invalide() {
+        let etat = ping_ok();
+        assert!(!ping_a_invalider(Some(&snapshot("http://localhost:1234/v1", "", 30)), &etat, "http://localhost:1234/v1", "", 30), "aucune édition : pas d'invalidation");
+        assert!(ping_a_invalider(Some(&snapshot("http://localhost:1234/v1", "", 30)), &etat, "http://pc-fixe.local:1234/v1", "", 30), "édition de l'url");
+        assert!(ping_a_invalider(Some(&snapshot("http://localhost:1234/v1", "", 30)), &etat, "http://localhost:1234/v1", "sk-x", 30), "édition de la clé");
+        assert!(ping_a_invalider(Some(&snapshot("http://localhost:1234/v1", "", 30)), &etat, "http://localhost:1234/v1", "", 45), "édition du timeout");
+    }
+
+    /// L'échec est invalidé de la même façon (même principe d'honnêteté : wording périmé après
+    /// édition) ; « jamais testé » / ping en vol et snapshot absent ne s'invalident JAMAIS.
+    #[test]
+    fn bornes_de_la_regle() {
+        let echec = ping::EtatPing::Repondu(Err(ping::CasEchec::ServeurEteint));
+        assert!(ping_a_invalider(Some(&snapshot("http://localhost:1234/v1", "", 30)), &echec, "http://autre.local:1234/v1", "", 30), "échec aussi invalidé");
+        assert!(!ping_a_invalider(Some(&snapshot("http://localhost:1234/v1", "", 30)), &ping::EtatPing::JamaisTeste, "x", "", 30));
+        assert!(!ping_a_invalider(Some(&snapshot("http://localhost:1234/v1", "", 30)), &ping::EtatPing::EnCours, "x", "", 30));
+        assert!(!ping_a_invalider(None, &ping_ok(), "x", "", 30), "pas de snapshot : rien à invalider");
+    }
+}
diff --git a/bmad-ui/src/ping.rs b/bmad-ui/src/ping.rs
new file mode 100644
index 0000000..8be7e9e
--- /dev/null
+++ b/bmad-ui/src/ping.rs
@@ -0,0 +1,263 @@
+//! E05-REQ-03/04/05 (slice S2) — le SEUL appel réseau du P2 : ping `GET {url}/models` côté Rust.
+//! Module pur de sémantique (idiome `reglages` / `documents_view`) : classification des cas figés,
+//! parse défensif de `data[].id`, thread std + reqwest blocking + canal mpsc typé dans le process
+//! (décision solution design « canaux mpsc typés » — jamais d'async/tokio dans bmad-ui).
+//!
+//! Contrat FIGÉ (`sally-brief-connexion-inference.md` + table « States and microcopy ») :
+//! exactement UN `GET /models` par clic avec le timeout du champ `timeout_s`, zéro requête modèle
+//! (INV-1) ; trois états uniques réutilisant les dots (INV-2) — pulsé accent EnCours, vert +
+//! latence au succès, rouge + wording chaud par cas + Réessayer à l'échec. Les wordings sont des
+//! constantes de test : la table figée gagne sur tout détail de formulation.
+
+use std::sync::mpsc;
+use std::time::{Duration, Instant};
+
+/// Cas d'échec nommés de la matrice gelée — pas de quatrième état (décision 2.a : tout statut
+/// hors des trois cas nommés tombe ici avec son code citable).
+#[derive(Debug, Clone, PartialEq, Eq)]
+pub enum CasEchec {
+    /// Connexion refusée / URL invalide / erreur non-timeout : le serveur ne répond pas.
+    ServeurEteint,
+    /// Rien ne répond au bout de `timeout_s`.
+    Timeout,
+    /// HTTP 200 mais liste `data[]` vide ou illisible : modèle non chargé côté serveur.
+    ModeleNonCharge,
+    /// Réponse HTTP hors 200 (401/403/404/5xx…) — wording dédié citant le code.
+    Http(u16),
+}
+
+/// Réponse de ping réussie : ids rendus par le serveur TELS QUELS, ordre rendu (E05-REQ-05),
+/// plus la latence du ping affichée à l'écran (INV-2 « Connecté » = preuve + latence).
+#[derive(Debug, Clone, PartialEq)]
+pub struct ReponsePing {
+    pub modeles: Vec<String>,
+    pub latence: Duration,
+}
+
+/// Les trois états uniques de la fenêtre (INV-2) : jamais testé → en vol → répondu.
+/// `EnCours` est l'état pulsé du bouton désactivé (E05-REQ-04 TEST_RUNNING).
+#[derive(Debug, Clone, PartialEq, Default)]
+pub enum EtatPing {
+    #[default]
+    JamaisTeste,
+    EnCours,
+    Repondu(Result<ReponsePing, CasEchec>),
+}
+
+/// Résultat transporté par le canal mpsc thread ping → UI (typé : jamais de `serde` dans le flux).
+pub type ResultatPing = Result<ReponsePing, CasEchec>;
+
+/// Cible du ping : `{url}/models` — l'URL de base est bornée par `/v1` au contrat ; les slashes
+/// de trop en queue sont rognés pour ne jamais produit `//models`. URL vide → `/models` (invalide :
+/// reqwest renverra une erreur non-timeout classée ServeurEteint, jamais un panic).
+pub fn url_ping(url_base: &str) -> String {
+    format!("{}/models", url_base.trim_end_matches('/'))
+}
+
+/// Classification d'une erreur reqwest : timeout → Timeout ; tout le reste (refus connexion,
+/// URL invalide, coupure corps) → ServeurEteint (décision du plan : pas de cas intermédiaire).
+pub fn classer_err(e: &reqwest::Error) -> CasEchec {
+    classer_booleens(e.is_timeout())
+}
+
+/// Cœur pur de la classification — testable SANS réseau (un `reqwest::Error` n'est pas
+/// constructible hors requête réelle).
+fn classer_booleens(timeout: bool) -> CasEchec {
+    if timeout {
+        CasEchec::Timeout
+    } else {
+        CasEchec::ServeurEteint
+    }
+}
+
+/// Parse défensif du corps `data[].id` (E05-REQ-05) : JSON invalide, `data` absent ou non-tableau,
+/// entrées sans `id` ou à `id` non-textuel → ligne écartée, jamais de panique (esprit EDGE_CORRUPT).
+pub fn parser_modeles(brut: &str) -> Vec<String> {
+    serde_json::from_str::<serde_json::Value>(brut)
+        .ok()
+        .and_then(|v| v.get("data").cloned())
+        .and_then(|d| d.as_array().cloned())
+        .map(|tableau| {
+            tableau
+                .iter()
+                .filter_map(|entree| entree.get("id").and_then(|id| id.as_str()).map(str::to_owned))
+                .collect()
+        })
+        .unwrap_or_default()
+}
+
+/// Statut + corps → résultat typé : 200 + ≥1 modèle = succès ; 200 + liste vide/illisible =
+/// ModeleNonCharge ; tout autre statut = Http(code) (décision 2.a : wording citant le code).
+pub fn reponse_depuis_status(code: u16, brut: &str, latence: Duration) -> Result<ReponsePing, CasEchec> {
+    if code != 200 {
+        return Err(CasEchec::Http(code));
+    }
+    let modeles = parser_modeles(brut);
+    if modeles.is_empty() {
+        return Err(CasEchec::ModeleNonCharge);
+    }
+    Ok(ReponsePing { modeles, latence })
+}
+
+/// Wordings FIGÉS de la table « States and microcopy » — tels quels, contrat gagné.
+/// Le timeout cite le champ configuré : à 30 s (défaut) la chaîne est exactement celle de la table.
+pub fn wording(cas: &CasEchec, timeout_s: u64) -> String {
+    match cas {
+        CasEchec::ServeurEteint => "LM Studio semble éteint — vérifie qu'il tourne, puis Réessayer".to_owned(),
+        CasEchec::ModeleNonCharge => {
+            "Le serveur répond mais aucun modèle n'est chargé — ouvre LM Studio et charge Qwen4.".to_owned()
+        }
+        CasEchec::Timeout => format!("Pas de réponse en {timeout_s} s — le PC fixe est-il joignable en accès distant ? Réessayer"),
+        CasEchec::Http(code) => format!("Le serveur a répondu HTTP {code} — vérifie l'URL et la clé API, puis Réessayer"),
+    }
+}
+
+/// Déclenche le ping au clic (E05-REQ-03) : garde EnCours (un 2e clic ne relance JAMAIS de ping,
+/// E05-REQ-04 TEST_RUNNING), pose l'état pulsé immédiatement, puis thread std + reqwest blocking ;
+/// le résultat remonte par le canal et `request_repaint()` réveille l'UI (pompé dans `update()`).
+pub fn lancer_ping(ctx: &egui::Context, tx: &mpsc::Sender<ResultatPing>, etat: &mut EtatPing, url: &str, cle: &str, timeout_s: u64) {
+    if matches!(etat, EtatPing::EnCours) {
+        return; // bouton désactivé + garde structurelle : pas de double thread par clic.
+    }
+    *etat = EtatPing::EnCours;
+    let tx = tx.clone();
+    let url = url.to_owned();
+    let cle = cle.to_owned();
+    // egui::Context est Clone + Send + Sync : on clone le handle pour le thread spawned
+    // (même mécanisme que les threads de réveil des watchers dans main.rs).
+    let ctx = ctx.clone();
+    std::thread::spawn(move || {
+        let _ = tx.send(ping_blocking(&url, &cle, timeout_s)); // canal fermé (fenêtre morte) : silencieux.
+        ctx.request_repaint();
+    });
+}
+
+/// Requête blocking isolée : client borné par `timeout_s` (contrat INV-1), Bearer si clé saisie,
+/// UN seul `GET {url}/models` — aucun autre chemin n'est jamais ouvert (INV-1 par construction :
+/// cette fonction est le seul point de sortie réseau du workspace).
+fn ping_blocking(url: &str, cle: &str, timeout_s: u64) -> ResultatPing {
+    let debut = Instant::now();
+    let Ok(client) = reqwest::blocking::Client::builder().timeout(Duration::from_secs(timeout_s)).build() else {
+        return Err(CasEchec::ServeurEteint);
+    };
+    let mut requete = client.get(url_ping(url));
+    if !cle.is_empty() {
+        requete = requete.bearer_auth(cle);
+    }
+    match requete.send() {
+        Ok(reponse) => {
+            let code = reponse.status().as_u16();
+            let latence = debut.elapsed();
+            match reponse.text() {
+                Ok(brut) => reponse_depuis_status(code, &brut, latence),
+                Err(e) => Err(classer_err(&e)),
+            }
+        }
+        Err(e) => Err(classer_err(&e)), // refus connexion, URL invalide, timeout — classés purs.
+    }
+}
+
+// --- Tests : sémantique pure de la slice S2, SANS réseau -------------------------------------------
+
+#[cfg(test)]
+mod tests {
+    use super::*;
+
+    /// E05-REQ-03 — cible du ping : `/models` collé à l'URL de base, slashes de trop rognés.
+    #[test]
+    fn url_ping_colle_models() {
+        assert_eq!(url_ping("http://localhost:1234/v1"), "http://localhost:1234/v1/models");
+        assert_eq!(url_ping("http://pc-fixe.local:1234/v1/"), "http://pc-fixe.local:1234/v1/models");
+        assert_eq!(url_ping(""), "/models", "URL vide : chaîne invalide classée ServeurEteint côté reqwest");
+    }
+
+    /// Classification des cas nommés de la matrice — purge testable sans réseau.
+    #[test]
+    fn classification_sans_reseau() {
+        assert_eq!(classer_booleens(false), CasEchec::ServeurEteint, "refus connexion → serveur éteint");
+        assert_eq!(classer_booleens(true), CasEchec::Timeout);
+    }
+
+    /// Wordings FIGÉS de la table « States and microcopy » — exactement, contrat gagné.
+    #[test]
+    fn wordings_figes_exacts() {
+        assert_eq!(
+            wording(&CasEchec::ServeurEteint, 30),
+            "LM Studio semble éteint — vérifie qu'il tourne, puis Réessayer"
+        );
+        assert_eq!(
+            wording(&CasEchec::ModeleNonCharge, 30),
+            "Le serveur répond mais aucun modèle n'est chargé — ouvre LM Studio et charge Qwen4."
+        );
+        // Timeout à 30 s (défaut) : la chaîne EST celle de la table figée ; à 75 s le champ est cité.
+        assert_eq!(
+            wording(&CasEchec::Timeout, 30),
+            "Pas de réponse en 30 s — le PC fixe est-il joignable en accès distant ? Réessayer"
+        );
+        assert_eq!(
+            wording(&CasEchec::Timeout, 75),
+            "Pas de réponse en 75 s — le PC fixe est-il joignable en accès distant ? Réessayer"
+        );
+        assert_eq!(
+            wording(&CasEchec::Http(401), 30),
+            "Le serveur a répondu HTTP 401 — vérifie l'URL et la clé API, puis Réessayer"
+        );
+        assert_eq!(
+            wording(&CasEchec::Http(503), 30),
+            "Le serveur a répondu HTTP 503 — vérifie l'URL et la clé API, puis Réessayer"
+        );
+    }
+
+    /// E05-REQ-05 — parse `data[].id` défensif : ids rendus tels quels, ordre rendu ; garbage ou
+    /// structure inattendue → liste vide (jamais de panique, esprit EDGE_CORRUPT_FILE).
+    #[test]
+    fn parse_modeles_defensif() {
+        let brut = r#"{"object":"list","data":[{"id":"qwen4-14b","object":"model"},{"id":"llama-3-8b","object":"model"}]}"#;
+        assert_eq!(parser_modeles(brut), vec!["qwen4-14b".to_owned(), "llama-3-8b".to_owned()]);
+        assert!(parser_modeles("").is_empty());
+        assert!(parser_modeles("pas du json").is_empty());
+        assert!(parser_modeles(r#"{"data":"non-tableau"}"#).is_empty());
+        assert!(parser_modeles(r#"{"autre":1}"#).is_empty());
+        // Entrées sans id ou id non-textuel écartées, les valides conservés dans l'ordre.
+        let mixte = r#"{"data":[{"id":"ok"},{"sans_id":1},{"id":42},{"id":"aussi-ok"}]}"#;
+        assert_eq!(parser_modeles(mixte), vec!["ok".to_owned(), "aussi-ok".to_owned()]);
+    }
+
+    /// Statut → résultat : 200 + modèles = succès avec latence ; 200 + vide/garbage =
+    /// ModeleNonCharge ; 4xx/5xx = Http(code) (décision 2.a — pas de quatrième état).
+    #[test]
+    fn reponse_depuis_status_matrice() {
+        let latence = Duration::from_millis(42);
+        let ok = reponse_depuis_status(200, r#"{"data":[{"id":"qwen4"}]}"#, latence);
+        assert_eq!(
+            ok,
+            Ok(ReponsePing { modeles: vec!["qwen4".to_owned()], latence })
+        );
+        assert_eq!(reponse_depuis_status(200, r#"{"data":[]}"#, latence), Err(CasEchec::ModeleNonCharge));
+        assert_eq!(reponse_depuis_status(200, "corps illisible", latence), Err(CasEchec::ModeleNonCharge));
+        assert_eq!(reponse_depuis_status(401, "{}", latence), Err(CasEchec::Http(401)));
+        assert_eq!(reponse_depuis_status(503, "", latence), Err(CasEchec::Http(503)));
+    }
+
+    /// E05-REQ-04 TEST_RUNNING — un 2e clic EnCours ne relance JAMAIS de ping : état inchangé,
+    /// aucun thread spawné (donc rien sur le canal, même après un instant).
+    #[test]
+    fn garde_second_clic_en_cours() {
+        let ctx = egui::Context::default(); // contexte headless : request_repaint no-op inoffensif.
+        let (tx, rx) = mpsc::channel();
+        let mut etat = EtatPing::EnCours;
+        lancer_ping(&ctx, &tx, &mut etat, "http://127.0.0.1:1/v1", "", 1);
+        assert_eq!(etat, EtatPing::EnCours, "état inchangé : le clic pendant un vol ne repart pas");
+        assert!(rx.try_recv().is_err(), "aucun ping lancé donc aucune réponse sur le canal");
+    }
+
+    /// Le clic pose immédiatement l'état pulsé (bouton désactivé dès ce frame).
+    #[test]
+    fn lancer_pose_etat_en_cours() {
+        let ctx = egui::Context::default();
+        let (tx, _rx) = mpsc::channel();
+        let mut etat = EtatPing::default();
+        lancer_ping(&ctx, &tx, &mut etat, "http://127.0.0.1:1/v1", "", 1);
+        assert_eq!(etat, EtatPing::EnCours, "l'état pulsé est posé avant même la réponse du thread");
+    }
+}
\ No newline at end of file
diff --git a/bmad-ui/src/rail.rs b/bmad-ui/src/rail.rs
index d3539dd..99f25e2 100644
--- a/bmad-ui/src/rail.rs
+++ b/bmad-ui/src/rail.rs
@@ -696,10 +696,14 @@ pub fn dessiner_couches(
     racine_projet: &std::path::Path,
     // E05-REQ-01 (slice S1 réglages) — état de la fenêtre Réglages, porté par l'app.
     mut reglages: Option<&mut super::reglages::EtatReglages>,
-) {
+    // E05-REQ-03/04 (slice S2) — état du ping « Tester la connexion », porté par l'app ; la
+    // branche Réglages l'exige au même titre que l'état des champs (deux états d'une fenêtre).
+    mut ping: Option<&mut super::ping::EtatPing>,
+) -> bool {
     if nav.couches.is_empty() {
-        return;
+        return false;
     }
+    let mut clic_test = false;
     let p = ui.pixels_per_point();
 
     // Peinture après les interactions ci-dessous : painter CLONÉ avec clip REMPLACÉ au screen_rect
@@ -773,8 +777,14 @@ pub fn dessiner_couches(
                 // au module dédié (contrat figé + persistance). SEULE la couche du DESSUS est
                 // interactive — mêmes bornes que Sprint/Documents.
                 Couche::Reglages => {
-                    if let Some(etat) = reglages.as_deref_mut() {
-                        super::reglages::peindre_panneau(ui, geom_couche(screen, d, p, *couche), etat, d + 1 == n);
+                    if let (Some(etat), Some(ping)) = (reglages.as_deref_mut(), ping.as_deref_mut()) {
+                        clic_test |= super::reglages::peindre_panneau(
+                            ui,
+                            geom_couche(screen, d, p, *couche),
+                            etat,
+                            ping,
+                            d + 1 == n,
+                        );
                         continue;
                     }
                     dessiner_carte(ui, &painter, geom_couche(screen, d, p, *couche), *couche, nav.focus, p);
@@ -798,6 +808,7 @@ pub fn dessiner_couches(
             ui.ctx().request_repaint();
         }
     }
+    clic_test
 }
 
 /// Une carte de couche : idiom face-pop en plus compact — pastille accent + titre (rangée 1),
@@ -1121,6 +1132,7 @@ mod tests_couches {
             },
             |ctx| {
                 egui::CentralPanel::default().show(ctx, |ui| {
+                    let mut ping = super::super::ping::EtatPing::default();
                     dessiner_couches(
                         ui,
                         screen,
@@ -1131,6 +1143,7 @@ mod tests_couches {
                         0,
                         std::path::Path::new("."),
                         Some(&mut etat),
+                        Some(&mut ping),
                     );
                 });
             },
@@ -1146,6 +1159,7 @@ mod tests_couches {
             },
             |ctx| {
                 egui::CentralPanel::default().show(ctx, |ui| {
+                    let mut ping = super::super::ping::EtatPing::default();
                     dessiner_couches(
                         ui,
                         screen,
@@ -1156,6 +1170,7 @@ mod tests_couches {
                         0,
                         std::path::Path::new("."),
                         Some(&mut etat),
+                        Some(&mut ping),
                     );
                 });
             },
diff --git a/bmad-ui/src/reglages.rs b/bmad-ui/src/reglages.rs
index 2d590c6..6a0b490 100644
--- a/bmad-ui/src/reglages.rs
+++ b/bmad-ui/src/reglages.rs
@@ -9,7 +9,8 @@
 //! Config app JAMAIS sous `_bmad/` (solution design §Configuration) — fichier documenté
 //! `$XDG_CONFIG_HOME/bma-studio/config.toml` (décision Gilles 2026-12-20, option A ; trousseau
 //! OS reporté à S2/moteur — note de ticket pour mémoire). Le ping `GET /v1/models` et ses trois
-//! états sont la story S2 : rien de réseau ici.
+//! états vivent dans `ping.rs` (seul appel réseau du P2) ; ce module ne fait que peindre ses états
+//! et porter le clic « Tester la connexion » / « Réessayer » (slice S2, E05-REQ-03/04/05).
 
 use std::path::{Path, PathBuf};
 
@@ -28,6 +29,9 @@ pub struct EtatReglages {
     /// E05-REQ-06 — bandeau « Recherche web des agents » : éteint par défaut, AUCUN consommateur
     /// avant P5. Le basculer ne peut rien casser : l'inertie est structurelle (rien ne lit ce flag).
     pub searxng: bool,
+    /// E05-REQ-05 (décision 1.b) — modèle par défaut choisi par clic dans la liste vérifiée ;
+    /// survit au redémarrage via le champ `modele =` du fichier plat. Vide = aucun choix.
+    pub modele: String,
     pub voir_mcp: bool,
 }
 
@@ -38,6 +42,7 @@ impl Default for EtatReglages {
             cle: String::new(),
             timeout_s: TIMEOUT_DEFAUT_S,
             searxng: false,
+            modele: String::new(),
             voir_mcp: false,
         }
     }
@@ -47,7 +52,7 @@ impl EtatReglages {
     /// Les champs persistés sont-ils exactement aux défauts figés du contrat ? (test uniquement)
     #[cfg(test)]
     pub fn est_defaut(&self) -> bool {
-        self.url == URL_DEFAUT && self.cle.is_empty() && self.timeout_s == TIMEOUT_DEFAUT_S && !self.searxng
+        self.url == URL_DEFAUT && self.cle.is_empty() && self.timeout_s == TIMEOUT_DEFAUT_S && !self.searxng && self.modele.is_empty()
     }
 }
 
@@ -64,11 +69,13 @@ pub fn serialiser(etat: &EtatReglages) -> String {
          url = {}\n\
          cle_api = {}\n\
          timeout_s = {}\n\
-         searxng = {}\n",
+         searxng = {}\n\
+         modele = {}\n",
         etat.url,
         etat.cle,
         etat.timeout_s,
         if etat.searxng { 1 } else { 0 },
+        etat.modele,
     )
 }
 
@@ -94,6 +101,7 @@ pub fn parser(brut: &str) -> EtatReglages {
                 }
             }
             "searxng" => etat.searxng = matches!(valeur, "1" | "true"),
+            "modele" => etat.modele = valeur.to_owned(),
             _ => {} // ligne inconnue : compatibilité forward — n'écrase jamais un champ connu.
         }
     }
@@ -141,8 +149,15 @@ fn galley(ui: &egui::Ui, texte: &str, taille: f32, couleur: Color32) -> std::syn
 
 /// Peint la fenêtre flottante Réglages dans la carte de couche (même frame radius 14 que
 /// Sprint/Documents/Sessions — idiome carte E03). SEULE la couche du dessus est interactive :
-/// les couches dessous restent peintes mais inertes (`interactive = false`).
-pub fn peindre_panneau(ui: &mut egui::Ui, rect: Rect, etat: &mut EtatReglages, interactive: bool) {
+/// les couches dessous restent peintes mais inertes (`interactive = false`). Retourne vrai quand
+/// le clic tombe sur « Tester la connexion » ou « Réessayer » — le shell lance alors le ping.
+pub fn peindre_panneau(
+    ui: &mut egui::Ui,
+    rect: Rect,
+    etat: &mut EtatReglages,
+    ping: &mut super::ping::EtatPing,
+    interactive: bool,
+) -> bool {
     let p = ui.pixels_per_point();
 
     // Frame identique aux panneaux à contenu réel (idiomes S1/E03/E04).
@@ -199,8 +214,9 @@ pub fn peindre_panneau(ui: &mut egui::Ui, rect: Rect, etat: &mut EtatReglages, i
     );
     if etat.voir_mcp {
         peindre_corps_mcp_vide(ui, contenu);
+        false
     } else {
-        peindre_champs_serveur(ui, contenu, etat, interactive);
+        peindre_champs_serveur(ui, contenu, etat, ping, interactive)
     }
 }
 
@@ -231,9 +247,18 @@ fn peindre_onglets(ui: &egui::Ui, ligne: Rect, etat: &mut EtatReglages, interact
     }
 }
 
-/// Champs de l'onglet « Serveur d'inférence » au contrat figé (E05-REQ-02) : URL pré-remplie,
-/// clé optionnelle masquée, timeout en secondes. Pas de bouton tester ici — c'est la story S2.
-fn peindre_champs_serveur(ui: &mut egui::Ui, contenu: Rect, etat: &mut EtatReglages, interactive: bool) {
+/// Champs de l'onglet « Serveur d'inférence » au contrat figé (E05-REQ-02) + ligne d'action S2 :
+/// bouton UNIQUE « Tester la connexion » (désactivé EnCours), ligne d'état unique, boîte d'échec
+/// au wording figé + « Réessayer », liste vérifiée cliquable (E05-REQ-05 — zéro saisie libre).
+fn peindre_champs_serveur(
+    ui: &mut egui::Ui,
+    contenu: Rect,
+    etat: &mut EtatReglages,
+    ping: &mut super::ping::EtatPing,
+    interactive: bool,
+) -> bool {
+    let p = ui.pixels_per_point();
+    let mut clic_ping = false;
     // Sous-UI bornée au corps du panneau (idiome egui pour les widgets de saisie).
     ui.allocate_new_ui(egui::UiBuilder::new().max_rect(contenu), |enfant| {
         if !interactive {
@@ -251,15 +276,231 @@ fn peindre_champs_serveur(ui: &mut egui::Ui, contenu: Rect, etat: &mut EtatRegla
             egui::DragValue::new(&mut etat.timeout_s).range(1..=3600).suffix(" s"),
         );
         enfant.add_space(10.0);
-        // Honnêteté (esprit INV-2) : dire ce qui MANQUE plutôt que peindre un bouton mort.
-        let g_note = galley(
-            enfant,
-            "Le test de connexion et la liste des modèles viennent à l'étape suivante.",
-            10.5,
-            super::FAINT,
-        );
-        enfant.painter().galley(enfant.cursor().min, g_note, super::FAINT);
+
+        // Ligne d'action : bouton unique + ligne d'état unique (table « States and microcopy »).
+        if peindre_ligne_action(enfant, ping, interactive, p) {
+            clic_ping = true;
+        }
+        enfant.add_space(10.0);
+
+        // Boîte d'échec : wording figé + « Réessayer » outline dans la boîte (jamais d'impasse, INV-2).
+        if let super::ping::EtatPing::Repondu(Err(cas)) = ping {
+            if peindre_boite_echec(enfant, cas, etat.timeout_s, interactive, p) {
+                clic_ping = true;
+            }
+            enfant.add_space(10.0);
+        }
+
+        // Section modèles : label + tag vérifié, liste vérifiée cliquable, note d'honnêteté.
+        peindre_section_modeles(enfant, etat, ping, contenu, interactive, p);
+    });
+    clic_ping
+}
+
+/// Ligne d'action (E05-REQ-03/04) : bouton accent UNIQUE « Tester la connexion » — désactivé
+/// pendant le vol — et à sa droite la ligne d'état des trois états figés (dot + label + subline).
+/// Retourne le clic sur le bouton ; l'état pulsé est échantillonné au mur (le shell réarme le
+/// repaint chaque frame tant qu'EnCours).
+fn peindre_ligne_action(ui: &mut egui::Ui, ping: &super::ping::EtatPing, interactive: bool, p: f32) -> bool {
+    let h = 34.0 * p;
+    let y = ui.cursor().min.y;
+    let g_btn = galley(ui, "Tester la connexion", 12.5, super::TEXT);
+    let bouton = Rect::from_min_size(pos2(ui.cursor().min.x, y), egui::vec2(g_btn.size().x + 28.0 * p, h));
+    let en_cours = matches!(ping, super::ping::EtatPing::EnCours);
+    // Bouton désactivé EnCours (E05-REQ-04) : accent éteint, aucune interaction.
+    let clic = interactive && !en_cours && ui.interact(bouton, Id::new("reglages_tester"), Sense::click()).clicked();
+    let (fond, texte) = if en_cours {
+        (super::ACCENT.gamma_multiply(0.40), super::TEXT.gamma_multiply(0.55))
+    } else {
+        (super::ACCENT, super::TEXT)
+    };
+    let r = CornerRadius::same((8.0 * p).round() as u8);
+    ui.painter().rect_filled(bouton, r, fond);
+    ui.painter().galley(
+        pos2(bouton.center().x - g_btn.size().x * 0.5, bouton.center().y - g_btn.size().y * 0.5),
+        g_btn,
+        texte,
+    );
+
+    // Ligne d'état à droite du bouton — trois états uniques, pas de quatrième (INV-2).
+    let x_dot = bouton.right() + 14.0 * p;
+    let cy = bouton.center().y;
+    match ping {
+        super::ping::EtatPing::JamaisTeste => {}
+        super::ping::EtatPing::EnCours => {
+            // Anneau pulsé : phase au mur, opacité/rayon ondulés 0..1..0.
+            let phase = {
+                let t = std::time::SystemTime::now()
+                    .duration_since(std::time::UNIX_EPOCH)
+                    .unwrap_or_default()
+                    .as_secs_f32();
+                (t % 1.2) / 1.2
+            };
+            let onde = 0.5 - 0.5 * (phase * std::f32::consts::TAU).cos();
+            ui.painter().circle_stroke(
+                pos2(x_dot + 5.0 * p, cy),
+                (6.0 + 3.0 * onde) * p,
+                Stroke::new(1.5 * p, super::ACCENT.gamma_multiply(0.25 + 0.55 * onde)),
+            );
+            ui.painter().circle_filled(pos2(x_dot + 5.0 * p, cy), 5.0 * p, super::ACCENT);
+            peindre_label_statut(ui, pos2(x_dot + 16.0 * p, cy), "Test en cours…", None);
+        }
+        super::ping::EtatPing::Repondu(Ok(rep)) => {
+            // « Connecté » = preuve du ping + latence affichée (INV-2) ; ids rendus tels quels.
+            ui.painter().circle_filled(pos2(x_dot + 5.0 * p, cy), 5.0 * p, super::GREEN);
+            let sub = format!(
+                "ping GET /v1/models · {} ms · {} modèle(s) chargés",
+                rep.latence.as_millis(),
+                rep.modeles.len()
+            );
+            peindre_label_statut(ui, pos2(x_dot + 16.0 * p, cy), "Connecté — serveur joignable", Some(&sub));
+        }
+        super::ping::EtatPing::Repondu(Err(_)) => {
+            ui.painter().circle_filled(pos2(x_dot + 5.0 * p, cy), 5.0 * p, super::RED);
+            peindre_label_statut(ui, pos2(x_dot + 16.0 * p, cy), "Injoignable", None);
+        }
+    }
+    // Réserve la rangée pour le curseur (la suite du corps se pose dessous).
+    ui.allocate_rect(
+        Rect::from_min_size(pos2(ui.cursor().min.x, y), egui::vec2(ui.available_width(), h + 10.0)),
+        Sense::empty(),
+    );
+    clic
+}
+
+/// Label gras + subline FAINT optionnelle à `pos` — idiome de la ligne d'état (dot + label + subline).
+fn peindre_label_statut(ui: &egui::Ui, pos: egui::Pos2, label: &str, sub: Option<&str>) {
+    let p = ui.pixels_per_point();
+    let g = galley(ui, label, 12.5, super::TEXT);
+    let h = g.size().y;
+    match sub {
+        None => ui.painter().galley(pos2(pos.x, pos.y - h * 0.5), g, super::TEXT),
+        Some(s) => {
+            let gs = galley(ui, s, 10.5, super::FAINT);
+            let total = h + 3.0 * p + gs.size().y;
+            ui.painter().galley(pos2(pos.x, pos.y - total * 0.5), g, super::TEXT);
+            ui.painter().galley(pos2(pos.x, pos.y - total * 0.5 + h + 3.0 * p), gs, super::FAINT);
+        }
+    }
+}
+
+/// Boîte d'échec (E05-REQ-04) : boîte rouge translucide + wording figé enveloppé au token RED +
+/// bouton outline « Réessayer » dans la boîte (chaque cas revient au ping, jamais d'impasse).
+/// Retourne le clic sur « Réessayer ».
+fn peindre_boite_echec(ui: &mut egui::Ui, cas: &super::ping::CasEchec, timeout_s: u64, interactive: bool, p: f32) -> bool {
+    let texte = super::ping::wording(cas, timeout_s);
+    let g_btn = galley(ui, "Réessayer", 11.5, super::TEXT);
+    let bw = g_btn.size().x + 24.0 * p;
+    let bh = 26.0 * p;
+    let pad = 12.0 * p;
+    // Wording enveloppé à la largeur de boîte moins le bouton Réessayer (galley wrapping).
+    let wrap_w = (ui.available_width() - 2.0 * pad - bw - 10.0 * p).max(80.0);
+    let g_txt = ui.ctx().fonts(|f| {
+        f.layout(texte.into(), egui::FontId::new(11.0, egui::FontFamily::Proportional), super::MUTED, wrap_w)
     });
+    let rect = Rect::from_min_size(
+        ui.cursor().min,
+        egui::vec2(ui.available_width(), (g_txt.size().y + 2.0 * pad).max(bh + 2.0 * pad)),
+    );
+    let r = CornerRadius::same((8.0 * p).round() as u8);
+    // Finding #6 (revue quick 2026-12-21) — variantes translucides DÉRIVÉES du token `RED`
+    // (canaux lus sur le token, alpha posé) : plus de RGB en dur, un retint DESIGN.md déplace
+    // le dot et la boîte d'un même geste.
+    let [rr, rg, rb, _] = super::RED.to_srgba_unmultiplied();
+    let rouge_fond = Color32::from_rgba_unmultiplied(rr, rg, rb, 26);
+    let rouge_liseré = Color32::from_rgba_unmultiplied(rr, rg, rb, 110);
+    ui.painter().rect_filled(rect, r, rouge_fond);
+    ui.painter().rect_stroke(rect, r, Stroke::new(p, rouge_liseré), egui::StrokeKind::Middle);
+    ui.painter().galley(pos2(rect.left() + pad, rect.center().y - g_txt.size().y * 0.5), g_txt, super::MUTED);
+    let bouton = Rect::from_min_size(
+        pos2(rect.right() - pad - bw, rect.center().y - bh * 0.5),
+        egui::vec2(bw, bh),
+    );
+    let clic = interactive && ui.interact(bouton, Id::new("reglages_reessayer"), Sense::click()).clicked();
+    let rb = CornerRadius::same((6.0 * p).round() as u8);
+    ui.painter().rect_stroke(bouton, rb, Stroke::new(p, super::LINE), egui::StrokeKind::Middle);
+    ui.painter().galley(
+        pos2(bouton.center().x - g_btn.size().x * 0.5, bouton.center().y - g_btn.size().y * 0.5),
+        g_btn,
+        super::TEXT,
+    );
+    ui.allocate_rect(rect, Sense::empty());
+    clic
+}
+
+/// Section modèles (E05-REQ-05) : label + tag « ✓ Vérifié par le ping » GREEN après succès, puis
+/// la liste vérifiée en lignes compactes cliquables (pastille accent = défaut choisi) — zéro saisie
+/// libre par construction. Avant ping : le défaut persisté s'affiche inerte (écho honnête) ; après
+/// un succès, si le défaut ne figure pas dans la liste le shell vide la sélection (jamais d'invalide muet).
+fn peindre_section_modeles(
+    ui: &mut egui::Ui,
+    etat: &mut EtatReglages,
+    ping: &super::ping::EtatPing,
+    contenu: Rect,
+    interactive: bool,
+    p: f32,
+) {
+    // Label + tag de vérification (après succès uniquement).
+    let g_lab = galley(ui, "Modèle par défaut pour l'app", 11.5, super::MUTED);
+    let (w_lab, h_lab) = (g_lab.size().x, g_lab.size().y.max(15.0 * p));
+    let y = ui.cursor().min.y;
+    ui.painter().galley(pos2(ui.cursor().min.x, y), g_lab, super::MUTED);
+    if let super::ping::EtatPing::Repondu(Ok(_)) = ping {
+        let g_tag = galley(ui, "✓ Vérifié par le ping", 10.0, super::GREEN);
+        ui.painter().galley(pos2(ui.cursor().min.x + w_lab + 10.0 * p, y), g_tag, super::GREEN);
+    }
+    ui.allocate_rect(
+        Rect::from_min_size(pos2(ui.cursor().min.x, y), egui::vec2(ui.available_width(), h_lab + 6.0 * p)),
+        Sense::empty(),
+    );
+
+    // Note d'honnêteté permanente ancrée au bas du corps (INV-1 : jamais de saisie libre).
+    let g_note = galley(
+        ui,
+        "Liste issue de GET /v1/models — jamais de saisie libre d'un nom de modèle.",
+        10.5,
+        super::FAINT,
+    );
+    let y_note = contenu.bottom() - g_note.size().y;
+    ui.painter().galley(pos2(contenu.left(), y_note), g_note, super::FAINT);
+
+    // Zone de liste bornée entre le label et la note (ScrollArea si la liste est longue).
+    let y_liste = ui.cursor().min.y;
+    let h_liste = (y_note - 8.0 * p - y_liste).max(0.0);
+    if h_liste <= 0.0 {
+        return;
+    }
+    if let super::ping::EtatPing::Repondu(Ok(rep)) = ping {
+        egui::ScrollArea::vertical().max_height(h_liste).auto_shrink([false, false]).show(ui, |ui| {
+            for (i, modele) in rep.modeles.iter().enumerate() {
+                let choisi = modele == &etat.modele;
+                if peindre_ligne_modele(ui, i, modele, choisi, interactive, p) {
+                    etat.modele = modele.clone(); // défaut choisi UNIQUEMENT par clic dans la liste.
+                }
+            }
+        });
+    } else if !etat.modele.is_empty() {
+        // Pas de liste vérifiée encore : le défaut persisté, inerte — aucune sélection possible.
+        peindre_ligne_modele(ui, 0, &etat.modele, false, false, p);
+    }
+}
+
+/// Ligne compacte de modèle : pastille accent = défaut choisi, sinon pastille neutre LINE.
+/// Retourne le clic (le caller assigne `etat.modele`). Inerte si `interactive = false`.
+fn peindre_ligne_modele(ui: &mut egui::Ui, i: usize, nom: &str, choisi: bool, interactive: bool, p: f32) -> bool {
+    let h = 26.0 * p;
+    let rect = Rect::from_min_size(ui.cursor().min, egui::vec2(ui.available_width(), h));
+    let clic = interactive && ui.interact(rect, Id::new(("reglages_modele", i)), Sense::click()).clicked();
+    let (dot, texte) = if choisi {
+        (super::ACCENT, super::TEXT)
+    } else {
+        (super::LINE, super::MUTED)
+    };
+    ui.painter().circle_filled(pos2(rect.left() + 6.0 * p, rect.center().y), 4.0 * p, dot);
+    let g = galley(ui, nom, 12.0, texte);
+    ui.painter().galley(pos2(rect.left() + 16.0 * p, rect.center().y - g.size().y * 0.5), g, texte);
+    ui.advance_cursor_after_rect(rect);
+    clic
 }
 
 /// Champ texte étiqueté : galley MUTED au-dessus, saisie pleine largeur dessous.
@@ -353,11 +594,13 @@ mod tests {
         e.cle = "sk-locale-42".to_owned();
         e.timeout_s = 45;
         e.searxng = true;
+        e.modele = "qwen4-14b".to_owned(); // décision 1.b — le défaut choisi survit au redémarrage.
         let relu = parser(&serialiser(&e));
         assert_eq!(relu.url, e.url);
         assert_eq!(relu.cle, e.cle);
         assert_eq!(relu.timeout_s, e.timeout_s);
         assert_eq!(relu.searxng, e.searxng);
+        assert_eq!(relu.modele, e.modele, "E05-REQ-05 DEFAULT_PERSIST : le champ `modele =` survit");
         assert!(!relu.est_defaut());
     }
 
@@ -371,6 +614,7 @@ mod tests {
             assert_eq!(e.cle, "");
             assert_eq!(e.timeout_s, TIMEOUT_DEFAUT_S, "défaut timeout pour {brut:?}");
             assert!(!e.searxng);
+            assert!(e.modele.is_empty(), "repli défaut `modele` vide pour {brut:?}");
         }
         // Fichier partiel VALIDE : le champ connu est pris, les autres retombent sur les défauts.
         let e = parser("timeout_s = 90\n");
@@ -379,6 +623,9 @@ mod tests {
         // timeout_s = 0 est refusé (le contrat exige un timeout positif).
         let e = parser("timeout_s = 0\n");
         assert_eq!(e.timeout_s, TIMEOUT_DEFAUT_S);
+        // `modele =` présent et valide : pris tel quel (compatibilité forward du parser).
+        let e = parser("modele = mixte-8b\n");
+        assert_eq!(e.modele, "mixte-8b");
     }
 
     /// E05-REQ-06 / state UI — `voir_mcp` (onglet affiché) n'est JAMAIS persisté : la config ne
===== END FILE =====

— it is the change under review.

Report unmet requirements, invariants, OKR measurement checks, or legacy acceptance criteria (citing traced IDs when present), broken rules, and bugs. Each finding: the location, what goes wrong, and evidence checked against the surrounding code. Output a Markdown list of findings only — no severity, priority, or ranking.

Review by inspection only. Do not modify code, run builds or tests, or invoke quality gates. Do not invoke any skill, and do not spawn subagents of your own — you are the reviewer. Return your findings as text in your final message; do not route them through any findings-reporting tool the host may offer.

===== END PROMPT =====
