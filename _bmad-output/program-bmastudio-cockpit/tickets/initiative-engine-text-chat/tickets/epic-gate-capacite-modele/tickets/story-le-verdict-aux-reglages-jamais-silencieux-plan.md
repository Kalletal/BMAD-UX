---
title: 'Le verdict aux Réglages, jamais une configuration silencieusement inapte'
type: feature
ticket: 2
created: '2026-12-22'
status: done
baseline_revision: c3a15b66b7136d019931fd1751417dff7d8ae04b
route: full
route_source: auto
risk: low
review: thorough
review_source: pinned
lenses_ran: [blind-hunter, edge-case-hunter, verification-gap, intent-alignment]
review_loop_iteration: 0
context:
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/arch-epic-chat-moteur-texte/arch-epic-chat-moteur-texte.md
  - _bmad-output/solution-design-bmastudio-cockpit/sally-brief-connexion-inference.md
  - _bmad-output/prototypes/bmad-studio/DESIGN.md
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E07-REQ-04, E07-REQ-06 · INV-1, INV-2 (okrs : aucun)

**Problem:** Le verdict du gate (S1) vit sur disque (`_bmad-output/gate-capacite/<modele-slug>.json`) mais rien ne l'affiche : Gilles ne peut pas savoir d'un coup d'œil si son modèle tient un skill BMAD — un modèle non évalué ou non conforme est utilisé comme si de rien n'était (risque produit « configuration silencieusement inapte »).

**Approach:** Carte gate dans l'onglet « Serveur d'inférence » au vocabulaire des dots figé — vert « Conforme », rouge « Non conforme », FAINT « Jamais testé » — lisant le fichier verdict du modèle courant. Le bouton unique « Évaluer le modèle » (SEUL geste consommant des tokens, INV-1) lance le harnais S1 en process via une nouvelle entrée `lancer_evaluation` de `bmad-engine` (thread + runtime tokio TENUS PAR LE MOTEUR, canal std typé, réveil `request_repaint` — idiome ping), la config venant de l'`EtatReglages` EN MÉMOIRE (décision S1 : aucun lecteur de config dans l'UI), verdict persisté à complétion (INV-3).

## Boundaries & Constraints

**Always:** INV-1 (zéro appel modèle hors clic sur le bouton ; rien d'automatique ni de périodique ; bouton désactivé + garde pendant l'évaluation) · INV-2 (« Conforme » ⇔ le fichier porte exactement `verdict: "conforme"` ; absent/illisible/inconnu ⇒ FAINT « Jamais testé » — jamais de faux vert ; un échec est signalé, jamais masqué) · INV-3 (verdict écrasé à complétion via `ecrire_verdict` existant ; filesystem = base de données, relecture directe) · contrat FIGÉ Réglages hérité SANS régression (ping 3 états, liste vérifiée, persistance — `peindre_ligne_action`/`peindre_section_modeles`/`serialiser`/`parser` intacts) · vocabulaire dots + wording chaud réutilisés tels quels (`peindre_dot_busy`, tokens GREEN/RED/FAINT, « Test en cours… ») · AD-1/AD-2 (runtime tokio dans engine ; `bmad-ui` synchrone, mpsc std typé, jamais de serde dans le flux).

**Never:** quatrième état de verdict, token ni couleur neuve · évaluation automatique/périodique (INV-1) · lecteur de fichier config dans l'UI (le bouton lit l'`EtatReglages` en mémoire — décision S1) · toucher le chat/transport E06 (`tour()`, ledger, `Moteur`, `EngineCommand`/`EngineEvent`) — l'entrée gate est à côté, pas dans le Moteur · sémantique du binaire S1 `gate-capacite` (même harnais, mêmes exit codes ; seul le helper de résolution corpus est partagé) · multimodal/probes vision (AD-8) · historique de verdicts (le dernier fait foi) · saisie libre d'un nom de modèle (la carte suit le choix vérifié des Réglages).

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| E07-REQ-06 | Carte — verdict conforme | Fichier `<slug>.json` du `modele` courant avec `verdict:"conforme"` | Dot VERT + « Conforme » + subline FAINT (date · chemin évalué) | — |
| E07-REQ-06 | Carte — verdict non conforme | `verdict:"non conforme"` | Dot ROUGE + « Non conforme » + subline citant le(s) test(s) échoué(s) en mots | — |
| E07-REQ-06 | Jamais testé par défaut | Pas de fichier / JSON illisible / `verdict` inconnu / `modele` vide | FAINT « Jamais testé » (INV-2 : jamais de faux vert ; `modele` vide → bouton désactivé + note honnête) | Relecture directe chaque frame couche ouverte — fichier corrompu = pas de verdict, jamais vert |
| E07-REQ-04 | Geste explicite | Clic « Évaluer le modèle », `modele` résolu, aucune éval en cours | Une série d'appels du harnais S1 ; bouton désactivé + accent pulsé « Test en cours… » ; verdict affiché au terme et ÉCRIT sur disque | — |
| E07-REQ-04 | Deuxième clic EnCours | Clic pendant l'évaluation | Ignoré (garde structurelle idiome ping) — zéro appel supplémentaire (INV-1) | — |
| INV-1 | Aucun geste | App lancée, onglet ouvert, zéro clic | Zéro POST serveur ; carte au verdict existant ou FAINT ; rien n'écrit | Structurel : aucun chemin automatique n'existe |
| INV-2 | Échec transport en cours d'évaluation | Serveur éteint / timeout / HTTP ≠ 200 | Cause typée citable visible (wording chaud, nouvelle tentative = nouveau geste) ; AUCUN verdict écrit ; verdict précédent fait foi (« dernier fait foi ») | Erreur corpus / écriture disque : cause citée honnêtement, rien d'inventé |
| régression | Ping + persistance hérités | Flux « Tester la connexion », édition champs, redémarrage | Trois états serveur + Réessayer + persistance inchangés (captures démo) | — |

</frozen-after-approval>

## Code Map

- `bmad-engine/src/gate.rs` -- harnais S1 existant (INTACT dans sa logique) : `evaluer`, `charger_corpus`, `ecrire_verdict`, `chemin_verdict`, `slug_modele`, `Verdict` (dérive `Deserialize` — réutilisé côté UI). Y AJOUTER : `EchecEvaluation` (enum typé `Transport(CauseEchec)` / `Corpus(ErreurGate)` / `Ecriture(std::io::Error)` + message citable), `corpus_defaut()` (résolution cwd d'abord puis `CARGO_MANIFEST_DIR` — courante du binaire, déplacée ici), `lancer_evaluation(config: &ConfigGate, corpus: Option<PathBuf>, racine: PathBuf) -> std::sync::mpsc::Receiver<Result<Verdict, EchecEvaluation>>` : thread std + runtime tokio current-thread (AD-2), `charger_corpus` → `evaluer` → `ecrire_verdict(racine)` à complétion seulement.
- `bmad-engine/src/bin/gate-capacite.rs` -- résolution corpus via `corpus_defaut()` partagée (suppression du bloc inline L128-137) ; comportement et exit codes inchangés.
- `bmad-engine/tests/gate.rs` -- matrice stub existante (idiome `stub`/`frames_sse`, 16 tests) : AJOUTER la matrice de `lancer_evaluation` (Ok → verdict reçu par canal + fichier écrit sous `<racine>` temporaire ; échec transport → `Err`, fichier précédent intact octet pour octet ; corpus invalide → `Err(Corpus)`, rien écrit ; re-run → écrasement).
- `bmad-ui/src/reglages.rs` -- module de l'onglet (contrat figé) : `EtatReglages` (champs persistés), `peindre_corps_serveur` → `peindre_champs_serveur` (colonne gauche ; `peindre_section_modeles` en bout), `Gestes {clic_ping, fermer}`, helpers peinture réutilisables (`galley`, `peindre_dot_busy`, `peindre_label_statut`, boutons accent 8 px), constantes tokens `super::{ACCENT,GREEN,RED,FAINT,MUTED,TEXT,PANEL,SOFT,P2,LINE}`. Y AJOUTER la carte gate (sémantique pure + peinture + gestes + tests).
- `bmad-ui/src/rail.rs` -- `GestesPile` (L892) + branch `Couche::Reglages` (L1379) propageant `clic_ping`/`fermer` : ajouter `clic_evaluer` ; test clic synthétique sur l'idiome `clic_x_referme_la_couche_reglages` (L1911, frame de chauffe + `Event::PointerButton`).
- `bmad-ui/src/main.rs` -- shell : champs app `ping`/`ping_tx`/`ping_rx` (L459-467) = idiome à miroir pour `gate`/`gate_rx` ; pompage rx + invalidation + repaint EnCours (L692-724) ; dispatch `gestes.clic_ping` (L905) ; `racine_projet` champ app (L684) ; `cle_config` (L745) = miroir pour construire un `ConfigGate`.
- `bmad-ui/src/ping.rs` -- RÉFÉRENCE d'idiome uniquement (garde EnCours, thread par clic, `request_repaint`, wordings constants testées) ; INTACT.
- arch-epic-chat-moteur-texte.md -- contrat : table « Gate capacité — contrat » (affichage Réglages + bouton explicite), AD-7 ; sally-brief -- vocabulaire dots figé ; DESIGN.md -- `status-presence-dot` (work pulsé accent / free green / away faint), accent = live/actionnable.

## Tasks & Acceptance

**Execution:**
- [x] `bmad-engine/src/gate.rs` -- ajouter `EchecEvaluation`, `corpus_defaut()`, `lancer_evaluation` (thread + runtime, canal typé, écriture verdict à complétion seulement) -- AD-2 : le runtime vit dans engine, l'UI reste synchrone.
- [x] `bmad-engine/src/bin/gate-capacite.rs` -- consommer `corpus_defaut()` (une seule source de résolution) -- exit codes et stderr inchangés.
- [x] `bmad-engine/tests/gate.rs` -- matrice stub `lancer_evaluation` : succès (canal + fichier), échec transport (rien écrit, fichier intact), corpus invalide, écrasement re-run -- toute la matrice I/O côté harnais.
- [x] `bmad-ui/src/reglages.rs` -- `EtatCarteGate` (en_cours, verdict, modele_suivi, erreur) + `lire_verdict_file` (parse pur + wrapper fs fin) + mapping 3 états pur + peinture de la carte sous la section modèles (micro-label, dot figé, subline, bouton « Évaluer le modèle », pulsation EnCours, ligne d'échec) + `Gestes.clic_evaluer` + rect du bouton pour le hit-test (miroir peint `rect_bouton` — la peinture est en flux, pas de géométrie pure possible comme `rect_fermer`) + tests purs -- E07-REQ-04/06, INV-2.
- [x] `bmad-ui/src/rail.rs` + `bmad-ui/src/main.rs` -- propagation `clic_evaluer` ; champs app + pompage canal (verdict appliqué, erreur affichée, repaint EnCours) + relecture fichier au changement de `modele` et chaque frame couche ouverte + dispatch : construire `ConfigGate` depuis l'`EtatReglages` en mémoire et appeler `lancer_evaluation(config, None, racine_projet)` -- geste câblé de bout en bout.
- [x] vérification build -- `cargo test --workspace` + `cargo build --workspace` (zéro warning) ; démo build réel + captures des trois états + pulsation + non-régression ping (règle visuelle AGENTS.md), preuves dans `evidence-e07-req04-06-carte-gate/`.

**Acceptance Criteria:**
- E07-REQ-04: WHEN « Évaluer le modèle » est actionné avec un modèle résolu et aucune évaluation en cours, THEN le système lance UNE série d'appels du harnais S1, désactive le bouton avec l'accent pulsé « Test en cours… », et affiche + persiste le verdict au terme.
- E07-REQ-04: WHEN une évaluation tourne, THEN un second clic ne lance RIEN (zéro appel modèle supplémentaire — garde testée).
- E07-REQ-06: WHEN la carte s'affiche, THEN elle porte exactement vert « Conforme », rouge « Non conforme » ou FAINT « Jamais testé » — aucun quatrième état, jamais de vert sans `verdict:"conforme"` exact au fichier du modèle.
- INV-1: WHEN aucune évaluation n'est lancée (boot, onglet ouvert, navigation), THEN zéro appel modèle n'est émis (structurel + test compteur stub).
- INV-2: WHEN l'évaluation échoue en transport, THEN la cause typée citable est affichée, aucun verdict n'est écrit, et le verdict précédent reste affiché tel quel.
- Global: WHEN `cargo test --workspace` et `cargo build --workspace` tournent, THEN verts (177 existants + nouveaux) / zéro warning, contrat Réglages figé sans régression.

## Implementation Notes

- 2026-12-22 (implémentation) : `rect` du bouton exposé comme miroir peint `EtatCarteGate.rect_bouton` (state UI transitoire) plutôt que fonction pure — la carte vit en flux sous la section modèles, sans géométrie fixe exploitable comme `rect_fermer` ; le test clic rail en tire le rect après frame de chauffe (même idiome `clic_x_referme_la_couche_reglages`).
- 2026-12-22 (implémentation) : échec de construction du runtime tokio mappé sur `EchecEvaluation::Transport(CauseEchec::ErreurFlux{code:"runtime_indisponible"})` — cas environnemental hors des trois cas nommés de la matrice, cité honnêtement plutôt que paniqué ; cas quasi impossible (runtime current-thread).
- 2026-12-22 (démo) : route pointeur `click` du MCP cassée dans la session (« Invalid URL », input portal seul) — clic réel exercé par `drag` 1 px (press+release) ; détails dans NOTES.md des preuves. Une ancienne instance de l'app (pid 43364, binaire antérieur) tournait en parallèle — non touchée.
- 2026-12-22 (post-build, demande Gilles) : phrase d'explication ajoutée sous le micro-label « GATE CAPACITÉ DU MODÈLE » — une phrase factuelle (« Vérifie que le modèle sélectionné tient un skill BMAD : trois sondes outil et un long contexte, jugés par critères déterministes. », MUTED 10,5 px) ; rendu vérifié au build réel, capture `07-explication-carte-gate.png` dans evidence-e07-req04-06-carte-gate/ ; 190 tests verts, 0 warning.

## Plan Change Log

## Review Triage Log

### Revue « thorough » 2026-12-22 — 4 lentilles en sessions Bionic indépendantes (blind-hunter `4bc0e653`, edge-case-hunter `1870d45c`, verification-gap `3ea7efbc`, intent-alignment `b43c3904` ; projet BMAD-UX, modèle par défaut Qwen4-35B-A3B ; diff `/tmp/bmad-e07-s2-change.diff` 77,3 Ko depuis `c3a15b6`)

**Findings patchés (3 entrées, traitées par re-mobilisation de l'implémenteur `96c0fd19`) :**

- **P1 — la branche `EchecEvaluation::Ecriture` n'est couverte par aucun test** (membres : blind-hunter B3 + verification-gap VG1, gap pré-vérifié) — `medium`, vrai : la matrice gelée nomme « écriture disque : cause citée honnêtement » dans la colonne Error Handling d'INV-2, et la branche expédier `Err(Ecriture)` après `ecrire_verdict` échoué existe dans le code livré — or aucune sabotage de racine ne force l'échec d'écriture ; une régression qui avalerait l'erreur (`Err(_) => Ok(verdict)`) laisserait les 5 tests existants verts tout en peignant un vert transitoire sur un verdict non persisté (le faux-vert que l'histoire combat). Route : **patch** — un test stub dans la matrice `lancer_evaluation` existante (sabotage `<racine>/_bmad-output` en fichier régulier → `create_dir_all` échoue), assertion `Err(Ecriture)` citable + aucun fichier.
- **P2 — `gate.erreur` survit à un changement de `modele`** (membres : blind-hunter B10 + edge-case-hunter EC3) — `low`, vrai : échec sur le modèle A puis sélection de B → la ligne « Évaluation échouée — … » (attribuée à A) s'affiche côte à côte avec le verdict fraîchement relu de B ; idem après un run CLI externe écrit pendant qu'un échec s'affiche (variante exotique B10). Harm nommé : affichage contradictoire dans une UI dont le contrat est l'honnêteté du statut. Route : **patch** — effacer `gate.erreur` quand la relecture fraîcheur est déclenchée par un changement de `modele` (une ligne dans le bloc fraîcheur de `main.rs`).
- **P3 — NOTES.md item 1 décrit mal `log-run-1-inv1-silencieux.txt`** (membre : blind-hunter B6) — `low`, vrai : le fichier consigné fait 16 lignes (watchers + progression du harnais du clic documenté à l'item 4), alors que l'item 1 annonce « 5 lignes de watchers uniquement » — la preuve INV-1 boot-silencieux et le run gesture-porté sont cohérents ensemble mais la description se contredit. Route : **patch** — reformuler l'item 1 (portion de boot muette ; lignes harnais = geste explicite documenté, cf. item 4).

**Différé (1 entrée → deferred-work.md) :**

- **D1 — newline final absent en fin de fichier** (membres : blind-hunter B5 + verification-gap « Other findings ») — `low`, pré-existant : `gate.rs` et `reglages.rs` se terminaient déjà sans newline au baseline `c3a15b6` (dernier octet `}` vérifié par `git show`) ; ce changement append du code sans introduire l'absence ; cosmétique, zéro impact build/test. Les artefacts markdown neufs (plan, NOTES.md) partagent le défaut. Route : **defer**.

**Findings rejetés sur réfutation (`false`) — un par finding :**

- **B1/EC1 — `try_recv().ok()` avale `Disconnected` → carte bloquée EnCours** : faux — aucun chemin de panique démontré : `charger_corpus` refuse la liste de probes vide avant `evaluer` (gate.rs « sans tableau probes non vide »), toutes les branches d'échec de `evaluer` retournent `Result` (matrice S1 testée, revue thorough 5c9adca) ; le pompage miroir exactement l'idiome ping gelé par le plan (`while let Ok` du ping avale aussi `Disconnected`, pré-existant E05) ; un handler garderait un état non démontré atteignable.
- **EC2 — `JoinHandle` jeté, pas de garde anti-panique** : faux — même réfutation que B1 (pas de chemin de panique démontré) ; le garde demandé protège un état non démontré.
- **B2/EC4 — pas de snapshot modèle/config pendant l'évaluation (loopback ping absent)** : faux — la carte suit le `modele` courant par relecture fraîcheur chaque frame couche ouverte (la couche est ouverte pendant l'éval) : un changement de `modele` en vol est corrigé dans la même frame (verdict du nouveau slug, sinon FAINT) ; l'édition url/clé laisse le verdict persisté par slug du modèle — « le dernier fait foi » (INV-2 gouverne l'égalité vert↔fichier, pas l'attribution serveur ; le modèle de verdict par slug précède ce changement).
- **B4 — échec de construction du runtime mappé sur `Transport(ErreurFlux runtime_indisponible)`** : faux — décision documentée dans les Implementation Notes du plan (« cas environnemental hors des trois cas nommés, cité honnêtement plutôt que paniqué ») ; message honnête et citable ; le plan interdit un quatrième cas `EchecEvaluation` ; cas quasi impossible (runtime current-thread).
- **B7 — copie dupliquée du fichier verdict (racine vs evidence)** : faux — idiome artefact d'evidence figé (« idiome evidence-e05-* ») : la copie est un instantané de preuve immuable, le fichier `_bmad-output/gate-capacite/` reste la source unique.
- **B8 — timestamp ISO brut dans la subline Conforme** : faux — wording figé par les Design Notes du plan (« évalué le {date} · chemin {chemin} » avec la date du fichier) ; formatter exigerait un crate de date que le repo évite volontairement (idiome `date_locale_iso` « zéro crate de date »).
- **B9 — lecture disque synchrone chaque frame côté UI** : faux — décision gelée par le plan (« fichier ~300 o — coût négligeable devant la frame egui », INV-3 « relecture directe » à la lettre) ; filesystem local, coût µs.
- **B11 — `corpus_defaut()` fragile au cwd, corpus UI non explicable** : faux — déplacement à l'identique de la résolution inline pré-existante du binaire (le plan exigeait la source unique, comportement inchangé) ; les deux branches tombent sur le même corpus fixtures versionné ; `None` côté UI est figé par le plan ; pas de corpus utilisateur par conception S1.
- **B12 — `corpus_defaut_chargeable` asserte `probes.len() == 3`** : faux — idiome de test pré-existant identique (tests/gate.rs:500 `assert_eq!(corpus.probes.len(), 3, "la campagne, c'est 3/3 probes")`) ; un changement de fixtures est un événement repo délibéré qui met les tests à jour.
- **B13 — garde `modele` vide absente côté engine** : faux — l'unique appelant du repo est le dispatch gardé (bouton désactivé + garde structurelle) ; API interne engine non publiée, contrat documenté (« L'UNIQUE geste qui lance une évaluation depuis l'UI ») ; aucun consommateur atteignant le slug vide.
- **B14 — `rect_bouton` `pub` écrit à chaque peinture** : faux — idiome « rect exposé pour le test » pré-existant dans le même module (`rect_fermer` .xbtn, doc « exposé pour le test ») ; sanctionné par les Implementation Notes du plan (déviation assumée : peinture en flux, pas de géométrie pure comme `rect_fermer`).
- **IA2 — preuve INV-1 pointant un test absent du diff** : faux — vérifié dans le repo : `inv1_zero_appel_sans_geste` existe bien à `bmad-engine/tests/gate.rs:314` (test pré-existant S1, compteur stub = 0) ; il a tourné dans les 189 tests verts.
- **IA3 — garde dispatch `!en_cours` non testée** : faux — défense redondante : le test rail prouve que le geste n'est pas émis bouton désactivé, et `en_cours` ne devient vrai que via le dispatch lui-même (traçage) — rien d'autre ne peut la mettre dans cet état.
- **IA4 — « accent pulsé » implémenté en dot busy pulsé + bouton éteint** : faux — lecture défendable gelée par les Design Notes (« `peindre_dot_busy` réutilisé tel quel — même vocabulaire visuel que le ping EnCours ; bouton accent désactivé en `ACCENT.gamma_multiply(0.40)` »).
- **IA5 — le changeset mute des données live (date du verdict + copie evidence)** : faux — artefact légitime du run de démo réel (« dernier fait foi », consigné par l'implémenteur) + idiome evidence ; descriptif, pas un défaut.
- **IA6 — ligne régression prouvée par captures seulement** : faux — la matrice elle-même prescrivait « captures démo » comme preuve attendue ; les fonctions gelées (`peindre_ligne_action`/`serialiser`/`parser`…) n'ont aucun hunk et restent couvertes par les tests existants (189 verts).
- **IA1 — câblage shell (pompage/relecture/dispatch) sans test dans le diff** : faux en tant que défaut — le plan délègue explicitement la surface composée à la règle visuelle AGENTS.md (« toute la matrice I/O côté harnais », gestes prouvés par captures) ; le repo n'a pas de harnais pour `update()` ; les pièces pures sont toutes testées. Descriptif, conformément au mandat de la lentille.
- **VG « Other findings » — bloc fraîcheur sans test automatisé** : faux — la lentille elle-même ne l'a pas filed comme gap (glue UI sans harnais, pièces pures testées, preuve démo `06-redemarrage` + logs).

**Verdicts : 0 high / 1 medium / 2 low patchés / 1 low différé / 17 false rejetés sur réfutation / 0 maybe-false.** Aucune boucle : pas d'`intent_gap` ni de `bad_plan` — les patches sont auto-corrigés, le différé part dans deferred-work.md.

## Design Notes

- **Carte sous la section modèles, colonne gauche** : le verdict porte SUR le modèle configuré — la carte suit donc « MODÈLE PAR DÉFAUT POUR L'APP » (séparateur + micro-label « GATE CAPACITÉ DU MODÈLE », vocabulaire micro existant). Le panneau droit explicatif et la ligne web restent intacts ; l'onglet MCP n'a rien.
- **`lancer_evaluation` vit dans engine, pas dans l'UI** : AD-2 — `bmad-ui` reste synchrone ; le helper spawn un thread possédant son runtime current-thread, fait `charger_corpus` → `evaluer` → `ecrire_verdict(racine)` SEULEMENT à complétion, et envoie le résultat typé par canal std. L'UI pompe le canal chaque frame + `request_repaint` à la réception (idiome ping/wake). Le binaire S1 garde SON geste (même harnais importé) ; les deux entrées partagent `corpus_defaut()`.
- **Aucun lecteur de config côté UI** : décision S1 consignée — le dispatch construit `ConfigGate { url, cle_api: cle, timeout_s, modele }` depuis l'`EtatReglages` EN MÉMOIRE (miroir de `cle_config`). Zéro nouveau parser dans `bmad-ui`.
- **Fraîcheur du verdict** : relecture de `<racine>/_bmad-output/gate-capacite/<slug>.json` chaque frame où la couche Réglages est ouverte + au changement de `modele` (fichier ~300 o — coût négligeable devant la frame egui ; « relecture directe » d'INV-3 à la lettre ; un run CLI externe pendant que l'app est ouverte se réaffiche sans geste). JSON illisible ou `verdict` inconnu ⇒ pas de verdict ⇒ FAINT — le mapping pur ne colore vert que sur égalité exacte.
- **`modele` vide** : bouton désactivé + subline honnête (« choisis un modèle dans la liste vérifiée ») — jamais d'évaluation aveugle (même principe que l'exit 2 du binaire). Pas de quatrième état : le dot reste FAINT « Jamais testé ».
- **Wording figé réutilisé, micro-passe Sally non bloquée** : labels « Conforme » / « Non conforme » / « Jamais testé » / « Test en cours… » tels quels (story + ping) ; sublines factuelles (« évalué le {date} · chemin {chemin} » ; non conforme cite les tests échoués EN MOTS — les glyphes ✓/✗ tombent en tofu dans la police embarquée, précédent `rect_fermer`/tag « Vérifié ») ; échec : « Évaluation échouée — {cause citable}. Aucun verdict écrit ; le verdict précédent fait foi. » + le même bouton redevient le geste de nouvelle tentative.
- **Pulsation** : `peindre_dot_busy` (phase au mur) réutilisé tel quel — même vocabulaire visuel que le ping EnCours ; bouton accent désactivé en `ACCENT.gamma_multiply(0.40)` comme « Tester la connexion ».

## Verification

**Commands:**
- `cargo test --workspace` -- expected: 177 existants + nouveaux verts (matrice lancer_evaluation + mapping/tests reglages + test clic rail), 0 échec.
- `cargo build --workspace` -- expected: zéro warning.

**Manual checks (démo build réel — règle visuelle AGENTS.md) :**
- Lancer l'app depuis la racine du workspace (`cargo run -p bmad-ui`), ouvrir Réglages → onglet « Serveur d'inférence » : carte FAINT « Jamais testé » (fichier verdict écarté provisoirement) — capture.
- Fichier `non conforme` écrit à la main pour le slug (input documenté de la matrice) → rouge « Non conforme » — capture ; puis restauration.
- Clic « Évaluer le modèle » contre le LM Studio réel de Gilles (`qwen4-35b-a3b`) → capture pulsée « Test en cours… » + bouton désactivé PENDANT le run (~10 s, stderr de l'app trace la progression du harnais), puis vert « Conforme » au terme + fichier verdict écrasé inspectable — captures ; re-run = écrasement propre.
- INV-1 : app lancée, onglet ouvert, zéro clic → aucun POST (stderr muet, aucun fichier écrit) ; garde double-clic prouvée par test stub.
- Non-régression : « Tester la connexion » → Connecté (dot vert + latence), serveur éteint → Injoignable + Réessayer ; persistance champ `modele` au redémarrage — captures.
- Preuves consignées dans `_bmad-output/program-bmastudio-cockpit/evidence-e07-req04-06-carte-gate/` (captures numérotées + NOTES.md, idiome evidence-e05-*).
