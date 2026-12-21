---
title: "BMAStudio — UX v2, rendu Rust natif"
template: ux-quick
label: "Quick UX Spec"
status: final — validée par Gilles sur les comps, 2026-12-16
created: 2026-12-16
updated: 2026-12-16
mode: fast
companions: [EXPERIENCE.md]
sources:
  - ../bmad-studio/DESIGN.md          # subsiste — contrat de tokens vivant, transplanté dans le moteur natif
  - ../solution-design-bmastudio-cockpit/sally-brief-connexion-inference.md   # contrat technique figé de Winston
note_v1: "La v1 HTML/CSS (index.html + EXPERIENCE) a été supprimée le 2026-12-16 après validation de cette v2 — récupérable via git commit 99a31d8. Le dossier ../bmad-studio/ ne subsiste que pour DESIGN.md."
---

# BMAStudio — UX v2, rendu Rust natif

Spec compacte du **second UX complet** pour BMAStudio — la version retenue : même produit et IA que la v1, mais conçue pour un rendu **Rust natif** (UI dessinée par l'app elle-même, façon [ArtCraft Native](https://github.com/storytold/artcraft/blob/main/artcraft-native/README.md) — egui/slint sur Rust pur, pas de WebView). La v1 HTML/CSS a été supprimée le 2026-12-16 après validation par Gilles (récupérable : git `99a31d8`) ; seuls [`../bmad-studio/DESIGN.md`](../bmad-studio/DESIGN.md) (tokens) et ce dossier v2 pilotent désormais. En cas de conflit, le compagnon [EXPERIENCE.md](EXPERIENCE.md) gagne sur ce résumé.

## Table of Contents

- [Goal and surfaces](#goal-and-surfaces)
- [Key flow](#key-flow)
- [States and microcopy](#states-and-microcopy)
- [Visual direction and mockups](#visual-direction-and-mockups)
- [Open questions](#open-questions)

## Goal and surfaces

Même cockpit que la v1 — « agents autour de la table ronde, les skills sont ce qu'ils portent », filesystem = base de données, principe zéro-token. La différence : plus aucune surface navigateur (chrome OS, scrollbars système, focus ring web). Les 4 surfaces porteuses :

| Surface | Rôle | Comp |
|---|---|---|
| Dashboard cockpit (table ronde) | Qui travaille maintenant + prochaine action | [mockups/dashboard-native.html](mockups/dashboard-native.html) |
| Réglages → Serveur d'inférence (**fenêtre flottante** ouverte par l'icône Réglages du rail ; page standalone obsolète supprimée) | Brancher et vérifier le serveur LM Studio/Qwen4 avant P3 | [dashboard-native.html?demo=regl](mockups/dashboard-native.html?demo=regl) (connecté), [`?demo=regmcp`](mockups/dashboard-native.html?demo=regmcp) (onglet MCP) ; états d'erreur archivés dans `captures/regl-err.png` |
| Profil agent (face-pop, radius 20 « qui vient vers toi ») | ~~Profiler + Parler → chat **en remplacement** du profil~~ → entrée du chat depuis Sessions (« ＋ Nouvelle conversation » → agent du disque), Decision 2026-12-21 ; contrat natif sous [epic E06](../../program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/ux-epic-chat-natif/EXPERIENCE.md) | [dashboard-native.html?demo=profile](mockups/dashboard-native.html?demo=profile), [chat](mockups/dashboard-native.html?demo=chat) |
| Palette `Ctrl+K` | Commande fuzzy skills/agents ; Enter copie la commande + toast | [dashboard-native.html?demo=palette](mockups/dashboard-native.html?demo=palette) |

**Densité de la table** (décision Gilles 2026-12-16, remplace les cartes vides) : aucun siège vide — les **9 personas réels du repo** (Mary, John, Winston, Sofia, Sally, Amelia, Clio, Nadia, Smithy), et **un seul bouton « Inviter un agent »** en bas-gauche de la scène. Chaque invitation fait entrer une tuile qui **agrandit l'ellipse automatiquement** (les sièges existants se réorganisent avec une courbe .45s) — jusqu'à la capacité 12 du DESIGN.md, au-delà : « Table complète », le repli en rangées restant le pattern v1. Les candidats de démo (Quinn/Rita/Leo, tagués `démo` dans le comp) seront remplacés par les modules communautaires réels.

Form-factor : fenêtre desktop plein écran ou redimensionnable, **chrome dessiné par l'app** (titlebar custom, boutons fenêtre dessinés, barre de statut basse). Moteur exact (egui vs slint) = décision Winston.

## Key flow

« Brancher le serveur d'inférence et rendre la table ronde live » — contrat technique de Winston inchangé :

1. Entrée : icône **Réglages** en bas du rail d'activités → la surface s'ouvre en **fenêtre flottante au-dessus du cockpit** (décision Gilles 2026-12-16), avec tabs extensibles « Serveurs MCP » / « Recherche web » déjà posés.
2. Onglet « Serveur d'inférence » pré-rempli : URL `http://localhost:1234/v1`, clé API optionnelle, timeout 30 s.
3. Clic sur **Tester la connexion** → ping réel `GET /v1/models` côté Rust — seul appel réseau du flux, gratuit (zéro-token). État « Test en cours » : bouton désactivé, spinner dessiné nativement.
4. **Climax** : liste des modèles réellement chargés apparaît dans le select — le modèle par défaut se choisit uniquement dans cette liste vérifiée, jamais de saisie libre. Dot vert + « Connecté — 2 modèles chargés · 42 ms ».
5. Le dashboard hérite du résultat : dots de présence alimentés par `/v1/models` et le watcher, sans aucune requête modèle implicite depuis les Réglages.

**Branche d'échec** (voir table ci-dessous) : chaque cas revient à l'étape 3 via un bouton Réessayer — jamais d'impasse.

## States and microcopy

Trois états serveur uniques, système de dots v1 réutilisé — pas de quatrième état.

| État | Traitement visuel | Microcopy (français chaud) |
|---|---|---|
| Test en cours | dot accent + anneau pulsé ; bouton désactivé | « Test en cours… » |
| Connecté | dot vert plein | « Connecté — serveur joignable » + latence du ping |
| Injoignable · serveur éteint | dot rouge | « LM Studio semble éteint — vérifie qu'il tourne, puis **Réessayer** » |
| Injoignable · modèle non chargé | dot rouge (même famille) | « Le serveur répond mais aucun modèle n'est chargé — ouvre LM Studio et charge Qwen4. » + Réessayer |
| Injoignable · timeout | dot rouge | « Pas de réponse en 30 s — le PC fixe est-il joignable en accès distant ? **Réessayer** » |

Premier lancement sans projet : welcome surface v1 reprise (« Aucun projet BMAD détecté ici »). Accessibility/clavier hérités de la v1 sans changement : `Ctrl+K`, `Ctrl+B`, `Esc` — et le rendu natif les rend **visibles en permanence** (chips kbd dans la sidebar + barre de statut), au lieu d'être des raccourcis cachés.

## Visual direction and mockups

Le DNA v1 est repris tel quel (il est stack-agnostique) : ink blues en 4 marches, accent cool blue réservé au live/actionnable, Inter, statuts couleur-data uniquement, radius ≤ pills. Ce qui change pour le natif — c'est toute la colonne vertébrale du doute de Gilles :

| Idioome web (v1) | Idioome natif (v2) |
|---|---|
| Chrome/fenêtre délégués au système ou absents | **Titlebar et boutons fenêtre dessinés par l'app** (zone de drag intégrée) |
| Scrollbars navigateur | Barres overlay fines 8 px dessinées, rail transparent ; contenu calibré pour ne pas scroller au fullscreen |
| Tooltips `title=` du navigateur | Popups custom 150 ms |
| Transitions CSS (.3s easings) | Motion immediate-mode : 120–180 ms courbes explicites ; le face-pop (scale .94→1.075 overshoot) reste la signature, ré-implémentée en tween natif |
| Menu latéral liens-texte pleine hauteur (registre site web) | **Rail d'activités 64 px** : icônes + tooltips custom, vues de liste en panneaux flottants, cockpit permanent derrière — décision Gilles 2026-12-16 |
| Raccourcis claviers invisibles | Chips `Ctrl K` / `Esc` persistants dans la barre de statut — un outil pro affiche ses raccourcis |
| États de survol uniquement | États pressés (`scale .98`) sur tout élément cliquable + focus ring accent discret pour la navigation clavier |

Aucun nouveau token, pas d'ambre, ombres = popups seulement (règles v1 en vigueur).

**Statut des comps (2026-12-16, validés par capture headless Firefox 1520×940 — zéro débordement)** : les deux écrans sont des comps HTML/CSS **hi-fi interactifs simulant les idiomes natifs** de la table ci-dessus (titlebar app-drawn, keycaps, scrollbars fines, focus rings, états pressés) — technologie d'exploration seulement. Premières versions SVG abandonnées (texte dessiné à l'aveugle → débordements). Le prototype v2 shipped sera construit **dans le moteur Rust choisi** ([open questions](#open-questions)), jamais en CSS. Captures de référence : `mockups/captures/`.

## Open questions

| Question | Propriétaire | Bloquant ? |
|---|---|---|
| Moteur de rendu : egui (proche ArtCraft Native) vs slint vs Tauri-crafté après tout | **Winston** | Oui — conditionne le prototype interactif v2 |
| Face-pop à .58s avec overshoot dans un contexte immediate-mode : gérable, mais l'échantillonnage des animations change la sensation — valider sur le premier comp vivant | Sally + Winston | Non |
| Light theme : conservé (v1) ou abandonné en v2 natif ? [ASSUMPTION: abandonné — dark-first renforcé par l'absence de chrome système à contrôler] | Gilles | Non |
| Placement Réglages bas-sidebar repris de la reco brief, jamais validé explicitement par Gilles [ASSUMPTION: validé par défaut pour la v2] | Gilles | Non |

---

**Bilan fast-mode :** 3 hypothèses taguées (light theme, placement Réglages, moteur rendu en attente Winston), aucune section réglée-out. La spec est prête à durcir en contrats `EXPERIENCE.md` finals dès que le doute sur la stack est tranché avec Winston — ou de revenir piocher dans la v1 gelée à tout moment.