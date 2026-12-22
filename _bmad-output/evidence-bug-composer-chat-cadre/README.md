# Preuve — bug composer chat qui déborde de son cadre

Capture fournie par Gilles le 2026-12-22 (session Bionic BMAD-UX), signalant le défaut
constaté dans le composer du chat (E06-REQ-01, contrat « Composer multi-ligne »).

- `01-composer-deborde-signale-gilles.png` — texte long non interrompu (« aaaa… ») qui
  s'enveloppe sur 3 lignes : la bordure accent (pill) n'encadre que la ligne 1 ; les lignes
  2–3 se peignent sous le cadre, en collision avec le hint « Échap referme · clic hors panneau ».

## Captures « après » correctif (Amelia, bmad-build, 2026-12-22)

Build `target/debug/bmad-ui` compilé depuis le correctif (plan
`_bmad-output/backlog/bug-composer-chat-deborde-de-son-cadre-plan.md`). L'injection souris n'était
disponible ni via MCP (`click` en erreur serveur « Invalid URL », `drag` expédié mais non livré à
la fenêtre) ni via la session (`/dev/uinput` refusé, ydotool/xdotool/wtype absents) ; les états du
composer ont été amorcés au boot par un harnais temporaire contrôlé par l'environnement
`BMA_PROBE_COMPOSER` (même chemin de rendu `peindre_chat`, aucune commande moteur, aucun ledger ;
harnais retiré avant commit) — le clavier, lui, était bien livré (palette Ctrl+K vérifiée).

- `00-test-clavier-palette.png` — preuve que l'entrée clavier atteint la fenêtre (palette de
  commandes ouverte via Ctrl+K) ; artefact du diagnostic d'entrée, pas du composer.
- `02-apres-boot-cockpit.png` — cockpit au boot du build corrigé (référence de contexte).
- `04-apres-wrap-2-3-lignes.png` — bloc long SANS saut de ligne enveloppé sur 2 lignes : le cadre
  englobe les deux lignes, radius `rounded.md`, bouton « Envoyer » bas-droite, hint dégagé
  (BUG-01/04).
- `05-apres-plafond-six-lignes.png` — texte au-delà du plafond : cadre plafonné à six lignes,
  contenu clipé dans le cadre (plus aucune collision avec le hint), scrollbar overlay interne
  (idiome scrollbars, estompée au repos) (BUG-02/04).
- `06-apres-maj-entree.png` — trois sauts de ligne explicites (Maj+Entrée) : croissance ligne à
  ligne conservée comme livré en E06 S1 (BUG-05).

Limites consignées (règle AGENTS.md) : la visibilité de la DERNIÈRE ligne au-delà du plafond est
tenue par le `scroll_to_rect` du TextEdit egui sur saisie focusée (frappe/collage) — non
démontrée en capture ici faute d'injection souris dans la session ; le reste (cadre, radius,
plafond, clip, hint dégagé) est prouvé par les captures ci-dessus et par les tests headless.