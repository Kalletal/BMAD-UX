---
title: 'Un test de connexion honnête en un clic — ping /v1/models, trois états, liste vérifiée (S2)'
type: feature
ticket: 2
created: '2026-12-20'
status: ready-for-dev
baseline_revision: 5fab0f678f4b3a27aff93f26b59de7d4aa0afa44
route: full
route_source: auto
risk: medium
review: ''
review_source: ''
lenses_ran: []
review_loop_iteration: 0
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

</frozen-after-approval>

## Code Map

- `bmad-ui/Cargo.toml` -- deps actuelles : eframe/egui/bmad-core/bmad-watch/libc/image, PAS de reqwest ni serde_json ; ajouter reqwest (blocking + json) — seul crate réseau du workspace, nommé par le contrat.
- `bmad-ui/src/ping.rs` (nouveau) -- module pur : `EtatPing` (EnCours / repondu avec résultat typé), classification des échecs (refus connexion → serveur éteint ; timeout → Timeout ; 200+vide → modèle non chargé ; autre statut → Http(code)), parse défensif de `data[].id`, `lancer_ping` = thread std + reqwest::blocking + timeout_s + mpsc + `ctx.request_repaint()`. Tests unitaires de classification/parse SANS réseau.
- `bmad-ui/src/reglages.rs` -- `peindre_champs_serveur` (~L236) : retirer la note « Le test de connexion… viennent à l'étape suivante » ; ajouter bouton accent « Tester la connexion » (désactivé EnCours), ligne d'état (dot + wording + latence, ou rouge + Réessayer), liste vérifiée cliquable (ScrollArea si longue) + sélection du défaut par clic. Champ `modele` ajouté à `EtatReglages` et au sérialiseur/parser (décision 1.b) : survit au redémarrage. Réutiliser `galley`/tokens `super::*` et l'idiome `peindre_panneau`.
- `bmad-ui/src/main.rs` -- tokens ~L46-56 (GREEN existe ; ajouter RED = `#E07A7A` DESIGN.md, commenté comme le RISK) ; champs app ~L391-398 (`reglages`, `reglages_ref`) : ajouter récepteur mpsc ping + `EtatPing` ; `update()` ~L447 : pompage du récepteur (idiome `pending_*`), `request_repaint()` chaque frame tant qu'EnCours (pulse) ; passer l'état au dispatch ~L592.
- `bmad-ui/src/rail.rs` -- `dessiner_couches` ~L686 : paramètre `Option<&mut reglages::EtatPing>` transmis à `reglages::peindre_panneau` (branche `Couche::Reglages` ~L775) ; dispatch générique des autres couches inchangé.
- Continuité : plan de la story 3.1 du même epic (`story-la-fenetre-...-plan.md`, `baseline 4b975f4`) — idiomes persistance par divergence, chemin XDG, carte de couche ; ne pas y toucher.

## Tasks & Acceptance

**Execution:**
- [ ] `bmad-ui/Cargo.toml` -- ajouter reqwest (default-features désactivées, features `blocking` + `json`) -- réseau arbitréd par le contrat ; pas de TLS au premier jet (cibles http LAN, voir Design Notes).
- [ ] `bmad-ui/src/ping.rs` -- module pur sémantique : EtatPing, classification des cas figés, parse `data[].id`, thread + canal -- la sémantique testable hors peinture (idiome reglages/documents_view).
- [ ] `bmad-ui/src/reglages.rs` -- bouton unique, cinq cas au wording figé, liste vérifiée cliquable, défaut par clic ; champ `modele` persisté avec la config ; note S1 « étape suivante » remplacée -- contrat posé dans le panneau.
- [ ] `bmad-ui/src/main.rs` -- token RED, récepteur mpsc pompé dans update(), repaint armé pendant le pulse, état passé au dispatch -- fil thread→UI sans async.
- [ ] `bmad-ui/src/rail.rs` -- propager `Option<&mut EtatPing>` dans le dispatch -- reste générique pour les autres couches.
- [ ] tests unitaires ping (classification des 5 cas : succès / serveur éteint / liste vide / timeout / HTTP autre + parse `data[].id`) et non-régression des 44 tests existants, incluant l'aller-retour du champ `modele`.

**Acceptance Criteria:**
- E05-REQ-03: WHEN « Tester la connexion » est actionné, THEN exactement un `GET {url}/models` part avec le timeout_s configuré et AUCUNE requête modèle n'est émise par le flux (INV-1).
- E05-REQ-04: WHEN le ping tourne, THEN « Test en cours… » avec dot accent pulsé + bouton désactivé ; WHEN succès, THEN dot vert + « Connecté — serveur joignable » + latence ; WHEN échec, THEN dot rouge + wording du cas + Réessayer opérationnel (INV-2).
- E05-REQ-05: WHEN le ping réussit, THEN la liste = ids rendus par le serveur tels quels et le défaut se choisit uniquement par clic dans la liste — aucune saisie libre possible ; le défaut choisi survit au redémarrage (champ `modele`, décision 1.b).
- E05-REQ-07: IF redémarrage après édition des champs, THEN url/clé/timeout reviennent intactes et `find` prouve aucune écriture sous `_bmad/` pendant le cycle.

## Implementation Notes

## Plan Change Log

## Review Triage Log

## Design Notes

- **Thread + mpsc, pas d'async :** reqwest::blocking vit dans un thread std par clic ; résultat envoyé par mpsc et pompé dans `update()` comme les files `pending_*` (idiome bmad-watch / solution design « canaux mpsc typés dans le process »). Le pulse « Test en cours » armé par `request_repaint()` chaque frame pendant EnCours ; un résultat qui tombe fenêtre fermée met à jour l'état silencieusement (affiché à la réouverture).
- **Wording timeout paramétré :** « Pas de réponse en {timeout} s » cite le champ configuré — à 30 s (défaut) la chaîne est exactement celle de la table figée.
- **Token rouge :** DESIGN.md réserve `#E07A7A` au destructif, mais la microcopy FIGÉE exige un dot rouge Injoignable — le contrat gagne ; commentaire de token comme pour RISK (composition documentée).
- **Pas de TLS au premier jet :** cibles du contrat sont http sur le LAN (LM Studio local / LM Link) ; reqwest sans default-tls garde l'arbre léger. Si un jour l'URL est https : réactiver une feature TLS (note de ticket pour mémoire).
- **Liste :** ids bruts dans l'ordre rendu par le serveur, lignes compactes cliquables (pastille accent = défaut choisi) ; ScrollArea-bornée au corps du panneau si la liste dépasse — jamais de champ texte pour le modèle.
- **Défaut persisté (1.b) :** `modele =` dans le fichier plat ; au boot il s'affiche comme dernier défaut enregistré, vérifié au prochain ping — pré-sélectionné s'il figure dans la liste vérifiée, sinon repli sans sélection (jamais d'invalide muet).
- **Wording HTTP autre (2.a) :** « Le serveur a répondu HTTP {code} — vérifie l'URL et la clé API, puis Réessayer » — même dot rouge Injoignable, pas de quatrième état.

## Verification

**Commands:**
- `cargo build --workspace` -- expected: compile propre, 0 warning nouveau bloquant.
- `cargo test -p bmad-ui` -- expected: 44 tests S1/E04 verts + nouveaux tests ping (classification serveur éteint / timeout / liste vide / HTTP autre ; parse data[].id).

**Manual checks (if no CLI):**
- Revue visuelle obligatoire (AGENTS.md 2026-12-17), trois scénarios sur build réel avec fenêtre gardée ouverte : LM Studio lancé → « Connecté » vert + latence + liste ; LM Studio arrêté → « Injoignable » rouge wording serveur éteint + Réessayer ; URL muette (serveur stub qui ne répond pas) → timeout au bout de timeout_s. Captures dans un dossier `evidence-e05-req0X-*` référencé ici.
- E05-REQ-03 « exactement une requête » : stub HTTP local (python) qui journalise méthodes/chemins, pointé par le champ URL → preuve au journal qu'un seul `GET /models` part et zéro chemin modèle.

