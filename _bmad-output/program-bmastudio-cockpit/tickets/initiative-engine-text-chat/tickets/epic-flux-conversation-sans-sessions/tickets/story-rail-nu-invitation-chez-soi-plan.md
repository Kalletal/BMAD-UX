---
title: 'Rail nu, invitation chez soi'
type: feature
ticket: '1'
created: '2026-12-28'
status: ready-for-dev
baseline_revision: '1b15681bcf001223cf9dbc55741b0253c2b0a65e'
route: full
route_source: auto
risk: high
review: thorough
review_source: pinned
lenses_ran: []
review_loop_iteration: 0
context:
  - bmad-ui/src/rail.rs
  - bmad-ui/src/main.rs
  - bmad-ui/src/dashboard.rs
  - bmad-ui/src/chat.rs
  - _bmad-output/prototypes/bmad-studio-native/mockups/cockpit-flux-conversation.html
  - _bmad-output/prototypes/bmad-studio/DESIGN.md
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/ux-epic-chat-natif/EXPERIENCE.md
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** REQ-01, REQ-02, REQ-03, REQ-09 ; INV-1, INV-2 (pas d'OKR).

**Problem:** Le rail porte « Sessions » et son panneau (liste + sélecteur inline) ; l'invitation
d'agents se replie sur ce sélecteur (contrat provisoire E14-REQ-02) ; la ligne d'honnêteté cite le
panneau retiré. Plus aucun bouton mort ni panneau orphelin dans l'app tournante.

**Approach:** Retrait pur du bouton/dot/tooltip/panneau/sélecteur Sessions (rail.rs, main.rs) ;
l'invitation trouve son popover sur la table ronde (dashboard.rs) avec sièges d'état — pool = membres
du roster non assis, état vide honnête si tous assis (option A, Gilles 2026-12-28) ; ligne d'honnêteté
reformulée sans « Sessions » (chat.rs, contrat négatif).

## Boundaries & Constraints

**Always:** INV-1 (zéro-token : aucun clic rail/popover n'émet de requête modèle) ; INV-2 (dots FAINT
sans preuve moteur) ; ordre/apparence des autres boutons du rail, palette Ctrl K et `agent_clic`
intacts ; aucun emplacement fantôme au rail.

**Never:** candidats inventés (guests des roster.toml, skills hors roster) — pool = roster disque seul ;
pas de purge d'anciens ledgers ; pas de réimplantation des infos du panneau retiré (Parked) ; pas de
toast ni de tween seat-in/ellipse en S1 ; pas de persistance des sièges entre lancements ; pas de
raccourci clavier nouveau.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| REQ-01 | RAIL_RENDER | app lancée | 6 entrées (Table ronde, Skills & Workflows, Agents, Sprint · Epics, Documents, Réglages), ni bouton Sessions ni slot fantôme | Aucune erreur attendue |
| REQ-01 | KEYBOARD_CYCLE | Tab sur le rail | cycle = 6 stops, Réglages en dernier | Liste vide = no-op |
| REQ-02 | VIEWS_CLEAN | ouvrir Documents, Sprint, Agents, Réglages, Ctrl K | aucune vue ne liste de sessions ni de sélecteur inline | Aucune erreur attendue |
| REQ-03 | POPOVER_OPEN | clic pill, sièges < MAX_SEATS | popover de roster au-dessus de la table (candidats non assis) ; re-clic ou clic hors popover = fermeture | Table complète : pill FAINT sans hit |
| REQ-03 | POPOVER_EMPTY | clic pill, tous les membres assis | popover ouvert, microcopy honnête, aucune ligne candidat | Aucune erreur attendue |
| REQ-03 | SEAT_AGENT | clic sur un candidat | tuile ajoutée (carte réelle), ellipse agrandie, compteurs hub + pill mis à jour, popover fermé | Sièges à MAX_SEATS : pill pleine bloque |
| REQ-03 | SEED_BOOT | lancement / reset projet | sièges semés depuis le roster (take MAX_SEATS) — apparence de démarrage inchangée | Membre absent du roster : siège écarté au rescanner |
| REQ-09 | HONESTY_LINE | fenêtre agent, fil vivant ou clos | ligne d'en-tête sans nom de panneau retiré | Aucune erreur attendue |
| INV-1 | ZERO_TOKEN | clics rail + pill + lignes popover | zéro requête modèle (ni ping, ni session) | Aucune erreur attendue |
| INV-2 | FAINT_DOTS | table sans preuve moteur | dots des tuiles FAINT, jamais d'accent pulsé | Aucune erreur attendue |

</frozen-after-approval>

## Code Map

- `bmad-ui/src/rail.rs` -- RETIRER : item/dot/tooltip Sessions (`items()`, `NB_ITEMS`, `dessiner_rail`,
  `ouvrir_couche`, `geom_couche`, `astuce_sessions`), panneau+sélecteur (`peindre_panneau_sessions`,
  `peindre_lignes_sessions`, `peindre_selecteur`), `GestesSessions`, `EtatSessions` réduit à `vivantes`,
  wordings morts (`W_SESSIONS_VIDE`, `W_RETOUR_SESSIONS`, `W_NOUVELLE_CONVERSATION`, `rect_ligne_sessions`,
  `sous_titre_session`, `compte_session`, `date_courte`), `Stop::BoutonNouvelleConversation` +
  `sessions_nouvelle_active`. CONSERVER : `LigneSession`, `SessionVivante`, `statut_session`,
  `couleur_dot_session`, `maj_vivantes`, `rescanner_ledgers` (dots table, INV-2).
- `bmad-ui/src/main.rs` -- RETIRER : rescan `lignes` panneau (~1873), `set_nouvelle_active` (~2058), cas
  Esc sélecteur (~2132), dispatch gestes Sessions (~2457-2551), bras `inviter` → sélecteur (~2336).
  CONSERVER : champ `sessions` (gate `vivantes` ~1835), reset projet (~1195), `ouvrir_discussion_agent` (~822).
- `bmad-ui/src/dashboard.rs` -- `EtatDashboard` (~408), `GestesDashboard.inviter` (~448), `cartes_table`
  (~300, aujourd'hui `roster.take(MAX_SEATS)`), pill + peinture table (~1080-1192). CONSERVER :
  `ellipse_rayons`, `angle_siege`, `hub_stat`.
- `bmad-ui/src/chat.rs` -- `W_SESSION_EN_COURS`/`W_SESSION_TERMINEE` (~34), `honnetete()` (~317),
  en-tête (~1021), tests arc (~1670).
- Comp `cockpit-flux-conversation.html` -- `.invopop`/`.invitemp` (250 px, radius 13, pad 9, ombre popup
  legale DESIGN.md) + état vide candidats.

## Tasks & Acceptance

**Execution:**
- [ ] `bmad-ui/src/rail.rs` -- retirer rail Sessions + panneau/sélecteur + stop clavier + wordings morts ; réduire `EtatSessions` à `vivantes` ; tests à jour -- REQ-01/02, chemins morts (Note du ticket).
- [ ] `bmad-ui/src/main.rs` -- retirer dispatchs/rescan/cas Esc liés au panneau ; garder `vivantes` et le reset ; semer les sièges au boot/reset -- dispatch aligné.
- [ ] `bmad-ui/src/dashboard.rs` -- sièges d'état + popover (comp) + pool non assis + assise + microcopy vide + fermeture toggle/clic-hors ; `cartes_table` résout les sièges -- REQ-03.
- [ ] `bmad-ui/src/chat.rs` -- reformuler l'arc sans « Sessions » + tests -- REQ-09.
- [ ] tests unitaires de la matrice (semis, pool, assise, membre manquant, microcopy vide, cycle 6 stops) -- matrice I/O.

**Acceptance Criteria:**
- REQ-01: WHEN le rail se rend, le système shall afficher exactement les six entrées de l'épic, sans bouton Sessions ni emplacement fantôme.
- REQ-02: WHEN une vue du cockpit s'ouvre, le système shall offrir ni panneau Sessions, ni liste de sessions, ni sélecteur d'agent inline.
- REQ-03: WHEN « Inviter un agent » est cliqué table non pleine, le système shall ouvrir le popover de roster au-dessus de la table ; WHEN un candidat est choisi, la table shall l'asseoir (carte réelle) et agrandir son ellipse.
- REQ-09: WHEN la fenêtre agent montre un fil vivant ou clos, sa ligne d'honnêteté shall ne nommer aucun panneau retiré.
- INV-1: WHEN un bouton du rail ou l'invitation est cliqué, le système shall émettre aucune requête modèle.
- INV-2: WHEN aucun handle moteur ne prouve une session vivante, les dots de la table shall rester FAINT.
- Suite: WHEN `cargo test -p bmad-ui` tourne, le système shall rester vert.

## Implementation Notes

(empty)

## Plan Change Log

(empty)

## Review Triage Log

(empty)

## Design Notes

- **Option A (Gilles 2026-12-28)** : pool = roster non assis ; aujourd'hui vide (9/9) → microcopy
  intérimaire « Aucun candidat au siège pour l'instant — les agents du disque sont déjà à la table. »
  (final à Sally). Chemin d'assise implémenté + testé ; démo live possible via module roster jetable
  installé en cours de run.
- **Sièges d'état** (session seule) : conséquence nécessaire de A — pool toujours vide = assise morte.
  Semis au boot/reset = `roster.take(MAX_SEATS)` (apparence validée inchangée) ; un module installé en
  cours de run rejoint la table par l'invitation, plus automatiquement (conséquence assumée) ; rescanner
  met à jour les données, jamais les sièges.
- **Pas de tween seat-in/ellipse ni de toast en S1** : geste inatteignable en prod / idiome toast absent
  du shippé ; timings du comp (seatin .28 s, ellipse .45 s) pinnés pour P6. Ellipse : recalcul
  instantané via `ellipse_rayons`. Le delta visible (tuile + compteurs) est le retour.
- **Wordings REQ-09 intérimaires** : « session en cours · suivie dans le ledger » / « session terminée ·
  relisible depuis le ledger » — contrat négatif satisfait, vocabulaire déjà shippé ; Sally tranche.
- **Fermeture popover** : toggle pill + clic hors popover (position pointeur globale, sans avaler les
  clics tuiles) ; pas d'Esc ni de stop clavier (comp/story silencieux — tracé, pas deviné). La
  vérification du ticket dit « six entrées + Réglages » ; la liste REQ-01 de l'épic = six entrées au
  total — l'épic fait foi.

## Verification

**Commands:**
- `cargo test -p bmad-ui` -- expected: suite verte (tests arc + matrice mis à jour).
- `cargo build` -- expected: SUCCESS, aucun dead_code sur les chemins retirés.

**Manual checks (if no CLI):**
- App lancée : capture du rail = six icônes, ni Sessions ni fantôme.
- Clic pill : popover au-dessus de la table (état vide honnête) ; captures avant/après dans `_bmad-output/`.
- Fenêtre agent (clic tuile) : ligne d'honnêteté sans « Sessions ».
- INV-1 : journal moteur muet pendant les clics rail/popover.