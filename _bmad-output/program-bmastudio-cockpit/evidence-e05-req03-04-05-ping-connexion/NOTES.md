# Notes de preuve — revue visuelle story 3.2 (E05-REQ-03/-04/-05)

Inventaire au 2026-12-21 (Europe/Paris) :

- `00-app-boot-catalogue.png` — boot app, catalogue sain (MCP screenshot).
- `02-reglages-jamais-teste.png` — état initial « jamais testé », fenêtre Réglages (MCP).
- `03-reglages-connecte.png` — S1 succès : dot vert, « Connecté — serveur joignable »,
  subline ping + latence, tag GREEN, liste vérifiée. Journal stub : exactement un
  `GET /v1/models`, zéro requête modèle (INV-1). (MCP screenshot + clic stdio.)
- `04-reglages-modele-selectionne.png` — clic ligne modèle → pastille accent. (MCP.)
- `05-reglages-rouverture-persistence.png` — Esc + réouverture : sélection conservée ;
  `modele = qwen4-14b-gpu` persisté dans la config plate (décision 1.b). (MCP.)
- `06-reglages-serveur-eteint.png` — NON VALIDE : clics refusés par le portail
  « Bureau à distance » (dialogue de consentement), panneau jamais ouvert. Conservée
  comme trace du blocage portail.
- `06b-serveur-eteint-preuve-manuelle-gilles.png` — S2 validé par clic manuel de
  Gilles (2026-12-21) : port mort 127.0.0.1:1 → dot rouge + « Injoignable »,
  boîte rouge « LM Studio semble éteint — vérifie qu'il tourne, puis Réessayer » +
  bouton outline « Réessayer ». Wording conforme à la table « States and microcopy »
  du contrat (différente du regl-err.png obsolète, page standalone).
- `07a-reglages-test-encours.png` — S3 en cours : « Test en cours… », dot accent
  pulsé, bouton désactivé (stub muet 127.0.0.1:18235, timeout 5 s). (MCP stdio.)
- `07c-reglages-timeout.png` — S3 après timeout : « Pas de réponse en 5 s — le PC
  fixe est-il joignable en accès distant ? Réessayer » + Réessayer outline.
  (`07b` supprimée : trame identique à `07a`, prise trop tôt.)
- `08-reglages-http401.png` — S4 : « Le serveur a répondu HTTP 401 — vérifie l'URL
  et la clé API, puis Réessayer » (décision 2.a). (MCP stdio.)
- `09-reglages-modele-noncharge.png` — S5 : « Le serveur répond mais aucun modèle
  n'est chargé — ouvre LM Studio et charge Qwen4. ». (MCP stdio.)
- `10-reglages-fantome-ecarte.png` — S6 : seed `modele = modele-fantome` + stub ok →
  après ping, liste sans sélection du fantôme ; config réécrite `modele =` vide.
  (MCP stdio.)
- Journaux stubs `journal-s1/s3/s4/s5/s6.log` — INV-1 : exactement un
  `GET /v1/models` par test, zéro chemin modèle.
- `loop1-01-connecte-stub.png` — loopback 1 (EDIT_INVALIDATION) : ping stub → dot vert,
  « Connecté — serveur joignable », latence, liste vérifiée, tag GREEN. (MCP stdio.)
- `loop1-02-invalide-apres-edition-url.png` — loopback 1 : édition de l'URL après succès →
  retour « jamais testé » (dot/wording/latence, tag et liste disparus, bouton disponible).
  (MCP stdio.)
- `loop1-03-injoignable-boite-rouge.png` — loopback 1 : port mort → dot rouge +
  « Injoignable » + boîte rouge wording figé + Réessayer (boîte dérivée du token RED).
  (MCP stdio.)
- `loop1-journal-stub.log` — loopback 1 : INV-1 tenue (un `GET /v1/models` par clic,
  zéro chemin modèle, aucune requête à l'édition des champs).

## Findings datés

- 2026-12-20 : outil `click` du harnais cassé (« Invalid URL ») ; contourné par appel
  stdio direct au serveur MCP. Portail RemoteDesktop : dialogues de consentement en
  série (spam signalé par Gilles) ; pas d'option « toujours autoriser » ; un lot
  d'entrées = un dialogue, approuvé par Gilles le 2026-12-21.
- 2026-12-21 : écart visuel constaté entre le build et le comp flottante approuvée
  (`prototypes/bmad-studio-native/mockups/captures/regfloat.png`, comp contrat
  `dashboard-native.html?demo=regl`) : panneau explicatif droit absent, dropdown
  natif vs liste cliquable, ligne SearXNG en bas vs haut, libellés de champs tronqués,
  slider vs champ numérique timeout, en-tête sans sous-ligne ni croix. La plupart de
  ces écarts héritent de la fenêtre S1 (acceptée commit 57a0c50) ; le layout 3.2 s'était
  ancré sur regl-ok/regl-err (page standalone obsolète). Décision Gilles attendue :
  story de suivi d'alignement vs élargissement du périmètre 3.2.

## Nettoyage

- Config app restaurée depuis `/tmp/bma-config-backup.toml` (original : url défaut,
  `timeout_s = 1`). App et stubs arrêtés après S6.
