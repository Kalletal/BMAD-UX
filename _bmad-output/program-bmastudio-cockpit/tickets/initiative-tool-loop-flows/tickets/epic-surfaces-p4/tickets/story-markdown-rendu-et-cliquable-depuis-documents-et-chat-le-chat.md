---
id: 1
type: story
title: "Markdown rendu et cliquable depuis Documents et chat — le chat reste muet sur les outils"
parent: epic-surfaces-p4
covers: [E10-REQ-01, E10-REQ-02, E10-REQ-05]
invariants: [INV-2, INV-3]
context: [bmad-ui/src/documents_view.rs, bmad-ui/src/chat.rs, _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/EXPERIENCE.md, _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/ux-epic-chat-natif/EXPERIENCE.md, _bmad-output/prototypes/bmad-studio/DESIGN.md, _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/mockups/captures/apercu-markdown.png, _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/mockups/captures/apercu-disparu.png, _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/mockups/captures/chat-markdown.png, _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/mockups/captures/chat-stream-brut.png, _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/mockups/captures/watch-preuve.png]
after: []
refined: true
hitl: false
risk: low
---

# Markdown rendu et cliquable depuis Documents et chat — le chat reste muet sur les outils

## Description

Gilles lit ses markdown BMad dans la fenêtre : l'aperçu Documents rend le markdown avec des liens réels qui ouvrent la preview dans l'app (jamais d'app externe), et les bulles assistant rendent le markdown — les siens restent bruts. Pendant une exécution d'outils, le chat reste muet : la preuve demeure le watch (V6).

## Requirements

- **E10-REQ-01 — Rendu markdown :** WHEN un fichier `.md`/`.markdown` sous `_bmad-output/` est ouvert, THEN l'aperçu Documents shall le rendre en markdown — titres, graisse/italique, listes, citation, code, liens.
- **E10-REQ-01 — Méta vN :** WHEN l'aperçu rend le markdown, THEN l'aperçu shall afficher en méta « markdown rendu — relu du disque à chaque snapshot vN ».
- **E10-REQ-01 — Troncature honnête :** IF un markdown est coupé au plafond 256 KiB, THEN la queue non rendable shall rester brute telle que lue — jamais de marqueurs visibles.
- **E10-REQ-01 — Tables :** IF une table markdown dépasse la largeur du panneau, THEN elle shall rester en texte brut tel que lu — jamais un tableau cassé.
- **E10-REQ-01 — Rechargement vN :** L'aperçu markdown shall relire le disque à chaque snapshot vN strictement supérieur — cache d'affichage, jamais une source recopiée.
- **E10-REQ-01 — Fichier disparu :** IF un fichier disparaît entre deux vN, THEN l'aperçu shall afficher « plus rien sur disque dans « {chemin} » — relit à chaque snapshot vN ».
- **E10-REQ-01 — Lien fichier :** WHEN un lien vise un fichier du projet ouvert, THEN l'app shall ouvrir sa preview dans la fenêtre — jamais d'app externe lancée.
- **E10-REQ-01 — Navigation depuis Documents :** WHEN un lien est cliqué depuis Documents, THEN le drill-down shall naviguer en place — page suivante, fil d'ariane mis à jour.
- **E10-REQ-01 — Empilée depuis le chat :** WHEN un lien est cliqué depuis une bulle, THEN la preview partagée shall s'empiler au-dessus du chat — `Esc` referme d'abord l'aperçu, fil intact.
- **E10-REQ-01 — Hors projet typé :** IF un lien vise hors de la racine ouverte, THEN l'app shall afficher « hors du projet ouvert — pas d'aperçu » — jamais un geste factice.
- **E10-REQ-01 — Externes sans geste :** IF un lien est http/https/mailto, THEN l'app shall le rendre en texte accentué sans affordance de clic — la sélection copie l'URL.
- **E10-REQ-02 — Bulle assistant rendue :** WHEN un message assistant arrive, THEN la bulle shall le rendre en markdown — même vocabulaire de blocs que la preview.
- **E10-REQ-02 — Utilisateur brut verbatim :** WHEN un message utilisateur s'affiche, THEN le chat shall le garder brut verbatim — jamais rendu, jamais affordance lien.
- **E10-REQ-02 — Queue brute au stream :** WHEN une file pas encore rendable proprement arrive, THEN le chat shall l'afficher en texte brut verbatim — jamais de marqueurs parasites une frame.
- **E10-REQ-02 — Règle d'or intacte :** WHEN annulation, erreur ou fermeture survient, THEN le chat shall garder tout texte reçu à l'écran — le rendu ne fait jamais disparaître le partiel.
- **E10-REQ-02 — Liens de bulles :** WHEN un lien de bulle vise une cible, THEN l'app shall appliquer les règles « Liens réels » à l'identique — preview empilée au-dessus du chat.
- **E10-REQ-05 — Chat muet sur les outils :** Le chat shall n'afficher aucune bulle, chip ni progression d'outil en P4 — `OutilAppele`/`OutilTermine` restent ignorés.
- **E10-REQ-05 — Preuve watch seule :** WHEN un outil s'exécute, THEN l'UI shall ajouter aucune surface — la preuve demeure le watch : dot pulsé, fraîcheur, Documents vN+1.

## Invariants & Boundaries

- Binding invariants : `INV-2` — Jamais de faux vert (fichier disparu ou donnée absente = état nommé, jamais un blanc muet ni un contenu inventé) ; `INV-3` — Le filesystem est la base de données (l'aperçu est un cache d'affichage rechargé du disque à chaque vN strictement supérieur, jamais une source recopiée).
- Must not change : discipline d'aperçu existante — magic bytes d'abord, plafond 256 KiB avec note, états nommés (`Introuvable`, `ImageIllisible`), scrollbar overlay 8 px, bornage PAR FRAME ; règle d'or E06 et wording K3a figé (« Réponse interrompue à ta demande. ») ; composer E06 (plafond six lignes, `Entrée` envoie, `Maj+Entrée` nouvelle ligne) ; lignes Sessions — aucun rendu markdown ; caret et pulsations inchangés ; pile Esc E03 ; géométrie bulles (max-width 78 %, `overflow-wrap:anywhere`).

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| [E10-REQ-01] | `.md` BMad ouvert depuis Documents | Aperçu rendu (titres, graisse/italique, listes, citation, code) + méta « markdown rendu — relu du disque à chaque snapshot vN » | Démo build réel + revue visuelle |
| [E10-REQ-01] | Lien fichier cliqué — depuis Documents / depuis une bulle | Navigation en place avec fil d'ariane / preview partagée empilée au-dessus du chat ; `Esc` referme l'aperçu d'abord, fil intact | Revue visuelle |
| [E10-REQ-01] | Lien hors racine / http·https·mailto | « hors du projet ouvert — pas d'aperçu » / texte accentué sans geste — aucune app externe | Test négatif + capture |
| [E10-REQ-01] | Fichier supprimé entre deux vN | État nommé « plus rien sur disque dans « {chemin} » — relit à chaque snapshot vN » | Test + capture |
| [E10-REQ-01] | Markdown coupé au plafond 256 KiB / table trop large | Queue non rendable brute telle que lue / table brute — aucun marqueur visible, aucun tableau cassé | Test |
| [E10-REQ-02] | Message assistant / message utilisateur / file non rendable en stream | Rendu / brut verbatim / brut verbatim puis rendu — partiel jamais disparu (annulation, erreur) | Test + capture |
| [E10-REQ-05] | Exécution d'outils (`OutilAppele`/`OutilTermine`) | Aucune bulle ni chip dans le chat ; preuve watch inchangée : dot pulsé, fraîcheur, Documents vN+1 | Test + revue visuelle |
| [INV-3] | Édition d'un fichier sur disque → snapshot vN+1 | Preview relit le disque à l'ouverture — cache d'affichage, jamais une source recopiée | Test |

Verify: revue visuelle selon la règle du repo (AGENTS.md) : ouvrir un markdown BMad, cliquer un lien réel (preview dans l'app, jamais externe), supprimer un fichier → état nommé, streamer un message assistant (queue brute puis rendu), lancer un skill (chat muet, watch prouve) ; captures apercu-markdown, apercu-disparu, chat-markdown, chat-stream-brut, watch-preuve dans le plan du ticket.

## References

- parent — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/epic-surfaces-p4.md, sections Requirements (E10-REQ-01/02/05) et Invariants (INV-2, INV-3)
- design — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/EXPERIENCE.md#preview-markdown--documents (V1 [ADOPTED] — périmètre du rendu, blocs rendus, cache vN, troncature honnête)
- design — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/EXPERIENCE.md#liens-réels--aller-et-retour (V2 [ADOPTED] — fichiers → preview dans l'app, hors projet → refus typé, externes → texte sans geste)
- design — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/EXPERIENCE.md#bulles-de-chat--markdown-rendu (V3 [ADOPTED] — assistant rendu / utilisateur brut / queue brute au stream, règle d'or et composer intacts)
- design — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/EXPERIENCE.md#activité-des-outils--arbitrage-watch-seul (V6 [ADOPTED] — watch seul en P4, chips différés P5 ; REQ-05 fondu ici)
- design — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/EXPERIENCE.md#microcopy-et-voix (wordings figés repris tels quels)
- design — _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/ux-epic-chat-natif/EXPERIENCE.md (contrat E06 — règle d'or, wording K3a figé, composer et géométrie chat)
- design — _bmad-output/prototypes/bmad-studio/DESIGN.md (tokens hérités en lecture seule — aucun nouveau token)
- mockup — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/mockups/captures/apercu-markdown.png (aperçu Documents rendu, méta vN)
- mockup — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/mockups/captures/apercu-disparu.png (état nommé fichier disparu)
- mockup — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/mockups/captures/chat-markdown.png (bulle assistant rendue, bulle utilisateur brute)
- mockup — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/mockups/captures/chat-stream-brut.png (queue brute verbatim en stream)
- mockup — _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/mockups/captures/watch-preuve.png (preuve watch seule — E10-REQ-05)