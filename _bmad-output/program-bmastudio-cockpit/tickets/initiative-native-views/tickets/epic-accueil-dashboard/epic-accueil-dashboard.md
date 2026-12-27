---
tracker_id: ""
type: epic
title: "L'accueil redevient le dashboard au comp ; le face-pop ouvre chaque fenêtre"
parent: initiative-native-views
covers: ["INIT-02"]
okrs: []
invariants: ["INV-2", "INV-3"]
sources:
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-native-views/initiative-native-views.md
  - _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md                # IA : Dashboard = surface « App open » (ribbon phases, hero prochaine action, table ronde, dock épics) ; listes = panneaux flottants
  - _bmad-output/prototypes/bmad-studio-native/mockups/dashboard-native.html # comp interactif v2 du dashboard (+ captures/dash.png)
companions: []
after: []
status: done
refined: true
risk: medium   # surface large mais repliée sur des primitives éprouvées (couches, palette, sprint, sessions vivantes) — risque visuel couvert par la revue visuelle AGENTS.md
---

# L'accueil redevient le dashboard au comp ; le face-pop ouvre chaque fenêtre

## Description

Plainte de Gilles le 2026-12-27 : « Le tableau de bord n'est pas codé et il y a encore le bouton
"déclencher le face-pop" en haut à droite !!! le développement n'est pas terminé du tout !!! ».
L'accueil de l'app est aujourd'hui le catalogue skills hérité du P1 ; le comp gelé (`dash.png`,
EXPERIENCE.md « Dashboard — App open ») décrit un dashboard : salutation + compteurs vivants,
recherche (palette Ctrl+K), ribbon de phases, hero « Prochaine action », carte « Sprint courant »,
table ronde à dots vivants, dock épics. Clarification de Gilles le 2026-12-28 : le face-pop n'est
pas un gadget — **il ouvre toutes les fenêtres de l'application** (signature .58 s overshoot du
gate E01-REQ-06) ; le chip « Déclencher le face-pop » n'était qu'un trigger de démo et part avec.

Cet epic rattrape le différé P2 : S1 pose le dashboard au comp (catalogue skills conservé en
panneau flottant depuis le rail — contrat EXPERIENCE.md « les vues de liste ouvrent un panneau
flottant au-dessus du cockpit ») et retire le chip de démo ; S2 câble la signature face-pop à
l'ouverture de chaque fenêtre/panneau flottant (chat, Réglages, Documents, Sessions, Sprint,
palette, aperçu, panneau projet).

## Outcome

À l'ouverture, Gilles voit le dashboard au comp sur données réelles (compteurs vivants honnêtes,
INV-2), reprend sa prochaine action d'un clic, et chaque fenêtre qu'il ouvre s'ouvre avec la
signature face-pop validée au gate sensoriel.

## Done when

- [x] E14-REQ-01/02/03 (S1) : dashboard peint au comp sur données réelles ; catalogue en panneau
      flottant depuis le rail (scan réel + erreur typée conservées) ; chip de démo retiré ; build
      vert 0 warning ; revue visuelle AGENTS.md avec captures avant/après.
      Passé : commit 55d1a0b, plan S1 (Auto Run Result built), captures 00→08
      `_bmad-output/evidence-e14-s1-dashboard/`, revue thorough 35 findings triés (0 high).
- [x] E14-REQ-04 (S2) : signature face-pop (.58 s overshoot scale + settle + fade, fermeture
      reverse 200 ms) appliquée à l'ouverture de CHAQUE fenêtre/panneau flottant ; build vert
      0 warning ; revue visuelle AGENTS.md avec captures.
      Passé : commit 3ce3721 + patch pass thorough (G1–G6, BH1/E2), plan S2 (Auto Run Result
      built), captures 00→15 `_bmad-output/evidence-e14-s2-face-pop/` (README : limitation
      latence portal tracée, pic pinné par tests purs), 472 tests verts 0 warning.
- [x] Revues thorough (sessions Bionic indépendantes) sur S1 et S2, findings triés.
      Passé : S1 = 4 lentes Bionic, 35 findings (0 high/3 med/24 low/8 false), 16 patchées ;
      S2 = 4 lentes Bionic, 34 findings (1 high/0 med/15 low/18 false), 7 patchées — triages
      complets aux Review Triage Log des deux plans.

## Invariants

- **INV-2 — Jamais de faux vert** : dots « en cours » de la table ronde = sessions vivantes du
  moteur (preuve) ; sinon « Dispo / — ». Compteurs du dashboard = recomptés du disque/ledger.
- **INV-3 — Disque = base de données** : ribbon, hero, sprint, dock recompute des tickets.toml
  réels via les snapshots vN existants (jamais de store dérivé).

## Notes

- Decision: 2026-12-28 — plainte Gilles 2026-12-27 surclasse la Decision 2026-12-17
  (« le background table ronde complet vient avec P6 … Approuvé Gilles ») : le dashboard visuel
  est codé MAINTENANT sous initiative-native-views. L'exécution PARALLÈLE N sessions (INIT-06, P6)
  reste différée — un dashboard visuel n'est pas une table ronde parallèle.
- Decision: 2026-12-28 — clarification Gilles : « Le face-pop est à mettre en place à l'ouverture
  de toutes les fenêtres de l'application, c'est pour ça qu'on l'a mis en place, pas juste pour
  faire joli. » → S2 câble la signature sur toutes les ouvertures de fenêtres ; le chip de démo
  (E01-REQ-06/07) est retiré : son trigger n'a plus d'objet une fois le face-pop posé sur les
  fenêtres réelles. Les EARS E01-REQ-06/07 restent honorées par la signature elle-même (tokens
  DESIGN.md motion.face-pop-open ré-implémentés en tween natif).
- Decision: 2026-12-28 — numéro d'épic E14 pris ici (la P6 prendra E15+ au découpage ; la
  réservation « E14+ pour la P6 » du 2026-12-25 est renumérotée, tracée ici).
- Decision: 2026-12-28 — le catalogue skills quitte la vue de base (absent du comp) mais reste une
  surface réelle : panneau flottant ouvert depuis le rail « Skills & Workflows » (scan réel +
  erreur typée E02-REQ-05 conservés) ; recherche du dashboard = palette Ctrl+K existante.
- Clôture (mandat autonome Gilles, 2026-12-28) : Done-when ci-dessus coché contre les preuves
  d'implémentation — S1 commit 55d1a0b (revue thorough 35 findings, 16 patchées), S2 commit
  3ce3721 + patch pass thorough (revue thorough 34 findings dont 1 high, 7 patchées), stories
  S1/S2 plans `done`, revues visuelles AGENTS.md consignées (evidence-e14-s1-dashboard 00→08,
  evidence-e14-s2-face-pop 00→15), `cargo test --workspace` 472 verts 0 warning, build SUCCESS.
  Périmètre S2 tracé : les couches de la pile rail (app mono-fenêtre egui) ; le panneau projet
  bloquant n'existe pas encore dans l'app Rust — hors périmètre, à reprendre avec la vue projet.
  Différés tracés : roster >12 sièges (miroir compteurs/dots) et P6 (exécution parallèle N
  sessions) — backlog différé du programme inchangé. Rétro de l'epic non lancée ; proposition
  bmad-retrospective valable si Gilles le demande.
