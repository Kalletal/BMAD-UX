---
id: 3
type: story
title: "Démo concurrence : Gilles lance deux sessions de front, annule l'une — dots et badge sur preuve"
parent: epic-gestionnaire-sessions-annulation
covers: [E09-REQ-13]
invariants: [INV-1, INV-2, INV-3]
context: [AGENTS.md, _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/EXPERIENCE.md]
after: [1, 2]
refined: true
hitl: true
risk: medium
---

# Démo concurrence : Gilles lance deux sessions de front, annule l'une — dots et badge sur preuve

## Description

La preuve vue live, sur la machinerie concurrence (S1) et le panneau honnête à N (S2) livrés : Gilles lance deux skills (ou conversations) de front depuis la fenêtre et annule l'une pendant que l'autre tourne — chaque ligne dit la vérité sur son handle, le badge reste cohérent. Revue visuelle AGENTS.md : captures des dots multiples et de l'annulation croisée dans le plan du ticket.

## Requirements

- **E09-REQ-13 — Lancement de front :** WHEN Gilles lance deux sessions de front depuis la fenêtre, THEN chacune shall porter un tour d'outils E08.
- **E09-REQ-13 — Dots multiples sur preuve :** WHEN les deux sessions sont vivantes, THEN le panneau Sessions shall afficher un dot allumé par session — chacun sur la preuve de son handle.
- **E09-REQ-13 — Annulation acquittée :** WHEN Gilles annule l'une des deux sessions vivantes, THEN le moteur shall acquitter ce tour avec son partiel préservé.
- **E09-REQ-13 — L'autre continue :** IF une session est annulée, THEN l'autre session shall continuer de tourner — sans rupture de flux, sans ledger touché.
- **E09-REQ-13 — Badge cohérent :** WHEN les deux lignes sont affichées, THEN le badge Sessions shall rester cohérent avec les lignes vivantes — jamais en déviation du panneau.
- **E09-REQ-13 — Revue visuelle consignée :** WHEN la démo est menée, THEN Gilles shall consigner la revue visuelle AGENTS.md avec captures dans le plan du ticket.
- **INV-1 — Zéro token au repos :** IF aucune action explicite n'a été faite, THEN le moteur shall n'émettre aucun appel modèle ni aucun appel d'outil.
- **INV-2 — Preuve réelle :** chaque dot affiché shall reposer sur un handle moteur ouverte — sinon FAINT, jamais deviné.
- **INV-3 — Ledgers séparés :** les deux sessions de la démo shall écrire leur ledger JSONL propre sous `_bmad-output/chat/` — aucun fichier partagé.

## Invariants & Boundaries

- Binding invariants : `INV-1` — Zéro token ; `INV-2` — Jamais de faux vert ; `INV-3` — le filesystem est la base de données.
- Must not change : états E06 K0–K4 et wordings figés (« Réponse interrompue à ta demande. ») ; V6 inchangé — chat muet sur les outils, la preuve reste dot + fraîcheur + watch ; pas de vues parallèles ni annulation groupée (P6 / INIT-06) ; débit jamais promis en P4 (gate P6).

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| [E09-REQ-13] | Gilles lance deux sessions de front (build réel) | Deux lignes vivantes — dots pulsés sur preuve de handle chacun | Démo build réel + captures datées (AGENTS.md) |
| [E09-REQ-13] | « ■ Arrêter » sur une session pendant que l'autre streame | L'annulée acquitte avec partiel (K3a) ; l'autre continue sans rupture | Démo build réel + captures avant/après |
| [E09-REQ-13] | Badge Sessions pendant la démo | Badge cohérent avec les lignes vivantes — aucune déviation | Revue visuelle AGENTS.md |
| [INV-1] | Boot et navigation avant tout geste | Zéro requête modèle, zéro ledger nouveau | Inspection ledger + logs |
| [INV-3] | Relecture des ledgers après la démo | Deux fichiers JSONL distincts sous `_bmad-output/chat/` | Relecture ledger (`cat` + jq) |

Verify: Gilles mène la démo depuis la fenêtre — captures avant/pendant/après dans le plan du ticket (AGENTS.md) ; tout écart visuel consigné comme finding daté et localisé, jamais omis en silence.

## References

- parent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-gestionnaire-sessions-annulation/epic-gestionnaire-sessions-annulation.md, section Requirements (E09-REQ-13) + Done when
- contract — _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md (section Rollout and risks, P4 : « gestionnaire multi-sessions avec annulation » ; Annexe A P6 : débit mesuré au gate P6, jamais promis en P4)
- design — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/EXPERIENCE.md#activite-des-outils--arbitrage-watch-seul (V6 [ADOPTED] — watch seul : dots + fraîcheur, rien d'ajouté en surface)
- précédent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/epic-chat-streaming-fenetre.md (E06 : dot = handle moteur ouverte, relâchement honnête Q1a ; revue visuelle avec captures dans le plan)

## Notes

- Assumption: les deux sessions de la démo (skills ou conversations) sont choisies par Gilles au moment du geste — la story contracte le comportement, pas un nom ; portée au memlog de l'épopée, à confirmer avant la démo.