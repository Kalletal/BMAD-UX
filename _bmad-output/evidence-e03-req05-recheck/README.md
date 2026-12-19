# Preuves E03-REQ-05 — re-vérification visuelle/fonctionnelle sur build réel (2026-12-20)

Demande de Gilles (« procède au E03-REQ-05 »). Objectif : prouver EN DIRECT la matrice gelée
E03-REQ-05 (pile Esc + couche au-dessus du catalogue intact) sur `./target/debug/bmad-ui`
(build workspace racine, règle AGENTS.md), via l'injection clavier du MCP computer-use-linux.

## Environnement — CE QUI A CHANGÉ DEPUIS LE 2026-12-19

La contrainte d'alors (« injection synthétique impossible ») est **partiellement levée** sur cette
machine, dans cette session :

- **Clavier portal : FONCTIONNE.** Chaque `press_key` du MCP signale « Action sent through the
  remote desktop portal. Target window … focused with exact window-focus verification ». Tab,
  Ctrl+K, Escape et Return atteignent l'app (focus ring observé en capture sur ce passage).
- **Pointeur portal : CASSÉ.** Tout `click` échoue avec une erreur interne MCP « Invalid URL »
  (toutes cibles/paramètres essayés) — les gestes clic de la matrice restent hors d'atteinte ici.

## Protocole et captures (fenêtre BMAStudio, pid variable par run)

| Fichier | Geste réel | Contrat couvert | Résultat observé |
|---|---|---|---|
| `00-catalogue-rail-baseline.png` | (état initial) — capture fenêtre 1280×800 | COUCHE_SUR_CATALOGUE (référence dessous) | Rail 64 px + pastille active, catalogue P1 intact |
| `01-couche-agents-via-enter.png` | Tab ×3 → focus ring sur l'icône Agents ; **Return** | ICONE_RAIL_OUVRE_PLACEHOLDER (clic clavier) + COUCHE_SUR_CATALOGUE | Carte « Agents — Écran à venir » au-dessus du catalogue intact, backdrop atténué, pied « Échap referme · clic hors panneau » ; la pastille suit la sélection, le cockpit dessous n'est jamais remplacé |
| `02-pile-deux-couches.png` | **Ctrl+K** (palette empilée au-dessus) | PILE_ESC_DEUX_COUCHES (état 2 couches) + empilement visible en cascade (CASCADE_X/Y) | Palette de commandes au sommet avec champ focus-ring accent ; bord en cascade de la carte Agents visible dessous — pile LISIBLE empilée |
| `03-esc1-seule-la-dessus-part.png` | **Escape ×1** | PILE_ESC_DEUX_COUCHES (étape 1 : le dessus seul) | Palette refermée, carte Agents SEULE subsistante au même emplacement ; catalogue intact dessous |
| `04-esc2-catalogue-nu-intact.png` | **Escape ×2** | PILE_ESC_DEUX_COUCHES (étape 2) + « pile vide = cockpit nu » | Catalogue nu, lignes et rail intacts ; aucun résidu de couche ni voile |
| (non fiché) vérif survie post-run | **Escape** sur pile déjà vide | NAV_100_CLAVIER — no-op silencieux Esc hors pile | Aucun effet observable, app vivante, catalogue inchangé |

Capture d'appoint hors séquence : run initial Tab ×2 → focus ring 2 px accent visible autour de
l'icône Skills (preuve E03-REQ-06 en direct, ceinture et bretelles pour la mécanique de pile).

## E03-REQ-06 (NAV_100_CLAVIER) — même séance, captures `r06-*`

Re-joué aux vraies frappes sur build réel (même instance relancée, pid 2008531) :

| Fichier | Geste réel | Contrat couvert | Résultat observé |
|---|---|---|---|
| `r06-01-ring-premier-stop.png` | **Tab** (depuis aucun focus interne) | Ring suit le premier stop — « Tab sans focus → premier stop » | Focus ring 2 px accent autour de Table ronde (icône 1) |
| `r06-02-shifttab-recule-vers-reglages.png` | **Shift+Tab** ×1 | Cycles en boucle dans les deux sens ; Réglages ancré en bas reste un stop | Ring recule et WRAP sur Réglages (gear, bas du rail) |
| `r06-03-ctrl-b-rail-replie-D1.png` | **Ctrl+B** (+ attente 0,6 s > tween .3 s) | D1 « hidden-side » : repli du rail, catalogue recentré | Colonne 64 px disparue, catalogue pleine largeur, statut barre intacte |
| `r06-04-ctrl-b-rail-deplie-restaure.png` | **Tab** sur rail replié (no-op attendu) puis **Ctrl+B** | Stops recalculés sur la cible quand le rail est replié ; re-dépli réutilise le même chemin ; aucun raccourci hors pile applicable ne casse rien (l'app survit, catalogue intact) | Rail restauré à l'identique, ring TOUJOURS sur Réglages — cycle repris sans état fantôme |

Complétés par la passe REQ-05 de la même journée : Ctrl+K ouvre la couche placeholder palette ;
le champ de la palette porte son propre focus ring accent quand le cycle l'y amène (captures 02 :
ring visible autour du champ dans la pile) ; anti-doublon Ctrl+K et empilement couverts par tests
(`ouvrir_palette_anti_doublon_et_focus`). Seule la validation « Tab×N jusqu'au wrap avant » n'a pas
de capture dédiée ici — couverte unitairement (`ordre_focus_et_cycles_complets`), le wrap arrière
étant prouvé en direct (r06-02).

## Finding daté — instabilité du chemin d'entrée portal/Wayland (non imputable au code livré)

Pendant cette séance, la séquence `Return` (inerte) → Tab → Tab → **Enter** sur le stop rail
a fermé l'app de façon propre **4 fois consécutives** (runs 1-5 et strace run7). Diagnostic :

- `EXIT_CODE=0`, zéro sortie stderr — ce n'est PAS un panic. Strace : `exit_group(0)` après
  démontage normal, précédé d'événements wayland reçus sur le socket.
- Source winit-0.30.13 (`event_loop/mod.rs` L441-449) : cette fermeture propre n'est émise que par
  `WindowEvent::CloseRequested` venant du **compositeur** (`compositor_update.close_window`) ;
  eframe 0.31 se termine alors par défaut. Aucun code de sortie dans `bmad-ui` (grep
  `close_window|process::exit|quit` : vide).
- Non déterministe côté geste : immédiatement après, la même mécanique a survécu et produit les
  captures ci-dessus — Enter inerte survivait, Ctrl+K + Return survivait, Tab ×4 survivait, puis
  Tab×3+Enter sur Agents a OUVERT la couche sans fermeture. Conclusion finding : race/glitch du
  chemin portal→compositeur (focus/raise par invocation MCP), pas une rupture du contrat livré ;
  à re-surveiller sur un poste où l'injection est fiable, jamais silencieusement omis.

## Reproduire

1. `cargo build --workspace` depuis la racine, puis `./target/debug/bmad-ui` (ou
   `cargo run --manifest-path Cargo.toml`).
2. Via computer-use-linux : cibler la fenêtre par pid (`list_windows`, titre « BMAStudio »).
3. Tab×3 → Return (couche Agents) ; Ctrl+K (palette empilée) ; Escape ×2 — capture à chaque étape.

Build vérifié : `cargo test -p bmad-ui --bin bmad-ui` 12/12 verts ; `cargo build --workspace`
sans warning nouveau (re-passés avant cette séance, même arbre — commit 3a47f9c).