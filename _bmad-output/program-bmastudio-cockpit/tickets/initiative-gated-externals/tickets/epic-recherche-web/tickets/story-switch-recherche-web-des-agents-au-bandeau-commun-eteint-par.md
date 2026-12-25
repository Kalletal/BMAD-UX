---
id: 2
type: story
title: "Switch Recherche web des agents au bandeau commun, éteint par défaut"
parent: epic-recherche-web
covers: [E13-REQ-01]
invariants: [INV-1, INV-2]
context: [bmad-ui/src/reglages.rs, bmad-ui/src/main.rs]
after: [1]
refined: false
hitl: false
risk: low
---

# Switch Recherche web des agents au bandeau commun, éteint par défaut

## Description

Côté UI : le switch simple **« Recherche web des agents »** au bandeau commun de la fenêtre Réglages —
visible quel que soit l'onglet actif (wording figé, décision Gilles 2026-12-21, comp approuvé
`regfloat.png`), **éteint par défaut** (« zéro recherche émise »), persisté en config app (idiome
existant, aucun champ texte libre). Un seul moteur réel (SearXNG sans clé) ⇒ pas d'écran ni d'onglet
dédié — le spec gelé le pose explicitement. L'état affiché dit l'état réel du moteur : jamais de
divergence switch/moteur (INV-2). Lane `bmad-ui`, après S1 (l'UI lit/l'écrit l'état du switch côté
moteur).

## Requirements

- **E13-REQ-01 — Switch éteint par défaut :** le switch « Recherche web des agents » (bandeau commun
  de Réglages, visible tous onglets — wording figé 2026-12-21) shall être éteint par défaut ; dans cet
  état, zéro recherche émise et zéro appel sortant — rien de sortant ne s'active sans geste explicite.

## Invariants & Boundaries

- Binding invariants : `INV-1` — la bascule du switch est un geste explicite ; éteint = zéro émission ;
  `INV-2` — le switch dit l'état réel (éteint = « zéro recherche émise », jamais un état intermédiaire
  deviné).
- Must not change : wording figé 2026-12-21 et comp `regfloat.png` (gelés) ; idiomes Réglages
  existants (bandeau commun, knobs compactage V10/AD-21 — aucun champ texte libre) ; les autres
  onglets ne régressent pas.
- Non-goal : écran/onglet dédié à la recherche (spec gelé) ; logique moteur (S1) ; test réel (S3).

## Verification

- Revue visuelle AGENTS.md avec captures : switch au bandeau commun visible sur **chaque** onglet
  (Serveur d'inférence, MCP, Compactage), éteint au premier lancement, persisté au redémarrage.
- Non-régression : bandeau existant et onglets voisins intacts.
- Tests glue UI là où l'idiome le permet (état persisté relu du disque, bascule).
- Raffinage : ce draft ne devient `refined: true` qu'après le record du run arch E12 [ADOPTED]
  (état moteur consumed), contrat replié mot pour mot.