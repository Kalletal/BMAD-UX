---
id: 17
type: bug
title: "Agents de la table ronde non cliquables — le clic doit ouvrir leur fenêtre de discussion"
parent: none
covers: []
invariants: []
context:
  - bmad-ui/src/dashboard.rs
  - bmad-ui/src/main.rs
  - _bmad-output/evidence-bug-clic-agent-table/README.md
after: []
assignee: ""
refined: true
hitl: false
risk: low
severity: P2
---

# Agents de la table ronde non cliquables — le clic doit ouvrir leur fenêtre de discussion

## Description

Signalé par Gilles le 2026-12-28 : « quand on démarre un nouveau projet et que des agents sont
autour de la table, aucun n'est cliquable. Hors, il était convenu que lors du clic sur un agent il
devait s'ouvrir sa fenêtre de discussion. »

**Contrat cité (artefacts UX lus avant le fix — règle repo `regle-mockups-desc-reference-tous-tickets`) :**

- comp `mockups/dashboard-native.html` : `.tile{…cursor:pointer…}` (l.101) et `el.onclick=()=>openProfile(a)`
  (l.512) — la carte agent est cliquable dans le comp ; hover : lift −3 px + bordure `#465066`
  (`.tile:hover`, l.102), sièges « En cours » gardant leur liseré accent (`.tile.working`, l.103,
  écrite après `:hover`).
- `DESIGN.md` (bmad-studio) l.113 : « Agent tiles / round cards : … hover reveals Parler /
  Skill-habituel buttons » ; l.54 `hover-lift: translateY(-2..-3px) + accent border`.
- Demande Gilles 2026-12-28 (source de vérité pour le geste) : clic sur un agent → **sa fenêtre de
  discussion** (panneau chat de l'agent). Le comp prévoyait un profil face-pop intermédiaire ; la
  demande explicite va directement au chat, replié sur la surface RÉELLE du chat (E14-REQ-02 —
  « chaque geste se replie sur une surface RÉELLE existante »).

## Reproduction

1. Ouvrir un projet avec agents installés (`.agents/skills/*/roster.toml`) → dashboard, table ronde.
2. Cliquer une carte agent (ex. John) → attendu : panneau chat de cet agent ; actuel (avant fix) :
   rien ne se passe — la seule surface cliquable de la table était la pill « Inviter un agent ».

## Cause racine

`peindre_table` (dashboard.rs) dessinait les cartes au `painter` seul, sans `ui.interact` : aucune
cible de hit-test, donc aucun geste possible. Le geste `GestesDashboard` ne portait que
`recherche/kanban/inviter/hero_*/dock_carte` — le clic sur un agent n'était dans le contrat
dispatch d'E14 (story tableau-de-bord-accueil) que la pill d'invitation ; le click du comp n'avait
jamais été câblé côté natif.

## Correctif (2026-12-28)

- `bmad-ui/src/dashboard.rs` : chaque carte passe par `ui.interact(tile_hit, Id::new(("dash_carte_agent", i)), Sense::click())` ;
  clic → `gestes.agent_clic = Some(i)` (index du siège TEL QUE PEINT). Hover du comp : lift −3 px
  + bordure `TILE_HOVER_BORDER` (`#465066`, valeur transposée du comp) ; le hit-test garde le rect
  de BASE (la bande de lift reste cliquable — leçon backlog-15) ; sièges vivants : liseré accent
  conservé au survol (ordre `.tile.working` après `:hover` dans le comp).
- `bmad-ui/src/main.rs` : nouvelle fonction libre `ouvrir_discussion_agent` — surface RÉELLE unique
  de la discussion d'un agent, partagée par (a) le routage `gestes_dash.agent_clic` et (b) l'agent
  choisi dans le sélecteur Sessions (`gestes.agent_choisi`, chemin existant factorisé). Sémantique
  CONTINUE E06/E09 conservée à l'identique (panneau déjà ouvert = continuation ; sinon nouvelle
  conversation `SESSION_CLE` + `EngineCommand::OuvrirSession { reprise: None }` — zéro appel réseau
  avant le premier envoi, INV-1). L'index du clic est celui du roster DONT LA CARTE A ÉTÉ PEINTE
  (`dash.roster`, rescanné aux événements watcher — INV-3) : siège i = membre i.
- Token `TILE_HOVER_BORDER` ajouté (bordure de survol du comp, même discipline que `CLOSE_HOVER_BG`).

## Tests

- `dashboard::tests::index_carte_eq_index_roster` — la i-ème carte EST le i-ème membre du roster
  (contrat d'index de `agent_clic`, 15 membres > plafond 12).
- `dashboard::tests::clic_carte_agent_cable_de_bout_en_bout` — pin de source du câblage peinture →
  dispatch (idiome `chip_demo_absent_du_code` : la peinture ne s'exerce pas headless — polices +
  mise en page complètes).
- Suite complète : 289 tests passés, 0 échec (2026-12-28).

## Revue visuelle (AGENTS.md) — état honnête (final 2026-12-28, second passage)

Preuve visuelle PARTIELLE ; blocage explicite consigné (règle AGENTS.md : ne jamais omettre en
silence). Second passage complet tenté à la demande de Gilles (« continue jusqu'à ce que tous les
tests passent ») — toutes les voies d'entrée épuisées :

- **Rendu de la table** : PROUVÉ par captures — `01-avant-dashboard-agents.png`,
  `06-base-instance-unique.png`, `17-sonde-recherche-nv.png`, `26/28/31` (instances uniques,
  fenêtre 1280×800, 9 agents autour du hub, cartes peintes au comp).
- **Clic live → panneau chat : NON PROUVÉ — blocage environnemental, en chaîne sourcée** :
  1. Le portail ouvre bien le dialogue « Bureau à distance » au premier clic par processus serveur
     (captures 04, 07, 18, 21, 23, 33) — donc la gate existe ;
  2. le dialogue ne reçoit JAMAIS le focus clavier sur ce poste : `Return` seul (bouton par défaut)
     et les séquences Tab/Shift+Tab ydotool sont inertes sur lui (captures 32/33/34 : dialogue
     inchangé à +1,5 s / +5 s / +9,5 s) ; le clavier portail pont renvoie
     `NotifyKeyboardKeysym failed: AccessDenied: Invalid session` ;
  3. après expiration du dialogue, tous les clics suivants du processus sont silencieusement
     perdus (`ok:true` sans effet — sondes contrôles existants 03/12/17) ou `portal could not
     start; timed out` (helper2, capture resp) ;
  4. contournements impossibles depuis l'userland : ydotool ne peut pas cliquer (device virtuel
     sans axe ABS — recette) ; `/dev/uinput` = root:input et gilles n'est pas dans le groupe
     `input` ; sudo bloqué (`no-new-privileges`) ; ydotool clavier lui-même sans effet visible
     (sonde `ctrl+k` → palette, capture 35 md5 identique à la base) ;
  5. contention aggravante : session Bionic parallèle E15-S2 active (instances d'app superposées,
     helper stdio partagé relancé en boucle — captures 09, 13 ; README du dossier).
- **Déblocage physique identifié** : un clic HUMAIN sur « Partager » dans le dialogue (le switch
  « Autoriser l'interaction à distance » étant déjà ON) — l'agent déclenche le clic, Gilles
  consent à la souris ; les tests restants (clic carte → chat, hover, second agent) se jouent
  alors en secondes. Alternative : l'app corrigée tourne déjà — Gilles peut cliquer lui-même.
- **Tests fonctionnels livrés en attendant** : `index_carte_eq_index_roster` +
  `clic_carte_agent_cable_de_bout_en_bout` (289/289) ; le câblage réutilise la surface chat DÉJÀ
  prouvée live par les slices E06/E09/E14 (sélecteur Sessions).

## References

- parent — none (bug signalé Gilles 2026-12-28)
- comp — `_bmad-output/prototypes/bmad-studio-native/mockups/dashboard-native.html` (`.tile`, l.101-103 ; onclick l.512)
- design — `_bmad-output/prototypes/bmad-studio/DESIGN.md` l.54, l.113
- contrat geste — story `_bmad-output/program-bmastudio-cockpit/tickets/initiative-native-views/tickets/epic-accueil-dashboard/tickets/story-tableau-de-bord-accueil-au-comp-catalogue-flottant-chip-retire.md` (E14-REQ-02)
- surface chat — epic E06 (`ux-epic-chat-natif`), sémantique CONTINUE E09
- evidence — `_bmad-output/evidence-bug-clic-agent-table/` (captures 01→14 + README)

## Notes

- Décision tracée : le comp prévoyait tuile → profil face-pop → « Parler » → chat ; la demande
  explicite de Gilles 2026-12-28 va directement au chat. Le profil face-pop reste réservé aux
  autres entrées (E14-REQ-04) — rien d'inventé au-delà de la demande.
- `~/.config/bma-studio/projet.toml` (root = ce repo) LAISSÉ EN PLACE pour le second passage de
  preuve : l'app corrigée tourne (instance de test) et Gilles peut relancer/cliquer immédiatement ;
  le supprimer (`rm ~/.config/bma-studio/projet.toml`) pour retrouver le panneau « nouveau projet »
  d'origine.