---
title: "Chat natif (epic E06) — run UX"
template: ux-epic
label: "Epic UX Design"
status: final
created: 2026-12-21
updated: 2026-12-21
companions: [EXPERIENCE.md]
sources:
  - ../../../sally-brief-chat-natif.md
  - ../../../../../../prototypes/bmad-studio/DESIGN.md
  - ../../../../../../prototypes/bmad-studio-native/EXPERIENCE.md
---

# Chat natif (epic E06) — run UX

Résumé/router du run. Le contrat porteur vit dans [EXPERIENCE.md](EXPERIENCE.md) (sections ancrables pour les stories) ; les tokens restent ceux du parent [DESIGN.md](../../../../../../prototypes/bmad-studio/DESIGN.md), hérités en lecture seule — aucun delta de token pour cet epic.

## Ce que le run règle (les 5 points du brief, validés Gilles 2026-12-21)

1. **Panneau natif** — géométrie dédiée 720 × min(600, 84vh) sur la primitive overlay E03, empilé au-dessus de Sessions dans la pile Esc, ouverture en tween 120–180 ms, **pas de face-pop** (signature réservée aux profils) ; composer multi-ligne : pousse jusqu'à 6 lignes, radius bascule en md, collage inséré sans envoi. → [EXPERIENCE.md#panneau-chat-natif--géométrie-et-pile](EXPERIENCE.md#panneau-chat-natif--géométrie-et-pile)
2. **Tous les états** — accent pulsé = preuve de flux (3 points en attente du 1er token, caret en streaming), annulation « ■ Arrêter » avec texte partiel préservé, erreurs milieu de flux en famille connexion + Réessayer, vide « modèle pas configuré » + « Ouvrir les Réglages », fin = transcript relu du ledger. Règle d'or : le texte partiel ne disparaît jamais. → [EXPERIENCE.md#états-de-la-conversation](EXPERIENCE.md#états-de-la-conversation)
3. **Sessions honnêtes P3** — une session pilote, historique relu depuis le ledger JSONL, dot live = handle moteur ouverte (définition déterministe INV-2), lignes live/terminée/non clôturée. → [EXPERIENCE.md#sessions-honnêtes-en-p3](EXPERIENCE.md#sessions-honnêtes-en-p3)
4. **Métrique de tokens** — micro-caption en en-tête du panneau (« 1 240 tok », + « · X % du contexte » seulement quand le budget du tier sera chiffré) + totaux par ligne Sessions ; pas dans la barre de statut ; barre de budget = P4 après chiffrage Winston. Méthode de mesure : Winston. → [EXPERIENCE.md#métrique-de-tokens--affichage](EXPERIENCE.md#métrique-de-tokens--affichage)
5. **Microcopy** — arc d'honnêteté en trois temps (« rien n'est envoyé avant ton premier message » / « session en cours · suivie dans Sessions » / « session terminée · relisible depuis Sessions »), vocabulaire dots aligné mot pour mot sur la connexion figée. → [EXPERIENCE.md#microcopy-et-voix](EXPERIENCE.md#microcopy-et-voix)

## Mockups

[Mockups interactif](mockups/chat-natif.html) + captures headless des six états dans [mockups/captures/](mockups/captures/) — technologie d'exploration seulement, le shipped se construit dans le moteur Rust.

## IDs exigés (à replier au slicing Sofia)

`E06-REQ-01` panneau géométrie/pile · `E06-REQ-02` états de conversation · `E06-REQ-03` sessions P3 honnêtes · `E06-REQ-04` affichage tokens · `E06-REQ-05` microcopy/voix.

## Open questions

Non bloquantes : méthode de comptage tokens + reprise de contexte depuis le ledger (Winston, fin P3) ; repli des IDs au slicing (Sofia) ; source unique de la hue agent (Amelia, build). Détail dans [EXPERIENCE.md#open-questions](EXPERIENCE.md#open-questions).