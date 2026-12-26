---
epic: epic-mcp-stdio
date: 2026-12-26
verdict: accepted-with-open-items   # confirmé Gilles 2026-12-26
criteria: declared
headless: false
---

# Rétrospective — epic-mcp-stdio (E12, P5 — serveurs MCP stdio)

Rétrospective interactive (`bmad-retrospective`, sans `-H`) menée le 2026-12-26 sur l'épopée dont les
trois stories sont `done` (S2 validée Gilles `35b6a93`, S3 terminée Gilles `e7cb119`). Seule écriture
de ce run : ce document (plus les decision records écrits en phase 4 sous délégation Gilles —
AD-23/AD-24/AD-25).

## Epic summary

**Épopée** : [epic-mcp-stdio.md](epic-mcp-stdio.md) — « Un serveur MCP stdio ajoute ses outils filtrés
à la session, le défaut survit au redémarrage » (P5, risque medium). Requirements **déclarés**
(E12-REQ-01..06), Invariants INV-1/INV-2/INV-3, `Done when` en 6 cases (toutes décochées au moment du run ;
la clôture a suivi le même jour — note de clôture au fichier épique), pas d'OKR numérique en source (`okrs: []` — critères de
sortie P5 du doc v2.0.0 tiennent lieu de cibles). Critères **déclarés**, pas profilés.

**Tickets** (`tickets.py status <folder>`, ordre de build) :

| Ref | Titre | Status / state | Covers |
| --- | --- | --- | --- |
| 1.1 | Client MCP stdio : les outils du serveur arrivent filtrés à la session, le défaut se persiste | done / done | E12-REQ-03, -04, -06 · INV-1/3 |
| 1.2 | Onglet Serveurs MCP : cartes, chips cochables, ajout inline et retrait derrière confirmation | done / done | E12-REQ-01, -02, -03, -05 · INV-1/2 |
| 1.3 | Preuve hitl : serveur stdio réel, défaut survit au redémarrage, seuil ~10 mesuré | done / done | E12-REQ-03, -04, -06 · INV-1/2/3 |

`pending_tickets` : **vide** (3/3 done) — aucun ticket inachevé ne force un verdict rejected. Aucun
ticket resté à `built`. `open_questions_count: 0`, `order_conflict` vide, `unpinned_after` vide.

**Trace** (`tickets.py trace <folder>`) : `clean: false` — 6 REQ déclarés, 0 uncoverés, 0 dangling
covers/invariants, 0 dérive, 0 OKR (aucun déclaré), les 3 plans liés. L'écart unique : plan 1.1 avec
`missing_context: ["Cargo.toml"]` (le `context:` du plan ne liste ni `Cargo.toml` ni `Cargo.lock`,
que le build a pourtant touchés — voir Findings, F-TRACE).

**Plages de diff** (baselines des plans vérifiées ancêtres de HEAD, `git_evidence.py`) :

- S1 : `df22321..ce8f83e` — commits `60d9fb3` (docs plan), `07c2fa8` (feat moteur), `ce8f83e` (board).
  Churn code : `bmad-engine/src/mcp.rs` (+977, module né), `bmad-core/src/mcp.rs` (+394, module né),
  `bmad-engine/tests/integration.rs` (+1222/−28), `bmad-engine/src/lib.rs` (+245/−20),
  `bmad-engine/src/outils.rs` (+231/−1), `bmad-core/src/ledger.rs` (+38/−2),
  `bmad-engine/Cargo.toml` (+7/−1, rmcp 3.17.0), `Cargo.lock` (+317/−7) ; touches UI minimes
  (chat.rs +3/−1, main.rs +1, rail.rs +2/−1).
- S2 : `ce8f83e..a7eff41` — commits `2ec45d5` (docs plan), `e6d33b5` (feat UI), `61b37e6` (docs plan
  built + revue), `941b0e2` (fix correctifs revue visuelle G12/G13/G14), `35b6a93` (board mark).
  Churn code : `bmad-ui/src/reglages.rs` (+1056/−25 sur 2 commits), `bmad-ui/src/main.rs` (+234/−2),
  `bmad-engine/src/mcp.rs` (+149/−21, push Q1 + G12/G14), `bmad-engine/tests/integration.rs` (+62),
  `bmad-ui/src/pont.rs` (+52/−1), `bmad-ui/src/rail.rs` (+22), `bmad-engine/src/lib.rs` (+20/−3).
- S3 : `a7eff41..HEAD` (`e7cb119`, **inférée** — rien n'a atterri depuis) — commits `503678a` (docs
  plan approuvé), `4a5838d` (test(evidence) : dossier evidence + AGENTS.md + plan), `e7cb119` (board
  mark). **Zéro code app** (story de preuve) : churn = `_bmad-output/evidence-e12-s3-seuil-outils/**`
  (README 201 l., `agrege-par-N.json` 1663 l., `donnees-brutes.jsonl` 66 lignes protocole, captures,
  courbes SVG, harnais + logs pilotes, ledgers 15 fichiers, config, instance), `AGENTS.md` (+26/−1,
  recette input MCP), plan (+215/−13).
- **Coupes enregistrées** : `35b6a93`, `a7eff41` et `e7cb119` sont des commits board (docs store /
  décisions) — hors attribution code. `a7eff41` borne à la fois S2 (fin) et S3 (départ). Aucun merge
  dans les trois plages (`merge_count: 0`, `binary_revisions: 0` partout).

**Inventaire des preuves lues** :

- Fichier épique lu en intégralité (143 l. : Requirements, Invariants, Story Coverage Matrix,
  Done when, Boundaries, References, Notes — 6 décisions datées 2026-12-25 + 1 du 2026-12-26).
- Fichier initiative lu en intégralité (INIT-05, outcome, notes — instance SearXNG tranchée, package
  P5, raffinage approuvé).
- Entrées : `tickets.toml` lu ; `find` ×3 (story_file, plan, covers, hitl confirmés).
- Stories lues en intégralité ×3 (S1 166 l., S2 126 l., S3 123 l. — frontmatter, Description repliant
  AD-22 mot pour mot, Requirements, Invariants & Boundaries, Verification, References, Notes).
- Plans lus en intégralité ×3 (S1 244 l., S2 397 l., S3 202 l.) : frontmatter (baselines
  `df22321`/`ce8f83e`/`a7eff41`, tous `status: done`, `review: thorough`, 4 lentilles chacun),
  `<frozen-after-approval>` (Intent, Boundaries, I/O matrix), Code Map, Tasks (toutes `[x]`),
  Acceptance Criteria, Plan Change Log (S2 : amendements G5/G12/G13/G14 datés 2026-12-26 ; S1/S3 :
  vides), Review Triage Log (S1 : 40 findings → groupes A–F ; S2 : 17 lignes → G1–G14 ; S3 : verdict
  convergent 4 lentilles, B1/F1 majeur corrigé, M1–M5/F2–F5 mineurs corrigés), Design Notes,
  Verification, Open Questions (S3 : les deux résolues par Gilles 2026-12-26, gelées au plan —
  mandat agent mené, override option A).
- Dossier de run : `decision-record-externals-p5/decision-record-externals-p5.md` (AD-22 v1.1.0,
  `[ADOPTED]` Gilles 2026-12-25) lu en intégralité (538 l. : points 1–7, révision Annexe A stampée,
  notes non lieuses Sofia/Sally, Consequences, Confirmation).
- Preuves S3 : [`_bmad-output/evidence-e12-s3-seuil-outils/README.md`](_bmad-output/evidence-e12-s3-seuil-outils/README.md)
  lu en intégralité (201 l. : mandat, recette input définitive, déroulé P0→P6 avec table de mesure,
  8 findings datés, manifeste sha256 des 15 archives, interprétation laissée à Gilles). Sous-dossiers
  inventoriés : `captures/` (plages 51→137), `config/`, `courbes/` (5 SVG horodatées), `harnais/`
  (fixture, batterie, extracteur, runbook, pilote v2 + v1 archivé, `logs-pilote/`, finding
  environnement), `instance/`, `ledgers/`, `agrege-par-N.json`, `donnees-brutes.jsonl`,
  `manifeste-run.json`.
- Rétrospective précédente : **aucune** — E12 est la première épopée de
  `initiative-gated-externals` (pas de sibling antérieur) ; le follow-through « previous retro » est
  donc vide par construction, dit ici jamais tu.
- Journaux de session : les plans référencent les revues thorough « sessions Bionic indépendantes »
  (règle AGENTS.md 2026-12-21) **sans en conserver les ids** ; les transcripts ne sont pas relus —
  l'analyse de leçons de process s'appuie sur les consignations datées des plans et de l'evidence.
  Écart dit (même narrowing que la rétro E06).

## Findings

Méthode phase 2 : vues agrégées dérivées déterministes (`git_evidence.py`, `wc -l`, greps —
dérivation inline, pas de délégation ; narrowing dit) + passes de revue du diff par **trois sessions
Bionic indépendantes** (règle AGENTS.md 2026-12-21) sur le diff code de l'épopée
(`df22321..941b0e2`, 6139 lignes / 14 fichiers, stagé `/tmp/bmad-retro-e12-code-change.diff`) :
adversariale (`63ccf130`), edge-case (`5de47022`), lacunes-de-vérification (`f065bb20`). Chaque
finding routé ci-dessous a été **re-vérifié à la source par la rétro** (fichiers/lignes cités
reopenés), sauf mention « non re-vérifié ». Les findings des revues thorough S1/S2 (déjà consignées
aux plans avec preuves) sont référencés, pas re-dupliqués ; les re-flags sont dits.

### Vues agrégées (rétro, déterministes)

- **AGG-1 — dérive de traçabilité du plan S1** (`tickets.py trace` : `clean: false`, écart unique :
  `missing_context: ["Cargo.toml"]` sur 1.1). Le build S1 a ajouté `rmcp` à `bmad-engine/Cargo.toml`
  (+7/−1) et le verrou (`Cargo.lock` +317/−7 — git_evidence plage S1), mais le `context:` du plan S1
  ne liste ni l'un ni l'autre (la task list du plan couvrait bien le fichier). Disposition instance :
  **accept as-is** (livre-temps ; changement contractualisé AD-22). Leçon amont : un slice qui ajoute
  une dépendance énumère le fichier de dépendances à son `context:`.
- **AGG-2 — delta d'architecture : propre.** Une seule dépendance externe neuve au verrou : `rmcp`
  3.17.0 dans `bmad-engine` seulement, feature `reqwest` NON activée (pas de double version —
  commentaire justificatif vérifié au Cargo.toml). Layering respecté : `bmad-core` pur (serde /
  serde_json seuls), `bmad-core/src/mcp.rs` sans I/O (imports reopenés : `crate::outils` seulement),
  `bmad-engine/src/mcp.rs` consomme core + rmcp, `bmad-ui` → core/engine (liaison autorisée, jamais
  l'inverse). Tokeniseur réutilisé depuis core (engine L526), pas de réimplémentation. Pas de cycle.
  Disposition : **accept as-is** (preuve positive).
- **AGG-3 — croissance de taille : `bmad-ui/src/reglages.rs` 1835 → 2866 lignes (+1031 en S2 — plus
  forte croissance de l'épopée)** ; `main.rs` 3426 ; `integration.rs` 5532 (tests). Jugement rétro :
  le fichier suivait l'idiome établi avant l'épopée (état transitoire dans `EtatReglages`, choix
  motivé « zéro ripple de signature » — Design Notes S2) ; croissance constante avec le fichier, pas
  un god-class né du slice. Disposition : **defer** (candidat refactor découpage, plus tard ; rien à
  corriger maintenant).
- **AGG-4 — carte de duplication : propre.** Duplication d'idiome volontaire documentée
  (`cle_config_mcp` miroite `cle_config` — Design Notes S2) ; helpers purs réutilisés depuis core ;
  aucune logique quasi-identique réimplémentée entre S1 et S2. **Accept as-is.**
- **AGG-5 — divergence de patterns : aucune.** Nommage constant ; codes de refus typés dans l'idiome
  `RefusOutil` existant (`collision_nommage`, `outil_non_selectionne`) ; idiome fixture Python stdio
  réutilisé (S1 + S3) ; idiome push `Vivacite` suivi (`ServeurMcpEtat`) ; discipline additif AD-14
  tenue (gardes `_ => {}`). **Accept as-is** (preuve positive).
- **AGG-6 — réconciliation spec ↔ construit :**
  - **(a) Surface override au lancement** — le spec gelé nomme « un override ponctuel est possible au
    lancement de session » sans contracter d'écran ; v1 livre le mécanisme moteur sans surface UI
    (`selection_mcp: None` aux deux sites — relus en S3 P2). **Déviation acceptée par décision Gilles
    2026-12-26 (option A)** — consignée au plan S3 (frozen), aux Notes de la story S3, finding 5 de
    l'evidence. Disposition : **accept as-is** (décision existe) ; ticket surface = différé par
    décision (AI-4). Leçon amont : un spec gelé qui nomme un comportement sans écran doit être routé
    tôt vers son propriétaire.
  - **(b) « serveurs MCP configurés sur la machine »** (`mcp-settings-spec.md` l.23, vérifié) —
    l'implémentation liste la config de l'app (`ExplorerServeursMcp` → miroir), aucune découverte
    machine-wide. Lecture retenue par la rétro : le flux du spec est celui des serveurs AJOUTÉS via
    l'app (« + Ajouter un serveur MCP… ») ; « sur la machine » = « sur cette machine (config de l'app) ».
    Disposition : **proposer la réconciliation** — noter l'interprétation aux Notes de l'épopée
    (AI-3) ; si Gilles veut une découverte machine, c'est une décision produit neuve.
  - **(c) Comportements ajoutés documentés, pas silencieusement** : bouton « Tester » par carte
    (addition minimale non illustrée au comp — Design Notes S2) ; switch web miroité par
    `ConfigurerMcp` sans champ UI (préparation E13 — note non lieuse AD-22). **Accept as-is.**

### Lentille adversariale (session `63ccf130`) — re-vérifiée à la source

- **ADV-1 — `vivant()` compte les zombies** (`kill(pid,0)==0`, `mcp.rs:839-841` reopené) : tout arrêt
  gracieux paie la borne pleine (2 s) tant que l'enfant n'est pas reapé ; `arreter_tous` séquentiel →
  N×2 s au shutdown. **Re-flag des findings S1 #8 et #12, tous deux REJETÉS avec leur raison** (reaper
  tokio en millisecondes ; pire cas borné dans une fermeture déjà bornée). Pas de preuve nouvelle.
  Disposition : **accept as-is** (raison S1 inchangée) — enregistré pour ne plus être re-flaggé.
- **ADV-2 — client mort empoisonne la session** (`assurer_client` `mcp.rs:681-682` reopené : retour du
  client existant SANS contrôle de vie ; aucune éviction sur erreur Transport) : pill « Actif » faux
  après crash (INV-2), appels suivants en échec typé jusqu'au relâchement de session. Note : S1 #21
  avait rejeté le RESPAWN (vocabulaire `stop` gelé sans raison « processus mort ») ; l'angle neuf est
  la pill mensongère + l'absence d'éviction. Disposition : **defer → correctif proposé** (AI-2 :
  contrôle de vie au push pour la pill — direct, pas de vocabulaire neuf — + éviction optionnelle).
  Leçon amont : « pill = état réel du processus » exige un re-contrôle de vie au push.
- **ADV-3 — timeout d'appel tué en SIGKILL direct** sans SIGTERM borné (branches timeout/annule
  d'`appeler`) alors que la discipline bug-id-11/AD-22 pt 1 contracte SIGTERM → 2 s → SIGKILL (seule
  l'annulation assume le kill direct, documenté AD-15). Disposition : **defer → correctif proposé**
  (AI-2 : `tuer_borne` dans la branche timeout). Borné ; question de cohérence de trace.
- **ADV-4 — marques `pid_traces` périmées + recyclage de pid** : marque insérée par `arreter` non
  consommée sur tous les chemins (`lancer_client` voie Ok) ; un pid recyclé peut voir sa ligne `stop`
  supprimée (INV-3). Course étroite. Non re-vérifié ligne à ligne (complexité) — cité tel que rendu.
  Disposition : **defer** (test ou purge des marques — AI-2).
- **ADV-5 — échec d'écriture de trace = lignes perdues silencieusement** (`TraceurServeurs::ecrire`,
  eprintln seul). **Re-flag du S1 #7 REJETÉ** (idiome dégradé-consistent des writers JSONL du dépôt,
  esprit AD-4). Angle neuf : INV-3 « ne naît ni ne meurt sans sa ligne » sur-promet en cas d'échec I/O.
  Disposition : **accept as-is** + noter la limite best-effort aux Notes (AI-3).
- **ADV-6 — `spawn.commande` = argv rejoiné, lossy pour les commandes quotées** (`tracer_spawn`).
  **Re-flag du S1 #6 RÉFUTÉ** : le contrat gelé impose « l'argv validé est logué en texte joiné ». La
  commande ORIGINALE reste en config app (`ServeurMcpMiroir.commande`, INV-3) — l'audit recroise
  config + trace. Disposition : **accept as-is** (contrat tel que écrit).
- **ADV-7 — `relacher_session` attendue EN LIGNE dans la boucle de commandes** (OuvrirSession +
  preparer_envoi) : gel possible 2 s × N serveurs si un serveur ignore SIGTERM, alors que retrait /
  exploration / ajout ont été délibérément passés en tâches (correctif S1 groupe E, même classe).
  Pattern spawned re-vérifié côté `RetirerServeurMcp` (`lib.rs:710-723`). Disposition :
  **defer → correctif proposé** (AI-2 : spawn comme les autres arrêts). Leçon amont : la discipline
  « ne jamais geler la boucle » doit couvrir TOUS les chemins d'arrêt.
- **ADV-8 — pas de single-flight sur Explorer/Tester** : chaque affichage de l'onglet spawn une salve
  de sondes (N ouvertures × M serveurs × 30 s) ; verdicts entrelacés, dot qui rebondit. Borné
  (sondes auto-terminées, tracées). Disposition : **defer** (drapeau en-cours par serveur — AI-2).
  Leçon amont : tout geste à fan-out mérite un garde single-flight.
- **ADV-9 — course retrait × ré-ajout même nom** (`lib.rs:710-723` reopené : tâche = `arreter` PUIS
  `retirer(&serveur)` inconditionnel, indexés par NOM) : ré-ajouter le nom dans la fenêtre d'arrêt
  (≤ 2 s+) voit sa entrée fraîche supprimée du miroir moteur ; l'UI ne se resynchronise que par
  divergence de clé → serveur fantôme (carte UI, moteur absent, appels `serveur_inconnu`).
  Disposition : **defer → correctif proposé** (AI-2 : garde d'identité/génération avant `retirer`).
  Leçon amont : toute tâche différée indexée par nom a besoin d'une garde d'identité.
- **ADV-10 — divergence doc/code `mcp_ajouts_en_cours`** : le doc prétend « un re-test ne consomme
  JAMAIS cet état » ; le code le consomme sur tout verdict terminal/`ServeurMcpOutils` du serveur
  (Tester/Explorer pendant un ajout en attente compris). Effet quasi identique par accident
  (coche-tout) ou clear sur Injoignable intermédiaire. Disposition : **defer** (doc ou tag d'origine
  du geste — AI-2, bas).
- **ADV-12 — trou temporel du taint (risque résiduel documenté)** : taint réinitialisé à chaque tour
  utilisateur (contrat AD-22 pt 4, testé) ; une injection livrée par un serveur MCP au tour 1 peut
  faire exécuter un outil destructeur au tour 2 SANS approbation — seule défense : le marqueur texte
  que le modèle peut ignorer. La rétro confirme : c'est le contrat écrit, pas une déviation.
  Disposition : **accept as-is** — expliciter le risque résiduel aux Notes (AI-3) ; AD-22 laisse déjà
  la voie d'un resserrement par décision produit explicite. Leçon amont : un garde-fou à
  réinitialisation par tour doit nommer son risque résiduel inter-tours.
- **ADV-13 — provenance contradictoire au ledger** (`lib.rs:1790` reopené : `externe_appele` depuis le
  nom AVANT les gardes) : un appel MCP REFUSÉ porte `tool_call externe:true`+`source` pendant que son
  `tool_result` couple porte `externe:false` — un audit joint (tour, appel) obtient deux réponses
  opposées. Disposition : **defer** (aligner la sémantique + commentaire unique — AI-2, bas).
  Leçon amont : champs de provenance ledger = une sémantique documentée par couple.
- **ADV-14 — sonde spawn un SECOND processus client de session vivant** (`sonder` → `lancer_client`
  inconditionnel, ne consulte pas `clients`) : « Tester »/exploration en plein usage = deux processus
  tiers concurrents (coût double, serveurs non-idempotents perturbables) ; `enfants` indexé par nom ne
  cible qu'un des deux. Borné (chaque sonde tue son pid, tracé). Disposition : **defer** (réutiliser le
  client vivant pour le listing, ou refuser la sonde référencée — AI-2). Leçon amont : le chemin sonde
  doit consulter la map des clients vivants.
- **ADV-15 — aucun plafond au NOMBRE d'outils publiés** (« seuil ~10 » = mesure d'information, pas un
  garde-fou — AD-22 pt 6 le cadre ainsi). Disposition : **accept as-is** — mesure livrée (S3) ;
  interprétation = décision produit de Gilles ; noter aux Notes que le seuil n'est PAS un garde-fou
  appliqué (AI-3).

(ADV-11 = écarts spec → fusionnés dans AGG-6(a)/(b).)

### Lentille edge-case (session `5de47022`) — re-vérifiée à la source

- **EDGE-1 — `etat_courant` masque le verdict sous Actif** (`mcp.rs:457-483` reopené : priorité
  Collision → clients(Actif) → verdicts ; dédup `etats_a_pousser`) : pendant la vie d'un client de
  session, une re-sonde ne pousse JAMAIS SondeEnCours/Connecte/Injoignable — le dot reste au verdict
  précédent (INV-2 « dot = verdict de la DERNIÈRE sonde » violé dans cette fenêtre ; pill honnête).
  La revue visuelle S2 avait couvert les états honnêtes SANS client de session vivant — edge hors de
  son périmètre. Disposition : **defer → correctif proposé** (AI-2 : pousser les changements de
  verdict même sous Actif — canaux séparés dot/pill ou état composé). Leçon amont : deux sémantiques
  (verdict vs état processus) sur un canal de push unique ont besoin d'une règle de masquage explicite.
- **EDGE-2 — shutdown contre tâches de geste fire-and-forget** : `arreter_tous` ne voit que
  clients+enfants présents à l'instant du Quitter ; une tâche Explorer/Tester/Ajouter peut spawn APRÈS
  → processus orphelin survivant à l'app, sans ligne stop. `kill_on_drop` absent de `mcp.rs` (grep
  vérifié : seulement dans `outils.rs`). Fenêtre étroite. Disposition : **defer** (annulateur de
  sondes OU shutdown qui attend les tâches — AI-2). Leçon amont : fire-and-forget + shutdown = drain
  ou annulateur.
- **EDGE-3 — tâche disparus de `ConfigurerMcp` tue par NOM** : ré-ajout homonyme avant exécution → le
  processus NOUVELLEMENT spawné est tué, clôture tracée « retrait » pour un serveur ré-ajouté. Même
  racine qu'ADV-9. Disposition : **defer** (fusionné AI-2 : capture du pid au moment de `configurer`).
- **EDGE-5 — nom de serveur contenant `__` : publié mais indélvrable** (`decomposer_namespace` scinde
  au PREMIER séparateur ; `ajouter`/`configurer` sans validation de nom — gardes S2 : non-vide + trim
  seulement) : « a__b »+« c » publie « a__b__c », dispatch → serveur « a » inconnu → refus cœur
  `schema_invalide` sans cause réelle = ombre silencieuse au niveau spec. Note : S1 #5 avait rejeté la
  validation conditionnellement (« la surface viendra en S2 avec ses contraintes ») — **S2 est là et
  n'a pas ajouté la contrainte ; la raison du rejet a expiré**. Disposition : **defer → correctif
  proposé** (AI-2 : refus typé `nom_invalide` sur `__` à l'ajout/config). Leçon amont : validation à
  la frontière d'entrée des noms ; un rejet conditionnel doit nommer son ticket de suivi.
- (EDGE-4 = ADV-2, EDGE-6 = ADV-5, EDGE-7 = ADV-7 — fusionnés.)

### Lentille lacunes-de-vérification (session `f065bb20`) — re-vérifiée à la source

Cinq gaps de régression avec garde snippet proposed ; localisations re-vérifiées (greps reopenés).
Tous **defer → action item test** (AI-1) : aucun ne casse aujourd'hui, chacun laisserait une
régression passer verte.

- **VG-1 — publication des specs MCP au corps du POST jamais assertée** (`lib.rs:1457-1461` reopené :
  `specs.extend(registre.mcp.specs_assemblees(&selection_mcp))`) : le stub modèle émet ses `tool_calls`
  quel que soit le `tools[]` ; retirer l'`extend` ferait disparaître tous les outils MCP du modèle avec
  la suite verte (assertions `vus[` = messages/historique/`"role":"tool"` seulement — grep vérifié ;
  les 2 hits `"tools"` sont côté fixture). Le test unitaire `specs_selection_et_collision` couvre
  `specs_assemblees` en isolement, pas son câblage dans `tour()`. **Gap le plus cher de l'épopée**
  (cœur du contrat E12-REQ-03).
- **VG-2 — relecture de la sélection à CHAQUE appel interne non testée en plein tour** : aucun test
  n'envoie `ConfigurerMcp` entre deux appels internes (les 5 usages du grep précèdent toujours le
  tour) ; hoir les specs par tour exposerait un outil désélecté en plein tour sans que rien ne casse
  (le précédent AD-21 a ce test pour ses knobs, pas pour MCP).
- **VG-3 — chemin `disparus` de `ConfigurerMcp` jamais testé avec processus vivant** (rétrécir le
  miroir après un spawn ; les tests de retrait passent par `RetirerServeurMcp`, chemin distinct) :
  retirer le bloc disparus laisserait un processus tiers vivant après relecture rétrécie, suite verte.
- **VG-4 — nom namespaceé dont le serveur est inconnu → repli validation cœur non testé**
  (`ghost__outil` sans miroir : refus `refus_garde_fou`/`schema_invalide`, zéro spawn) : un relâchement
  du garde `.is_some()` routerait vers la voie MCP (`serveur_inconnu`, cause distincte au ledger)
  sans qu'aucun test ne pince.
- **VG-5 — outil coché absent de l'inventaire rafraîchi (coche périmée après re-sonde) non testé**
  (`outils.rs` étape 3 : refus `schema_invalide` « jamais exécuté ») : état atteignable par
  construction (re-sonde rafraîchit le cache SANS toucher les coches — asserted côté UI S2) ; retirer
  l'étape 3 remonterait une erreur Transport `-32602` à la place, suite verte.

### Findings de l'evidence S3 (déjà datés au README — référencés, pas re-dupliqués)

Findings 1–8 du [README d'evidence](_bmad-output/evidence-e12-s3-seuil-outils/README.md) : pile input
+ recette définitive (1 — stampée AGENTS.md) ; **SIGTERM sans ligne `stop` pour les spawns
« session »** (2 — trou de trace INV-3 sur arrêt brutal, aucune fuite vivante observée, `pgrep` vide →
AI-5 backlog moteur) ; geste « Arrêter » pendant streaming (3 — consigné honnêtement, protection
pilote) ; hang fixture N=15 essai 1 (4 — environnement/pipes, rejoué) ; E12-REQ-04 sans surface v1
(5 — décision option A → AI-4) ; bug pont Bionic `click`/jpeg « Invalid URL » (6 — contourné par la
recette) ; contamination manifeste session 3 corrigée verbatim (7 — re-vérifiée par la lentille
adversariale de la revue step-04) ; ratification AD-13 en plein mesure + provenance N=5 (8 — mandat
couvert, ratification a posteriori disponible à Gilles).

## Behavior verification

**Vérification fraîche (2026-12-26, HEAD `e7cb119`)** : `cargo build --workspace` exit 0, **zéro
warning** ; `cargo test --workspace` exit 0 — **422 passed / 0 failed**, identique à la baseline P0
de la preuve S3 (log : `/tmp/retro-e12-cargo.log`, somme des binaires recoupée ligne à ligne).

**Comportement runtime bout en bout** : déjà exercé le jour même par la démo hitl S3 (mandat « l'agent
mène » gelé au plan). La rétro **accepte ce record daté** et ne rejoue pas la démo — 1-2 h hitl, hors
proportion pour une rétro (narrowing dit). Points exercés :

- **P1** serveur réel `npx -y @modelcontextprotocol/server-everything` — 16 outils découverts cochés
  par défaut, chip `get-env` décochée honnête ; le refus typé `outil_non_selectionne` reste couvert
  par les tests S1 (live : chip FAINT + refus honnête du modèle, rien d'inventé) ; captures 65→80.
- **P2** redémarrage réel — zéro spawn au boot (INV-1), config re-diffée **IDENTIQUE** (E12-REQ-04) ;
  captures 81→83.
- **P3** garde-fou live sur **les deux issues** documentées — refus typé + approbation exécutée ;
  captures 84→87.
- **P4** mesure N ∈ {0, 5, 10, 15, 20} — 66 lignes de protocole depuis les registres réels, 5 courbes
  SVG horodatées ; agrégats bruts : validité 2/12, 7/11, 11/12, 8/12, 11/12 ; `usage_prompt` moyen
  2 169,8 → 7 067,6.
- **P5** relecture ledger `cat` + jq — couples appariés, champs `externe`/`source`, historique
  intégral, N=0 muet.
- **P6** propreté — `pgrep` vide, md5 de la config de Gilles `e0dd21e5d75c806cc1c9578bf0b8a2b9`
  intact.

Captures 65→137, manifeste sha256 des 15 archives ; le record a déjà été re-vérifié par la revue
step-04 de S3 (4 lentilles, « rien de fabriqué »). La revue visuelle S2 est acceptée du record
(journal au plan, captures 01→53, correctifs G12/G13/G14 same-day).

**Ce que la vérification ne couvre PAS** : les edges des lentilles de cette rétro — EDGE-1 (dot
masqué sous client vivant), ADV-2 (pill « Actif » fausse après crash), ADV-9/EDGE-3 (course retrait ×
ré-ajout) — sont routés AI-1/AI-2 et ne sont jamais présentés « vérifiés propres ».

## Previous-retro follow-through

Aucune rétro antérieure dans `initiative-gated-externals` : E12 est sa première épopée, le fichier de
follow-through est donc absent **par construction** — pas un oubli. La seule autre rétro du dépôt (E06)
vit dans une autre initiative, hors périmètre de ce run. Rien à vérifier, aucune action portée.

## Action items

Proposés par la rétro — **aucun appliqué** : une rétro n'écrit ni correctifs ni tickets. Owners et
cadences à confirmer par Gilles.

- **AI-1 — tests de régression, priorité haute** : ajouter les 5 gardes VG-1..VG-5 à
  `bmad-engine/tests/integration.rs` (idiomes en place : assertions du corps capturé `vus[i]`,
  fixtures miroir, `attendre_stop`). **VG-1 d'abord** — c'est le cœur du contrat E12-REQ-03
  (publication des specs MCP au `tools[]` du POST) ; les 4 autres pincent des chemins de garde.
  Owner : Amelia via `bmad-build`.
- **AI-2 — batch hardening moteur, 12 correctifs (tous defer)** : (1) EDGE-1 — pousser les verdicts
  même sous client vivant (dot masqué) ; (2) ADV-2 — contrôle de vie au push + éviction optionnelle
  du client mort (pill « Actif » fausse après crash) ; (3) ADV-9 + EDGE-3 — gardes d'identité sur les
  arrêts différés indexés par nom (capture pid/génération à la tâche) ; (4) EDGE-5 — validation des
  noms `__` à l'entrée (refus typé `nom_invalide`) ; (5) ADV-7 — `relacher_session` spawné comme les
  autres arrêts ; (6) ADV-3 — SIGTERM borné sur la branche timeout ; (7) ADV-8 — single-flight des
  sondes ; (8) ADV-14 — la sonde consulte la map des clients vivants ; (9) EDGE-2 — drain ou
  annulateur au shutdown ; (10) ADV-4 — purge/test des marques `pid_traces` ; (11) ADV-10 — doc
  `mcp_ajouts_en_cours` alignée sur le code ; (12) ADV-13 — sémantique de provenance du ledger unique
  par couple (tour, appel). Owner : Sofia cisele en story moteur post-E12 ou backlog par paquets —
  **Gilles tranche** (rien ne bloque E13).
- **AI-3 — réconciliation spec, Notes de l'épopée via Sofia après accord Gilles** : noter (a)
  l'interprétation « configurés sur la machine » = listing de la config app, pas de découverte
  machine-wide (AGG-6b) ; (b) la trace `serveurs.jsonl` best-effort en échec I/O (ADV-5) ; (c) que le
  « seuil ~10 » est une MESURE d'information, pas un garde-fou appliqué (ADV-15) ; (d) le taint par
  tour laisse un risque résiduel inter-tours, documenté (ADV-12) ; (e) les re-flags S1 déjà triés
  (ADV-1/5/6) enregistrés revus et rejetés avec leur raison. La rétro n'édite pas le fichier épique.
- **AI-4 — différé par décision (Gilles, 2026-12-26)** : ticket Sofia « surface override au
  lancement » (chips éditables au geste de lancement, traitement minimal AD-22) — « on fera ce petit
  ticket par la suite ». Non bloquant E12/E13. **Ne pas écrire maintenant.**
- **AI-5 — backlog moteur** : finding 2 de l'evidence S3 — SIGTERM sans ligne `stop` pour les spawns
  « session » (trou de trace INV-3 sur arrêt brutal, aucune fuite vivante). Owner : Sofia → ticket
  backlog.

**Leçons de process** (enregistrées ici ; promotion en règle de dépôt à l'appréciation de Gilles) :

- **PL-1** — un slice qui ajoute une dépendance énumère le fichier de dépendances à son `context:`.
- **PL-2** — un rejet conditionnel de revue nomme son ticket de suivi (EDGE-5 : la condition S1 #5
  « S2 ajoutera la contrainte » a expiré sans suivi).
- **PL-3** — la discipline « ne jamais geler la boucle » couvre TOUS les chemins d'arrêt, pas ceux
  seulement refactés à l'occasion.
- **PL-4** — deux sémantiques sur un canal de push unique = règle de masquage explicite.
- **PL-5** — toute tâche différée indexée par nom a besoin d'une garde d'identité.
- **PL-6** — un spec gelé qui nomme un comportement sans écran → routage tôt vers son propriétaire +
  interprétation notée.
- **PL-7** — champs de provenance ledger = sémantique unique documentée par couple (tour, appel).

## Decision records

Test du rubric d'acceptation sur les décisions des plans (frozen blocks, Design Notes, Plan Change
Log S2) : **4 décisions proposées**. Gilles a délégué le choix (« je n'en sais rien, prends la
meilleure solution », 2026-12-26). Issue :

- **AD-23 (= ADR-1) — écrit** : [adr-23-syntaxe-config-mcp.md](decision-record-e12-retro/adr-23-syntaxe-config-mcp.md) —
  décision de build E12 S2 consignée a posteriori (Design Notes plan S2, commit `e6d33b5`).
- **AD-24 (= ADR-2) — écrit** : [adr-24-override-lancement-sans-surface-v1.md](decision-record-e12-retro/adr-24-override-lancement-sans-surface-v1.md) —
  décision produit Gilles 2026-12-26 (commit `a7eff41`).
- **ADR-3 — non retenu** : borderline réversible (additif AD-14), déjà consignée au Design Notes S2 ;
  un record n'aurait pas empêché de confusion future, il n'aurait fait que du bruit.
- **AD-25 (= ADR-4) — écrit** : [adr-25-idiome-demo-hitl-agent-mene.md](decision-record-e12-retro/adr-25-idiome-demo-hitl-agent-mene.md) —
  idiomme formalisé au mandat E12 S3 (commit `503678a`), consigné a posteriori.

Chaque record nomme plan + commit + REQ/INV gouvernés et sa base d'adoption exacte. Les quatre
analyses du rubric restent ci-dessous.

- **ADR-1 — syntaxe de config MCP** : une ligne `mcp_serveur = <JSON ServeurMcpMiroir>` par serveur
  (plan S2 Design Notes, commit `e6d33b5`). Retenue : difficile à inverser (format persisté),
  surprenante (JSON dans un parser plat), trade-off réel (listes plates fragiles vs serde round-trip) ;
  AD-22 laissait la syntaxe au build (non lieuse). → candidate ADR forte.
- **ADR-2 — override ponctuel au lancement : pas de surface UI en v1** (option A) : preuve au niveau
  moteur, surface différée (décision produit Gilles 2026-12-26 ; Notes de la story S3 + plan frozen +
  commit `a7eff41`). Retenue : affecte l'interprétation d'un spec GELÉ (E12-REQ-04) — exactement le
  finding que les lecteurs suivants re-flaggeraient. → candidate ADR forte.
- **ADR-3 — canal d'inventaire : variante additive `ServeurMcpOutils` poussée après sonde réussie**
  (Q1, Gilles 2026-12-26 ; plan S2 Design Notes, commit `e6d33b5`). Retenue : borderline réversible
  (additif AD-14) — proposée en option, Gilles peut la refuser.
- **ADR-4 — idiomme « démos hitl » : l'agent mène via computer-use-linux sur instance dédiée, Gilles
  observe/tranche** (mandat S3, plan frozen + README evidence ; 3e occurrence : E09 S3, E11 S3,
  E12 S3). Retenue : surprenante (la story S3 dit « Gilles mène la démo », le plan note que c'est
  « un reliquat qu'il n'a jamais menée ni validé »), trade-off réel (session agent 1-2 h vs
  disponibilité humaine).

## Acceptance verdict

**Verdict machine : `accepted-with-open-items`** — critères **déclarés** (Requirements + Done when de
l'épopée) ; **confirmé par Gilles le 2026-12-26**. Pas `rejected` :
`pending_tickets` vide (3/3 done — S1 `07c2fa8`, S2 `e6d33b5`+`941b0e2`, S3 evidence `4a5838d`) et
aucun finding bloquant.

Critère par critère :

- **E12-REQ-01** — tenu : ajout inline dans l'onglet (capture 48 : coches dès l'ajout), tests immédiats
  S1, coches par défaut prouvées live (S3 P1, 16 outils).
- **E12-REQ-02** — tenu : détection honnête « Connecté » / « Injoignable — vérifie la commande »
  (captures 21/43).
- **E12-REQ-03** — tenu au périmètre prouvé : filtrage au dispatch `outil_non_selectionne` testé S1 +
  refus honnête live S3 P1. **Edge de vérification ouvert** : le câblage `specs.extend` jamais asserté
  (VG-1) → AI-1.
- **E12-REQ-04** — tenu : défaut persistant prouvé live S3 P2 (redémarrage réel, config IDENTIQUE) +
  override jamais réécrit testé S1 + absence structurelle d'override persisté ; « pas de surface v1 »
  = décision option A de Gilles (ADR-2 proposée).
- **E12-REQ-05** — tenu : cartes + confirmation de retrait (captures 27/45/51), trace `stop{retrait}`.
- **E12-REQ-06** — tenu : marquage double + taint → approbation (V8), tests S1 chaîne MCP→MCP + démo
  S3 P3 sur les deux issues.
- **INV-1** — tenu : zéro spawn au boot (live S3 P2).
- **INV-2** — tenu au périmètre vérifié, **avec deux edges de fenêtre en open items** (EDGE-1 dot
  masqué sous client vivant ; ADV-2 pill « Actif » fausse après crash) — post-ship, bornés, routés
  AI-2.
- **INV-3** — tenu : config + ledger + `serveurs.jsonl` (relecture P5 `cat`+jq), avec le trou known
  du finding 2 de l'evidence (→ AI-5) et la limite best-effort en échec I/O (ADV-5 → AI-3).
- **OKR** — aucun déclaré (`okrs: []`). La mesure « seuil ~10 » est livrée en donnée brute (validité
  2/12, 7/11, 11/12, 8/12, 11/12 ; `usage_prompt` moyen 2 169,8 → 7 067,6 ; courbe non monotone) ;
  l'interprétation = décision produit de Gilles (open question 1).
- **Done when — 6/6** : Annexe A stampée 2026-12-25 ; preuve hitl + seuil mesuré + ledger relu ✓ ;
  zéro marketplace / transport distant / auth ✓ (rmcp client stdio local seul).

Vérification fraîche : build 0 warning + **422/422 tests** sur HEAD (section Behavior verification).

**Open items nommés au verdict** : AI-1..AI-5 ; interprétation du seuil (Gilles) ; ratification
a posteriori des 6 approbations AD-13 (finding 8 : tours 11-12 N=10/15/20, captures 123/124, 126/127,
128/129) ; bug id 11 ouvert séparément (hors périmètre E12, dit).

## Open questions

Réponses humaines qui changeraient matériellement quelque chose :

1. **Interprétation du « seuil ~10 »** par Gilles — l'amende ASSUMPTION de la story S3 peut être
   suivie d'une décision explicite ; ne change pas le verdict.
2. **Découverte machine-wide des serveurs MCP** ? Oui = décision produit neuve ; non = l'interprétation
   « config de l'app » est notée aux Notes (AI-3).
3. **Quels ADR écrire** — une réponse par décision (ADR-1..ADR-4 ci-dessus).
4. **Ratification a posteriori des 6 approbations AD-13** données en plein mesure (finding 8).
5. **Moment du ticket surface override** (AI-4) — après ou avant E13, ou jamais en v1 : la décision
   « pas en v1 » est prise, seul le moment est ouvert.
6. **Batch AI-2** — story moteur dédiée post-E12 ou paquets au backlog ? Arbitrage de board ; rien ne
   bloque E13.