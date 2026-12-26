---
title: 'Onglet Serveurs MCP : cartes, chips cochables, ajout inline et retrait derrière confirmation'
type: feature
ticket: '2'
created: '2026-12-26'
status: ready-for-dev
baseline_revision: 'ce8f83ee39f4da13c9cadbcb742f7fa93b05bb4b'
route: full
route_source: auto
risk: medium
review: thorough
review_source: pinned
lenses_ran: []
review_loop_iteration: 0
context:
  - bmad-ui/src/reglages.rs
  - bmad-ui/src/main.rs
  - bmad-ui/src/chat.rs
  - bmad-ui/src/pont.rs
  - bmad-ui/src/rail.rs
  - bmad-engine/src/lib.rs
  - bmad-engine/src/mcp.rs
  - bmad-core/src/mcp.rs
  - _bmad-output/prototypes/bmad-studio-native/mcp-settings-spec.md
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-gated-externals/tickets/epic-mcp-stdio/decision-record-externals-p5/decision-record-externals-p5.md
  - _bmad-output/prototypes/bmad-studio-native/mockups/dashboard-native.html
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E12-REQ-01, E12-REQ-02, E12-REQ-03, E12-REQ-05 · INV-1, INV-2

**Problem:** L'onglet « Serveurs MCP » de Réglages est un état vide honnête (« à venir ») pendant
que S1 a livré l'API moteur (commandes Explorer/Tester/Ajouter/Retirer, événements push
`ServeurMcpEtat`, miroir `ConfigurerMcp`) — aucun consommateur UI. Les cartes, chips cochables,
ajout inline et retrait derrière confirmation du spec GELÉ ne existent pas ; de plus l'inventaire
découvert n'atteint l'UI que sous forme de NOMBRE (`Connecte { outils: usize }`) — d'où la décision
Q1 ci-dessous.

**Approach:** L'UI POSSÈDE la config (AD-18/C-2) : le parser/sérialiseur plat de `reglages.rs`
s'étend d'entrées serveur (une ligne par serveur), les événements push sont consommés en état pur
(zéro polling) pour dot/pill des cartes, chaque édition miroite l'état COMPLET via
`ConfigurerMcp`, et le formulaire inline d'ajout (test immédiat), le test manuel, les chips
(coché = exposé, décoché barré) et la confirmation de retrait sont posés au comp approuvé
`regmcp`. Le contact moteur se limite à la variante additive `ServeurMcpOutils` (décision Q1).

**Décision Q1 — canal d'inventaire (Gilles, 2026-12-26, option A) :** variante engine ADDITIVE
`EngineEvent::ServeurMcpOutils { serveur: String, outils: Vec<OutilDecouvert> }` poussée après
chaque sonde réussie des gestes Ajouter/Tester/Explorer (payload = cache rafraîchi) ;
consommateurs existants indifférents par construction (AD-14, garde `_ => {}`) ; l'UI reste seul
writer de la config. Options écartées : B (commande requête + réponse miroir — plus de surface)
et C (fichier d'inventaire relu à la place — hors contrat de trace gelé, dérive du push).

## Boundaries & Constraints

**Always:**
- INV-1 — gestes explicites seulement : ajout/test/retrait sont les gestes de Gilles ; CHAQUE
  affichage de l'onglet déclenche listing local + sondes (`ExplorerServeursMcp`), rien d'autre ;
  zéro spawn au lancement de l'app (boot = miroir `ConfigurerMcp` seul) ; aucune installation de
  paquets depuis l'app (le formulaire ne collecte que nom + commande).
- INV-2 — les états disent la vérité : dot = verdict de la DERNIÈRE sonde dans le langage de
  l'inférence (« Connecté » / « Injoignable — vérifie la commande » / pulsé « SondeEnCours »,
  FAINT « Jamais testé » si jamais sondé) ; pill Actif/Inactif = état réel du processus (sonde
  terminée → Inactif honnête, le dot garde le verdict) ; chips = ce qui est exposé ; zéro polling,
  zéro état deviné — uniquement des événements poussés.
- AD-18/C-2 — l'UI possède la config, le moteur ne la lit ni ne l'écrit jamais ; CHAQUE édition
  (chips, ajout, retrait, switch web) renvoie `ConfigurerMcp` portant l'état MCP + recherche web
  COMPLET (discipline identité AD-21, idiomme `cle_config`/`Configurer`).
- AD-14 — variants/champs additifs seulement ; `chat::appliquer` et consommateurs existants
  ignorent les variants inconnus (garde `_ => {}` — vérifiée chat.rs L511) ; les tests S1 restent
  verts sans modification.
- Le spec GELÉ `mcp-settings-spec.md` prime : « ce qui est DEFINI » repris (cartes nom/commande/
  dot/pill, détection au premier affichage, chips cochables jamais tout-en-um, persistance du
  défaut, ajout inline avec test immédiat, retrait derrière confirmation) ; peinture au comp
  `regmcp` + tokens existants (`main.rs` L74-96).
- La commande saisie est envoyée TELLE QUE SAISIE — la tokenisation (shell-words, `~` initial seul)
  vit côté moteur/core, jamais un shell (`sh -c` interdit).

**Never:**
- Pas de marketplace, pas d'install de paquets, pas de granularité outil-par-agent, pas de journal
  d'appels (spec gelé — hors périmètre DEFINI clos).
- Pas de logique moteur (S1) : le contact engine se limite à la variante additive `ServeurMcpOutils`
  (décision Q1) et à son push après les sondes réussies ; aucun comportement S1 modifié (sondes,
  cycle de vie, taint, refs session).
- Pas d'écran/page dédié ni de nouvelle surface d'approbation (onglet dans la fenêtre flottante
  uniquement ; AD-22 point 4 — le bandeau V8 reste la surface des appels d'outils, pas d'ici).
- E13 hors périmètre : `url_searxng` persisté + porté par `ConfigurerMcp`, mais AUCUN champ URL ni
  déclenchement réseau ici ; le client SearXNG appartient à `epic-recherche-web`.
- Pas d'application rétroactive : les chips éditées pendant une session vivent s'appliquent au
  PROCHAIN appel interne (mécanisme S1) — l'UI n'en émule rien ; pas de surface v1 pour l'override
  ponctuel au lancement (`OuvrirSession.selection_mcp`, note AD-22 laissée à Gilles).
- Les knobs existants (Serveur d'inférence, compactage V10) restent inchangés — sélection par clic,
  clamp silencieux, zéro champ texte libre ajouté hors formulaire gelé ; le system prompt n'est pas
  modifié ; les autres onglets ne régressent pas.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| E12-REQ-01 | Ajout inline réussi | Nom + commande stdio non vides, serveur joignable | `AjouterServeurMcp` (commande telle que saisie) + entrée config ; sonde immédiate (dot pulsé) → carte créée avec TOUS les outils découverts cochés par défaut (cache + coches persistés) | Sonde échouée → dot rouge « Injoignable — vérifie la commande » + cause citée ; carte CONSERVÉE (configurée) ; champ vide → bouton Connecter désactivé, ZÉRO commande émise |
| E12-REQ-01 | Inventaire poussé (décision Q1) | Sonde réussie (Ajouter/Tester/Explorer) | `ServeurMcpOutils { serveur, outils }` poussé avec le cache rafraîchi ; l'UI écrit le cache en config + coches = tous les noms si ajout en attente | Serveur absent de la config → poussée ignorée (retrait gagne) ; consommateurs existants indifférents (`_ => {}`, AD-14) |
| E12-REQ-02 | Premier affichage de l'onglet | Clic sur l'onglet « Serveurs MCP » | `ExplorerServeursMcp` → états poussés par serveur (listing sans spawn puis sondes bornées) | Zéro serveur configuré → ZÉRO spawn, ZÉRO état poussé ; serveur jamais sondé → FAINT « Jamais testé » (jamais de faux vert) |
| E12-REQ-03 | Chips cochables | Clic sur une chip | Coché = accent + ✓ (exposé à la session) ; décoché = barré FAINT ; miroir `ConfigurerMcp` état COMPLET à chaque édition | Serveur en collision de nommage → chips BARRÉES + désactivées avec le message moteur (jamais d'ombre silencieuse) ; désélection en plein tour = refus `outil_non_selectionne` typé côté moteur (S1), pas de silence |
| E12-REQ-05 | Retrait d'un serveur | Clic « Retirer » sur la carte | Confirmation EXPLICITE en ligne dans la carte (« Retirer « X » ? [Confirmer] [Annuler] ») — jamais destructif au clic nu | Confirmer → `RetirerServeurMcp` + entrée retirée de la config (réécrite par l'UI) ; Annuler → RIEN ; processus vivant tué tracé `stop{raison:"retrait"}` (moteur) |
| INV-2 | États push successifs | `ServeurMcpEtat` SondeEnCours/Connecte/Injoignable/Actif/Arrete/Collision | Dot = verdict de sonde ; pill = processus réel (Actif seulement sur `Actif { pid }` — sonde terminée → Inactif honnête) | Variantes inconnues ignorées (`_ => {}`, AD-14) ; état poussé pour un serveur absent de la config → ignoré (retrait gagne) |
| INV-3 | Persistance / redémarrage | Config avec serveurs rechargée au boot | Cartes reconstruites du cache (coches + découverts), ZÉRO spawn jusqu'à geste | Ligne `mcp_serveur` JSON corrompu → ligne sautée, jamais de panique ni d'écrasage silencieux des autres entrées |
| AD-21 | Miroir à chaque édition | Chip/add/retrait/switch web édités | `cle_config_mcp` diverge → `ConfigurerMcp` complet (serveurs + recherche_web + url_searxng) renvoyé | Écriture disque bloquée → le miroir suit l'état EN MÉMOIRE (idiome E06 existant) |
| Régression | Onglets voisins + chat | Réglages Serveur d'inférence, compactage V10, fil de chat | Intacts ; `chat::appliquer` inchangé ; suite existante verte | — |

</frozen-after-approval>

## Code Map

- `bmad-ui/src/reglages.rs` (1835 l.) — LA surface : `EtatReglages` (champs persistés + transitoires
  mélangés — précédent `voir_mcp`/`timeout_brut` : JAMAIS sérialisés) ; `parser`/`serialiser` plats
  (L234-283/L192-231, `split_once('=')`, défensif par ligne) à étendre ; `Gestes` (L~455) +
  `peindre_panneau` (L~470) — le corps MCP (`peindre_corps_mcp_vide` L~1740) est REMPLACÉ par le
  vrai onglet. Idiomes à RÉUTILISER : `boite_champ`/`champ_texte` (conteneur SOFT+LINE rayon 8),
  `peindre_dot_busy` (pulsation phase-mur), `peindre_label_statut` (dot+label+subline),
  `peindre_boite_echec` (boîte rouge translucide DÉRIVÉE du token RED), `peindre_face_select`,
  switch 54×29, `galley`/`galley_wrap` ; tokens `super::{TEXT,MUTED,FAINT,ACCENT,GREEN,RED,PANEL,
  P2,SOFT,LINE}` (main.rs L74-96). `est_defaut()` (test) ignore les champs transitoires.
- `bmad-ui/src/main.rs` — `App::new` (L620-645) : boot `Configurer` + `Souscrire` — `ConfigurerMcp`
  miroir s'y ajoute ; `cle_config` (L675) + bloc édition→`Configurer` (L953-968) : idiomme dupliqué
  pour MCP (`cle_config_mcp` + `mcp_envoyee`) ; pompage `pont::pomper_evenements` (L815-827) —
  call site d'`EtatPompage` à étendre ; dispatch gestes (L1180-1300) — nouveaux gestes MCP traduits
  en `engine_tx`. Déstructuration `let Self { … } = self` (reborrow explicite, commentaire L1237).
- `bmad-ui/src/pont.rs` — `EtatPompage` (L124-134) + `pomper_evenements` (L147-168) : la glu testée
  (AD-19) gagne un bras MCP appelant la fonction PURE `reglages::appliquer_evt_mcp` ; `tests_pont`
  étendu (règle d'or chat inchangée).
- `bmad-ui/src/rail.rs` — `GestesPile` (L974) + bras `Couche::Reglages` (L1520-1545) : merger les
  nouveaux champs `Gestes` (`gestes.X |= retours.X`). AUCUN changement de signature si l'état MCP
  transitoire vit dans `EtatReglages` (les tests rail construisent `EtatReglages::default()`).
- `bmad-ui/src/chat.rs` — À NE PAS TOUCHER : `appliquer` + garde `_ => {}` (L511) ignore déjà
  `ServeurMcpEtat` (vérifié — non-régression exigée par le ticket).
- `bmad-engine/src/lib.rs` — contrat S1 consommé : `EngineCommand::ConfigurerMcp { serveurs,
  recherche_web, url_searxng }` (L138), `ExplorerServeursMcp`/`TesterServeurMcp`/`AjouterServeurMcp`
  (avec sonde immédiate + `cocher_tout`)/`RetirerServeurMcp` (L145-154) ; handlers L617-700 (sondes
  en tâche séparée, états poussés via `etats_a_pousser`) ; `EngineEvent::ServeurMcpEtat` (L239).
  Si Q1 = A : nouvelle variante additive + push après `sonder` Ok aux trois gestes.
- `bmad-engine/src/mcp.rs` — `EtatServeurMcp` (L220 : SondeEnCours/Connecte{outils}/Injoignable{cause}
  /Actif{pid}/Arrete{raison}/Collision{message}), `VerdictSonde` (L209), `RegistreMcp` :
  `configurer` remplace le miroir ENTIER (disparus → arrêt `retrait`), `ajouter` (entrée vide),
  `cache_outils` + `cocher_tout` APRÈS sonde réussie, `etats_a_pousser` dédupliqué. À CONSOMMER,
  pas modifier (sauf push Q1 = A).
- `bmad-core/src/mcp.rs` — `ServeurMcpMiroir { nom, commande, outils_coches, outils_decouverts }` +
  `OutilDecouvert { nom, description, schema }` : types serde RÉUTILISÉS tels quels comme forme du
  cache config (aller-retour déjà testé) ; `bmad-ui` dépend déjà de bmad-core + bmad-engine +
  serde_json (Cargo.toml).
- Comp approuvé — `mockups/dashboard-native.html?demo=regmcp` (L437-470, CSS L171-190) : `.mcard`
  (P2 + LINE + rayon 11), `.mhead` (dot + nom gras + pill), `.mcmd` (FAINT : commande · stdio ·
  N outils découverts), `.mtools-lbl` (micro « OUTILS EXPOSÉS À LA SESSION EN COURS »),
  `.toolchip` (SOFTACC + liseré accent + ✓) / `.toolchip.off` (transparent, texte délavé,
  BARRÉ), `.maddbtn` (pointillé accent pleine largeur « + Ajouter un serveur MCP… »), `.mform`
  (carte P2 : Nom du serveur + Commande de lancement (stdio) + bouton « Connecter »), panneau
  droit (« À quoi ça sert » + « La sélection est PAR SESSION »), intro colonne gauche (« Chaque
  serveur MCP connecté expose des outils aux sessions. Coche uniquement ceux utile à la session —
  jamais tout-en-un. »).
- Harnais tests moteur S1 — `bmad-engine/tests/integration.rs` (fixture faux serveur stdio Python,
  L4380+) : idiomme si Q1 = A (test du push inventaire).

## Tasks & Acceptance

**Execution:**
- [ ] `bmad-ui/src/reglages.rs` -- config persistée étendue : champs `serveurs:
      Vec<ServeurMcpMiroir>` + `url_searxng: String` ; parser/serializer dans l'idiome plat
      (syntaxe choisie : UNE ligne `mcp_serveur = <JSON ServeurMcpMiroir>` par serveur, accumulée
      dans l'ordre — voir Design Notes) ; tests aller-retour + lignes corrompues/garbage.
- [ ] `bmad-ui/src/reglages.rs` -- état MCP transitoire dans `EtatReglages` (cartes : map
      `serveur → EtatServeurMcp` poussé ; `ajouts_en_cours` ; formulaire ouvert/nom/commande ;
      confirmation retrait `Option<String>`) + fonction PURE `appliquer_evt_mcp` (`ServeurMcpEtat`
      → map ; `ServeurMcpOutils` (Q1=A) → cache écrit + coches=tout si ajout en attente ; serveur
      absent de la config → ignoré) + tests unitaires.
- [ ] `bmad-ui/src/reglages.rs` -- `Gestes` étendus (`explorer_mcp` au clic onglet, `tester:
      Option<String>`, `ajouter: Option<(String, String)>`, `retirer: Option<String>`) + peinture de
      l'onglet MCP au comp regmcp : cartes (dot/pill/nom/commande/subline verdict+cause), chips
      cochables (toggle → `outils_coches`, collision → barrées désactivées), bouton pointillé +
      formulaire inline (Connecter désactivé champ vide), confirmation retrait en ligne, bouton
      Tester par carte ; `peindre_corps_mcp_vide` remplacé ; scrolling colonne gauche (idiome V10).
- [ ] `bmad-ui/src/main.rs` -- boot : envoi `ConfigurerMcp` miroir ; `cle_config_mcp` +
      `mcp_envoyee` + bloc édition→`ConfigurerMcp` (idiome L953-968) ; dispatch des gestes MCP vers
      `engine_tx` (Ajouter : commande + entrée config immédiate + `ajouts_en_cours` ; Retirer :
      `RetirerServeurMcp` + retrait de la config) ; call site `EtatPompage` étendu.
- [ ] `bmad-ui/src/pont.rs` -- bras MCP dans `EtatPompage`/`pomper_evenements` (appel de
      `reglages::appliquer_evt_mcp`, ordre de la file préservé) + tests_pont (règle d'or chat,
      vivacité, rescan : inchangés).
- [ ] `bmad-ui/src/rail.rs` -- merge des nouveaux champs `Gestes` dans le bras Reglages ; tests
      rail existants verts (champs additifs avec Default).
- [ ] `bmad-engine/src/lib.rs` -- variante ADDITIVE `EngineEvent::ServeurMcpOutils { serveur,
      outils: Vec<OutilDecouvert> }` (décision Q1) poussée après chaque `sonder` réussie des gestes
      Ajouter/Tester/Explorer (payload = cache rafraîchi, même point que le push `Connecte` déjà
      testé S1) + test moteur du push ; AUCUN autre changement engine.
- [ ] `bmad-ui/src/reglages.rs` -- tests de glu : identité `cle_config_mcp` (chaque édition — chip,
      ajout, retrait, switch web — fait diverger la clé), `appliquer_evt_mcp` (chaque variant +
      coches-tout au seul geste d'ajout + guards), round-trip persistance serveurs.

**Acceptance Criteria:**
- E12-REQ-01: WHEN un ajout inline nom + commande stdio non vides est confirmé, l'app shall émettre
  `AjouterServeurMcp` avec la commande TELLE QUE SAISIE et créer la carte avec tous les outils
  découverts cochés par défaut, cache + coches persistés en config.
- E12-REQ-01: WHEN un champ du formulaire est vide, l'app shall ne rien émettre (bouton désactivé).
- E12-REQ-02: WHEN l'onglet MCP est affiché, l'app shall émettre `ExplorerServeursMcp` et rendre
  chaque dot avec le verdict de la dernière sonde dans le langage de l'inférence (« Connecté » /
  « Injoignable — vérifie la commande » / pulsé « SondeEnCours »).
- E12-REQ-03: WHEN une chip est basculée, l'app shall miroiter via `ConfigurerMcp` l'état MCP +
  recherche web COMPLET ; les chips décochées shall être barrées ; seuls les cochés sont exposés
  (boucle moteur S1).
- E12-REQ-03: WHEN un serveur est en collision de nommage, l'app shall rendre ses chips barrées et
  désactivées avec le message moteur — jamais d'ombre silencieuse.
- E12-REQ-05: WHEN « Retirer » est cliqué, l'app shall exiger une confirmation explicite avant tout
  geste destructeur ; seul « Confirmer » émet `RetirerServeurMcp` et réécrit la config.
- INV-1: WHEN l'app démarre ou qu'aucun serveur n'est configuré, aucun processus tiers shall naître
  (`serveurs.jsonl` vierge/inexistant) ; seuls ajout/test/exploration sondent.
- INV-2: WHEN une sonde se termine, la pill shall rendre Inactif honnêtement pendant que le dot
  garde le verdict ; AUCUN état n'est deviné (événements poussés seuls, zéro polling).
- E12-REQ-02/persistance: WHEN l'app redémarre, les serveurs configurés shall être reconstruits de
  la config (coches + cache) avec zéro spawn jusqu'à geste.
- Régression: `chat::appliquer` inchangé (variants inconnus ignorés) ; onglets voisins intacts ;
  `cargo test --workspace` vert, zéro warning.

## Implementation Notes

## Plan Change Log

## Review Triage Log

## Design Notes

- **Syntaxe config (laissée au build par AD-22 point 3, non lieuse)** : UNE ligne
  `mcp_serveur = <JSON de ServeurMcpMiroir>` par serveur, dans l'ordre ; le parser accumulateur des
  lignes même-clé (le parser plat existant split sur le PREMIER `=` — un JSON contient des `=`,
  sans ambiguïté). CHOIX motivé : descriptions/schémas contiennent des caractères arbitraires
  (guillemets, `;`, `,`, `=`) — les listes plates délimitées sont fragiles ; le JSON serde fait
  l'aller-retour TEL QUEL des types core déjà testés, et le parser défensif saute une ligne
  corrompue sans écraser les autres. `url_searxng =` : clé scalaire comme les autres.
- **Canal inventaire (décision Q1 — Gilles 2026-12-26, option A)** : variante engine ADDITIVE
  `ServeurMcpOutils { serveur, outils: Vec<OutilDecouvert> }` poussée aux trois points de sonde
  réussie (~10 lignes + 1 test) ; AD-14 est faite pour ça (variants inconnus ignorés — la garde
  `_ => {}` du ticket). Le push est positionné APRÈS `cocher_tout`/push `Connecte` du geste (même
  point que la sémantique déjà testée S1 « Connecte poussé APRÈS cocher_tout ») — l'UI reçoit donc
  l'état ET l'inventaire dans le même drain de frame.
- **« Premier affichage » = CHAQUE affichage de l'onglet** (INV-1 story : « le premier affichage de
  l'onglet déclenche listing local + sondes ») : le clic sur la pilule pose `explorer_mcp` (le seul
  point qui bascule `voir_mcp`) → `ExplorerServeursMcp` à chaque ouverture. Les sondes sont locales
  (stdio) et tracées — geste autorisé par la lecture E12 de l'INV-1.
- **Bouton « Tester » par carte** : le contrat replie `TesterServeurMcp` (« re-sonde manuelle ») —
  sans appelant UI c'est de la surface morte ; bouton discret outline (idiome « Réessayer »), geste
  cohérent INV-2 (le dot redevient le verdict de CETTE sonde). Non illustré au comp — addition
  minimale, aucune géométrie existante touchée.
- **Ordre des gestes add/retrait** : la commande moteur part d'abord, la mutation config suit dans
  la même frame (persistence + `ConfigurerMcp` au frame suivant) — le remplacement miroir de S1 est
  idempotent sur contenu identique ; fenêtre de course cache/sonde bornée par la durée de sonde et
  convergée par l'événement inventaire (poussé APRÈS `cocher_tout` — sémantique déjà testée S1) :
  les événements sont pompés AVANT le dispatch config dans la même frame (ordre main.rs).
- **Coche-tout au seul geste d'ajout** : l'UI suit le moteur — `ajouts_en_cours` consommé au premier
  verdict terminal (Connecte → coches = tous les noms ; Injoignable → listé sans coches) ; un
  re-test (Tester/Explorer) ne rafraîchit que le cache, jamais les coches (idiome `cache_outils`
  vs `cocher_tout` de S1).
- **État transitoire dans `EtatReglages`** (precedent `voir_mcp`/`timeout_brut`) : zéro ripple de
  signature rail/peindre ; jamais sérialisé (le serializer n'écrit que les clés connues).
- **Switch web** : miroité par `ConfigurerMcp` (recherche_web) — PAS par `Configurer` (inchangé) ;
  `url_searxng` persisté + porté, sans champ UI (E13 + discrétion Gilles, AD-22 notes non lieuses).
- **Peinture** : tokens existants uniquement ; pill Actif = teinte GREEN dérivée du comp
  (`rgba(126,207,142,.14)` ≈ GREEN.gamma_multiply — idiomme finding #6 : dériver des tokens, jamais
  de RGB en dur) ; chips au comp (cochée SOFTACC + liseré accent + ✓ tracé à la main — les glyphs
  tombent en tofu, précédent tag « Vérifié ») ; la colonne gauche MCP défile (idiome ScrollArea V10,
  scrollbar overlay 8 px scoped déjà en place dans `peindre_panneau`).

## Verification

**Commands:**
- `cargo build --workspace` -- expected: succès, ZÉRO warning
- `cargo test -p bmad-ui` -- expected: nouveaux tests purs (parser/serializer serveurs,
  `appliquer_evt_mcp`, identité `cle_config_mcp`) + tests pont/rail existants verts
- `cargo test -p bmad-engine` -- expected: matrice S1 intacte + test du push inventaire
- `cargo test --workspace` -- expected: vert, zéro warning (régression core/UI)

**Revue visuelle AGENTS.md (règle du dépôt — obligatoire, computer-use-linux) :**
- `cargo run -p bmad-ui` ; fenêtre ouverte pendant la vérification.
- Ouvrir Réglages → onglet « Serveurs MCP » : captures — onglet complet au comp regmcp (cartes,
  chips, bouton pointillé, formulaire), états HONNÊTES sur serveur réel joignable (fixture stdio
  Python comme les tests moteur : dot vert « Connecté », chips cochées) ET injoignable (commande
  fausse : dot rouge « Injoignable — vérifie la commande ») ; dot pulsé pendant la sonde.
- Ajout inline : formulaire → carte créée avec outils cochés par défaut ; retrait : confirmation
  d'abord, puis carte disparue + ligne `stop{raison:"retrait"}` au `serveurs.jsonl`.
- Régression : onglets « Serveur d'inférence » et compactage intacts ; captures avant/après
  consignées au plan (finding daté si écart visuel).