---
id: 2
type: story
title: "Palette Ctrl+K sur données réelles et budget affiché dans le chat"
parent: epic-surfaces-p4
covers: [E10-REQ-03, E10-REQ-04]
invariants: [INV-2, INV-3]
context: [bmad-ui/src/rail.rs, bmad-ui/src/chat.rs, bmad-ui/src/reglages.rs, _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/EXPERIENCE.md, _bmad-output/prototypes/bmad-studio/DESIGN.md, _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/mockups/captures/palette-reelle.png, _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/mockups/captures/palette-sans-resultat.png, _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/mockups/captures/palette-copie.png, _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/mockups/captures/chat-markdown.png, _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/mockups/captures/budget-depasse.png]
after: []
refined: true
hitl: false
risk: low
---

# Palette Ctrl+K sur données réelles et budget affiché dans le chat

## Description

Le placeholder D2 disparaît : Ctrl+K fuzzy-searche le catalogue réel du watch et Enter copie la commande /{slug} au presse-papiers — aucune exécution en P4. Le panneau chat affiche la caption « · X % du contexte » et sa barre de budget 3 px depuis budget_calibre (16 384 calibré au spike), un seul nombre honnête.

## Requirements

- **E10-REQ-03 — Catalogue réel :** WHEN la palette s'ouvre, THEN elle shall fuzzy-searcher le snapshot watch courant — skills et agents réels du projet ouvert.
- **E10-REQ-03 — Requalification vN :** WHILE la palette est ouverte, THEN la liste shall se requalifier à chaque snapshot vN strictement supérieur — un skill installé pendant l'ouverture apparaît.
- **E10-REQ-03 — Dédoublonnage :** WHEN un skill est aussi le skill d'un agent du roster, THEN la palette shall ne le montrer qu'une fois — sous Agents.
- **E10-REQ-03 — Fuzzy tolérant :** La recherche shall tolérer les fautes de frappe et ignorer la casse — « brainstrom » trouve brainstorming (exemple gelé DESIGN.md).
- **E10-REQ-03 — Groupes AGENTS puis SKILLS :** WHEN des résultats existent, THEN la palette shall grouper AGENTS puis SKILLS en micro-labels — lignes 40 px, sélection pastille `accent-soft`.
- **E10-REQ-03 — Enter copie la commande :** WHEN Enter valide une ligne, THEN la palette shall copier la commande canonique `/{slug}` — agent → son `code`, skill autonome → son nom.
- **E10-REQ-03 — Copie = référence :** La commande copiée shall rester une référence — aucun envoi automatique, aucune ouverture, aucun parseur de commandes en P4.
- **E10-REQ-03 — Confirmation de copie :** WHEN la commande est copiée, THEN le pied shall afficher « Copié : /{slug} — colle-le dans une conversation » puis la palette se referme.
- **E10-REQ-03 — Query vide :** IF la query est vide, THEN la palette shall afficher le catalogue complet — Agents puis Skills ; ouverture aussi navigateur.
- **E10-REQ-03 — Sans résultat :** IF aucun résultat, THEN la palette shall afficher « Rien ne correspond — essaie un autre nom. Le catalogue vient du projet ouvert. »
- **E10-REQ-03 — Catalogue vide :** IF le catalogue est vide, THEN la palette shall afficher « Rien sur le disque — le catalogue vient du projet ouvert. » — jamais un résultat inventé.
- **E10-REQ-03 — Placeholder D2 disparu :** La ligne « La recherche portera sur skills et agents réels — ici, placeholder de navigation. » shall disparaître — remplacée par la liste réelle.
- **E10-REQ-04 — Barre 3 px :** WHEN `budget_calibre` est chiffré, THEN le chat shall afficher une barre 3 px pleine largeur sous l'en-tête — entre en-tête et fil.
- **E10-REQ-04 — Un seul nombre :** La barre et la caption shall afficher le même compteur — corrigé par l'`usage` serveur à `TourFini` (AD-6) ; deux représentations, une source.
- **E10-REQ-04 — Caption gardée :** La caption « · X % du contexte » shall s'afficher seulement avec `budget_calibre` chiffré — toujours hors de la barre de statut.
- **E10-REQ-04 — Masquée sans budget :** IF `budget_calibre` est absent ou le compteur éteint, THEN la barre shall être masquée — caption « N tok » seule, jamais de jauge sur du vide.
- **E10-REQ-04 — Dépassement, barre pleine :** IF le budget est dépassé, THEN la barre shall rester pleine à 100 % — aucune couleur nouvelle, le rouge reste destructif.
- **E10-REQ-04 — Dépassement, caption honnête :** WHEN le budget est dépassé, THEN la caption shall afficher le compteur réel au-delà — exemple « 17 024 tok · 104 % du contexte ».

## Invariants & Boundaries

- Binding invariants : `INV-2` — Jamais de faux vert (états nommés figés, jamais un résultat inventé, jamais de jauge sur du vide, compteur honnête au-delà) ; `INV-3` — Le filesystem est la base de données (la palette lit le snapshot watch et le catalogue réel du projet, jamais un catalogue recopié).
- Must not change : spine v2 gelé — « Fuzzy skills/agents ; Enter copie la commande », barre de statut 26 px ; pile Esc E03 (`Ctrl+K` anti-doublon, `Esc` referme la palette seule, focus libéré, tests existants intacts) ; contrat E06 — géométrie chat, place de la caption en en-tête (jamais dans la barre de statut) ; lignes Sessions « 12 messages · 1 240 tok » — aucune barre par ligne ; ligne typée existante du moteur (`wording_cause`) portant la conséquence du dépassement — aucune deuxième couleur ; aucune surface de latence (report P6) ; tokens DESIGN.md — aucun nouveau token (progress fill légal dégradé `accent-deep → accent`).

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| [E10-REQ-03] | Ctrl+K sur catalogue réel | Liste fuzzy sur le snapshot watch — groupes AGENTS puis SKILLS, « brainstrom » → brainstorming, skill d'agent montré une fois sous Agents | Démo build réel + revue visuelle |
| [E10-REQ-03] | Enter sur une ligne | `/{slug}` copié au presse-papiers + pied « Copié : /{slug} — colle-le dans une conversation » puis fermeture ; collage vérifié ; aucun envoi ni ouverture | Test + capture |
| [E10-REQ-03] | Query vide / sans résultat / catalogue vide | Catalogue complet / « Rien ne correspond — essaie un autre nom. Le catalogue vient du projet ouvert. » / « Rien sur le disque — le catalogue vient du projet ouvert. » | Test négatif + capture |
| [E10-REQ-03] | Skill installé pendant que la palette est ouverte (vN supérieur) | Liste requalifiée — le nouveau skill apparaît | Test |
| [E10-REQ-03] | Placeholder D2 | Ligne D2 disparue — liste réelle à la place ; `Ctrl+K` anti-doublon, `Esc`, focus ring E03 intacts | Tests existants + revue visuelle |
| [E10-REQ-04] | Session avec `budget_calibre` | Barre 3 px sous l'en-tête + caption « · X % du contexte » — même compteur, corrigé par l'`usage` serveur à `TourFini` | Revue visuelle |
| [E10-REQ-04] | `budget_calibre` absent / compteur éteint (0 tok) | Barre masquée, caption « N tok » seule — jamais de jauge sur du vide | Test négatif |
| [E10-REQ-04] | Budget dépassé | Barre pleine à 100 %, caption honnête (« 17 024 tok · 104 % du contexte »), aucune couleur nouvelle | Capture (budget-depasse) |

Verify: revue visuelle selon la règle du repo (AGENTS.md) : Ctrl+K sur le catalogue réel — fuzzy « brainstrom », groupes, dédoublonnage ; Enter → collage vérifiant `/{slug}` + pied « Copié : /{slug} — colle-le dans une conversation », ligne D2 disparue ; états nommés sans résultat / catalogue vide ; budget : caption + barre 3 px au même compteur que l'usage serveur à TourFini, masquée sans `budget_calibre`, pleine à 100 % au dépassement ; captures palette-reelle, palette-sans-resultat, palette-copie, chat-markdown, budget-depasse dans le plan du ticket.

## References

- parent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/epic-surfaces-p4.md, sections Requirements (E10-REQ-03/04) et Invariants (INV-2, INV-3)
- design — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/EXPERIENCE.md#palette-ctrlk-sur-données-réelles (V4 [ADOPTED] — fuzzy réel, groupes Agents/Skills, sortie exacte d'Enter, états nommés)
- design — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/EXPERIENCE.md#budget--caption-et-barre (V5 [ADOPTED] — barre 3 px sous l'en-tête, un seul nombre honnête, masquée sans budget, pleine sans couleur nouvelle)
- design — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/EXPERIENCE.md#microcopy-et-voix (wordings figés repris tels quels)
- design — _bmad-output/prototypes/bmad-studio/DESIGN.md (progress fill légal dégradé accent-deep → accent — aucun nouveau token ; exemple gelé « brainstrom »)
- contract — _bmad-output/backlog/spike-chiffrage-budgets-contexte.md (budget_calibre = 16 384 calibré, AD-6, critères C1–C3 ; constante déjà câblée reglages.rs → chat.rs)
- mockup — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/mockups/captures/palette-reelle.png (fuzzy réel, groupes, sélection)
- mockup — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/mockups/captures/palette-sans-resultat.png (état nommé sans résultat)
- mockup — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/mockups/captures/palette-copie.png (confirmation « Copié : /slug » au pied)
- mockup — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/mockups/captures/chat-markdown.png (caption budget 16 % en contexte rendu)
- mockup — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/mockups/captures/budget-depasse.png (barre pleine, 104 % honnête + ligne typée)