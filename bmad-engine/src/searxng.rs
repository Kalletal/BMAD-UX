//! `bmad-engine/src/searxng.rs` — client SearXNG sans clé (E13 S1 / AD-22 point 5).
//!
//! Le SEUL moteur réellement sans clé (contrainte gelée Gilles) : instance URL configurée par
//! l'utilisateur (auto-hébergée sur le PC fixe, recette AD-22 point 7), gategardée par le switch
//! miroité `ConfigurerMcp`. Bornes AD-22 pt 5 MOT POUR MOT :
//!
//! - [`rechercher`] — `GET {url}/search?q=<requête>&format=json` (+ `categories`/`language`/
//!   `pageno` optionnels UNIQUEMENT), timeout 15 s, ≤ 10 résultats + marqueur explicite de
//!   troncature, titre/URL/snippet tronqués PAR résultat (HTML retiré du snippet — « HTML
//!   complet jamais au fil » au sens strict), bloc sérialisé ≤ 32 KiB + marqueur ;
//! - [`fetcher`] — schémas `http`/`https` seuls (`file://` et autres → `scheme_refuse`),
//!   redirections ≤ 3 (plafond honnête, jamais silencieux), types de contenu `text/*` +
//!   `application/json` seuls (binaire → `type_refuse`), corps borné 256 KiB (même plafond que
//!   `read_file`) + marqueur, lecture bornée chunk par chunk — JAMAIS d'exécution, JAMAIS
//!   d'écriture : le résultat est du texte au fil, point.
//!
//! Zéro cookie, zéro identifiant, zéro en-tête traçable, zéro télémétrie (solution-design l.168) :
//! les seules destinations sortantes de l'app restent le serveur d'inférence configuré et
//! l'instance SearXNG opt-in. Échec HONNÊTE (INV-2) : une instance sans `format=json` activé
//! répond 403 (corps HTML) → [`ErreurSearxng::FormatJsonDesactive`] avec message actionnable
//! (recette AD-22 pt 7, ligne `search.formats`) — jamais un échec muet ni un faux « Connecté ».
//!
//! Le GARDE-FOU E12 point 4 est CONSOMMÉ TEL QUEL côté seam ([`crate::outils`]) : `externe:true`
//! + `source: searxng/…` → marqueur dur au fil, taint du tour → approbation V8, champs additifs
//! ledger — aucune variante web. Ce module ne fait que le transport borné + le tri typé.

use std::time::Duration;

use serde::Deserialize;
use serde_json::{json, Value};

// --- Bornes contractuelles (AD-22 point 5 — valeurs PROPOSÉES, recalibrage pilote) -------------------------------

/// Timeout recherche SearXNG (AD-22 pt 5 — même discipline que les bornes MCP, recalibrage pilote).
pub const BORNE_RECHERCHE_SEARXNG: Duration = Duration::from_secs(15);
/// Résultats retenus ≤ 10 — au-delà, marqueur EXPLICITE de troncature, jamais silencieux.
pub const PLAFOND_RESULTATS_SEARXNG: usize = 10;
/// Bloc de résultats sérialisé borné 32 KiB + marqueur (AD-22 pt 5).
pub const PLAFOND_BLOC_RESULTATS_OCTETS: usize = 32 * 1024;
/// Corps `fetch_url` borné 256 KiB — MÊME plafond que `read_file` (AD-12/AD-22 pt 5).
pub const PLAFOND_CORPS_FETCH_OCTETS: usize = bmad_core::outils::PLAFOND_LECTURE_OCTETS;
/// Corps JSON de recherche borné 4 MiO — plafond GÉNÉREUX pour un JSON SearXNG légitime
/// (≤ 10 résultats avec snippets) ; au-delà, refus typé — un corps énorme (instance mal
/// configurée ou hostile) n'est JAMAIS bufferisé entièrement en mémoire.
pub const PLAFOND_CORPS_RECHERCHE_OCTETS: usize = 4 * 1024 * 1024;
/// Redirections `fetch_url` ≤ 3 — au-delà, refus typé honnête (Design Notes du plan).
pub const PLAFOND_REDIRECTIONS_FETCH: usize = 3;

/// Marqueur de troncature du NOMBRE de résultats (10e résultat retenu sur plus).
pub const MARQUEUR_TRONCATURE_RESULTATS: &str = "[tronqué : 10 résultats atteints]";
/// Marqueur de troncature du BLOC sérialisé (32 KiB atteints) — même idiome que le glob.
pub const MARQUEUR_TRONCATURE_BLOC: &str = "\n[tronqué : 32 KiB atteints]";
/// Marqueur de troncature du CORPS `fetch_url` (256 KiB atteints) — même idiome que la lecture.
pub const MARQUEUR_TRONCATURE_CORPS: &str = "\n[tronqué : 256 KiB atteints]";

/// Plafonds PAR CHAMP de résultat (caractères) — troncature avec ellipse explicite.
pub const PLAFOND_TITRE_CARACTERES: usize = 200;
pub const PLAFOND_URL_CARACTERES: usize = 300;
pub const PLAFOND_SNIPPET_CARACTERES: usize = 400;

// --- Erreurs typées — causes citables au `tool_result`, JAMAIS un échec muet ------------------------------------

/// Erreurs du client SearXNG — codes citables au ledger (`tool_result.cause`) et au modèle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErreurSearxng {
    /// Instance sans `format=json` activé : HTTP 403 ou corps HTML (AD-22 pt 5/7). Message
    /// ACTIONNABLE (ligne `search.formats`) — jamais un échec muet ni un faux « Connecté ».
    FormatJsonDesactive,
    /// `fetch_url` : schéma hors http/https (`file://`, `data:`, …) — JAMAIS d'accès fichier.
    SchemeRefuse { url: String },
    /// `fetch_url` : type de contenu hors `text/*` + `application/json` (binaire refusé).
    TypeRefuse { content_type: String },
    /// `fetch_url` : chaîne de redirections au-delà du plafond ≤ 3 — refus HONNÊTE.
    TropDeRedirections,
    /// Statut HTTP inattendu (cause citable par le statut).
    StatutInattendu { statut: u16 },
    /// Corps JSON illisible ou sans tableau `results` (recherche).
    ReponseIllisible,
    /// Corps de recherche au-delà de [`PLAFOND_CORPS_RECHERCHE_OCTETS`] — lecture bornée
    /// chunk par chunk (même discipline que [`fetcher`]) ; le message cite les octets lus.
    CorpsTropVolumineux { octets: usize },
    /// Erreur transport/reqwest — message citable, jamais un panic.
    Transport(String),
    /// Timeout (borne [`BORNE_RECHERCHE_SEARXNG`]).
    Timeout,
}

impl ErreurSearxng {
    /// Code citable au ledger (`tool_result.cause`).
    pub fn code(&self) -> &'static str {
        match self {
            ErreurSearxng::FormatJsonDesactive => "searxng_format_json_desactive",
            ErreurSearxng::SchemeRefuse { .. } => "scheme_refuse",
            ErreurSearxng::TypeRefuse { .. } => "type_refuse",
            ErreurSearxng::TropDeRedirections => "trop_de_redirections",
            ErreurSearxng::StatutInattendu { .. } => "statut_inattendu",
            ErreurSearxng::ReponseIllisible => "reponse_illisible",
            ErreurSearxng::CorpsTropVolumineux { .. } => "corps_trop_volumineux",
            ErreurSearxng::Transport(_) => "transport_searxng",
            ErreurSearxng::Timeout => "timeout_searxng",
        }
    }

    /// Message lisible (rendu au modèle, une ligne bornée) — le 403 porte la recette actionnable.
    pub fn message(&self) -> String {
        match self {
            ErreurSearxng::FormatJsonDesactive => "l'instance SearXNG a refusé le format JSON (HTTP 403 ou réponse HTML) — ajoute `- json` sous `search.formats` dans son settings.yml (recette AD-22 pt 7), puis redémarre le conteneur".to_owned(),
            ErreurSearxng::SchemeRefuse { url } => format!("schéma refusé — seuls http/https sont récupérables : {url:?}"),
            ErreurSearxng::TypeRefuse { content_type } => format!("type de contenu refusé — seuls `text/*` et `application/json` sont acceptés : {content_type:?}"),
            ErreurSearxng::TropDeRedirections => "chaîne de redirections au-delà du plafond (≤ 3) — URL non récupérée".to_owned(),
            ErreurSearxng::StatutInattendu { statut } => format!("réponse HTTP inattendue : statut {statut}"),
            ErreurSearxng::ReponseIllisible => "réponse SearXNG illisible — JSON attendu avec un tableau `results`".to_owned(),
            ErreurSearxng::CorpsTropVolumineux { octets } => format!("corps de recherche au-delà du plafond de {} octets ({} lus) — instance SearXNG trop babillarde ou mal configurée", PLAFOND_CORPS_RECHERCHE_OCTETS, octets),
            ErreurSearxng::Transport(m) => m.clone(),
            ErreurSearxng::Timeout => "timeout SearXNG (borne 15 s)".to_owned(),
        }
    }
}

fn erreur_transport(e: reqwest::Error) -> ErreurSearxng {
    if e.is_timeout() {
        ErreurSearxng::Timeout
    } else {
        ErreurSearxng::Transport(e.to_string())
    }
}

// --- Arguments typés (schéma publié ↔ validation engine-side, idiomme `executer_appel_mcp`) ----------------------

/// `web_search` — requête + paramètres optionnels SearXNG UNIQUEMENT (`categories`, `language`,
/// `pageno` — rien d'autre ne part vers l'instance). `deny_unknown_fields` : champ inconnu =
/// refus `schema_invalide` au seam (même discipline que les arguments cœur).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArgsWebSearch {
    pub requete: String,
    #[serde(default)]
    pub categories: Option<String>,
    #[serde(default)]
    pub language: Option<String>,
    #[serde(default)]
    pub pageno: Option<u32>,
}

/// `fetch_url` — une URL http(s) ; le schéma est re-vérifié au client (défense en profondeur).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArgsFetchUrl {
    pub url: String,
}

/// Arguments web validés engine-side — prêts pour le client borné.
#[derive(Debug, Clone)]
pub enum ArgumentsWeb {
    Recherche(ArgsWebSearch),
    Fetch(ArgsFetchUrl),
}

/// Validation engine-side des arguments d'un outil web (le seam appelle AVANT tout appel
/// sortant) : JSON objet parsé par struct typée (`deny_unknown_fields`), champs requis non
/// vides, sans NUL. `Err(message)` = refus `schema_invalide` citable au seam.
pub fn valider_arguments_web(nom: &str, arguments: &str) -> Result<ArgumentsWeb, String> {
    match nom {
        "web_search" => {
            let args: ArgsWebSearch =
                serde_json::from_str(arguments).map_err(|e| format!("arguments web_search invalides : {e}"))?;
            if args.requete.trim().is_empty() || args.requete.contains('\0') {
                return Err("web_search exige une `requete` non vide et sans NUL".to_owned());
            }
            if args.pageno == Some(0) {
                return Err("web_search `pageno` commence à 1".to_owned());
            }
            Ok(ArgumentsWeb::Recherche(args))
        }
        "fetch_url" => {
            let args: ArgsFetchUrl =
                serde_json::from_str(arguments).map_err(|e| format!("arguments fetch_url invalides : {e}"))?;
            if args.url.trim().is_empty() || args.url.contains('\0') {
                return Err("fetch_url exige une `url` non vide et sans NUL".to_owned());
            }
            Ok(ArgumentsWeb::Fetch(args))
        }
        autre => Err(format!("outil web inconnu {autre:?}")),
    }
}

// --- Fonctions PURES (testables sans réseau) ----------------------------------------------------------------------

/// Encodage percent (unreserved `A-Za-z0-9-_.~` seuls en clair) — la requête part EN TEXTE dans
/// l'URL, jamais concatenée en shell ni injectée brute.
pub fn encoder(valeur: &str) -> String {
    let mut sortie = String::with_capacity(valeur.len());
    for octet in valeur.bytes() {
        match octet {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => sortie.push(octet as char),
            _ => sortie.push_str(&format!("%{octet:02X}")),
        }
    }
    sortie
}

/// Options optionnelles de recherche — STRICTEMENT `categories`/`language`/`pageno` (AD-22 pt 5 :
/// « rien d'autre »).
#[derive(Debug, Clone, Default)]
pub struct OptionsRecherche {
    pub categories: Option<String>,
    pub language: Option<String>,
    pub pageno: Option<u32>,
}

impl OptionsRecherche {
    /// Depuis les arguments validés (champs vides traités comme absents).
    pub fn depuis(args: &ArgsWebSearch) -> Self {
        let non_vide = |v: &Option<String>| v.as_ref().filter(|s| !s.trim().is_empty()).cloned();
        Self { categories: non_vide(&args.categories), language: non_vide(&args.language), pageno: args.pageno }
    }
}

/// L'URL de recherche : `GET {base}/search?q=<requête>&format=json` (+ optionnels uniquement).
/// La base doit être une URL http(s) — sinon [`ErreurSearxng::SchemeRefuse`] (jamais de base
/// vide ni `file://` : défense en profondeur, le switch miroité est déjà vérifié au seam).
/// La base est NORMALISÉE via l'URL parsée : query/fragment d'une URL configurée par
/// l'utilisateur ne contaminent JAMAIS l'URL de recherche (malformation silencieuse) ; seul
/// le chemin (éventuel préfixe d'installation) est conservé.
pub fn construire_url_recherche(url_base: &str, requete: &str, options: &OptionsRecherche) -> Result<String, ErreurSearxng> {
    let mut parsed = reqwest::Url::parse(url_base.trim()).map_err(|_| ErreurSearxng::SchemeRefuse { url: url_base.to_owned() })?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return Err(ErreurSearxng::SchemeRefuse { url: url_base.to_owned() });
    }
    parsed.set_query(None);
    parsed.set_fragment(None);
    let prefixe = parsed.path().trim_end_matches('/');
    parsed.set_path(&format!("{prefixe}/search"));
    let mut query = format!("q={}&format=json", encoder(requete));
    if let Some(categories) = &options.categories {
        query.push_str(&format!("&categories={}", encoder(categories)));
    }
    if let Some(language) = &options.language {
        query.push_str(&format!("&language={}", encoder(language)));
    }
    if let Some(pageno) = options.pageno {
        query.push_str(&format!("&pageno={pageno}"));
    }
    parsed.set_query(Some(&query));
    Ok(parsed.to_string())
}

/// Retire les balises (`<…>`) et plisse les espaces — « HTML complet jamais au fil » au sens
/// strict (Design Notes du plan) : titre et snippet passent par ici AVANT troncature.
pub fn retirer_html(texte: &str) -> String {
    let mut sortie = String::with_capacity(texte.len());
    let mut dans_balise = false;
    for c in texte.chars() {
        match c {
            '<' => dans_balise = true,
            '>' if dans_balise => dans_balise = false,
            _ if !dans_balise => sortie.push(c),
            _ => {}
        }
    }
    sortie.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Troncature PAR CARACTÈRES avec ellipse explicite — jamais silencieuse.
pub fn tronquer_caracteres(texte: &str, plafond: usize) -> String {
    if texte.chars().count() <= plafond {
        return texte.to_owned();
    }
    let mut tronque: String = texte.chars().take(plafond).collect();
    tronque.push('…');
    tronque
}

/// Un résultat web RETENU — titre/URL/extrait déjà nettoyés et tronqués (HTML retiré).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResultatRetenu {
    pub titre: String,
    pub url: String,
    pub extrait: String,
}

/// Le bloc de résultats sérialisé — texte au fil + comptes honnêtes (troncatures explicites).
#[derive(Debug, Clone)]
pub struct BlocResultats {
    pub texte: String,
    pub nb_retenus: usize,
    pub nb_total: usize,
    pub tronque_resultats: bool,
    pub tronque_bloc: bool,
}

/// Assemblage PUR du bloc : ≤ 10 résultats retenus (marqueur EXPLICITE au-delà), un objet JSON
/// par ligne (`titre`/`url`/`extrait`, HTML retiré + tronqué par champ), bloc ≤ 32 KiB +
/// marqueur. Zéro réseau — testable sur fixtures.
pub fn assembler_bloc(resultats: &[Value]) -> BlocResultats {
    let total = resultats.len();
    let retenus: Vec<ResultatRetenu> = resultats
        .iter()
        .take(PLAFOND_RESULTATS_SEARXNG)
        .map(|r| {
            let champ = |cle: &str| r.get(cle).and_then(Value::as_str).unwrap_or("");
            ResultatRetenu {
                titre: tronquer_caracteres(&retirer_html(champ("title")), PLAFOND_TITRE_CARACTERES),
                url: tronquer_caracteres(champ("url"), PLAFOND_URL_CARACTERES),
                extrait: tronquer_caracteres(&retirer_html(champ("content")), PLAFOND_SNIPPET_CARACTERES),
            }
        })
        .collect();
    let mut lignes: Vec<String> = retenus
        .iter()
        .map(|r| serde_json::to_string(&json!({ "titre": r.titre, "url": r.url, "extrait": r.extrait })).unwrap_or_default())
        .collect();
    let tronque_resultats = total > PLAFOND_RESULTATS_SEARXNG;
    if tronque_resultats {
        lignes.push(format!(
            "{MARQUEUR_TRONCATURE_RESULTATS} — {} retenus sur {total} au total",
            retenus.len()
        ));
    }
    if lignes.is_empty() {
        lignes.push("(aucun résultat)".to_owned());
    }
    let (texte, tronque_bloc) = borner_bloc(lignes.join("\n"));
    BlocResultats { texte, nb_retenus: retenus.len(), nb_total: total, tronque_resultats, tronque_bloc }
}

/// Bornage PUR du bloc sérialisé à [`PLAFOND_BLOC_RESULTATS_OCTETS`] : coupe à une frontière de
/// caractère (jamais de panic UTF-8) + marqueur EXPLICITE. Garde défensive — les plafonds PAR
/// CHAMP (titre/URL/snippet) tiennent déjà le bloc sous le plafond dans le cas courant ; la
/// borne contractuelle AD-22 pt 5 tient QUAND MÊME son garde, testable isolément.
pub fn borner_bloc(texte: String) -> (String, bool) {
    if texte.len() <= PLAFOND_BLOC_RESULTATS_OCTETS {
        return (texte, false);
    }
    let mut fin = PLAFOND_BLOC_RESULTATS_OCTETS;
    while !texte.is_char_boundary(fin) {
        fin -= 1;
    }
    let mut coupe = texte[..fin].to_owned();
    coupe.push_str(MARQUEUR_TRONCATURE_BLOC);
    (coupe, true)
}

/// Le texte au fil d'un `fetch_url` abouti — borné 256 KiB + marqueur explicite.
#[derive(Debug, Clone)]
pub struct TexteFil {
    pub texte: String,
    pub octets: u64,
    pub tronque: bool,
}

// --- Client réseau (reqwest existant — aucune dépendance neuve) ---------------------------------------------------

/// Le client de recherche : timeout 15 s, AUCUN en-tête traçable ajouté (zéro télémétrie,
/// zéro identifiant — l.168).
fn client() -> Result<reqwest::Client, ErreurSearxng> {
    reqwest::Client::builder()
        .timeout(BORNE_RECHERCHE_SEARXNG)
        .build()
        .map_err(|e| ErreurSearxng::Transport(e.to_string()))
}

/// `web_search` — `GET {url}/search?q=…&format=json` borné 15 s ; ≤ 10 résultats + marqueur,
/// bloc ≤ 32 KiB + marqueur (assemblage PUR [`assembler_bloc`]). Échec HONNÊTE : 403/corps HTML
/// → [`ErreurSearxng::FormatJsonDesactive`] (recette AD-22 pt 7), jamais un silence.
pub async fn rechercher(url_base: &str, requete: &str, options: &OptionsRecherche) -> Result<BlocResultats, ErreurSearxng> {
    let url = construire_url_recherche(url_base, requete, options)?;
    let client = client()?;
    let reponse = client.get(&url).send().await.map_err(erreur_transport)?;
    let statut = reponse.status();
    if statut == reqwest::StatusCode::FORBIDDEN {
        return Err(ErreurSearxng::FormatJsonDesactive);
    }
    if !statut.is_success() {
        return Err(ErreurSearxng::StatutInattendu { statut: statut.as_u16() });
    }
    let content_type = reponse
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_ascii_lowercase();
    if content_type.contains("text/html") {
        // Corps HTML là où le JSON est attendu : même cause actionnable que le 403 (AD-22 pt 5).
        return Err(ErreurSearxng::FormatJsonDesactive);
    }
    // Lecture bornée CHUNK PAR CHUNK (même discipline que [`fetcher`]) : un corps JSON énorme
    // n'est jamais bufferisé entièrement — au-delà du plafond, refus typé, JAMAIS muet.
    let mut reponse = reponse;
    let mut brut = Vec::new();
    while let Some(chunk) = reponse.chunk().await.map_err(erreur_transport)? {
        if brut.len() + chunk.len() > PLAFOND_CORPS_RECHERCHE_OCTETS {
            return Err(ErreurSearxng::CorpsTropVolumineux { octets: brut.len() + chunk.len() });
        }
        brut.extend_from_slice(&chunk);
    }
    let corps = String::from_utf8_lossy(&brut).into_owned();
    let valeur: Value = serde_json::from_str(&corps).map_err(|_| ErreurSearxng::ReponseIllisible)?;
    let resultats = valeur.get("results").and_then(Value::as_array).ok_or(ErreurSearxng::ReponseIllisible)?;
    Ok(assembler_bloc(resultats))
}

/// `fetch_url` — TEXTE SEUL, bornes AD-22 pt 5 mot pour mot : schémas http/https seuls
/// ([`ErreurSearxng::SchemeRefuse`]), redirections ≤ 3 suivies MANUELLEMENT (plafond honnête),
/// content-type `text/*` + `application/json` seuls ([`ErreurSearxng::TypeRefuse`]), corps ≤
/// 256 KiB lu chunk par chunk + marqueur. JAMAIS d'exécution, JAMAIS d'écriture — le résultat
/// est du texte, point. Aucun en-tête traçable (zéro télémétrie).
pub async fn fetcher(url: &str) -> Result<TexteFil, ErreurSearxng> {
    let parsed = reqwest::Url::parse(url).map_err(|_| ErreurSearxng::SchemeRefuse { url: url.to_owned() })?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return Err(ErreurSearxng::SchemeRefuse { url: url.to_owned() });
    }
    // Redirections suivies MANUELLEMENT : `Policy::none()` rend chaque 3xx — le plafond ≤ 3 est
    // HONNÊTE (refus typé au-delà), jamais silencieuse ni déléguée au client.
    let client = reqwest::Client::builder()
        .timeout(BORNE_RECHERCHE_SEARXNG)
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|e| ErreurSearxng::Transport(e.to_string()))?;
    let mut courant = parsed;
    let mut redirections = 0usize;
    let reponse = loop {
        let r = client.get(courant.clone()).send().await.map_err(erreur_transport)?;
        let statut = r.status();
        if statut.is_redirection() {
            if redirections >= PLAFOND_REDIRECTIONS_FETCH {
                return Err(ErreurSearxng::TropDeRedirections);
            }
            let Some(location) = r.headers().get(reqwest::header::LOCATION).and_then(|v| v.to_str().ok()) else {
                return Err(ErreurSearxng::StatutInattendu { statut: statut.as_u16() });
            };
            courant = courant.join(location).map_err(|_| ErreurSearxng::StatutInattendu { statut: statut.as_u16() })?;
            // Schéma RE-VÉRIFIÉ après chaque join : une 302 vers `file:`/`data:` doit remonter
            // en refus typé contractuel `scheme_refuse`, pas en erreur Transport générique.
            if !matches!(courant.scheme(), "http" | "https") {
                return Err(ErreurSearxng::SchemeRefuse { url: courant.to_string() });
            }
            redirections += 1;
            continue;
        }
        break r;
    };

    if !reponse.status().is_success() {
        return Err(ErreurSearxng::StatutInattendu { statut: reponse.status().as_u16() });
    }
    let content_type = reponse
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_ascii_lowercase();
    let texte_seul = content_type.starts_with("text/") || content_type.starts_with("application/json");
    if !texte_seul {
        return Err(ErreurSearxng::TypeRefuse {
            content_type: if content_type.is_empty() { "absent".to_owned() } else { content_type },
        });
    }

    // Lecture bornée CHUNK PAR CHUNK : la mémoire ne déborde jamais au-delà du plafond ; au-delà,
    // coupe + marqueur EXPLICITE de troncature (jamais silencieuse).
    let mut reponse = reponse;
    let mut brut = Vec::new();
    let mut tronque = false;
    while let Some(chunk) = reponse.chunk().await.map_err(erreur_transport)? {
        if brut.len() + chunk.len() > PLAFOND_CORPS_FETCH_OCTETS {
            let restant = PLAFOND_CORPS_FETCH_OCTETS.saturating_sub(brut.len());
            brut.extend_from_slice(&chunk[..restant]);
            tronque = true;
            break;
        }
        brut.extend_from_slice(&chunk);
    }
    let octets = brut.len() as u64;
    let texte = String::from_utf8_lossy(&brut).into_owned();
    let texte = if tronque { format!("{texte}{MARQUEUR_TRONCATURE_CORPS}") } else { texte };
    Ok(TexteFil { texte, octets, tronque })
}

// --- Tests unitaires : fonctions PURES sur fixtures (zéro réseau) ---------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    /// Encodage percent : unreserved en clair, tout le reste (y compris les espaces et les
    /// accents UTF-8 multi-octets) en `%XX` — la requête part en texte encodé, jamais brute.
    #[test]
    fn encoder_percent() {
        assert_eq!(encoder("hello world"), "hello%20world");
        assert_eq!(encoder("a&b=c"), "a%26b%3Dc");
        assert_eq!(encoder("sans-special.-~_"), "sans-special.-~_");
        assert_eq!(encoder("é"), "%C3%A9", "UTF-8 multi-octets encodé octet par octet");
    }

    /// L'URL de recherche : `q` + `format=json` TOUJOURS ; optionnels UNIQUEMENT quand portés ;
    /// base non http(s) → `scheme_refuse` (jamais de base vide ni `file://`).
    #[test]
    fn construire_url_recherche_matrice() {
        let options = OptionsRecherche::default();
        let url = construire_url_recherche("http://127.0.0.1:8888", "chat bots", &options).unwrap();
        assert_eq!(url, "http://127.0.0.1:8888/search?q=chat%20bots&format=json");
        // Slash final de la base absorbé (idiome URL configurée par l'utilisateur).
        let url = construire_url_recherche("http://pc-fixe:8888/", "x", &options).unwrap();
        assert_eq!(url, "http://pc-fixe:8888/search?q=x&format=json");
        // Optionnels : uniquement `categories`/`language`/`pageno`, rien d'autre.
        let options = OptionsRecherche {
            categories: Some("general".to_owned()),
            language: Some("fr".to_owned()),
            pageno: Some(2),
        };
        let url = construire_url_recherche("http://x:8888", "r", &options).unwrap();
        assert!(url.contains("&categories=general&language=fr&pageno=2"), "{url}");
        // Champs vides traités comme absents (OptionsRecherche::depuis).
        let args = ArgsWebSearch { requete: "r".to_owned(), categories: Some("  ".to_owned()), language: None, pageno: None };
        let url = construire_url_recherche("http://x:8888", "r", &OptionsRecherche::depuis(&args)).unwrap();
        assert!(!url.contains("categories"), "{url}");
        // Base avec query/fragment : NORMALISÉE — ils ne contaminent pas l'URL de recherche.
        let url = construire_url_recherche("http://h:8888/?s=1#frag", "x", &OptionsRecherche::default()).unwrap();
        assert_eq!(url, "http://h:8888/search?q=x&format=json", "{url}");
        // Préfixe de chemin d'installation conservé.
        let url = construire_url_recherche("http://h:8888/searxng/", "x", &OptionsRecherche::default()).unwrap();
        assert_eq!(url, "http://h:8888/searxng/search?q=x&format=json", "{url}");
        // Bases refusées.
        assert_eq!(construire_url_recherche("", "x", &options).unwrap_err().code(), "scheme_refuse");
        assert_eq!(construire_url_recherche("file:///srv", "x", &options).unwrap_err().code(), "scheme_refuse");
    }

    /// HTML retiré + espaces plissés — « HTML complet jamais au fil » au sens strict.
    #[test]
    fn retirer_html_plisse() {
        assert_eq!(retirer_html("<b>gras</b>  et\n<em>italique</em>"), "gras et italique");
        assert_eq!(retirer_html("pas de <balise"), "pas de");
        assert_eq!(retirer_html(""), "");
    }

    /// Troncature par caractères avec ellipse explicite (jamais silencieuse).
    #[test]
    fn tronquer_caracteres_matrice() {
        assert_eq!(tronquer_caracteres("abc", 5), "abc");
        assert_eq!(tronquer_caracteres("abcdef", 3), "abc…");
        // Multi-octets : comptage par CARACTÈRES, pas par octets.
        assert_eq!(tronquer_caracteres("éééé", 2), "éé…");
    }

    /// Assemblage du bloc : ≤ 10 retenus + marqueur EXPLICITE au-delà ; HTML retiré du snippet ;
    /// vide → « (aucun résultat) » ; > 32 KiB → coupe + marqueur.
    #[test]
    fn assembler_bloc_bornes_et_marqueurs() {
        let resultat = |i: usize, content: &str| {
            json!({ "title": format!("titre {i}"), "url": format!("http://x/{i}"), "content": content })
        };
        // 12 résultats → 10 retenus + marqueur explicite citant les comptes.
        let douze: Vec<Value> = (0..12).map(|i| resultat(i, "snippet")).collect();
        let bloc = assembler_bloc(&douze);
        assert_eq!(bloc.nb_retenus, 10);
        assert_eq!(bloc.nb_total, 12);
        assert!(bloc.tronque_resultats);
        assert!(bloc.texte.contains(MARQUEUR_TRONCATURE_RESULTATS), "marqueur EXPLICITE au-delà de 10");
        assert!(bloc.texte.contains("titre 9"), "le 10e est retenu");
        assert!(!bloc.texte.contains("titre 10\""), "le 11e n'entre PAS au bloc");

        // HTML du snippet retiré ; titre nettoyé aussi.
        let un: Vec<Value> = vec![json!({ "title": "<b>Titre</b>", "url": "http://x/1", "content": "<p>un <em>deux</em> trois</p>" })];
        let bloc = assembler_bloc(&un);
        assert!(bloc.texte.contains("\"titre\":\"Titre\""), "{}", bloc.texte);
        assert!(bloc.texte.contains("un deux trois"), "{}", bloc.texte);
        assert!(!bloc.tronque_resultats && !bloc.tronque_bloc);

        // Vide.
        let bloc = assembler_bloc(&[]);
        assert_eq!(bloc.texte, "(aucun résultat)");

        // Les plafonds PAR CHAMP tiennent le bloc sous 32 KiB même avec 10 snippets énormes.
        let gros: Vec<Value> = vec![json!({ "title": "t", "url": "http://x/1", "content": "y".repeat(40_000) })];
        let bloc = assembler_bloc(&gros);
        assert!(!bloc.tronque_bloc, "{} octets", bloc.texte.len());
        assert!(bloc.texte.len() <= PLAFOND_BLOC_RESULTATS_OCTETS);
    }

    /// La borne CONTRACTUELLE 32 KiB tient son garde (défense en profondeur) : coupe à une
    /// frontière de caractère + marqueur EXPLICITE, jamais silencieuse.
    #[test]
    fn borner_bloc_garde_32_kio() {
        let (texte, tronque) = borner_bloc("y".repeat(PLAFOND_BLOC_RESULTATS_OCTETS + 1000));
        assert!(tronque);
        assert!(texte.ends_with(MARQUEUR_TRONCATURE_BLOC));
        assert_eq!(texte.len(), PLAFOND_BLOC_RESULTATS_OCTETS + MARQUEUR_TRONCATURE_BLOC.len());
        // Frontière de caractère multi-octets : coupe SÛRE (pas de panic UTF-8).
        let (texte, tronque) = borner_bloc("é".repeat(PLAFOND_BLOC_RESULTATS_OCTETS));
        assert!(tronque);
        assert!(texte.ends_with(MARQUEUR_TRONCATURE_BLOC));
        // Sous le plafond : intact, pas de marqueur.
        let (texte, tronque) = borner_bloc("petit".to_owned());
        assert!(!tronque);
        assert_eq!(texte, "petit");
    }

    /// Validation engine-side des arguments : champ inconnu / champ requis absent / requête vide
    /// / `pageno` 0 / URL vide → message citable (refus `schema_invalide` au seam).
    #[test]
    fn valider_arguments_web_matrice() {
        assert!(matches!(valider_arguments_web("web_search", r#"{"requete":"x"}"#).unwrap(), ArgumentsWeb::Recherche(_)));
        assert!(matches!(
            valider_arguments_web("web_search", r#"{"requete":"x","categories":"general","language":"fr","pageno":2}"#).unwrap(),
            ArgumentsWeb::Recherche(_)
        ));
        assert!(matches!(valider_arguments_web("fetch_url", r#"{"url":"http://x/"}"#).unwrap(), ArgumentsWeb::Fetch(_)));
        for (nom, args) in [
            ("web_search", r#"{"requete":"x","inconnu":1}"#),
            ("web_search", "{}"),
            ("web_search", r#"{"requete":"  "}"#),
            ("web_search", r#"{"requete":"x","pageno":0}"#),
            ("web_search", "pas du json"),
            ("fetch_url", "{}"),
            ("fetch_url", r#"{"url":""}"#),
            ("fetch_url", r#"{"url":"http://x","flag":true}"#),
            ("inconnu", "{}"),
        ] {
            assert!(valider_arguments_web(nom, args).is_err(), "{nom} {args}");
        }
    }

    /// Bornes CONTRACTUELLES (AD-22 pt 5) épinglées à leur valeur : changer une constante ou
    /// retirer le timeout laisserait la suite verte au lieu de derivr silencieusement.
    #[test]
    fn bornes_contractuelles_epinglees() {
        assert_eq!(BORNE_RECHERCHE_SEARXNG, Duration::from_secs(15), "timeout recherche 15 s (AD-22 pt 5)");
        assert_eq!(PLAFOND_RESULTATS_SEARXNG, 10, "≤ 10 résultats + marqueur");
        assert_eq!(PLAFOND_BLOC_RESULTATS_OCTETS, 32 * 1024, "bloc ≤ 32 KiB + marqueur");
        assert_eq!(PLAFOND_CORPS_FETCH_OCTETS, 256 * 1024, "corps fetch_url ≤ 256 KiB (même plafond que read_file)");
        assert_eq!(PLAFOND_REDIRECTIONS_FETCH, 3, "redirections ≤ 3");
    }

    /// Les codes d'erreur sont citables et le 403 porte la recette actionnable (AD-22 pt 7).
    #[test]
    fn codes_et_message_actionnable() {
        assert_eq!(ErreurSearxng::FormatJsonDesactive.code(), "searxng_format_json_desactive");
        assert!(ErreurSearxng::FormatJsonDesactive.message().contains("search.formats"), "recette actionnable");
        assert_eq!(ErreurSearxng::SchemeRefuse { url: "file:///x".to_owned() }.code(), "scheme_refuse");
        assert_eq!(ErreurSearxng::TypeRefuse { content_type: "image/png".to_owned() }.code(), "type_refuse");
        assert_eq!(ErreurSearxng::TropDeRedirections.code(), "trop_de_redirections");
        assert_eq!(ErreurSearxng::Timeout.code(), "timeout_searxng", "code neutre quant à l'outil (recherche ET fetch_url)");
        assert_eq!(ErreurSearxng::CorpsTropVolumineux { octets: 5 }.code(), "corps_trop_volumineux");
        assert!(ErreurSearxng::CorpsTropVolumineux { octets: 5 }.message().contains("5"), "message honnête citant les octets lus");
    }
}
