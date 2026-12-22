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
status: done
refined: true
risk: medium   # contrat figé côté UX (zéro décision ouverte) ; seul epic P2 à toucher le réseau — ping gratuit et unique appel du flux
---

# Réglages flottants au contrat inférence figé (P2 queue)

## Description

L'icône Réglages en bas du rail ouvre une fenêtre flottante au-dessus du cockpit (jamais une page ; Esc referme), avec l'onglet « Serveur d'inférence » intégralement au contrat Sally : champs pré-remplis (URL `http://localhost:1234/v1`, clé optionnelle, timeout 30 s), **bouton unique « Tester la connexion »** → ping réel `GET /v1/models` côté Rust (reqwest) seul appel réseau du flux ; liste vérifiée des modèles réellement chargés, modèle par défaut choisi uniquement dans cette liste — zéro saisie libre ; trois états uniques réutilisant les dots (`Test en cours` accent pulsé + bouton désactivé / `Connecté` vert + latence / `Injoignable` rouge avec wording chaud par cas + Réessayer). Bandeau « Recherche web des agents » posé en tête selon le comp approuvé, mais inerte jusqu'au P5 ; config app du cockpit persistée entre redémarrages ; la surface suit le comp approuvé regfloat.png (E05-REQ-08).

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
- **E05-REQ-06 — Bandeau SearXNG posé mais inerte :** WHEN la fenêtre Réglages s'affiche, THEN le bandeau « Recherche web des agents » est présent — en tête selon le comp approuvé (décision 2026-12-21) — avec son switch éteint et sans effet jusqu'au P5.
- **E05-REQ-07 — Config persistée :** IF l'app redémarre, THEN URL/clé/timeout survivent ; aucune écriture dans `_bmad/` à aucun moment de ce flux.
- **E05-REQ-08 — Surface fidèle au comp approuvé :** WHEN la fenêtre Réglages s'affiche, THEN elle rend le comp approuvé regfloat.png — en-tête avec sous-titre et ✕ ; ligne « Recherche web des agents » en tête au-dessus des onglets ; panneau explicatif droit (ce que fait le test + les trois états) ; modèle par défaut en dropdown au comp ; timeout en champ numérique ; libellés de champs entiers.

## Done when

- [x] Icône Réglages du rail → fenêtre flottante au-dessus du cockpit (jamais une page), Esc referme la couche du dessus. Passé : commit 5fab0f6, evidence-e05-req01-fenetre-reglages (04-reglages-ouverte-couche-seule, 05-esc-ferme-reglages-catalogue-intact).
- [x] « Tester la connexion » émet un unique `GET /v1/models` côté Rust avec timeout 30 s ; trois états uniques observables contre serveur réel et contre serveur injoignable (wording par cas + Réessayer). Passé : commit 3efb5e5, evidence-e05-req03-04-05-ping-connexion (03-connecte, 06-serveur-eteint, 07a-test-encours, 07c-timeout, 08-http401 ; journaux stub = exactement un GET /v1/models par clic, INV-1). Finding différé F6 accepté par Gilles 2026-12-22 (note de clôture).
- [x] La liste des modèles chargés est affichée telle que rendue par le ping ; le modèle par défaut se choisit uniquement dedans — aucune saisie libre possible. Passé : même dossier evidence (04-modele-selectionne, 09-modele-noncharge, 10-fantome-ecarte), commit 3efb5e5.
- [x] Bandeau « Recherche web des agents » posé en tête selon le comp approuvé, switch éteint et inerte (activation moteur = P5). Passé : wording « en tête » commit 0034ee4, surface au comp evidence-e05-req08-regfloat (01-reglages-srv-initial).
- [x] Config app persistée : URL/clé/timeout survivent au redémarrage ; zéro écriture dans `_bmad/`. Passé : evidence-e05-req01-fenetre-reglages (10-valeurs-charges-depuis-disque, 11-fichier-corrompu-repli-defauts-fichier-intact) + evidence-e05-req03-04-05-ping-connexion (05-reglages-rouverture-persistence), commit 5fab0f6.
- [x] Revue visuelle selon la règle du repo (`AGENTS.md`, 2026-12-17) : captures des trois états dans le plan. Passé : captures 03/06/07a/08 du dossier evidence-e05-req03-04-05-ping-connexion, revues quick en sessions Bionic indépendantes, consignées aux plans des stories 3.2 et 3.3.
- [x] Surface de la fenêtre conforme au comp approuvé regfloat.png : revue visuelle côte à côte (en-tête + sous-titre + ✕, ligne web en tête, panneau explicatif droit, dropdown modèle, timeout numérique, libellés entiers) consignée dans le plan de la story d'alignement. Passé : commits 7b2aa14 + b365dbd, evidence-e05-req08-regfloat (live-01-reglages-ouvert, regfix-*, côte-à-côte comp dans NOTES.md).

## Boundaries

- Non-goal : onglet « Serveurs MCP » fonctionnel (contrat clos mais livré en P5 — l'onglet peut être posé vide selon raffinage), auth distante, multi-serveurs — hors périmètre v2.x initial.
- Touch point: crate `rmcp` et instance SearXNG — consommés par initiative-gated-externals (P5) ; ce epic ne pose que le bandeau inertes.

## References

- [contract FIGÉ — _bmad-output/solution-design-bmastudio-cockpit/sally-brief-connexion-inference.md]
- [comp approuvé — _bmad-output/prototypes/bmad-studio-native/mockups/captures/regfloat.png + mockups/dashboard-native.html?demo=regl (contrat visuel de la surface Réglages ; regl-ok.png / regl-err.png = pages standalone obsolètes, hors contrat)]
- [ux-system — _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md, section Réglages → Serveur d'inférence (contrat figé)]
- [solution-design — _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md, sections Intégration (flux connexion) + Configuration modèles]

## Notes

- Assumption: clé API stockée dans le trousseau OS si disponible sur la plateforme, sinon fichier config documenté — repris tel quel du doc v2.0.0 ([ASSUMPTION] non confirmée plateforme par plateforme).
- Decision: 2026-12-19 — raffinage sans prd-epic : contrat écran Sally FIGÉ (aucune décision ouverte, ne pas rouvrir), EXPERIENCE.md v2 et solution design v2.0.0 règlent l'onglet dans ses moindres détails ; IDs E05-REQ-* mintés ici (E01/E02 pris par P1).
- Decision: 2026-12-19 — offres non sollicitées Sally / Winston passées : contrat figé = zéro surface à rouvrir, seul appel réseau du flux déjà arbitréd côté solution design ; l'onglet « Serveurs MCP » peut être posé vide (P5).
- Decision: 2026-12-19 — découpe en 2 stories validée Gilles : S1 pose la fenêtre + pré-remplissage + persistance + bandeau inerte (EARS-01/02/06/07), S2 branche le ping et les trois états au contrat figé (EARS-03/04/05) — séparation par domaine d'échec : sans réseau vs seul appel réseau. Toutes les stories détaillées dès l'inception par défaut demandé Gilles.
- Decision: 2026-12-21 — alignement de la surface Réglages sur le comp approuvé `regfloat.png`, tranché par Gilles : story indépendante (entrée 3) confiée à Sofia, après clôture/commit de 3.2, hors périmètre de 3.2 ; E05-REQ-08 minté ici comme contrat visuel de la surface. Cause relevée : le layout des builds s'était ancré sur les pages standalone obsolètes regl-ok/regl-err et héritait du chrome de S1 (finding daté 2026-12-21, `evidence-e05-req03-04-05-ping-connexion/NOTES.md`).
- Source conflict: EXPERIENCE.md (« Bandeau commun bas ») et le wording initial de E05-REQ-06 disent « bas » ; le comp approuvé + la demande Gilles 2026-12-16 (commentaire `dashboard-native.html`, capture regfloat.png) placent la ligne en tête. La décision 2026-12-21 (alignement sur regfloat.png) tranche la surface en faveur du comp ; wording de E05-REQ-06 corrigé ici en conséquence ; le wording d'EXPERIENCE.md et de mcp-settings-spec.md a suivi le 2026-12-21 (commit 0034ee4, « bandeau commun en tête ») — conflit clos de tous les côtés.
- Clôture vérifiée par Sofia le 2026-12-22 contre les preuves d'implémentation via session Bionic indépendante en lecture seule (sections Tree + Closure), confirmation utilisateur (« oui », Gilles) : E05-REQ-01..08 livrés (commits 5fab0f6 → 3efb5e5, alignement regfloat 7b2aa14 + b365dbd), stories 3.1/3.2/3.3 done ; INV-1 prouvée par journaux stub (un GET /v1/models par clic), INV-2 par les trois états honnêtes capturés. Findings différés acceptés par Gilles le 2026-12-22 avec suivi : F6 (trois états ping non rejoués sur le binaire livré — injection pointeur hors service en environnement de test, medium) et F-C (blend translucide sur-saturé, préexistant, medium). Rétro de l'epic non lancée — proposition bmad-retrospective valable si Gilles le demande. Conséquence : l'initiative-native-views est cloturable.