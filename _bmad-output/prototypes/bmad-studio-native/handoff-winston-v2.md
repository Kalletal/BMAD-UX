---
title: "Handoff — BMAStudio v2 UX (validée) → Winston, arbitrage Rust natif"
status: ready-for-architect
created: 2026-12-16
author: Sally (bmad-agent-ux-designer), validé Gilles sur les comps
for: Winston — bmad-agent-architect
parent: solution-design-bmastudio-cockpit.md
---

# Handoff Winston — v2 UX validée, arbitrage en attente

Gilles a **validé la direction UX v2** (comps interactifs + contrats). Ce qui t'attend et les décisions à ne pas rouvrir.

## Ce qui est DECIDE (UX — gelé)

| Décision | Où c'est écrit |
|---|---|
| Rendu natif visé (pas de WebView shipped) ; chrome app-drawn : titlebar, boutons fenêtre, scrollbars overlay 8 px, tooltips custom, barre de statut basse | `EXPERIENCE.md` v2 — « Comportements liés au rendu natif » |
| Navigation = **rail d'activités 64 px** (icônes + tooltips obligatoires, vues en panneaux flottants) — la sidebar liens-texte de la v1 est abolie | idem |
| Réglages = **fenêtre flottante** au-dessus du cockpit (jamais une page) ; tabs Serveur d'inférence / Serveurs MCP | `EXPERIENCE.md` + comps |
| Écran connexion inférence : contrat technique figé inchangé — ping `GET /v1/models` côté Rust, liste de modèles **vérifiée** (zéro saisie libre), 3 états uniques (`Connecté`/`Injoignable`/`Test en cours`), zéro-token | `sally-brief-connexion-inference.md` + spec du run |
| Serveurs MCP : stdio local seulement, sélection d'outils **par session** persistée, pas d'auth distante, pas de marketplace — contrat clos | `mcp-settings-spec.md` |
| Recherche web : **switch simple**, moteur SearXNG sans clé (exclus : Tavily/Brave/Exa = clés requises), éteint par défaut | `EXPERIENCE.md` + spec MCP |
| Table ronde : ellipse auto-extensible jusqu'à 12 sièges (9 personas réels v7), bouton inviter, zéro carte vide ; roster complet = 9 agents / ~28 skills actifs de l'install BMAD 7 du repo | comps `dashboard-native.html` |
| Identité visuelle inchangée : tokens de `../bmad-studio/DESIGN.md` transplantsés tels quels dans le moteur natif | ce dossier + DESIGN.md v1 (dossier parent) |

## Ce qui t'appartient — LA question ouverte

1. **Moteur de rendu : egui vs slint** (vs Tauri-crafté, défavorisé par la décision « pas shipped en WebView »). Critères UX à préserver dans le choix :
   - face-pop signature (.58s overshoot scale 1.075 + settle) — gérable en tween immedi-mode ?
   - titlebar custom + drag zone sans helpers navigateur (les deux peuvent)
   - scrollbars overlay fines et tooltips custom (egui/slint le permettent ; coût de craft à évaluer)
2. **Ping inférence** : client HTTP `GET /v1/models` côté Rust (reqwest ?), timeout configurable 30 s — la réponse alimente liste vérifiée + dots dashboard.
3. **Lancement serveurs MCP** : spawn stdio + handshake d'outils au démarrage de session ; persistance « sélection par session ».
4. Pointeur SearXNG sans clé (config instance) — détail d'implémentation libre.

## Carte des fichiers du run (validés)

- `ux-quick-bmastudio-rust-native.md` — spec UX complète (status: final, 2026-12-16)
- `EXPERIENCE.md` — spine comportemental v2 (gagne sur la spec en conflit)
- `mcp-settings-spec.md` — contrat clos de l'écran MCP (ne se rouvre pas sans besoin d'auth distante)
- `mockups/dashboard-native.html` — l'unique comp interactif (dashboard + Réglages en fenêtre flottante) ; la page standalone Réglages obsolète a été supprimée après validation. Le prototype shipped sera dans le moteur choisi, jamais en CSS
- `mockups/captures/` — captures de référence validées

## Hors périmètre v2 (rappel)

Analytics de latence · multi-serveurs d'inférence · auth MCP distante · marketplace. La v1 HTML/CSS est supprimée (récupérable : git `99a31d8`) ; seul son `DESIGN.md` subsiste comme contrat de tokens.