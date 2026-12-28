---
title: "Agents de la table ronde non cliquables — le clic doit ouvrir leur fenêtre de discussion"
ticket: 17
status: done
---

# Clic carte agent table ronde — triage 2026-12-28 : DÉJÀ CORRIGÉ (931fe63)

## Contexte

Signalé par Gilles le 2026-12-28 : « quand on démarre un nouveau projet et que des agents sont
autour de la table, aucun n'est cliquable. Hors, il était convenu que lors du clic sur un agent
il devait s'ouvrir sa fenêtre de discussion. » Contrats lus avant le fix (règle repo
`regle-mockups-desc-reference-tous-tickets`) : comp `mockups/dashboard-native.html`
(`.tile{cursor:pointer}`, `onclick=openProfile`) et DESIGN.md l.113 (hover reveal).

## Correctif existant

**Commit `931fe63`** : geste `GestesDashboard.agent_clic` + cartes `.tile` cliquables (comp :
`cursor:pointer` + `onclick`, hover bordure `#465066`) ; `TILE_HOVER_BORDER` transposé du comp ;
réouverture via la surface RÉELLE unique partagée avec le sélecteur Sessions
(`ouvrir_discussion_agent`, E14-REQ-02/E06) — sémantique CONTINUE (un panneau déjà ouvert
continue la conversation). Preuve visuelle : `_bmad-output/evidence-bug-clic-agent-table/`
(captures avant/après, revue visuelle AGENTS.md). Findings de revue E15 S2 portant sur ce travail
(BH5–BH8) différés dans `deferred-work.md` — hors périmètre de ce ticket.

## Disposition

Clos **done** le 2026-12-28 (sync board du lot « tous les bugs du backlog ») — le correctif a
livré le même jour avant resynchronisation du board ; aucun code de ce cycle. Référence : commit
`931fe63`, dossier preuves `evidence-bug-clic-agent-table/`.