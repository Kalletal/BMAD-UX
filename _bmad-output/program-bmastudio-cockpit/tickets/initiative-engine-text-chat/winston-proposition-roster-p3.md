---
title: "Proposition Winston — roster P3 du sélecteur d'agent (E06-REQ-01)"
status: validée — option A actée par Gilles le 2026-12-21 (repli au slicing : Sofia)
created: 2026-12-21
sources:
  - tickets/epic-chat-streaming-fenetre/ux-epic-chat-natif/EXPERIENCE.md   # open question bloquante « Roster P3 du sélecteur »
  - tickets/epic-chat-streaming-fenetre/arch-epic-chat-moteur-texte/arch-epic-chat-moteur-texte.md   # AD-1/AD-5, contrat système prompt
  - tickets/tickets.toml   # slicing DRAFT — story du sélecteur (E06-REQ-01)
  - ../../../../_bmad/scripts/roster.py   # source de vérité du roster BMad (vérifié 2026-12-21)
---

# Proposition Winston — roster P3 du sélecteur d'agent

**L'open question** (run UX E06, marquée **bloquante** pour la story du sélecteur) : « Roster P3 du sélecteur : « agent depuis le disque » avant les vrais profils (P6) — quel format/chemin en P3 (manifeste figé ? personas du repo ?) ». Owner : Winston + Sofia. Ma proposition ci-dessous, ma décision : option A.

## Ce que dit le réel (vérifié sur disque le 2026-12-21)

- L'écosystème BMad a **déjà** un concept de roster : `_bmad/scripts/roster.py` — « *The roster is whatever the installed modules offer right now, so adding or removing a skill changes it with no setup step* ». Un membre avec `skill` est un **agent installé** (nom, titre, icône suivent la customization du skill) ; un membre sans `skill` est un invité, jamais dans la room par défaut.
- Les `roster.toml` vivent **côte à côte des `bmod.toml`** de chaque module : `bmod-method` (les 6 agents method), `bmad-creative-agent-director`, `bmad-founder-agent-advisor`, `bmod-toolsmith`. Sur cette machine : **9 agents installés** (Winston, Mary, John, Sofia, Amelia, Sally, Clio, Nadia, Smithy), chacun avec `name`/`icon`/`title`/`intro`/`persona`.
- Chaque skill-agent porte aussi `[agent]` dans son `customize.toml` et son SKILL.md — or **`bmad-core` sait déjà parser un SKILL.md** (`read_skill`, livré E02-REQ-03) et le system prompt du P3 est déjà contracté comme « SKILL.md de l'agent résolu » (arch-epic, Assemblage).
- Le scan catalogue écran (`scan_skills_dir`) prouve que la lecture directe de `.agents/skills/` est l'idiom installé (INV-3).

## Les options

| Option | Ce que c'est | Coût / risque | Verdict |
|---|---|---|---|
| **A — roster des modules installés (`roster.toml`)** | Le sélecteur liste les membres à `skill` des `roster.toml` installés, lus en direct (INV-3) ; ligne = nom (800) + titre en caption + avatar hue dérivé du `code` (hash déterministe) ; clic → chat au-dessus de Sessions ; system prompt = SKILL.md du skill du membre (`read_skill`, déjà livré). | Parseur `[[members]]` = sous-ensemble TOML déjà maîtrisé (précédent `ticket_tree`, zéro dep). Filtre « skill présent sur disque » à porter de roster.py. Rien d'autre. | ✅ **Ma décision** — source unique de l'écosystème (la table ronde P6 la lit déjà), zéro format neuf, zéro fichier à maintenir, l'ajout/retrait d'un module fait évoluer le roster sans setup (propriété du concept roster.py). |
| B — manifeste figé `_bmad/custom/roster.toml` | Gilles curate explicitement la liste (ordre, agents masqués). | Duplique l'information déjà sur disque ; un fichier de plus à maintenir à chaque install de module ; n'apporte rien tant que personne n'a besoin de masquer/réordonner. | ❌ Pas pour P3 — à rouvrir si Gilles veut une curation explicite. |
| C — scan complet `.agents/skills/` | Tous les skills du repo dans le sélecteur. | Montre les skills-workflow non-agents (`bmad-build`, `bmad-review`…) : le sélecteur proposerait des outils au lieu de personnes à qui parler. Mauvais étage. | ❌ Rejeté. |

## Contrat proposed si A est validé (pour le slicing Sofia)

1. **Source** : scan direct de `.agents/skills/*/roster.toml` par `bmad-core` (lecture INV-3, sous-ensemble TOML `[[members]]`) ; filtre : membre avec `skill` **et** répertoire du skill présent sur disque (même règle qu'`installed` dans roster.py).
2. **Ligne du sélecteur** (contrat E06-REQ-01 inchangé) : 40 px — avatar hue + `name` en graisse 800 + `title` en caption ; ↑↓/Entrée/Esc identiques au contrat.
3. **Hue avatar** : hash déterministe du `code` du membre (source unique reproductible — l'open question « hue unique » d'Amelia se résout ainsi en P3, à confirmer au build).
4. **Ouverture** : clic/Entrée → panneau chat au-dessus de Sessions ; system prompt = SKILL.md résolu du skill du membre ; le roster ne transporte aucun persona exécutable (les profils réels + table ronde restent P6, Decision 2026-12-17).
5. **Vide** : microcopy E06 mot pour mot (« Aucun agent trouvé sur le disque — rien à choisir pour l'instant ; le roster réel arrive avec les profils. »).
6. **Limite connue, assumée** : les `[agents.<code>]` de la config centrale et les invités (sans `skill`) ne sont pas au roster P3 — territory des profils P6.
7. **P6 sans rupture** : le contrat du sélecteur dépend d'une abstraction « source d'agents sur le disque » ; quand les vrais profils arriveront, seule la source change, pas la story.

## Ce que ça débloque

- La **story du sélecteur (E06-REQ-01)** devient prête au slicing : plus d'open question bloquante.
- Zéro format neuf à inventer, zéro fichier de configuration à maintenir, et le roster vit déjà dans les modules installés — installer un module BMad ajoute son agent au sélecteur nativement.

**Décision : option A validée par Gilles le 2026-12-21.** Le roster P3 du sélecteur = les membres à `skill` des `roster.toml` des modules installés, avec le contrat en 7 points ci-dessus. Reste au slicing : Sofia replie la story du sélecteur (E06-REQ-01) avec ce contrat.