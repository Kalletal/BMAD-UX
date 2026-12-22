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

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use bmad_core::{
    ecrire_ligne, erreur_depuis_payload, read_skill, ParseurSse, ChunkFlux, Details, Frame,
    Ligne, MessageWire, RequeteTour, Usage,
};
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
}

/// Options de test/dev — les bornes contractuelles tiennent par défaut.
#[derive(Debug, Clone, Default)]
pub struct OptionsMoteur {
    /// Surcharge de l'idle timeout par frame (AD-3) ; `None` = [`IDLE_PAR_FRAME`] (30 s).
    pub idle_par_frame: Option<Duration>,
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
struct Session {
    /// Id ledger `<YYYYMMDD-HHMMSS>-<4hex>` — porté au `SessionCreee` à la naissance ; vivant
    /// depuis S2 : c'est la clé de la reprise (« Reprendre » continue le MÊME fichier, contrat Q1).
    id: String,
    agent: String,
    modele: String,
    /// Fil de la session (system prompt EXCLU — il est assemblé à chaque tour).
    historique: Mutex<Vec<MessageWire>>,
    tour: Mutex<u32>,
    tentative: Mutex<u32>,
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
    let idle = options.idle_par_frame.unwrap_or(IDLE_PAR_FRAME);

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
                tokio::spawn(tour(state, session, config, registre.racine.clone(), evt_tx.clone(), idle, annulation_rx, generation));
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
        historique.push(MessageWire { role: role.to_owned(), content: contenu.to_owned() });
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
            annulation_tour: Mutex::new(None), // AD-15 : émetteur créé par tour (branche Envoyer).
            generation_annulation: AtomicU64::new(0),
            relache: AtomicBool::new(false),
            verrou_tour: tokio::sync::Mutex::new(()),
            arret_app: AtomicBool::new(false),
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

/// Assemblage + gate budget (AD-6) : `None` = system prompt seul au-dessus du budget (erreur
/// honnête, cas quasi impossible en P3) ; sinon (messages, historique tronqué par paires les
/// plus anciennes d'abord — system prompt et message courant JAMAIS lâchés).
fn assembler(historique: &[MessageWire], system: &str) -> Option<Vec<MessageWire>> {
    let est = |m: &MessageWire| est_tokens(&m.content);
    let mut historique = historique.to_vec();
    let mut total = est_tokens(system) + historique.iter().map(est).sum::<usize>();
    while total > BUDGET_TOKENS && historique.len() >= 2 {
        let a = historique.remove(0);
        let b = historique.remove(0);
        total -= est(&a) + est(&b);
    }
    if est_tokens(system) + est(historique.last()?) > BUDGET_TOKENS {
        return None;
    }
    let mut messages = vec![MessageWire { role: "system".to_owned(), content: system.to_owned() }];
    messages.extend(historique);
    Some(messages)
}

/// Un tour complet : TourDemarre → POST SSE → Delta… → TourFini/TourAnnule/TourErreur.
/// La règle d'or tient ici : à l'annulation comme à l'erreur, le partiel est ÉCRIT au ledger et
/// conservé — il ne disparaît jamais.
async fn tour(
    session: Arc<Session>,
    cle: String,
    config: Config,
    racine: PathBuf,
    evt_tx: mpsc::Sender<EngineEvent>,
    idle: Duration,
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
    // toujours le nôtre (tous chemins terminaux couverts par RAII) : entre deux tours aucun
    // signal ne subsiste, `Annuler` sur une session au repos est un no-op honnête (VF-8), et un
    // émetteur successeur déjà installé n'est jamais effacé par la garde du tour remplacé.
    let _garde_annulation = GardeEmetteurAnnulation { session: session.clone(), generation };
    let tour = *session.tour.lock().unwrap_or_else(|e| e.into_inner());
    let tentative = *session.tentative.lock().unwrap_or_else(|e| e.into_inner());
    publier(&evt_tx, EngineEvent::TourDemarre { session: cle.clone(), tour });

    let debut = Instant::now();
    let system = system_prompt(&racine, &session.agent);
    let historique = session.historique.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let Some(messages) = assembler(&historique, &system) else {
        let cause = CauseEchec::ErreurFlux {
            code: "budget".to_owned(),
            message: format!("le contexte dépasse le budget provisoire de {BUDGET_TOKENS} tokens estimés"),
        };
        echouer(&session, &cle, &evt_tx, tour, cause, String::new()).await;
        return;
    };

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
    let mut requete = client.post(&url).json(&RequeteTour::nouveau(session.modele.clone(), messages));
    if !config.cle.is_empty() {
        requete = requete.bearer_auth(&config.cle);
    }

    // AE-4/AD-16 — phase connexion bornée : enveloppe `timeout_s` des Réglages ET annulable en
    // `select!`. Biased : l'annulation (ou le shutdown) gagne si les deux sont prêtes — l'acquit
    // EDGE-hang reste rapide. Timeout → `CauseEchec::Timeout` typé ; annulation avant en-têtes →
    // partiel vide honnête (`texte_recu: 0`).
    let borne_connexion = Duration::from_secs(config.timeout_s.max(1));
    let sortie_envoi = tokio::select! {
        biased;
        _ = annulation_pose(&mut annulation) => None, // annulation gagne : la requête est droppée (TCP fermé).
        sortie = tokio::time::timeout(borne_connexion, requete.send()) => Some(sortie),
    };
    let Some(sortie) = sortie_envoi else {
        // Annulation avant les en-têtes de réponse (E08-REQ-23) : rien reçu — partiel vide honnête.
        acquitter_annulation(&session, &cle, &evt_tx, tour, String::new()).await;
        return;
    };
    let reponse = match sortie {
        Ok(Ok(r)) => r,
        Ok(Err(e)) => {
            let cause = if e.is_timeout() { CauseEchec::Timeout } else { CauseEchec::ServeurEteint };
            echouer(&session, &cle, &evt_tx, tour, cause, String::new()).await;
            return;
        }
        // `timeout_s` écoulé en attendant les en-têtes (AD-16) — erreur typée, jamais un hang.
        Err(_) => {
            echouer(&session, &cle, &evt_tx, tour, CauseEchec::Timeout, String::new()).await;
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
        echouer(&session, &cle, &evt_tx, tour, cause, String::new()).await;
        return;
    }

    // --- Flux SSE : idle timeout PAR frame (remis à zéro à chaque frame), annulation en select!.
    let mut flux = reponse.bytes_stream();
    let mut parseur = ParseurSse::new();
    let mut texte = String::new();
    let mut ttft_ms: Option<u64> = None;
    let mut usage: Option<Usage> = None;
    let mut done = false;
    let mut erreur: Option<CauseEchec> = None;

    'flux: loop {
        tokio::select! {
            biased;
            _ = annulation_pose(&mut annulation) => {
                // Annulation réelle (AD-3) : drop de la réponse = fermeture du TCP, aucun retry.
                drop(flux);
                acquitter_annulation(&session, &cle, &evt_tx, tour, texte).await;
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
                                            usage = chunk.usage;
                                        }
                                        if let Some(fragment) = chunk.contenu() {
                                            if ttft_ms.is_none() {
                                                ttft_ms = Some(debut.elapsed().as_millis() as u64);
                                            }
                                            texte.push_str(fragment); // le partiel s'accumule toujours (règle d'or).
                                            // E5 garde de contamination : un handle relâché n'émet
                                            // plus de Delta — le chat relu à l'écran appartient à
                                            // un autre fichier.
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
        echouer(&session, &cle, &evt_tx, tour, cause, texte).await;
        return;
    }
    if !done {
        // EOF sans `data: [DONE]` : connexion coupée en pleine réponse — partiel conservé.
        echouer(&session, &cle, &evt_tx, tour, CauseEchec::CoupeInattendue, texte).await;
        return;
    }

    // Tour sain : usage serveur si le chunk final le portait (AD-6), sinon estimation-seule —
    // jamais de faux usage au ledger.
    let duree = debut.elapsed().as_secs_f64().max(0.001);
    let tokens_est = est_tokens(&texte);
    let tok_s = usage.map(|u| u.completion_tokens as f64 / duree);
    let (ts, _) = maintenant_local();
    session.ledger.lock().unwrap_or_else(|e| e.into_inner()).ecrire(
        ts.clone(),
        Details::Message {
            role: "assistant".to_owned(),
            contenu: texte.clone(),
            tour,
            tentative: Some(tentative),
            partiel: None,
            interrompu: None,
        },
    );
    // AE-1 : la réponse assistant rejoint l'historique de la session vivante au même titre
    // qu'au ledger — sinon le tour suivant repart sans les réponses du modèle ([system, user1,
    // user2]) et la reprise (qui relit tout du ledger) diverge de la session vivante. Vide ignoré,
    // comme `charger_historique` écarte les contenus vides à la relecture (esprit E2).
    if !texte.is_empty() {
        session
            .historique
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(MessageWire::assistant(texte.clone()));
    }
    session.ledger.lock().unwrap_or_else(|e| e.into_inner()).ecrire(
        ts,
        Details::TurnDone {
            usage: usage.map(|u| {
                bmad_core::UsageLedger { prompt: u.prompt_tokens, completion: u.completion_tokens, total: u.total_tokens }
            }),
            tokens_est,
            ttft_ms: ttft_ms.unwrap_or(0),
            tok_s,
            budget: BUDGET_TOKENS,
        },
    );
    // E5 garde de contamination : message + turn_done restent au ledger du vieux fichier
    // (honnêtes), mais un handle relâché n'émet plus `TourFini` vers l'UI — ni rescan trompeur
    // côté panneau, ni bulle parasite dans le chat relu.
    if !session.relache.load(Ordering::Relaxed) {
        publier(
            &evt_tx,
            EngineEvent::TourFini {
                session: cle.clone(),
                tour,
                usage,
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
        let messages = assembler(&historique, system).expect("system seul tient sous le budget");
        assert_eq!(messages[0].role, "system");
        assert_eq!(messages.last().unwrap().content, "question courante", "message courant jamais lâché");
        assert!(messages.len() < historique.len() + 1, "les paires anciennes sont lâchées");

        // System prompt seul au-dessus du budget : honnêtement impossible.
        let system_geant = "x".repeat(BUDGET_TOKENS * 3 * 2);
        assert!(assembler(&[MessageWire::user("q".repeat(30))], &system_geant).is_none());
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