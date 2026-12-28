---
name: "BMAStudio — brief Sally : flux conversation (rail sans Sessions + « Nouvelle conversation » dans la fenêtre agent)"
author: Sally (UX Designer)
status: validated
created: 2026-12-28
updated: 2026-12-28
validated_by: Gilles, 2026-12-28
sources:
  - ../../../prototypes/bmad-studio-native/mockups/cockpit-flux-conversation.html   # comp validé — la vérité visuelle
  - ux-epic-chat-natif/EXPERIENCE.md                                                 # contrat E06 en vigueur (sections impactées ci-dessous)
  - ../../../../prototypes/bmad-studio/DESIGN.md                                     # tokens et règles (règle « pas d'action destructive au clic nu »)
  - ../../../../prototypes/bmad-studio-native/mockups/modal-confirmation-dossier-non-vide.html  # idiome confirmation AD-36
---

# Brief Sally — flux conversation : retirer Sessions, nouvelle conversation dans la fenêtre agent

**Statut : mockup validé par Gilles 2026-12-28.** Ce brief amorce le slicing Sofia ; il ne tranche rien
que Gilles n'ait tranché. Comp de référence :
[`cockpit-flux-conversation.html`](../../../prototypes/bmad-studio-native/mockups/cockpit-flux-conversation.html)
(toutes les géométries citées y sont pinnées ; géométrie du chat = contrat E06, 720 × min(600, 84 vh),
radius 14, pas de face-pop).

## 1. Décisions verrouillées (Gilles 2026-12-28, verbatim de la discussion)

1. **Le bouton « Sessions » du rail est retiré — seul lui.** « Je ne veux pas que le panneau latéral
   disparaisse. Uniquement le bouton "Session". Supprime uniquement ça. Si des informations sont supprimées
   et qu'elles sont vraiment utiles on les réimplantera ailleurs le temps voulu. » Le rail shipped ne garde
   **aucun emplacement fantôme** : le bouton disparaît purement et simplement (le slot pointillé du comp est
   un marqueur de validation, jamais un pixel shipped).
2. **« Inviter un agent » reste**, pour son rôle d'origine : « rajouté des agents autour de la table ronde du
   cockpit, et c'est cette fonctionnalité qui doit être gardé. »
3. **« Nouvelle conversation » supprime la conversation** : « lors d'un clic sur "Nouvelle conversation" seul
   les fichiers générés par l'agent sont sauvegardés, la conversation doit être supprimée. » Les fichiers
   vivent sur disque, indépendamment du fil ; le transcript (ledger) est effacé.
4. **Le geste vit dans la fenêtre de chat de chaque agent** (bouton en en-tête), pas dans le rail ni la table :
   « je pencherais plus pour […] un bouton de réinitialisation dans la fenêtre de chat de chaque agent qui
   permettrait de reprendre une session vierge. » Le clic sur une tuile de la table ronde ouvre déjà la
   fenêtre de discussion de cet agent (`agent_clic` → `ouvrir_discussion_agent`, ajouté 2026-12-28) — il
   devient le point d'entrée unique des conversations.
5. **Confirmation avant effacement : variante A retenue** par la validation du comp. Bandeau sous l'en-tête —
   « Effacer la conversation » (bouton accent, idiome AD-36) / « Annuler », Échap annule. Appui DESIGN.md :
   « No destructive action on bare click ». La variante B (clic nu) est écartée : elle contredit cette règle.
6. **Bords tranchés dans le comp** : fil vide → rien à effacer (« conversation déjà vierge » ; le ledger ne
   naît qu'au premier envoi) ; brouillon en cours → le bandeau signale qu'il est aussi effacé ; après
   effacement → session vierge (salutation canned + cartes-suggestions, ligne d'honnêteté « rien n'est envoyé
   avant ton premier message »).

## 2. Ce que le flux devient (résumé du comp validé)

- Rail : Table ronde · Skills & Workflows · Agents · Sprint · Epics · Documents · (spacer) · Réglages.
- Table ronde : clic tuile → fenêtre de discussion de l'agent ; « Inviter un agent · N/12 » → sélecteur de
  candidats (popover sur la table dans le comp).
- Fenêtre agent (contrat E06) : en-tête avatar + nom + rôle + ligne d'honnêteté, à droite **micro-caption
  tokens + « ＋ Nouvelle conversation » + ✕** ; fil ; composer ; pied « Échap referme · clic hors panneau ».
- Panneau Sessions (680×540), son sélecteur inline et sa liste : **disparaissent**.

## 3. Impacts contrats — à replier au slicing (Sofia)

- **E06 `ux-epic-chat-natif/EXPERIENCE.md`** :
  - « Flux — ouvrir une conversation » : le pas 1-2 (icône Sessions rail → panneau → « ＋ Nouvelle
    conversation » → sélecteur inline) est remplacé par clic tuile table ronde / bouton en en-tête chat.
  - « Sélecteur d'agent — inline dans Sessions » : section sans objet pour le flux d'ouverture ; **le roster
    d'invitation a besoin d'un chez-soi indépendant de Sessions** (voir §4).
  - « Sessions honnêtes en P3 » : lignes live/terminée/non clôturée et dot du rail Sessions — sans objet
    (plus de panneau ni de dot). Le dot *moteur* des tuiles table ronde garde sa règle de preuve (INV-2).
  - « Géométrie et pile » : le chat ne se pousse plus « au-dessus de Sessions » ; pile réduite à la fenêtre
    agent (Esc la referme, backdrop clic).
  - **Ligne d'honnêteté** : « session en cours · suivie dans Sessions » / « relisible depuis Sessions »
    citent le panneau retiré — wording à retravailler (le comp affiche encore le texte en vigueur).
- **Hors initiative** (tracer, ne pas porter ici) : `epic-panneaux-vues` (panneau Sessions flottant),
  `epic-gestionnaire-sessions-annulation` (story panneau Sessions honnête : lignes/dots), rail (`rail.rs`).
- **Anciens ledgers** : restent sur disque, simplement non listés ; seul le fil ouvert par
  « ＋ Nouvelle conversation » est supprimé. Aucune purge de masse dans ce changement.

## 4. Open questions pour le slicing

| Question | Decide qui | Bloquant ? |
|---|---|---|
| Chez-soi du sélecteur d'invitation une fois Sessions retiré : popover sur la table (comme le comp) vs couche dédiée | Sally + Winston | Oui pour la story « Inviter un agent » |
| Wording de la ligne d'honnêteté vivante/clôturée sans référence à Sessions | Sally | Non |
| Raccourci clavier de « ＋ Nouvelle conversation » (le comp n'en pose aucun ; Esc/composer existants) | Sofia | Non |
| Purge ultérieure des anciens ledgers non listés (hors périmètre de ce changement) | Winston + Gilles | Non |

## 5. Preuves de validation (2026-12-28)

- Comp validé visuellement par Gilles (clics tuiles, invitation, bandeau de confirmation) + banc DOM Node sur
  le fichier : 9 tuiles ouvrent la fenêtre, confirmation déployée sur fil actif, « déjà vierge » sur fil vide.
- Deux bugs comp corrigés pendant la validation, à ne pas reproduire au build : (a) `let toastT` déclaré
  après son premier appel → zone mortelle tuant le script au load (clics morts silencieux) ; (b) candidats
  d'invitation sans `skills` → plantage `cardsFor` à l'ouverture d'une tuile invitée. Un listener `error`
  global transforme désormais toute erreur JS en toast visible dans le comp.