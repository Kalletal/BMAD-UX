---
id: 1
type: story
title: "Un tour moteur qui ne se fige ni ne meurt : annulation à tout pas, connexion bornée, session réutilisable"
parent: epic-boucle-outils-whitelist
covers: [E08-REQ-22, E08-REQ-23, E08-REQ-24]
invariants: [INV-2]
context: [bmad-engine/src/lib.rs, bmad-engine/tests/integration.rs, bmad-core/src/ledger.rs]
after: []
refined: true
hitl: false
risk: medium
---

# Un tour moteur qui ne se fige ni ne meurt : annulation à tout pas, connexion bornée, session réutilisable

## Description

Le tour moteur devient solide : « Annuler » marche à tout instant (avant le flux compris), chaque phase connexion est bornée par `timeout_s`, et un ledger impossible à ouvrir se réessaie sans tuer la session. Ce châssis est hérité par la boucle d'outils (S3) et l'approbation (S4) ; les correctifs fix-now de la rétro E06 sont portés : AE-3, AE-4, EC-1/VF-8.

## Requirements

- **E08-REQ-22 — Annulation à tout pas :** WHEN « Annuler » arrive à n'importe quel pas d'un tour, THEN le moteur shall acquitter par `TourAnnule` et écrire `turn_abort` avec le partiel préservé.
- **E08-REQ-22 — Signal jamais écrasé :** IF « Annuler » est traitée avant le premier poll du tour, THEN le moteur shall ne pas perdre le signal — l'acquit reste efficace.
- **E08-REQ-22 — No-op honnête :** IF la session n'a aucun tour en vol, THEN « Annuler » shall rester un no-op honnête — aucun acquit fantôme.
- **E08-REQ-22 — Aucun signal résiduel :** WHEN un tour se termine, THEN aucun signal d'annulation shall subsister entre deux tours.
- **E08-REQ-23 — Connexion bornée :** WHEN le moteur envoie une requête, THEN il shall entrer en phase connexion bornée par `timeout_s` et annulable par « Annuler ».
- **E08-REQ-23 — Timeout typé :** IF la phase connexion dépasse `timeout_s`, THEN le moteur shall émettre l'erreur typée `CauseEchec::Timeout` et tracer `turn_error`.
- **E08-REQ-23 — Annulation avant en-têtes :** IF le tour est annulé avant les en-têtes de réponse, THEN le moteur shall acquitter avec un partiel vide — `turn_abort`, zéro texte reçu.
- **E08-REQ-24 — Attente réinjectée :** IF l'ouverture du ledger de session échoue, THEN le moteur shall réinjecter l'attente et émettre `TourErreur{ledger_inaccessible}`.
- **E08-REQ-24 — Réessayer rouvre :** WHEN « Réessayer » est actionné après `ledger_inaccessible`, THEN le moteur shall réessayer l'ouverture puis écrire le message en attente.
- **E08-REQ-24 — Reprise sur fichiers dégradés :** WHEN la reprise tombe sur un fichier absent ou corrompu, THEN le moteur shall recharger l'historique par repli sans panne.

## Invariants & Boundaries

- Binding invariants : `INV-2` — Jamais de faux vert (la vivacité affichée = handle moteur ouverte).
- Must not change : règle d'or E06 (le texte partiel ne disparaît jamais) ; sémantique d'acquit existante (`TourAnnule`, `turn_abort`, marqueur `arret_app`) ; shutdown borné ; envelope ledger `v:1` ; matrice d'intégration E06 existante reste verte.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| [E08-REQ-22] | « Annuler » avant premier poll puis plein flux | Acquit `TourAnnule` + `turn_abort` au partiel honnête ; aucun signal résiduel entre tours | Test d'intégration (harnais stub existant) |
| [E08-REQ-22] | « Annuler » sur session vivante sans tour, puis « Envoyer » | No-op honnête puis tour nominal (branche VF-8) | Test d'intégration |
| [E08-REQ-23] | Stub serveur à en-têtes lents (TCP accepté, serveur muet) | Erreur typée `Timeout` au `timeout_s` + `turn_error` ; « Annuler » efficace avant en-têtes | Test d'intégration (stub « en-têtes lents ») |
| [E08-REQ-23] | Annulation avant en-têtes de réponse | Partiel vide (`texte_recu: 0`), `turn_abort` honnête | Test d'intégration |
| [E08-REQ-24] | Ledger impossible à ouvrir (corrompu) → « Réessayer » | Retry succès écrit le message ; retry échec répétable (branche `ledger_inaccessible`) | Test d'intégration |
| [E08-REQ-24] | Reprise sur fichier absent et fichier corrompu | Repli exercé, historique rechargé sans panne (VF-10) | Test d'intégration |
| [VF-3] | Branches `budget`, `modele_non_choisi`, `ledger_inaccessible`, timeout connexion | Les quatre branches couverts par la matrice | Test d'intégration |

Verify: `cargo test -p bmad-engine` — matrice étendue verte : Annuler acquitte avec partiel en plein flux, serveur muet type l'erreur au `timeout_s`, session à ledger corrompu survit à « Réessayer ».

## References

- parent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-boucle-outils-whitelist/epic-boucle-outils-whitelist.md, section Requirements (E08-REQ-22..24)
- architecture — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-boucle-outils-whitelist/arch-epic-boucle-outils-whitelist/arch-epic-boucle-outils-whitelist.md (AD-15 watch par tour, AD-16 enveloppe connexion + `select!` annulation, AD-17 attente réinjectée)
- retro — _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/epic-chat-streaming-fenetre-retrospective.md (AE-3/VF-10, AE-4/VF-3, EC-1/AE-5/VF-8)