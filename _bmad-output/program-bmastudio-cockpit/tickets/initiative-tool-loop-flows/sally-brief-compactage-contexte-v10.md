# Brief Sally — addendum V10 « compactage du contexte » au run ux-epic-surfaces-p4

**Addendum au run existant (précédent V9 : badge/astuce comptés du rail Sessions, [ADOPTED] Gilles).
Timebox une session. Sortie : section V10 au run + captures/mockups ; verdict [ADOPTED] = Gilles.**

## Contexte à lire d'abord

- `_bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-compactage-contexte/epic-compactage-contexte.md` — epic E11, Requirements E11-REQ-04..05 (surface) et Done when n°3.
- `_bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/EXPERIENCE.md` — contrat V1..V9 [ADOPTED] : idiomes Réglages, barre/caption de budget (E10), wordings figés V8/V9.
- `_bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-compactage-contexte/tickets/story-reglages-parametres-de-compactage-persistes-et-etat-compacte.md` — story S2 (ce que la surface doit prouver).
- `_bmad-output/backlog/spike-compactage-auto-contexte.md` (id 10, promu E11) — la question produit complète.

## Périmètre de V10 — trois surfaces, rien de neuf au chrome

1. **Réglages** : où vivent les knobs du compactage (seuil, méthode, automatisme — jeu provisoire
   ci-dessous), type de contrôle cohérent avec l'onglet Serveur d'inférence existant (boîtes
   numériques, sélecteurs, interrupteurs), wordings figés, placeholders entiers ; défauts du contrat
   quand config absente ; jamais de champ texte libre.
2. **Barre/caption de budget (E10)** : comment l'état « contexte compacté » s'affiche sans mentir —
   greffe sur la caption « · X % du contexte » et/ou la barre, état nommé, aucune géométrie neuve
   non plus.
3. **Note de tour compacté** : quand un tour a reçu un historique résumé, la surface de session dit
   le fait (note/état nommé, lisible, sans panique ni modal) — famille d'honnêteté V8/INV-2 : le
   modèle voit un résumé, l'utilisateur doit le savoir.

Hors périmètre : nouvelles vues/onglets ; redesign de la barre de budget d'E10 ; wordings figés
existants (V8/V9) — V10 greffe, il ne réécrit pas.

## Jeu de knobs provisoire (à réajuster avant [ADOPTED])

Seuil (budget calibré, par tier ?), méthode (résumer/délever/hybride si le contrat Winston en
garde plus d'un), automatisme (on/off + déclenchement). **Le contrat Winston (brief au même dossier)
tranche le jeu réel** : si les knobs changent, V10 se réajuste AVANT son verdict [ADOPTED] — jamais
l'inverse ; sans contrat livré, V10 reste en proposition.

## Livrables

- Section « Compactage du contexte » (V10) au run ux-epic-surfaces-p4 : wordings figés, états
  nommés, captures/mockups des trois surfaces ci-dessus.
- Liste explicite des événements moteur dont l'affichage dépend (référence croisée au contrat
  Winston) — l'affichage ne devra jamais inventer un état.
- Notes au memlog de l'épique E11 ; verdict [ADOPTED] = Gilles, pas toi.