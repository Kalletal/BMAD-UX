---
id: 5
type: bug
title: "Le parser de config ne strippe pas les guillemets écrits par le serializer — URL chargée invalide, round-trip Réglages cassé"
parent: none
covers: []
invariants: []
context:
  - bmad-ui/src/reglages.rs
  - _bmad-output/evidence-e08-s4-approbation/README.md
after: []
assignee: ""
refined: true
hitl: false
risk: low
severity: P2
---

# Le parser de config ne strippe pas les guillemets écrits par le serializer — URL chargée invalide, round-trip Réglages cassé

## Description

Le serializer de config écrit les valeurs entre guillemets (`url = "http://…"`) alors que le parser ne les strippe pas au chargement : la valeur est lue littérale, guillemets compris. Conséquence observée pendant la revue visuelle E08 S4 (finding F4, 2026-12-23 — hors périmètre S4 mais réel) : le moteur POST sur une URL invalide → « LM Studio semble éteint » sans aucune connexion TCP. L'édition du champ URL en Réglages persiste la valeur corrompue — round-trip cassé : tout utilisateur qui touche le champ se retrouve avec une config rechargée invalide. Contournement connu : config non quotée écrite à la main, ne jamais éditer le champ en live.

## Reproduction

1. Écrire un `config.toml` avec `url = "http://127.0.0.1:1234"` (guillemets, idiom du serializer) et lancer l'app avec cette config (`cargo run -p bmad-ui`).
2. Attendu : l'URL chargée sans guillemets, l'app se connecte ; actuel : « LM Studio semble éteint », zéro connexion TCP (URL littérale = guillemets compris).
3. Variante Réglages : éditer le champ URL en Réglages puis recharger — la valeur persistée est corrompue (round-trip cassé).
4. Preuve : finding F4 du README evidence E08 S4 (revue visuelle, 2026-12-23 ; captures v5-21/23/24 citées au README, session revue). Parser/serializer : `bmad-ui/src/reglages.rs`.

## Cause Hypothesis

Asymétrie serializer/parser dans `bmad-ui/src/reglages.rs` : le serializer quote les valeurs, le parser ne strippe pas les guillemets au chargement (lecture littérale). Aucune prescription de correctif ici — l'implémenteur tranchera la forme (strip au parse vs écriture non quotée) ; le round-trip doit être une identité.

## Acceptance Criteria

- **BUG-01 — Guillemets strippés au chargement :** WHEN une config écrite entre guillemets est chargée, THEN la valeur lue shall être identique à la valeur écrite, sans guillemets littéraux.
- **BUG-02 — Round-trip Réglages identité :** WHEN Gilles édite le champ URL en Réglages et recharge l'app, THEN la valeur persistée shall être strictement identique à la valeur saisie.
- **BUG-03 — Test de regression :** WHEN la suite de tests tourne, THEN un test round-trip (écriture → relecture) shall échouer sans le correctif et passer avec.
- **BUG-04 — Non-régression config non quotée :** WHEN une config existante non quotée est chargée, THEN le comportement livré shall rester inchangé (le contournement actuel continue de fonctionner).

## References

- parent — none (standalone ; finding de la revue visuelle E08 S4, hors périmètre de l'épopée)
- evidence — _bmad-output/evidence-e08-s4-approbation/README.md, section « Findings » F4 (2026-12-23)

## Notes

- Assumption : severity P2 — borné par le contournement (config non quotée à la main), mais un round-trip qui corrompt la config est un piège pour tout utilisateur des Réglages ; Gilles peut remonter. Entrée backlog créée sur feu vert Gilles 2026-12-23 (revue visuelle S4).
## Triage sweep 2026-12-26 (mandat global Gilles — best-effort, sous clôture programme)

- Disposition : **defer → sweep correctif dédié** (P2, refined, sans plan). Vérifié NON impacté par E13 S2 (round-trip app = identité brute→brut, pincé par `url_searxng_aller_retour`) ; le bug vise les configs ÉCRITES quotées à la main (scalaire brut vs vrai lecteur TOML — famille `#`/guillemets/sauts de ligne, cf. evidence E13 S3 F3/R3). Correctif = strip des guillemets au parse OU citation au serialize — décision de forme au ticket ; risque de régression sur les configs existantes de Gilles à mesurer avant patch.
