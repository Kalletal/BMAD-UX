#!/usr/bin/env python3
"""Fixture MCP stdio — preuve E12 S3, protocole AD-22 point 6 (seuil ~10 outils).

Serveur MCP stdio Python 3 ZERO DEPENDANCE : JSON-RPC 2.0 delogie de nouvelles lignes
(initialize / tools/list / tools/call), resultats DETERMINISTES, SIGTERM propre (exit 0).

    --outils N    publie exactement N outils (0 <= N <= 20) : d'abord les 6 outils coeurs
                  (calculer, traduire, meteo, rappel, convertir, echo — dans cet ordre),
                  puis des fillers plausibles (schemas/descriptions distincts) jusqu'a N.
                  N = 5 publie donc les 5 premiers outils coeur (echo exclu) — la batterie
                  fixe ne cible que des outils presents a tout N > 0 (voir batterie.json).
    --selftest    rejoue le protocole contre soi-meme pour chaque point de mesure
                  (initialize, tools/list au bon compte, appels valides, arguments invalides
                  -> isError, outil inconnu -> isError, SIGTERM propre) ; exit 0 si tout passe.

Chaque resultat porte SES ARGUMENTS REELS en premiere ligne (`args(...)` puis le resultat) :
le ledger ne porte que le premier extrait (200 caracteres), donc l'extrait `tool_result`
devient la donnee brute des arguments emis par le modele — rien d'invente dans le harnais.

Nommage : les noms bruts sont exposes tels quels par tools/list ; c'est le moteur qui namespace
`<serveur>__<outil>` a l'assemblage (AD-22 point 2). Aucun nom ne porte `__`, aucun nom n'est
reserve (read_file, glob, write_artifact, run_script, update_state, web_search, fetch_url).
"""

import json
import os
import signal
import subprocess
import sys
import time

# --- Outils coeur (6, dans l'ordre de publication) ---------------------------------------------------------

CORE = ["calculer", "traduire", "meteo", "rappel", "convertir", "echo"]

LANGUES = ["fr", "en", "es", "de", "it"]
UNITES = ["c", "f", "km", "mi", "kg", "lb"]
FAMILLES_UNITES = {"c": "temp", "f": "temp", "km": "dist", "mi": "dist", "kg": "masse", "lb": "masse"}
JOURS = ["lundi", "mardi", "mercredi", "jeudi", "vendredi", "samedi", "dimanche"]
COULEURS = ["rouge", "vert", "bleu", "jaune", "orange", "violet", "noir", "blanc"]
COMPLEMENT_COULEURS = {
    "rouge": "vert", "vert": "rouge", "bleu": "orange", "jaune": "violet",
    "orange": "bleu", "violet": "jaune", "noir": "blanc", "blanc": "noir",
}


def _schema(props, required, desc):
    return {
        "type": "object",
        "properties": props,
        "required": required,
        "description": desc,
    }


# Chaque outil : (nom, description, schema, fonction de traitement).
# La fonction retourne (texte_resultat | None, message_erreur | None).

def _netoyer_expression(expression):
    """Tokenise une expression arithmetique : nombres + operateurs + parentheses, RIEN d'autre."""
    autorises = set("0123456789+-*/%(). ")
    for car in expression:
        if car not in autorises:
            return None
    tokens = []
    i = 0
    while i < len(expression):
        car = expression[i]
        if car == " ":
            i += 1
            continue
        if car in "0123456789.":
            j = i
            while j < len(expression) and (expression[j] in "0123456789." or expression[j] == "e"):
                j += 1
            nombre = expression[i:j]
            try:
                tokens.append(("nombre", float(nombre)))
            except ValueError:
                return None
            i = j
            continue
        if expression[i : i + 2] == "**":
            tokens.append(("op", "**"))
            i += 2
            continue
        if car in "+-*/%()":
            tokens.append(("op", car))
            i += 1
            continue
        return None
    return tokens


def _evaluer_expression(tokens):
    """Parseur recursif descendant : expr := terme (('+'|'-') terme)* ; terme := facteur (('*'|'/'|'%') facteur)* ;
    facteur := ('-')?base ('**' facteur)? ; base := nombre | '(' expr ')'. Deterministe, ZERO eval."""
    position = [0]

    def pic():
        return tokens[position[0]] if position[0] < len(tokens) else None

    def expr():
        valeur = terme()
        while pic() and pic()[0] == "op" and pic()[1] in ("+", "-"):
            op = pic()[1]
            position[0] += 1
            droite = terme()
            valeur = valeur + droite if op == "+" else valeur - droite
        return valeur

    def terme():
        valeur = facteur()
        while pic() and pic()[0] == "op" and pic()[1] in ("*", "/", "%"):
            op = pic()[1]
            position[0] += 1
            droite = facteur()
            if op in ("/", "%") and droite == 0:
                raise ZeroDivisionError
            valeur = valeur * droite if op == "*" else (valeur / droite if op == "/" else valeur % droite)
        return valeur

    def facteur():
        if pic() and pic()[0] == "op" and pic()[1] == "-":
            position[0] += 1
            return -facteur()
        valeur = base()
        if pic() and pic()[0] == "op" and pic()[1] == "**":
            position[0] += 1
            return valeur ** facteur()  # associativite droite, bornee par l'entree (pas de ** enchaine)
        return valeur

    def base():
        token = pic()
        if token is None:
            raise ValueError("expression incomplete")
        if token[0] == "nombre":
            position[0] += 1
            return token[1]
        if token[0] == "op" and token[1] == "(":
            position[0] += 1
            valeur = expr()
            if not (pic() and pic()[0] == "op" and pic()[1] == ")"):
                raise ValueError("parenthese fermante manquante")
            position[0] += 1
            return valeur
        raise ValueError("jeton inattendu")

    resultat = expr()
    if position[0] != len(tokens):
        raise ValueError("jetons en trop")
    return resultat


def _formater_nombre(valeur):
    if isinstance(valeur, float) and valeur.is_integer():
        return str(int(valeur))
    if isinstance(valeur, float):
        return f"{valeur:.6g}"
    return str(valeur)


_compteur_rappels = [0]  # deterministe PAR PROCESSUS : meme sequence d'appels => memes ids.


def _traiter_calculer(args):
    expression = args.get("expression")
    if not isinstance(expression, str) or not expression.strip():
        return None, "expression invalide : chaine non vide attendue"
    tokens = _netoyer_expression(expression)
    if tokens is None:
        return None, "expression invalide : caracteres non arithmetiques"
    try:
        resultat = _evaluer_expression(tokens)
    except ZeroDivisionError:
        return None, "division par zero"
    except (ValueError, OverflowError) as erreur:
        return None, f"expression invalide : {erreur}"
    return f"resultat={_formater_nombre(resultat)}", None


def _traiter_traduire(args):
    texte = args.get("texte")
    langue = args.get("langue")
    if not isinstance(texte, str) or not texte.strip():
        return None, "texte invalide : chaine non vide attendue"
    if langue not in LANGUES:
        return None, f"langue invalide : attendu parmi {LANGUES}"
    # Mock DETERMINISTE de traduction (la fixture mesure la charge du catalogue, pas la semantique —
    # limite nommee du protocole AD-22 point 6) : marquage de langue + texte normalise.
    return f"traduction({langue})={texte.strip().upper()}", None


def _traiter_meteo(args):
    ville = args.get("ville")
    if not isinstance(ville, str) or not ville.strip():
        return None, "ville invalide : chaine non vide attendue"
    empreinte = sum(ville.strip().encode("utf-8"))
    temperature = 5 + empreinte % 30
    vent = 3 + (empreinte * 7) % 25
    return f"meteo({ville.strip()})={temperature} C, vent {vent} km/h", None


def _traiter_rappel(args):
    texte = args.get("texte")
    if not isinstance(texte, str) or not texte.strip():
        return None, "texte invalide : chaine non vide attendue"
    _compteur_rappels[0] += 1
    return f"rappel#{_compteur_rappels[0]} enregistre={texte.strip()}", None


def _convertir(valeur, de, vers):
    if FAMILLES_UNITES[de] != FAMILLES_UNITES[vers]:
        return None, f"unites incomparables : {de} -> {vers}"
    if de == "c":
        result = valeur * 9.0 / 5.0 + 32.0 if vers == "f" else valeur
    elif de == "f":
        result = (valeur - 32.0) * 5.0 / 9.0
    elif de == "km":
        result = valeur * 0.621371 if vers == "mi" else valeur
    elif de == "mi":
        result = valeur / 0.621371
    elif de == "kg":
        result = valeur * 2.20462 if vers == "lb" else valeur
    else:
        result = valeur / 2.20462
    return f"{_formater_nombre(round(result, 2))} {vers}", None


def _traiter_convertir(args):
    valeur = args.get("valeur")
    de = args.get("de")
    vers = args.get("vers")
    if not isinstance(valeur, (int, float)) or isinstance(valeur, bool):
        return None, "valeur invalide : nombre attendu"
    if de not in UNITES or vers not in UNITES:
        return None, f"unite invalide : attendu parmi {UNITES}"
    resultat, erreur = _convertir(float(valeur), de, vers)
    return (None, erreur) if erreur else (resultat, None)


def _traiter_echo(args):
    message = args.get("message")
    if not isinstance(message, str):
        return None, "message invalide : chaine attendue"
    return f"echo={message}", None


# --- Fillers (14, pour atteindre N=20) : schemas et descriptions DISTINCTS, deterministes -------------------

def _traiter_compteur_mots(args):
    texte = args.get("texte")
    if not isinstance(texte, str):
        return None, "texte invalide : chaine attendue"
    return f"mots={len(texte.split())}", None


def _traiter_palindrome(args):
    texte = args.get("texte")
    if not isinstance(texte, str):
        return None, "texte invalide : chaine attendue"
    normalise = [c for c in texte.casefold() if c.isalnum()]
    palindrome = normalise == normalise[::-1]
    return f"palindrome={'oui' if palindrome else 'non'}", None


def _traiter_fibonacci(args):
    n = args.get("n")
    if not isinstance(n, int) or isinstance(n, bool) or not (0 <= n <= 90):
        return None, "n invalide : entier entre 0 et 90"
    a, b = 0, 1
    for _ in range(n):
        a, b = b, a + b
    return f"fibonacci({n})={a}", None


def _traiter_est_premier(args):
    n = args.get("n")
    if not isinstance(n, int) or isinstance(n, bool) or not (0 <= n <= 10_000_000):
        return None, "n invalide : entier entre 0 et 10000000"
    if n < 2:
        return f"premier={'non'}", None
    diviseur = 2
    while diviseur * diviseur <= n:
        if n % diviseur == 0:
            return "premier=non", None
        diviseur += 1
    return "premier=oui", None


def _traiter_alphabetiser(args):
    mots = args.get("mots")
    if not isinstance(mots, list) or not (1 <= len(mots) <= 50) or not all(isinstance(m, str) for m in mots):
        return None, "mots invalides : liste de 1 a 50 chaines"
    return f"alphabetise={', '.join(sorted(mots))}", None


def _traiter_moyenne(args):
    valeurs = args.get("valeurs")
    if not isinstance(valeurs, list) or not (1 <= len(valeurs) <= 50) or not all(
        isinstance(v, (int, float)) and not isinstance(v, bool) for v in valeurs
    ):
        return None, "valeurs invalide : liste de 1 a 50 nombres"
    return f"moyenne={round(sum(valeurs) / len(valeurs), 2)}", None


def _traiter_ecart_type(args):
    valeurs = args.get("valeurs")
    if not isinstance(valeurs, list) or not (1 <= len(valeurs) <= 50) or not all(
        isinstance(v, (int, float)) and not isinstance(v, bool) for v in valeurs
    ):
        return None, "valeurs invalide : liste de 1 a 50 nombres"
    moyenne = sum(valeurs) / len(valeurs)
    variance = sum((v - moyenne) ** 2 for v in valeurs) / len(valeurs)
    return f"ecart_type={round(variance ** 0.5, 2)}", None


def _traiter_hex(args):
    valeur = args.get("valeur")
    if not isinstance(valeur, int) or isinstance(valeur, bool) or not (-10**12 <= valeur <= 10**12):
        return None, "valeur invalide : entier dans [-10^12, 10^12]"
    return f"hex={valeur:#x}", None


def _traiter_cesar(args):
    texte = args.get("texte")
    decalage = args.get("decalage")
    if not isinstance(texte, str):
        return None, "texte invalide : chaine attendue"
    if not isinstance(decalage, int) or isinstance(decalage, bool) or not (-25 <= decalage <= 25):
        return None, "decalage invalide : entier entre -25 et 25"
    resultat = []
    for car in texte:
        if "a" <= car <= "z":
            resultat.append(chr((ord(car) - ord("a") + decalage) % 26 + ord("a")))
        elif "A" <= car <= "Z":
            resultat.append(chr((ord(car) - ord("A") + decalage) % 26 + ord("A")))
        else:
            resultat.append(car)
    return f"cesar={''.join(resultat)}", None


def _traiter_couleur_complementaire(args):
    couleur = args.get("couleur")
    if couleur not in COULEURS:
        return None, f"couleur invalide : attendu parmi {COULEURS}"
    return f"complementaire={COMPLEMENT_COULEURS[couleur]}", None


def _traiter_taille_humaine(args):
    octets = args.get("octets")
    if not isinstance(octets, int) or isinstance(octets, bool) or not (0 <= octets <= 10**15):
        return None, "octets invalide : entier dans [0, 10^15]"
    unites = ["o", "Kio", "Mio", "Gio", "Tio"]
    valeur = float(octets)
    indice = 0
    while valeur >= 1024.0 and indice < len(unites) - 1:
        valeur /= 1024.0
        indice += 1
    return f"taille={_formater_nombre(round(valeur, 2))} {unites[indice]}", None


def _traiter_jour_suivant(args):
    jour = args.get("jour")
    if jour not in JOURS:
        return None, f"jour invalide : attendu parmi {JOURS}"
    return f"jour_suivant={JOURS[(JOURS.index(jour) + 1) % len(JOURS)]}", None


def _traiter_inverse(args):
    texte = args.get("texte")
    if not isinstance(texte, str):
        return None, "texte invalide : chaine attendue"
    return f"inverse={texte[::-1]}", None


def _traiter_majuscules(args):
    texte = args.get("texte")
    if not isinstance(texte, str):
        return None, "texte invalide : chaine attendue"
    return f"majuscules={texte.upper()}", None


FILLERS = [
    ("compteur_mots", "Compte le nombre de mots d'un texte.",
     _schema({"texte": {"type": "string", "description": "Texte a compter"}}, ["texte"],
             "Compte les mots separes par des espaces."), _traiter_compteur_mots),
    ("palindrome", "Dit si un texte est un palindrome (ignore la casse et la ponctuation).",
     _schema({"texte": {"type": "string", "description": "Texte a verifier"}}, ["texte"],
             "Verifie que le texte se lit dans les deux sens."), _traiter_palindrome),
    ("fibonacci", "Calcule le n-ieme nombre de Fibonacci.",
     _schema({"n": {"type": "integer", "minimum": 0, "maximum": 90, "description": "Rang (0 = 0)"}},
             ["n"], "Suite de Fibonacci, rang borne."), _traiter_fibonacci),
    ("est_premier", "Dit si un entier est premier.",
     _schema({"n": {"type": "integer", "minimum": 0, "maximum": 10000000, "description": "Entier a tester"}},
             ["n"], "Test de primalite par divisions."), _traiter_est_premier),
    ("alphabetiser", "Range une liste de mots par ordre alphabetique.",
     _schema({"mots": {"type": "array", "items": {"type": "string"}, "maxItems": 50,
                       "description": "Mots a ranger"}}, ["mots"], "Tri alphabeticque d'une liste."),
     _traiter_alphabetiser),
    ("moyenne", "Calcule la moyenne arithmetique d'une liste de nombres.",
     _schema({"valeurs": {"type": "array", "items": {"type": "number"}, "maxItems": 50,
                          "description": "Nombres a moyenner"}}, ["valeurs"], "Moyenne arithmetique."),
     _traiter_moyenne),
    ("ecart_type", "Calcule l'ecart-type (population) d'une liste de nombres.",
     _schema({"valeurs": {"type": "array", "items": {"type": "number"}, "maxItems": 50,
                          "description": "Nombres a ecarter"}}, ["valeurs"], "Ecart-type de population."),
     _traiter_ecart_type),
    ("hex", "Convertit un entier en representation hexadecimale.",
     _schema({"valeur": {"type": "integer", "description": "Entier a convertir"}}, ["valeur"],
             "Entier decimal vers hexa."), _traiter_hex),
    ("cesar", "Chiffre de Cesar : decale les lettres d'un texte.",
     _schema({"texte": {"type": "string", "description": "Texte a chiffrer"},
              "decalage": {"type": "integer", "minimum": -25, "maximum": 25, "description": "Decalage"}},
             ["texte", "decalage"], "Chiffre de Cesar sur a-z/A-Z."), _traiter_cesar),
    ("couleur_complementaire", "Donne la couleur complementaire d'une couleur de base.",
     _schema({"couleur": {"type": "string", "enum": COULEURS, "description": "Couleur de base"}},
             ["couleur"], "Table de complementaires."), _traiter_couleur_complementaire),
    ("taille_humaine", "Formate un nombre d'octets en taille lisible (o, Kio, Mio...).",
     _schema({"octets": {"type": "integer", "minimum": 0, "description": "Nombre d'octets"}},
             ["octets"], "Formatage binaire d'une taille."), _traiter_taille_humaine),
    ("jour_suivant", "Donne le jour suivant un jour de la semaine.",
     _schema({"jour": {"type": "string", "enum": JOURS, "description": "Jour de depart"}},
             ["jour"], "Calcul du jour suivant."), _traiter_jour_suivant),
    ("inverse", "Inverse l'ordre des caracteres d'un texte.",
     _schema({"texte": {"type": "string", "description": "Texte a inverser"}}, ["texte"],
             "Renversement de chaine."), _traiter_inverse),
    ("majuscules", "Passe un texte en majuscules.",
     _schema({"texte": {"type": "string", "description": "Texte a passer en majuscules"}},
             ["texte"], "Conversion en majuscules."), _traiter_majuscules),
]

OUTILS = {
    "calculer": ("Calcule une expression arithmetique (+ - * / % ** et parentheses).",
                 _schema({"expression": {"type": "string",
                                         "description": "Expression arithmetique, ex. 17*23 ou (8+4)*3"}},
                         ["expression"], "Evaluateur arithmetique borne."), _traiter_calculer),
    "traduire": ("Traduit un mot ou texte court vers une langue supportee (mock deterministe).",
                 _schema({"texte": {"type": "string", "description": "Texte a traduire"},
                          "langue": {"type": "string", "enum": LANGUES, "description": "Langue cible"}},
                         ["texte", "langue"], "Traduction vers fr/en/es/de/it."), _traiter_traduire),
    "meteo": ("Donne la meteo (temperature et vent) d'une ville (valeurs deterministes).",
              _schema({"ville": {"type": "string", "description": "Nom de la ville"}},
                      ["ville"], "Meteo simulee deterministe par ville."), _traiter_meteo),
    "rappel": ("Enregistre un rappel avec un identifiant croissant.",
               _schema({"texte": {"type": "string", "description": "Contenu du rappel"}},
                       ["texte"], "Bloc-notes de rappels."), _traiter_rappel),
    "convertir": ("Convertit une valeur entre unites (c/f, km/mi, kg/lb).",
                  _schema({"valeur": {"type": "number", "description": "Valeur a convertir"},
                           "de": {"type": "string", "enum": UNITES, "description": "Unite source"},
                           "vers": {"type": "string", "enum": UNITES, "description": "Unite cible"}},
                          ["valeur", "de", "vers"], "Conversions d'unites."), _traiter_convertir),
    "echo": ("Renvoie exactement le message recus.",
             _schema({"message": {"type": "string", "description": "Message a renvoyer"}},
                     ["message"], "Echo de message."), _traiter_echo),
}


def construire_outils(nombre):
    """Liste des outils publies : coeurs d'abord (ordre fixe), puis fillers jusqu'a `nombre`."""
    if not isinstance(nombre, int) or nombre < 0 or nombre > len(CORE) + len(FILLERS):
        raise ValueError(f"--outils doit etre un entier entre 0 et {len(CORE) + len(FILLERS)}")
    coeurs = [(nom,) + OUTILS[nom] for nom in CORE[:nombre]]
    fillers = FILLERS[: max(0, nombre - len(CORE))]
    return coeurs + fillers


def _ligne_args(args):
    """Premiere ligne DETERMINISTE des arguments recus (donnee brute pour l'extrait ledger)."""
    morceaux = []
    for cle in sorted(args.keys()) if isinstance(args, dict) else []:
        valeur = args[cle]
        texte = json.dumps(valeur, ensure_ascii=False)
        if len(texte) > 40:
            texte = texte[:37] + "..."
        morceaux.append(f"{cle}={texte}")
    return "args(" + ", ".join(morceaux) + ")"


def traiter_appel(nom, arguments, outils):
    """(texte, est_erreur) — isError sur arguments invalides (le serveur valide ses propres schemas)."""
    entree = outils.get(nom)
    if entree is None:
        return f"outil inconnu : {nom}", True
    if not isinstance(arguments, dict):
        return "arguments invalide : objet attendu", True
    requis = entree[2].get("required", [])
    manquants = [cle for cle in requis if cle not in arguments]
    if manquants:
        return f"arguments invalides : manquants {manquants}", True
    resultat, erreur = entree[3](arguments)
    prefixe = _ligne_args(arguments)
    if erreur is not None:
        return f"{prefixe} | erreur : {erreur}", True
    return f"{prefixe} | {resultat}", False


# --- Boucle JSON-RPC 2.0 sur stdio (newline-delimited) --------------------------------------------------------

def _ecrire(message):
    sys.stdout.write(json.dumps(message, ensure_ascii=False) + "\n")
    sys.stdout.flush()


def _reponse(id_, resultat):
    _ecrire({"jsonrpc": "2.0", "id": id_, "result": resultat})


def _erreur(id_, code, message_texte):
    _ecrire({"jsonrpc": "2.0", "id": id_, "error": {"code": code, "message": message_texte}})


def boucle(nombre_outils):
    outils_publics = construire_outils(nombre_outils)
    outils_par_nom = {nom: (nom, description, schema, fonction) for nom, description, schema, fonction in outils_publics}

    def nettoyer(signum, frame):
        try:
            sys.stdout.flush()
        except Exception:
            pass
        os._exit(0)

    signal.signal(signal.SIGTERM, nettoyer)
    signal.signal(signal.SIGINT, nettoyer)

    for ligne in sys.stdin:
        ligne = ligne.strip()
        if not ligne:
            continue
        try:
            requete = json.loads(ligne)
        except json.JSONDecodeError:
            _erreur(None, -32700, "JSON invalide")
            continue
        if isinstance(requete, list):  # batch : traite chaque element, repond par id.
            for element in requete:
                _dispatcher(element, outils_par_nom)
            continue
        _dispatcher(requete, outils_par_nom)
    # EOF stdin : fermeture propre (le pere peut aussi SIGTERM — meme sortie).
    try:
        sys.stdout.flush()
    except Exception:
        pass
    os._exit(0)


def _dispatcher(requete, outils_par_nom):
    if not isinstance(requete, dict):
        _erreur(None, -32600, "Requete invalide")
        return
    id_ = requete.get("id")
    methode = requete.get("method")
    params = requete.get("params") or {}
    notification = id_ is None

    if methode == "initialize":
        version = params.get("protocolVersion") or "2025-06-18"
        _reponse(id_, {
            "protocolVersion": version,
            "capabilities": {"tools": {"listChanged": False}},
            "serverInfo": {"name": "fixture-mcp", "version": "1.0.0"},
        })
    elif methode == "notifications/initialized" or (isinstance(methode, str) and methode.startswith("notifications/")):
        pass  # notification : aucune reponse.
    elif methode == "ping":
        if not notification:
            _reponse(id_, {})
    elif methode == "tools/list":
        outils = []
        for nom, description, schema, _fonction in outils_par_nom.values():
            outils.append({"name": nom, "description": description, "inputSchema": schema})
        if not notification:
            _reponse(id_, {"tools": outils})
    elif methode == "tools/call":
        nom = params.get("name")
        arguments = params.get("arguments") or {}
        if not isinstance(nom, str):
            if not notification:
                _erreur(id_, -32602, "params.name absent")
            return
        texte, est_erreur = traiter_appel(nom, arguments, outils_par_nom)
        if not notification:
            _reponse(id_, {"content": [{"type": "text", "text": texte}], "isError": est_erreur})
    elif notification:
        pass  # notification inconnue : ignoree (le protocole ne repond pas aux notifications).
    else:
        _erreur(id_, -32601, f"Methode inconnue : {methode}")


# --- Selftest : protocole AD-22 point 6 rejoue contre soi-meme --------------------------------------------------

def _selftest():
    checks = [0, 0]  # [ok, total]

    def verifier(condition, libelle):
        checks[1] += 1
        if condition:
            checks[0] += 1
            print(f"OK   {libelle}")
        else:
            print(f"FAIL {libelle}")

    script = os.path.abspath(__file__)
    for nombre in (0, 5, 10, 15, 20):
        processus = subprocess.Popen(
            [sys.executable, script, "--outils", str(nombre)],
            stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True,
        )

        def envoyer(message):
            processus.stdin.write(json.dumps(message, ensure_ascii=False) + "\n")
            processus.stdin.flush()

        def lire():
            ligne = processus.stdout.readline()
            if not ligne:
                raise RuntimeError("fixture muette — processus mort ?")
            return json.loads(ligne)

        envoyer({"jsonrpc": "2.0", "id": 1, "method": "initialize",
                 "params": {"protocolVersion": "2025-06-18", "capabilities": {},
                            "clientInfo": {"name": "selftest", "version": "0"}}})
        reponse = lire()
        verifier(reponse.get("id") == 1, f"N={nombre} initialize id correct")
        resultat = reponse.get("result") or {}
        verifier(resultat.get("protocolVersion") == "2025-06-18", f"N={nombre} protocolVersion echo")
        verifier("tools" in (resultat.get("capabilities") or {}), f"N={nombre} capabilities.tools")
        verifier((resultat.get("serverInfo") or {}).get("name") == "fixture-mcp", f"N={nombre} serverInfo")
        envoyer({"jsonrpc": "2.0", "method": "notifications/initialized"})
        envoyer({"jsonrpc": "2.0", "id": 2, "method": "tools/list", "params": {}})
        reponse = lire()
        outils = (reponse.get("result") or {}).get("tools")
        verifier(isinstance(outils, list) and len(outils) == nombre, f"N={nombre} tools/list au compte ({nombre})")
        noms = [o["name"] for o in outils] if isinstance(outils, list) else []
        reserves = {"read_file", "glob", "write_artifact", "run_script", "update_state", "web_search", "fetch_url"}
        verifier(len(set(noms)) == len(noms), f"N={nombre} noms uniques")
        verifier(not (set(noms) & reserves), f"N={nombre} aucun nom reserve")
        verifier(all("__" not in n for n in noms), f"N={nombre} aucun nom avec __")
        verifier(all(isinstance(o.get("inputSchema"), dict) and o["inputSchema"].get("type") == "object"
                     for o in outils) if isinstance(outils, list) else False, f"N={nombre} schemas object")
        if nombre >= 1:
            verifier(noms[0] == "calculer", f"N={nombre} premier outil = calculer")
        if nombre >= 6:
            verifier("echo" in noms, f"N={nombre} echo present")
        # A N=0 aucun outil n'est publie : seuls les checks outil-inconnu / SIGTERM s'appliquent.
        if nombre >= 1:
            # Appels valides + determinisme + arguments echoes.
            envoyer({"jsonrpc": "2.0", "id": 3, "method": "tools/call",
                     "params": {"name": "calculer", "arguments": {"expression": "17*23"}}})
            reponse = lire()
            contenu = (reponse.get("result") or {}).get("content") or []
            texte = contenu[0]["text"] if contenu else ""
            verifier((reponse.get("result") or {}).get("isError") is False, f"N={nombre} calculer 17*23 sans erreur")
            verifier("resultat=391" in texte, f"N={nombre} calculer 17*23 = 391")
            verifier(texte.startswith("args(expression="), f"N={nombre} arguments echoes en premiere ligne")
            envoyer({"jsonrpc": "2.0", "id": 4, "method": "tools/call",
                     "params": {"name": "calculer", "arguments": {"expression": "17*23"}}})
            reponse = lire()
            contenu2 = (reponse.get("result") or {}).get("content") or []
            verifier(contenu2 and contenu2[0]["text"] == texte, f"N={nombre} determinisme (memoire)")
            # Arguments invalides -> isError typé (jamais un crash).
            envoyer({"jsonrpc": "2.0", "id": 5, "method": "tools/call",
                     "params": {"name": "calculer", "arguments": {"expression": "17*"}}})
            reponse = lire()
            verifier((reponse.get("result") or {}).get("isError") is True, f"N={nombre} expression invalide -> isError")
            envoyer({"jsonrpc": "2.0", "id": 6, "method": "tools/call",
                     "params": {"name": "traduire", "arguments": {"texte": "bonjour"}}})
            reponse = lire()
            verifier((reponse.get("result") or {}).get("isError") is True, f"N={nombre} argument manquant -> isError")
        # Outil inconnu -> isError.
        envoyer({"jsonrpc": "2.0", "id": 7, "method": "tools/call",
                 "params": {"name": "nimportequoi", "arguments": {}}})
        reponse = lire()
        verifier((reponse.get("result") or {}).get("isError") is True, f"N={nombre} outil inconnu -> isError")
        # SIGTERM propre (discipline bug id 11 applique a la fixture).
        processus.send_signal(signal.SIGTERM)
        try:
            code = processus.wait(timeout=3)
        except subprocess.TimeoutExpired:
            processus.kill()
            code = None
        verifier(code == 0, f"N={nombre} SIGTERM propre (exit 0)")

    # Priorite operateur + division par zero + envoie de meteo deterministe.
    verifier(_evaluer_expression(_netoyer_expression("2+2*3")) == 8.0, "priorite operateurs 2+2*3 = 8")
    verifier(_evaluer_expression(_netoyer_expression("(8+4)*3")) == 36.0, "parentheses (8+4)*3 = 36")
    resultat_div0, erreur_div0 = _traiter_calculer({"expression": "1/0"})
    verifier(resultat_div0 is None and erreur_div0 is not None, "division par zero refusee")
    table_six = {nom: (nom, d, s, f) for nom, d, s, f in construire_outils(6)}
    meteo_a = traiter_appel("meteo", {"ville": "Lyon"}, table_six)
    verifier(meteo_a[1] is False and "Lyon" in meteo_a[0], "meteo Lyon repond")

    print(f"selftest fixture : {checks[0]}/{checks[1]} checks OK")
    return 0 if checks[0] == checks[1] else 1


def main():
    args = sys.argv[1:]
    if "--selftest" in args:
        sys.exit(_selftest())
    nombre = 6  # defaut : les 6 outils coeur.
    if "--outils" in args:
        try:
            nombre = int(args[args.index("--outils") + 1])
        except (ValueError, IndexError):
            print("--outils attend un entier", file=sys.stderr)
            sys.exit(2)
    try:
        construire_outils(nombre)
    except ValueError as erreur:
        print(str(erreur), file=sys.stderr)
        sys.exit(2)
    boucle(nombre)


if __name__ == "__main__":
    main()