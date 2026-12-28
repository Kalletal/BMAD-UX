---
title: "UX epic — Images jointes au fil (epic-multimodal-images)"
status: draft
created: "2026-12-29"
sources:
  - ../epic-multimodal-images.md
  - ../arch-epic-multimodal-images/arch-epic-multimodal-images.md
  - ../../epic-chat-streaming-fenetre/ux-epic-chat-natif/EXPERIENCE.md
  - ../../../../../../prototypes/bmad-studio/DESIGN.md
---

# UX epic — Images jointes au fil

Handle court : **pièces jointes**. Remplace, quand la vision est prouvée au gate, la règle
« Collage / dépôt non-texte » du composer E06 (ligne de refus muted). Quand la vision n'est
pas prouvée, cette règle E06 reste en vigueur mot pour mot — jamais de dot rouge, jamais de
chip factice (AD-38, INV-2).

## Géométrie

Panneau chat inchangé : 720 × min(600, 84 vh), radius 14, pas de face-pop. Le chip de pièce
jointe vit **au-dessus du composer** (la zone transcript absorbe, comme la croissance du
composer) : le panneau ne resize jamais.

## Contrats

| Élément | Contrat |
|---|---|
| Bouton joindre | Icône image ancrée à gauche du composer, avant le champ. Actif seulement si le verdict du gate porte `vision: true`. Sinon : bouton présent, désactivé, et la ligne muted E06 sur tentative. |
| Chip | Vignette 44 × 44 (object-fit: cover), nom de fichier + taille en muted, ✕ de retrait. Un seul chip à la fois [ASSUMPTION: une image par message — Sally propose, Gilles tranche]. Le chip ne part jamais sans le message : envoi sans texte = envoi du seul chip. |
| Collage d'image | Quand la vision est prouvée : le collage attache l'image (chip), jamais d'envoi automatique. Vidéo collée : refus muted E06 inchangé (« Les images et vidéos ne passent pas encore… » devient « Les vidéos ne passent pas encore — colle ton texte, ou décris ce que tu voulais montrer. »). |
| Bulle utilisateur | Vignette max 240 px de haut + texte sous la vignette ; max-width 78 %, comme les bulles texte. |
| Budget | Une pièce jointe qui ferait dépasser le budget du tier est refusée avant envoi, ligne muted : « Cette image dépasse le budget de contexte du modèle — décris-la plutôt, ou choisis un modèle plus grand. » Jamais d'envoi tronqué. |
| Relecture | La vignette est relue depuis le ledger (référence disque). Référence absente : ligne muted « Image jointe perdue — la conversation reste lisible. », jamais une vignette cassée. |

## Wordings

- Bouton joindre (tooltip) : « Joindre une image ».
- Vision non prouvée, tentative : ligne muted E06 inchangée (texte seul).
- Envoi : aucune confirmation — le geste est réversible (chip retirable jusqu'à l'envoi).

## États

| État | Affichage | Récupération |
|---|---|---|
| Vision prouvée, aucune pièce | Bouton joindre actif, composer normal. | Joindre / coller. |
| Pièce jointe, non envoyée | Chip au-dessus du composer, ✕ retrait. | Envoyer ou retirer. |
| Vision non prouvée | Bouton désactivé ; ligne muted E06 sur tentative. | Réglages → Évaluer le modèle. |
| Budget dépassé | Ligne muted budget ; chip conservé, envoi bloqué. | Retirer la pièce, ou décrire en texte. |
| Streaming | Bouton joindre désactivé pendant le tour (même règle que `Entrée` ignorée). | Attendre la fin du tour. |

Comp : `_bmad-output/prototypes/bmad-studio-native/mockups/chat-image-attachment.html`
(commutateur d'état en barre de comp : vision prouvée / non prouvée / budget).