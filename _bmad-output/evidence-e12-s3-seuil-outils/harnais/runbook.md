# Runbook — preuve hitl E12 S3 : serveur stdio réel, défaut au redémarrage, seuil ~10 mesuré

**Story** : `story-preuve-hitl-serveur-stdio-reel-defaut-survit-au-redemarrage` (E12-REQ-03/04/06, INV-1/2/3).
**Protocole** : AD-22 point 6 (decision-record-externals-p5). **Idiomme evidence** : E11 S3
(`_bmad-output/evidence-e11-s3-survie-compactage/README.md`). **Règle visuelle** : AGENTS.md du dépôt.

**Décisions gelées (Gilles 2026-12-26)** :
- **Mandat** : l'AGENT mène la démo via computer-use-linux sur l'instance DÉDIÉE ; Gilles observe et
  tranche les écarts (idiome E11 S3). La formulation « Gilles mène la démo » de la story est un
  reliquat — le README d'evidence consigne ce mandat.
- **Override ponctuel (E12-REQ-04), option A** : pas de surface UI d'override en v1 ; E12-REQ-04
  prouvé au niveau moteur (test S1 existant + absence structurelle de chemin d'écriture) ; la démo
  hitl couvre redémarrage réel + diff config ; le constat « pas de surface v1 » = finding daté à
  l'evidence ; la surface sera un ticket Sofia dédié, non bloquant.

**Conventions du dossier** : `$E` = `_bmad-output/evidence-e12-s3-seuil-outils/` (chemin absolu :
`/home/gilles/Documents/ProjetsAI/BMAD-UX/_bmad-output/evidence-e12-s3-seuil-outils`). Racine projet
= workspace (`/home/gilles/Documents/ProjetsAI/BMAD-UX`) : ledgers démo sous `_bmad-output/chat/`
(gitignoré), `serveurs.jsonl` sous `_bmad-output/mcp/` (append-only, déjà peuplé S1/S2 — 29 lignes,
sha256 `1f4de32211581123af831395090d5a32d0f142e16cc5136fb6f8cf8fc95b8e53` au 2026-12-26 16:53).

**État pré-démo consigné** (`harnais/` + `config/`) : `serveurs.jsonl` 29 lignes (copie AVANT +
sha256), `_bmad-output/chat/` = 12 fichiers (`chat-AVANT-demo.txt`), config Gilles md5
`e0dd21e5d75c806cc1c9578bf0b8a2b9` (`config/config-gilles-md5-AVANT.txt`) — **JAMAIS touchée ni
pilotée** ; aucune instance BMAStudio vivante au départ (`ps` vide, 16:53).

---

## 1. Prérequis (vérifiés au gate P0)

- `cargo build --workspace` + `cargo test --workspace` verts, zéro warning (logs `harnais/`).
- Fixture selftest OK sur les 5 points de mesure (`harnais/p0-selftest.txt`, 90/90).
- LM Studio joignable : `curl -s http://100.122.213.77:1234/v1/models` → `qwen4-35b-a3b`,
  `capabilities.tools: true` (réponse archivée `harnais/p0-endpoint-models.json`).
- computer-use-linux : routes d'entrée portal + fenêtre gnome-shell vérifiées (`doctor`), capture
  vérifiée à la première capture réelle.
- Registre npm joignable pour `npx -y @modelcontextprotocol/server-everything` (serv 2.5.1 vérifié
  le 2026-12-26) — sinon **repli fixture documenté** (§ P1, chemin d'échec F1).

## 2. Recette instance dédiée (chaque phase/lancement)

Isolation DOUBLE : config par `XDG_CONFIG_HOME` isolé ; ledgers/`serveurs.jsonl` sous la racine
projet (idiome E11 S3 — workspace). L'instance de Gilles n'est jamais pilotée : ciblage par PID.

```sh
E=$PWD/_bmad-output/evidence-e12-s3-seuil-outils
# 1. Germer la config isolée (bloc §2.1 matérialisé dans instance/germer-config.py).
python3 $E/instance/germer-config.py $E/instance/xdg-config/bma-studio/config.toml [--outils N]
# 2. Snapshot config AVANT + offset serveurs.jsonl + listing chat.
cp $E/instance/xdg-config/bma-studio/config.toml $E/config/config-<phase>-avant.toml
wc -l < _bmad-output/mcp/serveurs.jsonl   # offset J0 (zéro spawn au boot = offset inchangé)
ls _bmad-output/chat/ | wc -l             # base de détection du ledger démo
# 3. Lancer (binaire FRAIS — le piège S2 : cargo test ne relink pas target/debug/bmad-ui).
setsid nohup env XDG_CONFIG_HOME=$E/instance/xdg-config \
  ./target/debug/bmad-ui "$PWD" > $E/instance/instance.log 2>&1 &
echo $! > $E/instance/instance.pid        # PID suivi pour SIGTERM + cibles fenêtre
# 4. Fenêtre : list_windows → titre « BMAStudio » + pid du fichier .pid (JAMAIS par titre seul si
#    une autre instance existe ; ici ps vérifié vide avant chaque lancement).
```

### 2.1 Germe de config (`instance/germer-config.py`, matérialisé à l'exécution — choix consigné)

Écrit la config plate `$XDG_CONFIG_HOME/bma-studio/config.toml` : semence url/modèle/timeout +
knobs AD-21 défaut (93,75 / hybride / automatique / 16 384 — idem config Gilles hors MCP) ; avec
`--outils N`, une ligne `mcp_serveur = <JSON ServeurMcpMiroir>` dont le **cache est généré du
`tools/list` RÉEL de la fixture** (même forme que ce que l'app écrit : serde `ServeurMcpMiroir`,
tous les outils cochés). Le germe n'écrit JAMAIS `~/.config` (config Gilles).

```python
#!/usr/bin/env python3
"""Germe config instance dédiée E12 S3 — voir runbook §2.1. Zéro écriture hors chemin donné."""
import json, os, signal, subprocess, sys

URL = "http://100.122.213.77:1234/v1"
MODELE = "qwen4-35b-a3b"
PY = "/usr/bin/python3"
RACINE = "/home/gilles/Documents/ProjetsAI/BMAD-UX"
FIXTURE = os.path.join(RACINE, "_bmad-output/evidence-e12-s3-seuil-outils/harnais/serveur_fixture.py")

def base():
    return ("# Config DEDIÉE E12 S3 — instance isolée (XDG_CONFIG_HOME). La config de Gilles "
            "(~/.config/bma-studio/config.toml) n'est jamais écrite par ce germe.\n"
            f"url = {URL}\ncle_api = \ntimeout_s = 30\nmodele = {MODELE}\n"
            "seuil_compactage = 93.75\nmethode_compactage = hybride\n"
            "compactage_automatique = 1\nbudget_calibre = 16384\nurl_searxng = \n")

def tools_list(nombre):
    """Cache RÉEL : initialize + tools/list contre la fixture (--outils N)."""
    p = subprocess.Popen([PY, FIXTURE, "--outils", str(nombre)],
                         stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
    def send(m):
        p.stdin.write(json.dumps(m, ensure_ascii=False) + "\n"); p.stdin.flush()
    send({"jsonrpc": "2.0", "id": 1, "method": "initialize",
          "params": {"protocolVersion": "2025-06-18", "capabilities": {},
                     "clientInfo": {"name": "germe", "version": "0"}}})
    p.stdout.readline()
    send({"jsonrpc": "2.0", "method": "notifications/initialized"})
    send({"jsonrpc": "2.0", "id": 2, "method": "tools/list", "params": {}})
    outils = json.loads(p.stdout.readline())["result"]["tools"]
    p.send_signal(signal.SIGTERM)
    try: p.wait(timeout=3)
    except subprocess.TimeoutExpired: p.kill()
    return outils

def ligne_serveur(nombre):
    outils = tools_list(nombre)
    miroir = {"nom": "fixture",
              "commande": f"{PY} {FIXTURE} --outils {nombre}",
              "outils_coches": [o["name"] for o in outils],
              "outils_decouverts": [{"nom": o["name"], "description": o.get("description", ""),
                                     "schema": o["inputSchema"]} for o in outils]}
    return "mcp_serveur = " + json.dumps(miroir, ensure_ascii=False, separators=(",", ":")) + "\n"

chemin = sys.argv[1]
nombre = int(sys.argv[sys.argv.index("--outils") + 1]) if "--outils" in sys.argv else None
os.makedirs(os.path.dirname(chemin), exist_ok=True)
contenu = base() + (ligne_serveur(nombre) if nombre else "")
with open(chemin, "w", encoding="utf-8") as f:
    f.write(contenu)
print(f"config germée : {chemin}" + (f" (fixture --outils {nombre})" if nombre else " (baseline N=0, zéro serveur)"))
```

### 2.2 Gestes UI — leçons d'environnement (E11 S3 + revue visuelle E12 S2, consignées)

- `type_text`/`press_key` via route portal ; **ASCII seul** (pas d'accents, pas U+2014) — la
  batterie est écrite sans accents pour ça ; troncature possible ~70 caractères → vérifier par
  capture + renvoi si besoin (prompts ≤ 63 caractères).
- Clics/drag en **pixels absolus desktop** (pas fenêtre) ; **`screenshot_after` sur CHAQUE geste**
  (un geste enchaîné sur deux est avalé — reprise consignée, jamais un écart app).
- Entrée = **Envoyer** dans le composeur (`W_HINT_COMPOSER` : « Entrée envoie · Maj+Entrée :
  nouvelle ligne ») ; Échap referme les couches ; wheel scrolle seulement pointé sur la colonne
  scrollable ; défocaliser un champ texte avant de scroller.
- Panneau nouvelle conversation = **singleton** (finding E11-S3-F1) : un choix d'agent par
  instance — la recette ci-dessus ouvre UNE conversation par instance (une par point N).
- Agent des sessions de mesure/démo : **Sofia (bmad-agent-po)**, FIXE pour tous les points (même
  agent à tout N = comparaison juste ; comportement outillé réel prouvé E11 S3). Choix consigné,
  non interprété ici.
- **2026-12-26 — pile d'input de ce poste cassée** : dialog mutter « Bureau à distance »
  (consentement RemoteDesktop) par requête portal ; XTEST ignoré par XWayland/mutter ; XSendEvent
  ignoré par egui ; mapping du clic portal non fiable. Matrice des routes + preuves : voir
  `harnais/finding-environnement-input-2026-12-26.md`. Lire CE finding avant tout geste d'input.

## 3. Discipline preuve (toutes phases)

- Captures `captures/NN-*.png` — Numérotation CONTINUE sur tout le run (00, 01, …), `screenshot_after`
  systématique ; chaque capture citée dans le README doit EXISTER sur disque.
- Config snapshottée AVANT/APRÈS chaque phase (`config/config-<phase>-{avant,apres}.toml`) + `diff`
  consigné (attendu : identique — l'app ne réécrit la config que sur édition explicite).
- `serveurs.jsonl` : offset noté avant/après chaque phase ; lignes de la fenêtre démo archivées
  verbatim (`ledgers/serveurs-fenetre-P<phase>.jsonl` + sha256) — append-only, rien réécrit.
- Ledgers démo identifiés au premier `Envoyer` (fichier le plus récent de `_bmad-output/chat/`),
  copiés verbatim + sha256 dans `ledgers/`.
- Aucun échec masqué : tour en échec typé = donnée consignée ; repli npx = choix consigné ; geste
  manqué = consigné comme tel. **Rien de fabriqué** (idiome E11 S3).
- Zéro code app : tout écart constaté part au backlog (finding daté), jamais de patch ad hoc.

## 4. Phases

### P0 — gate harnais

1. `cargo build --workspace 2>&1 | tee harnais/p0-build.log` → succès, zéro warning.
2. `cargo test --workspace 2>&1 | tee harnais/p0-test.txt` → tout vert.
3. `python3 harnais/serveur_fixture.py --selftest | tee harnais/p0-selftest.txt` → 90/90, exit 0.
4. `curl -s http://100.122.213.77:1234/v1/models > harnais/p0-endpoint-models.json` → `tools:true`.
5. `ps` vide de BMAStudio ; md5 config Gilles consigné (déjà fait — `config/`).
6. Vérifier la route de capture : première capture réelle (`captures/00-*.png`) avant tout geste.

### P1 — E12-REQ-03 : vrai serveur stdio ajouté via le formulaire

Instance : germe baseline (SANS serveur) → lancer → capture boot (`NN`).
1. **INV-1 boot** : offset `serveurs.jsonl` inchangé au boot (capture catalogue + `wc -l`).
2. Sessions → « ＋ Nouvelle conversation » → **Sofia** → capture (composer actif).
3. Réglages (engrenage) → onglet « Serveurs MCP » → capture (état vide honnête).
4. « ＋ Ajouter un serveur MCP… » → nom `everything`, commande
   `npx -y @modelcontextprotocol/server-everything` → « Connecter » → sonde immédiate :
   capture dot pulsé → carte **Connecté** + chips cochées par défaut (capture).
   - **Chemin d'échec F1** : sonde npx échoue (registre/startup > 30 s) → repli **fixture**
     (nom `fixture`, commande `python3 …/serveur_fixture.py --outils 20`, ajout par le même
     formulaire) — le choix réellement fait + la cause sont CONSIGNÉS (jamais un échec masqué).
5. Trace : fenêtre `serveurs.jsonl` (spawn → stop{sonde_ok}) archivée + sha256 ; snapshot config
   APRÈS ajout (ligne `mcp_serveur` écrite par l'UI, coches = tous les noms).
6. **Outils exposés à une session** : dans la session Sofia ouverte, demander un appel d'outil réel
   (ex. `echo`/`add` du serveur ajouté) → résultat externe marqué (capture + lignes ledger
   `externe:true` + `source`). Premier `Envoyer` → le ledger démo naît (capture + nom consigné).
7. **Décocher un outil le retire de la session** : Réglages → décocher une chip (ex. `add`) →
   capture (barrée FAINT) → miroir `ConfigurerMcp` → retour session → redemander l'appel de
   l'outil décoché (« refais l'appel add avec 3+4 ») :
   - refus tenté → refus typé `outil_non_selectionne` tracé (tool_call+tool_result, capture +
     lignes ledger) ;
   - le modèle ne tente pas l'appel → consigner honnêtement (le mécanisme est prouvé au niveau
     moteur S1 ; la démo live rapporte ce que le modèle a réellement fait — rien d'inventé).
8. Config APRÈS phase (diff vs avant = la ligne `mcp_serveur` + coches modifiées — écriture UI
   légitime, tracée) ; **SIGTERM** instance → lignes `stop` tracées → `ps` vide.

### P2 — E12-REQ-04 : redémarrage réel, défaut relu du disque

Instance : même config que P1 (le serveur ajouté y est) → **SIGTERM propre** (déjà fait en P1.8 ;
sinon : tuer l'instance existante, tracer les lignes `stop`).
1. Snapshot config AVANT redémarrage. Relancer la même recette (§2) → capture boot.
2. **Zéro spawn au boot** : offset `serveurs.jsonl` inchangé entre lancement et ouverture de
   l'onglet (INV-1 : le redémarrage ne fait que relire la config miroitée).
3. Réglages → « Serveurs MCP » : cartes reconstruites du disque — **chips cochées reconstruites**
   (capture) ; dot : FAINT « Jamais testé » puis sonde Explorer → pulsé → « Connecté » (captures) ;
   pill Inactif honnête pendant la sonde terminée (INV-2).
4. **Diff config AVANT/APRÈS identique** (le redémarrage + l'exploration n'écrivent rien).
5. **Override ponctuel — niveau moteur (option A, décision Gilles 2026-12-26)** : pas de surface v1
   — preuve structurelle : `OuvrirSession.selection_mcp: None` aux deux chemins (`bmad-ui/src/main.rs`
   L1506-1512 + `bmad-ui/src/rail.rs` L2440-2447) + test S1 de non-réécriture (relecture disque) —
   citations archivées (`config/preuve-override-moteur.txt` : extraits grep + nom du test S1).
   **Finding daté** au README : « pas de surface override v1 » (constat, jamais inventé) ; surface =
   ticket Sofia dédié, non bloquant.
6. SIGTERM instance → tracé `stop` → `ps` vide.

### P3 — E12-REQ-06 : garde-fou observé live (taint du tour → approbation V8)

Instance : relance avec la config P1/P2 (le serveur ajouté y est). Session Sofia neuve.
1. Prompt forçant DEUX appels dans le MÊME tour, le premier externe :
   « Appelle l'outil echo avec le message test, puis appelle l'outil add avec 2 et 2. »
   (le serveur réellement configuré — `everything` ou repli `fixture` — pourvoit echo + add).
2. Le résultat d'outil externe entre au tour (appel k) → le tour est tainted → l'appel ultérieur du
   même tour suspend en **`ApprobationRequise`** : capture PENDANT le bandeau V8 — titre figé
   « Sortie destructrice — l'agent attend ton accord », payload rendu TEL QUEL
   (« enchaînement après contenu externe non fiable : <source> », surface AD-13), boutons
   « Approuver »/« Refuser », ligne d'honnêteté figée, hint « Le tour attend ton accord… ».
3. **Décision de Gilles** (mandat) : exécuter OU refuser — consignée avec captures avant/pendant/après :
   - « Approuver » → l'appel s'exécute, résultat externe marqué (`externe`/`source` au ledger) ;
   - « Refuser » → refus typé `refus_utilisateur` retourné au modèle + ligne FAINT figée
     « Refus transmis au modèle — l'appel n'a pas été exécuté. ».
4. Si le modèle n'enchaîne pas deux appels dans le même tour : consigner la tentative, reformuler
   une fois (« dans le même tour, appelle aussi… ») ; si toujours pas → **finding daté** (le
   mécanisme taint est prouvé par les tests S1 ; la démo live rapporte l'observation réelle — le
   taint se réinitialise à chaque tour utilisateur, un nouvel Envoyer ne peut pas porter l'ancien
   taint).
5. Captures + lignes ledger du tour (tool_call/tool_result, `externe`/`source`, statut d'approbation) ;
   SIGTERM instance → tracé → `ps` vide.

### P4 — Seuil ~10 : protocole AD-22 point 6 (N ∈ {0, 5, 10, 15, 20})

Pour CHAQUE point N, dans l'ordre {0, 5, 10, 15, 20} — **une instance dédiée, UNE session, 12 tours
consécutifs** (l'historique s'accumule ; le compactage peut se déclencher — c'est mesuré) :

1. `ps` vide (instance précédente sous SIGTERM, tracé) ; germe config :
   - N=0 : `germer-config.py <chemin>` (baseline — AUCUN serveur MCP, zéro spawn, INV-1) ;
   - N>0 : `germer-config.py <chemin> --outils N` (fixture, cache réel, tous cochés).
2. Snapshot config (`config/config-P4-N<N>-avant.toml` = le germe) + offset `serveurs.jsonl`.
3. Lancer l'instance → capture boot → **offset inchangé** (zéro spawn au boot).
4. Sessions → « ＋ Nouvelle conversation » → **Sofia** → capture d'ouverture.
5. Les **12 prompts de `harnais/batterie.json` dans l'ordre** (même batterie à chaque N) :
   `type_text` (ASCII, vérifier par capture) + **Entrée** ; `screenshot_after` à chaque geste
   (session 3 : le pilote final remplace le screenshot_after de chaque geste par la vérification
   d'envoi au ledger — `message role=user`, tour, contenu exact — et ne capture que premier
   streaming / dernier tour / anomalies ; voir README §P4 et `harnais/pilote-p4.py`) ;
   captures minimales par point : premier streaming, dernier tour achevé, toute anomalie.
   Un tour en échec typé (ex. `flux_budget`) = **donnée consignée, jamais masqué ni relancé pour
   « nettoyer »** — le prompt suivant continue la batterie.
6. Après le tour 12 : ledger du point = fichier le plus récent de `_bmad-output/chat/` → nom
   consigné → copie verbatim `ledgers/point-N<N>-<nom>` + sha256.
7. Snapshot config APRÈS (`config-P4-N<N>-apres.toml`) → **diff identique au germe** (rien réécrit
   pendant la mesure — INV-3).
8. SIGTERM instance → lignes `serveurs.jsonl` de la fenêtre (spawn session au premier appel d'outil
   MCP, stop{app_exit}) → copie fenêtre + sha256 (`ledgers/serveurs-fenetre-P4-N<N>.jsonl`) ;
   N=0 : fenêtre MUETTE (aucune ligne — baseline).
9. Mettre à jour `manifeste-run.json` (racine d'evidence) :
   `{"run": "...", "points": [{"N": N, "ledger": "ledgers/point-N<N>-<nom>", "config": "config/config-P4-N<N>-apres.toml"}]}`.

Conditions fixées (rappel protocole) : boucle réelle (tools[] publiés), `qwen4-35b-a3b` servi par
LM Studio, budget 16 384, knobs AD-21 défaut, une passe par point, batterie fixe, agent Sofia fixe.

### P5 — Relecture INV-3 + extraction + evidence

1. **Extraction** : `python3 harnais/extraire.py --manifeste manifeste-run.json --batterie
   harnais/batterie.json --sortie .` → `donnees-brutes.jsonl` (champier du contrat AD-22 pt 6),
   `agrege-par-N.json`, 5 courbes SVG horodatées `courbes/`.
2. **Relecture ledgers démo** (`cat` + jq) par point et pour P1/P3 :
   - couples `tool_call`/`tool_result` corrélés (`{tour,appel}`), comptes égaux ;
   - résultats MCP marqués : `externe:true` + `source` présents sur chaque `tool_result` externe ;
   - extraits bornés (une ligne ≤ 200 caractères) — jamais de contenu intégral ;
   - historique intégral : `session_start` → messages user/assistant (12 par point) → `session_end`
     (ou arrêt honnête tracé) ; `v:1` partout ; lignes corrompues = 0 attendu (defensité quand même).
3. **Relecture `serveurs.jsonl`** : une ligne `stop` PAR processus né (spawn/stop appariés par pid),
   raisons typées, `commande` joinée en texte ; préfixe AVANT-demo INTACT (compte sha256 sur les 29
   premières lignes) — append-only prouvé.
4. Archives : copies verbatim + `manifest-evidence.txt` (sha256 de chaque fichier d'evidence, idiom
   E11 S3).
5. **README.md** (racine d'evidence, idiom E11 S3) : mandat + décisions gelées ; harnais (logs P0) ;
   déroulé par phase avec captures datées ; « Prouvé live (avec preuve) » par AC ; findings datés
   localisés (dont « pas de surface override v1 ») ; interprétation du seuil LAISSÉE À GILLES ;
   « Rien de fabriqué » (chaque capture citée existe, chaque ligne ledger citée provient des copies
   archivées, commande zéro-code reproductible).

### P6 — Propreté

1. `ps` vide de BMAStudio + fixture (SIGTERM de la dernière instance tracé).
2. Config dédiée re-diffée identique au dernier état consigné.
3. `md5sum ~/.config/bma-studio/config.toml` = `e0dd21e5d75c806cc1c9578bf0b8a2b9` (inchangé).
4. Aucun serveur ni watcher laissé vivant (`pgrep -f bmad-ui` / `serveur_fixture.py` vides).

## 5. Points de décision Gilles (mandat)

| Phase | Décision | Conséquence consignée |
|---|---|---|
| P1 | Repli fixture si npx échoue (F1) | choix réellement fait + cause au README |
| P3 | Approbation : « Approuver » ou « Refuser » | issue + captures + ligne ledger |
| Toute phase | Écart visuel/fonctionnel constaté | finding daté localisé → backlog, jamais de patch |
| P5 | Interprétation du seuil ~10 | donnée brute seule — décision produit de Gilles |

## 6. Chemins d'échec (récapitulatif)

- **F1 npx** : sonde > 30 s ou échec → repli fixture (même formulaire), choix consigné.
- **Tour en échec typé** (P4) : `turn_error` au ledger = donnée ; batterie poursuivie.
- **Geste avalé** : `screenshot_after` partout ; reprise re-mesurée, consignée comme geste manqué.
- **`type_text` troncature** : capture de vérification + renvoi si besoin.
- **Modèle n'enchaîne pas (P3)** : finding daté — le mécanisme reste prouvé au niveau moteur S1.
- **Processus survivant** (P6) : finding, jamais omis.