---
title: 'Rail nu, invitation chez soi'
type: feature
ticket: '1'
created: '2026-12-28'
status: built
baseline_revision: '1b15681bcf001223cf9dbc55741b0253c2b0a65e'
route: full
route_source: auto
risk: high
review: thorough
review_source: pinned
lenses_ran: [blind-hunter, edge-case-hunter, verification-gap, intent-alignment]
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
- [x] `bmad-ui/src/rail.rs` -- retirer rail Sessions + panneau/sélecteur + stop clavier + wordings morts ; réduire `EtatSessions` à `vivantes` ; tests à jour -- REQ-01/02, chemins morts (Note du ticket).
- [x] `bmad-ui/src/main.rs` -- retirer dispatchs/rescan/cas Esc liés au panneau ; garder `vivantes` et le reset ; semer les sièges au boot/reset -- dispatch aligné.
- [x] `bmad-ui/src/dashboard.rs` -- sièges d'état + popover (comp) + pool non assis + assise + microcopy vide + fermeture toggle/clic-hors ; `cartes_table` résout les sièges -- REQ-03.
- [x] `bmad-ui/src/chat.rs` -- reformuler l'arc sans « Sessions » + tests -- REQ-09.
- [x] tests unitaires de la matrice (semis, pool, assise, membre manquant, microcopy vide, cycle 6 stops) -- matrice I/O.

**Acceptance Criteria:**
- REQ-01: WHEN le rail se rend, le système shall afficher exactement les six entrées de l'épic, sans bouton Sessions ni emplacement fantôme.
- REQ-02: WHEN une vue du cockpit s'ouvre, le système shall offrir ni panneau Sessions, ni liste de sessions, ni sélecteur d'agent inline.
- REQ-03: WHEN « Inviter un agent » est cliqué table non pleine, le système shall ouvrir le popover de roster au-dessus de la table ; WHEN un candidat est choisi, la table shall l'asseoir (carte réelle) et agrandir son ellipse.
- REQ-09: WHEN la fenêtre agent montre un fil vivant ou clos, sa ligne d'honnêteté shall ne nommer aucun panneau retiré.
- INV-1: WHEN un bouton du rail ou l'invitation est cliqué, le système shall émettre aucune requête modèle.
- INV-2: WHEN aucun handle moteur ne prouve une session vivante, les dots de la table shall rester FAINT.
- Suite: WHEN `cargo test -p bmad-ui` tourne, le système shall rester vert.

## Implementation Notes

- **2026-12-28 (step-03 — audit matrice + Note du ticket, risque high)** : l'audit de couverture de la matrice I/O a trouvé 3 lignes sans test couvrant exécuté — complétées (suite à 313 tests verts, `cargo build` sans warning) : `panneau_sessions_absent_du_code` (REQ-02 — identifiants des chemins morts pinnés absents de rail.rs/main.rs + plus aucun texte user-facing citant « Sessions » au rail), `invopop_toggle_et_fermeture_cables` (REQ-03 POPOVER_OPEN — toggle pill, fermeture clic-hors sans avaler les clics tuiles, pill pleine `Sense::hover()` sans hit, géométrie comp 250/13/9 pinnée), `invitation_zero_emission_moteur` (INV-1 — périmètre du dispatch d'invitation pinné entre marqueurs : zéro `engine_tx`/`EngineCommand`, toggle + assise pure seulement). Reste de la Note du ticket : une référence résiduelle USER-FACING trouvée et corrigée — repli carte Chat « s'ouvre au-dessus de Sessions » → « au-dessus du cockpit » (rail.rs, texte de garde jamais peint via le shell) ; commentaires de comportement périmés nettoyés dans les fichiers touchés (rail.rs ×4, main.rs ×3, dashboard.rs ×2). Résidus hors périmètre S1 (commentaires seulement, fichiers hors context) : `pont.rs:131` (« Flag rescan du panneau Sessions » — pont.rs est le context de S2), `panneau_projet.rs:1127` (note glyphe « + » historique citant les boutons Sessions).
- **2026-12-28 (patch revue P1–P7)** : garde `asseoir` sur le compte RÉSOLU + cap `take(MAX_SEATS)` dans `cartes_table` (P1, tests churn) ; corps du popover borné au stage via `capacite_lignes` (P2 — au-delà du corps on s'arrête honnêtement, scroll en P4) ; branche roster-vide + `W_POPOVER_ROSTER_VIDE` (P3 — microcopy intérimaire décrivant l'état du disque, tracée Design Notes, final à Sally) ; pins SEED_BOOT/`agent_clic` (P4) ; pin texte `W_SESSION_TERMINEE` (P5) ; doc `ouvrir_discussion_agent` corrigée (P6) ; log INV-1 copié dans `_bmad-output/evidence-rail-nu/inv1-journal-moteur.log` + newlines EOF (P7).
- **2026-12-28 (DEMO #22 — preuve visuelle live SEAT_AGENT, revue step-04)** : démo live sur le binaire patché (règle AGENTS.md revue visuelle) : module roster jetable `.agents/skills/bmad-demo-jetable/roster.toml` (membre `demo-jetable-s1`) installé en cours de run puis supprimé — sièges d'état session-seule, état projet restauré exactement. Captures `_bmad-output/evidence-rail-nu/` : `11-demo-boot.png` (rail 6 entrées, table 9/12), `12-demo-popover-vide.png` (état vide honnête), `13-demo-popover-candidat.png` (« Candidats au siège » + candidat), `14-demo-assis.png` (tuile ajoutée, hub « 0 travaillent · 10 à la table », pill « 10/12 », popover fermé) + `inv1-demo22-journal-moteur.log` (uniquement `[bmad-watch]` ; aucun `.jsonl` neuf dans `_bmad-output/chat/` après lancement → INV-1 tient). **P8 trouvé par la démo** (triage ligne 27) : le corps du popover se peignait à la hauteur de la capacité (`n_lignes × h_row`) au lieu des candidats peints — un seul candidat ouvrait un corps de N lignes vides ; visible uniquement en capture live. Correctif dashboard.rs (`(candidates.len().min(n_lignes) as f32) * h_row`) + pin source `corps_popover_hauteur_des_candidats_non_de_la_capacite` ; suite 316 passed, `cargo build` propre. Patch appliqué DIRECTEMENT par l'orchestrateur (non routé au subagent 13f0ab04) : `session_control` non disponible dans ce context window — disclosed ici et ligne 27 du tri. **Nuance rescan** (triage ligne 28, préexistante E14) : un module installé sous `.agents/skills/` seul ne rescanne pas le roster dashboard (rescan lié aux snapshots ARBRES + fin de tour) ; la démo a exigé un événement `_bmad-output/` ; mêmes 4 sites de rescan au baseline e48b47f → pas une régression S1 → DEFER.

## Plan Change Log

- **2026-12-28 (post-build — décision Gilles)** : Quinn/Rita/Leo réifiés en VRAIS agents — module
  `.agents/skills/bmod-cast-gilles/roster.toml` + skill-dirs `quinn`/`rita`/`leo` — et dé-tagués au
  comp (`cockpit-flux-conversation.html`, tag « (démo) » retiré des trois rôles). Roster 9 → 12 :
  `SEED_BOOT` sème `take(MAX_SEATS)` ⇒ table 12/12 « complète » au boot, pill FAINT, pool vide par
  contrat (l'invitation reste le chemin d'entrée des futurs modules). Preuve + notes :
  `_bmad-output/evidence-cast-gilles/`. Si Gilles voulait plutôt les 3 en CANDIDATS invitable avec
  9 assis (forme du comp), c'est une décision produit sur le semis (matrice gelée `take(MAX_SEATS)`) —
  à tracer explicitement, pas inventée ici.
- **2026-12-28 (semis raffiné — décision Gilles, clarifiée)** : « 9 par défaut, les 3 autres via
  le menu Inviter un agent » — le semis au boot ne sème plus `roster.take(MAX_SEATS)` mais les
  membres des modules INSTALLÉS (`bmod.toml` à côté du `roster.toml`, sémantique roster.py) ; les
  membres de modules sans record (`bmod-cast-gilles`) attendent dans le POOL d'invitation. Code :
  `Membre.module`/`module_installe` (bmad-core `roster.rs`), `semis_sieges` filtré (dashboard.rs) +
  tests `parse_module_non_installe_flag` / `semis_installe_seul_pool_custom`. Suite 317 + core verts.
  Preuve live : boot 9 assis → popover 3 candidats → assise 10/12 (`evidence-cast-gilles/`).

## Review Triage Log

Revue thorough (4 lenses, sessions Bionic indépendantes, itération 0). Préambule : les correctifs de
l'audit matrice step-03 (3 tests ajoutés + référence résiduelle « Sessions » corrigée) sont consignés
en Implementation Notes ; ils précèdent ce tri. Verdicts rendus par l'orchestrateur (sévérités des
lenses disregarded). Routes : P1..P7 = patch (reprise du subagent d'implémentation 13f0ab04) ;
DEMO = preuve visuelle live post-patch (règle repo) ; DEFER = deferred-work.md.

| # | Lens — finding | Verdict | Evidence / route |
|---|----------------|---------|------------------|
| 1 | blind — reprise/relecture inatteignable, « relisible depuis le ledger » promesse orpheline | `false` | Le 3e temps ne peut pas se peindre en prod : son seul producteur (`appliquer_relecture`) est retiré (allow daté) ; la relisibilité du ledger existe via la vue Documents (fichiers `_bmad-output/chat/`) ; le retrait de la surface de reprise est une décision du Never gelé (Parked), tracée tickets.toml → S3. Rejeté. |
| 2 | blind — trois `#[allow(dead_code)]` sans décision tracée | `false` | Le Code Map du plan ORDONNE la conservation (`CONSERVER : LigneSession, …`) ; chaque allow porte un commentaire daté + la trace Implementation Notes/tickets.toml. Rejeté. |
| 3 | blind — comptage : `asseoir` garde `sieges.len()` brut, pill rend le compte résolu | `medium` | Réel : `n = cartes.len()` (dashboard.rs:1094) ; 12 sièges + 1 membre parti (rescan watcher main.rs:1770) → pill « 11/12 » cliquable mais `asseoir` bloque → échec silencieux de l'invitation ; reachable par churn disque seul. Bonus vérifié : `cartes_table` n'applique AUCUN `take(MAX_SEATS)` — un siège réactivé peut dépasser la capacité 12. → **P1** (garde sur compte résolu + cap rendu, tests churn). |
| 4 | blind — popover sans hauteur max, clamp de haut qui repousse le bas | `medium` | Réel : `h_corps = candidats × 42px` sans borne ; `.max(stage.top()+8p)` ne descend que le haut (hauteur fixe → le bas déborde sur pill/table) ; roster ≥ ~20 plausible. Même défaut que #14/#17. → **P2** (cap + arrêt honnête, précédent du panneau retiré « scroll en P4 »). |
| 5 | blind — échec silencieux de l'assise (bool `asseoir` ignoré) | `false` | Garde inatteignable via l'UI : asseoir ferme le popover (la table ne se remplit pas pendant son ouverture) ; le geste ne porte que des codes peints depuis le roster courant, validé contre le MÊME roster dans le même `update()` — la branche d'échec est un contrat de fonction pure, testé. Rejeté. |
| 6 | blind — `invopop_ouvert` persiste hors clic / pas d'Esc | `false` | Never gelé « pas de raccourci clavier nouveau » + Design Notes « pas d'Esc ni de stop clavier (tracé, pas deviné) » ; tout clic pointeur referme ; la persistance à travers les changements de pile est un état honnête. Rejeté. |
| 7 | blind — couverture REQ-02 plus étroite que la matrice (palette etc. unpinnés) | `false` | Les seules surfaces de liste/sélecteur de sessions étaient le panneau + sélecteur dans rail.rs/main.rs (pinnés absents par `panneau_sessions_absent_du_code`) ; zero hits identifiants sur tout le dépôt (vérifié audit step-03) ; les autres vues n'ont jamais listé de sessions. Rejeté. |
| 8 | blind — régression rescan live du roster (plus de scan à l'ouverture) | `false` | Contredit par le code existant hors diff : main.rs:1768-1770 (E14) — `dash.rescanner` à CHAQUE snapshot watcher vN ; un module installé en cours de run arrive par le watcher → roster frais → pool. Le lens ne voyait que le diff. Rejeté. |
| 9 | blind — doc `ouvrir_discussion_agent` surpromise (popover) | `low` | Réel : le commentaire mis à jour affirme que le choix popover passe par la surface ; SEAT_AGENT n'appelle que `asseoir` + fermeture (main.rs:2291-2298). → **P6** (correction directe du commentaire). |
| 10 | blind — preuve INV-1 adossée à `/tmp/bmad-rail-nu-app.log` | `low` | Réel : log existant (1 747 o) mais /tmp éphémère ; règle repo 2026-12-27 : artefacts conservés dans `_bmad-output/`. → **P7a** (copie dans evidence + citation README). |
| 11 | blind — en-tête « Candidats au siège » + troncatures non tracés au comp | `false` | Le comp LIT littéralement `Candidats au siège` (cockpit-flux-conversation.html:448) ; troncatures 18/22 = adaptation layout dans les 250 px du comp via l'idiome `tronquer` établis — aucune invention. Rejeté. |
| 12 | blind — effet de bord dans la peinture (`clic_hors` mute `etat`) | `false` | Sanctionné par Design Notes + commentaire main.rs (« la fermeture par clic-hors vit dans la peinture ») ; `ui.interact` en peinture EST le modèle d'input du dépôt ; booléen unique, contrat pinné. Rejeté. |
| 13 | blind — fichiers ajoutés sans saut de ligne final (plan, README) | `low` | Réel (marqueurs « No newline at end of file » au diff). → **P7b**. |
| 14 | edge — hauteur popover non bornée (lignes hors écran cliquables) | `medium` | Même défaut que #4 (groupe P2). |
| 15 | edge — `W_POPOVER_VIDE` affiché quand le roster est VIDE (copy fausse) | `medium` | Réel : projet vide → candidates vides pour une AUTRE raison → « les agents du disque sont déjà à la table » faux (table 0/12, pill cliquable) ; l'ancien code distinguait `W_ROSTER_VIDE`. → **P3** (branche roster-vide, wording intérimaire descriptif final à Sally, tracé Design Notes). |
| 16 | edge — lignes popover sans gate `actif` (clic à travers une couche couvrante) | `low` | Déclencheur invraisemblable (clic à l'aveugle à travers backdrop opaque) ; même pattern non gating que les tuiles de table (préexistant, shippé) ; correctif = gate d'occlusion (nouvelle surface) → rejeté (règle low : correctif > direct). |
| 17 | edge — clamp `rect_pop` repousse le bas hors stage | `medium` | Même défaut que #4 (groupe P2). |
| 18 | verification-gap — câblage `semer_sieges()` boot/reset unpinné (REQ-03 SEED_BOOT) | `medium` | Pré-vérifié (lens) : supprimer/inverser l'un des deux appels main.rs (967-969, 1213-1215) garde la suite verte → table vide au boot. Même cause racine que #19 (câblage sièges main.rs unpinné). → **P4** (pins ordre rescanner→semer, idiome find-based). |
| 19 | verification-gap — résolution `agent_clic` par sièges unpinnée | `medium` | Pré-vérifié (lens) : retour à `dash.roster.get(i)` vert ; divergence démontrée dès qu'un candidat hors-préfixe est assis (sièges `[a0,a1,a2,a4..a11,a15]` → carte 11 = a15 peinte, dispatch ouvrirait a12). → **P4** (pin `dashboard::membres_assis(&dash.sieges` au dispatch). |
| 20 | verification-gap — texte `W_SESSION_TERMINEE` unpinné (REQ-09 à moitié couvert) | `medium` | Pré-vérifié (lens) + corroboré intent-alignment : le test wordings ne pinnne que `W_SESSION_EN_COURS` ; `arc_honnetete` compare à la CONSTANTE (tautologie texte) ; revenir à « … depuis Sessions » shippé vert = violation REQ-09. → **P5** (assert_eq texte, idiome ligne 1680). |
| 21 | verification-gap — Other : pins texte-source seuls (state machine popover) | `low` | Vrai comme propriété des pins chaîne ; discipline documentée du dépôt avec compensations (tests purs + preuve visuelle) ; correctif = harness egui headless (nouvelle surface) → rejeté (règle low). |
| 22 | intent-alignment — attentes portées par le rendu vs tests purs/texte/preuve ; SEAT_AGENT jamais exercé visuellement | réel (preuve) | Avec le roster réel 9/9, l'assise est indémontrable en live ; Design Notes bénissent « module roster jetable installé en cours de run » ; rescan watcher vérifié (#8) → le chemin demo fonctionne. Pas un patch code : **DEMO** live post-patch (règle repo revue visuelle), preuve ajoutée à evidence-rail-nu/. |
| 23 | intent-alignment — `agent_clic` « intacts » vs routage modifié | `false` | Comportement préservé (clic tuile → SA fenêtre, via la MÊME résolution pure que la peinture) ; la source de résolution doit suivre les sièges (« conséquence nécessaire de A », Design Notes) ; pinné par `index_carte_eq_index_siege` + P4. Rejeté. |
| 24 | intent-alignment — KEYBOARD_CYCLE « Liste vide = no-op » vacuously satisfied | `false` | Ligne matrice gelée héritée du sélecteur retiré ; le no-op tient par construction (aucune surface clavier popover, par conception) ; aucun défaut. Rejeté. |
| 25 | intent-alignment — critère « suite verte » attesté seulement par le README | `false` | Vérification exécutée step-03/04 : `cargo test -p bmad-ui` 313 passed, `cargo build` propre — le texte du diff ne peut pas porter l'exécution. Rejeté. |
| 26 | orchestrateur — commentaire périmé `pont.rs:131` (« Flag rescan du panneau Sessions » ; le flag alimente désormais le rescan dashboard) | préexistant | Fichier hors context S1 (pont.rs = context S2) → **DEFER** (entrée deferred-work.md). `panneau_projet.rs:1127` = note glyphe historique exacte, pas une entrée. |
| 27 | demo #22 — le corps du popover se peignait à la hauteur de la CAPACITÉ (`n_lignes × h_row`) au lieu du nombre de candidats peints : un seul candidat ouvrait un corps de N lignes vides | réel (preuve visuelle) | Attrapé uniquement par la capture live (capture 13 pré-fix) : les pins texte/purs ne le voient pas. → **P8** (`(candidates.len().min(n_lignes) as f32) * h_row` + pin `corps_popover_hauteur_des_candidats_non_de_la_capacite`, dashboard.rs). Appliqué directement par l'orchestrateur — `session_control` non disponible dans ce context window (non routé au subagent 13f0ab04), disclosed. |
| 28 | demo #22 — nuance rescan : un module installé sous `.agents/skills/` seul ne rafraîchit pas le pool d'invitation (le roster dashboard se rescanne aux snapshots ARBRES `_bmad-output` + fin de tour, main.rs:1771/1850 ; le pump Catalog ne rescanne pas) | préexistant (E14) | Démo live : Catalog vN livré mais pool vide ; rafraîchi seulement après un événement `_bmad-output/`. Mêmes 4 sites de rescan au baseline e48b47f → pas une régression S1 ; la bénédiction démo des Design Notes tient conditionnellement (installation skills + événement suivant). → **DEFER** (deferred-work.md ; décision de câblage en context S2/rescan). |

**Groupement** : #3 seul (P1) ; #4+#14+#17 (P2, même défaut) ; #15 seul (P3) ; #18+#19 (P4, même cause
racine) ; #20 seul (P5) ; #9 seul (P6) ; #10+#13 (P7, même cause : hygiene des artefacts ajoutés —
log /tmp + newlines EOF) ; #22 (DEMO) ; #26 (DEFER) ; #27 seul (P8) ; #28 (DEFER).

**Aucune entrée intent_gap/bad_plan** → pas de loopback ; les patches sont traités par reprise du
subagent d'implémentation, puis vérification complète côté orchestrateur + démo live SEAT_AGENT.

## Design Notes

- **Option A (Gilles 2026-12-28)** : pool = roster non assis ; aujourd'hui vide (9/9) → microcopy
  intérimaire « Aucun candidat au siège pour l'instant — les agents du disque sont déjà à la table. »
  (final à Sally). Chemin d'assise implémenté + testé ; démo live possible via module roster jetable
  installé en cours de run.
- **État vide « disque vide » (revue P3, 2026-12-28)** : roster SANS membre (projet vide, table
  0/12) → `W_POPOVER_VIDE` serait faux (« déjà à la table ») ; branche distincte avec microcopy
  intérimaire `W_POPOVER_ROSTER_VIDE` « Aucun agent trouvé sur le disque pour l'instant. » — elle
  DÉCRIT l'état du disque, aucune guidance inventée (précédent `W_ROSTER_VIDE` du panneau retiré).
  Interim final à Sally — même statut que `W_POPOVER_VIDE`.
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
