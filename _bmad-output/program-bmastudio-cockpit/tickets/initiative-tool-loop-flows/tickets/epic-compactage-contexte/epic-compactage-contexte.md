---
tracker_id: ""
type: epic
title: "Le contexte compacte au lieu de tuer le tour : méthode, automatisme et paramètres visibles"
parent: initiative-tool-loop-flows
covers: ["INIT-04"]
okrs: []
invariants: ["INV-1", "INV-2", "INV-3"]
sources:
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/initiative-tool-loop-flows.md
  - _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md   # budget contexte AD-6, risque « pression sur le contexte (templates BMAD volumineux) » (l.190), posture « coût maîtrisé côté tokens locaux »
  - _bmad-output/backlog/bug-gate-budget-sous-estime-tour-meu-flux-budget.md   # id 9 : le constat démo E09 S3 (flux_budget en plein stream ; est_tokens sous-estime les contextes riches en tool_calls)
  - _bmad-output/backlog/spike-compactage-auto-contexte.md   # id 10 : la question de contrat — portée par le run arch Winston de ce epic (clos par le record)
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-compactage-contexte/decision-record-compactage-contexte/decision-record-compactage-contexte.md   # AD-21 [ADOPTED] Gilles 2026-12-23 — contrat de compactage : hybride, automatisme à chaque appel interne, seuil défaut 93,75 %, règle de mesure revue, événement typé `compactage`
companions:
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/EXPERIENCE.md   # contrat surfaces P4 (Sally, V1..V10 [ADOPTED]) — addendum V10 « compactage » produit et adopté le 2026-12-23 (« je valide ») — S2 peut se rafiner
after: [epic-gestionnaire-sessions-annulation]
status: done
refined: true
risk: medium   # chemin d'assemblage du contexte touché + surface Réglages ; aucun outil destructeur neuf, INV-1/INV-2/INV-3 liées
---

# Le contexte compacte au lieu de tuer le tour : méthode, automatisme et paramètres visibles (P4 — E11)

## Description

La démo concurrence E09 S3 (2026-12-23) a montré la faille : un skill BMAD volumineux en contexte
dépasse le budget calibré (16 384 tokens estimés, AD-6) et le tour meurt en `flux_budget` en plein
stream — le modèle reçoit 25–36k tokens réels alors que le gate n'a rien délesté, parce que
l'estimation (`est_tokens` = (chars+2)/3) sous-estime les contextes riches en tool_calls (bug
backlog id 9). Aujourd'hui il n'existe aucun compactage : le seul gestion de contexte est le gate
budget qui déleste les messages anciens à l'assemblage et s'arrête typé au-delà.

Ce epic rend le compactage automatique au moteur, selon un contrat d'architecture (méthode : résumer
vs délever vs hybride ; automatisme : seuil et moment du déclenchement, par tier ; interaction avec
le ledger et coût sur le LM Studio de Gilles) décidé par Winston — le spike backlog id 10 porte
cette décision. Les paramètres sont exposés dans Réglages (persistés en config app, idiome
existant), l'état compacté est affiché honnêtement (greffe sur la barre de budget d'E10, addendum
Sally V10), et une preuve hitl montre une session longue survivre au compactage au lieu de mourir.

## Outcome

Gilles mène une conversation longue avec un skill BMad sur son LM Studio réel : le contexte dépasse
le budget, le moteur compacte selon contrat, le tour acheve — et l'app dit honnêtement que
l'historique envoyé a été compacté, là où il réglait lui-même les paramètres.

## OKRs

Pas d'OKR numérique en source (`okrs: []`) ; le chiffrage des budgets par tier vit dans le spike
backlog id 2 et le contrat Winston de ce epic (coût mesuré sur ledgers réels).

| ID | Measure | Baseline | Passable | Good | Excellent | How Measured | Owning Stories |
| --- | --- | --- | --- | --- | --- | --- | --- |
| — | Aucun (pas d'OKR en source) | — | Tour au-delà du budget qui acheve via compactage, zéro `flux_budget` | idem + paramètres réglés effectifs | idem + état compacté affiché honnêtement | Démo build réel LM Studio + relecture ledger + revue visuelle AGENTS.md | S1–S3 ; preuve démo : S3 |

## Invariants

- **INV-1 — Zéro token :** IF aucune action explicite de l'utilisateur, THEN le compactage shall
  demeurer dormant ; il ne crée aucun appel modèle implicite — un tour compacté reste un tour lancé
  par un geste.
- **INV-2 — Jamais de faux état :** WHEN un tour a reçu un contexte compacté, THEN l'affichage shall
  le dire (contrat V10) — jamais un état « contexte complet » deviné.
- **INV-3 — Le filesystem est la base de données :** le compactage shall jamais réécrire ni purger
  le ledger JSONL — l'historique complet reste sur disque ; seul le contexte envoyé compactionne.

## Requirements

<!-- Dérivées 2026-12-23 au slicing E11 : décision Gilles (« traiter maintenant » — niveau graphique,
paramétrable, méthode, automatisme), constat démo E09 S3 (bug id 9), contrats AD-6/AD-20 (gate
budget), risque documenté solution-design l.190. Le HOW (méthode, seuils, automatisme) vit dans le
contrat Winston — ces lignes dirent le WHAT observable. -->

- **E11-REQ-01 — Compaction au-delà du budget :** WHEN le contexte assemblé dépasse le budget
  calibré, THEN le moteur shall compacter selon le contrat d'architecture — le tour acheve avec un
  contexte sous budget ; aucun arrêt typé `flux_budget` n'interrompt un tour compactable.
- **E11-REQ-02 — Automatisme selon contrat :** le compactage shall se déclencher automatiquement
  selon le seuil et le moment du contrat (par appel interne, par tier), sans geste utilisateur — et
  jamais hors d'un tour lancé (INV-1).
- **E11-REQ-03 — Ledger intact et événement typé :** le compactage shall laisser le ledger JSONL
  complet (INV-3) et consigner un événement typé au ledger que le tour a été compacté (méthode,
  compte) — relecture honnête.
- **E11-REQ-04 — Paramètres réglables :** la fenêtre Réglages shall exposer les knobs du contrat
  (seuil, méthode, automatisme selon ce que le contrat retient) — persistés en config app, lus par
  le moteur à chaque assemblage ; jamais de champ texte libre (idiome Réglages).
- **E11-REQ-05 — Affichage honnête de l'état compacté :** la barre/caption de budget (E10) et la
  surface de session shall montrer l'état compacté selon le contrat V10 — un tour compacté reste
  lisible (note/état nommé), jamais un faux « contexte complet ».
- **E11-REQ-06 — Preuve hitl sur LM Studio réel :** une session longue menée par Gilles shall
  survivre au compactage (tour achevé, zéro `flux_budget`) — démo build réel + captures datées
  (AGENTS.md) + relecture des deux chemins (ledger complet vs contexte envoyé).

## Story Coverage Matrix

| Story | Chunky Vertical Slice | Requirements Covered | Binding Invariants | OKRs Moved |
| --- | --- | --- | --- | --- |
| **S1** | Compaction moteur : méthode + automatisme du contrat, événements typés, ledger intact — même lane `bmad-engine/src/lib.rs` (`assembler_tour`), parallèle d'E10 (crates distinctes) | E11-REQ-01 à E11-REQ-03 | INV-1, INV-3 | — |
| **S2** | Réglages : paramètres persistés + affichage honnête de l'état compacté (greffe barre de budget E10, contrat V10) — lane `bmad-ui/` après E10 (collision reglages.rs/chat.rs) | E11-REQ-04 à E11-REQ-05 | INV-1, INV-2 | — |
| **S3** | Preuve hitl : session longue survit au compactage sur le LM Studio réel — captures + relecture ledger | E11-REQ-06 | INV-1, INV-2, INV-3 | — |

## Done when

- [ ] Un tour porteur d'outils au-delà du budget calibré acheve via compactage selon contrat — zéro `flux_budget` en plein stream (le constat du bug id 9 disparaît de ce chemin).
- [ ] L'automatisme suit le contrat : seuil et moment documentés, événement typé au ledger à chaque compactage, zéro appel implicite hors geste (INV-1 vérifiée par listings avant/après).
- [ ] Les paramètres de Réglages sont persistés en config app et effectifs à chaque assemblage ; l'état compacté est affiché honnêtement selon V10 (revue visuelle AGENTS.md avec captures).
- [ ] Le ledger complet survit à toute compactage (INV-3) — relecture `cat` + jq prouve historique intégral après démo.
- [ ] Revue visuelle selon la règle du repo (`AGENTS.md`, 2026-12-17) : captures de la démo S3 dans le plan du ticket.

## Boundaries

- Non-goal : purgue/rotation des ledgers (INV-3) ; compactage inter-sessions (chaque session compacte SON contexte) ; débit/latence promis — gate P6.
- Non-goal : corriger l'estimation `est_tokens` en elle-même. Amendé AD-21 ([ADOPTED] Gilles 2026-12-23) : le contrat retient une règle de mesure revue (facteur de sécurité initial + auto-calibration sur `usage.prompt`) — le bug backlog id 9 se ferme avec S1 ; `est_tokens` elle-même reste inchangée.
- Touch point: assemblage contexte (`bmad-engine/src/lib.rs`, `assembler_tour`) — owner: epic-compactage-contexte ; surface Réglages/affichage (`bmad-ui/src/reglages.rs`, `chat.rs`) partagée avec epic-surfaces-p4 en aval (lane S2 après E10).

## References

- contract — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-compactage-contexte/decision-record-compactage-contexte/decision-record-compactage-contexte.md (AD-21, [ADOPTED] Gilles 2026-12-23 — méthode hybride, automatisme, seuils, knobs fermes, fermeture bug id 9)
- [parent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/initiative-tool-loop-flows.md, Description + Decisions]
- [contract — _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md, Proposed solution (assemblage sous budget, coût maîtrisé) + risque « pression sur le contexte » (l.190)]
- [precedent — _bmad-output/backlog/bug-gate-budget-sous-estime-tour-meu-flux-budget.md (constat démo E09 S3, ledgers 20261223-1723/1433)]
- [precedent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-boucle-outils-whitelist/arch-epic-boucle-outils-whitelist/arch-epic-boucle-outils-whitelist.md (AD-6/AD-20 gate budget)]

## Notes

- Decision: 2026-12-23 — décision Gilles : le compactage est une fonctionnalité essentielle à traiter maintenant ; quatre directives : niveau graphique, paramétrable, méthode de compactage, automatisme du compactage. Package approuvé (« oui ») : ce epic en P4 après E09, 3 stories (S1 moteur ∥ E10 ; S2 Réglages+affichage après E10 ; S3 preuve hitl), run arch Winston pour le contrat (spike backlog id 10 porté par ce run), addendum Sally V10 au run ux-epic-surfaces-p4.
- Decision: 2026-12-23 — contrat Winston livré et [ADOPTED] par Gilles (« ok je valide ») : AD-21 recordée dans `decision-record-compactage-contexte/decision-record-compactage-contexte.md` (amendement AD-6/AD-20). Méthode hybride (délestage puis résumé par le modèle du tour, garantie de progression) ; seuil défaut 93,75 % du budget, réglable ; budget global réglable ; automatisme à chaque appel interne ; règle de mesure revue embarquée ; bug backlog id 9 fermé avec S1. Jeu de knobs ferme transmis au brief Sally (V10 se réajuste avant son verdict). S1/S3 débloquées pour raffinage ; S2 attend l'addendum V10.
- Decision: 2026-12-23 — les stories ne se rafinent (`refined: true`) qu'après les deux contrats : contrat Winston (méthode/automatisme/seuils) pour S1/S3, addendum V10 pour S2 ; jeu de knobs provisoire déclaré au brief Sally (réajustement avant [ADOPTED] si le contrat Winston en change).
- Decision: 2026-12-23 — raffinage livré (Sofia) : contrats AD-21 [ADOPTED] et V10 [ADOPTED] repliés mot pour mot dans les trois stories — S1 : hybride + seuil défaut 93,75 % + automatisme à chaque appel interne + règle de mesure revue + événement typé `compactage` (bug id 9 fermé avec S1) ; S2 : knobs/contrôles/micro-labels/intro figés V10, option A budget→`budget_calibre`, surfaces 1-3 (suffixe « · compacté » sur événement seulement, ligne FAINT au fil sur `resume`, colonne défilante overlay 8 px fenêtre gelée) ; S3 : preuve hybride + `usage.prompt` réels pour la calibration ; epic `refined: true`, stories `refined: false` en attente d'approbation Gilles ; tickets.toml verify aligné sur les trois ; checks : status/trace clean.
- Decision: 2026-12-23 — raffinage approuvé par Gilles (« oui ») : les 3 Refined Stories validées, `refined: true` passé aux trois fichiers ; E11 prête pour le build après adoption d'E09 (S1 moteur ∥ E10 ; S2 Réglages+affichage après E10 ; S3 preuve hitl après S1).
- Decision: 2026-12-24 — E11 S1 adoptée par Gilles (foulée « marquer les stories en review en done ») : mark done — build `d4ab74a` compactage moteur AD-21 (hybride, seuil défaut 93,75 %, automatisme à chaque appel interne, règle de mesure revue, événement typé `compactage`) ; le bug backlog id 9 se ferme avec cette story comme le contrat le prévoyait ; S2 (4.2) débloquée par la fermeture d'E10 le même jour (conteneur `epic-surfaces-p4` done), S3 (4.3) déjà prête — conteneur E11 ouvert (S2/S3 restent).
- Note: 2026-12-23 — addendum Sally **V10 livré** au run ux-epic-surfaces-p4 (section ancrable « Compactage du contexte », 3 captures comp `reglages-compactage` · `budget-compacte` · `note-tour-compacte`) : les 4 knobs du jeu AD-21 en section « Compactage du contexte » en bout de l'onglet Serveur d'inférence (boîtes numérique/sélecteur/switch, idiomes existants — aucun champ texte libre) ; **option A décidée par Gilles en session** : le knob budget écrit `budget_calibre` (clé unique), la branche V5 « masquée sans budget » devient repli inutilisé ; seuil = boîte numérique « % du contexte » 50–100 (décimales, clamp) ; affichage honnêt : suffixe caption « · compacté » sur événement typé `compactage` seulement (INV-2), note FAINT par tour sur méthode `resume` (« Historique résumé pour tenir dans le budget — le modèle voit un résumé ; tout reste au ledger. ») ; liste des événements moteur dont l'affichage dépend contractée au contrat + lectures moteur non lieuses notées pour Winston/Amelia (moment d'écriture de l'événement ; méthode knob vs événement). Verdict **[ADOPTED] — Gilles 2026-12-23 (« je valide »)** ; S1/S3 déjà débloquées par AD-21, S2 débloquée pour raffinage par ce stamp (prérequis des deux contrats remplis).
- Decision: 2026-12-25 — E11 fermée : S2 et S3 adoptées par Gilles (« oui, je valide »), mark done au store (plans built → done) + conteneur `status: done`. S2 : knobs de compactage persistés en config + état compacté affiché honnêtement (build 16213a4 AD-21/V10 + correctifs d54da52 scrollbar / adedf1c drag titlebar, revue thorough). S3 : preuve hitl sur le LM Studio réel — 2 événements `compactage` hybride `resume` (16 787→15 443 / 16 948→15 443), INV-1/2/3 prouvés avec captures, 372 tests passés ; écart AC « zéro flux_budget » arbitré par Gilles en séance (« je suis tes recommandations ») : tours 3/4 arrêtés sur le cas typé réservé (empilement post-compactage côté modèle qwen4-35b-a3b), pathologie du bug id 9 non reproduite — la protection se déclenche avant le POST. Repli des findings : F1 (panneau « nouvelle conversation » singleton) → bug backlog id 14 ; F3 (perte des chemins post-résumé) + recalage du facteur ×2.5 → note de calibration au spike id 2 (clos — addendum sans réouverture). Checks : status/trace clean, E10-REQ-06 toujours parké comme au raffinage.
