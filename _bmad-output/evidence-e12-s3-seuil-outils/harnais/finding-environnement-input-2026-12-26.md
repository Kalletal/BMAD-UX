# Finding daté — pile d'input cassée sur ce poste (E12 S3, reprise 2026-12-26 ~17:00-17:30)

**Contexte** : reprise du build `bmad-build` step-03 (phase P1) après compaction. Story de preuve
HITL ; mandat gelé : l'AGENT mène la démo via computer-use-linux sur l'instance dédiée, Gilles
observe et tranche les écarts. Ce finding consigne pourquoi la démo est BLOQUÉE sur l'input —
règle AGENTS.md : dire explicitement, jamais en silence.

## Cause racine découverte (explique aussi les échecs d'input des sessions précédentes)

Au démarrage de cette session, la fenêtre mutter **« Bureau à distance »**
(`xdg-desktop-portal-gnome`, ex. window_id 785694767, bounds (663,366) 660×500) était OUVERTE :
dialogue de consentement RemoteDesktop avec l'interrupteur
« Autoriser l'interaction à distance » ÉTEINT et « Partager » inerte. Tant que ce consentement
n'est pas donné, **toute requête d'input portal reste en attente** (les appels `click` pendait ;
le dialogue disparaît quand la requête pendante expire). Le dialogue réapparaît à chaque
requête d'input portal (observé : ids 785694772→785694781 successifs).

Opérable via AT-SPI (GTK, sans pointeur) : `get_app_state` puis `click` sur le `switch`
(action toggle) puis sur le bouton « Partager » — démontré OK une fois (clic portal pending alors
débloqué : « Action sent through the remote desktop portal. », ok:true). MAIS la coordinate
mapping du clic portal reste NON FIABLE (matrice ci-dessous), donc la route pointer n'est pas
réemployable en l'état.

## Matrice des routes d'input testées (preuves : captures + md5)

| Route | Verdict | Preuve |
|---|---|---|
| XTEST pointer/clavier (shell, `/tmp/xh.py`) | **silencieusement ignoré** par XWayland/mutter | `XQueryPointer` inchangé après `XTestFakeMotionEvent` (600,600 → demandé 800,300/900,350) ; captures 04 ≡ 03d (md5 `bc2b1bd4…`) après clic xh.py |
| XSendEvent (fenêtre X 10485764, res_name `bmad-ui`) | accepté par X (rc=1) mais **ignoré par egui/winit** (événements synthétiques) | capture 12 ≡ 11 (md5 `75a38bd3…`) après clic XSendEvent sur l'engrenage |
| XWarpPointer | **fonctionne** (pointeur déplacé) mais aucun événement bouton disponible | (600,600) effectif après warp |
| Portal pointer (computer-use-linux stdio natif + consentement AT-SPI) | dispatch ok:true mais **mapping coordonnées non fiable** + dialogue par requête + fenêtres parasites | req (29,262) → survol ligne `bmad-agent-po` (capture 08 ; lecture pointeur desktop (1264,476)) ; req (200,400) → rien (09 ≡ 08) ; req (29,741) → fenêtre Nautilus parasite « OS » sur `/` (capture 10, window 785694780) |
| Portal clavier (`press_key` Ctrl+K) | dialogue de consentement apparu ; opération AT-SPI échouée une fois (`operation: False`), non retestée | /tmp/key-res.txt (pas de réponse) |
| Pont MCP Bionic `click` | **cassé au niveau pont** : « Invalid URL » pour tout jeu de paramètres (même minimal) | appels session |

## Activité pointeur externe suspectée

Survol/tooltip qui bougent SANS input de ma part entre captures : 03d = tooltip `bmad-ingest`
(y≈690) ; 08 = `bmad-agent-po` (y≈300) ; 11 = `bmad-agent-analyst` (y≈166). Plus la fenêtre
Nautilus « OS ». Soit présence physique à la machine, soit événements résiduels — À TRANCHER
par Gilles avant toute reprise de la démo.

## État intact vérifié à la pause (2026-12-26)

- `serveurs.jsonl` : 29 lignes, sha256 `1f4de32211581123…` (pré-démo) — **INV-1 intact**, aucun
  ledger de démo créé (`_bmad-output/chat/` = 12 fichiers).
- Config Gilles `~/.config/bma-studio/config.toml` md5 `e0dd21e5d75c806cc1c9578bf0b8a2b9` = AVANT.
- Instance dédiée vivante : PID 1577676 (window_id 785694766), vue Table ronde, aucun onglet
  changeant ; aucun processus fixture survivant (le pid 1583922 vu une fois était transitoire,
  disparu avant vérification `/proc`).
- Harnais P0 inchangé et vert (build/test/selftest/endpoint archivés).

## Captures produites pendant la reprise (numérotation continue)

- 03d état repris (Table ronde, tooltip ingest) ; 04, 05 clics xh.py sans effet (≡ 03d) ;
  05b plein écran (diagnostic z-order) ; 06/07 `click` pont natif sans réponse exploitable ;
  07b fenêtre « Bureau à distance » (consentement OFF) ; 08 après clic portal consenti
  (tooltip Sofia) ; 09 après 2ᵉ geste (≡ 08) ; 10 Nautilus parasite « OS » ; 11 tooltip Mary ;
  12 après XSendEvent (≡ 11).

## Décisions attendues de Gilles (mandat « tranche les écarts »)

- **A** — réparer la pile d'input (ex. installer `xdotool`/`ydotool` + daemon, ou activer une
  permission RemoteDesktop permanente, ou changer de session d'affichage) puis reprise P1 ;
- **B** — Gilles fait les gestes physiques pendant que l'agent scripte chaque pas, capture et
  vérifie (dérive du mandat « l'AGENT mène la démo » à consigner) ;
- **C** — démonstration live remplacée par la preuve moteur déjà verte (tests S1 + absence
  structurelle `OuvrirSession.selection_mcp: None`) ; le trou de démo live devient finding daté
  + ticket de reprise ; rien n'est inventé.

## Tentative de réparation (option A, décision Gilles 2026-12-26) — état au 17:55

- **sudo impossible** depuis cette session (« no new privileges » flag) → aucun install/daemon root.
- `wtype` 0.4 extrait du .deb (apt-get download sans root) : « Compositor does not support the
  virtual keyboard protocol » → mort. `ydotool` extrait : daemon = /dev/uinput (Permission denied)
  → mort sans root. `xdotool` absent ; XTEST de toute façon ignoré → inutile.
- **Portail clavier : FONCTIONNE.** Recette démontrée (captures 19→28) : processus frais par geste
  (stdin maintenu), consentement du dialog mutter opéré via AT-SPI DANS LE MÊME PROCESSUS
  (get_app_state puis click element_index, séquentiel — le cache AT-SPI est asynchrone ; un switch
  bloquant tue le serveur → un candidat par processus), puis la touche passe. Démontré : Ctrl+K
  ouvre la palette, Échap la referme, Tab déplace l'anneau de focus du rail, Entrée ouvre le
  panneau Sessions (capture 31). Une session longue dont la PREMIERE requête précède le
  consentement perd tous ses gestes (captures 21-26) → un processus frais par geste.
- **Portail bouton : mort partout.** Clic dispatché ok:true, motion/hover atteint l'app
  (l'anneau de survol suit le XWarpPointer), mais aucun effet bouton sur egui (engrenage/rail :
  captures 14→16 ≡ 13) NI sur GTK (gnome-calculator « 5 » aux coordonnées mesurées : affiche
  vide, captures 17/18). XSendEvent ignoré par winit. get_app_state retombe sur l'app wrong
  (pas d'arbre AT-SPI pour egui) → aucune route AT-SPI vers l'app.
- Conclusion : sans root, la pile d'input se répare **clavier uniquement**. La démo hitl reste
  faisable clavier (palette, rail Tab/Entrée prouvés) mais la traversée du focus est peu fiable
  entre couches (captures 32-34 : un Enter aveugle a ouvert « Skills & Workflows »).
- Option A complète pour Gilles (2 min de sudo) : `sudo apt-get install -y ydotool` puis
  `sudo ydotoold` (daemon root → injection uinput au niveau compositeur ; computer-use-linux
  utilise ydotool dès qu'il est présent — le doctor le vérifiera).
- Propreté : calculatrice de sonde tuée ; instance dédiée conservée (PID 1577676) ; panneau
  Sessions ouvert à la pause (capture 34) ; INV-1 intact (29 lignes, sha256 pré-démo).

## Limit structurelle trouvée dans le code (2026-12-26 ~18:10) — le clavier seul ne suffit PAS

`bmad-ui/src/rail.rs` `ordre_stops()` : la traversée Tab ne comporte QUE les icônes rail
(`Stop::Rail(0..7)`), les deux boutons d'approbation V8 (pendant attente) et le champ de la
palette — « Les placeholders texte n'apportent AUCUN stop ». Donc : panneau Sessions, sélecteur
d'agent, composer, Réglages/Serveurs MCP, formulaire = **aucun stop clavier**. Conséquence : la
voie clavier portail ouvre le panneau Sessions (prouvé, capture 41) mais ne peut PAS créer une
conversation ni composer un prompt. Sans clic injectable, la démo hitl est structurellement
impossible.

Voies de clic restantes : ydotool (daemon root de Gilles OK, mais socket `/tmp/.ydotool_socket`
`srw------- root root` → client gilles « Permission denied » ; un `sudo chmod 666` ou `setfacl`
suffit), ou gestes physiques de Gilles, ou preuve moteur (option C).

Instance : disparue à 17:57 sans trace de crash dans le log (fermeture externe probable, à
confirmer avec Gilles) ; relancée selon la recette §2 (PID 1611564, window_id 785694841),
INV-1 revérifié au boot (29 lignes), captures 38-41. Panneau Sessions ouvert à la pause.
## Correction 2026-12-26 (session 3) — diagnostic remplacé

La conclusion « pile d'input mutter épuisée → re-login » était FAUSSE. Gilles a tranché :
l'outil fonctionne, c'est l'usage qui était faux. Racines prouvées en session 3 :

1. **Pont Bionic** : `click` (tous paramètres), format jpeg et images inline renvoient
   « Invalid URL » — bug du client MCP de l'app, indépendant du serveur. Le serveur natif
   stdio répond correctement (`click` → `ok:true` en stdio direct, capture 65 = Réglages ouverts
   après clic helper sur l'engrenage).
2. **ydotool** : device virtuel `EV=7` (SYN|KEY|REL) sans axe ABS → `mousemove -a` no-op par
   conception. Les « clics atterrissant deux fois » de la session 2 n'ont jamais été reproduits.
3. **Portail pointer** : consentement dialog « Bureau à distance » requis par processus serveur ;
   recette fiable : `Space` (switch) + `Tab`×3 (« Partager », focus vérifié par le feedback
   « Focused element » du pont `press_key`) + `Enter` ; le clic en attente aboutit.
4. **Captures** : png → `screenshot_file_path` via pont (fenêtre ou plein écran) ; jamais jpeg/inline.

Recette définitive : basic-memory `main/recette-input-mcp-computer-use-linux` + AGENTS.md.
Preuves : captures 51→65 ; helper `/tmp/cu-helper.py` + `/tmp/cu.sh`.
