---
id: 18
type: bug
title: "Le reader gate-capacité lit config.toml sans stripper les guillemets — config quotée = URL/modèle corrompus côté engine (famille bug 5)"
parent: none
covers: []
invariants: []
context:
  - bmad-engine/src/gate.rs
  - bmad-engine/tests/gate.rs
  - _bmad-output/backlog/bug-parser-config-guillemets-url-invalide.md
after: []
assignee: ""
refined: true
hitl: false
risk: low
severity: P2
---

# Le reader gate-capacité lit config.toml sans stripper les guillemets — config quotée = URL/modèle corrompus côté engine (famille bug 5)

## Description

Même famille que le bug backlog 5 (corrigé côté app par `e672a07` : `reglages::parser` strippe une
paire de guillemets identiques environnants). Ce reader engine ne l'a pas :
`bmad-engine/src/gate.rs::lire_config_plate` lit le même `config.toml` plat en LECTURE seule
(`config_app_lue` → binaire `gate-capacite`) avec uniquement `trim()` — une config écrite quotée à
la main (idiome TOML, fichier `.toml`) y charge `url` / `modele` littéraux guillemets compris → les
sondes de capacité du gate tapent une URL/modèle corrompus (verdict faux « Injoignable » ou modèle
non résolu), alors que l'app elle-même charge désormais proprement la même config.

## Reproduction

Vérifiée par lecture de code le 2026-12-28 (revue thorough du bug 5, lens intent-alignment R1b) ;
le symptôme runtime reste à confirmer par l'implémenteur :

1. Écrire un `config.toml` quoté dans un `XDG_CONFIG_HOME` isolé (`url = "http://127.0.0.1:1234/v1"`,
   `modele = 'qwen4-test'`).
2. Lancer le binaire gate-capacité (`cargo run -p bmad-engine --bin gate-capacite`) avec ce XDG.
3. Attendu : sondes sur l'URL/le modèle propres. Actuel (code) : `lire_config_plate` ne trimme que →
   valeurs littérales guillemets compris → sondes corrompues → verdict faux ou erreur « modèle non
   résolu ».

## Cause Hypothesis

Asymétrie non propagée : le correctif du bug 5 (strip défensif au parse) n'a pas été porté sur
`lire_config_plate`. Décision de forme AU TICKET : duplication du `strip_guillemets` (~10 lignes)
dans `gate.rs` (precedent repo : duplication module-local volontaire, zéro couplage inter-crates —
cf. `memoire_projet` / `reglages`) OU consolidation dans `bmad-core` (que bmad-engine dépend déjà de
tirer ; nouveau API publique partagée par trois readers) — recommandation : duplication, la
consolidation étant un refactor séparé. Limites documentées à hériter du bug 5 : UNE paire de
guillemets identiques environnants, ASCII (`"`/`'`), écriture jamais citée.

## Acceptance Criteria

- **GATE-01 — Guillemets strippés au chargement gate :** WHEN une config écrite entre guillemets est
  chargée par le reader gate-capacité, THEN les valeurs `url` et `modele` lues shall être identiques
  aux valeurs écrites, sans guillemets littéraux.
- **GATE-02 — Non-régression config non quotée :** WHEN une config existante non quotée est chargée,
  THEN le comportement livré shall rester inchangé.
- **GATE-03 — Test de regression :** WHEN la suite de tests tourne, THEN un test de régression config
  quotée dans `bmad-engine/tests/gate.rs` shall échouer sans le correctif et passer avec.
- **GATE-04 — Clés ignorées inchangées :** WHEN des clés autres que `url`/`cle_api`/`timeout_s`/`modele`
  (`searxng`, `mcp_serveur`, inconnues) sont présentes, THEN le reader shall continuer à les ignorer
  sans régression.

## References

- parent — none (standalone ; même famille que `_bmad-output/backlog/bug-parser-config-guillemets-url-invalide.md`, corrigé par `e672a07`)
- evidence — `_bmad-output/program-bmastudio-cockpit/deferred-work.md` (entrée « Lecteur frère non
  corrigé », revue thorough bug 5, lens intent-alignment R1b + verification-gap)
- code — `bmad-engine/src/gate.rs` (`lire_config_plate` ≈ l.76-101, `config_app_lue` ≈ l.105),
  `bmad-engine/src/bin/gate-capacite.rs` (usage ≈ l.110), `bmad-engine/tests/gate.rs`
  (`lecteur_config_plate_format_e05` ≈ l.443)

## Notes

- Hors périmètre (defer famille bug 5, déjà consigné à `deferred-work.md`) : commentaires en ligne
  après valeur, séquences d'échappement internes, guillemets non-ASCII — le format plat n'est pas un
  vrai lecteur TOML ; les traiter serait un changement de format (risque URLs fragment `#`).
- Pas de surface UI (binaire sans fenêtre) → pas de revue visuelle AGENTS.md requise ; le dire
  explicitement au log de revue du build.
- Ticket ouvert par Gilles le 2026-12-28 après la revue thorough du bug 5 ; le coding aura lieu dans
  une session séparée.