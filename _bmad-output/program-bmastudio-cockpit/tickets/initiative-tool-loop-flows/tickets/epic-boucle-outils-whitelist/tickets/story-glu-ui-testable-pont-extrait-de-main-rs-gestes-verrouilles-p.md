---
id: 2
type: story
title: "Glu UI testable : pont extrait de main.rs, gestes verrouillés par tests, rescan frais"
parent: epic-boucle-outils-whitelist
covers: [E08-REQ-25, E08-REQ-26]
invariants: [INV-1, INV-2]
context: [bmad-ui/src/main.rs, bmad-ui/src/rail.rs, bmad-ui/src/chat.rs, _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/EXPERIENCE.md, _bmad-output/prototypes/bmad-studio/DESIGN.md, _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/mockups/captures/approbation-attente.png, _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/mockups/captures/approbation-update-state.png, _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/mockups/captures/approbation-refus.png]
after: []
refined: true
hitl: false
risk: medium
---

# Glu UI testable : pont extrait de main.rs, gestes verrouillés par tests, rescan frais

## Description

La glu moteur↔UI quitte `main.rs` pour un module testable à canaux injectables : chaque geste produit exactement la commande attendue, verrouillé par des tests de call sites. Le rescan Sessions couvre annulation et erreur (AI-6 fondu, routage AD-19 acté) ; ce pont testé accueillera ensuite le geste d'approbation destructrice (S4).

## Requirements

- **E08-REQ-25 — Pont extrait :** la glu moteur↔UI shall vivre extraite de `main.rs` en module testable à canaux injectables.
- **E08-REQ-25 — Envoyer une fois :** WHEN « Envoyer » est actionné, THEN le pont shall pousser la bulle utilisateur exactement une fois et émettre `Envoyer`.
- **E08-REQ-25 — Réessayer sans bulle :** WHEN « Réessayer » est actionné, THEN le pont shall ne pousser aucune seconde bulle utilisateur.
- **E08-REQ-25 — Annuler à l'arrêt :** WHEN « Annuler » est actionné, THEN le pont shall passer le chat en `Phase::ArretEnCours`.
- **E08-REQ-25 — Bras verrouillés :** IF un bras de call site est retiré ou inversé, THEN la suite de tests shall échouer — la suite verte ne masque aucune régression.
- **E08-REQ-25 — Claims gardés :** WHEN un commentaire de garantie est écrit, THEN il shall citer le test qui le garde ou être reformulé.
- **E08-REQ-26 — Rescan sur annulation et erreur :** WHEN un événement `TourAnnule` ou `TourErreur` arrive, THEN le prédicat de rescan shall demander le rescanner de Sessions.
- **E08-REQ-26 — Comptes frais :** WHEN Sessions est rescanné, THEN les comptes affichés shall inclure les lignes partielles et d'erreur écrites au ledger.

## Invariants & Boundaries

- Binding invariants : `INV-1` — Zéro token (aucune commande moteur ne part sans geste) ; `INV-2` — Jamais de faux vert (mapping vivacité = handle moteur ouverte).
- Must not change : contrat chat E06 (règle d'or, wordings figés, géométrie 720 × min(600, 84 vh)) ; pile Esc E03 gelée ; comportement rescan existant `TourFini`/`SessionCreee` ; garde `_ => {}` de `chat::appliquer` sur événements inconnus.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| [E08-REQ-25] | « Envoyer » avec canaux injectables | Bulle utilisateur poussée exactement une fois + commande `Envoyer` émise | Test de call site (pont) |
| [E08-REQ-25] | « Réessayer » puis « Annuler » | Zéro bulle poussée à Réessayer ; chat en `Phase::ArretEnCours` | Test de call site |
| [E08-REQ-25] | Bras de call site retiré ou inversé | Suite rouge — la régression de dispatch devient visible | Test négatif (mutation du call site) |
| [E08-REQ-25] | Revue des commentaires de garantie | Chaque claim cite le test qui le garde, ou est reformulé | Revue de code |
| [E08-REQ-26] | Événements `TourAnnule` / `TourErreur` | `predicat_rescan` exige le rescan ; assertion de fraîcheur (comptes non périmés) | Test de fonction pure |
| [INV-2] | Mapping vivacité d'événements | Vivacité = handle moteur ouverte, jamais déviée | Test de fonction pure |

Verify: `cargo test -p bmad-ui` — suite du pont verte ; retirer un bras la rend rouge (preuve négative) ; comportement observable de l'app inchangé (matrice E06 remain green).

## References

- parent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-boucle-outils-whitelist/epic-boucle-outils-whitelist.md, section Requirements (E08-REQ-25, E08-REQ-26)
- architecture — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-boucle-outils-whitelist/arch-epic-boucle-outils-whitelist/arch-epic-boucle-outils-whitelist.md (AD-19 — glu extraite en `bmad-ui/src/pont.rs`, claims gardés par tests)
- retro — _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/epic-chat-streaming-fenetre-retrospective.md (AI-9, AI-6/VF-9, VF-1/VF-2, AGG-7)
- design — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/EXPERIENCE.md#activite-des-outils--arbitrage-watch-seul (V6 [ADOPTED] — le pont consomme les événements, le chat reste muet)
- design — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/EXPERIENCE.md#approbation-destructrice--surface-du-geste (V8 [ADOPTED] — le geste d'approbation atterrit dans ce pont en S4 ; wordings et état en attente y sont figés)
- design — _bmad-output/prototypes/bmad-studio/DESIGN.md (tokens hérités en lecture seule — aucun nouveau token)
- mockup — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/mockups/captures/approbation-attente.png, approbation-update-state.png, approbation-refus.png (états V8 que le pont accueillera — attente, branche `update_state`, refus nommé)