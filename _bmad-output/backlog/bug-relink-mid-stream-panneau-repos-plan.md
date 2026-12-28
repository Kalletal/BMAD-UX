---
title: 'Relier un panneau pendant un tour en cours : le panneau tombe en Repos, Envoyer désactivé, plus de « ■ Arrêter »'
type: bugfix
ticket: '13'
created: '2026-12-28'
status: built
baseline_revision: '57196afc5814396bcf07a938004df4c4e06967b9'
route: oneshot
route_source: auto
risk: low
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context:
  - bmad-ui/src/rail.rs
  - bmad-ui/src/main.rs
  - bmad-core/src/ledger.rs
  - _bmad-output/evidence-e09-s3-demo-concurrence/README.md
---

## Intent

**Traces:** finding F-DEMO-09 (démo concurrence E09 S3, tentative 13) ; INV-2 (vivacité sur preuve).

**Problem:** relier (`Relier` sur une ligne Sessions vivante) pendant qu'un tour streame recreate
l'état chat en phase `Repos` : composeur sans geste live (« Envoyer » gris sur composer vide) et
aucun « ■ Arrêter » tant qu'aucun évènement ne retombe sur la clé — pendant un trou d'appel
d'outil (pas de Delta) ou avant le premier token, le panneau ment : Repos silencieux alors que le
tour tourne (F-DEMO-09, capture `09-cross4`).

**Approach:** la glu du relink (`lier_panneau_vivant`) consomme DEUX preuves et rien d'autre :
handle vivant (`vivantes`, déjà posé sur preuve) ET tour non terminé lu au ledger — dernière ligne
commitée = `message{role:user}` (le tour n'a pas de ligne terminale `turn_done`/`turn_abort`/
`turn_error`). Les deux ⇒ le panneau reprend en `Phase::Attente` (trois points pulsés +
« ■ Arrêter », MÊME état qu'après un envoi) ; les Deltas suivants basculent en `Streaming`.
Jamais de Repos silencieux pendant un tour vivant ; `decision_clic_ligne` (Rouvrir/Reprendre)
inchangé.

## Implementation Notes

- `bmad-core/src/ledger.rs` : `pub fn tour_non_termine(lignes: &[Ligne]) -> bool` — pur, testé :
  dernière ligne = `message{role:user}` ⇒ vrai ; `turn_done`/`turn_abort`/`turn_error`/
  `message{assistant}`/`session_end`/vide ⇒ faux.
- `bmad-ui/src/rail.rs` : `lier_panneau_vivant(etat, vivantes, tour_non_termine)` — ajoute le
  bras phase sur preuve (`session_creee && tour_non_termine` ⇒ `Phase::Attente`) ; tests
  discriminants : relink-mid-stream prouvé ⇒ Attente ; idle prouvé ⇒ Repos conservé ; sans
  preuve handle ⇒ Repos même si tour_non_termine.
- `bmad-ui/src/main.rs` : `chat_li_a_son_ledger` renvoie `(EtatChat, Vec<Ligne>)` (brut relu une
  fois) ; bras `Relier` passe `tour_non_termine(&lignes)` à `lier_panneau_vivant` ; bras
  `Reprendre` ignore les lignes (ligne morte — pas de handle, pas de tour).
- Hors périmètre (consigné) : bandeau d'approbation (état éphémère non commité — sa perte au
  relink est inhérente à la recreation d'état) ; `Rouvrir` (état intact) ; `Reprendre` (pas de
  handle vivant).

## Plan Change Log

- 2026-12-28 — plan rédigé sous le mode pré-approbation du lot « tous les bugs du backlog »
  (mandat Gilles) ; aucune déviation à ce jour.
- 2026-12-28 — déviation de signature consignée (revue F5) : `tour_non_termine` est implémentée
  sur `&[serde_json::Value]` (les lignes BRUTES de `lire_lignes`, design de relecture de
  `chat_li_a_son_ledger`) et non sur `&[Ligne]` typé comme écrit au plan — comportement
  identique (mêmes kinds AD-4, mêmes garde défensives `kind`/`as_str`) ; le plan dit « lignes
  relues », le code lit les lignes brutes : c'est la même lecture, typée ou non.
- 2026-12-28 — patch revue F1 : prédicat élargi aux lignes commitées EN PLEIN tour
  (`tool_call`/`tool_result`/`compactage` en dernière position) — voir Review Triage Log.

## Review Triage Log

2026-12-28 — quick, lens `quick` (reviewer = session Bionic indépendante `dec370ba`, modèle par
 défaut de l'appareil, règle repo `regle-revue-code-sous-agents-bionic`). Diff :
`_bmad-output/.tmp-build/e13-bug13-review.diff` (196 lignes ; baseline `57196af` → worktree).
6 findings : 3 patch, 2 defer (nommés), 0 false.

- QR-1 (`tour_non_termine`) le prédicat « user seul » retombait en Repos silencieux dans le
  creux d'appel d'outil que F-DEMO-09 cite nominallement — **high → patch** : claim vérifié
  (le moteur committe `tool_call` AVANT dispatch — E08-REQ-19, `tool_result` après exécution et
  `compactage` en plein tour : les trois sont non terminales et peuvent être DERNIÈRE ligne tant
  que le tour vit ; le prédicat initial ne regardait que `message{role:user}`). Fix : bras élargi
  `tool_call|tool_result|compactage` ⇒ vrai (handle vivant prouvé séparément — pas de faux positif
  possible : crash = handle mort ⇒ `session_creee` faux ⇒ Repos) ; doc corrigée ; test dédié
  `tour_non_termine_lignes_mi_tour` (+ `session_start` seul ⇒ faux).
- QR-2 un tour « Réessayer » est invisible au prédicat (retry = `tentative`+1 sans ligne ledger —
  `bmad-engine/src/lib.rs:1022-1026`) — **medium → defer nommé** : claim vérifié ; mais aucune
  preuve DISK ne distingue « retry en vol » de « idle après erreur » (le moteur ne committe rien
  au retry) — élargir le prédicat aux terminales producerait des faux « en cours ». Correctif
  honnête hors périmètre (commit engine côté retry ou cache d'évènements) : limitation nommée
  ci-dessous, finding différé.
- QR-3 la preuve runtime n'exerce pas le chemin outil réel (ledger copieé : `appels:1` mais
  aucune ligne `tool_call`/`tool_result` — le mock streame du texte seul) — **low → patch
  plan** : claim vérifié (la capture `b13-03` prouve `Attente` pour la fenêtre user-seule).
  Fix : note d'honnêteté en Verification — le prédicat des creux outil est pinné par les tests
  purs (`tour_non_termine_lignes_mi_tour`), la preuve visuelle couvre la fenêtre user-seule.
- QR-4 `tour_courant` jamais restauré au relink ⇒ la note FAINT `resume` d'un compactage mi-tour
  se perd sur un panneau relinké (gate Delta `note_resume_tour == Some(tour_courant)` jamais
  satisfait avec 0) — **low → defer nommé** : claim vérifié par lecture de `chat.rs` (bras
  `Compactage` + gate de consommation) ; combo étroit (relink mi-tour ET compactage `resume`
  pendant) ; aucune source disk fiable pour `tour_courant` (les terminales ne portent pas le
  numéro de tour). Limitation nommée ci-dessous.
- QR-5 déviation de signature plan ↔ code non consignée — **low → patch plan** : claim vérifié ;
  entrée Plan Change Log ci-dessus.
- QR-6 les cas négatifs du test rail ne discriminaient pas « conservation » vs « estampage » —
  **low → patch test** : claim vérifié (pré-état toujours `Repos` par `EtatChat::nouveau`) ;
  contrat re-pinné mot pour mot dans le doc du test (« jamais d'Attente sans double preuve »),
  messages d'assert réécrits — la « conservation » n'est pas le contrat (flux réel : état recreé
  frais à chaque `Relier`).

Groupes : A (QR-1+QR-3) fidélité au scénario F-DEMO-09 ; B (QR-5+QR-6) hygiène plan/test ;
C (QR-2+QR-4) limitations nommées différées.

**Limitations différées (nommées, hors périmètre de ce ticket)** :
1. Relink pendant un tour « Réessayer » : Repos conservé (QR-2) — aucune preuve disk au retry.
2. Note FAINT `resume` perdue sur panneau relinké mi-tour + compactage `resume` (QR-4) —
   `tour_courant` non restaurable depuis le ledger.

## Verification

- Tests : `cargo test -p bmad-core --lib` 61/61 (dont `tour_non_termine_preuve_relink`) ;
  `cargo test -p bmad-ui` 300/300 (dont `lier_panneau_vivant_phase_sur_deux_preuves`) ;
  `cargo build -p bmad-ui` 0 warning.
- Preuve runtime (AGENTS.md, rendu UI) — harness isolé + serveur SSE local mocké
  (`mock-sse.py`, trou déterministe 10 s puis deltas / 2 s) : envoi d'un tour long → Sessions
  ouvert en plein tour (dot live, capture `b13-02`) → clic ligne morte (`Reprendre`, le panneau
  se re-lie ailleurs) → clic ligne vivante (`Relier` mi-tour) → capture `b13-03` : panneau avec
  fil relu + « ■ Arrêter » ACTIF et Delta post-relink au caret — jamais de Repos silencieux.
  Terminal honnête : `b13-04` (Repos, partiel conservé) — note d'honnêteté : le clic
  « ■ Arrêter » de ce run est arrivé APRÈS la fin naturelle du tour (`turn_done` ledger
  09:53:34) — artefact de timing du harnais ; la branche annulation reste hors périmètre du
  correctif et pinnée par les tests E06/E08 existants. Ledger du tour copié dans le dossier
  preuve (`ledger-tour-complet.jsonl`). Captures : `_bmad-output/evidence-bug13-relink-midstream/`.
- Limite documentée inchangée (Relier, E09 Design Notes) : le partiel streamé AVANT le relink
  n'est pas commité — la relecture montre l'état committed du disque, les Deltas suivants
  s'ajoutent à l'arrivée.
- Note d'honnêteté preuve runtime (revue QR-3) : les captures couvrent la fenêtre « dernière
  ligne = message utilisateur » (le mock streame du texte seul — aucune ligne `tool_call` au
  ledger de preuve) ; le prédicat des creux outil/compactage (`tool_call`/`tool_result`/
  `compactage` en dernière position) est pinné par les tests purs
  `tour_non_termine_lignes_mi_tour` + `tour_non_termine_preuve_relink`.
- Revue quick par session Bionic indépendante (recette AGENTS.md), triage + patch des findings
  réels dans le log ci-dessus.
