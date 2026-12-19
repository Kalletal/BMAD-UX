---
tracker_id: ""
type: epic
title: "Le cockpit respire et se pilote au clavier"
parent: initiative-native-views
covers: ["INIT-02"]
okrs: []
invariants: ["INV-2", "INV-3"]
sources:
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-native-views/initiative-native-views.md
  - _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md   # P2 (rail, statut, nav clavier), flux lecture live + idempotence vN, table des crates bmad-watch/bmad-ui
  - _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md                              # rails/icônes/status bar contractuels — gagne en conflit surface
companions: []
after: []
status: done
refined: true
risk: medium   # plomberie éprouvée (snapshots vN idempotents) ; le risque visuel est déjà gated par les idiomes P1
---

# Le cockpit respire et se pilote au clavier (P2 tête)

## Description

La plomberie invisible du P2 : `bmad-watch` (notify + debounce 300 ms + recompute complet en snapshots vN versionnés livrés par channel interne, jamais de diffs), la barre de statut basse 26 px (dot watcher + fraîcheur à gauche ; chips `Ctrl K · Ctrl B · Esc` toujours visibles à droite), le rail d'activités 64 px (icônes dessinées par l'app + tooltips custom ~150 ms, pastille active accent sous l'icône, dot Sessions honnêtement « — » tant que le moteur n'existe pas, Réglages ancré en bas), la primitive overlay intra-fenêtre avec pile Esc et le focus ring complet. Les deux epics siblings consomment tout ça ; Ctrl+K/Ctrl+B sont câblés ici pour la navigation — la palette deviendra « opérationnelle sur skills/agents réels » en P4 (exit du doc, pas contradiction).

## Outcome

Gilles édite un fichier au disque et voit le cockpit répondre dans sa barre de statut — fraîcheur ou dégradation ambre — puis pilote toute l'app au clavier sans jamais toucher une souris.

## OKRs

Pas d'OKR en source ; critère P2 du doc : « dégradation watcher visible dans la barre de statut ; navigation clavier complète (Ctrl+K, Ctrl+B, Esc, focus ring) ».

| ID | Measure | Baseline | Passable | Good | Excellent | How Measured | Owning Stories |
| --- | --- | --- | --- | --- | --- | --- | --- |
| — | Aucun (pas d'OKR en source) | — | Exit P2 ci-contre (partial : plomberie + nav) | idem | idem | Démo build réel + revue visuelle AGENTS.md | S1 barre de statut vivante, S2 pilotage clavier complet |

## Invariants

- **INV-2 — Jamais de faux vert :** un dot « en cours » exige une preuve ; sinon « —/offline » — le dot Sessions reste « — » jusqu'au moteur P3, la fraîcheur horodatée fait foi.
- **INV-3 — Le filesystem est la base :** les snapshots vN sont recomputés depuis le disque à chaque event, jamais recopiés dans un store interne.

## Requirements

- **E03-REQ-01 — Recompute disque versionné :** WHEN un fichier surveillé change sur le disque, THEN `bmad-watch` (notify + debounce 300 ms) recompte l'état complet en snapshot vN livré par channel interne — jamais de diffs, lecture directe du disque (INV-3).
- **E03-REQ-02 — Remplacement idempotent :** WHEN le snapshot vN suivant arrive, THEN il remplace l'état affiché ; IF un event est perdu ou la surveillance interrompue, THEN le recompute complet suivant répare l'affichage sur la vérité disque courante.
- **E03-REQ-03 — Fraîcheur et dégradation visibles :** WHEN des données sont affichées, THEN la barre de statut 26 px porte leur horodatage ; IF une erreur isolée survient ou le watcher est inactif, THEN dot ambre + « Watcher inactif — données du {timestamp} » (INV-2).
- **E03-REQ-04 — Rail d'activités 64 px :** WHEN le rail s'affiche, THEN icônes dessinées par l'app avec tooltips custom ~150 ms (jamais OS), pastille active accent sous l'icône courante, dot Sessions honnêtement « — » tant que le moteur n'existe pas (INV-2), Réglages ancré en bas.
- **E03-REQ-05 — Primitive overlay + pile Esc :** WHEN une couche est ouverte, THEN elle se dessine au-dessus du cockpit permanent sans jamais remplacer la vue sous-jacente ; WHEN Esc est pressé, THEN la couche du dessus de la pile se referme.
- **E03-REQ-06 — Navigation clavier complète :** WHEN Ctrl+K ou Ctrl+B sont câblés et que la navigation clavier s'effectue, THEN le focus ring 2 px accent suit toute la navigation au clavier (Ctrl+K/Ctrl+B câblés ici pour la nav ; palette sur données réelles = P4, pas contradiction).

## Done when

- [x] Une édition sur disque déclenche notify + debounce 300 ms et un recompute complet : le snapshot vN suivant remplace l'état affiché (idempotence — un event perdu se répare au prochain). Passé : commits 7b065bb + b3c2c8a, chaos test dédié, evidence-e03-req01-watch-vivant et evidence-e03-req02-reparation-evenements-perdus.
- [x] Dégradation visible dans la barre de statut : erreur isolée ou watcher inactif → dot ambre + « Watcher inactif — données du {timestamp} ». Passé : commit ce7a855, evidence-e03-req03-barre-statut-fraicheur.
- [x] Rail 64 px fonctionnel : icônes dessinées par l'app, tooltips custom ~150 ms (jamais OS), pastille active sous l'icône courante, Réglages ancré en bas. Passé : commit 3a47f9c, evidence-e03-req04-rail-nav-clavier.
- [x] Overlay intra-fenêtre + pile Esc opérationnels ; Ctrl+K et Ctrl+B câblés ; focus ring 2 px accent sur toute la navigation clavier. Passé : commit 3a47f9c, re-prouvé EN DIRECT aux commits c334202 + 32d95ce (portal/compositeur), evidence-e03-req05-recheck.
- [x] Revue visuelle selon la règle du repo (`AGENTS.md`, 2026-12-17) : build lancé, captures `list_windows`/`screenshot` avant/après consignées dans le plan — jamais omise en silence. Passé : passe visuelle consignée aux plans des deux stories avec leurs dossiers evidence datés.

## Boundaries

- Non-goal : contenu des vues elles-mêmes (panneaux = epic siblings ; catalogue P1 reste le cockpit permanent jusqu'à la table ronde P6 — Decision initiative 2026-12-17).
- Non-goal : palettes sur données réelles et dot Sessions vivant — P3/P4.

## References

- [parent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-native-views/initiative-native-views.md, section Description]
- [ux-system — _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md, sections Information Architecture + Comportements liés au rendu natif]
- [solution-design — _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md, section Intégration (flux lecture live)]

## Notes

- Assumption: debounce 300 ms repris tel quel du doc ; ajustable après mesures réelles si le recompute complet s'avère coûteux.
- Decision: 2026-12-19 — raffinage sans prd-epic : périmètre, règles métier et surfaces réglés par le solution design v2.0.0 (validé Gilles) et les contrats EXPERIENCE.md v2 natifs cités en sources ; aucune question produit ouverte n'a bloqué. IDs E03-REQ-* mintés ici — préfixes E01/E02 pris par l'initiative P1, ordre de build du tickets.toml respecté.
- Decision: 2026-12-19 — offres non sollicitées Sally (ux-epic) / Winston (arch-epic) passées : contrat UX v2 figé et décisions d'idiomes validées au gate P1 closent les surfaces ; le « thème light conservé ou abandonné » reste l'open question non bloquante de l'initiative, à trancher avant les vues.
- Decision: 2026-12-19 — découpe en 2 stories validée Gilles : S1 plomberie watch → barre de statut vivante (EARS-01..03), S2 rail + overlay/pile Esc + nav clavier (EARS-04..06) ; même lane main.rs donc ordonnées. Toutes les stories détaillées dès l'inception par défaut demandé Gilles.
- Clôture vérifiée par Sofia le 2026-12-20 contre les preuves d'implémentation, confirmation utilisateur (« Review ok », Gilles) : E03-REQ-01..06 livrés (commits 7b065bb → 3a47f9c + re-prouves directes c334202/32d95ce), stories S1/S2 done, revues quick closes sans finding ouvert (S1 : 1 low patché ; S2 : 1 high patché puis re-prouvé en direct) ; INV-2/INV-3 tenues par construction (snapshots recomputés, jamais de store). Conséquence : les epics panneaux-vues et réglages-inference sont débloqués — E04 ∥ E05 parallélisables dès maintenant. Rétro de l'epic non lancée ; proposition bmad-retrospective toujours valable si Gilles le demande.