---
epic: epic-chat-streaming-fenetre
date: 2026-12-22
verdict: accepted-with-open-items
criteria: declared
headless: true
---

# Rétrospective — epic-chat-streaming-fenetre (E06, P3)

Rétrospective headless (`bmad-retrospective -H`) menée le 2026-12-22 sur l'épique clos la veille
par Sofia (commit `c3a15b6`). Seule écriture de ce run : ce document.

## Epic summary

**Épique** : [epic-chat-streaming-fenetre.md](epic-chat-streaming-fenetre.md) — « Le modèle répond
dans la fenêtre, annulable à tout moment » (P3, risque high). Requirements déclarés
(E06-REQ-01..05, 12 items), Invariants INV-1/INV-2/INV-3, `Done when` en 6 cases cochées à la
clôture, pas d'OKR numérique en source (`okrs: []` — critères de sortie P3 du doc v2.0.0 tiennent
lieu de cibles). Critères **déclarés**, pas profilés.

**Tickets** (`tickets.py status <folder>`, ordre de build) :

| Ref | Titre | Status / state | Covers |
| --- | --- | --- | --- |
| 1.1 | Une conversation live, annulable à tout moment | done / done | E06-REQ-01, -02, -05 · INV-1/2/3 |
| 1.2 | Sessions honnêtes et coût visible | done / done | E06-REQ-03, -04 · INV-2/3 |

`pending_tickets` : **vide** (2/2 done) — aucun ticket inachevé ne force un verdict rejected.
Aucun ticket resté à `built`.

**Trace** (`tickets.py trace <folder>`) : `clean: true` — 5 REQ déclarés, 0 uncoverés, 0 dangling
covers/invariants, 0 dérive, 0 OKR mappé (aucun déclaré), les 2 plans liés sans id manquant.

**Plages de diff** (baselines des plans vérifiées sur l'histoire de HEAD, `git_evidence.py`) :

- S1 : `b365dbd..732331e` — commits `eb62330` (feat chat, 49 fichiers) + `732331e` (décisions board).
- S2 : `732331e..d6ffae4` — commits `d5af274` + `d6ffae4` (53 fichiers).
- Correctif composer (bug backlog accepté done le jour de la clôture) : `ff064df..1370cc9` —
  commit `1370cc9` (`bmad-ui/src/chat.rs` +96/−7).
- **Coupe enregistrée** : les commits E07 (`31b5cf0`, `5c9adca`, `6c2b3b0`, `1a7b42f`, `f595cef`,
  `2e972ff`) et la clôture board (`4d56c35`) sont post-épique et exclus de l'attribution ;
  `53a4cea`/`ff064df`/`c3a15b6` sont des commits board liés à l'épique (docs uniquement).
- Churn code dominant : `bmad-ui/src/chat.rs` (+1284 net en S1, module né), `bmad-engine/src/lib.rs`
  (+851), `bmad-engine/tests/integration.rs` (+602), `bmad-ui/src/rail.rs` (+456 S1 / +467 S2),
  `bmad-core/{roster,wire,sse,ledger}.rs` (nefs). PNG = révisions binaires non mesurées
  (`binary_revisions`, churn au moins égal aux sommes).

**Inventaire des preuves lues** :

- Fichier épique lu en intégralité ; fichiers story 1.1 et 1.2 lus en intégralité ; plans 1.1 et 1.2
  lus en intégralité (frontmatter, `<frozen-after-approval>`, Code Map, Tasks, Implementation
  Notes, Plan Change Log, Review Triage Log 41 lignes S1 / E1–E27 S2, Design Notes, Verification).
- Companions : [ux-epic-chat-natif.md](ux-epic-chat-natif/ux-epic-chat-natif.md) (run UX final,
  résumé/router), [EXPERIENCE.md](ux-epic-chat-natif/EXPERIENCE.md) (contrat porteur, sections
  ancrables), [arch-epic-chat-moteur-texte.md](arch-epic-chat-moteur-texte/arch-epic-chat-moteur-texte.md)
  (AD-1..AD-8 tous `[ADOPTED]`). Fichier initiative non ouvert : aucun `covers` non restaté
  (trace clean).
- Dossiers de run : `ux-epic-chat-natif/` (mockup HTML + 13 captures headless des six états),
  `arch-epic-chat-moteur-texte/`.
- Preuves visuelles : `_bmad-output/evidence-e06-s1-conversation-live/` (31 preuves + README
  mappant chaque capture, limitations d'environnement dites) et
  `_bmad-output/evidence-e06-s2-sessions-cout/` (39 preuves + README, trois vagues documentées) ;
  `_bmad-output/evidence-bug-composer-chat-cadre/` (avant/après du correctif composer).
- Journaux de session : référencés par id dans les plans (sous-agents build `07fc8ca7`, lenses
  `33bca1bc`/`ab2bbb20`/`9aa71d94`/`414f9b04`, vérifications `bc6ee435`/`bb3744e0`) mais **non
  relus** — l'analyse de leçons de process s'appuie sur les consignations datées des plans, pas sur
  les transcripts. Écart dit, jamais tu.

## Findings

Méthode phase 2 : vues agrégées dérivées déterministes (`git_evidence.py`, `wc -l`, grep) + passe
de revue du diff par **trois sessions Bionic indépendantes** (règle AGENTS.md 2026-12-21) —
adversariale (`e88370d3`), edge-cases (`fe66d758`), verification-gap (`e47875df`) — chacune sur le
diff complet de l'épique, chaque claim revérifié par la lentille contre les sources actuelles.
Chaque finding routé ci-dessous a été **re-vérifié à la source par la rétro** (fichiers et lignes
cités reopenés). Les findings des revues thorough S1/S2 (déjà consignées aux plans avec preuves)
sont référencées, pas re-dupliquées.

### Vue agrégée — reconciliation spec ↔ implémentation

- **AGG-1 (déviation acceptée, résolue) — contrat « Composer multi-ligne » contredit au livraison,
  corrigé après revue.** E06-REQ-01 était tenu par des lignes comptées explicitement ; le wrapping
  visuel débordait le cadre (capture Gilles, ticket
  [_bmad-output/backlog/bug-composer-chat-deborde-de-son-cadre.md](../../../../../backlog/bug-composer-chat-deborde-de-son-cadre.md),
  commit `53a4cea`). Corrigé `1370cc9` (mesure par galley enveloppée, plafond six lignes +
  ScrollArea interne, test de régression), preuves avant/après dans
  `_bmad-output/evidence-bug-composer-chat-cadre/`. Disposition : **accept as-is** (résolu et
  cloturé done le jour même) ; leçon process → AI-9.
- **AGG-2 (déviations de pile consignées, ratifiées)** — serde/serde_json dans `bmad-core` malgré
  « zéro dépendance, std seul » : ratifiée Gilles Q2 (`732331e`) ; `libc`, `futures-util`,
  variante `Configurer` : consignées sans objection (plan S1, Implementation Notes). Disposition :
  **accept as-is** (enregistrées pour que les runs suivants ne les re-flaggent plus).
- **AGG-3 (réserve de preuve consignée)** — pulsation du dot live non capturée en revue visuelle
  (injection d'entrée morte dans l'environnement), couverture automatique nominative à la place,
  comme l'exige AGENTS.md (README evidence-e06-s2, Notes de clôture de l'épique). Disposition :
  **accept as-is** (limitation dite explicitement, jamais en silence).
- **AGG-4 (décisions Q1/Q1a/Q2 portées)** — re-sélection en conversation vivante ignorée (Q1a,
  `732331e`), collision reprise = relâchement honnête (Q1a, `d5af274`), débordement Sessions
  accepté P3 avec scroll différé P4 (Q2). Disposition : **accept as-is** (décisions humaines
  datées ; le scroll Sessions reste une dette tracée → AI-8).

### Vue agrégée — architecture / duplication / croissance

- **AGG-5 (duplication) — `est_tokens` vit en deux copies** (`bmad-engine/src/lib.rs:602` et
  `bmad-ui/src/chat.rs:235`) alors que bmad-ui dépend déjà de bmad-engine ; aucun test
  d'équivalence croisée. Déjà rejetée en revue S1 (#13, « risque latent, aucun tort présent »),
  re-flagrée par la lentille verification-gap (F5) — deuxième occurrence = leçon process.
  Disposition : **defer** → AI-7.
- **AGG-6 (croissance, observation) — `rail.rs` 2 301 lignes et `main.rs` 2 452 lignes** après
  l'épique (+456/+467 net sur rail, +217/+107 sur main), `chat.rs` né à 1 492 lignes. Pas un
  god-class au sens strict (modules découpés par panneau, discipline `#[cfg(test)]` respectée) mais
  la glu `main.rs` concentre tout le câblage moteur↔UI sans test (voir VF-1). Disposition :
  observé, routing via AI-9.
- **AGG-7 (divergence de patterns) — les commentaires promettent plus que ce qui est testé.**
  Trois occurrences convergentes : « la suite garde LE routage réel » (E8, `d5af274` — faux pour
  les call sites, VF-2), « `scroll_to_rect` sur chaque saisie » (part2 — inexistant dans le code,
 VF-4), « estimation conservative » (`est_tokens` — faux hors scripts latins, AE-6). Disposition :
  leçon process → AI-9 (un claim de garantie dans un commentaire doit être gardé par un test ou
  reformulé).
- **Architecture delta** : aucune violation de layering introduite — `bmad-core` reste sans I/O en
  écriture (serde ratifiée AGG-2), `bmad-engine` seul writer du ledger, UI synchrone via mpsc std
  (AD-2), aucun cycle. Dérivé des fichiers changés de la plage S1+S2 (pas d'outil de graphe de
  deps Rust lancé — périmètre réduit, dit).

### Lentille adversariale (session `e88370d3`)

- **AE-1 {high} — les réponses assistant ne sont jamais poussées dans l'historique de session :
  contexte multi-tours cassé en session vivante.** Re-vérifié à la source : le seul `push` de
  production dans `historique` est `MessageWire::user` (`bmad-engine/src/lib.rs:570`) ; `MessageWire::assistant`
  n'existe hors tests qu'à la ligne 954 (test `assembler`) ; le chemin « Tour sain » écrit la ligne
  `message{role:"assistant"}` au **ledger** (~lib.rs:801-813) sans aucun `historique.push`. À la
  reprise S2, `charger_historique` (lib.rs:422-444) recharge les assistant du ledger — incohérence
  flagrante : session relue = contexte complet, session vivante = jamais vu ses propres réponses.
  Dès le 2ᵉ tour d'un même handle, le modèle reçoit `[system, user1, user2…]`. Aucun test ne le
  détecte : tous les tests d'intégration font UN tour par handle (vérifié : 15 cas, un seul
  « premier/suite » qui passe par la reprise/ledger). Contrat : arch-epic « historique = ledger relu
  + messages de la session courante ». Disposition : **fix now** → AI-1 (ticket neuf, avant toute
  démo multi-tours P4).
- **AE-2 {medium} — fermer l'app en plein streaming fait disparaître le partiel du ledger.**
  Re-vérifié : `shutdown` (lib.rs:396-415) n'écrit que `session_end{raison:"app_exit"}` par session ;
  le runtime est droppé dès que `boucle_commandes` retourne (lib.rs:182-186, commentaire « Runtime
  droppé ici »), ce qui annule les tâches `tour` en vol **sans écrire leur `texte` accumulé** —
  `acquitter_annulation` n'est appelable que depuis l'bras `annulation.changed()` du `select!`.
  Le `Drop` de l'app (main.rs:1116) envoie `Quitter` sans garde de phase. Résultat : ledger final
  = `message{user}` + `session_end`, sans le partiel affiché à l'écran — la règle d'or est violée
  sur ce chemin précis (les chemins abort/erreur classiques sont couverts et testés).
  Disposition : **fix now** → AI-2.
- **AE-3 {medium} — après un échec d'ouverture du ledger, la session est morte à vie.**
  Re-vérifié : `preparer_envoi` fait `registre.attente.lock()…remove(session)?` (lib.rs:502) —
  l'attente est **consommée avant** d'ouvrir le writer ; le bras `Err` émet
  `TourErreur{ErreurFlux{code:"ledger_inaccessible"}}` puis `return None` (~lib.rs:520-536). Tout
  `Envoyer` ultérieur : attente épuisée → `remove(session)?` → `None` **silencieux, sans événement**
  ; le shell a déjà poussé la bulle utilisateur et posé `Phase::Attente` → trois points sans fin,
  « Arrêt en cours… » sans acquit. Seule évasion : « Reprendre » via une ligne Sessions.
  Disposition : **fix now** → AI-3 (avec le test de reprise dégradée VF-10).
- **AE-4 {medium} — la phase connexion/en-têtes n'a ni timeout global ni annulation.**
  Re-vérifié : `requete.send().await` (lib.rs:698) sans enveloppe `tokio::time::timeout` ; seul
  garde-fou, `connect_timeout(timeout_s)` (lib.rs:686) qui ne couvre que l'établissement TCP ; le
  `select!` avec annulation n'existe que dans la boucle de flux. Un serveur qui accepte le TCP puis
  se tait fige l'UI en Attente indéfiniment et « ■ Arrêter » n'a aucun effet — contre AD-3
  (« connexion = `timeout_s` ») et le contrat d'annulation. Le test `timeout_par_frame` ne couvre
  que l'idle APRÈS en-têtes. Disposition : **fix now** → AI-4.
- **AE-5 {low} — course `Annuler` / prologue du tour** (concordance avec EC-1, ci-dessous).
  Disposition : fusionnée dans EC-1 → AI-5.
- **AE-6 {low} — `est_tokens` clamé « conservative » ne l'est pas hors scripts latins** (chinois ≈
  1-2 tokens/caractère vs /3) : le gate budget peut sous-estimer le coût réel. Sans conséquence
  pour la cible P3 française, mais le mot du contrat est faux en l'état. Disposition : **defer**
  (documenter « estimé pour textes latins » ou pondérer — à arbitrer avec la calibration budget,
  open question existante) → AI-8.
- **AE-7 {low} — comptes du panneau Sessions périmés après annulation/erreur** (concordance avec
  VF-9). Disposition : fusionnée dans VF-9 → AI-6.
- **Écarts rejetés par la lentille sur réfutation** (enregistrés pour ne pas re-flagger) : ordre
  `session_end`/acquit du relâchement E5 (choix documenté Q1a, testé
  `reprise_pendant_tour_vivant_annule_sans_contamination`) ; « `ecrire_ligne` avale en silence »
  (serde ne peut pas échouer sur ces types) ; collision d'id ledger / traversée de chemin via
  `reprise` (`file_stem` sans `/`, un seul process).

### Lentille edge-cases (session `fe66d758`)

- **EC-1 {medium} — course `Annuler`/prologue : l'annulation peut être effacée par `send(false)`.**
  Concordance adversariale (AE-5). Re-vérifié : `Annuler` pose le watch à `true` (lib.rs:387) ; le
  prologue de `tour()` fait `send(false)` puis `subscribe()` (lib.rs:661-663) ; sur runtime
  current-thread, une `Annuler` traitée avant le premier poll de la tâche spawnée est écrasée.
  Fenêtre étroite, auto-réparante (`TourFini` ramène en Repos), mais le contrat AD-3 « acquitté par
  `TourAnnule` » est violé sans acquit. Non reproduit à l'exécution (statique, dit par la lentille).
  Disposition : **fix now** → AI-5 (watch par tour ou epoch, plutôt qu'une valeur booléenne
  réinitialisée).
- **EC-2 {low} — ordre ledger au relâchement : `session_end{user}` écrit avant `message{partiel}` +
  `turn_abort` du tour en vol** (lib.rs:454-462 vs acquitter_annulation lib.rs:885+) ; le vieux
  fichier ne se termine plus par `session_end`. Adversariale : écarté (choix documenté E5/Q1a,
  relecture honnête intacte). Arbitrage rétro : **accept as-is** avec une note — tout lecteur
  futur traitant `session_end` comme ligne terminale raterait l'acquit ; à documenter comme contrat
  du fichier ou à réordonner quand la surface ledger sera industrialisée (P4). Pas d'action P3.
- **EC-3 {low} — sessions au-delà du viewport tronquées sans scroll** (rail.rs:1034-1035, 1170 —
  `break` commenté « scroll en P4 »). Report assumé par la décision Q2 de Gilles ; mais sans
  rotation/purge du ledger (INV-3), le nombre de sessions croît indéfiniment — dès ~15 sessions,
  des sessions deviennent inaccessibles. Disposition : **defer** (dette tracée) → AI-8.
- **EC-4 {low} — tofu Unicode sur contenu modèle arbitraire** : aucune police chargée au-delà de
  l'embarquée (grep `Fonts`/`FontData` dans bmad-ui : 0) ; le projet ne contourne le problème que
  pour les glyphes statiques (reglages.rs:353). Famille du différé F4 (couverture de fonte,
  deferred-work.md). Disposition : **defer** → AI-8.
- **EC-5 {low} — jeton long non cassable peut dépasser la bulle** : `largeur_bulle` bornée seulement
  par `largeur_dispo` (chat.rs:719), pas par `max_largeur` (78 %/560 px, chat.rs:710) ; epaint ne
  casse pas les mots latins plus longs que la ligne. Inférence statique sur egui 0.31 — **à
  confirmer par vérification visuelle** (message d'un jeton de 600 caractères), non fait dans cette
  rétro. Disposition : **defer** avec vérification reportée → AI-8.
- **EC-6 {low} — réponse vide `[DONE]` sans contenu** : ligne `message{contenu:""}` + `turn_done{0}`
  écrites au ledger (chemin sain sans test `texte.is_empty()`, lib.rs:801-813) et conservées par
  `relire_fil` (ledger.rs:226-235) → bulle vide à la relecture ; asymétrie avec `charger_historique`
  qui saute les contenus vides. Cosmétique, serveur dégénéré seulement. Disposition : **defer** →
  AI-8 (lot hygiene avec AI-1).
- **Claims edge-cases écartés sur preuve** (enregistrés) : ledger corrompu/JSON invalide (tests
  `relecture_defensive`, `resume_ledger_corrompu_isole`, whitelist rôle + contenu vide), ts
  multioctet / coupe TCP en plein caractère (`frame_coupee_en_pli_milieu_recomposee`), frames SSE
  dégénérées (keep-alive, commentaires, `[DONE]` espacé, `LIGNE_SSE_MAX` 4 MiB + tests),
  annulation en plein flux hors EC-1 (`annulation_en_plin_flux` + preuve fermeture TCP), reprise
  pendant tour vivant (garde `relache` + test 300 ms de silence), composer 6 lignes (clamp +
  test part2), bornes de buffer. La règle d'or et l'esprit EDGE_CORRUPT tiennent partout vérifié.

### Lentille verification-gap (session `e47875df`)

- **VF-1 {high} — la glu moteur↔UI de `main.rs` n'a ZÉRO couverture de test.** Re-vérifié : les
  seuls modules de test de main.rs sont `tests_statut_barre` (l.2215), `tests_ping_invalidation`
  (l.2293), `tests_area_couche_clic` (l.2343) — aucun ne touche le code E06 ; `sessions_a_rescanner`
  : 16 occurrences toutes dans main.rs. Tout le câblage (pompage événements → `chat::appliquer`,
  mapping vivacité, rescan Sessions, push bulle utilisateur sur envoi, renvoi `Configurer`,
  `Drop` → `Quitter`) vit dans un binaire non testable en l'état : une régression du dispatch
  (ordre du drain, bulle doublée, `Configurer` oubliée) resterait invisible pour la suite verte.
  INV-1/INV-2 côté utilisateur ne sont prouvées que par les fonctions pures, le moteur et les
  captures. Disposition : **fix now (process)** → AI-9.
- **VF-2 {medium} — le claim E8 « supprimer/inverser un bras et la suite devient rouge » est faux
  pour les call sites.** Les tests `tests_glue_pures` (rail.rs) n'instrumentent que les fonctions
  pures en isolation ; supprimer l'appel main.rs:659/670/1055 ou inverser un bras au call site ne
  casse aucun test. Même racine que VF-1. Disposition : fusionnée dans AI-9.
- **VF-3 {medium} — quatre branches d'échec moteur livrées sans test** : gate budget
  (`ErreurFlux{code:"budget"}`, lib.rs:670), `modele_non_choisi` (lib.rs:679),
  `ledger_inaccessible` (lib.rs:530 — chemin de défaillance directement lié à INV-3), timeout de
  CONNEXION `e.is_timeout()` (lib.rs:701). Les wordings UI correspondants sont testés
  (`chat.rs wordings_figes`) : le contrat est testé des deux côtés SAUF la branche moteur qui le
  déclenche. Disposition : **fix now** → AI-4 (lot de tests branches d'échec).
- **VF-4 {medium} — le défilement du composer au-delà du plafond six lignes n'est prouvé nulle
  part.** Le commentaire part2 (chat.rs:945-947) claim un `scroll_to_rect` délégué à egui ; aucun
  tel appel n'existe dans le code ; le test `composer_suite_le_wrapping_visuel` mesure lignes et
  hauteur, ne peint jamais un TextEdit 2000 mots. Nuance : des captures existent
  (`05-apres-plafond-six-lignes.png`, evidence-bug-composer). Disposition : **defer** — ajouter une
  assertion headless de visibilité de dernière ligne au lot AI-1 ou accepter la preuve visuelle →
  AI-8.
- **VF-5 {low} — duplication `est_tokens`** (= AGG-5). Disposition : → AI-7.
- **VF-6 {low} — géométrie du chat 720×min(600,84vh) clamp 94vw sans test** (rail.rs:811-815 ;
  `geom_couche` testé seulement sur un panneau partagé l.1938). Conformité au contrat visuelle
  uniquement par captures. Disposition : **defer** → AI-8.
- **VF-7 {low} — détection collage NON-TEXTUEL sans test automatisé** (chat.rs:553-558,
  `W_COLLAGE_MUTE`) ; la preuve unique est la capture `26-collage-image-INACCESSIBLE-portal-chord.png`
  dont le titre dit que le geste n'a pas pu être exercé. Famille du différé D1 (F6 presse-papiers
  X11/Wayland). Disposition : **defer** (déjà tracé D1/F6) → AI-8.
- **VF-8 {low} — le chemin réel du reset d'annulation résiduel n'est pas exercisé** : le test
  `annuler_sans_tour_pas_acquit_fantome` envoie `Annuler` avant l'existence de la session (lookup
  raté, watch jamais posé) — la condition que le `send(false)` de lib.rs:661-662 défend
  (Annuler sur session vivante sans tour) n'est jamais testée. Fusionnée avec EC-1 → AI-5.
- **VF-9 {low} — `predicat_rescan` ne couvre que `TourFini`/`SessionCreee`** (rail.rs) ; or
  `TourAnnule`/`TourErreur` ajoutent `message{partiel}` + `turn_abort`/`turn_error` au ledger
  (comptés dans « N messages ») : panneau ouvert en continu = compte périmé après annulation/erreur.
  Concordance adversariale (AE-7). Disposition : **fix now (trivial)** → AI-6.
- **VF-10 {low} — reprise sur fichier absent/corrompu sans test côté moteur** : les trois tests de
  reprise (integration.rs:611/681/745) écrivent tous le fichier avant ; le repli
  `unwrap_or_default()` (lib.rs:504-508) n'est jamais exercé. Disposition : **fix now** avec AI-3.
- **Claim écarté sur réfutation** : les fonctions pures E8 seraient des « copies décoratives » —
  faux, elles sont réellement appelées (main.rs:659/670/1055) ; seul le sur-claim de garantie est
  un finding (VF-2).

### Consolidation

Doublons fusionnés : AE-5+EC-1+VF-8 (course annulation), AE-7+VF-9 (rescan), AGG-5+VF-5
(duplication), VF-1+VF-2 (glu non testée). Aucun finding high sans source vérifiée ; tous les
findings routés ci-dessus ont été re-vérifiés à la source par cette rétro. Les revues thorough
déjà consignées aux plans S1 (41 lignes triées, 16 patches P1–P14) et S2 (E1–E27, 11 patches +
Q1/Q2) ne sont pas re-comptées ; leurs différés (D1, D2, F4, F6, E12, Exit-placeholder) vivent
dans [deferred-work.md](../../../../deferred-work.md).

## Behavior verification

Exercé dans ce run (2026-12-22, binaire `target/debug/bmad-ui` au HEAD `4d56c35`, fenêtre
BMAStudio 1280×800, Wayland/GNOME, MCP computer-use-linux) :

- **Boot** — app lancée, catalogue rendu, **aucun appel modèle ni nouveau fichier ledger au boot**
  (spot-check INV-1 : `ls _bmad-output/chat/` inchangé après ouverture) — captures de boot dans le
  scratchpad de la rétro (non consignées au dépôt, ce run n'y écrit rien d'autre que ce document).
- **Navigation clavier + panneau Sessions** — Tab×5 + Entrée ouvrent le panneau Sessions ; les
  lignes sont relues du disque (ledger réel), dots honnêtes (FAINT — aucune session vivante),
  comptes « N messages · X tok » présents ; Échap referme. Effet observable conforme au contrat
  E06-REQ-03 et aux captures `fix-04`/`02` des preuves S2.
- **Fermeture** — app terminée par SIGTERM (le chemin `Drop` → `Quitter` → `session_end{app_exit}`
  n'a pas été exercé par cette fermeture ; il est couvert par les tests S1 et les captures dated).

**Non re-exercé dans ce run, dit explicitement** : les flux chat vivants (envoi, streaming,
annulation, Réessayer, reprise K4) — la route pointeur du portail d'entrée est morte dans cet
environnement (documentée aux vagues S2, README evidence-e06-s2) et un tour réel consommerait des
tokens sans geste de démo planifié. Ces flux restent couverts par : les 70 captures dated
evidence-e06-s1/s2 (tour réel LM Studio ttft_ms 65 / tok_s 165, annulation contre stub lent avec
partiel conservé, serveur coupé en pleine réponse → erreur typée + Réessayer), les 157 tests verts
au commit de clôture, et le spot-check ci-dessus. La revue visuelle AGENTS.md de l'épique a été
menée aux builds S1/S2/correctif avec limitations dites — cette rétro la complète, ne la remplace
pas.

## Previous-retro follow-through

Aucun fichier `*retrospective*.md` n'existe nulle part dans l'arbre du dépôt (recherche
`find _bmad-output -name "*retrospective*.md"`, 2026-12-22) : E06 est le premier épique rétrospecté
de ce programme. Il n'y avait **rien à suivre** — fichier absent, pas « aucun item en souffrance ».

## Action items

Tous **proposés, pas appliqués** (run headless ; le humain décide). Owners indiqués ; l'exécution
passe par la lane de dev normale (`bmad-build`), le slicing par Sofia (`bmad-agent-po`).

1. **AI-1 (fix now, high) — historique assistant manquant en session vivante.** Pousser la réponse
   finale du tour dans `session.historique` au chemin sain (`bmad-engine/src/lib.rs`, chemin
   « Tour sain » ~l.801) + test d'intégration « deux tours consécutifs sur le MÊME handle : la
   requête du tour 2 contient la réponse du tour 1 ». Source : AE-1. Owner : dev (ticket neuf,
   avant toute démo multi-tours P4).
2. **AI-2 (fix now, medium) — règle d'or au shutdown.** Écrire le partiel des tours en vol (ou
   attendre l'acquit d'annulation) avant le drop du runtime dans `shutdown` ; test : fermer avec un
   tour en vol → `message{partiel}` présent au ledger avant `session_end`. Source : AE-2.
3. **AI-3 (fix now, medium) — résilience après `ledger_inaccessible`.** Ne pas laisser la session
   morte à vie (recréer l'attente ou émettre un état réutilisable) + tests reprise fichier absent /
   corrompu côté moteur. Source : AE-3 + VF-10.
4. **AI-4 (fix now, medium) — phase connexion bornée et annulable + branches d'échec testées.**
   Envelopper `requete.send()` dans `timeout(timeout_s)` et rendre `Annuler` efficace avant le
   flux ; ajouter les tests des branches `budget`, `modele_non_choisi`, `ledger_inaccessible`,
   timeout connexion. Source : AE-4 + VF-3.
5. **AI-5 (fix now, low) — course annulation/prologue.** Watch d'annulation par tour (ou epoch) au
   lieu du `send(false)` réinitialisant ; test Annuler-sur-session-vivante-sans-tour puis Envoyer.
   Source : EC-1 + AE-5 + VF-8.
6. **AI-6 (fix now, low) — rescan Sessions après annulation/erreur.** Ajouter `TourAnnule` et
   `TourErreur` au `predicat_rescan` + assertion de fraîcheur. Source : VF-9 + AE-7. Correctif
   d'une ligne gardé par test.
7. **AI-7 (defer) — source unique pour `est_tokens`.** Promouvoir la formule en
   `bmad-engine::est_tokens` consommée par `chat.rs` (dépendance déjà présente) ou assert
   d'équivalence croisée. Source : AGG-5 + VF-5 ; deuxième occurrence après le rejet S1 #13.
8. **AI-8 (defer, lot dette tracée)** — sans nouvelle investigation : scroll Sessions > viewport
   (Q2, P4) ; tofu/CJK contenu modèle (famille F4) ; collage image + presse-papiers Wayland
   (D1/F6) ; overflow bulle jeton long — **vérification visuelle à faire** (jeton 600 caractères,
   EC-5) ; défilement composer > 6 lignes : assertion headless ou capture (VF-4) ; ligne assistant
   vide au ledger (EC-6) ; géométrie chat sans test (VF-6) ; ordre `session_end`/acquit au
   relâchement à documenter comme contrat (EC-2) ; `est_tokens` « conservative » hors latin à
   recouper avec la calibration budget (AE-6, open question existante).
9. **AI-9 (process) — rendre la glu UI testable et honnête dans ses claims.** Leçon racine de
   VF-1/VF-2/AGG-7 : extraire le câblage E06 de `main.rs` en fonctions/modules testables (harnais
   headless existe déjà pour les panneaux) ou accepter explicitement la glu comme surface
   captures-seules et le dire aux plans ; et en revue, exiger qu'un commentaire de garantie
   (« la suite devient rouge », « scroll_to_rect », « conservative ») soit gardé par un test ou
   reformulé. Leçon adjacente de AE-1 : la matrice de tests « un tour par handle » a rendu le
   trou multi-tours invisible — ajouter au gabarit de story un cas « deux tours consécutifs même
   session » dès qu'un contrat parle de conversation.

## Decision records

Run headless : **seulement des propositions**, rien d'écrit (la règle headless n'écite qu'après
approbation humaine ; committing est au user). Candidats passant le test (difficile à renverser,
surprenant sans contexte, trade-off réel, déjà registres nulle part ailleurs) :

1. **serde dans `bmad-core`** (déviation de la frontière « std seul », ratifiée Gilles Q2,
   commit `732331e`, plans S1 Implementation Notes / Review Triage #39) — candidat ADR
   `adr-core-serde.md`. Non écrit (headless).
2. **Collision reprise = relâchement honnête** (Q1a Gilles 2026-12-22 : `session_end{raison:"user"}`
   + annulation du tour en vol + garde de contamination `relache`, commit `d5af274`, plan S2 bloc
   « Decision Gilles ») — candidat ADR `adr-reprise-relachement-honnete.md`. Non écrit (headless).
3. **Quantité tokens = complétion seule, en-tête et ligne cohérentes** (correctif P3 de S1 #10 +
   Design Notes S2, commit `eb62330`) — candidat ADR `adr-quantite-tokens-completion.md`. Non
   écrit (headless).

Les AD-1..AD-8 ne sont pas des candidats : déjà registés dans
[arch-epic-chat-moteur-texte.md](arch-epic-chat-moteur-texte/arch-epic-chat-moteur-texte.md).

## Acceptance verdict

**accepted-with-open-items** — critères **déclarés** (Requirements E06-REQ-01..05 + `Done when` en
6 cases + invariants INV-1/2/3), aucun OKR numérique en source.

Évidence pour :

- `pending_tickets` vide (1.1 et 1.2 `done`) — aucune livraison inachevée.
- Les 6 « Done when » cochés un par un contre les preuves à la clôture (`c3a15b6`, vérification
  indépendante sessions `bc6ee435`/`bb3744e0`) : conversation fluide contre LM Studio réel
  (ttft_ms 65, tok_s 165 au ledger), annulation avec règle d'or prouvée contre stub lent, sessions
  relues du ledger (cycle fermeture/relance), métrique tokens « 241 tok » usage serveur + totaux,
  latence consignée sans surface UI, revue visuelle AGENTS.md avec 70 captures dated.
- Trace `tickets.py` clean ; 157 tests verts au commit de clôture (138 baseline S1 → 153 → 156 →
  157), 0 warning ; spot-check behavior de ce run conforme (boot sans appel, Sessions relues du
  disque).

Pourquoi pas **accepted** : des findings nommés restent ouverts et routés — dont un **high**
(AE-1, contexte multi-tours vide en session vivante, défaut fonctionnel réel hors des critères
déclarés mais sur le produit même « conversation fluide ») et quatre medium (AE-2/3/4, EC-1, VF-1/3)
— tous tracés en action items. Pourquoi pas **rejected** : aucun critère de l'épique n'est
méconnu par l'évidence ; les trous trouvés sont sur des chemins que les critères ne promettaient
pas explicitement (multi-tours vivants, shutdown en plein flux, panne ledger, timeout en-têtes) ou
sont des dettes déjà différées et tracées.

Verdict machine rendu **sans décision humaine** (run headless) — Gilles peut renverser dans un sens
ou l'autre. La clôture de l'épique reste celle de Sofia (déjà faite) ; ce document ne change aucun
statut.

## Open questions

- **AE-1 dans quel lot ?** Le contexte multi-tours vivants relève-t-il d'un correctif P3.5 immédiat
  ou du premier ticket P4 ? La rétro propose « avant toute démo multi-tours » sans trancher la
  prior programme (décision humaine).
- **Calibration budget (existante, non bloquant)** — constante 16 384 provisoire (AD-6) et le mot
  « conservative » de `est_tokens` hors latin (AE-6) se règlent ensemble au spike « chiffrage
  budgets de contexte » déjà ouvert au board (`4d56c35`).
- **VF-4 / EC-5** — deux comportements UI reposant sur des inférences egui non prouvées
  (défilement composer > 6 lignes, overflow jeton long) : une passe visuelle dédiée les tranche.
- Les journaux de session des builds (ids consignés aux plans) n'ont pas été relus : une leçon de
  process pourrait s.y trouver que les consignations des plans ne portent pas.

## Assumptions

Choix faits sans l'utilisateur dans ce run headless :

1. **Épique résolu par l'argument d'invocation** (dossier donné explicitement) — pas d'offre ni de
   sélection ; `tickets.py status <folder>` exécuté sur ce dossier, `pending_tickets` vide.
2. **Phase 3 (discussion d'équipe) sautée** — règle headless.
3. **Passe de revue phase 2** — le workflow demande `bmad-review`/lentilles indépendantes sur le
   diff de l'épique ; conforme à la règle du dépôt AGENTS.md (2026-12-21), trois lentilles lancées
   comme **sessions Bionic indépendantes** (`session_control.create_session` sans `--model`, puis
   `wait_for_session` + `read_session`) : `e88370d3` adversariale, `fe66d758` edge-cases,
   `e47875df` verification-gap, chacune sur le diff `b365dbd..d6ffae4` + `1370cc9` (fichiers de
   diff générés dans le scratchpad, jamais dans le dépôt). Le verdict machine et chaque item
   proposé (AI-1..AI-9, 3 candidats ADR non écrits) sont rendus sans décision humaine — le humain
   peut renverser.
4. **Plages de diff** — ordonnancement par baselines de plans (b365dbd < 732331e, toutes deux sur
   l'histoire de HEAD) ; plage S2 coupée à `d6ffae4` + commit isolé `1370cc9`, commits E07 et
   clôture board exclus de l'attribution épique (coupe enregistrée en Epic summary).
5. **Behavior check** — limité au boot + navigation clavier + ouverture Sessions (route pointeur
   morte dans cet environnement, dite) ; aucun tour réel rejoué (consommation de tokens sans geste
   de démo planifié) ; l'évidence dated des builds S1/S2 fait foi, cette passe la complète.
6. **Vues agrégées** — dérivées en ligne (scripts déterministes + grep/lecture), pas de délégation
   pour cette sous-partie ; l'outil de graphe de dépendances Rust n'a pas été lancé (périmètre
   réduit, dit en AGG architecture delta).
7. **Écriture unique** — seul ce document a été écrit dans le dépôt ; aucun ticket, plan, story,
   fichier d'épique modifié, aucun `tickets.py mark`, aucun commit. Les captures de ce run vivent
   dans le scratchpad de session, pas dans le dépôt.