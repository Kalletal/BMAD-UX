# Brief Winston — contrats P5 : client MCP stdio, garde-fou dur, SearXNG, Annexe A (E12)

**Run arch — timebox une session. Sortie attendue : décision de contrat recordée (AD-22, nouvelle) +
révision de l'Annexe A + méthode de mesure du seuil.** Porte le raffinage des 6 stories P5 (E12/E13) —
aucune ne se rafine avant ce record [ADOPTED] par Gilles (précédent E11/AD-21).

## Contexte à lire d'abord

- `_bmad-output/prototypes/bmad-studio-native/mcp-settings-spec.md` — contrat écran MCP **GELÉ** (validé Gilles 2026-12-16, wording 2026-12-21) : cartes, détection « Connecté »/« Injoignable — vérifie la commande », chips cochables, défaut persisté + override sans réécriture, retrait derrière confirmation. Ne se rouvre que sur décision produit de Gilles.
- `_bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md` — table P5 « externes gategardés » (web_search + fetch_url derrière switch SearXNG sans clé ; outils MCP stdio via `rmcp`, ~10 outils actifs visé), flux serveurs MCP (l.162), règle whitelist (l.192 : « tout ajout passe par une révision du doc, pas dans le code »), risque « explosion d'outils MCP dégradant un modèle local » (l.193, ASSUMPTION seuil mesuré en P5), réseau (l.168 : SearXNG opt-in, zéro télémétrie, token si URL publique au-delà du LAN).
- `_bmad-output/program-bmastudio-cockpit/tickets/initiative-gated-externals/initiative-gated-externals.md` — initiative P5 : Description, Outcome, open question instance SearXNG, assumption seuil ~10.
- `_bmad-output/program-bmastudio-cockpit/tickets/initiative-gated-externals/tickets/epic-mcp-stdio/epic-mcp-stdio.md` + `.../epic-recherche-web/epic-recherche-web.md` — Requirements E12-REQ-01..06 / E13-REQ-01..04 (le WHAT observable est contracté ; ce brief produit le HOW).
- `bmad-engine/src/lib.rs` — boucle tool-calling bornée E08 (`assembler_tour`, whitelist Annexe A cœur, garde-fous durs), gestionnaire E09, compactage E11 (AD-21) — les outils MCP/web entrent par la même boucle.
- `_bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-boucle-outils-whitelist/arch-epic-boucle-outils-whitelist/arch-epic-boucle-outils-whitelist.md` — AD-6/AD-20 (gate budget, arrêt typé), surface d'approbation P4.
- `_bmad-output/backlog/bug-sigterm-handles-idles-sans-session-end.md` (id 11) — discipline SIGTERM sur processus gérés : précédent direct du cycle de vie des serveurs stdio.

## Mission — trancher les sept questions

1. **Intégration rmcp + cycle de vie des processus tiers** : comment le client MCP stdio s'insère
   dans le moteur (crate `rmcp` — version, surface API) ; spawn / test de connexion / kill d'un
   serveur stdio ; timeouts ; discipline SIGTERM et trace de clôture (précédent bug id 11) ; quel
   état de processus l'UI voit pour les cartes (dot, pill Actif/Inactif) sans polling inventé.
2. **Outils MCP dans la boucle bornée** : comment les outils MCP passent-ils par la boucle E08
   (schémas d'arguments, validation, exécution, confinement) sans contournement des garde-fous ;
   que dit exactement la **révision Annexe A** (l.192 impose la révision doc) pour la catégorie
   « outils externes » — web_search, fetch_url, outils MCP découverts.
3. **Persistance du défaut par session** : où et comment vit la sélection cochée (config app ? clé,
   format — idiome `budget_calibre`/knobs AD-21) ; comportement au redémarrage ; mécanisme de
   l'override ponctuel au lancement qui ne réécrit pas le défaut ; quel état en mémoire pendant la
   session.
4. **Garde-fou dur (le cœur P5)** : mécanisme du marquage « non fiable » du contenu externe à
   l'assemblage (marqueur au ledger ? au contexte envoyé ? les deux, lisibles par le modèle et par
   l'UI ?) ; confirmation avant tout enchaînement d'outils déclenché par du contenu externe — la
   surface d'approbation P4 suffit-elle ou faut-il une surface neuve (si neuve : signaler à Sally
   pour addendum, le spec gelé ne couvre pas ça) ; que deviennent exactement E12-REQ-06/E13-REQ-03
   une fois tranché.
5. **Client SearXNG** : config de l'instance (URL sans clé, idiome Réglages) ; timeouts, plafonds de
   taille de résultats, bornes de `fetch_url` (types de contenu, pas d'exécution, pas d'écriture hors
   racine) ; garantie « zéro émission » switch éteint (aucun appel sortant, vérifiable en test) ;
   zéro télémétrie.
6. **Méthode de mesure du seuil ~10 outils actifs** (assumption l.193) : comment E12 S3 mesure-t-elle
   la dégradation d'un modèle local quand le nombre d'outils exposés croît (N serveurs/outils,
   métrique observable, protocole rejouable) — quelles données brutes consigner, quel interpretation
   laisser à Gilles.
7. **Instance SearXNG — déjà tranchée par Gilles (2026-12-25) : auto-hébergée sur le PC fixe**
   (vs instance publique) — l'open question est réglée, le run ne tranche plus : il contracte la
   MISE EN PLACE (conteneur Docker, URL/idiome config app, port, redémarrage au boot) et la garantie
   « zéro émission » switch éteint. Accès local/LAN uniquement → pas de token requis (solution-design
   l.168) ; le token ne redevient sujet que si une exposition publique au-delà du LAN apparaît.

## Livrable

- Décision de contrat recordée : `decision-record-externals-p5/decision-record-externals-p5.md` dans
  le dossier de l'épopée E12 (AD-22), amendements Annexe A le cas échéant — **[ADOPTED] par Gilles
  avant tout raffinage P5**.
- Révision de l'Annexe A (doc) pour la catégorie outils externes, si la question 2 la retient.
- Notes non lieuses pour Sofia (raffinages E12/E13) et Sally (addendum surface, seulement si la
  question 4 en révèle une neuve).

## Garde-fous du run

- Propositions non lieuses — Gilles tranche ; le spec gelé `mcp-settings-spec.md` n'est pas rouvert
  par ce run (seule une décision produit de Gilles le pourrait).
- Zéro code dans ce run (contrat + révision doc) ; les builds suivent le raffinage.
- Précedents à respecter :纪律 SIGTERM (bug id 11), arrêt typé honnête (AD-6/AD-20), INV-1/2/3.