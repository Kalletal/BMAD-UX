---
id: 2
type: story
title: "Un test de connexion honnête en un clic"
parent: epic-reglages-inference
covers: [E05-REQ-03, E05-REQ-04, E05-REQ-05]
invariants: [INV-1, INV-2]
context: [_bmad-output/solution-design-bmastudio-cockpit/sally-brief-connexion-inference.md, _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md]
after: [1]
refined: true
hitl: false
risk: medium
---

# Un test de connexion honnête en un clic

## Description

Le seul appel réseau du P2, intégralement au contrat Sally figé : le bouton unique « Tester la connexion » émet exactement un `GET /v1/models` côté Rust (reqwest, timeout 30 s) — zéro requête modèle, le ping est gratuit et n'enfreint pas INV-1. Trois états uniques réutilisent les dots E03 : accent pulsé pendant le test, « Connecté » vert avec latence sur preuve du succès, « Injoignable » rouge avec wording chaud par cas et Réessayer. La liste des modèles réellement chargés s'affiche telle que rendue par le ping ; le défaut se choisit uniquement dedans — zéro saisie libre.

## Requirements

- **E05-REQ-03 — Ping unique et gratuit :** WHEN « Tester la connexion » est actionné, THEN côté Rust (reqwest) exactement un `GET /v1/models` part avec le timeout de 30 s ; aucune requête modèle n'est déclenchée par ce flux (INV-1).
- **E05-REQ-04 — Trois états uniques :** WHEN le ping tourne, THEN « Test en cours » = accent pulsé + bouton désactivé ; IF succès, THEN « Connecté » vert + latence affichée ; IF échec, THEN « Injoignable » rouge avec wording chaud par cas + Réessayer (INV-2).
- **E05-REQ-05 — Liste vérifiée zéro saisie libre :** WHEN le ping rend la liste des modèles réellement chargés, THEN elle est affichée telle quelle et le modèle par défaut se choisit uniquement dedans — aucune saisie libre possible.

## Invariants & Boundaries

- Binding invariants : `INV-1` (zéro token — aucun appel modèle dans ce flux), `INV-2` (« Connecté » = preuve du ping + latence ; échec ≠ impasse).
- Must not change : contrat FIGÉ ne pas rouvrir (wordings, états, un seul bouton) ; champs et persistance hérités de S1 sans modification ; activateurs réseau hors ce flux — SearXNG/mcp restent inertes jusqu'à P5.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| [E05-REQ-03] | Clic « Tester la connexion » avec LM Studio lancé ; observation réseau côté serveur/logs Rust | Exactement un `GET /v1/models` émis, timeout 30 s appliqué (serveur muet → échec au bout de 30 s, pas avant) ; zéro autre requête modèle observée (INV-1) | Démo build réel + capture logs/reqwest (AGENTS.md) |
| [E05-REQ-04] | Trois scénarios : ping en vol / LM Studio lancé / serveur arrêté ou mauvaise URL | Accent pulsé + bouton désactivé pendant le test ; « Connecté » vert + latence ms affichée sur succès ; « Injoignable » rouge + wording chaud adapté au cas + Réessayer opérationnel sur échec (INV-2) — trois captures distinctes | Démo build réel ×3 scénarios, captures dans le plan (AGENTS.md) |
| [E05-REQ-05] | Ping réussi ; tentative de définir un modèle par défaut | Liste = exactement les modèles rendus par `/v1/models` (ids bruts, tri rendu par le serveur tel quel) ; sélection uniquement par clic dans la liste — champ texte inerte/inexistant pour le choix du modèle | Démo build réel + capture liste + revue UX contre contrat figé |

Verify: brancher LM Studio et le voir passer « Connecté » avec latence réelle, l'arrêter et voir « Injoignable » dire quoi faire avec Réessayer — trois états capturés dans le plan (`AGENTS.md`), aucune requête modèle jamais émise.

## References

- parent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-native-views/tickets/epic-reglages-inference/epic-reglages-inference.md, section Requirements
- contract FIGÉ — _bmad-output/solution-design-bmastudio-cockpit/sally-brief-connexion-inference.md (flux complet : ping, trois états, liste vérifiée ; ne pas rouvrir)
- ux-system — _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md, section Réglages → Serveur d'inférence
- solution-design — _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md, sections Intégration (flux connexion inférence) + Configuration modèles

## Notes

- Decision: 2026-12-19 — raffinée au complet dans la session PO ; découpe S1/S2 approuvé Gilles. after = [1] : la fenêtre et les champs pré-remplis portent le bouton de test.
- Report S1→S2 (décision Gilles 2026-12-20) : trousseau OS reporté — S1 persiste la clé API en clair dans $XDG_CONFIG_HOME/bma-studio/config.toml (option A) ; reprendre ici si le contrat l'exige, champs/persistance de S1 hérités sans modification.
- Report 3.2→3.3 (décision Gilles 2026-12-21) : la surface construite ici sera refaçonnée au comp approuvé regfloat.png par la story 3.3 (E05-REQ-08), après clôture/commit de ce ticket — hors périmètre de 3.2 ; les trois états et l'INV-1/INV-2 restent la référence de non-régression pour 3.3.
- Decision: 2026-12-21 — acceptation et clôture par Gilles : trois états + liste vérifiée + INV-1/INV-2 prouvés sur build réel (captures S1→S6 + journaux stub, `evidence-e05-req03-04-05-ping-connexion`, loopback EDIT_INVALIDATION inclus) ; l'écart visuel vs comp approuvé `regfloat.png` est hors périmètre de ce ticket — porté par 3.3 (E05-REQ-08).
