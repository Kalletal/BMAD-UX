# Preuves — ticket 14 « panneau chat singleton / brouillons par agent » (v2)

Décision produit Gilles 2026-12-28 RÉVISÉE (v2, citation littérale dans le plan) : un seul agent à
la fois — choisir B ferme A (commentaire non envoyé sauvegardé en mémoire temporaire), revenir à A
plus tard préremplit le composeur (brouillon CONSOMMÉ). Plan :
`../backlog/bug-panneau-nouvelle-conversation-singleton-plan.md`.

## Environnement du run

- Binaire : `target/debug/bmad-ui` (arbre v2 sur `13b3fc7`), lancé le 2026-12-28 à 11:03:41.
- PID **2747582** — tué par PID vérifié (`/proc/2747582/environ` = harness confirmé avant kill).
- Fenêtre **785695251** (BMAStudio, 1280×800).
- Harness : `XDG_CONFIG_HOME=…/e11-runtime/xdg`, projet à DEUX agents sur disque (`sonde` +
  `winston` ajouté via `.agents/skills/winston/roster.toml`) ; log `app-bug14-v2.log`.
- Entrées : souris via `/tmp/cu.sh` (serveur natif, `relative:true`) ; texte via pont Bionic
  (`type_text`).

## Chorégraphie et captures

1. `b14-10-clic-sessions.png` — clic rail Sessions (30,262) : panneau Sessions ouvert.
2. `b14-11-roster.png` — clic « ＋ Nouvelle conversation » (888,154) : roster deux cartes
   (Sonde y≈236, Winston y≈280, x≈640).
3. `b14-01-brouillon-a.png` — clic Sonde (640,236) puis saisie de « brouillon A ne se perd jamais »
   au composeur : panneau A ouvert, brouillon en place.
4. `b14-02-echanges-b.png` — clic rail (30,262 ; le « clic hors panneau » documenté referme la
   couche chat de A, l'état survit) → « ＋ » (888,154) → clic Winston (640,280) : la fenêtre B
   s'ouvre au premier plan — en-tête Winston, composeur vide. A fermée : son brouillon sauvé en RAM.
5. `b14-03-brouillon-a-retour.png` — rail (30,262) → « ＋ » (888,154) → clic Sonde (640,236) :
   A revient avec le composeur prérempli « brouillon A ne se perd jamais » (restauration consommée).

## Notes et écarts

- Un clic backdrop erroné (150,450) en cours de séquence a refermé la couche chat de B (l'état
   survit, aucun impact contrat) ; la séquence réussie « retour à A » a été rejouée depuis le
   dashboard.
- Les captures `b14-00…b14-08` proviennent du run v1 ABANDONNÉ (vieux binaire) — elles ne valent
   pas preuve v2.
- Tests : `cargo test -p bmad-ui` = 305 passed / 0 failed sur l'arbre final (patch de revue inclus) ;
  `cargo build` 0 warning.
- Revue : quick par session Bionic indépendante `c8db0cfa/a363674f` ; triage dans le plan
  (Review Triage Log).
