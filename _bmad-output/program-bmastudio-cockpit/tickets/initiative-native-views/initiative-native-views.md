---
tracker_id: ""
type: initiative
title: "Le cockpit se pilote entièrement, souris et clavier"
parent: program-bmastudio-cockpit
covers: ["INIT-02"]
okrs: []
sources:
  - _bmad-output/program-bmastudio-cockpit/program-bmastudio-cockpit.md
  - _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md   # P2, overlays intra-fenêtre, contrat connexion inférence figé
  - _bmad-output/solution-design-bmastudio-cockpit/sally-brief-connexion-inference.md     # contrat écran Serveur d'inférence — figé, inchangé en v2
  - _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md                              # rail 64 px, chrome app-drawn, gagne en conflit surface
companions: []
after: [initiative-first-live-skill]
status: done
risk: medium   # ~2 semaines de vues (chiffre acté) sur idiomes déjà validés par le gate P1
---

# Le cockpit se pilote entièrement, souris et clavier (P2)

## Description

Rail d'activités 64 px avec tooltips obligatoires ; Sprint/Kanban, ticket tree, Documents et Sessions en panneaux flottants au-dessus du cockpit permanent (overlays intra-fenêtre) ; Réglages en fenêtre flottante avec l'onglet « Serveur d'inférence » au contrat figé Sally (un seul bouton « Tester la connexion », trois états uniques sur les dots, modèle choisi uniquement dans la liste vérifiée) et le bandeau SearXNG posé ; `bmad-watch` : notify + debounce 300 ms + recompute complet en snapshots versionnés vN livrés par channel interne, dégradation visible dans la barre de statut (dot ambre + horodatage des données affichées, INV-2) — repris ici depuis l'initiative-first-live-skill (Decision: 2026-12-16) ; navigation clavier complète.

## Outcome

Gilles pilote tout le cockpit sans quitter la fenêtre ni le clavier : 5 vues live sur données réelles, chaque état honnête (Jamais de faux vert), Réglages d'inférence au contrat validé.

## References

- [contract — _bmad-output/solution-design-bmastudio-cockpit/sally-brief-connexion-inference.md]
- [ux-system — _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md, sections native behaviors / contrats v2 gelés]
- [solution-design — _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md, section Integration (flux connexion inférence) / P2]

## Notes

- Decision: 2026-12-17 — décompte « 5 vues live » validé par Gilles : catalogue Skills (P1), Sprint/Kanban+tree tickets, Documents, Sessions, Réglages ; la vue Agents est hors P2. Approuvé Gilles.
- Decision: 2026-12-17 — fond permanent des panneaux = le catalogue natif de P1 ; le background table ronde complet vient avec P6 (dashboard/table ronde absent des exits P2 du doc). Approuvé Gilles.
- Decision: 2026-12-17 — initiative découpée en 3 epics : cockpit-vivant-nav (plomberie watch/rail/nav + primitive overlay) → panneaux-vues ∥ réglages-inference ; chaque Done when inclut la revue visuelle du repo (`AGENTS.md`, 2026-12-17).
- Decision: 2026-12-20 — open question « thème light conservé ou abandonné en v2 natif ? » résolue par Gilles : **dark-only**, thème light abandonné (l'ASSUMPTION du doc validée). Pré-requis « confirmer le thème avant les vues » clos pour E04-S1 ; tokens existants de DESIGN.md transposés suffisent, aucune nouvelle palette à définir en P2.
- Decision: 2026-12-19 — recommandation acceptée par Gilles sur le thème : construction dark-first comme suppose le doc ; confirmation définitive à clore avant E04-S1 (premier epic consumer de vues). Les trois epics sont raffinés et leurs stories détaillées au complet (découpe approuvée Gilles, 2 stories par epic) ; E04 ∥ E05 parallélisables dès la fin d'E03.
- Decision: 2026-12-28 — réouverture ponctuelle pour `epic-accueil-dashboard` (épic 4) : plainte Gilles 2026-12-27 (« le tableau de bord n'est pas codé et il y a encore le bouton "déclencher le face-pop" en haut à droite ») surclasse la Decision 2026-12-17 (dashboard différé à P6) ; clarification 2026-12-28 : le face-pop ouvre TOUTES les fenêtres de l'app (pas un gadget). L'exécution parallèle N sessions (P6/INIT-06) reste différée — dashboard visuel ≠ table ronde parallèle. Détails au epic.
- Clôture confirmée par Gilles le 2026-12-22 (« oui ») contre les preuves d'implémentation — vérification Tree + Closure en session Bionic indépendante en lecture seule : INIT-02 intégralement couvert (E03 clos 2026-12-20, E04 clos 2026-12-21, E05 clos le même jour), traces clean sur les trois epics, 7/7 stories done ; Outcome atteint — Gilles pilote cinq vues live sur données réelles sans quitter la fenêtre ni le clavier, chaque état honnête (jamais de faux vert), Réglages au contrat figé Sally. L'open question « thème light » a été retirée des Notes : résolue par la Decision 2026-12-20 (dark-only). Findings différés E05 (F6, F-C) acceptés avec suivi à la note de clôture de l'épique. Rétrospectives d'epics non lancées — proposition bmad-retrospective valable si Gilles le demande.