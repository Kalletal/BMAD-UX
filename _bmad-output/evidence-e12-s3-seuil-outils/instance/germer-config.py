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
