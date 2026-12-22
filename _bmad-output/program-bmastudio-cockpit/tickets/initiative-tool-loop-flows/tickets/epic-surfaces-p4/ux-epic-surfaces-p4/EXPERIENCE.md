---
name: "BMAStudio — contrat UX des surfaces P4 (epic E10 epic-surfaces-p4)"
template: ux-epic
status: final — verdicts V1…V9 [ADOPTED] Gilles le 2026-12-22 (« Je valide » pour V1..V7, « Oui, je valide » pour V8, « Ok, alors je valide » pour V9) ; compagnon d'E10 ; addendum V8 (approbation destructrice, AD-13) livré et adopté le 2026-12-22 ; addendum V9 (badge/astuce Sessions sous N — wording compté, E09-REQ-09) livré et adopté le 2026-12-22
created: 2026-12-22
updated: 2026-12-22
companions: [ux-epic-surfaces-p4.md]
sources:
  - ../epic-surfaces-p4.md                                                                            # E10 — Done when, Boundaries, INV-2/INV-3
  - ../../epic-boucle-outils-whitelist/epic-boucle-outils-whitelist.md                                # E08 — open question « activité des outils dans le chat » arbitrée ici
  - ../../../initiative-tool-loop-flows.md                                                            # P4, INIT-04, spike standalone clos
  - ../../../../../../solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md             # « La preview markdown depuis toute surface entre au périmètre produit (P4) »
  - ../../../../../../prototypes/bmad-studio-native/EXPERIENCE.md                                        # spine v2 GELÉ — contrats C-1/C-3 non rouverts ; ce fichier AJOUTE, il ne modifie pas
  - ../../../../../../prototypes/bmad-studio/DESIGN.md                                                   # tokens hérités en lecture seule — aucun nouveau token
  - ../../../../initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/ux-epic-chat-natif/EXPERIENCE.md  # contrat E06 — règle d'or, géométrie chat, gate « · X % du contexte », barre de budget différée P4 ; vocabulaire des dots gelé
  - ../../epic-gestionnaire-sessions-annulation/epic-gestionnaire-sessions-annulation.md                                        # E09 — E09-REQ-09, INV-2, Done when 2 (repli V9 après verdict)
  - ../../epic-gestionnaire-sessions-annulation/tickets/story-panneau-sessions-honnete-a-n-dots-par-preuve-rescan-et-repri.md    # E09 S2 — repli du wording compté (critères/verify) après verdict
  - ../../../../../../backlog/spike-chiffrage-budgets-contexte.md                                        # budget_calibre = 16384 calibré (AD-6), caption prouvée en app réelle
mockups: [mockups/surfaces-p4.html, mockups/captures/]
---

# Contrat UX — surfaces P4 (epic E10)

Contrat écran/état/microcopy des trois surfaces P4 : preview markdown cliquable, palette Ctrl+K sur données réelles, budget affiché — plus l'arbitrage « activité des outils dans le chat » que E08 a tracé en open question, plus en addendum **V8** la surface d'approbation des sorties destructrices (AD-13), plus en addendum **V9** le badge/astuce comptés de l'entrée Sessions du rail sous N sessions vivantes (E09-REQ-09 — repli après verdict). Hérite de `DESIGN.md` en lecture seule ; ne repose aucune règle globale. Les stories de l'epic E10 s'ancrent sur les sections `##` ci-dessous ; les IDs `E10-REQ-01…06` sont déclarés ici (`E10-REQ-06` proposé par l'addendum V8) ; Sofia les repliera dans le fichier epic au raffinage, après verdict [ADOPTED] de Gilles.

**Nature de ce run : AJOUT, pas modification.** Les contrats gelés ne sont pas rouverts — spine v2 (palette « Fuzzy skills/agents ; Enter copie la commande », barre de statut 26 px, pile Esc) et contrat E06 (règle d'or, géométrie chat, capabilités composer) restent valables tels quels. Chaque section ci-dessous étend un contrat existant ou comble un silence ; les ajouts proposés au spine sont listés en fin de fichier, à replier à l'adoption — jamais appliqués par ce run.

## Table of Contents

- [Contexte et système hérité](#contexte-et-système-hérité)
- [Surfaces et IA](#surfaces-et-ia)
- [Preview markdown — Documents](#preview-markdown--documents) (E10-REQ-01)
- [Liens réels — aller et retour](#liens-réels--aller-et-retour) (E10-REQ-01)
- [Bulles de chat — markdown rendu](#bulles-de-chat--markdown-rendu) (E10-REQ-02)
- [Palette Ctrl+K sur données réelles](#palette-ctrlk-sur-données-réelles) (E10-REQ-03)
- [Budget — caption et barre](#budget--caption-et-barre) (E10-REQ-04)
- [Activité des outils — arbitrage watch seul](#activité-des-outils--arbitrage-watch-seul) (E10-REQ-05)
- [Approbation destructrice — surface du geste](#approbation-destructrice--surface-du-geste) (E10-REQ-06, proposé — addendum V8)
- [Sessions vivantes à N — badge et astuce comptés](#sessions-vivantes-à-n--badge-et-astuce-comptés) (E09-REQ-09 — addendum V9)
- [Microcopy et voix](#microcopy-et-voix)
- [Clavier et accessibilité](#clavier-et-accessibilité)
- [Mockups et références visuelles](#mockups-et-références-visuelles)
- [Impacts système et différé](#impacts-système-et-différé)
- [Verdicts pour Gilles](#verdicts-pour-gilles)
- [Open questions](#open-questions)

## Contexte et système hérité

Ce qui est déjà figé et n'est **pas** rouvert par ce contrat :

- **Spine v2 (gelé)** : palette Ctrl+K « Fuzzy skills/agents ; Enter copie la commande », barre de statut basse 26 px (dot watcher + fraîcheur à gauche, chips `Ctrl K` · `Ctrl B` · `Esc` à droite), pile Esc E03, focus ring accent 2 px, scrollbars overlay 8 px, tooltips custom, motion tween 120–180 ms hors signature.
- **Contrat E06 (chat natif)** : géométrie 720 × min(600, 84 vh), **règle d'or — le texte partiel ne disparaît jamais**, composer multi-ligne plafonné à six lignes, bulles max-width 78 % avec `overflow-wrap:anywhere`, sélection texte dans les bulles, micro-caption tokens en en-tête (jamais dans la barre de statut), vocabulaire dots hérité sans ajout, wordings figés réutilisés mot pour mot.
- **INV-1/2/3** : zéro token sans geste explicite ; jamais de faux vert (toute preuve = état réel) ; le filesystem est la base de données (la preview est un cache d'affichage rechargé du disque, jamais une source recopiée).
- **`DESIGN.md`** : un seul accent cool blue ; *progress fills* légal en dégradé `accent-deep → accent` ; rouge = destructif uniquement ; statuts couleur pour la donnée seulement.

Ce que le code vivant montre aujourd'hui (constat 2026-12-22, relu au run) :

- `documents_view.rs` — aperçu en place : texte **brut en monospace** (« la preview markdown reste P4 »), images PNG/JPEG décodées, états nommés (`Introuvable`, `ImageIllisible` avec motif), plafond 256 KiB avec note, cache rechargé par snapshot vN strictement supérieur.
- `rail.rs` — palette Ctrl+K : **placeholder honnête D2** (« La recherche portera sur skills et agents réels — ici, placeholder de navigation. »), champ + focus ring E03-REQ-06, pile Esc testée.
- `chat.rs` — bulles en **texte brut proportionnel** ; `micro_caption` porte déjà le gate « · X % du contexte » sur `budget_calibre` (Option) ; aucune barre de budget (E06 la différait explicitement en P4).
- Watch (`bmad-watch`) — `Snapshot { version, taken_at, state }`, versions strictement croissantes ; catalogue réel = scan `.agents/skills/` (`Skill { name, description }`) ; roster réel = `Membre { code, name, title, skill }`.
- Budget — `budget_calibre = 16384` gravé dans la config app (spike clos, sign-off Winston + Gilles) ; caption « 2 548 tok · 16 % du contexte » déjà prouvée en app réelle.

Méthode de mesure des tokens = contrat AD-6 (Winston) : estimation pour gouverner, `usage` serveur pour dire vrai. Ce contrat ne fixe que l'affichage.

## Surfaces et IA

Aucune surface nouvelle au sens IA — trois surfaces existantes passent sur données réelles, plus une surface qui **reste** où elle est (l'arbitrage E10-REQ-05). L'addendum V8 ajoute un **état de surface** au panneau chat — le bandeau d'approbation des sorties destructrices (AD-13) — pas une destination de navigation.

| Surface | Reached from | Purpose this epic adds | Covers REQ |
|---|---|---|---|
| Documents — aperçu en place | Rail Documents → fichier `.md`/`.markdown` | Markdown rendu au lieu du texte brut ; liens réels cliquables | E10-REQ-01 |
| Panneau chat — bulles | Rail Sessions → conversation | Réponses assistant rendues en markdown (messages utilisateur bruts) ; liens cliquables | E10-REQ-02 |
| Palette Ctrl+K | Global (raccourci toujours visible barre de statut) | Fuzzy sur skills/agents réels du snapshot watch ; `Enter` copie la commande | E10-REQ-03 |
| Panneau chat — en-tête | Comme E06 | Barre de budget 3 px + caption existante débloquée | E10-REQ-04 |
| Preuve d'exécution (barre de statut, Documents, dot Sessions) | Comme E03/E06 | **Rien n'ajoute** — l'activité des outils reste prouvée par le watch en P4 | E10-REQ-05 |
| Panneau chat — bandeau d'approbation *(addendum V8)* | Session dont un tour est suspendu par `ApprobationRequise` (AD-13) | Surface du geste explicite : approuver / refuser une sortie destructrice — annulable, sans minuteur | E10-REQ-06 (proposé) |
| Rail Sessions — badge + astuce *(addendum V9)* | Rail (toujours visible) | Lecture honnête comptée des sessions vivantes — l'astuce compte, le dot reste gelé | E09-REQ-09 (repli — [ADOPTED]) |

## Preview markdown — Documents

Handle court : **preview markdown**. Exige : `E10-REQ-01`.

L'aperçu en place du drill-down Documents (`documents_view.rs`) rendu du texte brut passe au **markdown rendu** pour les fichiers markdown — même panneau, même géométrie, même discipline de cache.

| Règle | Contrat |
|---|---|
| Périmètre du rendu | Fichiers d'extension `.md` / `.markdown` (insensible à la casse) sous `_bmad-output/`. Tout le reste inchangé : texte brut monospace, images décodées, états nommés existants. |
| Sniff avant extension | L'ordre du jour reste : **magic bytes d'abord** (un « README.md » qui contient des octets PNG reste l'état image, l'extension ment, les octets non) ; ce n'est que pour le texte que l'extension choisit brut vs rendu. |
| Blocs rendus | Titres (hiérarchie → tailles du ramp `DESIGN.md`, jamais de taille au-dessus du nom de fichier), graisse/italique, liste à puces et numérotée, citation, ligne horizontale, code inline et blocs de code, liens (section suivante). Tables : rendues en colonnes simples si la largeur le permet, sinon texte brut tel que lu — jamais de tableau cassé au milieu d'une phrase. |
| Corps rendu | Galley proportional avec **retour à la ligne par paragraphe** (contrairement au mode brut ligne-par-ligne sans repli — le rendu enveloppe, le brut ne change pas). Police : corps `DESIGN.md` .84 remappé à l'échelle du panneau (11–12 px écran), code en monospace 11 px sur fond `{colors.bg-dark}` radius `{rounded.sm}`, padding 8–10 px. |
| Méta | Ligne FAINT 10.5 px sous le nom : « **markdown rendu — relu du disque à chaque snapshot vN** » (remplace « lecture seule — relu du disque à chaque snapshot vN » pour ces fichiers uniquement). |
| Troncature | Plafond 256 KiB conservé tel quel, note explicite conservée ; une structure markdown coupée en fin de fichier se dégrade en **texte brut pour la partie non rendable** — jamais de charabia ni de marqueurs visibles (`**`, `](`). |
| Rechargement vN | Inchangé et explicitement conservé : cache d'affichage rechargé du disque à chaque snapshot vN **strictement supérieur** tant que la page fichier est courante (INV-3) ; fichier disparu entre deux vN = état nommé, jamais un blanc muet. |
| Géométrie et scroll | Identiques à l'aperçu actuel : en-tête fixe (nom + méta), corps défilant, scrollbar overlay 8 px avec thumb draggable, bornage PAR FRAME, retour au dossier porteur par la flèche. Aucune nouvelle géométrie. |

**Verdict V1 — périmètre du rendu** : `.md`/`.markdown` sous `_bmad-output/`, même panneau et même discipline cache/vN, reste inchangé ailleurs. **À valider Gilles.**

Capture : [mockups/captures/apercu-markdown.png](mockups/captures/apercu-markdown.png) ; état nommé disparu : [mockups/captures/apercu-disparu.png](mockups/captures/apercu-disparu.png).

## Liens réels — aller et retour

Handle court : **liens**. Exige : `E10-REQ-01`.

Un lien markdown `[label](cible)` devient un **lien réel** dans l'aperçu comme dans les bulles du chat. La cible se résout, jamais devinée :

| Cible du lien | Contrat |
|---|---|
| Chemin relatif | Résolu **relativement au dossier du fichier porteur** ; si la cible est sous `_bmad-output/` → preview cible dans l'app (markdown rendu, texte brut, image décodée, ou état nommé selon son format). |
| Chemin absolu dans la racine projet | Accepté s'il résout sous la racine projet ouverte ; même preview. |
| Chemin hors racine projet | Refus typé en une ligne FAINT sous le lien au clic : « **hors du projet ouvert — pas d'aperçu** ». Jamais d'app externe, jamais de silence. |
| `http://`, `https://`, `mailto:` | Rendus en texte accentué **sans affordance de lien** (pas de soulignement au survol, pas de clic) en P4 — aucun navigateur dans l'app ; la sélection texte copie l'URL comme n'importe quel texte. Ouverture externe = phase ultérieure (outillage étendu P5) ; jamais d'app externe lancée par l'app. |
| Cible disparue au clic | État nommé existant, mot pour mot : « **plus rien sur disque dans « {chemin} » — relit à chaque snapshot vN** ». |

**Où atterrit la preview d'un lien cliqué depuis le chat** : le panneau d'aperçu partagé (géométrie panneau partagé 680×540) s'empile **au-dessus** du panneau chat dans la pile Esc, page fichier active. `Esc` referme l'aperçu d'abord et rend le chat avec son fil intact (position de scroll préservée pendant la fermeture). Depuis Documents, le lien navigue **en place** dans le drill-down (page suivante, fil d'ariane mis à jour) — pas de nouveau panneau.

**Mécanique au build (Amelia)** : le comportement contracté ci-dessus est figé ; le choix « panneau Documents empilé » vs « couche dédiée `Couche::Aperçu` » appartient au build — l'observable (où elle atterrit, quoi au-dessus, quel `Esc`) est le contrat.

**Verdict V2 — liens** : fichiers → preview dans l'app (jamais d'app externe) ; hors projet → refus typé ; externes → texte sans geste en P4. **À valider Gilles.**

## Bulles de chat — markdown rendu

Handle court : **bulles markdown**. Exige : `E10-REQ-02`.

| Règle | Contrat |
|---|---|
| Messages assistant | **Rendus en markdown** — c'est eux qui écrivent du markdown (les skills le produisent). Même vocabulaire de blocs que la preview markdown (section précédente) ; bulle `chat-bubble-ai` inchangée (panel-2-dark, liseré line-dark, max-width 78 %). |
| Messages utilisateur | **Restent bruts, verbatim** — le ledger contient ce qui a été tapé ; rendre les mots de Gilles pourrait déformer ce qu'il a écrit, et « messages envoyés immuables » (E06) interdit que l'affichage s'écarte de la source. Pas de rendu, pas d'affordance lien pour l'utilisateur. |
| Streaming — queue brute | Le rendu est **incrémental** ; toute queue pas encore rendable proprement (code fence non fermé, lien à moitié reçu, structure inachevée) s'affiche **en texte brut verbatim** jusqu'à complétion, puis se rend. Jamais de marqueurs parasites (`**`, backticks orphelins) visibles une frame. |
| Règle d'or E06 | **Le partiel ne disparaît jamais** : annulation, erreur, fermeture — tout texte reçu reste à l'écran, rendu autant que possible + queue brute en dessous. Le rendu est une présentation ; le ledger reste la source. |
| Caret et pulsations | Inchangés : caret accent pulsant en fin de flux (au bout de la queue brute si le rendu est en retard), trois points en attente du 1er token. |
| Liens dans les bulles | Règles [Liens réels](#liens-réels--aller-et-retour) à l'identique (fichiers → preview empilée au-dessus du chat ; externes → texte sans geste). |
| Jeton long | `overflow-wrap:anywhere` conservé (URL dans un lien, hash) — pas de scroll horizontal dans la bulle. |
| Composer | **Inchangé** : pousse jusqu'à six lignes puis scroll interne, `Entrée` envoie, `Maj+Entrée` nouvelle ligne, collage texte brut. Ce contrat n'y touche pas. |
| Lignes Sessions | Inchangées — données, pas de prose (pas de rendu markdown dans les lignes). |

**Verdict V3 — rendu des bulles** : assistant rendu / utilisateur brut / queue brute pendant le stream, règle d'or et composer intacts. **À valider Gilles.**

Captures : [mockups/captures/chat-markdown.png](mockups/captures/chat-markdown.png) (rendu + budget) ; [mockups/captures/chat-stream-brut.png](mockups/captures/chat-stream-brut.png) (queue brute en stream).

## Palette Ctrl+K sur données réelles

Handle court : **palette réelle**. Exige : `E10-REQ-03`.

Le placeholder D2 disparaît : la couche `Couche::Palette` porte la recherche sur le catalogue réel. Le contrat gelé (spine v2) est respecté tel quel — fuzzy, groupes Skills/Agents, `↑↓` + `Enter` copie la commande — ce contrat précise la sortie exacte.

| Règle | Contrat |
|---|---|
| Source (INV-3) | Le snapshot watch courant : skills = scan réel `.agents/skills/` (`name` + `description`), agents = roster réel (`code`, `name`, `title`, `skill`). La liste est requalifiée à chaque vN strictement supérieur tant que la palette est ouverte — un skill installé pendant que la palette est ouverte apparaît. |
| Dédoublonnage | Un skill qui est le skill d'un agent (tout membre du roster) n'apparaît **qu'une fois, sous Agents** — pas de doublon Sofia/Sofia. Les skills autonomes restent sous Skills. |
| Fuzzy | Subséquence tolérante aux fautes de frappe, insensible à la casse ; exemple gelé du `DESIGN.md` : « brainstrom » → brainstorming. Ordre : préfixe d'abord, début de mot ensuite, subséquence enfin ; à score égal, Agents avant Skills, puis ordre alphabétique. |
| Groupes et lignes | Groupes **AGENTS** puis **SKILLS** en micro-labels capitales ; lignes 40 px (idiome sélecteur d'agent E06) : agent = avatar hue (même FNV-1a que le chat) + nom en graisse + rôle en caption ; skill = nom + description tronquée à une ligne. Sélection = pastille `accent-soft`, survol souris = sélection. |
| Repli scrollbar | Liste scrollable overlay 8 px au-delà du visible du panneau ; bornage PAR FRAME (idiome documents_view). |
| `Enter` — sortie exacte | Copie au presse-papiers la **commande canonique** `/{slug}` : agent → son `code` (ex. `/bmad-agent-po`) ; skill autonome → son nom (ex. `/bmad-build`). Puis le pied de la palette bascule une fois en « **Copié : /bmad-agent-po — colle-le dans une conversation** » FAINT, et la palette se referme ~1,1 s plus tard (tween 120–180 ms). Aucun envoi automatique, aucune ouverture (INV-1) : la commande copiée est une **référence** — le moteur P4 n'a pas de parseur de commandes slash, le collage dans une conversation reste un geste explicite de Gilles. |
| Query vide | Le catalogue complet affiché (Agents puis Skills) — la palette ouvre aussi comme navigateur de catalogue. |
| Sans résultat | État nommé, jamais de résultat inventé (INV-2) : « **Rien ne correspond — essaie un autre nom. Le catalogue vient du projet ouvert.** » |
| Catalogue vide | « **Rien sur le disque — le catalogue vient du projet ouvert.** » Pas de champ fantôme, pas d'impasse rouge. |
| Champ | Placeholder existant conservé : « Rechercher skills, agents… » ; focus ring accent 2 px au stop `ChampPalette` (E03-REQ-06, tests existants intacts). |
| Pile et `Esc` | Intacts : `Ctrl+K` anti-doublon, `Esc` referme la palette seule (placeholder dessous refermé au 2e `Esc`), fermeture = focus libéré. Le pied d'aide « Échap referme · clic hors panneau » survit hors de l'état « Copié ». |
| Placeholder D2 | La ligne « La recherche portera sur skills et agents réels — ici, placeholder de navigation. » **disparaît** — remplacée par la liste réelle. |

**Verdict V4 — sortie d'`Enter`** : copie `/slug` au presse-papiers + confirmation une ligne dans le pied de palette, puis fermeture ; aucune exécution en P4. **À valider Gilles** (enjeu produit : que devient la commande copiée tant que le moteur ne la parse pas — voir Open questions).

Captures : [mockups/captures/palette-reelle.png](mockups/captures/palette-reelle.png), [mockups/captures/palette-sans-resultat.png](mockups/captures/palette-sans-resultat.png), [mockups/captures/palette-copie.png](mockups/captures/palette-copie.png).

## Budget — caption et barre

Handle court : **budget**. Exige : `E10-REQ-04`.

La caption « · X % du contexte » est déjà contractée (E06) et déjà prouvée en app réelle (spike : « 2 548 tok · 16 % du contexte »). Ce contrat **confirme sa place** et débloque la barre que E06 différait explicitement en P4.

| Règle | Contrat |
|---|---|
| Caption — place confirmée | Micro-caption FAINT 10.5 px, en-tête du panneau chat à droite : « N tok » puis « · X % du contexte » **seulement** avec `budget_calibre` chiffré — gate existant conservé mot pour mot (AD-6). Toujours **hors de la barre de statut** (E06-REQ-04, scope app-global gelé C-3). |
| Barre de budget — géométrie | **Nouveau (P4)** : piste de 3 px pleine largeur sous l'en-tête du panneau chat (entre en-tête et fil), fond `{colors.line-dark}`, remplissage dégradé `accent-deep → accent` (*progress fill* légal `DESIGN.md`), largeur = `min(tok/budget, 1)` × 100 %. Aucun nouveau token. |
| Un seul nombre | La barre et la caption affichent le **même** compteur (celui de la micro-caption, corrigé par l'`usage` serveur à `TourFini` — AD-6). Deux représentations, une source — jamais deux chiffres divergents. |
| Budget inconnu | Pas de `budget_calibre` → **barre masquée**, caption « N tok » seule (gate existant). Jamais de barre sur du vide : un pourcentage ou une jauge sans budget réel serait un quasi-faux (INV-2). |
| 0 token / compteur éteint | Barre masquée avec la caption (même gate) — pas de piste vide qui promettrait une mesure. |
| Budget atteint ou dépassé | Remplissage **plein à 100 %**, caption honnête au-delà (« 17 024 tok · 104 % du contexte »). La conséquence du dépassement est portée par la **ligne typée existante** du moteur (cause locale `budget`, wording réel du message — `wording_cause`), jamais par une deuxième couleur : le rouge reste destructif, aucun token couleur nouveau. |
| Lignes Sessions | Inchangées : « 12 messages · 1 240 tok » — pas de barre par ligne (bruit ; la jauge vit dans le panneau de la session concernée). |
| Latence | Rien : aucune surface de latence inventée (report P6, hors périmètre E10). |

**Verdict V5 — barre de budget** : 3 px sous l'en-tête du chat, un seul nombre honnête, masquée sans budget, pleine sans couleur supplémentaire au dépassement. **À valider Gilles.**

Captures : [mockups/captures/chat-markdown.png](mockups/captures/chat-markdown.png) (16 %), [mockups/captures/budget-depasse.png](mockups/captures/budget-depasse.png) (104 % + ligne typée).

## Activité des outils — arbitrage watch seul

Handle court : **arbitrage outils**. Exige : `E10-REQ-05`. E08 a tracé cette question en open question (« bulles/chips dans le chat vs preuve watch seule — arbitrage au run `ux-epic` proposé »). Ce run tranche, avec l'argumentaire complet.

**Recommandation unique : en P4, l'activité des outils reste prouvée par le watch — aucune bulle, chip ou progression d'outil dans le chat.** Le chat P4 reçoit le markdown rendu (E10-REQ-02) ; il ne reçoit pas de trace d'outils.

Pourquoi :

1. **L'Outcome P4 est déjà couvert.** L'Outcome E10/E08 et le critère de sortie du programme : « un skill exécute ses scripts et écrit ses artefacts dans `_bmad-output/`, vus live par le watch ». Des chips d'outils dans le chat n'ajoutent rien à cet outcome, et E10 n'a pas d'OKR à bouger — c'est de la surface pour zéro mesure.
2. **INV-2 interdit de construire devant le contrat moteur.** Des chips honnêtes exigeraient un événement moteur par état d'appel d'outil (commencé/réussi/échoué/refusé hors whitelist) avec son payload — or le contrat moteur P4 (arch-epic Winston, seams de dispatch) est **en attente de décision**. Peindre une UI d'outils avant ces payloads, c'est fabriquer des états que le moteur ne garantit pas — la famille exacte du faux vert. Le chemin watch, lui, n'exige **aucun événement nouveau** : dot = handle moteur ouverte (définition E06 déterministe), fraîcheur du watcher, snapshot vN+1 — trois preuves déjà livrées et honnêtes.
3. **La règle d'or interagit dangereusement avec des chips.** Appel d'outil partiel × annulation × Réessayer × retry de tour : chaque combinaison toucherait les états K0–K4 figés d'E06, non prototypés ici. E10 est estimé 0,5–1 semaine ; les bulles d'outils le feraient déborder et forceraient une reprise des états E06 déjà clos.
4. **La histoire P4 est belle sans chips — et le markdown la rend meilleure.** L'agent écrit un artefact → vN+1 → Gilles ouvre Documents → il voit le markdown **rendu, relu du disque** (ce contrat, E10-REQ-01). La preview markdown *est* le payoff visuel de l'activité des outils en P4 : le chat ne la concurrente pas, il la rend désirable.
5. **Le risque produit est réel — il est dit, pas enterré.** Pendant une exécution longue, le chat reste silencieux (seuls le dot Sessions et la fraîcheur barrent le « vivant »). Pour un cockpit dont la promesse est « voit son projet vivant », c'est un enjeu produit à enjeux réels — d'où l'**Open question OQ4** ci-dessous plutôt qu'une entente silencieuse. Ma recommandation tient : accepter ce silence en P4, avec des critères de promotion nommés.

**États « en cours » et « fin » sous watch seul (contrat — aucun code UI nouveau)** :

| Moment | Preuve visible (existant, inchangé) |
|---|---|
| Skill lancé, moteur exécute | Dot Sessions **pulsé accent** = handle moteur ouverte (INV-2, définition E06) ; barre de statut : dot watcher vivant + fraîcheur ; chat : bulle assistant en stream ou silence honnête — rien d'inventé. |
| Outil refusé hors whitelist | Refus typé au ledger (E08) ; en surface : la ligne rouge typée du tour cite la cause réelle (mécanisme `wording_cause` existant). Aucune chip « refusée » inventée. |
| Fin — artefacts écrits | Snapshot **vN+1** : liste Documents à jour, fraîcheur barre de statut qui répond, preview (markdown rendu si `.md`) relue du disque au clic — la preuve bout-en-bout E10/E08. |
| Annulation en cours d'outil | États E06 intacts : « Arrêt en cours… » → texte partiel préservé + ligne FAINT. Le sort de l'appel d'outil en vol est porté au ledger (E08), pas en surface. |

**Différé nommé (à placer par Sofia, non bloquant)** : « chips d'activité d'outils dans le chat » = slice candidat **P5**, avec critères de promotion tous deux requis : (a) contrat d'événements moteur P4 écrit et livré (arch-epic) ; (b) usage réel montrant que le silence du chat gêne (re-mesure déclencheuse analogue au spike budget). Si un jour promu : prototypage ux-quick avant build, interaction règle d'or incluse au contrat.

**Verdict V6 — arbitrage** : watch seul en P4 (recommandation de ce run) ; chips = slice différé nommé P5 ; l'enjeu produit du silence est monté en OQ4 pour Gilles. **À valider Gilles.**

Capture : [mockups/captures/watch-preuve.png](mockups/captures/watch-preuve.png) (la preuve watch : dot + fraîcheur + Documents vN+1).

## Approbation destructrice — surface du geste

Handle court : **approbation**. Exige : `E10-REQ-06` (proposé — Sofia replie au raffinage, dans E10 ou la story E08). Addendum **V8** (2026-12-22) : il contracte la surface UI d'`ApprobationRequise` — le mécanisme moteur AD-13 [ADOPTED] (Winston) est acté, cette section **rend, elle ne redesigne pas**. Elle comble le gap constaté à l'adoption de V1…V7 : la surface du bouton d'approbation destructrice n'était pas couverte par ce run.

**Distinction avec V6 [ADOPTED] — les deux ne se recouvrent pas.** V6 a tranché l'**activité des outils** : `OutilAppele`/`OutilTermine` ne se rendent pas dans le chat en P4 (watch seul). L'approbation est une autre classe d'événement : un **geste obligatoire posé par le moteur**, pas une activité affichée. Une boucle suspendue ne se prouve pas par le watch — Documents vN+1 n'apparaît qu'*après* exécution, alors que la décision est demandée *avant*. La surface d'approbation existe donc **même en watch seul** : ce n'est pas une chip, c'est le seul élément lié aux outils qui demande Gilles — parce que le seul qui arrête la boucle. `OutilAppele`/`OutilTermine` restent ignorés par `chat::appliquer` (V6 inchangé) ; seul `ApprobationRequise` est consommé.

**Ce que le moteur émet (payloads exacts — section « Story seam contracts » de l'arch-epic, repris verbatim).** `ApprobationRequise{session, tour, appel, nom, cible, resume}` — tout en texte ; la décision revient par `EngineCommand::RepondreApprobation{session, approbation (id émis), decision: bool}`. Destructeur = `write_artifact` sur cible EXISTANTE + tout `update_state` (AD-13) ; les appels non destructeurs s'exécutent sans approbation. L'UI rend ce qui est émis ; elle ne devine jamais un champ manquant (INV-2) : payload incomplet = ligne honnête à la place du bandeau (« approbation indisponible — le moteur a émis un appel incomplet »), jamais un bouton fabriqué.

### Où vit l'approbation — un bandeau dans le panneau chat

**Recommandation unique : un bandeau pleine largeur ancré en pied du fil, entre le fil et le composer** — ni bulle dans le fil, ni modal, ni couche nouvelle dans la pile Esc.

| Option | Pourquoi rejetée |
|---|---|
| Bulle dans le fil | Le fil défile : un geste obligatoire qui peut être repoussé hors de vue, c'est un hang déguisé en message. Une bulle est une forme de message ; l'approbation est un état du tour. Et elle réintroduirait visuellement dans le fil ce que V6 en a sorti (optique — fussent-elles d'une autre classe d'événement). |
| Modal / couche nouvelle | Ajoute une profondeur à la pile E03 gelée (non rouvrable), cache le fil que Gilles doit lire pour décider, et contredit la voix E06 : « panneau intact, jamais de dialog OS ». Couche neuve = surface neuve à construire et tester en E08 pour aucun gain. |
| **Bandeau entre fil et composer** | **Retenue** — toujours visible tant que le panneau est ouvert (jamais scrollée), ne bloque ni la lecture du fil ni la caption budget, ne touche pas à la pile : `Esc` et clic backdrop gardent leur sens gelé (fermer le panneau ; la décision reste pendante, dot pulsé). |

| Règle | Contrat |
|---|---|
| Géométrie | Bande pleine largeur entre le fil et le composer : prend sa place dans le flex du fil, géométrie du panneau gelée 720 × min(600, 84 vh) — même discipline que la barre budget 3 px. Pas de resize, pas de nouvelle géométrie. |
| Skin | Fond `{colors.panel-2-dark}` (idioome bulle), liseré 1 px `{colors.line-dark}`, padding 10–14 px. Profondeur = marche de fond + hairline (`DESIGN.md`), pas d'ombre. **Aucune pulsation, aucun caret** : le bandeau attend sans prétendre travailler — la preuve « vivant » est portée par le dot pulsé. |
| Pas de ✕ | On ferme le panneau (`Esc`, ✕ d'en-tête gelés), on ne « ferme » pas la question : la décision attend toujours dot pulsé. Un ✕ sur le bandeau serait une sortie factice. |
| Bord | Grandit avec son contenu (nom/cible/résumé) ; au-delà d'~40 % du fil, scroll interne overlay 8 px (idioome gelé). **Jamais de troncature silencieuse** : un résumé coupé par omission est un résumé qui ment. |
| Jetons longs | `overflow-wrap:anywhere` sur `cible` (idioome gelé des jetons) — pas de scroll horizontal dans le bandeau. |
| Vie | La vie du bandeau = l'attente. Toute fin d'attente (approuver, refuser, annuler) le retire ; ce qui reste, c'est le fil + la ligne nommée (sections ci-dessous). Le registre, c'est le ledger (AD-14), pas la surface. |
| unicité | Au plus **une** approbation pendante par session — la boucle suspend un seul appel à la fois (borne d'appels par tour, AD-10). Un second `ApprobationRequise` n'arrive qu'après une décision : il remplace le contenu du bandeau, jamais il ne s'empile. |
| Portée session | Le bandeau appartient au panneau de la session qui l'a émis (champ `session` du payload). P4 = session unique (`SESSION_CLE`) ; la généralisation multi-sessions appartient à E09 (différé nommé). |
| Panneau fermé | Fermer le chat retire le bandeau avec le panneau ; **pas de réouverture automatique** — l'app n'impose pas un panneau sans geste (precedent E06 : le face-pop reste réservé aux profils). La décision suit la session : à la réouverture, le bandeau revient avec son payload. En attendant, le dot pulsé porte la preuve honnête. |

### Wording complet — figé par ce contrat

Voix = chat E06 : français chaud, verbe-first, arc d'honnêteté (dire le fait → dire ce que font les deux gestes). Le payload est rendu **tel quel** (`nom`, `cible`, `resume` en texte — INV-2) : pas de traduction du nom d'outil, pas de reformulation du résumé.

| Élément | Wording / contrat |
|---|---|
| Titre | « **Sortie destructrice — l'agent attend ton accord** » (figé) — la phrase exacte du solution-design (« sortie destructrice »), l'agent nommé, le ballon dans le camp de Gilles. |
| Ligne d'appel | `nom` en monospace 11 px accentué (l'appel nommé — c'est lui qui attend le geste), `cible` en monospace 11 px muted en dessous — tels qu'émis, rien de plus ; pas de puce code : le bandeau est une demande, pas un bloc de code. |
| Résumé | `resume` en prose (échelle corps du panneau), enveloppée — le texte du modèle, verbatim. |
| Bouton primaire | Libellé sensible au cas (whitelist P4 fermée = exactement deux kinds destructeurs) : `write_artifact` sur cible existante → « **Approuver l'écrasement** » ; `update_state` → « **Approuver la mise à jour** ». `nom` inconnu (outils P5) → repli « **Approuver** ». Style `button-primary` (`DESIGN.md` : dégradé `accent-deep → accent`) — le geste qui agit. |
| Bouton secondaire | « **Refuser** » — idioome fantôme (panel-2-dark, liseré line-dark, comme « ■ Arrêter »). |
| Ligne d'honnêteté | FAINT 10.5 px au-dessus des boutons : « **Approuver l'exécute. Refuser le renvoie au modèle — rien ne bouge sans ton geste.** » (figé) — les deux issues dites, rien d'inventé au-delà. |
| Annulation | Pas de wording nouveau : le « ■ Arrêter » gelé du composer est la sortie (section annulation ci-dessous). |

**Do / Don't (V8)**

| Do | Don't |
|---|---|
| « Sortie destructrice — l'agent attend ton accord » — le fait nommé, la décision explicite | « Êtes-vous sûr ? » en dialog : pas de double confirmation (voix E06) |
| « Approuver l'écrasement » — le bouton nomme ce qu'il autorise | « OK »/« Oui » générique sur un geste destructeur (`DESIGN.md` : pas d'action destructive au clic nu) |
| Rendre `cible` et `resume` tels qu'émis | Reformuler ou « nettoyer » le résumé du modèle — le ledger et Gilles lisent la vérité, pas une version plus jolie |
| Bandeau statique + dot pulsé (deux preuves honnêtes, deux rôles) | Bandeau qui pulse : il ferait croire que le moteur travaille alors qu'il est suspendu |
| Laisser l'attente durer aussi longtemps qu'il faut (pas de minuteur) | Compte à rebours, « va expirer bientôt », approbation automatique par confort (INV-1) |

### État en attente — une attente honnête, sans minuteur

| Moment | Preuve visible (existante, inchangée) |
|---|---|
| `ApprobationRequise` reçu | Dot Sessions **pulsé accent** = handle moteur ouverte (définition déterministe E06/INV-2 — arch-epic : un tour en attente d'approbation détient son handle et son `verrou_tour`, la vivacité affichée reste honnête). Le bandeau apparaît : statique, patient, sans compte à rebours. |
| Gilles hésite | Rien ne bouge, rien n'expire : **pas de minuteur** (AD-13 — l'annulation est la sortie). Le fil reste lisible ; la caption budget se fige sur sa dernière valeur réelle (aucun token ne se dépense pendant la suspension — pas de compteur fabiqué). |
| Panneau de session fermé | Dot toujours pulsé (handle ouverte) — l'attente continue, la décision attend dans la session. |
| Réouverture | Le bandeau revient à l'identique (payload porté par `chat.rs`) ; la décision est toujours possible. |

Le dot pulsé pendant l'attente est la même preuve que pendant un travail (le moteur tient le handle) : honnête par construction, pas un faux vert. Ce qui distingue « attend ton geste » de « travaille » se lit dans le panneau — le bandeau — qui est justement où la décision vit. Aucun état nouveau au vocabulaire des dots (gelé : hérité sans ajout) ; la barre de statut (scope app-global gelé C-3) ne porte aucun signal d'approbation.

### Annulation pendant l'attente — règle d'or intacte

- **« ■ Arrêter » efficace** (AD-13 : l'attente est annulable ; AD-15 : watch par tour — `Annuler` efficace à tout pas, y compris suspendu). Pendant l'attente, le composer garde le traitement gelé du streaming (precedent E06) : saisie de texte permise, `Entrée` ignorée (le tour détient son `verrou_tour`), emplacement du bouton = « ■ Arrêter » → « Arrêt en cours… » jusqu'à acquit. Le hint honnête « **Le tour attend ton accord — l'envoi reviendra à la décision du bandeau.** » remplace le hint idle le temps de l'attente (le hint gelé dit « Entrée envoie » : le laisser pendant l'attente serait un faux geste). Le bandeau ne duplique pas l'annulation : **un seul contrôle d'annulation, le gelé**.
- **Règle d'or — le partiel ne disparaît jamais** : ce qui était reçu avant l'appel reste à l'écran ; après acquit, état K3a mot pour mot : partiel + ligne FAINT « **Réponse interrompue à ta demande.** » (wording E06 figé, réutilisé tel quel). Le bandeau se retire — l'attente est finie.
- **Sort de l'appel en vol → ledger, pas surface** (AD-14 ; même discipline que le tableau V6) : l'appel suspendu n'a jamais été exécuté (c'est tout l'objet d'AD-13) ; son annulation est tracée au ledger comme les kinds outils (relecture brute `cat` + jq). Pas de chip « approbation annulée », pas de wording surface nouveau.
- **Annuler ≠ refuser** : annuler coupe le tour (K3a) ; refuser envoie une décision au modèle (la boucle continue). L'UI ne confond jamais les deux — deux gestes, deux surfaces distinctes.

### Refus — un état nommé, FAINT pas rouge

**Recommandation unique : la ligne rouge existante (`wording_cause`) ne suffit pas ; l'état « refus utilisateur » est nommé — mais en FAINT.** Le refus n'est pas une erreur : c'est une décision légitime qui a empêché une destruction. Le rouge reste destructif/échec (`DESIGN.md`), et peindre un succès de garde-fou en rouge d'erreur brouillerait le récit du ledger (AD-14 : `refus_utilisateur` est un statut normal, au même titre que `ok`).

| Moment | Contrat surface |
|---|---|
| Clic « Refuser » | État pressé (scale .98, ~60 ms — idioome gelé) ; `RepondreApprobation{session, approbation, decision: false}` émis avec l'id reçu ; **le bandeau se retire immédiatement** — la décision est faite, le geste est confirmé. |
| Juste après | Ligne FAINT nommée dans le fil, verbatim : « **Refus transmis au modèle — l'appel n'a pas été exécuté.** » (figé). Pourquoi une ligne et pas le silence : après un refus, rien ne « se passe » visiblement — l'absence doit être nommée, pas laissé confondre avec un hang (INV-2). Les détails (nom, cible) vivent au ledger (AD-14) et dans le message suivant du modèle ; la surface ne rejoue pas le bandeau. |
| Ensuite | Le tour reprend sous les mêmes bornes : K1 (trois points accent) → K2 — le modèle s'adapte au résultat typé « refusé par l'utilisateur » (AD-13), la boucle continue, annulable comme toujours. Pas de bouton « Réessayer » : il n'y a pas de retry — la boucle a sa sortie (continuer, ou le prochain message de Gilles). |

### Pile Esc et focus clavier — contrats gelés intacts

- **Aucune couche nouvelle dans la pile E03** : le bandeau est un état du panneau chat, pas une `Couche`. `Esc` garde son sens gelé — referme le panneau (décision pendante ; dot pulsé ; réouverture = bandeau de retour). Clic backdrop = pareil, ne décide jamais. La pile gelée n'est pas rouverte.
- **Aucune mémoire musculaire destructrice** : aucun raccourci global ne mène à « Approuver » (pas de `Entrée` par défaut, pas de hotkey) — le côté destructeur n'a aucun chemin accidentel (`DESIGN.md` : « pas d'action destructive au clic nu »). `Entrée` n'active que le bouton focusé (idioome natif).
- **Focus** : à l'apparition du bandeau, le focus ne se pose **pas** automatiquement sur un bouton de décision (la décision doit être un geste délibéré — ni « Approuver » ni « Refuser » par défaut) ; les deux boutons sont atteignables au `Tab` avec focus ring accent 2 px + pressé scale .98 (idiomes gelés). Le composer garde son comportement gelé pendant l'attente (section annulation).
- **Pas d'ARIA/lecteur d'écran en P4** (règle du repo : accessibilité formelle opt-in) — même posture que le reste de ce contrat.

**Mécanique au build (Amelia)** : `chat::appliquer` consomme `ApprobationRequise` (la garde `_ => {}` est additive et testée — AD-14) ; le bandeau rend le payload verbatim ; les deux boutons dispatchent `RepondreApprobation{session, approbation, decision}`. L'observable est le contrat : où vit le bandeau, quoi au `Esc`, quels wordings, quelles preuves.

**Verdict V8 — approbation destructrice** : bandeau du panneau chat entre fil et composer (ni bulle, ni modal, pas de couche nouvelle) ; « Approuver l'écrasement »/« Approuver la mise à jour » + « Refuser » ; attente statique honnête (dot pulsé = preuve, pas de minuteur) ; « ■ Arrêter » gelé = annulation (règle d'or, K3a mot pour mot) ; refus = ligne FAINT nommée, pas rouge ; pile Esc et clavier gelés intacts. **[ADOPTED] — Gilles 2026-12-22 (« Oui, je valide ») — marqueur resynchronisé ici à l'adoption déjà consignée au tableau, aucun changement de fond.**

Captures : [mockups/captures/approbation-attente.png](mockups/captures/approbation-attente.png) (attente — `write_artifact` écrasant un fichier existant), [mockups/captures/approbation-update-state.png](mockups/captures/approbation-update-state.png) (branche `update_state`), [mockups/captures/approbation-refus.png](mockups/captures/approbation-refus.png) (refus → ligne nommée FAINT + K1).

## Sessions vivantes à N — badge et astuce comptés

Handle court : **compte Sessions**. Exige : `E09-REQ-09` (existant, raffiné E09). Addendum **V9** (2026-12-22) : contracte le badge + l'astuce de l'entrée « Sessions » du rail sous N sessions vivantes. Décision Gilles (option B, 2026-12-22) : le boolean figé E06 (« au moins une vivante », sans chiffre) cède la place à un comptage honnête des sessions vivantes. Cet addendum contracte le microcopy et le rendu. Verdict [ADOPTED] Gilles le 2026-12-22 (« Ok, alors je valide ») : Sofia replie le wording figé dans `E09-REQ-09` + la story S2 (critères/verify) — ce run n'écrit rien hors de son dossier.

**Ce que le code vivant montre aujourd'hui (`rail.rs`, lecture seule)** : boolean `EtatSessions.vivante: Option<String>` ; dot rail pulsé accent ⇔ `vivante.is_some()`, sinon FAINT statique ; `astuce_sessions(vivante: bool)` = « Sessions · session en cours — suivie dans le ledger » / « Sessions · aucune session en cours ». E09 généralise `EtatSessions` à N clés (AD-18) — cette section fixe ce qu'on affiche sous N. Rien n'est rouvert : V1…V8 [ADOPTED], vocabulaire des dots par ligne E06, géométrie spine v2, barre de statut 26 px.

### Où vit le chiffre — l'astuce, pas l'icône

**Recommandation unique : le chiffre vit dans l'astuce au survol (tooltip custom) seulement ; le badge reste le dot gelé — aucun nombre sur l'icône.**

| Option | Pourquoi rejetée |
|---|---|
| Nombre/badge sur l'icône Sessions | Rouvre la géométrie gelée du spine v2 (« dot live sur Sessions ») : un nombre exige une pilule plus large que le dot 6 px — zone nouvelle au rail, collision avec la pastille active sous l'icône ; il casserait le vocabulaire des dots (dot = preuve, jamais compteur) et exigerait une taille/token absents de `DESIGN.md`. |
| **Astuce comptée (tooltip)** | **Retenue** — le tooltip est déjà le slot texte dynamique de Sessions (`astuce_sessions`) ; géométrie gelée (popup +12 px à droite de l'icône, 150 ms, idiome P1), la voix y tient, la largeur s'adapte à la phrase. |

| Règle | Contrat |
|---|---|
| Badge (dot) — inchangé | Pulsé accent ⇔ au moins une session vivante (handle moteur ouverte), FAINT statique ⇔ zéro. Sémantique du pulse préservée : le pulse veut dire « il y a une preuve de vie », pas une intensité ∝ N (cycle 1,6 s gelé, `DESIGN.md` status-presence-dot.work). Le comptage n'ajoute aucun état de dot, aucune couleur. |
| Source unique (REQ-09) | Dot rail, astuce et dots par ligne du panneau lisent le **même** état — `EtatSessions` en clés par handle (E09-REQ-07). Le compte ne dénombre pas les lignes visibles, il dénombre les **handles ouverts du gestionnaire** : l'astuce n'est pas un deuxième compteur, c'est le même état rendu en phrase. Jamais en déviation du panneau. |
| Population comptée (INV-2) | Le compte ne dénombre que les sessions à handle moteur ouverte — les vivantes. Les lignes `terminée` (vert) et `non clôturée` (FAINT) existent sans être vivantes : jamais comptées. Un « 3 » est prouvé par trois handles ouverts, rien de plus — pas de faux vert. |
| Forme du nombre | Tel quel, jamais bridé ; séparateur de milliers identique au reste de l'app (idiome `miles` : « 1 024 ») — le N réel de P4 reste petit (démo concurrence 2–3 ; aucune borne numérique contractée, assumption E09). |

### Wording figé — une seule formule f(N), aucun état boolean

Voix = E06 : français chaud, dit le fait → dit où vit la preuve. Le wording N=0 gelé est réutilisé mot pour mot (compter n'ajoute rien à l'absence) ; N≥1 affiche toujours le chiffre — aucun état où le boolean revient.

| N | Badge rail (gelé) | Astuce rail (figée par ce contrat) |
|---|---|---|
| **0** | FAINT statique | « **Sessions · aucune session en cours** » (E06 mot pour mot) |
| **1** | accent pulsé | « **Sessions · 1 session en cours** » |
| **≥ 2** | accent pulsé | « **Sessions · {N} sessions en cours** » |

- N=0 : pas de chiffre « 0 » — « aucune » est le zéro honnête en français ; le panneau garde son wording vide « Aucune session pour l'instant — ouvre-en une avec « ＋ Nouvelle conversation ». » inchangé (E06 Q2). L'astuce nomme l'absence, le panneau nomme le geste.
- N=1 : la phrase gelée sans sa queue — singulier préservé.
- N≥2 : pluriel simple.
- **Queue « suivie dans le ledger » retirée au rail (2026-12-22, remarque Gilles)** : le « où vit la preuve » est une information de **panneau** — elle vit dans le sous-titre de ligne vivante « Session en cours · suivie dans le ledger » (E06, inchangé) et dans la relecture du ledger à l'ouverture. Au rail, le survol nomme l'entrée et son état, pas l'archivage ; une queue multipliée par N n'était que du bruit, et elle cassait la cohérence avec le N=0 gelé qui n'en a pas. Le fait seul est honnête et complet au rail — la famille n'a plus de queue à aucun N (amende autorisée par l'option B : wording compté = microcopy neuve).

### États en attente et limites

| Moment | Contrat |
|---|---|
| Redémarrage de l'app | Plus de handle moteur → N=0 : dot FAINT + « aucune session en cours » (E06 — les sessions redeviennent relisibles, pas vivantes). |
| Panneau avec seulement des lignes terminée/non clôturée | N=0 malgré un panneau non vide — le compte lit la vivacité, jamais l'existence. Badge FAINT ; les lignes gardent leurs dots vert/FAINT (vocabulaire inchangé). |
| Annulation de la dernière session vivante (`TourAnnule`) | Tant que l'acquit n'arrive pas, le handle reste ouvert → compte inchangé (honnête : le tour tourne encore). Acquit → rescan frais par clé (E08 S2 `predicat_rescan`, E09-REQ-10) → N baisse sur preuve ; dot et astuce basculent sur le **même** événement que le dot de ligne. Jamais de décrément optimiste. |
| Erreur (`TourErreur`) ou fin normale (`TourFini`) | Idem — le handle se ferme sur preuve, le compte suit. Pas de rouge au badge : l'erreur est typée sur la ligne/le panneau (E06), le badge ne parle que de vivacité. |
| N très grand (ex. 47) | Le nombre se rend tel quel — pas de « 9+ », pas de suspension, pas de plafond : un nombre bridé mentirait. Le popup grandit, clamp viewport existant (idiome gelé). |
| Panneau chat ouvert sur la session A, B vivante aussi | Le rail dit la vérité du gestionnaire (N=2), quel que soit le panneau ouvert — l'isolation du chat E09-REQ-12 (aucun événement croisé) ne s'applique pas au rail : il lit `EtatSessions`, pas le panneau ouvert. |
| Approbation pendante (V8 [ADOPTED]) | Le tour suspendu détient son handle → session comptée, pulse préservé. Le comptage hérite de la même preuve ; V8 inchangé. |

**Do / Don't (V9)**

| Do | Don't |
|---|---|
| Compter les handles ouverts — une ligne pulsée = un au compte (INV-2) | Compter les lignes `terminée` (vert) ou `non clôturée` (FAINT) — elles existent, elles ne vivent pas |
| Une seule formule f(N) partagée par dot, astuce et panneau | Un deuxième compteur dans le tooltip — risque de déviation (REQ-09) |
| Faire basculer badge + astuce sur le même événement que les dots de ligne | Décrément optimiste avant acquit/rescan — un compte périmé est un mente |
| « aucune session en cours » à N=0 (gelé) | « 0 session en cours » — un chiffre froid là où un mot honnête existe |
| Nombre tel quel à N grand | « 9+ » ou suspension — un nombre bridé ment (INV-2) |
| Pulse invariant : ≥1 preuve → pulse | Pulse qui varie avec N (intensité ∝ compte) — cycle 1,6 s gelé, le pulse veut dire preuve, pas quantité |
| Dire le fait seul au rail — le « où vit la preuve » appartient au panneau (sous-titre de ligne E06) | Porter au survol du rail une information d'archivage (« suivie dans le ledger ») |

**Mécanique au build (Amelia)** : `astuce_sessions(vivante: bool)` devient `astuce_sessions(n: usize)` — fonction pure, testable dans la glu extraite (AD-19) ; `EtatSessions` porte N clés (E09-REQ-07) ; le dot rail pulse ⇔ n ≥ 1 (le boolean gelé = projection du compte, même source). L'observable est le contrat : quelle phrase à quel N, quoi basculer quand.

**Verdict V9 — badge/astuce comptés** : le chiffre vit dans l'astuce seule (l'icône garde le dot gelé) ; f(0) = « aucune session en cours », f(1) = « 1 session en cours », f(N≥2) = « {N} sessions en cours » ; le compte = handles ouverts seulement = même état que les dots du panneau (source unique, REQ-09) ; pas de plafond, pas de token neuf, pas de géométrie neuve. **[ADOPTED] — Gilles 2026-12-22 (« Ok, alors je valide »).**

Captures : [mockups/captures/sessions-n0.png](mockups/captures/sessions-n0.png) (N=0 — panneau non vide, compte 0, dot FAINT + astuce gelée), [mockups/captures/sessions-n1.png](mockups/captures/sessions-n1.png) (N=1 — singulier compté, ligne terminée hors compte), [mockups/captures/sessions-n3.png](mockups/captures/sessions-n3.png) (N=3 — compte = trois dots pulsés, source unique REQ-09), [mockups/captures/sessions-grand.png](mockups/captures/sessions-grand.png) (N=47 — nombre tel quel, badge seul, pas de plafond).

## Microcopy et voix

Handle court : **voix P4**. Exige : `E10-REQ-01…06`. Français chaud, verbe-first, erreurs qui disent quoi faire — hérité sans changement. Les wordings E06 figés sont réutilisés mot pour mot ; seuls les wordings suivants sont **nouveaux** :

| Situation | Wording (figé par ce contrat) |
|---|---|
| Méta de l'aperçu markdown | « markdown rendu — relu du disque à chaque snapshot vN » |
| Lien vers fichier disparu | « plus rien sur disque dans « {chemin} » — relit à chaque snapshot vN » (mot pour mot, état existant) |
| Lien hors projet | « hors du projet ouvert — pas d'aperçu » |
| Palette sans résultat | « Rien ne correspond — essaie un autre nom. Le catalogue vient du projet ouvert. » |
| Catalogue vide | « Rien sur le disque — le catalogue vient du projet ouvert. » |
| Copie de commande (pied de palette) | « Copié : /{slug} — colle-le dans une conversation » |
| Structure markdown non rendable en fin de fichier | note FAINT existante de troncature conservée ; la queue non rendue reste **telle que lue du disque** (jamais de wording d'erreur : ce n'est pas une panne) |
| Titre du bandeau d'approbation (V8) | « Sortie destructrice — l'agent attend ton accord » |
| Boutons du bandeau (V8) | « Approuver l'écrasement » (`write_artifact` existant) / « Approuver la mise à jour » (`update_state`) / « Approuver » (repli) + « Refuser » |
| Ligne d'honnêteté du bandeau (V8) | « Approuver l'exécute. Refuser le renvoie au modèle — rien ne bouge sans ton geste. » |
| Hint du composer pendant l'attente (V8) | « Le tour attend ton accord — l'envoi reviendra à la décision du bandeau. » |
| Refus nommé (V8) | « Refus transmis au modèle — l'appel n'a pas été exécuté. » (FAINT — jamais rouge : un refus est un succès de garde-fou, pas une erreur) |
| Astuce rail Sessions — N=0 (V9) | « Sessions · aucune session en cours » (E06 mot pour mot) |
| Astuce rail Sessions — N=1 (V9) | « Sessions · 1 session en cours » |
| Astuce rail Sessions — N≥2 (V9) | « Sessions · {N} sessions en cours » |

| Do | Don't |
|---|---|
| « markdown rendu — relu du disque à chaque snapshot vN » | Promettre un rendu parfait : la queue non rendue reste brute, et c'est honnête |
| « Copié : /bmad-agent-po — colle-le dans une conversation » | Faire croire que la palette exécute le skill (le moteur ne parse pas encore) |
| Refus typé pour un lien hors projet | Ouvrir une app externe « pour rendre service » |
| Lien externe en texte accentué sans geste | Lien externe cliquable qui ne fait rien (faux geste) |
| Barre masquée sans `budget_calibre` | Jauge sur un budget provisoire non gravé (quasi-faux, gate AD-6) |
| Bandeau statique + dot pulsé — deux preuves honnêtes, deux rôles (V8) | Bandeau qui pulse : ferait croire que le moteur travaille alors qu'il est suspendu |
| Compte = handles ouverts seulement, même source que les dots du panneau (V9) | Compter des lignes qui existent sans vivre, ou bridler le nombre en « 9+ » |

## Clavier et accessibilité

- Palette : `Ctrl+K` ouvre (anti-doublon), saisie directe au focus, `↑↓` dans les résultats, `Entrée` copie, `Esc` referme le haut de pile — stop focus `ChampPalette` et tests E03 intacts.
- Liens (aperçu et bulles) : **clic souris en P4** ; l'activation clavier des liens dans les bulles et l'aperçu est **différée nommément** (le texte reste sélectionnable et copiable au clavier — le chemin d'un lien est accessible par sélection). Pas d'ARIA/lecteur d'écran en P4 (règle du repo : accessibilité formelle opt-in).
- Scroll : inchangé partout — fil du chat (suivi/en bas, pause au scroll haut), aperçu (bornage PAR FRAME), palette (nouvelle liste : même idiome).
- Focus ring accent 2 px et état pressé scale .98 : idiomes v2 appliqués aux nouvelles cibles cliquables (lignes de résultats, liens rendus) sans exception.
- Bandeau d'approbation (V8) : aucune couche nouvelle dans la pile Esc — `Esc` referme le panneau chat (décision pendante, dot pulsé, réouverture = bandeau de retour) ; aucun raccourci global vers « Approuver » (pas de chemin accidentel vers le destructif) ; `Tab` atteint les deux boutons (focus ring accent 2 px, pressé scale .98) ; `Entrée` n'active que le bouton focusé ; pas d'auto-focus sur un bouton de décision à l'apparition.

## Mockups et références visuelles

Comp d'exploration (technologie de validation seulement — le shipped se construit dans le moteur Rust, règle v2) : [mockups/surfaces-p4.html](mockups/surfaces-p4.html), captures headless Firefox 1520×940 dans [mockups/captures/](mockups/captures/) :

| Capture | État couvert |
|---|---|
| `apercu-markdown.png` | E10-REQ-01 — aperçu Documents en markdown rendu (blocs, code, liens), méta vN |
| `apercu-disparu.png` | E10-REQ-01 / INV-2 — état nommé fichier disparu, mot pour mot |
| `chat-markdown.png` | E10-REQ-02/04 — bulle assistant rendue, bulle utilisateur brute, barre budget 16 % |
| `chat-stream-brut.png` | E10-REQ-02 — stream en cours, queue brute verbatim sous le rendu, caret |
| `palette-reelle.png` | E10-REQ-03 — fuzzy réel, groupes Agents/Skills, ligne sélectionnée |
| `palette-sans-resultat.png` | E10-REQ-03 / INV-2 — état nommé sans résultat |
| `palette-copie.png` | E10-REQ-03 — confirmation « Copié : /slug » au pied |
| `budget-depasse.png` | E10-REQ-04 — barre pleine, 104 % honnête, ligne typée cause locale |
| `watch-preuve.png` | E10-REQ-05 — preuve watch seule : dot pulsé, fraîcheur, Documents vN+1 |
| `approbation-attente.png` | E10-REQ-06 (V8) — attente d'approbation : bandeau `write_artifact` écrasant, dot rail pulsé, composer en traitement streaming |
| `approbation-update-state.png` | E10-REQ-06 (V8) — branche `update_state` : bouton « Approuver la mise à jour » |
| `approbation-refus.png` | E10-REQ-06 (V8) — refus : ligne FAINT nommée + K1 (le modèle reprend la main) |
| `sessions-n0.png` | V9 — N=0 : panneau non vide (terminée + non clôturée), compte 0, dot FAINT + astuce gelée |
| `sessions-n1.png` | V9 — N=1 : « 1 session en cours », ligne terminée hors compte |
| `sessions-n3.png` | V9 — N=3 : compte = trois dots pulsés, source unique REQ-09 |
| `sessions-grand.png` | V9 — N=47 : nombre tel quel, pas de plafond (badge seul) |

**Finding comp, daté 2026-12-22 (addendum V8)** : `.rdot.pulse` n'avait aucune règle de fond — le dot rail Sessions ne se rendait dans **aucune** capture, y compris `watch-preuve.png` (V6, adopté — sa preuve « dot pulsé » n'était portée que par la barre de statut). Règle ajoutée (miroir de `.sdot.pulse`), captures V8 générées avec le dot visible, et `watch-preuve.png` regénéré pour être conforme à sa propre description. Aucun contrat touché — défaut de technologie d'exploration uniquement (règle v2).

**Finding comp, daté 2026-12-22 (addendum V9)** : `.rdot` **sans** pulsation n'avait aucune règle de fond non plus (même famille que le finding V8) — FAINT par défaut ajouté, miroir du `circle_filled(FAINT)` du rail vivant ; les captures V9 rendent le dot FAINT visible à N=0 et pulsé accent à N≥1 (vérifié au pixel). Aucun contrat touché — défaut de technologie d'exploration uniquement (règle v2).

Références : contrat E06 ([EXPERIENCE.md](../../../../initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/ux-epic-chat-natif/EXPERIENCE.md)) pour la géométrie chat et les états ; comp v1 `chat.png` pour l'ambiance bulles ; captures du spike budget pour la caption réelle.

## Impacts système et différé

- **Aucun nouveau token** : tout est servi par `DESIGN.md` (progress fill dégradé existant, `accent-soft`, `bg-dark` pour le code, ramp typo) ; le bandeau d'approbation V8 n'y échappe pas (`panel-2-dark` + liseré `line-dark` en idioome bulle, `button-primary` pour le geste qui agit) ; le badge/astuce V9 non plus (popup existant idiome P1, dot au vocabulaire gelé — le comptage est une projection de `EtatSessions`, pas un état neuf).
- **Repli V9 après verdict [ADOPTED]** : Sofia replie le wording figé dans `E09-REQ-09` + la story S2 (critères/verify) — ce run n'écrit rien hors de son dossier, ni les fichiers E09/E10.
- **Ajouts proposés au spine v2** (à replier par le propriétaire du spine à l'adoption — **ce run n'écrit rien hors de son dossier**) :
  1. Ligne IA « Documents » : préciser « aperçu markdown rendu depuis P4 — contrat [epic E10](../epic-surfaces-p4.md) » ;
  2. Ligne IA « Command palette Ctrl+K » : conserver le wording gelé, ajouter le pointeur vers la sortie exacte `/{slug}` de ce contrat ;
  3. Section courte « Preview markdown et budget (P4 — contrat E10) » pointant ce fichier, même idiome que la section chat E06.
- **Différé au-delà de l'epic (nommé)** : ouverture de liens externes (P5, outillage gategardé) ; activation clavier des liens rendus ; chips d'activité d'outils dans le chat (P5, critères de promotion ci-dessus) ; parseur de commandes slash dans le chat (hors P4 — la commande copiée est une référence) ; tables markdown larges au-delà de la largeur du panneau (rendu colonnes simples sinon brut) ; généralisation de l'approbation aux sessions multiples et à l'annulation croisée (E09 — le contrat V8 est mono-session par construction).

## Verdicts pour Gilles

Chaque décision de ce contrat est marquée pour arbitrage ; le run ne devient compagnon d'E10 qu'après [ADOPTED].

| # | Décision (handle) | Recommandation de Sally | Verdict |
|---|---|---|---|
| V1 | Périmètre preview markdown (E10-REQ-01) | `.md`/`.markdown` sous `_bmad-output/`, même panneau, même cache/vN | [ADOPTED] — Gilles 2026-12-22 |
| V2 | Liens réels (E10-REQ-01) | Fichiers → preview dans l'app ; hors projet → refus typé ; externes → texte sans geste | [ADOPTED] — Gilles 2026-12-22 |
| V3 | Bulles chat (E10-REQ-02) | Assistant rendu / utilisateur brut / queue brute au stream ; règle d'or et composer intacts | [ADOPTED] — Gilles 2026-12-22 |
| V4 | Sortie d'`Enter` palette (E10-REQ-03) | Copie `/slug` + confirmation pied de palette ; aucune exécution en P4 | [ADOPTED] — Gilles 2026-12-22 |
| V5 | Barre de budget (E10-REQ-04) | 3 px sous l'en-tête chat ; un seul nombre honnête ; masquée sans budget ; pleine sans nouvelle couleur | [ADOPTED] — Gilles 2026-12-22 |
| V6 | Arbitrage activité outils (E10-REQ-05) | **Watch seul en P4** ; chips = slice différé nommé P5 ; enjeu produit monté en OQ4 | [ADOPTED] — Gilles 2026-12-22 |
| V7 | Compagnon + ajouts spine | Ce contrat devient compagnon d'E10 au [ADOPTED] ; les 3 ajouts spine sont proposés, pas appliqués | [ADOPTED] — Gilles 2026-12-22 |
| V8 | Approbation destructrice — surface du geste (E10-REQ-06 proposé, AD-13) | Bandeau entre fil et composer (ni bulle, ni modal, pas de couche nouvelle) ; « Approuver l'écrasement »/« Approuver la mise à jour » + « Refuser » ; attente statique honnête (dot pulsé = preuve, pas de minuteur) ; « ■ Arrêter » gelé = annulation (règle d'or, K3a mot pour mot) ; refus = ligne FAINT nommée, pas rouge ; pile Esc et clavier gelés intacts | **[ADOPTED] — Gilles 2026-12-22** |
| V9 | Badge/astuce comptés — rail Sessions sous N (E09-REQ-09, option B Gilles) | Le chiffre vit dans l'astuce seule (l'icône garde le dot gelé) ; f(0) = « aucune session en cours », f(1) = « 1 session en cours », f(N≥2) = « {N} sessions en cours » ; compte = handles ouverts seulement = même état que les dots du panneau (source unique, REQ-09) ; pas de plafond, pas de token/géométrie neufs | **[ADOPTED] — Gilles 2026-12-22** |

## Open questions

| Question | Décide qui | Bloquant ? |
|---|---|---|
| Verdicts V1…V7 — **[ADOPTED] Gilles 2026-12-22** (« Je valide ») ; IDs `E10-REQ-01…05` repliables au raffinage d'E10 | Gilles | **Tranché** |
| Que devient la commande copiée tant que le moteur ne la parse pas (V4) — la référence `/slug` suffit-elle en P4, ou faut-il la pré-remplir au lieu de la copier ? | Gilles (+ Winston si parseur) | Non — le contrat gelé dit « copie », ce run le respecte |
| Placement du slice différé « chips d'activité d'outils » (P5) et de l'activation clavier des liens | Sofia | Non |
| Seams de stories pour E10 (proposition non lieuse : S1 = preview + bulles (lane `documents_view.rs` + corps `chat.rs`), S2 = palette + budget (lane `rail.rs` + en-tête `chat.rs`), E10-REQ-05 = zéro code, preuve par revue visuelle) | Sofia | Non |
| Enjeu produit : accepter le silence du chat pendant une exécution d'outils en P4 (V6) — le dot + la fraîcheur + Documents suffisent-ils au « projet vivant » ressenti ? → **accepté (« Je valide », 2026-12-22)** | Gilles | **Tranché** — watch seul tient |
| Surface du bouton d'approbation destructrice (`ApprobationRequise` — AD-13 [ADOPTED]) : **addendum V8 livré 2026-12-22** — section ancrable « Approbation destructrice — surface du geste » + 3 captures au comp ; `E10-REQ-06` proposé | Gilles — [ADOPTED] 2026-12-22 (« Oui, je valide ») | Oui pour la story E08 « sortie destructrice » — pas pour le reste d'E10 |
| Wording de l'astuce/badge du rail sous N sessions vivantes : **addendum V9 livré 2026-12-22** — option B (wording compté) tranchée par Gilles ; section ancrable « Sessions vivantes à N » + 4 captures au comp ; repli `E09-REQ-09` + story S2 après verdict | Gilles — [ADOPTED] 2026-12-22 (« Ok, alors je valide ») | Tranché — contrat livré avant le build d'E09 S2 |