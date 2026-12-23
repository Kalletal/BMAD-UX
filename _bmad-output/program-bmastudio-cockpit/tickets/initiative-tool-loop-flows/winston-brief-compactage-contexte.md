# Brief Winston — contrat de compactage automatique du contexte (E11)

**Run arch — timebox une session. Sortie attendue : décision de contrat recordée (AD nouvelle ou
amendement AD-6/AD-20) + notes de calibration chiffrée.** Porte le spike backlog id 10
(`_bmad-output/backlog/spike-compactage-auto-contexte.md`), promu epic E11 le 2026-12-23.

## Contexte à lire d'abord

- `_bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-compactage-contexte/epic-compactage-contexte.md` — epic E11 : Requirements E11-REQ-01..06, invariants, Done when.
- `bmad-engine/src/lib.rs` — `assembler_tour` (l.787-807 : délestage sur estimation, arrêt typé au-delà), `est_tokens` (l.765 : (chars+2)/3), `BUDGET_TOKENS` (l.50 : 16 384 provisoire, AD-6), `budget_tokens` (l.189).
- `_bmad-output/backlog/bug-gate-budget-sous-estime-tour-meu-flux-budget.md` (id 9) — le constat démo E09 S3 : tours morts en `flux_budget` en plein stream, ledgers 20261223-172325-489d (usage.prompt 36 370 pour budget 16 384) et 20261223-143341-838a (25 007).
- `_bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-boucle-outils-whitelist/arch-epic-boucle-outils-whitelist/arch-epic-boucle-outils-whitelist.md` — AD-6/AD-20 (gate budget à chaque appel interne), AD-12 (contrats mono-niveau).
- `_bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md` — risque « pression sur le contexte (templates BMAD volumineux) » (l.190), posture « coût maîtrisé côté tokens locaux » (l.170).
- Ledgers réels pour la calibration : `_bmad-output/chat/*.jsonl` (dont les démos E08 S5 / E09 S3 avec `usage` serveur et `tokens_est`).

## Mission — trancher les quatre questions de Gilles

1. **Méthode** : résumer (appel modèle supplémentaire : coût, fidélité, latence) vs délever
   agressivement (perte d'historique) vs hybride (délever d'abord, résumer ensuite) — que retient-on,
   et pourquoi, par tier quick/standard/deep ?
2. **Automatisme** : seuil et moment du déclenchement (à chaque appel interne ? avant le POST ? en
   pleine boucle tool-calling ?) — que dit exactement E11-REQ-02 une fois tranché ?
3. **Écart estimation/compte serveur** (bug id 9) : le contrat retient-il une règle de mesure revue
   (calibration par tier via les ledgers réels, délestage rejoué sur `usage.prompt`, marqueur
   de comptage) — ou l'estimation provisoire reste-t-elle assumée jusqu'au spike id 2 ? La réponse
   doit dire si le bug id 9 se ferme avec ce contrat ou reste debout.
4. **Interaction ledger et coût** : INV-3 (le ledger garde tout, seul le contexte envoyé
   compactionne) — quel événement typé au ledger (méthode, compte) ; coût en tokens locaux du
   compactage mesuré sur les ledgers réels, articulé avec le spike id 2 (chiffrage par tier) et la
   barre de budget d'E10.

## Contraintes non négociables

- INV-1 (zéro token hors geste), INV-2 (jamais de faux état — l'affichage V10 reposera sur les
  événements typés de ce contrat), INV-3 (ledger intact).
- Aucun outil neuf ni shell générique ; pas de redesign moteur (AD-18) — le compactage vit dans le
  chemin d'assemblage existant.
- Les wordings figés E06/E08 ne bougent pas ; la surface UI est contractée séparément par Sally
  (addendum V10) — ce contrat fournit les événements et les knobs, pas le rendu.

## Livrables

- Décision AD recordée (numéro proposé AD-21+) avec justification chiffrée sur ledgers réels.
- Liste ferme des knobs exposables (seuil, méthode, automatisme) pour le brief Sally et la story S2.
- Verdict explicite sur le bug id 9 (fermé par le contrat / reste debout).
- Notes au memlog de l'épique E11 ; verdict [ADOPTED] = Gilles, pas toi.