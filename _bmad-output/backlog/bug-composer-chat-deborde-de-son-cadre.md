---
id: 1
type: bug
title: "Le cadre du composer chat ne suit pas le texte quand il s'enveloppe sur plusieurs lignes"
parent: none
covers: []
invariants: []
context:
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/ux-epic-chat-natif/EXPERIENCE.md
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/ux-epic-chat-natif/mockups/captures/chat-multiline.png
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/tickets/story-une-conversation-live-annulable-a-tout-moment.md
  - bmad-ui/src/chat.rs
after: []
assignee: ""
refined: true
hitl: false
risk: low
severity: P2
---

# Le cadre du composer chat ne suit pas le texte quand il s'enveloppe sur plusieurs lignes

## Description

Dans le panneau chat, quand le texte compose est un bloc long sans saut de ligne explicite,
l'editeur l'enveloppe visuellement sur plusieurs lignes mais le cadre du composer (pill /
`rounded.md`) reste dimensionné pour une seule ligne. Les lignes enveloppees se peignent sous
le cadre, en collision avec le hint « Échap referme · clic hors panneau ». Le contrat livré
(E06-REQ-01, section « Composer multi-ligne ») veut que le cadre bascule en `rounded.md` et
pousse jusqu'à six lignes en suivant le texte.

## Reproduction

1. `cargo run -p bmad-ui` ; ouvrir le chat depuis Sessions via le sélecteur d'agents.
2. Saisir ou coller un texte long sans saut de ligne explicite, assez large pour s'envelopper
   sur 2 lignes ou plus (exemple du signalement : une longue suite « aaaa… »).
3. Attendu : le cadre englobe toutes les lignes affichées (croissance ligne à ligne, max six).
   Actuel : le cadre reste haut une ligne (pill) ; les lignes 2–3 débordent dessous et
   chevauchent le hint de pied de panneau. Capture : Gilles, 2026-12-22.
4. Contraste : les sauts de ligne explicites (`Maj+Entrée`) font croître le cadre correctement —
   le défaut ne frappe que le wrapping visuel.

## Cause Hypothesis

Défaut vraisemblable dans `bmad-ui/src/chat.rs` : la hauteur du composer dérive du compte des
sauts de ligne explicites (`etat.composer.lines().count()`, ~L493, consommé par
`hauteur_composer`), alors que l'editeur enveloppe aussi le texte à la largeur disponible.
Le nombre de lignes « vues » (galley enveloppée) n'entre pas dans le calcul ; le cadre et le
rayon pill en héritent. À confirmer au build — aucune prescription de correctif ici.

## Acceptance Criteria

- **BUG-01 — Attendu :** WHEN le texte du composer s'enveloppe visuellement sur deux lignes ou plus, THEN le cadre du composer shall englober toutes les lignes affichées.
- **BUG-02 — Croissance plafonnée :** WHEN le texte dépasse six lignes enveloppees, THEN le composer shall rester à sa hauteur maximale.
- **BUG-03 — Défilement interne :** WHEN le texte dépasse six lignes enveloppees, THEN l'editeur shall défiler en interne pour montrer la dernière ligne.
- **BUG-04 — Pas de collision :** WHEN le composer affiche deux lignes ou plus, THEN aucun texte shall chevaucher le hint « Échap referme · clic hors panneau ».
- **BUG-05 — Non-régression Maj+Entrée :** WHEN l'utilisateur presse Maj+Entrée, THEN le cadre shall continuer de croître ligne à ligne comme livré en E06 S1.
- **BUG-06 — Test de regression :** WHEN la suite de tests tourne, THEN un nouveau test shall échouer sans le correctif sur un texte enveloppé sans saut de ligne.
- **BUG-07 — Test passÉ avec le correctif :** WHEN le correctif est appliqué, THEN ce même test shall passer.
- **BUG-08 — Preuve visuelle :** l'implémenteur shall consigner des captures avant/après conformes à la règle du dépôt (AGENTS.md) : bloc enveloppé 2–3 lignes, six lignes, et Maj+Entrée.

## References

- parent — none (standalone ; le travail livré concerné est la story S1 de l'épique epic-chat-streaming-fenetre, qui couvre E06-REQ-01)
- story — _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/tickets/story-une-conversation-live-annulable-a-tout-moment.md
- contrat UX — _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/ux-epic-chat-natif/EXPERIENCE.md, section « Composer multi-ligne » (touches, croissance, comp `mockups/captures/chat-multiline.png`)
- capture — _bmad-output/evidence-bug-composer-chat-cadre/01-composer-deborde-signale-gilles.png (Gilles, 2026-12-22)

## Notes

- Decision: 2026-12-22 — Gilles approuve le ticket tel quel (severity P2, standalone `backlog/`) :
  le correctif passe AVANT la clôture de E06 S1 / de l'épique E06, via `bmad-build` dans un chat
  neuf ; stories et épique restent en review jusque-là (Decision datée au Notes de l'épique).