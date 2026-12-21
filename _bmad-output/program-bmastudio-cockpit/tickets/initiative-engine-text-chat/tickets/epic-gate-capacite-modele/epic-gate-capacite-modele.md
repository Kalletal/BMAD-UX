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

- [ ] Corpus fixtures présents (probes outil + doc ≥ 32k avec needles) et évaluation rejouable contre le LM Studio réel de Gilles.
- [ ] Critères déterministes appliqués : 3/3 probes outil conformes au schéma + needles présents dans le résumé ; chemin natif ou JSON deux passes selon ce que le modèle prend.
- [ ] Verdict persisté dans `_bmad-output/gate-capacite/<modele-slug>.json` et affiché dans les Réglages au vocabulaire des dots (Conforme / Non conforme / Jamais testé) derrière le bouton explicite « Évaluer le modèle ».
- [ ] Un modèle non évalué ou non conforme est signalé, jamais utilisé comme si de rien n'était (règle produit du doc).
- [ ] Revue visuelle selon la règle du repo (`AGENTS.md`, 2026-12-17) : carte gate dans les trois états, captures dans le plan.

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
- Open question: constrained decoding (grammaire) du LM Studio pour le repli JSON du gate — à vérifier au build (Winston/Amelia) ; le design survit en chemin natif seul.
- Open question: microcopy de la carte gate dans l'onglet Réglages figé — micro-passe Sally non bloquant (vocabulaire dots existant réutilisable).
- Decision: 2026-12-21 — raffinage sans prd-epic : le contrat du gate est réglé par le arch-epic-chat-moteur-texte (corpus, chemins, critères déterministes, persistance, carte aux Réglages — AD-7 validé Gilles) et le vocabulaire des dots figé de Sally ; E07-REQ-01..06 mintés ici au raffinage ; découpe 2 stories au choix de Sofia (S1 harnais ∥ S2 carte), à valider Gilles.