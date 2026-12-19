---
tracker_id: ""
type: epic
title: "Réglages flottants au contrat inférence figé"
parent: initiative-native-views
covers: ["INIT-02"]
okrs: []
invariants: ["INV-1", "INV-2"]
sources:
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-native-views/initiative-native-views.md
  - _bmad-output/solution-design-bmastudio-cockpit/sally-brief-connexion-inference.md     # contrat écran Serveur d'inférence — FIGÉ, inchangé en v2 (ne pas rouvrir)
  - _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md   # P2 (bandeau SearXNG posé), flux de connexion inférence, config app du cockpit
  - _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md                              # Réglages = fenêtre flottante au-dessus du cockpit ; Esc referme — gagne en conflit surface
companions: []
after: [epic-cockpit-vivant-nav]
refined: true
risk: medium   # contrat figé côté UX (zéro décision ouverte) ; seul epic P2 à toucher le réseau — ping gratuit et unique appel du flux
---

# Réglages flottants au contrat inférence figé (P2 queue)

## Description

L'icône Réglages en bas du rail ouvre une fenêtre flottante au-dessus du cockpit (jamais une page ; Esc referme), avec l'onglet « Serveur d'inférence » intégralement au contrat Sally : champs pré-remplis (URL `http://localhost:1234/v1`, clé optionnelle, timeout 30 s), **bouton unique « Tester la connexion »** → ping réel `GET /v1/models` côté Rust (reqwest) seul appel réseau du flux ; liste vérifiée des modèles réellement chargés, modèle par défaut choisi uniquement dans cette liste — zéro saisie libre ; trois états uniques réutilisant les dots (`Test en cours` accent pulsé + bouton désactivé / `Connecté` vert + latence / `Injoignable` rouge avec wording chaud par cas + Réessayer). Bandeau commun bas « Recherche web des agents » posé mais inerte jusqu'au P5 ; config app du cockpit persistée entre redémarrages.

## Outcome

Gilles branche son LM Studio en un clic honnête — connecté, ou le vrai message d'échec qui dit quoi faire — sans qu'aucun token ne parte (INV-1) et sans faux vert possible (INV-2).

## OKRs

Pas d'OKR en source ; contrat de sortie : flux connexion inférence figé respecté à l'identique + bandeau SearXNG posé.

| ID | Measure | Baseline | Passable | Good | Excellent | How Measured | Owning Stories |
| --- | --- | --- | --- | --- | --- | --- | --- |
| — | Aucun (pas d'OKR en source) | — | Contrat figé respecté, 3 états testés contre serveur réel et injoignable | idem | idem | Démo build réel + revue visuelle AGENTS.md | S1 fenêtre posée/persistante, S2 test de connexion honnête |

## Invariants

- **INV-1 — Zéro token :** le flux ne déclenche aucune requête modèle ; le ping `/v1/models` est gratuit et n'enfreint pas ce principe.
- **INV-2 — Jamais de faux vert :** « Connecté » = preuve du ping réussi (+ latence affichée) ; échec = wording par cas + Réessayer, jamais d'impasse.

## Requirements

- **E05-REQ-01 — Fenêtre flottante Réglages :** WHEN l'icône Réglages du rail est actionnée, THEN une fenêtre flottante s'ouvre au-dessus du cockpit (jamais une page) ; Esc referme la couche du dessus.
- **E05-REQ-02 — Onglet Serveur d'inférence au contrat figé :** WHEN l'onglet s'affiche, THEN les champs sont pré-remplis selon le contrat Sally : URL `http://localhost:1234/v1`, clé optionnelle, timeout 30 s.
- **E05-REQ-03 — Ping unique et gratuit :** WHEN « Tester la connexion » est actionné, THEN côté Rust (reqwest) exactement un `GET /v1/models` part avec le timeout de 30 s ; aucune requête modèle n'est déclenchée par ce flux (INV-1).
- **E05-REQ-04 — Trois états uniques :** WHEN le ping tourne, THEN « Test en cours » = accent pulsé + bouton désactivé ; IF succès, THEN « Connecté » vert + latence affichée ; IF échec, THEN « Injoignable » rouge avec wording chaud par cas + Réessayer (INV-2).
- **E05-REQ-05 — Liste vérifiée zéro saisie libre :** WHEN le ping rend la liste des modèles réellement chargés, THEN elle est affichée telle quelle et le modèle par défaut se choisit uniquement dedans — aucune saisie libre possible.
- **E05-REQ-06 — Bandeau SearXNG posé mais inerte :** WHEN la fenêtre Réglages s'affiche, THEN le bandeau bas « Recherche web des agents » est présent avec son switch éteint et sans effet jusqu'au P5.
- **E05-REQ-07 — Config persistée :** IF l'app redémarre, THEN URL/clé/timeout survivent ; aucune écriture dans `_bmad/` à aucun moment de ce flux.

## Done when

- [ ] Icône Réglages du rail → fenêtre flottante au-dessus du cockpit (jamais une page), Esc referme la couche du dessus.
- [ ] « Tester la connexion » émet un unique `GET /v1/models` côté Rust avec timeout 30 s ; trois états uniques observables contre serveur réel et contre serveur injoignable (wording par cas + Réessayer).
- [ ] La liste des modèles chargés est affichée telle que rendue par le ping ; le modèle par défaut se choisit uniquement dedans — aucune saisie libre possible.
- [ ] Bandeau bas « Recherche web des agents » posé, switch éteint et inerte (activation moteur = P5).
- [ ] Config app persistée : URL/clé/timeout survivent au redémarrage ; zéro écriture dans `_bmad/`.
- [ ] Revue visuelle selon la règle du repo (`AGENTS.md`, 2026-12-17) : captures des trois états dans le plan.

## Boundaries

- Non-goal : onglet « Serveurs MCP » fonctionnel (contrat clos mais livré en P5 — l'onglet peut être posé vide selon raffinage), auth distante, multi-serveurs — hors périmètre v2.x initial.
- Touch point: crate `rmcp` et instance SearXNG — consommés par initiative-gated-externals (P5) ; ce epic ne pose que le bandeau inertes.

## References

- [contract FIGÉ — _bmad-output/solution-design-bmastudio-cockpit/sally-brief-connexion-inference.md]
- [ux-system — _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md, section Réglages → Serveur d'inférence (contrat figé)]
- [solution-design — _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md, sections Intégration (flux connexion) + Configuration modèles]

## Notes

- Assumption: clé API stockée dans le trousseau OS si disponible sur la plateforme, sinon fichier config documenté — repris tel quel du doc v2.0.0 ([ASSUMPTION] non confirmée plateforme par plateforme).
- Decision: 2026-12-19 — raffinage sans prd-epic : contrat écran Sally FIGÉ (aucune décision ouverte, ne pas rouvrir), EXPERIENCE.md v2 et solution design v2.0.0 règlent l'onglet dans ses moindres détails ; IDs E05-REQ-* mintés ici (E01/E02 pris par P1).
- Decision: 2026-12-19 — offres non sollicitées Sally / Winston passées : contrat figé = zéro surface à rouvrir, seul appel réseau du flux déjà arbitréd côté solution design ; l'onglet « Serveurs MCP » peut être posé vide (P5).
- Decision: 2026-12-19 — découpe en 2 stories validée Gilles : S1 pose la fenêtre + pré-remplissage + persistance + bandeau inerte (EARS-01/02/06/07), S2 branche le ping et les trois états au contrat figé (EARS-03/04/05) — séparation par domaine d'échec : sans réseau vs seul appel réseau. Toutes les stories détaillées dès l'inception par défaut demandé Gilles.