---
name: BMAStudio — v2 Rust natif
status: final — validée par Gilles, 2026-12-16
note: "v1 HTML/CSS supprimée le 2026-12-16 après validation de cette v2 (git 99a31d8) ; seuls DESIGN.md et ce spine pilotent désormais"
sources:
  - ux-quick-bmastudio-rust-native.md      # spec du run (cette EXPERIENCE gagne sur elle en conflit)
  - ../../solution-design-bmastudio-cockpit/sally-brief-connexion-inference.md   # contrat technique figé
updated: 2026-12-27
---

# BMAStudio v2 — Experience Spine (rendu natif)

Fenêtre desktop unique, UI dessinée par l'app Rust elle-même (egui/slint — moteur à trancher avec Winston). Tout ce qui est stack-agnostique est hérité de la v1 : **filesystem = base de données**, principe **zéro-token** (ping `/v1/models` gratuit ; aucune requête modèle implicite depuis les Réglages), voix française chaude et concise. Ce fichier ne décrit que le comportement ; les tokens visuels restent ceux du `DESIGN.md` v1 (`../bmad-studio/DESIGN.md`), transplantsés tels quels dans le moteur natif.

## Information Architecture (inchangée + Réglages créé)

| Surface | Reached from | Purpose |
|---|---|---|
| Dashboard | App open | Ribbon phases, hero prochaine action, table ronde, dock épics |
| Skills & Workflows · Agents · Sprint · Sessions · Documents | Sidebar / palette | Identiques à la v1 |
| **Panneau chat natif** *(nouveau, P3 — epic E06)* | Rail Sessions → « ＋ Nouvelle conversation » → agent du disque (Decision 2026-12-21) | Conversation streaming contre le modèle local, annulable à tout moment ; contrat complet sous [epic E06](../../program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/ux-epic-chat-natif/EXPERIENCE.md) |
| **Panneau projet — ouvrir / clôturer** *(nouveau, validé Gilles 2026-12-18)* | Premier lancement sans root mémorisé → **bloquant** ; en session, bouton « Clôturer le projet » de la titlebar. Navigateur d'arborescence maison egui en panneau flottant au-dessus du cockpit — contrat complet dans la section dédiée ci-dessous |
| **Réglages** *(nouveau)* | Icône en bas du rail — ouvre une **fenêtre flottante** au-dessus du cockpit (décision Gilles 2026-12-16 : jamais une page qui remplace la vue) Onglets : Serveur d'inférence · **Serveurs MCP** — contrat de surface défini dans [mcp-settings-spec.md](mcp-settings-spec.md) (stdio local, sélection d'outils par session persistée). Bandeau commun en tête selon le comp approuvé regfloat.png (décision Gilles 2026-12-21 ; demande initiale 2026-12-16 — le « bas » initial reflétait les pages standalone obsolètes regl-ok/regl-err) : « Recherche web des agents » = **switch simple**, moteur SearXNG sans clé, éteint par défaut (décision Gilles 2026-12-16 — un seul moteur sans clé ⇒ pas d'écran dédié). Esc referme |
| Command palette `Ctrl+K` | Global | Fuzzy skills/agents ; Enter copie la commande |

**Navigation = rail d'activités de 64 px** (décision Gilles 2026-12-16, remplace la sidebar liens-texte pleine hauteur jugée trop web) : icônes SVG + tooltips dessinés par l'app (jamais `title=` navigateur), indicateur actif accent en pastille sous l'icône, dot live sur Sessions, Réglages ancré en bas. Les vues de liste (Skills, Documents) ouvrent un **panneau flottant au-dessus du cockpit** plutôt qu'une page complète — la table ronde reste le fond permanent.

## Comportements liés au rendu natif (le cœur de la v2)

| Élément | Comportement contractuel |
|---|---|
| Chrome fenêtre | Titlebar dessinée par l'app : mark + titre à gauche, boutons minimize/maximize/close à droite, zone drag centrale. Plein écran = titlebar masquée, alt+Enter pour basculer. **Double-clic sur la zone drag = bascule maximize/restore** (convention WM, demande Gilles 2026-12-24) ; le déplacement suit le premier mouvement ≥ 3 px sous pression — le pressage seul n'ouvre plus de session de déplacement (un grab Wayland avalerait les relâchements et rendrait tout clic invisible). Le bouton maximize affiche le glyphe « restore » (deux carrés chevauchés) quand la fenêtre est maximisée, le carré simple du comp à l'état fenêtré (demande Gilles 2026-12-24) |
| Barre de statut basse (26 px) | Gauche : dot watcher + fraîcheur des données ; droite : chips raccourcis `Ctrl K` · `Ctrl B`, puis `Esc`. Les raccourcis sont **toujours visibles** — idioome outil pro |
| Icônes du rail | Tooltip dessiné par l'app au survol de chaque icône (nom + rôle) — une icône seule ne doit jamais être devinée ; les tooltips rail suivent la même règle 150 ms |
| Dock épics | Languette verticale fixe à droite ; **survol → panel glisse** (.3s motion.slide), sortie de souris → refermeture + table recentrée (contrat v1). Touch : tap-to-pin |
| Scrollbars | Overlay 8 px, rail transparent, thumb `line-dark` arrondi, jamais de scrollbar système. Au fullscreen, toute vue doit tenir sans scroll |
| Tooltips / popups | Aucun tooltip natif-OS ni `title=` navigateur : popup custom 150 ms (rail d'activités inclus). Existant porteur : watcher mort → « Watcher inactif — données du {timestamp} » (règle v1 conservée) |
| États cliquables | Tout élément cliquable a un état pressé (scale .98, ~60 ms) et un focus ring accent discret 2 px pour la navigation clavier complète de l'app |
| Motion | Tween explicites 120–180 ms hors signature ; face-pop conservé (.58s overshoot scale 1.075 + settle .982/.1.012) ré-implémenté en tween natif — à valider sensoriellement sur le premier build |
| Premier lancement | ~~Welcome surface « Aucun projet BMAD détecté ici »~~ **remplacée le 2026-12-18 par le panneau projet bloquant** (contrat ci-dessous) : tout dossier vaut root, aucune détection n'est faite — pas de welcome, pas de coquille vide |

## Panneau projet — ouvrir / clôturer (contrat validé Gilles 2026-12-17→18 ; installation à la création AD-26 + prévol « dossier non vide » AD-36, 2026-12-27)

Comp de référence : [mockups/modal-ouverture-projet.html](mockups/modal-ouverture-projet.html). Décisions verrouillées consignées dans la note John [`handoff-sally-projet-ouvert.md`](handoff-sally-projet-ouvert.md) — elle amorce la future story n°2 de `epic-premier-skill-disque` (Sofia).

**Modèle.** Projet unique à la fois ; root mémorisé persisté dans `~/.config/…` — **jamais dans le repo du projet ouvert** (décision Gilles 2026-12-19, en phase avec le non-goal programme « écriture hors racine projet »). **Tout dossier vaut root**, y compris vide — zéro validation bloquante. ~~la création de l'arborescence par les agents est un chantier séparé (« Créer le projet ici » ne fait que marquer l'intention)~~ **Remplacé le 2026-12-27 par AD-26 (décision Gilles)** : « Créer le projet ici » installe réellement la dernière release stable de BMAD-METHOD dans le root (flux complet sous « Installation à la création ») ; « Ouvrir ce dossier » reste la reprise telle quelle.

**Chrome titlebar.** En session : chip-info muet du projet courant + **bouton explicite « Clôturer le projet »** présent au repos (fond P2 rempli, liseré renforcé, semibold, icône sortie ; hover teinte rouge-foncé destructif). Au premier lancement : ni chip ni bouton — rien à clôturer.

**Le panneau.** Flottant ~640 px au-dessus du cockpit atténué — jamais une page qui remplace la vue. **Zéro titre** (décision Gilles) : le breadcrumb est la première ligne ; fine barre d'outils portant un vrai bouton **« ＋ Nouveau dossier »** ; corps = arborescence moderne (variante retenue, liste-monter-into abandonnée) : chevrons SVG pivotants au dépliage (.16 s), guides d'indentation 1 px discrets, pastilles arrondies hover/sélection (fond accent translucide), icônes dossier en trait même famille que la chip, lignes compactes 32 px — dossiers seuls à l'écran. Pied : chemin mono FAINT + deux actions sur le dossier choisi — **« Créer le projet ici » en accent bleu** (geste principal) et « Ouvrir ce dossier » fantôme secondaire (charge la racine telle quelle).

**Interaction.** Clic sur un nom = **sélectionne** le root sans naviguer ; triangles déplient/replient ; breadcrumb reflète et sélectionne les ancêtres. Clavier : ↑↓ déplace la sélection dans l'arborescence ; dans la partie navigation, Entrée descend dans les sous-répertoires du dossier sélectionné — elle ne déclenche pas une action du pied ; Tab amène le focus sur les boutons du pied de gauche à droite — « Ouvrir ce dossier » puis « Créer le projet ici » (décision Gilles 2026-12-27) — Entrée active alors le bouton visé ; Échap annule l'édition d'un champ et referme le panneau « Clôturer » (décision Gilles 2026-12-27, story backlog 16). Dossier vide sélectionnable sans détour (tag discret « (vide) »). « Nouveau dossier » crée dans la sélection : champ en tête de liste, Entrée crée / Échap annule ; collision ou droits refusés = ligne d'erreur typée visible, panneau intact — jamais de dialog OS. Le mkdir est autorisé (décision Gilles 2026-12-19) : création de répertoire uniquement et à la demande explicite de l'utilisateur ; aucune autre écriture silencieuse.

**Modes.** Premier lancement sans root mémorisé : **strictement bloquant** — pas de ✕ ni d'échapappement interne ; seule sortie le bouton fenêtre (quitte l'app) ; la validation converge toujours vers une ouverture puisque tout dossier vaut root. En session, « Clôturer le projet » ré-ouvre ce panneau et **efface immédiatement la mémoire du root** (« clôturer = on n'y revient plus », Gilles 2026-12-18) : au prochain lancement c'est de nouveau ce panneau ; dans la session courante, annuler (✕/Échap) laisse travailler sur le projet déjà chargé sans perte de contexte avant nouvelle confirmation.

**Après validation d'un dossier.** Chemin « Ouvrir ce dossier » (reprise) : Root sans `.agents/skills/` → le panneau se referme et c'est le cockpit qui affiche l'erreur déjà spécifiée en E02-REQ-05 (message visible, fenêtre intacte) — pas de double garde dans deux surfaces ; la reprise n'installe rien. Perf : rendu paresseux des lignes visibles uniquement, jamais l'arbre entier.

**Installation à la création (AD-26 — décision Gilles 2026-12-27, flux synchrone minimal).** WHEN « Créer le projet ici » est cliqué, THEN le panneau reste ouvert et l'installation démarre : téléchargement de la dernière release stable de [BMAD-METHOD](https://github.com/bmad-code-org/BMAD-METHOD) depuis GitHub, vérification d'intégrité, puis pose atomique du périmètre minimal — skills dans `.agents/skills/`, runtime `_bmad/` (scripts + config), fichier de verrou (version + date) — dans le root du projet. Si le dossier choisi n'est pas vide et ne porte pas de projet BMAD (ni `_bmad/bmad.lock.toml`, ni `.agents/skills/`), une simple fenêtre de confirmation précède l'installation (AD-36 cas B, décision Gilles 2026-12-27 — contrat détaillé sous les quatre états) ; dossier vide → flux direct, pas de fenêtre. Quatre états, tous en idiomes déjà implémentés — rien de neuf à l'écran (validé Gilles 2026-12-27) :

- **Occupé** : le bouton « Créer le projet ici » prend l'état occupé de Réglages « Test en cours » — accent pulsé, bouton désactivé, libellé « Installation… » ; panneau intact.
- **Succès** : le panneau se referme, le tableau de bord s'affiche ; le catalogue s'illumine via le watcher existant (E02-REQ-05 satisfait, barre « Watcher actif »).
- **Échec** (réseau coupé, archive corrompue) : ligne d'erreur typée dans le panneau — idiome REQ-14 — plus bouton « Réessayer » (idiome Réglages), panneau intact (INV-2) ; réessayer relance l'installation.
- **Bord — relance après installation interrompue** : la garde existante s'applique (root mémorisé sans skills → erreur honnête E02-REQ-05) ; traitement exact au design d'epic (Winston).

**Prévol « dossier non vide » (AD-36 cas B — décision Gilles 2026-12-27).** WHEN « Créer le projet ici » est cliqué sur un dossier non vide qui ne porte pas de projet BMAD (ni `_bmad/bmad.lock.toml`, ni `.agents/skills/` — un `.agents/` nu n'est pas un projet), THEN une simple fenêtre de confirmation précède l'installation : surface flottante au-dessus du panneau (idiome panneau, second scrim translucide), zéro titre — ligne de contexte = chemin mono du dossier ; texte court ; pied = indice clavier + bouton unique **OK** (accent). Texte : s'il existe déjà un payload (`.agents/`, `_bmad/` sans projet BMAD complet), il est nommé et annoncé supprimé puis réinstallé proprement ; sinon simple mention que BMAD s'installera à côté des fichiers existants, rien d'autre n'est touché. Clavier : Entrée confirme, Échap/✕ annule (idiome champ « Nouveau dossier ») — annuler = rien d'écrit, panneau intact (INV-2). Sur OK : payloads existants supprimés après cet accord explicite, puis pose atomique sur cibles propres (AD-31 au design d'epic) ; le bouton « Créer le projet ici » prend l'état Occupé ci-dessus, boutons du pied désactivés (AD-35). Cas A — projet BMAD déjà présent : refus typé `EmplacementOccupe` dans le panneau (idiome REQ-14), pas de fenêtre, jamais de remplacement par « Créer ». Cette fenêtre est la seule surface ajoutée au-delà des quatre états (décision Gilles explicite). Comp : [mockups/modal-confirmation-dossier-non-vide.html](mockups/modal-confirmation-dossier-non-vide.html) ; contrat technique : AD-36 au [design d'epic E15](../../epic-bootstrap-projet-neuf/arch-epic-bootstrap-projet-neuf/arch-epic-bootstrap-projet-neuf.md).

La whitelist Annexe A reste statique : installer BMAD n'étend aucun droit d'exécution du moteur (AD-12/13 inchangés). Référence : [AD-26 — Bootstrap BMad à la création](../../program-bmastudio-cockpit/decision-record-bootstrap-projet-neuf/decision-record-bootstrap-projet-neuf.md).

## Réglages → Serveur d'inférence (contrat figé, transporté de la v1/brief)

- Champs : URL (`http://localhost:1234/v1` pré-rempli), clé API optionnelle, timeout (30 s).
- **Action unique** « Tester la connexion » → ping réel `GET /v1/models` côté Rust. La liste des modèles réellement chargés s'affiche dans la surface ; le modèle par défaut se choisit **uniquement** dans cette liste vérifiée — jamais de saisie libre.
- Trois états uniques, dots réutilisés : `Test en cours` (accent pulsé, bouton désactivé) / `Connecté` (vert + latence) / `Injoignable` (rouge). Wording par cas d'échec : voir la spec du run « States and microcopy » — chaque erreur a un message chaud + bouton **Réessayer**, jamais d'impasse.
- Zéro-token : ce flux ne déclenche aucune requête modèle.

## Panneau chat natif (P3 — contrat complet sous epic E06)

Ce spine ne disait rien du chat ; le gap est comblé par le contrat de l'epic E06 ([EXPERIENCE.md du run](../../program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/ux-epic-chat-natif/EXPERIENCE.md), validé Gilles 2026-12-21). L'essentiel qui engage ce spine :

- **Géométrie et pile** : primitive overlay E03, géométrie dédiée 720 × min(600, 84vh), chat empilé au-dessus de Sessions (Esc referme le chat d'abord) ; ouverture en tween 120–180 ms, **pas de face-pop** — la signature reste réservée aux profils.
- **États** : accent pulsé = preuve de flux (3 points en attente du 1er token, caret en streaming) ; annulation « ■ Arrêter » ; erreurs milieu de flux en famille connexion + Réessayer ; le texte partiel ne disparaît jamais ; vide « modèle pas configuré » → « Ouvrir les Réglages » ; zéro-token strict, aucun ping au ouverture.
- **Sessions P3** : dot live = session moteur vivante (définition déterministe INV-2) ; historique relu depuis le ledger JSONL ; la ligne d'honnêteté E04-REQ-04 survit tant que le moteur n'existe pas.
- **Tokens** : micro-caption en en-tête du panneau, pas dans la barre de statut (scope app-global) ; méthode de mesure à Winston, affichage à ce contrat.

Aucun nouveau token : tout est servi par `DESIGN.md`.

## Voix (héritée de la v1, inchangée)

| Do | Don't |
|---|---|
| « Bonsoir, Gilles · 2 agents en cours de travail » | Jargon statut bar d'IDE |
| « ▶ Continuer » verbe-first | « Submit » / « OK » |
| Erreurs qui disent quoi faire (« vérifie que LM Studio tourne ») | Écrans vides sans issue |

## Ce que la v2 refuse (vs v1)

Chrome et scrollbars délégués au système · tooltips navigateur · raccourcis claviers cachés · HTML comme prototype de validation. L'interactif v2 se prototyppe **dans le moteur choisi**, pas en CSS.