---
tracker_id: ""
type: initiative
title: "Gilles parle à son modèle local en streaming dans la fenêtre"
parent: program-bmastudio-cockpit
covers: ["INIT-03"]
okrs: []
sources:
  - _bmad-output/program-bmastudio-cockpit/program-bmastudio-cockpit.md
  - _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md   # P3, crate bmad-engine, contrôle capacité, flux exécution agent
companions:
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/ux-epic-chat-natif   # run UX final (Sally, 2026-12-21) — contrat chat natif E06
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/arch-epic-chat-moteur-texte   # arch-epic final (Winston, 2026-12-21) — AD-1..AD-8 (E06 + gate)
after: [initiative-first-live-skill, initiative-native-views]
status: done
risk: high   # poste d'effort n°1 ; périmètre grossi par D-1 (harness intégré) ; fiabilité tool-calling des modèles locaux incertaine
---

# Gilles parle à son modèle local en streaming dans la fenêtre (P3)

## Description

`bmad-engine` v1 sans outils : client OpenAI-compatible en streaming (reqwest + SSE), assemblage de contexte sous budget tokens mesuré par tier, annulation disponible à tout moment depuis l'UI ; gate d'évaluation capacité passé sur Qwen4/LM Studio (conformité outil + résumé long-contexte ≥ 32k utiles) avant configuration du modèle — jamais de configuration silencieusement inapte.

## Outcome

Une conversation fluide a lieu dans la fenêtre contre le LM Studio du PC fixe, annulable à tout moment ; « session en cours » = session moteur vivante (définition déterministe pour INV-2).

## References

- [solution-design — _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md, section Proposed solution (bmad-engine) / Intégration (flux exécution) / P3]
- [config modèles — _bmad/scripts/config_utils.py (tiers `[core.models]` quick/standard/deep/router)]

## Notes

- Decision: 2026-12-22 — à la clôture P3, l'open question « budgets de contexte chiffrés après premières sessions réelles sur LM Studio (Winston, fin P3) » est portée en ticket spike tracé : [`_bmad-output/backlog/spike-chiffrage-budgets-contexte.md`](_bmad-output/backlog/spike-chiffrage-budgets-contexte.md) (Winston, ~10 tours réels). Le « · X % du contexte » reste masqué par construction (AD-6) et la barre de budget de P4 attend ce chiffrage.
- Decision: 2026-12-20 — clé API serveur d'inférence : option A (fichier config XDG, clé jamais sérialisée) ; moot pour P3 (LM Studio local sans clé) ; rangée à la clôture P3 le 2026-12-22 — re-ouverte si un serveur à clé apparaît.
- Decision: 2026-12-21 — point d'entrée du chat tranché par Gilles : accès depuis le panneau Sessions (« Nouvelle conversation » → choix de l'agent depuis le disque → panneau chat). Profil agent minimal écarté (vrais profils + table ronde en P6, Decision: 2026-12-17) ; vue Agents hors P2. Le reste de la surface chat (états, comp natif, microcopy) va à Sally en fresh chat — brief : [sally-brief-chat-natif.md](sally-brief-chat-natif.md).
- Decision: 2026-12-21 — contrats moteur P3 validés par Gilles (whiteboard Winston → arch-epic) : frontière de crates (parsers purs dans core, exécution dans engine, arête `bmad-ui → bmad-engine`) ; canaux mpsc typés UI↔moteur (idiom `ping.rs`) ; SSE avec `include_usage`, idle timeout 30 s **par frame**, zéro retry auto ; machine à états + annulation sur le stream ; ledger JSONL `_bmad-output/chat/` (un fichier par session, engine seul writer, zéro rotation en P3) ; tokens = estimation avant envoi + usage serveur après coup, budget provisoire 16 384 calibré fin P3 → config app BMAStudio ; gate capacité à critères déterministes, geste explicite, verdict persisté `_bmad-output/gate-capacite/` ; latence LAN mesurée par tour (TTFT, tok/s) consignée au ledger. Multimodal différé (AD-8) → [deferred-work.md](../deferred-work.md). Doc porteur : [arch-epic-chat-moteur-texte.md](tickets/epic-chat-streaming-fenetre/arch-epic-chat-moteur-texte/arch-epic-chat-moteur-texte.md). Open question bloquante restante à l'époque : roster P3 du sélecteur d'agent (Winston + Sofia) — réglée la même journée, voir Decision suivante.
- Decision: 2026-12-21 — roster P3 du sélecteur d'agent tranché par Gilles : **option A** du memo [winston-proposition-roster-p3.md](winston-proposition-roster-p3.md) — le roster = les membres à `skill` des `roster.toml` des modules installés (lecture directe INV-3, filtre « skill présent sur disque » à la roster.py ; 9 agents sur cette machine), ligne = nom (800) + title en caption + hue avatar hash déterministe du code, system prompt = SKILL.md résolu du skill du membre. Open question bloquante du sélecteur (E06-REQ-01) réglée — plus rien de bloquant pour le slicing ; repli au slicing : Sofia.
- Decision: 2026-12-21 — découpe approuvée par Gilles : epic 1 `epic-chat-streaming-fenetre` (E06, chat streaming) puis epic 2 `epic-gate-capacite-modele` (E07, gate capacité, `after` E06) ; budget contexte tissé dans E06 ; `initiative-native-views` ajouté au `after` de l'initiative (besoin : primitive overlay + pile Esc, panneau Sessions, écran Réglages pour la carte gate). Verdicts Sally (ux-epic final) et Winston (arch-epic final, AD-1..AD-8 `[ADOPTED]` validés Gilles) adoptés comme companions ; multimodal différé au-delà de P3 (AD-8, voir deferred-work.md).
- Clôture confirmée par Gilles le 2026-12-22 (« oui ») contre les preuves d'implémentation : INIT-03 intégralement couvert — 4/4 stories done, les deux epics clos (epic-chat-streaming-fenetre : 6 Done when cochés contre evidence-e06-s1/s2, réserve « pulsation dot live » consignée comme l'exige AGENTS.md ; epic-gate-capacite-modele : 5 Done when cochés, verdict gate « conforme » frais de qwen4-35b-a3b le 2026-12-22 14:43, commit 1a7b42f). Outcome atteint : Gilles tient une conversation live dans la fenêtre contre son LM Studio du PC fixe, annulable à tout moment sans jamais perdre le texte partiel (règle d'or prouvée), avec sessions relues du ledger et coût visible honnête. Bug post-revieu du contrat E06-REQ-01 (composer multi-lignes enveloppé) corrigé le jour même (1370cc9) et son ticket accepté done. Reste porté en suivi tracé : chiffrage des budgets de contexte → spike backlog `spike-chiffrage-budgets-contexte.md` (Winston) ; travaux différés au deferred-work.md (F6 wayland-data-control, F4 couverture de fonte, E12 newline ledger, Exit-placeholder, multimodal AD-8). Rétro E06 lancée en headless sur décision Gilles (« oui », 2026-12-22) — artefact au dossier de l'épique. Conséquence : P4 (`initiative-tool-loop-flows`) est débloquée — son slicing se fait dans un chat dédié, le spike de chiffrage en entrée.