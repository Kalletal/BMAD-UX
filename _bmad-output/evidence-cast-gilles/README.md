# Preuves — cast Gilles « Quinn / Rita / Leo » (décision Gilles 2026-12-28)

Décision Gilles (clarifiée 2026-12-28) : le cockpit affiche les **9 agents des modules installés**
par défaut et propose les **3 autres** (Quinn, Rita, Leo — vrais agents, dé-tagués du comp) via le
menu « Inviter un agent » (pill bas-gauche). Implémentation : le semis au boot ne sème que les
membres de modules portant un `bmod.toml` à côté de leur `roster.toml` (module installé,
sémantique roster.py) ; les membres du module `bmod-cast-gilles` (sans record) attendent dans le
pool d'invitation.

- Module `.agents/skills/bmod-cast-gilles/roster.toml` (membres `quinn`, `rita`, `leo` à `skill`) ;
- skill-dirs `.agents/skills/{quinn,rita,leo}/SKILL.md` (personas minimaux honnêtes — rôle du comp) ;
- comp : tag « (démo) » retiré des trois rôles.

## Captures (état final)

| Fichier | Preuve |
|---|---|
| `02-boot-9-assis.png` | Boot propre : 9 tuiles du cast installé, pill « + Inviter un agent · 9/12 » |
| `03-popover-3-candidats.png` | Clic pill → « Candidats au siège » : Quinn (QA Engineer), Rita (Data Analyst), Leo (Growth / Marketing) — rôles SANS tag « démo » |
| `04-quinn-assis-10.png` | Clic sur un candidat → tuile ajoutée (ici Rita), hub « 10 à la table », pill « 10/12 », popover fermé |

## Historique

- `01-table-12-complete.png` : état transitoire d'un run précédent (semis complet `take(MAX_SEATS)`
  ⇒ table 12/12) — remplacé par le semis raffiné ci-dessus.
- Vérification : `cargo test -p bmad-core -p bmad-ui` verts (317 + core), `cargo build` propre ;
  preuve visuelle via computer-use-linux (règle AGENTS.md).