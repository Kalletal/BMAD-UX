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

Les quatre knobs fermes du contrat V10 (AD-21 [ADOPTED], jeu validé Gilles 2026-12-23) deviennent
réglables dans la fenêtre Réglages — section « Compactage du contexte », onglet « Serveur
d'inférence », colonne gauche en bout après la carte gate capacité : **Budget de contexte** (boîte
numérique idiome Timeout 110 px, écrit `budget_calibre` — option A, une seule clé = une seule
source), **Seuil de compactage** (boîte numérique décimales virgule, 50–100), **Méthode** (sélecteur
idiome section Modèle : `Délestage seul`/`Hybride`, aucune saisie libre), **Automatisme**
(interrupteur 54×29 idiome SearXNG + wording d'état « Activé »/« Éteint ») ; micro-labels et intro
de section figés V10. Persistance config app lue par le moteur à CHAQUE assemblage — changer un knob
vaut pour l'assemblage suivant, pas de redémarrage ; jamais de champ texte libre : clamp silencieux
à la perte du focus (pas de boîte rouge), défauts du contrat (16 384 / 93,75 / Hybride / Activé)
quand config absente ou invalide, aucun crash. La colonne gauche devient zone de défilement vertical
(scrollbar overlay 8 px, bornage par frame — la norme en 90 vh, fenêtre gelée E05-REQ-08, padding
bas identique). Côté affichage : suffixe caption « · compacté » si et seulement si un événement
typé `compactage` existe pour le contexte affiché (source unique, INV-2 ; suffixe stable, pas un
compteur), barre inchangée de V5 (remplissage = le même nombre unique), et ligne FAINT au fil au mot
figé « Historique résumé pour tenir dans le budget — le modèle voit un résumé ; tout reste au
ledger. » quand la méthode du tour est `resume` — une note par tour (répétitions au ledger
seulement), ni bulle ni modal ni pulsation ; `delestage_seul` = suffixe sans ligne au fil. Lane
`bmad-ui` ; démarre après `epic-surfaces-p4` (collision reglages.rs/chat.rs) et après S1 (les
événements typés à afficher).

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
- Must not change : wordings figés V9/V8/V10 et idiomes Réglages existants ; géométrie de la fenêtre
  gelée E05-REQ-08 (V10 ne la redimensionne pas) ; la barre de budget d'E10 garde son contrat — V10
  greffe dessus (« · compacté »), ne le réécrit pas ; aucune géométrie/couleur/token neufs — le rouge
  reste destructif, le compactage est famille refus V8 : FAINT.
- Non-goal : nouveaux onglets/vues — greffe sur les surfaces existantes (contrat V10).

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| [E11-REQ-04] | Knob « Budget de contexte » écrit dans Réglages | `budget_calibre` persisté (option A), effectif à l'assemblage suivant sans redémarrage ; caption + barre toujours affichées | Tests glue purs + config re-read |
| [E11-REQ-04] | Seuil hors domaine (49 / 101 / non numérique), focus perdu en édition | clamp 50–100 décimales virgule (idiome Timeout), clamp silencieux — pas de boîte rouge ; défaut 93,75 si config absente/invalide | Tests + revue visuelle |
| [E11-REQ-04] | Méthode + automatisme réglés | sélecteur `Délestage seul`/`Hybride` (défaut Hybride) + interrupteur « Activé »/« Éteint » (défaut Activé), persistés et lus à chaque assemblage | Tests glue purs |
| [E11-REQ-04] | Contenu de section dépassant la hauteur 90 vh | colonne gauche défilante (overlay 8 px, bornage par frame), quatre knobs atteignables, padding bas identique, fenêtre et bordure intacts | Revue visuelle AGENTS.md captures |
| [E11-REQ-05] | Événement typé `compactage` méthode `resume` pour le tour affiché | suffixe caption « · compacté » + ligne FAINT au fil au mot figé, une note par tour (répétitions au ledger seulement) | Tests glue + revue visuelle captures |
| [E11-REQ-05] | Événement `compactage` méthode `delestage_seul` | suffixe caption affiché, PAS de ligne au fil | Tests glue + revue visuelle |
| [INV-2] | Aucun événement `compactage` / automatisme Éteint / baisse de compteur | aucun suffixe ni note résiduelle ; le dépassement garde le comportement V5 ; le knob ne crée pas d'état | Tests + relecture visuelle |

Verify : `cargo test -p bmad-ui` vert ; `cargo build --workspace` propre zéro warning ; revue visuelle
AGENTS.md obligatoire (réglages + barre/caption + note) avec captures datées au plan.

## References

- parent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-compactage-contexte/epic-compactage-contexte.md, Requirements E11-REQ-04..05 + Done when
- design — addendum V10 [ADOPTED] Gilles (« je valide », 2026-12-23) au run ux-epic-surfaces-p4, section « Compactage du contexte — knobs et état compacté » (_bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/EXPERIENCE.md) — tableaux knobs + surfaces 1-3, wordings figés, géométrie gelée
- contrat — decision-record AD-21 (_bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-compactage-contexte/decision-record-compactage-contexte/decision-record-compactage-contexte.md) — knobs fermes, événement typé `compactage` source de vérité
- precedent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/epic-surfaces-p4.md (barre/caption de budget, E10)

## Notes

- Raffinage livré 2026-12-23 (Sofia) : contrat V10 replié mot pour mot (knobs + contrôles, micro-labels,
  intro, surfaces 1-3, géométrie gelée + scroll colonne) — le provisoire du brief Sally est sans objet
  (V10 livré et adopté après AD-21).
- Les défauts AD-21 cités au verify (16 384 / 93,75 / Hybride / Activé) viennent du decision-record et
  du tableau V10 ; si le spike id 2 change les valeurs par tier, ce ticket suit sans redesign.
- `after` nomme `epic-surfaces-p4` : la surface de cette story vit sur les fichiers que E10 stabilise
  (reglages.rs/chat.rs) et réutilise sa barre de budget — pas de parallèle possible sur ce lane.
- Note: 2026-12-23 — prérequis levé : addendum Sally **V10 [ADOPTED]** Gilles (« je valide ») au run ux-epic-surfaces-p4. Le raffinage de S2 peut partir sur le contrat V10 : knobs AD-21 fermes + option A (le budget écrit `budget_calibre`, amende V5 nommée), seuil = boîte numérique « % du contexte » 50–100, colonne Réglages défilante (scroll overlay 8 px, fenêtre gelée OQ1), suffixe caption « · compacté » sur événement typé `compactage` seulement, note FAINT par tour sur `resume`, wordings figés + liste des événements moteur au contrat. La lane reste après E10 (collision reglages.rs/chat.rs).