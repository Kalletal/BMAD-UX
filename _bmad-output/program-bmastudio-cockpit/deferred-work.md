# Deferred work

- source_plan: `_bmad-output/program-bmastudio-cockpit/tickets/initiative-first-live-skill/tickets/epic-native-idiomes-p1/tickets/story-les-idiomes-natifs-jouent-sur-un-comp-vivant-et-passent-le-g-plan.md`
  summary: Réactiver la feature `accesskit` d'eframe (désactivée par `default-features = false`) avant tout REQ de focus ring clavier / accessibilité.
  evidence: Finding F1 de la revue quick sur le slice E01-REQ-01 : l'arbre Cargo ne contient aucun paquet `accesskit` ; le focus ring clavier complet est un critère des vues P2 et l'app actuelle n'a donc aucune support a11y.