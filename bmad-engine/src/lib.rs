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
pub mod outils;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use bmad_core::{
    ecrire_ligne, erreur_depuis_payload, fusionner_tool_calls, read_skill, ParseurSse, ChunkFlux, Details,
    Frame, Ligne, MessageToolCallWire, MessageWire, RequeteTour, ToolCallDeltaWire, Usage,
};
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

// --- Contrat public : commandes UI → moteur, événements moteur → UI --------------------------------

/// Commandes du shell au moteur (canal std NON borné — le borné 32 d'AD-2 est le canal tokio
/// interne ; backpressure réelle par blocage du pont).
#[derive(Debug, Clone)]
pub enum EngineCommand {
    /// Configuration d'inférence effectif (miroir des Réglages : url/clé/timeout_s). Le shell la
    /// renvoie au boot et à chaque édition — le moteur ne lit JAMAIS la config app lui-même.
    Configurer { url: String, cle: String, timeout_s: u64 },
    /// Prépare la session du panneau ; le handle et `session_start` ne naissent qu'AU PREMIER
    /// ENVOI (flux UX étape 5) — l'ouverture du panneau ne crée rien (INV-1).
    /// `reprise: Some(<id fichier>)` (S2, contrat « Reprendre ») : le premier envoi CONTINUE le
    /// MÊME fichier ledger — historique chargé des lignes `message`, append au fichier, nouveau
    /// `session_start` à la renaissance du handle (AD-5). Zéro appel réseau avant `Envoyer` (INV-1).
    OuvrirSession { session: String, agent: String, modele: String, reprise: Option<String> },
    /// Un tour : assemblage → gate budget → POST SSE. `texte: None` = « Réessayer » le tour en
    /// cours (même `tour`, `tentative`+1, message utilisateur jamais dupliqué — AD-3).
    Envoyer { session: String, texte: Option<String> },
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
    OutilAppele { session: String, tour: u32, appel: u32, nom: String, cible: String },
    /// E08 S3 (AD-14, additif) — résultat/refus d'un appel d'outil. `statut` : `ok` /
    /// `refus_garde_fou` / `refus_utilisateur` / `erreur` / `timeout` ; `extrait` borné, une ligne.
    OutilTermine { session: String, tour: u32, appel: u32, nom: String, statut: String, extrait: String },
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
    /// Surcharge du script FIXÉ de `update_state` médiatisé (E08 S4, AD-13) ; `None` =
    /// [`crate::outils::SCRIPT_TICKETS_PY_DEFAUT`] (`_bmad/method/scripts/tickets.py`). Les
    /// tests surchargent avec un script factice sous racine temp ; le modèle ne choisit jamais
    /// le script ni le chemin (argv fixé par le moteur).
    pub script_tickets_py: Option<String>,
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
}

impl Default for Config {
    fn default() -> Self {
        Self { url: String::new(), cle: String::new(), timeout_s: 30 }
    }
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
}

struct Registre {
    racine: PathBuf,
    config: Mutex<Config>,
    sessions: Mutex<HashMap<String, Arc<Session>>>,
    attente: Mutex<HashMap<String, AttenteSession>>,
    compteur: AtomicU32,
}

impl Registre {
    fn nouveau(racine: PathBuf) -> Self {
        Self {
            racine,
            config: Mutex::default(),
            sessions: Mutex::default(),
            attente: Mutex::default(),
            compteur: AtomicU32::new(0),
        }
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

    fn ecrire(&mut self, ts: String, details: Details) {
        let ligne = ecrire_ligne(&Ligne::nouvelle(ts, details));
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
            EngineCommand::Configurer { url, cle, timeout_s } => {
                *registre.config.lock().unwrap_or_else(|e| e.into_inner()) = Config { url, cle, timeout_s };
            }
            EngineCommand::Souscrire => {
                publier(&evt_tx, EngineEvent::Vivacite { sessions: registre.vivacite() });
            }
            EngineCommand::OuvrirSession { session, agent, modele, reprise } => {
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
                        publier(&evt_tx, EngineEvent::Vivacite { sessions: registre.vivacite() });
                    }
                }
                registre
                    .attente
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .insert(session, AttenteSession { agent, modele, reprise, texte_en_attente: None });
            }
            EngineCommand::Envoyer { session, texte } => {
                let Some(state) = preparer_envoi(&registre, &session, texte, &evt_tx) else { continue };
                let config = registre.config.lock().unwrap_or_else(|e| e.into_inner()).clone();
                // AD-15 — watch FRAIS par tour : créé ici, synchronement, avant le premier poll
                // possible de la tâche — un `Annuler` drainé avant ce poll ne peut plus être
                // écrasé (EC-1 réglé par construction). La génération identifie l'émetteur :
                // un tour successeur remplace le précédent sans que sa garde (ni son canal
                // fermé) ne puisse lui nuire.
                let generation = state.generation_annulation.fetch_add(1, Ordering::Relaxed) + 1;
                let (annulation_tx, annulation_rx) = tokio::sync::watch::channel(false);
                *state.annulation_tour.lock().unwrap_or_else(|e| e.into_inner()) = Some((generation, annulation_tx));
                tokio::spawn(tour(state, session, config, registre.racine.clone(), evt_tx.clone(), options.clone(), annulation_rx, generation));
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
                shutdown(&registre, &evt_tx).await;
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
async fn shutdown(registre: &Registre, evt_tx: &mpsc::Sender<EngineEvent>) {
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
    publier(evt_tx, EngineEvent::Vivacite { sessions: Vec::new() });
}

/// Charge l'historique d'une reprise (S2 « Reprendre ») depuis les lignes relues du ledger :
/// lignes `message` SEULES, dans l'ordre du fichier (le system prompt est EXCLU — assemblé à
/// chaque tour) ; `tour_max` = dernier tour vu (le prochain envoi continue la numérotation).
/// Lignes corrompues déjà écartées par `lire_lignes` ; message sans rôle écarté isolément.
fn charger_historique(lignes: &[serde_json::Value]) -> (Vec<MessageWire>, u32) {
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
        // E2 : ignorer lignes sans contenu textuel.
        let contenu = ligne.get("contenu").and_then(|c| c.as_str()).unwrap_or("");
        if contenu.is_empty() {
            continue;
        }
        historique.push(MessageWire { role: role.to_owned(), content: contenu.to_owned(), tool_calls: None, tool_call_id: None });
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
fn preparer_envoi(
    registre: &Registre,
    session: &str,
    texte: Option<String>,
    evt_tx: &mpsc::Sender<EngineEvent>,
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
                let (historique, tour_init) = charger_historique(&bmad_core::lire_lignes(&brut));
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
            approbation: Mutex::new(None), // E08 S4 (AD-13) : un seul slot d'attente par session.
            ledger, // déjà un `Mutex<LedgerWriter>` (writer sérialisé par session).
        });
        registre.sessions.lock().unwrap_or_else(|e| e.into_inner()).insert(session.to_owned(), state.clone());
        // Le handle est né : l'UI l'apprend ici, suivie du snapshot de vivacité (dots live — AD-5/INV-2).
        publier(evt_tx, EngineEvent::SessionCreee { session: session.to_owned(), id, agent: attente.agent });
        publier(evt_tx, EngineEvent::Vivacite { sessions: registre.vivacite() });
    }

    let state = registre.sessions.lock().unwrap_or_else(|e| e.into_inner()).get(session)?.clone();

    match texte {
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
                    contenu: texte,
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

/// Assemblage E08 S3 (AD-20) : system + historique tronqué par paires anciennes + ÉCHANGES
/// OUTILS EN VOL TOUJOURS ENTIERS (jamais tronqués — couper un `assistant{tool_calls}` de ses
/// résultats `tool` violerait le protocole OpenAI). `None` = fil complet (échanges compris) au-
/// dessus du budget → arrêt typé `budget` à l'appelant. Le gate s'applique à CHAQUE appel interne.
fn assembler_tour(historique: &[MessageWire], system: &str, en_vol: &[MessageWire], budget: usize) -> Option<Vec<MessageWire>> {
    // Revue E08 S3 : le gate budget doit VOIR les `arguments` des `tool_calls` (jusqu'à 256 KiB
    // chacun) — sinon un `write_artifact` volumineux en vol n'entre jamais dans `total` et
    // l'arrêt typé `budget` (AD-20/REQ-12) ne se déclencherait pas.
    let est = |m: &MessageWire| {
        let args: usize =
            m.tool_calls.as_ref().map(|calls| calls.iter().map(|c| est_tokens(&c.function.arguments)).sum()).unwrap_or(0);
        est_tokens(&m.content) + args
    };
    let mut historique = historique.to_vec();
    let total_en_vol: usize = en_vol.iter().map(est).sum();
    let mut total = est_tokens(system) + total_en_vol + historique.iter().map(est).sum::<usize>();
    while total > budget && historique.len() >= 2 {
        let a = historique.remove(0);
        let b = historique.remove(0);
        total -= est(&a) + est(&b);
    }
    // Dépassé même après troncature (system seul, échanges en vol seuls, ou message courant
    // seul au-dessus du budget) : arrêt honnête — idiom E06 préservé (test
    // `branche_budget_tour_echoue_type`).
    if total > budget {
        return None;
    }
    let mut messages =
        vec![MessageWire { role: "system".to_owned(), content: system.to_owned(), tool_calls: None, tool_call_id: None }];
    messages.extend(historique);
    messages.extend(en_vol.iter().cloned());
    Some(messages)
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
    let budget = options.budget_tokens.unwrap_or(BUDGET_TOKENS);
    let timeout_script = options.timeout_script.unwrap_or(crate::outils::TIMEOUT_SCRIPT_DEFAUT);
    // E08 S4 (AD-13) — script FIXÉ de `update_state` médiatisé : le modèle ne choisit jamais ni
    // le script ni le chemin (surcharge de test via `OptionsMoteur::script_tickets_py`).
    let script_tickets_py =
        options.script_tickets_py.clone().unwrap_or_else(|| crate::outils::SCRIPT_TICKETS_PY_DEFAUT.to_owned());
    let whitelist: Vec<String> = options
        .whitelist_scripts
        .clone()
        .unwrap_or_else(|| WHITELIST_SCRIPTS.iter().map(|s| (*s).to_string()).collect());

    let system = system_prompt(&racine, &session.agent);
    let historique = session.historique.lock().unwrap_or_else(|e| e.into_inner()).clone();
    // AD-20 : gate budget sur le fil complet DÉJÀ avant le premier POST (system prompt seul au-
    // dessus du budget = erreur honnête, cas quasi impossible en P3 — idiom existant préservé).
    if assembler_tour(&historique, &system, &[], budget).is_none() {
        let cause = CauseEchec::ErreurFlux {
            code: "budget".to_owned(),
            message: format!("le contexte dépasse le budget provisoire de {budget} tokens estimés"),
        };
        echouer(&session, &cle, &evt_tx, tour, cause, String::new()).await;
        return;
    }

    if session.modele.is_empty() {
        let cause = CauseEchec::ErreurFlux {
            code: "modele_non_choisi".to_owned(),
            message: "aucun modèle n'est encore choisi (Réglages → Serveur d'inférence)".to_owned(),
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
    // (règle d'or — une seule ligne `message{assistant}` en fin de tour), échanges outils en vol
    // (TOUJOURS entiers, AD-20), usage cumulé et nombre d'appels modèle internes (AD-20/REQ-13).
    let mut texte_tour = String::new();
    let mut en_vol: Vec<MessageWire> = Vec::new();
    let mut usage_cumule: Option<Usage> = None;
    let mut ttft_ms: Option<u64> = None;
    let mut appels_modele = 0u32;

    loop {
        // AD-20 : gate budget sur le fil complet à CHAQUE appel interne — les échanges en vol
        // sont conservés ENTIERS par `assembler_tour` (jamais tronqués) ; dépassement = arrêt
        // typé `budget` (idiome existant, code déjà citable) — jamais un hang.
        let Some(messages) = assembler_tour(&historique, &system, &en_vol, budget) else {
            let cause = CauseEchec::ErreurFlux {
                code: "budget".to_owned(),
                message: format!("le contexte dépasse le budget provisoire de {budget} tokens estimés (échanges outils en vol compris)"),
            };
            echouer(&session, &cle, &evt_tx, tour, cause, texte_tour).await;
            return;
        };
        appels_modele += 1;

        // Chaque appel interne ré-entre en phase connexion bornée (AD-16) — et porte `tools[]`
        // (AD-9 : whitelist Annexe A, uniquement ces 5 outils, E08-REQ-03).
        let mut requete = client.post(&url).json(&RequeteTour::avec_tools(session.modele.clone(), messages, specs_outils()));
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
            usage_cumule = Some(match usage_cumule {
                None => u,
                Some(c) => Usage {
                    prompt_tokens: c.prompt_tokens + u.prompt_tokens,
                    completion_tokens: c.completion_tokens + u.completion_tokens,
                    total_tokens: c.total_tokens + u.total_tokens,
                },
            });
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

        // `assistant{tool_calls}` rejoint le fil EN VOL — jamais l'historique de session (celui-ci
        // ne porte que le texte final du tour ; la reprise relit des lignes `message` texte).
        en_vol.push(MessageWire::assistant_outils(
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
                    EngineEvent::OutilAppele { session: cle.clone(), tour, appel, nom: nom.clone(), cible: cible.clone() },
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
                    },
                );
            }
            // E08-REQ-09 : le résultat OU le refus typé est rendu au modèle comme résultat
            // d'outil — jamais un silence (le modèle peut corriger chemin/arguments).
            en_vol.push(MessageWire::tool_result(id, sortie.texte_pour_modele()));
        }
        // Re-POST avec les échanges — le fil re-assemblé est re-gaté au pas suivant (AD-20).
    }

    // --- Fin de tour saine : UNE SEULE ligne `message{assistant}` avec TOUT le texte accumulé
    // à travers les appels internes (règle d'or) ; usage CUMULÉ + nombre d'appels (REQ-13).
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
            contenu: texte_tour.clone(),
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
                contenu: partiel.clone(),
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
                contenu: partiel.clone(),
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

    /// Gate budget : les paires les plus anciennes sautent d'abord ; system prompt et message
    /// courant ne sont JAMAIS lâchés ; system seul au-dessus du budget → `None` (erreur honnête).
    #[test]
    fn assembler_tronque_par_paires_anciennes() {
        let system = "sys";
        // Historique énorme : 100 paires user/assistant de 30 000 caractères chacune.
        let gros = "x".repeat(30_000);
        let mut historique = Vec::new();
        for i in 0..100 {
            historique.push(MessageWire::user(format!("{gros}{i}")));
            historique.push(MessageWire::assistant(format!("{gros}{i}")));
        }
        historique.push(MessageWire::user("question courante".to_owned()));
        let messages = assembler_tour(&historique, system, &[], BUDGET_TOKENS).expect("system seul tient sous le budget");
        assert_eq!(messages[0].role, "system");
        assert_eq!(messages.last().unwrap().content, "question courante", "message courant jamais lâché");
        assert!(messages.len() < historique.len() + 1, "les paires anciennes sont lâchées");

        // System prompt seul au-dessus du budget : honnêtement impossible.
        let system_geant = "x".repeat(BUDGET_TOKENS * 3 * 2);
        assert!(assembler_tour(&[MessageWire::user("q".repeat(30))], &system_geant, &[], BUDGET_TOKENS).is_none());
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
}