//! Enregistrements du ledger de chat AD-4 (E06 / INV-3) — livraison story « conversation live ».
//!
//! Un fichier JSONL par session sous `_bmad-output/chat/<session-id>.jsonl`, envelope
//! `{"v":1,"ts","kind"}` — append-only, UTF-8, LF, flush par ligne. **`bmad-engine` est le seul
//! writer** (ce module ne fait que TYPÉ et SÉRIALISER les lignes — aucune I/O ici, règle dure du
//! solution design) ; les lecteurs (UI, S2) passent par [`lire_lignes`], le parser pur défensif.
//!
//! Kinds AD-4 : `session_start`, `message`, `turn_done`, `turn_abort`, `turn_error`,
//! `session_end`. Le champ `v` garde la migration v2 (parts multimodales, AD-8) propre.
//! Aucune rotation ni purge en P3 (INV-3 : filesystem = base de données).
//!
//! L'horodatage `ts` (ISO 8601) est fourni par l'appelant — le moteur formate l'heure LOCALE
//! (libc `localtime_r`, déjà dans l'arbre verrouillé) ; ce module reste pur, `std` + serde seule.

use serde::Serialize;

/// Version du schéma d'envelope — migration v2 garantie propre par ce champ (AD-4/AD-8).
pub const VERSION: u8 = 1;

/// Une ligne du ledger : l'envelope `{"v":1,"ts",…}` aplati avec le détail typé du kind.
#[derive(Debug, Clone, Serialize)]
pub struct Ligne {
    pub v: u8,
    /// Horodatage ISO 8601 fourni par l'appelant (heure locale côté moteur).
    pub ts: String,
    #[serde(flatten)]
    pub details: Details,
}

impl Ligne {
    pub fn nouvelle(ts: impl Into<String>, details: Details) -> Self {
        Self { v: VERSION, ts: ts.into(), details }
    }
    pub fn nouvelle_avec_version(ts: impl Into<String>, v: u8, details: Details) -> Self {
        Self { v, ts: ts.into(), details }
    }
}

/// Le détail typé d'une ligne — le `kind` est la clé tag de l'enum (snake_case = vocabulaire AD-4).
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Details {
    /// Premier envoi d'une session — le handle moteur naît ici (AD-5).
    SessionStart { agent: String, modele: String },
    /// Chaque message du fil ; l'assistant avec son partiel à `TourAnnule`/`TourErreur`.
    Message {
        role: String,
        contenu: ContenuLedger,
        tour: u32,
        #[serde(skip_serializing_if = "Option::is_none")]
        tentative: Option<u32>,
        #[serde(skip_serializing_if = "Option::is_none")]
        partiel: Option<bool>,
        /// `"user"` (annulation à ta demande), `"erreur"` (coupe/timeout/serveur) ou `"app_exit"`
        /// (fermeture de l'app en plein stream — AE-2).
        #[serde(skip_serializing_if = "Option::is_none")]
        interrompu: Option<String>,
    },
    /// Fin de tour saine — la preuve chiffrée. `usage` ABSENT en mode estimation-seule
    /// (AD-6 : jamais de faux usage quand le serveur ne l'émet pas).
    TurnDone {
        #[serde(skip_serializing_if = "Option::is_none")]
        usage: Option<Usage>,
        tokens_est: usize,
        ttft_ms: u64,
        #[serde(skip_serializing_if = "Option::is_none")]
        tok_s: Option<f64>,
        budget: usize,
        /// E08 S3 (additif, AD-14) : nombre d'appels modèle internes du tour — absent sur un
        /// `turn_done` sans boucle outil (discipline additive : aucune clé fantôme).
        #[serde(skip_serializing_if = "Option::is_none")]
        appels: Option<u32>,
    },
    /// Annulation acquittée — longueur du texte reçu à l'arrêt.
    TurnAbort { texte_recu: usize },
    /// Échec de tour — le code citable ; le texte partiel est déjà dans sa ligne `message`.
    TurnError { cause: String, texte_recu: usize },
    /// Shutdown propre uniquement (`"app_exit"` / `"user"`).
    SessionEnd { raison: String },
    /// E08 S3 (AD-14, additif) — UN appel d'outil SOUMIS au dispatch, AVANT exécution : le
    /// couple `{tour, appel}` corrèle avec sa ligne `ToolResult`. `cible` = chemin confiné
    /// lexicalement ou argv joiné en texte (« every command leaves as text »), tracée AVANT
    /// exécution ; `octets` = taille des arguments
    /// validés — le CONTENU d'artefact n'y entre JAMAIS (E08-REQ-19).
    ToolCall {
        tour: u32,
        appel: u32,
        #[serde(skip_serializing_if = "Option::is_none")]
        tentative: Option<u32>,
        /// `tool_call_id` serveur consigné si présent (sinon absent — id déterministe porté au fil).
        #[serde(skip_serializing_if = "Option::is_none")]
        id: Option<String>,
        nom: String,
        cible: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        octets: Option<u64>,
    },
    /// E08 S3 (AD-14, additif) — APRÈS exécution, refus ou décision d'approbation : la trace
    /// complète d'un appel = ses deux lignes. `statut` : ok / refus_garde_fou / refus_utilisateur
    /// / erreur / timeout ; `cause` = code citable ; `extrait` borné, une ligne.
    ToolResult {
        tour: u32,
        appel: u32,
        #[serde(skip_serializing_if = "Option::is_none")]
        tentative: Option<u32>,
        nom: String,
        statut: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        cause: Option<String>,
        octets: u64,
        #[serde(skip_serializing_if = "Option::is_none")]
        extrait: Option<String>,
        /// E12 S1 (AD-22 point 4, ADDITIF AD-14) — `true` si le résultat vient d'une source
        /// EXTERNE (serveur MCP, puis SearXNG en E13) : consigné au ledger et aux événements
        /// pour que l'humain lise la provenance sans relire le fil. Le CONTENU externe ne va
        /// pas plus loin au ledger que l'extrait borné existant (règle AD-14).
        #[serde(skip_serializing_if = "Option::is_none", default)]
        externe: Option<bool>,
        /// E12 S1 (AD-22 point 4, ADDITIF AD-14) — la source citable du résultat externe
        /// (`<serveur>/<outil>` ; `searxng/web_search` en E13). Absent pour un résultat cœur.
        #[serde(skip_serializing_if = "Option::is_none", default)]
        source: Option<String>,
    },
    /// E11 S1 (AD-21, additif) — compactage EFFECTIF du contexte envoyé : méthode employée
    /// (`delestage_seul` / `resume`), comptes estimés CORRIGÉS avant/après, tokens gagnés,
    /// tour + appel interne. Le résumé lui-même N'ENTRE JAMAIS au ledger (INV-3 : l'historique
    /// reste intact — seul le contexte ENVOYÉ compactionne) ; cette ligne est append-only comme
    /// toutes les autres et est l'unique source de vérité pour l'affichage (V10, S2).
    Compactage {
        tour: u32,
        appel: u32,
        /// `delestage_seul` (le délestage seul a suffi) ou `resume` (résumé par le modèle du tour).
        methode: String,
        /// Compte estimé CORRIGÉ (estimation × facteur) du contexte envoyé AVANT compactage.
        avant_est: usize,
        /// Compte estimé CORRIGÉ du contexte envoyé APRÈS compactage.
        apres_est: usize,
        /// `usage.prompt` serveur si émis (sinon absent — AD-6 : jamais de faux comptage).
        #[serde(skip_serializing_if = "Option::is_none")]
        usage_prompt: Option<u64>,
        /// Tokens gagnés par le compactage (`avant_est - apres_est`, saturé à zéro).
        tokens_gagnes: usize,
    },
}

/// Contenu d'une ligne `message` : texte seul (v1, byte-identique) ou parts par référence (v2).
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(untagged)]
pub enum ContenuLedger {
    Texte(String),
    Parts(Vec<PartLedger>),
}
impl ContenuLedger {
    pub fn texte(&self) -> String { match self { Self::Texte(t) => t.clone(), Self::Parts(p) => p.iter().filter_map(|x| x.text.clone()).collect() } }
    pub fn refs_images(&self) -> Vec<String> { match self { Self::Texte(_) => Vec::new(), Self::Parts(p) => p.iter().filter_map(|x| x.reference.clone()).collect() } }
    pub fn a_image(&self) -> bool { !self.refs_images().is_empty() }
}
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct PartLedger {
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub text: Option<String>,
    #[serde(rename = "ref", skip_serializing_if = "Option::is_none", default)]
    pub reference: Option<String>,
}
impl PartLedger {
    pub fn text(t: impl Into<String>) -> Self { Self { kind: "text".into(), text: Some(t.into()), reference: None } }
    pub fn image(r: impl Into<String>) -> Self { Self { kind: "image".into(), text: None, reference: Some(r.into()) } }
}

/// Usage serveur du chunk final (contrat OpenAI `stream_options.include_usage`).
#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
pub struct Usage {
    pub prompt: u64,
    pub completion: u64,
    pub total: u64,
}

/// Sérialise une ligne en une ligne JSONL (LF final, jamais de panic — serde_json ne peut pas
/// échouer sur ces types ; en cas d'impossible, la ligne est vidée proprement plutôt que paniquée).
pub fn ecrire_ligne(ligne: &Ligne) -> String {
    match serde_json::to_string(ligne) {
        Ok(json) => format!("{json}\n"),
        Err(_) => String::new(),
    }
}

/// Parser pur défensif pour la relecture (S2 et tests) : une ligne JSON illisible est ÉCARTÉE
/// (esprit EDGE_CORRUPT — jamais de panique), les lignes valides sont rendues telles quelles.
pub fn lire_lignes(brut: &str) -> Vec<serde_json::Value> {
    brut.lines()
        .filter(|l| !l.trim().is_empty())
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .collect()
}

/// Le `kind` d'une ligne relue — `None` si absent ou non-textuel (défensif).
pub fn kind(ligne: &serde_json::Value) -> Option<&str> {
    ligne.get("kind").and_then(|k| k.as_str())
}

/// Bug 13 — lecture déterministe « le tour vit-il encore sur ce handle ? » : la DERNIÈRE ligne
/// commitée est une ligne de TOUR NON CLOS — message utilisateur (tour démarré, aucune ligne
/// terminale), OU ligne commitée EN PLEIN tour avant sa terminale : `tool_call` (écrit AVANT le
/// dispatch, E08-REQ-19), `tool_result` (après exécution), `compactage` (milieu de tour).
/// Les terminales `turn_done`/`turn_abort`/`turn_error`/`session_end` ne s'écrivent qu'à FIN de
/// tour : leur absence (handle vivant) = tour vivant — y compris dans le creux d'appel d'outil
/// que F-DEMO-09 cite nominallement (revue bug 13 F1 : le prédicat initial « user seul »
/// retombait en Repos silencieux dès qu'une ligne tool/compactage secommittait entre-temps).
/// Pure et défensive (mêmes garde `kind`/`as_str` que le parser) : sert de PREUVE au relink
/// d'un panneau sur une ligne vivante (jamais de Repos silencieux pendant un tour vivant).
pub fn tour_non_termine(lignes: &[serde_json::Value]) -> bool {
    match lignes.last() {
        Some(v) => match kind(v) {
            Some("message") => v.get("role").and_then(|r| r.as_str()) == Some("user"),
            Some("tool_call") | Some("tool_result") | Some("compactage") => true,
            _ => false,
        },
        None => false,
    }
}

// --- E06-REQ-03 : résumé de session PUR + reconstruction du fil (relecture INV-3) --------------------
//
// Deux sources, deux rôles (Design Notes du plan S2) : le ledger prouve le PASSÉ (terminée /
// non clôturée, totaux, fil relu) ; la vivacité moteur prouve le PRÉSENT (handle ouverte — hors
// de ce module). Règle d'état au ledger : `session_end` APRÈS le dernier `session_start` →
// terminée, sinon non clôturée (une reprise qui crash relit donc honnêtement « non clôturée »).
// Zéro I/O dans ce module : les lignes relues (`lire_lignes`) sont passées en `&[Value]`.

/// Clôture lue du ledger d'une session — vocabulaire E06-REQ-03 mot pour mot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cloture {
    /// `session_end` APRÈS le dernier `session_start` — « Session terminée » (vert statique).
    Terminee,
    /// Pas de `session_end` après le dernier `session_start` (crash, app tuée) — « non clôturée » (FAINT).
    NonCloturee,
}

/// Résumé d'une session lu du ledger (E06-REQ-03) — une ligne du panneau Sessions par fichier.
pub struct ResumeSession {
    /// Id de session = racine du fichier `<YYYYMMDD-HHMMSS>-<4hex>` (fourni par l'appelant).
    pub id: String,
    /// Code agent du premier `session_start` — vide si le fichier n'en porte aucun (corrompu).
    pub agent: String,
    /// Modèle effectif du premier `session_start` — vide si absent.
    pub modele: String,
    /// `ts` ISO 8601 du PREMIER `session_start` — vide si le fichier n'en porte aucun.
    pub date: String,
    /// Nombre de lignes `message` (partials compris — le ledger est la vérité).
    pub nb_messages: usize,
    /// Cumul session complété par l'`usage` serveur à chaque `turn_done` (`usage.completion` si
    /// présent, sinon `tokens_est`) — AD-6 : aucune invention quand le serveur n'émet pas d'usage.
    pub tokens: usize,
    /// Clôture lue : `session_end` après le dernier `session_start` → [`Cloture::Terminee`].
    pub close: Cloture,
}

/// Note FAINT d'une ligne relue du fil (règle d'or : la persistance honnête vit dans la note,
/// la ligne rouge transitoire ne survit PAS à la relecture).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoteRelecture {
    /// Partiel annulé à ta demande (`interrompu:"user"`) — « Réponse interrompue à ta demande. ».
    Interrompu,
    /// Partiel interrompu par une erreur (`interrompu:"erreur"`) — « première tentative interrompue ».
    PremiereTentative,
    /// Partiel interrompu par la fermeture de l'app (`interrompu:"app_exit"`, AE-2 — décision
    /// Gilles option B 2026-12-22) — « Réponse interrompue par la fermeture de l'app. ».
    Fermeture,
}

/// Une ligne du fil relu depuis le ledger (E06-REQ-03) — les bulles du chat à la relecture.
pub struct RelectureLigne {
    /// Rôle brut du ledger (`"user"` / `"assistant"`) — vocabulaire AD-4 conservé tel quel.
    pub role: String,
    /// Texte du message (le partiel conserve son texte — la règle d'or tient à la relecture).
    pub texte: String,
    /// Note FAINT si la ligne est un partiel interrompu (sinon `None`).
    pub note: Option<NoteRelecture>,
    /// E11 S2 (AD-21/V10, additif) — la DERNIÈRE ligne `message{assistant}` d'un tour dont le
    /// ledger porte un `compactage{methode:"resume"}` : la réponse que l'utilisateur lit a été
    /// produite depuis un contexte résumé (surface 3 — relue du ledger, jamais devinée).
    /// UNE note par tour : les répétitions `resume` restent au ledger seulement.
    pub resume_note: bool,
    /// Références d'images (v2, ordre d'insertion) — résolution disque côté lecteur.
    pub images: Vec<String>,
}

/// Résumé pur d'un fichier ledger relu : `ResumeSession` depuis les lignes `lire_lignes`.
///
/// - `agent`/`modele`/`date` : premier `session_start` (une reprise en réécrit un — le résumé
///   garde la NAISSANCE, la clôture se lit sur la DERNIère paire start/end).
/// - `nb_messages` : lignes `message` (partials compris).
/// - `tokens` : pour chaque `turn_done`, `usage.completion` si présent sinon `tokens_est`.
/// - `close` : un `session_end` présent APRÈS le dernier `session_start` → [`Cloture::Terminee`],
///   sinon [`Cloture::NonCloturee`] (aucun `session_start` non plus : honnêtement non clôturée).
pub fn resume_session(id: &str, lignes: &[serde_json::Value]) -> ResumeSession {
    let mut agent = String::new();
    let mut modele = String::new();
    let mut date = String::new();
    let mut nb_messages = 0usize;
    let mut tokens = 0usize;
    let mut vu_session_start = false;
    let mut session_end_apres_start = false;
    for ligne in lignes {
        match kind(ligne) {
            Some("session_start") => {
                // E7 : gard de naissance = première occurrence (et non pas agent.is_empty())
                if !vu_session_start {
                    agent = texte(ligne, "agent");
                    modele = texte(ligne, "modele");
                    date = texte(ligne, "ts");
                }
                vu_session_start = true;
                session_end_apres_start = false; // une renaissance efface la clôture précédente.
            }
            Some("message") => nb_messages += 1,
            Some("turn_done") => {
                tokens += ligne
                    .get("usage")
                    .and_then(|u| u.get("completion"))
                    .and_then(|c| c.as_u64())
                    .unwrap_or_else(|| ligne.get("tokens_est").and_then(|t| t.as_u64()).unwrap_or(0))
                    as usize;
            }
            Some("session_end") => {
                if vu_session_start {
                    session_end_apres_start = true;
                }
            }
            _ => {} // kinds inconnus : ignorés (parse défensif, esprit EDGE_CORRUPT).
        }
    }
    ResumeSession {
        id: id.to_owned(),
        agent,
        modele,
        date,
        nb_messages,
        tokens,
        close: if session_end_apres_start { Cloture::Terminee } else { Cloture::NonCloturee },
    }
}

/// Reconstruction pure du fil : une [`RelectureLigne`] par ligne `message`, dans l'ordre du
/// ledger ; les partiels interrompus portent leur note FAINT (`"user"` → [`NoteRelecture::Interrompu`],
/// `"erreur"` → [`NoteRelecture::PremiereTentative`], `"app_exit"` → [`NoteRelecture::Fermeture`]).
/// Lignes corrompues déjà écartées par [`lire_lignes`] ; un message sans rôle/contenu textuel est
/// écarté isolément (jamais de panic).
pub fn relire_fil(lignes: &[serde_json::Value]) -> Vec<RelectureLigne> {
    // E11 S2 (AD-21/V10) — tours dont le contexte envoyé a été RÉSUMÉ : le fait est nommé une
    // fois par tour, sur la dernière ligne `message{assistant}` de ce tour. Ligne `compactage`
    // corrompue (méthode ou tour absent/non numérique/hors u32) : ignorée (parser défensif,
    // INV-2) — jamais de troncature silencieuse (collision avec un tour légitime).
    let tours_resumes: std::collections::HashSet<u32> = lignes
        .iter()
        .filter(|l| kind(l) == Some("compactage") && l.get("methode").and_then(|m| m.as_str()) == Some("resume"))
        .filter_map(|l| l.get("tour").and_then(|t| t.as_u64()).and_then(|t| u32::try_from(t).ok()))
        .collect();
    // Index de la DERNIÈRE ligne `message{assistant}` par tour — la réponse que l'utilisateur lit.
    let derniere_assistant_par_tour: std::collections::HashMap<u32, usize> = lignes
        .iter()
        .enumerate()
        .filter(|(_, l)| {
            kind(l) == Some("message") && l.get("role").and_then(|r| r.as_str()) == Some("assistant")
        })
        .filter_map(|(i, l)| l.get("tour").and_then(|t| t.as_u64()).and_then(|t| u32::try_from(t).ok().map(|t| (t, i))))
        .collect();
    lignes
        .iter()
        .enumerate()
        .filter(|(_, l)| kind(l) == Some("message"))
        .filter_map(|(i, l)| {
            let role = texte(l, "role");
            if role.is_empty() {
                return None;
            }
            let (texte, images) = match l.get("contenu") {
                Some(c) if c.is_string() => (c.as_str().unwrap_or("").to_owned(), Vec::new()),
                Some(c) if c.is_array() => {
                    let mut t = String::new(); let mut refs = Vec::new();
                    for part in c.as_array().unwrap() {
                        match part.get("type").and_then(|x| x.as_str()) {
                            Some("text") => { if let Some(x) = part.get("text").and_then(|x| x.as_str()) { t.push_str(x); } }
                            Some("image") => { if let Some(x) = part.get("ref").and_then(|x| x.as_str()) { refs.push(x.to_owned()); } }
                            _ => {}
                        }
                    }
                    (t, refs)
                }
                _ => (String::new(), Vec::new()),
            };
            let note = if l.get("partiel").and_then(|p| p.as_bool()).unwrap_or(false) {
                match texte_opt(l, "interrompu").as_deref() {
                    Some("user") => Some(NoteRelecture::Interrompu),
                    Some("erreur") => Some(NoteRelecture::PremiereTentative),
                    Some("app_exit") => Some(NoteRelecture::Fermeture),
                    _ => None, // E6 : bras explicites seulement — marqueur inconnu → pas de note.
                }
            } else {
                None
            };
            let resume_note = role == "assistant"
                && l.get("tour")
                    .and_then(|t| t.as_u64())
                    .and_then(|t| u32::try_from(t).ok())
                    .map(|t| tours_resumes.contains(&t) && derniere_assistant_par_tour.get(&t) == Some(&i))
                    .unwrap_or(false);
            Some(RelectureLigne { role, texte, note, resume_note, images })
        })
        .collect()
}

/// Chaîne textuelle d'un champ JSON — `""` si absent ou non-textuel (défensif).
fn texte(ligne: &serde_json::Value, champ: &str) -> String {
    ligne.get(champ).and_then(|v| v.as_str()).unwrap_or("").to_owned()
}

/// Comme [`texte`] mais `Option<String>` — `None` si le champ est absent (les champs optionnels
/// du schéma AD-4 ne doivent jamais être distingués de `""` sérialisé).
fn texte_opt(ligne: &serde_json::Value, champ: &str) -> Option<String> {
    ligne.get(champ).and_then(|v| v.as_str()).map(str::to_owned)
}

// --- Tests : fixtures AD-4, zéro réseau / zéro I/O ---------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    /// Envelope contractuelle : `{"v":1,"ts",kind…}` — le kind est bien la clé tag snake_case.
    #[test]
    fn envelope_v_ts_kind() {
        let ligne = Ligne::nouvelle(
            "2026-12-21T14:03:05+01:00",
            Details::SessionStart { agent: "bmad-agent-architect".to_owned(), modele: "qwen4".to_owned() },
        );
        let json = ecrire_ligne(&ligne);
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(v["v"], 1);
        assert_eq!(v["ts"], "2026-12-21T14:03:05+01:00");
        assert_eq!(v["kind"], "session_start");
        assert_eq!(v["agent"], "bmad-agent-architect");
        assert!(json.ends_with('\n'), "flush par ligne : LF final");
    }

    /// Tous les kinds AD-4 sérialisent au vocabulaire contractuel, champs optionnels absents
    /// quand None (jamais de `null` parasite).
    #[test]
    fn kinds_ad4_vocabulaire() {
        let lignes = [
            Details::Message { role: "user".to_owned(), contenu: ContenuLedger::Texte("bonjour".to_owned()), tour: 1, tentative: None, partiel: None, interrompu: None },
            Details::Message { role: "assistant".to_owned(), contenu: ContenuLedger::Texte("par".to_owned()), tour: 1, tentative: Some(1), partiel: Some(true), interrompu: Some("user".to_owned()) },
            Details::TurnDone { usage: Some(Usage { prompt: 27, completion: 5, total: 32 }), tokens_est: 4, ttft_ms: 21, tok_s: Some(148.9), budget: 16384, appels: None },
            Details::TurnDone { usage: None, tokens_est: 9, ttft_ms: 0, tok_s: None, budget: 16384, appels: None }, // estimation-seule : JAMAIS de faux usage.
            Details::TurnDone { usage: Some(Usage { prompt: 90, completion: 12, total: 102 }), tokens_est: 4, ttft_ms: 30, tok_s: None, budget: 16384, appels: Some(3) }, // E08 S3 : usage cumulé + appels.
            Details::ToolCall { tour: 1, appel: 1, tentative: Some(1), id: Some("call_1".to_owned()), nom: "read_file".to_owned(), cible: "_bmad-output/a.md".to_owned(), octets: Some(28) },
            Details::ToolResult { tour: 1, appel: 1, tentative: Some(1), nom: "read_file".to_owned(), statut: "ok".to_owned(), cause: None, octets: 120, extrait: Some("première ligne".to_owned()), externe: None, source: None },
            Details::ToolResult { tour: 1, appel: 2, tentative: None, nom: "run_script".to_owned(), statut: "refus_garde_fou".to_owned(), cause: Some("mutation_interdite".to_owned()), octets: 0, extrait: None, externe: None, source: None },
            Details::TurnAbort { texte_recu: 42 },
            Details::TurnError { cause: "http_503".to_owned(), texte_recu: 0 },
            Details::SessionEnd { raison: "app_exit".to_owned() },
        ];
        let attendus = ["message", "message", "turn_done", "turn_done", "turn_done", "tool_call", "tool_result", "tool_result", "turn_abort", "turn_error", "session_end"];
        for (details, attendu) in lignes.iter().zip(attendus) {
            let json = ecrire_ligne(&Ligne::nouvelle("ts", details.clone()));
            let v: serde_json::Value = serde_json::from_str(&json).unwrap();
            assert_eq!(v["kind"], attendu);
        }
        // E08 S3 : corrélation {tour, appel} + champs optionnels absents quand None ; envelope v:1 tenue.
        let tool_call = ecrire_ligne(&Ligne::nouvelle("ts", lignes[5].clone()));
        let v: serde_json::Value = serde_json::from_str(&tool_call).unwrap();
        assert_eq!(v["v"], 1);
        assert_eq!(v["tour"], 1);
        assert_eq!(v["appel"], 1);
        assert_eq!(v["nom"], "read_file");
        assert!(!tool_call.contains("contenu"), "le contenu d'artefact n'entre jamais au ledger");
        let refus = ecrire_ligne(&Ligne::nouvelle("ts", lignes[7].clone()));
        assert!(refus.contains("mutation_interdite"));
        assert!(!refus.contains("tentative"), "optionnel absent quand None");
        // TurnDone sans boucle : aucune clé `appels` fantôme (discipline additive).
        let simple_done = ecrire_ligne(&Ligne::nouvelle("ts", lignes[2].clone()));
        assert!(!simple_done.contains("appels"));
        let avec_appels = ecrire_ligne(&Ligne::nouvelle("ts", lignes[4].clone()));
        assert!(avec_appels.contains("\"appels\":3"));
        // Estimation-seule : ni `usage` ni `tok_s` dans la ligne (jamais de faux).
        let estimation = ecrire_ligne(&Ligne::nouvelle("ts", lignes[3].clone()));
        assert!(!estimation.contains("usage"));
        assert!(!estimation.contains("tok_s"));
        // Champs optionnels absents quand None.
        let simple = ecrire_ligne(&Ligne::nouvelle("ts", lignes[0].clone()));
        assert!(!simple.contains("tentative"));
        assert!(!simple.contains("partiel"));
    }

    /// E12 S1 (AD-22 point 4 / AD-14) — champs ADDITIFS `externe`/`source` sur `tool_result` :
    /// absents (jamais de clé fantôme `null`) sur une ligne cœur ; présents sur une ligne externe ;
    /// et surtout — les LIGNES ANCIENNES (sans les champs) se RELISENT intactes : les readers
    /// existants ne cassent pas (serde `default` + `skip_serializing_if`).
    #[test]
    fn tool_result_champs_externes_additifs() {
        // Ligne cœur : aucune clé fantôme.
        let coeur = Details::ToolResult { tour: 1, appel: 1, tentative: None, nom: "glob".to_owned(), statut: "ok".to_owned(), cause: None, octets: 12, extrait: None, externe: None, source: None };
        let json = ecrire_ligne(&Ligne::nouvelle("ts", coeur));
        assert!(!json.contains("externe") && !json.contains("source"), "jamais de clé fantôme sur une ligne cœur");
        // Ligne externe : les deux champs présents.
        let externes = Details::ToolResult { tour: 2, appel: 1, tentative: None, nom: "srv__lire".to_owned(), statut: "ok".to_owned(), cause: None, octets: 30, extrait: Some("première ligne".to_owned()), externe: Some(true), source: Some("srv/lire".to_owned()) };
        let json = ecrire_ligne(&Ligne::nouvelle("ts", externes));
        let relu: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(relu["externe"], true);
        assert_eq!(relu["source"], "srv/lire");
        // Lignes ANCIENNES (sans les champs additifs) relues intactes — readers non cassés.
        let ancien = r#"{"v":1,"ts":"t","kind":"tool_result","tour":1,"appel":1,"nom":"read_file","statut":"ok","octets":120}"#;
        let relue = lire_lignes(ancien);
        assert_eq!(relue.len(), 1);
        assert_eq!(relue[0]["statut"], "ok");
        assert!(relue[0].get("externe").is_none() && relue[0].get("source").is_none());
        let resume = resume_session("id", &[v(r#"{"v":1,"ts":"t","kind":"tool_result","tour":1,"appel":1,"nom":"x","statut":"ok","octets":0,"externe":true,"source":"s/t"}"#)]);
        assert_eq!(resume.nb_messages, 0, "les champs externes ne perturbent AUCUN reader");
    }

    /// E08 S3 (REQ-20, readers intacts) : `resume_session` et `relire_fil` IGNORENT les kinds
    /// outil (`tool_call`/`tool_result`) et le compactage (E11 S1, AD-21) comme les kinds
    /// inconnus — zéro changement reader E06.
    #[test]
    fn readers_ignorent_les_kinds_outil() {
        let lignes = vec![
            v(r#"{"v":1,"ts":"t","kind":"session_start","agent":"a","modele":"m"}"#),
            v(r#"{"v":1,"ts":"t","kind":"message","role":"user","contenu":"salut","tour":1}"#),
            v(r#"{"v":1,"ts":"t","kind":"tool_call","tour":1,"appel":1,"nom":"read_file","cible":"a.md","octets":20}"#),
            v(r#"{"v":1,"ts":"t","kind":"tool_result","tour":1,"appel":1,"nom":"read_file","statut":"ok","octets":120}"#),
            v(r#"{"v":1,"ts":"t","kind":"compactage","tour":1,"appel":2,"methode":"resume","avant_est":100,"apres_est":40,"tokens_gagnes":60}"#),
            v(r#"{"v":1,"ts":"t","kind":"message","role":"assistant","contenu":"voici","tour":1}"#),
            v(r#"{"v":1,"ts":"t","kind":"turn_done","tokens_est":3,"ttft_ms":0,"budget":16384,"appels":2}"#),
            v(r#"{"v":1,"ts":"t","kind":"session_end","raison":"user"}"#),
        ];
        let resume = resume_session("id", &lignes);
        assert_eq!(resume.nb_messages, 2, "seules les lignes message comptent");
        assert_eq!(resume.tokens, 3, "turn_done compté — `appels` additionnel ignoré");
        assert_eq!(resume.close, Cloture::Terminee);
        let fil = relire_fil(&lignes);
        assert_eq!(fil.len(), 2, "les kinds outil et compactage ne deviennent JAMAIS des bulles");
        assert_eq!(fil[0].role, "user");
        assert_eq!(fil[1].role, "assistant");
    }

    /// E11 S1 (AD-21) — schéma de la ligne `compactage` : vocabulaire du kind, champs complets
    /// (méthode, comptes avant/après, tokens gagnés, tour, appel interne), optionnel `usage_prompt`
    /// ABSENT quand None (estimation-seule — jamais de faux comptage).
    #[test]
    fn compactage_schema_et_optionnels() {
        let avec = Details::Compactage { tour: 2, appel: 3, methode: "resume".to_owned(), avant_est: 17_000, apres_est: 9_000, usage_prompt: Some(16_900), tokens_gagnes: 8_000 };
        let json = ecrire_ligne(&Ligne::nouvelle("ts", avec));
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(v["kind"], "compactage");
        assert_eq!(v["v"], 1);
        assert_eq!(v["tour"], 2);
        assert_eq!(v["appel"], 3);
        assert_eq!(v["methode"], "resume");
        assert_eq!(v["avant_est"], 17_000);
        assert_eq!(v["apres_est"], 9_000);
        assert_eq!(v["usage_prompt"], 16_900);
        assert_eq!(v["tokens_gagnes"], 8_000);
        assert!(json.ends_with('\n'), "flush par ligne : LF final");
        // Estimation-seule : usage absent → aucune clé `usage_prompt` fantôme (discipline additive).
        let sans = Details::Compactage { tour: 1, appel: 1, methode: "delestage_seul".to_owned(), avant_est: 100, apres_est: 40, usage_prompt: None, tokens_gagnes: 60 };
        let json_sans = ecrire_ligne(&Ligne::nouvelle("ts", sans));
        assert!(!json_sans.contains("usage_prompt"));
        let v: serde_json::Value = serde_json::from_str(&json_sans).unwrap();
        assert_eq!(v["methode"], "delestage_seul");
        assert_eq!(v["tokens_gagnes"], 60);
    }

    /// Relecture défensive : garbage écarté ligne à ligne, valides conserves dans l'ordre.
    #[test]
    fn relecture_defensive() {
        let brut = concat!(
            r#"{"v":1,"ts":"a","kind":"session_start"}"#, "\n",
            "pas du json\n",
            r#"{"v":1,"ts":"b","kind":"session_end","raison":"app_exit"}"#, "\n",
            "\n",
        );
        let relues = lire_lignes(brut);
        assert_eq!(relues.len(), 2);
        assert_eq!(kind(&relues[0]), Some("session_start"));
        assert_eq!(kind(&relues[1]), Some("session_end"));
        assert!(lire_lignes("").is_empty());
    }

    // --- E06-REQ-03 : résumé pur + reconstruction du fil (fixtures AD-4, zéro I/O) --------------------

    fn v(json: &str) -> serde_json::Value {
        serde_json::from_str(json).unwrap()
    }

    /// Bug 13 — `tour_non_termine` : dernière ligne commitée = message utilisateur ⇒ tour non
    /// clos (relink-mid-stream) ; toute ligne terminale (`turn_done`/`turn_abort`/`turn_error`),
    /// une ligne assistant (partiel), `session_end` ou liste vide ⇒ clos. Discriminant du relink.
    #[test]
    fn tour_non_termine_preuve_relink() {
        let user = v(r#"{"v":1,"ts":"t","kind":"message","role":"user","contenu":"q","tour":1}"#);
        let done = v(r#"{"v":1,"ts":"t","kind":"turn_done","tokens_est":1,"ttft_ms":0,"budget":16384}"#);
        let abort = v(r#"{"v":1,"ts":"t","kind":"turn_abort","texte_recu":0}"#);
        let erreur = v(r#"{"v":1,"ts":"t","kind":"turn_error","cause":"x","texte_recu":0}"#);
        let assistant = v(r#"{"v":1,"ts":"t","kind":"message","role":"assistant","contenu":"a","tour":1}"#);
        let partiel = v(r#"{"v":1,"ts":"t","kind":"message","role":"assistant","contenu":"p","tour":1,"partiel":true}"#);
        let end = v(r#"{"v":1,"ts":"t","kind":"session_end","raison":"app_exit"}"#);
        assert!(tour_non_termine(&[user.clone()]), "user seul = tour démarré non clos");
        assert!(tour_non_termine(&[assistant.clone(), user.clone()]), "le dernier fait gagne");
        assert!(!tour_non_termine(&[user.clone(), done]), "turn_done clos le tour");
        assert!(!tour_non_termine(&[user.clone(), abort]), "turn_abort clos le tour");
        assert!(!tour_non_termine(&[user.clone(), erreur]), "turn_error clos le tour");
        assert!(!tour_non_termine(&[user.clone(), partiel]), "partiel assistant = commit en FIN de tour (annulation/erreur) ⇒ clos");
        assert!(!tour_non_termine(&[user.clone(), end.clone()]), "session_end après user ⇒ handle clos (crash AE-2) ⇒ pas preuve");
        assert!(!tour_non_termine(&[]), "vide ⇒ pas de tour");
    }

    /// Bug 13 revue F1 — le creux d'appel d'outil (F-DEMO-09 nominallement) : entre deux rondes
    /// modèle le moteur committe `tool_call` (AVANT dispatch) puis `tool_result`, et le
    /// compactage se commit en plein tour — ces lignes en DERNIÈRE position prouvent tout aussi
    /// un tour vivant (handle prouvé séparément). Sans ce bras, le relink retombait en Repos
    /// silencieux exactement dans le scénario que le ticket cite.
    #[test]
    fn tour_non_termine_lignes_mi_tour() {
        let v = |s: &str| serde_json::from_str::<serde_json::Value>(s).unwrap();
        let user = v(r#"{"v":1,"ts":"t","kind":"message","role":"user","contenu":"q","tour":1}"#);
        let tool_call = v(r#"{"v":1,"ts":"t","kind":"tool_call","tour":1,"appel":1,"nom":"read_file","cible":"x"}"#);
        let tool_result = v(r#"{"v":1,"ts":"t","kind":"tool_result","tour":1,"appel":1,"nom":"read_file","statut":"ok","extrait":"","octets":1}"#);
        let compactage = v(r#"{"v":1,"ts":"t","kind":"compactage","tour":1,"appel":2,"methode":"resume","avant_est":100,"apres_est":40,"tokens_gagnes":60}"#);
        let start = v(r#"{"v":1,"ts":"t","kind":"session_start","agent":"a","modele":"m"}"#);
        assert!(tour_non_termine(&[user.clone(), tool_call.clone()]), "tool_call en dernier = creux d'appel, tour vivant");
        assert!(tour_non_termine(&[tool_call, tool_result.clone()]), "tool_result entre deux rondes = tour vivant");
        assert!(tour_non_termine(&[user.clone(), compactage.clone()]), "compactage en plein tour = tour vivant");
        assert!(!tour_non_termine(&[start]), "session_start seul = aucun tour jamais lancé");
    }

    /// Résumé nominal : agent/modèle/date du premier `session_start`, messages (partials compris),
    /// tokens = `usage.completion` si présent sinon `tokens_est`, `session_end` après start → terminée.
    #[test]
    fn resume_session_nominal() {
        let lignes = vec![
            v(r#"{"v":1,"ts":"2026-12-21T21:18:48+01:00","kind":"session_start","agent":"bmad-agent-architect","modele":"qwen4"}"#),
            v(r#"{"v":1,"ts":"t","kind":"message","role":"user","contenu":"salut","tour":1}"#),
            v(r#"{"v":1,"ts":"t","kind":"message","role":"assistant","contenu":"bonjour","tour":1}"#),
            v(r#"{"v":1,"ts":"t","kind":"turn_done","usage":{"prompt":27,"completion":5,"total":32},"tokens_est":6,"ttft_ms":20,"budget":16384}"#),
            v(r#"{"v":1,"ts":"t","kind":"turn_done","tokens_est":9,"ttft_ms":0,"budget":16384}"#), // estimation-seule.
            v(r#"{"v":1,"ts":"t","kind":"session_end","raison":"app_exit"}"#),
        ];
        let resume = resume_session("20261221-211848-10f7", &lignes);
        assert_eq!(resume.id, "20261221-211848-10f7");
        assert_eq!(resume.agent, "bmad-agent-architect");
        assert_eq!(resume.modele, "qwen4");
        assert_eq!(resume.date, "2026-12-21T21:18:48+01:00", "date = ts du PREMIER session_start");
        assert_eq!(resume.nb_messages, 2);
        assert_eq!(resume.tokens, 5 + 9, "usage.completion sinon tokens_est — aucune invention");
        assert_eq!(resume.close, Cloture::Terminee);
    }

    /// Sans `session_end` (crash / app tuée) → non clôturée ; fichier corrompu (garbage écarté)
    /// → résumé honnête, jamais de panic ; fichier sans start → résumé vide honnête.
    #[test]
    fn resume_session_non_cloturee_et_corrompu() {
        let lignes = vec![
            // Objet JSON sans `kind` : déjà écarté par `lire_lignes` en vrai (garbage non-JSON) ;
            // le résumé reste défensif quand même.
            serde_json::json!({"bruit": true}),
            v(r#"{"v":1,"ts":"2026-12-21T21:19:32+01:00","kind":"session_start","agent":"a","modele":"m"}"#),
            v(r#"{"v":1,"ts":"t","kind":"message","role":"user","contenu":"x","tour":1}"#),
        ];
        let resume = resume_session("id", &lignes);
        assert_eq!(resume.close, Cloture::NonCloturee);
        assert_eq!(resume.nb_messages, 1);
        assert_eq!(resume.tokens, 0);

        // Garbage intégral : résumé vide honnête, non clôturé, jamais de panic.
        let vide = resume_session("id", &[v("{\"kind\":\"bruit\"}")]);
        assert_eq!(vide.close, Cloture::NonCloturee);
        assert_eq!(vide.agent, "");
        assert_eq!(vide.nb_messages, 0);
    }

    /// Reprise (S2) : un SECOND `session_start` dans le MÊME fichier efface la clôture précédente ;
    /// crash en pleine reprise → « non clôturée » ; `session_end` après la renaissance → terminée.
    #[test]
    fn resume_session_reprise() {
        let lignes = vec![
            v(r#"{"v":1,"ts":"2026-12-21T21:00:00+01:00","kind":"session_start","agent":"a","modele":"m"}"#),
            v(r#"{"v":1,"ts":"t","kind":"message","role":"user","contenu":"ancien","tour":1}"#),
            v(r#"{"v":1,"ts":"t","kind":"session_end","raison":"app_exit"}"#),
            v(r#"{"v":1,"ts":"2026-12-22T10:00:00+01:00","kind":"session_start","agent":"a","modele":"m"}"#), // renaissance.
            v(r#"{"v":1,"ts":"t","kind":"message","role":"user","contenu":"suite","tour":2}"#),
        ];
        let resume = resume_session("id", &lignes);
        assert_eq!(resume.date, "2026-12-21T21:00:00+01:00", "la date garde la naissance");
        assert_eq!(resume.nb_messages, 2, "partials compris — le ledger est la vérité");
        assert_eq!(resume.close, Cloture::NonCloturee, "une reprise qui crash relit non clôturée");

        let mut avec_fin = lignes.clone();
        avec_fin.push(v(r#"{"v":1,"ts":"t","kind":"session_end","raison":"app_exit"}"#));
        assert_eq!(resume_session("id", &avec_fin).close, Cloture::Terminee);
    }

    /// Reconstruction du fil : ordre du ledger, notes FAINT des partiels (`user`/`erreur`/`app_exit`),
    /// marqueur inconnu sans note, message sans rôle écarté isolément.
    #[test]
    fn relire_fil_partiels_et_notes() {
        let lignes = vec![
            v(r#"{"v":1,"ts":"t","kind":"session_start","agent":"a","modele":"m"}"#),
            v(r#"{"v":1,"ts":"t","kind":"message","role":"user","contenu":"salut","tour":1}"#),
            v(r#"{"v":1,"ts":"t","kind":"message","role":"assistant","contenu":"par","tour":1,"tentative":1,"partiel":true,"interrompu":"user"}"#),
            v(r#"{"v":1,"ts":"t","kind":"message","role":"assistant","contenu":"reprise","tour":2}"#),
            v(r#"{"v":1,"ts":"t","kind":"message","role":"assistant","contenu":"coupé","tour":3,"partiel":true,"interrompu":"erreur"}"#),
            v(r#"{"v":1,"ts":"t","kind":"message","role":"assistant","contenu":"début","tour":4,"partiel":true,"interrompu":"app_exit"}"#),
            v(r#"{"v":1,"ts":"t","kind":"message","role":"assistant","contenu":"bruit","tour":5,"partiel":true,"interrompu":"inconnu"}"#),
            v(r#"{"v":1,"ts":"t","kind":"message","contenu":"sans rôle","tour":6}"#),
            v(r#"{"v":1,"ts":"t","kind":"turn_done","tokens_est":1,"ttft_ms":0,"budget":16384}"#),
        ];
        let fil = relire_fil(&lignes);
        assert_eq!(fil.len(), 6, "notes : user/erreur/app_exit mappées, marqueur inconnu sans note, message sans rôle écarté isolément");
        assert_eq!(fil[0].role, "user");
        assert_eq!(fil[0].note, None);
        assert_eq!(fil[1].note, Some(NoteRelecture::Interrompu));
        assert_eq!(fil[2].note, None);
        assert_eq!(fil[3].note, Some(NoteRelecture::PremiereTentative));
        assert_eq!(fil[4].note, Some(NoteRelecture::Fermeture), "AE-2 : fermeture de l'app → note dédiée");
        assert_eq!(fil[4].texte, "début");
        assert_eq!(fil[5].note, None, "marqueur inconnu → pas de note, texte conservé (défensif E6)");
        assert!(relire_fil(&[]).is_empty());
    }

    /// E11 S2 (AD-21/V10) — `resume_note` : la DERNIÈRE ligne `message{assistant}` d'un tour avec
    /// `compactage{methode:"resume"}` porte la note ; `delestage_seul` → aucune ; deux `resume`
    /// d'un même tour → UNE seule note (le fait est nommé une fois par tour) ; lignes `compactage`
    /// corrompues (tour/méthode absents) ignorées ; readers intacts.
    #[test]
    fn relire_fil_note_resume_par_tour() {
        let lignes = vec![
            v(r#"{"v":1,"ts":"t","kind":"session_start","agent":"a","modele":"m"}"#),
            // Tour 1 — resume : la dernière ligne assistant du tour est marquée.
            v(r#"{"v":1,"ts":"t","kind":"message","role":"user","contenu":"q1","tour":1}"#),
            v(r#"{"v":1,"ts":"t","kind":"compactage","tour":1,"appel":2,"methode":"resume","avant_est":100,"apres_est":40,"tokens_gagnes":60}"#),
            v(r#"{"v":1,"ts":"t","kind":"message","role":"assistant","contenu":"partiel1","tour":1,"tentative":1}"#),
            v(r#"{"v":1,"ts":"t","kind":"message","role":"assistant","contenu":"reponse1","tour":1}"#),
            // Tour 2 — delestage_seul : AUCUNE note (le délestage n'est pas un résumé).
            v(r#"{"v":1,"ts":"t","kind":"message","role":"user","contenu":"q2","tour":2}"#),
            v(r#"{"v":1,"ts":"t","kind":"compactage","tour":2,"appel":1,"methode":"delestage_seul","avant_est":100,"apres_est":40,"tokens_gagnes":60}"#),
            v(r#"{"v":1,"ts":"t","kind":"message","role":"assistant","contenu":"reponse2","tour":2}"#),
            // Tour 3 — deux resumes (répétitions) : UNE note, sur la dernière ligne assistant.
            v(r#"{"v":1,"ts":"t","kind":"message","role":"user","contenu":"q3","tour":3}"#),
            v(r#"{"v":1,"ts":"t","kind":"compactage","tour":3,"appel":1,"methode":"resume","avant_est":100,"apres_est":40,"tokens_gagnes":60}"#),
            v(r#"{"v":1,"ts":"t","kind":"compactage","tour":3,"appel":3,"methode":"resume","avant_est":100,"apres_est":50,"tokens_gagnes":50}"#),
            v(r#"{"v":1,"ts":"t","kind":"message","role":"assistant","contenu":"reponse3a","tour":3}"#),
            v(r#"{"v":1,"ts":"t","kind":"message","role":"assistant","contenu":"reponse3b","tour":3}"#),
            // Tour 4 — ligne `compactage` corrompue (méthode absente) : ignorée, aucune note.
            v(r#"{"v":1,"ts":"t","kind":"message","role":"user","contenu":"q4","tour":4}"#),
            v(r#"{"v":1,"ts":"t","kind":"compactage","appel":1,"avant_est":100,"apres_est":40,"tokens_gagnes":60}"#),
            v(r#"{"v":1,"ts":"t","kind":"message","role":"assistant","contenu":"reponse4","tour":4}"#),
        ];
        let fil = relire_fil(&lignes);
        assert_eq!(fil.len(), 10, "les lignes compactage ne deviennent jamais des bulles");
        let assistant: Vec<&RelectureLigne> = fil.iter().filter(|l| l.role == "assistant").collect();
        assert_eq!(assistant[0].resume_note, false, "partiel du tour 1 : pas la dernière ligne");
        assert_eq!(assistant[1].resume_note, true, "dernière ligne assistant du tour resume → note");
        assert_eq!(assistant[2].resume_note, false, "delestage_seul → aucune note");
        assert_eq!(assistant[3].resume_note, false, "première ligne assistant d'un tour à deux resumes → pas la note");
        assert_eq!(assistant[4].resume_note, true, "deux resumes → UNE note sur la dernière ligne");
        assert_eq!(assistant[5].resume_note, false, "ligne compactage corrompue → ignorée");
        assert!(fil.iter().all(|l| l.role == "user" || !l.resume_note || l.role == "assistant"), "seules les lignes assistant portent la note");
    }

    /// E11 S2 (revue) — `tour` hors u32 : un `compactage{methode:"resume", tour: 4294967297}` est
    /// IGNORÉ (aucune troncature silencieuse → aucune collision avec un tour légitime) ; la ligne
    /// assistant de ce tour ne porte aucune note, et le tour 1 sans compactage n'en porte pas plus.
    #[test]
    fn relire_fil_tour_hors_u32_ignore() {
        let lignes = vec![
            v(r#"{"v":1,"ts":"t","kind":"session_start","agent":"a","modele":"m"}"#),
            v(r#"{"v":1,"ts":"t","kind":"message","role":"user","contenu":"q1","tour":1}"#),
            v(r#"{"v":1,"ts":"t","kind":"message","role":"assistant","contenu":"reponse1","tour":1}"#),
            // Troncature `as u32` : 4294967297 → 1, collision avec le tour 1 légitime.
            v(r#"{"v":1,"ts":"t","kind":"compactage","tour":4294967297,"appel":1,"methode":"resume","avant_est":100,"apres_est":40,"tokens_gagnes":60}"#),
            v(r#"{"v":1,"ts":"t","kind":"message","role":"assistant","contenu":"reponse2","tour":4294967297}"#),
        ];
        let fil = relire_fil(&lignes);
        assert_eq!(fil.len(), 3, "les lignes compactage ne deviennent jamais des bulles");
        let assistant: Vec<&RelectureLigne> = fil.iter().filter(|l| l.role == "assistant").collect();
        assert_eq!(assistant[0].resume_note, false, "tour 1 sans compactage resume : aucune note");
        assert_eq!(assistant[1].resume_note, false, "tour hors u32 : ligne ignorée, aucune note");
    }

    #[test]
    fn ledger_v2_parts_par_reference_et_v1_relu() {
        let ligne = Ligne::nouvelle_avec_version("2026-12-29T10:00:00+01:00", 2, Details::Message { role: "user".into(), contenu: ContenuLedger::Parts(vec![PartLedger::text("regarde"), PartLedger::image("abc123.png")]), tour: 1, tentative: Some(1), partiel: None, interrompu: None });
        let json = ecrire_ligne(&ligne);
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(v["v"], 2);
        assert_eq!(v["contenu"][1]["ref"], "abc123.png");
        assert!(!json.contains("base64"));
        let fil = relire_fil(&lire_lignes(&json));
        assert_eq!(fil[0].texte, "regarde");
        assert_eq!(fil[0].images, vec!["abc123.png".to_owned()]);
        // v1 texte seul inchangé
        let v1 = Ligne::nouvelle("2026-12-29T10:00:00+01:00", Details::Message { role: "user".into(), contenu: ContenuLedger::Texte("bonjour".into()), tour: 1, tentative: None, partiel: None, interrompu: None });
        assert_eq!(ecrire_ligne(&v1), "{\"v\":1,\"ts\":\"2026-12-29T10:00:00+01:00\",\"kind\":\"message\",\"role\":\"user\",\"contenu\":\"bonjour\",\"tour\":1}\n");
    }
}
