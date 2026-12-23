---
id: 2
type: story
title: "Réglages : paramètres de compactage persistés et état compacté affiché honnêtement"
parent: epic-compactage-contexte
covers: [E11-REQ-04, E11-REQ-05]
invariants: [INV-1, INV-2]
context: [bmad-ui/src/reglages.rs, bmad-ui/src/chat.rs, bmad-ui/src/main.rs]
after: [1, epic-surfaces-p4]
refined: false
hitl: false
risk: low
---

# Réglages : paramètres de compactage persistés et état compacté affiché honnêtement

## Description

Les knobs du contrat de compactage (seuil, méthode, automatisme — selon ce que le contrat Winston
retient) deviennent réglables dans la fenêtre Réglages : persistés en config app (idiome existant,
comme `budget_calibre`), lus par le moteur à chaque assemblage, jamais de champ texte libre. Côté
affichage, l'état compacté dit la vérité : greffe sur la barre/caption de budget d'E10 selon
l'addendum Sally V10, et une note nommée quand un tour a reçu un historique résumé — jamais un faux
« contexte complet » (INV-2). Lane `bmad-ui` ; démarre après `epic-surfaces-p4` (collision sur
reglages.rs/chat.rs avec la barre de budget) et après S1 (les événements typés à afficher).

## Requirements

- **E11-REQ-04 — Paramètres réglables :** la fenêtre Réglages shall exposer les knobs du contrat
  (seuil, méthode, automatisme selon ce que le contrat retient) — persistés en config app, lus par
  le moteur à chaque assemblage ; jamais de champ texte libre (idiome Réglages).
- **E11-REQ-05 — Affichage honnête de l'état compacté :** la barre/caption de budget (E10) et la
  surface de session shall montrer l'état compacté selon le contrat V10 — un tour compacté reste
  lisible (note/état nommé), jamais un faux « contexte complet ».

## Invariants & Boundaries

- Binding invariants : `INV-1` — réglater ne déclenche aucun appel ; `INV-2` — jamais de faux état
  (l'affichage compacté repose sur l'événement typé du moteur, jamais sur une déviation).
- Must not change : wordings figés V9/V8 et idiomes Réglages existants (onglet Serveur d'inférence) ;
  la barre de budget d'E10 garde son contrat — V10 greffe dessus, ne le réécrit pas.
- Non-goal : nouveaux onglets/vues — greffe sur les surfaces existantes (contrat V10).

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| [E11-REQ-04] | Réglage d'un knob dans Réglages, redémarrage/app | Valeur persistée en config app, effective à l'assemblage suivant | Tests glue purs + config re-read |
| [E11-REQ-04] | Config absente / knob invalide | Défauts du contrat appliqués, aucun crash | Tests + dégradation honnête |
| [E11-REQ-05] | Tour compacté (événement typé reçu) | État/note compacté nommé selon V10 sur barre/caption/surface | Tests glue + revue visuelle AGENTS.md captures |
| [INV-2] | Aucun événement de compactage | Aucun état compacté affiché — pas de faux vert ni de note résiduelle | Tests + relecture visuelle |

Verify : `cargo test -p bmad-ui` vert ; `cargo build --workspace` propre zéro warning ; revue visuelle
AGENTS.md obligatoire (réglages + barre/caption + note) avec captures datées au plan.

## References

- parent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-compactage-contexte/epic-compactage-contexte.md, Requirements E11-REQ-04..05 + Done when
- design — addendum Sally V10 au run ux-epic-surfaces-p4 (wordings figés, états honnêtes, greffe barre de budget) — prerequisite [ADOPTED] avant raffinage
- precedent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/epic-surfaces-p4.md (barre/caption de budget, E10)

## Notes

- Assumption : le jeu de knobs affiché est provisoire (seuil/méthode/automatisme tels que déclarés au
  brief Sally) — réajusté avant raffinage si le contrat Winston en change ; le raffinage n'arrive
  qu'après les deux contrats.
- `after` nomme `epic-surfaces-p4` : la surface de cette story vit sur les fichiers que E10 stabilise
  (reglages.rs/chat.rs) et réutilise sa barre de budget — pas de parallèle possible sur ce lane.