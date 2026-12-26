---
id: 8
type: bug
title: "Perte du texte composeur à travers une séquence Échap + clic hors panneau"
parent: none
covers: []
invariants: []
context:
  - bmad-ui/src/chat.rs
  - bmad-ui/src/main.rs
  - _bmad-output/evidence-e08-s5-pilote/README.md
after: []
assignee: ""
refined: true
hitl: false
risk: low
severity: P2
---

# Perte du texte composeur à travers une séquence Échap + clic hors panneau

## Description

Pendant la démo pilote E08 S5 (2026-12-23), le texte composé était perdu à travers une séquence Échap + clic hors panneau (capture `16`) : le focus composeur n'est pas conservé à travers ces gestes, et la stack revient au catalogue avec le texte disparu — il faut le ressaisir. Finding S5-F10 (observation démo/harnais), consigné à la démo. Perte UX réelle : un utilisateur qui compose un message, hésite (Échap / clic hors panneau), puis revient, perd ce qu'il avait écrit.

## Reproduction

1. Lancer l'app, ouvrir le panneau chat, saisir du texte au composeur (sans l'envoyer).
2. Presser Échap (referme le haut de pile, E03 gelé) puis cliquer hors du panneau (ferme le panneau).
3. Rouvrir : attendu, le texte composé est conservé (ou explicitement vidé) ; actuel : le texte est perdu, la stack est revenue au catalogue.
4. Preuve : capture `16-stack-vide-constat-clic-hors-panneau.png` du `_bmad-output/evidence-e08-s5-pilote/` (finding S5-F10) ; re-saisie après clic composeur (`16b`).

## Cause Hypothesis

L'état du composeur (texte + focus) n'est pas conservé à travers la fermeture de pile (Échap) et la fermeture du panneau (clic hors) — le widget est droppé sans sauvegarder le brouillon. Aucune prescription de correctif ici (préserver le brouillon vs confirmer explicitement = décision produit au raffinage).

## Acceptance Criteria

- **BUG-01 — Brouillon conservé :** WHEN un texte compose existe et que l'utilisateur referme la pile/panneau via Échap ou clic hors, THEN le composeur shall conserver le texte à la réouverture.
- **BUG-02 — Vidage délibéré inchangé :** WHEN le message est envoyé ou le brouillon délibérément effacé, THEN le comportement existant shall rester inchangé.
- **BUG-03 — Non-régression pile E03 :** WHEN Échap referme le haut de pile, THEN le comportement E03 gelé (ordre, focus) shall rester inchangé.
- **BUG-04 — Preuve :** l'implémenteur shall consigner captures avant/après + revue visuelle AGENTS.md (widget rendu — surface UI).

## References

- parent — none (standalone ; finding S5-F10 de la démo pilote E08 S5)
- evidence — _bmad-output/evidence-e08-s5-pilote/README.md, finding S5-F10 + captures 16/16b (2026-12-23)
- precedent — pile Esc E03 gelée ; composeur E06 (contrat multi-ligne)

## Notes

- Assumption : severity P2 — perte de texte réelle pour l'utilisateur (pas qu'un affichage), contournement existant (ressaisir) ; décision produit à trancher au raffinage (préserver le brouillon vs confirmer explicitement). Entrée backlog créée sur feu vert Gilles 2026-12-23 (fermeture E08).
## Triage sweep 2026-12-26 (mandat global Gilles — best-effort, sous clôture programme)

- Disposition : **defer** (ergonomie P2). Séquence Échap + clic hors panneau perd le texte composeur — même famille UX que R7/R8 (lot ergonomie candidat ci-dessus) ; perte de texte utilisateur = gravité réelle mais contour trivial (re-saisie) ; correctif proposé au lot UX.
