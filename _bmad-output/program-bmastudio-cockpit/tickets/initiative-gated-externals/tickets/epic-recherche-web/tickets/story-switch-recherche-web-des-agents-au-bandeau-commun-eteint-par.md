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

**Ce que l'UI consomme du contrat AD-22** (point 3 — replié) : l'état du switch ET `url_searxng`
(URL sans clé) sont persistés **dans la même config app** (`$XDG_CONFIG_HOME/bma-studio/config.toml`,
décision Gilles 2026-12-20 option A) ; chaque édition est miroitée au moteur par
`EngineCommand::ConfigurerMcp` portant l'état MCP + recherche web complet (discipline identité AD-21) ;
le moteur ne lit JAMAIS la config lui-même (AD-18/C-2 : l'UI possède la config). Syntaxe plate dans
l'idiome du parser existant (`reglages.rs`). Le placement du champ URL SearXNG en Réglages n'est PAS
couvert par le spec gelé (qui ne contracte que le switch) — traitement minimal proposé : champ inline
au bandeau commun, à côté du switch ; point laissé à la discrétion de Gilles (AD-22, notes non
lieuses) — cette story livre le switch contracté, la surface URL ne suit que sur décision.

## Requirements

- **E13-REQ-01 — Switch éteint par défaut :** le switch « Recherche web des agents » (bandeau commun
  de Réglages, visible tous onglets — wording figé 2026-12-21) shall être éteint par défaut ; dans cet
  état, zéro recherche émise et zéro appel sortant — rien de sortant ne s'active sans geste explicite.

## Invariants & Boundaries

- Binding invariants : `INV-1` — la bascule du switch est un geste explicite ; éteint = zéro émission ;
  la détection du switch ne déclenche rien ; `INV-2` — le switch dit l'état réel (éteint = « zéro
  recherche émise », jamais un état intermédiaire deviné).
- Must not change : wording figé 2026-12-21 et comp `regfloat.png` (gelés) ; idiomes Réglages
  existants (bandeau commun, knobs compactage V10/AD-21 — aucun champ texte libre) ; les autres
  onglets ne régressent pas ; le moteur ne lit jamais la config lui-même (miroir `ConfigurerMcp`).
- Non-goal : écran/onglet dédié à la recherche (spec gelé) ; logique moteur (S1) ; test réel (S3) ;
  surface du champ URL (non contractée — voir Notes).

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| [E13-REQ-01] | Premier lancement, chaque onglet (Serveur d'inférence, MCP, Compactage) | Switch au bandeau commun visible sur TOUS les onglets, éteint (« zéro recherche émise »), wording figé 2026-12-21 | Revue visuelle AGENTS.md avec captures |
| [E13-REQ-01] | Redémarrage de l'app | État persisté relu du disque (config app) — zéro émission tant que le geste d'activation n'a pas eu lieu | Revue visuelle + test glue (état relu du disque) |
| [E13-REQ-01] | Bascule du switch (geste explicite) | État miroité au moteur par ConfigurerMcp (état complet à chaque édition) ; aucune divergence switch/moteur — l'état affiché dit l'état réel (INV-2) | Tests glue UI + revue visuelle |
| Régression | Bandeau existant et onglets voisins | Intacts, aucun champ texte libre ajouté hors idiome | Revue visuelle + suite existante verte |

- Tests glue UI là où l'idiome le permet (état persisté relu du disque, bascule).
- Raffinage : livré 2026-12-25 (Sofia) — contrat AD-22 [ADOPTED] (point 3) replié mot pour mot ; ce
  draft passe `refined: true` sur approbation Gilles (pattern E11).

Verify : revue visuelle AGENTS.md avec captures (règle du dépôt) — switch visible tous onglets, éteint
au premier lancement, persisté au redémarrage ; revues thorough step-04 épinglées.

## References

- parent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-gated-externals/tickets/epic-recherche-web/epic-recherche-web.md, Requirements E13-REQ-01 + Done when
- contrat — AD-22 livrée [ADOPTED] Gilles 2026-12-25 : _bmad-output/program-bmastudio-cockpit/tickets/initiative-gated-externals/tickets/epic-mcp-stdio/decision-record-externals-p5/decision-record-externals-p5.md (point 3 — switch + `url_searxng` persistés dans la même config app, miroir `ConfigurerMcp` état complet à chaque édition, moteur ne lit jamais la config ; notes non lieuses — placement du champ URL laissé à Gilles)
- contract — _bmad-output/prototypes/bmad-studio-native/mcp-settings-spec.md, section « Recherche web » + note wording 2026-12-21 (GELÉ : un seul switch au bandeau, jamais d'écran dédié)
- precedent — idiomes Réglages existants (bandeau commun regfloat.png, knobs compactage V10/AD-21 — aucun champ texte libre)

## Notes

- Raffinage livré 2026-12-25 (Sofia) : verify replié sur AD-22 point 3 — persistance + miroir
  `ConfigurerMcp` ; le switch seul est la surface contractée par le spec gelé.
- Note: placement du champ `url_searxng` en Réglages non couvert par le spec gelé (qui ne contracte que
  le switch) — minimal proposé : champ inline au bandeau commun à côté du switch ; laissé à la
  discrétion de Gilles (AD-22, notes non lieuses). Ne bloque pas cette story : le switch seul est
  exploitable, l'URL vit en config app jusqu'à décision de surface.