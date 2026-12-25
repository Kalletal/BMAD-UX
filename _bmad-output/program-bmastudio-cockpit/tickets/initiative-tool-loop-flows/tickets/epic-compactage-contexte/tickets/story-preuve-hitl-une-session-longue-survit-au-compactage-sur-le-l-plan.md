---
title: 'Preuve hitl : une session longue survit au compactage sur le LM Studio réel (E11 S3)'
type: feature
ticket: '3'
created: '2026-12-25'
status: built
baseline_revision: 'adedf1cf3f66534ea51830a07a2221ddfdc5e5e1' # capturé au step-03 avant tout changement (précédent E09 S3)
route: full
route_source: auto
risk: medium
review: thorough
review_source: pinned
lenses_ran: ['blind-hunter', 'edge-case-hunter', 'verification-gap', 'intent-alignment']
review_loop_iteration: 0
context:
  - AGENTS.md
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-compactage-contexte/epic-compactage-contexte.md
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-compactage-contexte/decision-record-compactage-contexte/decision-record-compactage-contexte.md
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E11-REQ-06 · Invariants : INV-1, INV-2, INV-3 · OKR : aucun (`okrs: []`).

**Problem:** le compactage moteur (S1, `d4ab74a`) et l'affichage honnête + knobs (S2, `16213a4`) sont
livrés mais jamais exercés VUS LIVE sur le LM Studio réel de Gilles : rien ne prouve qu'une session
longue au-delà du seuil AD-21 survit (tour achevé, zéro `flux_budget`), que l'affichage dit la
vérité (V10), que le ledger survit intact — ni produit les `usage.prompt` réels qui recalibrent la
règle de mesure ×2,5 PROPOSÉE (conséquence AD-21 + spike id 2).

**Approach:** story de preuve — **aucun code**. Démo sur le build réel (modèle `qwen4-35b-a3b`,
endpoint `http://100.122.213.77:1234/v1`, `tools:true` vérifié 2026-12-25 ; knobs app aux défauts
AD-21 : 93,75 % / hybride / automatisme / budget 16 384) : session longue avec un skill BMad qui
dépasse le seuil, compactage hybride observé (événement typé `compactage` au ledger), tour achevé,
revue visuelle AGENTS.md avec captures datées au plan + relecture ledger brute (`cat` + jq) des deux
chemins — historique complet vs contexte envoyé compacté.

**Décisions (Gilles, 2026-12-25)** : session longue = **nouvelle conversation avec un skill BMad** —
Sofia `bmad-agent-po` (précédent E08 S5/E09 S3) ; démo **menée par l'agent via MCP computer-use-linux**
sur instance dédiée lancée sur :0, Gilles observe et tranche les écarts le cas échéant (décision
Gilles des précédents E08 S5/E09 S3). Config réelle `~/.config/bma-studio/config.toml` — knobs déjà
aux défauts AD-21 exigés par la story ; snapshot avant/après, pas d'XDG isolé (précédent E09 S3).

## Boundaries & Constraints

**Always:** INV-1 (zéro appel implicite — listings `_bmad-output/chat/` avant/après identiques hors
gestes) · INV-2 (l'affichage dit la vérité sur l'état compacté — jamais d'état inventé) · INV-3
(ledger JSONL jamais réécrit ni purgé — relecture intégrale après démo) · AD-21 [ADOPTED] fait foi
(hybride, seuil défaut 93,75 %, événement `compactage` = source de vérité unique) · knobs aux
défauts AD-21 (story : « knobs par défaut ») · build réel + modèle réel, racine = le dépôt ·
captures datées avant/pendant/après au plan (AGENTS.md) · tout écart consigné comme finding daté et
localisé, jamais omis en silence.

**Never:** aucun code engine/core/ui — tout écart se replie sur les plans S1/S2 ou le backlog, jamais
un patch ad hoc hors story · aucune preuve fabriquée ni capture inexistante revendiquée · ne pas
piloter une instance ouverte par Gilles — instance dédiée (précédent E08 S5) · aucune mutation du
ticket tree en démo (lane Sofia) · pas de comparaison entre méthodes de compactage (non-goal — le
contrat Winston tranche avant) · débit jamais promis en P4 · écritures bornées :
`_bmad-output/evidence-e11-s3-survie-compactage/` + `_bmad-output/chat/` + ce plan.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| E11-REQ-06 | Session longue skill BMad au-delà du seuil AD-21 (défaut 93,75 %, knobs par défaut), LM Studio réel | Contexte assemblé corrigé > seuil à un appel interne | Compactage HYBRIDE observé : événement typé `compactage` au ledger, tour achevé (`TourFini`) — zéro `flux_budget` sur tous les tours de la démo | Bornes serveur ou cœur incompactable → arrêt typé honnête, consigné finding daté localisé — jamais omis en silence |
| INV-1 | Boot + navigation avant tout geste pilote | App lancée, navigation Sessions/Documents | Zéro requête modèle, zéro ledger nouveau (`ls` avant/après identique) | — |
| INV-2 | Affichage pendant/après le tour compacté | S2 livré (`16213a4`) | Suffixe caption « · compacté » au tour compacté + ligne FAINT au fil si méthode `resume` — jamais d'état inventé | Sinon : événement typé lisible au plan — relecture honnête |
| INV-3 | Relecture ledger après démo | `cat` + jq sur le(s) ledger(s) de démo | Historique JSONL complet intact + événements `compactage` complets (méthode, comptes avant/après, `tokens_gagnes`, tour, appel) | Écriture impossible → ligne loguée, session continue (idiome `LedgerWriter`) |
| Calibration | Tours réels de la démo | `usage.prompt` serveur par tour | Données consignées au plan : règle AD-21 (facteur ×2,5 PROPOSÉ, bornes [1 ; 4]) + spike id 2 | `usage` absent → pas de calibration ce pas-là, jamais de faux comptage |

</frozen-after-approval>

## Code Map

Zéro modification de code — la démo CONSOMME la machinerie S1/S2. Ancres vérifiées 2026-12-25
(post-S2, HEAD `adedf1c`) :

- `bmad-engine/src/lib.rs` -- LECTURE SEULE. Constantes AD-21 (L68–90 : seuil 0.9375, facteur 2.5,
  plafond résumé 1024, queue verbatim 6) ; knobs `OptionsMoteur` (L115+) ; noyau hybride + gate à
  CHAQUE appel interne dans `tour()` ; `lire_ledger`.
- `bmad-core/src/ledger.rs` -- LECTURE SEULE. `Details::Compactage` (L116) : kind `compactage`
  {tour, appel, methode, avant_est, apres_est, `usage_prompt` (Option — seulement si méthode
  `resume`), tokens_gagnes} ; `TurnDone{usage.prompt, appels}` ; `TurnError{cause}`. Lignes :
  `{"v":1,"ts":…,"kind":…}`.
- `bmad-ui/src/chat.rs` -- LECTURE SEULE. Ligne FAINT V10 (L42) ; suffixe « · compacté » PAR TOUR
  (L245/L354/L424/L479 — jamais résiduel, INV-2).
- `bmad-ui/src/reglages.rs` -- LECTURE SEULE. Knobs (L83–141) : défauts = AD-21.
- `bmad-ui/src/main.rs` -- LECTURE SEULE. Racine via argv[1] (L263) — F-DEMO-01 : toujours lancer
  avec la racine du dépôt.
- `~/.config/bma-studio/config.toml` -- knobs réels déjà aux défauts AD-21 ; snapshot avant/après,
  pas d'XDG isolé (précédent E09 S3).
- `_bmad-output/chat/` -- 11 JSONL au 2026-12-25 (baseline INV-1) ; `20261223-172325-489d` /
  `20261223-143341-838a` = constat bug id 9 (`usage.prompt` 36 370 / 25 007 + `flux_budget`).
- `_bmad-output/evidence-e08-s5-pilote/README.md` + `_bmad-output/evidence-e09-s3-demo-concurrence/README.md`
  -- runbooks précédents (route MCP : instance dédiée :0, `click` cassé → drag à distance nulle,
  clavier portail ; F-DEMO-01 racine argv ; F-DEMO-04 round-trips ≈ 12–20 s/geste ; S5-F10 perte
  texte composeur sur Échap + clic hors panneau).
- `decision-record-compactage-contexte/…md` -- contrat AD-21 [ADOPTED] ; recalage du facteur prévu
  sur les ledgers de cette démo.

## Tasks & Acceptance

**Execution:**
- [x] Harnais -- `cargo build --workspace` + `cargo test --workspace` verts zéro warning ; snapshot
  config + `ls _bmad-output/chat/` AVANT démo (attendu 11 fichiers) ; re-vérifier `GET /v1/models`.
  FAIT 2026-12-25 : build 0 warning (recompilation forcée, `harnais-build.log`) ; tests 372/372
  (`harnais-test.txt`) ; config snapshottée identique avant/après ; 11 fichiers au listing d'avant ;
  `GET /v1/models` = `qwen4-35b-a3b`, `tools:true`, state `resident` (`endpoint-models.json`).
- [x] Route visuelle -- instance dédiée `bmad-ui` sur :0 avec racine en argv[1] (MCP
  computer-use-linux) ; screenshot de vérification d'abord ; ne pas toucher une instance de Gilles.
  FAIT : instances dédiées pid 744263 puis 745850 (SIGTERM propre) ; capture de vérification d'abord
  (`00-boot.png`) ; instance de Gilles absente au run (`ps` vide) — rien touché.
- [x] Boot + INV-1 -- navigation Sessions puis Documents sans geste pilote ; `ls` inchangé
  (11 → 11) ; captures datées. FAIT : `01-sessions-inv1.png` (11 lignes), `02-documents-inv1.png`
  (93 dossiers · 677 fichiers) ; listings identiques (`chat-avant-demo.txt` == `chat-apres-nav.txt`).
- [x] Session longue -- nouvelle conversation skill Sofia `bmad-agent-po` (décision gelée) : conduite
  jusqu'au premier événement `compactage` au ledger ; captures avant/pendant/après + affichage INV-2
  du tour compacté (suffixe « · compacté », ligne FAINT si méthode `resume`).
  FAIT : 4 tours Sofia (`03`→`14`) ; premier événement `compactage` au tour 3 appel 3 (méthode
  `resume`) ; INV-2 capturé (`12`, `14` : suffixe + ligne FAINT wording figé + erreur typée rendue).
- [ ] Zéro `flux_budget` -- chaque tour acheve (`TourFini`) ; `grep -c flux_budget` = 0 — constat
  bug id 9 disparu de ce chemin (verdict AD-21). **DÉVIÉ 2026-12-25** : `grep -c flux_budget` = 3
  (2 `turn_error` terminaux t3/t4 sur cœur incompactable au-delà du budget — cas typé réservé de la
  matrice ; + 1 prose du message assistant t1 citant le contrat). Tours 1-2 achevés (`TourFini`) ;
  tours 3-4 compactés puis arrêtés typés. Verdict bug id 9 : pathologie NON reproduite (la protection
  se déclenche avant le POST) — finding E11-S3-F2 au plan, écart À TRANCHER par Gilles (HITL, présenté au step-05).
- [x] Relecture ledger -- `cat` + jq : historique intégral intact (INV-3) + événements `compactage`
  complets ; consigner au plan les `usage.prompt` des tours réels + méthodes observées.
  FAIT : `relecture-ledger.txt` — 49 lignes `v:1`, 17 couples tool_call/tool_result, 2 `compactage`
  complets (`resume` ×2), résumé absent du fichier ; `usage.prompt` réels au plan ci-dessous.
- [x] Consignation -- captures + README déroulé daté dans `_bmad-output/evidence-e11-s3-survie-compactage/` ;
  findings datés/localisés AU PLAN ; données de calibration au plan (AD-21 + spike id 2).
  FAIT : README déroulé daté + 16 captures (00–14 + finding F1) + relecture + listings + config ; findings E11-S3-F1..F4
  au plan ci-dessous ; calibration consignée.

**Acceptance Criteria:**
- E11-REQ-06: WHEN Gilles mène une session longue avec un skill BMad sur le LM Studio réel dont le
  contexte dépasse le seuil AD-21 (défaut 93,75 %, knobs par défaut), THEN le moteur shall compacter
  selon AD-21 (hybride) et le tour shall achever — zéro `flux_budget` ; démo build réel + captures
  datées au plan (AGENTS.md) + relecture des deux chemins (ledger complet vs contexte envoyé).
- INV-1: IF aucune action explicite n'a été faite, THEN zéro requête modèle et zéro ledger neuf —
  listings avant/après identiques.
- INV-2: WHEN l'affichage montre un tour compacté, THEN il shall le dire — suffixe caption
  « · compacté » + ligne FAINT au fil si méthode `resume` (S2 livré) — jamais d'état inventé.
- INV-3: WHEN le ledger est relu après la démo, THEN l'historique JSONL complet shall rester intact
  et porter les événements typés `compactage` (méthode, comptes).
- Calibration: les `usage.prompt` des tours réels de la démo shall être consignés au plan — données
  pour la règle de mesure AD-21 (×2,5 PROPOSÉ, bornes [1 ; 4]) et le spike id 2.

## Implementation Notes

### Findings démo (datés 2026-12-25, localisés — jamais omis en silence)

- **E11-S3-F1 (app, live)** — panneau « nouvelle conversation » singleton : tant qu'un panneau existe
  (`chat` Some), choisir un autre agent dans le sélecteur roster rouvre le panneau existant sans
  échanger l'agent (observé : Sofia surlignée → panneau Mary, deux voies). Localisation :
  `bmad-ui/src/main.rs` L1256-1275 (`if chat.is_none()` ; aucune remise à None de `chat`).
  Workaround démo : instance dédiée neuve (pid 745850). Non corrigé (story : aucun code) —
  capture `finding-r1-mary-singleton.png`.
- **E11-S3-F2 (démo/moteur, live)** — tours 3 et 4 : compactage `resume` effectif (16 787→15 443 /
  16 948→15 443), puis le modèle empile ses échanges en vol (relises, glob, scripts) au-delà du
  budget 16 384 → arrêt typé `flux_budget` du cas réservé (AD-21 pt 1 « échanges en vol seuls au-dessus
  du budget »). Localisation : `bmad-engine/src/lib.rs` étape 5 du bloc compactage (~L1382-1390),
  cause `CauseEchec::ErreurFlux{code:"budget"}`. Conséquence AC littérale : `grep -c flux_budget` = 3
  ≠ 0 (2 terminaux + 1 prose t1). Verdict bug id 9 : pathologie non reproduite — la protection
  (compactage) se déclenche AVANT le POST ; ce qui tue t3/t4 est l'empilement post-compactage côté
  modèle. Écart à trancher par Gilles (HITL, step-05), pas par patch.
- **E11-S3-F3 (modèle, live)** — après le résumé, perte des chemins exacts de la partie ancienne
  (t3 : trois `read_file` `introuvable`, appels 6-8) et consigne « sans relire » ignorée (t4 :
  glob + run_script ×2 après la compactage ; garde-fous `mutation_interdite`/`exit_2` honnêtes).
  Comportement `qwen4-35b-a3b`, pas un code engine ; cause directe de F2. Donnée spike id 2.
- **E11-S3-F4 (harnais MCP, observation)** — coordonnées drag en pixels absolus desktop (origine
  fenêtre (353,216)) ; gestes avalés ~50 % sans capture d'ancrage (reprise) ; clic rail sous couche
  ouverte capté par le backdrop. Cohérent F-DEMO-01/-04 ; rien de neuf côté app.

### Données de calibration (AD-21 pt 4 — facteur ×2,5 PROPOSÉ, bornes [1 ; 4] ; spike id 2)

Tours réels de la démo (ledger `20261225-020312-0f5a.jsonl`, ts cités aux lignes) :

| Tour | Issue | `usage.prompt` serveur | Assemblé ≈ (caractères) | est_tokens ≈ (chars+2)/3 | Ratio réel/est |
| --- | --- | --- | --- | --- | --- |
| 1 | `turn_done` 02:03:16 | **11 785** | ≈32,3k (system SKILL.md 1,9k + user + 2 lectures) | ≈10,8k | ≈1,09 |
| 2 | `turn_done` 02:04:51 | **12 904** | ≈37,4k (+ solution-design 33,9k) | ≈12,5k | ≈1,03 |
| 3 (appels de résumé) | `compactage` 02:05:40 `resume` | 735 (résumé) | avant 16 787 → après 15 443 (même facteur) | tokens_gagnes 1 344 | — |
| 4 (appels de résumé) | `compactage` 02:06:43 `resume` | 812 (résumé) | avant 16 948 → après 15 443 (même facteur) | tokens_gagnes 1 505 | — |

Lecture : sur ces contextes (markdown français + résultats d'outils), `est_tokens` × ≈1,0-1,1 colle
au comptage serveur ; le facteur initial ×2,5 (constat bug id 9 sur contextes riches en `tool_calls`
JSON, E09 S3) sur-corrigerait ici — l'auto-calibration le ramène vers ≈1,0 après le premier appel
(observable : t1/t2 n'ont PAS compacté alors qu'un ×2,5 figé aurait franchi le seuil dès l'appel 2).
Bornes [1 ; 4] jamais atteintes ni bornées sur cette démo. Recalage du facteur et valeurs par tier :
spike id 2 (donnée consignée, pas décidée ici).

### Vérifications exécutées (step-03)

- `cargo build --workspace` — propre, 0 warning (recompilation forcée des 4 crates).
- `cargo test --workspace` — 372 passed / 0 failed ; couvre la matrice : E11-REQ-06 →
  `e11_tour_au_dela_du_seuil_acheve_via_compactage` + `e11_compactage_a_chaque_appel_interne_au_dela_du_seuil` ;
  INV-1 → `boot_deux_sessions_zero_appel_zero_ledger` ; INV-2 → `compactage_suffixe_par_methode_et_note_par_tour`,
  `suffixe_retire_au_tour_suivant`, `wording_note_resume_fige` ; INV-3 → `compactage_schema_et_optionnels`,
  `relire_fil_note_resume_par_tour`. Toutes exécutées et vertes dans la sortie ci-dessus.
- `jq -c 'select(.kind=="compactage")' <ledger-demo>` — 2 événements typés complets (méthode `resume`,
  comptes avant/après, `usage_prompt`, `tokens_gagnes`, tour, appel).
- `grep -c flux_budget <ledger-demo>` — **3** (écart consigné : 2 `turn_error` + 1 prose ; voir F2).
- Relecture intégrale `cat` + jq — 49 lignes `v:1`, historique complet intact (INV-3), résumé absent.
- Listings `_bmad-output/chat/` — 11 avant démo, 11 après boot+nav, 12 après premier envoi explicite.
- `diff config-avant.toml ~/.config/bma-studio/config.toml` — identique (knobs AD-21 intacts).

## Plan Change Log

- 2026-12-25 (step-05) — Arbitrage HITL : Gilles « je suis tes recommandations » — écart F2/F3
  accepté tel que consigné (lecture R2 : story de preuve ; branche « arrêt typé honnête » de la
  matrice E11-REQ-06 applicable — IA-1/IA-5 résolues au `deferred-work.md`) ; F1/F3 repliés sur le
  backlog via Sofia (BH-6b reste ouvert) ; recalage du facteur laissé au spike id 2. Plan marqué
  `built` ; commit local créé (pas de push). Tâche ouverte restante : « Zéro `flux_budget` »
  (déviation datée, finding E11-S3-F2).
- 2026-12-25 (step-04) — Revue `thorough` triée (Review Triage Log ci-dessus) : 4 sessions Bionic
  indépendantes (`378db189`, `bd488795`, `4c15b2fd`, `d4f343a3`) ; patches doc appliqués (BH-1,
  BH-3, BH-4, BH-5, BH-6a, BH-8, BH-10) ; artifacts de preuve ajoutés (`config-apres.toml`,
  `ledger-demo-20261225-020312-0f5a.jsonl` verbatim, `manifest-evidence.txt`, note + corrélation
  dans `relecture-ledger.txt`) ; 5 entrées différées à `deferred-work.md` (BH-6b, BH-7, BH-9, IA-1,
  IA-5) ; vérifications ré-exécutées sur le ledger archivé : jq compactage = 2 événements complets,
  `grep -c flux_budget` = 3 (inchangés), 49 lignes — cargo non re-exécuté (aucun fichier de code
  touché par les edits documentaires) ; diff régénéré. `review_loop_iteration` = 0.
- 2026-12-25 02:07 — démo live exécutée (instances dédiées 744263 puis 745850, SIGTERM propre) ;
  4 tours Sofia sur LM Studio réel ; 2 événements `compactage` méthode `resume` ; INV-1/2/3 prouvés
  avec captures (`_bmad-output/evidence-e11-s3-survie-compactage/`) ; écart AC « zéro flux_budget »
  consigné (finding E11-S3-F2) — à trancher par Gilles en HITL (présenté au step-05) ; tâches cochées sauf « Zéro
  flux_budget » laissée ouverte avec sa déviation datée.
- 2026-12-25 (step-03) — baseline_revision `adedf1cf3f66534ea51830a07a2221ddfdc5e5e1` capturé ; statut `in-progress`.
  Implémentation directe par l'agent appelant (pas de sous-agent adaptée à cette course : démo HITL
  interactive, liée à l'affichage :0, que Gilles observe et tranche en boucle ; les sessions Bionic
  détachées ne peuvent pas héberger ce regard). Les reviewers du step-04 resteront des sessions
  Bionic indépendantes (AGENTS.md).

## Review Triage Log

Revue `thorough` triée le 2026-12-25. Quatre lenses rendues par des **sessions Bionic indépendantes**
(projet `c8db0cfa`, règle AGENTS.md « revues par sous-agents ») : blind-hunter `378db189` (plancher
N = min(floor(√44,4)+1, 10) = 7 ; 11 findings rendus), edge-case-hunter `bd488795` (`[]`, aucun
finding), verification-gap `4c15b2fd` (« No verification gaps » + 1 observation = doublon BH-5),
intent-alignment `d4f343a3` (rapport descriptif R1/R2/R3). Rapports lus intégralement avant triage.
`review_loop_iteration` reste 0 : la story est sans code, donc aucun patch engine/core/ui n'est
requises ; les patches appliqués sont documentaires (evidence + plan).

| ID | Sévérité | Verdict | Preuve / action |
| --- | --- | --- | --- |
| BH-1 | medium | patch appliqué | La parenthèse « 15 443 (< seuil franchie) » du README était fausse : `apres_est` 15 443 > seuil 15 360 (93,75 % × 16 384). README F2 réécrit : « encore **83 au-dessus du seuil** … et sous le budget » ; F2 du plan alignée. Preuve : événements `compactage` (avant/après) + constante seuil `bmad-engine/src/lib.rs` L68-90. |
| BH-2 | — | faux (réfuté) | « t1 appel 1 aurait dû compacter sous ×2,5 figé » : le contexte de l'appel 1 est system+user seuls ≈2,35k caractères → est×2,5 ≈2k ≪ seuil 15 360 ; les ≈32,3k « assemblés » n'incluent les résultats d'outils qu'aux appels suivants. Ledger : t1/t2 = 2 appels chacun, zéro événement `compactage` — cohérent avec la re-calibration AD-21 pt 4 (README étape 6, section calibration). |
| BH-3 | low | patch appliqué | `config-apres.toml` archivé (copie de `~/.config/bma-studio/config.toml` au triage) ; `diff config-avant.toml config-apres.toml` vide — l'invariant « zéro changement de config » a désormais son artefact conservé. |
| BH-4 | medium | patch appliqué | Ledger brut de démo archivé verbatim : `ledger-demo-20261225-020312-0f5a.jsonl` (`cmp` identique au fichier gitignoré) — INV-3 revérifiable depuis l'evidence seule. Carried par IA-3. |
| BH-5 | low | patch appliqué | `relecture-ledger.txt` : note « extraits = projections jq, élisions non marquées » + contrôle de corrélation tool_call/tool_result par (tour,appel) appended — 17/17 couples, exactement 1 call + 1 result par clé, noms identiques (statuts : ok=11, erreur=5, refus_garde_fou=1). = VG-1, carried du lens verification-gap. |
| BH-6a | medium | patch appliqué | Bloc Verification réconcilié avec le run : « expected: 0. Observé ce run : **3** (2 `turn_error` terminaux t3/t4 + 1 prose t1) — déviation datée au finding E11-S3-F2, écart à trancher en HITL » ; formulations F2 et tâche reformulées « à trancher » (plus « tranché »). Carried par IA-4. |
| BH-6b | low | différé | Aucun ticket backlog ni entrée de décision traçable pour F1–F4 dans ce diff ; la tâche ouverte « Zéro `flux_budget` » n'a pas de registre horodaté de la décision de Gilles hors assertion textuelle. Story sans code + mutation du ticket tree interdite en démo : les suivis relèvent du backlog et de la décision HITL step-05. Consigné `deferred-work.md`. |
| BH-7 | low | différé | Voie clavier de F1 : l'intermédiaire ↓×4 (Sofia surlignée) n'a pas de capture archivée (reconnu au README) ; la capture archivée `finding-r1-mary-singleton.png` porte l'état résultant (panneau Mary malgré Sofia) ; la capture voie clic a été supprimée au tri. F1 est localisée code (`bmad-ui/src/main.rs` L1256-1275) ; re-capturer exigerait un re-run d'app pour un gap d'evidence cosmétique. Consigné `deferred-work.md`. |
| BH-8 | low | patch appliqué | Sauts de ligne finaux ajoutés aux trois fichiers qui se terminaient sans `\n` : `README.md`, `endpoint-models.json`, ce plan. |
| BH-9 | low | différé | IP interne Tailscale (`100.122.213.77`) + télémétrie modèle/VRAM commitées (`config-avant/après.toml`, README, `endpoint-models.json`) — déjà commitées par les stories précédentes (E08/E09) ; décision délibérée au niveau dépôt (sanitiser ou accepter), pas de cette story. Consigné `deferred-work.md`. |
| BH-10 | low | patch appliqué | Horodatage du run précisé « 01:58 → 02:07 » dans le README (le « 01:5x » vague était contredit par les fenêtres d'instance connues 01:58-02:02 / 02:02-02:07). |
| EC-* | — | aucun finding | edge-case-hunter a rendu `[]` (session `bd488795`) ; rien à trier. |
| IA-1 | — | différé | Divergence centrale R1 (AC littérale « zéro `flux_budget` » sur tous les tours = la story n'est pas démontrée) vs R2 (story de preuve : écart consigné finding daté = conforme) — c'est exactement l'écart HITL présenté à Gilles au step-05. Consigné `deferred-work.md`. |
| IA-2 | — | faux (réfuté) | « Les PNG sont binaires, INV-2 non vérifiable par inspection » : captures 12 et 14 relues visuellement (view_images, haute qualité) — suffixe caption « · compacté », ligne FAINT « Historique résumé pour tenir dans le budget — le modèle voit un résumé ; tout reste au ledger. », erreur typée verbatim + « Réessayer », partiel t4 rendu. |
| IA-3 | — | carried BH-4 | « Le ledger relu est un transcript, pas l'artefact » = doublon de BH-4 ; résolu par la copie verbatim. |
| IA-4 | — | carried BH-6a | « Verification expected 0 vs observé 3 non réconcilié » = doublon de BH-6a ; patché. |
| IA-5 | — | différé | La cause F2 documentée (« échanges en vol au-delà du budget » + empilement post-résumé du modèle) ne mappe proprement sur ni « bornes serveur » ni « cœur incompactable » de la taxonomie d'erreurs de la matrice E11-REQ-06 ; le diff la traite comme donnée de calibration. Mapping = choix interprétatif → arbitrage Gilles (step-05) ou reformulation de la matrice par Sofia. Consigné `deferred-work.md`. |

## Design Notes

- **Pression temporelle plus faible qu'E09 S3** : l'état INV-2 (suffixe, ligne FAINT) s'attache AU
  TOUR compacté et persiste au fil — captures possibles après achèvement du tour, pas besoin de
  coincer la fenêtre de stream.
- **Attente de déclenchement** : seuil = 93,75 % × 16 384 = 15 360 corrigés ; facteur ×2,5 → est >
  ~6 144 (~18k caractères assemblés). E09 S3 a mesuré 25–36k avec un skill BMad : franchissement
  attendu en quelques tours ; la re-calibration sur `usage.prompt` (bornes [1 ; 4]) est précisément
  la donnée que la démo consigne.
- **Deux chemins à relire** : ledger COMPLET (INV-3 ; résumé absent par construction S1) vs contexte
  ENVOYÉ compacté (événement `compactage` : comptes avant/après, `usage_prompt` si `resume`).
- **Écart possible assumé** : si le modèle ne franchit pas le seuil en session raisonnable, finding
  daté/localisé au plan — la story contracte le comportement, pas un nom de session.

## Verification

**Commands:**
- `cargo test --workspace` -- expected: suites E06/E08/E09/E10/E11 vertes (harnais — zéro changement
  de code dans cette story).
- `cargo build --workspace` -- expected: propre, zéro warning.
- `jq -c 'select(.kind=="compactage")' <ledger-demo>` -- expected: ≥ 1 événement typé complet.
- `grep -c flux_budget <ledger-demo>` -- expected: 0. Observé ce run : **3** (2 `turn_error` terminaux t3/t4 + 1 prose t1) — déviation datée au finding E11-S3-F2, écart à trancher en HITL.

**Manual checks (if no CLI):**
- Revue visuelle AGENTS.md : captures boot/INV-1, affichage INV-2 du tour compacté, tour achevé —
  dans `_bmad-output/evidence-e11-s3-survie-compactage/`, référencées au plan.
- Relecture `cat` + jq : historique intégral APRÈS démo + événements `compactage` complets ; résumé
  absent du ledger.
- Calibration : `usage.prompt` par tour réel consigné au plan.