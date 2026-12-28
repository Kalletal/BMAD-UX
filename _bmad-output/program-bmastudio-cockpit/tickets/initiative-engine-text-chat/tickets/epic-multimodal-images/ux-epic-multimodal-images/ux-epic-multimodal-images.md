---
title: "UX epic — Images insérées dans le prompt (epic-multimodal-images)"
status: draft
created: "2026-12-29"
updated: "2026-12-29"
sources:
  - ../epic-multimodal-images.md
  - ../arch-epic-multimodal-images/arch-epic-multimodal-images.md
  - ../../epic-chat-streaming-fenetre/ux-epic-chat-natif/EXPERIENCE.md
  - ../../../../../../prototypes/bmad-studio/DESIGN.md
---

# UX epic — Images insérées dans le prompt

Handle court : **pièces jointes**. Décision Gilles 2026-12-29 : comme dans Bionic, l'image
est chargée **dans le prompt directement**, à la position du curseur — pas de chip séparé
au-dessus du composer. Exemple visé : « Regarde ce que j'ai encadré en rouge dans cette
image {image}, regarde ce que j'ai encadré en bleu dans cette image {image} ». Plusieurs
images par message, dans l'ordre d'insertion.

Quand la vision n'est pas prouvée au gate, la règle « Collage / dépôt non-texte » du
composer E06 reste en vigueur mot pour mot — jamais de dot rouge, jamais de chip factice
(AD-38, INV-2).

## Géométrie

Panneau chat inchangé : 720 × min(600, 84 vh), radius 14, pas de face-pop. Le champ de
saisie devient un éditeur riche : le texte et les images partagent le même flux, dans le
même bloc, avec la même croissance vers le haut (jusqu'à 6 lignes ≈ 150 px, puis scroll
overlay interne). Le panneau ne resize jamais.

## Contrats

| Élément | Contrat |
|---|---|
| Insertion | Bouton joindre (icône image, à gauche du champ) **ou collage d'image** : l'image s'insère à la position du curseur, comme un caractère. Actif seulement si le verdict du gate porte `vision: true`. Sinon : bouton présent, désactivé, et la ligne muted E06 sur tentative. |
| Forme dans le champ | Vignette inline 32 × 32 (object-fit: cover, radius 6), non modifiable en texte, supprimable par `Retour arrière` quand le curseur est juste après, ou par clic ✕ au survol. L'ordre des vignettes = l'ordre des parts envoyées. |
| Nombre | Plusieurs images par message, sans limite de nombre en surface — seule la limite budget (ci-dessous) borne. |
| Envoi | `Entrée` envoie le flux tel quel (texte + images dans l'ordre) ; `Maj+Entrée` = nouvelle ligne. Un message sans texte mais avec une ou plusieurs images est envoyable. |
| Bulle utilisateur | Le flux est relu tel quel : texte et vignettes inline dans l'ordre d'envoi ; vignette max 240 px de haut dans la bulle, max-width 78 %. |
| Budget | Un flux dont les images feraient dépasser le budget du tier est refusé avant envoi, ligne muted : « Ces images dépassent le budget de contexte du modèle — décris-les plutôt, ou choisis un modèle plus grand. » Jamais d'envoi tronqué. |
| Relecture | Les vignettes sont relues depuis le ledger (référence disque). Référence absente : ligne muted « Image jointe perdue — la conversation reste lisible. », jamais une vignette cassée. |

## Wordings

- Bouton joindre (tooltip) : « Insérer une image ».
- Vision non prouvée, tentative : ligne muted E06 inchangée (texte seul).
- Vidéo collée : refus muted — « Les vidéos ne passent pas encore — colle ton texte, ou
  décris ce que tu voulais montrer. »
- Envoi : aucune confirmation — chaque insertion est retirable avant envoi.

## États

| État | Affichage | Récupération |
|---|---|---|
| Vision prouvée, champ vide | Bouton joindre actif, champ normal. | Joindre / coller une image. |
| Images insérées | Vignettes inline dans le flux, ordre visible. | Envoyer, ou retirer une vignette. |
| Vision non prouvée | Bouton désactivé ; ligne muted E06 sur tentative. | Réglages → Évaluer le modèle. |
| Budget dépassé | Ligne muted budget ; flux conservé, envoi bloqué. | Retirer une image, ou décrire en texte. |
| Streaming | Bouton joindre désactivé pendant le tour (même règle que `Entrée` ignorée). | Attendre la fin du tour. |

Comp : `_bmad-output/prototypes/bmad-studio-native/mockups/chat-image-attachment.html`
(commutateur d'état en barre de comp : vision prouvée / non prouvée / budget ; insertion
inline à la position du curseur, plusieurs images).