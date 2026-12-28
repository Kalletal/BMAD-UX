---
name: "BMAStudio — contrat UX du chat natif (epic E06 epic-chat-streaming-fenetre)"
template: ux-epic
status: final
created: 2026-12-21
updated: 2026-12-29
companions: [ux-epic-chat-natif.md]
sources:
  - ../../../../../../prototypes/bmad-studio/DESIGN.md                                  # tokens hérités, lecture seule — aucun nouveau token
  - ../../../../../../prototypes/bmad-studio-native/EXPERIENCE.md                       # spine système — gagne en conflit surface ; ce fichier détaille le chat pour l'epic E06
  - ../../../../../../solution-design-bmastudio-cockpit/sally-brief-connexion-inference.md # contrat connexion figé — vocabulaire dots et erreurs réutilisé tel quel
  - ../../../sally-brief-chat-natif.md                                                  # brief de handoff (les 5 points réglés ici)
  - ../../../initiative-engine-text-chat.md                                             # P3, INV-2, Decision 2026-12-21 (point d'entrée chat)
mockups: [mockups/chat-natif.html, mockups/captures/]
---

# Contrat UX — chat natif (epic E06)

Contrat écran/état/microcopy du panneau chat natif. Hérite de `DESIGN.md` en lecture seule ; ne repose aucune règle globale. Les stories de l'epic E06 s'ancrent sur les sections `##` ci-dessous. Les IDs `E06-REQ-01…05` sont déclarés ici ; Sofia les repliera dans le fichier epic au slicing (Decision: 2026-12-21, point d'entrée tranché par Gilles).

## Table of Contents

- [Contexte et système hérité](#contexte-et-système-hérité)
- [Panneau chat natif — géométrie et pile](#panneau-chat-natif--géométrie-et-pile) (E06-REQ-01)
- [Flux — ouvrir une conversation](#flux--ouvrir-une-conversation) (E06-REQ-01)
- [Sélecteur d'agent — popover sur la table ronde](#sélecteur-dagent--popover-sur-la-table-ronde) (E06-REQ-01)
- [Presse-papiers — copier / coller](#presse-papiers--copier--coller)
- [Composer multi-ligne](#composer-multi-ligne) (E06-REQ-01)
- [États de la conversation](#états-de-la-conversation) (E06-REQ-02)
- [Sessions retirées — honnêteté en P3](#sessions-retirées--honnêteté-en-p3) (E06-REQ-03)
- [Métrique de tokens — affichage](#métrique-de-tokens--affichage) (E06-REQ-04)
- [Microcopy et voix](#microcopy-et-voix) (E06-REQ-05)
- [Clavier et accessibilité](#clavier-et-accessibilité)
- [Mockups et références visuelles](#mockups-et-références-visuelles)
- [Impacts système et différé](#impacts-système-et-différé)
- [Open questions](#open-questions)

## Contexte et système hérité

Le spine système `EXPERIENCE.md` ne disait rien du chat : ce contrat comble ce silence pour l'epic E06. Ce qui est déjà figé et n'est pas rouvert :

- **Point d'entrée** : clic sur une tuile agent de la table ronde → fenêtre agent (chat) ; « ＋ Nouvelle conversation » en en-tête de la fenêtre repart d'une session vierge (flux validé 2026-12-28, epic-flux-conversation-sans-sessions S1/S2 — le passage par le panneau Sessions de la Decision: 2026-12-21 est retiré). Pas de profil agent minimal, pas de vue Agents.
- **Dark-only** (Decision: 2026-12-20) ; **aucun nouveau token** hors `DESIGN.md` (règle v1 en vigueur) ; pas d'ambre.
- **Contrat Réglages / connexion figé** (`sally-brief-connexion-inference.md`) : trois états serveur uniques, wording d'erreur par cas + bouton Réessayer, zéro-token. Le chat réutilise ce vocabulaire, il n'en invente pas.
- **INV-1** (zéro-token : aucune requête modèle sans action explicite) et **INV-2** (jamais de faux vert : « en cours » exige une preuve) gouvernent tout ce fichier.
- **Méthode de mesure des tokens = Winston** (arch-epic) ; l'affichage est réglé ici (section Métrique de tokens).

## Panneau chat natif — géométrie et pile

Handle court : **panneau chat**. Exige : `E06-REQ-01`.

| Règle | Contrat |
|---|---|
| Primitive | Couche overlay de la pile Esc E03 : backdrop `.ovl` rgba(8,10,14,.55), carte au-dessus du cockpit jamais à sa place, radius `{rounded.lg}` 14 px, fond `{colors.panel-dark}`, liseré 1 px `{colors.line-dark}`. |
| Géométrie | **720 × min(600, 84 vh)**, clamp écran min(94 vw) — géométrie dédiée `Couche::Chat`, precedent `Couche::Reglages` ; les panneaux partagés gardent 680×540. Plus carré que le comp v1 (1.2:1) : le fil respire, le composer reste visible sans scroll. |
| Pile | Le chat s'empile **seul**, au-dessus du cockpit (cascade native +30,+26 par profondeur) — plus aucun panneau Sessions dessous. Esc referme le chat d'abord. Clic backdrop = referme le haut de pile. |
| Ouverture | Tween 120–180 ms (motion hors signature). **Pas de face-pop** : le radius 20 + overshoot .58s reste la signature « chose qui vient vers toi » réservée aux profils ; le chat est un plan de travail ouvert depuis la table ronde. |
| En-tête | Avatar hue de l'agent (couleur-data persistante, profil disque) · nom en graisse max du panneau · ligne rôle + ligne d'honnêteté (arc ci-dessous) · à droite : micro-caption tokens, puis « ＋ Nouvelle conversation », puis ✕ (dans cet ordre). |
| Pied | « Échap referme · clic hors panneau » FAINT 10.5 px, idioome des couches E03. |

## Flux — ouvrir une conversation

Handle court : **ouverture**. Exige : `E06-REQ-01`.

1. Clic sur une tuile agent de la table ronde → la fenêtre agent (chat) s'ouvre seule, au-dessus du cockpit, en 120–180 ms ; ligne d'honnêteté : « rien n'est envoyé avant ton premier message ». Composer actif au focus.
2. « ＋ Nouvelle conversation » en en-tête de la fenêtre agent repart d'une session vierge : fil non vide → bandeau Effacer/Annuler avant tout effacement ; fil vide → rien à effacer, signal « déjà vierge » — jamais de panneau Sessions intermédiaire.
3. Premier message : saisie libre **ou** clic sur une carte-suggestion = pré-remplit le composer et le focus — jamais d'envoi automatique (chaque token dépensé passe par un geste explicite, INV-1).
4. Premier envoi → session créée dans le ledger (source de vérité) ; la pulsation accent en en-tête n'apparaît que si le moteur tient un handle de session ouverte (INV-2).
5. Climax : le premier token arrive, le caret pulse en fin de texte — la preuve visuelle que le moteur vit.

Branches : modèle pas configuré → bloc vide + « Ouvrir les Réglages » (composer désactivé) ; serveur injoignable à l'envoi → ligne rouge famille connexion + Réessayer.

## Sélecteur d'agent — popover sur la table ronde

Handle court : **sélecteur**. Exige : `E06-REQ-01`.

Le sélecteur **inline est retiré** avec le panneau Sessions : le roster vit en **popover sur la table ronde**, ouvert par la pill « Inviter un agent » ; choisir un candidat l'assied à la table. Il n'ouvre ni dialog OS ni nouvelle couche.

| Élément | Contrat |
|---|---|
| Roster | Les membres du roster disque non assis, dans l'ordre du roster — pas de candidat inventé, pas de roster câblé en dur côté UI. |
| Ligne | Avatar hue + nom + rôle en caption ; clic sur un candidat l'assied à la table et referme le popover. |
| Fermeture | Re-clic sur la pill ou clic hors popover. Table complète : pill FAINT sans hit. |
| Vide | Tous assis : « Aucun candidat au siège pour l'instant — les agents du disque sont déjà à la table. » ; disque sans membre : état vide honnête décrivant le disque. Pas d'impasse rouge. |

Capture historique (avant retrait) : [mockups/captures/sessions-pick.png](mockups/captures/sessions-pick.png).

## Composer multi-ligne

Handle court : **composer**. Exige : `E06-REQ-01`.

| Règle | Contrat |
|---|---|
| Champ qui pousse | Sémantique textarea native : une ligne par défaut, pousse ligne à ligne jusqu'à **6 lignes** (≈ 150 px), puis scroll overlay interne 8 px (idiome scrollbars). |
| Radius | Pill sous deux lignes ; `{rounded.md}` 12 px à partir de deux lignes — un pill de six lignes lit formulaire web, un rectangle arrondi lit zone de texte native. |
| Sens de croissance | Vers le **haut** : le composer est ancré en pied de panneau, la zone transcript réduit (flex). Le panneau reste 720×600 — géométrie stable, pas de resize. |
| Touches | `Entrée` envoie ; `Maj+Entrée` insère un saut de ligne ; `Entrée` ignorée en streaming. **Coller un bloc multi-lignes l'insère tel quel, jamais d'envoi.** |
| Bouton envoyer | Ancré bas-droite du bloc composer (aligné sur la dernière ligne) ; les états « ■ Arrêter » / « Arrêt en cours… » ne changent pas. |
| Bulles | Multi-ligne enveloppe dans une bulle max-width 78 % ; jeton long (URL) casse avec `overflow-wrap:anywhere` — pas de scroll horizontal dans la bulle. |
| Focus | Ring accent 2 px pendant la composition, même en pleine croissance (idiome v2). |
| Collage / dépôt non-texte | Le composer n'accepte que du texte (`text/plain` ; les URL collées comptent comme texte). Coller une image/vidéo ou déposer un fichier sur le panneau ne_insère rien : une ligne typée muted apparaît — « Les images et vidéos ne passent pas encore — le modèle local est texte pour l'instant. Colle ton texte, ou décris ce que tu voulais montrer. » — et s'efface à la prochaine saisie réelle. Jamais de dot rouge : c'est une frontière honnête, pas une panne. Pas de chip de pièce jointe factice. |

Captures : [mockups/captures/chat-multiline.png](mockups/captures/chat-multiline.png), [mockups/captures/chat-collage.png](mockups/captures/chat-collage.png).

## États de la conversation

Handle court : **états**. Exige : `E06-REQ-02`. Vocabulaire dots hérité sans ajout : accent pulsé = travail vivant prouvé (`status-presence-dot.work`, « Test en cours ») · vert = prouvé/sain · rouge = injouignable · FAINT statique = pas de preuve (INV-2).

| État | Dot / pulsation | Affichage | Récupération |
|---|---|---|---|
| Ouvert, aucun message | FAINT statique | Salutation **canned** (jamais générée par le modèle) + cartes-suggestions ; composer actif. | — |
| Envoyé, 1er token absent | accent pulsé (en-tête) | Bulle assistant avec **trois points accent qui pulsent** (1.6 s) — on attend, on ne fabrique pas. | Bouton « ■ Arrêter ». |
| Streaming | accent pulsé + **caret accent qui pulse en fin du texte reçu** | Bulle qui grossit au vrai flux ; micro-caption tokens qui compte. | Bouton « ■ Arrêter ». |
| Annulation demandée | — | Bouton désactivé « Arrêt en cours… » jusqu'à acquit ; puis texte partiel **+** ligne FAINT « Réponse interrompue à ta demande. ». | Composer actif, « Envoyer ». |
| Erreur — coupe milieu de flux | rouge | Ligne typée sous la bulle partielle : « La connexion au serveur s'est coupée en pleine réponse — ce qui est arrivé reste affiché. » + **Réessayer**. Panneau intact, jamais de dialog OS. | Réessayer. |
| Erreur — timeout milieu de flux | rouge | « Pas de réponse du serveur depuis 30 s — **Réessayer** » (même phrase-racine que le timeout connexion). | Réessayer. |
| Erreur — code serveur | rouge | « Le serveur d'inférence a renvoyé une erreur ({code}) — le texte reçu reste affiché. » + **Réessayer**. | Réessayer. |
| Modèle pas configuré | FAINT statique | Bloc centré : « Aucun modèle n'est encore choisi. Ouvre Réglages → Serveur d'inférence, teste la connexion, puis choisis ton modèle. » + bouton « Ouvrir les Réglages ». Composer désactivé. | Vers Réglages. |
| Session terminée | vert statique | Transcript complet relu du ledger ; composer actif pour continuer ; ligne FAINT « Session terminée — le transcript est relu depuis le ledger à chaque ouverture. ». | Reprendre. |

**Règle d'or : le texte partiel ne disparaît jamais.** Erreur ou annulation, ce qui est arrivé reste à l'écran ; l'erreur est une ligne typée dessous, pas un remplacement.

**Aucun ping au ouverture du chat.** Le ping `/v1/models` reste une action explicite des Réglages ; ouvrir le chat ne déclenche aucun appel. Le dot du chat ne montre jamais de vert sans preuve de session.

**Ancrage du scroll.** Le fil suit le flux tant qu'on est en bas ; scroller vers le haut **pause** le suivi (jamais de rappel brutal) ; revenir en bas le reprend. Le caret reste dans la dernière bulle.

**Messages envoyés immuables.** Pas d'édition ni de suppression en P3 — le ledger est la source de vérité ; un message faux se corrige en envoyant un message nouveau.

**Sémantique de « Réessayer ».** Relance **le même tour** : le message utilisateur n'est pas dupliqué dans le ledger, un nouveau flux démarre en dessous ; la bulle partielle précédente reste avec une ligne FAINT « première tentative interrompue » ; la ligne d'erreur disparaît.

**Bloc vide re-évalué.** Le bloc « modèle pas configuré » se re-évalue quand le panneau reprend le focus (fermeture des Réglages, changement de modèle) — pas d'impasse périmée.

**Cartes conditionnelles.** Si l'agent choisi n'a aucun skill sur le disque, la carte « Lancer ton skill habituel » est masquée — pas de carte vide.

Storyboard keyframes : `K0 repos (idle) → K1 attente (3 points accent) → K2 streaming (caret) → K3a arrêt propre / K3b erreur rouge → K4 fin (transcript relisible)`. Captures des états : [mockups/captures/](mockups/captures/).

## Sessions retirées — honnêteté en P3

Handle court : **sessions P3**. Exige : `E06-REQ-03`.

- **Panneau, lignes et dot rail retirés** (flux validé 2026-12-28) : l'app n'affiche plus ni panneau Sessions, ni liste de sessions, ni dot de rail. Le **ledger JSONL** (`_bmad-output/`, en clair pour rester inspectable) reste la seule source de vérité — filesystem = base de données : ouvrir une session relit son fil, ce n'est pas un état en mémoire.
- **Pulsation accent en en-tête de la fenêtre agent = session moteur vivante**, définition déterministe pour INV-2 : *elle pulse seulement si `bmad-engine` tient un handle de session ouverte pour cette conversation*. Pas « un message envoyé », pas « le panneau ouvert » — l'app demande au moteur, le moteur répond. Aucune preuve ⇒ FAINT (INV-2).
- Au redémarrage de l'app : plus de handle moteur → les sessions du ledger ne sont plus live (relisibles, terminées ou non clôturées selon le ledger).
- Aucune vue d'historique en P3 : aucun chiffre, aucune activité inventée (INV-2) ; « ＋ Nouvelle conversation » en en-tête repart d'une session vierge sans passer par un panneau.

## Métrique de tokens — affichage

Handle court : **tokens**. Exige : `E06-REQ-04`.

- **En-tête du panneau chat**, micro-caption FAINT 10.5 px à droite : « 1 240 tok », puis « · 4 % du contexte » **seulement quand le budget du tier est chiffré** (Winston, fin P3) — un pourcentage sans budget réel serait un quasi-faux. Le compteur vit pendant le streaming ; masqué tant qu'aucun token n'est dépensé.
- Aucune ligne de session ne porte de métrique : le panneau Sessions qui les affichait est retiré ; seule la micro-caption d'en-tête reste.
- **Pas dans la barre de statut** : la barre basse est le scope app-global (fraîcheur watcher, raccourcis) ; une metric par session n'y a pas sa place.
- **Pas de barre de progression en P3** : le fill accent (« progress fills », légal `DESIGN.md`) n'arrive qu'en P4, quand les budgets par tier seront chiffrés après les premières sessions réelles (open question Winston). Pas de barre avant budget réel.
- La **méthode de mesure** (usage SSE ou comptage côté `bmad-engine`) appartient à Winston ; ce contrat ne fixe que l'emplacement et la forme.

## Microcopy et voix

Handle court : **voix du chat**. Exige : `E06-REQ-05`. Français chaud, concis, verbe-first — hérité de la v1 sans changement.

Ligne d'honnêteté de l'en-tête, arc en trois temps (wording livré par S1, repris tel quel) :

| Moment | Ligne |
|---|---|
| Avant le 1er message | « rien n'est envoyé avant ton premier message » |
| Session vivante | « session en cours · suivie dans le ledger » |
| Session clôturée | « session terminée · relisible depuis le ledger » |

| Do | Don't |
|---|---|
| « Bonsoir Gilles — Winston est là. Pose ta question ou choisis une carte ci-dessous. » | Salutation générée par le modèle (coût + INV-1) |
| « Réponse interrompue à ta demande. » | « Erreur » nu, ou bulle effacée |
| « Réessayer » partout où il y a une issue | Écrans vides sans issue |
| Cartes-suggestions : titre + description, clic = pré-remplit + focus | Envoi automatique au clic ; texte à recopier à la main |
| « Les images et vidéos ne passent pas encore — … décris ce que tu voulais montrer. » | Collage avalé en silence ; chip de pièce jointe qui ne part jamais |

Cartes du comp `chat.png` conservées en natif : « ▶ Lancer ton skill habituel » (skills du profil disque de l'agent), « Où en es-tu exactement ? », « Faire autre chose… » (focus composer). Wording d'erreurs et vide : tableaux [États de la conversation](#états-de-la-conversation) ci-dessus — même famille que la connexion, mot pour mot quand la phrase-racine existe déjà.

## Presse-papiers — copier / coller

Handle court : **presse-papiers**. Exige : `E06-REQ-01`.

| Sens | Contrat |
|---|---|
| Coller vers le composer | `text/plain` inséré tel quel (multi-lignes préservées, jamais d'envoi) ; **le texte riche est stripé en texte brut** ; image/vidéo/fichier → ligne de refus non-texte (voir Composer multi-ligne). |
| Copier depuis la conversation | Le texte est **sélectionnable dans les bulles** (sélection fond `accent-soft`) ; `Ctrl+C` copie la sélection en texte brut. Pas de menu clic-droit, pas de bouton par bulle en P3. |
| Sélection ailleurs | La micro-caption tokens n'est pas sélectionnable — donnée, pas prose ; la sélection sert au fil. |

Capture : [mockups/captures/chat-copie.png](mockups/captures/chat-copie.png).

## Clavier et accessibilité

- `Esc` referme le haut de pile (chat d'abord) — idioome E03, jamais d'effet sur le catalogue dessous.
- `Entrée` envoie ; `Maj+Entrée` = nouvelle ligne ; pendant le streaming `Entrée` est ignorée (le geste disponible est « ■ Arrêter ») ; croissance et collage : [Composer multi-ligne](#composer-multi-ligne).
- Le composer reçoit le focus à l'ouverture du chat ; les cartes-suggestions sont focusables clavier et s'activent à `Entrée` (focus ring accent 2 px, état pressé scale .98 — idiomes v2 sur tout élément cliquable).
- Raccourcis toujours visibles dans la barre de statut (idioome v2) ; scrollback au clavier : ↑↓ par bulles, PageUp/PageDown — le fil ne doit jamais emprisonner le focus.

## Mockups et références visuelles

Comp d'exploration (technologie de validation seulement — le shipped se construit dans le moteur Rust, règle v2) : [mockups/chat-natif.html](mockups/chat-natif.html), captures headless Firefox 1520×940 dans [mockups/captures/](mockups/captures/) :

| Capture | État couvert |
|---|---|
| `chat-idle.png` | K0 — salutation canned + cartes, dot rail FAINT |
| `chat-multiline.png` | Composer multi-ligne — pousse, radius md, collage texte inséré |
| `chat-attente.png` | K1 — trois points accent en attente du 1er token |
| `chat-stream.png` | K2 — caret en fin de flux, « ■ Arrêter », tokens en-tête |
| `chat-arret.png` | K3a — texte partiel + « Réponse interrompue à ta demande. » |
| `chat-erreur.png` | K3b — texte partiel + ligne rouge + Réessayer |
| `chat-fin.png` | K4 — transcript relu depuis le ledger |
| `chat-vide.png` | Modèle pas configuré + « Ouvrir les Réglages » |
| `chat-collage.png` | Collage non-texte refusé honnêtement (ligne muted, panneau intact) |
| `sessions.png` | Historique (avant retrait) : E06-REQ-03 — lignes live/terminée/non clôturée, dot rail pulsé |
| `sessions-pick.png` | Historique (avant retrait) : sélecteur d'agent inline dans Sessions |
| `chat-copie.png` | Sélection dans une bulle + « Ctrl C copie en texte brut » |
| `pile.png` | Historique (avant retrait) : K2 empilé sur Sessions (cascade native) |

Le comp v1 HTML `../../../prototypes/bmad-studio-native/mockups/captures/chat.png` reste la référence d'ambiance (bulles, cartes) ; ce comp natif en remplace la géométrie et les états.

## Impacts système et différé

- **Replié upstream dans ce run** : ligne « Panneau chat natif » dans la table IA du spine `EXPERIENCE.md` + section dédiée pointant ce contrat ; ligne d'`ux-quick` obsolète (« chat en remplacement du profil ») annotée de la Decision 2026-12-21.
- **Aucun nouveau token** : tout est servi par `DESIGN.md` (`{colors.panel-2-dark}`, `{colors.chat-bubble-me}`, `{colors.chat-bubble-ai}`, `status-presence-dot`, `motion` hors signature).
- **Différé au-delà de l'epic** : multi-sessions concurrentes (P4), preview markdown cliquable depuis le chat (P4), barre de budget tokens (P4, après chiffrage Winston), boucle tool-calling dans le fil (P4).

## Open questions

| Question | Décide qui | Bloquant ? |
|---|---|---|
| Méthode exacte de comptage (usage SSE vs comptage local) et rechargement du contexte depuis le ledger à la reprise d'une session | Winston (fin P3) | Non — l'affichage ne dépend pas de la méthode. |
| Repli du E06-REQ-01…05 dans le fichier epic au slicing | Sofia | Non. |
| Hue de l'avatar en-tête = hue du profil disque de l'agent (couleur-data persistante) — source unique à confirmer au build | Amelia | Non. |
| Multimodal (images, vidéos) dans le fil : hors P3 — le moteur est texte seul et le gate capacité ne teste pas la vision ; arbitrage programme si Gilles en veut (modèle vision côté LM Studio, gate à étendre) | Winston + Gilles | Non. |
| Roster P3 du sélecteur | Résolu par S1 (flux validé 2026-12-28) : popover sur la table ronde alimenté par le roster disque (membres non assis) ; les vrais profils restent P6. | — | Non. |