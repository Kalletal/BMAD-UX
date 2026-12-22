---
tracker_id: ""
type: epic
title: "Le gate capacité prouve le modèle avant qu'on lui fasse confiance"
parent: initiative-engine-text-chat
covers: ["INIT-03"]
okrs: []
invariants: ["INV-1", "INV-2", "INV-3"]
sources:
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/initiative-engine-text-chat.md
  - _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md   # P3, « Contrôle capacité des modèles locaux », risque tool-calling
companions:
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/arch-epic-chat-moteur-texte/arch-epic-chat-moteur-texte.md   # contrat du gate : section « AI and probabilistic boundaries » + AD-7 (Winston, 2026-12-21)
after: [epic-chat-streaming-fenetre]
status: done
refined: true
risk: medium   # réutilise le client d'E06 ; risque produit = Qwen4 non conforme, risque technique faible
---

# Le gate capacité prouve le modèle avant qu'on lui fasse confiance (P3 — E07)

## Description

Évaluation de capacité du modèle configuré, rejouable depuis un corpus fixtures (`bmad-engine/tests/fixtures/`) : probes outil (2–3 prompts par schéma qui forcent un appel) + document fixture ~40k tokens avec needle facts enfouis + prompt de résumé/question. Le chemin évalué est celui que le modèle prend : probe avec `tools` → `tool_calls` natif, sinon repli protocole JSON contraint deux passes. Critère « passé » déterministe, pas de juge LLM : 3/3 probes outil conformes au schéma ET needles présents dans le résumé (doc ≥ 32k). Verdict persisté `_bmad-output/gate-capacite/<modele-slug>.json` et affiché dans les Réglages au vocabulaire des dots figés (vert « Conforme » / rouge « Non conforme » / FAINT « Jamais testé »), derrière un bouton explicite « Évaluer le modèle » — le gate consomme des tokens, jamais automatique (INV-1).

## Outcome

Gilles sait en un coup d'œil si son modèle local peut tenir un skill BMAD (tool-calling conforme + ≥ 32k de contexte utile) — jamais de configuration silencieusement inapte ; P4 héritera d'un modèle prouvé.

## OKRs

Pas d'OKR numérique en source (`okrs: []`) ; borne dure du doc : ≥ 32k tokens de contexte utile.

| ID | Measure | Baseline | Passable | Good | Excellent | How Measured | Owning Stories |
| --- | --- | --- | --- | --- | --- | --- | --- |
| — | Aucun (pas d'OKR en source) | — | Qwen4 évalué contre le LM Studio réel, verdict affiché aux Réglages | idem | idem | Fichier de verdict + carte Réglages + revue visuelle AGENTS.md | au raffinage |

## Invariants

- **INV-1 — Zéro token :** IF aucune action explicite n'a lieu, THEN aucune évaluation shall consommer de tokens ; ni automatique ni périodique.
- **INV-2 — Jamais de faux vert :** WHEN la carte affiche « Conforme », THEN le verdict déterministe des probes shall être présent ; sinon FAINT ou rouge.
- **INV-3 — Le filesystem est la base de données :** le verdict shall vivre en JSON clair sous `_bmad-output/gate-capacite/`, écrasé à chaque évaluation (le dernier fait foi).

## Requirements

Contrat replié du arch-epic-chat-moteur-texte (section « AI and probabilistic boundaries » + AD-7, validés Gilles 2026-12-21) ; détail atomique par story dans `tickets/story-*.md`.

- **E07-REQ-01 — Corpus rejouable :** WHEN l'évaluation est lancée, THEN le harnais shall envoyer probes outil et doc ≥ 32k à needles depuis le corpus fixtures.
- **E07-REQ-02 — Chemin natif :** WHEN un probe avec `tools` renvoie `tool_calls`, THEN le harnais shall évaluer le chemin natif du modèle.
- **E07-REQ-02 — Repli JSON :** IF le modèle n'a pas de function-calling natif, THEN le repli JSON contraint deux passes shall s'appliquer.
- **E07-REQ-03 — « Passé » déterministe :** le verdict shall exiger 3/3 probes outil conformes au schéma ET les needles présents dans le résumé ; aucun juge LLM.
- **E07-REQ-04 — Geste explicite :** WHEN le bouton « Évaluer le modèle » n'est pas actionné, THEN aucune évaluation shall consommer de tokens (INV-1).
- **E07-REQ-05 — Verdict persisté :** WHEN l'évaluation se termine, THEN le verdict shall être écrasé dans `_bmad-output/gate-capacite/<modele-slug>.json` (INV-3).
- **E07-REQ-06 — Carte aux Réglages :** WHEN la carte gate s'affiche, THEN elle shall montrer Conforme (vert), Non conforme (rouge) ou Jamais testé (FAINT) au vocabulaire des dots figé (INV-2).

## Story Coverage Matrix

| Story | Chunky Vertical Slice | Requirements Covered | Binding Invariants | OKRs Moved |
| --- | --- | --- | --- | --- |
| **S1** | Évaluation rejouable : corpus, chemins natif/repli, critères déterministes, verdict persisté | E07-REQ-01, E07-REQ-02, E07-REQ-03, E07-REQ-05 | INV-1, INV-3 | — |
| **S2** | Verdict affiché aux Réglages derrière le geste explicite | E07-REQ-04, E07-REQ-06 | INV-1, INV-2 | — |

## Done when

- [x] Corpus fixtures présents (probes outil + doc ≥ 32k avec needles) et évaluation rejouable contre le LM Studio réel de Gilles. Passé : commit 5c9adca (S1) — corpus `bmad-engine/tests/fixtures/gate-capacite/` (3 probes outil, doc ~40k tokens à needles profonds) ; run réel sur le LM Studio de Gilles, verdict `_bmad-output/gate-capacite/qwen4-35b-a3b.json` chemin « natif » ; re-run = écrasement propre (INV-3), dernier run frais 1a7b42f du 2026-12-22 14:43.
- [x] Critères déterministes appliqués : 3/3 probes outil conformes au schéma + needles présents dans le résumé ; chemin natif ou JSON deux passes selon ce que le modèle prend. Passé : verdict JSON tests outil✓ + long-contexte✓, aucun juge LLM ; chemin natif prouvé sur le modèle réel, repli JSON deux passes testé stub (curl « constrained decoding » consigné en Implementation Notes du plan S1, grammar: true).
- [x] Verdict persisté dans `_bmad-output/gate-capacite/<modele-slug>.json` et affiché dans les Réglages au vocabulaire des dots (Conforme / Non conforme / Jamais testé) derrière le bouton explicite « Évaluer le modèle ». Passé : fichier persisté écrasé à chaque évaluation (INV-3) ; carte S2 commit 6c2b3b0 — bouton unique seul geste consommant des tokens (INV-1 prouvée par log-run-1-inv1-silencieux.txt : zéro POST sans clic), captures 01–04.
- [x] Un modèle non évalué ou non conforme est signalé, jamais utilisé comme si de rien n'était (règle produit du doc). Passé : FAINT « Jamais testé » par défaut (capture 01), rouge « Non conforme » (capture 02), mapping strict INV-2 sans quatrième état ; le correctif P1 de la revue thorough teste la branche d'écriture échouée — aucun vert transitoire sur un verdict non persisté.
- [x] Revue visuelle selon la règle du repo (`AGENTS.md`, 2026-12-17) : carte gate dans les trois états, captures dans le plan. Passé : evidence-e07-req04-06-carte-gate — 8 captures (trois états de la carte, test en cours pulsé, non-régression ping, relecture au redémarrage, phrase d'explication 07) + NOTES.md + logs, consignés au plan de la story 2.2.

## Boundaries

- Non-goal : probes vision / multimodal (AD-8 différé au-delà de P3) ; évaluation automatique ou périodique (INV-1) ; surface de latence ou promesse de débit (mesure P6) ; outil shell ou MCP (P4/P5).
- Touch point: crate `bmad-engine` client d'E06 (`tour_unique`) — consommé par ce epic pour envoyer les prompts d'évaluation ; décision Sofia 2026-12-21 consignée dans le arch-epic.
- Touch point: écran Réglages (onglet Serveur d'inférence, contrat figé Sally) — la carte gate s'y ajoute au vocabulaire des dots existant ; micro-passe Sally possible, non bloquant.

## References

- [parent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/initiative-engine-text-chat.md, section Outcome]
- [arch-epic — arch-epic-chat-moteur-texte.md, sections « AI and probabilistic boundaries » (contrat du gate) + AD-7]
- [solution-design — _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md, sections Contrôle capacité des modèles locaux + Risque « Tool-calling peu fiable »]
- [ux figé — _bmad-output/solution-design-bmastudio-cockpit/sally-brief-connexion-inference.md (vocabulaire des dots réutilisé tel quel pour la carte gate)]

## Notes

- Decision: 2026-12-21 — contrat du gate hébergé dans le doc arch-epic d'E06 (Winston) plutôt qu'un run séparé : une seule source de vérité pour client + gate ; ce epic le référence en companion.
- Decision: 2026-12-21 — critères déterministes validés Gilles (AD-7) : 3/3 probes + needles, pas de juge LLM ; geste explicite pour l'évaluation (INV-1) ; verdict persisté écrasé à chaque passage.
- Decision: 2026-12-22 — open question « constrained decoding » résolue au build S1 : curl réel vers le LM Studio de Gilles consigné en Implementation Notes du plan (grammar: true, schéma honoré) ; le chemin natif suffit au verdict, le repli JSON deux passes existe et est testé stub.
- Decision: 2026-12-22 — open question « microcopy de la carte » résolue à S2 : la carte réutilise le vocabulaire des dots figé de sally-brief sans aucun token ni couleur inventés (revue intent-alignment) ; une phrase d'explication factuelle a été ajoutée à la demande post-build de Gilles (commit f595cef, capture 07) — micro-passe Sally non nécessaire, disponible si Gilles le demande.
- Decision: 2026-12-21 — raffinage sans prd-epic : le contrat du gate est réglé par le arch-epic-chat-moteur-texte (corpus, chemins, critères déterministes, persistance, carte aux Réglages — AD-7 validé Gilles) et le vocabulaire des dots figé de Sally ; E07-REQ-01..06 mintés ici au raffinage ; découpe 2 stories au choix de Sofia (S1 harnais ∥ S2 carte), à valider Gilles.
- Clôture vérifiée par Sofia le 2026-12-22 contre les preuves d'implémentation, confirmation utilisateur (« Tu peux clôturer la E07 je pense aussi », Gilles) : E07-REQ-01..06 livrés — S1 harnais (commit 5c9adca : client appel-unique `tour_unique`, corpus fixtures versionné, critères déterministes sans juge LLM, verdict écrasé INV-3, binaire explicite config app en défaut INV-1) et S2 carte (commits 6c2b3b0 + f595cef : trois états au vocabulaire figé mapping strict INV-2, geste explicite unique INV-1 prouvé par log silencieux, phrase d'explication sur demande Gilles post-build). Revue thorough 4 lentilles Bionic indépendantes (3 findings patchés dont le test de la branche d'écriture anti faux-vert, 1 différé pré-existant tracé au deferred-work.md, 17 rejetés sur réfutation), 190 tests verts, 0 warning ; preuves visuelles evidence-e07-req04-06-carte-gate (8 captures + NOTES.md + logs). INV-3 prouvée par le run réel frais de Gilles de 14:43 (1a7b42f). Les deux open questions du epic sont closes (Decisions ci-dessus). Conséquence : les 4 stories de l'initiative-engine-text-chat sont done — l'initiative est prêt à être clôturée. Rétro de l'epic non lancée — proposition bmad-retrospective valable si Gilles le demande.