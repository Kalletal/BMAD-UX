---
title: 'Contrats E06 alignés sur le flux validé'
type: chore
ticket: '3'
created: '2026-12-29'
status: built
baseline_revision: 'acdf8c157b0802ad0bc678646299e944992d5d4d'
route: oneshot
route_source: pinned
risk: low
review: thorough
review_source: pinned
lenses_ran: [blind-hunter, edge-case-hunter, verification-gap, intent-alignment]
review_loop_iteration: 0
context:
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/ux-epic-chat-natif/EXPERIENCE.md
  - _bmad-output/prototypes/bmad-studio-native/mockups/cockpit-flux-conversation.html
  - bmad-ui/src/chat.rs
  - bmad-ui/src/dashboard.rs
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** INV-1, INV-2

**Problem:** Le contrat E06 (`EXPERIENCE.md`) décrit encore l'ancien flux par le panneau Sessions (point d'entrée, sélecteur inline, pile au-dessus de Sessions, lignes et dot rail, wordings « suivie dans Sessions »), alors que S1 et S2 ont livré le flux validé : clic tuile sur la table ronde, popover d'invitation, bouton « ＋ Nouvelle conversation » en en-tête, ledger comme seule source de vérité.

**Approach:** Replier les six sections du contrat sur le comportement livré, sans changer de code ni inventer de comportement : le wording livré par S1 (« suivie dans le ledger » / « relisible depuis le ledger », `bmad-ui/src/chat.rs:36,39`) est repris tel quel ; si une section contredit le code livré, c'est le code qui fait foi.

</frozen-after-approval>

## Implementation Notes

Oneshot : story documentaire, un seul fichier cible (`ux-epic-chat-natif/EXPERIENCE.md`), aucune ligne de code. Six sections repliées sur S1/S2 ; wordings d'honnêteté repris verbatim de `bmad-ui/src/chat.rs:36,39`. Hors des six sections, seules les mentions « Sessions » décrivant une surface retirée comme vivante ont été corrigées au minimum (métrique « Lignes Sessions », presse-papiers, Esc, captures historiques annotées, open question roster résolue par S1) ; les états de streaming, le composer, le clavier et le presse-papiers sont sinon inchangés. Vérifié par grep : il ne reste que des mentions de retrait ou d'historique.

## Plan Change Log

## Review Triage Log

Revue thorough 2026-12-29 (4 lenses Bionic indépendantes, sessions c8db0cfa/61483c5b, 0cc76de0, 9741a6e3, 9e152ffb). Verdicts : 3 patch, 12 false/rejetés, verification-gap : aucun gap.

- `low` / patch — blind 2 + edge — pulsation accent sans surface nommée : « en en-tête de la fenêtre agent » ajouté (États/Flux l'indiquaient déjà).
- `low` / patch — edge 2 — comportement fil vide non explicite au Flux : « rien à effacer, signal déjà vierge » ajouté (REQ-06 livré S2).
- `low` / patch — edge 5 + intent-alignment — claim `git diff --stat` « un seul fichier » : précisé « un seul fichier suivi » (le plan est non suivi).
- `false` — blind 1/7, edge — pas de chemin de réouverture : clic tuile rouvre la fenêtre agent et relit le ledger (États « Session terminée / Reprendre »).
- `false` — blind 3 — état vide supprimé : pas de surface d'historique en P3, c'est le retrait lui-même ; l'état vide du popover subsiste.
- `false` — blind 4/5/6, edge 1/4 — clavier popover, géométrie bouton, roster vide : livrés souris-only / géométrie testée S2, S1 trace « pas d'Esc ni de stop clavier » ; l'ajouter inventerait un comportement.
- `false` — blind 8 — captures historiques : annotées « Historique (avant retrait) ».
- `false` — blind 9/10, intent-alignment — vérification doc-only par construction (story documentaire, code vérifié à l'investigation : chat.rs, dashboard.rs, rail.rs) ; le périmètre au-delà des six sections est le minimum imposé par le grep du ticket.
- `false` — edge 3 — roster rafraîchi pendant popover ouvert : non contractuel, le rescan est un comportement shell hors périmètre docs.

## Verification

**Commands:**
- `grep -n "Sessions" "_bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/ux-epic-chat-natif/EXPERIENCE.md"` -- expected: plus que des mentions de retrait ou d'historique, jamais un point d'entrée ni un dot de rail.
- `git diff --stat` -- expected: un seul fichier suivi modifié, le contrat E06 (le présent plan est un artefact non suivi, hors de `git diff`).

**Manual checks (if no CLI):**
- Lecture des six sections : Flux (clic tuile + bouton en en-tête), Sélecteur (inline retiré, popover sur la table), Sessions P3 (panneau, lignes et dot retirés, ledger source de vérité), géométrie et pile (chat empilé seul), arc d'honnêteté (wordings ledger de S1), en-tête (bouton entre micro-caption tokens et ✕).