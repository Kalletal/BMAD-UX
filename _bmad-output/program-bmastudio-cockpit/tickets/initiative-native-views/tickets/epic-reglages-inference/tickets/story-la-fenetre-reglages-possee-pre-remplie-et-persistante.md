---
id: 1
type: story
title: "La fenêtre Réglages posée au contrat et persistante"
parent: epic-reglages-inference
covers: [E05-REQ-01, E05-REQ-02, E05-REQ-06, E05-REQ-07]
invariants: []
context: [_bmad-output/solution-design-bmastudio-cockpit/sally-brief-connexion-inference.md, _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md]
after: ["epic-cockpit-vivant-nav"]
refined: true
hitl: false
risk: low
---

# La fenêtre Réglages posée au contrat et persistante

## Description

Le contenant de la configuration, sans aucun réseau : l'icône Réglages ancrée en bas du rail ouvre une fenêtre flottante au-dessus du cockpit (jamais une page ; Esc referme la couche du dessus), l'onglet « Serveur d'inférence » affiche les champs pré-remplis du contrat Sally figé, le bandeau bas « Recherche web des agents » est posé avec son switch éteint et inerte jusqu'au P5, et URL/clé/timeout survivent au redémarrage — sans jamais écrire dans `_bmad/`.

## Requirements

- **E05-REQ-01 — Fenêtre flottante Réglages :** WHEN l'icône Réglages du rail est actionnée, THEN une fenêtre flottante s'ouvre au-dessus du cockpit (jamais une page) ; Esc referme la couche du dessus.
- **E05-REQ-02 — Onglet Serveur d'inférence au contrat figé :** WHEN l'onglet s'affiche, THEN les champs sont pré-remplis selon le contrat Sally : URL `http://localhost:1234/v1`, clé optionnelle, timeout 30 s.
- **E05-REQ-06 — Bandeau SearXNG posé mais inerte :** WHEN la fenêtre Réglages s'affiche, THEN le bandeau bas « Recherche web des agents » est présent avec son switch éteint et sans effet jusqu'au P5.
- **E05-REQ-07 — Config persistée :** IF l'app redémarre, THEN URL/clé/timeout survivent ; aucune écriture dans `_bmad/` à aucun moment de ce flux.

## Invariants & Boundaries

- Invariant propre au contrat Sally : le bouton « Tester la connexion » et ses états sont hors périmètre de cette story (S2) — l'onglet pose les champs, pas encore le ping.
- Must not change : contrat FIGÉ ne pas rouvrir ; onglet « Serveurs MCP» posé vide au maximum (P5) ; aucun appel réseau dans ce slice ; clé en trousseau OS si disponible sinon fichier config documenté (Assumption epic).

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| [E05-REQ-01] | Clic sur l'icône Réglages du rail ; puis Esc | Fenêtre flottante au-dessus du cockpit (catalogue visible dessous, jamais remplacé) ; Esc referme la couche du dessus — pile E03 réutilisée | Démo build réel + captures ouverture/fermeture (AGENTS.md) |
| [E05-REQ-02] | Ouverture de l'onglet « Serveur d'inférence » à premier lancement | Champs pré-remplis : URL `http://localhost:1234/v1`, clé vide optionnelle, timeout 30 s — conformes au contrat figé au pixel/wording près | Démo build réel + comparaison contractuelle (AGENTS.md) |
| [E05-REQ-06] | Fenêtre affichée ; bascule du switch SearXNG | Bandeau « Recherche web des agents » présent, switch éteint par défaut ; aucun effet observable à aucune interaction avec lui (inerte jusqu'au P5) | Démo build réel + capture bandeau (AGENTS.md) |
| [E05-REQ-07] | Modifier URL/clé/timeout, fermer l'app, relancer | Les trois valeurs reviennent intactes ; vérification disco : aucune écriture sous `_bmad/` pendant tout le cycle | Démo build réel + check disque avant/après redémarrage |

Verify: poser et reprendre l'app en conservant sa config, fenêtre flottante fidèle au contrat figé, bandeau inerte — captures des états consignées dans le plan (`AGENTS.md`).

## References

- parent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-native-views/tickets/epic-reglages-inference/epic-reglages-inference.md, section Requirements
- contract FIGÉ — _bmad-output/solution-design-bmastudio-cockpit/sally-brief-connexion-inference.md (pré-remplissage des champs et bandeau ; ne pas rouvrir)
- ux-system — _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md, section Réglages → Serveur d'inférence

## Notes

- Decision: 2026-12-19 — raffinée au complet dans la session PO ; découpe S1/S2 approuvé Gilles (S1 pose, S2 branche le seul appel réseau).