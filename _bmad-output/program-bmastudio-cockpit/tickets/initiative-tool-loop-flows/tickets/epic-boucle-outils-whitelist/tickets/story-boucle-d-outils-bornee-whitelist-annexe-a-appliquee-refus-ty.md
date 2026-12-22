---
id: 3
type: story
title: "Boucle d'outils bornée : whitelist Annexe A appliquée, refus typés tracés jamais exécutés, budget par appel interne"
parent: epic-boucle-outils-whitelist
covers: [E08-REQ-01, E08-REQ-02, E08-REQ-03, E08-REQ-04, E08-REQ-05, E08-REQ-06, E08-REQ-07, E08-REQ-08, E08-REQ-09, E08-REQ-10, E08-REQ-11, E08-REQ-12, E08-REQ-13, E08-REQ-19, E08-REQ-20, E08-REQ-21]
invariants: [INV-1, INV-2, INV-3]
context: [bmad-core/src/wire.rs, bmad-core/src/ledger.rs, bmad-engine/src/lib.rs, bmad-engine/src/gate.rs, bmad-engine/tests/integration.rs, bmad-ui/src/chat.rs, _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/EXPERIENCE.md]
after: [1]
refined: true
hitl: false
risk: high
---

# Boucle d'outils bornée : whitelist Annexe A appliquée, refus typés tracés jamais exécutés, budget par appel interne

## Description

Sur un geste explicite, et sur le châssis de tour robuste livré par S1, le moteur mène un tour à appels internes bornés : chaque appel d'outil est validé puis exécuté dans la whitelist Annexe A cœur, son résultat rendu au fil — hors whitelist, refus typé tracé au ledger, jamais exécuté. L'approbation destructrice (S4) et le pilote bout en bout (S5) poseront sur cette boucle.

## Requirements

- **E08-REQ-01 — Tour borné :** WHEN un geste explicite lance un tour, THEN le moteur shall mener appels internes et exécutions d'outils bornés jusqu'au texte final ou arrêt typé.
- **E08-REQ-02 — Zéro outil involontaire :** IF aucun geste explicite n'a lancé le tour, THEN le moteur shall n'exécuter aucun appel d'outil.
- **E08-REQ-02 — Outils nés du modèle :** WHEN une commande UI ou une reprise est émise, THEN le moteur shall n'exécuter aucun outil — seuls les `tool_calls` du modèle ouvrent un appel.
- **E08-REQ-03 — Whitelist fermée :** le moteur shall exposer au modèle uniquement `read_file`, `glob`, `write_artifact`, `run_script` et `update_state` — jamais d'outil shell générique.
- **E08-REQ-04 — Chemin hors racine :** IF un chemin d'appel résout hors de la racine projet, THEN le moteur shall refuser typé `hors_racine`, tracer au ledger et ne jamais exécuter.
- **E08-REQ-05 — Écriture confinée :** IF `write_artifact` cible hors `_bmad-output/**`, THEN le moteur shall refuser typé `hors_whitelist_ecriture`, tracer et ne jamais exécuter.
- **E08-REQ-06 — Schéma typé :** WHEN un appel d'outil est soumis, THEN le moteur shall le valider par struct d'arguments typée avant toute exécution.
- **E08-REQ-06 — Champs inconnus refusés :** IF les arguments portent un champ inconnu ou un schéma invalide, THEN le moteur shall refuser typé `schema_invalide` et tracer.
- **E08-REQ-07 — argv, jamais shell :** le moteur shall exécuter `run_script` uniquement en `uv run` sur scripts whitelistés, argv array validé.
- **E08-REQ-07 — Aucune concaténation :** le moteur shall jamais concatérer de chaîne shell depuis le modèle ni l'UI — aucun shell invoqué.
- **E08-REQ-08 — Mutation interdite :** IF `run_script` vise une mutation (`tickets.py` hors sous-commandes lecture), THEN le moteur shall refuser `mutation_interdite` et tracer.
- **E08-REQ-09 — Refus rendu au modèle :** WHEN un garde-fou refuse un appel, THEN le moteur shall rendre le refus typé au modèle comme résultat d'outil — jamais un silence.
- **E08-REQ-10 — Plafonds honnêtes :** le moteur shall borner lectures, glob et sorties de scripts, avec marqueur explicite de troncature — jamais silencieuse.
- **E08-REQ-11 — Borne d'appels par tour :** WHEN un tour dépasse sa borne d'appels d'outils (16), THEN le moteur shall s'arrêter typé `limite_outils` et tracer `turn_error`.
- **E08-REQ-12 — Budget par appel interne :** WHEN chaque appel interne est émis, THEN le moteur shall vérifier le budget 16 384 du fil complet.
- **E08-REQ-12 — Échanges en vol entiers :** le moteur shall conserver entiers les échanges outils en vol — jamais tronqués.
- **E08-REQ-12 — Dépassement coupé :** IF le budget est dépassé, THEN le moteur shall s'arrêter typé `budget` et tracer au ledger.
- **E08-REQ-13 — Usage cumulé honnête :** WHEN un tour finit, THEN le ledger shall porter l'usage cumulé et le nombre d'appels de tous ses appels internes.
- **E08-REQ-13 — Compteur UI inchangé :** le compteur UI shall garder la quantité « completion seule » — inchangée.
- **E08-REQ-19 — Trace corrélée :** WHEN un appel d'outil est soumis, THEN le moteur shall tracer `tool_call` + `tool_result` corrélés par tour et appel.
- **E08-REQ-19 — Contenu jamais loggé :** le ledger shall porter cible et octets d'un artefact — jamais son contenu ; envelope `v:1` conservée.
- **E08-REQ-20 — Événements additifs :** le moteur shall émettre `OutilAppele`, `OutilTermine` et `ApprobationRequise` — additifs, readers et consommateurs existants intacts.
- **E08-REQ-21 — Chat muet (V6) :** le chat shall afficher aucune bulle ni chip d'outil en P4 — la preuve reste le watch.
- **INV-3 — Trace sur disque :** le moteur shall écrire la trace d'outils directement au ledger JSONL sur disque — filesystem, base de données.

## Invariants & Boundaries

- Binding invariants : `INV-1` — Zéro token (outil né uniquement d'un tour lancé par geste) ; `INV-2` — Jamais de faux vert (refus typés, événements à payload réel) ; `INV-3` — Le filesystem est la base de données (trace ledger sur disque).
- Must not change : requête chat byte-identique quand `tools` absent (discipline additive E07) ; `gate.rs` n'exécute jamais d'outil ; readers ledger E06 (kinds inconnus ignorés) ; vocabulaire dots et wordings figés E06.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| [E08-REQ-01/13] | Tour stub avec frames `tool_calls` | Appel → résultat `role:"tool"` au fil → texte final ; `turn_done` porte usage cumulé + nombre d'appels | Test moteur (harnais stub étendu) |
| [E08-REQ-02] | Commande UI ou reprise hors tour gesture | Aucun appel d'outil exécuté | Test négatif |
| [E08-REQ-03/06] | Outil hors whitelist ; arguments à champ inconnu | Refus typé `schema_invalide` tracé, jamais exécuté | Matrice de refus (fixtures core) |
| [E08-REQ-04/05] | Chemin hors racine ; `write_artifact` hors `_bmad-output/**` | Refus `hors_racine` / `hors_whitelist_ecriture` tracés, jamais exécutés | Matrice de refus + relecture ledger |
| [E08-REQ-07/08] | `run_script` mutation (`tickets.py mark`) ; script hors whitelist | Refus `mutation_interdite` / `script_non_whiteliste` ; exécutions saines en `uv run` argv array | Test moteur (scripts factices sous racine temp) |
| [E08-REQ-09] | Refus de garde-fou sur un appel | Refus typé rendu au modèle comme résultat d'outil — jamais un silence | Test moteur |
| [E08-REQ-10] | Lecture, glob ou sortie de script au-delà des plafonds | Troncature avec marqueur explicite — jamais silencieuse | Test fixtures |
| [E08-REQ-11] | Tour dépassant la borne 16 | Arrêt typé `limite_outils` + `turn_error` tracé | Test moteur (surcharge `OptionsMoteur`) |
| [E08-REQ-12] | Fil complet sous 16 384 avec échanges outils en vol | Vérification par appel interne ; arrêt typé `budget` ; échanges en vol conservés entiers | Test moteur |
| [E08-REQ-19] | Appel soumis au dispatch | `tool_call` + `tool_result` corrélés ; contenu d'artefact absent du ledger ; `v:1` tenu | Relecture ledger (`cat` + jq) |
| [E08-REQ-20] | Événements émis pendant un tour | Readers et consommateurs existants intacts (discipline additive testée) | Test moteur |
| [E08-REQ-21] | `OutilAppele` / `OutilTermine` reçus par le chat | Bulles ignorées, aucune chip affichée ; requête chat byte-identique sans `tools` | Test chat + test wire |

Verify: `cargo test` workspace — matrice de refus sur fixtures et tours moteur sur stub verts ; ledger d'un tour outil relisible brute (`cat` + jq) avec couples `tool_call`/`tool_result` corrélés.

## References

- parent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-boucle-outils-whitelist/epic-boucle-outils-whitelist.md, section Requirements (E08-REQ-01..13, E08-REQ-19..21)
- architecture — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-boucle-outils-whitelist/arch-epic-boucle-outils-whitelist/arch-epic-boucle-outils-whitelist.md (AD-9 seam de dispatch, AD-10 borne d'appels, AD-11 point d'application unique, AD-12 garde-fous durs, AD-14 ledger/événements additifs, AD-20 budget sous outils)
- contract — _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md (Annexe A cœur whitelist P4 + Operational and security posture : « every command leaves as text »)
- design — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/EXPERIENCE.md#activite-des-outils--arbitrage-watch-seul (V6 [ADOPTED] — watch seul, chips différés P5)

## Notes

- Contrôle au-delà des critères (risque high) : l'audit lecture-écriture de chaque script whitelisté est relu en revue contre l'Annexe A, verdict consigné — tout script mutateur trouvé dans la whitelist bloque la story.