---
tracker_id: ""
id: 2
type: story
title: "L'image entre dans le prompt"
parent: "epic-multimodal-images"
covers: ["REQ-01", "REQ-02", "REQ-03", "REQ-05", "REQ-06", "REQ-07", "REQ-08", "REQ-09", "REQ-10"]
okrs: []
invariants: ["INV-1", "INV-2", "INV-4"]
context: ["bmad-core/src/wire.rs", "bmad-engine/src/lib.rs", "bmad-ui/src/chat.rs", "bmad-ui/src/main.rs"]
after: [1]
refined: false
hitl: false
risk: high
---

# L'image entre dans le prompt

## Description

L'éditeur riche insère les images à la position du curseur ; le wire en parts, le ledger v2
par référence et la relecture font le reste, budget et vidéo inclus. Story mince, à raffiner
au pickup après S1.

## Verify:

Une image jointe reçoit une réponse vision du modèle prouvé, relisible depuis le ledger v2 ;
le texte seul est inchangé ; le budget et la vidéo sont refusés avec ligne muted.