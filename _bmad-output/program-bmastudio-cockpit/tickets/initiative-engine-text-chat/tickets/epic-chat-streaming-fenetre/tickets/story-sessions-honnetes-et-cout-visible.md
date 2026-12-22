---
id: 2
type: story
title: "Sessions honnêtes et coût visible"
parent: epic-chat-streaming-fenetre
covers: [E06-REQ-03, E06-REQ-04]
invariants: [INV-2, INV-3]
context:
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/ux-epic-chat-natif/EXPERIENCE.md
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/arch-epic-chat-moteur-texte/arch-epic-chat-moteur-texte.md
  - _bmad-output/prototypes/bmad-studio/DESIGN.md
after: [1]
refined: true
hitl: false
risk: medium
---

# Sessions honnêtes et coût visible

## Description

Le panneau Sessions cesse d'être le placeholder honnête d'E04 : il devient la preuve du moteur — dots live sur handle ouverte, fils relus du ledger (live / terminée / non clôturée) y compris après redémarrage — et le coût par session devient visible sans jamais inventer un chiffre.

## Requirements

- **E06-REQ-03 — Dot = preuve moteur :** WHEN le moteur tient un handle ouverte pour une conversation, THEN son dot shall pulser accent ; sinon FAINT « — ».
- **E06-REQ-03 — Vivacité par événements :** l'UI shall connaître la vivacité uniquement par les événements `Vivacite` du moteur (INV-2).
- **E06-REQ-03 — Lignes du ledger :** les lignes Sessions shall afficher live (accent pulsé), terminée (vert statique) ou non clôturée (FAINT) selon le ledger.
- **E06-REQ-03 — Relecture, pas état mémoire :** WHEN une session est ouverte, THEN son fil shall être relu depuis le JSONL du ledger (INV-3).
- **E06-REQ-03 — Redémarrage honnête :** WHEN l'app redémarre, THEN les sessions shall se relire terminée ou non clôturée selon `session_end`.
- **E06-REQ-03 — Dot du rail :** le dot du rail shall pulser s'il existe une session vivante, FAINT « — » sinon.
- **E06-REQ-03 — Sessions vide honnête :** IF aucune session n'existe au ledger, THEN un message vide honnête shall s'afficher sans chiffre inventé.
- **E06-REQ-04 — Micro-caption en-tête :** WHEN des tokens sont consommés, THEN la micro-caption FAINT « X tok » shall compter pendant le streaming.
- **E06-REQ-04 — Pourcentage conditionnel :** le pourcentage « X % du contexte » shall apparaître seulement quand le budget du tier est chiffré.
- **E06-REQ-04 — Totaux par ligne :** les lignes Sessions shall afficher « N messages · X tok », corrigées par l'`usage` serveur à `TourFini` (AD-6).
- **E06-REQ-04 — Place de la métrique :** la métrique tokens shall rester hors de la barre de statut ; aucune barre de progression en P3.
- **INV-3 — Latence consignée, pas affichée :** `turn_done` shall consigner `ttft_ms` et `tok_s` par tour au ledger ; aucune surface de latence en P3.

## Invariants & Boundaries

- Binding invariants : `INV-2` (dot live = handle moteur ouverte, jamais deviné), `INV-3` (ledger en clair relu directement, zéro store interne).
- Must not change : les états de conversation et le fil du panneau chat livrés par S1 sans régression ; vocabulaire des dots E03 et convention vert = done de DESIGN.md ; comportement Sessions pré-P3 (E04-REQ-04) tant qu'aucune session n'existe.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| [E06-REQ-03] | Session ouverte en cours (handle moteur vivante) | Dot Sessions + dot rail pulsés ; « session en cours · suivie dans Sessions » ; arrêt du moteur → dot FAINT | Démo build réel (stop du process moteur) + captures |
| [E06-REQ-03] | Fermer l'app puis la relancer avec sessions au ledger | Plus aucun dot live ; lignes relues « Session terminée » (vert) ou « non clôturée » (FAINT) selon `session_end` | Démo build réel : cycle fermeture/relance + captures |
| [E06-REQ-03] | Moteur présent, ledger vide | « Aucune session pour l'instant… » ; aucun chiffre inventé | Démo build réel + capture |
| [E06-REQ-04] | Tour envoyé contre LM Studio réel | Micro-caption « X tok » en en-tête pendant/après le flux ; ligne Sessions « N messages · X tok » ; pas de pourcentage sans budget chiffré ; rien dans la barre de statut | Démo build réel + captures (AGENTS.md) |
| [INV-3] | Relecture du ledger après tour | `turn_done` porte `usage` réel, `tokens_est`, `ttft_ms`, `tok_s` ; compteur corrigé à `TourFini` | `cat` du ledger + comparatif estimation/usage |

Verify: vivre une session puis fermer et relancer l'app — voir les dots s'éteindre honnêtement et les lignes se relire terminée/non clôturée depuis le ledger, avec le coût « X tok » visible en en-tête et par ligne ; captures avant/après dans le plan (AGENTS.md).

## References

- parent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/epic-chat-streaming-fenetre.md, section Requirements
- ux-epic — ux-epic-chat-natif/EXPERIENCE.md, sections « Sessions honnêtes en P3 » et « Métrique de tokens — affichage » ; captures `sessions.png`, `sessions-pick.png`
- arch-epic — arch-epic-chat-moteur-texte.md (AD-4 ledger kinds, AD-5 vivacité `Vivacite`, AD-6 estimation/usage + calibration, section Latence LAN)
- design — _bmad-output/prototypes/bmad-studio/DESIGN.md (vert = done, dots `status-presence-dot`) ; code vivant : bmad-ui/src/rail.rs (`contenu_sessions()` placeholder E04 à faire vivre)

## Notes

- Decision: 2026-12-21 — raffinée au complet dans la session PO ; `after = [1]` : même lane de code, les événements `Vivacite` et le ledger naissent avec la conversation de S1.
- Decision: 2026-12-22 — décisions Gilles post-build (consignées au bloc « Decision Gilles » du plan, restauré tel quel par 92fbe78) : Q1 collision reprise = relâchement honnête (`session_end{raison:"user"}` + annulation du tour en vol + garde de contamination) ; Q2 débordement Sessions = P3 accepté, scroll consigné P4. Le « Must not change » ci-dessus se lit à la lumière de Q2 : l'état Sessions vide affiche le message honnête « Aucune session pour l'instant… » au lieu du placeholder E04 — aucun chiffre inventé dans les deux cas.
- Open question: constante de calibration budget (fin P3, ~10 tours réels, Winston) — tant qu'elle n'est pas chiffrée, le pourcentage « X % du contexte » reste masqué par construction (AD-6) ; non bloquant.