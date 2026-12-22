---
tracker_id: ""
type: epic
title: "Preview markdown cliquable, Ctrl+K réel et budget affiché"
parent: initiative-tool-loop-flows
covers: ["INIT-04"]
okrs: []
invariants: ["INV-2", "INV-3"]
sources:
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/initiative-tool-loop-flows.md
  - _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md   # P4 : « La preview markdown depuis toute surface entre au périmètre produit (P4) » + Ctrl+K sur données réelles
  - _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md                             # contrat palette : « Command palette Ctrl+K — Global — Fuzzy skills/agents ; Enter copie la commande »
  - _bmad-output/backlog/spike-chiffrage-budgets-contexte.md                             # chiffrage AD-6 clos : 16 384 conservé, `budget_calibre = 16384` en config app, slice barre de budget/caption débloqué
companions:
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/EXPERIENCE.md   # contrat porteur des surfaces P4 (Sally, final 2026-12-22) — V1..V7 [ADOPTED] Gilles ; sections ancrables + IDs E10-REQ-01..05 à replier au raffinage ; mockups/surfaces-p4.html + captures
after: [epic-gestionnaire-sessions-annulation]
refined: false
risk: low   # surfaces UI sur données disque existantes ; aucun chemin d'exécution ni consommation de tokens
---

# Preview markdown cliquable, Ctrl+K réel et budget affiché (P4 — E10)

## Description

Les surfaces du cockpit passent sur données réelles. (1) Preview markdown cliquable depuis chat et Documents : l'aperçu texte brut relu du disque (`documents_view.rs`, « la preview markdown reste P4 ») devient du markdown rendu avec liens réels — l'aperçu reste un cache d'affichage rechargé du disque à chaque snapshot vN strictement supérieur (INV-3), fichier disparu = état nommé (INV-2), aucune app externe lancée. (2) Palette Ctrl+K opérationnelle sur skills/agents réels : fuzzy sur le snapshot watch du catalogue réel, `Enter` copie la commande au contrat EXPERIENCE.md — le placeholder D2 (`rail.rs`) disparaît. (3) Affichage du budget : caption « · X % du contexte » + barre de budget débloqués par le spike de chiffrage (`budget_calibre = 16384` en config app, déjà câblé reglages.rs → chat.rs), compteur honnête sur l'`usage` serveur réel (E06).

## Outcome

Gilles lit ses markdown BMad directement dans la fenêtre avec des liens qui ouvrent la vraie preview, choisit un skill ou un agent réel au Ctrl+K, et voit l'occupation du contexte de chaque session — plus de texte brut là où du markdown vit, plus de placeholder là où le catalogue est réel.

## OKRs

Pas d'OKR numérique en source (`okrs: []`) ; ces surfaces servent l'Outcome du programme (voit son projet vivant, pilote ses agents) sans mesure dédiée en P4.

| ID | Measure | Baseline | Passable | Good | Excellent | How Measured | Owning Stories |
| --- | --- | --- | --- | --- | --- | --- | --- |
| — | Aucun (pas d'OKR en source) | — | Markdown rendu cliquable + palette sur données réelles + budget affiché | idem | idem | Démo build réel + revue visuelle AGENTS.md | au raffinage |

## Invariants

- **INV-2 — Jamais de faux vert :** WHEN une surface affiche un contenu disque ou budget, THEN elle shall refléter l'état réel — donnée absente = état nommé, jamais inventé.
- **INV-3 — Le filesystem est la base de données :** la preview markdown shall relire le disque à chaque snapshot vN ; l'aperçu est un cache d'affichage, jamais une source recopiée dans un store interne.

## Done when

- [ ] Markdown rendu et cliquable depuis chat et Documents : les liens réels ouvrent la preview cible dans l'app (jamais d'app externe) ; aperçu rechargé du disque à chaque vN strictement supérieur ; fichier disparu ou format inconnu = état nommé (motif), jamais du charabia.
- [ ] Palette Ctrl+K opérationnelle sur skills/agents réels : fuzzy sur le snapshot watch du catalogue réel, `Enter` copie la commande au contrat EXPERIENCE.md ; le placeholder D2 a disparu ; pile Esc et focus ring intacts (contrats E03).
- [ ] Caption « · X % du contexte » + barre de budget affichées depuis `budget_calibre` (constante 16 384 calibrée au spike) ; pourcentage cohérent avec l'`usage` serveur réel du tour ; aucune surface de latence inventée (report P6).
- [ ] Revue visuelle selon la règle du repo (`AGENTS.md`, 2026-12-17) : captures markdown rendu, palette sur données réelles, caption budget dans le plan du ticket.

## Boundaries

- Non-goal : affichage de l'activité des outils dans le chat — arbitré 2026-12-22 (V6 [ADOPTED]) : watch seul en P4, chips = slice différé nommé P5 (critères de promotion au contrat).
- Non-goal : tofu/CJK du contenu modèle + débordement bulle jeton long (lot dette AI-8, famille F4 couverture de fonte) ; multimodal (AD-8) ; surface de latence (mesure P6).
- Touch point: config app du cockpit (`budget_calibre = 16384`, câblé reglages.rs → chat.rs) — livrée par le spike clos, consommée par ce epic ; owner: epic-surfaces-p4.
- Touch point: snapshots vN du watch (catalogue réel pour la palette, fraîcheur de la preview) — consommés par ce epic ; owner: epic-surfaces-p4.

## References

- [parent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/initiative-tool-loop-flows.md, Description + Boundaries]
- [solution-design — section Problem and constraints : « La preview markdown depuis toute surface entre au périmètre produit (P4) » ; Rollout P4 (preview markdown cliquable depuis chat/Documents, palette Ctrl+K opérationnelle)]
- [ux-system — _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md, ligne « Command palette Ctrl+K » + barre de statut basse]
- [spike — _bmad-output/backlog/spike-chiffrage-budgets-contexte.md (conclusions : 16 384 conservé, `budget_calibre` en config app, critères C1–C3)]

## Notes

- Decision: 2026-12-22 — le spike de chiffrage reste standalone clos (ratifié Gilles, « oui ») : rien à porter en entrée de P4 ; la constante `budget_calibre = 16384` et le slice débloqué (caption + barre de budget) sont consommés par ce epic ; l'open question « adopter en première entrée ou garder standalone » est fermée.
- Decision: 2026-12-22 — run `ux-epic` Sally livré et adopté : verdicts V1..V7 **[ADOPTED]** par Gilles (« Je valide »), sans modification ; contrat porteur `ux-epic-surfaces-p4/EXPERIENCE.md` en `companions:`, IDs `E10-REQ-01..05` déclarés — repliés au raffinage. OQ4 accepté : le silence du chat pendant une exécution d'outils est acceptable en P4 (watch seul tient). Seams de stories S1/S2 = proposition non lieuse, à confirmer au raffinage.
- Decision: 2026-12-22 — V7 : ce contrat devient compagnon d'E10 ; les 3 ajouts proposés au spine EXPERIENCE.md v2 gelé (pointeurs « Documents »/palette + section courte preview/budget) restent des **propositions non appliquées** — décision du propriétaire du spine, non bloquante.
- Decision: 2026-12-22 — addendum V8 livré puis [ADOPTED] par Gilles (« Oui, je valide ») : surface du bouton d'approbation destructrice contractée (bandeau du panneau chat entre fil et composer, wordings figés, attente sans minuteur, refus FAINT nommé, pile Esc intacte) ; ID `E10-REQ-06` à replier au raffinage d'E10 ; la story E08 S4 build sur ce contrat.