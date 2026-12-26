# Evidence E13 S3 — recherche web derrière activation explicite, zéro émise quand éteint

Story `story-test-hitl-recherche-web-derriere-activation-explicite-zero-e-plan.md` (ticket 3, epic
`epic-recherche-web`) — story de PREUVE hitl, zéro code app. Run du **2026-12-26 (23:46→23:56)**,
agent-mené sous le mandat global Gilles (« enchaîne… ne me pose aucune question »), idiomme E11 S3 /
E12 S3 : captures datées ci-dessous, ledger relu, RIEN de fabriqué — chaque capture citée existe.

## Déroulé de l'instance et du modèle (décisions tracées)

- **Instance SearXNG DÉDIÉE, native** sur cette machine (docker/sudo bloqués) : clone
  `github.com/searxng/searxng` + venv uv Python 3.12 + requirements ; `settings.yml` recette AD-22
  pt 7 : `use_default_settings: true`, `server.secret_key` (openssl rand -hex 32), `server.limiter:
  false`, `search.formats: [html, json]`, bind `127.0.0.1:8888`. L'instance de Gilles sur le PC fixe
  n'est JAMAIS pilotée ; sa config n'est JAMAIS écrite (app lancée avec
  `XDG_CONFIG_HOME=/tmp/e13-s3-vcfg`, seed dédiée — ci-dessous).
- **Readiness avant démo** (23:46:35) : `curl 'http://127.0.0.1:8888/search?q=test&format=json'` →
  **HTTP 200**, tableau `results` de 20 entrées — fichier `readiness-curl-test-format-json.json`.
  Pas de 403 (la ligne `search.formats` est présente).
- **Modèle réel** : `http://100.122.213.77:1234/v1` — `qwen4-35b-a3b`, state resident,
  `capabilities.tools: true` (même endpoint que la preuve E12 S3, vérifié vivant avant la démo). Le
  serveur LM Studio LOCAL (port 1235) démarré pour la session est **arrêté en propreté finale**.
- Config démo seedée : `url = http://100.122.213.77:1234/v1`, `modele = qwen4-35b-a3b`,
  `searxng = 0`, `url_searxng = http://127.0.0.1:8888` — l'app la relit puis la réécrit elle-même
  (persistance) ; `url_searxng` survit au round-trip app (identité).

## Chronologie de la démo (captures 01→21, gestes explicites agent-menés)

| # | Geste / fait | Capture / preuve |
|---|---|---|
| 01 | Premier lancement, cockpit (config démo, switch éteint par défaut) | `01-premier-lancement.png` |
| 02–03 | Sessions → « Nouvelle conversation » → picker agent → conversation ouverte (composer actif, agent Clio) | `02`, `03`, `05-composer-ouvert-agent-clio.png` |
| 04 | Phase OFF — composer rempli : requête web demandée (texte vérifié verbatim avant envoi) | `06-composer-rempli-phase-off.png` |
| 05 | Phase OFF — réponse modèle HONNÊTE : « je n'ai pas d'outil de recherche web… je ne vais pas inventer… fabrication pure » ; **zéro `tool_call`** (specs web non publiées — gate niveau 1) ; aucune requête sortante | `07-reponse-modele-phase-off.png` + ledger (tour 1 : aucun `tool_call`) |
| 06 | Geste switch ACTIVÉ (clic explicite) — bandeau Activé + `searxng = 1` écrit par l'app, `url_searxng` conservé | `08b-reglages-avant-bascule.png`, `09-switch-actif.png`, `09-zoom-bandeau-actif.png` |
| 07 | Phase ON — tour 4 : requête web → **anchoring modèle** (crut n'avoir aucun outil web malgré exposition) — probe « liste tes outils » : `web_search` + `fetch_url` EXPOSÉS (6., 7.) | `12-liste-outils-probe.png` — finding F1 |
| 08 | Phase ON — instruction explicite : tour 4 `web_search` réel (ledger `statut: ok`, 3286 octets, `externe: true`, `source: searxng/web_search`) puis `fetch_url` → **dialogue V8** « Sortie destructive — l'agent attend ton accord … enchaînement après contenu externe non fiable : searxng/web_search » | `13-tour-on-outils.png` + ledger tour 4 |
| 09 | Issue REFUS : « Refus transmis au modèle — l'appel n'a pas été exécuté » ; le modèle résume quand même les 3 résultats réels (GitHub / searxng.org / Korben) | `14-v8-refuse.png` + ledger `statut: refus_utilisateur` |
| 10 | Issue ré-émission : tour 5 `fetch_url` direct (taint propre en début de tour — pas de V8, correct) → **erreur typée** `transport_searxng` sur github.com ; modèle : « je ne vais pas le simuler » | `15-v8-dialog-nouveau-tour.png` + ledger — finding F2 |
| 11 | Tour 6 : web_search réel (« 10 résultats retenus sur 28 ») → V8 à nouveau → **APPROUVÉ** → exécution → même erreur typée (pas transitoire) — les DEUX issues V8 documentées | `16-v8-dialog-tour6.png`, `17-v8-approuve-execution.png` |
| 12 | Probe fetcher local : `fetch_url` sur `http://127.0.0.1:8888/search?q=test&format=json` → `statut: ok`, 17811 octets, `externe: true`, `source: searxng/fetch_url` — chemin heureux du fetcher prouvé bout en bout | `18-fetch-url-local-ok.png` + ledger tour 7 |
| 13 | Phase OFF-2 : geste switch ÉTEINT (`searxng = 0`) ; requête web → **zéro `tool_call` au tour 8** (ledger) + réponse honnête sans outil (mêmes deux preuves live que la ligne 05) | `20-reglages-switch-eteint-off2.png`, `21-phase-off2-zero-emission.png` |

Relecture ledger (INV-3) : `ledger-relecture-extrait.jsonl` (21 lignes : `session_start`,
`tool_call`, `tool_result`, `turn_done`) + `ledger-sha256.txt` (empreinte du ledger intégral
`_bmad-output/chat/20261226-234849-abac.jsonl`, lisible dans l'arbre du repo). Résultats web marqués
`externe: true` + `source: searxng/web_search` / `searxng/fetch_url` ; refus utilisateur tracé ;
historique intégral intact (tours 1→8).

**Preuve « zéro émission » phase OFF — formulation exacte (triage EC1, 2026-12-26)** : les deux
preuves live indépendantes sont (a) **zéro `tool_call` au ledger** sur les tours OFF (les specs web
sont NON publiées quand le switch est éteint — gate niveau 1, donc aucun appel ne peut partir) et
(b) la réponse honnête du modèle (« je n'ai pas d'outil de recherche web », sans fabrication). Le
refus typé `recherche_desactivee` (garde niveau 2, défense en profondeur si un appel arrivait
malgré tout) **n'a jamais été exercé live** — il ne peut pas l'être tant que le gate niveau 1 tient
; il est pincé par les tests unitaires moteur S1, pas par cette démo. Le silence du log d'accès
SearXNG n'est PAS une preuve (access log off — F4). Trois preuves indépendantes au total si l'on
compte l'ancrage code S1 ; deux preuves live dans la démo.

## Findings datés (écarts et notes honnêtes — jamais patchés hors story)

- **F1 — anchoring modèle (qwen4-35b-a3b)** : après avoir déclaré « pas d'outil web » en phase OFF,
  le modèle persiste à le dire en phase ON (tours 4-5) alors que les specs web sont EXPOSÉES
  (capture 12). Le contrat app tient (specs gated par le switch, miroir correct) — c'est la qualité
  du modèle qui ancre sur son propre récit. Levier : instruction explicite (« tes outils exposés
  incluent… ») → appel réel immédiat. Noté pour la rétro E13 (prompting / garde-fou possible).
- **F2 — sortant HTTPS externe bloqué côté process app dans CET environnement** : `fetch_url` vers
  github.com → `erreur transport_searxng` (reqwest « error sending request ») sur trois tours, alors
  que curl depuis le shell atteint github.com (HTTP 200 — sonde archivée
  `sonde-sortant-shell-2026-12-26.txt`, sans proxy d'environnement) et que le fetcher boucle locale
  réussit (tour 7). Donc : panne d'environnement au niveau du process app (pas du contrat code) ;
  le chemin heureux `fetch_url` est prouvé sur boucle locale. Les tests moteur S1 utilisent un stub
  — la première preuve live du fetcher externe reste à faire sur un environnement sans ce blocage.
  Finding d'environnement, pas un bug applicatif nommé ; tracé ici pour la rétro/sweep.
- **F3 — vocabulaire typé** : le fetcher réutilise l'enum `ErreurSearxng` — une erreur transport vers
  une cible NON-SearXNG porte donc la cause `transport_searxng`. Cohérent avec le vocabulaire S1
  trié (extensions assumées), mais le nom ment légèrement sur la cible ; candidat renommage/variante
  séparée (sweep), rien de cassé pour l'utilisateur (message honnête, jamais muet).
- **F4 — probe zéro émission** : le serveur Flask de SearXNG ne journalise PAS les accès dans
  `instance.log` (access log off) ; l'« activité moteur absente aux horodatages » n'est donc PAS
  une preuve indépendante (silence par construction sur succès). Les preuves live retenues sont
  zéro `tool_call` au ledger + réponse honnête du modèle (cf. formulation exacte ci-dessus) ; l'
  ancrage code reste les tests moteur S1. Méthode consignée pour les futures runs : instrumenter un
  access log SearXNG ou un compteur stub si une run future exige la preuve réseau live.

## Propreté (fin de run)

- Instance SearXNG dédiée : **SIGTERM propre** (PID 1762439 tué, vérifié mort) ; `settings.yml`
  jamais édité pendant la démo — empreinte + mtime dans `settings-yml-sha256.txt`.
- Serveur LM Studio local (port 1235) : **arrêté** (`lms server stop`).
- App cockpit : tuée (PID 1762668), aucun watcher laissé.
- Config réelle de Gilles (`~/.config/bma-studio/config.toml`) et instance du PC fixe : **jamais
  touchées** (XDG isolé pendant tout le run).

## Recette d'installation / run de l'instance dédiée (reproductibilité)

1. `git clone --depth 1 https://github.com/searxng/searxng searxng-src` ;
2. `uv venv venv --python 3.12` (ensurepip absent sur cette machine — sudo bloqué) +
   `uv pip install --python venv/bin/python -r searxng-src/requirements.txt` (+ `msgspec`) ;
3. `settings.yml` recette AD-22 pt 7 (ci-dessus) ;
4. `cd searxng-src && SEARXNG_SETTINGS_PATH=../settings.yml ../venv/bin/python -m searx.webapp`
   (bind 127.0.0.1:8888) ; readiness curl ;
5. démo app avec `XDG_CONFIG_HOME` dédié ; SIGTERM de l'instance en fin de run.

## Probes intermédiaires (captures non citées au chronologique, conservées honestement)

- `02` et `04` sont **octet-pour-octet identiques** (même blob) : le clic « engrenage » de la sonde
  04 a été avalé par le backdrop de la couche Sessions — la capture prouve l'absence de changement
  d'état, pas un écran Réglages. Même phénomène pour `08` (vue base) et `19` (vue base) : clics
  avalés juste après fermeture d'une couche, re-clic nécessaire.
- `10` et `11` : probes d'état entre les gestes (session rouverte avec historique ; tour ON avant
  instruction explicite) — conservées car elles documentent l'anchoring F1.
- Les `turn_done` 23:50:13 et 23:51:11 du ledger extrait = tours 2-3 (requête web refusée honnêtement
  + probe « liste tes outils » capture 12) — le chronologique ne les ligne pas par ligne ; le ledger
  fait foi.

## Index des captures

`01-premier-lancement.png`, `02-sessions-apres-clic-rail.png`, `03-chat-nouvelle-conversation.png`,
`04-reglages-switch-eteint-phase-off.png` (probe clic avalé — octet-identique à `02`, cf. Probes),
`05-composer-ouvert-agent-clio.png`, `06-composer-rempli-phase-off.png`,
`07-reponse-modele-phase-off.png`, `08-reglages-avant-bascule.png` (probe clic avalé),
`08b-reglages-avant-bascule.png`, `08b-zoom-bandeau-eteint.png`, `09-switch-actif.png`,
`09-zoom-bandeau-actif.png`, `10-session-reouverte-probe.png`, `11-tour-on-probe.png`,
`12-liste-outils-probe.png`, `13-tour-on-outils.png`, `14-v8-refuse.png`,
`15-v8-dialog-nouveau-tour.png`, `16-v8-dialog-tour6.png`, `17-v8-approuve-execution.png`,
`18-fetch-url-local-ok.png`, `19-probe-off2.png` (probe — vue base),
`20-reglages-switch-eteint-off2.png`, `21-phase-off2-zero-emission.png`.