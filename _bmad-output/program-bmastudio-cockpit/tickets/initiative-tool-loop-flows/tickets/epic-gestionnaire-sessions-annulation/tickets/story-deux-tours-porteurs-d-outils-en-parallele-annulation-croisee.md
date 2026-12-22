---
id: 1
type: story
title: "Deux tours porteurs d'outils en parallèle : annulation croisée indépendante, fils et ledgers intacts"
parent: epic-gestionnaire-sessions-annulation
covers: [E09-REQ-01, E09-REQ-02, E09-REQ-03, E09-REQ-04, E09-REQ-05, E09-REQ-06]
invariants: [INV-1, INV-3]
context: [bmad-engine/src/lib.rs, bmad-engine/tests/integration.rs, bmad-core/src/ledger.rs]
after: []
refined: true
hitl: false
risk: medium
---

# Deux tours porteurs d'outils en parallèle : annulation croisée indépendante, fils et ledgers intacts

## Description

La concurrence est prouvée sur la machinerie E08 héritée (AD-18 : aucun redesign moteur attendu) : deux sessions font tourner des tours porteurs d'outils de front, annuler l'une laisse l'autre intacte — son tour, son fil, son ledger. Chaque session ne naît que d'un geste explicite.

## Requirements

- **E09-REQ-01 — N sessions concurrentes :** WHEN Gilles lance deux sessions, THEN le moteur shall les exécuter en concurrence — chacune avec son contexte, son historique et son ledger JSONL séparés.
- **E09-REQ-02 — Annulation sans contamination :** WHEN l'une des sessions concurrentes est annulée, THEN le moteur shall laisser l'autre tourner — son tour, son fil et son ledger intacts.
- **E09-REQ-03 — Annulation clé par session :** WHEN « Annuler » vise une session, THEN le moteur shall poser le signal d'annulation sur le tour courant de cette seule session.
- **E09-REQ-03 — Aucun signal qui fuit :** IF une session est annulée, THEN le moteur shall poser aucun signal d'annulation sur une autre session.
- **E09-REQ-04 — Annulation à tout pas :** WHEN deux sessions tournent en parallèle, THEN chaque annulation shall rester efficace à tout pas de son tour — avec partiel honnête.
- **E09-REQ-04 — Course EC-1 sous concurrence :** IF « Annuler » précède le premier poll d'un tour concurrent, THEN le moteur shall ne pas perdre le signal — l'acquit reste efficace.
- **E09-REQ-05 — Machinerie E08 héritée :** WHEN une session concurrente exécute un tour porteur d'outils, THEN le moteur shall le mener par la boucle E08 — aucun chemin neuf ni dupliqué.
- **E09-REQ-06 — Zéro appel implicite :** IF aucun geste explicite n'a lancé une session, THEN le moteur shall lancer aucun appel modèle pour cette session.
- **E09-REQ-06 — Jamais via une autre session :** WHEN deux sessions tournent, THEN le moteur shall lancer aucun appel d'une session vers l'autre — seul un geste lance.

## Invariants & Boundaries

- Binding invariants : `INV-1` — Zéro token (la concurrence ne crée aucun appel implicite) ; `INV-3` — le filesystem est la base de données (chaque session écrit son propre ledger JSONL sur disque).
- Must not change : règle d'or E06 (le partiel ne disparaît jamais) ; sémantique d'acquit (`TourAnnule`, `turn_abort`, marqueur `arret_app`) ; shutdown sériel borné sous concurrence — pire cas N × 1 s par session (AD-18), aucun hang ; matrice d'intégration E06 existante reste verte.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| [E09-REQ-01] | Deux sessions aux tours porteurs d'outils concurrents (harnais stub) | Deux fils et deux ledgers distincts ; chaque tour mène jusqu'à son arrêt typé | Test d'intégration (harnais stub existant étendu) |
| [E09-REQ-02] | « Annuler » sur l'une des deux sessions concurrentes | Acquit `TourAnnule` + `turn_abort` au partiel honnête ; tour, fil et ledger de l'autre intacts | Test d'intégration + relecture ledger |
| [E09-REQ-03] | Annulation posée sur la session A pendant que B tourne | Aucun signal sur B — le tour de B finit normalement | Test d'intégration |
| [E09-REQ-04] | « Annuler » à chaque pas du tour concurrent (flux, script, attente) | Annulation efficace à tout pas + partiel honnête | Test d'intégration |
| [E09-REQ-04] | « Annuler » avant le premier poll sur deux tours concurrents (course EC-1) | Signal non perdu — l'acquit reste efficace | Test d'intégration |
| [E09-REQ-05] | Tour concurrent portant des frames `tool_calls` | Tour mené par la boucle E08 ; `tool_call`/`tool_result` corrélés au ledger de chaque session | Test d'intégration + relecture ledger |
| [E09-REQ-06] | Boot et navigation sans aucun geste | Zéro requête modèle par session ; zéro ledger nouveau | Test négatif (matrice boot zéro requête) |
| [INV-3] | Relecture des deux ledgers après les tours | Deux fichiers JSONL distincts sous `_bmad-output/chat/` — chaque session écrit le sien | Relecture ledger (`cat` + jq) |
| [AD-18 — shutdown borné] | `Quitter` avec deux sessions en vol | Acquit sériel borné (marqueur `arret_app`), aucun hang | Test d'intégration |

Verify: `cargo test -p bmad-engine` — matrice étendue verte : deux sessions concurrentes, annulation croisée sans contamination, course EC-1 gagnée sous concurrence, shutdown borné avec N sessions en vol.

## References

- parent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-gestionnaire-sessions-annulation/epic-gestionnaire-sessions-annulation.md, section Requirements (E09-REQ-01..06) + Done when
- architecture — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-boucle-outils-whitelist/arch-epic-boucle-outils-whitelist/arch-epic-boucle-outils-whitelist.md (AD-15 annulation par tour, AD-18 clés seules + généralisation sans redesign moteur, AD-5 vivacité seule source INV-2)
- précédent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-boucle-outils-whitelist/tickets/story-un-tour-moteur-qui-ne-se-fige-ni-ne-meurt-annulation-a-tout.md (S1 E08 : annulation à tout pas, EC-1/AE-4 — la machinerie prouvée ici sous concurrence)
- précédent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-boucle-outils-whitelist/tickets/story-boucle-d-outils-bornee-whitelist-annexe-a-appliquee-refus-ty.md (S3 E08 : la boucle bornée que portent les tours concurrents)

## Notes

- Note : tout correctif moteur révélé par la concurrence atterrit en S1 — même lane `bmad-engine/src/lib.rs` (assumption tracée au memlog de l'épopée, 2026-12-22).