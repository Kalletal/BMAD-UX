# Preuves E14 S2 — signature face-pop à l'ouverture de toutes les fenêtres

Revue visuelle AGENTS.md du 2026-12-27 (app `target/debug/bmad-ui`, fenêtre 1280×800,
`XDG_CONFIG_HOME=/tmp/bmad-e14s2-config` dédié ; captures png via le pont Bionic
`screenshot_file_path`, gestes souris/clavier via `/tmp/cu.sh` — recette E12 S3).

## Limitation de méthode tracée (latence du portal)

La capture d'écran passe par xdg-desktop-portal avec un plancher de latence ≈ 450–500 ms
mesuré (race click→capture : clic dispatché, capture prise ~0,5 s plus tard). La fenêtre
d'overshoot stricte (scale > 1,05) dure ~100 ms (u ≈ 0,4–0,7 de .58 s) : **physiquement
non capturable** par ce chemin. Les captures « mi-ouverture » saisissent donc la phase
tardive du tween (settle 1.005–1.012 @88 %) — géométrie mesurablement DIFFÉRENTE du repos :

| Capture | Largeur mesurée du panneau | Repos contractuel |
|---|---|---|
| 01/03 Réglages repos | 1255 px | 1254.4 px (min(1560,98vw)) ✓ |
| 02/04 Réglages mi-ouverture | 1258–1262 px, bord gauche 7–10 vs 12 | tween visible ✓ |
| 06 Sprint repos | 680 px (300→980) | PANNEAU_W 680 ✓ |
| 05 Sprint mi-ouverture | 682 px, bord 298 | tween visible ✓ |
| 10 palette repos seule | 560 px (360→920), cascade d=0 | PALETTE_W 560 ✓ |
| 13/14 chat repos (cascade d=1) | 310→1030, haut 126 | 720×600 + cascade (30,26) ✓ |

Le pic d'overshoot 1.075 et la machine reverse 200 ms sont pinnés par les tests purs
(`tests_facepop_purs` : `ouverture_overshoot_puis_repos_exact`,
`fermeture_reverse_sans_elasticite`, `rect_transforme_repos_et_mi_ouverture` ;
`rail::tests_couches` : `pile_deux_horodatages_fermeture_isolement`,
`pop_en_pleine_ouverture_snapshot_pose_courante`, `pop_sans_signature_ne_cree_pas_de_fermeture`,
`remonter_repush_au_dessus_avec_horodatage_neuf`).

## Inventaire

- 00-dashboard-repos — accueil au comp, aucune couche (baseline).
- 01-reglages-t1 / 03-reglages-mi-ouverture-b — Réglages AU REPOS (géométrie OQ1 exacte).
- 02-reglages-mi-ouverture-a / 04-reglages-course-{00,005,02} — Réglages EN COURS de pose
  (largeur 1258–1262 ≠ 1255 : le tween tourne sur la fenêtre réelle).
- 05-sprint-mi-ouverture / 06-sprint-repos — Sprint : mi-pose puis repos 680 px.
- 07-palette-mi-ouverture / 08-palette-repos — palette Ctrl+K EMPILÉE au-dessus de Sprint
  (premier essai : la pile-clé reste lisible ; les deux couches peintes en cascade).
- 09-etat-live — état live intermédiaire (palette seule, vérification de focus).
- 10-palette-seule-repos — palette seule au repos (560×480, liste réelle « 34 skills réels »).
- 11-sessions-repos — panneau Sessions (lignes réelles du ledger, dots INV-2).
- 12-selecteur-agents — « ＋ Nouvelle conversation » → sélecteur inline (roster live).
- 13-chat-ouverture-t1 / 14-chat-ouverture-t2 — panneau chat ouvert au-dessus de Sessions
  (géométrie dédiée 720×600 + cascade d=1 exacte ; état vide honnête « Ouvrir les Réglages »).
- 15-chat-ferme-sessions-intactes — après Échap : chat retiré (reverse 200 ms jouée hors
  champ de capture — latence portal), Sessions INTACTE dessous (ligne 1 en survol pointeur).

## Gestes prouvés

rail Skills→catalogue (S1), rail Sessions→panneau, « ＋ Nouvelle conversation »→sélecteur,
agent→chat, Ctrl+K→palette (seule et empilée), Échap→fermeture reverse avec restitution
exacte de la couche dessous, rail Réglages/Sprint→couches. Mouvements hors signature non
touchés (rail D1 .3 s, tooltips 150 ms, fermeture palette après copie 150 ms propre).