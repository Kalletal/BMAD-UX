# Preuves — E07-REQ-04/06, carte gate capacité aux Réglages (story S2)

Démo build réel (`cargo run -p bmad-ui`, workspace racine), serveur Radiance/LM Studio réel
`http://100.122.213.77:1234/v1`, modèle `qwen4-35b-a3b`. Captures fenêtrées 1280×800,
ppp 1, prises via computer-use-linux (règle visuelle AGENTS.md, 2026-12-22).

## Déroulé et captures

1. `00-boot-cockpit.png` — boot, INV-1 : la portion MUETTE du log (`log-run-1-inv1-silencieux.txt`)
   ne porte que les lignes de watchers — **zéro POST, aucun fichier écrit** au boot ni à
   l'ouverture de l'onglet ; dossier `gate-capacite/` écarté provisoirement (fichier verdict de
   12:58 copié hors repo pendant la démo). Les lignes de progression du harnais plus loin dans le
   même fichier proviennent du geste explicite documenté à l'item 4 (pas d'automatisme).
2. `01-carte-jamais-teste-faint.png` — Réglages → « Serveur d'inférence », fichier verdict
   absent : carte FAINT « Jamais testé », bouton « Évaluer le modèle » actif (modèle résolu).
3. `02-carte-non-conforme-rouge.png` — fichier `non conforme` écrit À LA MAIN (input documenté
   de la matrice) pendant que la couche est ouverte : relecture directe sans geste → dot ROUGE
   « Non conforme » + subline « tests échoués : sondes outil » (test échoué cité en mots).
4. `03-test-en-cours-pulse.png` — clic sur « Évaluer le modèle » (geste réel) : bouton désactivé
   (accent éteint), dot accent pulsé, « Test en cours… » ; stderr de l'app trace la progression
   du harnais (`log-run-1` : « chemin évalué : natif », critères PASSÉ).
5. `04-carte-conforme-verte-apres-geste.png` — au terme : dot VERT « Conforme » + subline
   « évalué le 2026-12-22T14:27:46+01:00 · chemin natif » ; verdict ÉCRIT sur disque
   (`verdict-qwen4-35b-a3b.json`, écrasement propre du fichier precedent — INV-3).
6. `05-ping-non-regression-connecte.png` — non-régression ping : « Connecté — serveur joignable »
   + latence (29 ms) + tag « ✓ Vérifié par le ping » ; carte gate intacte au-dessus.
7. `06-redemarrage-relecture-directe.png` — redémarrage de l'app : carte verte relue DIRECTEMENT
   du fichier (même date 14:27:46), champ `modele` persisté ; log muet (`log-run-2-redemarrage.txt`).

## Garde double-clic et INV-1 (preuves structurelles, pas captures)

- Garde second clic EnCours : test headless `rail::tests_couches::clic_bouton_evaluer_remonte_le_geste`
  (cas 2 — clic EnCours ne remonte RIEN) + garde dispatch main.rs doublée.
- INV-1 zéro appel sans geste : `bmad-engine/tests/gate.rs::inv1_zero_appel_sans_geste`
  (compteur stub = 0) + logs de démo muets ci-dessus.
- Échec transport → fichier intact octet pour octet :
  `lancer_evaluation_echec_transport_fichier_precedent_intact` (matrice stub).

## Limitations consignées (honnêteté de la preuve)

- La route POINTEUR `click` du MCP computer-use-linux est cassée dans cette session
  (erreur « Invalid URL » systématique, `doctor` : input portal seul) — le clic a été exercé
  par un `drag` de 1 px sur le bouton (press+release, même effet pour egui). Le geste réel
  est donc prouvé, via une route d'entrée dégradée.
- Une ancienne instance de l'app (pid 43364, binaire pré-changeement, lanzée depuis le terminal
  de Gilles) tournait en parallèle pendant la démo ; les captures ciblent explicitement la
  fenêtre de l'instance de démo (pid 61445 puis 62344).
- Non rejoué en capture : « serveur éteint → ligne d'échec » dans l'app (couvert par la matrice
  stub engine + tests purs reglages) ; re-run écrasement dans l'app (couvert par
  `lancer_evaluation_re_run_ecrase_le_verdict`).
## Passe post-build — phrase d'explication (demande Gilles 2026-12-22)

8. `07-explication-carte-gate.png` — phrase d'explication ajoutée sous le micro-label
   « GATE CAPACITÉ DU MODÈLE » : « Vérifie que le modèle sélectionné tient un skill BMAD :
   trois sondes outil et un long contexte, jugés par critères déterministes. » (MUTED 10,5 px,
   une phrase, vocabulaire factuel des sublines). Rendu vérifié au build réel : texte sur une
   ligne, pas de glyphe tofu, rangée dot/label/subline et bouton intacts, panneau droit inchangé.
   La carte affiche le verdict frais de 14:43:14 (run de Gilles depuis son instance) — relecture
   directe visible sans geste. Geste : `drag` 1 px en coordonnées ÉCRAN (fenêtre en 403,266) —
   la route `click` du portal reste cassée (« Invalid URL »), comme consigné plus haut.
