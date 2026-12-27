---
tracker_id: ""
id: 16
type: story
title: "Ouvrir / créer / clôturer un projet — panneau au démarrage, root mémorisé hors repo"
parent: ""
covers: []
okrs: []
invariants: ["INV-2", "INV-3"]
context:
  - _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md
  - _bmad-output/prototypes/bmad-studio-native/mockups/modal-ouverture-projet.html
  - _bmad-output/prototypes/bmad-studio-native/handoff-sally-projet-ouvert.md
  - _bmad-output/prototypes/bmad-studio/DESIGN.md
after: []
refined: true
hitl: false
risk: medium
---

# Ouvrir / créer / clôturer un projet — panneau au démarrage, root mémorisé hors repo

## Description

Aujourd'hui l'app démarre sur `argv[1]` sinon une racine vide silencieuse (backlog id 12) : aucune
façon de choisir ou mémoriser son projet dans l'interface, et Gilles ne veut jamais quitter l'app
pour paramétrer ses projets. Cette story pose le contrat validé (comp Gilles 2026-12-18, EXPERIENCE
« Panneau projet ») : mémoire du root persistée hors repo, panneau projet flottant — navigateur
egui maison, « ＋ Nouveau dossier », « Créer le projet ici » / « Ouvrir ce dossier » — strictement
bloquant au premier lancement, et bouton « Clôturer le projet » en session qui efface la mémoire.
Au démarrage, la mémoire gagne toujours : aucun argument de lancement côté produit (réponse Gilles
aux trois questions de Sofia, 2026-12-27). C'est la story que le handoff projet-ouvert attendait
(« story n°2 de epic-premier-skill-disque », épic closé depuis) ; elle reprend son contrat intact.

## Requirements

- **REQ-01 — Mémoire du root :** WHEN un projet est ouvert ou créé depuis le panneau, THEN l'app shall persister le root choisi dans `~/.config`, hors du repo du projet ouvert.
- **REQ-02 — Réouverture directe :** WHEN l'app démarre avec un root mémorisé, THEN elle shall ouvrir directement sur ce root, sans panneau projet.
- **REQ-03 — Premier lancement bloquant :** WHEN l'app démarre sans root mémorisé, THEN elle shall afficher le panneau projet strictement bloquant : ni ✕ ni Échap interne, seule sortie le bouton fenêtre.
- **REQ-04 — Panneau flottant sans titre :** WHEN le panneau s'ouvre, THEN il shall flotter ~640 px au-dessus du cockpit atténué, sans titre : le breadcrumb est la première ligne.
- **REQ-05 — Arborescence au comp :** WHEN le corps du panneau s'affiche, THEN il shall dessiner l'arborescence moderne au comp validé, dossiers seuls à l'écran.
- **REQ-06 — Rendu paresseux :** WHEN l'arborescence s'affiche, THEN le panneau shall ne rendre que les lignes visibles, jamais l'arbre entier.
- **REQ-07 — Sélection sans navigation :** WHEN un nom de dossier est cliqué, THEN l'arborescence shall le sélectionner comme root candidat sans naviguer.
- **REQ-08 — Breadcrumb vivant :** WHEN la sélection change, THEN le breadcrumb shall la refléter et permettre de sélectionner les ancêtres.
- **REQ-09 — Dossier vide honnête :** WHEN un dossier est vide, THEN l'arborescence shall le garder sélectionnable avec un tag discret « (vide) » (INV-2).
- **REQ-10 — Navigation clavier :** WHEN le focus est sur l'arborescence, THEN le panneau shall déplacer la sélection avec ↑↓ et descendre sur Entrée dans les sous-répertoires du dossier sélectionné.
- **REQ-11 — Pied suit la navigation :** WHEN aucun dossier n'est sélectionné, THEN le panneau shall faire porter ses actions sur le dossier courant de la navigation.
- **REQ-12 — Nouveau dossier en ligne :** WHEN « ＋ Nouveau dossier » est cliqué, THEN le panneau shall transformer la première position de la liste en champ nommé : Entrée crée, Échap annule.
- **REQ-13 — Création dans la sélection :** WHEN Entrée valide un nom de dossier, THEN l'app shall le créer dans le dossier sélectionné et le sélectionner pour les actions du pied.
- **REQ-14 — Erreur de création typée :** IF le nom est vide, en collision, ou refusé par les droits, THEN le panneau shall afficher une ligne d'erreur typée visible, panneau intact (INV-2).
- **REQ-15 — mkdir encadré :** WHEN un dossier est créé, THEN l'app shall limiter l'écriture à la création de répertoire, à la demande explicite de l'utilisateur — aucune autre écriture silencieuse.
- **REQ-16 — Créer le projet ici :** WHEN « Créer le projet ici » est cliqué, THEN l'app shall ouvrir le dossier sélectionné comme root d'un nouveau projet.
- **REQ-17 — Nouveau projet marqué :** WHEN un projet est créé depuis le panneau, THEN l'app shall enregistrer l'intention d'établir l'arborescence initiale du dossier pour les agents.
- **REQ-18 — Ouvrir ce dossier :** WHEN « Ouvrir ce dossier » est cliqué, THEN l'app shall charger le dossier sélectionné comme racine telle quelle — reprise d'un ancien projet.
- **REQ-19 — Root sans skills :** IF le root validé n'a pas de `.agents/skills/`, THEN l'app shall fermer le panneau et laisser la cockpit afficher l'erreur E02-REQ-05 — pas de double garde.
- **REQ-20 — Chrome titlebar en session :** WHEN une session projet est ouverte, THEN la titlebar shall afficher une chip-info muette portant le nom du projet courant.
- **REQ-21 — Bouton Clôturer au repos :** WHEN une session projet est ouverte, THEN la titlebar shall afficher le bouton « Clôturer le projet » au repos (comp validé), hover rouge-foncé destructif.
- **REQ-22 — Pas de chrome au premier lancement :** WHEN l'app démarre sans root mémorisé, THEN la titlebar shall n'afficher ni chip ni bouton — rien à clôturer.
- **REQ-23 — Clôturer efface la mémoire :** WHEN « Clôturer le projet » est cliqué, THEN l'app shall effacer immédiatement la mémoire du root et rouvrir le panneau projet.
- **REQ-24 — Annuler conserve la session :** WHEN le panneau « Clôturer » est annulé (✕/Échap), THEN l'app shall préserver le projet chargé et son contexte.
- **REQ-25 — Tab vers les boutons du pied :** WHEN le focus est sur « Ouvrir ce dossier » ou « Créer le projet ici », THEN l'app shall activer le bouton visé sur Entrée.

## Invariants & Boundaries

- Binding invariants: `INV-2` — jamais de faux vert (états vides et erreurs typés honnêtes, rien d'inventé) ; `INV-3` — le filesystem est la base (l'arborescence du navigateur est lue du disque, jamais recopiée dans un store interne).
- Must not change: le contrat E02-REQ-05 (catalogue écran + erreur « projet illisible ») ; la chrome titlebar existante (mark, boutons fenêtre, zone drag StartDrag) ; les panneaux flottants existants et la pile Esc E03 ; le non-goal programme « écriture hors racine projet » — seule exception encadrée : mkdir à demande explicite (REQ-15, décision Gilles 2026-12-19).
- Never: dialog fichier natif OS ou navigateur système — le navigateur est construit dans egui (« maison », décision 5 du coaching John 2026-12-17) ; aucune page ne remplace la vue du cockpit.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| [REQ-03, REQ-22] | Lancement sans root mémorisé (mémoire effacée) | Panneau strictement bloquant, ni ✕ ni Échap, titlebar sans chip ni bouton ; bouton fenêtre = seule sortie | Test de lancement + revue visuelle (captures AGENTS.md) |
| [REQ-01, REQ-02] | Ouvrir puis relancer avec root mémorisé | Root relu hors repo (repo ouvert intact) ; cockpit direct sur ce root, sans panneau | Test cycle disque (hash/mtime) + revue visuelle |
| [REQ-12, REQ-13, REQ-14] | « ＋ Nouveau dossier » : nom valide / collision / droits refusés | Champ en tête de liste ; dossier créé puis sélectionné ; sinon ligne d'erreur typée, panneau intact | Tests automatisés + revue visuelle |
| [REQ-05..REQ-11] | Arborescence sur un dossier réel profond ; navigation clavier | Arborescence moderne au comp, dossiers seuls, rendu paresseux ; ↑↓ déplace, Entrée descend, pied sur le dossier courant sans sélection | Revue visuelle (captures) + test |
| [REQ-25] | Tab jusqu'à « Ouvrir ce dossier » ou « Créer le projet ici », puis Entrée | Le bouton visé est activé | Test clavier + revue visuelle |
| [REQ-09] | Dossier vide parcouru | Sélectionnable sans détour, tag discret « (vide) » | Revue visuelle |
| [REQ-16, REQ-17, REQ-18] | Clic « Créer le projet ici » vs « Ouvrir ce dossier » | Racine chargée ; marque d'intention « nouveau projet » pour « Créer » seulement ; « Ouvrir » reprend l'ancien projet tel quel | Test + revue visuelle |
| [REQ-19] | Root validé sans `.agents/skills/` | Panneau refermé, cockpit affiche l'erreur E02-REQ-05, fenêtre intacte | Test fixtures + revue visuelle |
| [REQ-20..REQ-24] | Session ouverte → « Clôturer » → ✕/Échap | Chip + bouton au repos (hover destructif) ; mémoire effacée au clic ; session courante préservée à l'annulation | Test mémoire + revue visuelle |

Verify: effacer la mémoire, lancer l'app → panneau bloquant ; naviguer l'arborescence (↑↓,
Entrée descend, Tab vers un bouton du pied), créer « demo-projet », « Créer le projet ici » → la
cockpit s'ouvre sur ce root en nouveau projet marqué (erreur E02-REQ-05 si pas de skills) ;
relancer → réouverture directe ; « Clôturer le projet » → mémoire effacée + panneau rouvert ;
✕ → session continue sur le projet chargé. Captures avant/après consignées (règle AGENTS.md).

## References

- design — _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md, section « Panneau projet — ouvrir / clôturer » + ligne « Premier lancement » du tableau des comportements
- comp — _bmad-output/prototypes/bmad-studio-native/mockups/modal-ouverture-projet.html (validé Gilles 2026-12-18 — arborescence moderne, annotations de revue)
- source — _bmad-output/prototypes/bmad-studio-native/handoff-sally-projet-ouvert.md (décisions John 2026-12-17, résolutions Sally + arbitrages Gilles 2026-12-18, réponses archi Gilles 2026-12-19)
- source — réponses de Gilles aux trois questions de Sofia, 2026-12-27 (session Bionic BMAD-UX)
- design — _bmad-output/prototypes/bmad-studio/DESIGN.md, tokens (accent, panel-2, line, faint) et Shapes
- epic — _bmad-output/program-bmastudio-cockpit/tickets/initiative-first-live-skill/tickets/epic-premier-skill-disque/epic-premier-skill-disque.md, section Requirements (E02-REQ-05 : erreur root sans skills)
- bug — _bmad-output/backlog/bug-racine-vide-lancement-sans-argv.md (id 12 — trou actuel : racine vide au lancement sans argv, confinement moteur qui refuse les outils chemin)
- invariants — _bmad-output/program-bmastudio-cockpit/program-bmastudio-cockpit.md, section Invariants (INV-2, INV-3)

## Notes

- Decision: 2026-12-17 — cinq décisions verrouillées par Gilles (coaching John, handoff projet-ouvert) : projet unique à la fois ; tout dossier vaut root, y compris vide (zéro validation « install BMad obligatoire ») ; modal bloquant au démarrage si aucun root mémorisé, sinon réouverture directe ; bouton « Clôturer le projet » qui ré-ouvre le modal sans fermer l'app ; navigateur de dossiers construit dans egui, pas de dialog OS.
- Decision: 2026-12-18 — validations Gilles sur le comp (« C'est bon, je valide ») : premier lancement strictement bloquant (seule sortie = bouton fenêtre) ; « Clôturer » efface immédiatement la mémoire du root, l'annulation préserve la session courante ; zéro titre (breadcrumb première ligne) ; « ＋ Nouveau dossier » vrai bouton ; « Créer le projet ici » en accent bleu (geste principal), « Ouvrir ce dossier » secondaire fantôme ; variante arborescence moderne retenue, liste-monter-into retirée ; dossiers seuls à l'écran.
- Decision: 2026-12-19 — réponses archi portées par Gilles : conf du root dans `~/.config`, jamais dans le repo ouvert (cohérent avec le non-goal « écriture hors racine projet ») ; mkdir autorisé uniquement à la demande explicite, création de répertoire seulement.
- Decision: 2026-12-27 — démarrage, question argument CLI (Gilles) : l'argument en ligne de commande n'existait que pendant le dev ; le produit final est entièrement compilé et se lance par double-clic sur l'icône ou par terminal, « pas d'argument possible pour l'instant ». La mémoire gagne toujours : root mémorisé rouvert directement (REQ-02), sinon panneau bloquant (REQ-03).
- Decision: 2026-12-27 — sens des deux boutons (Gilles) : « Ouvrir ce dossier » reprend un ancien projet (éventuellement clôturé) et charge la racine telle quelle ; « Créer le projet ici » définit l'arborescence initiale d'un nouveau projet (le scaffolding reste le chantier séparé de la décision 2 du handoff). L'emplacement exact de la marque « nouveau projet » est laissé au plan du builder — le contrat produit fixe son existence (REQ-17), pas son support.
- Decision: 2026-12-27 — clavier, question Entrée (Gilles) : dans la partie navigation, Entrée descend dans les sous-répertoires du dossier sélectionné ; Tab jusqu'à « Ouvrir ce dossier » ou « Créer le projet ici » puis Entrée valide le bouton visé. Cela précise la ligne « Entrée valide » d'EXPERIENCE « Panneau projet » — harmonisation EXPERIENCE à faire par Sally lors d'une passe UX ultérieure.
- Decision: 2026-12-27 — placement confirmé par Gilles : story autonome du backlog (id 16), et non « story n°2 de epic-premier-skill-disque » — cet épic et son initiative ont été closés le 2026-12-19 (règle board : les fichiers done restent tels quels) ; le contrat du handoff est repris intact. Risque medium accepté par Gilles.
- Open question: 2026-12-27 (trou tracé par Sally, harmonisation EXPERIENCE) — ordre Tab entre les deux boutons du pied : la décision clavier de Gilles nomme « Ouvrir ce dossier » puis « Créer le projet ici » mais ne fixe pas l'ordre de focus ni le premier bouton reçu au Tab depuis l'arborescence. À confirmer par Gilles avant build ; non deviné en silence (règle mockups = source de vérité).
- Note: lié au backlog id 12 (racine vide au lancement sans argv) — une fois cette story livrée, le chemin produit vers une racine vide disparaît (lancement sans root mémorisé = panneau bloquant, sans argument). La clôture de id 12 reste une décision de board au moment de la livraison.