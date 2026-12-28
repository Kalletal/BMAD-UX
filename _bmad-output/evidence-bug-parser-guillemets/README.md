# Preuve visuelle — bug backlog 5 : guillemets strippés au chargement (2026-12-28)

Session Bionic BMAD-UX, correctif `bmad-ui/src/reglages.rs` (`strip_guillemets` au parse).
Fiche : `_bmad-output/backlog/bug-parser-config-guillemets-url-invalide.md` ; plan :
`_bmad-output/backlog/bug-parser-config-guillemets-url-invalide-plan.md`.

## Montages de test (isolement total de la config réelle de Gilles)

- `XDG_CONFIG_HOME` isolé (`scratchpad/xdg-quote/bma-studio/`) avec :
  - `config.toml` QUOTÉ à la main — l'idiome TOML du ticket : `url = "http://127.0.0.1:1234/v1"`,
    `modele = 'qwen4-test'` (guillemets doubles ET simples), `cle_api = "sk-test-quotee"` ;
  - `projet.toml` pointant un dossier scratch existant (panneau projet bloquant court-circuité).
- Lancement : `XDG_CONFIG_HOME=<isolé> ./target/debug/bmad-ui` (binaire du workspace, build du correctif).
- Entrée : helper stdio `/tmp/cu.sh` (relancé ce jour — processus mort, FIFO sans lecteur) + clavier
  portail via pont Bionic ; consentement « Bureau à distance » opéré au clavier (recette E12 S3 :
  `Space` → `Tab`×3 focus « Partager » vérifié par feedback → `Enter`).

## Déroulé horodaté (Europe/Paris, 2026-12-28)

| # | Capture | Constat |
|---|---------|---------|
| 01 | `01-dashboard-base.png` | Cockpit rendu, rail 64 px à gauche, icône Réglages en bas du rail (fenêtre 785695211, pid 2662306). |
| 02 | `02-reglages-url-quotee.png` | **BUG-01 live** — config QUOTÉE sur disque ; fenêtre Réglages ouverte : champ « URL DE BASE DU SERVEUR » = `http://127.0.0.1:1234/v1` SANS guillemets littéraux ; modèle `qwen4-test` (guillemets simples strippés) ; bandeau + onglets conformes comp/EXPERIENCE.md l.23. Sans correctif : champ affichant `"http://…"` (F4 E08 S4). |
| 03 | `03-reglages-url-editee.png` | Édition live du champ URL (`http://10.0.0.9:9999/v1`, saisie clavier `type_text`) ; le fichier isolé réécrit en forme BRUTE : `url = http://10.0.0.9:9999/v1` (grep disque, ligne 4) — normalisation à la première édition, valeurs intactes. |
| 04 | `04-reglages-apres-redemarrage.png` | **BUG-02 live** — app relancée sur le même `XDG_CONFIG_HOME` ; champ URL = `http://10.0.0.9:9999/v1` strictement identique à la valeur saisie (round-trip Réglages = identité). |

## Verdicts

- BUG-01 : VÉRIFIÉ live (capture 02) + test `guillemets_strippes_au_chargement` (échoue sans correctif — preuve BUG-03 exécutée : strip retiré temporairement → 3 tests nouveaux FAILED, 290 existants verts).
- BUG-02 : VÉRIFIÉ live (captures 03→04) + `round_trip_apres_chargement_quote`.
- BUG-03 : VÉRIFIÉ (probe sans correctif ci-dessus).
- BUG-04 : 290 tests existants verts dont `aller_retour_persistance`, `url_searxng_aller_retour`,
  `serveurs_mcp_persistance_aller_retour` (lignes JSON `mcp_serveur` non touchées : valeur `{…}` → no-op) ;
  strip prouvé no-op sur valeur non quotée (`strip_guillemets_limites_defensives`).
- Suite : `cargo test -p bmad-ui` 293/0, `cargo build` 0 warning.

## Notes d'environnement

- Instance BMAStudio périmée d'une session antérieure (pid 2480297, fenêtre 785695185) laissée telle
  quelle — non touchée (pas de ce build).
- Consentement pointer : requis au premier geste souris du processus serveur helper ; accordé une fois,
  durable pour le processus (recette E12 S3 confirmée encore ce jour).
