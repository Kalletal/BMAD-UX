---
name: "BMAStudio — contrat UX des surfaces P4 (epic E10 epic-surfaces-p4)"
template: ux-epic
status: final — verdicts V1…V7 [ADOPTED] Gilles le 2026-12-22 (« Je valide ») ; compagnon d'E10 ; V8 (surface bouton d'approbation destructrice) en attente d'addendum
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
  - ../../../../initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/ux-epic-chat-natif/EXPERIENCE.md  # contrat E06 — règle d'or, géométrie chat, gate « · X % du contexte », barre de budget différée P4
  - ../../../../../../backlog/spike-chiffrage-budgets-contexte.md                                        # budget_calibre = 16384 calibré (AD-6), caption prouvée en app réelle
mockups: [mockups/surfaces-p4.html, mockups/captures/]
---

# Contrat UX — surfaces P4 (epic E10)

Contrat écran/état/microcopy des trois surfaces P4 : preview markdown cliquable, palette Ctrl+K sur données réelles, budget affiché — plus l'arbitrage « activité des outils dans le chat » que E08 a tracé en open question. Hérite de `DESIGN.md` en lecture seule ; ne repose aucune règle globale. Les stories de l'epic E10 s'ancrent sur les sections `##` ci-dessous ; les IDs `E10-REQ-01…05` sont déclarés ici ; Sofia les repliera dans le fichier epic au raffinage, après verdict [ADOPTED] de Gilles.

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

Aucune surface nouvelle au sens IA — trois surfaces existantes passent sur données réelles, plus une surface qui **reste** où elle est (l'arbitrage E10-REQ-05).

| Surface | Reached from | Purpose this epic adds | Covers REQ |
|---|---|---|---|
| Documents — aperçu en place | Rail Documents → fichier `.md`/`.markdown` | Markdown rendu au lieu du texte brut ; liens réels cliquables | E10-REQ-01 |
| Panneau chat — bulles | Rail Sessions → conversation | Réponses assistant rendues en markdown (messages utilisateur bruts) ; liens cliquables | E10-REQ-02 |
| Palette Ctrl+K | Global (raccourci toujours visible barre de statut) | Fuzzy sur skills/agents réels du snapshot watch ; `Enter` copie la commande | E10-REQ-03 |
| Panneau chat — en-tête | Comme E06 | Barre de budget 3 px + caption existante débloquée | E10-REQ-04 |
| Preuve d'exécution (barre de statut, Documents, dot Sessions) | Comme E03/E06 | **Rien n'ajoute** — l'activité des outils reste prouvée par le watch en P4 | E10-REQ-05 |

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

## Microcopy et voix

Handle court : **voix P4**. Exige : `E10-REQ-01…05`. Français chaud, verbe-first, erreurs qui disent quoi faire — hérité sans changement. Les wordings E06 figés sont réutilisés mot pour mot ; seuls les wordings suivants sont **nouveaux** :

| Situation | Wording (figé par ce contrat) |
|---|---|
| Méta de l'aperçu markdown | « markdown rendu — relu du disque à chaque snapshot vN » |
| Lien vers fichier disparu | « plus rien sur disque dans « {chemin} » — relit à chaque snapshot vN » (mot pour mot, état existant) |
| Lien hors projet | « hors du projet ouvert — pas d'aperçu » |
| Palette sans résultat | « Rien ne correspond — essaie un autre nom. Le catalogue vient du projet ouvert. » |
| Catalogue vide | « Rien sur le disque — le catalogue vient du projet ouvert. » |
| Copie de commande (pied de palette) | « Copié : /{slug} — colle-le dans une conversation » |
| Structure markdown non rendable en fin de fichier | note FAINT existante de troncature conservée ; la queue non rendue reste **telle que lue du disque** (jamais de wording d'erreur : ce n'est pas une panne) |

| Do | Don't |
|---|---|
| « markdown rendu — relu du disque à chaque snapshot vN » | Promettre un rendu parfait : la queue non rendue reste brute, et c'est honnête |
| « Copié : /bmad-agent-po — colle-le dans une conversation » | Faire croire que la palette exécute le skill (le moteur ne parse pas encore) |
| Refus typé pour un lien hors projet | Ouvrir une app externe « pour rendre service » |
| Lien externe en texte accentué sans geste | Lien externe cliquable qui ne fait rien (faux geste) |
| Barre masquée sans `budget_calibre` | Jauge sur un budget provisoire non gravé (quasi-faux, gate AD-6) |

## Clavier et accessibilité

- Palette : `Ctrl+K` ouvre (anti-doublon), saisie directe au focus, `↑↓` dans les résultats, `Entrée` copie, `Esc` referme le haut de pile — stop focus `ChampPalette` et tests E03 intacts.
- Liens (aperçu et bulles) : **clic souris en P4** ; l'activation clavier des liens dans les bulles et l'aperçu est **différée nommément** (le texte reste sélectionnable et copiable au clavier — le chemin d'un lien est accessible par sélection). Pas d'ARIA/lecteur d'écran en P4 (règle du repo : accessibilité formelle opt-in).
- Scroll : inchangé partout — fil du chat (suivi/en bas, pause au scroll haut), aperçu (bornage PAR FRAME), palette (nouvelle liste : même idiome).
- Focus ring accent 2 px et état pressé scale .98 : idiomes v2 appliqués aux nouvelles cibles cliquables (lignes de résultats, liens rendus) sans exception.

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

Références : contrat E06 ([EXPERIENCE.md](../../../../initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/ux-epic-chat-natif/EXPERIENCE.md)) pour la géométrie chat et les états ; comp v1 `chat.png` pour l'ambiance bulles ; captures du spike budget pour la caption réelle.

## Impacts système et différé

- **Aucun nouveau token** : tout est servi par `DESIGN.md` (progress fill dégradé existant, `accent-soft`, `bg-dark` pour le code, ramp typo).
- **Ajouts proposés au spine v2** (à replier par le propriétaire du spine à l'adoption — **ce run n'écrit rien hors de son dossier**) :
  1. Ligne IA « Documents » : préciser « aperçu markdown rendu depuis P4 — contrat [epic E10](../epic-surfaces-p4.md) » ;
  2. Ligne IA « Command palette Ctrl+K » : conserver le wording gelé, ajouter le pointeur vers la sortie exacte `/{slug}` de ce contrat ;
  3. Section courte « Preview markdown et budget (P4 — contrat E10) » pointant ce fichier, même idiome que la section chat E06.
- **Différé au-delà de l'epic (nommé)** : ouverture de liens externes (P5, outillage gategardé) ; activation clavier des liens rendus ; chips d'activité d'outils dans le chat (P5, critères de promotion ci-dessus) ; parseur de commandes slash dans le chat (hors P4 — la commande copiée est une référence) ; tables markdown larges au-delà de la largeur du panneau (rendu colonnes simples sinon brut).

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

## Open questions

| Question | Décide qui | Bloquant ? |
|---|---|---|
| Verdicts V1…V7 — **[ADOPTED] Gilles 2026-12-22** (« Je valide ») ; IDs `E10-REQ-01…05` repliables au raffinage d'E10 | Gilles | **Tranché** |
| Que devient la commande copiée tant que le moteur ne la parse pas (V4) — la référence `/slug` suffit-elle en P4, ou faut-il la pré-remplir au lieu de la copier ? | Gilles (+ Winston si parseur) | Non — le contrat gelé dit « copie », ce run le respecte |
| Placement du slice différé « chips d'activité d'outils » (P5) et de l'activation clavier des liens | Sofia | Non |
| Seams de stories pour E10 (proposition non lieuse : S1 = preview + bulles (lane `documents_view.rs` + corps `chat.rs`), S2 = palette + budget (lane `rail.rs` + en-tête `chat.rs`), E10-REQ-05 = zéro code, preuve par revue visuelle) | Sofia | Non |
| Enjeu produit : accepter le silence du chat pendant une exécution d'outils en P4 (V6) — le dot + la fraîcheur + Documents suffisent-ils au « projet vivant » ressenti ? → **accepté (« Je valide », 2026-12-22)** | Gilles | **Tranché** — watch seul tient |
| Surface du bouton d'approbation destructrice (`ApprobationRequise` moteur — AD-13 [ADOPTED] côté Winston) : gap constaté à l'adoption, ce contrat ne la couvre pas — addendum V8 à venir | Sally (addendum V8, en attente de lancement) | Oui pour la story E08 « sortie destructrice » — pas pour le reste d'E10 |