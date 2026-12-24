---
title: 'Compaction moteur au-delà du budget calibré (AD-21)'
type: feature
ticket: 1
created: '2026-12-24'
status: built
baseline_revision: '76b5024ec553286de07f3feb1847063e929fe93e'
route: full
route_source: auto
risk: medium
review: thorough
review_source: pinned
lenses_ran: [blind-hunter, edge-case-hunter, verification-gap, intent-alignment]
review_loop_iteration: 0
context:
  - bmad-engine/src/lib.rs
  - bmad-engine/tests/integration.rs
  - bmad-core/src/ledger.rs
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-compactage-contexte/decision-record-compactage-contexte/decision-record-compactage-contexte.md
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E11-REQ-01, E11-REQ-02, E11-REQ-03, INV-1, INV-3

**Problem:** le gate budget AD-6/AD-20 assemble sur `est_tokens` ((chars+2)/3) qui sous-estime ×2,5
les contextes riches en `tool_calls` : le délestage ne part jamais et le tour meurt en `flux_budget`
en plein stream (bug id 9, démo E09 S3). Aucun compactage n'existe.

**Approach:** contrat AD-21 [ADOPTED] — mesure corrigée (`est × facteur`, initial ×2.5 auto-calibré
sur `usage.prompt` bornes [1 ; 4]) au gate ET au trigger ; à CHAQUE appel interne au-delà du seuil
(défaut 93,75 % du budget), compactage HYBRIDE à progression garantie (délestage puis résumé par le
modèle du tour, queue récente verbatim) ; événement typé `compactage` au ledger, ledger jamais
réécrit (INV-3), zéro appel modèle hors tour lancé (INV-1).

## Boundaries & Constraints

**Always:**
- INV-1 — zéro token hors geste : le compactage s'évalue uniquement DANS un tour lancé par
  `Envoyer` ; le résumé est émis dans ce tour, jamais en tâche de fond.
- INV-3 — le filesystem est la base de données : ni réécriture ni purge du ledger ;
  `session.historique` et le fichier restent intacts — seul le contexte ENVOYÉ compactionne.
- AD-21 [ADOPTED] fait foi (méthode, automatisme, seuils, mesure) ; la story contracte le
  comportement observable (acheve, typé, ledger intact).

**Never:**
- Modifier `est_tokens` elle-même (non-goal — c'est la règle appliquée à son résultat qui change).
- Toucher `bmad-ui/` ni étendre `EngineCommand::Configurer` (knobs Réglages + affichage = S2) ;
  les knobs S1 vivent côté moteur (défets AD-21 + surcharges `OptionsMoteur` de test).
- Changer le gate sous budget en deçà du seuil, les wordings figés E06/E08, ni `lib.rs` hors chemin
  d'assemblage. Compactage inter-sessions, purge/rotation de ledgers, knob « modèle de résumé ».
- Écrire au ticket ou fermer le bug id 9 par un outil de ticket (hors lane de ce build).

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| E11-REQ-01 | Contexte au-delà du seuil (défaut 93,75 %, réglable) — skill volumineux simulé, harnais stub | Total corrigé > seuil à un appel interne | HYBRIDE : délestage d'abord, résumé par le modèle du tour en second recours, queue récente verbatim, garantie de progression — tour achevé, zéro `flux_budget` | Résumé inutile ou échec → durcissement du délestage, jamais d'exit mort ; seul un cœur incompactable (system seul / message courant seul au-dessus du budget) garde l'arrêt typé `budget` |
| E11-REQ-02 | Appels internes successifs, sous puis au-delà du seuil | Chaque appel interne re-évalue | Compactage à CHAQUE appel interne au-delà du seuil uniquement ; compte corrigé (×2.5 initial + auto-calibration `usage.prompt` [1 ; 4], jamais < 1) ; zéro appel modèle hors tour lancé (INV-1) | `usage` absent (estimation-seule) → pas de calibration ce pas-là, jamais de faux comptage |
| E11-REQ-03 | Relecture ledger après compactage | `lire_ledger` / cat+jq | Historique JSONL complet intact (INV-3) + événement typé `compactage` (méthode `delestage_seul`/`resume`, comptes avant/après, tokens gagnés, tour, appel interne) — source de vérité V10 | Écriture impossible → ligne loguée, session continue (idiome `LedgerWriter`) |
| Régression | Tour sous budget inchangé | Compte corrigé ≤ seuil | Aucune compactage superflue, fil identique — suite E06/E08/E09 verte | Les deux fixtures E08 sous budget SERRÉ (60/120) sont recalées pour préserver leur INTENT (Design Notes) |
</frozen-after-approval>

## Code Map

- `bmad-engine/src/lib.rs` -- `est_tokens` (L~765, pure — NE PAS modifier) ; `assembler_tour`
  (L~787-807 : délestage par paires + échanges en vol entiers + `None` = arrêt typé — chemin à
  amender) ; `tour()` (gate à CHAQUE appel interne L~870, POST SSE, dispatch, `echouer`) ;
  `OptionsMoteur` (idiome surcharges de test) ; `BUDGET_TOKENS` = 16 384 ; `lire_ledger`.
- `bmad-core/src/ledger.rs` -- enum `Details` (tag serde `kind`) : ajouter `Compactage` ; les
  readers ignorent déjà les kinds inconnus (test `readers_ignorent_les_kinds_outil` à étendre).
- `bmad-core/src/wire.rs` -- `MessageWire`, `RequeteTour` (stream:true + tools) — l'appel de résumé
  aura SA PROPRE forme JSON (stream:false, `max_tokens` plafonné, SANS tools).
- `bmad-engine/tests/integration.rs` -- `stub()` (L~126, discrimination par marqueur du corps),
  `harnais_avec` (L~2284), `frames_sse`/`reponse_texte`/`reponse_tool_calls`, `USAGE_FIXTURE`,
  `kinds()` ; cas budget : `branche_budget_tour_echoue_type` (L~2113),
  `budget_depassement_arret_type` (L~3060),
  `budget_echanges_en_vol_entiers_paires_anciennes_tronquees` (L~3096).
- À NE PAS TOUCHER : `bmad-engine/src/gate.rs`, `bmad-ui/src/main.rs` (`Configurer` L633/912 — S2).

## Tasks & Acceptance

**Execution:**
- [x] `bmad-core/src/ledger.rs` -- variante `Details::Compactage { tour, appel, methode, avant_est, apres_est, usage_prompt (Option), tokens_gagnes }` (kind `compactage`) + tests schéma (vocabulaire, optionnels absents quand None, readers intacts).
- [x] `bmad-engine/src/lib.rs` -- constantes AD-21 (seuil 93,75 %, facteur initial ×2.5, bornes [1 ; 4], plafond de résumé en tokens) + surcharges `OptionsMoteur` (seuil %, méthode, automatisme, facteur initial — surface de test).
- [x] `bmad-engine/src/lib.rs` -- mesure corrigée : estimation du contexte ASSEMBLÉ (messages + specs outils) × facteur ; après chaque appel interne portant `usage.prompt`, recalage = usage.prompt ÷ estimation d'avant-envoi, clamp [1 ; 4] ; usage absent → pas de recalage.
- [x] `bmad-engine/src/lib.rs` -- compactage hybride dans le chemin d'assemblage : à chaque appel interne, délestage (idiome existant, comptes corrigés) puis si nécessaire résumé par le modèle du tour (instructions fixes + `max_tokens` plafonné, SANS tools, `select!` + idle borné) ; queue récente verbatim, échanges `tool_calls`/`tool` jamais coupés (AD-20) ; garantie de progression : résumé sans réduction → durcissement du délestage, terminaison bornée ; arrêt typé `budget` réservé aux cœurs incompactables.
- [x] `bmad-engine/src/lib.rs` -- contexte compacté mémorisé PAR TOUR (état local à `tour()`, jamais `session.historique`) : les appels suivants repartent du contexte compacté ; ligne `compactage` au ledger à chaque compactage effective ; usage + compteur d'appels du résumé ajoutés honnêtement à `turn_done`.
- [x] `bmad-engine/tests/integration.rs` -- matrice E11 : tour au-delà du seuil acheve via compactage (stub simulant skill volumineux + résumé discriminé au corps), zéro `flux_budget` ; compactage à CHAQUE appel interne au-delà du seuil uniquement + zéro appel hors tour (INV-1, listings avant/après) ; relecture `lire_ledger` : intégral + `kind:"compactage"` complet ; calibration dans [1 ; 4], jamais < 1 ; automatisme désactivé → pas de résumé ; `delestage_seul` → arrêt typé si incompactable.
- [x] `bmad-engine/tests/integration.rs` -- recalle les deux fixtures E08 sous budget SERRÉ (`budget_depassement_arret_type` 60→200, `budget_echanges_en_vol_entiers_paires_anciennes_tronquees` 120→2000) pour préserver leur intent ; `branche_budget_tour_echoue_type` inchangé (cœur incompactable).
- [x] `bmad-engine/src/lib.rs` -- tests unitaires purs du noyau de compactage (point de coupe échanges entiers, progression monotone, cœur incompactable).

**Acceptance Criteria:**
- E11-REQ-01: WHEN le contexte assemblé dépasse le budget calibré (seuil AD-21, défaut 93,75 %, réglable), THEN le moteur shall compacter selon AD-21 et le tour shall achever avec un contexte sous budget — aucun arrêt `flux_budget` n'interrompt un tour compactable.
- E11-REQ-02: le compactage shall se déclencher automatiquement à chaque appel interne au-delà du seuil, sans geste, jamais hors d'un tour lancé (INV-1) ; la mesure shall être le compte corrigé (×2.5 initial, auto-calibration `usage.prompt` [1 ; 4]).
- E11-REQ-03: le compactage shall laisser le ledger JSONL complet (INV-3) et consigner un événement typé `compactage` (méthode, comptes avant/après, tokens gagnés, tour, appel interne).
- Régression: un tour dont le compte corrigé reste sous le seuil shall produire exactement le fil d'aujourd'hui — suite E06/E08/E09 verte.

## Implementation Notes

(vides à la planification — append-only pendant l'implémentation)

- 2026-12-24 — `bmad-core/src/ledger.rs` : variante `Details::Compactage { tour, appel, methode,
  avant_est, apres_est, usage_prompt (Option), tokens_gagnes }` (kind `compactage`, snake_case) ;
  tests schéma additifs (`compactage_schema_et_optionnels`, readers étendus : `compactage` ignoré
  comme les kinds outil — `resume_session`/`relire_fil` intacts).
- 2026-12-24 — `bmad-core/src/wire.rs` : `RequeteResume` — forme JSON PROPRE de l'appel de résumé
  (`stream:false`, `max_tokens`, SANS `tools` ni `stream_options`) + test de forme. Exporté depuis
  `bmad-core`.
- 2026-12-24 — `bmad-engine/src/lib.rs` : constantes AD-21 (`SEUIL_COMPACTAGE_DEFAUT` 0.9375,
  `FACTEUR_SECURITE_INITIAL` 2.5, bornes [1 ; 4], `PLAFOND_RESUME_TOKENS` 1024,
  `QUEUE_VERBATIM_RESUME` 6, `INSTRUCTIONS_RESUME` fixes) + enum `MethodeCompactage` + surcharges
  `OptionsMoteur` (`seuil_compactage`, `methode_compactage`, `automatisme_compactage`,
  `facteur_initial`). `assembler_tour` remplacé par le noyau PUR de compactage : `est_message`,
  `est_corrige`, `recalibrer_facteur`, `plages_echanges`/`dans_echange` (AD-20), `delestage`
  (mode gardé/non gardé), `point_de_coupe_resume`, `appliquer_resume`, `usage_cumule_suivant`,
  `appeler_resume` (seul point réseau — dans `tour()`, INV-1 par construction).
- 2026-12-24 — décision d'implémentation : le délestage de phase 1 est GARDÉ en mode hybride
  (il préserve la dernière unité de la partie ancienne pour le résumé — évite la « perte
  d'historique aveugle » condamnée par AD-21 quand le résumé aurait la préserve) ; le
  durcissement (passe non gardée, messages seuls) vient APRÈS un résumé inutile/jeté/échoué —
  progression monotone garantie, terminaison bornée, zéro exit mort. Le résumé rejeté (pas de
  réduction) est jeté ; le résumé accepté rejoint le contexte en `role:"system"` libellé
  « résumé compacté de l'historique ancien », jamais au ledger ni dans `session.historique`.
- 2026-12-24 — `tour()` : contexte de travail mémorisé PAR TOUR (état local, les appels suivants
  repartent du contexte compacté) ; gate sur le compte CORRIGÉ (messages + specs outils × facteur)
  à CHAQUE appel interne ; auto-calibration après chaque appel porteur d'`usage.prompt`
  (estimation d'avant-envoi RECALÉE sur le contexte effectif post-compactage — Constats b) ;
  usage + compteur d'appels du résumé ajoutés honnêtement à `turn_done` ; ligne `compactage` au
  ledger à chaque compactage effective (append-only, INV-3) ; arrêt typé `budget` réservé aux
  cœurs incompactables (message enrichi « cœur incompactable »).
- 2026-12-24 — tests : 5 cas E11 (`e11_tour_au_dela_du_seuil_acheve_via_compactage`,
  `e11_compactage_a_chaque_appel_interne_au_dela_du_seuil`,
  `e11_calibration_dans_bornes_jamais_en_deca_de_un`, `e11_automatisme_desactive_pas_de_resume`,
  `e11_delestage_seul_incompactable_arret_type`) + 6 tests unitaires purs du noyau (mesure et
  calibration bornée, délestage à paires/échanges entiers, progression monotone, délestage gardé,
  point de coupe sur unités complètes, cœur incompactable). Vérification manuelle `cat`+`jq` sur
  un ledger compacté réel : historique intégral APRÈS compactage (INV-3), ligne
  `kind:"compactage"` complète (methode `resume`, avant/après, `usage_prompt`, `tokens_gagnes`,
  tour, appel), résumé ABSENT du ledger.
- 2026-12-24 — revue visuelle AGENTS.md : S1 ne touche AUCUN rendu UI (lane moteur pure —
  `bmad-ui/` et `Configurer` intacts) ; la vérification visuelle du compactage est portée par S2
  (affichage V10, branché sur la ligne `compactage`) et S3 (preuve hitl E11-REQ-06) — consigné
  explicitement ici, jamais omis en silence.

## Plan Change Log

(vide — peuplé par step-04)

- 2026-12-24 — Recalage des fixtures E08 sous budget SERRÉ : les valeurs du plan (60→200 et
  120→2000) sont incompatibles avec la mesure corrigée telle que contractée (specs outils ≈ 1 004
  estimés ≈ 2 510 corrigés à ×2.5, entrant dans le compte ASSEMBLÉ) — un budget de 200 tuerait
  `budget_depassement_arret_type` AVANT le premier POST (plus d'échange tracé), un budget de 2000
  tuerait `budget_echanges_en_vol_entiers_paires_anciennes_tronquees` en cœur incompactable (plus
  de TourFini). Recalés pour PRÉSERVER L'INTENT de chaque fixture : 60→5 000 (arrêt typé après
  échange tracé) et 120→4 000 (paires anciennes tronquées, échanges entiers, tour achevé).
  `branche_budget_tour_echoue_type` inchangé (cœur incompactable) comme prévu.
- 2026-12-24 — Fixture non anticipée par le plan : `plafond_lecture_marqueur_explicite`
  (budget 200 000) — la sortie bornée 256 KiB pèse ≈ 221 000 CORRIGÉS (×2.5) tuerait le tour
  en cœur incompactable ; recalée 200 000→400 000 pour préserver son intent (marqueur rendu au
  modèle, octets au ledger).

## Review Triage Log

Lanes lancées 2026-12-24 (thorough, sessions Bionic indépendantes) : blind-hunter (16 findings),
edge-case-hunter (4), verification-gap (2 gaps + 1 observation), intent-alignment (D1–D8).
Vérifié contre le code à chaque verdict — pas contre le seul rapport.

### Survivants → patch (auto-fix, renvoi à l'implémenteur)

| Finding | Vérdit | Preuve / routage |
|---|---|---|
| BH-1 + EC-1 + EC-2 — knob `seuil_compactage` non borné (négatif/NaN → cast saturé à 0 : compactage à CHAQUE appel, historique pelé jusqu'au cœur ; > 1 : seuil ≥ budget donc l'arrêt typé `budget` — qui vit DANS la branche au-delà du seuil — ne se déclenche plus) | low | Surface `OptionsMoteur` = test/câblage S2 futur ; en production le défet 0.9375 s'applique toujours. Dommage nommé : un câblage S2 ou une surcharge de test silencieusement invalide le garde-fou. `facteur_initial` est clampé, pas le seuil — asymétrie réelle. **Patch** : clamp (0 ; 1], repli sur le défet hors plage/NaN (miroir du facteur). |
| BH-4 + IA-D7 — `usage_prompt` de la ligne `compactage` peut porter le dernier `usage.prompt` d'un appel ANTÉRIEUR sans rapport (délestage seul après un gros POST, ou usage d'un résumé échoué) | low | Champ additif de diagnostic que S2 (V10) lira comme source de vérité ; attribution ambiguë = risque d'affichage trompeur. **Patch** : ne consigner l'usage du résumé que quand la méthode `resume` l'a émis ; sinon absent (jamais de valeur héritée d'un autre appel). |
| BH-8 — comparaisons à facteur MIXTE dans la branche compactage : `apres < apres_delestage` (acceptation du résumé) compare le facteur recalibré APRÈS le résumé au facteur d'AVANT ; le gate de ligne `final_corrige < avant` compare le plus récent au plus ancien | low | Sur un saut de facteur (clamp autorise 2.5→4, cas prouvé par `e11_calibration`), un résumé RÉDUCTEUR peut être rejeté et une ligne omise malgré réduction réelle. Dommage borné (audit/méthode mal attribuée), chemin étroit. **Patch** : recalculer la référence du délestage et `avant` au facteur courant avant de comparer/gater. |
| VG-1 (+ IA-D2, partiellement) — `SortieResume::Echec` (HTTP ≠ 200, timeout, corps illisible, contenu vide) exercé par AUCUN test | medium | Pré-vérifié (règles de preuves du lens) : inverser l'arme vers un arrêt mort fait passer TOUTE la suite. Le contrat figé E11-REQ-01 (« Résumé inutile ou échec → durcissement du délestage, JAMAIS d'exit mort ») est sans garde — une régression silencieuse réintroduirait la classe bug id 9. **Patch** : un test d'intégration (stub : 500/corps non-JSON sur le POST `"stream":false`) — TourFini, ligne `compactage` methode `delestage_seul`, `turn_done.appels` inclut le résumé échoué, zéro `flux_budget`. |
| VG-2 (+ IA-D2) — la garantie de progression (`if apres < apres_delestage`, résumé non-réducteur jeté) n'est verrouillée par aucun test | medium | Pré-vérifié : retirer le garde fait passer toute la suite ; un résumé gonflé (cas Bionic #2784) serait alors injecté dans le contexte envoyé et la ligne dirait `resume` alors que la réduction vient du durcissement. **Patch** : variante de test avec résumé SURDIMENSIONNEL — résumé absent du second corps POST, methode `delestage_seul`. |
| IA-D6 — compactage RÉDUCTEUR suivi d'un arrêt typé `budget` : le `return` de l'arrêt précède l'écriture ledger → aucune ligne `compactage` (fenêtre de perte d'audit sur tour mourant) | low | Scénario étroit (cœur au-dessus du budget après réduction réelle) ; `turn_error` consigne quand même la mort. Le plan contracte « ligne `compactage` à CHAQUE compactage effective ». **Patch** : écrire la ligne avant le `return` d'arrêt typé. |
| BH-12 — commentaire de test surprometteur : `e11_compactage_a_chaque_appel_interne_au_dela_du_seuil` dit « leurs corps sont identiques d'un pas à l'autre » alors que chaque pas AJOUTE l'échange outil au contexte (seul le nombre de paires est asserté) ; idem doc `branche_budget_tour_echoue_type` : « ZÉRO appel modèle (le gate budget précède tout POST) » devenu vrai par scénario (pas en général en Hybride) | low | Cosmétique — doc de test trompeuse pour un futur lecteur/relecteur. **Patch** : reformuler les deux commentaires selon l'invariant réel. |
| BH-16 — `ecrire_historique_reprise` infère user/assistant des préfixes de contenu (`HISTORIQUE`/`GROS-U`) : un renommage silencieux inverse les rôles et corrompt le fixture | low | Hygiène de test ; les tests actuels sont corrects mais le couplage est piégeux. **Patch** : passer les rôles explicitement. |

### Rejetés (faux ou low rejeté — raison en une phrase chacun)

| Finding | Vérdit | Réfutation |
|---|---|---|
| BH-2 + EC-3 — POST de résumé gaspillé sur tour incompactable en Hybride avant l'arrêt typé (idiome « zéro POST » E08 affaibli) | low | Coût borné (un POST plafonné 1 024, dans un tour déjà lancé — INV-1 tient), chemin rare (partie ancienne textuelle + queue > 6 + cœur au-dessus du budget), le tour meurt quand même avec `turn_error` honnête ; le correctif ajouterait un pré-check cœur = logique au-delà d'une correction directe → low rejeté. La nuance doc est reprise dans BH-12. |
| BH-3 — annulation pendant le résumé : tokens dépensés perdus (`Annulee` sans usage) | false | Cohérent avec l'idiome d'annulation EXISTANT : tout tour interrompu est acquitté `partiel + turn_abort` SANS `turn_done` ni `usage_cumule` (la boucle principale fait pareil — l'usage du flux n'arrive qu'au chunk final) ; « coût réel » contracte le `turn_done` des tours achevés. |
| BH-5 — tentatives de résumé échouées invisibles (aucune ligne/event) | false | Aucune surface contractée n'exige la trace d'une tentative ÉCHOUÉE : le coût est compté honnêtement (`appels` + usage dans `turn_done`), le tour achève avec methode honnête, et la matrice figée ne contracte qu'un événement par compactage EFFECTIVE. |
| BH-6 — calibration mélangant les sources de mesure (forme du résumé ≠ forme des appels principaux) | false | Contracté par les Design Notes du plan : « L'appel de résumé re-calibre aussi (c'est un appel interne) » — l'implémentation suit le plan, pas une dérive. |
| BH-7 — `FACTEUR_BORNE_MIN = 1.0` verrouille un sur-comptage ; gros system prompt → arrêt typé où E08 passait | false | Contrat AD-21 FIGÉ (« bornes [1 ; 4], jamais < 1 ») ; facteur ×2.5 explicitement PROPOSÉ et recalable sur les ledgers S3 (suivi planifié) ; un cœur system au-dessus du budget CORRIGÉ est le comportement « cœur incompactable » contracté. |
| BH-10 — re-résumation d'un résumé inséré (doc `debut_compactable`) non testée | low | Claim documentaire découlant de la structure du code ; chemin très étroit (tour très long multi-appels) ; le correctif serait un nouveau scénario de test — pas une correction directe → low rejeté. |
| BH-11 — `methode` en `String` libre plutôt qu'enum sérialisé | false | Idiomme existant de l'enum `Details` (champs libres, ex. `nom`/`cible`) ; vocabulaire pincé par les tests schéma (`compactage_schema_et_optionnels`, readers) ; aucun dommage démontré. |
| BH-13 — commentaire « une unité (2 messages retiretables) » vs `ancien_suffisant >= 4` | false | Le commentaire décrit l'ÉTAT APRÈS retrait (une unité conservée pour le résumé) ; le pré-check ≥4 avant chaque retrait garantit exactement ça (la boucle re-évalue à chaque passe : 4 → retire 2 → 2 < 4 → stop, une paire subsiste). |
| BH-14 — chemins quadratiques (`est_corrige` re-somme à chaque passe ; `travail.clone()` par appel interne) | low | Négligeable à l'échelle contractée (budget 16 384 tokens ; suite complète ~2 s) ; une somme incrémentale serait plus qu'une correction directe → low rejeté. |
| BH-15 — aucun artefact documentaire pour le nouveau kind/knobs | false | Lane S1 = moteur seul par contrat ; knobs S1 vivent côté moteur (Never du plan) ; l'affichage/vocabulaire V10 = S2 ; le decision-record AD-21 est le document de contrat référencé par le ticket. |
| EC-4 — le texte Tasks annonce 60→200 / 120→2000, le code fait 5 000/4 000 (claim) | false | La ligne Régression FIGÉE et les Design Notes contractent « recalées pour PRÉSERVER leur INTENT » au-dessus des chiffres littéraux ; les valeurs du plan sont arithmétiquement impossibles (specs ≈ 2 510 corrigés seules tueraient le tour avant son intent) ; déviation documentée dans le Plan Change Log avec le calcul. Aucun défaut de code. |
| IA-D1 — branche d'échec d'écriture ledger (REQ-03) sans code ni test nouveaux | false | La matrice fige elle-même l'attente : « Écriture impossible → ligne loguée, session continue (IDIOME `LedgerWriter`) » — vérifié : `LedgerWriter::ecrire` fait `eprintln!` + continue, et la ligne `compactage` y passe déjà. |
| IA-D3 — la mesure inclut les specs outils, absent du texte d'intention fourni à l'auditeur | false | Planifié dans les sections non gelées du plan : Tasks « estimation du contexte ASSEMBLÉ (messages + specs outils) × facteur » + Design Notes « dénominateur = estimation de CE qui part au POST » (AD-21 pt 4 / Constats b cités) — l'auditeur n'a reçu que le bloc gelé. |
| IA-D4 — troisième fixture recalée (`plafond_lecture_marqueur_explicite` 200k→400k) au-delà des deux énumérées | false | Même classe « préserver l'intent » (la sortie 256 KiB pèse ≈ 221k corrigée — le fixture meurt autrement), documentée dans le Plan Change Log avec le calcul ; l'énumération de la matrice n'était pas exhaustive. |
| IA-D5 — arrêt typé étendu aux « échanges en vol seuls » (au-delà de la parenthèse REQ-01) | false | Préservation du comportement E08 EXISTANT (l'ancien `assembler_tour` listait déjà « system seul, échanges en vol seuls, ou message courant seul » comme cœurs d'arrêt) ; AD-20 rend les échanges seuls structurellement incompactables ; vocabulaire `budget`/`flux_budget` inchangé et asserté. |
| IA-D8 — wording de l'arrêt `budget` modifié vs « wordings figés E06/E08 » | false | Vérifié : le fixture retenu `branche_budget_tour_echoue_type` n'asserte que `code == "budget"` et `cause == "flux_budget"` (le vocabulaire FIGÉ est préservé) ; aucun test n'asserte le texte ; le nouveau texte décrit exactement la composition réelle du cœur. |
| VG-3 (observation) — precedence d'erreurs en début de tour inversée (modèle vide désormais avant verdict budget) | low | Double-panne seulement (modèle vide + contexte au-dessus du budget), les deux issues sont des arrêts typés honnêtes ; restaurer l'ordre ancien exigerait de réintroduire le gate pré-assemblage qu'AD-21 a remplacé → pas une correction directe → low rejeté. |

**Routage :** aucun `intent_gap` ni `bad_plan` → pas de loopback (`review_loop_iteration` reste 0).
8 items patch envoyés à l'implémenteur (même session), vérification complète relancée côté build ensuite.

## Design Notes

- **Mesure corrigée au gate ET au trigger** (AD-21 pt 4). Conséquence assumée : les deux fixtures
  E08 à budget SERRÉ changent de régime — on RECALE les fixtures pour préserver leur intent
  (arrêt typé après échange tracé / paires anciennes tronquées avec échanges entiers), pas leur
  mécanique. `branche_budget_tour_echoue_type` (cœur 20k > 16 384, brut ET corrigé) passe inchangé.
- **Calibration honnête** : dénominateur = estimation de CE qui part au POST (messages assemblés +
  specs outils), pas du seul message utilisateur (AD-21 Constats b). L'appel de résumé re-calibre
  aussi (c'est un appel interne) ; son usage rejoint `usage_cumule` et le compteur `appels` de
  `turn_done` (coût réel, jamais de faux état).
- **Appel de résumé** : POST JSON non-streamé (`stream:false`, `max_tokens` = constante interne,
  PAS de `tools`), modèle du tour, instructions fixes en français (synthèse dense factuelle) ;
  annulation en `select!` + idle borné. Échec/timeout/pas de réduction → durcissement du délestage,
  jamais de mort de tour pour ça. Le résumé rejoint le contexte envoyé comme message `role:"system"`
  libellé « résumé compacté de l'historique ancien » — il N'ENTRE JAMAIS au ledger ni dans
  `session.historique`.
- **Point de coupe** : le délestage ne coupe jamais entre un `assistant{tool_calls}` et ses
  `role:"tool"` (AD-20) ; la queue verbatim est choisie par unités d'échange complètes.
- **Architecture** : logique pure (coupe, progression, cœur incompactable) testable sans I/O ; seul
  le POST de résumé touche le réseau — dans `tour()`, donc INV-1 tient par construction.

## Verification

**Commands:**
- `cargo test -p bmad-core` -- expected: tous verts (variante `Compactage` + readers intacts).
- `cargo test -p bmad-engine` -- expected: baseline E06/E08/E09/E09 S1 intacte + nouveaux cas E11.
- `cargo build --workspace` -- expected: propre, zéro warning.

**Manual checks (if no CLI):**
- Relecture d'un ledger de test compacté (`cat` + jq) : historique intégral APRÈS compactage (INV-3)
  et ligne `kind:"compactage"` complète.
- Revue visuelle AGENTS.md : S1 ne touche AUCUN rendu UI (lane moteur) — la vérification visuelle
  est portée par S2 (affichage V10) et S3 (preuve hitl) ; à consigner explicitement au log de revue.