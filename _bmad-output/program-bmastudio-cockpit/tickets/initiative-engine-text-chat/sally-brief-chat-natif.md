---
title: "Brief Sally — surface chat native (P3)"
status: brief de handoff — fresh chat avec Sally (bmad-agent-ux-designer, ux-epic) ; sortie attendue sous l'epic E06
created: 2026-12-21
sources:
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/initiative-engine-text-chat.md
---

# Brief Sally — chat natif en P3

## Pourquoi ce brief

Le contrat UX figé dit « Profiler + Parler → chat **en remplacement** du profil », mais le profil
agent natif n'arrive qu'en P6 (table ronde, Decision: 2026-12-17). La surface chat native n'a donc
**aucun contrat** : EXPERIENCE.md — qui gagne en conflit surface — ne dit rien du chat ; il n'existe
qu'une ligne dans ux-quick et le comp HTML v1 `chat.png`. À régler avant de détailler les stories
de l'epic E06 (`epic-chat-streaming-fenetre`).

## Acté par Gilles (ne pas rouvrir)

- **Point d'entrée** : depuis le panneau Sessions — « Nouvelle conversation » → choix de l'agent
  depuis le disque → panneau chat (Decision: 2026-12-21). Pas de profil agent minimal, pas de vue
  Agents (hors P2).
- **Dark-only** (Decision: 2026-12-20) ; aucun nouveau token hors DESIGN.md (règle v1 en vigueur).
- Contrat Réglages / connexion inférence **figé** (sally-brief-connexion-inference.md) — ne pas rouvrir.

## À régler (livrable `ux-epic`)

1. **Panneau natif** : géométrie sur la primitive overlay existante (E03) et sa pile Esc ; ouverture
   avec ou sans face-pop ; en-tête (nom + rôle de l'agent, « la session apparaît dans Sessions ») ;
   cartes-suggestions du comp chat.png ou équivalent natif.
2. **États** : streaming en cours (dot/pulsation au vocabulaire E03), annulation (bouton + état
   pendant l'annulation), erreur en milieu de flux (wording honnête par cas, même famille que la
   connexion), état vide (modèle pas configuré, aucune session), fin de session (ce qui reste affiché).
3. **Sessions en P3** : ce que le panneau Sessions affiche avec une seule session pilote (dot live =
   session moteur vivante, INV-2) ; historique relu depuis le ledger ou non.
4. **Métrique de tokens** : où elle s'affiche (en-tête du panneau ? barre de statut ?) et sous quelle
   forme — la méthode de mesure est à Winston (arch-epic), l'affichage à Sally.
5. **Microcopy** : français chaud, vocabulaire des dots aligné sur l'existant.

## Intrants à lire

- Comp `mockups/captures/chat.png` + `mockups/dashboard-native.html?demo=chat` (référence HTML v1).
- `EXPERIENCE.md` (gagne en conflit surface ; silencieux sur le chat → le gap à combler).
- `ux-quick-bmastudio-rust-native.md` (chaîne figée + table des états serveur, réutilisables).
- Solution design v2.0.0 (P3, flux « exécution d'un agent », INV-1/INV-2).
- Code vivant : `bmad-ui/src/rail.rs` (panneau Sessions + primitive overlay), `bmad-ui/src/main.rs`.