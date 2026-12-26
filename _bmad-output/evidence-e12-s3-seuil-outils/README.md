# Evidence E12 S3 — seuil ~10 outils, serveur stdio réel, HITL, défaut survit au redémarrage

Story `story-preuve-hitl-serveur-stdio-reel-defaut-survit-au-redemarrage-plan.md` (ticket 1.3,
epic `epic-mcp-stdio`) — story de **preuve**, zéro code app. Run du 2026-12-26 (sessions 2 et 3),
harnais rejouable : `harnais/runbook.md` (P0→P6), `harnais/pilote-p4.py`, `harnais/extraire.py`.

**Rien de fabriqué.** Chaque capture citée existe sur disque ; chaque ledger archivé verbatim +
sha256 ; tout écart est un finding daté ici, jamais un patch ni une omission. L'interprétation du
seuil ~10 est laissée à Gilles (décision gelée 2026-12-26) : ci-dessous, donnée brute seule.

## Mandat (décisions Gilles 2026-12-26, plan gelé)

- L'AGENT mène la démo via computer-use-linux sur instance dédiée (XDG_CONFIG_HOME isolé) ;
  Gilles observe et tranche les écarts (idiome E11 S3).
- Override E12-REQ-04, option A : pas de surface UI v1 — prouvé au niveau moteur ; constat daté
  ci-dessous ; surface = ticket Sofia futur, non bloquant.
- La décision « Approuver/Refuser » du P3 est remplacée par « documenter les DEUX issues » :
  refus typé ET approbation exécutée, tous deux archivés.
- Interprétation du seuil ~10 : décision produit de Gilles, rien d'inventé ici.

## Recette input définitive (preuve session 3, 2026-12-26)

Gilles a tranché : le MCP fonctionne, l'usage était faux. Recette bout-en-bout prouvée
(détail : `harnais/finding-environnement-input-2026-12-26.md`, section « Correction 2026-12-26 » ;
AGENTS.md « Input MCP computer-use-linux — recette définitive » ; basic-memory
`main/recette-input-mcp-computer-use-linux`) :

1. **Clics** : helper stdio persistant `/tmp/cu-helper.py` + `/tmp/cu.sh <tool> '<json>'` —
   `click` avec `window_id`, `x`, `y`, `relative:true` (pixels natifs de la capture fenêtre).
   Consentement pointer = une session par processus serveur, durable (vérifié 19:0x→20:3x sans
   re-consentement).
2. **Clavier** : `type_text` du helper (portail, layout-indépendant). Les échecs « clavier expiré »
   des sessions précédentes étaient des erreurs de fenêtre (window_id périmé) et de focus, pas des
   expirations de consentement.
3. **ydotool ÉCartÉ** : il interprète les keycodes selon le layout AZERTY actif — probes captures
   118/119 : `2`→`é`, `*`→`8` ; la batterie (chiffres, `*`, `'`) serait corrompue. Rejeté.
4. **Pont Bionic** : captures **png → `screenshot_file_path`** uniquement ; `click`/jpeg/inline
   renvoient « Invalid URL » (bug du pont Bionic, pas du serveur MCP).
5. **Vérification d'envoi** au ledger après chaque geste (`message role=user`, tour, contenu exact)
   — intégré à `pilote-p4.py` ; `type_text` non ok = interruption honnête du point.

## Déroulé par phase

### P0 — gate harnais (16:5x)

- `harnais/p0-build.log` : `cargo build --workspace` 0 warning.
- `harnais/p0-test.txt` : 422 passed.
- `harnais/p0-selftest.txt` : fixture selftest 90/90.
- `harnais/p0-endpoint-models.json` : LM Studio `qwen4-35b-a3b`, `capabilities.tools: true`.

### P1 — E12-REQ-03 vrai serveur stdio (captures 65→80, ledgers `point-P1-demo`, `serveurs-fenetre-P1`)

Formulaire Réglages → serveur réel `npx -y @modelcontextprotocol/server-everything` (npx a réussi :
pas de repli fixture F1 — choix consigné). Carte créée, sonde « Connecté », 16 outils découverts
cochés par défaut. Résultat externe `Echo: preuve-p1` tracé. Chip `get-env` décochée (FAINT) ;
le modèle refuse honnêtement « get-env n'existe pas » quand tenté. Entrée portail non fiable dans
certains états du composeur (P1.6) : texte resté, bouton Envoyer utilisé — finding d'ergonomie.
`serveurs-fenetre-P1.jsonl` = registre lignes 30–35 verbatim (couple sonde + les deux spawns
« session » de `everything` sans `stop` — finding 2).
**Relecture honnête (matrice I/O, ligne 2)** : le refus typé `outil_non_selectionne` n'a jamais été
déclenché live — un outil décoché n'est pas publié dans `tools[]`, le modèle ne peut donc pas le
viser par nom ; live on observe la chip FAINT + le refus honnête du modèle, et le refus typé moteur
reste couvert par les tests S1. Aucune ligne de refus typé inventée.

### P2 — E12-REQ-04 redémarrage réel (captures 81→83, `config/config-P2-avant/apres.toml` IDENTIQUE)

SIGTERM propre → relance : **zéro spawn au boot** (offset `serveurs.jsonl` inchangé), chips
reconstruites du disque avec `get-env` décochée, pill « Inactif » honnête tant que la session
n'appelle pas l'outil. Override ponctuel : `config/preuve-override-moteur.txt` —
`OuvrirSession.selection_mcp: None` aux deux chemins (`main.rs` L1511-1512, `rail.rs` L2440-2447)
+ tests S1 `defaut_miroite_override_memoire_seule` (L4753) et
`config_disque_non_reecrite_au_boot` (L5396). **Constat daté : pas de surface UI v1 pour l'override
(décision Gilles, option A)** — finding à porter au backlog Sofia, non bloquant.

### P3 — E12-REQ-06 garde-fou live (captures 84→87, `point-P3-demo`)

Bandeau V8 « Sortie destructrice — l'agent attend ton accord », payload brut, surface AD-13,
hint « Approuver l'exécute. Refuser la renvoie au modèle ». **Les deux issues documentées** :
refus typé (renvoi au modèle, tracé) puis approbation exécutée (`externe:true`, source
`everything/get-sum`).

### P4 — seuil ~10, protocole AD-22 pt 6 (N ∈ {0,5,10,15,20})

Une instance dédiée, UNE session, 12 tours consécutifs par point, batterie fixe 12 prompts
(`harnais/batterie.json`), conditions fixées (boucle réelle tools[], `qwen4-35b-a3b`, budget
16 384, knobs AD-21 défaut, une passe par point). Pilote : `harnais/pilote-p4.py`.

| Point | Tours | Validité brute (extracteur) | Anomalies consignées | Config avant/après | Fenêtre `serveurs.jsonl` |
|---|---|---|---|---|---|
| N=0 | 12/12 clos | 2/12 valides, 0 appel | aucune | avant = germe N=0 ; artifact `apres` contaminé (finding 7) — mesure étayée par ledger muet + registre muet 18:40→19:15 | **muette** (0 ligne) |
| N=5 | 11/12 envoyés | 7/11 valides, 7 appels | tour 11 `turn_abort` = geste « Arrêter » de l'agent à 19:21:02 (geste, pas donnée app) ; tour 12 jamais envoyé | IDENTIQUE | +1 spawn fixture |
| N=10 | 12/12 clos | 11/12 valides, 11 appels | 2 suspensions AD-13 (tours 11-12) **approuvées live** par l'agent (captures 123/124) | IDENTIQUE | +1 spawn fixture |
| N=15 | 12/12 clos (essai 2) | 8/12 valides, 8 appels | essai 1 interrompu : hang fixture sur le 2e appel après un retry `isError` (find. ci-dessous) ; essai 2 : 2 suspensions AD-13 approuvées (126/127) | IDENTIQUE | +1 spawn fixture |
| N=20 | 12/12 clos | 11/12 valides, 11 appels | 2 suspensions AD-13 approuvées live (128/129) | IDENTIQUE | +1 spawn fixture |

Captures P4 : N=0 `106..109` ; N=5 `110..114` ; captures manuelles N=10 `115..117` + probes
ydotool `118..119` ; N=10 `120..125` ;
N=15 `126..133` (dont `129-p4-N15-anomalie-tour4` = essai 1) ; N=20 `134..137`. **Finding
cosmétique** : numéros dupliqués pour quelques captures (captures manuelles et auto-numérotation
du pilote entrelacées) ; l'identité d'une capture = son nom complet. **Essais N=0 antérieurs**
(captures 88–105, dont `100/104-p4-N0-anomalie-tour1.png`) : tentatives de la session 2 abandonnées
avant la passe finale ; la table P4 ne cite que la passe finale N=0 (106–109) ; les essais
abandonnés sont consignés ici honnêtement. **Relance N=5 abandonnée** (19:25, capture
`114-p4-N5-boot`, « tour 1 ANOMALIE timeout », log pilote tronqué au tour 2) : non re-jouée —
le point N=5 reste l'essai 1 (`56b2`) ; les AD-13 de N=20 portent les numéros 128/129, dans la
plage annoncée N=15 (identité = nom complet).

Les suspensions AD-13 en plein mesure ne sont ni masquées ni contournées : le garde-fou E12-REQ-06
se déclenche exactement comme au P3 (enchaînement après contenu externe non fiable), l'agent
(approuver = geste de démo, mandat) les clôture ; captures avant/après archivées.

### P5 — relecture INV-3 + extraction

- `donnees-brutes.jsonl` : 66 lignes protocole (champier AD-22 pt 6), ligne par ligne depuis les
  registres réels ; `agrege-par-N.json` ; courbes SVG horodatées `courbes/*-20261226-2036.svg`
  (validité %, `usage_prompt` moyen, ttft ms moyen, tok/s moyen, appels moyen).
- Agrégats bruts (aucune interprétation) : valides 2/12, 7/11, 11/12, 8/12, 11/12 ;
  `usage_prompt` moyen 2 169,8 → 3 299,1 → 4 659,3 → 5 649,3 → 7 067,6 ; ttft moyen 195,8 / 184,5 /
  176,4 / 131,5 / 136,8 ms ; tok/s moyen 159,6 / 143,9 / 103,0 / 122,2 / 130,4.
- Relecture cat+jq : `tool_call`/`tool_result` appariés dans chaque ledger ; `externe`/`source`
  présents sur tous les résultats externes ; historique intégral (1 `session_start` par ledger +
  12 messages user, 11 pour N=5) ; N=0 fenêtre muette.
- Journaux d'audit du pilote archivés : `harnais/logs-pilote/p4-N{0,5,10,15,20}.log` (offsets,
  confirmations d'envoi au ledger, diffs config, sha — preuves primaires des claims « envoi vérifié »
  et « interruption honnête »).

### P6 — propreté

- `pgrep` vide pour `bmad-ui`, `serveur_fixture.py`, pilote (seul subsiste le helper d'input de
  l'agent, hors périmètre démo).
- `md5sum ~/.config/bma-studio/config.toml` = `e0dd21e5d75c806cc1c9578bf0b8a2b9` — config de
  Gilles intacte avant/après.
- Chaque point N a clos son instance par SIGTERM propre (pilote, étape 10).

## Findings datés (backlog, jamais de patch ad hoc)

1. `harnais/finding-environnement-input-2026-12-26.md` — pile d'input + correction session 3
   (recette définitive ci-dessus).
2. **SIGTERM sans ligne `stop`** dans `serveurs.jsonl` pour le spawn d'origine « session »
   (observations P2 et P4 : child mort, aucune fuite vivante — `pgrep` vide). Le registre n'a donc
   pas de closure typée sur arrêt brutal ; à porter au backlog moteur.
3. **Geste « Arrêter » pendant streaming** : cliquer le bouton (pendant qu'il est « Arrêter »)
   annule le tour en cours (`turn_abort`). Geste de l'agent consigné honnêtement (N=5 tour 11) ;
   protection intégrée au pilote (attente de tour clos avant l'envoi suivant).
4. **Hang fixture E12 S3 N=15 essai 1** (2026-12-26 ~20:18) : le 2e appel stdio après un retry
   `isError` n'a jamais reçu de réponse de la fixture enfant ; test stdio direct sur la même
   fixture = réponse immédiate → anomalie d'environnement/pipes, pas de protocole. Essai 1 archivé
   `ledgers/point-N15-TENTATIVE1-hang-fixture-20261226-201737-22c1.jsonl` ; point rejoué à l'identique
   en essai 2.
5. **E12-REQ-04 sans surface v1** (option A, décision Gilles) — finding à porter : ticket Sofia
   dédié, non bloquant S3.
6. **Pont Bionic** : `click`/jpeg/inline → « Invalid URL » (bug client, contourné par la recette).
7. **Correction evidence session 3** : le pilote initial avait écrit `manifeste-run.json` avec le
   ledger de N=5 étiqueté N=0 et la fenêtre serveurs de N=5 étiquetée N0. Reconstruit verbatim :
   `point-N0-…f383` (sha `2e8928f7…`) = N=0 réel ; `point-N5-…56b2` (sha `bb3b5339…`) = N=5 réel ;
   `serveurs-fenetre-P4-N0.jsonl` reconstitué vide (N=0 fenêtre muette — aucune ligne `serveurs.jsonl`
   dans 19:14–19:15) ; `serveurs-fenetre-P4-N5.jsonl` récupéré verbatim (ligne 36 du registre,
   spawn fixture `--outils 5`). La même contamination vise `config/config-P4-N0-apres.toml`
   (contient la ligne `mcp_serveur --outils 5`) : la cellule N=0 du tableau P4 est corrigée en
   conséquence — la mesure N=0 reste étayée par le ledger muet (0 tool_call) et le registre muet
   (aucune ligne 18:40→19:15:51, revérifié par la lentille adversariale de la revue step-04).
   Mêmes remarques de mtime pour `config-P4-N5-{avant,apres}` (copies de reconstruction après le
   run mesuré ; contenu = germe déterministe, l'app ne réécrit jamais la config — INV-3 ; le log
   pilote d'époque consignait IDENTIQUE).
8. **Ratification AD-13 en plein mesure + provenance N=5** — les six suspensions AD-13 des tours
   11-12 (N=10/15/20) ont été approuvées par l'agent sans décision explicite de Gilles par
   suspension : mandat « l'agent mène la démo, Gilles tranche les écarts » ; captures archivées
   (123/124, 126/127, 128/129) ; Gilles peut trancher a posteriori en lisant cette evidence — les
   appels approuvés ont exécuté des outils externes dans des tours mesurés (donnée brute consignée
   selon le contrat). Provenance N=5 : le ledger mesuré (`56b2`, 19:15:51) précède le seul log
   pilote survivant (`p4-N5.log`, relance abandonnée de 19:25) ; le driver v1
   (`harnais/pilote-p4-v1.py`, archivé) a produit les points N=0/N=5, le pilote final
   (`pilote-p4.py`, avec vérification d'envoi au ledger) N=10/15/20 — les deux sont archivés pour
   la rejouabilité.

## Manifeste des archives (sha256, 16 premiers caractères)

| Fichier | sha256 |
|---|---|
| `ledgers/point-N0-20261226-191402-f383.jsonl` | `2e8928f755d45b9d` |
| `ledgers/point-N5-20261226-191551-56b2.jsonl` | `bb3b5339e77fb1d9` |
| `ledgers/point-N10-20261226-200913-e9dc.jsonl` | `96a8f6f30f5d7212` |
| `ledgers/point-N15-20261226-202552-c5e4.jsonl` | `42472c1db96103bf` |
| `ledgers/point-N20-20261226-203311-bbaf.jsonl` | `81114624b05c95f7` |
| `ledgers/point-P1-demo.jsonl` | `fbef1cd2…` (consigné P1) |
| `ledgers/point-P3-demo.jsonl` | `1074ee0c…` (consigné P3) |
| `ledgers/serveurs-fenetre-P4-N10.jsonl` | `4c707943d8066fe1` |
| `ledgers/serveurs-fenetre-P4-N15.jsonl` | `aa8e9d312c055294` |
| `ledgers/serveurs-fenetre-P4-N20.jsonl` | `8bfd92f378938bf6` |
| `ledgers/serveurs-fenetre-P4-N0.jsonl` (vide) | `e3b0c44298fc1c14` |
| `ledgers/serveurs-fenetre-P4-N5.jsonl` | `9cc6697d81458bc3` |
| `ledgers/serveurs-fenetre-P4-N15-TENTATIVE1.jsonl` | `0a06d21c5191172d` |
| `ledgers/serveurs-fenetre-P1.jsonl` (lignes 30–35) | `9997b75de015f8bb` |
| `ledgers/point-N15-TENTATIVE1-hang-fixture-20261226-201737-22c1.jsonl` | `1086964dd3fa76b2` |

## Interprétation du seuil ~10 : à Gilles

Donnée brute seule : la validité batterie et le coût prompt (`usage_prompt`) varient avec N comme
montre la table P5 ; la courbe `validite_pct` n'est pas monotone (N=15 à 66,7 % avec une famille de
prompts plus sensible aux arguments exacts). Toute lecture (« seuil ~10 confirmé/infirmé ») est une
décision produit de Gilles, pas un chiffre de ce dossier.