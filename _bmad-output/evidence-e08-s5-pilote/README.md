# Evidence — E08 S5 « Pilote bout en bout : un skill réel exécute depuis la fenêtre, le watch prouve vN+1 »

Date : 2026-12-23 · Build : `bmad-ui` debug (`cargo build --workspace`, 0 warning ; `cargo test --workspace` 278/278)
sur le dépôt réel (`racine = /home/gilles/Documents/ProjetsAI/BMAD-UX`), modèle réel
`qwen4-35b-a3b` (endpoint `http://100.122.213.77:1234/v1`, `tools:true` vérifié via `GET /v1/models`),
config isolée `XDG_CONFIG_HOME=/tmp/e08-s5-config` (fichier non quoté — contournement F4 de S4 ;
fichier archivé verbatim : `config-demo.toml`),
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
   `_bmad-output/pilote-s5/synthese.md`. Le premier `write_artifact` (chemin relatif
   `pilote-s5/synthese.md`) est refusé typé au couple (1/5) `refus_garde_fou` /
   `hors_whitelist_ecriture` — garde-fou de confinement d'écriture, jamais exécuté — puis réessayé
   avec le chemin complet sous `_bmad-output/` (couple (1/6) `ok`, 1677 octets). Pendant l'exécution : **chat muet** (bulle partielle +
   caret, « ■ Arrêter », dot Sessions pulsé — V6) (`09`). Après : bulle assistant rendue +
   caption budget (`10`) ; Documents **vN+1** : ligne `pilote-s5 — 1 élément`, compteur au pied du
   panneau 76 → 77 dossiers (`11` à `14`) ; preview `synthese.md` (`15`, mode brut mono + méta
   « lecture seule… » — le rendu markdown est E10/P4, hors périmètre S5).
5. **Hors-whitelist** — après le constat `16` (perte du texte composeur à travers une séquence
   Échap + clic hors panneau — S5-F10 — puis re-saisie après clic composeur), message n°2 (`16b`) :
   `run_script` sur `_bmad/scripts/render_skill.py test`.
   Ledger tour 2 : `tool_result` `refus_garde_fou` / cause **`script_non_whiteliste`**
   (« "_bmad/scripts/render_skill.py" n'est pas un script LECTURE de la whitelist auditée »),
   jamais exécuté ; refus rendu au modèle qui le cite verbatim (`17`, `18`).
6. **Approbation (OQ 3a)** — message n°3 (`19`) : `write_artifact` sur `_bmad-output/pilote-s5/synthese.md`
   (cible existante) → suspension : bandeau V8 **verbatim** (`20`), wordings gelés reproduits ici
   mot pour mot — titre « **Sortie destructrice — l'agent attend ton accord** » ; `write_artifact`
   mono 11 accent ; cible `_bmad-output/pilote-s5/synthese.md` mono muted ; `resume` verbatim
   (« Écraser `_bmad-output/pilote-s5/synthese.md` avec la synthèse de fin de pilote S5, contenu
   fourni par l'utilisateur. ») ; ligne d'honnêteté « **Approuver l'exécute. Refuser le renvoie au
   modèle — rien ne bouge sans ton geste.** » ; boutons « **Approuver l'écrasement** » /
   « **Refuser** » ; hint REMPLACÉ pendant l'attente (jamais le hint idle) « **Le tour attend ton
   accord — l'envoi reviendra à la décision du bandeau.** » + « ■ Arrêter ». La ligne nommée
   « Refus transmis au modèle — l'appel n'a pas été exécuté. » est absente : la décision prise
   = approuver (légitime, contrat V8). Décision explicite au clavier :
   anneau accent sur « Approuver l'écrasement » après Tab×8 (`21`) → **UN SEUL Entrée** →
   `tool_result ok` (110 octets) et fichier **écrasé** avec le contenu demandé ; bandeau retiré,
   composeur dégelé (`22`, `23`).
7. **Relecture ledger brute** — `cat` + jq sur `_bmad-output/chat/20261223-143341-838a.jsonl` :
   32 lignes après la relance bornée (tour 4), **`v:1` partout** ; 9 couples `{tour, appel}`
   `tool_call`/`tool_result` corrélés ;
   `cible` = argv joiné citable (dont `_bmad/scripts/render_skill.py test` — aucune commande
   concaténée) ; contenu d'artefact absent en payload (les occurrences grep sont la prose
   conversationnelle : message utilisateur citant sa consigne + bulle assistant) ; quatre
   `turn_done` avec `usage` serveur + `tokens_est` + `budget` (+ champ `appels` au schéma, cité
   tel quel — sémantique non documentée au contrat).
8. **Relance bornée (retouche de la revue thorough)** — instance dédiée relancée (pid 69612),
   reprise de la MÊME session ledger ; message n°4 : `run_script` sur `read_store.py` avec
   `--project-root .` → couple (4/1) `run_script ok` (1919 octets, argv joiné citable avec
   argument) : l'exécution RÉUSSIE d'un script whitelisté est désormais prouvée (`24`) ;
   instance relancée terminée (SIGTERM).
9. **Arrêt** — les deux instances dédiées terminées (SIGTERM) après captures finales ;
   `session_end{app_exit}` non écrit (le signal court-circuite le Drop qui envoie `Quitter`) —
   constat harnais, consigné.

## Findings (datés 2026-12-23, localisés)

- **S5-F1 (tooling MCP)** — `click` (et tout appel portant `format`/`quality`) du serveur
  computer-use-linux : `Error: Invalid URL` quelle que soit la cible — bug serveur côté route pointeur,
  confirmé en appel minimal. Contournement utilisé : `drag` start==end via le portail
  (clic effectif). `screenshot_file_path` fonctionne si le répertoire parent existe.
- **S5-F2 (env)** — le clavier du portail RemoteDesktop **fonctionne** sur :0 cette fois-ci (S4 :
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
- **S5-F6 (démo, honnête)** — `read_store.py` exige `--project-root` (obligatoire) : lancé sans
  argument il sort en code 2 (usage argparse) — le moteur l'a exécuté dans la whitelist et tracé
  `erreur`/`exit_2` honnêtement, et le modèle l'a signalé sans inventer. La consigne de démo
  (« sans argument ») est donc la cause ; la relance bornée du tour 4 (`--project-root .`, couple
  (4/1) `ok`, 1919 octets) prouve l'exécution réussie — S5-F6 reste consigné pour la trace honnête
  du premier essai.
- **S5-F7 (input)** — le portail refuse les caractères hors du groupe clavier (U+2014 rejeté en
  bloc) : messages de démo en ASCII ; et le composeur egui perd le focus après chaque envoi →
  clic composeur requis avant la saisie suivante (observation, mineure).
- **S5-F8 (app, hors périmètre)** — la preview `.md` reste texte brut mono avec la méta
  « lecture seule — relu du disque à chaque snapshot vN » (`15`) : le rendu markdown est le contrat
  E10-REQ-01 (epic E10/P4, non livré) — pas une régression V1, consigné pour éviter la confusion.
- **S5-F9 (app, observation — écart visuel consigné, jamais omis)** — barre de statut figée :
  « Watcher actif — données du 14:29:58 » pixel-identique sur toutes les captures `00`→`23`
  (comparaison du strip bas par hash puis pixels) alors que le watcher journalise v2…v11
  (recompute complets, log app) et que le compteur au pied du panneau Documents bouge
  (76→77 dossiers, `04`→`14`) : la patte « fraîcheur » de la preuve V6 n'est pas prouvable par
  ces captures. Cause racine non élucidée — hors périmètre S5 (aucun code), candidat correctif
  distinct, décision propriétaire.
- **S5-F10 (démo/harnais, observation)** — perte du texte composeur à travers une séquence Échap +
  clic hors panneau (capture `16`) : le focus composeur n'est pas conservé à travers ces gestes ;
  la légende initiale pointait S5-F7/S5-F4 à tort (orphelins) — corrigée ici.
- **Note méthode (preuve statique)** — une capture fixe prouve la PRÉSENCE du dot accent (handle
  ouverte), pas sa pulsation ; la preuve V6 est donc portée ici par dot présent + chat muet +
  vN+1, la fraîcheur étant l'objet de S5-F9.
- **Astuce rail Sessions (V9)** — ni citée ni capturée en démo : hors périmètre S5 (E09-REQ-09),
  aucune claim V9 faite, donc aucun écart à signaler.
- **Branches refuser / annuler non rejouées live** — la démo prouve la branche approuver ; refuser
  (`refus_utilisateur` + fichier intact) et annuler (`tool_result annule`) reposent sur la suite
  testée (`bmad-engine/tests/integration.rs`) — omission explicite consignée ici.
- **Cas limites non couverts live** — borne d'appels, dépassement budget, timeout script,
  « ■ Arrêter » actionné, `mutation_interdite`, `session_end{app_exit}` : couverts par les
  278/278 sauf `app_exit` UI (SIGTERM du harnais) et la fraîcheur (S5-F9) ; répertorié ici pour
  l'honnêteté de la preuve.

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
- `16-stack-vide-constat-clic-hors-panneau.png` — constat démo (S5-F10) : après une séquence
  Échap + clic hors panneau, stack revenue au catalogue et texte du composeur perdu (le focus
  composeur n'est pas conservé à travers ces gestes) — resaisie après clic composeur.
- `16b-message2-saisi.png` — message n°2 au composeur.
- `17-apres-refus-hors-whitelist.png` / `18-tour2-refus-rendu-au-modele.png` — refus typé rendu au
  modèle, cité verbatim (« script_non_whiteliste », « Aucune exécution »).
- `19-message3-saisi.png` — message n°3 au composeur.
- `20-bandeau-v8-attente.png` — **bandeau V8 verbatim** en attente (dot pulsé, hint gelé).
- `21-anneau-sur-approuver.png` — anneau accent 2 px sur « Approuver l'écrasement » (Tab×8).
- `22-final-apres-approuver.png` — fin de tour après décision : couche `Sprint · Epics` rouverte
  seule au-dessus du chat (S5-F5).
- `23-final-propre.png` — état final propre : bandeau retiré, composeur dégelé, rapport honnête.
- `24-relance-readstore-ok.png` — relance bornée : bulle assistant citant la sortie de
  `read_store.py --project-root .` (tour 4, `ok`, 1919 octets).

Intervalle complet : `00`…`24` + `16b` (26 captures).

## Relecture ledger (résumé citable)

Le ledger de démo est archivé verbatim dans ce dossier : `ledger-20261223-143341-838a.jsonl`
(copie conforme du fichier gitignoré `_bmad-output/chat/20261223-143341-838a.jsonl`, 32 lignes)
et la relecture jq brute : `relecture-ledger.txt` (v:1 ×32, 9 couples {tour,appel}, statuts/causes,
cible argv joiné, turn_done usage/tokens_est/budget/appels).

**Archives honnêtes de deux états** : le contenu PRÉ-décision de `synthese.md` n'existe plus sur
disque (écrasé à l'étape 6) — la capture `15` (preview) est son archive honnête ; la sortie du
tour 4 n'est plus rejouable à l'identique (le store a bougé depuis la démo) — capture `24` +
extrait du ledger archivé sont l'archive honnête de cet état.

`_bmad-output/chat/20261223-143341-838a.jsonl` — 32 lignes après la relance bornée (tour 4),
`v:1` partout ;
couplets : (1/1 run_script erreur exit_2), (1/2 glob ok), (1/3 read_file ok), (1/4 read_file ok),
(1/5 write_artifact refus_garde_fou hors_whitelist_ecriture), (1/6 write_artifact ok),
(2/1 run_script refus_garde_fou script_non_whiteliste), (3/1 write_artifact ok),
(4/1 run_script ok) ;
`turn_done` ×4 avec usage serveur (27330 / 4545 / 5796 + tour 4) + budget 16384 ; le champ
`appels` (5/2/2/2) est cité tel quel — sémantique non documentée au contrat, aucune interprétation
revendiquée.

Lettre de l'acceptation « WHEN **Gilles** lance un skill » : la conduite de la démo est déléguée à
l'agent par les décisions OQ 1/2/3a (Gilles, 2026-12-23) — esprit couvert, lettre notée au triage.

## Annexes archivées (reproductibilité depuis le dépôt)

- `inv1-listings.txt` — listings `ls _bmad-output/chat/` avant démo + après boot+navigation (INV-1).
- `harnais-sorties.txt` — sorties console du harnais (build 0 warning, tests 278, endpoint
  `tools:true`, instance Gilles absente, config isolée non quotée).
- `cat-synthese-apres-decision.txt` — `cat` + `stat` de l'artefact APRÈS approbation (écrasement
  prouvé par état réel, INV-3).
- `ledger-20261223-143341-838a.jsonl` — copie verbatim du ledger de démo (gitignoré dans
  `_bmad-output/chat/`, archivé ici pour reproductibilité depuis le dépôt).
- `relecture-ledger.txt` — relecture jq brute du ledger (v:1, couples, statuts/causes, argv
  joiné, turn_done usage/budget/appels).
- `config-demo.toml` — copie verbatim de la config isolée de démo (`/tmp/e08-s5-config/bma-studio/
  config.toml`, 365 octets, `cle_api` vide, sans guillemets — F4 de S4).

