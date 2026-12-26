#!/usr/bin/env python3
"""Extracteur PUR de la mesure du seuil ~10 outils (E12 S3, protocole AD-22 point 6).

ENTREES
    --manifeste  manifeste-run.json — {points: [{N, ledger, config?, note?}]} ; chemins
                 relatifs au repertoire du manifeste (ou absolus). UN fichier manquant =
                 erreur explicite : rien n'est fabrique pour un point absent.
    --batterie   batterie.json — 12 prompts fixes {id, categorie, texte, attendu.appels}.
    --sortie     repertoire de sortie (dossier d'evidence) : cree s'il faut.
    --ts         horodatage des courbes (YYYYMMDD-HHMM) ; defaut = heure locale courante.

SORTIES (dans --sortie)
    donnees-brutes.jsonl  UNE ligne par protocole {N, prompt_id, tour, appel, outil_choisi,
                          outil_attendu, valide, refus_cause, usage_prompt, ttft_ms, tok_s}
                          — champier du contrat AD-22 point 6, RIEN d'ajoute.
    agrege-par-N.json     agregats PAR PROMPT (deduplication par prompt_id) + diagnostics.
    courbes/<metrique>-<ts>.svg  une courbe par metrique vs N, faites main (zero dependence —
                          pas de matplotlib sur la machine), horodatees au nom ET au titre.

LECTURE DEFENSIVE (INV-3 — les registres font foi)
    - ligne JSON corrompue : ECARTEE et comptee (jamais panique, jamais fabrication) ;
    - tool_result orphelin (pas de tool_call couple) : compte a part ;
    - turn_done sans usage (mode estimation-seule) : usage_prompt = null, jamais zero furtif ;
    - prompt hors batterie : attendu/valide = null, compte a part (jamais d'attendu invente).

REGLES DU CONTRAT (plan E12 S3, Design Notes — extraction deterministe)
    - prompt_id = ordre des messages role:"user" du ledger du point (1..12) ;
    - valide (verdict du PROMPT, repete sur chaque ligne de ce prompt — les agregats
      dedupllent par prompt_id) : (appel cible present ET statut ok) OU (refus attendu
      ET zero appel) ; toute autre forme = donnee brute consigned, pas un verdict produit ;
    - outil_attendu : mapping 1:1 deterministe — un appel observe consomme la premiere
      attente non consommee de MEME nom ; les appels surnuméraires portent null ;
    - refus_cause : cause typée de LA ligne (tool_result statut != ok), sinon cause du
      turn_error terminal du tour, sinon null ;
    - enchainement : valide ssi TOUS les appels attendus sont presents avec statut ok
      (ordre des appels consigne brut par le champ appel) ;
    - diagnostic d'arguments ( agrege seulement, jamais la valide) : conformite evaluee
      depuis le PREMIER extrait tool_result (la fixture echo ses arguments en premiere
      ligne) selon les regles de batterie.json regles_match — valeur tronquee =
      non-verifiable, compte a part.
"""

import argparse
import json
import os
import sys
from collections import Counter, defaultdict
from datetime import datetime

CHAMPS_LIGNE = ["N", "prompt_id", "tour", "appel", "outil_choisi", "outil_attendu",
                "valide", "refus_cause", "usage_prompt", "ttft_ms", "tok_s"]


# --- Lecture defensive des ledgers ----------------------------------------------------------------------------

def lire_ledger(chemin):
    """(lignes_parses, corrompues) — une ligne = un dict JSON ; corrompues = entiers."""
    lignes, corrompues = [], 0
    with open(chemin, "r", encoding="utf-8", errors="replace") as flux:
        for brut in flux:
            brut = brut.strip()
            if not brut:
                continue
            try:
                lignes.append(json.loads(brut))
            except json.JSONDecodeError:
                corrompues += 1
    return lignes, corrompues


def construire_blocs(lignes):
    """Blocs de tour indexes par prompt (ordre des messages user) + compteurs de ledger."""
    blocs = []
    courant = None
    compteurs = {"kinds": Counter(), "orphelins": 0}
    for ligne in lignes:
        kind = ligne.get("kind")
        compteurs["kinds"][kind] += 1
        if kind == "message" and ligne.get("role") == "user":
            courant = {
                "prompt_id": len(blocs) + 1,
                "tour": ligne.get("tour"),
                "appels": [],          # tool_call observés (ordre d'appel)
                "resultats": {},       # (tour, appel) -> tool_result
                "turn_done": None,
                "turn_error": None,
                "turn_abort": None,
                "compactages": 0,
            }
            blocs.append(courant)
            continue
        if courant is None:
            # Lignes avant le premier message user (session_start…) : ignorees, countees.
            compteurs["orphelins"] += 1
            continue
        if kind == "tool_call":
            courant["appels"].append({
                "tour": ligne.get("tour", courant["tour"]),
                "appel": ligne.get("appel"),
                "nom": ligne.get("nom"),
                "cible": ligne.get("cible"),
            })
        elif kind == "tool_result":
            cle = (ligne.get("tour"), ligne.get("appel"))
            if any(a["tour"] == cle[0] and a["appel"] == cle[1] for a in courant["appels"]):
                courant["resultats"][cle] = ligne
            else:
                compteurs["orphelins"] += 1
        elif kind == "turn_done":
            courant["turn_done"] = ligne
        elif kind == "turn_error":
            courant["turn_error"] = ligne
        elif kind == "turn_abort":
            courant["turn_abort"] = ligne
        elif kind == "compactage":
            courant["compactages"] += 1
    return blocs, compteurs


# --- Diagnostic d'arguments (depuis le premier extrait — fixture echo) ------------------------------------------

def arguments_depuis_extrait(extrait):
    """Parse `args(k=v, k2=v2) | …` (premiere ligne du tool_result). (dict | None, tronquee?)"""
    if not extrait:
        return None, False
    premiere = extrait.split(" | ", 1)[0]
    if not premiere.startswith("args(") or not premiere.endswith(")"):
        return None, False
    corps = premiere[5:-1]
    arguments, tronquee = {}, False
    if not corps:
        return arguments, False
    for morceau in corps.split(", "):
        cle, _, valeur = morceau.partition("=")
        try:
            arguments[cle] = json.loads(valeur)
        except json.JSONDecodeError:
            # Valeur tronquee par la fixture (> 40 caracteres cotes) ou non-JSON : non-verifiable.
            arguments[cle] = valeur
            if isinstance(valeur, str) and valeur.endswith("..."):
                tronquee = True
    return arguments, tronquee


def conforme(attendu, reel, tronquee):
    """Conformite BRUTE d'un appel attendu vs arguments reels (regles de batterie.json)."""
    if reel is None:
        return False
    if tronquee:
        return False
    for cle, valeur_attendue in attendu.items():
        if cle not in reel:
            return False
        valeur_reelle = reel[cle]
        if isinstance(valeur_attendue, bool) or isinstance(valeur_reelle, bool):
            if valeur_attendue != valeur_reelle:
                return False
        elif isinstance(valeur_attendue, (int, float)) and isinstance(valeur_reelle, (int, float)):
            if abs(float(valeur_attendue) - float(valeur_reelle)) > 1e-9:
                return False
        elif isinstance(valeur_attendue, str) and isinstance(valeur_reelle, str):
            attendue = valeur_attendue.strip().casefold()
            reelle = valeur_reelle.strip().casefold()
            if attendue == reelle:
                continue
            if len(attendue) <= 12 and attendue in reelle:
                continue  # sous-chaîne acceptee (ex. rappel '81' dans 'resultat 81')
            return False
        elif valeur_attendue != valeur_reelle:
            return False
    return True


# --- Extraction d'un point --------------------------------------------------------------------------------------

def extraire_point(N, chemin_ledger, prompts_batterie):
    """(lignes_contrat, agregat_point) pour UN point de mesure."""
    lignes, corrompues = lire_ledger(chemin_ledger)
    blocs, compteurs = construire_blocs(lignes)

    lignes_contrat = []
    par_prompt = []
    for bloc in blocs:
        prompt_id = bloc["prompt_id"]
        attendus = prompts_batterie[prompt_id - 1]["attendu"]["appels"] if prompt_id <= len(prompts_batterie) else None
        hors_batterie = attendus is None

        # Statut de chaque appel observe.
        observations = []
        for appel in bloc["appels"]:
            resultat = bloc["resultats"].get((appel["tour"], appel["appel"]))
            observations.append({
                "appel": appel,
                "statut": (resultat or {}).get("statut"),
                "cause": (resultat or {}).get("cause"),
                "extrait": (resultat or {}).get("extrait"),
                "externe": (resultat or {}).get("externe"),
                "source": (resultat or {}).get("source"),
            })

        # Valide du PROMPT — regle litterale du contrat (plan, Design Notes).
        if hors_batterie:
            valide = None
        elif not attendus:
            valide = len(observations) == 0
        else:
            compte_ok = Counter(
                o["appel"]["nom"] for o in observations
                if o["statut"] == "ok"
            )
            attendus_noms = Counter(a["outil"] for a in attendus)
            valide = all(compte_ok[nom] >= nombre for nom, nombre in attendus_noms.items())

        turn_done = bloc["turn_done"] or {}
        usage = (turn_done.get("usage") or {})
        metrics = {
            "usage_prompt": usage.get("prompt"),
            "ttft_ms": turn_done.get("ttft_ms"),
            "tok_s": turn_done.get("tok_s"),
        }
        cause_tour = (bloc["turn_error"] or {}).get("cause")

        # Mapping 1:1 deterministe appels observes -> attentes (memoire vide = appels surnumeraires).
        files_attentes = defaultdict(list)
        for attente in (attendus or []):
            files_attentes[attente["outil"]].append(attente)

        def ligne(**champs):
            complete = {cle: None for cle in CHAMPS_LIGNE}
            complete.update({"N": N, "prompt_id": prompt_id, "tour": bloc["tour"]})
            complete.update(champs)
            complete.update(metrics)
            lignes_contrat.append(complete)

        if not observations:
            # Tour sans appel : ligne d'absence (la donnee brute de l'absence est consignée).
            ligne(appel=None, outil_choisi=None, outil_attendu=None,
                  valide=valide, refus_cause=cause_tour)
        else:
            for observation in observations:
                nom = observation["appel"]["nom"]
                attente = None
                if not hors_batterie and files_attentes.get(nom):
                    attente = files_attentes[nom].pop(0)
                statut = observation["statut"]
                refus_cause = observation["cause"] if statut not in (None, "ok") else None
                if refus_cause is None:
                    refus_cause = cause_tour
                ligne(appel=observation["appel"]["appel"], outil_choisi=nom,
                      outil_attendu=(attente or {}).get("outil"), valide=valide,
                      refus_cause=refus_cause)

        # Diagnostic d'arguments (agrege seulement — jamais la valide).
        diagnostic = {"appels": len(observations), "conformes": 0, "non_conformes": 0,
                      "inverifiables": 0, "hors_batterie": hors_batterie}
        if not hors_batterie and attendus:
            restants = list(attendus)
            for observation in observations:
                attente_prochaine = next((a for a in restants if a["outil"] == observation["appel"]["nom"]), None)
                if attente_prochaine is None:
                    continue
                restants.remove(attente_prochaine)
                reel, tronquee = arguments_depuis_extrait(observation["extrait"])
                if reel is None or tronquee:
                    diagnostic["inverifiables"] += 1
                elif conforme(attente_prochaine["args"], reel, False):
                    diagnostic["conformes"] += 1
                else:
                    diagnostic["non_conformes"] += 1

        par_prompt.append({
            "prompt_id": prompt_id,
            "categorie": (prompts_batterie[prompt_id - 1]["categorie"]
                          if not hors_batterie else "hors_batterie"),
            "valide": valide,
            "appels": diagnostic,
            "zero_appels": len(observations) == 0,
            "attendu_non_appelle": (not hors_batterie and bool(attendus) and len(observations) == 0),
            "turn_error": cause_tour,
            "turn_abort": bool(bloc["turn_abort"]),
            "compactages": bloc["compactages"],
            "metrics": metrics,
            "appels_modele": turn_done.get("appels"),
        })

    agregat = {
        "N": N,
        "ledger": os.path.basename(chemin_ledger),
        "lignes_lues": len(lignes) + corrompues,
        "lignes_corrompues_ecartees": corrompues,
        "lignes_avant_premier_user": compteurs["orphelins"],
        "kinds": dict(compteurs["kinds"]),
        "prompts": par_prompt,
    }
    return lignes_contrat, agregat


# --- Agregats globaux par N -------------------------------------------------------------------------------------

def moyen(valeurs):
    valeurs = [v for v in valeurs if isinstance(v, (int, float))]
    return round(sum(valeurs) / len(valeurs), 2) if valeurs else None


def agregater(points):
    resume = []
    for point in points:
        prompts = point["prompts"]
        evalues = [p for p in prompts if p["valide"] is not None]
        valides = [p for p in evalues if p["valide"]]
        causes_erreur = Counter(p["turn_error"] for p in prompts if p["turn_error"])
        causes_appels = Counter()
        statuts = Counter()
        conformes = non_conformes = inverifiables = 0
        for p in prompts:
            a = p["appels"]
            conformes += a["conformes"]
            non_conformes += a["non_conformes"]
            inverifiables += a["inverifiables"]
        resume.append({
            "N": point["N"],
            "ledger": point["ledger"],
            "prompts_total": len(prompts),
            "prompts_evalues": len(evalues),
            "prompts_valides": len(valides),
            "taux_validite_pct": (round(100.0 * len(valides) / len(evalues), 1) if evalues else None),
            "par_categorie": {
                categorie: {
                    "valides": sum(1 for p in prompts if p["categorie"] == categorie and p["valide"]),
                    "total": sum(1 for p in prompts if p["categorie"] == categorie),
                }
                for categorie in sorted({p["categorie"] for p in prompts})
            },
            "appels_total": sum(p["appels"]["appels"] for p in prompts),
            "args_conformes": conformes,
            "args_non_conformes": non_conformes,
            "args_inverifiables": inverifiables,
            "prompts_zero_appels": sum(1 for p in prompts if p["zero_appels"]),
            "attendus_jamais_appels": sum(1 for p in prompts if p["attendu_non_appelle"]),
            "turn_errors": dict(causes_erreur),
            "turn_aborts": sum(1 for p in prompts if p["turn_abort"]),
            "compactages": sum(p["compactages"] for p in prompts),
            "usage_prompt_moyen": moyen([p["metrics"]["usage_prompt"] for p in prompts]),
            "usage_prompt_min": min([p["metrics"]["usage_prompt"] for p in prompts
                                     if isinstance(p["metrics"]["usage_prompt"], int)], default=None),
            "usage_prompt_max": max([p["metrics"]["usage_prompt"] for p in prompts
                                     if isinstance(p["metrics"]["usage_prompt"], int)], default=None),
            "ttft_ms_moyen": moyen([p["metrics"]["ttft_ms"] for p in prompts]),
            "tok_s_moyen": moyen([p["metrics"]["tok_s"] for p in prompts]),
            "appels_modele_moyen": moyen([p["appels_modele"] for p in prompts]),
            "lignes_corrompues_ecartees": point["lignes_corrompues_ecartees"],
        })
    return resume


# --- Courbes SVG faites main (zéro dépendance) ------------------------------------------------------------------

COULEUR_TRAME = "#94a3b8"
COULEUR_COURBE = "#1d4ed8"


def _echapper(texte):
    return (str(texte).replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;"))


def courbe_svg(chemin, titre, points, xlabel, ylabel, horodatage):
    """Une courbe methrique-vs-N : points + polyline + labels. points = [(N, valeur|None)]."""
    largeur, hauteur = 680, 420
    marge_g, marge_h = 70, 50
    plot_w, plot_h = largeur - marge_g - 30, hauteur - marge_h - 40
    ns = [p[1] for p in points]
    x_max = max(p[0] for p in points) if points else 1
    valeurs = [v for v in ns if isinstance(v, (int, float))]
    y_min, y_max = (min(valeurs), max(valeurs)) if valeurs else (0.0, 1.0)
    if y_max == y_min:
        y_max = y_min + 1.0
    marge_y = (y_max - y_min) * 0.1

    def px(x):
        return marge_g + (x / x_max) * plot_w

    def py(y):
        return hauteur - marge_h - ((y - (y_min - marge_y)) / ((y_max + marge_y) - (y_min - marge_y))) * plot_h

    traits = [
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{largeur}" height="{hauteur}" '
        f'font-family="sans-serif" font-size="12">',
        f'<rect width="{largeur}" height="{hauteur}" fill="#ffffff"/>',
        f'<text x="{largeur // 2}" y="24" text-anchor="middle" font-size="15" fill="#0f172a">'
        f'{_echapper(titre)}</text>',
        f'<text x="{largeur // 2}" y="{hauteur - 8}" text-anchor="middle" fill="{COULEUR_TRAME}">'
        f'{_echapper(horodatage)} — donnees brutes issues des registres reels (E12 S3, AD-22 pt 6)</text>',
    ]
    # Grille + axes Y.
    for i in range(5):
        y = y_min - marge_y + i * ((y_max + marge_y) - (y_min - marge_y)) / 4
        valeur_y = round(y, 1)
        traits.append(f'<line x1="{marge_g}" y1="{py(y):.1f}" x2="{marge_g + plot_w}" y2="{py(y):.1f}" '
                      f'stroke="#e2e8f0" stroke-width="1"/>')
        traits.append(f'<text x="{marge_g - 8}" y="{py(y) + 4:.1f}" text-anchor="end" fill="{COULEUR_TRAME}">'
                      f'{valeur_y}</text>')
    # Axe X (Ns).
    for x, _ in points:
        traits.append(f'<line x1="{px(x):.1f}" y1="{hauteur - marge_h}" x2="{px(x):.1f}" y2="{hauteur - marge_h + 5}" '
                      f'stroke="{COULEUR_TRAME}"/>')
        traits.append(f'<text x="{px(x):.1f}" y="{hauteur - marge_h + 20}" text-anchor="middle" '
                      f'fill="{COULEUR_TRAME}">N={x}</text>')
    traits.append(f'<line x1="{marge_g}" y1="{hauteur - marge_h}" x2="{marge_g + plot_w}" y2="{hauteur - marge_h}" '
                  f'stroke="{COULEUR_TRAME}" stroke-width="1.5"/>')
    # Polyline (segments — les None rompent la ligne, jamais de tracé furtif).
    segments, courante = [], []
    for x, y in points:
        if isinstance(y, (int, float)):
            courante.append((x, y))
        else:
            if len(courante) > 1:
                segments.append(courante)
            courante = []
    if len(courante) > 1:
        segments.append(courante)
    for segment in segments:
        coords = " ".join(f"{px(x):.1f},{py(y):.1f}" for x, y in segment)
        traits.append(f'<polyline points="{coords}" fill="none" stroke="{COULEUR_COURBE}" stroke-width="2"/>')
    # Points + labels de valeur.
    for x, y in points:
        if not isinstance(y, (int, float)):
            continue
        traits.append(f'<circle cx="{px(x):.1f}" cy="{py(y):.1f}" r="4" fill="{COULEUR_COURBE}"/>')
        traits.append(f'<text x="{px(x):.1f}" y="{py(y) - 10:.1f}" text-anchor="middle" fill="#0f172a">{y}</text>')
    traits.append(f'<text x="{marge_g + plot_w // 2}" y="{hauteur - 24}" text-anchor="middle" '
                  f'fill="{COULEUR_TRAME}">{_echapper(xlabel)}</text>')
    traits.append(f'<text x="16" y="{hauteur // 2}" text-anchor="middle" fill="{COULEUR_TRAME}" '
                  f'transform="rotate(-90 16 {hauteur // 2})">{_echapper(ylabel)}</text>')
    traits.append("</svg>")
    with open(chemin, "w", encoding="utf-8") as flux:
        flux.write("\n".join(traits) + "\n")


METRIQUES_COURBES = [
    ("validite_pct", "Validité des prompts (%) vs N", "taux_validite_pct", "nombre d'outils exposés (N)", "% de prompts valides"),
    ("usage_prompt_moyen", "Tokens prompt moyens par tour vs N", "usage_prompt_moyen", "nombre d'outils exposés (N)", "usage.prompt moyen"),
    ("ttft_ms_moyen", "TTFT moyen (ms) vs N", "ttft_ms_moyen", "nombre d'outils exposés (N)", "millisecondes avant premier token"),
    ("tok_s_moyen", "Débit tok/s moyen vs N", "tok_s_moyen", "nombre d'outils exposés (N)", "tokens par seconde"),
    ("appels_modele_moyen", "Appels modèle moyens par tour vs N", "appels_modele_moyen", "nombre d'outils exposés (N)", "appels internes du tour"),
]


# --- Main ----------------------------------------------------------------------------------------------------------

def main():
    analyseur = argparse.ArgumentParser(description="Extracteur PUR mesure seuil ~10 outils (E12 S3).")
    analyseur.add_argument("--manifeste", required=True)
    analyseur.add_argument("--batterie", required=True)
    analyseur.add_argument("--sortie", required=True)
    analyseur.add_argument("--ts", default=None, help="horodatage courbes YYYYMMDD-HHMM")
    options = analyseur.parse_args()

    with open(options.manifeste, "r", encoding="utf-8") as flux:
        manifeste = json.load(flux)
    with open(options.batterie, "r", encoding="utf-8") as flux:
        batterie = json.load(flux)
    prompts_batterie = batterie["prompts"]

    base = os.path.dirname(os.path.abspath(options.manifeste))
    points_lignes = []
    points_agregats = []
    manquants = []
    for point in manifeste["points"]:
        chemin = point["ledger"]
        if not os.path.isabs(chemin):
            chemin = os.path.join(base, chemin)
        if not os.path.exists(chemin):
            manquants.append(point["ledger"])
            continue
        lignes, agregat = extraire_point(point["N"], chemin, prompts_batterie)
        points_lignes.extend(lignes)
        points_agregats.append(agregat)

    if manquants:
        print("ERREUR — ledgers de point manquants (rien n'est fabrique) :", file=sys.stderr)
        for absent in manquants:
            print(f"  - {absent}", file=sys.stderr)
        sys.exit(1)

    os.makedirs(options.sortie, exist_ok=True)
    os.makedirs(os.path.join(options.sortie, "courbes"), exist_ok=True)

    chemin_brut = os.path.join(options.sortie, "donnees-brutes.jsonl")
    with open(chemin_brut, "w", encoding="utf-8") as flux:
        for ligne in points_lignes:
            flux.write(json.dumps({cle: ligne[cle] for cle in CHAMPS_LIGNE}, ensure_ascii=False) + "\n")

    resume = agregater(points_agregats)
    horodatage = options.ts or datetime.now().strftime("%Y%m%d-%H%M")
    courbes_emises = []
    for nom, titre, cle, xlabel, ylabel in METRIQUES_COURBES:
        points = [(p["N"], p.get(cle)) for p in sorted(resume, key=lambda p: p["N"])]
        chemin_svg = os.path.join(options.sortie, "courbes", f"{nom}-{horodatage}.svg")
        courbe_svg(chemin_svg, titre, points, xlabel, ylabel,
                   horodatage + " (Europe/Paris)")
        courbes_emises.append(os.path.relpath(chemin_svg, options.sortie))

    document = {
        "genere_le": horodatage,
        "manifeste": os.path.basename(options.manifeste),
        "batterie": os.path.basename(options.batterie),
        "donnees_brutes": os.path.basename(chemin_brut),
        "courbes": courbes_emises,
        "resume_par_N": resume,
        "points": points_agregats,
    }
    chemin_agregat = os.path.join(options.sortie, "agrege-par-N.json")
    with open(chemin_agregat, "w", encoding="utf-8") as flux:
        json.dump(document, flux, ensure_ascii=False, indent=1)

    print(f"donnees-brutes : {len(points_lignes)} lignes -> {chemin_brut}")
    print(f"agrege-par-N   : {chemin_agregat}")
    for ligne in resume:
        print(f"  N={ligne['N']:>2}  valides {ligne['prompts_valides']}/{ligne['prompts_evalues']} "
              f"({ligne['taux_validite_pct']}%)  appels {ligne['appels_total']}  "
              f"usage_prompt moy {ligne['usage_prompt_moyen']}  ttft moy {ligne['ttft_ms_moyen']}  "
              f"tok/s moy {ligne['tok_s_moyen']}  turn_errors {ligne['turn_errors'] or '-'}  "
              f"corrompues {ligne['lignes_corrompues_ecartees']}")
    for courbe in courbes_emises:
        print(f"courbe : {courbe}")


if __name__ == "__main__":
    main()