# Evidence — E08 S5 « Pilote bout en bout : un skill réel exécute depuis la fenêtre, le watch prouve vN+1 »

Date : 2026-12-23 · Build : `bmad-ui` debug (`cargo build --workspace`, 0 warning ; `cargo test --workspace` 278/278)
sur le dépôt réel (`racine = /home/gilles/Documents/ProjetsAI/BMAD-UX`), modèle réel
`qwen4-35b-a3b` (endpoint `http://100.122.213.77:1234/v1`, `tools:true` vérifié via `GET /v1/models`),
config isolée `XDG_CONFIG_HOME=/tmp/e08-s5-config` (fichier non quoté — contournement F4),
skill pilote = `bmad-agent-po` (Sofia, décision Gilles 2026-12-23 / OQ 2).

Route visuelle : MCP computer-use-linux de la session sur l'instance dédiée lancée sur :0
(pid 62634, fenêtre `BMAStudio` window_id 785694138) — décision Gilles 2026-12-23 (OQ 1).
L'instance ouverte par Gilles (pid 13597) était déjà absente au démarrage de la démo
(constaté par `ps -p 13597`) — rien à protéger, rien touché.

## Ce qui a été fait (déroulé live, dans l'ordre)

1. **Harnais** — config isolée sans guillemets ; build 0 warning ; tests 278/278 ;
   `ls _bmad-output/chat/` d'avant démo = **7 fichiers** (`/tmp/e08-s5-chat-avant-boot.txt`).
2. **Route visuelle** — screenshot MCP vérifié d'abord (route `xdg-desktop-portal` active) ;
   instance dédiée lancée sur :0 ; la fenêtre **peint sur :0** (catalogue, rail, barre de statut
   « Watcher actif ») — le constat F5 de S4 (« instances :0 ne peignent jamais l'overlay »)
   **n'est pas reproduit** ici. `click` du MCP toujours cassé (`Error: Invalid URL`, bug serveur) ;
   contournement prouvé : **drag à distance nulle via le portail RemoteDesktop = clic effectif**.
   Le clavier portail fonctionne cette fois-ci (S4 : muet) — Tab/Entrée/Échap/saisie tous effectifs.
3. **Boot + INV-1** — app sur la racine réelle ; navigation Sessions puis Documents sans geste
   pilote (`03-sessions-inv1.png`, `04-documents-inv1.png`) ; `ls _bmad-output/chat/` inchangé
   (7 → 7) et `_bmad-output/pilote-s5/` inexistant : **INV-1 tenue**.
4. **Session pilote** — Sessions → « ＋ Nouvelle conversation » (drag-clic) → sélecteur roster →
   ↑×4 → **Sofia — Product Owner** (`05`, `06`) → Entrée → panneau chat (`07`). Message n°1
   (`08`) : `run_script` sur `read_store.py` + `glob` + `read_file` ×2 + `write_artifact` neuf
   `_bmad-output/pilote-s5/synthese.md`. Pendant l'exécution : **chat muet** (bulle partielle +
   caret, « ■ Arrêter », dot Sessions pulsé — V6) (`09`). Après : bulle assistant rendue +
   caption budget (`10`) ; Documents **vN+1** : ligne `pilote-s5 — 1 élément`, compteur de pied
   76 → 77 dossiers (`11` à `14`) ; preview `synthese.md` (`15`, mode brut mono + méta
   « lecture seule… » — le rendu markdown est E10/P4, hors périmètre S5).
5. **Hors-whitelist** — message n°2 (`16b`) : `run_script` sur `_bmad/scripts/render_skill.py test`.
   Ledger tour 2 : `tool_result` `refus_garde_fou` / cause **`script_non_whiteliste`**
   (« "_bmad/scripts/render_skill.py" n'est pas un script LECTURE de la whitelist auditée »),
   jamais exécuté ; refus rendu au modèle qui le cite verbatim (`17`, `18`).
6. **Approbation (OQ 3a)** — message n°3 (`19`) : `write_artifact` sur `_bmad-output/pilote-s5/synthese.md`
   (cible existante) → suspension : bandeau V8 **verbatim** (`20` : titre figé, `write_artifact`
   mono accent, cible mono muted, `resume` verbatim, ligne d'honnêteté figée, « Approuver
   l'écrasement » / « Refuser », hint gelé + « ■ Arrêter »). Décision explicite au clavier :
   anneau accent sur « Approuver l'écrasement » après Tab×8 (`21`) → **UN SEUL Entrée** →
   `tool_result ok` (110 octets) et fichier **écrasé** avec le contenu demandé ; bandeau retiré,
   composer dégelé (`22`, `23`).
7. **Relecture ledger brute** — `cat` + jq sur `_bmad-output/chat/20261223-143341-838a.jsonl` :
   26 lignes, **`v:1` partout** ; 8 couples `{tour, appel}` `tool_call`/`tool_result` corrélés ;
   `cible` = argv joiné citable (dont `_bmad/scripts/render_skill.py test` — aucune commande
   concaténée) ; contenu d'artefact absent en payload (les deux occurrences grep sont la prose
   conversationnelle : message utilisateur citant sa consigne + bulle assistant) ; trois
   `turn_done` avec `usage` serveur + `tokens_est` + `budget` (+ champ `appels` au schéma).
8. **Arrêt** — instance dédiée terminée (SIGTERM) après capture finale ; `session_end{app_exit}`
   non écrit (le signal court-circuite le Drop qui envoie `Quitter`) — constat harnais, consigné.

## Findings (datés 2026-12-23, localisés)

- **S5-F1 (tooling MCP)** — `click` (et tout appel portant `format`/`quality`) du serveur
  computer-use-linux : `Error: Invalid URL` quelle que la cible — bug serveur côté route pointeur,
  confirmé en appel minimal. Contournement utilisé : `drag` start==end via le portail
  (clic effectif). `screenshot_file_path` fonctionne si le répertoire parent existe.
- **S5-F2 (env)** — le clavier du portail RemoteDesktop **fonctionne** sur :0 cette-ci (S4 :
  muet) ; la route Xvfb :2 + XTEST de S4 n'a pas eu besoin d'être rejouée. F3 (XTEST XWayland
  contre pointeur Wayland) non re-testé : inutile ici.
- **S5-F3 (app, live — cousin de F7 côté stop rail)** — un anneau clavier périmé sur un stop
  Rail hijack `Entrée` quand le composeur est engagé : la branche `Stop::Rail(i)` de `main.rs`
  (l.≈887) n'a pas de garde `composeur_engage` (contrairement à `decision_entree`) → l'Entrée
  de saisie ouvre une couche au lieu d'envoyer (observé : message n°1 resté au composeur,
  couche Sessions empilée). Workaround de démo : relâcher l'anneau par Ctrl+K → Échap
  (`pop_couche` libère `ChampPalette`). Correctif candidat (décision propriétaire) : étendre la
  réconciliation F7 au miroir composeur ⟹ relâcher tout stop Rail, comme pour les boutons de
  décision. NON corrigé ici (plan : aucun code).
- **S5-F4 (app, observation)** — « ＋ Nouvelle conversation » et les lignes du roster/du
  panneau Sessions restent click-only (F6 known, backlog id 6) ; avec `click` MCP cassé, la démo
  dépend du drag-clic ; aucun chemin clavier vers le sélecteur n'existe.
- **S5-F5 (app, observation — famille S4)** — en fin de tour **après décision d'approbation**,
  une couche overlay se rouvre seule au-dessus du chat, sans geste (observé : `Sprint · Epics`
  sur cette démo, `22` ; Sessions déjà observé en S4). Hors périmètre S5 ; consigné pour
  localisation. Les fins de tour sans décision (tour 1, tour 2) n'ont pas rouvert de couche.
- **S5-F6 (démo, honnête)** — `read_store.py` appelle `--project-root` obligatoire : lancé sans
  argument il sort en code 2 (usage argparse) — le moteur l'a exécuté dans la whitelist et tracé
  `erreur`/`exit_2` honnêtement, et le modèle l'a signalé sans inventer. La consigne de démo
  (« sans argument ») est donc la cause ; une relance avec `--project-root .` prouverait la
  lecture du store — non rejouée ici (l'acceptation S5 exige exécution whitelist + trace, tenue).
- **S5-F7 (input)** — le portail refuse les caractères hors du groupe clavier (U+2014 rejeté en
  bloc) : messages de démo en ASCII ; et le composeur egui perd le focus après chaque envoi →
  clic composeur requis avant la saisie suivante (observation, mineure).
- **S5-F8 (app, hors périmètre)** — la preview `.md` reste texte brut mono avec la méta
  « lecture seule — relu du disque à chaque snapshot vN » (`15`) : le rendu markdown est le contrat
  E10-REQ-01 (epic E10/P4, non livré) — pas une régression V1, consigné pour éviter la confusion.

## Captures

- `00-boot.png` — boot nominal sur la racine réelle (catalogue, rail, barre de statut).
- `01-tab1-test-injection.png` / `02-tab3-sprint.png` — re-test injection clavier : anneau accent
  visible après Tab (F5/S4-F1 non reproduits côté clavier).
- `03-sessions-inv1.png` / `04-documents-inv1.png` — navigation INV-1 sans geste pilote.
- `05-selecteur-roster.png` / `06-sofia-selectionnee.png` — sélecteur roster, Sofia surlignée (↑×4).
- `07-chat-sofia-ouvert.png` — panneau chat idle (« rien n'est envoyé avant ton premier message »).
- `08-message1-saisi.png` — message n°1 au composeur, « Envoyer » actif.
- `09-pendant-execution.png` — **V6** : chat muet pendant l'activité d'outils (bulle partielle +
  caret, « ■ Arrêter », dot pulsé).
- `10-chat-apres-tour1.png` — bulle assistant rendue + caption « 2323 tok · 14 % du contexte ».
- `11-documents-vn1.png` / `12-documents-vn1.png` / `13-documents-pilote-s5.png` /
  `14-documents-pilote-s5-row.png` — Documents vN+1 (compteur 76→77 dossiers), ligne `pilote-s5`.
- `15-preview-synthese-md.png` — preview `synthese.md` (brut mono, méta « lecture seule… »).
- `16-stack-vide-constat-clic-hors-panneau.png` — constat démo : clic hors panneau ferme la couche
  (S5-F7/S5-F4) — stack revenue au catalogue, texte perdu, resaisie après clic composeur.
- `16b-message2-saisi.png` — message n°2 au composeur.
- `17-apres-refus-hors-whitelist.png` / `18-tour2-refus-rendu-au-modele.png` — refus typé rendu au
  modèle, cité verbatim (« script_non_whiteliste », « Aucune exécution »).
- `19-message3-saisi.png` — message n°3 au composeur.
- `20-bandeau-v8-attente.png` — **bandeau V8 verbatim** en attente (dot pulsé, hint gelé).
- `21-anneau-sur-approuver.png` — anneau accent 2 px sur « Approuver l'écrasement » (Tab×8).
- `22-final-apres-approuver.png` — fin de tour après décision : couche `Sprint · Epics` rouverte
  seule au-dessus du chat (S5-F5).
- `23-final-propre.png` — état final propre : bandeau retiré, composer dégelé, rapport honnête.

## Relecture ledger (résumé citable)

`_bmad-output/chat/20261223-143341-838a.jsonl` — 26 lignes, `v:1` partout ;
couplets : (1/1 run_script erreur exit_2), (1/2 glob ok), (1/3 read_file ok), (1/4 read_file ok),
(1/5 write_artifact refus_garde_fou hors_whitelist_ecriture), (1/6 write_artifact ok),
(2/1 run_script refus_garde_fou script_non_whiteliste), (3/1 write_artifact ok) ;
`turn_done` ×3 avec usage serveur (27330 / 4545 / 5796 tok total) + budget 16384.