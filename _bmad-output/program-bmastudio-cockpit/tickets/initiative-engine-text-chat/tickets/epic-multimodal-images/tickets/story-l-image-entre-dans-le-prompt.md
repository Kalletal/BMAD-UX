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
refined: true
hitl: false
risk: high
---

# L'image entre dans le prompt

## Description

L'éditeur riche insère les images à la position du curseur ; le wire en parts, le ledger v2
par référence et la relecture font le reste, budget et vidéo inclus. Une image jointe
reçoit une réponse vision du modèle prouvé par la 4.1, relisible depuis le ledger.

## Requirements

- **REQ-01 — Insertion à la position du curseur :** WHEN la vision est prouvée au gate, le composer shall insérer une image à la position du curseur (bouton ou collage).
- **REQ-02 — Ordre d'insertion conservé :** le composer shall conserver l'ordre d'insertion des images, transmis dans cet ordre à l'envoi.
- **REQ-03 — Texte seul inchangé :** un message sans image shall se sérialiser exactement comme aujourd'hui (texte seul).
- **REQ-05 — Images par référence :** le ledger v2 shall stocker chaque image par référence sous `_bmad-output/chat/`, jamais inline.
- **REQ-06 — Relecture par référence :** la relecture shall résoudre les références d'images depuis le disque ; une référence absente affiche une ligne muted, jamais une vignette cassée.
- **REQ-07 — Budget avant envoi :** IF les images feraient dépasser le budget du tier, THEN l'envoi shall être refusé avant départ, ligne muted.
- **REQ-08 — Vidéo refusée :** une vidéo collée ou déposée shall déclencher la ligne muted « Les vidéos ne passent pas encore… ».
- **REQ-09 — Suppression conjointe :** la suppression d'une conversation shall retirer le ledger et son dossier d'images ensemble.
- **REQ-10 — Collage texte et image :** Ctrl+V shall insérer le texte nativement et l'image au curseur, vision prouvée.
- **Éditeur riche :** le composer shall porter texte et vignettes inline dans un seul flux, croissance vers le haut, scroll interne après 6 lignes.
- **Lecture presse-papiers :** IF le presse-papiers ne livre pas d'image, THEN l'app shall afficher la ligne muted sans insérer de vignette factice.

## Invariants & Boundaries

- Binding invariants: `INV-1` (un seul writer), `INV-2` (jamais de faux vert), `INV-4` (suppression confinée).
- Must not change: le chemin texte seul (sérialisation, streaming, annulation) ; la vidéo reste refusée (AD-40).

## Verification

- Insérer deux images à des positions différentes : la bulle et le ledger les relisent dans l'ordre.
- Coller une image avec vision prouvée : vignette inline ; sans preuve : ligne muted E06.
- Supprimer la conversation : ledger et dossier d'images disparaissent ensemble.
- Le texte seul passe les tests existants sans modification de sérialisation.

## Notes

- Risk: high — l'éditeur riche remplace le `TextEdit` du composer ; check au-delà des critères : preuve visuelle live (AGENTS.md) du flux texte + vignettes avant clôture.
- Decision: 2026-12-29 — insertion inline dans le prompt (style Bionic), comp validé Gilles ; AD-41 (arch-epic).
- Clôturée 2026-12-29 (validation Gilles) — éditeur unifié du composer, preuves visuelles dans `_bmad-output/evidence-editeur-unifie-2026-12-29/`.