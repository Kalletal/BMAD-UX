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
refined: false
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
| — | Aucun (pas d'OKR en source) | — | Exit P2 ci-contre (partial : plomberie + nav) | idem | idem | Démo build réel + revue visuelle AGENTS.md | à détailler au raffinage |

## Invariants

- **INV-2 — Jamais de faux vert :** un dot « en cours » exige une preuve ; sinon « —/offline » — le dot Sessions reste « — » jusqu'au moteur P3, la fraîcheur horodatée fait foi.
- **INV-3 — Le filesystem est la base :** les snapshots vN sont recomputés depuis le disque à chaque event, jamais recopiés dans un store interne.

## Done when

- [ ] Une édition sur disque déclenche notify + debounce 300 ms et un recompute complet : le snapshot vN suivant remplace l'état affiché (idempotence — un event perdu se répare au prochain).
- [ ] Dégradation visible dans la barre de statut : erreur isolée ou watcher inactif → dot ambre + « Watcher inactif — données du {timestamp} ».
- [ ] Rail 64 px fonctionnel : icônes dessinées par l'app, tooltips custom ~150 ms (jamais OS), pastille active sous l'icône courante, Réglages ancré en bas.
- [ ] Overlay intra-fenêtre + pile Esc opérationnels ; Ctrl+K et Ctrl+B câblés ; focus ring 2 px accent sur toute la navigation clavier.
- [ ] Revue visuelle selon la règle du repo (`AGENTS.md`, 2026-12-17) : build lancé, captures `list_windows`/`screenshot` avant/après consignées dans le plan — jamais omise en silence.

## Boundaries

- Non-goal : contenu des vues elles-mêmes (panneaux = epic siblings ; catalogue P1 reste le cockpit permanent jusqu'à la table ronde P6 — Decision initiative 2026-12-17).
- Non-goal : palettes sur données réelles et dot Sessions vivant — P3/P4.

## References

- [parent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-native-views/initiative-native-views.md, section Description]
- [ux-system — _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md, sections Information Architecture + Comportements liés au rendu natif]
- [solution-design — _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md, section Intégration (flux lecture live)]

## Notes

- Assumption: debounce 300 ms repris tel quel du doc ; ajustable après mesures réelles si le recompute complet s'avère coûteux.