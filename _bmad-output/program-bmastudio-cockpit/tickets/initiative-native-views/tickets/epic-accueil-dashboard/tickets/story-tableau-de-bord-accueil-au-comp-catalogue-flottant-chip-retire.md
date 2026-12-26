---
id: 1
type: story
title: "Le dashboard d'accueil reprend la main au comp ; catalogue en panneau flottant ; chip de démo retiré"
parent: epic-accueil-dashboard
covers: [E14-REQ-01, E14-REQ-02, E14-REQ-03]
invariants: [INV-2, INV-3]
context: [_bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md, _bmad-output/prototypes/bmad-studio-native/mockups/dashboard-native.html, _bmad-output/prototypes/bmad-studio/DESIGN.md]
after: []
refined: true
hitl: false
risk: medium
---

# Le dashboard d'accueil reprend la main au comp ; catalogue en panneau flottant ; chip de démo retiré

## Description

La plainte de Gilles (2026-12-27) : l'accueil n'est pas le dashboard. La vue de base du cockpit
devient le dashboard du comp `dash.png` — salutation, compteurs vivants, recherche, ribbon de
phases, hero prochaine action, carte sprint, table ronde à dots vivants, dock épics — peint sur
données réelles (snapshots vN des tickets.toml du repo, roster du disque, sessions vivantes du
moteur). Le catalogue skills réel quitte la vue de base pour un panneau flottant ouvert depuis le
rail (contrat EXPERIENCE.md « les vues de liste ouvrent un panneau flottant au-dessus du cockpit »),
et le chip « Déclencher le face-pop » — trigger de démo orphelin — est retiré avec son overlay.

## Requirements

- **E14-REQ-01 — Dashboard au comp sur données réelles :** WHEN l'app ouvre le projet, THEN la vue
  de base peint le dashboard du comp (salutation selon l'heure ; compteurs « N agents en cours ·
  Sprint X à Y % » recomptés ; ribbon des 6 phases avec phase active honnête ; hero « Prochaine
  action » = prochaine story ready du store avec Continuer / Copier la commande / Voir la story ;
  carte « Sprint courant » avec progression + stats + « Ouvrir le kanban » ; table ronde = ellipse
  centrale + cartes agents du roster avec dots vivants ; pill « Inviter un agent · N/12 » ; dock
  épics vertical) ; IF une donnée n'a pas de preuve, THEN elle affiche « — »/Dispo (INV-2, jamais
  de faux vert).
- **E14-REQ-02 — Recherche et actions se replient sur les surfaces existantes :** WHEN Gilles clique
  la barre de recherche, Ctrl+K ou une action du dashboard, THEN la palette Ctrl+K s'ouvre pour
  chercher skills/agents ; « Ouvrir le kanban » ouvre la couche Sprint ; « Inviter un agent » ouvre
  le sélecteur Sessions ; « Voir la story » ouvre l'aperçu de la story ; « Continuer » ouvre la
  couche Sprint sur l'épic de la story ; « Copier la commande » copie au presse-papier la commande
  de reprise de la story.
- **E14-REQ-03 — Catalogue conservé en panneau flottant + chip retiré :** WHEN le rail « Skills &
  Workflows » est cliqué, THEN le catalogue réel (scan `.agents/skills/`, erreur typée E02-REQ-05)
  s'ouvre en panneau flottant au-dessus du dashboard ; WHEN aucune fenêtre de démo n'est ouverte,
  THEN aucun chip « Déclencher le face-pop » ni overlay de démo n'est peint (le face-pop redevient
  l'idiome d'ouverture des fenêtres réelles — story S2).

## Invariants & Boundaries

- INV-2 : dots « En cours » de la table ronde = sessions vivantes (preuve moteur) ; sinon « Dispo ».
- INV-3 : ribbon/hero/sprint/dock = recompte direct des tickets.toml via les snapshots vN ; jamais
  de store dérivé ni de compteur en dur.
- Le dashboard ne remplace AUCUNE surface : palette, couches Sprint/Sessions/aperçu restent les
  surfaces d'action ; le panneau projet bloquant du premier lancement garde la main avant tout.

## Acceptance

- Build réel `cargo run` : accueil = dashboard au comp (compare `captures/dash.png`), captures
  avant/après consignées `_bmad-output/` (AGENTS.md) ; revue visuelle functionnelle (clics :
  recherche→palette, Ouvrir le kanban→Sprint, inviter→sélecteur, rail Skills→catalogue flottant).
- `cargo test --workspace` vert, 0 warning.

## References

- [ux-system — _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md, IA + comportements]
- [comp — _bmad-output/prototypes/bmad-studio-native/mockups/dashboard-native.html, captures/dash.png]
- [tokens — _bmad-output/prototypes/bmad-studio/DESIGN.md]
