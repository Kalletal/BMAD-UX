---
id: 1
type: story
title: "Une évaluation rejouable qui prouve le modèle"
parent: epic-gate-capacite-modele
covers: [E07-REQ-01, E07-REQ-02, E07-REQ-03, E07-REQ-05]
invariants: [INV-1, INV-3]
context:
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/arch-epic-chat-moteur-texte/arch-epic-chat-moteur-texte.md
  - _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md
after: []
refined: true
hitl: false
risk: medium
---

# Une évaluation rejouable qui prouve le modèle

## Description

Le harnais du gate capacité : un corpus fixtures rejouable (probes outil + doc ~40k tokens à needles), envoyé au modèle configuré via le client `tour_unique` d'E06 — sans session ni chat. Le chemin évalué est celui que le modèle prend (natif ou repli JSON contraint deux passes) ; le verdict « passé » est déterministe, sans juge LLM, et vit en JSON clair sur disque.

## Requirements

- **E07-REQ-01 — Corpus rejouable :** WHEN l'évaluation est lancée, THEN le harnais shall lire le corpus fixtures : probes outil + doc ~40k tokens avec needles enfouis.
- **E07-REQ-01 — Corpus versionné :** le corpus shall vivre sous `bmad-engine/tests/fixtures/`, versionné avec les tests de régression.
- **E07-REQ-02 — Chemin natif :** WHEN un probe avec `tools` renvoie des `tool_calls`, THEN le harnais shall évaluer le chemin natif du modèle.
- **E07-REQ-02 — Repli JSON deux passes :** IF le modèle n'a pas de function-calling natif, THEN le harnais shall appliquer le repli JSON contraint deux passes.
- **E07-REQ-03 — Critère outil déterministe :** le verdict shall exiger 3/3 probes avec JSON valide, nom de fonction correct et args conformes au schéma.
- **E07-REQ-03 — Critère long-contexte :** le verdict shall exiger les needles présents dans le résumé (match de chaînes) et un doc ≥ 32k tokens.
- **E07-REQ-05 — Verdict en clair :** WHEN l'évaluation se termine, THEN le verdict shall être écrit sous `_bmad-output/gate-capacite/<modele-slug>.json` (INV-3).
- **E07-REQ-05 — Dernier verdict fait foi :** le fichier shall être écrasé à chaque évaluation ; aucun historique interne n'est tenu.
- **INV-1 — Pas d'évaluation automatique :** WHEN aucune action explicite n'a lieu, THEN le harnais shall émettre aucun appel modèle.

## Invariants & Boundaries

- Binding invariants : `INV-1` (l'évaluation consomme des tokens → jamais hors geste explicite), `INV-3` (verdict en clair sur disque, zéro store interne).
- Must not change : la surface chat et le transport d'E06 (le harnais consomme `tour_unique`, ne le modifie pas) ; la surface Réglages (la carte est portée par S2) ; les probes restent hors whitelist d'outils moteur (texte seul, P3).

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| [E07-REQ-01] | Évaluation lancée sur fixtures | Probes outil + doc needles envoyés ; corpus versionné dans `bmad-engine/tests/fixtures/` | Tests automatisés sur corpus |
| [E07-REQ-02] | Modèle réel LM Studio avec tool_calls natif / stub sans `tool_calls` | Chemin natif évalué / repli JSON deux passes exercé, tracé au verdict (`chemin: "natif" \| "json-2-passes"`) | Démo build réel + stub serveur |
| [E07-REQ-03] | Réponses du modèle sur les probes | 3/3 probes conformes exigées ; needles matchés par chaînes ; aucun juge LLM dans le code | Tests automatisés (fixtures dorées) |
| [E07-REQ-05] | Évaluation terminée | `_bmad-output/gate-capacite/<modele-slug>.json` écrit et écrasé au passage suivant : `{modele, date, chemin, tests[], verdict}` | `cat` du fichier + re-run |
| [INV-1] | App lancée sans bouton actionné | Zéro appel modèle émis par le harnais | Logs reqwest |

Verify: lancer l'évaluation contre le LM Studio réel de Gilles et lire le verdict JSON inspectable ; forcer un serveur stub sans `tool_calls` et voir le repli deux passes tracé au verdict ; re-run = écrasement propre.

## References

- parent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-gate-capacite-modele/epic-gate-capacite-modele.md, section Requirements
- arch-epic — arch-epic-chat-moteur-texte.md, section « AI and probabilistic boundaries » (contrat du gate : corpus, chemins, critères, persistance) + AD-7 ; client `tour_unique` (section « Surface client réutilisée par le gate »)
- solution-design — _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md, sections Contrôle capacité + Risque « Tool-calling peu fiable selon le modèle local »

## Notes

- Decision: 2026-12-21 — raffinée au complet dans la session PO ; contrat AD-7 replié verbatim du arch-epic ; après S2 : la carte lit le verdict produit ici.
- Open question: constrained decoding (grammaire) du LM Studio pour le repli JSON — à vérifier au build (Winston/Amelia) ; le design survit en chemin natif seul.