# Preuves visuelles E03-REQ-04..06 — rail d'activités, pile Esc, nav clavier (story S2)

Build réel `cargo run --manifest-path Cargo.toml` (workspace racine), fenêtre BMAStudio 1280×800,
captures via MCP computer-use-linux (`screenshot`, fenêtre croppée). Règle du dépôt AGENTS.md
(décision Gilles, 2026-12-17) — revue visuelle obligatoire pour les projets graphiques.

## Contrainte d'environnement déclarée explicitement (règle AGENTS.md)

Dans la session GNOME **Wayland** de cette machine, l'injection synthétique de pointeur/clavier
n'atteint pas les applications : `press_key` est refusé par le portal (`NotifyKeyboardKeysym …
AccessDenied: Invalid session`) et les clics MCP partent (`ok:true`) sans effet observable (captures
identiques bit à bit avant/après — vérifié sur la chip face-pop comme sur une icône rail) ;
ni `xdotool`, ni `ydotool`/`ydotoold`, ni `wtype` ne sont installés, et le chemin X11 n'existe pas
pour un client wayland. Les captures « survol ≥ 150 ms » au pointeur réel et les frappes clavier
réelles sont donc **impossible à produire dans cette session** — c'est dit ici, jamais omis en
silence (règle AGENTS.md).

Contournement honnête retenu pour la preuve des états : une timeline de démonstration TEMPORAIRE
(scaffolding `[DEMO-TEMP]`, variable `BMAD_UI_E03_DEMO` + fichier signal, **supprimée avant remise
à niveau du diff** — vérifié : plus aucune trace `DEMO`/`dbg` dans le code livré) déclenchant les
MÊMES méthodes de `rail::NavState` que le gestionnaire clavier appèle (`ouvrir_couche`,
`ouvrir_palette`, `pop_couche`, `avancer_focus`, `basculer_rail`). Le câblage touches→méthodes et la
sémantique sont couverts par les tests unitaires du module (12/12 verts). L'idiome tooltip au survol
réutilise tel quel le mécanisme P1 déjà prouvé (`TipState` + `draw_tooltip_custom`, délai 150 ms —
contrat vérifié en test) ; seule la pose « à droite de l'icône » est propre au rail.

## Protocole et captures

| Capture | État | Contrat couvert |
|---|---|---|
| `01-rail-nominal.png` | Build final (scaffolding retiré), état nominal | E03-REQ-04 : rail 64 px entre titlebar et barre de statut, icônes app-drawn famille comp P1, pastille active accent sous Table ronde, dot Sessions FAINT honnête (« — », sans glow ni compteur — INV-2), Réglages ancré en bas ; catalogue P1 intact à droite |
| `02-icone-skills-couche-placeholder.png` | Étape « clic icône Skills » (D2) | E03-REQ-05 + D2 : couche placeholder « Skills & Workflows — écran à venir… » AU-DESSUS du catalogue qui reste visible dessous ; la pastille active a suivi vers Skills |
| `03-pile-placeholder-plus-palette-focus-champ.png` | Étape « Ctrl+K » par-dessus le placeholder | E03-REQ-05 : DEUX couches empilées visibles (carte palette dessus, carte placeholder en cascade dessous) ; focus ring accent 2 px sur le champ de la palette (« la couche reçoit le focus à l'ouverture ») ; backdrop plein viewport `.ovl` mesuré : luminance du texte catalogue 233 → 111 (≈ voile .55, contractuel — catalogue intact dessous) |
| `04-esc1-seule-la-dessus-se-referme.png` | Étape « Esc ×1 » | E03-REQ-05 : la palette (dessus) s'est refermée SEULE ; le placeholder reste affiché ; octets de capture IDENTIQUES à `02` (md5 égal — corrélation forte : l'état retombé est exactement l'état « une couche ») |
| `05-esc2-catalogue-intact.png` | Étape « Esc ×2 » | E03-REQ-05 : pile vide, catalogue permanent NU et intact ; rail conservé avec sélection Skills (pastille suit la sélection, jamais la vue) |
| `06-focus-ring-rail-skills.png` | Étapes « Tab ×2 » | E03-REQ-06 : focus ring 2 px accent autour de l'élément-focus Rail(1) (icône Skills) — le cycle clavier place le ring sans souris |
| `07-ctrlb-rail-replie.png` | Étape « Ctrl+B » | E03-REQ-06 / D1 : rail replié (« hidden-side », idiome comp validé gate P1), catalogue recentré pleine largeur ; un second Ctrl+B déplie (même chemin, bornes du tween testées unitairement) |

## Notes complémentaires

- Anti-doublon Ctrl+K : une palette déjà au sommet n'est pas empilée deux fois (test
  `ouvrir_palette_anti_doublon_et_focus`) ; la pile de capture B = placeholder + palette, conforme à la matrice.
- Réglages et Table ronde : clic/Enter ne font que suivre la sélection (matrice gelée
  ICONE_RAIL_OUVRE_PLACEHOLDER « hors Table ronde, hors Réglages ») — captures non requises, couverts
  par le test `icone_rail_selection_et_placeholder_selon_matrice`.
- Logs : `logs-build-final.txt` = fin du log de la course finale propre (watcher v1 bootstrap nominal) ;
  `logs-watch-demo.txt` = rafales watcher pendant les courses de démo (plomberie S1 vivante, inchangée).
- Les captures 01 et 02 proviennent de builds légèrement antérieurs au retrait du scaffolding mais à
  comportement rendu identique (sans la variable d'environnement, le scaffolding reste inerte et le rendu nominal strictement inchangé) ;
  `01-rail-nominal.png` est capturé SUR le build final livré.