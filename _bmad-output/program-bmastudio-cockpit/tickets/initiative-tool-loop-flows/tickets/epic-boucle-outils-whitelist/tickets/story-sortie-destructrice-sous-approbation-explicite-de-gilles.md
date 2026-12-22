---
id: 4
type: story
title: "Sortie destructrice sous approbation explicite de Gilles"
parent: epic-boucle-outils-whitelist
covers: [E08-REQ-14, E08-REQ-15, E08-REQ-16, E08-REQ-17, E08-REQ-18]
invariants: [INV-1, INV-2, INV-3]
context: [bmad-ui/src/chat.rs, bmad-ui/src/main.rs, bmad-engine/src/lib.rs, _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/EXPERIENCE.md, _bmad-output/prototypes/bmad-studio/DESIGN.md, _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/mockups/captures/approbation-attente.png, _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/mockups/captures/approbation-update-state.png, _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/mockups/captures/approbation-refus.png]
after: [2, 3]
refined: true
hitl: false
risk: medium
---

# Sortie destructrice sous approbation explicite de Gilles

## Description

Écraser un artefact existant ou muter le board suspend le tour : Gilles approuve ou refuse par un geste explicite — le refus revient au modèle comme résultat typé, la boucle (S3) continue sous les mêmes bornes, et le geste atterrit dans la glu testée (S2). L'attente est annulable sans minuteur ; `update_state` mute le ticket tree via `tickets.py mark` médiatisé par le moteur. Le pilote (S5) démontrera ce geste en conditions réelles.

## Requirements

- **E08-REQ-14 — Suspension sur cible existante :** WHEN `write_artifact` vise une cible existante, THEN le moteur shall suspendre le tour et attendre la décision explicite de Gilles.
- **E08-REQ-14 — Suspension sur `update_state` :** WHEN `update_state` est appelé, THEN le moteur shall suspendre le tour et attendre la décision explicite de Gilles.
- **E08-REQ-14 — Bandeau unique :** WHEN `ApprobationRequise` arrive, THEN le chat shall afficher un bandeau entre le fil et le composer — ni bulle, ni modal, aucune couche nouvelle.
- **E08-REQ-14 — Payload rendu tel quel :** WHEN le bandeau s'affiche, THEN l'UI shall rendre `nom`, `cible` et `resume` tels qu'émis — jamais reformulés.
- **E08-REQ-14 — Un seul bandeau par session :** WHEN une seconde approbation pendante arriverait, THEN le bandeau shall remplacer son contenu — jamais s'empiler.
- **E08-REQ-14 — Wording V8 figé :** l'UI shall rendre les wordings figés de la section V8 — titre, boutons nommés, ligne d'honnêteté.
- **E08-REQ-14 — Pas d'action accidentelle :** l'UI shall exposer aucun raccourci global vers « Approuver » — la décision reste un geste délibéré.
- **E08-REQ-15 — Refus rendu au modèle :** WHEN Gilles refuse, THEN le moteur shall rendre au modèle un résultat typé « refusé par l'utilisateur ».
- **E08-REQ-15 — Tour repris sous bornes :** WHEN le refus est rendu, THEN le moteur shall reprendre le tour sous les mêmes bornes et l'annulation.
- **E08-REQ-15 — Refus nommé en surface :** WHEN le refus est émis, THEN le fil shall afficher la ligne FAINT nommée de la section V8 — jamais rouge.
- **E08-REQ-16 — Attente annulable :** WHEN l'attente d'approbation est annulée, THEN le moteur shall acquitter le tour avec son partiel — la règle d'or tient.
- **E08-REQ-16 — Aucun minuteur :** le moteur shall poser aucun minuteur automatique sur l'attente d'approbation — l'annulation est la seule sortie.
- **E08-REQ-17 — `update_state` médiatisé :** le moteur shall médiatiser `update_state` via `tickets.py mark` plus approbation explicite — interprétation AD-13 ratifiée.
- **E08-REQ-17 — Ledger en écriture engine seule :** le modèle shall jamais écrire directement le ledger de session — écriture engine seule (AD-4).
- **E08-REQ-18 — Non destructeur sans friction :** le moteur shall exécuter sans approbation lectures, scripts whitelistés et `write_artifact` sur fichier neuf.
- **INV-2 — Payload honnête :** IF un payload d'approbation est incomplet, THEN l'UI shall afficher une ligne honnête à la place du bandeau — jamais un bouton fabriqué.
- **INV-3 — Décision tracée :** le moteur shall tracer la décision d'approbation au ledger (`tool_result`) — registre sur disque, jamais en surface seule.

## Invariants & Boundaries

- Binding invariants : `INV-1` — Zéro token (l'approbation est le geste explicite qui autorise la destruction) ; `INV-2` — Jamais de faux vert (payload rendu tel quel, dot pulsé = handle ouverte) ; `INV-3` — Le filesystem est la base de données (décision tracée au ledger).
- Must not change : règle d'or E06 et wording K3a figé (« Réponse interrompue à ta demande. ») ; pile Esc E03 gelée — aucune couche nouvelle ; V6 inchangé (`OutilAppele`/`OutilTermine` restent ignorés par le chat) ; comportement gelé du composer pendant l'attente.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| [E08-REQ-14] | `write_artifact` sur cible existante | `ApprobationRequise` émis, tour suspendu (handle tenu, dot pulsé), bandeau V8 affiché | Test moteur + démo build réel |
| [E08-REQ-14] | `update_state` appelé | Suspension + bouton « Approuver la mise à jour » (branche capture dédiée) | Test moteur + capture |
| [E08-REQ-15] | Clic « Approuver l'écrasement » | Exécution de l'appel + `tool_result` ok tracé au ledger | Test moteur |
| [E08-REQ-15] | Clic « Refuser » | `refus_utilisateur` typé rendu au modèle, boucle reprend, ligne FAINT nommée dans le fil | Test moteur + démo build réel |
| [E08-REQ-16] | « ■ Arrêter » pendant l'attente | Acquit avec partiel (règle d'or, K3a mot pour mot) ; aucun minuteur n'a cou | Test moteur + capture |
| [E08-REQ-17] | `update_state` approuvé | Mutation du ticket tree via `tickets.py mark` uniquement ; ledger sessions intact côté modèle | Test moteur + relecture ledger |
| [E08-REQ-18] | Lecture, script whitelisté, `write_artifact` fichier neuf | Exécutés sans approbation — aucune friction ajoutée | Test moteur |
| [INV-2] | Payload d'approbation incomplet | Ligne honnête à la place du bandeau — jamais un bouton fabriqué | Test UI |
| [V8 surface] | Bandeau en attente, wordings, focus clavier | Conformité à la section V8 : bandeau fil/composer, wordings figés, pas d'auto-focus, pile Esc intacte | Revue visuelle AGENTS.md avec captures |

Verify: démo build réel — écraser un artefact existant depuis la fenêtre : bandeau V8 apparaît, approuver exécute et trace, refuser rend le refus typé et la boucle reprend, Annuler acquitte avec partiel ; captures dans le plan du ticket (AGENTS.md), wordings comparés mot pour mot à la section V8.

## References

- parent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-boucle-outils-whitelist/epic-boucle-outils-whitelist.md, section Requirements (E08-REQ-14..18)
- design — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/EXPERIENCE.md#approbation-destructrice--surface-du-geste (addendum V8 [ADOPTED] Gilles 2026-12-22 — bandeau entre fil et composer, wordings figés, attente sans minuteur, refus FAINT nommé, pile Esc intacte)
- design — _bmad-output/prototypes/bmad-studio/DESIGN.md (idioomes button-primary / fantôme, pas d'action destructive au clic nu)
- mockup — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/mockups/captures/approbation-attente.png (attente `write_artifact` écrasant), approbation-update-state.png (branche `update_state`), approbation-refus.png (refus → ligne nommée FAINT)
- architecture — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-boucle-outils-whitelist/arch-epic-boucle-outils-whitelist/arch-epic-boucle-outils-whitelist.md (AD-13 [ADOPTED] — mécanisme acté : suspension, `RepondreApprobation`, refus-comme-résultat, attente annulable sans minuteur ; interprétation `update_state` ratifiée Gilles 2026-12-22)