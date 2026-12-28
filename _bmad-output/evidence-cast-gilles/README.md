# Preuves — cast Gilles « Quinn / Rita / Leo » (décision Gilles 2026-12-28)

Contexte : la story S1 « Rail nu, invitation chez soi » était construite avec un roster de 9
membres. Gilles a tranché le 2026-12-28 : les candidats « (démo) » du comp
(`cockpit-flux-conversation.html`) ne sont pas des démos — ce sont ses agents. Ils sont donc
dé-tagués au comp ET réifiés en vrais agents du produit :

- module `.agents/skills/bmod-cast-gilles/roster.toml` (membres `quinn`, `rita`, `leo` à `skill`) ;
- skill-dirs `.agents/skills/{quinn,rita,leo}/SKILL.md` (personas minimaux honnêtes — rôle du comp) ;
- comp : tag « (démo) » retiré des trois rôles.

## Capture

| Fichier | Preuve |
|---|---|
| `01-table-12-complete.png` | Boot propre sur le disque : table 12/12 — les 9 du roster existant + Quinn (QA Engineer), Rita (Data Analyst), Leo (Growth / Marketing) ; hub « 0 travaillent · 12 à la table — complète » ; pill FAINT « — Table complète · 12/12 » (contrat : table pleine = pill sans hit). Rôles peints SANS tag « démo ». |

## Notes

- **Semis au boot** : `SEED_BOOT` (matrice gelée S1) sème `roster.take(MAX_SEATS)` — roster 12 ⇒
  12 assis, pool d'invitation vide par contrat. L'invitation redevient le chemin d'entrée pour tout
  futur module installé (pool = roster non assis).
- **État transitoire observé** (non capturé proprement) : un premier run avait booté avant que le
  module ne soit vu ; un rescan live (watcher arbres) l'avait alors montré comme 3 CANDIDATS au
  popover, rôles dé-tagués — les agents sont bien réels et non tagués dans les deux formes.
- **Nuance rescan différée** (voir `deferred-work.md`, entrée « roster dashboard rescan ») : une
  installation en cours de run n'arme pas le rescan du roster (seuls les snapshots arbres + fin de
  tour le font) — un boot propre, lui, sème les 12.
- Vérification visuelle via computer-use-linux (règle AGENTS.md) ; fenêtre laissée ouverte pour
  Gilles.

## Retrait (même journée, demande Gilles)

Gilles a demandé le retrait des trois agents le même jour (2026-12-28) : module
`bmod-cast-gilles` et skill-dirs `quinn`/`rita`/`leo` supprimés du disque — le roster repasse à 9,
table 9/12 au boot (`02-post-retrait-9.png`). Le comp reste dé-tagué (intention de cast, pas un tag
« démo »). La capture `01` est conservée comme historique du run 12/12.