---
title: 'Nouvelle conversation dans la fenêtre agent'
type: feature
ticket: '2'
created: '2026-12-28'
status: built
baseline_revision: '0e5c9bd50450bfa01d078723760104205bb3c7cc'
route: full
route_source: auto
risk: medium
review: thorough
review_source: pinned
lenses_ran: [blind-hunter, edge-case-hunter, verification-gap, intent-alignment]
review_loop_iteration: 0
context:
  - bmad-ui/src/chat.rs
  - bmad-ui/src/main.rs
  - bmad-ui/src/pont.rs
  - bmad-ui/src/rail.rs
  - _bmad-output/prototypes/bmad-studio-native/mockups/cockpit-flux-conversation.html
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/ux-epic-chat-natif/EXPERIENCE.md
  - _bmad-output/prototypes/bmad-studio/DESIGN.md
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** REQ-04, REQ-05, REQ-06, REQ-07, REQ-08, REQ-10 ; INV-1, INV-2, INV-4, INV-5 (pas d'OKR).

**Problem:** La fenêtre agent n'offre aucun moyen de repartir d'une session vierge : le fil
nourri ne peut être effacé que par fermeture de l'app, et le seul ledger créé au premier envoi
n'a pas de chemin de suppression ciblé.

**Approach:** Bouton « ＋ Nouvelle conversation » en en-tête (entre la micro-caption tokens et le
✕, tel que pinné au comp validé) ; fil non vide → bandeau Effacer/Annuler sous l'en-tête ;
Effacer supprime le seul `_bmad-output/chat/<id>.jsonl` de la conversation courante et repart
sur une session vierge par une nouvelle clé unique, sans émettre de requête modèle.

## Boundaries & Constraints

**Always:** INV-1 (aucune requête modèle au clic ni à la confirmation : `OuvrirSession` seul,
comme à l'ouverture — le handle naît au premier envoi) ; INV-2 (après effacement : en-tête sans
pulsation accent ni compteur de tokens — `EtatChat::nouveau` remet `tokens_affiches` à `None` et
`phase` à `Repos`) ; INV-4 (seul le `.jsonl` du `session_id` courant est supprimé, jamais les
fichiers générés) ; INV-5 (aucune suppression au clic nu : bandeau + Effacer explicite, Échap
et Annuler referment sans effet).

**Never:** changer les gestes Envoyer / Réessayer / Annuler ni leurs sémantiques (`pont.rs`
inchangé) ; toucher au format des ledgers des autres conversations ; changer la sémantique
CONTINUE d'`ouvrir_discussion_agent` pour un autre agent ; purge des anciens ledgers non listés ;
raccourci clavier nouveau (aucun au comp — tracé à l'epic, non deviné) ; déployer le bandeau
pendant un tour en vol (`Attente`/`Streaming`/`ArretEnCours`) — l'utilisateur arrête d'abord via
« ■ Arrêter ».

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|---------------|----------------------------|----------------|
| REQ-04 | BANDEAU | clic « ＋ Nouvelle conversation », fil non vide, `Repos` | bandeau sous l'en-tête (tokens + ✕ restent visibles), fil intact | Aucune erreur attendue |
| REQ-04 / INV-5 | ANNULER | Annuler, puis Échap avec bandeau ouvert | bandeau refermé, fil intact, zéro suppression, pile non dépilée par Échap | Aucune erreur attendue |
| REQ-05 | EFFACER | Effacer confirmé | seul le `.jsonl` du `session_id` courant disparaît ; fichiers générés intacts ; rescan : plus aucune ligne pour cette conversation | `session_id` absent → rien à supprimer, repart vierge quand même ; erreur fs autre que `NotFound` → bandeau refermé, fenêtre inchangée |
| REQ-06 | DEJA_VIERGE | clic, aucun message envoyé (brouillon ou non) | signal « Conversation déjà vierge — rien à effacer. Le fichier ne naît qu'au premier envoi. », rien d'effacé, brouillon préservé, aucun ledger créé | Aucune erreur attendue |
| REQ-07 | BROUILLON | clic avec `composer` non vide sur fil non vide | le bandeau ajoute « Ton brouillon en cours sera aussi effacé. » ; Effacer vide aussi le composer | Aucune erreur attendue |
| REQ-08 | VIERGE_APRES | après Effacer | salutation canned, cartes-suggestions, ligne d'honnêteté pré-premier-message, `tokens_affiches` masqué | Aucune erreur attendue |
| REQ-10 | PREMIER_ENVOI | ouvrir puis refermer sans envoyer | aucun `.jsonl` créé dans `_bmad-output/chat` (déjà vrai : le fichier naît au premier `Envoyer`) | Aucune erreur attendue |
| INV-1 | ZERO_TOKEN | clic + confirmation | aucune requête modèle dans le journal moteur (seul `OuvrirSession` sur la nouvelle clé) | Aucune erreur attendue |
| INV-2 | PAS_DE_FAUX_VERT | après effacement | en-tête sans pulsation accent ni compteur de tokens | Aucune erreur attendue |

</frozen-after-approval>

## Code Map

- `bmad-ui/src/chat.rs` -- `EtatChat` (~232), `EtatChat::nouveau` (~288) : état vierge canonique
  (`session_creee`/`relue`/`tokens_affiches: None`/`phase: Repos`) — la réinitialisation après
  effacement le réutilise. `peindre_entete` (~1003) : ✕ + micro-caption tokens à droite — le
  bouton s'insère entre les deux, caption décalée à gauche du bouton. `peindre_chat` (~855) :
  `corps_haut = top + entree_h + barre` (~925) — le bandeau vit entre `corps_haut` et le fil,
  le fil descend de sa hauteur. `GestesChat` (~533) : nouveaux gestes remontés au shell.
  `honnetete()` (~323) + K0 `peindre_fil` (~1356) : la session vierge resservie telle quelle.
  `appliquer` SessionCreee (~421) : `session_id` = id moteur du fichier — SEULE source du nom
  de fichier à supprimer (jamais `session_cle` : `principale`/`principale-2` n'est pas un nom
  de fichier). Wordings figés ~33-62 : ne pas modifier.
- `bmad-ui/src/main.rs` -- `ouvrir_discussion_agent` (~822) : branche `None` = modèle du reset
  (nouvelle clé `cle_conversation_index(*compteur_cles)`, `compteur_cles += 1`, `OuvrirSession`
  `reprise: None`) — à MIRRORER sans restauration de brouillon. Dispatch gestes chat (~2350,
  après `pont::traduire_gestes_chat`) : point d'application des nouveaux gestes (filesystem +
  état, pas moteur). Pile Esc (~2062) : Échap referme le bandeau avant tout `pop_couche`.
  `sessions_a_rescanner` (champ ~723, consommation ~1849) : lever le flag après suppression
  pour que `rescanner_ledgers` ne liste plus la conversation effacée.
- `bmad-ui/src/rail.rs` -- `GestesPile` (~945) + mapping `peindre_chat` → `GestesPile`
  (~1158-1191) : les trois nouveaux gestes y transitent. `rescanner_ledgers` (~497) : lecteur
  disque INV-3, inchangé.
- `bmad-ui/src/pont.rs` -- INCHANGÉ : `traduire_gestes_chat` ne voit pas les nouveaux gestes
  (suppression = filesystem + état d'écran, pas une commande moteur).
- `bmad-engine/src/lib.rs` -- lecture seule : fichier `_bmad-output/chat/<id>.jsonl` créé au
  premier `Envoyer` (~939-944, `LedgerWriter` append), `id` porté par `SessionCreee` (~993).
  Aucune commande de fermeture de session n'existe ; les handles accumulent déjà au changement
  d'agent (pattern préexistant, cf. Design Notes).

## Tasks & Acceptance

**Execution:**
- [x] `bmad-ui/src/chat.rs` -- état `confirmation_effacement` + signal vierge, prédicat pur
  `fil_non_vide()`, wordings du bandeau (texte pur testable, suffixe brouillon), bouton en-tête,
  bandeau sous l'en-tête, gestes `nouvelle_conversation`/`effacer`/`annuler_effacement` --
  REQ-04/06/07/08, INV-2, INV-5.
- [x] `bmad-ui/src/rail.rs` -- trois champs `GestesPile` + mapping depuis `GestesChat` -- câblage.
- [x] `bmad-ui/src/main.rs` -- dispatch : déploiement du bandeau / signal vierge, Effacer
  (suppression du seul ledger par `session_id`, reset par nouvelle clé + `OuvrirSession`,
  brouillon agent purgé, rescan levé), Échap = annulation du bandeau d'abord -- REQ-05/06/10,
  INV-1/4/5.
- [x] tests unitaires de la matrice (prédicat, wordings, géométrie en-tête/bandeau, suppression
  ciblée sur dossier temporaire, reset vierge, garde Effacer sans bandeau) -- matrice I/O.
- [x] vérification visuelle live (build + captures computer-use-linux, preuve dans
  `_bmad-output/evidence-nouvelle-conversation/`) -- règle repo AGENTS.md.

**Acceptance Criteria:**
- REQ-04: WHEN « ＋ Nouvelle conversation » est cliqué sur un fil non vide en `Repos`, le système
  shall déployer un bandeau Effacer/Annuler sous l'en-tête, fil intact, tokens + ✕ visibles.
- REQ-05: WHEN Effacer est confirmé, le système shall supprimer le seul `.jsonl` du `session_id`
  courant et laisser les fichiers générés intacts.
- REQ-06: WHEN le bouton est cliqué sans message envoyé, le système shall rien effacer, signaler
  « déjà vierge » et ne créer aucun ledger.
- REQ-07: WHEN le composer contient du texte au clic sur un fil non vide, le bandeau shall dire
  que le brouillon est effacé aussi.
- REQ-08: WHEN l'effacement aboutit, la fenêtre agent shall afficher la session vierge
  (salutation canned, cartes-suggestions, ligne d'honnêteté pré-premier-message).
- REQ-10: WHEN une conversation n'a aucun message envoyé, le système shall créer aucun fichier
  ledger pour elle.
- INV-1: WHEN le bouton est cliqué ou confirmé, le système shall émettre aucune requête modèle.
- INV-2: WHEN l'effacement aboutit, l'en-tête shall ne montrer ni pulsation accent ni compteur
  de tokens.
- INV-4: WHEN un fil est effacé, le système shall conserver chaque fichier généré sur disque.
- INV-5: WHEN un fil non vide est menacé d'effacement, le système shall exiger Effacer ou Annuler.
- Suite: WHEN `cargo test -p bmad-ui` tourne, le système shall rester vert.

## Implementation Notes

- Implémentation directe par l'orchestrateur (session d'implémentation Bionic créée mais jamais démarrée — modèle par défaut injoignable à 23:18 ; relance lenses OK à 23:27 avec le nouveau modèle par défaut). `chat.rs` : états `confirmation_effacement`/`signal_deja_vierge`, `fil_non_vide()`, wordings verbatim, bouton en-tête entre caption et ✕, bandeau sous l'en-tête (fil descend). `rail.rs` : 3 champs `GestesPile` + mapping. `main.rs` : helpers `decision_nouvelle_conversation`, `traiter_nouvelle_conversation`, `echap_referme_bandeau`, `chemin_ledger_conversation`, `effacer_ledger_courant` (garde traversal), `repartir_session_vierge`, `effacer_conversation_confirmee` ; dispatch après le pont (pont inchangé), Échap = bandeau d'abord, `sessions_a_rescanner` levé après Effacer.
- Suite : 331 tests verts (326 avant revue + 5 patches de revue) ; `cargo build` sans warning.

## Plan Change Log

## Review Triage Log

Relance thorough 2026-12-28 (4 lenses Bionic indépendantes : blind-hunter, edge-case-hunter, verification-gap, intent-alignment — première tentative 23:24 non démarrée, relancée 23:27). Verdicts par finding :

- `medium` / patch — verification-gap 1 (dispatch `nouvelle_conversation`/`annuler_effacement`/Échap/rescan non couvert au niveau shell) : extrait `traiter_nouvelle_conversation` + `echap_referme_bandeau` (testés), dispatch câblé dessus. Propagation `rail.rs` non testée isolément (3 lignes `|=`) — couverte par la vérification visuelle.
- `medium` / patch — verification-gap 2 (signal « déjà vierge » non vérifié à l'envoi) : test `envoyer_efface_signal_vierge_et_confirmation` ajouté.
- `medium` / patch — edge-case (fil relu avec `session_id` mais sans bulles jugé vierge) : `fil_non_vide()` inclut `session_id.is_some()` + test `fil_non_vide_session_id_relu`.
- `medium` / patch — edge-case (path traversal via `session_id`) : garde `InvalidInput` sur séparateurs/`..`/vide dans `effacer_ledger_courant` + test `session_id_traversal_rejete`.
- `low` / patch — blind + edge (bandeau persistant si envoi pendant confirmation) : `envoyer()` retire `confirmation_effacement` (testé).
- `low` / rejeté — blind (erreur fs silencieuse au dispatch) : la matrice définit le comportement (bandeau refermé, fenêtre inchangée) ; aucun feedback requis par l'intent ; test `effacer_erreur_fs_referme_sans_reset` garde le comportement.
- `false` — blind (test fs-error absent) : `effacer_erreur_fs_referme_sans_reset` existe dans le diff.
- `false` — blind (focus/pressed/sélection MCP perdue) : `EtatChat::nouveau` pose `focus_composer=true` ; `selection_mcp: None` est le miroir exact d'`ouvrir_discussion_agent` (E12 S1).
- `false` — blind (combinaisons de gestes même frame) : la peinture ne produit qu'un seul clic par frame ; le bandeau n'existe pas encore au frame du clic en-tête.
- `false` — blind (découpe UTF-8 `[..3]`) : constante figée `＋` (3 octets), mesurée au test de géométrie.
- `false` — edge/blind (débordement en-tête/bandeau, `fil_haut` inversé) : panneau Chat à géométrie fixe 720 px (contrat E06) ; le cas « largeur < boutons » est inatteignable en shipped.
- `false` — blind (suffixe brouillon calculé à la peinture, pas au clic) : première peinture après le clic lit le composer du moment ; le comportement satisfait la matrice.
- `low` / rejeté — blind (compteur de clés brûlé si `send` échoue) : idiome `let _ = send` toléré partout (pont, `ouvrir_discussion_agent`) ; moteur mort = app morte.
- `low` / rejeté — intent-alignment (REQ-08 salutation/cartes, INV-2 pulsation, rescan, INV-1 au clic nu non prouvés par tests unitaires) : ces points vivent à la surface rendue — couverts par la vérification visuelle obligatoire (captures `_bmad-output/evidence-nouvelle-conversation/`) ; les proxies unitaires (bulles vides → K0, `phase: Repos`, `tokens_affiches: None`) sont en place.

## Design Notes

- **Nom de fichier = `session_id`, jamais `session_cle`.** Le moteur génère `<YYYYMMDD-HHMMSS>-<4hex>`
  au premier envoi et le porte par `SessionCreee` ; `EtatChat.session_id` le reçoit. La suppression
  cible `racine/_bmad-output/chat/<session_id>.jsonl` ; `session_id` absent (pas d'envoi) = rien
  à supprimer, jamais de fichier deviné.
- **Signal « déjà vierge » sans toast.** Aucun idiome toast n'existe dans le Rust shippé ; le
  signal suit le précédent `ligne_mutee` : une ligne FAINT transitoire au-dessus du composer,
  effacée au prochain envoi ou geste de confirmation. Le brouillon est PRÉSERVÉ sur fil vierge
  (le comp le fait : le test `!cur.sent` précède tout) — seul le bandeau confirmé vide le composer.
- **Handle moteur laissé en place.** Supprimer le fichier pendant que le `LedgerWriter` append
  est ouvert est sûr sous Linux (inode détaché) ; les handles s'accumulent déjà à chaque
  changement d'agent (`ouvrir_discussion_agent`, nouvelle clé). Le bandeau limité à `Repos`
  garantit qu'aucun tour en vol n'est orphelin. Une commande `FermerSession` moteur serait une
  surface nouvelle hors du contexte de la story — non ouverte ici.
- **Wordings du comp verbatim** (source de vérité) : « Effacer cette conversation avec
  `<agent>` ? Le fil est supprimé — les fichiers générés restent sur disque. » +
  « Ton brouillon en cours sera aussi effacé. » ; boutons « Effacer la conversation » (accent,
  idiome AD-36) / « Annuler » (fantôme) ; signal vierge tel que pinné au comp.
- **Reset = miroir de la branche `None` d'`ouvrir_discussion_agent`** : mêmes champs agent
  relus de l'ancien état, `skill_sur_disque` conservé, `compteur_cles` incrémenté, `OuvrirSession`
  `reprise: None`. Aucune restauration de brouillon ; l'entrée `brouillons[agent_code]` est
  purgée (le brouillon effacé ne doit pas resservir à la prochaine ouverture).

## Verification

**Commands:**
- `cargo test -p bmad-ui` -- expected: suite verte (nouveaux tests matrice + suite existante).
- `cargo build` -- expected: SUCCESS, aucun warning nouveau.

**Manual checks (if no CLI):**
- App lancée (build de la session gardé ouvert) : fil actif → clic bouton → bandeau sous
  l'en-tête, tokens + ✕ visibles ; Annuler puis Échap → fil intact ; Effacer → session vierge
  (salutation canned, cartes, ligne d'honnêteté pré-premier-message, aucun compteur de tokens).
- Filesystem : seul le `.jsonl` de la conversation courante disparaît ; fichiers générés intacts ;
  clic sur fil vierge → signal « déjà vierge », aucun `.jsonl` créé.
- Journal moteur : aucune requête modèle au clic ni à la confirmation (seul `OuvrirSession`).
- Captures avant/après consignées dans `_bmad-output/evidence-nouvelle-conversation/`.