---
id: 2
type: story
title: "Le verdict aux Réglages, jamais une configuration silencieusement inapte"
parent: epic-gate-capacite-modele
covers: [E07-REQ-04, E07-REQ-06]
invariants: [INV-1, INV-2]
context:
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/arch-epic-chat-moteur-texte/arch-epic-chat-moteur-texte.md
  - _bmad-output/solution-design-bmastudio-cockpit/sally-brief-connexion-inference.md
  - _bmad-output/prototypes/bmad-studio/DESIGN.md
after: [1]
refined: true
hitl: false
risk: low
---

# Le verdict aux Réglages, jamais une configuration silencieusement inapte

## Description

La carte gate posée dans l'onglet « Serveur d'inférence » au vocabulaire des dots figé : Conforme (vert), Non conforme (rouge), Jamais testé (FAINT), avec le bouton unique « Évaluer le modèle » — le seul geste qui consomme des tokens. Gilles sait en un coup d'œil si son modèle peut tenir un skill BMAD ; un modèle non évalué ou non conforme est signalé, jamais utilisé comme si de rien n'était.

## Requirements

- **E07-REQ-04 — Geste explicite :** WHEN le bouton « Évaluer le modèle » est actionné, THEN l'évaluation shall se lancer ; jamais automatiquement ni périodiquement (INV-1).
- **E07-REQ-04 — Bouton pendant l'évaluation :** WHEN l'évaluation tourne, THEN le bouton shall se désactiver avec l'accent pulsé « Test en cours » au vocabulaire figé.
- **E07-REQ-06 — Trois états uniques :** WHEN la carte s'affiche, THEN elle shall porter vert « Conforme », rouge « Non conforme » ou FAINT « Jamais testé » — aucun quatrième état.
- **E07-REQ-06 — Jamais testé par défaut :** IF aucun verdict n'existe au fichier du modèle, THEN la carte shall porter FAINT « Jamais testé » (INV-2).
- **E07-REQ-06 — Vocabulaire figé réutilisé :** la carte shall réutiliser les dots et le wording chaud de sally-brief sans inventer de token ni de couleur.
- **INV-2 — Signaler, jamais masquer :** IF un modèle n'est pas évalué ou est non conforme, THEN la carte shall le signaler — jamais affiché comme si de rien n'était.

## Invariants & Boundaries

- Binding invariants : `INV-1` (aucun appel modèle hors geste), `INV-2` (« Conforme » = verdict présent ; jamais de faux vert).
- Must not change : contrat FIGÉ Réglages — ping, trois états serveur, liste vérifiée et persistance hérités sans régression ; la carte s'ajoute à l'onglet existant, ne le remplace pas ; microcopy alignée sur le vocabulaire existant (micro-passe Sally non bloquant).

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| [E07-REQ-06] | Aucun verdict au fichier / verdict conforme / non conforme (stubs) | Carte FAINT « Jamais testé » / vert « Conforme » / rouge « Non conforme » — trois captures distinctes | Démo build réel ×3 + revue visuelle AGENTS.md |
| [E07-REQ-04] | Clic « Évaluer le modèle » contre LM Studio réel | Accent pulsé + bouton désactivé pendant l'évaluation ; verdict affiché au terme ; zéro autre appel modèle | Démo build réel + logs reqwest (INV-1) |
| [INV-2] | Modèle chargé sans jamais d'évaluation | « Jamais testé » FAINT visible dans l'onglet ; aucun vert possible | Démo build réel + capture |
| [régression] | Ping et trois états serveur existants | inchangés (Test en cours / Connecté / Injoignable + Réessayer) | Démo build réel (non-régression 3.1/3.2) |

Verify: ouvrir Réglages sans jamais d'évaluation → « Jamais testé » ; cliquer « Évaluer le modèle » contre le LM Studio réel → verdict Conforme ou Non conforme affiché au vocabulaire figé ; captures des trois états dans le plan (AGENTS.md).

## References

- parent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-gate-capacite-modele/epic-gate-capacite-modele.md, section Requirements
- arch-epic — arch-epic-chat-moteur-texte.md, AD-7 (carte aux Réglages + geste explicite)
- contract FIGÉ — _bmad-output/solution-design-bmastudio-cockpit/sally-brief-connexion-inference.md (vocabulaire des dots, wording chaud par cas)
- design — _bmad-output/prototypes/bmad-studio/DESIGN.md (vert = done, dots `status-presence-dot`, accent pulsé = travail vivant) ; code vivant : bmad-ui/src/reglages.rs (onglet + dots existants)

## Notes

- Decision: 2026-12-21 — raffinée au complet dans la session PO ; `after = [1]` : la carte lit le verdict que le harnais produit.
- Open question: microcopy de la carte dans l'onglet figé — micro-passe Sally non bloquant (vocabulaire dots existant réutilisable tel quel).