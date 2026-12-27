# Chronique des sessions initiales — BMAD-UX / bma-studio

**Période couverte :** du premier commit du dépôt (`99a31d8`, 2026-12-15 23:48 ; plus
ancienne trace filesystem du dossier : `.agents/`, 2026-12-15 20:40) → 2026-12-21 21:18
(début de la convention de journalisation des sessions dans `_bmad-output/chat/`).

**Compilée le :** 2026-12-27, par Sally (bmad-agent-ux-designer), à la demande de Gilles.

**Contrat de cette chronique (imposé par Gilles) :** tout est repris de l'existant —
git, artefacts committés, notes basic-memory. **Rien n'est inventé.** Où une source se
tait, la chronique le dit. Le contenu des dialogues de ces séances n'est pas
récupérable ; seuls leurs effets attestés sont consignés.

---

## État de conservation (constats au 2026-12-27)

1. **Aucun transcript brut** des séances du 15 au 21 décembre 2026 n'existe. La
   convention de journalisation `_bmad-output/chat/*.jsonl` ne commence que le
   **2026-12-21 à 21:18** (premier fichier : `chat/20261221-211848-10f7.jsonl`,
   `session_start` agent `bmad-agent-architect`, modèle `qwen4-35b-a3b`).
2. **Le store de sessions de l'app Bionic** ne listait au 2026-12-27 que 8 sessions
   du projet BMAD-UX, toutes très récentes (27 décembre, dont la session courante) ;
   les séances initiales n'y figurent plus.
3. **Ce qui subsiste de la période initiale :**
   - l'historique git : **82 commits** entre `99a31d8` (2026-12-15 23:48) et
     `b365dbd` (2026-12-21 20:44) ;
   - les artefacts UX/planification/addresses de preuve committés dans
     `_bmad-output/` (détail par jour ci-dessous) ;
   - deux règles codifiées le jour même dans `AGENTS.md` et doublées en notes
     basic-memory projet `main`.

## Méthode

Chaque entrée ci-dessous est sourcée : hash git + horodatage d'auteur + titre de
commit verbatim ; fichiers ajoutés relevés via `git log --diff-filter=A --name-only`
sur la période ; notes basic-memory citées par identifiant. Les résumés entre guillets
reprendent fidèlement le corps des commits, sans ajout.

---

## Mardi 15 décembre 2026 — inauguration (1 commit)

- **23:48 — `99a31d8` — « Cockpit BMAD : prototype UX, contrats DESIGN/EXPERIENCE et
  installation BMad »** — premier commit du dépôt. Ajoute l'installation BMad
  (`.agents/skills/`) et les premiers contrats UX dans `_bmad-output/prototypes/bmad-studio/` :
  `DESIGN.md`, `EXPERIENCE.md`, `index.html` (prototype HTML, 941 lignes).

## Mercredi 16 décembre 2026 — slicing du programme, premier slice natif (6 commits)

- **22:22 — `52b51e2` — « Slicing: programme BMAStudio cockpit (6 initiatives, doc v2.0.0) »**
  — ajoute `_bmad-output/program-bmastudio-cockpit/program-bmastudio-cockpit.md`, les 6 fiches
  d'initiatives (`engine-text-chat`, `first-live-skill`, `gated-externals`, `native-views`,
  `parallel-roundtable`, `tool-loop-flows`) et `tickets/tickets.toml`.
- **22:26 — `f4b707e` — « Slicing initiative premier skill vivant : epic idiomes natifs
  (gate P1) + epic premier skill disque »** — ajoute `epic-native-idiomes-p1.md` et
  `epic-premier-skill-disque.md`.
- **22:36 — `48016dc` — « Raffine epic idiomes natifs P1 : requirements E01-REQ-01..07 +
  story unique raffinée (gate sensoriel hitl) »**.
- **22:40 — `539bc68` — « Raffine epic premier skill disque : requirements E02-REQ-01..06 +
  story catalogue natif raffinée (INV-3) »**.
- **23:07 — `896169c` — « feat(bma-studio): shell eframe frameless unique sans chrome OS
  (E01-REQ-01) »** — corps du commit : « Premier slice de la story 1.1 : projet Cargo minimal,
  fenêtre eframe/wgpu sans décoration, placeholder aux tokens DESIGN.md. Plan + triage de
  revue quick joints. »
- **23:15 — `bbfe0a5` — « Merge PR #1 — slice E01-REQ-01 (shell eframe frameless unique) »**.

## Jeudi 17 décembre 2026 — journée idiomes natifs P1, règle de revue visuelle (21 commits)

Builds successifs du shell `bma-studio`, chacun avec ses preuves écran
(`evidence-slice-req03..07`, `evidence-e02-req01-workspace`) :

- **12:32 — `f8c506d` — titlebar app-drawn avec actions OS minimize/maximize/close
  (E01-REQ-02)** — corps : « plan porté à built après review quick (5 findings corrigés :
  bordure pleine largeur, échelle icônes 11/12 + gap .wctl, halo en token --accent,
  branche morte aplaties, newline final) ».
- **12:49 — `d4bdae2` — fix boutons de fenêtre rendus** — corps : passe visuelle post-built
  (règle AGENTS.md) ; V1 boutons jamais rendus, V2 mesure 52 px au lieu de 44 ; vérifié sur
  build réel, captures + bounds en preuves.
- **12:49 — `6561c8d` — « docs(agents): règle de revue visuelle obligatoire pour les projets
  graphiques »** — **création de `AGENTS.md`**. Décision de Gilles, 2026-12-17 : la revue
  statique ne suffit pas ; build lancé + vérification visuelle/fonctionnelle via MCP
  computer-use-linux. Doublée en note basic-memory
  `main/regle-revue-visuelle-projets-graphiques` (id `478d2e87-b71a-4cfb-a720-80e5e49a6406`).
- **12:54 — `27997ad` — fix logo mark rendu en rond** — corps : constat visuel de Gilles sur
  build réel (V3), quads UV epaint opaques aux coins, halo rogné par `painter_at`.
- **13:10 — `a3e63ea` — zone drag centrale de la titlebar via StartDrag (E01-REQ-03)** +
  **13:10 — `1085a57` — finding F2 différé** (garde `has_focus` d'egui-winit sur StartDrag).
- **13:41 — `2829e3d` — scrollbars overlay 8 px app-drawn (E01-REQ-04)** ; preuves
  `evidence-slice-req04/` (7 captures).
- **13:57 — `88cecd9` — tooltip custom 150 ms app-drawn (E01-REQ-05)** ; preuves
  `evidence-slice-req05/` (6 captures).
- **14:30 — `6f9b418` — face-pop signature en tween immediate-mode .58s overshoot 1.075 +
  settle (E01-REQ-06)** ; preuves `evidence-slice-req06/` (11 captures + `.memlog.md` de l'epic).
- **14:41 — `e7f8935`** et **14:48 — `fa7a3d6`** — deux correctifs face-pop (texte rasterisé
  une fois puis transformé par meshs ; UV texels normalisés par la taille d'atlas).
- **14:50 — `f8dc657` — « docs(plan): validation sensorielle partielle du face-pop par Gilles
  (slice E01-REQ-06) — gate P1 formel reste ouvert »**.
- **15:04 — `d388fdc` — état pressé scale .98 ~60 ms (E01-REQ-07)** ; **15:04 — `b8cbba9`** —
  plan built, triage quick consigné, preuves `evidence-slice-req07/` (6 captures).
- **15:09 — `4f588fd` — « gate sensoriel P1 passé — story 1.1 done et épic epic-native-idiomes-p1
  fermé (décision Gilles) »**.
- **15:21 — `6a9127f` — workspace cargo racine 4 crates** (shell porté en `bmad-ui`, coquilles
  `bmad-core`/`bmad-watch`/`bmad-engine`, E02-REQ-01) ; **15:21 — `244029c`** — preuve
  pixel-identique `evidence-e02-req01-workspace/`.
- **15:30 — `41df253` — corpus fixtures réel BMad épinglé (31 skills, copie intégrale) +
  test d'intégrité std-only bmad-core (E02-REQ-02)**.
- **15:59 — `41be025` — parser typé SKILL.md épinglé v7.2.1 (E02-REQ-03)**.
- **16:12 — `782569e` — scan catalogue premier niveau, erreur de parse isolée (E02-REQ-04)**.
- **16:19 — `6c65c9d` — « Découpe P2 en 3 epics : cockpit vivant/nav → panneaux-vues ∥
  réglages-inference (revue visuelle AGENTS.md dans les Done when) »** — ajoute les 3 fiches
  d'epics de l'initiative `native-views`.

## Vendredi 18 décembre 2026 — aucune trace git (source se tait)

Aucun commit ce jour-là. Seule trace existante : le corps du commit `7cb0a63` (19 décembre)
atteste « Comp interactif validé par Gilles 2026-12-18 (arborescence moderne retenue, liste
abandonnée) ». Une séance a donc eu lieu, sans artefact commité ni transcript conservé.

## Samedi 19 décembre 2026 — contrats UX natifs v2, initiative P1 close, P2 lancée (16 commits)

- **15:10 — `7cb0a63` — « docs(ux): contrat « ouvrir / clôturer un projet » validé — comp +
  EXPERIENCE durci »** — ajoute `prototypes/bmad-studio-native/EXPERIENCE.md`,
  `handoff-sally-projet-ouvert.md`, `mockups/modal-ouverture-projet.html`. Corps : validation
  par Gilles le 18/12 ; décisions archi portées par Gilles le 19/12 (config persistée dans
  `~/.config`, mkdir à la demande explicite uniquement) ; sources de la future story n°2 de
  epic-premier-skill-disque (Sofia).
- **15:13 — `0151d53` — « docs(v1): prototype HTML retiré après validation UX v2 (décision
  2026-12-16) »** — le README de `prototypes/bmad-studio/` renvoie vers `bmad-studio-native`.
- **15:13 — `7ad76b9` — « docs(ux): artefacts v2 natifs jamais suivis par git »** — ajoute
  `handoff-winston-v2.md`, `mcp-settings-spec.md`, `mockups/dashboard-native.html`,
  `ux-quick-bmastudio-rust-native.md`, `solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md`
  et `sally-brief-connexion-inference.md`.
- **15:13 — `b6362d4` — report différé ajouté ; Open Questions E02-REQ-05 résolues** (root
  mémorisé via le contrat « ouvrir/clôturer », erreurs malformés déjà couverts REQ-04).
- **15:13 — `53e3d97` — « docs(agents): revue visuelle — le build se lance depuis le workspace
  racine (Cargo.toml), plus bma-studio/ »**.
- **15:32 — `79db2ad` — « feat(bmad-ui): catalogue écran depuis le vrai disque » (E02-REQ-05)**
  — scan `.agents/skills` au démarrage via `bmad-core`, nom résolu par ligne, tooltip
  description, ligne d'erreur typée. Corps : décisions OQ1-b et OQ2-b prises par Gilles le
  19/12 ; passe visuelle avec 5 captures `evidence-e02-req05-disque-ecran/` ; revue quick
  triée (F1-F5). Co-Authored-By: Amelia.
- **15:48 — `d2e012b` — style/Visuals eframe unique nourri des tokens DESIGN.md (E02-REQ-06)**
  — rendu prouvé identique bit à bit aux captures validées.
- **16:24 — `3c88d86` — story catalogue natif passée à done** (slice 6 confirmé par Gilles) ;
  **16:26 — `7639fcc` — epic « Un skill du vrai disque à l'écran » closé** (rétro différée à
  demande de Gilles) ; **16:27 — `ff29286` — initiative P1 « premier skill vivant » clôturée**
  (Outcome atteint, Done when programme INIT-01 coché).
- **16:30 — `d452e4a` — raffinage des 3 epics de l'initiative P2** (Requirements EARS
  E03/E04/E05 mintés depuis contrats figés, décisions tracées en Notes) ; **17:02 — `01e7b57`
  — découpe P2 validée : 6 stories raffinées (E03×2, E04×2, E05×2), décisions dark-first et
  détail complet consignées** — ajoute les 6 fiches de stories.
- **17:40 — `7b065bb` — watcher vivant notify+debounce, snapshots vN, catalogue live (E03-REQ-01)**
  — bugs racine corrigés en route (veille confondue avec déconnexion) ; preuves
  `evidence-e03-req01-watch-vivant/` (captures + log rafale).
- **17:47 — `b3c2c8a` — chaos dédié E03-REQ-02** : réparation après event perdu prouvée ;
  preuves `evidence-e03-req02-reparation-evenements-perdus/`.
- **17:59 — `ce7a855` — barre de statut basse 26 px, fraîcheur horodatée live + dégradation
  honnête (E03-REQ-03)** — wording différencié OQ1-b figé par Gilles ; 5 tests unitaires +
  4 captures `evidence-e03-req03-barre-statut-fraicheur/`.
- **18:39 — `3a47f9c` — rail d'activités 64 px + primitive overlay pile Esc + nav clavier
  complète (E03-REQ-04..06)** — finding high patché en revue (tooltip rail clippé) ; 7
  captures `evidence-e03-req04-rail-nav-clavier/` ; contrainte d'injection d'entrée Wayland
  déclarée explicitement.

## Dimanche 20 décembre 2026 — epic E03 closé, panneaux-vues et Réglages (21 commits)

- **00:21 — `c334202` — E03-REQ-05 re-prouvé EN DIRECT au clavier portal** (pile Esc) ;
  **00:23 — `32d95ce` — E03-REQ-06 re-prouvé EN DIRECT** (ring Tab/Shift+Tab, Ctrl+B) —
  preuves `evidence-e03-req05-recheck/` et captures r06-*.
- **00:29 — `9562cf0` — epic E03 « cockpit respire et se pilote au clavier » closé** (6 REQ,
  stories S1/S2 done, panneaux-vues ∥ réglages débloqués).
- **00:35 — `a33e933` — « thème dark-only confirmé par Gilles — light abandonné »**, OQ de
  l'initiative résolue, pré-requis E04-S1 clos.
- **00:52 — `39389eb` — parseur d'arbre de tickets typé depuis le disque (E04-REQ-01)** ;
  **10:59 — `c6ae5dd` — revue quick E04-REQ-01 clôturée et acceptée par Gilles**.
- **13:56 — `81768d1` — « E04-REQ-02 retayé — vue Sprint = drill-down paginé validé à l'œil
  par Gilles (comp sprint-panel-drilldown.html) ; pas de tableau kanban dans le produit »** —
  ajoute les comps `sprint-panel-drilldown.html` et `sprint-panel-options.html`.
- **14:42 — `4f0a0f5` — vue Sprint drill-down paginée vivante sur les arbres de tickets réels**
  ; **14:59 — `bb223ab` — fix clics du panneau Sprint avalés par le backdrop** (incident
  signalé Gilles le 20/12, diagnostic consigné au plan, validé au clic réel).
- **15:54 — `5aa39c5` — Documents en direct du disque + Sessions honnêtement offline en
  panneaux flottants (E04-REQ-03/04)**.
- **16:21 — `f64a69b` — « E04-REQ-03 retayé — vue Documents = drill-down paginé + clic fichier
  en aperçu en place, validés à l'œil par Gilles »** — ajoute le comp
  `documents-panel-drilldown.html` ; xdg-open et liste plate sortent du contrat P2.
- **16:43 — `2e0ed92` — vue Documents au comp validé** ; **17:05 — `579b1eb` — aperçu en place
  des images PNG/JPEG** (renégociation Gilles 2026-12-20 ; magic bytes, plafond 16 Mo, état
  nommé ImageIllisible).
- **17:13 — `7bcc882` — vérification visuelle E04-REQ-04 consignée** (Sessions honnêtement
  offline conforme sur build réel) ; **17:20 — `baa0500` — story Documents+Sessions (2.2)
  passée à done** (acceptation Gilles, rendu images confirmé à l'œil).
- **17:35 — `396b69a` + 17:36 — `0e6c33a` — E04-REQ-05 intégralement vérifié** (validation
  souris drill+Esc confirmée par Gilles sur build réel) ; **19:36 — `4b975f4` — story Sprint
  drill-down (2.1) passée à done** (acceptation Gilles).
- **22:40 — `5fab0f6` — fenêtre Réglages posée au contrat figé et persistante
  (E05-REQ-01/-02/-06/-07)** — module pur `reglages.rs`, persistance
  `$XDG_CONFIG_HOME/bma-studio/config.toml` hors repo, bandeau SearXNG inerte jusqu'à P5 ;
  preuves `evidence-e05-req01-fenetre-reglages/` (12 captures) + cycle disque
  HAPPY_PERSIST/EDGE_CORRUPT ; revue Quick : 7 findings triés.
- **23:13 — `57a0c50` — story fenêtre Réglages (3.1) passée à done** (acceptation Gilles) ;
  **23:17 — `28a4029` — story 3.2 (E05-REQ-03/-04/-05) approuvée Gilles** (décisions 1.b
  modèle persisté et 2.a wording HTTP dédié consignées).

## Lundi 21 décembre 2026 (avant 21:18) — comp regfloat, initiative native-views close,
slicing P3 (17 commits)

- **10:56 — `3efb5e5` — test de connexion honnête en un clic : ping GET /v1/models, trois
  états figés, liste vérifiée (E05-REQ-03/-04/-05)** — preuves
  `evidence-e05-req03-04-05-ping-connexion/` (NOTES + 6 journaux).
- **10:58 — `3d29989` — « docs(agents): règle revues par sous-agents — sessions Bionic
  indépendantes, jamais de halt « pas de sous-agent » (correction Gilles 2026-12-21) »** —
  doublée en note basic-memory `main/regle-revue-code-sous-agents-bionic`
  (id `abb9ea0a-72fb-4e08-94cb-4adafab22a17`).
- **11:56 — `0034ee4` — ligne web « Recherche web des agents » en tête, story 3.3
  (E05-REQ-08) mintée** — EXPERIENCE.md + mcp-settings-spec.md alignés sur le comp approuvé
  `regfloat.png` (décision Gilles 2026-12-21).
- **12:24 — `28b35bf` — story 3.3 raffinée refined:true** (validation en session indépendante :
  0 fix, 2 suggest adoptés).
- **13:12 — `085f680` — epic 2.2 (panneaux-vues) clôturée** après check de clôture indépendant
  ; story 3.2 passée à done (acceptations Gilles).
- **13:42 — `e3c0e8c` — story 3.3 approuvée Gilles** — décisions OQ1 (géométrie du comp
  min(1560,98vw)×min(840,90vh)) et OQ2 (intro générique, serveur Radiance pas LM Studio).
- **14:28 — `7b2aa14` — fenêtre Réglages au comp approuvé regfloat.png (E05-REQ-08)** — revue
  quick : 8 findings triés (7 patchés, 3 différés), rejeu live clavier sur binaire livré.
- **14:36 — `b2dace9` — fix régression post-7b2aa14** (l'Area des couches n'existe que couche
  ouverte ; catalogue/rail cliquables au boot) ; **14:51 — `d839977`, 14:55 — `34d4e9a`,
  15:09 — `d5ffab4`, 15:26 — `bf488b4`** — passes correctives des champs URL/Clé API/Timeout
  et du dropdown modèle au comp (signalés/captures Gilles), 58 tests verts à chaque passe.
- **19:46 — `0ed4711` — « docs(ux): contrat natif du chat (epic E06) — run ux-epic clos »** —
  ajoute le brief Sally (`sally-brief-chat-natif.md`), l'`EXPERIENCE.md` du run E06, le comp
  interactif `mockups/chat-natif.html` et la vue HTML autonome du contrat ; géométrie
  720×min(600,84vh), pile Esc sur Sessions, pas de face-pop ; lint spec_lint : 0 finding.
- **20:24 — `678f91a` — « slicing P3 approuvé — epics E06/E07 créés, verdicts Sally+Winston
  greffés »** — ajoute `arch-epic-chat-moteur-texte.md` (AD-1..AD-8 [ADOPTED]) et
  `winston-proposition-roster-p3.md` ; AD-8 multimodal différé (deferred-work).
- **20:34 — `5568422` — E06 raffiné** : Requirements E06-REQ-01..05 repliés, 2 stories détaillées
  (S1 conversation live, S2 sessions+coût) — stories validées Gilles 2026-12-21.
- **20:43 — `8ba48db` — E07 raffiné** : Requirements E07-REQ-01..06, 2 stories (S1 harnais
  d'évaluation, S2 carte Réglages) — stories validées Gilles 2026-12-21 ; gated_by E06.
- **20:44 — `b365dbd` — story 3.3 (E05-REQ-08) clôturée done** ; initiative-native-views :
  7/7 done — epic-reglages-inference ferme après offre rétro + check de closure.

### 21:18 — bifurcation

Premier transcript de session sous la nouvelle convention :
`_bmad-output/chat/20261221-211848-10f7.jsonl`. Désormais, chaque session d'agent est
journalisée dans `_bmad-output/chat/` — la période « sans transcript » s'arrête ici.

---

## Trace basic-memory (projet `main`) liée à la période initiale

| Note | Date | Lien avec la chronique |
|---|---|---|
| `main/regle-revue-visuelle-projets-graphiques` (id `478d2e87`) | 2026-12-17 | Même jour que le commit `6561c8d` qui crée `AGENTS.md` |
| `main/regle-revue-code-sous-agents-bionic` (id `abb9ea0a`) | 2026-12-21 | Même jour que le commit `3d29989` |

Hors période (pour mémoire, non couvertes par cette chronique) :
`main/recette-input-mcp-computer-use-linux` (2026-12-26),
`main/regle-mockups-desc-reference-tous-tickets` (2026-12-27).

Contexte antérieur au dépôt, partagé dans le même store de mémoire :
`main/notes/emplacements-bmad.md` et `main/notes/vm-endeavouros-ci-arch.md` (2026-12-09) —
elles concernent le projet BMAD-Spec-Kit-Desktop et précèdent le premier commit de ce dépôt ;
elles ne font pas partie des séances initiales de BMAD-UX.

---

## Lacunes connues (dites explicitement, jamais comblées par invention)

1. **Aucun transcript** d'aucune séance du 15 au 21 décembre 2026 21:18 — ce qui a été dit,
   demandé ou tranché verbalement n'est pas récupérable.
2. **18 décembre** : aucun commit ; seule trace, la mention de validation du comp dans le
   corps de `7cb0a63`.
3. Les heures ci-dessus sont les horodatages git (auteur) ; elles bornent l'activité mais
   ne datent pas chaque échange d'une séance.
4. Le contenu intégral des conversations antérieures au 21/12 nulle part : ni `_bmad-output/chat/`,
   ni store Bionic, ni basic-memory ne le conservent au 2026-12-27.

## Sources

- `git log` du dépôt BMAD-UX : 82 commits `99a31d8..b365dbd` (titres et corps verbatim),
  fichiers ajoutés par commit via `--diff-filter=A --name-only`.
- Artefacts committés dans `_bmad-output/` (prototypes, comps mockups, contrats, preuves,
  tickets) — chemins cités tels qu'ajoutés par git.
- basic-memory projet `main` : notes lues au 2026-12-27 (identifiants cités).
- `_bmad-output/chat/` : horodatage du plus ancien fichier (`20261221-211848-10f7.jsonl`).
- Store de sessions Bionic projet BMAD-UX : listing au 2026-12-27 (8 sessions récentes).

*Chronique compilée sous la contrainte : « tout repris de l'existant, absolument rien
d'inventé » (Gilles, 2026-12-27).*