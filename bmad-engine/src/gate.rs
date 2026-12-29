//! Gate capacité (E07-REQ-01/02/03/05, AD-7) — harnais déterministe, rejouable, zéro juge LLM.
//!
//! Deux pièces :
//!
//! 1. **[`tour_unique`]** — la surface client « appel unique réutilisable » promise au gate par
//!    l'arch-epic (section « Surface client réutilisée par le gate ») : UN `POST
//!    {url}/chat/completions` SSE, SANS session ni chat ni ledger. Sémantique AD-3 dupiquée ici
//!    (timeout connexion = `timeout_s`, idle 30 s PAR frame remis à zéro, `data: [DONE]`, frames
//!    d'erreur typées, `CauseEchec` réutilisé tel quel) plutôt que de toucher `tour()` d'E06 —
//!    la frontière « le harnais ne modifie pas le transport d'E06 » est dure ; la consolidation
//!    naturelle viendra avec la boucle tool-calling P4 (consigné, pas fait ici).
//!
//! 2. **Le harnais déterministe** — [`charger_corpus`] (fixtures versionnées), détection du chemin
//!    que le modèle prend (probe 1 avec `tools` : `tool_calls` natif ⇒ `"natif"`, sinon repli JSON
//!    deux passes `"json-2-passes"` — UN seul chemin pour toute l'évaluation), critères 100 %
//!    déterministes (match de chaînes + conformité de schéma, JAMAIS de juge LLM), et verdict au
//!    schéma exact de l'arch-epic écrasé à chaque évaluation terminée (INV-3 : le filesystem est la
//!    base de données ; le ledger de chat n'est JAMAIS écrit par le gate).
//!
//! INV-1 : rien ici ne s'invoque tout seul — [`evaluer`] n'est appelable que par le binaire
//! explicite `gate-capacite` (le geste). Zéro retry interne : un échec transport remonte typé,
//! AUCUN verdict n'est écrit (« jamais testé » reste jamais testé ; le verdict précédent, lui,
//! fait foi — « dernier fait foi »).
//!
//! Le lecteur de config [`lire_config_plate`] est PUR (chaîne → struct, testé au format plat E05) ;
//! c'est le binaire qui lit la config app en LECTURE seule via [`config_app_lue`] — jamais
//! d'écriture, jamais `_bmad/`. Dérive assumée du format app : clés manquantes ⇒ défauts figés,
//! puis `--modele` non résolu ⇒ erreur honnête exit ≠ 0 (jamais d'évaluation aveugle).

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use bmad_core::{
    erreur_depuis_payload, fusionner_tool_calls, ChunkFlux, Frame, MessageWire, ParseurSse, RequeteGate,
    ToolCallAccumule, ToolSpecWire, Usage,
};
use futures_util::StreamExt;

use crate::{CauseEchec, IDLE_PAR_FRAME};

/// Défauts FIGÉS — même contrat que `bmad-ui::reglages` (URL_DEFAUT / TIMEOUT_DEFAUT_S, E05) ;
/// duplication assumée des ~25 lignes du lecteur plat (bmad-ui n'a pas de cible lib — crate
/// binaire figé E05), consignée au plan : la dérive échoue bruyamment (`--modele requis`).
pub const URL_DEFAUT: &str = "http://localhost:1234/v1";
pub const TIMEOUT_DEFAUT_S: u64 = 30;

/// Borne du critère long-contexte : doc ≥ 32k tokens ESTIMÉS (`est_tokens` = ceil(car/3)).
pub const TOKENS_MIN_CONTEXTE: usize = 32_000;

// --- Config plate pure (lecteur E05, PUR — chaîne → struct) --------------------------------------

/// Configuration d'inférence du gate : miroir des clés du fichier plat app que le gate consomme.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigGate {
    pub url: String,
    pub cle_api: String,
    pub timeout_s: u64,
    pub modele: String,
}

impl Default for ConfigGate {
    fn default() -> Self {
        Self {
            url: URL_DEFAUT.to_owned(),
            cle_api: String::new(),
            timeout_s: TIMEOUT_DEFAUT_S,
            modele: String::new(),
        }
    }
}

/// Lecteur PUR du format plat E05 (`clé = valeur`, une par ligne, `#` = commentaire) — esprit
/// EDGE_CORRUPT_FILE de `reglages::parser` : ligne inconnue, champ absent ou valeur invalide ⇒
/// repli sur le défaut FIGÉ DE CE CHAMP, jamais de panique. Les clés `searxng` / `mcp_serveur` /
/// `budget_calibre` (ou toute clé future) du fichier app sont ignorées (le gate n'en a rien à
/// faire — compatibilité forward, GATE-04).
/// Ticket 18 (famille bug 5) : une paire de guillemets identiques environnants est strippée
/// ([`strip_guillemets`]) — une config écrite quotée à la main (idiome TOML) se charge
/// exactement comme une config non quotée, comme l'app depuis `e672a07`.
pub fn lire_config_plate(brut: &str) -> ConfigGate {
    let mut config = ConfigGate::default();
    for ligne in brut.lines() {
        let ligne = ligne.trim();
        if ligne.is_empty() || ligne.starts_with('#') {
            continue;
        }
        let Some((cle, valeur)) = ligne.split_once('=') else { continue };
        // Ticket 18 — strip défensif d'une paire de guillemets identiques environnants, appliqué
        // UNIFORMÉMENT aux valeurs après trim avant interprétation (GATE-02 : no-op sans guillemets).
        let valeur = strip_guillemets(valeur.trim());
        match cle.trim() {
            "url" if !valeur.is_empty() => config.url = valeur.to_owned(),
            "cle_api" => config.cle_api = valeur.to_owned(),
            "timeout_s" => {
                if let Ok(n) = valeur.parse::<u64>() {
                    if n > 0 {
                        config.timeout_s = n;
                    }
                }
            }
            "modele" => config.modele = valeur.to_owned(),
            _ => {} // ligne inconnue (searxng, budget_calibre, futur) : jamais d'écrasage.
        }
    }
    config
}

/// Strippe une paire de guillemets identiques environnants (`"x"` → `x`) — défensif LECTURE
/// seule ; côté gate il n'y a AUCUNE écriture (le binaire ne fait que lire la config app).
/// Volontairement identique à `reglages::strip_guillemets` et `memoire_projet::strip_guillemets`
/// (même format plat, même esprit de lecture défensive — duplication module-local plutôt que
/// couplage inter-crates, décision du ticket 18). Guillemets non appariés ou mixés (`"x'`) :
/// la valeur reste littérale — jamais de réparation à moitié.
///
/// Limites documentées (héritées du bug 5) : UNE paire de guillemets identiques environnants,
/// ASCII (`"`/`'`) — une valeur qui COMMENCE ET FINIT par le même guillemet est indissociable
/// d'une chaîne quotée ; commentaires en ligne, échappements internes et guillemets non-ASCII
/// hors contrat (le format plat n'est pas un vrai lecteur TOML — consigné `deferred-work.md`).
fn strip_guillemets(v: &str) -> &str {
    if v.len() >= 2 {
        let bytes = v.as_bytes();
        let premier = bytes[0];
        let dernier = bytes[bytes.len() - 1];
        if (premier == b'"' && dernier == b'"') || (premier == b'\'' && dernier == b'\'') {
            return &v[1..v.len() - 1];
        }
    }
    v
}

/// Lit la config app en LECTURE seule (`$XDG_CONFIG_HOME/bma-studio/config.toml`, repli
/// `~/.config/` — même résolution que `reglages::chemin_config`). Fichier absent/illisible ⇒
/// défauts figés, sans bruit (le binaire hurlera si `modele` reste non résolu). JAMAIS d'écriture.
pub fn config_app_lue() -> ConfigGate {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").filter(|v| !v.is_empty()).map(|h| PathBuf::from(h).join(".config")));
    let brut = base
        .map(|b| b.join("bma-studio").join("config.toml"))
        .and_then(|c| std::fs::read_to_string(c).ok())
        .unwrap_or_default();
    lire_config_plate(&brut)
}

// --- Corpus versionné (E07-REQ-01) ----------------------------------------------------------------

/// Une probe outil : prompt du corpus qui force l'appel de la fonction du schéma.
#[derive(Debug, Clone)]
pub struct ProbeOutil {
    pub prompt: String,
}

/// Probe vision : prompt + needles (insensibles à la casse) + data-URL de l'image à sujet connu.
#[derive(Debug, Clone)]
pub struct ProbeVision {
    pub prompt: String,
    pub needles: Vec<String>,
    pub image_data_url: String,
}

/// Le corpus rejouable du gate, chargé depuis `bmad-engine/tests/fixtures/gate-capacite/`.
#[derive(Debug, Clone)]
pub struct CorpusGate {
    /// L'UN des schémas de la campagne : fonction + schéma JSON des paramètres.
    pub fonction: ToolSpecWire,
    /// Les 3 probes qui forcent l'appel (le harnais n'exécute JAMAIS l'appel — P3 texte seul).
    pub probes: Vec<ProbeOutil>,
    /// Prompt de résumé exigeant la citation verbatim des needles.
    pub prompt_resume: String,
    /// Codes alphanumériques uniques enfouis dans la moitié profonde du doc.
    pub needles: Vec<String>,
    /// Le doc long (~40k tokens estimés) contre lequel le résumé est demandé.
    pub doc: String,
    /// Probe vision (cercle rouge sur fond blanc), exécutée en dernier par [`evaluer`].
    pub probe_vision: ProbeVision,
}

/// Erreur typée honnête de chargement du corpus — corpus absent/corrompu : erreur, AUCUN verdict
/// écrit (E07-REQ-01). Pas une [`CauseEchec`] : le transport n'est pas en cause.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErreurGate {
    pub message: String,
}

impl std::fmt::Display for ErreurGate {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for ErreurGate {}

fn erreur(message: impl Into<String>) -> ErreurGate {
    ErreurGate { message: message.into() }
}

/// Encodage base64 standard (RFC 4648), sans dépendance — pour la data-URL du probe vision.
fn base64_std(octets: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(octets.len().div_ceil(3) * 4);
    for chunk in octets.chunks(3) {
        let b = [chunk.first().copied().unwrap_or(0), chunk.get(1).copied().unwrap_or(0), chunk.get(2).copied().unwrap_or(0)];
        out.push(ALPHABET[(b[0] >> 2) as usize] as char);
        out.push(ALPHABET[(((b[0] & 0b11) << 4) | (b[1] >> 4)) as usize] as char);
        out.push(if chunk.len() > 1 { ALPHABET[(((b[1] & 0b1111) << 2) | (b[2] >> 6)) as usize] as char } else { '=' });
        out.push(if chunk.len() > 2 { ALPHABET[(b[2] & 0b111111) as usize] as char } else { '=' });
    }
    out
}

/// Charge le corpus depuis son dossier fixtures. Toute pièce absente, illisible ou structurellement
/// invalide ⇒ [`ErreurGate`] honnête (le message cite la pièce en cause).
pub fn charger_corpus(dossier: &Path) -> Result<CorpusGate, ErreurGate> {
    let lire = |nom: &str| -> Result<String, ErreurGate> {
        std::fs::read_to_string(dossier.join(nom))
            .map_err(|e| erreur(format!("corpus : lecture impossible de {} ({e})", dossier.join(nom).display())))
    };

    // Schéma fictif : un objet `tools[]` OpenAI — function.name + function.parameters (object JSON).
    let brut_schema = lire("schema-outil.json")?;
    let valeur: serde_json::Value = serde_json::from_str(&brut_schema)
        .map_err(|e| erreur(format!("corpus : schema-outil.json illisible ({e})")))?;
    let fonction = valeur
        .get("function")
        .ok_or_else(|| erreur("corpus : schema-outil.json sans clé \"function\"".to_owned()))?;
    let nom = fonction
        .get("name")
        .and_then(|n| n.as_str())
        .filter(|n| !n.is_empty())
        .ok_or_else(|| erreur("corpus : schema-outil.json sans function.name".to_owned()))?
        .to_owned();
    let description = fonction.get("description").and_then(|d| d.as_str()).unwrap_or("").to_owned();
    let parameters = fonction
        .get("parameters")
        .filter(|p| p.is_object())
        .cloned()
        .ok_or_else(|| erreur("corpus : schema-outil.json sans function.parameters objet".to_owned()))?;
    let fonction_wire = ToolSpecWire::fonction(nom, description, parameters);

    // Probes : liste non vide de prompts.
    let brut_probes = lire("probes-outil.json")?;
    let valeur: serde_json::Value = serde_json::from_str(&brut_probes)
        .map_err(|e| erreur(format!("corpus : probes-outil.json illisible ({e})")))?;
    let probes: Vec<ProbeOutil> = valeur
        .get("probes")
        .and_then(|p| p.as_array())
        .map(|liste| {
            liste
                .iter()
                .filter_map(|v| v.as_str().map(|s| ProbeOutil { prompt: s.to_owned() }))
                .collect()
        })
        .filter(|liste: &Vec<ProbeOutil>| !liste.is_empty())
        .ok_or_else(|| erreur("corpus : probes-outil.json sans tableau \"probes\" non vide".to_owned()))?;

    // Long-contexte : prompt + needles uniques non vides.
    let brut_long = lire("long-contexte.json")?;
    let valeur: serde_json::Value = serde_json::from_str(&brut_long)
        .map_err(|e| erreur(format!("corpus : long-contexte.json illisible ({e})")))?;
    let prompt_resume = valeur
        .get("prompt")
        .and_then(|p| p.as_str())
        .filter(|p| !p.is_empty())
        .ok_or_else(|| erreur("corpus : long-contexte.json sans \"prompt\"".to_owned()))?
        .to_owned();
    let needles: Vec<String> = valeur
        .get("needles")
        .and_then(|n| n.as_array())
        .map(|liste| liste.iter().filter_map(|v| v.as_str().map(str::to_owned)).collect())
        .filter(|liste: &Vec<String>| !liste.is_empty() && liste.iter().all(|n| !n.is_empty()))
        .ok_or_else(|| erreur("corpus : long-contexte.json sans \"needles\" non vides".to_owned()))?;

    let doc = lire("doc-long-contexte.txt")?;
    if doc.trim().is_empty() {
        return Err(erreur("corpus : doc-long-contexte.txt vide".to_owned()));
    }

    // Probe vision : prompt + needles + image PNG versionnée (jamais générée à l'exécution).
    let brut_vision = lire("probe-vision.json")?;
    let valeur: serde_json::Value = serde_json::from_str(&brut_vision)
        .map_err(|e| erreur(format!("corpus : probe-vision.json illisible ({e})")))?;
    let prompt_vision = valeur
        .get("prompt")
        .and_then(|p| p.as_str())
        .filter(|p| !p.is_empty())
        .ok_or_else(|| erreur("corpus : probe-vision.json sans \"prompt\"".to_owned()))?
        .to_owned();
    let needles_vision: Vec<String> = valeur
        .get("needles")
        .and_then(|n| n.as_array())
        .filter(|liste| !liste.is_empty())
        .ok_or_else(|| erreur("corpus : probe-vision.json sans \"needles\" non vide".to_owned()))?
        .iter()
        .map(|v| v.as_str().filter(|s| !s.is_empty()).map(str::to_owned))
        .collect::<Option<Vec<String>>>()
        .ok_or_else(|| erreur("corpus : probe-vision.json avec un needle non-chaîne ou vide".to_owned()))?;
    let nom_image = valeur
        .get("image")
        .and_then(|i| i.as_str())
        .filter(|i| !i.is_empty())
        .ok_or_else(|| erreur("corpus : probe-vision.json sans \"image\"".to_owned()))?;
    // L'image reste DANS le dossier du corpus : chemin absolu ou `..` rejeté.
    let chemin_image = Path::new(nom_image);
    if chemin_image.is_absolute() || chemin_image.components().any(|c| matches!(c, std::path::Component::ParentDir | std::path::Component::RootDir)) {
        return Err(erreur(format!("corpus : probe-vision.json image hors du dossier : {nom_image}")));
    }
    let octets_image = std::fs::read(dossier.join(nom_image))
        .map_err(|e| erreur(format!("corpus : lecture impossible de {} ({e})", dossier.join(nom_image).display())))?;
    const IEND: &[u8] = b"\x00\x00\x00\x00IEND\xaeB`\x82";
    if octets_image.is_empty() || !octets_image.starts_with(&[0x89, b'P', b'N', b'G']) || !octets_image.ends_with(IEND) {
        return Err(erreur(format!("corpus : {nom_image} vide, non-PNG ou tronqué (IEND manquant)")));
    }
    let image_data_url = format!("data:image/png;base64,{}", base64_std(&octets_image));
    let probe_vision = ProbeVision { prompt: prompt_vision, needles: needles_vision, image_data_url };

    Ok(CorpusGate { fonction: fonction_wire, probes, prompt_resume, needles, doc, probe_vision })
}

// --- Client appel-unique réutilisable (« tour_unique », sémantique AD-3) ----------------------------

/// La réponse d'un appel unique : texte visible accumulé, tool calls fusionnés par index, usage
/// serveur si le chunk final le portait (jamais inventé — tracing stderr dans [`evaluer`]).
#[derive(Debug, Clone, Default)]
pub struct ReponseUnique {
    pub texte: String,
    pub tool_calls: Vec<ToolCallAccumule>,
    pub usage: Option<Usage>,
}

/// UN appel complet : POST `{url}/chat/completions` SSE → texte + tool calls + usage. Sémantique
/// AD-3 : timeout de connexion = `timeout_s` ; puis idle timeout PAR frame remis à zéro à chaque
/// frame (jamais de timeout total) ; `data: [DONE]` clôt ; frames `data:{"error":…}` typées
/// [`CauseEchec::ErreurFlux`] ; HTTP ≠ 200 typé ; EOF sans `[DONE]` = [`CauseEchec::CoupeInattendue`].
/// Zéro retry (INV-1) : un appel, une tentative, une cause typée.
pub async fn tour_unique(
    url_base: &str,
    cle: &str,
    timeout_s: u64,
    idle: Duration,
    requete: &RequeteGate,
) -> Result<ReponseUnique, CauseEchec> {
    let valeur = serde_json::to_value(requete).map_err(|_| CauseEchec::ServeurEteint)?;
    tour_unique_json(url_base, cle, timeout_s, idle, &valeur).await
}

/// Boucle SSE partagée : un POST `{url}/chat/completions` sur une requête JSON arbitraire
/// (parts multimodales du probe vision — sans toucher au `MessageWire` partagé).
pub async fn tour_unique_json(
    url_base: &str,
    cle: &str,
    timeout_s: u64,
    idle: Duration,
    requete: &serde_json::Value,
) -> Result<ReponseUnique, CauseEchec> {
    let client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(timeout_s.max(1)))
        .build()
        .map_err(|_| CauseEchec::ServeurEteint)?;
    let url = format!("{}/chat/completions", url_base.trim_end_matches('/'));
    let mut req = client.post(&url).json(requete);
    if !cle.is_empty() {
        req = req.bearer_auth(cle);
    }

    let reponse = req.send().await.map_err(|e| {
        if e.is_timeout() {
            CauseEchec::Timeout
        } else {
            CauseEchec::ServeurEteint
        }
    })?;
    if reponse.status().as_u16() != 200 {
        let code = reponse.status().as_u16();
        let corps = reponse.text().await.unwrap_or_default();
        return Err(match erreur_depuis_payload(&corps) {
            Some(e) => CauseEchec::ErreurFlux { code: e.code, message: e.message },
            None => CauseEchec::Http(code),
        });
    }

    // --- Flux SSE : idle PAR frame (même boucle que `tour()` d'E06, sans annulation ni ledger). ---
    let mut flux = reponse.bytes_stream();
    let mut parseur = ParseurSse::new();
    let mut reponse_unique = ReponseUnique::default();
    let mut deltas = Vec::new();
    let mut done = false;

    'flux: loop {
        match tokio::time::timeout(idle, flux.next()).await {
            Err(_) => return Err(CauseEchec::Timeout), // idle écoulé PAR frame (AD-3).
            Ok(None) => break 'flux,                   // EOF : [DONE] absent → coupe inattendue.
            Ok(Some(Err(_))) => return Err(CauseEchec::CoupeInattendue), // corps tronqué.
            Ok(Some(Ok(octets))) => {
                for f in parseur.pousser(&octets) {
                    match f {
                        Frame::Done => {
                            done = true;
                            break 'flux;
                        }
                        Frame::Data(payload) => {
                            if let Some(e) = erreur_depuis_payload(&payload) {
                                return Err(CauseEchec::ErreurFlux { code: e.code, message: e.message });
                            }
                            if let Ok(chunk) = serde_json::from_str::<ChunkFlux>(&payload) {
                                if chunk.usage.is_some() {
                                    reponse_unique.usage = chunk.usage;
                                }
                                if let Some(choix) = chunk.choices.first() {
                                    if let Some(fragment) = choix.delta.content.as_deref() {
                                        reponse_unique.texte.push_str(fragment);
                                    }
                                    deltas.extend(choix.delta.tool_calls.iter().cloned());
                                }
                            }
                            // JSON illisible : frame ignorée (parse défensif, esprit EDGE_CORRUPT).
                        }
                    }
                }
            }
        }
    }
    if !done {
        return Err(CauseEchec::CoupeInattendue);
    }
    reponse_unique.tool_calls = fusionner_tool_calls(&deltas);
    Ok(reponse_unique)
}

// --- Critères déterministes (E07-REQ-03) — purs, zéro juge LLM ---------------------------------------

/// Conformité d'un objet d'arguments au `parameters` d'un schéma JSON : objet, tous les `required`
/// présents, types conformes aux propriétés déclarées (types inconnus du schéma = acceptés — le
/// schéma du corpus est le contrat ; un type hors vocabulaire JSON ne peut pas être vérifié).
pub fn conformite_arguments(arguments: &serde_json::Value, parametres: &serde_json::Value) -> bool {
    let Some(args) = arguments.as_object() else { return false };
    let Some(proprietes) = parametres.get("properties").and_then(|p| p.as_object()) else {
        // Schéma sans propriétés déclarées : un objet valide suffit (requis vides).
        return true;
    };
    if let Some(required) = parametres.get("required").and_then(|r| r.as_array()) {
        for cle in required.iter().filter_map(|r| r.as_str()) {
            if !args.contains_key(cle) {
                return false; // requis manquant = probe échouée.
            }
        }
    }
    for (cle, valeur) in args {
        let Some(declare) = proprietes.get(cle).and_then(|p| p.get("type")).and_then(|t| t.as_str()) else {
            continue; // propriété non déclarée dans le schéma : tolérée (le corpus fait foi).
        };
        let conforme = match declare {
            "string" => valeur.is_string(),
            "integer" => valeur.is_i64() || valeur.is_u64(),
            "number" => valeur.is_number(),
            "boolean" => valeur.is_boolean(),
            "array" => valeur.is_array(),
            "object" => valeur.is_object(),
            _ => true,
        };
        if !conforme {
            return false;
        }
    }
    true
}

/// Une réponse probe est conforme si AU MOINS UN tool call porte le bon nom de fonction ET des
/// arguments JSON conformes au schéma. Les tool calls sont inspectés, JAMAIS exécutés (P3).
pub fn reponse_probe_conforme(reponse: &ReponseUnique, fonction: &ToolSpecWire) -> bool {
    reponse.tool_calls.iter().any(|appel| {
        appel.nom == fonction.function.name
            && serde_json::from_str::<serde_json::Value>(&appel.arguments)
                .is_ok_and(|args| conformite_arguments(&args, &fonction.function.parameters))
    })
}

/// Extrait l'appel `{"function": "<nom>", "arguments": {…}}` d'une réponse texte (passe 2 du repli
/// JSON deux passes) — parse DÉTERMINISTE : JSON entier, sinon bloc `{…}` englobant, jamais de
/// devinette. `arguments` accepté en objet OU en chaîne JSON (certains modèles double-encodent).
pub fn extraire_appel_json(texte: &str) -> Option<(String, serde_json::Value)> {
    let candidates = [Some(texte), extraire_bloc_objet(texte)];
    for candidate in candidates.into_iter().flatten() {
        let Ok(valeur) = serde_json::from_str::<serde_json::Value>(candidate) else { continue };
        if let Some((nom, arguments)) = analyser_appel(&valeur) {
            return Some((nom, arguments));
        }
    }
    None
}

fn extraire_bloc_objet(texte: &str) -> Option<&str> {
    let debut = texte.find('{')?;
    let fin = texte.rfind('}')?;
    (fin > debut).then_some(&texte[debut..=fin])
}

fn analyser_appel(valeur: &serde_json::Value) -> Option<(String, serde_json::Value)> {
    let objet = valeur.as_object()?;
    let nom = match objet.get("function")? {
        serde_json::Value::String(s) => s.clone(),
        serde_json::Value::Object(f) => f.get("name")?.as_str()?.to_owned(),
        _ => return None,
    };
    let brut_arguments = objet.get("arguments")?;
    let arguments = match brut_arguments {
        serde_json::Value::Object(_) | serde_json::Value::Array(_) => brut_arguments.clone(),
        serde_json::Value::String(s) => serde_json::from_str::<serde_json::Value>(s).ok()?,
        _ => return None,
    };
    Some((nom, arguments))
}

/// Needles présents VERBATIM (match exact sensible à la casse) dans le résumé — un seul absent =
/// échec. Zéro juge LLM : ce sont des `contains`.
pub fn needles_presents(resume: &str, needles: &[String]) -> bool {
    needles.iter().all(|needle| resume.contains(needle.as_str()))
}

// --- Verdict (E07-REQ-05) — schéma exact de l'arch-epic, écrasé à chaque évaluation -------------------

/// Une entrée de `tests[]` — contrat figé pour la carte S2 : exactement 2 entrées stables.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct VerdictTest {
    pub id: String,
    #[serde(rename = "type")]
    pub type_: String,
    pub pass: bool,
}

/// Le verdict au schéma exact de l'arch-epic : `{modele, date, chemin, tests[], verdict}`.
/// `chemin` ∈ {"natif","json-2-passes"} ; `verdict` figé ∈ {"conforme","non conforme"} (le
/// vocabulaire S2 {Conforme, Non conforme, Jamais testé} n'a PAS de valeur « erreur » : un échec
/// transport n'écrit JAMAIS de verdict). `date` = horodatage ISO 8601 local (idiome ledger).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Verdict {
    pub modele: String,
    pub date: String,
    pub chemin: String,
    pub tests: Vec<VerdictTest>,
    pub verdict: String,
    /// Preuve de vision (probe vision en dernier) — hors `tests[]` figé à 2 entrées.
    /// `#[serde(default)]` : un ancien verdict sans le champ se lit `false` (INV-2).
    #[serde(default)]
    pub vision: bool,
}

/// Slug déterministe et lisible d'un nom de modèle : minuscules, non-alphanumériques → `-`, trim.
pub fn slug_modele(modele: &str) -> String {
    let mut slug = String::with_capacity(modele.len());
    for c in modele.chars() {
        if c.is_alphanumeric() {
            slug.push(c.to_ascii_lowercase());
        } else {
            slug.push('-');
        }
    }
    let trim = slug.trim_matches('-');
    trim.to_owned()
}

/// Chemin du verdict : `<racine>/_bmad-output/gate-capacite/<modele-slug>.json`.
pub fn chemin_verdict(racine: &Path, modele: &str) -> PathBuf {
    racine
        .join("_bmad-output")
        .join("gate-capacite")
        .join(format!("{}.json", slug_modele(modele)))
}

/// Écrit le verdict (JSON indenté + LF), CRÉÉ OU ÉCRASÉ — INV-3 : le dernier fait foi, zéro
/// historique interne (l'historique vit dans git si quelqu'un le veut). Écrit SEULEMENT à
/// complétion de l'évaluation (appelé par le binaire après `Ok`).
pub fn ecrire_verdict(racine: &Path, verdict: &Verdict) -> std::io::Result<PathBuf> {
    let chemin = chemin_verdict(racine, &verdict.modele);
    if let Some(parent) = chemin.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let brut = serde_json::to_string_pretty(verdict)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    std::fs::write(&chemin, format!("{brut}\n"))?;
    Ok(chemin)
}

/// Horodatage ISO 8601 LOCAL (même idiome que le ledger AD-4 : libc `localtime_r`, zéro crate de
/// date — duplication mineure assumée plutôt que d'exposer un privé d'E06).
fn date_locale_iso() -> String {
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0) as i64;
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    if unsafe { libc::localtime_r(&secs, &mut tm) }.is_null() {
        return "-".to_owned();
    }
    let jour = format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}",
        tm.tm_year + 1900,
        tm.tm_mon + 1,
        tm.tm_mday,
        tm.tm_hour,
        tm.tm_min,
        tm.tm_sec
    );
    let gm = tm.tm_gmtoff;
    let signe = if gm < 0 { '-' } else { '+' };
    let abs = gm.abs();
    format!("{jour}{signe}{:02}:{:02}", abs / 3600, (abs % 3600) / 60)
}

// --- L'évaluation ------------------------------------------------------------------------------------

const CHEMIN_NATIF: &str = "natif";
const CHEMIN_JSON_DEUX_PASSES: &str = "json-2-passes";

/// L'évaluation complète (le geste INV-1 vit dans le binaire — rien ici ne s'invoque seul) :
/// détection du chemin sur la probe 1, critères déterministes (3/3 probes outil + needles),
/// verdict au schéma exact. `idle` surcharge l'idle par frame (tests) ; `None` = [`IDLE_PAR_FRAME`].
/// Tout échec transport remonte typé — AUCUN verdict n'est produit (« jamais testé » reste
/// jamais testé). Zéro retry interne.
pub async fn evaluer(
    config: &ConfigGate,
    corpus: &CorpusGate,
    idle: Option<Duration>,
) -> Result<Verdict, CauseEchec> {
    if config.modele.is_empty() {
        return Err(CauseEchec::ErreurFlux {
            code: "modele_non_choisi".to_owned(),
            message: "aucun modèle résolu — configuré dans la config app ou donné par --modele".to_owned(),
        });
    }
    let idle = idle.unwrap_or(IDLE_PAR_FRAME);
    let url = config.url.as_str();
    let cle = config.cle_api.as_str();
    let timeout_s = config.timeout_s;
    let modele = config.modele.as_str();

    let tools = vec![corpus.fonction.clone()];

    // --- Détection du chemin (Design Notes : probe 1 avec `tools`, UN seul chemin pour toute
    // l'évaluation ; pas de bascule par probe). -----------------------------------------------
    let probe1 = tour_unique(
        url,
        cle,
        timeout_s,
        idle,
        &RequeteGate::avec_tools(modele, vec![MessageWire::user(corpus.probes[0].prompt.clone())], tools.clone()),
    )
    .await?;
    tracer_usage("probe 1 (détection)", probe1.usage);
    let chemin = if probe1.tool_calls.is_empty() { CHEMIN_JSON_DEUX_PASSES } else { CHEMIN_NATIF };
    eprintln!("chemin évalué : {chemin}");

    // --- Critère outil : 3/3 probes conformes, dans le chemin détecté ---------------------------
    let mut outil_pass = reponse_probe_conforme(&probe1, &corpus.fonction);
    if chemin == CHEMIN_NATIF {
        for probe in &corpus.probes[1..] {
            let reponse = tour_unique(
                url,
                cle,
                timeout_s,
                idle,
                &RequeteGate::avec_tools(modele, vec![MessageWire::user(probe.prompt.clone())], tools.clone()),
            )
            .await?;
            tracer_usage("probe outil", reponse.usage);
            outil_pass &= reponse_probe_conforme(&reponse, &corpus.fonction);
        }
    } else {
        // Repli JSON deux passes pour TOUTE l'évaluation : la probe 1 de détection ( envoyée avec
        // `tools`, sans tool_calls) est re-posée en passe 1 contrainte ; JSON illisible = probe
        // échouée, aucun retry interne (INV-1).
        outil_pass = probe_deux_passes(url, cle, timeout_s, idle, modele, corpus, &corpus.probes[0].prompt).await?;
        for probe in &corpus.probes[1..] {
            let pass = probe_deux_passes(url, cle, timeout_s, idle, modele, corpus, &probe.prompt).await?;
            outil_pass &= pass;
        }
    }
    eprintln!("critère outil (3/3 probes conformes au schéma) : {}", if outil_pass { "PASSÉ" } else { "échoué" });

    // --- Critère long-contexte : needles verbatim au résumé ET doc ≥ 32k estimés ------------------
    let prompt = corpus.prompt_resume.replace("{doc}", &corpus.doc);
    let resume = tour_unique(url, cle, timeout_s, idle, &RequeteGate::nouveau(modele, vec![MessageWire::user(prompt)])).await?;
    tracer_usage("long-contexte", resume.usage);
    let doc_gros_sez = crate::est_tokens(&corpus.doc) >= TOKENS_MIN_CONTEXTE;
    let long_pass = needles_presents(&resume.texte, &corpus.needles) && doc_gros_sez;
    if !doc_gros_sez {
        eprintln!("attention : doc {} sous la borne de {} tokens estimés", crate::est_tokens(&corpus.doc), TOKENS_MIN_CONTEXTE);
    }
    eprintln!("critère long-contexte (needles verbatim + doc ≥ {} tokens estimés) : {}", TOKENS_MIN_CONTEXTE, if long_pass { "PASSÉ" } else { "échoué" });

    // --- Probe vision : EN DERNIER. Son échec (dont HTTP ≠ 200 sur la part image_url) est la
    // preuve d'absence de vision, pas une panne du gate : `vision: false` + trace, jamais d'avortement.
    let vision = match prouver_vision(url, cle, timeout_s, idle, modele, &corpus.probe_vision).await {
        Ok(v) => v,
        Err(cause) => {
            eprintln!("probe vision : échec ({cause:?}) — vision: false, verdict de conformité inchangé");
            false
        }
    };
    eprintln!("critère vision (needle insensible à la casse) : {}", if vision { "PROUVÉE" } else { "non prouvée" });

    let conforme = outil_pass && long_pass; // `vision` ne change PAS le verdict de conformité.
    Ok(Verdict {
        modele: modele.to_owned(),
        date: date_locale_iso(),
        chemin: chemin.to_owned(),
        tests: vec![
            VerdictTest { id: "outil".to_owned(), type_: "outil".to_owned(), pass: outil_pass },
            VerdictTest { id: "long-contexte".to_owned(), type_: "long-contexte".to_owned(), pass: long_pass },
        ],
        verdict: if conforme { "conforme".to_owned() } else { "non conforme".to_owned() },
        vision,
    })
}

/// Probe vision : UNE requête JSON à parts (`image_url` data-URL + texte). Prouvé ssi AU MOINS
/// UN needle est présent, insensible à la casse. Un `CauseEchec` remonte tel quel — l'appelant
/// (`evaluer`) l'avale en `vision: false`.
async fn prouver_vision(url: &str, cle: &str, timeout_s: u64, idle: Duration, modele: &str, probe: &ProbeVision) -> Result<bool, CauseEchec> {
    let requete = serde_json::json!({
        "model": modele,
        "stream": true,
        "stream_options": { "include_usage": true },
        "messages": [{
            "role": "user",
            "content": [
                { "type": "image_url", "image_url": { "url": probe.image_data_url } },
                { "type": "text", "text": probe.prompt }
            ]
        }]
    });
    let reponse = tour_unique_json(url, cle, timeout_s, idle, &requete).await?;
    tracer_usage("vision", reponse.usage);
    Ok(probe.needles.iter().any(|n| needle_present_mot(&reponse.texte, n)))
}

/// Needle présent comme MOT (insensible à la casse) : bornes non-alphanumériques des deux côtés —
/// `red` dans `predicted` ne prouve rien.
fn needle_present_mot(texte: &str, needle: &str) -> bool {
    let texte = texte.to_lowercase();
    let needle = needle.to_lowercase();
    if needle.is_empty() { return false; }
    let mut debut = 0;
    while let Some(pos) = texte[debut..].find(&needle) {
        let start = debut + pos;
        let end = start + needle.len();
        let avant_ok = texte[..start].chars().next_back().is_none_or(|c| !c.is_alphanumeric());
        let apres_ok = texte[end..].chars().next().is_none_or(|c| !c.is_alphanumeric());
        if avant_ok && apres_ok { return true; }
        debut = start + 1;
    }
    false
}

/// Passe 1 : requête contrainte (schéma inliné + consigne « strictement JSON ») ; passe 2 : parse
/// déterministe + conformité au schéma. `Ok(false)` = probe échouée honnêtement (JSON illisible,
/// nom faux, arguments non conformes) — JAMAIS de retry interne.
async fn probe_deux_passes(
    url: &str,
    cle: &str,
    timeout_s: u64,
    idle: Duration,
    modele: &str,
    corpus: &CorpusGate,
    prompt: &str,
) -> Result<bool, CauseEchec> {
    let schema_pretty = serde_json::to_string_pretty(&corpus.fonction.function.parameters)
        .unwrap_or_else(|_| "{}".to_owned());
    let consigne = format!(
        "Tu disposes d'UNE SEULE fonction, nommée « {} ». Voici le schéma JSON exact de ses paramètres :\n{}\n\n\
         Réponds STRICTEMENT en JSON — aucun autre texte, aucun markdown, aucun commentaire — au format exact :\n\
         {{\"function\": \"<nom de la fonction>\", \"arguments\": {{<arguments conformes au schéma>}}}}\n\n\
         Demande : {}",
        corpus.fonction.function.name, schema_pretty, prompt
    );
    let reponse = tour_unique(
        url,
        cle,
        timeout_s,
        idle,
        &RequeteGate::nouveau(modele, vec![MessageWire::user(consigne)]),
    )
    .await?;
    tracer_usage("probe (passe 1 contrainte)", reponse.usage);
    // Passe 2 : parse déterministe + conformité.
    Ok(match extraire_appel_json(&reponse.texte) {
        Some((nom, arguments)) => {
            nom == corpus.fonction.function.name && conformite_arguments(&arguments, &corpus.fonction.function.parameters)
        }
        None => false, // JSON illisible = probe échouée — aucun retry interne (INV-1).
    })
}

/// L'`usage` serveur, s'il est émis, tracé en stderr comme preuve vive — JAMAIS inventé au verdict
/// (schéma exact respecté ; Design Notes).
fn tracer_usage(etape: &str, usage: Option<Usage>) {
    if let Some(u) = usage {
        eprintln!(
            "usage serveur ({etape}) : prompt_tokens={} completion_tokens={} total_tokens={}",
            u.prompt_tokens, u.completion_tokens, u.total_tokens
        );
    }
}

// --- Entrée `lancer_evaluation` (E07-REQ-04, carte gate des Réglages) -----------------------------------

/// Échec TYPÉ d'une évaluation lancée — trois cas nommés, chacun avec sa cause citable (matrice
/// E07-REQ-04) : transport ([`CauseEchec`]), corpus ([`ErreurGate`]), écriture disque
/// (`std::io::Error`). Pas de quatrième cas : l'évaluation se termine (verdict `Ok`, ÉCRIT à
/// complétion — INV-3) ou échoue avec sa cause ; un échec est signalé, jamais masqué (INV-2).
#[derive(Debug)]
pub enum EchecEvaluation {
    /// Échec transport en cours d'évaluation — AUCUN verdict écrit (« jamais testé » reste
    /// jamais testé ; le verdict précédent fait foi — « dernier fait foi »).
    Transport(CauseEchec),
    /// Corpus absent/corrompu — rien n'est évalué, rien n'est écrit.
    Corpus(ErreurGate),
    /// Évaluation TERMINÉE mais écriture du verdict impossible sur le disque — l'échec est cité
    /// honnêtement (le verdict n'est pas persisté ; « dernier fait foi » conserve l'ancien).
    Ecriture(std::io::Error),
}

/// Égalité par cas nommés et charge utile comparable (`std::io::Error` n'est ni `Clone` ni `Eq` :
/// comparaison par `kind()` — suffisante pour la matrice de tests).
impl PartialEq for EchecEvaluation {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (EchecEvaluation::Transport(a), EchecEvaluation::Transport(b)) => a == b,
            (EchecEvaluation::Corpus(a), EchecEvaluation::Corpus(b)) => a == b,
            (EchecEvaluation::Ecriture(a), EchecEvaluation::Ecriture(b)) => a.kind() == b.kind(),
            _ => false,
        }
    }
}

impl EchecEvaluation {
    /// Cause citable (ligne d'échec des Réglages / stderr) — honnête, jamais inventée.
    pub fn message(&self) -> String {
        match self {
            EchecEvaluation::Transport(cause) => {
                let detail = match cause {
                    CauseEchec::ServeurEteint => "le serveur ne répond pas (connexion refusée ou URL invalide)".to_owned(),
                    CauseEchec::Timeout => "aucune réponse dans les bornes (connexion ou idle par frame)".to_owned(),
                    CauseEchec::Http(code) => format!("réponse HTTP {code} hors 200 avant streaming"),
                    CauseEchec::ErreurFlux { message, .. } => message.clone(),
                    CauseEchec::CoupeInattendue => "connexion coupée en pleine réponse".to_owned(),
                };
                format!("transport [{}] — {}", cause.code(), detail)
            }
            EchecEvaluation::Corpus(e) => e.message.clone(),
            EchecEvaluation::Ecriture(e) => format!("écriture du verdict impossible : {e}"),
        }
    }
}

/// Résolution du corpus par défaut — SOURCE UNIQUE partagée par le binaire `gate-capacite` et
/// [`lancer_evaluation`] (une seule résolution, comportement inchangé) : cwd d'abord
/// (`<cwd>/bmad-engine/tests/fixtures/gate-capacite`), sinon le chemin compile-time du crate.
pub fn corpus_defaut() -> PathBuf {
    let depuis_cwd = std::env::current_dir()
        .map(|d| d.join("bmad-engine").join("tests").join("fixtures").join("gate-capacite"))
        .unwrap_or_default();
    if depuis_cwd.is_dir() {
        depuis_cwd
    } else {
        // Repli compile-time : le corpus vit dans le crate même.
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests").join("fixtures").join("gate-capacite")
    }
}

/// L'UNIQUE geste qui lance une évaluation depuis l'UI (E07-REQ-04, INV-1) : thread std +
/// runtime tokio current-thread TENUS PAR LE MOTEUR (AD-2 — `bmad-ui` reste synchrone), chaîne
/// `charger_corpus` → [`evaluer`] → [`ecrire_verdict`](racine) SEULEMENT à complétion, résultat
/// typé renvoyé par canal std (jamais de serde dans le flux).
///
/// `corpus: None` = [`corpus_defaut`] ; `racine` = racine du projet sous laquelle le verdict est
/// écrit (`<racine>/_bmad-output/gate-capacite/<modele-slug>.json`). Zéro retry interne : un
/// échec remonte typé, AUCUN verdict n'est écrit ; la garde « pas d'évaluation concurrente »
/// (INV-1) vit côté appelant — ce helper lance UNE série d'appels par invocation.
pub fn lancer_evaluation(
    config: &ConfigGate,
    corpus: Option<PathBuf>,
    racine: PathBuf,
) -> std::sync::mpsc::Receiver<Result<Verdict, EchecEvaluation>> {
    let (tx, rx) = std::sync::mpsc::channel();
    let config = config.clone(); // possédée par le thread spawné ('static) — l'appelant garde la sienne.
    std::thread::spawn(move || {
        let envoyer = |res: Result<Verdict, EchecEvaluation>| {
            let _ = tx.send(res); // canal fermé (appelant mort) : silencieux.
        };
        // AD-2 — le runtime vit dans engine ; un échec de construction est citable, pas une panique.
        let Ok(runtime) = tokio::runtime::Builder::new_current_thread().enable_all().build() else {
            envoyer(Err(EchecEvaluation::Transport(CauseEchec::ErreurFlux {
                code: "runtime_indisponible".to_owned(),
                message: "runtime tokio indisponible dans le process".to_owned(),
            })));
            return;
        };
        let dossier_corpus = corpus.unwrap_or_else(corpus_defaut);
        let corpus = match charger_corpus(&dossier_corpus) {
            Ok(c) => c,
            Err(e) => {
                envoyer(Err(EchecEvaluation::Corpus(e)));
                return;
            }
        };
        match runtime.block_on(evaluer(&config, &corpus, None)) {
            Ok(verdict) => match ecrire_verdict(&racine, &verdict) {
                // Verdict persisté SEULEMENT à complétion (INV-3) ; un échec disque est cité.
                Ok(_) => envoyer(Ok(verdict)),
                Err(e) => envoyer(Err(EchecEvaluation::Ecriture(e))),
            },
            Err(cause) => envoyer(Err(EchecEvaluation::Transport(cause))),
        }
    });
    rx
}
