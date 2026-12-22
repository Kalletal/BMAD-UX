---
id: 2
type: story
title: "Panneau Sessions honnête à N : dots par preuve, rescan et reprise par clé, chat lié à sa session"
parent: epic-gestionnaire-sessions-annulation
covers: [E09-REQ-07, E09-REQ-08, E09-REQ-09, E09-REQ-10, E09-REQ-11, E09-REQ-12]
invariants: [INV-1, INV-2, INV-3]
context: [bmad-ui/src/rail.rs, bmad-ui/src/chat.rs, bmad-ui/src/main.rs, bmad-ui/src/pont.rs, _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/ux-epic-chat-natif/EXPERIENCE.md, _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/EXPERIENCE.md, _bmad-output/prototypes/bmad-studio/DESIGN.md]
after: []
refined: true
hitl: false
risk: medium
---

# Panneau Sessions honnête à N : dots par preuve, rescan et reprise par clé, chat lié à sa session

## Description

L'état du gestionnaire passe d'une session vivante à N partout où l'UI le lit : un dot par ligne sur preuve (handle ouverte), badge et astuce fidèles, rescan frais par clé. Le panneau chat n'affiche et n'agit que sur la session pour laquelle il est ouvert — la généralisation V8 nommée vers E09, dans la glu testée (AD-19).

## Requirements

- **E09-REQ-07 — EtatSessions à N :** WHEN le gestionnaire tient N sessions vivantes, THEN le panneau Sessions shall les suivre par clé — plus de clé pilote unique dans l'état affiché.
- **E09-REQ-08 — Un dot par preuve :** WHEN une session détient un handle moteur ouverte, THEN le dot de sa ligne Sessions shall s'allumer — et seulement pour elle.
- **E09-REQ-08 — Jamais la vivacité d'une autre :** IF une seconde session est vivante, THEN aucun autre dot shall s'allumer d'elle — chaque dot ne lit que sa clé.
- **E09-REQ-09 — Badge fidèle :** WHEN le rail Sessions est lu, THEN le dot et l'astuce shall refléter le comptage des sessions vivantes — jamais en déviation du panneau.
- **E09-REQ-09 — Wording figé V9 :** WHEN N sessions vivantes, THEN l'astuce shall dire « aucune session en cours » (N=0), « 1 session en cours » (N=1) ou « {N} sessions en cours » (N≥2).
- **E09-REQ-10 — Relâchement honnête :** WHEN le dernier tour d'une session s'achève, s'annule ou échoue, THEN son dot shall s'éteindre sur preuve — rescan frais par clé.
- **E09-REQ-11 — Reprise par clé :** WHEN Gilles reprend une ligne Sessions, THEN le moteur shall reprendre le ledger de cette ligne — jamais celui d'une autre session.
- **E09-REQ-12 — Chat lié à sa session :** WHEN le panneau chat est ouvert pour une session, THEN il shall afficher que le fil de cette session — jamais les événements des autres.
- **E09-REQ-12 — Aucun événement croisé :** IF la session B émet un événement, THEN cet événement shall jamais atteindre le panneau d'une autre session — ni y agir.

## Invariants & Boundaries

- Binding invariants : `INV-1` — Zéro token (N sessions ne créent aucun appel implicite) ; `INV-2` — Jamais de faux vert (dot = handle moteur ouverte, définition E06) ; `INV-3` — le filesystem est la base de données (la reprise relit le ledger sur disque).
- Must not change : vocabulaire des dots et wordings E06 figés — aucun token nouveau, aucun microcopy nouveau sans décision ; contrat chat E06 (règle d'or, géométrie 720 × min(600, 84 vh)) ; pile Esc E03 gelée ; tests de call sites de la glu extraite — retirer ou inverser un bras doit rendre la suite rouge (AD-19).

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| [E09-REQ-07] | Deux clés vivantes injectées dans `EtatSessions` | Le panneau suit les deux clés — plus de clé pilote unique dans l'état | Test de fonction pure (canaux injectables) |
| [E09-REQ-08] | Session A vivante, session B non | Seul le dot de la ligne A s'allume ; la ligne B reste FAINT | Test de fonction pure |
| [E09-REQ-08/09] | Annulation de A pendant que B est vivante | Le dot de A s'éteint sur preuve ; celui de B reste allumé — badge cohérent | Test de fonction pure |
| [E09-REQ-09] | Lecture du rail pendant les cas ci-dessus | Dot + astuce du rail = même état que le panneau Sessions | Test de fonction pure |
| [E09-REQ-09 — V9] | N=0, panneau non vide (lignes terminée/non clôturée) | Astuce « Sessions · aucune session en cours » ; dot FAINT — jamais « 0 session », jamais de ligne non vivante comptée | Test de fonction pure (`astuce_sessions(n)`) |
| [E09-REQ-09 — V9] | N=1 ; N=3 ; N=47 | « Sessions · 1 session en cours » puis « Sessions · {N} sessions en cours » — nombre tel quel (pas de plafond), aucune queue « suivie dans le ledger » au rail | Test de fonction pure (`astuce_sessions(n)`) |
| [E09-REQ-10] | `TourAnnule` / `TourErreur` / `TourFini` sur le dernier tour | Rescan frais par clé — dot éteint sur preuve, comptes non périmés (AI-6) | Test de fonction pure (`predicat_rescan`) |
| [E09-REQ-11] | Reprise de la ligne B pendant qu'A est vivante | Le ledger relu est celui de B — jamais le fil de A | Test de fonction pure + relecture ledger |
| [E09-REQ-12] | Événements de B pendant que le chat de A est ouvert | Zéro événement de B dans le panneau de A ; fil de A intact | Test négatif (fonction pure) |
| [AD-19 — bras verrouillés] | Bras de call site retiré ou inversé dans la glu | La suite devient rouge — la régression de dispatch redevient visible | Test négatif (mutation du call site) |

Verify: `cargo test -p bmad-ui` — suite de la glu verte à deux clés vivantes : dots par preuve, annuler n'éteint que le sien, rescan et reprise ciblent la clé de la ligne ; `astuce_sessions(n)` pure et testée — f(0) « aucune session en cours », f(1) « 1 session en cours », f(N≥2) « {N} sessions en cours », nombre tel quel sans plafond ; retirer un bras la rend rouge.

## References

- parent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-gestionnaire-sessions-annulation/epic-gestionnaire-sessions-annulation.md, section Requirements (E09-REQ-07..12) + Done when
- architecture — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-boucle-outils-whitelist/arch-epic-boucle-outils-whitelist/arch-epic-boucle-outils-whitelist.md (AD-18 généralisation UI EtatSessions → N sans redesign moteur, AD-19 glu testable pont.rs)
- design — _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/ux-epic-chat-natif/EXPERIENCE.md#sessions-honnettes-en-p3 (E06 : dot = preuve, relâchement honnête Q1a — le contrat généralisé ici)
- design — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/EXPERIENCE.md#approbation-destructrice--surface-du-geste (V8 [ADOPTED] — portée session : le bandeau appartient à la session qui l'a émis ; généralisation multi-sessions différée nommée vers E09)
- design — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/EXPERIENCE.md#sessions-vivantes-à-n--badge-et-astuce-comptés (V9 [ADOPTED] — wording figé du comptage rail : l'astuce seule porte le nombre, f(0)/f(1)/f(N≥2), source unique REQ-09, pas de plafond)
- design — _bmad-output/prototypes/bmad-studio/DESIGN.md (tokens hérités en lecture seule — aucun nouveau token, vocabulaire des dots gelé)
- précédent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-boucle-outils-whitelist/tickets/story-glu-ui-testable-pont-extrait-de-main-rs-gestes-verrouilles-p.md (S2 E08 : pont.rs extrait, gestes verrouillés par tests — la glu généralisée ici)

## Notes

- Open question: wording de l'astuce/badge du rail sous N sessions vivantes — boolean figé existant (honnête tel quel, pulse s'il y a au moins une session vivante) vs wording compté (microcopy neuve, décision Gilles/Sally). Non bloquante : E09-REQ-09 n'exige que la cohérence avec l'état gestionnaire, pas un compte. Tracée au memlog de l'épopée (2026-12-22). → **Tranchée : option B, wording compté (Gilles, 2026-12-22)** — addendum V9 livré et [ADOPTED] par Gilles (« Ok, alors je valide », 2026-12-22) ; **repli fait** : wording figé f(0)/f(1)/f(N≥2) dans E09-REQ-09 + critères/verify ci-dessus (compte = handles ouverts seulement, `astuce_sessions(n)` pure, pas de plafond, aucune queue au rail). Contrat complet : [EXPERIENCE.md — Sessions vivantes à N](../../epic-surfaces-p4/ux-epic-surfaces-p4/EXPERIENCE.md#sessions-vivantes-à-n--badge-et-astuce-comptés).