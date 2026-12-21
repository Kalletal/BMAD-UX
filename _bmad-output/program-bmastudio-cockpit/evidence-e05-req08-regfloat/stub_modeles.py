#!/usr/bin/env python3
"""Stub HTTP local pour la revue visuelle E05-REQ-08 — sert GET /v1/models.

Modes (argument optionnel) :
  fast  (défaut) — 200 immédiat avec deux ids de modèle (état « Connecté » + dropdown vérifié) ;
  slow          — 200 après 4 s (déclenche l'état « Timeout » quand timeout_s = 2).
Port fixe 1234 — l'URL défaut du contrat est http://localhost:1234/v1.
Journal : une ligne par requête reçue (preuve INV-1 : exactement un GET /v1/models par clic).
"""
import json
import sys
import time
from http.server import BaseHTTPRequestHandler, HTTPServer

MODE = sys.argv[1] if len(sys.argv) > 1 else "fast"


class Handler(BaseHTTPRequestHandler):
    def do_GET(self):  # noqa: N802
        print(f"REQU {time.strftime('%H:%M:%S')} {self.path}", flush=True)
        if MODE == "slow":
            time.sleep(4)
        corps = json.dumps({"data": [{"id": "radiance-7b-q4_k_m"}, {"id": "mixte-8b-cpu"}]}).encode()
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(corps)))
        self.end_headers()
        self.wfile.write(corps)

    def log_message(self, *_args):  # silence le log HTTP par défaut ; le journal REQU suffit.
        pass


if __name__ == "__main__":
    HTTPServer(("127.0.0.1", 1234), Handler).serve_forever()
