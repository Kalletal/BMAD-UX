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

## Revues par sous-agents : sessions Bionic indépendantes (correction Gilles, 2026-12-21)

Quand un workflow BMad (`bmad-build` step-04, `bmad-code-review`, …) exige des reviewers/lenses
**indépendants**, les lancer comme sessions Bionic indépendantes — `session_control.create_session`
(pour ce projet, modèle par défaut de l'appareil, sans `--model`) puis
`introspection.wait_for_session` et `introspection.read_session`. **Ne jamais prétendre « ce harnais
n'a pas d'outil de sous-agent » ni halter avec un prompt autonome destiné à un humain externe** :
le garde-fou « accord explicite » du skill session-control est satisfait par un workflow BMad approuvé
+ cette règle. Règle complète et historique des occurrences : basic-memory
`main/regle-revue-code-sous-agents-bionic` — la chercher avant tout halt de ce genre.

## Input MCP computer-use-linux — recette définitive (preuve E12 S3, décision Gilles 2026-12-26)

Gilles a tranché : le MCP fonctionne, c'est l'usage qui était faux. Recette prouvée bout en
bout (captures 51→65 de `_bmad-output/evidence-e12-s3-seuil-outils/` ; détail : basic-memory
`main/recette-input-mcp-computer-use-linux`) :

1. **Via le pont Bionic** : captures **png → `screenshot_file_path`** uniquement (`click`,
   `jpeg`, images inline renvoient « Invalid URL » — bug du pont, pas de l'outil).
   Clavier `press_key`/`type_text`, `activate_window`, `list_windows`, `get_app_state` : OK via pont.
2. **Souris** : helper stdio persistant `/tmp/cu-helper.py` + `/tmp/cu.sh <tool> '<json>'`
   (serveur natif direct, pas le pont) ; clic = `click` avec `window_id`, `x`, `y`,
   `relative:true` (pixels natifs de la capture fenêtre).
3. **Consentement pointer** (1re session par processus serveur) : dialog « Bureau à distance »
   opéré au clavier portail : `Space` (switch), `Tab`×3 (focus « Partager », vérifié par le
   feedback « Focused element »), `Enter`. Jamais Enter avant « Partager » (Annuler referme).
4. **Ne pas utiliser `ydotool mousemove -a`** : le device virtuel n'a pas d'axe ABS
   (`EV=7` = SYN|KEY|REL) → no-op par conception, pas une panne.
5. **ydotool `type` est ÉCartÉ pour le texte** : il interprète les keycodes selon le layout AZERTY
   actif (`2`→`é`, `*`→`8`, probes captures 118/119 d'evidence E12 S3) — tout texte avec chiffres ou
   symboles serait corrompu. Texte = `type_text` du helper (layout-indépendant), avec vérification
   d'envoi au ledger (`message role=user`, tour, contenu exact) après chaque geste.
6. **Échecs « clavier » antérieurs** : souvent fenêtre périmée (window_id mort → « No window
   matched ») ou focus raté, pas une expiration de consentement ; le consentement pointer est par
   processus serveur et durable. En cas de doute : re-`list_windows`, recibler, re-prober.

## Artefacts temporaires : hors `/tmp` système (règle anti-prompts, 2026-12-27)

Constat : l'accord d'écriture demandé par Bionic est **par session** et ne vise que les
chemins hors espace de travail — les fichiers `/tmp` déjà approuvés réapparaissent ensuite
en **lecture seule** (`can-write: false`) dans les sessions suivantes, ce qui oblige à
revalider à chaque build. Le contrôle vient de l'app Bionic, pas de Linux : `/tmp` est déjà
accessible en écriture (`drwxrwxrwt`, fichiers `gilles:gilles`), changer propriétaire ou
groupe n'y change rien, et aucun réglage global « toujours autoriser » n'existe dans
`settings.json`.

Règle pour tous les skills et workflows BMAD de ce repo :

1. **Temporaires de session** (diffs de revue, sorties de tests, probes, captures
   intermédiaires) : les écrire dans le **scratchpad de session** (`get_scratchpad_folder`),
   jamais dans `/tmp` système.
2. **Artefacts à conserver** (diffs de slice, preuves, rapports) : `_bmad-output/` du repo —
   l'espace de travail est approuvé par définition ; transit éphémère dans
   `_bmad-output/.tmp-build/` (ignoré par git) si nécessaire.
3. Pour ramener un fichier du scratchpad vers le repo : `deliver_file_to_user`.
4. Exception : les helpers persistants déjà posés (`/tmp/cu-helper.py`, `/tmp/cu.sh`) se
   réutilisent tels quels ; ne les réécrire que si nécessaire — le prompt unique est alors
   inévitable.
## Surfaces applicatives : mockups et descriptions de base = source de vérité (décision Gilles, 2026-12-28)

Règle pour TOUT ticket traitant une surface de l'application (`bma-studio` / cockpit) — écriture,
raffinement, build, revue, correctif : **lire et citer les artefacts UX** avant de fixer un
comportement, une géométrie ou un état — mockups comps interactifs
(`_bmad-output/prototypes/bmad-studio-native/mockups/*.html`, ex. `dashboard-native.html`),
`_bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md` (IA + contrats),
`_bmad-output/prototypes/bmad-studio/DESIGN.md` (tokens/Shapes/Motion) — et **ne rien inventer** :
si les artefacts sont silencieux sur un point (état vide, timing absent du comp), le trou se trace
au ticket (`Decision:`/`Open question:`), jamais deviné en silence.

Règle complète + historique des occurrences : basic-memory
`main/regle-mockups-desc-reference-tous-tickets` — la chercher (bm_search « mockup », « comp »)
avant tout fix de surface applicative.
