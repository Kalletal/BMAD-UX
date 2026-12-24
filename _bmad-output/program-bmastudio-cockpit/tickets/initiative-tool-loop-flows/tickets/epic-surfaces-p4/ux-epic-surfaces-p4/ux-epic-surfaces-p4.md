---
title: "Surfaces P4 (epic E10) — run UX"
template: ux-epic
label: "Epic UX Design"
status: final — verdicts V1…V9 [ADOPTED] Gilles le 2026-12-22 (« Je valide » pour V1..V7, « Oui, je valide » pour V8, « Ok, alors je valide » pour V9) ; compagnon d'E10 ; addendum V8 (approbation destructrice, AD-13) livré et adopté le 2026-12-22 ; addendum V9 (badge/astuce Sessions sous N — wording compté, E09-REQ-09) livré et adopté le 2026-12-22 ; addendum V10 (compactage du contexte — AD-21) livré et adopté le 2026-12-23 (« je valide »)
created: 2026-12-22
updated: 2026-12-23
companions: [EXPERIENCE.md]
sources:
  - ../epic-surfaces-p4.md
  - ../../epic-boucle-outils-whitelist/epic-boucle-outils-whitelist.md
  - ../../../initiative-tool-loop-flows.md
  - ../../../../../../solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md
  - ../../../../../../prototypes/bmad-studio-native/EXPERIENCE.md
  - ../../../../../../prototypes/bmad-studio/DESIGN.md
  - ../../../../initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/ux-epic-chat-natif/EXPERIENCE.md
  - ../../../../../../backlog/spike-chiffrage-budgets-contexte.md
---

# Surfaces P4 (epic E10) — run UX

Résumé/router du run. Le contrat porteur vit dans [EXPERIENCE.md](EXPERIENCE.md) (sections ancrables pour les stories) ; les tokens restent ceux du parent [DESIGN.md](../../../../../../prototypes/bmad-studio/DESIGN.md), hérités en lecture seule — aucun delta de token pour cet epic. Ce run **ajoute** des sections aux contrats existants ; il ne modifie ni le spine v2 gelé (palette, barre de statut 26 px, pile Esc) ni le contrat E06 (règle d'or, géométrie chat).

## Ce que le run contrat (les 5 points du brief d'E10)

1. **Preview markdown** — périmètre `.md`/`.markdown` sous `_bmad-output/`, même panneau et même discipline cache/vN ; liens réels → preview dans l'app (jamais d'app externe), hors projet = refus typé, externes = texte sans geste ; états nommés conservés (fichier disparu, format inconnu) ; rechargé du disque par vN strictement supérieur. → [EXPERIENCE.md#preview-markdown--documents](EXPERIENCE.md#preview-markdown--documents) + [liens réels](EXPERIENCE.md#liens-réels--aller-et-retour)
2. **Bulles de chat** — markdown des réponses assistant rendu, texte utilisateur brut verbatim, queue brute pendant le stream ; règle d'or E06 et plafond six lignes du composer intacts. → [EXPERIENCE.md#bulles-de-chat--markdown-rendu](EXPERIENCE.md#bulles-de-chat--markdown-rendu)
3. **Palette Ctrl+K sur données réelles** — fuzzy sur le snapshot watch (skills + agents réels, dédoublonnés), sortie exacte d'`Enter` : copie `/slug` + confirmation au pied de palette, aucune exécution en P4 ; pile Esc et focus ring intacts ; placeholder D2 supprimé. → [EXPERIENCE.md#palette-ctrlk-sur-données-réelles](EXPERIENCE.md#palette-ctrlk-sur-données-réelles)
4. **Budget** — caption « · X % du contexte » confirmée en en-tête (gate `budget_calibre` existant) + barre de budget 3 px débloquée (la barre que E06 différait en P4) ; masquée sans budget, pleine sans nouvelle couleur au dépassement, un seul nombre honnête (usage serveur, AD-6). → [EXPERIENCE.md#budget--caption-et-barre](EXPERIENCE.md#budget--caption-et-barre)
5. **Arbitrage activité des outils (open question E08)** — **recommandation unique : watch seul en P4** (dot Sessions + fraîcheur barre de statut + Documents vN+1), aucune bulle/chip d'outil dans le chat ; chips = slice différé nommé P5 avec critères de promotion ; l'enjeu produit du silence est monté en Open question pour Gilles plutôt que d'être enterré. → [EXPERIENCE.md#activité-des-outils--arbitrage-watch-seul](EXPERIENCE.md#activité-des-outils--arbitrage-watch-seul)

## Verdicts — marqueurs pour Gilles

Les décisions V1…V9 sont marquées, détaillées dans [EXPERIENCE.md#verdicts-pour-gilles](EXPERIENCE.md#verdicts-pour-gilles) : **V1** périmètre preview · **V2** liens réels · **V3** bulles chat · **V4** sortie d'`Enter` palette · **V5** barre de budget · **V6** arbitrage watch seul · **V7** compagnon + ajouts spine proposés (non appliqués). **Toutes [ADOPTED] — Gilles, 2026-12-22 (« Je valide »), sans modification** ; le contrat est compagnon d'E10, Sofia replie `E10-REQ-01…05` au raffinage (et `E10-REQ-06` après verdict V8). OQ4 accepté : le silence du chat pendant une exécution d'outils est acceptable en P4 (watch seul tient). Gap constaté à l'adoption : la surface du bouton d'approbation destructrice (mécanisme moteur AD-13 acté côté Winston) n'était pas contractée par ce run — **addendum V8 livré le 2026-12-22** : section ancrable « Approbation destructrice — surface du geste » (bandeau entre fil et composer, wordings figés, attente honnête sans minuteur, annulation via le « ■ Arrêter » gelé, refus en ligne FAINT nommée, pile Esc intacts) + 3 captures au comp — verdict **V8 [ADOPTED] Gilles 2026-12-22 (« Oui, je valide »)**. Gap suivant tranché par la décision « option B » de Gilles : le boolean figé E06 du rail cède la place à un comptage honnête — **addendum V9 livré le 2026-12-22** : section ancrable « Sessions vivantes à N — badge et astuce comptés » (wording figé f(N), compte = handles ouverts seulement, source unique avec les dots du panneau, pas de bridge) + 4 captures au comp — verdict **V9 [ADOPTED] Gilles 2026-12-22 (« Ok, alors je valide »)** ; repli `E09-REQ-09` + story S2 par Sofia. Gap suivant tranché par le contrat Winston AD-21 [ADOPTED] du epic E11 : le compactage automatique du contexte a besoin de sa surface — **addendum V10 livré le 2026-12-23** : section ancrable « Compactage du contexte » dans [EXPERIENCE.md](EXPERIENCE.md) (section « Compactage du contexte » en bout de l'onglet Serveur d'inférence, 4 knobs du jeu AD-21 — option A décidée par Gilles en session : le budget écrit `budget_calibre`, amende nommée de la branche V5 ; seuil = boîte numérique « % du contexte » 50–100 ; suffixe caption « · compacté » sur événement typé `compactage` seulement ; note FAINT par tour sur `resume` ; liste des événements moteur dont l'affichage dépend contractée) + 3 captures au comp — verdict **V10 [ADOPTED] Gilles 2026-12-23 (« je valide »)** ; raffinage de E11 S2 débloqué.

## Mockups

[Comp interactif](mockups/surfaces-p4.html) (états via `?etat=…`, dont les trois états d'approbation `approbation-attente` · `approbation-update-state` · `approbation-refus` ajoutés par V8, les quatre états rail Sessions `sessions-n0` · `sessions-n1` · `sessions-n3` · `sessions-grand` ajoutés par V9, et les trois états V10 `reglages-compactage` · `budget-compacte` · `note-tour-compacte`) + captures headless 1520×940 dans [mockups/captures/](mockups/captures/) — technologie d'exploration seulement, le shipped se construit dans le moteur Rust.

## IDs déclarés (à replier au raffinage Sofia, après verdict)

`E10-REQ-01` preview markdown + liens · `E10-REQ-02` markdown dans les bulles · `E10-REQ-03` palette réelle · `E10-REQ-04` caption + barre budget · `E10-REQ-05` arbitrage outils → preuve watch seule · `E10-REQ-06` **(proposé par V8)** surface d'approbation destructrice → bandeau du panneau chat (Sofia replie au raffinage : E10 ou story E08 « sortie destructrice »). Proposition de seams non lieuse : S1 = REQ-01+02 (lane `documents_view.rs` + corps `chat.rs`), S2 = REQ-03+04 (lane `rail.rs` + en-tête `chat.rs`), REQ-05 = zéro code, preuve par revue visuelle.

## Open questions

**Raffinage débloqué** : verdicts V1…V7 [ADOPTED] Gilles 2026-12-22 (« Je valide »). Non bloquantes : destin de la commande copiée tant que le moteur ne la parse pas (V4, Gilles/Winston — le contrat gelé dit « copie », ce run le respecte) ; placement du slice différé chips + activation clavier des liens (Sofia) ; seams de stories (Sofia). OQ4 accepté (« Je valide ») : watch seul tient. Addendum **V8 livré et [ADOPTED]** (2026-12-22, Gilles « Oui, je valide ») : surface du bouton d'approbation destructrice contractée — section ancrable ; unknown de la story S4 (E08) levée. Addendum **V9 livré et [ADOPTED]** (2026-12-22, Gilles « Ok, alors je valide ») : wording compté du badge/astuce Sessions sous N contracté — repli `E09-REQ-09` + story S2 par Sofia. Addendum **V10 livré et [ADOPTED]** (2026-12-23, Gilles « je valide ») : surface du compactage du contexte (AD-21) contractée — raffinage de E11 S2 débloqué ; lectures moteur non lieuses notées pour Winston/Amelia. Détail dans [EXPERIENCE.md#open-questions](EXPERIENCE.md#open-questions).