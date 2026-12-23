# Evidence — E08 S4 « Sortie destructrice sous approbation explicite » (revue visuelle AGENTS.md)

Date : 2026-12-23 · Build : `bmad-ui` debug contre stub SSE local (127.0.0.1:8765),
réglages isolés via `XDG_CONFIG_HOME=/tmp/e08-s4-config`, projet factice
`/tmp/bmad-e08-s4-visual` (skill `bmad-agent-architect` + cible `_bmad-output/e08-s4-existe.md`).

## Ce qui a été fait

- Build workspace propre (`cargo build --workspace`, 0 warning) ; app lancée avec succès
  (`00-boot.png` — cockpit Winston, watcher actif, rail visible).
- Stub SSE OpenAI-compatible monté pour l'occasion (POST `/v1/chat/completions` → tool call
  `write_artifact` sur cible existante ; re-POST avec `role:"tool"` → texte final).

## Constat — injection d'entrée INDISPONIBLE dans la session (finding daté 2026-12-23)

La revue visuelle fonctionnelle (clics « Approuver »/« Refuser », « ■ Arrêter », Tab/Enter)
n'a PAS pu être menée :

- `click` du MCP computer-use-linux échoue systématiquement (`Error: Invalid URL`) sur toute
  cible — fenêtre BMAStudio comme fenêtre témoin (terminal Ptyxis) : bug outil, pas ciblage.
- `press_key` (route RemoteDesktop portal) est accusé de réception mais n'a AUCUN effet
  observable sur l'app egui : 8 tentatives (ctrl+b ×4, Tab, Return, après `activate_window`
  avec vérification de focus shell) — captures strictement identiques octet pour octet
  (`08-ctrlb-final.png` ≡ `00` sans rail ni anneau de focus). `drag` (zéro-distance) : idem.
- Aucune route locale de secours : `/dev/uinput` permission refusée, ni `xdotool`, `ydotool`,
  `wtype`, `pip`/`python-xlib`, `sudo` (no-new-privs).

C'est la contrainte S2 anticipationnée par le plan (« Si l'injection pointeur est indisponible
(constrainte S2), opérer au clavier et le consigner ») — ici le clavier portal est également
muet, donc NI clic NI clavier : la vérification visuelle fonctionnelle est BLOQUÉE environnement,
pas par omission. Conformément à AGENTS.md, le blocage est consigné ici explicitement.

## Contrepartie de preuve (non visuelle)

La sémantique V8 complète est couverte par les suites testées (270 verts au total) :
consommation/remplacement du bandeau, payload verbatim, INV-2 (ligne honnête payload incomplet),
fins d'attente, wordings figés mot pour mot contre la section « Approbation destructrice »
d'EXPERIENCE.md, hint + gel composer, pont décision (commande exacte avec l'id émis, zéro
commande sans bandeau), et matrice moteur S4 (suspension, approbation, refus `role:"tool"`,
annulation K3a + `tool_result{annule}`, argv `tickets.py mark` fixé, id inconnu ignoré).
La relecture ledger brute (`cat` + jq) a été faite sur un ledger de test : `v:1` par ligne,
couples `tool_call`/`tool_result` corrélés, statut `refus_utilisateur` citable, contenu et
`resume` absents du fichier.

## Captures

- `00-boot.png` — app lancée contre le stub (boot nominal, avant toute tentative d'entrée).
- `08-ctrlb-final.png` — état après 8 tentatives d'injection clavier (portal) : aucune variation
  pixel — preuve du blocage d'entrée.
## Re-derivation 2026-12-23 (loopback #1) — re-test d'injection RETESTÉ réellement

Conformément à la note du plan (« l'injection doit être RETESTÉE réellement pendant la passe
visuelle de la re-dérivation »), la passe visuelle a été rejouée avec le MCP computer-use-linux
de cette session (`doctor()` : `can_send_development_input: true`, portail RemoteDesktop
pointer+clavier annoncés) :

- App relancée contre le même stub SSE (127.0.0.1:8765), config isolée
  (`XDG_CONFIG_HOME=/tmp/e08-s4b-config`), projet factice `/tmp/e08-s4b-projet`
  (skill `bmad-agent-architect`, cible `_bmad-output/e08-s4-existe.md`). Boot nominal capturé
  (`redet-2-00-boot.png`, catalogue « bmad-agent-architect » visible).
- `click` (MCP) : **encore cassé** — `Error: Invalid URL` sur toute cible (fenêtre BMAStudio
  par `window_id` ET par `window_title`), même bug outil que la première dérivation.
- `press_key` (route portail RemoteDesktop) : accusé de réception avec vérification de focus
  (« focused with exact window-focus verification before input »), mais AUCUN effet sur l'app :
  Tab (anneau de focus absent du premier stop rail) et Ctrl+B (rail non replié). Preuve pixel :
  le recadrage fenêtre `redet-2-05-full.png` est **identique octet pour octet** au boot
  (md5 égal) ; le diff desktop entre captures post-press_key porte d'autres fenêtres, pas BMAStudio.
- Secours locaux toujours absents (`doctor` : uinput permission refusée, ni xdotool/ydotool/
  wtype/PIXELFLUX) ; egui n'expose pas d'arbre AT-SPI (routes `perform_action`/`set_value` inapplicables).

**Verdict : injection d'entrée TOUJOURS BLOQUÉE environnement** (ni clic ni clavier), consigné
explicitement conformément à AGENTS.md — la vérification visuelle FONCTIONNELLE (bandeau V8,
Tab/anneau, Entrée sur bouton focusé) reste impossible dans cette session ; la vérification
visuelle de boot est capturée ci-dessus.

### Contrepartie preuve (re-dérivation)

- `cargo test --workspace` : **273 verts, 0 warning** — delta réel = 18 tests neufs :
  baseline S3 255 + matrice S4 15 (première dérivation, 270 = 255+15) + test clavier bandeau 1
  + VG-1 1 + EC-3 1.
- Relecture ledger BRUTE refaite sur un ledger de test frais (moteur réel contre stub, refus
  `write_artifact`) : `v:1` par ligne, couples `tool_call`/`tool_result` corrélés
  `{tour:1, appel:1}`, statut `refus_utilisateur` + cause citables, `resume` du modèle et
  contenu d'artefact ABSENTS du fichier, fichier cible INTACT.
- Relais verbatim `resume` vérifié de bout en bout sur moteur réel : événement
  `ApprobationRequise{resume:"je rafraîchis la note pour la revue"}` — texte du modèle tel quel.

### Captures (re-dérivation)

- `redet-2-00-boot.png` / `redet-2-05-full.png` — boot nominal (identiques : preuve du blocage).
- `redet-2-03-tab.png` / `redet-2-04-ctrlb.png` — captures plein écran après Tab puis Ctrl+B
  (portail accusé, aucune variation pixel dans la fenêtre BMAStudio).

## 3e passe — revue visuelle fonctionnelle ACHEVÉE live sur bac à sable Xvfb (2026-12-23)

Les deux passes précédentes étaient bloquées par les routes portail/MCP. La 3e passe débloque l'entrée
par une autre route : **écran virtuel Xvfb (:2) + XTEST (libXtst)** — bac à sable X11 indépendant du
portail (F1) et du pointeur XWayland (F3). App lancée sur :2 (`env -i DISPLAY=:2 XDG_CONFIG_HOME=…
HOME=… ./target/debug/bmad-ui /tmp/e08-s4b-projet`), injection XTEST (clics + touches), captures
XGetImage. Fenêtre sans WM : focus posé explicitement (`XSetInputFocus`) après chaque lancement —
sans WM le focus reste sur root et les touches sont mortes silencieusement (observé une fois, puis
recalibré à chaque capture du ring).

### Scénarios vérifiés live (captures ci-dessous)

1. **Bandeau `write_artifact` verbatim + approbation à la souris** (`v5-28`, `v5-29`) : titre
   « Sortie destructive — l'agent attend ton accord », `write_artifact` mono 11 accent, cible
   `_bmad-output/e08-s4-existe.md` mono 11 muted, `resume` « je rafraîchis la note pour la revue »
   verbatim, ligne d'honnêteté figée, boutons « Approuver l'écrasement » (primaire aplati) /
   « Refuser » (fantôme), hint gelé « Le tour attend ton accord — l'envoi reviendra à la décision du
   bandeau. », « ■ Arrêter ». Clic sur approuver → fichier cible = « NOUVEAU VISUEL », re-POST stub
   avec `tool` → bulle « traité », bandeau + « ■ Arrêter » retirés, ledger `tool_result{ok}`.
2. **Refus par la ligne clavier V8** (`f2-01` → `f2-07`) : composeur accepte la saisie (ring accent
   pendant la composition), envoi → bandeau ; cycle Tab : ring sur les stops rail puis **anneau accent
   2 px sur « Approuver l'écrasement » (`f2-04`) puis sur « Refuser » (`f2-05`)** ; `Entrée` sur le
   bouton focusé → refus : ligne FAINT « Refus transmis au modèle — l'appel n'a pas été exécuté. »
   dans le fil (jamais rouge), bandeau + dots retirés, composer dégelé ; fichier cible INCHANGÉ
   (« NOUVEAU VISUEL » hérité de la passe 1 — rien n'a été exécuté) ; ledger
   `tool_result{refus_utilisateur}` + extrait « refusé par l'utilisateur — l'appel n'a pas été
   exécuté » ; stub re-POST avec `role:"tool"` → « traité » (la boucle reprend). **Observation F7** —
   le premier `Entrée` après Tab est avalé silencieusement (voir findings).
3. **Branche `update_state`** (`f3-01`) : bouton primaire « Approuver la mise à jour », cible
   « epic-x #3 → done », `resume` synthétisé quand le modèle l'omet : « 3 passerait à « done » — la
   mutation passe par tickets.py, médiatisée par le moteur. » (synthèse honnête par kind, pince VG-1).
4. **■ Arrêter pendant l'attente** (`f3-02`) : clic en attente pendante (aucun minuteur — l'attente
   persiste jusqu'à décision) → bandeau retiré immédiatement, dot pulsé (handle ouverte) retiré,
   composer dégelé (hint idle) ; ledger `tool_result{annule}` + `turn_abort{texte_recu:0}`.
   **Observation** — la note FAINT K3a « Réponse interrompue à ta demande. » est portée par la bulle
   partielle assistant (`TourAnnule`, chat.rs) : partiel vide ici (le stub n'émet que le tool_call,
   zéro token avant suspension) → rien affiché dans le fil — cohérent avec la sémantique E06 du
   partiel vide (tests `annulation_partiel_conserve` vs cas vide) ; pas une régression S4.

### Findings (datés 2026-12-23, localisés)

- **F1 env** : xdg-desktop-portal 1.21.1 abort SIGABRT sur tout `CreateSession` RemoteDesktop
  (assertion xdp-session.c:300, `journalctl --user`) → routes portail externes mortes ; sessions MCP
  invalidées à chaque crash.
- **F2 tooling** : MCP `click` (et `screenshot_file_path`) toujours « Invalid URL » (bug serveur côté
  pointeur) — confirmé sur les deux passes précédentes.
- **F3 env** : XTEST via XWayland inefficace sur :0 (pointeur X esclave Wayland) ; winit 0.30 ne lit
  le pointeur que via XI2. Solution retenue : écran Xvfb natif (:2) + XTEST — contrôle complet
  (clics + touches).
- **F4 app (incidental, hors périmètre E08 S4 mais réel)** : le parser config TOML **ne strippe pas
  les guillemets** alors que le serializer les écrit → `url = "http://…"` chargé littéral → engine
  POSTe une URL invalide → « LM Studio semble éteint » sans aucune connexion TCP ; l'édition du champ
  URL en Réglages persiste la valeur corrompue (round-trip cassé). Preuves passes précédentes
  (v5-21/23/24). Contournement harnais : fichier non quoté, ne jamais éditer le champ live.
- **F5 env/app** : instances :0 lancées dans cette session ne peignent jamais l'overlay couches ;
  Xvfb oui. Root cause non élucidée — consignée comme spécifique environnement.
- **F6 app (observation UX)** : pas d'entrée clavier directe à « ＋ Nouvelle conversation » (widget
  egui custom click-only) ; les lignes du sélecteur roster sont par contre clavier (↑↓+Enter).
- **F7 app (live, ligne clavier V8 — périmètre E08 S4)** : après envoi d'un message, le composeur
  **garde le focus egui** (`.lock_focus(true)` fait matcher Tab par le filtre d'événements du TextEdit
  → egui ne pose pas `focus_direction` → le focus ne quitte jamais le composeur ; le TextEdit consomme
  Tab en indentation). Conséquence observée sur :2 (`f2-05` → `f2-06` → `f2-07`) : le premier `Entrée`
  sur le bouton de décision focusé est un no-op silencieux (le gate composeur cède — `focus_bandeau` —
  sans allouer le widget ; le dead-man switch egui relâche alors le focus en fin de ce frame), le
  **second** `Entrée` déclenche la décision. Impact sûreté nul (aucune exécution sans décision
  explicite — INV-1 tient ; la route souris est un clic), mais la ligne gelée « `Entrée` n'active que
  le bouton focusé » ne tient qu'après un `Entrée` inerte : l'utilisateur perçoit « Entrée ne marche
  pas, il faut appuyer deux fois ». Correctifs candidats (décision du propriétaire) : le shell relâche
  le focus composeur à Tab, ou route `Entrée` vers le bouton focusé quand `focus_bandeau` malgré
  `focus_compositeur`. NON corrigé dans cette passe (revue = consignation). **CORRIGÉ le 2026-12-23 (même jour)** — voir la section « Correctif F7 + re-vérification visuelle (4e passe) » ci-dessous.

### Captures (passe live)

- `v5-28-banniere4-full.png` — bandeau `write_artifact` verbatim (état attente, dots pulsés).
- `v5-29-apres-approuver-full.png` — après approbation souris : bulle « traité », bandeau retiré.
- `f2-01-compo.png` — composeur accepte la saisie, ring accent pendant la composition.
- `f2-02-banniere.png` — bandeau avant refus clavier (hint gelé + « ■ Arrêter »).
- `f2-03-tab1.png` — ring sur stop rail après 1er Tab (cycle clavier atteignable).
- `f2-04-tab4.png` — anneau accent sur « Approuver l'écrasement ».
- `f2-05-tab5.png` — anneau accent sur « Refuser ».
- `f2-06-enter1.png` — 1er `Entrée` : bandeau toujours là (avalé — F7).
- `f2-07-enter2.png` — 2e `Entrée` : refus — ligne FAINT dans le fil, bandeau retiré, composer dégelé.
- `f3-01-update.png` — branche `update_state` : « Approuver la mise à jour », résumé synthétisé.
- `f3-02-arreter.png` — après « ■ Arrêter » en attente : bandeau retiré, composer dégelé.

Relecture ledger brute sur cette passe : les trois décisions citables sur disque (INV-3) — `ok`
(approbation), `refus_utilisateur` (refus), `annule` + `turn_abort` (annulation) — `v:1` par ligne.

## Correctif F7 + re-vérification visuelle (4e passe) — 2026-12-23

Finding F7 **CORRIGÉ** (décision Gilles 2026-12-23 : correctif définitif, racine, pas pansement).
La 3e passe restait la preuve du symptôme (`f2-05` → `f2-06` → `f2-07`) ; la 4e passe prouve le
correctif sur la même route (Xvfb :2 + XTEST).

### Forme retenue — réconciliation bidirectionnelle des deux systèmes de focus

Racine : deux systèmes de focus désaccordés sur le chemin `Entrée`. L'anneau clavier
(`NavState`/`Stop`) portait un stop de décision pendant que le composeur gardait le focus egui
(`lock_focus` + redemande à chaque envoi + filtre Tab du TextEdit) : `has_focus("chat_composer")`
restait vrai sans saisie délibérée — le garde `focus_compositeur` (INV-1) avalait le PREMIER
`Entrée`, le gate composer cédait à l'anneau (`focus_bandeau`), le dead-man's switch egui
relâchait le focus composeur en fin de frame ; le SECOND `Entrée` déclenchait.

- **Règle 1 — Tab = geste de l'anneau** : `tab_cycle_anneau` (main.rs) avance l'anneau ET
  `surrender_focus(Id("chat_composer"))`. Le signal `has_focus` redevient honnête : un focus
  composeur équivaut désormais à une saisie réelle (clic/refocus délibéré), jamais un résidu
  post-envoi. Le garde `focus_compositeur` de `decision_entree` reste **INTACT** — il ne bloque
  plus que le composeur engagé → le PREMIER `Entrée` route (ligne gelée V8 vraie au premier appui).
- **Règle 2 — miroir** : composeur focusé egui ⟹ `NavState::relacher_focus_decision()` chaque
  frame dans le bloc de câblage (rail.rs). L'anneau ne reste jamais sur un bouton de décision
  pendant la saisie : « pas d'auto-approbation pendant la saisie » devient **structurel** (et non
  plus défensif), et la fuite « re-clic composeur avec anneau périmé sur bouton » est fermée.
- **Candidat B rejeté** (router `Entrée` vers le bouton focusé en court-circuitant
  `focus_compositeur`) : il inverserait le garde qui protège « la saisie gagne » — un `Entrée`
  pendant la saisie avec anneau périmé sur un bouton déclencherait une décision (atteinte INV-1).
  Conservé seul il casse ce cas ; combiné à la règle 2 il casse le cas 1 (l'anneau relâché dès que
  le composeur est focusé, le route B ne peut plus rien router). La réconciliation A traite les
  DEUX systèmes de focus au lieu d'un des deux.

### Tests — 274 → 278, 0 warning

- Table de vérité `decision_entree` étendue + `reconciliation_anneau_composeur_avant_routage`
  (les deux sens de la réconciliation, avant le routage) ; `composeur_engage_relache_le_focus_decision`
  (rail.rs : miroir + focus rail/None intacts + fin d'attente) ; harnais egui headless
  `tests_f7_premier_entree` : `premier_entree_declenche_apres_tab` pince le PREMIER `Entrée`
  déclenchant sur le focus egui RÉEL (chrome peint avant le composeur, frame de chauffe du filtre
  `lock_focus` comme dans l'app réelle) et `saisie_reelle_relache_l_anneau_aucune_decision` pince
  le miroir INV-1 (1re et 2e pression inertes pendant la saisie).
- `cargo test --workspace` = **278 passed / 0 failed** (baseline 274 + 4 ; bmad-ui 115) ;
  `cargo build --workspace` **0 warning**.
- Pinning vérifié : retirer la ligne `surrender_focus` fait ÉCHOUER les deux tests F7
  (« le composeur doit relâcher le focus egui à Tab ») — les tests pincent bien le correctif.

### Re-vérification visuelle live (route prouvée de la 3e passe : Xvfb :2 + XTEST)

Séquence rejouée sur bac à sable (app `target/debug/bmad-ui` du correctif, stub SSE, projet
factice, ledger isolé) : envoi « ok » → bandeau V8 verbatim (`f7fix-01`) → Tab ×9 → anneau accent
sur « Refuser », composeur libre (`f7fix-02`) → **UN SEUL `Entrée`** → ledger
`tool_result{refus_utilisateur}` (tour 2, 13:24:43) + re-POST stub `role:"tool"` → bandeau retiré,
ligne FAINT « Refus transmis au modèle — l'appel n'a pas été exécuté. », bulle « traité »
(`f7fix-03`) ; cible `_bmad-output/e08-s4-existe.md` INCHANGÉE (« CONTENU-ORIGINAL-NE-PAS-ECRASER »).
Le PREMIER `Entrée` déclenche — F7 corrigé en live.

Constat hors périmètre (consigné, pas de correctif S4) : le panneau Sessions se rouvre seul en fin
de tour après la décision (même observation sur la 3e passe, s5→s6) — la capture « après »
(`f7fix-03`) est prise après Échap (fermeture du panneau) ; l'état brut juste après la décision
est `f7fix-04`.

### Revue indépendante (AGENTS.md — session Bionic `b16e5802`, modèle par défaut)

Verdict **ADOPTABLE** : racine traitée structurellement (l'invariant « focus composeur ⟺ saisie
réelle » rétabli aux deux transitions, garde conservé en seconde serrure) ; INV-1 tient y compris
sur les frames transitoires (fenêtre théorique clic composeur + `Entrée` dans le même batch
d'événements, identique avant le correctif — INFO, consignée non bloquante) ; ligne gelée vraie au
premier appui avec un harnais dont la fidélité est vérifiée à la source egui 0.31.1
(`set_focus_lock_filter` une frame après acquisition, dead-man's switch `Focus::end_pass`,
`surrender_focus` no-op si non focusé) ; 115/115 tests bmad-ui verts. Deux points documentaires
mineurs appliqués : phrase sur la frame transitoire au bloc de câblage (main.rs), et effet de bord
assumé consigné au doc de `tab_cycle_anneau` — un Tab composeur focusé n'insère plus `\t` (Tab = LE
geste de l'anneau).

### Captures (correctif F7)

- `f7fix-01-avant-banniere.png` — bandeau V8 verbatim après envoi (composeur focusé egui).
- `f7fix-02-avant-anneau-refuser.png` — Tab ×9 : anneau accent sur « Refuser », composeur libre.
- `f7fix-03-apres-premier-entree.png` — après UN SEUL `Entrée` (panneau Sessions refermé par Échap)
  : bandeau retiré, FAINT nommé « Refus transmis au modèle — l'appel n'a pas été exécuté. », bulle
  « traité », composer dégelé.
- `f7fix-04-fin-tour-panneau-sessions.png` — état brut juste après la décision : le panneau
  Sessions s'est rouvert seul (fin de tour) par-dessus le chat (comportement préexistant hors
  périmètre F7, consigné).
