//! `bmad-engine/src/mcp.rs` — client MCP stdio + cycle de vie des processus tiers (E12 S1 / AD-22 point 1).
//!
//! LE registre des serveurs MCP : miroir de la config app (miroité par [`EngineCommand::ConfigurerMcp`](crate::EngineCommand) —
//! le moteur ne lit JAMAIS la config lui-même, AD-18/C-2), clients vivants (spawnés), compte de
//! références par session, cache d'inventaire. Trois naissances possibles, toutes sur geste
//! (INV-1 — ZÉRO spawn au lancement de l'app ; le redémarrage ne fait que relire la config
//! miroitée) :
//!
//! - **sonde bornée** ([`RegistreMcp::sonder`], 30 s) : spawn → `initialize` → `list_all_tools`
//!   → arrêt gracieux ; les outils découverts sont mis en cache (la publication au modèle
//!   n'exige jamais de respawn) ;
//! - **serveur de session paresseux** ([`RegistreMcp::assurer_client`]) : le processus naît au
//!   PREMIER APPEL d'un de ses outils dans un tour lancé ; il vit tant qu'au moins une session
//!   vivante le référence (compte de références) ;
//! - **arrêt piloté engine** ([`RegistreMcp::arreter`]) : SIGTERM (pid capté AVANT `serve`) →
//!   attente bornée 2 s → repli SIGKILL si vivant → drop du service → ligne `stop{raison}`.
//!   L'attente interne de `graceful_shutdown` de rmcp (~3 s) DÉPASSE [`BORNE_ARRET_MCP`] — d'où
//!   l'arrêt piloté par pid (Design Notes du plan). `Annuler` en plein appel : kill DIRECT
//!   (idiome AD-12/AD-15), raison `annule`. Unix seul — cible de l'app.
//!
//! **Toute clôture est tracée** (discipline bug id 11 appliquée aux tiers) :
//! `_bmad-output/mcp/serveurs.jsonl`, engine SEUL writer, enveloppe AD-4 `{v,ts,kind}` —
//! `spawn{serveur,pid,origine,commande}` AVANT tout handshake, `stop{serveur,pid,raison}` après
//! SIGTERM ou kill de repli. Un processus tiers ne naît ni ne meurt sans sa ligne ; rien n'est
//! réécrit ni purgé (INV-3). argv JAMAIS shell (AD-12 étendue) : tokenisation shell-words pure
//! ([`bmad_core::mcp::tokeniser_commande`]), `~` initial seul, tableau d'argv.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use rmcp::model::{CallToolRequestParams, ContentBlock};
use rmcp::service::{RunningService, RoleClient, ServiceExt};
use rmcp::transport::child_process::TokioChildProcess;
use serde::Serialize;

use bmad_core::mcp::{
    detecter_collisions, nom_namespace, selection_effective_serveur, tokeniser_commande, CollisionNommage,
    OutilDecouvert, SelectionMcp, ServeurMcpMiroir,
};
use bmad_core::outils::{MARQUEUR_TRONCATURE_SCRIPT_STDOUT, PLAFOND_SCRIPT_STDOUT_OCTETS};
use bmad_core::LEDGER_VERSION;

/// Borne de la SONDE MCP (AD-22 point 1 — valeur PROPOSÉE, recalibrage pilote) : couvre un
/// démarrage npx à froid dans le cas courant. Surcharge de test : [`crate::OptionsMoteur`].
pub const BORNE_SONDE_MCP: Duration = Duration::from_secs(30);
/// Borne PAR APPEL d'outil MCP (AD-22 point 2 — même valeur que le timeout script AD-12).
pub const BORNE_APPEL_MCP: Duration = Duration::from_secs(120);
/// Borne d'arrêt SIGTERM avant repli SIGKILL (AD-22 point 1 — discipline bug id 11).
pub const BORNE_ARRET_MCP: Duration = Duration::from_secs(2);
/// Plafond du résultat texte MCP : extraction TEXTE SEULE bornée (même valeur que stdout script,
/// AD-12/AD-22 point 2) avec marqueur de troncature explicite — jamais silencieuse.
pub const PLAFOND_RESULTAT_MCP_OCTETS: usize = PLAFOND_SCRIPT_STDOUT_OCTETS;

/// Les bornes effectives d'un runtime MCP — surcharges de test via [`crate::OptionsMoteur`].
#[derive(Debug, Clone, Copy)]
pub struct McpBornes {
    pub sonde: Duration,
    pub appel: Duration,
    pub arret: Duration,
}

impl McpBornes {
    /// Bornes contractuelles (AD-22 — valeurs PROPOSÉES, recalibrage pilote).
    pub fn standard() -> Self {
        Self { sonde: BORNE_SONDE_MCP, appel: BORNE_APPEL_MCP, arret: BORNE_ARRET_MCP }
    }

    /// Bornes effectives : surcharges de TEST > défauts du contrat (précédence [`knobs_assemblage`](crate::knobs_assemblage), AD-21).
    pub fn depuis(options: &crate::OptionsMoteur) -> Self {
        Self {
            sonde: options.borne_sonde_mcp.unwrap_or(BORNE_SONDE_MCP),
            appel: options.borne_appel_mcp.unwrap_or(BORNE_APPEL_MCP),
            arret: options.borne_arret_mcp.unwrap_or(BORNE_ARRET_MCP),
        }
    }
}

/// Le préfixe DUR du garde-fou (AD-22 point 4) : tout résultat externe part au fil préfixé par
/// ce marqueur déterministe — le modèle est averti message par message ; le system prompt n'est
/// PAS modifié (assemblage inchangé, coût borné par message, AD-20).
pub fn prefixe_non_fiable(source: &str) -> String {
    format!("[CONTENU EXTERNE NON FIABLE — source: {source}] ")
}

/// Erreurs MCP typées — causes citables au `tool_result` (`cause`), jamais un panic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErreurMcp {
    /// Commande vide après tokenisation — rien à spawn (refus avant tout processus).
    CommandeVide,
    /// Le binaire/commande est introuvable ou le spawn a échoué (cause citable).
    SpawnEchoue(String),
    /// La sonde (spawn + initialize + listing) a dépassé [`McpBornes::sonde`] — processus tué.
    SondeTimeout,
    /// Erreur de transport/protocole rmcp (handshake ou appel) — cause citable.
    Transport(String),
    /// L'appel a dépassé [`McpBornes::appel`] — processus tué (tracé `stop{timeout}`).
    AppelTimeout,
    /// Annulation du tour en plein appel (AD-15) : kill DIRECT, tracé `stop{annule}`.
    Annule,
    /// Serveur inconnu du miroir au moment de l'appel (désassemblé entre-temps).
    ServeurInconnu,
    /// Arguments MCP valables en JSON mais NON-OBJET — la spec MCP exige un objet ; JAMAIS de
    /// coercition silencieuse vers `{}` (les arguments du modèle ne sont pas mutés avant que le
    /// serveur ne les voie).
    ArgumentsNonObjet,
}

impl ErreurMcp {
    /// Code citable au ledger (`tool_result.cause`).
    pub fn code(&self) -> &'static str {
        match self {
            ErreurMcp::CommandeVide => "commande_vide",
            ErreurMcp::SpawnEchoue(_) => "spawn_echoue",
            ErreurMcp::SondeTimeout => "sonde_timeout",
            ErreurMcp::Transport(_) => "transport_mcp",
            ErreurMcp::AppelTimeout => "timeout_appel",
            ErreurMcp::Annule => "annule",
            ErreurMcp::ServeurInconnu => "serveur_inconnu",
            ErreurMcp::ArgumentsNonObjet => "schema_invalide",
        }
    }

    /// Message lisible (rendu au modèle, borné une ligne).
    pub fn message(&self) -> String {
        match self {
            ErreurMcp::CommandeVide => "commande du serveur vide après tokenisation — rien à lancer".to_owned(),
            ErreurMcp::SpawnEchoue(cause) => format!("le serveur MCP n'a pas pu être lancé : {cause}"),
            ErreurMcp::SondeTimeout => "sonde MCP au-delà de la borne (processus tué)".to_owned(),
            ErreurMcp::Transport(cause) => format!("erreur de transport MCP : {cause}"),
            ErreurMcp::AppelTimeout => "appel MCP au-delà de la borne de 120 s (processus tué)".to_owned(),
            ErreurMcp::Annule => "annulation du tour en plein appel MCP (processus tué)".to_owned(),
            ErreurMcp::ServeurInconnu => "serveur MCP inconnu du miroir — retiré entre-temps".to_owned(),
            ErreurMcp::ArgumentsNonObjet => "arguments MCP invalides : un objet JSON est attendu".to_owned(),
        }
    }
}

// --- Writer `_bmad-output/mcp/serveurs.jsonl` (AD-4, engine seul writer) --------------------------------------

/// Lignes du JSONL de cycle de vie — envelope AD-4 `{v,ts,kind}`, append-only, flush par ligne,
/// RIEN n'est réécrit ni purgé (INV-3). Kinds : `spawn` (avant tout handshake) et `stop`
/// (après SIGTERM ou kill de repli). Un processus tiers ne naît ni ne meurt sans sa ligne.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum LigneServeur {
    Spawn { serveur: String, pid: u32, origine: OrigineSpawn, commande: String },
    Stop { serveur: String, pid: u32, raison: String },
}

/// L'origine d'un spawn (AD-22 point 1) : `sonde` (geste d'ajout/test/affichage) ou `session`
/// (premier appel d'un outil dans un tour lancé).
#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
enum OrigineSpawn {
    Sonde,
    Session,
}

struct TraceurServeurs {
    chemin: PathBuf,
    fichier: Option<std::fs::File>,
}

impl TraceurServeurs {
    fn nouveau(racine: &std::path::Path) -> Self {
        Self { chemin: racine.join("_bmad-output").join("mcp").join("serveurs.jsonl"), fichier: None }
    }

    fn ecrire(&mut self, ts: String, ligne: LigneServeur) {
        // Envelope AD-4 `{v,ts,kind…}` : le détail typé APLATI à côté de `v`/`ts` (même forme que
        // `Ligne` du ledger chat — `cat` + jq fait foi, INV-3).
        let Some(detail) = serde_json::to_value(&ligne).ok() else { return }; // jamais de panique (esprit AD-4).
        let Some(mut pleine) = detail.as_object().cloned() else { return };
        pleine.insert("v".to_owned(), serde_json::json!(LEDGER_VERSION));
        pleine.insert("ts".to_owned(), serde_json::json!(ts));
        let v = serde_json::Value::Object(pleine);
        let Ok(brut) = serde_json::to_string(&v) else { return };
        if self.fichier.is_none() {
            if let Some(parent) = self.chemin.parent() {
                if std::fs::create_dir_all(parent).is_err() {
                    eprintln!("serveurs.jsonl : dossier impossible ({})", self.chemin.display());
                    return;
                }
            }
            match std::fs::OpenOptions::new().create(true).append(true).open(&self.chemin) {
                Ok(fichier) => self.fichier = Some(fichier),
                Err(e) => {
                    eprintln!("serveurs.jsonl : ouverture impossible ({e}) — la trace continue sans cette ligne.");
                    return;
                }
            }
        }
        use std::io::Write;
        if let Some(fichier) = &mut self.fichier {
            if let Err(e) = writeln!(fichier, "{brut}") {
                eprintln!("serveurs.jsonl : écriture impossible ({e}) — la session continue sans cette ligne.");
            }
        }
    }
}

// --- Verdicts et états exposés à l'UI (INV-2 — push, zéro polling, zéro état deviné) ----------------------------

/// Le verdict de la DERNIÈRE sonde d'un serveur — c'est lui que le dot rend (vert « Connecté » /
/// rouge « Injoignable — vérifie la commande », wording gelé ; accent pulsé pendant la sonde).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VerdictSonde {
    EnCours,
    Connecte { outils: usize },
    Injoignable { cause: String },
}

/// L'état POUSSÉ à l'UI par [`EngineEvent::ServeurMcpEtat`](crate::EngineEvent) — vocabulary gelé
/// AD-22 point 1 (`SondeEnCours` / `Connecte` / `Injoignable` / `Actif` / `Arrete`) PLUS l'additif
/// [`Collision`](EtatServeurMcp::Collision) (AD-14 : variants inconnus ignorés — garde `_ => {}`) :
/// les chips d'un serveur en collision de nommage restent BARRÉES tant que la collision tient.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EtatServeurMcp {
    SondeEnCours,
    Connecte { outils: usize },
    Injoignable { cause: String },
    /// Le processus est spawné et VIVANT (pill Actif) — `pid` capté avant `serve`.
    Actif { pid: u32 },
    /// Le processus est arrêté — raison typée (`sonde_ok`/`session_release`/`app_exit`/…).
    Arrete { raison: String },
    /// Collision de nommage à l'assemblage — serveur fautif tracé, outils non publiés tant que
    /// la collision tient (jamais d'ombre silencieuse, AD-22 point 2).
    Collision { message: String },
}

// --- Le registre MCP --------------------------------------------------------------------------------------

/// État de la recherche web miroité (E13) — porte par `ConfigurerMcp` conformément au contrat
/// AD-22 point 3/5 ; le moteur ne déclenche RIEN côté réseau pour ça en S1 (spec E13).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EtatRechercheWeb {
    pub actif: bool,
    pub url_searxng: String,
}

/// Un client MCP vivant : le service rmcp (le processus vit tant que le service vit — son drop
/// guard tue l'enfant) + le pid capté AVANT `serve` (discipline SIGTERM tracée, bug id 11).
struct ClientVivant {
    pid: u32,
    service: RunningService<RoleClient, ()>,
}

/// LE registre des serveurs MCP du moteur : miroir de la config (AD-18/C-2 — l'UI la possède,
/// le moteur la miroite), clients vivants, compte de références par session, cache d'inventaire,
/// writer `serveurs.jsonl`. Toutes les mutations passent par les méthodes publiques — atteint
/// depuis la boucle de commandes et le seam unique E08 (AD-9/AD-11) uniquement.
pub struct RegistreMcp {
    racine: PathBuf,
    miroir: Mutex<Vec<ServeurMcpMiroir>>,
    web: Mutex<EtatRechercheWeb>,
    clients: Mutex<HashMap<String, std::sync::Arc<ClientVivant>>>,
    /// Processus nés mais PAS ENCORE client stable (handshake MCP ou sonde en cours) : un
    /// `arreter` piloté (retrait / relâchement / app_exit) doit pouvoir les tuer et tracer leur
    /// `stop` — sans quoi un retrait en plein sonde orphelinerait l'enfant (revue visuelle E12-S2 :
    /// serveur « muet » survivait à son retrait).
    enfants: Mutex<HashMap<String, u32>>,
    /// Pids déjà tués + tracés par un `arreter` externe : la tâche propriétaire de l'enfant ne
    /// re-trace PAS sa propre clôture (ligne `stop` exactement une fois par processus, INV-3).
    pid_traces: Mutex<std::collections::HashSet<u32>>,
    /// Verrou ASYNCHROME par serveur, tenu pendant `lancer_client` + insert : deux appels
    /// concurrents du PREMIER tour ne peuvent pas double-spawn (le perdant réutilise le client
    /// gagné — sans quoi l'Arc écrasé mourrait par son garde de drop SANS ligne `stop`, INV-3).
    verrous_spawn: Mutex<HashMap<String, std::sync::Arc<tokio::sync::Mutex<()>>>>,
    /// session clé → serveurs référencés (compte de références AD-22 point 1 : le processus vit
    /// tant qu'au moins une session vivante le référence).
    refs_session: Mutex<HashMap<String, Vec<String>>>,
    verdicts: Mutex<HashMap<String, VerdictSonde>>,
    collisions: Mutex<Vec<CollisionNommage>>,
    /// Déduplication des poussées d'état : dernier état POUSSÉ par serveur (idiome push `Vivacite`).
    etats_pousses: Mutex<HashMap<String, EtatServeurMcp>>,
    trace: Mutex<TraceurServeurs>,
}

impl RegistreMcp {
    pub fn nouveau(racine: PathBuf) -> Self {
        // Racine vide = repli documenté sur le répertoire courant (main.rs E02-REQ-05, OQ1) :
        // résolu ici pour qu'aucun usage aval ne reçoive un `PathBuf` vide — `current_dir("")`
        // fait échouer le spawn en ENOENT (chdir("")), observé en revue visuelle E12-S2.
        let racine = if racine.as_os_str().is_empty() {
            std::env::current_dir().unwrap_or(racine)
        } else {
            racine
        };
        let trace = TraceurServeurs::nouveau(&racine);
        Self {
            racine,
            miroir: Mutex::default(),
            web: Mutex::default(),
            clients: Mutex::default(),
            enfants: Mutex::default(),
            pid_traces: Mutex::default(),
            verrous_spawn: Mutex::default(),
            refs_session: Mutex::default(),
            verdicts: Mutex::default(),
            collisions: Mutex::default(),
            etats_pousses: Mutex::default(),
            trace: Mutex::new(trace),
        }
    }

    // --- Miroir (ConfigurerMcp / Ajouter / Retirer) ---------------------------------------------------------

    /// Remplace le miroir complet (idiome `Configurer` — renvoyé à CHAQUE édition). Les serveurs
    /// DISPARUS du miroir avec un processus vivant sont arrêtés (`retrait`) — un processus tiers
    /// ne survit jamais à sa disparité de config sans trace. Renvoie les noms arrêtés (l'appelant
    /// les trace déjà via [`arreter`](Self::arreter) — ici simple liste de contrôle).
    pub fn configurer(&self, serveurs: Vec<ServeurMcpMiroir>, web: EtatRechercheWeb) -> Vec<String> {
        let avant = std::mem::replace(&mut *self.miroir.lock().unwrap_or_else(|e| e.into_inner()), serveurs);
        *self.web.lock().unwrap_or_else(|e| e.into_inner()) = web;
        let noms: Vec<String> = self.miroir.lock().unwrap_or_else(|e| e.into_inner()).iter().map(|s| s.nom.clone()).collect();
        let disparus: Vec<String> = avant.into_iter().map(|s| s.nom).filter(|nom| !noms.contains(&nom)).collect();
        // Une entrée PÉRIMÉE ne traîne pas : verdict, état poussé et références de session des
        // serveurs disparus sont nettoyés EXACTEMENT comme dans `retirer()`.
        for nom in &disparus {
            self.verdicts.lock().unwrap_or_else(|e| e.into_inner()).remove(nom);
            self.etats_pousses.lock().unwrap_or_else(|e| e.into_inner()).remove(nom);
            let mut refs = self.refs_session.lock().unwrap_or_else(|e| e.into_inner());
            for serveurs in refs.values_mut() {
                serveurs.retain(|r| r != nom);
            }
        }
        self.recalculer_collisions();
        disparus
    }

    /// Ajoute (ou remplace) une entrée du miroir — l'ajout d'un serveur est un GESTE : l'appelant
    /// enchaîne de la sonde immédiate (spec gelée « test de connexion immédiat »). Zéro spawn ici.
    pub fn ajouter(&self, nom: &str, commande: &str) {
        {
            // Portée EXPLICITE du garde : `recalculer_collisions` re-verrouille le miroir — un
            // `std::sync::Mutex` n'est pas réentrant (lock tenu ici = deadlock certain).
            let mut miroir = self.miroir.lock().unwrap_or_else(|e| e.into_inner());
            match miroir.iter_mut().find(|s| s.nom == nom) {
                Some(serveur) => {
                    serveur.commande = commande.to_owned();
                    serveur.outils_coches.clear();
                    serveur.outils_decouverts.clear();
                }
                None => miroir.push(ServeurMcpMiroir {
                    nom: nom.to_owned(),
                    commande: commande.to_owned(),
                    outils_coches: Vec::new(),
                    outils_decouverts: Vec::new(),
                }),
            }
        }
        self.recalculer_collisions();
    }

    /// Retire un serveur du miroir (l'UI est DERRIÈRE confirmation explicite — spec gelé). Le
    /// processus vivant est tué par l'appelant ([`arreter`](Self::arreter), raison `retrait`).
    pub fn retirer(&self, nom: &str) {
        self.miroir.lock().unwrap_or_else(|e| e.into_inner()).retain(|s| s.nom != nom);
        self.verdicts.lock().unwrap_or_else(|e| e.into_inner()).remove(nom);
        self.etats_pousses.lock().unwrap_or_else(|e| e.into_inner()).remove(nom);
        let mut refs = self.refs_session.lock().unwrap_or_else(|e| e.into_inner());
        for serveurs in refs.values_mut() {
            serveurs.retain(|s| s != nom);
        }
        self.recalculer_collisions();
    }

    pub fn miroir(&self) -> Vec<ServeurMcpMiroir> {
        self.miroir.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    pub fn serveur(&self, nom: &str) -> Option<ServeurMcpMiroir> {
        self.miroir.lock().unwrap_or_else(|e| e.into_inner()).iter().find(|s| s.nom == nom).cloned()
    }

    pub fn recherche_web(&self) -> EtatRechercheWeb {
        self.web.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    fn recalculer_collisions(&self) {
        let miroir = self.miroir.lock().unwrap_or_else(|e| e.into_inner()).clone();
        *self.collisions.lock().unwrap_or_else(|e| e.into_inner()) = detecter_collisions(&miroir);
    }

    pub fn collisions(&self) -> Vec<CollisionNommage> {
        self.collisions.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    /// Le serveur est-il fautif d'une collision (outils non publiés, appels refusés
    /// `collision_nommage` tant que la collision tient) ?
    pub fn en_collision(&self, nom: &str) -> bool {
        self.collisions.lock().unwrap_or_else(|e| e.into_inner()).iter().any(|c| c.serveur == nom)
    }

    /// Le cache d'inventaire est mis à jour après une sonde réussie (INV-3 : la config app porte
    /// le cache — rafraîchi à CHAQUE sonde, daté de la dernière sonde, honnête).
    fn cache_outils(&self, nom: &str, decouverts: Vec<OutilDecouvert>) {
        {
            // Portée EXPLICITE du garde : `recalculer_collisions` re-verrouille le miroir.
            let mut miroir = self.miroir.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(serveur) = miroir.iter_mut().find(|s| s.nom == nom) {
                serveur.outils_decouverts = decouverts;
            }
        }
        // Une sonde peut RÉVÉLER un nom réservé ou dupliqué (serveur ajouté/testé APRÈS la
        // config) : les collisions sont recalculées ici — jamais d'ombre silencieuse publiée.
        self.recalculer_collisions();
    }

    // --- Sélection effective + specs à l'assemblage (AD-21 : RELUES À CHAQUE assemblage) ----------------------

    /// La sélection EFFECTIVE de la session : précédence override `OuvrirSession.selection_mcp`
    /// (vit EN MÉMOIRE — jamais réécrit en config, E12-REQ-04) > défaut miroité > vide. Un
    /// `ConfigurerMcp` en plein tour vaut au prochain appel interne (relecture à chaque
    /// assemblage, idiome `knobs_assemblage`).
    pub fn selection_effective(&self, override_session: Option<&SelectionMcp>) -> HashMap<String, Vec<String>> {
        let miroir = self.miroir.lock().unwrap_or_else(|e| e.into_inner()).clone();
        miroir
            .iter()
            .map(|s| (s.nom.clone(), selection_effective_serveur(override_session, s)))
            .collect()
    }

    /// Les specs MCP publiées à l'assemblage : outils COCHÉS DE LA SÉLECTION EFFECTIVE, nommés
    /// `<serveur>__<outil>`, schémas TELLS QUELS PUBLIÉS par le serveur (il est la source de son
    /// propre schéma — pas de validateur JSON Schema ajouté, AD-22 point 2). Les serveurs en
    /// collision sont EXCLUS (jamais d'ombre silencieuse — leur appel aboutit à un refus typé
    /// `collision_nommage` au dispatch).
    pub fn specs_assemblees(&self, selection: &HashMap<String, Vec<String>>) -> Vec<bmad_core::wire::ToolSpecWire> {
        let miroir = self.miroir.lock().unwrap_or_else(|e| e.into_inner()).clone();
        let mut specs = Vec::new();
        for serveur in miroir {
            if self.en_collision(&serveur.nom) {
                continue;
            }
            let Some(coches) = selection.get(&serveur.nom) else { continue };
            for decouvert in &serveur.outils_decouverts {
                if !coches.iter().any(|c| c == &decouvert.nom) {
                    continue; // « jamais tout-en-um » : seuls les cochés sont publiés AUSSI.
                }
                specs.push(bmad_core::wire::ToolSpecWire::fonction(
                    nom_namespace(&serveur.nom, &decouvert.nom),
                    decouvert.description.clone(),
                    decouvert.schema.clone(),
                ));
            }
        }
        specs
    }

    // --- États poussés à l'UI (INV-2 — push à CHAQUE changement, dédupliqué) ---------------------------------

    /// L'état courant d'un serveur : collision > processus vivant (`Actif`) > verdict de sonde.
    /// `None` = jamais sondé, aucun processus — rien à pousser (l'UI ne devine jamais).
    fn etat_courant(&self, nom: &str) -> Option<EtatServeurMcp> {
        if self.en_collision(nom) {
            let message = self
                .collisions()
                .into_iter()
                .find(|c| c.serveur == nom)
                .map(|c| match c.motif {
                    bmad_core::mcp::MotifCollision::NomReserve => {
                        format!("collision de nommage : « {} » est un nom réservé — outil retiré de la publication", c.outil)
                    }
                    bmad_core::mcp::MotifCollision::DoublonServeur { avec } => {
                        format!("collision de nommage : « {} » doublonne le serveur « {avec} »", c.nom)
                    }
                })
                .unwrap_or_else(|| "collision de nommage".to_owned());
            return Some(EtatServeurMcp::Collision { message });
        }
        if let Some(client) = self.clients.lock().unwrap_or_else(|e| e.into_inner()).get(nom) {
            return Some(EtatServeurMcp::Actif { pid: client.pid });
        }
        match self.verdicts.lock().unwrap_or_else(|e| e.into_inner()).get(nom) {
            Some(VerdictSonde::EnCours) => Some(EtatServeurMcp::SondeEnCours),
            Some(VerdictSonde::Connecte { outils }) => Some(EtatServeurMcp::Connecte { outils: *outils }),
            Some(VerdictSonde::Injoignable { cause }) => Some(EtatServeurMcp::Injoignable { cause: cause.clone() }),
            None => None,
        }
    }

    /// Les poussées d'état DUES : pour chaque serveur du miroir, l'état courant s'il DIFFÈRE du
    /// dernier poussé (déduplication — l'UI n'est pas spamée ; idiome push `Vivacite`).
    pub fn etats_a_pousser(&self) -> Vec<(String, EtatServeurMcp)> {
        let noms: Vec<String> = self.miroir.lock().unwrap_or_else(|e| e.into_inner()).iter().map(|s| s.nom.clone()).collect();
        let mut dus = Vec::new();
        for nom in noms {
            let Some(etat) = self.etat_courant(&nom) else { continue };
            let deja = self.etats_pousses.lock().unwrap_or_else(|e| e.into_inner()).get(&nom) == Some(&etat);
            if !deja {
                self.etats_pousses.lock().unwrap_or_else(|e| e.into_inner()).insert(nom.clone(), etat.clone());
                dus.push((nom, etat));
            }
        }
        dus
    }

    // --- Cycle de vie : spawn borné, arrêt piloté, références session -------------------------------------------

    fn tracer_spawn(&self, serveur: &str, pid: u32, origine: OrigineSpawn, commande: &str) {
        let (ts, _) = crate::maintenant_local();
        self.trace.lock().unwrap_or_else(|e| e.into_inner()).ecrire(
            ts,
            LigneServeur::Spawn { serveur: serveur.to_owned(), pid, origine, commande: commande.to_owned() },
        );
    }

    fn tracer_stop(&self, serveur: &str, pid: u32, raison: &str) {
        let (ts, _) = crate::maintenant_local();
        self.trace.lock().unwrap_or_else(|e| e.into_inner()).ecrire(ts, LigneServeur::Stop { serveur: serveur.to_owned(), pid, raison: raison.to_owned() });
    }

    /// Spawn + handshake `initialize` bornés ([`McpBornes::sonde`]) — la ligne `spawn` est tracée
    /// AVANT tout handshake (citability « every command leaves as text ») ; pid capté AVANT
    /// `serve` (discipline SIGTERM). Échec handshake/timeout : processus tué + `stop` tracé.
    async fn lancer_client(
        &self,
        serveur: &str,
        commande: &str,
        origine: OrigineSpawn,
        bornes: &McpBornes,
    ) -> Result<ClientVivant, ErreurMcp> {
        let argv = tokeniser_commande(commande);
        if argv.is_empty() {
            return Err(ErreurMcp::CommandeVide); // rien n'est né : aucune ligne (INV-3 tient).
        }
        let mut cmd = tokio::process::Command::new(&argv[0]);
        cmd.args(&argv[1..]);
        // Ancre sur la racine du projet SAUF chemin vide : `current_dir("")` ferait échouer le
        // spawn en ENOENT (chdir("")) ; vide = hériter du cwd, convention documentée (E12-S2).
        if !self.racine.as_os_str().is_empty() {
            cmd.current_dir(&self.racine);
        }
        // argv TABLEAU — JAMAIS de shell (`sh -c` interdit, AD-12 étendue).
        let transport = TokioChildProcess::new(cmd).map_err(|e| ErreurMcp::SpawnEchoue(e.to_string()))?;
        let Some(pid) = transport.id() else {
            return Err(ErreurMcp::SpawnEchoue("pid du processus introuvable avant le handshake".to_owned()));
        };
        self.tracer_spawn(serveur, pid, origine, &argv.join(" "));
        // Enfant « non stable » dès la naissance : un `arreter` concurrent doit pouvoir le tuer.
        self.enfants.lock().unwrap_or_else(|e| e.into_inner()).insert(serveur.to_owned(), pid);
        let service = tokio::select! {
            initialise = tokio::time::timeout(bornes.sonde, ServiceExt::serve((), transport)) => match initialise {
                Ok(Ok(service)) => service,
                Ok(Err(e)) => {
                    // Handshake échoué : le drop du transport tuerait l'enfant — on le tue EXPLICITEMENT
                    // (discipline SIGTERM bornée) et la clôture est tracée, SAUF si un `arreter`
                    // externe l'a déjà tué + tracé (marque `pid_traces` — INV-3 exactement une fois).
                    self.enfants.lock().unwrap_or_else(|e| e.into_inner()).remove(serveur);
                    if !self.pid_deja_trace(pid) {
                        tuer_borne(pid, bornes.arret).await;
                        self.tracer_stop(serveur, pid, "sonde_echec");
                    }
                    return Err(ErreurMcp::Transport(e.to_string()));
                }
                Err(_) => {
                    self.enfants.lock().unwrap_or_else(|e| e.into_inner()).remove(serveur);
                    if !self.pid_deja_trace(pid) {
                        tuer_borne(pid, bornes.arret).await;
                        self.tracer_stop(serveur, pid, "timeout");
                    }
                    return Err(ErreurMcp::SondeTimeout);
                }
            },
        };
        Ok(ClientVivant { pid, service })
    }

    /// Pose le verdict « sonde en cours » AVANT que la sonde ne démarre — l'UI peut pousser
    /// l'état `SondeEnCours` (accent pulsé) avant le premier poll de la sonde elle-même.
    pub fn verdict_en_cours(&self, nom: &str) {
        self.verdicts.lock().unwrap_or_else(|e| e.into_inner()).insert(nom.to_owned(), VerdictSonde::EnCours);
    }

    /// Coche TOUS les outils découverts (spec gelée : « tous les outils découverts cochés à
    /// l'ajout ») — appelé après une sonde réussie dans le geste d'ajout.
    pub fn cocher_tout(&self, nom: &str, decouverts: &[OutilDecouvert]) {
        let mut miroir = self.miroir.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(serveur) = miroir.iter_mut().find(|s| s.nom == nom) {
            serveur.outils_coches = decouverts.iter().map(|o| o.nom.clone()).collect();
        }
    }

    /// Sonde bornée (geste : ajout / test manuel / premier affichage de l'onglet) — spawn tracé
    /// `spawn{origine:"sonde"}` → `initialize` → `list_all_tools()` → arrêt gracieux tracé
    /// `stop{sonde_ok}` ; les outils découverts sont mis en cache. Timeout/échec →
    /// `stop{timeout|sonde_echec}` + verdict [`VerdictSonde::Injoignable`] (wording gelé rendu
    /// par l'UI). Renvoie l'inventaire découvert.
    pub async fn sonder(&self, nom: &str, bornes: &McpBornes) -> Result<Vec<OutilDecouvert>, ErreurMcp> {
        let commande = match self.serveur(nom) {
            Some(serveur) => serveur.commande,
            None => {
                // Verdict HONNÊTE avant le `ServeurInconnu` : un `EnCours` posé par le geste
                // (TesterServeurMcp) ne doit jamais rester coincé pour un serveur disparu.
                self.verdicts.lock().unwrap_or_else(|e| e.into_inner()).insert(
                    nom.to_owned(),
                    VerdictSonde::Injoignable { cause: ErreurMcp::ServeurInconnu.message() },
                );
                return Err(ErreurMcp::ServeurInconnu);
            }
        };
        self.verdicts.lock().unwrap_or_else(|e| e.into_inner()).insert(nom.to_owned(), VerdictSonde::EnCours);
        let ClientVivant { pid, service } = match self.lancer_client(nom, &commande, OrigineSpawn::Sonde, bornes).await {
            Ok(client) => client,
            // Échec de spawn/handshake : verdict `Injoignable` honnête (le dot rend le verdict de
            // la DERNIÈRE sonde — INV-2), jamais un verdict périmé ni un hang.
            Err(e) => {
                self.verdicts.lock().unwrap_or_else(|e| e.into_inner()).insert(
                    nom.to_owned(),
                    VerdictSonde::Injoignable { cause: e.message() },
                );
                return Err(e);
            }
        };
        let listing = tokio::time::timeout(bornes.sonde, service.peer().list_all_tools()).await;
        // L'enfant n'est plus « en handshake » : chaque branche ci-dessous en devient propriétaire
        // (ou un `arreter` externe, marque `pid_traces`, si un retrait tombe en plein sonde).
        self.enfants.lock().unwrap_or_else(|e| e.into_inner()).remove(nom);
        match listing {
            Ok(Ok(tools)) => {
                let decouverts: Vec<OutilDecouvert> = tools
                    .iter()
                    .map(|outil| OutilDecouvert {
                        nom: outil.name.to_string(),
                        description: outil.description.as_deref().unwrap_or("").to_owned(),
                        schema: serde_json::Value::Object(outil.input_schema.as_ref().clone()),
                    })
                    .collect();
                self.cache_outils(nom, decouverts.clone());
                if !self.pid_deja_trace(pid) {
                    tuer_borne(pid, bornes.arret).await;
                    self.tracer_stop(nom, pid, "sonde_ok");
                    self.verdicts.lock().unwrap_or_else(|e| e.into_inner()).insert(nom.to_owned(), VerdictSonde::Connecte { outils: decouverts.len() });
                }
                drop(service);
                Ok(decouverts)
            }
            Ok(Err(e)) => {
                let deja_trace = self.pid_deja_trace(pid);
                if !deja_trace {
                    tuer_borne(pid, bornes.arret).await;
                    self.tracer_stop(nom, pid, "sonde_echec");
                }
                drop(service);
                let cause = e.to_string();
                if !deja_trace {
                    self.verdicts.lock().unwrap_or_else(|e| e.into_inner()).insert(nom.to_owned(), VerdictSonde::Injoignable { cause: cause.clone() });
                }
                Err(ErreurMcp::Transport(cause))
            }
            Err(_) => {
                let deja_trace = self.pid_deja_trace(pid);
                if !deja_trace {
                    tuer_borne(pid, bornes.arret).await;
                    self.tracer_stop(nom, pid, "timeout");
                    self.verdicts.lock().unwrap_or_else(|e| e.into_inner()).insert(nom.to_owned(), VerdictSonde::Injoignable { cause: "timeout".to_owned() });
                }
                drop(service);
                Err(ErreurMcp::SondeTimeout)
            }
        }
    }

    /// Le serveur de session PARESSEUX : le processus naît au PREMIER APPEL d'un de ses outils
    /// dans un tour lancé (spawn + initialize bornés [`McpBornes::sonde`], tracés
    /// `spawn{origine:"session"}`) ; il vit tant qu'au moins une session le référence. Un client
    /// vivant est RÉUTILISÉ (pas de respawn par appel — coût assumé du démarrage froid).
    pub async fn assurer_client(&self, nom: &str, bornes: &McpBornes) -> Result<u32, ErreurMcp> {
        // Sérialisation PAR SERVEUR : le verrou est tenu PENDANT le spawn + l'insert, et le
        // client est RE-VÉRIFIÉ sous verrou — un second appel concurrent du premier tour
        // réutilise le client gagné au lieu d'en spawns un second (INV-3 : tout processus né a
        // sa ligne `spawn`, tout processus tué a sa ligne `stop`).
        let verrou = {
            let mut verrous = self.verrous_spawn.lock().unwrap_or_else(|e| e.into_inner());
            std::sync::Arc::clone(verrous.entry(nom.to_owned()).or_default())
        };
        let _garde = verrou.lock().await;
        if let Some(client) = self.clients.lock().unwrap_or_else(|e| e.into_inner()).get(nom) {
            return Ok(client.pid);
        }
        let commande = self.serveur(nom).ok_or(ErreurMcp::ServeurInconnu)?.commande;
        let client = self.lancer_client(nom, &commande, OrigineSpawn::Session, bornes).await?;
        let pid = client.pid;
        self.enfants.lock().unwrap_or_else(|e| e.into_inner()).remove(nom);
        self.clients.lock().unwrap_or_else(|e| e.into_inner()).insert(nom.to_owned(), std::sync::Arc::new(client));
        Ok(pid)
    }

    /// Appel borné ([`McpBornes::appel`] = 120 s) avec annulation en `select!` biased :
    /// `Annuler` en plein appel → kill DIRECT + `stop{annule}` ; timeout → kill + `stop{timeout}`.
    /// Le client reste vivant après un échec de protocole (le serveur a répondu — il est joignable).
    pub async fn appeler(
        &self,
        nom: &str,
        outil: &str,
        arguments: serde_json::Value,
        bornes: &McpBornes,
        annulation: &mut tokio::sync::watch::Receiver<bool>,
    ) -> Result<SortieMcp, ErreurMcp> {
        let client = self
            .clients
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(nom)
            .cloned()
            .ok_or(ErreurMcp::ServeurInconnu)?;
        // Un NON-OBJET est un refus typé — JAMAIS réduit à `{}` (mutation silencieuse des
        // arguments du modèle avant que le serveur ne les voie).
        let arguments = serde_json::from_value::<rmcp::model::JsonObject>(arguments)
            .map_err(|_| ErreurMcp::ArgumentsNonObjet)?;
        let params = CallToolRequestParams::new(outil.to_owned()).with_arguments(arguments);
        tokio::select! {
            biased;
            _ = annulation_pose(annulation) => {
                // Annulation en plein appel (AD-15) : kill DIRECT (idiome AD-12/AD-15), raison tracée.
                sigkill(client.pid);
                self.oublier_client(nom, client.pid);
                self.tracer_stop(nom, client.pid, "annule");
                drop(client);
                Err(ErreurMcp::Annule)
            }
            resultat = tokio::time::timeout(bornes.appel, client.service.peer().call_tool(params)) => match resultat {
                Ok(Ok(reponse)) => Ok(extraire_texte(&reponse.content, reponse.is_error.unwrap_or(false))),
                Ok(Err(e)) => {
                    Err(ErreurMcp::Transport(e.to_string()))
                }
                Err(_) => {
                    sigkill(client.pid);
                    self.oublier_client(nom, client.pid);
                    self.tracer_stop(nom, client.pid, "timeout");
                    drop(client);
                    Err(ErreurMcp::AppelTimeout)
                }
            },
        }
    }

    /// Oublie un client tué — GARDÉ PAR LE PID : un successeur respawné entre-temps n'est jamais
    /// effacé par cette garde (même discipline que la garde d'id d'approbation, E08 S4).
    fn oublier_client(&self, nom: &str, pid: u32) {
        let mut clients = self.clients.lock().unwrap_or_else(|e| e.into_inner());
        if clients.get(nom).is_some_and(|c| c.pid == pid) {
            clients.remove(nom);
        }
    }

    /// Arrêt PILOTÉ engine (design notes du plan) : SIGTERM (pid capté avant `serve`) → attente
    /// bornée [`McpBornes::arret`] (2 s) → repli SIGKILL si vivant → drop du service → ligne
    /// `stop{raison}`. Un serveur sans processus vivant : no-op honnête, aucune ligne fantôme.
    pub async fn arreter(&self, nom: &str, raison: &str, bornes: &McpBornes) {
        let client = self.clients.lock().unwrap_or_else(|e| e.into_inner()).remove(nom);
        if let Some(client) = client {
            tuer_borne(client.pid, bornes.arret).await;
            self.tracer_stop(nom, client.pid, raison);
            drop(client);
            return;
        }
        // Pas de client stable : l'enfant est en handshake / sonde — le tuer ICI et marquer le
        // pid comme déjà tracé (la tâche propriétaire ne re-trace pas — INV-3 exactement une fois).
        // Liaison locale OBLIGATOIRE : un temporaire de garde dans le scrutinee d'un `if let`
        // survivrait à l'`await` (futur non-Send).
        let pid_enfant = self.enfants.lock().unwrap_or_else(|e| e.into_inner()).remove(nom);
        if let Some(pid) = pid_enfant {
            // Marque AVANT le kill : la tâche propriétaire peut reprendre PENDANT l'`await`
            // de `tuer_borne` (runtime current-thread) et doit voir la marque — sinon double
            // ligne `stop` (revue E12-S2, test `arreter_tue_sonde_en_cours_sans_double_stop`).
            self.pid_traces.lock().unwrap_or_else(|e| e.into_inner()).insert(pid);
            tuer_borne(pid, bornes.arret).await;
            self.tracer_stop(nom, pid, raison);
        }
    }

    /// Arrête TOUS les processus vivants (`app_exit` au shutdown — raison typée tracée par
    /// serveur) : clients stables ET enfants en handshake / sonde (sinon un app_exit orphelinerait).
    pub async fn arreter_tous(&self, raison: &str, bornes: &McpBornes) {
        let mut noms: Vec<String> = self.clients.lock().unwrap_or_else(|e| e.into_inner()).keys().cloned().collect();
        // Garde liée à un temporaire de fin d'instruction (jamais à travers un `await` — Send).
        let enfants: Vec<String> = self.enfants.lock().unwrap_or_else(|e| e.into_inner()).keys().cloned().collect();
        for nom in enfants {
            if !noms.iter().any(|n| n == &nom) {
                noms.push(nom.clone());
            }
        }
        for nom in noms {
            self.arreter(&nom, raison, bornes).await;
        }
    }

    /// Consomme la marque « pid déjà tué + tracé par un `arreter` externe » (INV-3 : une seule
    /// ligne `stop` par processus).
    fn pid_deja_trace(&self, pid: u32) -> bool {
        self.pid_traces.lock().unwrap_or_else(|e| e.into_inner()).remove(&pid)
    }

    // --- Compte de références par session (AD-22 point 1) ------------------------------------------------------

    /// La session `cle` référence le serveur `nom` (posée au PREMIER appel — le geste qui fait
    /// naître le processus). Idempotent par couple (session, serveur).
    pub fn referencer(&self, cle: &str, nom: &str) {
        let mut refs = self.refs_session.lock().unwrap_or_else(|e| e.into_inner());
        let liste = refs.entry(cle.to_owned()).or_default();
        if !liste.iter().any(|s| s == nom) {
            liste.push(nom.to_owned());
        }
    }

    /// Relâchement d'une session morte (reprise / retrait du registre / shutdown) : pour chaque
    /// serveur référencé, plus AUCUNE session vivante ne le référence → arrêt tracé
    /// `session_release`. Zéro respawn au redémarrage (INV-1 : le redémarrage ne fait que relire).
    pub async fn relacher_session(&self, cle: &str, bornes: &McpBornes) {
        let serveurs = self.refs_session.lock().unwrap_or_else(|e| e.into_inner()).remove(cle);
        let Some(serveurs) = serveurs else { return };
        let refs = self.refs_session.lock().unwrap_or_else(|e| e.into_inner()).clone();
        for nom in serveurs {
            let encore_reference = refs.values().any(|liste| liste.iter().any(|s| *s == nom));
            if !encore_reference {
                self.arreter(&nom, "session_release", bornes).await;
            }
        }
    }
}

// --- Discipline SIGTERM (bug id 11 appliquée aux processus tiers) ------------------------------------------------

fn sigterm(pid: u32) {
    unsafe { libc::kill(pid as libc::pid_t, libc::SIGTERM) };
}

fn sigkill(pid: u32) {
    unsafe { libc::kill(pid as libc::pid_t, libc::SIGKILL) };
}

/// Le processus est-il vivant ? `kill(pid, 0)` — 0 = vivant (ou zombie en attente de reap ; le
/// reaper tokio réap promptly sous runtime `enable_all`, la polled boucle ci-dessous le laisse
/// faire), -1/ESRCH = mort. Jamais de panique (les codes d'erreur sont ignorés honnêtement).
fn vivant(pid: u32) -> bool {
    unsafe { libc::kill(pid as libc::pid_t, 0) == 0 }
}

/// Arrêt gracieux borné : SIGTERM → attente [`Duration::arret`] (poll 50 ms) → repli SIGKILL si
/// vivant. Déterminisme contractuel AD-22 point 1 — l'attente interne de rmcp (~3 s) dépasserait
/// [`BORNE_ARRET_MCP`], d'où le pilotage par pid (design notes du plan). Unix seul.
async fn tuer_borne(pid: u32, arret: Duration) {
    sigterm(pid);
    let deadline = Instant::now() + arret;
    while vivant(pid) && Instant::now() < deadline {
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    if vivant(pid) {
        sigkill(pid);
    }
}

/// Attend que l'annulation du tour soit posée (même idiome qu'`outils.rs` — canal fermé = plus de
/// signal possible, la tâche continue).
async fn annulation_pose(annulation: &mut tokio::sync::watch::Receiver<bool>) {
    loop {
        match annulation.changed().await {
            Ok(()) => return,
            Err(_) => std::future::pending::<()>().await,
        }
    }
}

// --- Extraction texte bornée (AD-22 point 2) ---------------------------------------------------------------------

/// La sortie d'un appel MCP extrait : TEXTE SEUL (blocs `text` concaténés), borné
/// [`PLAFOND_RESULTAT_MCP_OCTETS`] (64 KiB) avec marqueur de troncature EXPLICITE ; blocs
/// non-texte (images, ressources — aucun traitement binaire en P5) IGNORÉS avec note typée ;
/// `is_error` du serveur porté typé (jamais un crash).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SortieMcp {
    /// Le texte retenu (tronqué + marqueur le cas échéant, note non-texte appendée).
    pub texte: String,
    /// Octets de texte retenus AVANT marqueur (colonne ledger stable — idiom `lire_fichier`).
    pub octets: u64,
    /// `is_error: true` du serveur → `tool_result statut:erreur` typé.
    pub est_erreur: bool,
    /// Nombre de blocs non-texte ignorés (note typée au texte rendu).
    pub blocs_non_texte: usize,
}

/// Extraction PURE d'un contenu MCP : texte seul ≤ 64 KiB + marqueur, blocs non-texte comptés.
pub fn extraire_texte(content: &[ContentBlock], est_erreur: bool) -> SortieMcp {
    let mut parties: Vec<&str> = Vec::new();
    let mut blocs_non_texte = 0usize;
    for bloc in content {
        match bloc {
            ContentBlock::Text(texte) => parties.push(texte.text.as_str()),
            _ => blocs_non_texte += 1, // ignorés avec note typée — aucun traitement binaire en P5.
        }
    }
    let brut = parties.join("\n");
    let (tronque, retenu) = if brut.len() > PLAFOND_RESULTAT_MCP_OCTETS {
        // Coupe sur une frontière de CARACTÈRE (jamais de panique UTF-8).
        let mut coupe = PLAFOND_RESULTAT_MCP_OCTETS;
        while !brut.is_char_boundary(coupe) {
            coupe -= 1;
        }
        (true, &brut[..coupe])
    } else {
        (false, brut.as_str())
    };
    // Colonne ledger STABLE : les octets LUS sont enregistrés AVANT ajout du marqueur (même
    // valeur qu'il soit tronqué ou non — idiom `lire_fichier`, revue E08 S3).
    let octets = retenu.len() as u64;
    let mut texte = retenu.to_owned();
    if tronque {
        texte.push_str(MARQUEUR_TRONCATURE_SCRIPT_STDOUT); // même marqueur que stdout script (AD-12).
    }
    if blocs_non_texte > 0 {
        texte.push_str(&format!("\n[{} blocs non-texte ignorés]", blocs_non_texte));
    }
    SortieMcp { texte, octets, est_erreur, blocs_non_texte }
}

// --- Tests unitaires : extraction bornée + trace JSONL (pur disque temp, zéro réseau) -------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use rmcp::model::TextContent;

    fn texte(t: &str) -> ContentBlock {
        ContentBlock::Text(TextContent::new(t))
    }

    /// Extraction texte seule : blocs `text` concaténés, non-texte ignoré avec note typée.
    #[test]
    fn extraction_texte_seule_et_note_non_texte() {
        let content = vec![texte("premier"), texte("deuxième")];
        let sortie = extraire_texte(&content, false);
        assert_eq!(sortie.texte, "premier\ndeuxième");
        assert_eq!(sortie.octets, "premier\ndeuxième".len() as u64, "octets = octets UTF-8 retenus");
        assert!(!sortie.est_erreur);
        assert_eq!(sortie.blocs_non_texte, 0);
        // `is_error` porté typé (jamais un crash).
        assert!(extraire_texte(&[], true).est_erreur);
    }

    /// Troncature 64 KiB avec marqueur EXPLICITE (jamais silencieuse) — octets = retenus avant
    /// marqueur (colonne ledger stable).
    #[test]
    fn troncature_64_ko_marqueur_explicite() {
        let gros = "x".repeat(PLAFOND_RESULTAT_MCP_OCTETS + 5_000);
        let sortie = extraire_texte(&[texte(&gros)], false);
        assert!(sortie.texte.contains(MARQUEUR_TRONCATURE_SCRIPT_STDOUT), "marqueur explicite");
        assert_eq!(sortie.octets, PLAFOND_RESULTAT_MCP_OCTETS as u64, "octets retenus avant marqueur");
        let sous = extraire_texte(&[texte("court")], false);
        assert!(!sous.texte.contains("tronqué"), "sous le plafond : aucun marqueur");
    }

    /// Le trace `serveurs.jsonl` : envelope AD-4 `{v,ts,kind}`, spawn avant handshake, stop après —
    /// append-only, rien de réécrit (INV-3).
    #[test]
    fn trace_serveurs_enveloppe_ad4() {
        let tmp = std::env::temp_dir().join(format!("bmad-mcp-trace-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        let trace = TraceurServeurs::nouveau(&tmp);
        let mut trace = trace;
        trace.ecrire(
            "2026-12-26T10:00:00+01:00".to_owned(),
            LigneServeur::Spawn {
                serveur: "srv".to_owned(),
                pid: 4242,
                origine: OrigineSpawn::Sonde,
                commande: "python3 serveur.py".to_owned(),
            },
        );
        trace.ecrire(
            "2026-12-26T10:00:01+01:00".to_owned(),
            LigneServeur::Stop { serveur: "srv".to_owned(), pid: 4242, raison: "sonde_ok".to_owned() },
        );
        let brut = std::fs::read_to_string(tmp.join("_bmad-output/mcp/serveurs.jsonl")).unwrap();
        let lignes = bmad_core::lire_lignes(&brut);
        assert_eq!(lignes.len(), 2);
        assert_eq!(lignes[0]["v"], 1, "envelope AD-4");
        assert_eq!(lignes[0]["kind"], "spawn");
        assert_eq!(lignes[0]["serveur"], "srv");
        assert_eq!(lignes[0]["pid"], 4242);
        assert_eq!(lignes[0]["origine"], "sonde");
        assert_eq!(lignes[0]["commande"], "python3 serveur.py");
        assert_eq!(lignes[1]["kind"], "stop");
        assert_eq!(lignes[1]["raison"], "sonde_ok");
        let _ = std::fs::remove_dir_all(&tmp);
    }

    /// Racine vide (`PathBuf::from("")) résolue au répertoire courant à la construction —
    /// convention documentée (main.rs E02-REQ-05). Un chemin vide passé à `current_dir` fait
    /// échouer le spawn en ENOENT (revue visuelle E12-S2 : fixture valide « Injoignable »).
    #[test]
    fn racine_vide_resolue_en_repertoire_courant() {
        let registre = RegistreMcp::nouveau(std::path::PathBuf::new());
        assert_eq!(registre.racine, std::env::current_dir().unwrap(), "racine vide = cwd, jamais un chemin vide");
        assert!(!registre.racine.as_os_str().is_empty(), "jamais de chemin vide après normalisation");
    }

    /// Retrait en plein sonde : l'enfant en handshake jamais complet est tué par `arreter` et sa
    /// clôture `stop{raison:"retrait"}` tracée EXACTEMENT UNE FOIS ; la tâche sonde reprend avec
    /// une erreur sans re-tracer (INV-3 — revue visuelle E12-S2 : enfant orphelin).
    #[test]
    fn arreter_tue_sonde_en_cours_sans_double_stop() {
        let tmp = std::env::temp_dir().join(format!("bmad-mcp-retrait-sonde-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        let script = tmp.join("muet.py");
        std::fs::write(&script, "import time\nwhile True:\n    time.sleep(0.1)\n").unwrap();
        let registre = std::sync::Arc::new(RegistreMcp::nouveau(tmp.clone()));
        registre.ajouter("mu", &format!("python3 {}", script.display()));
        let bornes = McpBornes::standard();
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        let trace = tmp.join("_bmad-output").join("mcp").join("serveurs.jsonl");
        let err = rt.block_on(async {
            let task = {
                let r = std::sync::Arc::clone(&registre);
                tokio::spawn(async move { r.sonder("mu", &bornes).await })
            };
            for _ in 0..2000 {
                if !registre.enfants.lock().unwrap_or_else(|e| e.into_inner()).is_empty() {
                    break;
                }
                tokio::task::yield_now().await;
            }
            assert!(
                !registre.enfants.lock().unwrap_or_else(|e| e.into_inner()).is_empty(),
                "l'enfant naissant est enregistré tant qu'il n'est pas client stable"
            );
            registre.arreter("mu", "retrait", &bornes).await;
            registre.retirer("mu");
            task.await.expect("tâche sonde paniquée?").err()
        });
        let brut = std::fs::read_to_string(&trace).unwrap_or_default();
        let lignes = bmad_core::lire_lignes(&brut);
        let stops: Vec<_> = lignes.iter().filter(|l| l["kind"] == "stop").collect();
        assert_eq!(stops.len(), 1, "stop exactement une fois par processus : {}", brut);
        assert_eq!(stops[0]["raison"], "retrait", "la raison tracée est celle du retrait");
        assert!(err.is_some(), "la sonde a repris avec une erreur après le kill externe");
        let _ = std::fs::remove_dir_all(&tmp);
    }

    /// Sélection effective + specs à l'assemblage : seuls les cochés sont publiés, namespaceés,
    /// schémas tels quels ; serveur en collision EXCLU.
    #[test]
    fn specs_selection_et_collision() {
        use bmad_core::mcp::OutilDecouvert;
        let tmp = std::env::temp_dir().join(format!("bmad-mcp-specs-{}", std::process::id()));
        let registre = RegistreMcp::nouveau(tmp.clone());
        registre.ajouter("srv", "python3 x.py");
        // Miroir simulé : deux outils découverts, un seul coché.
        {
            let mut miroir = registre.miroir.lock().unwrap();
            miroir[0].outils_decouverts = vec![
                OutilDecouvert { nom: "lire".to_owned(), description: "lit".to_owned(), schema: serde_json::json!({"type": "object"}) },
                OutilDecouvert { nom: "ecrire".to_owned(), description: "écrit".to_owned(), schema: serde_json::json!({"type": "object"}) },
            ];
            miroir[0].outils_coches = vec!["lire".to_owned()];
        }
        registre.recalculer_collisions();
        let selection = registre.selection_effective(None);
        let specs = registre.specs_assemblees(&selection);
        assert_eq!(specs.len(), 1, "« jamais tout-en-um » : seul le coché est publié");
        assert_eq!(specs[0].function.name, "srv__lire");
        assert_eq!(specs[0].function.parameters, serde_json::json!({"type": "object"}), "schéma tel que publié");

        // Serveur en collision (nom réservé) : exclu des specs malgré la sélection.
        registre.ajouter("reserve", "python3 y.py");
        {
            let mut miroir = registre.miroir.lock().unwrap();
            miroir[1].outils_decouverts = vec![OutilDecouvert {
                nom: "read_file".to_owned(),
                description: String::new(),
                schema: serde_json::json!({}),
            }];
            miroir[1].outils_coches = vec!["read_file".to_owned()];
        }
        registre.recalculer_collisions();
        assert!(registre.en_collision("reserve"));
        let selection = registre.selection_effective(None);
        let specs = registre.specs_assemblees(&selection);
        assert_eq!(specs.len(), 1, "le serveur fautif n'est JAMAIS publié (ombre silencieuse exclue)");
        let _ = std::fs::remove_dir_all(&tmp);
    }

    /// Références session : relâchement d'une session → arrêt `session_release` seulement si plus
    /// AUCUNE session ne référence ; une autre session vivante protège le processus.
    #[tokio::test(flavor = "current_thread")]
    async fn refs_session_protection() {
        let tmp = std::env::temp_dir().join(format!("bmad-mcp-refs-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        let registre = RegistreMcp::nouveau(tmp.clone());
        registre.referencer("a", "srv");
        registre.referencer("b", "srv");
        let bornes = McpBornes { sonde: Duration::from_millis(500), appel: Duration::from_millis(500), arret: Duration::from_millis(100) };
        // Relâchement de « a » : « b » référence encore → AUCUN arrêt (pas de ligne stop non plus).
        registre.relacher_session("a", &bornes).await;
        assert!(registre.refs_session.lock().unwrap().contains_key("b"));
        // Relâchement de « b » : plus personne → arrêt tenté (no-op honnête ici, aucun client vivant).
        registre.relacher_session("b", &bornes).await;
        assert!(registre.refs_session.lock().unwrap().is_empty());
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
