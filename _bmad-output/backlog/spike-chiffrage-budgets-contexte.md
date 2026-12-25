---
id: 2
type: spike
title: "Quels budgets de contexte réels par tier sur le LM Studio de Gilles ? (chiffrage AD-6)"
parent: none
covers: []
context:
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/arch-epic-chat-moteur-texte/arch-epic-chat-moteur-texte.md
  - _bmad/scripts/config_utils.py
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/ux-epic-chat-natif/EXPERIENCE.md
after: []
assignee: ""
refined: true
hitl: true
risk: low
---

# Quels budgets de contexte réels par tier sur le LM Studio de Gilles ? (chiffrage AD-6)

## Description

Le budget de contexte par tier est provisoire : 16 384 tokens (AD-6, arch-epic Winston).
Le chiffrage « après premières sessions réelles sur LM Studio » était prévu fin P3 et n'a pas
eu lieu — porté ici à la clôture de la P3 (open question des Notes de
initiative-engine-text-chat, rangée le 2026-12-22). En attendant la constante calibrée, la
micro-caption « · X % du contexte » reste masquée par construction (AD-6) et la barre de budget
annoncée en P4 (« après chiffrage Winston ») ne peut pas être posée. Tickets en attente de la
réponse : le slice barre de budget / % du contexte de P4.

## Approach

1. Rassembler les tours réels déjà au ledger `_bmad-output/chat/` (usage serveur `usage`).
2. Compléter jusqu'à ~10 tours réels sur qwen4-35b-a3b via le chat de l'app.
3. Mesurer le pic de contexte par tier (quick/standard/deep) depuis ledgers + `est_tokens`.
4. Comparer : provisoire 16 384 vs pic mesuré (percentile retenu documenté).
5. Livrer les constantes dans la config app BMAStudio avec leur justification chiffrée.
6. Sign-off Winston (contrat AD-6) + Gilles ; timebox une session ; sortie = constantes recordées.

## Acceptance Criteria

1. **Comparaison candidates:** Compare le provisoire 16 384 aux pics mesurés par tier, critères de décision nommés.
   Verify: tableau de comparaison consigné dans les Notes de ce ticket (ou plan).
2. **Mesure rejouable:** Le protocole de mesure est rejouable depuis les ledgers réels du repo.
   Verify: commande/procédure décrite et le chemin des ledgers analysés consignés.
3. **Décision recordée:** Les constantes retenues et leurs conséquences sont écrites où les tickets en attente peuvent les lier.
   Verify: Decision datée dans les Notes de ce ticket + config app BMAStudio à jour.
4. **Sign-off propriétaire:** Winston valide le chiffrage au contrat AD-6 ; Gilles valide la portée.
   Verify: lignes datées dans les Notes de ce ticket.

## References

- parent — none (standalone ; porté depuis l'open question « budgets de contexte chiffrés » des Notes de [_bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/initiative-engine-text-chat.md](_bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/initiative-engine-text-chat.md), rangée à la clôture P3 le 2026-12-22)
- arch-epic — _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/arch-epic-chat-moteur-texte/arch-epic-chat-moteur-texte.md, AD-6 (estimation avant envoi + usage serveur après coup, budget provisoire 16 384 calibré fin P3)
- config modèles — _bmad/scripts/config_utils.py (tiers `[core.models]` quick/standard/deep/router)
- contrat UX — _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/ux-epic-chat-natif/EXPERIENCE.md (« · X % du contexte » masqué tant que le budget n'est pas chiffré, AD-6)
- données — _bmad-output/chat/ (ledgers JSONL réels : usage serveur par tour)

## Notes

- Assumption: le percentile retenu sur ~10 tours réels (p95 pressenti) sera tranché à l'exécution, pas au draft.
- Open question: P4 adopte ce spike en première entrée de son slicing, ou le garde standalone — décision Sofia + Gilles au slicing de l'initiative-tool-loop-flows.
- Mesure 2026-12-22 (Winston — étapes 1/3/4 de l'approche ; protocole rejouable AC-2) : commande `python3 _bmad-output/backlog/spike-chiffrage-budgets-contexte/mesurer.py` (stdlib seul ; lit `_bmad-output/chat/*.jsonl` ; reconstruit le prompt sortant tel que le moteur post-AE-1 l'assemble — system + historique complet ; garde `--ecrire-config --budget N` explicite pour la voie config). Étape 2 satisfaite sans tour ajouté : **10 tours réels sur qwen4-35b-a3b** (5 sessions ; agents architect ×2, ux-designer, analyst) ; la session `stub-modele` sans tour est écartée.
- Constat 2026-12-22 — contamination pré-AE-1 : les 10 tours datent tous d'avant `ac21cf3` (2026-12-22 15:42, « la réponse assistant est poussée dans l'historique de session vivante »). Le build de test ne renvoyait pas les réponses assistant (croissance du `usage.prompt` serveur ≈ user seul, +28–37 tok/tour) : le pic « tel mesuré » (prompt max 310) sous-estime le coût réel du moteur courant. Le rejeu corrigé fait foi : pic sortant **5 589 est = 34 % du provisoire 16 384** (session d'escalade 5 tours) ; transcript completo de la session liste/répétition ≈ 8,3k est = 50 %. Le gate n'a jamais lié — aucune troncature sur le trafic observé.
- Constat 2026-12-22 — croisé AE-6 (est_tokens vs vérité serveur, closé avec nombres) : contextes sortants propres (tour 1), est/réel = **1,20–1,33** → chars/3 conservative **+20–33 % sur la prose française** ✓. Contenu dense : elle **sous-estime** — liste numérotée 300 villes (11 248 car → 15 971 tokens serveur, 1,42 tok/car) = facteur **4,3×** ; « Répète 500 fois : vigie. » (12 789 car → 12 470, 0,98 tok/car) = **2,9×**. Le gate peut donc sous-compter un contexte dense jusqu'à ~4× — risque consigné avec ses nombres, non supprimable par un diviseur du budget (4,3× × 8 192 ≈ 35k > 32k quand même) ; réponse différée P4+ si elle se matérialise (tokenizer réel, hors contrat AD-6 « zéro dep »).
- Constat 2026-12-22 — la pression est côté complétion, pas côté entrée : pic fenêtre (prompt+completion) **16 149 = 98,6 % du provisoire** (tour liste seul : completion 15 971). Le gate compte l'entrée, jamais la sortie — à noter pour P4 (tool-loop) : une réponse longue consomme à elle seule la moitié de la fenêtre validée.
- Périmètre « par tier » : `[core.models]` absent de la config (vérifié 2026-12-21, re-vérifié à la mesure) et un seul modèle exercé → **calibration par tier impossible avec les données** ; la constante vaut pour le modèle de session (`standard` dans la chaîne de repli), quick/deep/router héritent de la même constante tant qu'ils ne sont ni configurés ni exercés. Re-mesure déclenchée par : sessions > 6 tours, contenu dense approchant le budget, ou tiers configurés.
- Décision proposée 2026-12-22 (Winston) — **conserver 16 384 comme constante calibrée** ; percentile retenu = **max** (à n=10, p95 ≈ max ; le gate est un garde-fou du pire cas — l'Assumption ci-dessus est tranchée). Critères nommés : **C1** le budget ne lie pas sur le trafic observé (pic rejeu 5 589 = 34 %, marge ×2,9 ✓) ; **C2** budget + completion max observée dans la fenêtre validée ≥ 32k (E07 « conforme », doc fixture 36,3k est) — le cas simultané 16 384 + 15 971 = 32 355 dépasse 32k de ~1 % mais **dégrade gracieusement** (la fenêtre coupe la completion ; jamais d'overflow silencieux : en prose réelle l'entrée ne pèse que ~0,8× est ≈ 13k) ; **C3** aucun diviseur « principiel » ne supprime le risque dense sans lier C1 — 8 192 achèterait de la fausse sécurité (risque dense inchangé) et lierait sur le tour 3 hypothétique de la session 8,3k, au prix de l'historique. Ablation : 16 384 = demi-fenêtre validée, préserve ~16k de completion réellement observée ; le budget est un garde-fou, pas une cible.
- Sign-off Winston 2026-12-22 : chiffrage conforme au contrat AD-6 — mesure rejouable consignée (AC-2), comparaison candidates + critères nommés (AC-1), décision documentée (AC-3, voie config en attente). **En attente Gilles (AC-4, portée)** : valider « une constante, modèle de session, re-mesure par déclencheurs » → puis `mesurer.py --budget 16384 --ecrire-config` grave `budget_calibre = 16384` dans `~/.config/bma-studio/config.toml` (champ OPTIONNEL déjà câblé reglages.rs → chat.rs : le « · X % du contexte » se débloque, le slice barre de budget P4 est débloqué).
- Décision confirmée 2026-12-22 — Gilles : « feu » → portée validée (« une constante, modèle de session, re-mesure par déclencheurs »). `budget_calibre = 16384` gravé dans `~/.config/bma-studio/config.toml` via `mesurer.py --budget 16384 --ecrire-config` (app non lancée au moment de l'écriture — pas d'écrasement d'un état périmé ; pris en compte au prochain lancement). Câblage déjà en place (reglages.rs → chat.rs `micro_caption`) : le « · X % du contexte » et le slice barre de budget P4 sont débloqués.
- Clôture 2026-12-22 — spike accompli : AC-1 ✓ (tableau de comparaison + critères nommés ci-dessus) · AC-2 ✓ (protocole rejouable `mesurer.py`, ledgers `_bmad-output/chat/`) · AC-3 ✓ (décision datée + config app à jour) · AC-4 ✓ (sign-off Winston + validation portée Gilles, mêmes dates). Reste hors spike : l'open question de slicing P4 (première entrée ou standalone) revient à Sofia + Gilles.
- Revue visuelle 2026-12-22 17:12–17:16 (Winston — règle visuelle AGENTS.md) : tour complet sur l'app réelle (binaire à jour AE-1/AE-2, pid 137755) : lancement → Sessions (sessions ledger réelles + « ＋ Nouvelle conversation ») → sélecteur roster P3 (9 agents, hues avatar) → chat Winston → envoi → stream LM Studio (qwen4-35b-a3b) → caption. Preuves consignées dans `preuves-visuelles/` de ce dossier (05 Sessions, 06 sélecteur, 07 chat, 09 tour 1, 13 tour 2 + zooms header). **Micro-caption débloquée et exacte** : « 2548 tok · 16 % du contexte » (tour 1 : usage.completion 2548 / 16384), puis « 209 tok · 1 % du contexte » (tour 2) — `budget_calibre = 16384` relu par l'app (reglages.rs → chat.rs `micro_caption`) ; arc d'honnêteté en place (« session en cours · suivie dans Sessions »).
- Constat terrain 2026-12-22 — première session **post-AE-1** (`_bmad-output/chat/20261222-171220-cfab.jsonl`) : tour 1 prompt=178, completion=2548, est=1392, budget=16384 ; tour 2 **prompt=1357** → l'historique renvoie bien la réponse précédente (AE-1 vérifié en conditions réelles ; delta +1179 ≈ tokens visibles de la réponse 1 + message user 2). Deux notes pour toute re-mesure future : (a) completion=2548 contre ~1149 tokens de réponse visible (est 1392) — le comptage serveur dépasse le texte affiché ; la caption compte l'usage, le gate compte l'est du sortant, les deux restent honnêtes dans leurs rôles ; (b) ce ledger est le premier point de données propre post-AE-1 pour la « re-mesure par déclencheurs ».
- Note d'environnement 2026-12-22 — computer-use-linux : l'outil `click` répond « Invalid URL » dans cet environnement (backend portal) ; les gestes pointeur passent par un `drag` de 1 px en **coordonnées écran globales** (les coordonnées locales fenêtre ratent silencieusement) ; clavier (`press_key`, `type_text`) OK via portail. Consigné pour ne pas re-diagnostiquer.
- Addendum 2026-12-25 (E11 S3 — donnée de calibration, sans réouverture du spike) : sur le LM Studio réel, après événement `compactage` méthode `resume`, l'estimation corrigée reste ~83 au-dessus du seuil (apres_est 15 443 vs 15 360 = 93,75 % × 16 384) ; le modèle qwen4-35b-a3b perd les chemins exacts de la partie résumée et relit (read_file introuvable ×3, glob + script post-résumé) → empilement d'échanges en vol au-delà du budget → arrêt typé `flux_budget` (cas réservé AD-21 pt 1 ; arbitrage Gilles « je suis tes recommandations »). Le recalage du facteur ×2.5 (règle de mesure AD-21) reste laissé à ce spike si un re-chiffrage est ordonné. Données live : `_bmad-output/evidence-e11-s3-survie-compactage/README.md` + ledger archivé.
