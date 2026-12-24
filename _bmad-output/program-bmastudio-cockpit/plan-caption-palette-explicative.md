---
title: 'Palette Ctrl+K : caption explicative d''une phrase au-dessus du champ de recherche'
type: feature
ticket: ''
created: '2026-12-24'
status: built
baseline_revision: '3d1570e'
route: oneshot
route_source: user-direct
risk: low
review: none
review_source: user-direct
lenses_ran: []
context:
  - bmad-ui/src/palette.rs
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** la palette Ctrl+K ne sert QU'à copier la commande canonique d'un agent ou d'un skill (référence à coller dans une conversation), mais rien ne le dit avant le clic. Demande utilisateur 2026-12-24, verbatim : « Si ça ne sert qu'à copier la commande associé, j'aimerai un texte explicatif en une phrase, au dessus de la barre de recherche. »

**Approach:** une phrase explicative peinte AU-DESSUS du champ de recherche (micro-typo FAINT, idiome micro-labels, clippée au padding de la carte comme la query du champ) ; le champ est décalé de 18 px dessous (ligne 12 + gouttière 6) ; le corps de liste absorbe le décalage, la carte garde sa taille 560×480. Wording FIGÉ mot pour mot, audité par test.

## Boundaries & Constraints

**Always:** contrat V4 intact (copie = référence, jamais envoi ni ouverture) ; wordings existants conservés mot pour mot ; géométrie testée recopiée dans `geom_test` (visée du thumb et des lignes dans les tests headless).

**Never:** changer la taille de la carte ni les idiomes liste/pied/scrollbar ; envoyer ou ouvrir quoi que ce soit.
</frozen-after-approval>

## Implementation Notes

- Wording choisi (une phrase) : `W_CAPTION_PALETTE` = « Cherche un agent ou un skill, puis Entrée ou clic copie sa commande /nom à coller dans une conversation. » — tient sur UNE ligne à 9,5 px dans les 520 px utiles de la carte (vérifié visuellement, capture 01) ; clippé au padding si écran étroit (idiome champ).
- Caption peinte avant le champ dans `peindre_palette` ; `champ_rect` décalé de `+18.0 * p` ; `geom_test` (tests headless) mirror le même décalage — les tests de visée (drag thumb, clic ligne) suivent automatiquement.
- Audit du wording : `caption_explicative_word_for_word` (mot pour mot, discipline des wordings figés).
- Fichier touché : `bmad-ui/src/palette.rs` uniquement.

## Review Triage Log

Aucune revue formelle lancée : micro-changement (une galley + un décalage de géométrie) sur demande directe de l'utilisateur ; couvert par les tests (169) + la vérification visuelle AGENTS.md ci-dessous. Aucun workflow BMad n'exigeait de reviewers indépendants pour ce slice.

## Verification

**Commands:**
- `cargo test -p bmad-ui` -- SUCCESS : 169 passés (168 + `caption_explicative_word_for_word`).
- `cargo build --workspace` -- SUCCESS.

**Revue visuelle AGENTS.md 2026-12-24 17:14–17:16 (binaire `cargo run -p bmad-ui`, fenêtre BMAStudio, backend computer-use-linux/portal) — preuves dans `preuves-visuelles/caption-palette-explicative/` de cet epic :**
- `01-caption-ctrl-k.png` — Ctrl+K : la phrase « Cherche un agent ou un skill, puis Entrée ou clic copie sa commande /nom à coller dans une conversation. » peinte EN UNE SEULE LIGUE et COMPLÈTE au-dessus du champ (micro-typo FAINT, alignée au padding de la carte) ; champ + focus ring, groupes AGENTS, pied « Échap referme · clic hors panneau » intacts ; aucune troncature, aucune régression de layout (corps de liste légèrement plus court, carte 560×480 inchangée).
- `02-clic-fermeture-nominal.png` — clic sur une ligne avec la géométrie décalée : validation toujours là (copie + fermeture ~1,1 s — capture après 3 s : palette refermée, UI normale) ; instance de revue terminée, instance utilisateur distincte NON touchée.