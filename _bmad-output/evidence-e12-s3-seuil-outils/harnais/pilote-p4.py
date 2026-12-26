#!/usr/bin/env python3
"""Pilote P4 E12 S3 — un point N par exécution : germe, lancement, 12 tours, archives, SIGTERM.

Recette input définitive (session 3, preuve E12 S3 ; AGENTS.md + basic-memory
main/recette-input-mcp-computer-use-linux) : clics ET clavier via le helper stdio persistant
(consentements portail par processus serveur ; type_text layout-indépendant — ydotool ÉCartÉ :
il interprète les keycodes en AZERTY, captures 118/119 : `2`→`é`, `*`→`8`, batterie inacceptable).
Envoi vérifié au ledger (message user, tour, contenu exact) ; type_text non ok = interruption
honnête du point, jamais de donnée fabriquée.
"""
import json, os, subprocess, sys, time, glob, re

RACINE = "/home/gilles/Documents/ProjetsAI/BMAD-UX"
E = os.path.join(RACINE, "_bmad-output/evidence-e12-s3-seuil-outils")
CU = "/tmp/cu.sh"
N = int(sys.argv[1])
LOG = open(f"/tmp/p4-N{N}.log", "a", buffering=1)

def log(*a): LOG.write(" ".join(str(x) for x in a) + "\n")

def sh(cmd, timeout=120):
    r = subprocess.run(cmd, shell=True, capture_output=True, text=True, timeout=timeout)
    return r.stdout.strip()

import threading
_fid = [0]
def cu(tool, args, timeout=180):
    """Appel direct au helper via sa FIFO (pas de shell : les prompts contiennent des apostrophes)."""
    if not os.path.exists("/tmp/cu-in"):
        try: os.mkfifo("/tmp/cu-in")
        except Exception: pass
    _fid[0] += 1
    rid = f"p4{int(time.time()*1000)}{_fid[0]}"
    resp = f"/tmp/cu-resp-{rid}.json"
    with open("/tmp/cu-in", "w") as f:
        f.write(json.dumps({"rid": rid, "name": tool, "arguments": args}, ensure_ascii=False) + "\n")
        f.flush()
    t0 = time.time()
    while time.time() - t0 < timeout:
        if os.path.exists(resp):
            out = open(resp).read()
            os.remove(resp)
            try:
                m = json.loads(out)
                sc = m.get("result", {}).get("structuredContent", {})
                return sc.get("ok", False), out
            except Exception:
                return False, out
        time.sleep(0.1)
    return False, '{"error":"timeout"}' 

def next_cap():
    nums = [int(re.search(r"(\d+)-", os.path.basename(p)).group(1)) for p in glob.glob(os.path.join(E, "captures", "*.png")) if re.search(r"(\d+)-", os.path.basename(p))]
    return (max(nums) + 1) if nums else 0

def cap(name):
    n = next_cap()
    path = os.path.join(E, "captures", f"{n}-{name}.png")
    return n, path

def turn_ended_count(ledger):
    c = 0
    if os.path.exists(ledger):
        for line in open(ledger):
            try:
                k = json.loads(line).get("kind")
                if k in ("turn_done", "turn_abort", "turn_error"): c += 1
            except Exception: pass
    return c

def turn_done_count(ledger):
    c = 0
    if os.path.exists(ledger):
        for line in open(ledger):
            try:
                if json.loads(line).get("kind") == "turn_done": c += 1
            except Exception: pass
    return c

def _main():
    pass

log(f"=== P4 point N={N} demarre {time.strftime('%H:%M:%S')} ===")
# tuer l'instance précédente si vivante
try:
    oldpid = int(open(os.path.join(E, "instance/instance.pid")).read().strip())
    sh(f"kill -TERM {oldpid} 2>/dev/null; sleep 2")
    log("ancienne instance tuer:", oldpid)
except Exception as e:
    log("pas d'ancienne instance:", e)
cfg = os.path.join(E, "instance/xdg-config/bma-studio/config.toml")
# 1. germe
if N == 0:
    sh(f"python3 {E}/instance/germer-config.py {cfg}")
else:
    sh(f"python3 {E}/instance/germer-config.py {cfg} --outils {N}")
sh(f"cp {cfg} {E}/config/config-P4-N{N}-avant.toml")
# 2. offset avant
off0 = int(open(os.path.join(RACINE, "_bmad-output/mcp/serveurs.jsonl")).read().count("\n"))
log("offset avant:", off0)
# 3. lancement
sh(f"cd {RACINE} && setsid nohup env XDG_CONFIG_HOME={E}/instance/xdg-config ./target/debug/bmad-ui {RACINE} > {E}/instance/instance-p4-N{N}.log 2>&1 & echo $! > {E}/instance/instance.pid")
time.sleep(5)
pid = open(os.path.join(E, "instance/instance.pid")).read().strip()
log("pid:", pid)
# 4. window id via list_windows
ok, out = cu("list_windows", {})
m = json.loads(out)
wins = (m.get("result", {}).get("structuredContent") or {}).get("windows")
if wins is None:
    try:
        wins = json.loads(m["result"]["content"][0]["text"]).get("windows")
    except Exception:
        wins = []
win = [w for w in wins if w.get("title") == "BMAStudio" and w.get("pid") == int(pid)]
if not win:
    win = [w for w in wins if w.get("title") == "BMAStudio"]
W = win[0]["window_id"]
log("window_id:", W)
# 5. capture boot
n, path = cap(f"p4-N{N}-boot")
cu("screenshot", {"window_id": W, "screenshot_file_path": path})
log("capture boot:", n, path)
# 6. offset après boot (zéro spawn)
off1 = int(open(os.path.join(RACINE, "_bmad-output/mcp/serveurs.jsonl")).read().count("\n"))
log("offset après boot:", off1, "(inchangé)" if off1 == off0 else "(CHANGÉ !)")
# 7. nouvelle session Sofia
cu("click", {"window_id": W, "x": 31, "y": 261, "relative": True}); time.sleep(0.8)
cu("click", {"window_id": W, "x": 881, "y": 153, "relative": True}); time.sleep(0.8)
cu("click", {"window_id": W, "x": 390, "y": 411, "relative": True}); time.sleep(1.2)
n, path = cap(f"p4-N{N}-session-ouverte")
cu("screenshot", {"window_id": W, "screenshot_file_path": path})
log("capture session:", n)
# 8. batterie
b = json.load(open(os.path.join(E, "harnais/batterie.json")))
prompts = [p["texte"] for p in (b if isinstance(b, list) else b.get("prompts"))]
chat_dir = os.path.join(RACINE, "_bmad-output/chat")
before = set(os.listdir(chat_dir))
ledger = None
for i, ptext in enumerate(prompts):
    if i > 0 and ledger is not None:
        # le tour précédent doit être clos avant d'ouvrir le composeur (bouton Arrêter pendant streaming)
        t0 = time.time()
        while time.time() - t0 < 60:
            if turn_ended_count(ledger) >= i:
                break
            time.sleep(2)
        else:
            log(f"tour {i+1}: ENVOI SAUTÉ (tour {i} toujours en cours — protection Arrêter)")
            n, path = cap(f"p4-N{N}-skip-envoi-tour{i+1}")
            cu("screenshot", {"window_id": W, "screenshot_file_path": path})
            continue
    cu("click", {"window_id": W, "x": 615, "y": 683, "relative": True}); time.sleep(0.6)
    # Clavier définitif : type_text du helper (portail, layout-indépendant).
    ok, out = cu("type_text", {"window_id": W, "text": ptext}, timeout=60)
    if not ok:
        log(f"tour {i+1}: type_text NON OK — interruption honnête du point — {out[:300]}")
        n, path = cap(f"p4-N{N}-type-text-refuse-tour{i+1}")
        cu("screenshot", {"window_id": W, "screenshot_file_path": path})
        break
    time.sleep(0.4)
    cu("click", {"window_id": W, "x": 960, "y": 683, "relative": True})
    if ledger is None:
        t0 = time.time()
        while time.time() - t0 < 30:
            new = [f for f in os.listdir(chat_dir) if f not in before]
            if new:
                ledger = os.path.join(chat_dir, max(new, key=lambda f: os.path.getmtime(os.path.join(chat_dir, f))))
                break
            time.sleep(1)
    log(f"tour {i+1}/12 envoyé: {ptext[:50]}")
    # Vérification d'envoi (preuve, jamais supposé) : message user au ledger, tour i+1, contenu exact.
    if ledger is not None:
        t0 = time.time(); confirmed = False
        while time.time() - t0 < 25:
            for line in open(ledger):
                try: d = json.loads(line)
                except Exception: continue
                if (d.get("kind") == "message" and d.get("role") == "user"
                        and d.get("tour") == i + 1
                        and str(d.get("contenu", "")).strip() == ptext.strip()):
                    confirmed = True; break
            if confirmed: break
            time.sleep(2)
        log(f"tour {i+1}: envoi confirmé au ledger" if confirmed else f"tour {i+1}: ENVOI NON CONFIRMÉ — donnée consignée")
        if not confirmed:
            n, path = cap(f"p4-N{N}-envoi-non-confirme-tour{i+1}")
            cu("screenshot", {"window_id": W, "screenshot_file_path": path})
    if i == 0:
        time.sleep(4)
        n, path = cap(f"p4-N{N}-premier-streaming")
        cu("screenshot", {"window_id": W, "screenshot_file_path": path})
        log("capture premier streaming:", n)
    t0 = time.time()
    done = False
    while time.time() - t0 < 420:
        if ledger and turn_done_count(ledger) >= i + 1:
            done = True; break
        # arrêt honnête aussi (turn_abort) = tour clos
        if ledger and turn_ended_count(ledger) >= i + 1:
            done = True; break
        time.sleep(2)
    log(f"tour {i+1}: turn_done={done}" + ("" if done else " (ANOMALIE timeout)"))
    if not done:
        n, path = cap(f"p4-N{N}-anomalie-tour{i+1}")
        cu("screenshot", {"window_id": W, "screenshot_file_path": path})
if ledger:
    log("ledger:", os.path.basename(ledger))
    import shutil, hashlib
    dest = os.path.join(E, "ledgers", f"point-N{N}-{os.path.basename(ledger)}")
    shutil.copy(ledger, dest)
    log("sha256 ledger:", sh(f"sha256sum {dest} | cut -c1-16"))
else:
    log("ANOMALIE: aucun ledger créé")
n, path = cap(f"p4-N{N}-dernier-tour")
cu("screenshot", {"window_id": W, "screenshot_file_path": path})
log("capture dernier tour:", n)
# 9. config après + diff
sh(f"cp {cfg} {E}/config/config-P4-N{N}-apres.toml")
d = sh(f"diff {E}/config/config-P4-N{N}-avant.toml {E}/config/config-P4-N{N}-apres.toml && echo IDENTIQUE")
log("config diff:", d.splitlines()[-1] if d else "VIDE")
# 10. SIGTERM + archive fenêtre serveurs
sh(f"kill -TERM $(cat {E}/instance/instance.pid); sleep 3")
off2 = int(open(os.path.join(RACINE, "_bmad-output/mcp/serveurs.jsonl")).read().count("\n"))
sh(f"tail -n +{off0+1} {os.path.join(RACINE,'_bmad-output/mcp/serveurs.jsonl')} > {E}/ledgers/serveurs-fenetre-P4-N{N}.jsonl")
log("offset après phase:", off2, "(fenêtre muette)" if off2 == off0 else f"+{off2-off0} lignes")
log("sha256 fenêtre:", sh(f"sha256sum {E}/ledgers/serveurs-fenetre-P4-N{N}.jsonl | cut -c1-16"))
# 11. manifeste
man = os.path.join(E, "manifeste-run.json")
data = {"run": time.strftime("%Y-%m-%dT%H:%M:%S%z"), "points": []}
if os.path.exists(man):
    data = json.load(open(man))
data["points"] = [p for p in data.get("points", []) if p.get("N") != N]
data["points"].append({"N": N, "ledger": f"ledgers/point-N{N}-{os.path.basename(ledger) if ledger else 'AUCUN'}",
                       "config": f"config/config-P4-N{N}-apres.toml"})
data["points"].sort(key=lambda p: p["N"])
json.dump(data, open(man, "w"), indent=1, ensure_ascii=False)
log(f"=== P4 point N={N} fini {time.strftime('%H:%M:%S')} ===")
