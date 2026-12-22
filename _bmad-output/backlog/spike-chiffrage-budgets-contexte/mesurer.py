#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""Chiffrage des budgets de contexte (spike AD-6) — protocole de mesure REJOULABLE.

Lit les ledgers réels `_bmad-output/chat/*.jsonl` (INV-3 : le filesystem est la base de
données) et produit le tableau de comparaison « provisoire 16 384 vs pic mesuré » exigé par
l'AC-1, plus la calibration `est_tokens` (chars/3) contre l'usage serveur — le vrai nombrable
d'AD-6.

Trois nombres honnêtement séparés par tour :
  * `prompt_réel`   = `usage.prompt` serveur (la vérité de CE qui a été envoyé à l'époque) ;
  * `est_sortant`   = ce que le moteur AUJOURD'HUI enverrait pour le même transcript
                      (system + historique complet, AE-1 compris) — reconstruction, pas mesure ;
  * `compl_réel`    = `usage.completion` serveur, face à `tokens_est` = est_tokens(réponse).

Avertissement données — les ledgers présents datent TOUS d'avant le fix AE-1 (commit ac21cf3,
2026-12-22 15:42) : à cette époque la réponse assistant n'était PAS repoussée dans l'historique
de session vivante, donc `prompt_réel` ne croît que des messages user. C'est pourquoi
`est_sortant` (reconstruction post-AE-1) est bien plus élevé que `prompt_réel` : ce n'est pas une
erreur, c'est la preuve que les données historiques sous-estiment la pression de contexte réelle.

Usage :
    python3 mesurer.py [--chat DIR] [--budget N] [--ecrire-config]

    --chat DIR        dossier des ledgers (défaut <repo>/_bmad-output/chat)
    --budget N        budget provisoire à comparer (défaut 16384, AD-6)
    --ecrire-config   grave `budget_calibre = <budget>` dans la config app BMAStudio (XDG) —
                      « seul l'outil de calibration l'écrira » (contrat reglages.rs). Exige
                      --budget explicite ; les autres lignes du fichier ne sont jamais touchées.

Aucune dépendance externe (stdlib seul) — même esprit que `est_tokens` (zéro dep tokenizer).
"""

import argparse
import glob
import json
import os
import sys

# ----------------------------------------------------------------------------- est_tokens
# Formule FIGÉE du moteur (bmad-engine/src/lib.rs `est_tokens` et bmad-ui/src/chat.rs) :
# ceil(nb de CARACTÈRES / 3). On recompte des caractères (pas des octets) — test moteur :
# est_tokens("éééé") == 2.


def est_tokens(texte: str) -> int:
    n = len(texte)  # Python str = caractères Unicode, fidèle à `.chars().count()` de Rust
    return (n + 2) // 3


# --------------------------------------------------------------------- system prompt moteur
# `system_prompt()` de bmad-engine : « Tu es {name} — {description }. Tu converses dans le
# cockpit BMAStudio : réponds en français, directement, honnêtement, sans inventer. »
# name/description viennent du frontmatter SKILL.md lu par bmad-core::read_skill. On approxime
# ce parseur (frontmatter YAML plat) pour reconstruire le system prompt sans compiler le moteur.

SYSTEM_FMT = (
    "Tu es {name} — {description}. Tu converses dans le cockpit BMAStudio : "
    "réponds en français, directement, honnêtement, sans inventer."
)
SYSTEM_FALLBACK = "Tu es {agent} — agent du cockpit BMAStudio. Réponds en français, honnêtement."


def _parse_frontmatter(texte: str) -> dict:
    """Parse plat du frontmatter `---\\n clé: valeur ---` (suffisant pour name/description)."""
    if not texte.startswith("---"):
        return {}
    fin = texte.find("\n---", 3)
    if fin == -1:
        return {}
    fm = texte[3:fin]
    champs, cle = {}, None
    for ligne in fm.split("\n"):
        if ligne and not ligne[0].isspace() and ":" in ligne:
            cle, val = ligne.split(":", 1)
            champs[cle.strip()] = val.strip()
        elif cle and ligne.strip():
            champs[cle] += " " + ligne.strip()
    for cle in ("name", "description"):
        v = champs.get(cle, "")
        if len(v) >= 2 and v[0] == v[-1] and v[0] in "'\"":
            v = v[1:-1]
        champs[cle] = v
    return champs


_skill_cache: dict = {}


def system_prompt(racine: str, agent: str) -> str:
    if agent in _skill_cache:
        return _skill_cache[agent]
    chemin = os.path.join(racine, ".agents", "skills", agent, "SKILL.md")
    try:
        with open(chemin, encoding="utf-8") as fh:
            fm = _parse_frontmatter(fh.read())
        if fm.get("name") and fm.get("description"):
            out = SYSTEM_FMT.format(name=fm["name"], description=fm["description"])
        else:
            out = SYSTEM_FALLBACK.format(agent=agent)
    except OSError:
        out = SYSTEM_FALLBACK.format(agent=agent)
    _skill_cache[agent] = out
    return out


# ----------------------------------------------------------------------------- ledgers


def lire_ledgers(dossier_chat: str):
    """Yield (fichier, session) où session = {agent, modele, tours:[...]}."""
    for chemin in sorted(glob.glob(os.path.join(dossier_chat, "*.jsonl"))):
        agent = modele = None
        tours, courant = [], None
        with open(chemin, encoding="utf-8") as fh:
            for ligne in fh:
                ligne = ligne.strip()
                if not ligne:
                    continue
                try:
                    rec = json.loads(ligne)
                except json.JSONDecodeError:
                    continue  # ligne corrompue : écartée isolément (esprit lire_lignes)
                kind = rec.get("kind")
                if kind == "session_start":
                    agent, modele = rec.get("agent"), rec.get("modele")
                elif kind == "message":
                    role = rec.get("role")
                    # whitelist rôle user/assistant (E2), contenu non vide — comme charger_historique
                    if role in ("user", "assistant") and rec.get("contenu"):
                        if role == "user":
                            courant = {"user": rec["contenu"], "assistant": None,
                                       "tour": rec.get("tour")}
                        elif courant is not None:
                            courant["assistant"] = rec["contenu"]
                elif kind == "turn_done":
                    if courant is not None:
                        courant["turn_done"] = rec
                        tours.append(courant)
                        courant = None
        yield os.path.basename(chemin), {"agent": agent, "modele": modele, "tours": tours}


# ----------------------------------------------------------------------------- mesure


def mesurer_tour(racine: str, agent: str, historique_avant: list, tour: dict):
    """Un tour : reconstruction post-AE-1 du sortant + lecture de la vérité serveur."""
    system = system_prompt(racine, agent)
    # Ce que le moteur AUJOURD'HUI enverrait : system + tout l'historique déjà échangé
    # (user/assistant des tours précédents) + le user message courant. AE-1 : l'assistant des
    # tours passés est bien dans l'historique.
    messages_aujourdhui = [system]
    for t in historique_avant:
        if t.get("user"):
            messages_aujourdhui.append(t["user"])
        if t.get("assistant"):
            messages_aujourdhui.append(t["assistant"])
    if tour.get("user"):
        messages_aujourdhui.append(tour["user"])
    est_sortant = sum(est_tokens(m) for m in messages_aujourdhui)

    td = tour.get("turn_done") or {}
    usage = td.get("usage") or {}
    prompt_reel = usage.get("prompt")
    compl_reel = usage.get("completion")
    tokens_est_rep = td.get("tokens_est")  # est_tokens(réponse assistant) au ledger
    return {
        "tour": tour.get("tour"),
        "est_sortant": est_sortant,
        "prompt_reel": prompt_reel,
        "compl_reel": compl_reel,
        "fenetre_reelle": (prompt_reel + compl_reel) if (prompt_reel and compl_reel) else None,
        "tokens_est_rep": tokens_est_rep,
    }


def percentile(valeurs, p):
    if not valeurs:
        return None
    v = sorted(valeurs)
    k = (len(v) - 1) * p / 100.0
    lo, hi = int(k), min(int(k) + 1, len(v) - 1)
    return v[lo] + (v[hi] - v[lo]) * (k - lo)


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    repo = os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))))
    ap.add_argument("--chat", default=os.path.join(repo, "_bmad-output", "chat"))
    ap.add_argument("--budget", type=int, default=16384)
    ap.add_argument("--ecrire-config", action="store_true",
                    help="grave budget_calibre dans la config app XDG (décision enregistrée d'abord dans le ticket)")
    args = ap.parse_args()

    if args.ecrire_config:
        if "--budget" not in sys.argv:
            print("erreur : --ecrire-config exige un --budget explicite (l'outil ne décide pas, il record).", file=sys.stderr)
            return 2
        rc = ecrire_config(args.budget)
        if rc != 0:
            return rc

    if not os.path.isdir(args.chat):
        print(f"erreur : dossier de ledgers introuvable : {args.chat}", file=sys.stderr)
        return 2

    rows = []           # une ligne par tour réel (turn_done avec usage)
    sessions_par_modele = {}
    for fname, session in lire_ledgers(args.chat):
        if not session["tours"]:
            continue  # stub / session sans tour complet : hors échantillon
        modele = session["modele"] or "?"
        agent = session["agent"] or "?"
        sessions_par_modele.setdefault(modele, set()).add(agent)
        historique_avant = []
        for tour in session["tours"]:
            m = mesurer_tour(repo, agent, historique_avant, tour)
            td = tour.get("turn_done") or {}
            usage = td.get("usage") or {}
            if usage.get("prompt") is None:
                continue  # pas d'usage serveur : mode estimation-seule, hors chiffrage vérité
            m["modele"] = modele
            m["agent"] = agent
            m["fichier"] = fname
            rows.append(m)
            historique_avant.append(tour)

    if not rows:
        print("aucun tour avec usage serveur dans les ledgers — rien à chiffrer.", file=sys.stderr)
        return 1

    # ------------------------------------------------------------------ tableau par tour
    print("=" * 100)
    print(f"Chiffrage budgets de contexte — {len(rows)} tours réels, budget provisoire = {args.budget}")
    print("=" * 100)
    entete = ("fichier", "modèle", "agent", "tour", "est_sortant", "prompt_réel",
              "compl_réel", "fenêtre", "est/_prompt", "est_rep", "comp_réel", "est_rep/comp")
    print("{:<26} {:<15} {:<22} {:>4} {:>11} {:>11} {:>10} {:>9} {:>9} {:>8} {:>9} {:>10}".format(*entete))
    for r in rows:
        ratio_p = (r["est_sortant"] / r["prompt_reel"]) if r["prompt_reel"] else float("nan")
        ratio_c = (r["tokens_est_rep"] / r["compl_reel"]) if (r["tokens_est_rep"] and r["compl_reel"]) else float("nan")
        print("{:<26} {:<15} {:<22} {:>4} {:>11} {:>11} {:>10} {:>9} {:>9.2f} {:>8} {:>9} {:>10.2f}".format(
            r["fichier"][:26], r["modele"][:15], r["agent"][:22], r["tour"],
            r["est_sortant"], r["prompt_reel"], r["compl_reel"], r["fenetre_reelle"],
            ratio_p, r["tokens_est_rep"], r["compl_reel"], ratio_c))

    # ------------------------------------------------------------------ agrégats par modèle
    print("\n" + "-" * 100)
    print("Agrégats par modèle (le « tier » effectif de P3 = le modèle de session ; pas de tiers configurés) :")
    par_modele = {}
    for r in rows:
        par_modele.setdefault(r["modele"], []).append(r)
    for modele, rs in sorted(par_modele.items()):
        est_out = [r["est_sortant"] for r in rs]
        prompts = [r["prompt_reel"] for r in rs]
        fenetres = [r["fenetre_reelle"] for r in rs if r["fenetre_reelle"]]
        agents = ", ".join(sorted(sessions_par_modele.get(modele, [])))
        print(f"\n  modèle : {modele}  ({len(rs)} tours ; agents : {agents})")
        print(f"    est_sortant (moteur auj.)   : pic={max(est_out):>6}  p95={percentile(est_out,95):>7.0f}  p50={percentile(est_out,50):>7.0f}")
        print(f"    prompt_réel (vérité époque) : pic={max(prompts):>6}  p95={percentile(prompts,95):>7.0f}  p50={percentile(prompts,50):>7.0f}")
        if fenetres:
            print(f"    fenêtre prompt+compl_réel : pic={max(fenetres):>6}  p95={percentile(fenetres,95):>7.0f}")

    # ------------------------------------------------------------------ comparaison AC-1
    print("\n" + "-" * 100)
    print(f"Comparaison AC-1 — provisoire {args.budget} vs pics mesurés :")
    tous_est_out = [r["est_sortant"] for r in rows]
    tous_prompts = [r["prompt_reel"] for r in rows]
    toutes_fenetres = [r["fenetre_reelle"] for r in rows if r["fenetre_reelle"]]
    for label, vals in (("est_sortant reconstruit (post-AE-1)", tous_est_out),
                        ("prompt_réel serveur (époque pré-AE-1)", tous_prompts),
                        ("fenêtre prompt+completion (réelle)", toutes_fenetres)):
        if not vals:
            continue
        pic, p95 = max(vals), percentile(vals, 95)
        vs = pic / args.budget * 100
        statut = "SOUS le budget" if pic < args.budget else "DÉPASSE le budget"
        print(f"  {label:<38}: pic={pic:>6} ({vs:5.1f}% du budget)  p95={p95:>7.0f}  → {statut}")

    # ------------------------------------------------------------------ calibration est_tokens
    print("\n" + "-" * 100)
    print("Calibration est_tokens (chars/3) contre la vérité serveur — le vrai nombrable d'AD-6 :")
    ratios_sort = [r["est_sortant"] / r["prompt_reel"] for r in rows if r["prompt_reel"]]
    pairs_comp = [(r["tokens_est_rep"], r["compl_reel"]) for r in rows
                  if r["tokens_est_rep"] and r["compl_reel"]]
    ratios_comp = [e / c for e, c in pairs_comp]
    propres_t1 = [r["est_sortant"] / r["prompt_reel"] for r in rows if r["tour"] == 1]
    if ratios_sort:
        print(f"  est_sortant / prompt_réel : min={min(ratios_sort):.2f}  p50={percentile(ratios_sort,50):.2f}  max={max(ratios_sort):.2f}")
        print("    (>1 = est_tokens SUR-estime le prompt ; tours 2+ gonflés par la reconstruction post-AE-1 ;")
        if propres_t1:
            print(f"    contextes propres tour 1 : {min(propres_t1):.2f}-{max(propres_t1):.2f} → +20-33 % conservatif sur la prose.)")
    if ratios_comp:
        print(f"  est_réponse / compl_réel  : min={min(ratios_comp):.2f}  p50={percentile(ratios_comp,50):.2f}  max={max(ratios_comp):.2f}")
        print("    (<1 = est_tokens SOUS-estime la réponse : contenu dense — listes/chiffres — mal capté par chars/3.)")
    print("\n  Lecture : chars/3 est correct sur la prose française (ratio ~0.8-1.0) mais sous-estime")
    print("  fortement le contenu structuré dense (liste 300 villes, répétitions) — voir AE-6 rétro E06.")

    # ------------------------------------------------------------------ conclusion factuelle
    pic_out = max(tous_est_out)
    print("\n" + "=" * 100)
    if pic_out < args.budget:
        print(f"Conclusion chiffrage : sur le trafic observé, le pic reconstruit ({pic_out}) reste SOUS")
        print(f"le budget provisoire {args.budget} — le gate n'a jamais lié ni ne lierait sur ces sessions.")
    else:
        print(f"Conclusion chiffrage : le pic reconstruit ({pic_out}) DÉPASSE le budget provisoire")
        print(f"{args.budget} — le gate tronquerait l'historique sur ce trafic.")
    print("L'échantillon est peu profond (sessions courtes, pré-AE-1) : la décision et les")
    print("constantes s'enregistrent dans les Notes du ticket (sign-off Winston + Gilles), puis")
    print("`--ecrire-config` grave la constante retenue dans la config app.")
    print("=" * 100)
    return 0


def ecrire_config(budget: int) -> int:
    """Grave `budget_calibre = <budget>` dans la config app BMAStudio (XDG).

    Contrat reglages.rs (E06-REQ-04 / AD-6) : champ OPTIONNEL, « jamais modifié par l'app :
    seul l'outil de calibration l'écrira » — ce script EST l'outil de calibration. Toutes les
    autres lignes du fichier plat sont préservées telles quelles ; la ligne `budget_calibre`
    existante est remplacée, sinon elle est ajoutée.
    """
    base = os.environ.get("XDG_CONFIG_HOME") or os.path.join(os.path.expanduser("~"), ".config")
    chemin = os.path.join(base, "bma-studio", "config.toml")
    if not os.path.isfile(chemin):
        print(f"erreur : config app absente : {chemin} — lance d'abord l'app (elle écrit sa config).", file=sys.stderr)
        return 2
    with open(chemin, encoding="utf-8") as fh:
        lignes = fh.read().splitlines()
    nouvelle = f"budget_calibre = {budget}"
    trouvee = False
    for i, ligne in enumerate(lignes):
        if ligne.strip().startswith("budget_calibre"):
            avant = ligne
            lignes[i] = nouvelle
            trouvee = True
            print(f"config : remplacement de « {avant.strip()} » par « {nouvelle} »")
            break
    if not trouvee:
        if lignes and lignes[-1].strip():
            lignes.append("")  # fin de ligne propre avant l'ajout
        lignes.append(nouvelle)
        print(f"config : ajout de « {nouvelle} »")
    with open(chemin, "w", encoding="utf-8") as fh:
        fh.write("\n".join(lignes) + "\n")
    print(f"config écrite : {chemin}")
    return 0


if __name__ == "__main__":
    sys.exit(main())