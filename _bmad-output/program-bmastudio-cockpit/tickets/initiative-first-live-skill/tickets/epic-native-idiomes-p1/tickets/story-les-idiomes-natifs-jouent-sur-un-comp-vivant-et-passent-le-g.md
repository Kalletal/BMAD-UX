---
id: 1
type: story
title: "Les idiomes natifs jouent sur un comp vivant et passent le gate de Gilles"
parent: epic-native-idiomes-p1
covers: [E01-REQ-01, E01-REQ-02, E01-REQ-03, E01-REQ-04, E01-REQ-05, E01-REQ-06, E01-REQ-07]
context: [_bmad-output/prototypes/bmad-studio/DESIGN.md, _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md]
after: []
refined: true
hitl: true
risk: high
---

# Les idiomes natifs jouent sur un comp vivant et passent le gate de Gilles

## Description

Sur un comp de démo, les quatre idiomes contractuels (titlebar app-drawn + drag, scrollbar overlay 8 px, tooltip custom 150 ms) et le face-pop signature tournent en tween immediate-mode ; Gilles valide la sensation sur build réel. Étape hitl : **la validation sensorielle finale est un geste de Gilles** sur le build construit — pas une étape de l'agent.

## Requirements

- **E01-REQ-01 — Fenêtre frameless unique :** BMAStudio ouvre une fenêtre eframe sans décoration ; aucun chrome OS dessiné par le gestionnaire de fenêtres n'est visible.
- **E01-REQ-02 — Titlebar app-drawn fonctionnelle :** l'app dessine sa titlebar (mark + titre à gauche, minimize/maximize/close à droite) et chaque clic sur un bouton accompli son action OS.
- **E01-REQ-03 — Zone drag centrale :** WHEN le pointeur glisse dans la zone centrale de la titlebar, THEN l'app déplace la fenêtre avec tout son contenu.
- **E01-REQ-04 — Scrollbars overlay 8 px :** WHEN une surface scrollable déborde, THEN l'app dessine sa scrollbar overlay 8 px sur rail transparent et ne délègue jamais au système.
- **E01-REQ-05 — Tooltip custom 150 ms :** WHEN le pointeur survole un déclencheur du démo, THEN l'app affiche son propre popup dessiné après 150 ms ; aucun tooltip OS natif n'est autorisé.
- **E01-REQ-06 — Face-pop signature en tween natif :** WHEN déclenché sur le comp vivant, THEN le moteur joue la courbe .58s overshoot scale 1.075 puis settle (.982/1.012) en immediate-mode.
- **E01-REQ-07 — État pressé des contrôles dessinés :** WHEN un contrôle cliquable de l'app est pressé, THEN il affiche l'état scale .98 (~60 ms).

## Invariants & Boundaries

- Binding invariants : aucun au niveau epic pour cet idiom batch (ni tokens serveur, ni statut live, ni store — INV-1/2/3 sans effet ici).
- Must not change : les contrats figés hors périmètre P1 — barre de statut 26 px, tooltips du rail 64 px, fullscreen alt+Enter, welcome surface, focus ring clavier complet (exit P2) ; aucun fichier projet lu (la démo est autonome).

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| [E01-REQ-01] | Lancement du build | Fenêtre unique, bords et titlebar dessinés par l'app, zéro chrome OS | Démo build réel (visuel) |
| [E01-REQ-02] | Clic sur minimize / maximize / close de la titlebar dessinée | Chaque bouton accomplit son action OS attendue | Démo build réel + capture des trois états |
| [E01-REQ-03] | Glisser dans la zone centrale de la titlebar | La fenêtre se déplace, contenu solidaire, sans flicker | Démo build réel |
| [E01-REQ-04] | Scroll d'une liste longue du démo | Scrollbar overlay 8 px rail transparent (thumb `line-dark` arrondi), aucune scrollbar système visible | Démo build réel + test négatif : OS scrollbars absentes |
| [E01-REQ-05] | Survol d'un déclencheur de tooltip | Popup dessiné par l'app après ~150 ms ; jamais de tooltip natif OS | Démo build réel, minutage à l'œil sur deux survols |
| [E01-REQ-06] | Déclenchement du face-pop sur le comp vivant | Overshoot jusqu'à scale 1.075 puis settle (.982/1.012) en .58s, tween immediate-mode fluide | Démo build réel + mesure de pacing (Notes) |
| [E01-REQ-07] | Presser un bouton drawn ou une puce du démo | État scale .98 visible ~60 ms au pressage | Démo build réel |
| Gate sensoriel (hitl) | Gilles joue le démo complet sur le build réel | Verdict explicite : sensation validée OU échec → décision repli slint enregistrée avant toute vue | Validation manuelle Gilles, consignée en Notes du ticket |

Verify: ouvrir le build réel, jouer les quatre idiomes et le face-pop sur le comp vivant — Gilles dit oui ou non au gate sensoriel.

## References

- parent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-first-live-skill/tickets/epic-native-idiomes-p1/epic-native-idiomes-p1.md, section Requirements
- design — _bmad-output/prototypes/bmad-studio/DESIGN.md (tokens thumb `line-dark` et motion transplantés tels quels)
- ux-system — _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md, section Comportements liés au rendu natif (contractuel, gagne en conflit surface)
- contract — _bmad-output/prototypes/bmad-studio-native/handoff-winston-v2.md, décisions DECIDE (gelées par Gilles sur les comps)

## Notes

- Decision: 2026-12-16 — périmètre P1 borné aux quatre idiomes + face-pop ; statut bar, rail, fullscreen et focus ring complet restent aux vues (P2). Approuvé Gilles.
- Check au-delà des critères (risk high) : consigner le pacing de frames sous stress scroll combiné (liste longue scrolée pendant que le tween tourne) — pas de chute visible mesurée sur la machine cible ; résultat noté ici à la livraison.