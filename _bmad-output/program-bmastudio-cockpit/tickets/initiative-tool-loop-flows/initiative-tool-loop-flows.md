---
tracker_id: ""
type: initiative
title: "Un skill BMad exécute ses scripts et écrit ses artefacts vus live"
parent: program-bmastudio-cockpit
covers: ["INIT-04"]
okrs: []
sources:
  - _bmad-output/program-bmastudio-cockpit/program-bmastudio-cockpit.md
  - _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md   # P4, Annexe A cœur (whitelist), gestionnaire multi-sessions, posture sécurité
  - _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md                             # contrat surface consommé par epic-surfaces-p4 : palette Ctrl+K fuzzy + Enter copie la commande, barre de statut
  - _bmad-output/backlog/spike-chiffrage-budgets-contexte.md                             # chiffrage budgets AD-6 clos (16 384 conservé, `budget_calibre` en config app) — consommé par epic-surfaces-p4
companions: []
after: [initiative-engine-text-chat, initiative-native-views]
risk: high   # exécution réelle = seule surface à risque ; garde-fous durs non négociables
---

# Un skill BMad exécute ses scripts et écrit ses artefacts vus live (P4)

## Description

Boucle tool-calling bornée sur la whitelist fixe Annexe A cœur (`read_file`/`glob`, `write_artifact` sous `_bmad-output/**`, `run_script` = `uv run _bmad/scripts/*.py` validés par schéma, `update_state`) — jamais d'outil shell générique, écriture confinée à la racine projet ; gestionnaire de sessions concurrentes avec annulation (dots et badge Sessions lisent cet état) ; preview markdown cliquable depuis chat/Documents ; palette Ctrl+K opérationnelle sur skills/agents réels. Un flux BMAD complet s'exécute de bout en bout et le watch recompute le snapshot vN+1.

## Outcome

Un vrai skill produit ses artefacts dans `_bmad-output/` pendant que Gilles regarde la barre d'état et les vues se mettre à jour — la sortie destructrice passe toujours un bouton explicite, l'exécution reste derrière INV-1.

## Boundaries

- Non-goal : outils externes gategardés (client MCP stdio `rmcp`, recherche web SearXNG) — P5 ; vues parallèles de la table ronde + annulation groupée — P6 (le gestionnaire de cette initiative en est le socle, cf. Notes) ; lot dette AI-8 de la rétro E06 (scroll Sessions au-delà du viewport, tofu/CJK du contenu modèle, débordement bulle jeton long,…) — reste déferré, non porté par la Decision: 2026-12-22 ; multimodal images/vidéos (AD-8, cf. [deferred-work.md](../../deferred-work.md)).
- Touch point: serveur LM Studio (`/v1/chat/completions` SSE avec `tools[]`) — consommé par epic-boucle-outils-whitelist.
- Touch point: `uv run _bmad/scripts/*.py` (+ scripts des modules) — consommé par `run_script` (Annexe A cœur), même epic.
- Touch point: config app du cockpit (`budget_calibre = 16384`, câblé reglages.rs → chat.rs) — livrée par le spike clos, consommée par epic-surfaces-p4.
- Touch point: snapshots vN du watch (bmad-watch, livré E03) — consommés par la preuve bout-en-bout (snapshot vN+1 après artefacts).

## References

- [contract — _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md, Annexe A (cœur P4) + Operational and security posture]
- [solution-design — section Rollout and risks, P4]
- [ux-system — _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md (contrat palette Ctrl+K fuzzy + « Enter copie la commande », barre de statut — surface de epic-surfaces-p4)]

## Notes

- Assumption: budgets par tier et seuils mesurés en réelles sessions avant durcissement.
- Decision: 2026-12-22 — entrées de slicing portées depuis la clôture P3 (Gilles, « oui ») : le chiffrage des budgets est tracé au spike [`backlog/spike-chiffrage-budgets-contexte.md`](_bmad-output/backlog/spike-chiffrage-budgets-contexte.md) (conditionne l'Assumption ci-dessus, le « · X % du contexte » AD-6 et la barre de budget) ; la rétro E06 ([epic-chat-streaming-fenetre-retrospective.md](_bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/epic-chat-streaming-fenetre-retrospective.md)) porte les risques connus à résoudre dans cette initiative — AE-3 (session morte à vie après `ledger_inaccessible`), AE-4 (pas de timeout global ni annulation sur la phase connexion), EC-1 (course annulation/prologue), VF-1/2 (glu UI INV-1/INV-2 sans tests), plus la preview markdown cliquable (non-goal E06) et le multi-tours/annulation robustes ; les bugs AE-1 (historique assistant, P1) et AE-2 (partiel au shutdown, P2) sont tracés au backlog (ids 3 et 4), à traiter avant la démo P4 selon l'action item AI-1 de la rétro.
- Decision: 2026-12-22 — spike chiffrage ([spike-chiffrage-budgets-contexte.md](_bmad-output/backlog/spike-chiffrage-budgets-contexte.md)) complété et accepté (sign-off Winston + « feu » Gilles) : constante **16 384 conservée** comme calibrée (percentile max à n=10, critères nommés C1–C3) ; « · X % du contexte » débloqué via `budget_calibre = 16384` en config app (vérifié en app réelle, captures 17:12–17:16 consignées au spike) ; re-mesure déclenchée par sessions > 6 tours, contenu dense approchant le budget, ou tiers configurés. Le slice barre de budget P4 est débloqué ; l'Assumption « budgets mesurés avant durcissement » est satisfaite pour le modèle de session (`standard`). Reste ouvert pour ce slicing : adopter le spike en première entrée de P4 ou le garder standalone (Sofia + Gilles).
- Decision: 2026-12-22 — clarification constatée au slicing : les bugs AE-1 (historique assistant, backlog id 3) et AE-2 (partiel au shutdown, backlog id 4) cités « à traiter avant la démo P4 » dans la Decision ci-dessus sont **clos le même jour** (plans `status: done` ; AE-1 re-vérifié en conditions réelles au spike, session `20261222-171220-cfab`) — pré-condition de démo P4 satisfaite, rien à porter aux épopées de cette initiative.
- Decision: 2026-12-22 — découpe en 3 épopées ratifiée par Gilles (« oui ») : E08 `epic-boucle-outils-whitelist` (boucle tool-calling bornée Annexe A cœur + garde-fous durs + robustesse rétro E06 AE-3/AE-4/EC-1/AI-9, flux pilote bout en bout vu live par le watch) → E09 `epic-gestionnaire-sessions-annulation` (N sessions concurrentes, annulation indépendante, dots honnêtes — socle P6) → E10 `epic-surfaces-p4` (preview markdown cliquable, Ctrl+K réel, caption/barre budget). INIT-04 composite : précédent INIT-03 → E06 ∥ E07 (Decision: 2026-12-21) ; chaîne sérielle réglant les lanes partagées (`lib.rs`, `rail.rs`, `chat.rs`, `main.rs`), maison unique AI-9 = E08. Chiffrages : E08 ≈ 2–2,5 sem., E09 ≈ 0,5–1 sem., E10 ≈ 0,5–1 sem. — à recaler aux gates (chiffre acté global 3–4 sem., Decision: 2026-12-16).
- Decision: 2026-12-22 — le spike de chiffrage reste standalone clos (Gilles « oui ») : l'open question « adopter en première entrée de P4 ou garder standalone » est tranchée — rien à porter ; `budget_calibre = 16384` et le slice débloqué (caption + barre de budget) sont consommés par E10 `epic-surfaces-p4`.
- Note: handoff inter-initiative INIT-04 → INIT-06 : le gestionnaire multi-sessions construit en P4 (E09) est celui sur lequel la table ronde se branche — solution-design P6 : « N sessions concurrentes du gestionnaire (déjà prévue) » ; annulation groupée et vues parallèles restent P6.
- Decision: 2026-12-22 — runs experts livrés en parallèle et verdicts validés par Gilles (« Je valide », sans modification) : Winston `arch-epic-boucle-outils-whitelist` — AD-9..AD-20 [ADOPTED], dont l'interprétation `update_state` d'AD-13 (mutation via `tickets.py mark` médiatisé + approbation explicite, écriture directe du ledger exclue) ; compagnon d'E08, référencé par E09 pour AD-15/AD-18. Sally `ux-epic-surfaces-p4` — V1..V7 [ADOPTED], OQ4 accepté (watch seul en P4, chips = slice différé nommé P5 avec critères de promotion) ; compagnon d'E10, IDs `E10-REQ-01..05` à replier au raffinage ; les 3 ajouts au spine gelé restent des propositions non appliquées (V7). Gap constaté à l'adoption : surface du bouton d'approbation destructrice non contractée par aucun run — addendum **V8** au run Sally, en attente de lancement ; la story E08 « sortie destructrice » marque cette inconnue. Rafinage d'E08 : chat dédié, après (ou en parallèle de) l'addendum.
- Decision: 2026-12-22 — addendum V8 livré puis [ADOPTED] par Gilles « Oui, je valide » : surface du bouton d'approbation destructrice contractée au run Sally (bandeau du panneau chat entre fil et composer — ni bulle ni modal ; « Approuver l'écrasement »/« Approuver la mise à jour » + « Refuser » ; attente statique sans minuteur, dot pulsé = preuve ; « ■ Arrêter » gelé = annulation, règle d'or K3a ; refus = ligne FAINT nommée ; pile Esc et clavier gelés intacts ; ID `E10-REQ-06` proposé) — l'unknown de la story S4 (E08) est levée. Raffinage d'E08 livré : 27 exigences EARS `E08-REQ-01..27` + matrice de couverture + done-when n°2 aligné (AD-13), epic `refined: true` ; découpe en 5 stories approuvée (S1 robustesse moteur ∥ S2 glu UI, S3 boucle bornée après S1, S4 approbation après S2+S3, S5 pilote hitl après S3+S4) ; stories volontairement fines (`refine = true`) — détaillage étape suivante. Checks : status/trace clean (27/27 REQ couvertes), spec_lint 0 finding.
- Decision: 2026-12-22 — raffinages E09/E10 livrés en parallèle (chats dédiés) puis approuvés par Gilles (« oui ») : E09 `epic-gestionnaire-sessions-annulation` refined — 13 exigences `E09-REQ-01..13` (AD-15/AD-18/AD-19, précédent E06), 3 stories draft (S1 preuve moteur ∥ S2 Sessions à N, S3 démo hitl), open question non bloquante au memlog (astuce/badge du rail sous N) ; E10 `epic-surfaces-p4` refined — IDs `E10-REQ-01..06` repliés verbatim du contrat V1..V8 [ADOPTED], REQ-06 parké (surface construite par E08 S4), 2 stories draft parallèles (S1 preview+bulles+chat muet ∥ S2 palette+budget). Les trois épopées de P4 sont refined ; chaîne gated E08→E09→E10 intacte ; checks : status/trace clean (27+13+6, 0 dangling), spec_lint 0 finding. Suite : détaillage des drafts E09/E10, puis `bmad-build`.
- Decision: 2026-12-22 — build E08 S1/S2 adopté + détaillages E09/E10 approuvés par Gilles (« oui ») : S1 (`3a8d2e4` — annulation à tout pas, connexion bornée, ledger réessayable ; matrice 22→33) et S2 (`b413703` — `pont.rs` extrait, rescan `TourAnnule`/`TourErreur` ; rendu pixel-identique) en state `review` du store, `cargo test --workspace` vérifié indépendamment (216 passed / 0 failed) ; les 5 Refined Stories E09/E10 validées (`refined: true`) ; corrections d'adoption tracées aux memlogs (contextes `pont.rs`/captures V8 du plan S2, chemin parent E10) ; trace clean sur les trois épopées, spec_lint 0 finding. Suite : build E08 S3 (boucle bornée, `plan_checkpoint`), puis S4/S5 ; open question non bloquante « astuce rail sous N » à trancher avant le build d'E09.
