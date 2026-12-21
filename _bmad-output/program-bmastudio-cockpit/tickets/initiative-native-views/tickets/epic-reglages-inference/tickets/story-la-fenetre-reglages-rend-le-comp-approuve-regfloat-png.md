---
id: 3
type: story
title: "La fenêtre Réglages rend le comp approuvé regfloat.png"
parent: epic-reglages-inference
covers: [E05-REQ-08]
invariants: [INV-1, INV-2]
context: [_bmad-output/prototypes/bmad-studio-native/mockups/dashboard-native.html, _bmad-output/prototypes/bmad-studio-native/mockups/captures/regfloat.png, _bmad-output/solution-design-bmastudio-cockpit/sally-brief-connexion-inference.md, _bmad-output/prototypes/bmad-studio/DESIGN.md]
after: [2]
refined: true
hitl: false
risk: low
---

# La fenêtre Réglages rend le comp approuvé regfloat.png

## Description

La fenêtre construite (3.1/3.2) s'écarte du comp flottante approuvé : son layout s'était ancré sur les pages standalone obsolètes regl-ok/regl-err et héritait du chrome de S1 (finding daté 2026-12-21). Cette story refaçonne la surface de la fenêtre au comp approuvé — en-tête avec sous-titre et ✕, ligne web en tête, panneau explicatif droit, dropdown du modèle, timeout numérique, libellés entiers — sans toucher au comportement du ping (3.2) ni à la persistance (3.1).

## Requirements

- **E05-REQ-08 — En-tête au comp :** WHEN la fenêtre s'ouvre, THEN l'en-tête affiche le sous-titre du comp et le bouton ✕.
- **E05-REQ-08 — Ligne web en tête :** WHEN la fenêtre s'affiche, THEN la ligne « Recherche web des agents » est placée en tête, au-dessus des onglets.
- **E05-REQ-08 — Panneau explicatif droit :** WHEN l'onglet « Serveur d'inférence » s'affiche, THEN un panneau droit liste ce que fait le test puis les trois états.
- **E05-REQ-08 — Dropdown modèle :** WHEN le ping rend la liste vérifiée, THEN le choix du défaut se fait dans un dropdown au comp.
- **E05-REQ-08 — Timeout numérique :** WHEN l'onglet s'affiche, THEN le timeout rend une boîte numérique affichant la valeur configurée (30 par défaut) à droite de la ligne clé.
- **E05-REQ-08 — Libellés entiers :** WHEN l'onglet s'affiche, THEN les libellés de champs et placeholders rendent entiers, sans troncature.
- **E05-REQ-08 — Liste non vérifiée :** IF aucun ping réussi n'est là, THEN le défaut persisté s'affiche inerte, sans sélection possible.

## Invariants & Boundaries

- Binding invariants : `INV-1` (zéro token — le refaçonnage n'ajoute aucun appel réseau), `INV-2` (jamais de faux vert — les trois états restent à preuve après refonte).
- Must not change : contrat ping FIGÉ (bouton unique, wording par cas, Réessayer — 3.2) ; persistance URL/clé/timeout et zéro écriture dans `_bmad/` (3.1, E05-REQ-07) ; inertie du bandeau web jusqu'au P5 (E05-REQ-06) ; choix du modèle uniquement dans la liste vérifiée, zéro saisie libre (E05-REQ-05) ; Esc referme la couche du dessus (E05-REQ-01).

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| [E05-REQ-08] | Ouvrir la fenêtre (icône du rail) ; poser côte à côte le comp regfloat.png / dashboard-native.html?demo=regl | En-tête avec sous-titre « paramètre courant : … » et ✕ ; ligne « Recherche web des agents » en tête au-dessus des onglets ; panneau droit présent (« Ce que fait le test » + « Les trois états — pas un quatrième ») — capture | Démo build réel + capture côte à côte (AGENTS.md) |
| [E05-REQ-08] | Ping réussi (stub ou LM Studio) | Le modèle par défaut rend un dropdown au comp (ligne + chevron) ; options = exactement les modèles du ping ; sélection par clic dans le dropdown ; aucune saisie libre possible | Démo build réel + capture |
| [E05-REQ-08] | Affichage de l'onglet « Serveur d'inférence » | Timeout = boîte numérique compacte affichant la valeur configurée (30 au premier affichage), à droite de la ligne clé ; libellés « URL de base du serveur », « Clé API (optionnelle) », « Timeout (s) » et placeholders rendus entiers, sans troncature | Démo build réel + capture |
| [E05-REQ-06] | Bascule du switch web | Le flag bascule, aucun effet observable jusqu'au P5 — inertie héritée de 3.1 conservée | Démo build réel |
| [E05-REQ-04] | Trois scénarios ping après refonte | Les mêmes trois états + wording par cas + Réessayer que ceux validés en 3.2 (INV-2) | Démo build réel ×3 + captures |

Verify: ouvrir la fenêtre sur build réel et la poser côte à côte avec le comp approuvé regfloat.png (contrat dashboard-native.html?demo=regl) : chrome, ligne en tête, panneau droit, dropdown, timeout numérique, libellés entiers — captures consignées dans le plan (`AGENTS.md`) ; le ping reste honnête (INV-1/INV-2) et zéro saisie libre.

## References

- parent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-native-views/tickets/epic-reglages-inference/epic-reglages-inference.md, section Requirements
- comp approuvé — _bmad-output/prototypes/bmad-studio-native/mockups/captures/regfloat.png (capture) + _bmad-output/prototypes/bmad-studio-native/mockups/dashboard-native.html?demo=regl (contrat interactif)
- ux-system — _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md, section Réglages → Serveur d'inférence (fenêtre flottante ; contrat figé)
- design — _bmad-output/prototypes/bmad-studio/DESIGN.md (tokens visuels transplantsés : dots, accent, radius, typo)
- contract FIGÉ — _bmad-output/solution-design-bmastudio-cockpit/sally-brief-connexion-inference.md (champs, trois états — ne pas rouvrir)
- finding — _bmad-output/program-bmastudio-cockpit/evidence-e05-req03-04-05-ping-connexion/NOTES.md (écarts datés 2026-12-21)

## Notes

- Decision: 2026-12-21 — alignement sur `regfloat.png` tranché par Gilles ; story indépendante après clôture/commit de 3.2 (hors périmètre 3.2). after = [2].
- Source conflict: EXPERIENCE.md et le wording initial de E05-REQ-06 disaient « bandeau commun bas » ; le comp approuvé + la demande Gilles 2026-12-16 placent la ligne en tête ; la décision 2026-12-21 tranche la surface en faveur du comp (wording de E05-REQ-06 corrigé dans l'epic ; EXPERIENCE.md et mcp-settings-spec.md suivis le 2026-12-21, commit 0034ee4) — conflit clos de tous les côtés.
- Cause relevée (pour le builder) : le layout s'était ancré sur les pages standalone obsolètes regl-ok.png / regl-err.png et héritait du chrome de S1 ; le contrat approuvé est regfloat.png seul.