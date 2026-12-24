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
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/EXPERIENCE.md   # contrat porteur des surfaces P4 (Sally, final 2026-12-22) — V1..V8 [ADOPTED] Gilles ; IDs E10-REQ-01..06 repliés au raffinage (REQ-06 parké : construit par E08 S4) ; mockups/surfaces-p4.html + captures
after: [epic-gestionnaire-sessions-annulation]
status: done
refined: true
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
| — | Aucun (pas d'OKR en source) | — | Markdown rendu cliquable + palette sur données réelles + budget affiché | idem | idem | Démo build réel + revue visuelle AGENTS.md | S1–S2 |

## Invariants

- **INV-2 — Jamais de faux vert :** WHEN une surface affiche un contenu disque ou budget, THEN elle shall refléter l'état réel — donnée absente = état nommé, jamais inventé.
- **INV-3 — Le filesystem est la base de données :** la preview markdown shall relire le disque à chaque snapshot vN ; l'aperçu est un cache d'affichage, jamais une source recopiée dans un store interne.

## Requirements

<!-- Dérivées 2026-12-22 au raffinage E10 du contrat porteur ux-epic-surfaces-p4/EXPERIENCE.md (Sally, final) : verdicts V1..V8 [ADOPTED] Gilles ; sections ancrables et wordings figés repris tels quels — rien de réinventé. Le HOW (tables de règles, géométries, mécanique au build) vit dans le companion ; ces lignes dirent le WHAT observable. E10-REQ-06 est parké : la surface est construite par la story S4 d'E08 (voir Notes). -->

- **E10-REQ-01 — Preview markdown :** WHEN un fichier `.md`/`.markdown` sous `_bmad-output/` est ouvert, THEN l'aperçu Documents shall le rendre en markdown — blocs, code, liens ; le reste inchangé.
- **E10-REQ-01 — Rechargement vN :** l'aperçu markdown shall refléter le disque à chaque snapshot vN strictement supérieur — fichier disparu entre deux vN = état nommé, jamais un blanc muet.
- **E10-REQ-01 — Liens réels :** WHEN un lien cible un fichier du projet ouvert, THEN l'app shall ouvrir sa preview dans la fenêtre — jamais d'app externe lancée.
- **E10-REQ-01 — Hors projet typé :** IF un lien vise hors de la racine ouverte, THEN l'app shall afficher « hors du projet ouvert — pas d'aperçu » — jamais un geste factice.
- **E10-REQ-01 — Externes sans geste :** IF un lien est http/https/mailto, THEN l'app shall le rendre en texte accentué sans affordance de clic en P4.
- **E10-REQ-02 — Bulles assistant rendues :** WHEN un message assistant arrive, THEN la bulle shall le rendre en markdown — messages utilisateur bruts verbatim, jamais rendus.
- **E10-REQ-02 — Queue brute au stream :** WHEN une file pas encore rendable proprement arrive, THEN le chat shall l'afficher en texte brut verbatim — jamais de marqueurs parasites une frame.
- **E10-REQ-02 — Liens des bulles :** WHEN un lien de bulle cible un fichier du projet, THEN l'app shall empiler sa preview au-dessus du chat — mêmes règles que la preview Documents.
- **E10-REQ-03 — Catalogue réel :** la palette shall fuzzy-searcher le snapshot watch courant — skills et agents réels, liste requalifiée à chaque vN strictement supérieur tant qu'elle est ouverte.
- **E10-REQ-03 — Enter copie la commande :** WHEN Enter valide une ligne, THEN la palette shall copier la commande canonique `/{slug}` — aucun envoi automatique, aucune ouverture : la copie reste une référence.
- **E10-REQ-03 — Confirmation de copie :** WHEN la commande est copiée, THEN le pied shall afficher « Copié : /{slug} — colle-le dans une conversation » puis la palette se referme.
- **E10-REQ-03 — États nommés :** IF catalogue vide ou sans résultat, THEN la palette shall afficher l'état nommé figé du contrat — le placeholder D2 disparaît.
- **E10-REQ-04 — Un seul nombre honnête :** la caption « · X % du contexte » et la barre 3 px shall afficher le même compteur depuis `budget_calibre` — hors barre de statut.
- **E10-REQ-04 — Budget absent ou dépassé :** IF `budget_calibre` absent, THEN la barre shall être masquée ; au dépassement elle reste pleine — aucune couleur nouvelle, jamais de jauge sur du vide.
- **E10-REQ-05 — Chat muet sur les outils (V6) :** le chat shall n'afficher aucune bulle ni chip d'outil en P4 — la preuve reste le watch : dot pulsé, fraîcheur, Documents vN+1.
- **E10-REQ-06 — Approbation destructrice (V8) :** WHEN `ApprobationRequise` arrive, THEN le chat shall afficher le bandeau V8 entre fil et composer — wordings figés, attente sans minuteur, refus nommé FAINT.

## Story Coverage Matrix

| Story | Chunky Vertical Slice | Requirements Covered | Binding Invariants | OKRs Moved |
| --- | --- | --- | --- | --- |
| **S1** | Markdown rendu et cliquable depuis Documents et chat : preview `.md`/`.markdown`, liens réels, bulles assistant rendues, chat muet sur les outils (V6) | E10-REQ-01, E10-REQ-02, E10-REQ-05 | INV-2, INV-3 | — |
| **S2** | Palette Ctrl+K sur données réelles (Enter copie `/{slug}`) + budget affiché (caption + barre 3 px, un seul nombre honnête) | E10-REQ-03, E10-REQ-04 | INV-2, INV-3 | — |

`E10-REQ-06` (bandeau d'approbation V8) n'a pas de story ici : **parké**, construit par la story S4 d'E08 (voir Notes).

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
- Decision: 2026-12-22 — gate PRD E10 : pas de `prd-epic` — le contrat porteur V1..V8 [ADOPTED] + solution-design P4 + spike budget clos règlent le comment ; OQ4 tranché, aucune discovery produit ouverte ; IDs E10-REQ-01..06 repliés en clauses EARS au raffinage, wordings figés repris tels quels.
- Decision: 2026-12-22 — E10-REQ-06 (surface d'approbation destructrice, V8) : option (a) retenue — ID déclaré en Requirements puis parké avec raison « construit par E08 S4 » (story `story-sortie-destructrice-sous-approbation-explicite-de-gilles`, covers E08-REQ-14..18, contrat V8 en References/context de cette story) ; pas de `covers` inter-epics, trace E10 clean via `parked_ids`. Option (b) (note seule) écartée : l'ID sortirait des Requirements et la traçabilité du contrat serait perdue.
- Parked: E10-REQ-06 — construit par la story S4 d'E08 « Sortie destructrice sous approbation explicite de Gilles » (E08-REQ-14..18) ; la surface V8 est contractée ici, buildée là ; à ré-ouvrir uniquement si E08 S4 était dropée.
- Decision: 2026-12-22 — découpe en 2 stories fines (draft `tickets/tickets.toml`, au feu de Gilles avant détaillage) : seams du run Sally repris avec un ajustement motivé — E10-REQ-05 fondu dans S1 (l'observable « chat muet sur les outils » vit dans la lane chat ; une story zéro code n'est pas une journey vérifiable bout en bout) ; S1 = preview + bulles + chat muet (lane `documents_view.rs` + corps `chat.rs`), S2 = palette + budget (lane `rail.rs` + en-tête `chat.rs` + `reglages.rs`) ; les deux parallèles (régions distinctes de `chat.rs`, aucune fonction partagée) — bascule sérielle S2 après S1 possible en une ligne si Gilles préfère ; détaillage (`refine = true`) après accord.
- Decision: 2026-12-22 — raffinage E10 livré (chat dédié) et approuvé par Gilles (« oui ») : IDs `E10-REQ-01..06` repliés verbatim du contrat V1..V8 [ADOPTED], `E10-REQ-06` parké (surface construite par E08 S4), `refined: true` ; découpe en 2 stories parallèles approuvée (S1 preview+bulles+chat muet REQ-01/02/05 ∥ S2 palette+budget REQ-03/04) — ajustement « REQ-05 fondu dans S1 » acté ; drafts `tickets/` — détaillage après ce commit ; checks : status/trace clean (6 déclarées, REQ-06 parké), spec_lint 0 finding.
- Decision: 2026-12-22 — Détaillage E10 approuvé par Gilles (« oui ») : les 2 Refined Stories validées (`refined: true`) ; E10-REQ-06 inchangé (parké → E08 S4) ; suggest 1 (réutilisation `chat-markdown.png`, motivé) et suggest 2 (clause « tables » re-tracée) actés ; correction d'adoption : chemin du parent dans les 2 stories ; trace clean, spec_lint 0 finding.
- Decision: 2026-12-24 — E10 `epic-surfaces-p4` fermée : S1/S2 adoptées par Gilles (« tu peux marquer les story qui sont actuellement en review, en done »), mark done — 2/2 stories done (builds `ddf7809` markdown rendu/cliquable, `6b60558` palette Ctrl+K + barre de budget, correctifs `3d1570e` drag scrollbar/clic ligne et `38bd436` caption palette) ; conteneur passé `status: done` ; Done when satisfait : markdown cliquable S1, palette sur données réelles + budget honnête S2, revue visuelle aux plans ; E10-REQ-06 reste parké (construit par E08 S4) ; les deux commits `bmad-ui` hors stories contractées (double-clic titlebar `555b39c`, glyphe restore `76b5024`) adoptés tels quels avec les stories — consignés, non retracés rétroactivement ; gate E11 S2 (`epic-compactage-contexte`) ouvert.