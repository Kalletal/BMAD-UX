//! bmad-engine — moteur v1 du cockpit BMAStudio (E06, story « conversation live »).
//!
//! Le contrat canonique est cette API publique : les contrats sont des enums typés
//! intra-process, zéro sérialisation entre UI et moteur (AD-1/AD-2). `bmad-ui` spawn le moteur au
//! boot (AUCUN appel réseau au boot — INV-1), transmet des [`EngineCommand`] par un canal
//! `std::sync::mpsc` NON borné et pompe les [`EngineEvent`] chaque frame (idiome `ping.rs`).
//! Le « borné 32 » d'AD-2 est le canal tokio INTERNE du runtime : la backpressure réelle vient du
//! thread pont qui bloque sur `tok_tx.send` quand ce canal plein.
//!
//! Architecture (AD-2) : un thread possède un runtime tokio current-thread ; un thread pont
//! bloque sur le canal std (UI) et relaie dans le runtime par `Handle::block_on` ; les commandes
//! longues (un tour) sont des tâches spawnées — `Annuler` est traité CONCURREMMENT du stream.
//! Annulation réelle (AD-3) : `select!(stream, signal)` — à l'acquit, drop de la réponse (ferme
//! le TCP), partiel écrit au ledger (`message{partiel:true}` + `turn_abort`), `TourAnnule` = l'acquit.
//! Timeouts (AD-3) : connexion = `timeout_s` des Réglages ; puis idle timeout PAR frame remis à
//! zéro à chaque frame ; jamais de timeout total. Zéro retry automatique (INV-1 : un geste = un
//! appel) ; « Réessayer » = [`EngineCommand::Envoyer`] avec `texte: None` — MÊME tour,
//! `tentative`+1, message utilisateur JAMAIS dupliqué au ledger.
//!
//! Vivacité (AD-5/INV-2) : le registre du gestionnaire EST la seule preuve — dot live ⇔ handle
//! ouverte. Le handle naît au premier envoi (`session_start`), meurt sur `Quitter`
//! (`session_end{raison:"app_exit"}` écrit) ou sur la mort du process (→ « non clôturée », S2).
//! L'UI ne devine jamais : `Souscrire` → snapshot [`EngineEvent::Vivacite`], puis transitions.
//!
//! Ledger (AD-4/INV-3) : `_bmad-output/chat/<session-id>.jsonl`, engine SEUL writer, flush par
//! ligne, aucune rotation en P3. Horodatage local via libc `localtime_r` (contrat « ts ISO 8601
//! local »). Usage serveur (AD-6) : `stream_options.include_usage` vérifié au curl réel
//! 2026-12-21 (chunk final `choices:[]` + `usage`) ; mode estimation-seule si absent — jamais de
//! faux usage au ledger.

pub mod gate;
pub mod mcp;
pub mod outils;
pub mod searxng;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use bmad_core::{
    ecrire_ligne, erreur_depuis_payload, fusionner_tool_calls, read_skill, ParseurSse, ChunkFlux, ContenuLedger, ContenuWire, Details, PartLedger, PartWire,
    Frame, Ligne, MessageToolCallWire, MessageWire, RequeteResume, RequeteTour, ToolCallDeltaWire,
    Usage,
};
use bmad_core::mcp::{OutilDecouvert, SelectionMcp, ServeurMcpMiroir};
use bmad_core::outils::{cible_pour_ledger, specs_outils, WHITELIST_SCRIPTS};
use futures_util::StreamExt;

/// Budget de contexte provisoire par tier (AD-6) — sous les 32k que le gate valide ; calibration
/// fin P3 sur ~10 tours réels (le résultat ira dans la config app BMAStudio, jamais ici).
pub const BUDGET_TOKENS: usize = 16_384;

/// Idle timeout PAR frame quand rien ne le surcharge (AD-3 — wording figé « Pas de réponse du
/// serveur depuis 30 s »). Les tests surchargent via [`OptionsMoteur::idle_par_frame`].
pub const IDLE_PAR_FRAME: Duration = Duration::from_secs(30);

/// Borne d'attente de l'acquit au shutdown (AE-2) — ordre de la seconde : l'annulation drop le
/// TCP et acquitte au poll suivant. La borne ne couvre qu'une pathology ; dépassée, `session_end`
/// est écrit quand même — dégradation honnête, jamais de hang de fermeture (le `Drop` de l'app
/// attend l'acquit `fini`).
/// Borne PAR SESSION : appliquée sériellement à chaque session en vol, donc pire cas N × 1 s sur
/// N sessions bloquées — toujours borné, jamais un hang.
const BORNE_ACQUIT_SHUTDOWN: Duration = Duration::from_secs(1);

// --- AD-21 — Compactage du contexte (E11 S1) : défauts moteur + constantes internes ------------------

/// AD-21 — seuil de compactage par défaut : 93,75 % du budget (knob réglable — surface UI en S2).
pub const SEUIL_COMPACTAGE_DEFAUT: f64 = 0.9375;
/// AD-21 — facteur de sécurité initial appliqué à `est_tokens` (bug id 9 : les contextes riches
/// en `tool_calls` sont sous-estimés ×2,5). `est_tokens` elle-même n'est JAMAIS modifiée — c'est
/// la règle appliquée à son résultat qui change (non-goal S1 respecté).
pub const FACTEUR_SECURITE_INITIAL: f64 = 2.5;
/// AD-21 — borne basse de l'auto-calibration sur `usage.prompt` — le facteur n'est JAMAIS < 1.
pub const FACTEUR_BORNE_MIN: f64 = 1.0;
/// AD-21 — borne haute de l'auto-calibration sur `usage.prompt` [1 ; 4].
pub const FACTEUR_BORNE_MAX: f64 = 4.0;
/// AD-21 — plafond interne de longueur du résumé (PAS un knob) : `max_tokens` de l'appel de
/// résumé, modelé sur le coût mesuré (~1 000 tokens en sortie sur le LM Studio local).
pub const PLAFOND_RESUME_TOKENS: usize = 1_024;
/// AD-21 — queue récente conservée VERBATIM par le résumé (nombre de messages, coupe alignée
/// sur des unités d'échange complètes — jamais de coupe au milieu d'un échange `tool_calls`).
pub const QUEUE_VERBATIM_RESUME: usize = 6;

/// AD-21 — instructions FIXES en français de l'appel de résumé (sélection et synthèse par le
/// modèle du tour lui-même — AD-21 point 1, pas un agent tiers).
const INSTRUCTIONS_RESUME: &str = "Tu es un moteur de compression de contexte. Synthétise l'historique ancien ci-dessous en un résumé dense et factuel en français : préserve les décisions, les faits, les chemins, les chiffres et les actions en attente. Ne réponds que par le résumé, sans préambule ni commentaire.";

/// AD-21 — méthode de compactage (knob ; défaut hybride — AD-21 point 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MethodeCompactage {
    /// Délestage seul (idiome existant) — zéro appel modèle pour le compactage.
    DelestageSeul,
    /// Hybride : délestage d'abord, puis résumé de la partie ancienne par le modèle du tour.
    #[default]
    Hybride,
}

// --- Contrat public : commandes UI → moteur, événements moteur → UI --------------------------------

/// Commandes du shell au moteur (canal std NON borné — le borné 32 d'AD-2 est le canal tokio
/// interne ; backpressure réelle par blocage du pont).
#[derive(Debug, Clone)]
pub enum EngineCommand {
    /// Configuration d'inférence effectif (miroir des Réglages : url/clé/timeout_s + les quatre
    /// knobs de compactage AD-21 — E11 S2). Le shell la renvoie au boot et à chaque édition — le
    /// moteur ne lit JAMAIS la config app lui-même. Les knobs (`None` = non réglé → défaut du
    /// contrat via [`knobs_assemblage`]) sont RELUS À CHAQUE assemblage (chaque appel interne de
    /// `tour`) ; url/clé/timeout restent capturés au tour (idiome E06 inchangé).
    Configurer {
        url: String,
        cle: String,
        timeout_s: u64,
        /// E11 S2 (option A V10) — budget de contexte (entier > 0 ; `None` = défaut [`BUDGET_TOKENS`]).
        budget_calibre: Option<usize>,
        /// E11 S2 — seuil de compactage EN POURCENTAGE (50–100 ; `None` = défaut [`SEUIL_COMPACTAGE_DEFAUT`]).
        seuil_compactage_pct: Option<f64>,
        /// E11 S2 — méthode de compactage (`None` = [`MethodeCompactage::Hybride`]).
        methode_compactage: Option<MethodeCompactage>,
        /// E11 S2 — automatisme du compactage (`None` = activé).
        automatisme_compactage: Option<bool>,
    },
    /// Prépare la session du panneau ; le handle et `session_start` ne naissent qu'AU PREMIER
    /// ENVOI (flux UX étape 5) — l'ouverture du panneau ne crée rien (INV-1).
    /// `reprise: Some(<id fichier>)` (S2, contrat « Reprendre ») : le premier envoi CONTINUE le
    /// MÊME fichier ledger — historique chargé des lignes `message`, append au fichier, nouveau
    /// `session_start` à la renaissance du handle (AD-5). Zéro appel réseau avant `Envoyer` (INV-1).
    /// E12 S1 (AD-22 point 3, champ ADDITIF) — `selection_mcp: Some(serveur → outils cochés)` :
    /// OVERRIDE PONCTUEL de la session, vit EN MÉMOIRE (jamais réécrit en config — E12-REQ-04
    /// tient structurellement : aucun chemin de code n'écrit la config depuis un lancement).
    /// `None` = la session suit le défaut miroité. Précédence effective : override > défaut > vide.
    OuvrirSession { session: String, agent: String, modele: String, reprise: Option<String>, selection_mcp: Option<SelectionMcp> },
    /// E12 S1 (AD-22 point 3) — miroir COMPLET de la config MCP app (serveurs + défauts + état
    /// recherche web) : renvoyée par le shell à CHAQUE édition (même discipline d'identité que
    /// `Configurer`). Le moteur ne lit JAMAIS la config lui-même (AD-18/C-2) ; les champs web
    /// existent mais ne déclenchent RIEN en S1 (E13 les consommera). Zéro spawn ici (INV-1).
    ConfigurerMcp {
        serveurs: Vec<ServeurMcpMiroir>,
        recherche_web: bool,
        url_searxng: String,
    },
    /// E12 S1 (AD-22 point 1) — premier affichage de l'onglet MCP : listing du miroir sans spawn
    /// puis sondes bornées (geste autorisé par la lecture E12 de l'INV-1).
    ExplorerServeursMcp,
    /// E12 S1 — re-sonde manuelle d'un serveur (geste : le dot rend le verdict de la dernière
    /// sonde, INV-2). Spawn tracé `spawn{origine:"sonde"}` + clôture `stop{...}`.
    TesterServeurMcp { serveur: String },
    /// E12 S1 — ajout d'un serveur (geste) : miroir + SONDE IMMÉDIATE (spec gelée « test de
    /// connexion immédiat ») ; tous les outils découverts sont cochés par défaut (spec gelé).
    AjouterServeurMcp { nom: String, commande: String },
    /// E12 S1 — retrait d'un serveur (l'UI est DERRIÈRE confirmation explicite — spec gelé) :
    /// le processus vivant est tué (tracé `stop{raison:"retrait"}`), puis le miroir est mis à jour.
    RetirerServeurMcp { serveur: String },
    /// Un tour : assemblage → gate budget → POST SSE. `texte: None` = « Réessayer » le tour en
    /// cours (même `tour`, `tentative`+1, message utilisateur jamais dupliqué — AD-3).
    Envoyer { session: String, texte: Option<String>, parts: Vec<PartEnvoyee> },
    /// Demande d'arrêt ; agit sur le stream (AD-3) ; acquitté par [`EngineEvent::TourAnnule`].
    Annuler { session: String },
    /// E08 S4 (AD-13) — décision explicite sur une sortie destructrice en attente. `approbation`
    /// porte l'id ÉMIS par [`EngineEvent::ApprobationRequise`] : id inconnu ou attente déjà
    /// consumée = no-op honnête (jamais d'exécution fantôme). L'approbation EST le geste
    /// explicite (INV-1) : cette commande ne déclenche JAMAIS un outil par elle-même — elle ne
    /// débloque qu'un appel déjà suspendu par le moteur.
    RepondreApprobation { session: String, approbation: String, decision: bool },
    /// Le moteur émet immédiatement le snapshot complet de vivacité, puis les transitions (AD-5).
    Souscrire,
    /// Shutdown propre : `session_end{raison:"app_exit"}` par session ouverte, puis arrêt (AD-5).
    Quitter,
}

/// Une part d'envoi UI -> moteur (ordre d'insertion conservé).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PartEnvoyee { Texte(String), Image(ImageEnvoyee) }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageEnvoyee { pub octets: Vec<u8>, pub mime: String }
/// Coût budget fixe par image (décision 2026-12-29, avant facteur de sécurité).
pub const COUT_IMAGE_TOKENS: usize = 1024;
const VERSION_LEDGER: u8 = 1;
fn extension_mime(mime: &str) -> Option<&'static str> { match mime { "image/png" => Some("png"), "image/jpeg" => Some("jpg"), "image/webp" => Some("webp"), _ => None } }
pub fn reference_image(octets: &[u8], mime: &str) -> Option<String> {
    let ext = extension_mime(mime)?;
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new(); h.update(octets);
    Some(format!("{:x}.{ext}", h.finalize()))
}
fn encode_base64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in data.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        out.push(T[(b[0] >> 2) as usize] as char);
        out.push(T[(((b[0] & 3) << 4) | (b[1] >> 4)) as usize] as char);
        out.push(if chunk.len() > 1 { T[(((b[1] & 15) << 2) | (b[2] >> 6)) as usize] as char } else { '=' });
        out.push(if chunk.len() > 2 { T[(b[2] & 63) as usize] as char } else { '=' });
    }
    out
}
pub const MAX_IMAGE_OCTETS: usize = 16 * 1024 * 1024;
fn nom_plat_ok(n: &str) -> bool { !n.is_empty() && !n.contains('/') && !n.contains('\\') && !n.contains("..") }
fn mime_sniffe(o: &[u8]) -> Option<&'static str> {
    if o.starts_with(&[0x89, b'P', b'N', b'G']) { Some("image/png") }
    else if o.starts_with(&[0xFF, 0xD8, 0xFF]) { Some("image/jpeg") }
    else if o.len() >= 12 && &o[0..4] == b"RIFF" && &o[8..12] == b"WEBP" { Some("image/webp") }
    else { None }
}
/// Copie les images sous `_bmad-output/chat/<session-id>/<ref>` ; échec = Err (tour non démarré).
pub fn copier_images(racine: &std::path::Path, session_id: &str, parts: &[PartEnvoyee]) -> Result<Vec<PartLedger>, String> {
    if !nom_plat_ok(session_id) { return Err(format!("session_id invalide : {session_id:?}")); }
    let dir = racine.join("_bmad-output").join("chat").join(session_id);
    std::fs::create_dir_all(&dir).map_err(|e| format!("dossier images inaccessible : {e}"))?;
    let mut out = Vec::new();
    let mut ecrites: Vec<std::path::PathBuf> = Vec::new();
    let res = (|| -> Result<Vec<PartLedger>, String> {
        for part in parts {
            match part {
                PartEnvoyee::Texte(t) => out.push(PartLedger::text(t.clone())),
                PartEnvoyee::Image(img) => {
                    if img.octets.len() > MAX_IMAGE_OCTETS { return Err("image trop lourde (16 Mo max)".to_owned()); }
                    let Some(sniff) = mime_sniffe(&img.octets) else { return Err("octets image non reconnus (PNG/JPEG/WebP)".to_owned()); };
                    if sniff != img.mime { return Err(format!("MIME déclaré {} ≠ octets sniffés {sniff}", img.mime)); }
                    let Some(r) = reference_image(&img.octets, &img.mime) else { return Err(format!("format image non supporté : {}", img.mime)); };
                    if !nom_plat_ok(&r) { return Err("référence image invalide".to_owned()); }
                    let dest = dir.join(&r);
                    std::fs::write(&dest, &img.octets).map_err(|e| format!("copie image impossible : {e}"))?;
                    ecrites.push(dest);
                    out.push(PartLedger::image(r));
                }
            }
        }
        Ok(out)
    })();
    if res.is_err() { for f in &ecrites { let _ = std::fs::remove_file(f); } }
    res
}
/// Cause d'échec typée d'un tour — famille `CasEchec` de `ping.rs` étendue par le moteur
/// (+`ErreurFlux`, +`CoupeInattendue`) ; le code est citable au ledger et à l'écran.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CauseEchec {
    /// Connexion refusée / URL invalide / erreur non-timeout : le serveur ne répond pas.
    ServeurEteint,
    /// Rien ne répond dans les bornes (connexion `timeout_s` ou idle 30 s par frame).
    Timeout,
    /// Réponse HTTP hors 200 avant streaming — le code est citable.
    Http(u16),
    /// Frame `data:{"error":…}` en milieu de flux (AD-3) — code + message du serveur.
    ErreurFlux { code: String, message: String },
    /// Connexion coupée en pleine réponse (corps tronqué, EOF sans `data: [DONE]`).
    CoupeInattendue,
}

impl CauseEchec {
    /// Code citable au ledger (`turn_error.cause`).
    pub fn code(&self) -> String {
        match self {
            CauseEchec::ServeurEteint => "serveur_eteint".to_owned(),
            CauseEchec::Timeout => "timeout".to_owned(),
            CauseEchec::Http(code) => format!("http_{code}"),
            CauseEchec::ErreurFlux { code, .. } => format!("flux_{code}"),
            CauseEchec::CoupeInattendue => "coupe_inattendue".to_owned(),
        }
    }
}

/// Événements du moteur au shell (pompage chaque frame — idiom `ping.rs` ; le wake thread de
/// l'app armme le repaint à la réception).
#[derive(Debug, Clone)]
pub enum EngineEvent {
    /// Premier envoi d'une session : le handle est né (`session_start` écrit au ledger).
    SessionCreee { session: String, id: String, agent: String },
    /// Tour lancé : état « trois points en attente du 1er token » (E06-REQ-02).
    TourDemarre { session: String, tour: u32 },
    /// Fragment de texte visible (coalescence naturelle au rythme des frames).
    Delta { session: String, texte: String },
    /// Fin de tour saine — `usage` serveur si le chunk final le portait (AD-6), sinon estimation.
    TourFini {
        session: String,
        tour: u32,
        usage: Option<Usage>,
        tokens_est: usize,
        ttft_ms: u64,
        tok_s: Option<f64>,
    },
    /// Acquit d'annulation : texte partiel conservé (règle d'or E06 — ne disparaît jamais).
    TourAnnule { session: String, partiel: String },
    /// Échec de tour : cause typée + texte partiel déjà conservé dans la bulle (règle d'or).
    TourErreur { session: String, tour: u32, cause: CauseEchec },
    /// Vivacité — SEULE source de vérité INV-2 : ids (clés de panneau) des sessions ouvertes.
    Vivacite { sessions: Vec<String> },
    /// E08 S3 (AD-14, additif) — un appel d'outil soumis au dispatch (avant exécution). En P4
    /// `chat::appliquer` l'ignore (V6 [ADOPTED] : la preuve reste le watch — testé).
    /// E12 S1 (AD-22 point 4, champs ADDITIFS) — `externe`/`source` : l'appel porte un outil MCP
    /// (`<serveur>__<outil>`) d'un serveur configuré ; `source` = `<serveur>/<outil>` citable.
    OutilAppele { session: String, tour: u32, appel: u32, nom: String, cible: String, externe: Option<bool>, source: Option<String> },
    /// E08 S3 (AD-14, additif) — résultat/refus d'un appel d'outil. `statut` : `ok` /
    /// `refus_garde_fou` / `refus_utilisateur` / `erreur` / `timeout` ; `extrait` borné, une ligne.
    /// E12 S1 (AD-22 point 4, champs ADDITIFS) — `externe`/`source` sur tout résultat externe.
    OutilTermine { session: String, tour: u32, appel: u32, nom: String, statut: String, extrait: String, externe: Option<bool>, source: Option<String> },
    /// E12 S1 (AD-22 point 1, ADDITIF AD-14) — état POUSSÉ d'un serveur MCP à CHAQUE changement
    /// (idiome push `Vivacite` : zéro polling, zéro état deviné — INV-2). Rendu des cartes (spec
    /// gelé) : dot = verdict de la dernière sonde ; pill = état réel du processus. `chat::appliquer`
    /// et consommateurs existants ignorent ce variant (garde `_ => {}`, AD-14).
    ServeurMcpEtat { serveur: String, etat: crate::mcp::EtatServeurMcp },
    /// E12 S2 (décision Q1 — option A, ADDITIF AD-14) — canal d'INVENTAIRE : poussé APRÈS chaque
    /// sonde réussie des gestes Ajouter/Tester/Explorer, payload = le cache rafraîchi
    /// (`cocher_tout` déjà fait côté moteur pour le geste d'ajout). L'UI (seul writer de la config,
    /// AD-18/C-2) écrit ce cache en config et coche tous les noms si l'ajout est en attente ;
    /// consommateurs existants indifférents par construction (garde `_ => {}`).
    ServeurMcpOutils { serveur: String, outils: Vec<OutilDecouvert> },
    /// E08 S4 (AD-13/AD-14) — sortie destructrice en attente d'approbation explicite : le tour
    /// est SUSPENDU (handle + `verrou_tour` tenus, annulable à tout instant, SANS minuteur).
    /// `approbation` = id à rejouer tel quel dans [`EngineCommand::RepondreApprobation`] ;
    /// `nom`/`cible`/`resume` sont rendus VERBATIM par l'UI (INV-2 — jamais reformulés) ; `resume`
    /// vient des arguments du modèle (décision B) ou d'une synthèse honnête par kind côté moteur.
    ApprobationRequise {
        session: String,
        tour: u32,
        appel: u32,
        approbation: String,
        nom: String,
        cible: String,
        resume: String,
    },
    /// E11 S2 (AD-21/V10, additif) — compactage EFFECTIF du contexte envoyé, émis AU MÊME point
    /// que l'écriture de la ligne `compactage` au ledger : payload VERBATIM (INV-2 — l'affichage
    /// repose uniquement sur cet événement typé, jamais sur une baisse de compteur). `methode` :
    /// `delestage_seul` / `resume`. Les comptes vivent au ledger seulement.
    Compactage { session: String, tour: u32, methode: String },
}

/// Borne d'appels d'outils par tour utilisateur (AD-10 — valeur PROPOSÉE, tous appels internes
/// et refus compris ; recalibrage en fin de pilote). Surcharge de test : [`OptionsMoteur`].
pub const BORNE_APPELS_OUTILS_PAR_TOUR: u32 = 16;

/// Options de test/dev — les bornes contractuelles tiennent par défaut.
#[derive(Debug, Clone, Default)]
pub struct OptionsMoteur {
    /// Surcharge de l'idle timeout par frame (AD-3) ; `None` = [`IDLE_PAR_FRAME`] (30 s).
    pub idle_par_frame: Option<Duration>,
    /// Surcharge de la borne d'appels d'outils par tour (AD-10) ; `None` =
    /// [`BORNE_APPELS_OUTILS_PAR_TOUR`] (16).
    pub borne_appels_outils: Option<u32>,
    /// Surcharge du timeout PAR exécution de script (AD-12) ; `None` = 120 s.
    pub timeout_script: Option<Duration>,
    /// Surcharge de la whitelist de scripts (tests : scripts factices sous racine temp) ; `None`
    /// = [`WHITELIST_SCRIPTS`] (liste statique auditable en revue, AD-12).
    pub whitelist_scripts: Option<Vec<String>>,
    /// Surcharge du budget de contexte (AD-6/AD-20) ; `None` = [`BUDGET_TOKENS`] (16 384).
    pub budget_tokens: Option<usize>,
    /// Surcharge AD-21 du seuil de compactage (fraction du budget) ; `None` =
    /// [`SEUIL_COMPACTAGE_DEFAUT`] (0.9375).
    pub seuil_compactage: Option<f64>,
    /// Surcharge AD-21 de la méthode de compactage ; `None` = [`MethodeCompactage::Hybride`].
    pub methode_compactage: Option<MethodeCompactage>,
    /// Surcharge AD-21 de l'automatisme (résumé à chaque appel interne au-delà du seuil) ;
    /// `None` = true. Désactivé : délestage seul, zéro appel modèle pour le compactage.
    pub automatisme_compactage: Option<bool>,
    /// Surcharge AD-21 du facteur de sécurité initial ; `None` =
    /// [`FACTEUR_SECURITE_INITIAL`] (×2.5, borné [1 ; 4]).
    pub facteur_initial: Option<f64>,
    /// Surcharge du script FIXÉ de `update_state` médiatisé (E08 S4, AD-13) ; `None` =
    /// [`crate::outils::SCRIPT_TICKETS_PY_DEFAUT`] (`_bmad/method/scripts/tickets.py`). Les
    /// tests surchargent avec un script factice sous racine temp ; le modèle ne choisit jamais
    /// le script ni le chemin (argv fixé par le moteur).
    pub script_tickets_py: Option<String>,
    /// Surcharge E12 S1 de la borne de SONDE MCP (AD-22 point 1) ; `None` = 30 s.
    pub borne_sonde_mcp: Option<Duration>,
    /// Surcharge E12 S1 de la borne PAR APPEL MCP (AD-22 point 2) ; `None` = 120 s.
    pub borne_appel_mcp: Option<Duration>,
    /// Surcharge E12 S1 de la borne d'arrêt SIGTERM avant repli SIGKILL ; `None` = 2 s.
    pub borne_arret_mcp: Option<Duration>,
}

/// Les deux canaux du moteur + l'acquit de fin de thread (shutdown vérifiable : `fini` ne se
/// déclenche qu'APRÈS les `session_end` écrits — l'acceptation E06-REQ-02 est observable).
pub struct Moteur {
    pub commandes: mpsc::Sender<EngineCommand>,
    pub evenements: mpsc::Receiver<EngineEvent>,
    pub fini: mpsc::Receiver<()>,
}

/// Spawn le moteur avec les bornes contractuelles (AD-2/AD-3). AUCUN appel réseau au spawn (INV-1).
pub fn demarrer(racine: PathBuf) -> Moteur {
    demarrer_options(racine, OptionsMoteur::default())
}

/// Spawn le moteur avec options (tests : idle par frame surchargé).
pub fn demarrer_options(racine: PathBuf, options: OptionsMoteur) -> Moteur {
    let (cmd_tx, cmd_rx) = mpsc::channel::<EngineCommand>();
    let (evt_tx, evt_rx) = mpsc::channel::<EngineEvent>();
    let (fini_tx, fini_rx) = mpsc::channel();

    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("runtime tokio current-thread du moteur");
    let handle = runtime.handle().clone();

    // Canal interne du runtime (borné 32 — AD-2) : le thread pont relaie dedans.
    let (tok_tx, tok_rx) = tokio::sync::mpsc::channel::<EngineCommand>(32);

    // Thread pont : bloque sur le canal std (UI) et pousse dans le runtime. `Handle::block_on`
    // hors contexte de runtime est le mécanisme officiel ; sender mort = runtime mort, le pont se tait.
    std::thread::spawn(move || {
        for commande in cmd_rx {
            if handle.block_on(tok_tx.send(commande)).is_err() {
                break;
            }
        }
    });

    // Thread moteur : Possède le runtime ; la boucle de commandes tourne jusqu'à `Quitter`.
    std::thread::spawn(move || {
        let registre = Arc::new(Registre::nouveau(racine));
        runtime.block_on(boucle_commandes(registre, evt_tx, tok_rx, options));
        // Runtime droppé ici : plus aucune tâche, plus de socket. L'acquit ne précède JAMAIS les
        // `session_end` écrits par `shutdown` (acceptation E06-REQ-02, vérifiable par `cat`).
        let _ = fini_tx.send(());
    });

    Moteur { commandes: cmd_tx, evenements: evt_rx, fini: fini_rx }
}

// --- État interne -----------------------------------------------------------------------------------

#[derive(Clone)]
struct Config {
    url: String,
    cle: String,
    timeout_s: u64,
    /// E11 S2 — knobs de compactage portés par `Configurer` (`None` = non réglé → défauts AD-21).
    budget_calibre: Option<usize>,
    seuil_compactage_pct: Option<f64>,
    methode_compactage: Option<MethodeCompactage>,
    automatisme_compactage: Option<bool>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            url: String::new(),
            cle: String::new(),
            timeout_s: 30,
            budget_calibre: None,
            seuil_compactage_pct: None,
            methode_compactage: None,
            automatisme_compactage: None,
        }
    }
}

/// E11 S2 (AD-21) — knobs EFFECTIFS d'un assemblage : précédence surcharges de TEST
/// (`OptionsMoteur`) > config app (`Configurer`) > défauts du contrat AD-21. Seuil %/100 validé
/// dans (0 ; 1] sinon défaut (jamais saturé à 0 ni au-dessus du budget) ; budget ≥ 1 sinon défaut.
/// PUR et testé — `tour()` le relit À CHAQUE itération de sa boucle interne (chaque assemblage).
pub(crate) fn knobs_assemblage(config: &Config, options: &OptionsMoteur) -> (usize, f64, MethodeCompactage, bool) {
    let budget = options.budget_tokens.or(config.budget_calibre).filter(|b| *b >= 1).unwrap_or(BUDGET_TOKENS);
    let seuil_brut = options.seuil_compactage.or(config.seuil_compactage_pct.map(|p| p / 100.0));
    let seuil_pct = match seuil_brut {
        Some(s) if s > 0.0 && s <= 1.0 => s,
        _ => SEUIL_COMPACTAGE_DEFAUT,
    };
    let methode = options.methode_compactage.or(config.methode_compactage).unwrap_or_default();
    let automatisme = options.automatisme_compactage.or(config.automatisme_compactage).unwrap_or(true);
    (budget, seuil_pct, methode, automatisme)
}

/// Une session ouverte : le handle AD-5. Naît au premier envoi, meurt sur `Quitter`.
/// (crate-visible : le point d'exécution d'outils porte le contexte d'approbation S4.)
pub(crate) struct Session {
    /// Id ledger `<YYYYMMDD-HHMMSS>-<4hex>` — porté au `SessionCreee` à la naissance ; vivant
    /// depuis S2 : c'est la clé de la reprise (« Reprendre » continue le MÊME fichier, contrat Q1).
    id: String,
    agent: String,
    modele: String,
    /// Fil de la session (system prompt EXCLU — il est assemblé à chaque tour).
    historique: Mutex<Vec<MessageWire>>,
    tour: Mutex<u32>,
    tentative: Mutex<u32>,
    /// E08 S3 (AD-14) — compteur d'appels d'outils du tour EN COURS : `appel` croît dans le tour
    /// À TRAVERS les tentatives (« Réessayer » ne le remet pas à zéro) ; remis à zéro au premier
    /// message utilisateur d'un NOUVEAU tour (`preparer_envoi`).
    compteur_appels: Mutex<u32>,
    /// Émetteur d'annulation du tour courant (AD-15/E08-REQ-22) — watch FRAIS par tour, créé au
    /// traitement de `Envoyer` AVANT le premier poll possible de la tâche (EC-1 ne peut plus
    /// l'écraser) ; `Annuler`/`shutdown`/relâchement le posent. `None` = aucun tour en vol →
    /// no-op honnête (VF-8). Le prologue `send(false)` a disparu : plus aucun signal résiduel
    /// ne peut subsister entre deux tours. Le tuple porte la GÉNÉRATION du tour : un émetteur
    /// remplacé par un tour successeur (second `Envoyer` en vol) ne doit ni fermer son canal
    /// comme une annulation, ni être effacé par la garde du tour remplacé (revue quick E08 S1).
    annulation_tour: Mutex<Option<(u64, tokio::sync::watch::Sender<bool>)>>,
    /// Génération croissante des émetteurs d'annulation posés sur la session (un par tour).
    generation_annulation: AtomicU64,
    /// Relâchement honnête (E5 — décision Gilles Q1a 2026-12-22) : le handle a été remplacé
    /// par une reprise sur un AUTRE fichier. Désormais ce handle n'émet PLUS AUCUN événement
    /// UI (garde de contamination du chat relu) ; son ledger, lui, continue de tout tracer
    /// (règle d'or : partiel + acquits écrits).
    relache: AtomicBool,
    /// Verrou par session détenu par la tâche `tour` du début (après le garde `relache`, avant
    /// tout I/O) à la fin — tous les chemins terminaux couverts par RAII (AE-2). `shutdown`
    /// fait `try_lock` : échec = tour en vol CERTAIN (verrou pris avant tout réseau ⇒ verrou
    /// libre ⇒ aucun token reçu ⇒ rien à écrire).
    verrou_tour: tokio::sync::Mutex<()>,
    /// Marqueur d'arrêt app (AE-2) — posé par `shutdown` AVANT l'annulation ; `acquitter_annulation`
    /// écrit alors le marqueur `interrompu:"app_exit"` au lieu de `"user"` (marqueur typé, BUG-02).
    arret_app: AtomicBool,
    /// E12 S1 (AD-22 point 3) — OVERRIDE PONCTUEL de sélection MCP de la session (champ additif
    /// `OuvrirSession.selection_mcp`) : vit EN MÉMOIRE SEULEMENT — aucun chemin n'écrit la config
    /// depuis un lancement (E12-REQ-04 structurel). `None` = la session suit le défaut miroité.
    selection_mcp: Option<SelectionMcp>,
    /// E08 S4 (AD-13) — attente d'approbation destructrice : `(id émis, émetteur de décision)`.
    /// UN SEUL slot (borne AD-10 : la boucle suspend un appel à la fois) ; l'arm
    /// [`EngineCommand::RepondreApprobation`] compare l'id et envoie la décision ; id inconnu /
    /// attente déjà consumée = no-op honnête. Posé par le point d'exécution pendant la
    /// suspension, effacé dès la décision ou l'annulation (garde d'id).
    approbation: Mutex<Option<(String, tokio::sync::oneshot::Sender<bool>)>>,
    ledger: Mutex<LedgerWriter>,
}

/// Session préparée par `OuvrirSession` mais pas encore envoyée : rien sur le disque, rien au
/// registre des handles (INV-1 : l'ouverture ne crée pas de session).
struct AttenteSession {
    agent: String,
    modele: String,
    /// Id du fichier ledger à reprendre (S2 « Reprendre ») — `None` = session neuve.
    reprise: Option<String>,
    /// Texte en attente d'un premier `Envoyer` échoué avant création du handle (AD-17/AE-3) :
    /// « Réessayer » (`texte: None`) le rejoue — la session n'est jamais morte à vie après
    /// `ledger_inaccessible`.
    texte_en_attente: Option<String>,
    /// E12 S1 — override ponctuel de sélection MCP porté par `OuvrirSession` (mémoire seule).
    selection_mcp: Option<SelectionMcp>,
}

struct Registre {
    racine: PathBuf,
    config: Mutex<Config>,
    sessions: Mutex<HashMap<String, Arc<Session>>>,
    attente: Mutex<HashMap<String, AttenteSession>>,
    compteur: AtomicU32,
    /// E12 S1 (AD-22) — le registre des serveurs MCP : miroir de la config app (miroité par
    /// `ConfigurerMcp`, JAMAIS lue depuis un lancement — AD-18/C-2), clients vivants, compte de
    /// références par session, writer `_bmad-output/mcp/serveurs.jsonl`.
    mcp: Arc<mcp::RegistreMcp>,
}

impl Registre {
    fn nouveau(racine: PathBuf) -> Self {
        let mcp = Arc::new(mcp::RegistreMcp::nouveau(racine.clone()));
        Self { racine, config: Mutex::default(), sessions: Mutex::default(), attente: Mutex::default(), compteur: AtomicU32::new(0), mcp }
    }

    fn vivacite(&self) -> Vec<String> {
        self.sessions.lock().map(|s| s.keys().cloned().collect()).unwrap_or_default()
    }
}

/// Writer ledger AD-4 : append-only, flush par ligne, engine seul writer. Une ligne non écrite
/// est loguée (l'app continue — jamais de panic sur un chemin disque hostile).
struct LedgerWriter {
    fichier: std::fs::File,
}

impl LedgerWriter {
    fn ouvrir(chemin: PathBuf) -> std::io::Result<Self> {
        if let Some(parent) = chemin.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let fichier = std::fs::OpenOptions::new().create(true).append(true).open(chemin)?;
        Ok(Self { fichier })
    }

    fn ecrire(&mut self, ts: String, details: Details) { self.ecrire_v(ts, VERSION_LEDGER, details); }
    fn ecrire_v(&mut self, ts: String, v: u8, details: Details) {
        let ligne = ecrire_ligne(&Ligne::nouvelle_avec_version(ts, v, details));
        if ligne.is_empty() {
            return;
        }
        use std::io::Write;
        if let Err(e) = self.fichier.write_all(ligne.as_bytes()).and_then(|_| self.fichier.flush()) {
            eprintln!("ledger : écriture impossible ({e}) — la session continue sans cette ligne.");
        }
    }
}

// --- Horodatage local (contrat AD-4 « ts ISO 8601 local ») ------------------------------------------

/// `(ts_iso, part_id)` à l'instant présent en heure LOCALE : `ts` au format ISO 8601 avec décalage,
/// `part_id` au format `<YYYYMMDD-HHMMSS>` pour le session-id lisible. libc `localtime_r` — même
/// précédent que bmad-ui (barre de statut), zéro crate de date.
fn maintenant_local() -> (String, String) {
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0) as i64;
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    let ok = unsafe { libc::localtime_r(&secs, &mut tm) };
    if ok.is_null() {
        return ("-".to_owned(), "-".to_owned());
    }
    let annee = tm.tm_year + 1900;
    let jour = format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}",
        annee,
        tm.tm_mon + 1,
        tm.tm_mday,
        tm.tm_hour,
        tm.tm_min,
        tm.tm_sec
    );
    let brut = format!(
        "{:04}{:02}{:02}-{:02}{:02}{:02}",
        annee,
        tm.tm_mon + 1,
        tm.tm_mday,
        tm.tm_hour,
        tm.tm_min,
        tm.tm_sec
    );
    // Décalage local : tm_gmtoff (glibc) en secondes → ±HH:MM ISO 8601.
    let gm = tm.tm_gmtoff;
    let signe = if gm < 0 { '-' } else { '+' };
    let abs = gm.abs();
    let ts = format!("{jour}{signe}{:02}:{:02}", abs / 3600, (abs % 3600) / 60);
    (ts, brut)
}

/// Session-id lisible `<YYYYMMDD-HHMMSS>-<4hex>` (AD-4 — zéro dep uuid : horloge locale + compteur
/// de process mélangés, unique au sein du process).
fn nouveau_session_id(registre: &Registre) -> String {
    let (_, brut) = maintenant_local();
    let melange = (std::process::id() as u32)
        .wrapping_mul(2_654_435_761)
        ^ registre.compteur.fetch_add(1, Ordering::Relaxed).wrapping_mul(40_503);
    format!("{brut}-{:04x}", melange % 0x10000)
}

// --- Boucle de commandes ----------------------------------------------------------------------------

async fn boucle_commandes(
    registre: Arc<Registre>,
    evt_tx: mpsc::Sender<EngineEvent>,
    mut cmd_rx: tokio::sync::mpsc::Receiver<EngineCommand>,
    options: OptionsMoteur,
) {
    while let Some(commande) = cmd_rx.recv().await {
        match commande {
            EngineCommand::Configurer { url, cle, timeout_s, budget_calibre, seuil_compactage_pct, methode_compactage, automatisme_compactage } => {
                *registre.config.lock().unwrap_or_else(|e| e.into_inner()) = Config {
                    url,
                    cle,
                    timeout_s,
                    budget_calibre,
                    seuil_compactage_pct,
                    methode_compactage,
                    automatisme_compactage,
                };
            }
            EngineCommand::Souscrire => {
                publier(&evt_tx, EngineEvent::Vivacite { sessions: registre.vivacite() });
            }
            EngineCommand::OuvrirSession { session, agent, modele, reprise, selection_mcp } => {
                // E5 (Q1a) — le clic « Reprendre » EST le geste : si un AUTRE handle vit pour
                // la même clé, le relâcher MAINTENANT (annulation du tour en vol +
                // `session_end{raison:"user"}` honnête + garde `relache`) plutôt que d'attendre
                // le premier envoi — sinon ses Delta (même clé pilote) contamineraient le chat
                // relu qui vient de s'afficher à l'écran. Zéro appel modèle (INV-1 tient :
                // rien ne naît, rien ne se ré-attache avant `Envoyer`).
                if let Some(reprise) = &reprise {
                    let ancien = {
                        let sessions = registre.sessions.lock().unwrap_or_else(|e| e.into_inner());
                        sessions.get(&session).filter(|s| s.id != *reprise).map(|s| Arc::clone(s))
                    };
                    if let Some(ancien) = ancien {
                        relacher_ancien(&ancien);
                        registre.sessions.lock().unwrap_or_else(|e| e.into_inner()).remove(&session);
                        // E12 S1 — la session relâchée relâche SES références MCP (processus
                        // sans plus aucune session référenceuse → arrêt `session_release` tracé).
                        let bornes = mcp::McpBornes::depuis(&options);
                        registre.mcp.relacher_session(&session, &bornes).await;
                        publier(&evt_tx, EngineEvent::Vivacite { sessions: registre.vivacite() });
                    }
                }
                registre
                    .attente
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .insert(session, AttenteSession { agent, modele, reprise, texte_en_attente: None, selection_mcp });
            }
            // --- E12 S1 (AD-22) — commandes MCP : miroir + gestes de cycle de vie -------------------------------
            // Zéro spawn au boot (INV-1) : `ConfigurerMcp` ne fait que MIROITER la config (le
            // redémarrage relit, rien ne naît) ; seuls les gestes explicites (ajout/test/Explorer)
            // sondent, et le premier appel d'un tour spawne paresseusement.
            EngineCommand::ConfigurerMcp { serveurs, recherche_web, url_searxng } => {
                let disparus = registre.mcp.configurer(
                    serveurs,
                    mcp::EtatRechercheWeb { actif: recherche_web, url_searxng },
                );
                pousser_etats_mcp(&registre, &evt_tx);
                // Un serveur qui disparaît du miroir avec un processus vivant est arrêté (tracé)
                // — en TÂCHE SÉPARÉE : un serveur qui ignore SIGTERM ne doit JAMAIS geler la
                // boucle de commandes (`Annuler`/`Envoyer`/`Quitter` restent responsives).
                if !disparus.is_empty() {
                    let registre = Arc::clone(&registre);
                    let evt_tx = evt_tx.clone();
                    let bornes = mcp::McpBornes::depuis(&options);
                    tokio::spawn(async move {
                        for nom in &disparus {
                            registre.mcp.arreter(nom, "retrait", &bornes).await;
                        }
                        pousser_etats_mcp(&registre, &evt_tx);
                    });
                }
            }
            EngineCommand::ExplorerServeursMcp => {
                // Premier affichage de l'onglet : listing du miroir SANS spawn puis sondes bornées
                // (geste autorisé — lecture E12 de l'INV-1). Chaque sonde trace spawn + stop.
                // Les sondes courent en TÂCHE SÉPARÉE (un serveur hang ne gèle pas la boucle de
                // commandes) et chaque serveur pousse `SondeEnCours` AVANT sa sonde (INV-2 —
                // l'UI rend l'accent pulsé sans polling ni état deviné).
                pousser_etats_mcp(&registre, &evt_tx);
                let noms: Vec<String> = registre.mcp.miroir().into_iter().map(|s| s.nom).collect();
                if !noms.is_empty() {
                    let registre = Arc::clone(&registre);
                    let evt_tx = evt_tx.clone();
                    let bornes = mcp::McpBornes::depuis(&options);
                    tokio::spawn(async move {
                        for nom in noms {
                            registre.mcp.verdict_en_cours(&nom);
                            pousser_etats_mcp(&registre, &evt_tx);
                            // Q1 — inventaire poussé après la sonde réussie (cache rafraîchi),
                            // AVANT l'état : l'UI reçoit le cache et le verdict dans le MÊME drain.
                            if let Ok(decouverts) = registre.mcp.sonder(&nom, &bornes).await {
                                publier(&evt_tx, EngineEvent::ServeurMcpOutils { serveur: nom.clone(), outils: decouverts });
                            }
                            pousser_etats_mcp(&registre, &evt_tx);
                        }
                    });
                }
            }
            EngineCommand::TesterServeurMcp { serveur } => {
                // Re-sonde manuelle (geste) : le dot rendra le verdict de CETTE sonde (INV-2).
                // La sonde coure en TÂCHE SÉPARÉE — un serveur hang ne gèle pas la boucle.
                registre.mcp.verdict_en_cours(&serveur);
                pousser_etats_mcp(&registre, &evt_tx);
                let registre = Arc::clone(&registre);
                let evt_tx = evt_tx.clone();
                let bornes = mcp::McpBornes::depuis(&options);
                tokio::spawn(async move {
                    // Q1 — inventaire poussé après la sonde réussie (même point que le push d'état).
                    if let Ok(decouverts) = registre.mcp.sonder(&serveur, &bornes).await {
                        publier(&evt_tx, EngineEvent::ServeurMcpOutils { serveur: serveur.clone(), outils: decouverts });
                    }
                    pousser_etats_mcp(&registre, &evt_tx);
                });
            }
            EngineCommand::AjouterServeurMcp { nom, commande } => {
                // Ajout = geste : miroir + sonde IMMÉDIATE (spec gelée) ; tous les outils
                // découverts sont cochés par défaut (spec gelé). Zéro spawn hors de ce geste.
                // La sonde coure en TÂCHE SÉPARÉE — un serveur hang ne gèle pas la boucle.
                registre.mcp.ajouter(&nom, &commande);
                registre.mcp.verdict_en_cours(&nom);
                pousser_etats_mcp(&registre, &evt_tx);
                let registre = Arc::clone(&registre);
                let evt_tx = evt_tx.clone();
                let bornes = mcp::McpBornes::depuis(&options);
                tokio::spawn(async move {
                    if let Ok(decouverts) = registre.mcp.sonder(&nom, &bornes).await {
                        registre.mcp.cocher_tout(&nom, &decouverts);
                        // Q1 — inventaire poussé APRÈS `cocher_tout` (même point que le push
                        // `Connecte` déjà testé S1) : l'UI reçoit l'état ET l'inventaire dans le
                        // même drain de frame, cache inclus avant le verdict terminal.
                        publier(&evt_tx, EngineEvent::ServeurMcpOutils { serveur: nom.clone(), outils: decouverts });
                    }
                    pousser_etats_mcp(&registre, &evt_tx);
                });
            }
            EngineCommand::RetirerServeurMcp { serveur } => {
                // Retrait derrière confirmation explicite (UI) : le processus vivant est tué
                // (tracé `stop{raison:"retrait"}`), puis le miroir est mis à jour. La config
                // elle-même est réécrite par l'UI (elle la POSSÈDE — AD-18/C-2). L'arrêt coure
                // en TÂCHE SÉPARÉE — un serveur qui ignore SIGTERM ne gèle pas la boucle.
                let registre = Arc::clone(&registre);
                let evt_tx = evt_tx.clone();
                let bornes = mcp::McpBornes::depuis(&options);
                tokio::spawn(async move {
                    registre.mcp.arreter(&serveur, "retrait", &bornes).await;
                    registre.mcp.retirer(&serveur);
                    pousser_etats_mcp(&registre, &evt_tx);
                });
            }
            EngineCommand::Envoyer { session, texte, parts } => {
                let bornes = mcp::McpBornes::depuis(&options);
                let Some(state) = preparer_envoi(&registre, &session, texte, parts, &evt_tx, &bornes).await else { continue };
                let config = registre.config.lock().unwrap_or_else(|e| e.into_inner()).clone();
                // AD-15 — watch FRAIS par tour : créé ici, synchronement, avant le premier poll
                // possible de la tâche — un `Annuler` drainé avant ce poll ne peut plus être
                // écrasé (EC-1 réglé par construction). La génération identifie l'émetteur :
                // un tour successeur remplace le précédent sans que sa garde (ni son canal
                // fermé) ne puisse lui nuire.
                let generation = state.generation_annulation.fetch_add(1, Ordering::Relaxed) + 1;
                let (annulation_tx, annulation_rx) = tokio::sync::watch::channel(false);
                *state.annulation_tour.lock().unwrap_or_else(|e| e.into_inner()) = Some((generation, annulation_tx));
                tokio::spawn(tour(state, session, config, registre.clone(), registre.racine.clone(), evt_tx.clone(), options.clone(), annulation_rx, generation));
            }
            EngineCommand::Annuler { session } => {
                // AD-15/VF-8 — pose l'émetteur du tour courant : pas de tour = pas d'émetteur =
                // no-op honnête, jamais d'acquit fantôme.
                if let Some(s) = registre.sessions.lock().unwrap_or_else(|e| e.into_inner()).get(&session) {
                    if let Some((_, tx)) = s.annulation_tour.lock().unwrap_or_else(|e| e.into_inner()).clone() {
                        let _ = tx.send(true); // le tour en vol le voit en select! (AD-3).
                    }
                }
            }
            EngineCommand::RepondreApprobation { session, approbation, decision } => {
                // E08 S4 (AD-13/INV-1) — décision explicite sur l'attente pendante : l'id porté
                // par la commande doit matcher l'id ÉMIS par `ApprobationRequise`. Id inconnu,
                // session inconnue ou attente déjà consumée = no-op honnête — JAMAIS d'exécution
                // fantôme (la décision ne peut pas courir derrière un geste périmé).
                if let Some(s) = registre.sessions.lock().unwrap_or_else(|e| e.into_inner()).get(&session) {
                    let mut attente = s.approbation.lock().unwrap_or_else(|e| e.into_inner());
                    if attente.as_ref().is_some_and(|(id, _)| *id == approbation) {
                        if let Some((_, tx)) = attente.take() {
                            let _ = tx.send(decision); // la suspension en select! la voit.
                        }
                    }
                }
            }
            EngineCommand::Quitter => {
                let bornes = mcp::McpBornes::depuis(&options);
                shutdown(&registre, &evt_tx, &bornes).await;
                break;
            }
        }
    }
}

/// `Quitter` → pour CHAQUE session ouverte : si un tour est en vol (verrou détenu), poser le
/// marqueur d'arrêt app + l'annulation et ATTENDRE borné l'acquit (`acquitter_annulation` écrit
/// alors `message{partiel:true,interrompu:"app_exit"}` + `turn_abort`), puis
/// `session_end{raison:"app_exit"}` (AVANT l'arrêt — acceptation E06-REQ-02 ; ordre ledger
/// garanti partiel → turn_abort → session_end sans coordination manuelle, AE-2), puis snapshot de
/// vivacité vide : plus de handle, plus de live (AD-5).
///
/// Verrou LIBRE (EDGE-1) : tour pas en vol ou pas encore pollé — aucun token reçu, rien à écrire,
/// pas d'attente. Borne ([`BORNE_ACQUIT_SHUTDOWN`]) dépassée (pathology : le serveur ne répond
/// plus à l'annulation) : `session_end` quand même — la fermeture reste bornée, jamais de hang.
async fn shutdown(registre: &Registre, evt_tx: &mpsc::Sender<EngineEvent>, bornes: &mcp::McpBornes) {
    let sessions: Vec<Arc<Session>> = registre
        .sessions
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .drain()
        .map(|(_, s)| s)
        .collect();
    for s in &sessions {
        match s.verrou_tour.try_lock() {
            Ok(_libre) => {
                // Verrou libre : aucun tour en vol (ou pas encore pollé — EDGE-1) : aucun token
                // reçu, rien à écrire, aucune attente. Le garde est lâché immédiatement.
            }
            Err(_tenu) => {
                // Tour en vol : marqueur d'arrêt app POSÉ AVANT l'annulation pour que
                // `acquitter_annulation` écrive le marqueur typé "app_exit" (BUG-02) ; puis
                // annulation — le `select!` biased du tour la voit au poll suivant (AD-3).
                s.arret_app.store(true, Ordering::Relaxed);
                if let Some((_, tx)) = s.annulation_tour.lock().unwrap_or_else(|e| e.into_inner()).clone() {
                    let _ = tx.send(true);
                }
                // Vraie attente async : le runtime current-thread continue de poller la tâche
                // pendant ce temps — l'acquit (partiel + turn_abort) s'écrit PENDANT qu'on attend.
                let _ = tokio::time::timeout(BORNE_ACQUIT_SHUTDOWN, s.verrou_tour.lock()).await;
            }
        }
        let (ts, _) = maintenant_local();
        s.ledger.lock().unwrap_or_else(|e| e.into_inner()).ecrire(
            ts,
            Details::SessionEnd { raison: "app_exit".to_owned() },
        );
    }
    // E12 S1 — TOUS les clients MCP vivants sont arrêtés par pid à la fermeture : SIGTERM borné
    // 2 s → repli SIGKILL, clôture tracée `stop{app_exit}` (discipline bug id 11). La raison
    // `app_exit` EST la vérité à la fermeture de l'app — pas de relâchement par session avant
    // (qui tracerait `session_release` alors que c'est toute l'app qui meurt).
    registre.mcp.arreter_tous("app_exit", bornes).await;
    pousser_etats_mcp(registre, evt_tx);
    publier(evt_tx, EngineEvent::Vivacite { sessions: Vec::new() });
}


/// Charge l'historique d'une reprise (S2 « Reprendre ») depuis les lignes relues du ledger :
/// lignes `message` SEULES, dans l'ordre du fichier (le system prompt est EXCLU — assemblé à
/// chaque tour) ; `tour_max` = dernier tour vu (le prochain envoi continue la numérotation).
/// Lignes corrompues déjà écartées par `lire_lignes` ; message sans rôle écarté isolément.
fn charger_historique_racine(lignes: &[serde_json::Value], racine: Option<&std::path::Path>, session_id: &str) -> (Vec<MessageWire>, u32) {
    let mut historique = Vec::new();
    let mut tour_max = 0u32;
    for ligne in lignes {
        if let Some(t) = ligne.get("tour").and_then(|t| t.as_u64()) {
            tour_max = tour_max.max(t as u32);
        }
        // E2 : whitelist rôle (user/assistant seulement) — ignorer system ou autres.
        if bmad_core::kind(ligne) != Some("message") {
            continue;
        }
        let role = ligne.get("role").and_then(|r| r.as_str()).unwrap_or("");
        if !matches!(role, "user" | "assistant") {
            continue;
        }
        if let Some(arr) = ligne.get("contenu").and_then(|c| c.as_array()) {
            let mut parts = Vec::new();
            let mut texte_concat = String::new();
            for part in arr {
                match part.get("type").and_then(|t| t.as_str()) {
                    Some("text") => { if let Some(t) = part.get("text").and_then(|t| t.as_str()) { texte_concat.push_str(t); if !t.is_empty() { parts.push(PartWire::text(t)); } } }
                    Some("image") => {
                        let mime = part.get("ref").and_then(|r| r.as_str()).and_then(|r| match r.rsplit('.').next() { Some("png") => Some("image/png"), Some("jpg") => Some("image/jpeg"), Some("webp") => Some("image/webp"), _ => None });
                        if let (Some(r), Some(root), Some(mime)) = (part.get("ref").and_then(|r| r.as_str()), racine, mime) {
                            if nom_plat_ok(r) {
                                if let Ok(octets) = std::fs::read(root.join("_bmad-output").join("chat").join(session_id).join(r)) {
                                    parts.push(PartWire::image_url(format!("data:{mime};base64,{}", encode_base64(&octets))));
                                }
                            }
                        }
                    }
                    _ => {}
                }
            }
            if role == "user" && parts.iter().any(|x| x.image_url.is_some()) {
                historique.push(MessageWire::user_parts(parts));
            } else if !texte_concat.is_empty() {
                historique.push(MessageWire { role: role.to_owned(), content: ContenuWire::Texte(texte_concat), tool_calls: None, tool_call_id: None });
            }
            continue;
        }
        let contenu = ligne.get("contenu").and_then(|c| c.as_str()).unwrap_or("");
        if contenu.is_empty() { continue; }
        historique.push(MessageWire { role: role.to_owned(), content: ContenuWire::Texte(contenu.to_owned()), tool_calls: None, tool_call_id: None });
    }
    (historique, tour_max)
}

/// Relâchement honnête d'un handle remplacé par une reprise (E5 — décision Gilles Q1a).
/// L'ordre compte : (1) poser `relache` + (2) poser l'annulation du tour courant (`send(true)`
/// sur son émetteur) AVANT tout relâchement — le `select!` biased du tour en vol le voit au
/// frame suivant : plus aucun Delta ne quitte ce handle, et l'acquit (`message{partiel:true}`
/// + `turn_abort`) est écrit au vieux ledger SANS émettre `TourAnnule` (garde de contamination
/// du chat relu). Puis
/// (3) `session_end{raison:"user"}` — trace honnête du départ. L'appelant retire le handle
/// du registre et publie le snapshot `Vivacite`. Zéro appel réseau (INV-1 : rien ne naît).
fn relacher_ancien(ancien: &Arc<Session>) {
    ancien.relache.store(true, Ordering::Relaxed);
    if let Some((_, tx)) = ancien.annulation_tour.lock().unwrap_or_else(|e| e.into_inner()).clone() {
        let _ = tx.send(true); // tour en vol : vu en select! (AD-3).
    }
    let (ts, _) = maintenant_local();
    ancien
        .ledger
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .ecrire(ts, Details::SessionEnd { raison: "user".to_owned() });
}

/// Prépare un envoi : crée le handle au PREMIER envoi (`session_start` + `SessionCreee`), pose le
/// message utilisateur (JAMAIS dupliqué au « Réessayer »), incrémente tour/tentative.
/// Reprise (S2) : `OuvrirSession.reprise` porte l'id du fichier à CONTINUER — le premier envoi
/// recharge l'historique de ses lignes `message`, append au MÊME fichier et réécrit un
/// `session_start` (renaissance du handle, AD-5). Zéro appel réseau avant `Envoyer` (INV-1).
/// `None` = commande ignorée (session inconnue — silence honnête, jamais de panic).
async fn preparer_envoi(
    registre: &Registre,
    session: &str,
    texte: Option<String>,
    parts_envoyees: Vec<PartEnvoyee>,
    evt_tx: &mpsc::Sender<EngineEvent>,
    bornes: &mcp::McpBornes,
) -> Option<Arc<Session>> {
    // Reprise sur un fichier DIFFÉRENT du handle vivant : filet de sécurité — le clic a déjà
    // relâché l'ancien handle (E5/Q1a dans `OuvrirSession`) ; si un handle vivant a vécu entre
    // le clic et le premier envoi, on le relâche ici de la même façon honnête. MÊME fichier :
    // le handle vit, aucune renaissance.
    let reprise_attendue = registre
        .attente
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get(session)
        .and_then(|a| a.reprise.clone());
    if let Some(reprise) = &reprise_attendue {
        let ancien = {
            let sessions = registre.sessions.lock().unwrap_or_else(|e| e.into_inner());
            sessions.get(session).filter(|s| s.id != *reprise).map(|s| Arc::clone(s))
        };
        if let Some(ancien) = ancien {
            relacher_ancien(&ancien); // annulation AVANT relâchement + session_end honnête.
            registre.sessions.lock().unwrap_or_else(|e| e.into_inner()).remove(session);
            // E12 S1 — relâchement des références MCP de la session relâchée.
            registre.mcp.relacher_session(session, bornes).await;
            publier(evt_tx, EngineEvent::Vivacite { sessions: registre.vivacite() });
        }
    }

    let deja_ouverte = registre.sessions.lock().unwrap_or_else(|e| e.into_inner()).contains_key(session);

    // AD-17/AE-3 — « Réessayer » (`texte: None`) après `ledger_inaccessible` rejoue le texte en
    // attente : l'attente a survécu à l'échec avec son texte, la session n'est jamais morte à vie.
    let texte = match texte {
        Some(t) => Some(t),
        None => registre
            .attente
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(session)
            .and_then(|a| a.texte_en_attente.clone()),
    };

    if !deja_ouverte {
        let Some(mut attente) = registre.attente.lock().unwrap_or_else(|e| e.into_inner()).remove(session) else {
            return None; // session inconnue : silence honnête, jamais de panic.
        };
        // Reprise : MÊME fichier — historique chargé des lignes `message`, append au fichier existant.
        // Fichier absent/corrompu : lignes illisibles écartées honnêtement, jamais de duplication
        // (VF-10 : le repli `unwrap_or_default` + `lire_lignes` défensif tiennent sans panne).
        let (id, historique, tour_init) = match attente.reprise.clone() {
            Some(fid) => {
                let chemin = registre.racine.join("_bmad-output").join("chat").join(format!("{fid}.jsonl"));
                let brut = std::fs::read_to_string(&chemin).unwrap_or_default();
                let (historique, tour_init) = charger_historique_racine(&bmad_core::lire_lignes(&brut), Some(&registre.racine), &fid);
                (fid, historique, tour_init)
            }
            None => (nouveau_session_id(registre), Vec::new(), 0),
        };
        let (ts, _) = maintenant_local();
        let chemin = registre.racine.join("_bmad-output").join("chat").join(format!("{id}.jsonl"));
        let chemin_affiche = chemin.display().to_string();
        let ledger = match LedgerWriter::ouvrir(chemin) {
            Ok(l) => Mutex::new(l),
            Err(_) => {
                // Échec LOCAL honnête : jamais de silence — l'UI ne doit pas rester en Attente
                // (ni en « Arrêt en cours… » sans acquit) avec une bulle utilisateur déjà poussée.
                // Un `TourErreur` typé la sort de l'attente ; `echouer()` est impossible ici car
                // aucun writer de ledger n'existe encore (la cause est locale, pas serveur).
                // AD-17/AE-3 — RÉINJECTION : l'attente revient au registre avec son texte en
                // attente ; « Réessayer » réessaiera l'ouverture — la session n'est jamais morte
                // à vie (E08-REQ-24).
                attente.texte_en_attente = texte.clone();
                registre.attente.lock().unwrap_or_else(|e| e.into_inner()).insert(session.to_owned(), attente);
                publier(
                    evt_tx,
                    EngineEvent::TourErreur {
                        session: session.to_owned(),
                        tour: 1,
                        cause: CauseEchec::ErreurFlux {
                            code: "ledger_inaccessible".to_owned(),
                            message: format!("le ledger de session est inaccessible : {}", chemin_affiche),
                        },
                    },
                );
                return None;
            }
        };
        ledger
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .ecrire(ts.clone(), Details::SessionStart { agent: attente.agent.clone(), modele: attente.modele.clone() });
        let state = Arc::new(Session {
            id: id.clone(),
            agent: attente.agent.clone(),
            modele: attente.modele.clone(),
            historique: Mutex::new(historique),
            tour: Mutex::new(tour_init),
            tentative: Mutex::new(0),
            compteur_appels: Mutex::new(0),
            annulation_tour: Mutex::new(None), // AD-15 : émetteur créé par tour (branche Envoyer).
            generation_annulation: AtomicU64::new(0),
            relache: AtomicBool::new(false),
            verrou_tour: tokio::sync::Mutex::new(()),
            arret_app: AtomicBool::new(false),
            selection_mcp: attente.selection_mcp.clone(), // E12 S1 : override EN MÉMOIRE seule.
            approbation: Mutex::new(None), // E08 S4 (AD-13) : un seul slot d'attente par session.
            ledger, // déjà un `Mutex<LedgerWriter>` (writer sérialisé par session).
        });
        registre.sessions.lock().unwrap_or_else(|e| e.into_inner()).insert(session.to_owned(), state.clone());
        // Le handle est né : l'UI l'apprend ici, suivie du snapshot de vivacité (dots live — AD-5/INV-2).
        publier(evt_tx, EngineEvent::SessionCreee { session: session.to_owned(), id, agent: attente.agent });
        publier(evt_tx, EngineEvent::Vivacite { sessions: registre.vivacite() });
    }

    let state = registre.sessions.lock().unwrap_or_else(|e| e.into_inner()).get(session)?.clone();
    // Images : copie AVANT tout ledger message / tour — échec = tour non démarré.
    let a_images = parts_envoyees.iter().any(|p| matches!(p, PartEnvoyee::Image(_)));
    let ledger_parts: Option<Vec<PartLedger>> = if a_images && texte.is_some() {
        match copier_images(&registre.racine, &state.id, &parts_envoyees) {
            Ok(v) => Some(v),
            Err(e) => {
                publier(evt_tx, EngineEvent::TourErreur { session: session.to_owned(), tour: *state.tour.lock().unwrap_or_else(|e| e.into_inner()) + 1, cause: CauseEchec::ErreurFlux { code: "image_copie".to_owned(), message: e } });
                return None;
            }
        }
    } else { None };
    let wire_parts: Vec<PartWire> = if a_images {
        parts_envoyees.iter().map(|p| match p {
            PartEnvoyee::Texte(t) => PartWire::text(t.clone()),
            PartEnvoyee::Image(img) => PartWire::image_url(format!("data:{};base64,{}", img.mime, encode_base64(&img.octets))),
        }).collect()
    } else { Vec::new() };

    match texte {
        Some(_texte) if ledger_parts.is_some() => {
            let tour = { let mut t = state.tour.lock().unwrap_or_else(|e| e.into_inner()); *t += 1; *t };
            *state.tentative.lock().unwrap_or_else(|e| e.into_inner()) = 1;
            state.historique.lock().unwrap_or_else(|e| e.into_inner()).push(MessageWire::user_parts(wire_parts));
            let (ts, _) = maintenant_local();
            state.ledger.lock().unwrap_or_else(|e| e.into_inner()).ecrire_v(ts, 2, Details::Message {
                role: "user".to_owned(), contenu: ContenuLedger::Parts(ledger_parts.unwrap()), tour, tentative: Some(1), partiel: None, interrompu: None,
            });
        }
        Some(texte) => {
            let tour = {
                let mut t = state.tour.lock().unwrap_or_else(|e| e.into_inner());
                *t += 1;
                *t
            };
            *state.tentative.lock().unwrap_or_else(|e| e.into_inner()) = 1;
            state.historique.lock().unwrap_or_else(|e| e.into_inner()).push(MessageWire::user(texte.clone()));
            let (ts, _) = maintenant_local();
            state.ledger.lock().unwrap_or_else(|e| e.into_inner()).ecrire(
                ts,
                Details::Message {
                    role: "user".to_owned(),
                    contenu: ContenuLedger::Texte(texte),
                    tour,
                    tentative: Some(1),
                    partiel: None,
                    interrompu: None,
                },
            );
        }
        None => {
            // « Réessayer » : MÊME tour, tentative+1 — le message utilisateur n'est jamais réécrit.
            if state.historique.lock().unwrap_or_else(|e| e.into_inner()).is_empty() {
                return None; // rien à relancer honnêtement.
            }
            *state.tentative.lock().unwrap_or_else(|e| e.into_inner()) += 1;
        }
    }
    Some(state)
}

fn publier(evt_tx: &mpsc::Sender<EngineEvent>, event: EngineEvent) {
    let _ = evt_tx.send(event); // canal fermé (app morte) : silencieux, jamais de panic.
}

/// E12 S1 (INV-2) — pousse les états MCP DUS (dédupliqués par le registre) : dot/pill rendus
/// sans polling ni état deviné. Appelé à CHAQUE changement (miroir, sonde, spawn, arrêt).
fn pousser_etats_mcp(registre: &Registre, evt_tx: &mpsc::Sender<EngineEvent>) {
    for (serveur, etat) in registre.mcp.etats_a_pousser() {
        publier(evt_tx, EngineEvent::ServeurMcpEtat { serveur, etat });
    }
}

// --- Pipeline d'un tour ------------------------------------------------------------------------------

/// Estimation conservative `ceil(caractères / 3)` (AD-6) — zéro dépendance tokenizer.
pub fn est_tokens(texte: &str) -> usize {
    let n = texte.chars().count();
    (n + 2) / 3
}

/// System prompt = SKILL.md de l'agent résolu via `bmad-core::read_skill` (contrat Assemblage
/// arch-epic) ; repli honnête sur le code agent si le skill est illisible.
fn system_prompt(racine: &Path, agent: &str) -> String {
    let chemin = racine.join(".agents").join("skills").join(agent).join("SKILL.md");
    match read_skill(&chemin) {
        Ok(skill) => format!(
            "Tu es {} — {}. Tu converses dans le cockpit BMAStudio : réponds en français, directement, honnêtement, sans inventer.",
            skill.name, skill.description
        ),
        Err(_) => format!("Tu es {agent} — agent du cockpit BMAStudio. Réponds en français, honnêtement."),
    }
}

// --- AD-21 — Noyau de compactage : logique PURE (mesure, coupe, progression, cœur incompactable) ------
//
// Seul le POST de résumé touche le réseau (dans `tour()`, donc INV-1 tient par construction) ;
// tout ce qui suit est pur et testable sans I/O. Le ledger n'est JAMAIS réécrit (INV-3) — seul
// le contexte ENVOYÉ compactionne, mémorisé PAR TOUR (jamais `session.historique`).

/// Estimation d'un message fil : contenu + `arguments` des `tool_calls` (revue E08 S3 — le gate
/// doit VOIR les arguments des tool calls, jusqu'à 256 KiB chacun).
fn est_message(m: &MessageWire) -> usize {
    let args: usize = m
        .tool_calls
        .as_ref()
        .map(|calls| calls.iter().map(|c| est_tokens(&c.function.arguments)).sum())
        .unwrap_or(0);
    est_tokens(&m.content.texte()) + m.nb_images() * COUT_IMAGE_TOKENS + args
}

/// AD-21 point 4 — compte CORRIGÉ du contexte envoyé : (messages assemblés + specs outils) ×
/// facteur. Le gate ET le trigger de compactage décident sur ce compte (AD-21 pt 4).
fn est_corrige(messages: &[MessageWire], specs_est: usize, facteur: f64) -> usize {
    let brut = messages.iter().map(est_message).sum::<usize>() + specs_est;
    (brut as f64 * facteur) as usize
}

/// Message de l'arrêt typé `budget` — DIAGNOSTIQUE et ACTIONNABLE (décision Gilles 2026-12-28,
/// option D : le gate et AD-21 pt 4 sont inchangés, seule la cause devient compréhensible).
/// Trois causes distinctes, toutes mesurées AU FACTEUR COURANT (même échelle que le gate) :
/// les schémas seuls au-dessus du budget (fixes — aucun compactage ne peut sauver le tour),
/// les messages seuls au-dessus du budget (cœur incompactable : system + échanges en vol +
/// message courant), ou le CUMUL des deux (ni l'un ni l'autre seul ne dépasse). Le message
/// nomme la cause réelle et le tip de déblocage correspondant — jamais un « cœur » par défaut.
fn message_erreur_budget(
    budget: usize,
    specs_est: usize,
    nb_specs: usize,
    nb_mcp: usize,
    nb_web: usize,
    facteur: f64,
    messages_est: usize,
) -> String {
    let specs_corrige = (specs_est as f64 * facteur) as usize;
    let messages_corrige = (messages_est as f64 * facteur) as usize;
    if specs_corrige > budget {
        let mut parties: Vec<String> = Vec::new();
        if nb_mcp > 0 {
            parties.push(format!("{nb_mcp} MCP"));
        }
        if nb_web > 0 {
            parties.push(format!("{nb_web} recherche web"));
        }
        let detail = if parties.is_empty() {
            String::new()
        } else {
            format!(" ({} en plus des outils cœur)", parties.join(", "))
        };
        let tip = if nb_mcp > 0 || nb_web > 0 {
            "Débloque : décoche des outils (Réglages > Serveurs MCP) ou relève le budget (Réglages > Serveur d'inférence)."
        } else {
            "Débloque : relève le budget (Réglages > Serveur d'inférence)."
        };
        return format!(
            "Les schémas des {nb_specs} outils publiés{detail} pèsent ~{specs_corrige} tokens estimés (×{facteur}) — plus que le budget de {budget}. Le compactage ne peut rien retirer. {tip}"
        );
    }
    if messages_corrige > budget {
        return format!(
            "Cœur incompactable : ~{messages_corrige} tokens estimés de messages (×{facteur}), budget {budget}. Débloque : relève le budget (Réglages > Serveur d'inférence) ou décoche des outils (Réglages > Serveurs MCP)."
        );
    }
    // Cumul : ni les schémas ni les messages seuls ne dépassent — c'est leur somme (au facteur
    // courant) qui dépasse le budget ; le dire tel quel, sans accuser le cœur.
    format!(
        "Schémas (~{specs_corrige}) + messages (~{messages_corrige}) = plus que le budget de {budget} (×{facteur}). Débloque : décoche des outils (Réglages > Serveurs MCP) ou relève le budget (Réglages > Serveur d'inférence)."
    )
}

/// AD-21 point 4 — auto-calibration honnête depuis l'usage serveur : `usage.prompt` ÷ estimation
/// d'avant-envoi DE CET appel (messages assemblés + specs — Constats b, pas le seul message
/// utilisateur), clamp [1 ; 4] — jamais en dessous de 1. Estimation nulle → pas de recalage ;
/// usage absent → l'appelant ne rappelle pas (jamais de faux comptage, AD-6).
fn recalibrer_facteur(facteur: f64, usage_prompt: u64, est_avant_envoi: usize) -> f64 {
    if est_avant_envoi == 0 {
        return facteur;
    }
    (usage_prompt as f64 / est_avant_envoi as f64).clamp(FACTEUR_BORNE_MIN, FACTEUR_BORNE_MAX)
}

/// Plages protégées du contexte (AD-20) : chaque `assistant{tool_calls}` et ses résultats
/// `role:"tool"` forment UNE unité atomique — la compactage ne les coupe JAMAIS, ne les retire
/// JAMAIS (couper un échange violerait le protocole OpenAI).
fn plages_echanges(contexte: &[MessageWire]) -> Vec<(usize, usize)> {
    let mut plages = Vec::new();
    let mut i = 0;
    while i < contexte.len() {
        if contexte[i].role == "assistant" && contexte[i].tool_calls.is_some() {
            let mut fin = i + 1;
            while fin < contexte.len() && contexte[fin].role == "tool" {
                fin += 1;
            }
            plages.push((i, fin));
            i = fin;
        } else {
            i += 1;
        }
    }
    plages
}

fn dans_echange(index: usize, plages: &[(usize, usize)]) -> bool {
    plages.iter().any(|(a, b)| index >= *a && index < *b)
}

/// Premier index que la compactage peut retirer : après le `system` de tête (prompt de l'agent).
/// Le résumé compacté (`system` en tête après un premier compactage) RESTE compactable — un
/// appel ultérieur au-delà du seuil peut le re-résumer.
fn debut_compactable(contexte: &[MessageWire]) -> usize {
    if contexte.first().is_some_and(|m| m.role == "system") { 1 } else { 0 }
}

/// AD-21 — délestage léger (idiome existant, comptes CORRIGÉS) : retire les paires TEXTUELLES
/// les plus anciennes (user+assistant) tant que le compte corrigé dépasse la cible, ou jusqu'à
/// épuisement du retiretable. La tête `system`, les échanges (AD-20) et le DERNIER message ne
/// sont JAMAIS lâchés. Progression monotone : chaque passe retire au moins un message —
/// terminaison bornée. Renvoie true si la cible est atteinte.
///
/// Mode GARDÉ (`garde_ancien = true`, phase 1 de l'hybride AD-21) : les paires sont retirées
/// uniquement sous la queue récente verbatim, et la dernière unité de la partie ancienne est
/// PRÉSERVÉE pour le résumé — pas de perte d'historique aveugle là où le résumé la préserve
/// (connote « délestage agressif seul » d'AD-21). La passe de durcissement (messages seuls) est
/// réservée au mode non gardé — le durcissement vient APRÈS le résumé, jamais avant.
fn delestage(contexte: &mut Vec<MessageWire>, specs_est: usize, cible: usize, facteur: f64, garde_ancien: bool) -> bool {
    loop {
        if est_corrige(contexte, specs_est, facteur) <= cible {
            return true;
        }
        let plages = plages_echanges(contexte);
        let debut = debut_compactable(contexte);
        let derniere = contexte.len().saturating_sub(1);
        // Borne de la queue récente verbatim : au-delà, rien n'est retiré en mode gardé.
        let limite = if garde_ancien && contexte.len().saturating_sub(debut) > QUEUE_VERBATIM_RESUME {
            Some(contexte.len() - QUEUE_VERBATIM_RESUME)
        } else {
            None
        };
        // Passe préférée : la PREMIÈRE paire textuelle retiretable (user + assistant), la plus
        // ancienne d'abord (idiome E08 S3 préservé). Une paire ne peut JAMAIS embrasser le
        // dernier message (`i + 1 < derniere`) — le message courant n'est jamais lâché.
        let mut paire: Option<usize> = None;
        let mut i = debut;
        while i + 1 < derniere {
            let sous_queue = limite.map_or(true, |l| i + 1 < l);
            // Mode gardé : ne retirer la paire que si la partie ancienne CONSERVE au moins une
            // unité (2 messages retiretables sous la queue) pour le résumé — pas de perte
            // d'historique aveugle là où le résumé la préserve.
            let ancien_suffisant = limite.map_or(true, |l| (debut..l).filter(|j| !dans_echange(*j, &plages)).count() >= 4);
            if sous_queue
                && ancien_suffisant
                && !dans_echange(i, &plages)
                && !dans_echange(i + 1, &plages)
                && contexte[i].role == "user"
                && contexte[i + 1].role == "assistant"
                && contexte[i + 1].tool_calls.is_none()
            {
                paire = Some(i);
                break;
            }
            i += 1;
        }
        if let Some(i) = paire {
            contexte.remove(i);
            contexte.remove(i);
            continue;
        }
        if limite.is_some() {
            return false; // mode gardé : paires seulement — le durcissement vient après le résumé.
        }
        // Passe de DURCISSEMENT (mode non gardé) : plus de paire complète — un message seul
        // retiretable subsiste (résumé orphelin, message isolé) : on en retire UN, jamais le dernier.
        let i = (debut..derniere).find(|&i| !dans_echange(i, &plages));
        let Some(i) = i else {
            return false; // cœur : system + échanges + dernier message — plus rien à délever.
        };
        contexte.remove(i);
    }
}

/// AD-21 — point de coupe du résumé : sépare la partie ANCIENNE (résumée) de la queue RÉCENTE
/// gardée verbatim ([`QUEUE_VERBATIM_RESUME`] messages). La coupe ne tombe JAMAIS au milieu d'un
/// échange `tool_calls`/`tool` (AD-20 — la queue garde des unités complètes) ; `None` s'il n'y a
/// pas de partie ancienne à résumer (tout est déjà récent).
fn point_de_coupe_resume(contexte: &[MessageWire]) -> Option<usize> {
    let plages = plages_echanges(contexte);
    let debut = debut_compactable(contexte);
    if contexte.len().saturating_sub(debut) <= QUEUE_VERBATIM_RESUME {
        return None; // tout est déjà récent.
    }
    let mut coupe = contexte.len() - QUEUE_VERBATIM_RESUME;
    while coupe > debut && dans_echange(coupe, &plages) {
        coupe -= 1; // aligner le début de la queue sur une unité d'échange complète.
    }
    // La partie ancienne doit contenir au moins un message retiretable.
    if !(debut..coupe).any(|i| !dans_echange(i, &plages)) {
        return None;
    }
    Some(coupe)
}

/// AD-21 — le résumé rejoint le contexte envoyé comme message `role:"system"` libellé
/// « résumé compacté de l'historique ancien » — il N'ENTRE JAMAIS au ledger ni dans
/// `session.historique` (INV-3) ; le prompt system de l'agent est conservé en tête.
fn appliquer_resume(contexte: &[MessageWire], coupe: usize, texte: &str) -> Vec<MessageWire> {
    let mut nouveau = Vec::with_capacity(contexte.len() + 1);
    if contexte.first().is_some_and(|m| m.role == "system") {
        nouveau.push(contexte[0].clone());
    }
    nouveau.push(MessageWire {
        role: "system".to_owned(),
        content: ContenuWire::Texte(format!("résumé compacté de l'historique ancien :\n{texte}")),
        tool_calls: None,
        tool_call_id: None,
    });
    nouveau.extend_from_slice(&contexte[coupe..]);
    nouveau
}

/// Usage serveur cumulé (AD-20 : chaque POST renvoie son prompt — `turn_done.usage` = SOMME ;
/// le compteur UI garde la sémantique « completion seule » — décision E06 n°3 inchangée).
fn usage_cumule_suivant(courant: Option<Usage>, pas: Usage) -> Usage {
    match courant {
        None => pas,
        Some(c) => Usage {
            prompt_tokens: c.prompt_tokens + pas.prompt_tokens,
            completion_tokens: c.completion_tokens + pas.completion_tokens,
            total_tokens: c.total_tokens + pas.total_tokens,
        },
    }
}

/// Issue de l'appel de résumé (AD-21 — un échec ne tue JAMAIS le tour : durcissement du
/// délestage, garantie de progression).
enum SortieResume {
    /// Texte de résumé reçu (+ usage serveur si la réponse non-streamée le portait).
    Texte(String, Option<Usage>),
    /// Tour annulé pendant le résumé — l'annulation est acquittée honnêtement (règle d'or).
    Annulee,
    /// Échec (HTTP ≠ 200, timeout, corps illisible, contenu vide) : durcissement du délestage.
    Echec(Option<Usage>),
}

/// AD-21 — l'appel de résumé : POST JSON NON-streamé ([`RequeteResume`] — `stream:false`,
/// `max_tokens` plafonné, SANS tools), le modèle du tour, instructions fixes en français,
/// annulation en `select!` + idle borné. SEUL point réseau du compactage — dans `tour()`, donc
/// INV-1 tient par construction (zéro token hors geste).
async fn appeler_resume(
    client: &reqwest::Client,
    url: &str,
    config: &Config,
    modele: &str,
    messages: Vec<MessageWire>,
    idle: Duration,
    annulation: &mut tokio::sync::watch::Receiver<bool>,
) -> SortieResume {
    let requete = RequeteResume::nouveau(modele, messages, PLAFOND_RESUME_TOKENS);
    let mut req = client.post(url).json(&requete);
    if !config.cle.is_empty() {
        req = req.bearer_auth(&config.cle);
    }
    let corps = tokio::select! {
        biased;
        _ = annulation_pose(annulation) => return SortieResume::Annulee,
        r = tokio::time::timeout(idle, async {
            let reponse = req.send().await.ok()?;
            if reponse.status().as_u16() != 200 {
                return None;
            }
            reponse.text().await.ok()
        }) => match r {
            Ok(Some(corps)) => corps,
            _ => return SortieResume::Echec(None), // timeout ou échec transport.
        },
    };
    let valeur: serde_json::Value = match serde_json::from_str(&corps) {
        Ok(v) => v,
        Err(_) => return SortieResume::Echec(None), // corps illisible : durcissement du délestage.
    };
    let usage = valeur.get("usage").and_then(|u| serde_json::from_value::<Usage>(u.clone()).ok());
    let texte = valeur
        .get("choices")
        .and_then(|c| c.as_array())
        .and_then(|a| a.first())
        .and_then(|c| c.get("message"))
        .and_then(|m| m.get("content"))
        .and_then(|c| c.as_str())
        .unwrap_or("")
        .trim()
        .to_owned();
    if texte.is_empty() {
        return SortieResume::Echec(usage);
    }
    SortieResume::Texte(texte, usage)
}


/// Un tour complet : TourDemarre → boucle interne bornée (AD-9) → TourFini/TourAnnule/TourErreur.
/// La règle d'or tient ici : à l'annulation comme à l'erreur, le partiel est ÉCRIT au ledger et
/// conservé — il ne disparaît jamais. UN `Envoyer` = UN tour utilisateur = N appels modèle
/// internes bornés (AD-9) : chaque POST porte `tools[]` (whitelist Annexe A) ; les `tool_calls`
/// sont dispatchés SÉQUENTIELLEMENT dans l'ordre de venue (déterminisme du ledger, coût assumé) ;
/// refus et résultats sont rendus au modèle comme `role:"tool"` — JAMAIS un silence
/// (E08-REQ-09). Arrêts typés : `limite_outils` (AD-10), `budget` (AD-20), annulation (AD-15),
/// erreur transport (AD-3). Un seul geste (`Envoyer`) ouvre des appels d'outils (INV-1) : aucune
/// commande UI ni reprise n'exécute d'outil (test négatif REQ-02).
async fn tour(
    session: Arc<Session>,
    cle: String,
    config: Config,
    registre: Arc<Registre>,
    racine: PathBuf,
    evt_tx: mpsc::Sender<EngineEvent>,
    options: OptionsMoteur,
    mut annulation: tokio::sync::watch::Receiver<bool>,
    generation: u64,
) {
    // E5 (Q1a) — handle relâché par une reprise AVANT même que le tour ne vive : rien ne quitte
    // cette tâche vers l'UI (le chat relu à l'écran appartient à un autre fichier) ; le ledger
    // est déjà honnête (`session_start` + `session_end{raison:"user"}` écrits par le relâchement).
    if session.relache.load(Ordering::Relaxed) {
        return;
    }
    // AE-2 — verrou par session : détenu d'ici à la fin de la tâche (RAII couvre TOUS les chemins
    // terminaux : `TourFini`, `echouer`, `acquitter_annulation`, retours anticipés). Pris AVANT
    // tout I/O réseau ⇒ pour `shutdown` : « verrou libre ⇒ aucun token reçu ⇒ rien à écrire » ;
    // « verrou tenu ⇒ tour en vol certain ».
    let _verrou = session.verrou_tour.lock().await;
    // AD-15 — la session porte l'émetteur de CE tour ; effacé à la sortie UNIQUEMENT si c'est
    // toujours le nôtre (tous chemins terminaux couverts par RAII).
    let _garde_annulation = GardeEmetteurAnnulation { session: session.clone(), generation };
    let tour = *session.tour.lock().unwrap_or_else(|e| e.into_inner());
    let tentative = *session.tentative.lock().unwrap_or_else(|e| e.into_inner());
    // E08 S3 (revue) : reset du compteur d'appels ICI — sous le verrou de tour, PAS dans
    // `preparer_envoi` (sinon un second `Envoyer` texte pendant un tour outil en vol remettrait
    // la compta de borne à zéro EN PLEIN tour). « Réessayer » (`tentative > 1`) le conserve :
    // `appel` croît à travers les tentatives (corrélation `{tour, appel}` du ledger).
    if tentative == 1 {
        *session.compteur_appels.lock().unwrap_or_else(|e| e.into_inner()) = 0;
    }
    publier(&evt_tx, EngineEvent::TourDemarre { session: cle.clone(), tour });

    let debut = Instant::now();
    let idle = options.idle_par_frame.unwrap_or(IDLE_PAR_FRAME);
    let borne = options.borne_appels_outils.unwrap_or(BORNE_APPELS_OUTILS_PAR_TOUR);
    let timeout_script = options.timeout_script.unwrap_or(crate::outils::TIMEOUT_SCRIPT_DEFAUT);
    // E08 S4 (AD-13) — script FIXÉ de `update_state` médiatisé : le modèle ne choisit jamais ni
    // le script ni le chemin (surcharge de test via `OptionsMoteur::script_tickets_py`).
    let script_tickets_py =
        options.script_tickets_py.clone().unwrap_or_else(|| crate::outils::SCRIPT_TICKETS_PY_DEFAUT.to_owned());
    let whitelist: Vec<String> = options
        .whitelist_scripts
        .clone()
        .unwrap_or_else(|| WHITELIST_SCRIPTS.iter().map(|s| (*s).to_string()).collect());

    // AD-21 — knobs de compactage : résolus par [`knobs_assemblage`] (surcharges de test > config
    // app > défauts AD-21) et RELUS À CHAQUE itération de la boucle interne (E11 S2 — changer un
    // knob vaut pour l'assemblage suivant, sans redémarrage). url/clé/timeout restent capturés au
    // tour (idiome E06 inchangé : un tour ne change pas de serveur en plein vol).
    // AD-21 — validation du seuil : (0 ; 1] ; hors plage ou NaN → défaut (jamais saturé à 0 —
    // compactage à CHAQUE appel interne, historique pelé jusqu'au cœur — ni au-dessus du budget —
    // l'arrêt typé `budget`, qui vit dans la branche au-delà du seuil, ne se déclencherait plus).
    // Les quatre knobs sont des LOCAUX de chaque itération (relus à CHAQUE assemblage ci-dessous) ;
    // `turn_done.budget` relit le registre une dernière fois en fin de tour.
    let mut facteur =
        options.facteur_initial.unwrap_or(FACTEUR_SECURITE_INITIAL).clamp(FACTEUR_BORNE_MIN, FACTEUR_BORNE_MAX);
    // La mesure corrigée VOIT les specs outils — chaque POST de la boucle les porte (AD-9).
    // E12 S1 : les specs CŒUR (Annexe A) sont statiques ; les specs MCP sont ASSEMBLÉES À CHAQUE
    // appel interne (sélection effective relue : override > défaut miroité > vide — idiome
    // `knobs_assemblage`, AD-21 ; serveurs en collision exclus — `collision_nommage` à l'assemblage).
    let specs_core = specs_outils();
    let bornes_mcp = mcp::McpBornes::depuis(&options);
    // E12 S1 (AD-22 point 4) — TAINT DU TOUR : variable LOCALE posée dès qu'un résultat externe
    // entre au fil ; portée au seam d'approbation (`ContexteApprobation.taint`) — tout appel
    // ultérieur du MÊME tour est alors classé destructeur (« enchaînement après contenu externe
    // non fiable : <source> », surface AD-13). Nouveau tour = nouvelle locale → réinitialisation
    // structurelle à chaque tour utilisateur ; l'appel k qui PRODUIT le résultat n'est pas concerné.
    let mut taint: Option<String> = None;

    let system = system_prompt(&racine, &session.agent);
    let historique = session.historique.lock().unwrap_or_else(|e| e.into_inner()).clone();

    if session.modele.is_empty() {
        let cause = CauseEchec::ErreurFlux {
            code: "modele_non_choisi".to_owned(),
            message: "aucun modèle n'est encore choisi (Réglages > Serveur d'inférence)".to_owned(),
        };
        echouer(&session, &cle, &evt_tx, tour, cause, String::new()).await;
        return;
    }

    let Ok(client) = reqwest::Client::builder().connect_timeout(Duration::from_secs(config.timeout_s.max(1))).build() else {
        // Routé par `echouer()` comme les autres erreurs : AD-4 exige une ligne terminale
        // `turn_error` au ledger pour CHAQUE tour, pas seulement l'événement UI.
        echouer(&session, &cle, &evt_tx, tour, CauseEchec::ServeurEteint, String::new()).await;
        return;
    };
    let url = format!("{}/chat/completions", config.url.trim_end_matches('/'));

    // État de la boucle interne bornée (AD-9) : texte visible accumulé À TRAVERS le tour
    // (règle d'or — une seule ligne `message{assistant}` en fin de tour), CONTEXTE DE TRAVAIL du
    // tour (AD-21 — compacté sur place, mémorisé PAR TOUR, jamais `session.historique` — INV-3),
    // usage cumulé et nombre d'appels modèle internes (AD-20/REQ-13).
    let mut texte_tour = String::new();
    let mut travail: Vec<MessageWire> = Vec::new();
    let mut travail_charge = false;
    let mut usage_cumule: Option<Usage> = None;
    let mut ttft_ms: Option<u64> = None;
    let mut appels_modele = 0u32;

    loop {
        // E11 S2 — les quatre knobs sont RELUS du registre À CHAQUE assemblage (chaque appel
        // interne) : lock bref, pas d'await tenu — un `Configurer` pendant qu'un tour outil vit
        // vaut pour le prochain assemblage, sans redémarrage.
        let budget;
        let seuil;
        let methode;
        let automatisme;
        {
            let config_courant = registre.config.lock().unwrap_or_else(|e| e.into_inner()).clone();
            let (b, s_pct, m, a) = knobs_assemblage(&config_courant, &options);
            budget = b;
            methode = m;
            automatisme = a;
            seuil = ((budget as f64) * s_pct) as usize;
        }
        // AD-21 — premier appel interne : le contexte de travail naît (system + historique +
        // échanges en vol, TOUJOURS entiers — AD-20). Dès lors il EST le contexte envoyé,
        // éventuellement compacté : les appels suivants repartent du contexte compacté (état
        // LOCAL au tour — `session.historique` et le ledger restent intacts, INV-3).
        if !travail_charge {
            travail.push(MessageWire { role: "system".to_owned(), content: ContenuWire::Texte(system.clone()), tool_calls: None, tool_call_id: None });
            travail.extend(historique.iter().cloned());
            travail_charge = true;
        }
        // E12 S1 — specs MCP ASSEMBLÉES À CHAQUE appel interne : sélection effective RELUE
        // (override de session > défaut miroité > vide) — un `ConfigurerMcp` en plein tour vaut
        // au prochain appel interne ; les serveurs en collision sont exclus (`collision_nommage`,
        // jamais d'ombre silencieuse). AD-20 : les résultats MCP compteront au budget comme les
        // autres — leurs specs entrent dans la mesure corrigée ici.
        let selection_mcp = registre.mcp.selection_effective(session.selection_mcp.as_ref());
        let mut specs = specs_core.clone();
        let specs_mcp = registre.mcp.specs_assemblees(&selection_mcp);
        let nb_mcp = specs_mcp.len(); // compté à l'assemblage — jamais déduit par soustraction.
        specs.extend(specs_mcp);
        // E13 S1 (AD-22 point 5) — NIVEAU 1 du zéro émission (E13-REQ-01) : les specs `web_search`
        // /`fetch_url` ne sont publiées QUE switch « Recherche web des agents » activé (miroité
        // par `ConfigurerMcp`) ; éteint (défaut), le corps du POST porte cœur + MCP seulement et
        // la détection du switch ne déclenche RIEN (INV-1 — zéro appel sortant). Les specs web
        // comptent au budget AD-20/21 : elles sont dans `specs` AVANT la mesure corrigée ici.
        let nb_web = if registre.mcp.recherche_web().actif {
            let web = bmad_core::outils::specs_web();
            let n = web.len();
            specs.extend(web);
            n
        } else {
            0
        };
        let specs_est = est_tokens(&serde_json::to_string(&specs).unwrap_or_default());
        // AD-21 point 4 — mesure CORRIGÉE au gate : (messages assemblés + specs outils) × facteur.
        let corrige = est_corrige(&travail, specs_est, facteur);

        // AD-21 — compactage à CHAQUE appel interne au-delà du seuil (automatisme) : hybride à
        // progression garantie — délestage d'abord, puis résumé de la partie ancienne par le
        // modèle du tour en second recours, queue récente verbatim, échanges `tool_calls` jamais
        // coupés (AD-20). L'arrêt typé `budget` est réservé aux cœurs incompactables (system
        // seul / message courant seul / échanges en vol seuls au-dessus du budget).
        if corrige > seuil {
            // Référence du contexte AVANT compactage — re-estimée AU facteur courant avant de
            // gater la ligne : une comparaison de comptes ne franchit JAMAIS deux facteurs
            // différents (un saut de clamp peut inverser un résumé réducteur).
            let avant_contexte = travail.clone();
            let resume_possible = automatisme && methode == MethodeCompactage::Hybride;
            // 1) Délestage d'abord — gratuit tant que possible (AD-21 pt 1). En mode hybride,
            // la partie ancienne est PRÉSERVÉE pour le résumé (borné à la queue verbatim).
            delestage(&mut travail, specs_est, seuil, facteur, resume_possible);
            let mut apres_delestage = est_corrige(&travail, specs_est, facteur);
            let mut methode_employee: Option<&'static str> = None;
            // Usage du résumé DE CETTE compactage — seule source honnête de la ligne `compactage`
            // (jamais une valeur héritée d'un appel antérieur sans rapport).
            let mut usage_resume: Option<u64> = None;
            // 2) En second recours si nécessaire : résumé de la partie ancienne par le modèle du
            // tour (AD-21 point 1 — sélection par le modèle lui-même, pas un agent tiers).
            if apres_delestage > seuil && resume_possible {
                if let Some(coupe) = point_de_coupe_resume(&travail) {
                    let debut_old = debut_compactable(&travail);
                    let mut msgs_resume = vec![MessageWire {
                        role: "system".to_owned(),
                        content: ContenuWire::Texte(INSTRUCTIONS_RESUME.to_owned()),
                        tool_calls: None,
                        tool_call_id: None,
                    }];
                    msgs_resume.extend(travail[debut_old..coupe].iter().cloned());
                    // Estimation d'avant-envoi DE CET appel de résumé (pas de specs — il n'en porte).
                    let est_resume = msgs_resume.iter().map(est_message).sum::<usize>();
                    match appeler_resume(&client, &url, &config, &session.modele, msgs_resume, idle, &mut annulation).await {
                        SortieResume::Annulee => {
                            // Annulation pendant le résumé : le tour est acquitté honnêtement
                            // (règle d'or — le partiel est écrit au ledger).
                            acquitter_annulation(&session, &cle, &evt_tx, tour, texte_tour).await;
                            return;
                        }
                        SortieResume::Texte(texte, usage) => {
                            // L'appel de résumé EST un appel interne : usage + compteur ajoutés
                            // honnêtement à `turn_done` (coût réel, jamais de faux état — INV-2).
                            appels_modele += 1;
                            if let Some(u) = usage {
                                usage_cumule = Some(usage_cumule_suivant(usage_cumule, u));
                                facteur = recalibrer_facteur(facteur, u.prompt_tokens, est_resume);
                                // Référence du délestage recalée AU facteur courant — la
                                // comparaison d'acceptation ne franchit pas deux facteurs.
                                apres_delestage = est_corrige(&travail, specs_est, facteur);
                            }
                            let texte = texte.trim().to_owned();
                            if !texte.is_empty() {
                                let candidat = appliquer_resume(&travail, coupe, &texte);
                                let apres = est_corrige(&candidat, specs_est, facteur);
                                // Garantie de progression : un résumé qui ne réduit PAS le total
                                // → durcissement du délestage (résumé jeté), jamais d'exit mort
                                // (panne Bionic #2784 évitée par construction).
                                if apres < apres_delestage {
                                    travail = candidat;
                                    methode_employee = Some("resume");
                                    usage_resume = usage.map(|u| u.prompt_tokens);
                                }
                            }
                        }
                        SortieResume::Echec(usage) => {
                            // Échec/timeout/corps vide : appel interne quand même (coût réel),
                            // puis durcissement du délestage — jamais de mort de tour pour ça.
                            appels_modele += 1;
                            if let Some(u) = usage {
                                usage_cumule = Some(usage_cumule_suivant(usage_cumule, u));
                                facteur = recalibrer_facteur(facteur, u.prompt_tokens, est_resume);
                                apres_delestage = est_corrige(&travail, specs_est, facteur);
                            }
                        }
                    }
                }
            }
            // 3) Durcissement du délestage : résumé inutile, jeté (pas de réduction) ou échoué —
            // on délestage COMPLET (plus de garde), terminaison bornée (jamais d'exit mort,
            // panne Bionic #2784 évitée par construction).
            if est_corrige(&travail, specs_est, facteur) > seuil {
                delestage(&mut travail, specs_est, seuil, facteur, false);
            }
            // 4) Ligne typée `compactage` à CHAQUE compactage effective (append-only, INV-3 :
            // historique et fichier restent intacts — seul le contexte ENVOYÉ compactionne).
            // ÉCRITE AVANT le contrôle d'arrêt typé : un compactage réellement survenu est
            // TOUJOURS tracé, même si le tour meurt ensuite sur un cœur incompactable — aucune
            // fenêtre de perte d'audit. Comptes avant/après AU MÊME facteur courant.
            let final_corrige = est_corrige(&travail, specs_est, facteur);
            let avant_courant = est_corrige(&avant_contexte, specs_est, facteur);
            if final_corrige < avant_courant {
                let methode_fin = methode_employee.unwrap_or("delestage_seul").to_owned();
                let (ts, _) = maintenant_local();
                session.ledger.lock().unwrap_or_else(|e| e.into_inner()).ecrire(
                    ts,
                    Details::Compactage {
                        tour,
                        appel: appels_modele + 1,
                        methode: methode_fin.clone(),
                        avant_est: avant_courant,
                        apres_est: final_corrige,
                        usage_prompt: usage_resume,
                        tokens_gagnes: avant_courant - final_corrige,
                    },
                );
                // E11 S2 (E11-REQ-05 / INV-2) — l'événement typé voyage AU MÊME point que
                // l'écriture ledger : payload VERBATIM (la méthode est celle tracée, jamais une
                // valeur dérivée). Garde E5 : un handle relâché n'émet plus vers l'UI.
                if !session.relache.load(Ordering::Relaxed) {
                    publier(&evt_tx, EngineEvent::Compactage { session: cle.clone(), tour, methode: methode_fin });
                }
            }
            // 5) Arrêt typé `budget` — réservé aux cœurs INCOMPACTABLES : même system + échanges
            // en vol + message courant au-dessus du budget (compte corrigé). Idiom E06 préservé.
            if final_corrige > budget {
                let messages_est: usize = travail.iter().map(est_message).sum();
                let cause = CauseEchec::ErreurFlux {
                    code: "budget".to_owned(),
                    message: message_erreur_budget(budget, specs_est, specs.len(), nb_mcp, nb_web, facteur, messages_est),
                };
                echouer(&session, &cle, &evt_tx, tour, cause, texte_tour).await;
                return;
            }
        }
        // Le contexte EFFECTIF part d'APRÈS compactage (le travail compacté sur place) ;
        // l'estimation d'avant-envoi est recalée sur CE qui part vraiment au POST — c'est elle
        // que l'`usage.prompt` serveur recalibrera honnêtement (AD-21 Constats b).
        let messages = travail.clone();
        let est_avant_envoi = messages.iter().map(est_message).sum::<usize>() + specs_est;
        appels_modele += 1;

        // Chaque appel interne ré-entre en phase connexion bornée (AD-16) — et porte `tools[]`
        // (AD-9 : whitelist Annexe A, uniquement ces 5 outils, E08-REQ-03).
        let mut requete = client.post(&url).json(&RequeteTour::avec_tools(session.modele.clone(), messages, specs.clone()));
        if !config.cle.is_empty() {
            requete = requete.bearer_auth(&config.cle);
        }

        // AE-4/AD-16 — phase connexion bornée : enveloppe `timeout_s` des Réglages ET annulable
        // en `select!`. Biased : l'annulation (ou le shutdown) gagne si les deux sont prêtes.
        let borne_connexion = Duration::from_secs(config.timeout_s.max(1));
        let sortie_envoi = tokio::select! {
            biased;
            _ = annulation_pose(&mut annulation) => None, // annulation gagne : la requête est droppée (TCP fermé).
            sortie = tokio::time::timeout(borne_connexion, requete.send()) => Some(sortie),
        };
        let Some(sortie) = sortie_envoi else {
            // Annulation avant les en-têtes de réponse (E08-REQ-23) : rien reçu de plus — partiel
            // du tour conservé honnêtement (règle d'or).
            acquitter_annulation(&session, &cle, &evt_tx, tour, texte_tour).await;
            return;
        };
        let reponse = match sortie {
            Ok(Ok(r)) => r,
            Ok(Err(e)) => {
                let cause = if e.is_timeout() { CauseEchec::Timeout } else { CauseEchec::ServeurEteint };
                echouer(&session, &cle, &evt_tx, tour, cause, texte_tour).await;
                return;
            }
            // `timeout_s` écoulé en attendant les en-têtes (AD-16) — erreur typée, jamais un hang.
            Err(_) => {
                echouer(&session, &cle, &evt_tx, tour, CauseEchec::Timeout, texte_tour).await;
                return;
            }
        };

        if reponse.status().as_u16() != 200 {
            let code = reponse.status().as_u16();
            let corps = reponse.text().await.unwrap_or_default();
            let cause = match erreur_depuis_payload(&corps) {
                Some(e) => CauseEchec::ErreurFlux { code: e.code, message: e.message },
                None => CauseEchec::Http(code),
            };
            echouer(&session, &cle, &evt_tx, tour, cause, texte_tour).await;
            return;
        }

        // --- Flux SSE de CET appel interne : idle timeout PAR frame (remis à zéro à chaque
        // frame), annulation en select! — châssis S1 inchangé (AD-3).
        let mut flux = reponse.bytes_stream();
        let mut parseur = ParseurSse::new();
        let mut texte_pas = String::new();
        let mut deltas: Vec<ToolCallDeltaWire> = Vec::new();
        let mut usage_pas: Option<Usage> = None;
        let mut done = false;
        let mut erreur: Option<CauseEchec> = None;

        'flux: loop {
            tokio::select! {
                biased;
                _ = annulation_pose(&mut annulation) => {
                    // Annulation réelle (AD-3) : drop de la réponse = fermeture du TCP, aucun retry.
                    drop(flux);
                    acquitter_annulation(&session, &cle, &evt_tx, tour, texte_tour).await;
                    return;
                }
                frame = tokio::time::timeout(idle, flux.next()) => {
                    match frame {
                        Err(_) => {
                            erreur = Some(CauseEchec::Timeout); // idle écoulé PAR frame (AD-3).
                            break 'flux;
                        }
                        Ok(None) => break 'flux, // EOF : [DONE] absent → coupe inattendue honnête.
                        Ok(Some(Err(_))) => {
                            erreur = Some(CauseEchec::CoupeInattendue); // corps tronqué en pleine réponse.
                            break 'flux;
                        }
                        Ok(Some(Ok(octets))) => {
                            for f in parseur.pousser(&octets) {
                                match f {
                                    Frame::Done => {
                                        done = true;
                                        break 'flux;
                                    }
                                    Frame::Data(payload) => {
                                        if let Some(e) = erreur_depuis_payload(&payload) {
                                            erreur = Some(CauseEchec::ErreurFlux { code: e.code, message: e.message });
                                            break 'flux;
                                        }
                                        if let Ok(chunk) = serde_json::from_str::<ChunkFlux>(&payload) {
                                            if chunk.usage.is_some() {
                                                usage_pas = chunk.usage;
                                            }
                                            // Deltas `tool_calls` (E07, chemin natif uniquement —
                                            // AD-9) : fusionnés par index en fin de pas.
                                            for choix in &chunk.choices {
                                                deltas.extend(choix.delta.tool_calls.iter().cloned());
                                            }
                                            if let Some(fragment) = chunk.contenu() {
                                                if ttft_ms.is_none() {
                                                    // AD-20 : premier token CONTENT du tour — premier
                                                    // appel interne inclus.
                                                    ttft_ms = Some(debut.elapsed().as_millis() as u64);
                                                }
                                                texte_tour.push_str(fragment); // règle d'or : le partiel s'accumule toujours.
                                                texte_pas.push_str(fragment);
                                                // E5 garde de contamination : un handle relâché
                                                // n'émet plus de Delta.
                                                if !session.relache.load(Ordering::Relaxed) {
                                                    publier(
                                                        &evt_tx,
                                                        EngineEvent::Delta { session: cle.clone(), texte: fragment.to_owned() },
                                                    );
                                                }
                                            }
                                        }
                                        // JSON illisible : frame ignorée (parse défensif, esprit EDGE_CORRUPT).
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        if let Some(cause) = erreur {
            echouer(&session, &cle, &evt_tx, tour, cause, texte_tour).await;
            return;
        }
        if !done {
            // EOF sans `data: [DONE]` : connexion coupée en pleine réponse — partiel conservé.
            echouer(&session, &cle, &evt_tx, tour, CauseEchec::CoupeInattendue, texte_tour).await;
            return;
        }
        // Usage de CET appel interne cumulé honnêtement (AD-20 : chaque POST renvoie son prompt —
        // `turn_done.usage` = SOMME ; mode estimation-seule si aucun serveur ne l'émet, AD-6).
        if let Some(u) = usage_pas {
            usage_cumule = Some(usage_cumule_suivant(usage_cumule, u));
            // AD-21 point 4 — auto-calibration : `usage.prompt` ÷ estimation d'avant-envoi de
            // CET appel (messages assemblés + specs). Usage absent → pas de recalage ce pas-là
            // (jamais de faux comptage, AD-6).
            facteur = recalibrer_facteur(facteur, u.prompt_tokens, est_avant_envoi);
        }

        let tool_calls = fusionner_tool_calls(&deltas);
        if tool_calls.is_empty() {
            // Texte final SANS tool_calls : fin du tour utilisateur.
            break;
        }

        // --- Dispatch des tool_calls — interrupteur dur AD-10 : total des appels d'outils soumis
        // par tour (tous appels internes ET refus compris) ; dépassement = arrêt typé
        // `limite_outils` + `turn_error`, jamais un hang.
        let depart_appels = *session.compteur_appels.lock().unwrap_or_else(|e| e.into_inner());
        if depart_appels.saturating_add(tool_calls.len() as u32) > borne {
            let cause = CauseEchec::ErreurFlux {
                code: "limite_outils".to_owned(),
                message: format!("ce tour dépasse la borne de {borne} appels d'outils"),
            };
            echouer(&session, &cle, &evt_tx, tour, cause, texte_tour).await;
            return;
        }

        // `tool_call_id` serveur si présent, sinon id déterministe `call_<tour>_<appel>` : le
        // protocole OpenAI exige un `tool_call_id` par appel — un refus produit QUAND MÊME son
        // message `role:"tool"`, donc le fil re-POSTé reste valide.
        let ids: Vec<String> = tool_calls
            .iter()
            .enumerate()
            .map(|(i, call)| call.id.clone().unwrap_or_else(|| format!("call_{tour}_{}", depart_appels + i as u32 + 1)))
            .collect();

        // `assistant{tool_calls}` rejoint le contexte de travail — JAMAIS l'historique de session
        // (celui-ci ne porte que le texte final du tour ; la reprise relit des lignes `message`
        // texte). Les échanges restent ENTIERS (AD-20) : la compactage ne les coupe jamais.
        travail.push(MessageWire::assistant_outils(
            texte_pas.clone(),
            tool_calls
                .iter()
                .zip(ids.iter())
                .map(|(call, id)| MessageToolCallWire::fonction(id.clone(), call.nom.clone(), call.arguments.clone()))
                .collect(),
        ));

        // Exécution SÉQUENTIELLE dans l'ordre de venue (AD-9 : déterminisme du ledger, pas de
        // contention fs/process — coût assumé).
        for (i, call) in tool_calls.iter().enumerate() {
            let appel = depart_appels + i as u32 + 1;
            let id = ids[i].clone();
            let nom = call.nom.clone();
            let cible = cible_pour_ledger(&nom, &call.arguments);
            // E12 S1 (AD-22 point 4) — origine externe du NOM soumis : un outil namespaceé
            // `<serveur>__<outil>` d'un serveur configuré est EXTERNE dès l'appel (avant exécution) ;
            // `source` = `<serveur>/<outil>` citable (même texte que `tool_result.source`).
            let (externe_appele, source_appele) = match bmad_core::mcp::decomposer_namespace(&nom) {
                Some((serveur, outil)) if registre.mcp.serveur(serveur).is_some() => {
                    (Some(true), Some(format!("{serveur}/{outil}")))
                }
                _ => (None, None),
            };
            // E08-REQ-19 : `tool_call` AVANT exécution — Y COMPRIS les appels refusés par les
            // garde-fous : le couple `{tour, appel}` trace le refus. Le CONTENU n'entre jamais au
            // ledger : cible + tailles seulement (INV-3 — la trace vit sur disque, directement).
            let (ts, _) = maintenant_local();
            session.ledger.lock().unwrap_or_else(|e| e.into_inner()).ecrire(
                ts,
                Details::ToolCall {
                    tour,
                    appel,
                    tentative: Some(tentative),
                    // Revue E08 S3 : l'id EFFECTIF est consigné — repli déterministe
                    // `call_<tour>_<appel>` compris (serveur sans `id`), comme au fil re-POSTé.
                    id: Some(ids[i].clone()),
                    nom: nom.clone(),
                    cible: cible.clone(),
                    octets: Some(call.arguments.len() as u64),
                },
            );
            if !session.relache.load(Ordering::Relaxed) {
                publier(
                    &evt_tx,
                    EngineEvent::OutilAppele {
                        session: cle.clone(),
                        tour,
                        appel,
                        nom: nom.clone(),
                        cible: cible.clone(),
                        externe: externe_appele,
                        source: source_appele.clone(),
                    },
                );
            }

            // Point d'exécution UNIQUE (AD-11) : validation pure + classificateur destructeur
            // (S4 : suspension `ApprobationRequise`) + exécution bornée. `None` = annulation
            // (AD-15) : en plein script le processus est tué (kill_on_drop) ; en attente
            // d'approbation l'appel suspendu est tracé `annule` par le point d'exécution lui-même.
            let contexte = crate::outils::ContexteApprobation {
                session: &session,
                evt_tx: &evt_tx,
                cle: &cle,
                tour,
                appel,
                cible: &cible,
                script_tickets_py: &script_tickets_py,
                // E12 S1 (AD-22) — la voie MCP vit DANS le seam unique (`executer_appel`) ; le
                // taint du tour est porté ici : dès qu'un résultat externe est entré, tout appel
                // ultérieur du MÊME tour est classé destructeur (approbation AD-13).
                mcp: &registre.mcp,
                bornes_mcp: &bornes_mcp,
                taint: taint.as_deref(),
            };
            let sortie =
                crate::outils::executer_appel(&racine, &nom, &call.arguments, &whitelist, timeout_script, &mut annulation, &contexte)
                    .await;
            *session.compteur_appels.lock().unwrap_or_else(|e| e.into_inner()) = appel;
            let Some(sortie) = sortie else {
                acquitter_annulation(&session, &cle, &evt_tx, tour, texte_tour).await;
                return;
            };

            // `tool_result` APRÈS exécution/refus (AD-14) : la trace complète d'un appel = ses
            // DEUX lignes corrélées. Extrait borné, une ligne — jamais le contenu d'artefact.
            // E12 S1 (AD-22 point 4) : `externe`/`source` additifs — le CONTENU externe ne va pas
            // plus loin au ledger que l'extrait borné existant (règle AD-14).
            let externe = sortie.externe;
            let source = sortie.source.clone();
            let extrait: String = sortie.texte_modele.lines().next().unwrap_or("").chars().take(200).collect();
            let (ts, _) = maintenant_local();
            session.ledger.lock().unwrap_or_else(|e| e.into_inner()).ecrire(
                ts,
                Details::ToolResult {
                    tour,
                    appel,
                    tentative: Some(tentative),
                    nom: nom.clone(),
                    statut: sortie.statut.as_str().to_owned(),
                    cause: sortie.code.clone(),
                    octets: sortie.octets,
                    extrait: (!extrait.is_empty()).then(|| extrait.clone()),
                    externe: externe.then_some(true),
                    source: source.clone(),
                },
            );
            if !session.relache.load(Ordering::Relaxed) {
                publier(
                    &evt_tx,
                    EngineEvent::OutilTermine {
                        session: cle.clone(),
                        tour,
                        appel,
                        nom: nom.clone(),
                        statut: sortie.statut.as_str().to_owned(),
                        extrait,
                        externe: externe.then_some(true),
                        source: source.clone(),
                    },
                );
            }
            // E12 S1 (INV-2) — les transitions de cycle de vie MCP survenues pendant l'appel
            // (spawn paresseux `Actif`, arrêt `Arrete`) sont poussées ici (dédupliquées).
            pousser_etats_mcp(&registre, &evt_tx);
            // E08-REQ-09 : le résultat OU le refus typé est rendu au modèle comme résultat
            // d'outil — jamais un silence (le modèle peut corriger chemin/arguments).
            // E12 S1 (AD-22 point 4) — MARQUAGE DUR au fil : tout résultat externe part préfixé
            // du marqueur déterministe (le system prompt n'est PAS modifié) ; le taint du tour
            // est posé ICI — l'appel k qui produit le résultat n'est pas concerné, tout appel
            // ultérieur du MÊME tour exigera l'approbation explicite.
            let texte_fil = match &source {
                Some(src) => format!("{}{}", mcp::prefixe_non_fiable(src), sortie.texte_pour_modele()),
                None => sortie.texte_pour_modele(),
            };
            if externe {
                taint = source.clone();
            }
            travail.push(MessageWire::tool_result(id, texte_fil));
        }
        // Re-POST avec les échanges — le contexte re-assemblé est re-gaté au pas suivant
        // (AD-20/AD-21 : compactage re-évalué à CHAQUE appel interne).
    }

    // --- Fin de tour saine : UNE SEULE ligne `message{assistant}` avec TOUT le texte accumulé
    // à travers les appels internes (règle d'or) ; usage CUMULÉ + nombre d'appels (REQ-13).
    // `turn_done.budget` : relecture FINALE du registre APRÈS la boucle interne (fin de tour) —
    // pas le budget du dernier assemblage (les knobs ont pu changer en cours de tour).
    let budget = {
        let config_final = registre.config.lock().unwrap_or_else(|e| e.into_inner()).clone();
        knobs_assemblage(&config_final, &options).0
    };
    let duree = debut.elapsed().as_secs_f64().max(0.001);
    let tokens_est = est_tokens(&texte_tour);
    // AD-20 : `tok_s` = completion CUMULÉE ÷ durée totale du tour ; le compteur UI garde la
    // quantité « completion seule » (décision E06 n°3 — la somme ne change pas cette sémantique).
    let tok_s = usage_cumule.map(|u| u.completion_tokens as f64 / duree);
    let (ts, _) = maintenant_local();
    session.ledger.lock().unwrap_or_else(|e| e.into_inner()).ecrire(
        ts.clone(),
        Details::Message {
            role: "assistant".to_owned(),
            contenu: ContenuLedger::Texte(texte_tour.clone()),
            tour,
            tentative: Some(tentative),
            partiel: None,
            interrompu: None,
        },
    );
    // AE-1 : la réponse assistant rejoint l'historique de la session vivante au même titre qu'au
    // ledger — sinon le tour suivant repart sans les réponses du modèle. Vide ignoré, comme
    // `charger_historique` écarte les contenus vides à la relecture (esprit E2).
    if !texte_tour.is_empty() {
        session
            .historique
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(MessageWire::assistant(texte_tour.clone()));
    }
    session.ledger.lock().unwrap_or_else(|e| e.into_inner()).ecrire(
        ts,
        Details::TurnDone {
            usage: usage_cumule.map(|u| {
                bmad_core::UsageLedger { prompt: u.prompt_tokens, completion: u.completion_tokens, total: u.total_tokens }
            }),
            tokens_est,
            ttft_ms: ttft_ms.unwrap_or(0),
            tok_s,
            budget,
            appels: Some(appels_modele),
        },
    );
    // E5 garde de contamination : message + turn_done restent au ledger du vieux fichier
    // (honnêtes), mais un handle relâché n'émet plus `TourFini` vers l'UI.
    if !session.relache.load(Ordering::Relaxed) {
        publier(
            &evt_tx,
            EngineEvent::TourFini {
                session: cle.clone(),
                tour,
                usage: usage_cumule,
                tokens_est,
                ttft_ms: ttft_ms.unwrap_or(0),
                tok_s,
            },
        );
    }
}
/// AD-15 — efface l'émetteur du tour courant à la sortie de la tâche `tour` : entre deux tours la
/// session ne porte plus d'émetteur (`Annuler` = no-op honnête, VF-8) et plus aucun signal
/// résiduel ne peut subsister. RAII : tous les chemins terminaux le déclenchent. La génération
/// pinnée vérifie que l'émetteur stocké est BIEN celui de ce tour : un successeur déjà installé
/// (second `Envoyer` en vol) n'est jamais effacé par la garde du tour remplacé.
struct GardeEmetteurAnnulation {
    session: Arc<Session>,
    generation: u64,
}

impl Drop for GardeEmetteurAnnulation {
    fn drop(&mut self) {
        let mut stocke = self.session.annulation_tour.lock().unwrap_or_else(|e| e.into_inner());
        if stocke.as_ref().is_some_and(|(g, _)| *g == self.generation) {
            *stocke = None;
        }
    }
}

/// AD-15 — attend que l'annulation du tour soit posée. Un canal FERMÉ (émetteur remplacé par un
/// tour successeur : second `Envoyer` sur la même session pendant qu'un tour est en vol) n'est
/// PAS une annulation : la tâche continue — le tour remplacé se termine honnêtement (la sémantique
/// séquentielle héritée d'E06 tient : le verrou par tour serialise), jamais d'acquit fantôme.
/// Seul `send(true)` compte : plus aucun `send(false)` n'existe depuis AD-15.
async fn annulation_pose(annulation: &mut tokio::sync::watch::Receiver<bool>) {
    loop {
        match annulation.changed().await {
            Ok(()) => return, // le tour en vol la voit en select! (AD-3).
            Err(_) => std::future::pending::<()>().await, // canal fermé : plus de signal possible.
        }
    }
}

/// Issue d'échec d'un tour (règle d'or) : partiel écrit `message{partiel:true,interrompu:"erreur"}`
/// s'il existe, `turn_error` au ledger, puis [`EngineEvent::TourErreur`] — la ligne rouge de
/// l'UI se posera DESSOUS la bulle partielle, qui reste.
async fn echouer(
    session: &Arc<Session>,
    cle: &str,
    evt_tx: &mpsc::Sender<EngineEvent>,
    tour: u32,
    cause: CauseEchec,
    partiel: String,
) {
    let tentative = *session.tentative.lock().unwrap_or_else(|e| e.into_inner());
    let (ts, _) = maintenant_local();
    if !partiel.is_empty() {
        session.ledger.lock().unwrap_or_else(|e| e.into_inner()).ecrire(
            ts.clone(),
            Details::Message {
                role: "assistant".to_owned(),
                contenu: ContenuLedger::Texte(partiel.clone()),
                tour,
                tentative: Some(tentative),
                partiel: Some(true),
                interrompu: Some("erreur".to_owned()),
            },
        );
    }
    session.ledger.lock().unwrap_or_else(|e| e.into_inner()).ecrire(
        ts,
        Details::TurnError { cause: cause.code(), texte_recu: partiel.chars().count() },
    );
    // E5 garde de contamination : `turn_error` reste au ledger (honnête), mais un handle
    // relâché n'émet plus `TourErreur` vers l'UI — la ligne rouge ne se pose pas sur le chat relu.
    if !session.relache.load(Ordering::Relaxed) {
        publier(evt_tx, EngineEvent::TourErreur { session: cle.to_owned(), tour, cause });
    }
}

/// Acquit d'annulation (AD-3) : partiel écrit `message{partiel:true,interrompu:<marqueur>}` +
/// `turn_abort`, puis [`EngineEvent::TourAnnule`] — le bouton ne revient qu'à cet acquit.
/// Marqueur typé (AE-2) : `"app_exit"` si l'app se ferme en plein stream (`arret_app` posé par
/// `shutdown`), sinon `"user"` (annulation « ■ Arrêter » classique — comportement inchangé,
/// BUG-04).
async fn acquitter_annulation(
    session: &Arc<Session>,
    cle: &str,
    evt_tx: &mpsc::Sender<EngineEvent>,
    tour: u32,
    partiel: String,
) {
    let tentative = *session.tentative.lock().unwrap_or_else(|e| e.into_inner());
    let marque = if session.arret_app.load(Ordering::Relaxed) { "app_exit" } else { "user" };
    let (ts, _) = maintenant_local();
    if !partiel.is_empty() {
        session.ledger.lock().unwrap_or_else(|e| e.into_inner()).ecrire(
            ts.clone(),
            Details::Message {
                role: "assistant".to_owned(),
                contenu: ContenuLedger::Texte(partiel.clone()),
                tour,
                tentative: Some(tentative),
                partiel: Some(true),
                interrompu: Some(marque.to_owned()),
            },
        );
    }
    session.ledger.lock().unwrap_or_else(|e| e.into_inner()).ecrire(
        ts,
        Details::TurnAbort { texte_recu: partiel.chars().count() },
    );
    // E5 (Q1a) garde de contamination : l'acquit est écrit au vieux ledger (règle d'or), mais
    // un handle RELÂCHÉ (remplacé par une reprise) n'émet plus `TourAnnule` vers l'UI — le chat
    // relu à l'écran appartient à un autre fichier. Une annulation classique (`Annuler`) n'est
    // pas relâchée : son acquit UI part toujours (le bouton ne revient qu'à cet acquit, AD-3).
    if !session.relache.load(Ordering::Relaxed) {
        publier(evt_tx, EngineEvent::TourAnnule { session: cle.to_owned(), partiel });
    }
}

// --- Helpers de test et de diagnostic ----------------------------------------------------------------

/// Relit le ledger d'une session (tests et diagnostic — équivalent `cat` de l'acceptation).
pub fn lire_ledger(racine: &Path, session_id: &str) -> Vec<serde_json::Value> {
    let chemin = racine.join("_bmad-output").join("chat").join(format!("{session_id}.jsonl"));
    std::fs::read_to_string(chemin).map(|brut| bmad_core::lire_lignes(&brut)).unwrap_or_default()
}

// --- Tests unitaires purs (le reste : tests d'intégration stub SSE dans tests/) ----------------------

#[cfg(test)]
mod tests {
    use super::*;

    /// AD-6 — estimation conservative `ceil(car/3)`, comptée en CARACTÈRES (pas octets).
    #[test]
    fn estimation_tokens_ceil_sur_caracteres() {
        assert_eq!(est_tokens(""), 0);
        assert_eq!(est_tokens("a"), 1);
        assert_eq!(est_tokens("abc"), 1);
        assert_eq!(est_tokens("abcd"), 2);
        assert_eq!(est_tokens("éééé"), 2, "caractères, pas octets");
    }

    /// AD-21 point 4 — mesure corrigée : (messages + specs) × facteur ; auto-calibration clamp
    /// [1 ; 4] — jamais < 1 ; estimation nulle → pas de recalage (jamais de faux comptage).
    #[test]
    fn mesure_corrigee_et_calibration_bornes() {
        let msgs = vec![MessageWire::user("x".repeat(30))]; // est 10
        assert_eq!(est_corrige(&msgs, 0, 2.5), 25, "est × facteur initial");
        assert_eq!(est_corrige(&msgs, 6, 2.0), 32, "les specs outils entrent dans le compte");
        assert_eq!(recalibrer_facteur(2.5, 100, 10), 4.0, "clamp borne haute");
        assert_eq!(recalibrer_facteur(2.5, 5, 10), 1.0, "jamais en dessous de 1");
        assert_eq!(recalibrer_facteur(2.5, 20, 10), 2.0, "recalage nominal usage ÷ estimation");
        assert_eq!(recalibrer_facteur(3.0, 7, 0), 3.0, "estimation nulle → pas de recalage");
    }

    /// Décision Gilles 2026-12-28 (option D) — l'erreur `budget` nomme la cause réelle, au
    /// facteur courant : schémas seuls (19 MCP + 2 web : 22 929 est. ×2,5 = 57 322) → schémas +
    /// tip décocher/relever ; messages seuls → cœur ; cumul → cumul, jamais un faux « cœur ».
    #[test]
    fn message_erreur_budget_specs_fixes_et_coeur() {
        let m = message_erreur_budget(16_384, 22_929, 26, 19, 2, 2.5, 12);
        assert!(m.contains("26 outils publiés"), "{m}");
        assert!(m.contains("19 MCP, 2 recherche web"), "comptage séparé MCP/web : {m}");
        assert!(m.contains("57322"), "coût corrigé nommé : {m}");
        assert!(m.contains("16384"), "budget nommé : {m}");
        assert!(m.contains("Réglages > Serveurs MCP"), "tip décocher : {m}");
        assert!(m.contains("Le compactage ne peut rien retirer"), "honnêteté sur le compactage : {m}");
        // Schémas seuls, aucun MCP ni web (outils cœur uniquement) : tip budget seul.
        let coeur_outils = message_erreur_budget(16_384, 20_000, 5, 0, 0, 1.0, 10);
        assert!(coeur_outils.contains("20000"), "{coeur_outils}");
        assert!(coeur_outils.contains("×1"), "facteur non défaut rendu : {coeur_outils}");
        assert!(!coeur_outils.contains("Serveurs MCP"), "pas de faux tip MCP : {coeur_outils}");
        // Messages seuls au-dessus du budget : cœur, coût CORRIGÉ (20 000 × 2,5 = 50 000).
        let coeur = message_erreur_budget(16_384, 1_000, 5, 0, 0, 2.5, 20_000);
        assert!(coeur.contains("Cœur incompactable"), "{coeur}");
        assert!(coeur.contains("50000"), "coût corrigé des messages : {coeur}");
        // Cumul : schémas 10 000 + messages 10 000 (×1) > 16 384, ni l'un ni l'autre seul.
        let cumul = message_erreur_budget(16_384, 10_000, 5, 0, 0, 1.0, 10_000);
        assert!(cumul.starts_with("Schémas"), "variante cumul : {cumul}");
        assert!(!cumul.contains("Cœur incompactable"), "pas de faux cœur sur un cumul : {cumul}");
        // Borne : schémas exactement au budget → cumul, pas schémas seuls.
        let borne = message_erreur_budget(16_384, 16_384, 5, 0, 0, 1.0, 10);
        assert!(borne.starts_with("Schémas"), "égalité = cumul : {borne}");
        assert!(!borne.contains("Le compactage ne peut rien retirer"), "pas de fausse variante schémas à l'égalité : {borne}");
    }

    /// AD-20/AD-21 — délestage : les paires textuelles les plus anciennes sautent d'abord (comptes
    /// CORRIGÉS) ; la tête `system` et le message courant ne sont JAMAIS lâchés ; les échanges
    /// (`assistant{tool_calls}` + `role:"tool"`) ne sont ni coupés ni retirés.
    #[test]
    fn delestage_paires_anciennes_echanges_intacts() {
        let system = MessageWire { role: "system".to_owned(), content: ContenuWire::Texte("sys".to_owned()), tool_calls: None, tool_call_id: None };
        let echange = vec![
            MessageWire::assistant_outils("", vec![MessageToolCallWire::fonction("c1", "read_file", "{}")]),
            MessageWire::tool_result("c1", "R".repeat(30)),
        ];
        let mut contexte = vec![system];
        for (u, a) in [("A", "B"), ("C", "D")] {
            contexte.push(MessageWire::user(u.repeat(3_000)));
            contexte.push(MessageWire::assistant(a.repeat(3_000)));
        }
        contexte.extend(echange.clone());
        contexte.push(MessageWire::user("question courante".to_owned()));
        let atteint = delestage(&mut contexte, 0, 100, 2.5, false);
        assert!(atteint, "la cible est atteinte par le délestage seul");
        assert_eq!(contexte[0].texte(), "sys", "tête system jamais lâchée");
        assert_eq!(contexte.last().unwrap().texte(), "question courante", "message courant jamais lâché");
        assert!(
            !contexte.iter().any(|m| m.texte().starts_with('A') || m.texte().starts_with('B') || m.texte().starts_with('C') || m.texte().starts_with('D')),
            "les paires anciennes sont lâchées"
        );
        assert!(contexte.iter().any(|m| m.role == "tool"), "échange en vol conservé ENTIER (AD-20)");
    }

    /// AD-21 — progression monotone du délestage : chaque passe réduit strictement le compte
    /// corrigé ; terminaison bornée sur le cœur (system + dernier message) ; une passe supplémentaire
    /// sur un cœur épuisé est un no-op (jamais de boucle).
    #[test]
    fn progression_monotone_delestage() {
        let system = MessageWire { role: "system".to_owned(), content: ContenuWire::Texte("sys".to_owned()), tool_calls: None, tool_call_id: None };
        let mut contexte = vec![system];
        for i in 0..50 {
            contexte.push(MessageWire::user(format!("u{i}{}", "x".repeat(3_000))));
            contexte.push(MessageWire::assistant(format!("a{i}{}", "x".repeat(3_000))));
        }
        let avant = est_corrige(&contexte, 0, 2.5);
        // Cible inatteignable : le délestage épuise le retiretable et s'arrête sur le cœur.
        assert!(!delestage(&mut contexte, 0, 10, 2.5, false));
        let apres = est_corrige(&contexte, 0, 2.5);
        assert!(apres < avant, "progression stricte");
        assert_eq!(contexte.len(), 2, "terminaison bornée sur le cœur : system + dernier message");
        // Deuxième passe sur cœur épuisé : no-op honnête, jamais de boucle.
        delestage(&mut contexte, 0, 10, 2.5, false);
        assert_eq!(contexte.len(), 2);
    }

    /// AD-20/AD-21 — point de coupe du résumé : la queue récente verbatim est choisie par
    /// UNITÉS D'ÉCHANGE COMPLÈTES ; la coupe ne tombe jamais au milieu d'un échange
    /// `tool_calls`/`tool` ; pas de partie ancienne → `None` (rien à résumer).
    #[test]
    fn point_de_coupe_echanges_entiers() {
        let system = MessageWire { role: "system".to_owned(), content: ContenuWire::Texte("sys".to_owned()), tool_calls: None, tool_call_id: None };
        // 9 messages : system + 3 paires + échange OUTIL — la coupe brute (len-6 = 3) tomberait
        // AU MILIEU de l'échange (index 3 = assistant{tool_calls}).
        let mut contexte = vec![system.clone()];
        for i in 0..3 {
            contexte.push(MessageWire::user(format!("u{i}")));
            contexte.push(MessageWire::assistant(format!("a{i}")));
        }
        contexte.push(MessageWire::assistant_outils("", vec![MessageToolCallWire::fonction("c1", "read_file", "{}")]));
        contexte.push(MessageWire::tool_result("c1", "resultat"));
        contexte.push(MessageWire::user("u2b".to_owned()));
        contexte.push(MessageWire::assistant("a2b".to_owned()));
        let coupe = point_de_coupe_resume(&contexte).expect("il existe une partie ancienne");
        let plages = plages_echanges(&contexte);
        assert!(!dans_echange(coupe, &plages), "la coupe ne tombe JAMAIS au milieu d'un échange");
        // L'échange entier (assistant + tool) est dans la queue verbatim.
        assert!(contexte[coupe..].iter().any(|m| m.role == "tool"), "échange complet dans la queue verbatim");
        assert!(contexte[coupe..].iter().any(|m| m.role == "assistant" && m.tool_calls.is_some()));
        // La partie ancienne contient au moins une paire textuelle.
        assert!(contexte[1..coupe].iter().any(|m| m.role == "user"));
        // Tout récent (queue ≥ contexte) → pas de partie ancienne.
        let court = vec![system, MessageWire::user("q".to_owned())];
        assert_eq!(point_de_coupe_resume(&court), None);
    }

    /// AD-21 — délestage GARDÉ (phase 1 de l'hybride) : les paires anciennes sautent d'abord,
    /// mais la DERNIÈRE unité de la partie ancienne est PRÉSERVÉE pour le résumé (pas de perte
    /// d'historique aveugle) ; le durcissement non gardé, lui, l'épuise jusqu'au cœur.
    #[test]
    fn delestage_garde_partie_ancienne_pour_resume() {
        let system = MessageWire { role: "system".to_owned(), content: ContenuWire::Texte("sys".to_owned()), tool_calls: None, tool_call_id: None };
        let mut contexte = vec![system];
        // Deux petites paires anciennes + une GROSSE paire ancienne + queue de 6 messages.
        contexte.push(MessageWire::user("petit-u1".to_owned()));
        contexte.push(MessageWire::assistant("petit-a1".to_owned()));
        contexte.push(MessageWire::user("petit-u2".to_owned()));
        contexte.push(MessageWire::assistant("petit-a2".to_owned()));
        contexte.push(MessageWire::user("G".repeat(3_000)));
        contexte.push(MessageWire::assistant("G".repeat(3_000)));
        for i in 0..6 {
            contexte.push(MessageWire::user(format!("q{i}")));
        }
        // Mode gardé, cible inatteignable : les petites paires sautent, la GROSSE paire est
        // PRÉSERVÉE (dernière unité ancienne) — le résumé aura quelque chose à résumer.
        assert!(!delestage(&mut contexte, 0, 10, 2.5, true));
        assert!(contexte.iter().any(|m| m.texte().starts_with("GG") || m.texte().len() == 3_000), "grosse paire préservée");
        assert!(!contexte.iter().any(|m| m.texte().contains("petit")), "petites paires lâchées");
        // Durcissement (non gardé), cible inatteignable : épuise jusqu'au cœur — terminaison
        // bornée (le résumé a eu son unité ; le durcissement, lui, ne ménage plus rien).
        assert!(!delestage(&mut contexte, 0, 2, 2.5, false));
        assert_eq!(contexte.len(), 2, "cœur : system + dernier message");
    }

    /// AD-21 — cœur incompactable : system seul (ou message courant seul) au-dessus du budget →
    /// le délestage n'atteint jamais la cible, il n'y a pas de point de coupe, et le cœur est
    /// préservé intact (l'arrêt typé `budget` leur est réservé).
    #[test]
    fn noyau_incompactable() {
        let system_geant = MessageWire { role: "system".to_owned(), content: ContenuWire::Texte("x".repeat(30_000)), tool_calls: None, tool_call_id: None };
        // System seul au-dessus du budget.
        let mut contexte = vec![system_geant, MessageWire::user("q".repeat(30))];
        assert!(!delestage(&mut contexte, 0, 100, 2.5, false), "cible inatteignable — rien de retiretable");
        assert_eq!(contexte.len(), 2, "system et message courant préservés");
        assert_eq!(point_de_coupe_resume(&contexte), None, "pas de partie ancienne à résumer");
        // Message courant seul au-dessus du budget : préservé par le délestage, le cœur sera
        // détecté par l'appelant (compte corrigé > budget → arrêt typé).
        let mut contexte2 = vec![
            MessageWire { role: "system".to_owned(), content: ContenuWire::Texte("sys".to_owned()), tool_calls: None, tool_call_id: None },
            MessageWire::user("x".repeat(30_000)),
        ];
        assert!(!delestage(&mut contexte2, 0, 100, 2.5, false));
        assert_eq!(contexte2.len(), 2, "le message courant n'est JAMAIS lâché");
        // Le résumé préserve le prompt system de l'agent et libelle le résumé.
        let resume = appliquer_resume(&contexte2, 1, "MON-RÉSUMÉ");
        assert_eq!(resume[0].texte(), "sys");
        assert_eq!(resume[1].role, "system");
        assert!(resume[1].texte().contains("résumé compacté de l'historique ancien"));
        assert!(resume[1].texte().contains("MON-RÉSUMÉ"));
        assert_eq!(resume[2].texte(), "x".repeat(30_000), "queue verbatim intacte");
    }

    /// Session-id : format `<YYYYMMDD-HHMMSS>-<4hex>`, unique au sein du process (compteur).
    #[test]
    fn session_id_format_et_unique() {
        let registre = Registre::nouveau(PathBuf::from("/tmp"));
        let a = nouveau_session_id(&registre);
        let b = nouveau_session_id(&registre);
        assert_ne!(a, b);
        let (partie, suffixe) = a.rsplit_once('-').unwrap();
        assert_eq!(partie.len(), 15, "YYYYMMDD-HHMMSS");
        assert_eq!(suffixe.len(), 4);
        assert!(partie.chars().all(|c| c.is_ascii_digit() || c == '-'));
    }

    /// E11 S2 (AD-21) — précédence du helper PUR : surcharges de TEST > config app > défauts du
    /// contrat ; seuil %/100 validé (0 ; 1] sinon défaut ; budget ≥ 1 sinon défaut — clamp
    /// silencieux, jamais de panique.
    #[test]
    fn knobs_assemblage_precedence_et_clamps() {
        let vide = Config::default();
        let options_vide = OptionsMoteur::default();
        // Défets du contrat AD-21 : 16 384 / 93,75 % / Hybride / Activé.
        let (budget, seuil, methode, automatisme) = knobs_assemblage(&vide, &options_vide);
        assert_eq!(budget, BUDGET_TOKENS);
        assert!((seuil - SEUIL_COMPACTAGE_DEFAUT).abs() < f64::EPSILON);
        assert_eq!(methode, MethodeCompactage::Hybride);
        assert!(automatisme);

        // Config app (knobs `Configurer`) au-dessus des défauts.
        let config = Config {
            budget_calibre: Some(8_000),
            seuil_compactage_pct: Some(60.0),
            methode_compactage: Some(MethodeCompactage::DelestageSeul),
            automatisme_compactage: Some(false),
            ..Config::default()
        };
        let (budget, seuil, methode, automatisme) = knobs_assemblage(&config, &options_vide);
        assert_eq!(budget, 8_000);
        assert!((seuil - 0.60).abs() < f64::EPSILON, "pourcentage converti en fraction");
        assert_eq!(methode, MethodeCompactage::DelestageSeul);
        assert!(!automatisme);

        // Surcharges de TEST au-dessus de la config.
        let options = OptionsMoteur {
            budget_tokens: Some(4_000),
            seuil_compactage: Some(0.5),
            methode_compactage: Some(MethodeCompactage::Hybride),
            automatisme_compactage: Some(true),
            ..Default::default()
        };
        let (budget, seuil, methode, automatisme) = knobs_assemblage(&config, &options);
        assert_eq!(budget, 4_000);
        assert!((seuil - 0.5).abs() < f64::EPSILON);
        assert_eq!(methode, MethodeCompactage::Hybride);
        assert!(automatisme);

        // Invalides silencieux : budget ≤ 0 config → défaut ; seuil hors (0 ; 1] → défaut ;
        // NaN → défaut (jamais de panique, jamais de saturation à 0).
        let config_invalide = Config {
            budget_calibre: Some(0),
            seuil_compactage_pct: Some(0.0),
            ..Config::default()
        };
        let (budget, seuil, _, _) = knobs_assemblage(&config_invalide, &options_vide);
        assert_eq!(budget, BUDGET_TOKENS);
        assert!((seuil - SEUIL_COMPACTAGE_DEFAUT).abs() < f64::EPSILON);
        let config_nan = Config { seuil_compactage_pct: Some(f64::NAN), ..Config::default() };
        let (_, seuil, _, _) = knobs_assemblage(&config_nan, &options_vide);
        assert!((seuil - SEUIL_COMPACTAGE_DEFAUT).abs() < f64::EPSILON, "NaN → défaut");
        let config_hors_plage = Config { seuil_compactage_pct: Some(101.0), ..Config::default() };
        let (_, seuil, _, _) = knobs_assemblage(&config_hors_plage, &options_vide);
        assert!((seuil - SEUIL_COMPACTAGE_DEFAUT).abs() < f64::EPSILON, "101 % → hors (0 ; 1] → défaut");
    }

    /// Horodatage local : ISO 8601 avec décalage ±HH:MM, parsable structurellement.
    #[test]
    fn ts_local_iso8601() {
        let (ts, brut) = maintenant_local();
        // YYYY-MM-DDThh:mm:ss±HH:MM — 25 caractères exacts.
        assert_eq!(ts.len(), 25, "{ts}");
        assert_eq!(&ts[4..5], "-");
        assert_eq!(&ts[7..8], "-");
        assert_eq!(&ts[10..11], "T");
        let decalage = &ts[19..];
        assert!(decalage.starts_with('+') || decalage.starts_with('-'), "{ts}");
        assert_eq!(decalage.len(), 6, "±HH:MM — {ts}");
        assert_eq!(brut.len(), 15, "<YYYYMMDD-HHMMSS> — {brut}");
    }

    #[test]
    fn reference_image_deterministe_et_copie_par_reference() {
        let dir = std::env::temp_dir().join(format!("bmad-img-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let r = reference_image(&[0x89, b'P', b'N', b'G', 1, 2, 3], "image/png").unwrap();
        assert!(r.ends_with(".png") && r.len() == 64 + 4);
        let parts = copier_images(&dir, "sess1", &[PartEnvoyee::Texte("x".into()), PartEnvoyee::Image(ImageEnvoyee { octets: vec![0x89, b'P', b'N', b'G', 1, 2, 3], mime: "image/png".into() })]).unwrap();
        assert_eq!(parts[1].reference.as_deref(), Some(r.as_str()));
        assert!(dir.join("_bmad-output/chat/sess1").join(&r).exists());
        assert!(copier_images(&dir, "sess1", &[PartEnvoyee::Image(ImageEnvoyee { octets: vec![], mime: "video/mp4".into() })]).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
    #[test]
    fn est_message_compte_image_1024() {
        let m = MessageWire::user_parts(vec![PartWire::text("abc"), PartWire::image_url("data:image/png;base64,AA")]);
        assert!(est_message(&m) >= COUT_IMAGE_TOKENS);
    }
    #[test]
    fn encode_base64_vecteurs_mod_3() {
        assert_eq!(encode_base64(&[]), "");
        assert_eq!(encode_base64(&[0x41]), "QQ==");
        assert_eq!(encode_base64(&[0x41, 0x42]), "QUI=");
        assert_eq!(encode_base64(&[0x41, 0x42, 0x43]), "QUJD");
        assert_eq!(encode_base64(&[0x41, 0x42, 0x43, 0x44]), "QUJDRA==");
    }
    #[test]
    fn copier_images_bornes_et_traversal() {
        let dir = std::env::temp_dir().join(format!("bmad-img-borne-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let png = vec![0x89, b'P', b'N', b'G', 1];
        // mismatch MIME/octets
        assert!(copier_images(&dir, "s", &[PartEnvoyee::Image(ImageEnvoyee { octets: png.clone(), mime: "image/jpeg".into() })]).is_err());
        // traversal session_id
        assert!(copier_images(&dir, "../evil", &[PartEnvoyee::Image(ImageEnvoyee { octets: png.clone(), mime: "image/png".into() })]).is_err());
        // trop lourde
        let mut gros = png.clone(); gros.resize(MAX_IMAGE_OCTETS + 1, 0);
        assert!(copier_images(&dir, "s", &[PartEnvoyee::Image(ImageEnvoyee { octets: gros, mime: "image/png".into() })]).is_err());
        // rollback: première OK, seconde invalide -> aucune fichier orphelin
        assert!(copier_images(&dir, "s", &[PartEnvoyee::Image(ImageEnvoyee { octets: png.clone(), mime: "image/png".into() }), PartEnvoyee::Image(ImageEnvoyee { octets: vec![1], mime: "image/png".into() })]).is_err());
        assert!(!dir.join("_bmad-output/chat/s").exists() || std::fs::read_dir(dir.join("_bmad-output/chat/s")).unwrap().next().is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }
    #[test]
    fn charger_historique_parts_role_et_image_absente() {
        let dir = std::env::temp_dir().join(format!("bmad-hist-{}", std::process::id()));
        let d = dir.join("_bmad-output/chat/s1"); std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("a.png"), vec![0x89, b'P', b'N', b'G']).unwrap();
        let lignes = vec![
            serde_json::json!({"kind":"message","role":"user","contenu":[{"type":"text","text":"regarde"},{"type":"image","ref":"a.png"},{"type":"image","ref":"absent.png"}],"tour":1}),
            serde_json::json!({"kind":"message","role":"assistant","contenu":[{"type":"text","text":"vu"},{"type":"image","ref":"a.png"}],"tour":1}),
        ];
        let (hist, _) = charger_historique_racine(&lignes, Some(&dir), "s1");
        assert_eq!(hist.len(), 2);
        assert_eq!(hist[0].role, "user"); assert_eq!(hist[0].nb_images(), 1); assert_eq!(hist[0].texte(), "regarde");
        assert_eq!(hist[1].role, "assistant"); assert_eq!(hist[1].texte(), "vu"); assert_eq!(hist[1].nb_images(), 0);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
