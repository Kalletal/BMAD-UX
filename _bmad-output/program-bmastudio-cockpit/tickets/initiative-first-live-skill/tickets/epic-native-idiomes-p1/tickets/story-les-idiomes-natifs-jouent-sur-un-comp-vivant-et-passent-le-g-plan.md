---
title: 'Shell eframe frameless — slice E01-REQ-01 (fenêtre unique sans chrome OS)'
type: feature
ticket: 1
created: '2026-12-16'
status: in-progress
baseline_revision: 539bc681bb7bc7bafa6c1679d77e0df16ab876a8
route: oneshot
route_source: pinned
risk: high
review: quick
review_source: pinned
lenses_ran: []
review_loop_iteration: 0
context:
  - _bmad-output/prototypes/bmad-studio/DESIGN.md
  - _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md
  - _bmad-output/prototypes/bmad-studio-native/handoff-winston-v2.md
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E01-REQ-01, E01-REQ-02, E01-REQ-03, E01-REQ-04, E01-REQ-05, E01-REQ-06, E01-REQ-07 (story 1.1 couvre les sept ; **ce run ne construit que E01-REQ-01** — les REQ 02..07 restent des slices ultérieurs du même plan)

**Problem:** BMAStudio n'a aucun shell applicatif : la story exige une fenêtre eframe unique dont le chrome est 100 % app-drawn (gate sensoriel P1, risque « craft idiomes sous-estimé »). Rien n'existe encore en Rust dans le dépôt.

**Approach:** Créer le projet Cargo minimal (`bma-studio/`) avec un shell eframe/wgpu qui ouvre **une seule fenêtre sans décoration OS** au lancement — premier slice de la story, posant la base sur laquelle les REQ 02..07 (titlebar dessinée, drag, scrollbars, tooltips, face-pop, état pressé) viendront se brancher.

</frozen-after-approval>

## Tasks & Acceptance

**Execution:**
- [x] `bma-studio/Cargo.toml` -- créer le projet binaire `bma-studio`, dépendance eframe (features wgpu), édition 2021+ -- premier artefact Rust du dépôt ; doit compiler offline après fetch initial
- [x] `bma-studio/src/main.rs` -- shell eframe minimal : viewport frameless (`Decorations::None`) au démarrage, titre « BMAStudio », contenu de placeholder sombre neutre (aucune logique métier — non-goal epic) -- E01-REQ-01

**Acceptance Criteria:**
- E01-REQ-01: WHEN le build est lancé, THEN une unique fenêtre eframe s'ouvre sans décoration du gestionnaire de fenêtres (aucun titlebar/bord OS visible ; chrome à venir par l'app dans les slices suivants).

## Implementation Notes

Agent-owned. Oneshot : ce run borne E01-REQ-01 seul (demande explicite de Gilles) — la story 1.1 n'est pas terminée après ce slice ; le plan reste ouvert pour REQ 02..07 et le gate sensoriel hitl.
- `eframe` avec `default-features = false` exige les features plateforme `x11`/`wayland` : sans elles, winit ne compile pas sous Linux (surprise rencontrée au premier build).
- Backend rendu explicitement `Renderer::Wgpu` comme demandé par l'epic ; titre de fenêtre « BMAStudio ».
- Fichiers créés : `bma-studio/Cargo.toml`, `bma-studio/src/main.rs`, `bma-studio/.gitignore` (target/), `bma-studio/Cargo.lock` (versionné, projet binaire).
- Vérification plan exécutée : `cargo build` SUCCESS. Le check manuel (fenêtre frameless) n'est pas automatisable ici ; à jouer par Gilles au lancement du démo.
- Risque résiduel pour le gate E01-REQ-01 : sur Linux, la disparition des décorations dépend du compositeur (`_MOTIF_WM_HINTS` sous X11, `xdg_toplevel.set_decorations` sous Wayland) ; aucun fallback côté code — un échec visuel serait environnemental.
- `accesskit` (a11y) est désactivé par `default-features = false` : à réactiver avant les REQ de focus ring clavier (vues P2) — consigné dans deferred-work.md.

## Plan Change Log

Append-only; vide jusqu'au premier loopback de review.

## Review Triage Log

Passe « quick » (lens unique, sous-agent session 783e4985) — verdicts : 0 high / 1 medium / 1 low / 0 maybe-false.

- **F1 polices absentes (`default_fonts`/`system_fonts`) → texte non rendu** — `false`. Réfuté par les faits : `cargo tree -e features` montre `epaint feature "default_fonts"` actif (tiré par la dépendance directe `egui = "0.31"` avec défauts) ; dans epaint 0.31.1 `text/fonts.rs`, `begin_pass` installe les polices sous `cfg(feature = "default_fonts")`. Pas de changement nécessaire.
- **F2/F3 couleurs et texte du placeholder hors tokens DESIGN.md** — `medium`, vrai (contrat « tokens transplantsés tels quels », bg-dark #0F1115 / text-dark #E8EBF0). Route : patch appliqué — `BG_DARK`/`TEXT_ON_BG` dérivés des tokens dans `main.rs`.
- **F4 newlines de fin manquantes sur les 3 fichiers** — `low`, vrai (confirmé via xxd). Correction triviale balaillée dans l'édition du même patch ; aucun coût ajouté.
- **F5 double pin eframe/egui « 0.31 »** — `false`. Cargo.lock versionné fige 0.31.1/0.31.1 (pratique standard projet binaire) ; un futur désalignement échouerait bruyamment au build, pas de corruption silencieuse.
- **F6 conformité frameless prouvée uniquement par report manuel + caveat compositeurs** — `false` comme défaut : la table de vérification de la story prescrit explicitement « Démo build réel (visuel) » sur Gilles ; conforme au plan. Caveat compositeur noté en Implementation Notes pour le gate.

## Verification

**Commands:**
- `cargo build --manifest-path bma-studio/Cargo.toml` -- expected: SUCCESS, zero errors (warnings tolérés)

**Manual checks (if no CLI):**
- Lancer le binaire : une unique fenêtre s'ouvre, sans titlebar ni bordure dessinée par l'OS (frameless). Vérification visuelle finale réservée au gate sensoriel de Gilles en fin de story.