//! `bmad-engine/src/outils.rs` — SEUL point d'exécution des outils (E08 S3 / AD-11).
//!
//! Atteint uniquement depuis la boucle de dispatch de `tour()` (AD-9) : la validation pure
//! (`bmad-core::outils`) a déjà donné des [`ArgumentsValidees`] — ici, l'exécution réelle :
//! lectures bornées 256 KiB avec marqueur explicite, glob borné 500 entrées, écriture confinée
//! `_bmad-output/**` (le CONTENU n'est jamais renvoyé à l'appelant du ledger), `uv run` en argv
//! array (`kill_on_drop`, timeout surchargeable, stdout 64 KiB + stderr 16 KiB bornés, causes
//! typées `timeout_script`/`uv_absent`, `Annuler` tue le processus).
//!
//! Défense en profondeur : la confinement LEXICAL pur vit dans le core ; chaque opération qui
//! touche le disque re-canonise ici et re-vérifie `starts_with(racine)` (symlinks compris).
//! Aucun shell n'est jamais invoqué : `uv run` est spawné en argv array, pas de `sh -c`.

use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::mpsc;

use tokio::io::AsyncReadExt;

use bmad_core::outils::{
    confiner, ArgumentsValidees, MARQUEUR_TRONCATURE_GLOB, MARQUEUR_TRONCATURE_LECTURE,
    MARQUEUR_TRONCATURE_SCRIPT_STDERR, MARQUEUR_TRONCATURE_SCRIPT_STDOUT, PLAFOND_GLOB_ENTREES,
    PLAFOND_LECTURE_OCTETS, PLAFOND_SCRIPT_STDERR_OCTETS, PLAFOND_SCRIPT_STDOUT_OCTETS,
};
use bmad_core::Details;
use crate::{EngineEvent, Session};

/// Timeout PAR exécution de script quand rien ne le surcharge (AD-12 — valeur PROPOSÉE,
/// surcharge [`crate::OptionsMoteur::timeout_script`] pour les tests).
pub const TIMEOUT_SCRIPT_DEFAUT: std::time::Duration = std::time::Duration::from_secs(120);

/// Script FIXÉ de la mutation `update_state` médiatisée (E08 S4, AD-13) : le moteur choisit le
/// script et l'argv (`--project-root <racine> mark <dossier> <ticket> <etat>`) — le modèle ne
/// choisit JAMAIS le script ni le chemin ; surcharge de test via [`crate::OptionsMoteur::script_tickets_py`].
pub const SCRIPT_TICKETS_PY_DEFAUT: &str = "_bmad/method/scripts/tickets.py";

/// Erreurs d'exécution typées — causes citables au `tool_result` (`cause`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErreurExecution {
    /// Chemin résolvant hors de la racine projet AU DISQUE (canonisation, symlinks compris) —
    /// doublure défensive du confinement lexical du core.
    HorsRacine,
    /// Fichier introuvable (lecture).
    Introuvable,
    /// Erreur d'E/S quelle qu'elle soit — le message est citable, jamais un panic.
    EntreeSortie(String),
    /// `uv` introuvable sur la machine (AD-12 : cause typée, jamais un panic).
    UvAbsent,
    /// Timeout d'exécution script écoulé (processus tué — `kill_on_drop`).
    TimeoutScript,
    /// Annulation du tour en plein script : le processus est TU (AD-15), l'appelant acquitte.
    Annule,
}

impl ErreurExecution {
    /// Code citable au ledger (`tool_result.cause`).
    pub fn code(&self) -> &'static str {
        match self {
            ErreurExecution::HorsRacine => "hors_racine",
            ErreurExecution::Introuvable => "introuvable",
            ErreurExecution::EntreeSortie(_) => "entree_sortie",
            ErreurExecution::UvAbsent => "uv_absent",
            ErreurExecution::TimeoutScript => "timeout_script",
            ErreurExecution::Annule => "annule",
        }
    }

    /// Message lisible (rendu au modèle, borné une ligne).
    pub fn message(&self) -> String {
        match self {
            ErreurExecution::HorsRacine => "chemin hors de la racine projet (canonisation disque)".to_owned(),
            ErreurExecution::Introuvable => "fichier introuvable".to_owned(),
            ErreurExecution::EntreeSortie(m) => m.clone(),
            ErreurExecution::UvAbsent => "`uv` est absent de la machine — script non exécutable".to_owned(),
            ErreurExecution::TimeoutScript => "timeout d'exécution du script (processus tué)".to_owned(),
            ErreurExecution::Annule => "annulation du tour en plein script (processus tué)".to_owned(),
        }
    }
}

/// Le résultat d'une lecture bornée : texte retenu + octets retenus (jamais au-delà du plafond).
#[derive(Debug, Clone)]
pub struct Lecture {
    pub texte: String,
    pub octets: u64,
    pub tronque: bool,
}

/// Canonise la racine projet et vérifie qu'un chemin absolu y BELONGE toujours (défense en
/// profondeur au disque : symlinks compris). `None` = hors racine.
fn dans_racine(racine: &Path, absolu: &Path) -> Option<PathBuf> {
    let racine_canon = racine.canonicalize().ok()?;
    // Le parent doit exister pour canoniser ; sinon (fichier neuf) on remonte au plus haut parent
    // existant et on ré-attache les composants finaux (l'écriture crée le reste).
    let mut cible = absolu.to_path_buf();
    let mut attendus: Vec<std::ffi::OsString> = Vec::new();
    loop {
        match cible.canonicalize() {
            Ok(canon) => {
                let mut plein = canon;
                for composant in attendus.iter().rev() {
                    plein.push(composant);
                }
                return plein.starts_with(&racine_canon).then_some(plein);
            }
            Err(_) => {
                // Le composant QUI SORT est celui du chemin AVANT pop (sinon on ré-attacherait
                // le nom du parent au lieu du fichier — bug attrapé par `write_artifact` neuf).
                let composant = cible.file_name()?.to_os_string();
                if !cible.pop() {
                    return None;
                }
                attendus.push(composant);
            }
        }
    }
}

/// `read_file` — lecture bornée 256 KiB, marqueur explicite de troncature (E08-REQ-10).
/// `chemin` est le chemin RELATIF déjà confiné lexiquement par le core ; re-vérifié ici au
/// disque (canonisation). Jamais de contenu au ledger — l'appelant ne trace que cible + octets.
pub fn lire_fichier(racine: &Path, chemin: &str) -> Result<Lecture, ErreurExecution> {
    let absolu = racine.join(chemin);
    let canon = dans_racine(racine, &absolu).ok_or(ErreurExecution::HorsRacine)?;
    if !canon.is_file() {
        return Err(ErreurExecution::Introuvable);
    }
    // Lecture bornée : plafond + 1 octet suffit à décide de la troncature sans déverser le fichier.
    use std::io::Read;
    let fichier = std::fs::File::open(&canon).map_err(|e| ErreurExecution::EntreeSortie(e.to_string()))?;
    let mut brut = Vec::new();
    fichier
        .take((PLAFOND_LECTURE_OCTETS + 1) as u64)
        .read_to_end(&mut brut)
        .map_err(|e| ErreurExecution::EntreeSortie(e.to_string()))?;
    let tronque = brut.len() > PLAFOND_LECTURE_OCTETS;
    if tronque {
        brut.truncate(PLAFOND_LECTURE_OCTETS);
    }
    // Colonne ledger STABLE : les octets LUS sont enregistrés AVANT ajout du marqueur — même
    // valeur qu'il soit tronqué ou non (revue E08 S3).
    let octets = brut.len() as u64;
    let texte = String::from_utf8_lossy(&brut).into_owned();
    let texte = if tronque { format!("{texte}{MARQUEUR_TRONCATURE_LECTURE}") } else { texte };
    Ok(Lecture { texte, octets, tronque })
}

/// `glob` — parcours borné à [`PLAFOND_GLOB_ENTREES`] entrées, marqueur explicite au-delà
/// (E08-REQ-10). Motif : segments séparés par `/`, `*` dans un segment, `**` sur plusieurs.
/// Les répertoires `.git` et `target` sont sautés (bruit non utile au modèle).
pub fn globber(racine: &Path, repertoire: &str, motif: &str) -> Result<Vec<String>, ErreurExecution> {
    let depart = if repertoire.is_empty() {
        racine.to_path_buf()
    } else {
        racine.join(confiner(repertoire).map_err(|_| ErreurExecution::HorsRacine)?)
    };
    let canon = dans_racine(racine, &depart).ok_or(ErreurExecution::HorsRacine)?;
    if !canon.is_dir() {
        return Err(ErreurExecution::Introuvable);
    }
    let segments: Vec<String> = motif.split('/').filter(|s| !s.is_empty()).map(str::to_owned).collect();
    let refs: Vec<&str> = segments.iter().map(String::as_str).collect();
    let mut trouves: Vec<String> = Vec::new();
    // (dossier, préfixe relatif, segments de motif DÉJÀ consommés pour descendre jusqu'ici).
    let mut pile = vec![(canon.clone(), String::new(), 0usize)];
    'parcours: while let Some((dossier, prefixe, consommees)) = pile.pop() {
        let Ok(lecture) = std::fs::read_dir(&dossier) else { continue };
        let mut entrees: Vec<_> = lecture.filter_map(|e| e.ok()).collect();
        entrees.sort_by_key(|e| e.file_name()); // déterminisme du ledger et du fil re-POSTé.
        for entree in entrees {
            let nom = entree.file_name().to_string_lossy().into_owned();
            if nom == ".git" || nom == "target" || nom == "node_modules" {
                continue;
            }
            let chemin = entree.path();
            let relatif = if prefixe.is_empty() { nom.clone() } else { format!("{prefixe}/{nom}") };
            if chemin.is_file() {
                // Matching sur les COMPOSANTS du chemin relatif — jamais la chaîne entière : un
                // motif à segments (`_bmad-output/**`, `docs/*.md`) ne peut pas matcher un
                // chemin non découpé (bug attrapé par la matrice E08-REQ-10).
                let composants: Vec<&str> = relatif.split('/').collect();
                if marche(&refs, &composants) {
                    if trouves.len() >= PLAFOND_GLOB_ENTREES {
                        break 'parcours;
                    }
                    trouves.push(relatif);
                }
            } else if chemin.is_dir() && peut_descendre(&refs, consommees, &nom) {
                let suivantes = match refs.get(consommees) {
                    Some(&"**") => consommees, // `**` consomme 0 segment à la descente
                    Some(_) => consommees + 1, // segment littéral consommé
                    None => consommees,
                };
                pile.push((chemin, relatif, suivantes));
            }
        }
    }
    trouves.sort();
    Ok(trouves)
}

/// Matching pur d'un motif glob sur un chemin relatif segment par segment : `**` consomme zéro
/// ou plusieurs segments, `*` n'excède jamais un segment.
fn marche(segments: &[&str], composants: &[&str]) -> bool {
    match (segments.first(), composants.first()) {
        (None, None) => true,
        (Some(&"**"), _) => {
            // `**` consomme 0..n segments puis la suite doit matcher le reste.
            (0..=composants.len()).any(|k| marche(&segments[1..], &composants[k..]))
        }
        (Some(&segment), Some(&composant)) => match_segment(segment, composant) && marche(&segments[1..], &composants[1..]),
        _ => false,
    }
}

/// Vrai si un répertoire de nom `nom` peut mener à une correspondance : segment COURANT du
/// motif (celui non encore consommé pour descendre jusqu'ici) — `**` autorise toujours la
/// descente, sinon match littéral. Tenir compte de la consommation évite d'élaguer les
/// sous-répertoires d'un motif profond (`docs/**` descendrait sinon dans `docs/sub`).
fn peut_descendre(segments: &[&str], consommees: usize, nom: &str) -> bool {
    match segments.get(consommees) {
        None => false,
        Some(&"**") => true,
        Some(&premier) => match_segment(premier, nom),
    }
}

/// Matching d'un segment simple (`*` y compris) — jamais de `/`.
fn match_segment(motif: &str, nom: &str) -> bool {
    if !motif.contains('*') {
        return motif == nom;
    }
    let morceaux: Vec<&str> = motif.split('*').collect();
    let mut reste = nom;
    for (i, morceau) in morceaux.iter().enumerate() {
        if morceau.is_empty() {
            continue;
        }
        if i == 0 {
            if !reste.starts_with(morceau) {
                return false;
            }
            reste = &reste[morceau.len()..];
        } else if i == morceaux.len() - 1 {
            if !reste.ends_with(morceau) {
                return false;
            }
            reste = &reste[..reste.len() - morceau.len()];
        } else if let Some(pos) = reste.find(morceau) {
            reste = &reste[pos + morceau.len()..];
        } else {
            return false;
        }
    }
    true
}

/// `write_artifact` — écriture confinée `_bmad-output/**` (déjà vérifiée lexiquement par le
/// core ; re-vérifiée au disque ici). Le CONTENU n'est jamais renvoyé ni loggé : uniquement la
/// taille écrite (octets) pour le ledger (E08-REQ-19).
pub fn ecrire_artefact(racine: &Path, chemin: &str, contenu: &str) -> Result<u64, ErreurExecution> {
    let absolu = racine.join(chemin);
    let canon = dans_racine(racine, &absolu).ok_or(ErreurExecution::HorsRacine)?;
    // Préfixe `_bmad-output/` re-vérifié AU DISQUE (la racine canonisée peut différer de la
    // lettre de la racine logique — le préfixe porte sur le chemin relatif, déjà garanti par
    // `confiner_ecriture` côté core ; on re-vérifie l'accès physique ici).
    let relatif = chemin;
    if !relatif.starts_with("_bmad-output/") {
        return Err(ErreurExecution::HorsRacine);
    }
    if let Some(parent) = canon.parent() {
        std::fs::create_dir_all(parent).map_err(|e| ErreurExecution::EntreeSortie(e.to_string()))?;
    }
    std::fs::write(&canon, contenu.as_bytes()).map_err(|e| ErreurExecution::EntreeSortie(e.to_string()))?;
    Ok(contenu.len() as u64)
}

/// Vrai si la cible d'un `write_artifact` EXISTE déjà au disque — classificateur destructeur
/// (AD-13) : en S4, une cible existante = suspension `ApprobationRequise`, jamais exécuté
/// sans décision explicite.
pub fn cible_existante(racine: &Path, chemin: &str) -> bool {
    match racine.join(chemin).canonicalize() {
        Ok(canon) => {
            let racine_canon = racine.canonicalize().unwrap_or_else(|_| racine.to_path_buf());
            canon.starts_with(racine_canon) && canon.is_file()
        }
        Err(_) => false,
    }
}

/// Sortie d'un script whitelisté : stdout/stderr bornés (marqueurs explicites), code de sortie.
#[derive(Debug, Clone)]
pub struct SortieScript {
    pub stdout: String,
    pub stderr: String,
    /// Octets retenus (stdout + stderr bornés).
    pub octets: u64,
    pub code: Option<i32>,
}

/// Tolérance accordée aux lecteurs stdout/stderr APRÈS un timeout : instantanée après un kill
/// propre ; bornée pour qu'un petit-enfant orphelin tenant le tube ouvert (AD-12) ne puisse
/// jamais transformer un timeout typé en hang.
const TOLERANCE_LECTEURS_APRES_TIMEOUT: std::time::Duration = std::time::Duration::from_millis(250);

/// Exécute `uv run <script> <argv…>` en argv array — JAMAIS de shell (AD-12). `Annuler` du tour
/// tue le processus (`kill_on_drop` + drop) ; timeout borné → [`ErreurExecution::TimeoutScript`]
/// (processus tué) ; `uv` absent → [`ErreurExecution::UvAbsent`]. Les lectures stdout/stderr
/// sont bornées pièce à pièce : la mémoire ne déborde jamais au-delà des plafonds + marqueurs.
pub async fn lancer_script(
    racine: &Path,
    script: &str,
    argv: &[String],
    timeout: std::time::Duration,
    annulation: &mut tokio::sync::watch::Receiver<bool>,
) -> Result<SortieScript, ErreurExecution> {
    let mut commande = tokio::process::Command::new("uv");
    commande
        .arg("run")
        .arg(script)
        .args(argv)
        .current_dir(racine)
        .kill_on_drop(true)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .stdin(std::process::Stdio::null());
    let mut enfant = commande.spawn().map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            ErreurExecution::UvAbsent
        } else {
            ErreurExecution::EntreeSortie(e.to_string())
        }
    })?;

    let stdout = enfant.stdout.take().expect("stdout piped");
    let stderr = enfant.stderr.take().expect("stderr piped");
    let lecteur_stdout = tokio::spawn(lire_borne(stdout, PLAFOND_SCRIPT_STDOUT_OCTETS, MARQUEUR_TRONCATURE_SCRIPT_STDOUT));
    let lecteur_stderr = tokio::spawn(lire_borne(stderr, PLAFOND_SCRIPT_STDERR_OCTETS, MARQUEUR_TRONCATURE_SCRIPT_STDERR));

    let attendu = async {
        tokio::select! {
            biased;
            _ = annulation_pose(annulation) => Err(ErreurExecution::Annule),
            code = enfant.wait() => code.map_err(|e| ErreurExecution::EntreeSortie(e.to_string())),
        }
    };
    let code = match tokio::time::timeout(timeout, attendu).await {
        Ok(resultat) => resultat?,
        Err(_) => {
            // Timeout : tue le processus (kill_on_drop garde le cas annulation/drop). Les lecteurs
            // sont bornés : un petit-enfant orphelin peut tenir le tube ouvert (kill mono-niveau,
            // limitation documentée AD-12) — on n'attend JAMAIS indéfiniment, la cause typée
            // remonte immédiatement ; les lecteurs detachés finiront leur vie à l'EOF du tube.
            let _ = enfant.start_kill();
            let _ = tokio::time::timeout(TOLERANCE_LECTEURS_APRES_TIMEOUT, lecteur_stdout).await;
            let _ = tokio::time::timeout(TOLERANCE_LECTEURS_APRES_TIMEOUT, lecteur_stderr).await;
            return Err(ErreurExecution::TimeoutScript);
        }
    };

    let (stdout, _) = lecteur_stdout
        .await
        .map_err(|e| ErreurExecution::EntreeSortie(e.to_string()))?
        .map_err(|e| ErreurExecution::EntreeSortie(e.to_string()))?;
    let (stderr, _) = lecteur_stderr
        .await
        .map_err(|e| ErreurExecution::EntreeSortie(e.to_string()))?
        .map_err(|e| ErreurExecution::EntreeSortie(e.to_string()))?;
    let octets = (stdout.len() + stderr.len()) as u64;
    Ok(SortieScript { stdout, stderr, octets, code: code.code() })
}

/// Lecture bornée d'un tube : au plus `plafond` octets retenus + marqueur explicite de
/// troncature. Après troncature, le tube est DRAINÉ et jeté jusqu'à EOF — sinon un script qui
/// écrit plus que le plafond se bloque en écriture sur le tube plein et le tour se termine en
/// `timeout_script` FAUX (REQ-10 attend troncature + marqueur, jamais un timeout).
async fn lire_borne(mut tube: impl AsyncReadExt + Unpin, plafond: usize, marqueur: &'static str) -> std::io::Result<(String, bool)> {
    let mut brut = Vec::new();
    let mut buf = [0u8; 8192];
    let mut tronque = false;
    loop {
        match tube.read(&mut buf).await {
            Ok(0) => break,
            Ok(n) => {
                if brut.len() + n > plafond {
                    let restant = plafond.saturating_sub(brut.len());
                    brut.extend_from_slice(&buf[..restant]);
                    tronque = true;
                    break;
                }
                brut.extend_from_slice(&buf[..n]);
            }
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(_) => break, // tube fermé avec le processus : sortie telle quelle.
        }
    }
    if tronque {
        // Draine et jette le tube jusqu'à EOF : libère l'écrivain du script (sinon blocage sur
        // tube plein → faux `timeout_script` après 120 s).
        let mut poubelle = [0u8; 8192];
        while let Ok(n) = tube.read(&mut poubelle).await {
            if n == 0 {
                break;
            }
        }
    }
    let texte = String::from_utf8_lossy(&brut).into_owned();
    let texte = if tronque { format!("{texte}{marqueur}") } else { texte };
    Ok((texte, tronque))
}

/// Attend que l'annulation du tour soit posée (même idiome que la boucle SSE d'E06) — canal
/// fermé = plus de signal possible, la tâche continue.
async fn annulation_pose(annulation: &mut tokio::sync::watch::Receiver<bool>) {
    loop {
        match annulation.changed().await {
            Ok(()) => return,
            Err(_) => std::future::pending::<()>().await,
        }
    }
}

// --- Point de dispatch unique (AD-11) : validation pure → gardes S3 → exécution bornée --------------------------

/// Le statut d'un appel abouti — vocabulaire AD-14 (`tool_result.statut`). E08 S4 : le
/// vocabulaire s'étend ADDITIVEMENT de `refus_utilisateur` (décision « Refuser » rendue au
/// modèle) et `annule` (attente d'approbation annulée — tracée au ledger comme les autres
/// kinds outils) ; les readers ledger n'parserent pas le statut (aucun lecteur impacté).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatutAppel {
    Ok,
    RefusGardeFou,
    Erreur,
    Timeout,
    /// E08 S4 — l'appel a été REFUSÉ par l'utilisateur (AD-13) : résultat typé rendu au modèle,
    /// boucle reprise sous les mêmes bornes ; statut NORMAL au même titre que `ok` (pas une erreur).
    RefusUtilisateur,
    /// E08 S4 — l'appel suspendu en attente d'approbation a été ANNULÉ (« ■ Arrêter », AD-15) :
    /// jamais exécuté, tracé `tool_result{statut:"annule"}` au ledger (INV-3).
    Annule,
}

impl StatutAppel {
    pub fn as_str(self) -> &'static str {
        match self {
            StatutAppel::Ok => "ok",
            StatutAppel::RefusGardeFou => "refus_garde_fou",
            StatutAppel::Erreur => "erreur",
            StatutAppel::Timeout => "timeout",
            StatutAppel::RefusUtilisateur => "refus_utilisateur",
            StatutAppel::Annule => "annule",
        }
    }
}

/// La sortie d'un appel d'outil abouti : statut + code citable + texte rendu au modèle + octets
/// retenus. Le texte est TOUJOURS borné par les plafonds AD-12 (jamais rejoué comme commande).
pub struct SortieAppel {
    pub statut: StatutAppel,
    /// Code citable (`tool_result.cause`) — refus : code du garde-fou ; erreur : cause typée.
    pub code: Option<String>,
    /// Texte rendu au modèle comme résultat d'outil (E08-REQ-09 : refus COMME résultat).
    pub texte_modele: String,
    /// Octets retenus (sortie bornée, ou taille des arguments pour un refus).
    pub octets: u64,
    /// E12 S1 (AD-22 point 4, ADDITIF) — le résultat vient d'une source EXTERNE (serveur MCP) :
    /// marqué `externe:true` + `source` au ledger/événements ; le fil est préfixé du marqueur
    /// `[CONTENU EXTERNE NON FIABLE — source: …]` et le TAINT du tour est posé par l'appelant.
    pub externe: bool,
    /// E12 S1 — la source citable (`<serveur>/<outil>`) ; `None` pour un résultat cœur.
    pub source: Option<String>,
}

impl SortieAppel {
    /// Texte rendu au modèle — le refus typé y compris (« message (code) »), jamais un silence
    /// (E08-REQ-09 ; le protocole exige un message `role:"tool"` par tool call).
    pub fn texte_pour_modele(&self) -> String {
        match self.statut {
            StatutAppel::Ok => self.texte_modele.clone(),
            _ => format!("{} ({})", self.texte_modele, self.code.as_deref().unwrap_or("?")),
        }
    }
}

/// E08 S4 (AD-13) — contexte de suspension d'un appel destructeur : le point d'exécution émet
/// [`EngineEvent::ApprobationRequise`] via ce canal, enregistre l'attente sur la session (slot
/// à id unique), trace l'annulation de l'appel suspendu au ledger de la session, et relaie
/// `update_state` approuvé vers le script FIXÉ [`SCRIPT_TICKETS_PY_DEFAUT`].
pub(crate) struct ContexteApprobation<'a> {
    pub session: &'a std::sync::Arc<Session>,
    pub evt_tx: &'a mpsc::Sender<EngineEvent>,
    pub cle: &'a str,
    pub tour: u32,
    pub appel: u32,
    /// La `cible` citable du ledger (même texte que `tool_call.cible`) — relaée verbatim
    /// dans `ApprobationRequise.cible` (INV-2).
    pub cible: &'a str,
    pub script_tickets_py: &'a str,
    /// E12 S1 (AD-22 point 2) — le registre MCP : la voie MCP vit DANS ce seam unique (AD-11),
    /// aucun autre chemin n'atteint un serveur MCP.
    pub mcp: &'a crate::mcp::RegistreMcp,
    /// E12 S1 — bornes MCP effectives (sonde/appel/arrêt ; surcharges de test via `OptionsMoteur`).
    pub bornes_mcp: &'a crate::mcp::McpBornes,
    /// E12 S1 (AD-22 point 4) — le TAINT du tour : `Some(source)` dès qu'un résultat externe est
    /// entré au fil CE tour. Tant qu'il est posé, TOUT appel ultérieur du même tour est classé
    /// destructeur (approbation explicite, surface AD-13) — « enchaînement après contenu externe
    /// non fiable : <source> ». Réinitialisé à chaque tour utilisateur (locale au tour).
    pub taint: Option<&'a str>,
}

/// LE point d'application des garde-fous (AD-11) : validation pure (`bmad-core::outils`),
/// classificateur destructeur S4 (AD-13 — SUSPENSION `ApprobationRequise`, plus refus typé),
/// puis exécution bornée. Atteint uniquement depuis la boucle de dispatch de `tour()`.
/// `None` = annulation du tour (AD-15) : en plein script le processus est tué
/// (`kill_on_drop`) ; en attente d'approbation l'appel suspendu est tracé `annule` ICI puis
/// l'appelant acquitte (règle d'or K3a).
pub(crate) async fn executer_appel(
    racine: &Path,
    nom: &str,
    arguments: &str,
    whitelist_scripts: &[String],
    timeout_script: std::time::Duration,
    annulation: &mut tokio::sync::watch::Receiver<bool>,
    contexte: &ContexteApprobation<'_>,
) -> Option<SortieAppel> {
    // 0. E12 S1 (AD-22 point 2) — voie MCP DANS le seam unique : un nom namespaceé
    // `<serveur>__<outil>` dont le serveur est CONFIGURÉ emprunte la voie MCP (validation
    // sélection + bornes AVANT exécution, exécution via `RegistreMcp` tracée). Un nom
    // namespaceé inconnu retombe sur la validation cœur → refus `schema_invalide` tracé.
    if let Some((serveur, outil)) = bmad_core::mcp::decomposer_namespace(nom) {
        if contexte.mcp.serveur(serveur).is_some() {
            return executer_appel_mcp(contexte, serveur, outil, arguments, annulation).await;
        }
    }

    // 0bis. E13 S1 (AD-22 point 5) — voie WEB dans le seam unique (AD-11) : `web_search` /
    // `fetch_url` (noms RÉSERVÉS côté MCP — un serveur ne peut pas les porter). Même discipline
    // que la voie MCP : branche dédiée AVANT `valider_appel` (le refus `recherche_desactivee`
    // dépend de l'état miroité, pas de la validation pure) ; `bmad_core::outils::valider_appel`
    // continue de REFUSER ces noms — défense en profondeur si la branche était sautée.
    if bmad_core::outils::OUTILS_WEB.contains(&nom) {
        return executer_appel_web(contexte, nom, arguments, annulation).await;
    }

    // 1. Validation pure (E08-REQ-06, AD-11/12) — JAMAIS exécuté hors whitelist. Le refus est
    // tracé (`tool_result`) et rendu au modèle ; la borne AD-10 coupe l'entêtement.
    let whitelist_refs: Vec<&str> = whitelist_scripts.iter().map(String::as_str).collect();
    let valide = match bmad_core::outils::valider_appel(nom, arguments, &whitelist_refs) {
        Ok(valide) => valide,
        Err(refus) => {
            return Some(SortieAppel {
                externe: false,
                source: None,
                statut: StatutAppel::RefusGardeFou,
                code: Some(refus.code().to_owned()),
                texte_modele: refus.message(),
                octets: arguments.len() as u64,
            })
        }
    };

    // 2. Classificateur destructeur S4 (AD-13) — LE seam : `write_artifact` sur cible EXISTANTE
    // ou tout `update_state` → SUSPENSION `ApprobationRequise` (aucune restructuration de la
    // boucle : l'émission, l'attente et les acquits réutilisent les idiomes S1/S3).
    match suspendre_si_destructeur(racine, nom, arguments.len() as u64, &valide, annulation, contexte).await {
        IssueSuspension::NonDestructeur | IssueSuspension::Approuve => {} // l'exécution bornée suit.
        // Refus (E08-REQ-15) : résultat typé rendu au modèle — la boucle reprend sous les mêmes
        // bornes ; le couple `tool_call`/`tool_result{refus_utilisateur}` est tracé par l'appelant.
        IssueSuspension::Refus(sortie) => return Some(sortie),
        // Annulation en attente (E08-REQ-16) : le `tool_result{annule}` est DÉJÀ tracé par la
        // suspension ; l'appelant acquitte le tour avec son partiel (règle d'or, K3a).
        IssueSuspension::Annule => return None,
    }

    // 3. Exécution bornée — un seul point (AD-11), aucun shell jamais (argv array).
    Some(match valide {
        ArgumentsValidees::LectureChemin { chemin } => match lire_fichier(racine, &chemin) {
            Ok(lecture) => SortieAppel {
                externe: false,
                source: None,
                statut: StatutAppel::Ok,
                code: None,
                texte_modele: lecture.texte,
                octets: lecture.octets,
            },
            Err(e) => erreur_sortie(&e, arguments),
        },
        ArgumentsValidees::Glob { repertoire, motif } => match globber(racine, &repertoire, &motif) {
            Ok(mut liste) => {
                // Plafond 500 entrées (E08-REQ-10) : marqueur EXPLICITE, jamais silencieux.
                let marque = liste.len() >= PLAFOND_GLOB_ENTREES;
                if marque {
                    liste.push(MARQUEUR_TRONCATURE_GLOB.to_owned());
                }
                let texte = liste.join("\n");
                SortieAppel {
                externe: false,
                source: None,
                    statut: StatutAppel::Ok,
                    code: None,
                    octets: texte.len() as u64,
                    texte_modele: if texte.is_empty() { "(aucune entrée)".to_owned() } else { texte },
                }
            }
            Err(e) => erreur_sortie(&e, arguments),
        },
        ArgumentsValidees::EcrireArtefact { chemin, contenu, .. } => match ecrire_artefact(racine, &chemin, &contenu) {
            Ok(octets) => SortieAppel {
                externe: false,
                source: None,
                // Le CONTENU n'est ni renvoyé brut ni loggé : cible + octets seulement
                // (E08-REQ-19 — l'artefact sur disque est la preuve).
                statut: StatutAppel::Ok,
                code: None,
                texte_modele: format!("artefact écrit : {chemin} ({octets} octets)"),
                octets,
            },
            Err(e) => erreur_sortie(&e, arguments),
        },
        ArgumentsValidees::Script { script, argv } => {
            match lancer_script(racine, &script, &argv, timeout_script, annulation).await {
                Ok(sortie) => {
                    let mut texte = sortie.stdout;
                    if !sortie.stderr.is_empty() {
                        if !texte.is_empty() {
                            texte.push('\n');
                        }
                        texte.push_str(&format!("[stderr] {}", sortie.stderr));
                    }
                    match sortie.code {
                        Some(0) | None => SortieAppel {
                externe: false,
                source: None,
                            statut: StatutAppel::Ok,
                            code: None,
                            texte_modele: texte,
                            octets: sortie.octets,
                        },
                        Some(code) => SortieAppel {
                externe: false,
                source: None,
                            statut: StatutAppel::Erreur,
                            code: Some(format!("exit_{code}")),
                            texte_modele: format!("le script a quitté avec le code {code}"),
                            octets: sortie.octets,
                        },
                    }
                }
                // Annulation en plein script (AD-15) : processus tué — l'appelant acquitte.
                Err(ErreurExecution::Annule) => return None,
                Err(ErreurExecution::TimeoutScript) => SortieAppel {
                externe: false,
                source: None,
                    statut: StatutAppel::Timeout,
                    code: Some("timeout_script".to_owned()),
                    texte_modele: ErreurExecution::TimeoutScript.message(),
                    octets: 0,
                },
                Err(e) => erreur_sortie(&e, arguments),
            }
        }
        // `update_state` approuvé (E08 S4, AD-13) : mutation MÉDIATISÉE via `tickets.py mark` —
        // argv FIXÉ par le moteur (le modèle ne choisit jamais le script ni le chemin ; AD-4 :
        // le modèle n'écrit JAMAIS le ledger de session). Sortie non nulle = `erreur` typée
        // tracée, JAMAIS un faux vert (INV-2).
        ArgumentsValidees::MettreAJour { dossier, ticket, etat, .. } => {
            // Garde argv (EC-3) : valeurs vides ou `-`-préfixées ne partent JAMAIS vers argparse
            // (`tickets.py mark -h` imprime l'aide et sort en 0 → faux vert possible) ; `dossier`
            // absolu ou à composants `..` est REJETÉ de même — `tickets.py locate_dir` emploie le
            // dossier TEL QUEL s'il existe ou est absolu (cwd du script = racine), il muterait donc
            // un arbre de tickets HORS de la racine projet, et le payload d'approbation
            // (`cible` = « {ticket} → {etat} ») n'expose PAS le dossier (invisible à Gilles).
            // `ticket` est sûr (lookup d'arbre `resolve_ticket`, jamais de jointure de chemin) ;
            // `etat` borné par `choices=STATUSES` d'argparse. Refus typé tracé au ledger AVANT
            // tout lancement de script.
            let dossier_hors_racine = Path::new(dossier.as_str()).is_absolute()
                || Path::new(dossier.as_str()).components().any(|c| c == std::path::Component::ParentDir);
            if [dossier.as_str(), ticket.as_str(), etat.as_str()].iter().any(|v| v.is_empty() || v.starts_with('-'))
                || dossier_hors_racine
            {
                SortieAppel {
                externe: false,
                source: None,
                    statut: StatutAppel::Erreur,
                    code: Some("argument_invalide".to_owned()),
                    texte_modele: "mise à jour refusée — « dossier », « ticket » et « etat » doivent être non vides, ne pas commencer par « - », et « dossier » doit rester dans la racine du projet".to_owned(),
                    octets: arguments.len() as u64,
                }
            } else {
            let libelle = format!("{ticket} → {etat}");
            let argv: Vec<String> = vec![
                "--project-root".to_owned(),
                racine.display().to_string(),
                "mark".to_owned(),
                dossier,
                ticket,
                etat,
            ];
            match lancer_script(racine, contexte.script_tickets_py, &argv, timeout_script, annulation).await {
                Ok(sortie) => {
                    let mut texte = sortie.stdout;
                    if !sortie.stderr.is_empty() {
                        if !texte.is_empty() {
                            texte.push('\n');
                        }
                        texte.push_str(&format!("[stderr] {}", sortie.stderr));
                    }
                    match sortie.code {
                        Some(0) | None => SortieAppel {
                externe: false,
                source: None,
                            statut: StatutAppel::Ok,
                            code: None,
                            texte_modele: if texte.is_empty() { format!("mise à jour appliquée : {libelle}") } else { texte },
                            octets: sortie.octets,
                        },
                        Some(code) => SortieAppel {
                externe: false,
                source: None,
                            statut: StatutAppel::Erreur,
                            code: Some(format!("exit_{code}")),
                            texte_modele: format!("la mise à jour a échoué — `tickets.py mark` a quitté avec le code {code}"),
                            octets: sortie.octets,
                        },
                    }
                }
                // Annulation en plein `tickets.py mark` (AD-15) : processus tué — l'appelant acquitte.
                Err(ErreurExecution::Annule) => return None,
                Err(ErreurExecution::TimeoutScript) => SortieAppel {
                externe: false,
                source: None,
                    statut: StatutAppel::Timeout,
                    code: Some("timeout_script".to_owned()),
                    texte_modele: ErreurExecution::TimeoutScript.message(),
                    octets: 0,
                },
                Err(e) => erreur_sortie(&e, arguments),
            }
            }
        }
    })
}

/// E12 S1 (AD-22 points 2/4) — la voie MCP DANS le seam unique (AD-11) : validation
/// sélection + bornes AVANT exécution (« jamais tout-en-um » tenu AU DISPATCH — un outil hors
/// sélection est un refus typé tracé, JAMAIS exécuté), puis exécution bornée via `RegistreMcp`
/// (spawn paresseux tracé `spawn{origine:"session"}`, appel 120 s, `Annuler` → kill tracé
/// `stop{annule}`). Tout résultat exécuté porte `externe:true` + `source` `<serveur>/<outil>` —
/// l'appelant prefixe le fil du marqueur `[CONTENU EXTERNE NON FIABLE — …]` et pose le taint du
/// tour. Pas de crate validateur JSON Schema : le serveur valide ses propres arguments (bornes +
/// sélection + timeout + tracé garantis par le moteur, AD-22 point 2). `None` = annulation du
/// tour (AD-15) : le processus est tué et tracé par [`crate::mcp::RegistreMcp::appeler`].
async fn executer_appel_mcp(
    contexte: &ContexteApprobation<'_>,
    serveur: &str,
    outil: &str,
    arguments: &str,
    annulation: &mut tokio::sync::watch::Receiver<bool>,
) -> Option<SortieAppel> {
    let source = format!("{serveur}/{outil}");
    let refus = |code: &str, texte: String| SortieAppel {
        statut: StatutAppel::RefusGardeFou,
        code: Some(code.to_owned()),
        texte_modele: texte,
        octets: arguments.len() as u64,
        externe: false,
        source: None,
    };

    // 1. Collision de nommage À L'ASSEMBLAGE : serveur fautif → refus typé, JAMAIS exécuté
    //    (pas d'ombre silencieuse ; chips barrées tant que la collision tient — état exposé).
    if contexte.mcp.en_collision(serveur) {
        return Some(refus(
            "collision_nommage",
            format!("serveur « {serveur} » en collision de nommage — outils non publiés tant que la collision tient"),
        ));
    }

    // 2. Sélection EFFECTIVE relue À CHAQUE dispatch (override > défaut miroité > vide) : un
    //    outil désélecté en cours de tour devient un refus typé, pas un silence.
    let selection = contexte.mcp.selection_effective(contexte.session.selection_mcp.as_ref());
    if !selection.get(serveur).is_some_and(|coches| coches.iter().any(|c| c == outil)) {
        return Some(refus(
            "outil_non_selectionne",
            format!("outil « {outil} » du serveur « {serveur} » hors de la sélection effective — jamais exécuté"),
        ));
    }

    // 3. Inventaire découvert : un outil inconnu du cache est un refus typé (le serveur est la
    //    source de son propre schéma — aucune publication sans sonde réussie).
    let Some(miroir) = contexte.mcp.serveur(serveur) else {
        return Some(SortieAppel {
            statut: StatutAppel::Erreur,
            code: Some(crate::mcp::ErreurMcp::ServeurInconnu.code().to_owned()),
            texte_modele: crate::mcp::ErreurMcp::ServeurInconnu.message(),
            octets: arguments.len() as u64,
            externe: false,
            source: None,
        });
    };
    if !miroir.outils_decouverts.iter().any(|o| o.nom == outil) {
        return Some(refus(
            "schema_invalide",
            format!("outil « {outil} » inconnu du serveur « {serveur} » — jamais exécuté"),
        ));
    }

    // 4. Bornes : arguments ≤ 256 KiB (valeur cœur `PLAFOND_ARGUMENTS_OCTETS` — le fil re-POSTé
    //    reste maniable, AD-20) et arguments JSON object (le serveur valide le RESTE lui-même).
    if arguments.len() > bmad_core::outils::PLAFOND_ARGUMENTS_OCTETS {
        return Some(refus(
            "trop_gros",
            format!("arguments au-delà de {} octets", bmad_core::outils::PLAFOND_ARGUMENTS_OCTETS),
        ));
    }
    let Ok(valeur) = serde_json::from_str::<serde_json::Value>(arguments) else {
        return Some(refus("schema_invalide", "arguments MCP invalides : JSON illisible".to_owned()));
    };
    // La spec MCP exige des arguments OBJET — un tableau/scalaire est un refus typé, JAMAIS
    // réduit à `{}` en silence (les arguments du modèle ne sont pas mutés avant le serveur).
    if !valeur.is_object() {
        return Some(refus("schema_invalide", "arguments MCP invalides : un objet JSON est attendu".to_owned()));
    }

    // 5. TAINT DU TOUR (AD-22 point 4) : dès qu'un résultat externe est entré CE tour, tout appel
    //    ultérieur — MCP compris — exige l'approbation explicite (surface AD-13 existante, aucun
    //    minuteur). L'appel k qui produit le résultat n'est pas concerné (taint posé après lui).
    if let Some(source_taint) = contexte.taint {
        let nom_expose = bmad_core::mcp::nom_namespace(serveur, outil);
        match suspendre(
            contexte,
            &nom_expose,
            arguments.len() as u64,
            annulation,
            format!("enchaînement après contenu externe non fiable : {source_taint}"),
        )
        .await
        {
            IssueSuspension::NonDestructeur | IssueSuspension::Approuve => {} // l'exécution bornée suit.
            IssueSuspension::Refus(sortie) => return Some(sortie),
            IssueSuspension::Annule => return None,
        }
    }

    // 6. Exécution bornée : référence de session (le processus vit tant qu'une session vivante le
    //    référence) + serveur de session PARESSEUX (naît au PREMIER appel, tracé) + appel 120 s.
    contexte.mcp.referencer(contexte.cle, serveur);
    if let Err(e) = contexte.mcp.assurer_client(serveur, contexte.bornes_mcp).await {
        return Some(SortieAppel {
            statut: StatutAppel::Erreur,
            code: Some(e.code().to_owned()),
            texte_modele: e.message(),
            octets: arguments.len() as u64,
            externe: false,
            source: None,
        });
    }
    match contexte.mcp.appeler(serveur, outil, valeur, contexte.bornes_mcp, annulation).await {
        Ok(sortie) => {
            // Extraction texte seule ≤ 64 KiB + marqueur ; blocs non-texte ignorés avec note
            // typée ; `is_error` du serveur → `tool_result statut:erreur` TYPÉ, jamais un crash.
            let texte = if sortie.texte.is_empty() { "(résultat vide du serveur MCP)".to_owned() } else { sortie.texte };
            if sortie.est_erreur {
                Some(SortieAppel {
                    statut: StatutAppel::Erreur,
                    code: Some("erreur_serveur".to_owned()),
                    texte_modele: format!("le serveur MCP a renvoyé une erreur : {texte}"),
                    octets: sortie.octets,
                    externe: true,
                    source: Some(source),
                })
            } else {
                Some(SortieAppel {
                    statut: StatutAppel::Ok,
                    code: None,
                    texte_modele: texte,
                    octets: sortie.octets,
                    externe: true,
                    source: Some(source),
                })
            }
        }
        // Annulation en plein appel (AD-15) : processus tué + tracé — l'appelant acquitte.
        Err(crate::mcp::ErreurMcp::Annule) => None,
        Err(e) => Some(SortieAppel {
            statut: if matches!(e, crate::mcp::ErreurMcp::AppelTimeout) { StatutAppel::Timeout } else { StatutAppel::Erreur },
            code: Some(e.code().to_owned()),
            texte_modele: e.message(),
            octets: arguments.len() as u64,
            externe: false,
            source: None,
        }),
    }
}

/// E13 S1 (AD-22 points 4/5) — la voie WEB dans le seam unique (AD-11) : le garde-fou E12 point 4
/// est CONSOMMÉ TEL QUEL (aucune variante web). NIVEAU 2 du zéro émission (E13-REQ-01) : hors
/// activation (switch éteint OU instance non configurée) → refus typé `recherche_desactivee` tracé
/// et rendu au modèle — AUCUNE connexion sortante n'est tentée (niveau 3 prouvé en test : stub
/// SearXNG qui compte à zéro). Succès → `externe:true` + `source: searxng/<outil>` : l'appelant
/// prefixe le fil du marqueur `[CONTENU EXTERNE NON FIABLE — …]` et pose le TAINT du tour (même
/// surface d'approbation AD-13 que la voie MCP). Erreurs du client → causes TYPÉES citables,
/// jamais muettes (INV-2) ; `None` = annulation du tour (AD-15).
async fn executer_appel_web(
    contexte: &ContexteApprobation<'_>,
    nom: &str,
    arguments: &str,
    annulation: &mut tokio::sync::watch::Receiver<bool>,
) -> Option<SortieAppel> {
    let refus = |code: &str, texte: String| SortieAppel {
        statut: StatutAppel::RefusGardeFou,
        code: Some(code.to_owned()),
        texte_modele: texte,
        octets: arguments.len() as u64,
        externe: false,
        source: None,
    };

    // 1. Switch miroité RELU AU DISPATCH (E13-REQ-01 niveaux 2+3) : éteint (défaut) ou instance
    //    SearXNG non configurée → refus typé `recherche_desactivee`, message ACTIONNABLE — le
    //    geste explicite (activer + configurer) est le seul chemin vers une émission.
    let web = contexte.mcp.recherche_web();
    if !web.actif || web.url_searxng.trim().is_empty() {
        return Some(refus(
            "recherche_desactivee",
            "recherche web désactivée — active le switch « Recherche web des agents » dans les Réglages et configure ton instance SearXNG sans clé (contrainte gelée : fournisseurs à clé exclus, AD-22)".to_owned(),
        ));
    }

    // 2. Bornes engine-side (idiomme `executer_appel_mcp`) : arguments ≤ 256 KiB + objet JSON +
    //    schéma typé (`deny_unknown_fields`) — validés AVANT tout appel sortant.
    if arguments.len() > bmad_core::outils::PLAFOND_ARGUMENTS_OCTETS {
        return Some(refus("trop_gros", format!("arguments au-delà de {} octets", bmad_core::outils::PLAFOND_ARGUMENTS_OCTETS)));
    }
    let valide = match crate::searxng::valider_arguments_web(nom, arguments) {
        Ok(valide) => valide,
        Err(message) => return Some(refus("schema_invalide", message)),
    };

    // 3. TAINT DU TOUR (AD-22 point 4 consommé tel quel) : dès qu'un résultat externe est entré
    //    CE tour, tout appel ultérieur — web compris — exige l'approbation explicite (surface
    //    AD-13 existante, aucun minuteur). L'appel k qui produit le résultat n'est pas concerné.
    if let Some(source_taint) = contexte.taint {
        match suspendre(contexte, nom, arguments.len() as u64, annulation, format!("enchaînement après contenu externe non fiable : {source_taint}")).await {
            IssueSuspension::NonDestructeur | IssueSuspension::Approuve => {} // l'exécution bornée suit.
            IssueSuspension::Refus(sortie) => return Some(sortie),
            IssueSuspension::Annule => return None,
        }
    }

    // 4. Exécution bornée — client SearXNG (timeout 15 s, bornes AD-22 pt 5) ; `Annuler` du tour
    //    coupe l'appel en vol (idiome AD-15 : select biased, aucun hang).
    let source = format!("searxng/{nom}");
    let resultat = tokio::select! {
        biased;
        _ = annulation_pose(annulation) => return None,
        r = async {
            match valide {
                crate::searxng::ArgumentsWeb::Recherche(args) => {
                    crate::searxng::rechercher(&web.url_searxng, &args.requete, &crate::searxng::OptionsRecherche::depuis(&args))
                        .await
                        .map(|bloc| bloc.texte)
                }
                crate::searxng::ArgumentsWeb::Fetch(args) => crate::searxng::fetcher(&args.url).await.map(|fil| fil.texte),
            }
        } => r,
    };
    match resultat {
        // Succès — résultat EXTERNE : `externe:true` + `source` au ledger/événements, marqueur dur
        // au fil et taint posés par l'appelant (E12 pt 4 consommé, aucune variante web).
        Ok(texte) => Some(SortieAppel {
            statut: StatutAppel::Ok,
            code: None,
            texte_modele: texte.clone(),
            octets: texte.len() as u64,
            externe: true,
            source: Some(source),
        }),
        // Refus GARDÉ-FOU du client (bornes AD-22 pt 5) : tracés + rendus au modèle, JAMAIS muets.
        Err(e @ (crate::searxng::ErreurSearxng::SchemeRefuse { .. }
        | crate::searxng::ErreurSearxng::TypeRefuse { .. }
        | crate::searxng::ErreurSearxng::TropDeRedirections)) => Some(SortieAppel {
            statut: StatutAppel::RefusGardeFou,
            code: Some(e.code().to_owned()),
            texte_modele: e.message(),
            octets: arguments.len() as u64,
            externe: false,
            source: None,
        }),
        Err(crate::searxng::ErreurSearxng::Timeout) => Some(SortieAppel {
            statut: StatutAppel::Timeout,
            code: Some("timeout_recherche".to_owned()),
            texte_modele: crate::searxng::ErreurSearxng::Timeout.message(),
            octets: arguments.len() as u64,
            externe: false,
            source: None,
        }),
        // Échec HONNÊTE (INV-2) : statut inattendu, 403 `searxng_format_json_desactive`, réponse
        // illisible, transport — causes citables, jamais un faux succès ni un silence.
        Err(e) => Some(SortieAppel {
            statut: StatutAppel::Erreur,
            code: Some(e.code().to_owned()),
            texte_modele: e.message(),
            octets: arguments.len() as u64,
            externe: false,
            source: None,
        }),
    }
}

/// E08 S4 (AD-13) — LE seam de suspension. Vrai destructeur = `write_artifact` sur cible
/// EXISTANTE au disque, ou tout `update_state`. Dans ce cas : émission de
/// [`EngineEvent::ApprobationRequise`] (payload verbatim — `resume` du modèle s'il est porté,
/// sinon synthèse honnête par kind, décision B), enregistrement de l'attente sur la session
/// (slot à id unique `appr_<tour>_<appel>`), puis attente BIASED de la décision
/// [`EngineCommand::RepondreApprobation`](crate::EngineCommand) vs `annulation_pose` — AUCUN
/// minuteur : l'annulation est la seule sortie (AD-13).
///
/// Issue de la suspension d'un appel destructeur (E08 S4, AD-13).
enum IssueSuspension {
    /// Appel NON destructeur (E08-REQ-18) : exécuté sans approbation, aucune friction ajoutée.
    NonDestructeur,
    /// Destructeur APPROUVÉ explicitement (INV-1) : l'exécution bornée suit.
    Approuve,
    /// Décision « Refuser » : sortie typée `refus_utilisateur` à rendre au modèle immédiatement.
    Refus(SortieAppel),
    /// Attente ANNULÉE : le `tool_result{statut:"annule"}` est tracé ICI ; l'appelant acquitte
    /// le tour avec son partiel (règle d'or).
    Annule,
}

async fn suspendre_si_destructeur(
    racine: &Path,
    nom: &str,
    octets_arguments: u64,
    valide: &ArgumentsValidees,
    annulation: &mut tokio::sync::watch::Receiver<bool>,
    contexte: &ContexteApprobation<'_>,
) -> IssueSuspension {
    // Classificateur destructeur (AD-13) + `resume` (décision B) : verbatim si porté par les
    // arguments, sinon synthèse honnête par kind — le repli garantit un événement COMPLET.
    let resume = match valide {
        ArgumentsValidees::EcrireArtefact { chemin, resume, .. } => {
            if !cible_existante(racine, chemin) {
                return IssueSuspension::NonDestructeur; // E08-REQ-18 : fichier neuf — sans approbation.
            }
            resume.clone().filter(|r| !r.trim().is_empty()).unwrap_or_else(|| {
                format!("Le fichier `{chemin}` existe déjà — l'appel l'écraserait.")
            })
        }
        ArgumentsValidees::MettreAJour { ticket, etat, resume, .. } => {
            resume.clone().filter(|r| !r.trim().is_empty()).unwrap_or_else(|| {
                format!("{ticket} passerait à « {etat} » — la mutation passe par tickets.py, médiatisée par le moteur.")
            })
        }
        // E12 S1 (AD-22 point 4) — TAINT DU TOUR : dès qu'un résultat externe est entré au fil
        // CE tour, TOUT appel ultérieur (quel que soit son kind) est classé destructeur →
        // approbation explicite avec le resume CONTRACTÉ. L'appel k qui produit le résultat
        // n'est pas concerné (le taint est posé APRÈS son résultat) ; les appels antérieurs non
        // plus. Réinitialisation structurelle : le taint est une locale au tour.
        _ => {
            let Some(source) = contexte.taint else {
                return IssueSuspension::NonDestructeur;
            };
            return suspendre(contexte, nom, octets_arguments, annulation, format!("enchaînement après contenu externe non fiable : {source}")).await;
        }
    };

    suspendre(contexte, nom, octets_arguments, annulation, resume).await
}

/// Le mécanisme de suspension (AD-13) : émission `ApprobationRequise` (payload verbatim), slot
/// unique sur la session, attente BIASED annulation/décision — AUCUN minuteur. Extrait de
/// [`suspendre_si_destructeur`] pour que la voie E12 (taint du tour) réutilise EXACTEMENT la
/// même surface d'approbation (AD-22 point 4 : « réutiliser AD-13 = zéro mécanisme neuf »).
async fn suspendre(
    contexte: &ContexteApprobation<'_>,
    nom: &str,
    octets_arguments: u64,
    annulation: &mut tokio::sync::watch::Receiver<bool>,
    resume: String,
) -> IssueSuspension {
    // Attente : id `appr_<tour>_<appel>`, slot unique sur la session (borne AD-10 : la boucle
    // suspend un appel à la fois). L'id est celui que l'UI rejoue dans `RepondreApprobation`.
    let id = format!("appr_{}_{}", contexte.tour, contexte.appel);
    let (tx_decision, rx_decision) = tokio::sync::oneshot::channel::<bool>();
    {
        let mut attente = contexte.session.approbation.lock().unwrap_or_else(|e| e.into_inner());
        *attente = Some((id.clone(), tx_decision));
    }
    // Émission (garde de contamination E5 : un handle relâché n'émet plus vers l'UI — le ledger,
    // lui, continue de tout tracer).
    if !contexte.session.relache.load(Ordering::Relaxed) {
        let _ = contexte.evt_tx.send(EngineEvent::ApprobationRequise {
            session: contexte.cle.to_owned(),
            tour: contexte.tour,
            appel: contexte.appel,
            approbation: id.clone(),
            nom: nom.to_owned(),
            cible: contexte.cible.to_owned(),
            resume,
        });
    }

    // Attente BIASED : l'annulation (dont le shutdown qui la pose) gagne toujours — jamais de
    // hang à la fermeture. AUCUN minuteur par construction (AD-13).
    let decision = tokio::select! {
        biased;
        _ = annulation_pose(annulation) => None,
        d = rx_decision => d.ok(),
    };

    // Effacement du slot — GARDÉ PAR L'ID : un successeur ne peut pas être effacé par cette garde.
    {
        let mut attente = contexte.session.approbation.lock().unwrap_or_else(|e| e.into_inner());
        if attente.as_ref().is_some_and(|(stocke, _)| *stocke == id) {
            *attente = None;
        }
    }

    match decision {
        // Annulation pendant l'attente (E08-REQ-16) : l'appel suspendu n'a JAMAIS été exécuté —
        // son annulation est tracée au ledger comme les kinds outils (INV-3), puis `None` : le
        // point d'appel acquitte le tour avec son partiel (règle d'or, K3a).
        None => {
            let tentative = *contexte.session.tentative.lock().unwrap_or_else(|e| e.into_inner());
            let (ts, _) = crate::maintenant_local();
            contexte.session.ledger.lock().unwrap_or_else(|e| e.into_inner()).ecrire(
                ts,
                Details::ToolResult {
                    tour: contexte.tour,
                    appel: contexte.appel,
                    tentative: Some(tentative),
                    nom: nom.to_owned(),
                    statut: StatutAppel::Annule.as_str().to_owned(),
                    cause: Some(StatutAppel::Annule.as_str().to_owned()),
                    octets: octets_arguments,
                    extrait: None,
                    externe: None,
                    source: None,
                },
            );
            IssueSuspension::Annule
        }
        // Refus (E08-REQ-15) : résultat typé « refusé par l'utilisateur » rendu au modèle — la
        // boucle reprend sous les mêmes bornes et l'annulation, « Réessayer » absent.
        Some(false) => IssueSuspension::Refus(SortieAppel {
                externe: false,
                source: None,
            statut: StatutAppel::RefusUtilisateur,
            code: Some(StatutAppel::RefusUtilisateur.as_str().to_owned()),
            texte_modele: "refusé par l'utilisateur — l'appel n'a pas été exécuté".to_owned(),
            octets: octets_arguments,
        }),
        // Approbation explicite (INV-1 : l'approbation EST le geste) : l'exécution bornée suit.
        Some(true) => IssueSuspension::Approuve,
    }
}

/// Erreur d'exécution → statut `erreur` citable (cause typée, jamais un panic).
fn erreur_sortie(e: &ErreurExecution, arguments: &str) -> SortieAppel {
    SortieAppel {
                externe: false,
                source: None,
        statut: StatutAppel::Erreur,
        code: Some(e.code().to_owned()),
        texte_modele: e.message(),
        octets: arguments.len() as u64,
    }
}
// --- Tests unitaires purs : matching glob + confinement disque -------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn match_segment_etoile() {
        assert!(match_segment("*.md", "a.md"));
        assert!(match_segment("*", "sans-extension"));
        assert!(match_segment("prefijo*", "prefijo-fixe"));
        assert!(match_segment("*.log", "x/y.log".rsplit('/').next().unwrap()));
        assert!(!match_segment("*.md", "a.txt"));
        assert!(!match_segment("a*", "b"));
        assert!(match_segment("spec_lint.py", "spec_lint.py"));
    }

    /// Glob bout en bout sur disque : motifs profonds (segment littéral + `**`) et motif court —
    /// le chemin relatif est découpé en COMPOSANTS avant matching (régression : un motif
    /// `_bmad-output/**` ne matchait jamais un chemin non découpé).
    #[test]
    fn globber_motifs_profonds() {
        let tmp = std::env::temp_dir().join(format!("bmad-glob-unit-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(tmp.join("_bmad-output/sous")).unwrap();
        std::fs::write(tmp.join("_bmad-output/a.md"), "x").unwrap();
        std::fs::write(tmp.join("_bmad-output/sous/b.md"), "x").unwrap();
        std::fs::write(tmp.join("_bmad-output/sous/c.txt"), "x").unwrap();

        let tout = globber(&tmp, "", "_bmad-output/**").unwrap();
        assert!(tout.contains(&"_bmad-output/a.md".to_owned()));
        assert!(tout.contains(&"_bmad-output/sous/b.md".to_owned()), "`**` franchit les sous-répertoires");
        assert!(tout.contains(&"_bmad-output/sous/c.txt".to_owned()), "`**` sans filtre de motif prend TOUT");

        let courts = globber(&tmp, "_bmad-output", "*.md").unwrap();
        assert_eq!(courts, vec!["a.md".to_owned()], "répertoire de départ + `*` dans un segment");

        let profonds = globber(&tmp, "", "_bmad-output/**/*.md").unwrap();
        assert_eq!(profonds, vec!["_bmad-output/a.md".to_owned(), "_bmad-output/sous/b.md".to_owned()]);

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn marche_double_etoile() {
        assert!(marche(&["**", "*.md"], &["a.md"]));
        assert!(marche(&["**", "*.md"], &["x", "y", "a.md"]));
        assert!(marche(&["docs", "**"], &["docs", "a", "b.md"]));
        assert!(!marche(&["docs", "*.md"], &["docs", "x", "b.md"]), "`*` ne franchit pas un segment");
        assert!(marche(&["**"], &["a", "b", "c"]));
    }

    /// Confinement au DISQUE : un fichier sous racine se lit ; un symlink fugueur est refusé
    /// (`hors_racine`) — défense en profondeur du confinement lexical du core.
    #[test]
    fn confinement_disque_et_lecture_bornee() {
        let tmp = std::env::temp_dir().join(format!("bmad-outils-unit-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(tmp.join("_bmad-output")).unwrap();
        std::fs::write(tmp.join("_bmad-output/a.md"), "contenu").unwrap();

        let lecture = lire_fichier(&tmp, "_bmad-output/a.md").unwrap();
        assert_eq!(lecture.texte, "contenu");
        assert!(!lecture.tronque);

        // Chemin confiné par le core mais hors fichier → introuvable (jamais un panic).
        assert_eq!(lire_fichier(&tmp, "_bmad-output/absent.md").unwrap_err().code(), "introuvable");
        // Fugue par `..` avant même le disque : le core confine ; ici re-vérification directe.
        assert!(bmad_core::outils::confiner("../../etc/passwd").is_err());

        // Symlink FUGUEUR : un lien sous la racine pointant hors projet est refusé à la
        // canonisation disque (défense en profondeur du confinement lexical du core).
        let lien = tmp.join("_bmad-output/fuite.md");
        std::os::unix::fs::symlink("/etc/passwd", &lien).unwrap();
        assert_eq!(lire_fichier(&tmp, "_bmad-output/fuite.md").unwrap_err().code(), "hors_racine");
        std::fs::remove_file(&lien).ok();

        let _ = std::fs::remove_dir_all(&tmp);
    }
}
