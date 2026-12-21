---
title: 'Un test de connexion honnête en un clic — ping /v1/models, trois états, liste vérifiée (S2)'
type: feature
ticket: 2
created: '2026-12-20'
status: built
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

Revue step-04 — itération 2 — 2026-12-21 : lens « quick » relancé via session Bionic indépendante (`f7e039ea`, modèle par défaut de l'appareil, même capacité que la session de build) selon la règle mémorisée `main/regle-revue-code-sous-agents-bionic` ; prompt d'enfant itération 2 inliné (`story-un-test-de-connexion-honnete-en-un-clic-plan-lens-quick.md`), diff `/tmp/bmad-32-rederive-change.diff` (baseline `5fab0f6`, PNG binaires et prompt exclus). Neuf constats ; recouvrement avec les rangées 1–7 vérifié (localisation + réclamation) : aucun — tout vérifié. Le cœur du delta EDIT_INVALIDATION est jugé sans défaut (règle pure testée sur ses quatre branches, reset avant peinture, garde EnCours, finding #6 appliqué sans RGB résiduel).

| # | Constat (lens quick it. 2) | Verdict | Preuve / déproof | Route |
|---|---------------------------|---------|------------------|-------|
| 8 | édition des champs PENDANT le vol : résultat appliqué puis ré-invalidé dans le même `update()` ; cas non couvert par la rangée gelée ni par test | false | Comportement conforme vérifié : le pompage pose `Repondu`, `ping_a_invalider` tourne dans le même `update()` AVANT toute peinture → aucune frame verte périmée ; édition annulée avant réception = snapshot encore conforme → vert légitime. La rangée gelée scope l'invalidation à l'édition après réponse ; le vol est traité par la même règle. Aucun mauvais résultat au site cité. | rejeté (faux) |
| 9 | écriture disque `modele =` vide déclenchée par un simple ping réussi (défaut fantôme écarté en mémoire → divergence → rewrite) | false | Idiome persistance S1 (écriture sur divergence) appliqué tel quel ; comportement exactement celui consigné par la preuve visuelle S6 acceptée Gilles (`10-reglages-fantome-ecarte.png` : « config réécrite `modele =` vide ») et compatible rangée gelée DEFAULT_PERSIST (« aucune sélection, jamais d'invalide muet »). Rien d'interdit ; trace d'intention existante. | rejeté (faux) |
| 10 | ligne « défaut persisté inerte » peinte aussi pendant `EnCours` (non spec-ifié) | false | Aucun dommage démontrable : écho honnête du défaut persisté (décision 1.b) ; la table figée gouverne la ligne d'action, pas la section modèles ; le reviewer lui-même ne nomme aucun tort. | rejeté (faux) |
| 11 | doc `url_ping` : « ne jamais produit `//models` » (infinitif attendu « produire ») | low | Réel, fichier neuf dans ce diff ; correctif direct (un mot). | patch |
| 12 | `ping.rs` et `NOTES.md` sans saut de ligne final | low | Réel (`\ No newline at end of file` au diff) ; hygiène ; correctif direct (ajout du NL). | patch |
| 13 | commentaire champ `ping_snapshot` : « la configuration d'au moment du clic » | low | Réel, coquille dans le delta livré ; correctif direct (un mot). | patch |
| 14 | delta invalide aussi `Repondu(Err)` alors que la rangée gelée ne cite que `Repondu(Ok)` | false | Trace d'intention existante et motivée : Design Notes du plan approuvé (« divergence champ↔snapshot avec état Repondu ») + rangée du Plan Change Log 2026-12-21 (« même principe d'honnêteté ») ; la rangée gelée décrit le scénario déclencheur, pas un plafond. | rejeté (faux) |
| 15 | frontmatter `review_loop_iteration: 1` « en retard » pour l'itération 2 | false | Convention step-04 : le compteur s'incrémente QUAND un loopback est déclenché, pas à l'ouverture d'une revue ; aucun loopback dans ce tri → 1 correct au moment de la revue. Le reviewer lui-même note que si la convention est « ne bouge qu'au triage », c'est normal. | rejeté (faux) |
| 16 | inventaire `NOTES.md` arrêté aux captures S1→S6, captures loop1-01/02/03 non listées (traçabilité AGENTS.md §4) | low | Réel : les PNG sont sur disque et référencés par ## Verification, mais NOTES.md ne les inventorie pas ; correctif direct (ajout des entrées d'inventaire). | patch |

Groupe survivant itération 2 : #11, #12, #13, #16 (tous low, correctifs directs) — appliqués moi-même (pas de sous-agent d'implémentation à re-reprendre) le 2026-12-21 : « produire » dans `ping.rs`, NL finaux `ping.rs` + `NOTES.md`, « qu'au moment » dans `main.rs`, inventaire loop1 ajouté à `NOTES.md`. Revérification après patch : `cargo build --workspace` propre ; `cargo test -p bmad-ui` 53 verts. Diff réécrit (`/tmp/bmad-32-rederive-change.diff`, 1698 lignes). Aucun intent_gap / bad_plan → pas de loopback ; `review_loop_iteration` reste 1.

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

