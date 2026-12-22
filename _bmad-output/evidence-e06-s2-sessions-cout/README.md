# Preuve visuelle E06 S2 — « Sessions honnêtes et coût visible »

Revue visuelle AGENTS.md (règle du dépôt 2026-12-17) pour la story
`story-sessions-honnetes-et-cout-visible`. Date : 2026-12-22.

## Captures disponibles

| Fichier | Ce qu'il prouve |
|---|---|
| `01-boot-cockpit.png` | Cockpit au boot (instance Wayland, session :0) : rail d'activités intact, **dot Sessions FAINT « — »** (aucune session vivante — INV-2), barre de statut vide de métrique tokens. |
| `02-sessions-lignes.png` | Instance XWayland (`env -u WAYLAND_DISPLAY DISPLAY=:0`), panneau Sessions **ouvert par clic réel** sur l'icône rail : les 5 fichiers ledger des démos S1 relus du disque — 2 lignes vertes « terminée » (20261221-225930-3197, 20261221-212639-4af0), 3 lignes FAINT « non clôturée » (20261221-212325-031a, -211932-af94, -211848-10f7), sous-lignes d'état/date, comptes « N messages · X tok » à droite, bouton « ＋ Nouvelle conversation ». Le placeholder E04-REQ-04 (« — hors ligne — pas de moteur ») est bien remplacé (décision Q2). |

## Vérifications non capturées — limitation d'environnement, consignée explicitement (AGENTS.md)

L'affichage et la capture fonctionne (sessions :0, backend gnome-shell), mais **l'injection
d'entrées est refusée ou instable dans cette session**, ce qui a bloqué les captures des états
interactifs restants :

1. Les routes d'entrée du MCP `computer-use-linux` sont mortes : `click` → « Invalid URL »,
   `press_key` → `AccessDenied: Invalid session` (portail RemoteDesktop non autorisé). Les
   tentatives ont laissé trois fenêtres de consentement « Bureau à distance »
   (`xdg-desktop-portal-gnome`, pid 5935) au centre de l'écran — elles avalent le pointeur sur la
   zone centrale et ne peuvent pas être fermées depuis cette session (surfaces Wayland, routes
   d'entrée mortes).
2. Contournement XTEST (Xvfb :99) : rendu noir (wgpu/lavapipe ne dessine rien sur Xvfb ici).
3. Contournement XWayland sur :0 : le **premier** clic est arrivé (capture `02`), les suivants
   non (fenêtres de consentement + routage XWayland instable) ; cycle fermeture/relance, pulsation
   en session vivante, K4 relu, ledger vide et micro-caption en-tête donc non capturés.

Couverture de ces états côté automatique (tout est testé, pas seulement peint) :

- **Lignes/dots/gestes du panneau Sessions** : harnais headless egui réel
  (`rail::tests_couches::clic_ligne_sessions_remonte_le_geste`, `selecteur_sessions_gestes`) +
  tests purs (`statut_ligne_selon_vivacite_et_ledger`, `sous_titres_et_comptes_des_lignes`,
  `dot_sessions_vocabulary_honnete`, `astuce_sessions_honnete_sans_chiffre_invente`,
  `sessions_etat_vide_contractuel`, `rescanner_ledgers_sur_temp`).
- **Relecture chat K4 + 3e temps + gate pourcentage** : `chat::tests::arc_honnetete`,
  `micro_caption_gate_pourcentage`.
- **Reprise moteur sans réseau** (même fichier, historique chargé, zéro appel avant `Envoyer`,
  relâchement honnête d'un handle vivant sur fichier différent) :
  `bmad-engine/tests/integration.rs::reprise_meme_fichier_historique_charge`,
  `reprise_sur_fichier_différent_relache_l_ancien`.
- **Redémarrage honnête** (plus de dot live, relues terminée/non clôturée) : règle lue du ledger
  testée (`bmad-core/src/ledger.rs::resume_session_reprise`, `tests/ledger_reel.rs`) + shutdown
  `session_end` déjà couvert en S1.
- **`turn_done` porte `usage`/`tokens_est`/`ttft_ms`/`tok_s`** : vérifié sur les ledgers RÉELS des
  démos S1 (`cat _bmad-output/chat/20261221-211932-af94.jsonl`) et écrit par le moteur à chaque
  tour (tests d'intégration).

## Note fixtures

Le plan citait 4 fichiers ledger des démos S1 ; le dossier runtime en contient 5 (la démo
22:59:30 a rejoint le dossier avant figeage). Les copies épinglées sous
`bmad-core/tests/fixtures/chat/` reflètent l'état réel du 2026-12-22 : 3 non clôturées, 2 terminées.

## Reprise post-bugs — 2026-12-22 (session correctifs, captures `fix-*`)

Deux bugs signalés par Gilles sur le build livré (« la fenêtre de session ne s'ouvre plus du
tout », « la barre de scrolling vertical est décalée dans la fenêtre Documents »). L'injection
d'entrée est repartie pour `press_key`/`scroll`/`drag` (les dialogues de consentement pid 5935
sont résolus) ; le clic pointer direct reste EN CHARGE (`click` → « Invalid URL » systématique —
route pixelflux sans `PIXELFLUX_CU`, sans repli portail), contourné par `drag` press+release sachant
que le portail injecte en coordonnées écran GLOBALES (fenêtre posée à 353,216) et non en crop
fenêtre — détail qui explique les « pop » fantômes des premières tentatives.

| Fichier | Ce qu'il prouve |
|---|---|
| `fix-01-boot.png`, `fix-03-focus-sessions.png` | Boot propre ; ring de focus clavier sur le rail (navigation NAV_100_CLAVIER vivante). |
| `fix-04-sessions-ouvert.png`, `fix-09-apres-enter3.png` | **Bug 1 corrigé** : la couche Sessions s'ouvre (Entrée sur l'icône = même `ouvrir_couche` que le clic) — 5 lignes relues du ledger, dots honnêtes, « ＋ Nouvelle conversation », pied d'aide. |
| `fix-05-etat-apres-drag-test.png` | Clic hors panneau → pop de la pile (contrat D2 intact au passage). |
| `fix-13-clic-ligne-global.png` | **Clic ligne → K4 relu** : fil relu du ledger de la ligne cliquée, caption honnête « Session terminée — le fil repris ici est relu depuis le ledger à chaque ouverture », composer actif, ✕ présent. |
| `fix-06`, `fix-10`, `fix-12` | Captures intermédiaires du débogage des coordonnées pointeur (portail = coordonnées écran globales) : cockpit nu / survol de ligne — documentées pour honnêteté, pas des preuves d'état. |
| `fix-15-documents-seule.png` | **Bug 2 AVANT correctif** : thumb peint décalé de moitié vers le haut — pilule y 0→394 traversant titlebar et backdrop (mesure pixels), alors que le corps du panneau commence à y=176. |
| `fix-17-documents-apres-fix.png` | **Bug 2 corrigé** : thumb [176→612] dans la carte (bord haut = `corps.top()` à scroll 0), titlebar propre — géométrie pure `geometrie_thumb` + test d'invariant. |

Toujours non vérifié visuellement (mêmes limitations que plus haut, états non atteignables sans
serveur d'inférence ni ledger vide — les données réelles ne sont pas touchées) : pulsation du dot
live, état « ledger vide ». Couverture automatique : `reprise_pendant_tour_vivant_annule_sans_contamination`
(E5/Q1a : annulation du tour en vol + garde de contamination + ré-attach même fichier),
`dispatch_clic_ligne_reprise_et_vivante` / `mapping_evenement_vivante_cle_pilote` /
`predicat_rescan_tour_fini_et_session_creee` (E8 câblé : la suite garde le routage réel),
`geometrie_thumb_tient_dans_le_corps` (bug 2).

## Troisième vague — 2026-12-22 (bug 3 : « la scrollbar ne fonctionne pas dans la fenêtre document »)

Le thumb du panneau Documents était **purement peint** (aucun `Sense::drag` dans le module —
seule la molette réagissait). Correctif : drag du slot entier (8 pt) avec delta proportionnel au
trajet, idiome catalogue ; ids d'interaction discriminés par profondeur (annexe anti-collision
si deux couches Documents s'empilent).

| Fichier | Ce qu'il prouve |
|---|---|
| `fix-18-boot-fix3.png`, `fix-19-focus-tab2.png`, `fix-21-focus-repro.png` | Boot du binaire patché ; ring clavier lu au pixel (signature : bloc bleu 48 pt pleine largeur du rail — item 1 Skills après Tab×2, géométrie cells = titlebar 40 + pad 12, pas 47). |
| `fix-22-test3-focus.png`, `fix-23-focus-sessions-repro.png`, `fix-24-focus-documents.png` | Navigation clavier vivante : ring item 0 (Table ronde), item 4 (Sessions), item 5 (Documents) — lu au pixel à chaque étape. |
| `fix-25-documents-ouvert.png` | **Bug 3 AVANT drag** : panneau Documents ouvert au clavier (Entrée = `ouvrir_couche`), thumb [176→612] (contrat bug 2 intact), liste live du disque. |
| `fix-26-apres-drag-thumb-racine.png` | **Bug 3 CORRIGÉ — preuve principale** : drag du thumb (événement pointeur réel via portail) → pilule [201→637] (trajet intégral vers le bas) + contenu défilé (diff 7,7 % des pixels de liste, bbox = liste entière). |
| `fix-27-drill-evidence.png`, `fix-28-clic-reessai.png` | Clic press+release sur une ligne Documents : `clicked()` non déclenché (mouvement = intention drag chez egui) — constat outillage, **pas** une régression du patch (voir ci-dessous). |
| `fix-29-head-clic-ligne.png`, `fix-30-head-clic-3px.png` | Même clic tenté sur le binaire HEAD `d5af274` (patch mis de côté) : même échec → limitation préexistante/outillage, pas une régression des correctifs bug 3. |
| `fix-31-final-avant-drag.png` … `fix-39-clean-apres-drag.png` | En fin de session, la route pointeur/molette du portail est morte (drag/scroll n'arrivent plus à l'app — clavier OK, `setup_window_targeting`/`activate_window` ne y remédient pas) : séries « aucun effet » documentées pour honnêteté. La preuve fix-25→26 précède la rupture, même code binaire que le commit. |

**Finding consigné (hors périmètre bug 3, PRÉEXISTANT — prouvé sur HEAD)** : lancement frais +
Tab×2 + Entrée sur un item placeholder (Skills/Agents) → l'app se termine proprement (`exit(0)`,
pas de panic — tracé strace `exit_group` depuis `main()` ; WAYLAND_DEBUG : touche livrée sans
release, sortie ~7 s après). Reproduit à l'identique sur `d5af274` sans le patch bug 3. Inoffensif
si une couche est déjà ouverte. Les chemins de la story (Table ronde, Sessions, Documents) sont
survivants — captures de survie : fix-22→25. Investigation dédiée à ouvrir (non bloquant).

Couverture automatique ajoutée : `drag_du_thumb_fait_defiler_la_liste` (headless, vrai mécanisme
egui : press + mouvement 120 px + relâchement sur le slot → `scroll > 0` borné à l'overflow).
Comptes finaux : 157 tests verts, 0 warning.
