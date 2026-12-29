---
title: 'Le gate prouve la vision'
type: feature
ticket: '1'
created: '2026-12-29'
status: built
baseline_revision: 'e2ddb10'
route: full
route_source: auto
risk: high
review: thorough
review_source: pinned
lenses_ran: [blind-hunter, edge-case-hunter, verification-gap, intent-alignment]
review_loop_iteration: 0
context:
  - bmad-engine/src/gate.rs
  - bmad-ui/src/reglages.rs
  - bmad-engine/tests/gate.rs
  - bmad-ui/src/chat.rs
  - bmad-ui/src/main.rs
  - bmad-ui/src/rail.rs
  - bmad-core/src/wire.rs
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-multimodal-images/arch-epic-multimodal-images/arch-epic-multimodal-images.md
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-multimodal-images/ux-epic-multimodal-images/ux-epic-multimodal-images.md
  - _bmad-output/prototypes/bmad-studio-native/mockups/chat-image-attachment.html
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** REQ-04, INV-1, INV-2

**Problem:** Le gate capacité ne prouve que texte/outils ; `Verdict` n'a pas de champ `vision` et `bmad-ui` ne reçoit aucune preuve de vision, donc l'insertion d'image ne peut pas être conditionnée à une preuve (AD-38 : la métadonnée `image: true` n'est qu'une déclaration).

**Approach:** Ajouter un probe vision au corpus du gate (image à sujet connu, vérification par needle), enregistrer `vision: bool` au verdict aux côtés du verdict de conformité, et faire lire cette preuve par le composer : sans `vision: true`, la tentative d'insertion reste refusée avec la ligne muted E06.

## Boundaries & Constraints

**Always:** INV-1 (un seul writer — le gate n'écrit que via `ecrire_verdict`, à complétion ; aucun appel sans le geste `gate-capacite` / bouton « Évaluer le modèle ») ; INV-2 (jamais de faux vert — un verdict absent, illisible ou sans `vision: true` désactive l'insertion ; un champ `vision` manquant dans un ancien verdict se lit `false`) ; les probes texte/outils existants et les exit codes `0/1/2` du binaire `gate-capacite` sont inchangés.

**Never:** pas de parts multimodales dans `MessageWire` ni d'éditeur riche, de vignette, de ledger v2 ou de boutons d'insertion fonctionnels — c'est la story 4.2 (`after: [1]`) ; pas de juge LLM ni de retry ; pas de décision sur la vision à partir de `capabilities.image` ; pas de troisième entrée dans `tests[]` (le contrat carte S2 fige exactement 2 entrées — `vision` est un champ top-level du verdict).

**Décisions (Gilles, 2026-12-29) :** (1) probe vision = cercle rouge sur fond blanc, prompt demandant la couleur dominante, needles `rouge`/`red` insensibles à la casse ; (2) aucune surface d'insertion livrée par la 4.1 — seulement le câblage du booléen de preuve jusqu'au composer et la garde de la ligne muted ; (3) `vision: false` ne change pas le verdict de conformité (`conforme` peut coexister avec `vision: false`), mais l'insertion est alors désactivée/grisée comme pour un modèle non conforme : sans `vision: true`, pas d'insertion, ligne muted E06 sur tentative.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| REQ-04 | Modèle prouvé vision | Réponse probe vision contenant le needle | Verdict écrit avec `vision: true` | Aucune |
| REQ-04 | Modèle non vision | Réponse sans needle, ou endpoint HTTP ≠ 200 sur l'image | Verdict écrit avec `vision: false` ; le verdict de conformité est inchangé | L'échec du probe vision seul n'avorte pas l'évaluation |
| INV-2 | Déclaration sans preuve | Modèle déclarant `image: true` mais échouant au probe | `vision: false` au verdict, jamais `true` | Aucune |
| INV-2 | Ancien verdict sans champ | Fichier verdict pré-change lu par `parser_verdict` | Parse OK, `vision` lu `false` | Insertion désactivée |
| INV-1 | Échec transport des probes texte | Serveur éteint / coupe avant `[DONE]` | Aucun verdict écrit, précédent intact | Exit `1` du binaire, inchangé |
| REQ-04 | UI sans preuve | `vision: false` ou verdict absent, tentative de collage | Insertion désactivée, ligne muted E06 (`W_COLLAGE_MUTE`) | Aucune |

</frozen-after-approval>

## Code Map

- `bmad-engine/src/gate.rs` — `tour_unique` (ligne 309, client SSE appel-unique, `&RequeteGate`) ; `evaluer` (ligne 540, ordre : détection chemin → outil 3/3 → long-contexte → verdict) ; `needles_presents` (ligne 466, `contains` sensible à la casse) ; `Verdict`/`VerdictTest` (lignes 452–480, `tests[]` figé à 2 entrées) ; `charger_corpus` (ligne 187, pièces manquantes/corrompues ⇒ `ErreurGate`) ; `lancer_evaluation`/`ecrire_verdict` (écriture à complétion seulement).
- `bmad-core/src/wire.rs` — `MessageWire.content: String` (ligne 17) : **ne pas toucher** — le probe vision construit sa requête en `serde_json::Value` côté gate (parts `image_url` data-URL), sans refactor du wire partagé (4.2 / AD-37).
- `bmad-engine/tests/fixtures/gate-capacite/` — corpus versionné (`probes-outil.json`, `long-contexte.json`, `doc-long-contexte.txt`) ; aucun fixture image n'existe encore.
- `bmad-engine/tests/gate.rs` — 22 tests d'intégration sur stub SSE local (`stub`, comptage de requêtes) ; idiome à réutiliser pour le probe vision (le stub distingue la requête portant `image_url`).
- `bmad-ui/src/reglages.rs` — `parser_verdict`/`lire_verdict_file` (lignes 1501–1510, relecture directe du fichier) ; `EtatCarteGate.verdict` (ligne 1478) ; `verdict_test` (tests, construit des `Verdict` littéraux).
- `bmad-ui/src/main.rs` — relecture du verdict quand Réglages ouvert ou `modele` change (ligne ~2050) ; `chat_args` (ligne 2356) passe `(chat, modele, budget)` au rail.
- `bmad-ui/src/rail.rs` — `Couche::Chat` (ligne ~1165) appelle `peindre_chat(ui, rect, etat, &modele, actif, alpha, *budget, nav.focus)`.
- `bmad-ui/src/chat.rs` — `peindre_chat` (ligne 909) ; détection collage non-textuel (lignes 923–933) puis verdict muted (lignes ~1068–1076) ; `W_COLLAGE_MUTE` (ligne 56). Aucun contrôle d'insertion d'image n'existe encore.

## Tasks & Acceptance

**Execution:**
- [x] `bmad-engine/tests/fixtures/gate-capacite/probe-vision.json` + fixture image PNG — nouveau : prompt + needles du probe vision (cercle rouge sur fond blanc, prompt demandant la couleur dominante, needles `rouge`/`red` insensibles à la casse) ; le PNG est versionné, jamais généré à l'exécution.
- [x] `bmad-engine/src/gate.rs` — `charger_corpus` charge le probe vision + l'image (octets → data-URL) ; `CorpusGate` porte `probe_vision`. Pièce absente/corrompue ⇒ `ErreurGate`, comme les autres pièces.
- [x] `bmad-engine/src/gate.rs` — généraliser le transport : `tour_unique_json(url, cle, timeout_s, idle, &serde_json::Value)` porte la boucle SSE ; `tour_unique` ne fait que sérialiser le `RequeteGate` et déléguer. Comportement observable inchangé.
- [x] `bmad-engine/src/gate.rs` — `evaluer` exécute le probe vision **en dernier**, après outil + long-contexte ; `CauseEchec` du probe vision (dont HTTP ≠ 200) ⇒ `vision: false` + trace stderr, jamais d'avortement. Critère : au moins un needle (`rouge`/`red`) présent, insensible à la casse.
- [x] `bmad-engine/src/gate.rs` — `Verdict.vision: bool` avec `#[serde(default)]` (anciens fichiers ⇒ `false`) ; `tests[]` reste à exactement 2 entrées ; `verdict` (`conforme`/`non conforme`) ne dépend pas de `vision`.
- [x] `bmad-engine/tests/gate.rs` — stub distinguant la requête `image_url` : vision prouvée ⇒ `vision: true` ; réponse sans needle et HTTP 400 sur l'image ⇒ `vision: false` avec verdict de conformité inchangé ; ancien JSON sans `vision` ⇒ `false` ; corpus sans fixture vision ⇒ `ErreurGate`.
- [x] `bmad-ui/src/reglages.rs` — helper pur `vision_prouvee(Option<&Verdict>) -> bool` (vrai seulement si le champ est `true`) + tests unitaires (absent / `false` / `true`).
- [x] `bmad-ui/src/main.rs` + `bmad-ui/src/rail.rs` + `bmad-ui/src/chat.rs` — câbler `vision_prouvee` jusqu'à `peindre_chat` (booléen, pas le verdict entier) ; la surveillance collage qui arme `W_COLLAGE_MUTE` ne s'active que si la vision n'est pas prouvée. Mettre à jour les appels de tests de `peindre_chat`.

**Acceptance Criteria:**
- REQ-04: WHEN un modèle est évalué, the system shall envoyer une image à sujet connu et vérifier la réponse par needle.
- REQ-04: WHEN l'évaluation se termine, the system shall enregistrer `vision: true` ou `vision: false` aux côtés du verdict de conformité.
- REQ-04: IF le verdict du gate ne porte pas `vision: true`, THEN l'UI shall désactiver l'insertion d'image.
- INV-2: IF le modèle déclare `image: true` mais échoue au probe, THEN the system shall rester `vision: false`.
- INV-2: WHEN un verdict ancien sans champ `vision` est relu, the system shall le traiter comme non prouvé.
- INV-1: WHEN les probes texte/outils échouent en transport, the system shall ne produire aucun verdict (exit `1` inchangé).

## Implementation Notes

- Revue thorough : 4 lenses indépendantes (sessions Bionic) ; 8 correctifs patch appliqués par la session d'implémentation (gardes corpus, needle sur frontières de mot, filtre modèle au câblage, tests data-URL / round-trip `vision: true` / `collage_a_surveiller`). Triage complet au `## Review Triage Log`.
- Vérification visuelle (règle AGENTS) : `cargo run -p bmad-ui` lancé, capture fenêtre BMAStudio 1280×800 via helper stdio `/tmp/cu.sh` (le pont Bionic renvoie « Invalid URL » sur `screenshot_file_path`) — dashboard rendu, aucun écart ; le change UI est une garde booléenne sans nouvelle surface, donc pas de geste visuel d'insertion à prouver en 4.1. Capture : scratchpad `evidence-4.1-bmadstudio-lance.png` (2026-12-29).

## Plan Change Log

## Review Triage Log

Passe 1 (thorough, 2026-12-29) — 4 lenses, 22 findings : high 0, medium 5, low 9, false 8 (dont 3 doublons regroupés par racine commune). Vérifications propres : PNG fixture relu par PIL (256×256, fond blanc, cercle rouge centré) ; `gate-capacite` sans modèle en env propre ⇒ exit 2.

| Verdict | Finding (lens) | Route / evidence |
|---|---|---|
| medium | `nom_image` non validé : absolu ou `../` échappe au dossier corpus (blind, edge) | patch — `charger_corpus` doit rejeter chemin absolu / composant `..` |
| medium | `main.rs` : `gate.verdict` posé par `gate_rx` sans contrôle de modèle ; un verdict d'un autre modèle peut prouver la vision du modèle courant (edge) | patch — filtrer sur `verdict.modele == reglages.modele` avant `vision_prouvee` |
| medium | Aucun test `peindre_chat` avec `vision_prouvee: true` ; inversion de la garde passerait en vert (verification-gap, pre-verified) | patch — test headless apparié true/false sur la surveillance collage |
| medium | `base64_std` / data-URL jamais vérifiés : un encodeur cassé laisse les stubs répondre `ROUGE` (blind, verification-gap) | patch — test `charger_corpus` : payload décodé == octets du fixture |
| medium | Sérialisation `vision: true` vers le fichier jamais épinglée (round-trip existant en `false` seulement) (verification-gap) | patch — test écriture `vision: true` → relecture `parser_verdict`/`lire_verdict_file` |
| low | Needles non-chaîne silencieusement droppés par `filter_map` (blind, edge) | patch — rejeter toute entrée non-chaîne/vide |
| low | PNG validé sur 4 octets magiques seulement : fichier tronqué accepté puis envoyé (blind, edge) | patch — exiger la fin IEND du chunk PNG |
| low | Needle en sous-chaîne : `red` dans `predicted` prouve à tort (blind, edge) | patch — appariement sur frontières de mot, insensible à la casse |
| low | Fausse positive par devinette sans voir l'image (blind) | rejeté — inhérent au probe par needle accepté en décision 1 ; le prompt exige un seul mot ; un contrôle négatif n'est pas un correctif trivial |
| low | Erreurs `prouver_vision` hors HTTP 400 (timeout, SSE) non testées (blind) | rejeté — même bras `Err(_) => false` exercé par le test HTTP 400 |
| low | `tour_unique_json` sans test direct (blind) | rejeté — exercé intégralement par les 3 tests vision ; le mapping `to_value` est couvert par l'usage |
| low | Fixture PNG binaire non décodée par un test (blind, intent) | rejeté — vérifié manuellement (PIL) ; le test data-URL épinglé ci-dessus couvre l'encodage |
| low | Aucun test e2e modèle réel / fil `main→rail→chat` (intent) | rejeté — idiome stub du gate établi ; la preuve sur modèle réel relève de la vérification manuelle, pas d'un test unitaire |
| low | Tests corpus incomplets (PNG absent/non-PNG) (blind) | patch — couverts par les tests ajoutés avec les gardes corpus |
| false | `to_value` échoué mappé `ServeurEteint` serait trompeur (edge) | rejeté — `RequeteGate` ne contient que String/Vec/bool : la sérialisation ne peut pas échouer en pratique |
| false | Autres chemins de collage d'image non gardés (blind) | rejeté — un seul site de détection collage existe (`peindre_chat`) |
| false | Pas d'affordance d'insertion grisée (intent) | rejeté — exclu par la décision 2 (aucune surface en 4.1) |
| false | Exit codes non re-vérifiés avec le probe vision (intent) | rejeté — vérifié manuellement : `--aide` ⇒ 0, sans modèle ⇒ 2, binaire inchangé |
| false | `vision: false` masquerait un modèle non conforme (intent) | rejeté — le diff garde `conforme` indépendant de `vision`, comme la décision 3 |

## Design Notes

- **Pourquoi `vision` hors de `tests[]`** : le contrat S2 (`chemin_natif_verdict_conforme` asserte `tests.len() == 2`, `mapper_carte`/`subline_carte` lisent `tests`) est figé ; le ticket exige `vision: bool` « aux côtés du verdict de conformité », pas un troisième test.
- **Pourquoi le probe vision est dernier et avale son propre `CauseEchec`** : un endpoint texte seul répond typiquement HTTP 400 à une part `image_url` — c'est la preuve d'absence de vision, pas une panne du gate. L'avaler en `vision: false` (après les probes texte, qui eux gardent la sémantique `?` / aucun verdict) fait que « un modèle non vision échoue et le verdict le dit » tient, au lieu d'un exit `1` sans verdict.
- **Pourquoi pas de refactor de `MessageWire`** : `content: String` est partagé par chat, ledger et compactage ; le convertir en string-or-parts serait le travail de la 4.2 (REQ-03 : texte seul byte-identique). Le gate seul a besoin de parts, pour une seule requête — un `serde_json::Value` local y suffit, et `tour_unique_json` évite de dupliquer la boucle SSE.
- **Pourquoi la surveillance collage est gardée par la preuve** : aujourd'hui toute tentative de collage non-textuel arme `W_COLLAGE_MUTE` (« le modèle local est texte pour l'instant »). Avec une preuve de vision, cette affirmation est fausse ; la 4.2 remplacera le `TextEdit` par l'éditeur riche. En attendant, sans preuve la ligne muted reste le refus honnête contractuel.

## Verification

**Commands:**
- `cargo test -p bmad-engine --test gate` -- expected: tous les tests passent, dont les nouveaux tests vision (prouvé / non prouvé / HTTP 400 / ancien verdict / corpus incomplet).
- `cargo test -p bmad-ui` -- expected: tests `vision_prouvee`, `lire_verdict_file`, `peindre_chat` passent.
- `cargo test --workspace` -- expected: suite complète verte (aucune régression texte/outils, wire inchangé).
- `cargo run -p bmad-engine --bin gate-capacite -- --aide` -- expected: exit `0`, aide inchangée ; un appel sans modèle reste exit `2`.