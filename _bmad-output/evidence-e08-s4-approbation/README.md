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
