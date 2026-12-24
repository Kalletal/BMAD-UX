---
title: "AD-21 — Compactage automatique du contexte : hybride délestage + résumé, seuil réglable à 93,75 % du budget, re-mesure sur le comptage serveur"
template: decision-record
version: 1.4.0
category: decisions
description: "Contrat de compactage du epic E11 : méthode, automatisme, knobs, règle de mesure revue (fermeture du bug id 9), événements ledger et coût mesuré."
not_for: "La surface UI du compactage (addendum Sally V10) ; le chiffrage par tier (spike backlog id 2)."
agents: [bmad-agent-architect]
mode: fast
status: final
created: "2026-12-23"
updated: "2026-12-23"
sources:
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/winston-brief-compactage-contexte.md
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-compactage-contexte/epic-compactage-contexte.md
  - _bmad-output/backlog/bug-gate-budget-sous-estime-tour-meu-flux-budget.md
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-boucle-outils-whitelist/arch-epic-boucle-outils-whitelist/arch-epic-boucle-outils-whitelist.md
  - bmad-engine/src/lib.rs
  - _bmad-output/chat/20261223-172325-489d.jsonl
  - _bmad-output/chat/20261223-143341-838a.jsonl
  - https://github.com/lmstudio-ai/lmstudio-bug-tracker/issues/2784
  - https://github.com/lmstudio-ai/lmstudio-bug-tracker/issues/2353
  - https://lmstudio.ai/blog/introducing-introspection
  - https://omniscio.com/guides/lm-studio-bionic-not-enough-context-space-to-compact
  - https://anthropic.com/engineering/effective-context-engineering-for-ai-agents
---

# AD-21 — Compactage automatique du contexte : hybride délestage + résumé, seuil réglable à 93,75 % du budget, re-mesure sur le comptage serveur

## Status

**[ADOPTED] — Gilles, 2026-12-23 (« ok je valide », record validé dans son ensemble, y compris les
deux ASSUMPTIONS : bornes du seuil 50–100 et énumération méthode `delestage_seul`/`hybride`).**
Décisions tranchées point par point en conversation le même jour : méthode hybride ; seuil défaut
93,75 % réglable ; budget global réglable ; modèle du résumé = modèle du tour ; déclenchement à
chaque appel interne ; règle de mesure revue embarquée ; bug id 9 fermé avec S1.
Amende AD-6/AD-20 ([arch-epic-boucle-outils-whitelist](_bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-boucle-outils-whitelist/arch-epic-boucle-outils-whitelist/arch-epic-boucle-outils-whitelist.md)) sans rien retirer à leurs deux rôles :
l'estimation gouverne l'assemblage, l'usage serveur dit vrai.

## Context

La démo concurrence E09 S3 (2026-12-23) a montré la faille : un skill BMAD volumineux dépasse le
budget calibré (16 384 tokens, AD-6) et le tour meurt en `flux_budget` en plein stream. Les registres
réels le prouvent : `usage.prompt` = 36 370 et 25 007 tokens pour un budget de 16 384, puis
`turn_error cause flux_budget` dans les deux sessions. Cause : `est_tokens` ((chars+2)/3)
sous-estime les contextes riches en tool_calls d'environ ×2,5 (bug backlog id 9) — le délestage
(`assembler_tour`) ne se déclenche jamais et le POST part trop gros.

Forces en présence : E11-REQ-01 à E11-REQ-06 ; invariants INV-1 (zéro token hors geste), INV-2
(jamais de faux état), INV-3 (ledger intact) ; AD-18 (pas de redesign moteur — le compactage vit
dans le chemin d'assemblage existant) ; wordings figés E06/E08 intouchés ; surface UI contractée
séparément par Sally (addendum V10). Quatre directives de Gilles : niveau graphique, paramétrable,
méthode, automatisme. Référence méthode externe : le compactage de Bionic (LM Studio) — résumé par
appel modèle, coupe jamais au milieu d'un échange outil, transcript jamais purgé
([analyse du bundle 1.2.6](_bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/winston-brief-compactage-contexte.md),
[issue #2784](https://github.com/lmstudio-ai/lmstudio-bug-tracker/issues/2784)) — avec ses deux
défauts assumés ici : trigger trop tardif sans réglage, et exits morts « not making progress ».

## Decision drivers

1. INV-1 respectée : aucun appel modèle hors d'un tour lancé par un geste de Gilles.
2. E11-REQ-01 tenue : zéro `flux_budget` en plein stream sur un tour compactable.
3. Coût assumé sur le LM Studio local de Gilles (mesuré sur registres réels).
4. Aucun outil neuf, aucun redesign moteur (AD-18) ; idiomes ledger et arrêts typés existants préservés.
5. Réglable par l'utilisateur (leçon Bionic : la valeur seule ne suffit pas —
   [issue #2353](https://github.com/lmstudio-ai/lmstudio-bug-tracker/issues/2353)).

## Options considered

| Option | Pour | Contre | Verdict |
| --- | --- | --- | --- |
| Résumer seulement (appel modèle systématique au-delà du budget) | Gain maximal d'espace, fidélité du sélection-par-le-modèle (idiome Bionic/Claude Code) | Coût systématique ; INV-1 tendue ; un system seul énorme reste incompactable ; résumé peut ne pas shrinker (panne Bionic #2784) | Écartée en recours unique |
| Délever agressivement seulement (pairs anciennes, zéro appel modèle) | Gratuit, déterministe, INV-1 intacte | Perte d'historique aveugle ; ne couvre pas les cas où system + échanges en vol seuls dépassent le budget | Écartée en recours unique |
| **Hybride : délever d'abord, résumer ensuite, avec garantie de progression** (retenue) | Gratuit tant que possible ; résumé seulement quand nécessaire ; progression monotone garantie — si le résumé ne shrink pas, durcissement du délestage, jamais d'exit mort | Un appel modèle occasionnel dans le tour (coût mesuré ci-dessous) | **Retenue** |
| Ne rien faire (laisser `flux_budget` tuer) | Zéro travail | Contredit E11-REQ-01 et le constat de la démo ; bug id 9 reste mortel | Écartée |

Règle de mesure (question 3 du brief) : laisser l'estimation brute comme elle est, ou embarquer une
règle revue. Sans règle revue, le trigger à 93,75 % du budget *estimé* ne se déclenche jamais quand
l'estimation sous-estime ×2,5 — E11-REQ-01 reste inatteignable. **Règle revue retenue** (voir
Decision, point 4).

## Decision

Nous enregistre le compactage automatique du contexte comme suit (amendement AD-6/AD-20, nouveau
numéro AD-21) :

1. **Méthode — hybride à progression garantie.** À chaque appel interne, l'assemblage existant
   délestage d'abord (`assembler_tour`, inchangé en deçà du seuil). Si le total corrigé dépasse
   encore le seuil : passe de résumé — le modèle du tour lui-même reçoit la partie ancienne avec
   instructions de sélection et de synthèse (sélection par le modèle, pas un agent tiers) ; la queue
   récente reste verbatim ; jamais de coupe au milieu d'un échange `tool_calls`/`tool` (AD-20) ;
   longueur du résumé plafonnée par une constante interne (pas un knob). Garantie de progression :
   si le produit du résumé ne réduit pas le total, le moteur durcit le délestage au lieu de jeter —
   aucun exit mort à la Bionic #2784. Arrêt typé `budget` conservé uniquement pour les cas
   incompactables (system seul, ou message courant seul, au-dessus du budget).
2. **Automatisme — à chaque appel interne.** Le compactage s'évalue à chaque appel de la boucle
   tool-calling (rythme existant du gate, AD-20), jamais hors d'un tour lancé (INV-1 : le résumé est
   émis *dans* le tour que le geste a lancé — lecture validée par Gilles). Lecture INV-1 : « implicite »
   = hors d'un tour.
3. **Seuil et budget — knobs de Réglages.** Seuil de compactage = pourcentage du budget ; défaut
   **93,75 %**, réglable. Budget de contexte = knob **global** (un seul, pas par tier en V1) ; défaut
   provisoire 16 384 (AD-6), valeurs par tier plus tard via le spike backlog id 2. Persists en config
   app, lus par le moteur à chaque assemblage (idiome Réglages existant, jamais de champ texte libre).
4. **Règle de mesure revue — re-mesure sur le comptage serveur.** Le gate et le trigger de
   compactage décident sur un compte *corrigé* : `est_tokens` × facteur de sécurité. Facteur initial
   proposé ×2,5 (constat bug id 9 sur les contextes riches en tool_calls — étiqueté PROPOSÉ, même
   discipline que la borne AD-10). Après chaque appel interne, le moteur recale le facteur depuis
   `usage.prompt` renvoyé contre l'estimation d'avant-envoi (auto-calibration, bornes proposed
   [1 ; 4], jamais en dessous de 1). `est_tokens` elle-même n'est pas modifiée (Non-goal de S1
   respecté) — c'est la règle appliquée à son résultat qui change.
5. **Registre — événement typé, jamais de réécriture** (E11-REQ-03, INV-2, INV-3). Ligne `compactage`
   ajoutée au ledger JSONL : méthode employée (`delestage_seul` / `resume`), comptes avant/après
   (estimé corrigé et `usage.prompt` quand disponible), tokens gagnés, tour, appel interne. Cet
   événement est l'unique source de vérité pour l'affichage : barre de budget E10 et addendum V10
   s'y branchent ; jamais un faux « contexte complet » deviné. Le ledger complet survit intact.
6. **Modèle du résumé = modèle du tour** (décision Gilles — zéro réglage supplémentaire). Pas de knob
   « modèle de résumé ».

### Liste ferme des knobs exposables (pour le brief Sally et la story S2)

| Knob | Valeurs | Défaut | Persisté |
| --- | --- | --- | --- |
| Budget de contexte | tokens (entier > 0) | 16 384 (provisoire, AD-6) | config app |
| Seuil de compactage | % du budget (50–100) [ASSUMPTION: bornes à confirmer avec Sally] | 93,75 % | config app |
| Méthode | `delestage_seul` / `hybride` [ASSUMPTION: `resume` seul écarté — incompactable sans délestage] | `hybride` | config app |
| Automatisme | activé / désactivé | activé (chaque appel interne) | config app |

Non-knobs (constants internes, non exposées) : modèle du résumé (= modèle du tour), plafond de
longueur du résumé, bornes d'auto-calibration [1 ; 4].

### Calibration chiffrée sur les registres réels

| Registre | Horodatage | `usage.prompt` serveur | Budget | Appels internes | Issue |
| --- | --- | --- | --- | --- | --- |
| 20261223-172325-489d | 17:23:36 | **36 370** | 16 384 | 6 | `turn_done` puis `turn_error flux_budget` (17:26:27) |
| 20261223-143341-838a | 14:33:55 | **25 007** | 16 384 | 5 | `turn_done` puis `turn_error flux_budget` (17:24:57) |
| 20261223-143341-838a | 14:37:19 | 4 253 | 16 384 | 2 | nominal |
| 20261223-143341-838a | 14:38:37 | 4 935 | 16 384 | 2 | nominal |
| 20261223-143341-838a | 14:48:51 | 6 282 | 16 384 | 2 | nominal |

Constats : (a) l'écart estimation/réalité est massif et dépendant du contenu (tool_calls/JSON),
d'où le facteur initial ×2,5 plutôt qu'un pourcentage figé ; (b) `tokens_est` au ledger ne mesure que
le message utilisateur, pas le contexte assemblé — la calibration doit donc s'appuyer sur
`usage.prompt` renvoyé (point 4), pas sur ce qui est estimé à l'assemblage ; (c) sur ces 5 tours, 2
auraient déclenché le compactage — coût occasionnel, pas systématique.

### Coût du compactage sur le LM Studio de Gilles (mesuré sur les mêmes registres)

Délai avant premier token mesuré : 105–290 ms ; génération ~166 tok/s. Un appel de résumé sur un
contexte compacté (~15 000 tokens en entrée, ~1 000 en sortie, plafond interne) coûte donc **quelques
secondes**, pas des minutes. Deux appels de résumé par longue session de démo : assumable. Le coût
local reste sous la posture « coût maîtrisé » du solution-design (posture inchangée).

### Verdict explicite — bug backlog id 9

**Fermé avec la story S1.** Le constat (tour mourant en `flux_budget` en plein stream faute de
protection à l'assemblage) disparaît du chemin : la règle de mesure revue (point 4) fait déclencher
le délestage/compactage avant le POST, et l'hybride (point 1) remplace l'arrêt typé là où le tour est
compactable. Conséquence documentaire : amender la Boundaries de l'épic E11 (« le bug id 9 reste debout
séparément ») et la note S1 en cohérence — à faire au stamp `[ADOPTED]`.

## Consequences

- **Gagné :** E11-REQ-01 tenue sur le chemin d'assemblage ; bug id 9 fermé ; les tours des skills
  BMAD volumineux survivent ; l'utilisateur règle budget et seuil sans patch de code (leçon #2353) ;
  l'affichage V10 a une source de vérité typée (INV-2) ; le ledger reste la preuve intégrale (INV-3),
  dans l'esprit de l'Introspection Bionic (transcript jamais purgé) sans outil neuf.
- **Perdu / assumé :** un appel modèle occasionnel par compactage (coût mesuré ci-dessus) ; un
  contexte compacté peut omettre des détails — mitigé par le ledger complet relisible et, plus tard,
  par un éventuel mécanisme de relecture type Introspection (hors périmètre E11).
- **Travail induit :** S1 implémente le point 1 à 5 dans `assembler_tour` (lane `bmad-engine`) ;
  S2 expose les knobs et greffe l'affichage (après E10, addendum Sally V10) ; S3 prouve en hitl ;
  amende des Boundaries de l'épic + notes S1/S2 au stamp ; spike id 2 affinera les défauts par tier ;
  facteur ×2,5 et bornes [1 ; 4] à recaler sur les ledgers de la démo S3 (discipline AD-10).

## Confirmation

- Matrice d'intégration `bmad-engine` étendue : tour au-delà du budget acheve via compactage, zéro
  `flux_budget` ; INV-1 vérifiée par listings avant/après (zéro appel sans geste) ; INV-3 par relecture
  `cat` + jq du ledger après compactage.
- Preuve hitl E11-REQ-06 : session longue de Gilles sur LM Studio réel — survit au compactage,
  captures datées (règle visuelle AGENTS.md), relecture des deux chemins (ledger complet vs contexte envoyé).
- Recalage du facteur de sécurité sur les `usage.prompt` des ledgers de la démo S3.

## Links

- Brief : [winston-brief-compactage-contexte.md](_bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/winston-brief-compactage-contexte.md)
- Épic : [epic-compactage-contexte.md](_bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-compactage-contexte/epic-compactage-contexte.md) (E11-REQ-01..06, INV-1..3)
- Amendés : AD-6/AD-20 dans [arch-epic-boucle-outils-whitelist.md](_bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-boucle-outils-whitelist/arch-epic-boucle-outils-whitelist/arch-epic-boucle-outils-whitelist.md)
- Bug : [bug-gate-budget-sous-estime-tour-meu-flux-budget.md](_bmad-output/backlog/bug-gate-budget-sous-estime-tour-meu-flux-budget.md) (id 9 — fermé par ce record)
- Code : [bmad-engine/src/lib.rs](bmad-engine/src/lib.rs) — `assembler_tour`, `est_tokens`, `BUDGET_TOKENS`
- Méthode externe : [issue #2784](https://github.com/lmstudio-ai/lmstudio-bug-tracker/issues/2784), [issue #2353](https://github.com/lmstudio-ai/lmstudio-bug-tracker/issues/2353), [blog Introspection LM Studio](https://lmstudio.ai/blog/introducing-introspection), [guide Omniscio](https://omniscio.com/guides/lm-studio-bionic-not-enough-context-space-to-compact), [Anthropic — context engineering](https://anthropic.com/engineering/effective-context-engineering-for-ai-agents)