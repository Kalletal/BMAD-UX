---
id: 1
type: story
title: "Compaction moteur : le tour compacte au-delà du budget calibré au lieu de mourir en flux_budget"
parent: epic-compactage-contexte
covers: [E11-REQ-01, E11-REQ-02, E11-REQ-03]
invariants: [INV-1, INV-3]
context: [bmad-engine/src/lib.rs, bmad-engine/tests/integration.rs, bmad-core/src/ledger.rs]
after: []
refined: false
hitl: false
risk: medium
---

# Compaction moteur : le tour compacte au-delà du budget calibré au lieu de mourir en flux_budget

## Description

L'assemblage de contexte (`assembler_tour`, `bmad-engine/src/lib.rs`) porte aujourd'hui le gate
budget AD-6/AD-20 : délestage des messages anciens sur estimation, arrêt typé `flux_budget` au-delà.
La démo E09 S3 a montré que ce chemin tue les tours des skills BMAD volumineux (bug backlog id 9).
Cette story fait compacter au moteur au-delà du budget calibré, selon le contrat d'architecture de
record (run Winston de ce epic : méthode résumer/délever/hybride, automatisme — seuil et moment du
déclenchement par appel interne et par tier —, interaction ledger et coût) : le tour acheve avec un
contexte sous budget, l'événement typé au ledger dit que le tour a été compacté, et le ledger JSONL
complet survit intact (INV-3). Lane `bmad-engine` uniquement — parallèle d'E10 (crates distinctes).

## Requirements

- **E11-REQ-01 — Compaction au-delà du budget :** WHEN le contexte assemblé dépasse le budget
  calibré, THEN le moteur shall compacter selon le contrat d'architecture — le tour acheve avec un
  contexte sous budget ; aucun arrêt typé `flux_budget` n'interrompt un tour compactable.
- **E11-REQ-02 — Automatisme selon contrat :** le compactage shall se déclencher automatiquement
  selon le seuil et le moment du contrat (par appel interne, par tier), sans geste utilisateur — et
  jamais hors d'un tour lancé (INV-1).
- **E11-REQ-03 — Ledger intact et événement typé :** le compactage shall laisser le ledger JSONL
  complet (INV-3) et consigner un événement typé au ledger que le tour a été compacté (méthode,
  compte) — relecture honnête.

## Invariants & Boundaries

- Binding invariants : `INV-1` — zéro token hors geste explicite ; `INV-3` — le filesystem est la
  base de données : le compactage ne réécrit ni ne purge jamais le ledger, seul le contexte envoyé.
- Must not change : le gate budget sous budget (délestage + arrêt typé existants en deçà du seuil de
  compactage) ; les wordings figés E06/E08 ; `lib.rs` hors chemin d'assemblage sans correctif révélé.
- Non-goal : corriger l'estimation `est_tokens` en elle-même (AD-21 retient la règle de mesure
  revue — facteur de sécurité + auto-calibration sur `usage.prompt` ; bug id 9 fermé par cette
  story) ; compactage inter-sessions.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| [E11-REQ-01] | Contexte assemblé au-delà du seuil AD-21 (défaut 93,75 % du budget, réglable) — harnais stub, skill volumineux simulé | Compactage HYBRIDE : délestage d'abord, résumé par le modèle du tour en second recours, queue récente verbatim, garantie de progression (pas d'exit mort) — tour achevé, aucun `flux_budget` | Matrice d'intégration étendue (suite verte) |
| [E11-REQ-02] | Tours sous / au-delà du seuil, appels internes successifs | Compactage à CHAQUE appel interne au-delà du seuil uniquement ; règle de mesure revue : facteur initial ×2,5 PROPOSÉ + auto-calibration sur `usage.prompt` bornes [1 ; 4] ; zéro appel modèle hors tour lancé (INV-1) | Tests + listings avant/après |
| [E11-REQ-03] | Relecture ledger après compactage | Historique JSONL complet intact (INV-3) + événement typé `compactage` (méthode, compte) — source de vérité V10 | `lire_ledger` / cat+jq dans les tests |
| Régression | Tour sous budget inchangé | Aucune compactage superflue, fil identique | Suite existante E06/E08/E09 verte |

Verify : `cargo test -p bmad-engine` vert (baseline intacte + nouveaux cas) ; `cargo build --workspace`
propre zéro warning ; revues thorough step-04 épinglées.

## References

- parent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-compactage-contexte/epic-compactage-contexte.md, Requirements E11-REQ-01..03 + Done when
- contrat — AD-21 livrée [ADOPTED] Gilles 2026-12-23 : _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-compactage-contexte/decision-record-compactage-contexte/decision-record-compactage-contexte.md (méthode hybride, automatisme à chaque appel interne, règle de mesure revue, événements ledger typés, knobs fermes)
- precedent — _bmad-output/backlog/bug-gate-budget-sous-estime-tour-meu-flux-budget.md (constat démo E09 S3, ledgers 20261223-1723/1433)
- precedent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-boucle-outils-whitelist/arch-epic-boucle-outils-whitelist/arch-epic-boucle-outils-whitelist.md (AD-6/AD-20)

## Notes

- Raffinage livré 2026-12-23 (Sofia) : critères et verify repliés sur AD-21 [ADOPTED] — méthode hybride,
  seuil défaut 93,75 % réglable, automatisme à chaque appel interne, règle de mesure revue,
  événement typé `compactage`. Le COMPORTEMENT observable reste contracté ici ; l'algorithme vit au
  decision-record.
- Assumption : la méthode et les seuils ne sont pas devinés ici — ils viennent du contrat Winston ;
  cette story contracte le COMPORTEMENT observable (acheve, typé, ledger intact), pas l'algorithme.
- AD-21 [ADOPTED] tranche la règle de mesure : facteur de sécurité initial ×2,5 (PROPOSÉ, à recaler
  sur les ledgers de la démo S3) + auto-calibration sur `usage.prompt` (bornes [1 ; 4]) — le bug id 9
  se ferme avec cette story S1 ; `est_tokens` elle-même n'est pas modifiée.