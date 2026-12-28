//! E15 S1 — « Créer le projet ici » installe BMAD de bout en bout (AD-26…AD-36, design d'epic
//! `arch-epic-bootstrap-projet-neuf.md`). Le module suit la discipline du repo : CŒUR PUR testé
//! zéro I/O (taxonomie d'erreurs, mapping payload, vérification de charge, sérialiseur verrou,
//! date ISO 8601 locale, classification prévol) + SHELL I/O à seam injectable (`SourceAmont`,
//! `installer` avec hook d'interruption par étape — idiome `ping.rs` pour le thread, `memoire_projet`
//! pour les tests sur répertoire temporaire zéro-dépendance).
//!
//! Contrats portés (AD) :
//! - AD-27 : HTTPS `reqwest::blocking` + `rustls-tls`, bornes `PLAFOND_*` — jamais de hang.
//! - AD-28 : `releases/latest` seul, champs `tag_name`/`tarball_url`/`target_commitish`, refus
//!   défensif draft/prerelease — jamais d'URL fabriquée, zéro token utilisateur (INV-1).
//! - AD-29 : intégrité = TLS + décodage intégral + contrat de charge ; sha256 consigné au verrou,
//!   JAMAIS comparé (la release ne publie aucun checksum de tarball). Échec à un maillon = erreur
//!   typée, zéro écriture dans les chemins finaux.
//! - AD-30 : extraction sélective — seul le payload mappé est décompressé ; le nom de la racine
//!   du tarball n'est JAMAIS hardcodé (il porte le sha de la release).
//! - AD-31 : staging `<root>/.bmad-telechargement/` (même filesystem → rename(2) atomique), commit
//!   par renommages ordonnés `_bmad` puis `.agents` puis verrou (temp + rename + `sync_all`).
//! - AD-32 : verrou `_bmad/bmad.lock.toml` — 4 champs, en-tête commenté, lisible d'un `cat`
//!   (INV-3), écrit en tout dernier, JAMAIS relu par l'app.
//! - AD-36 : prévol A (projet BMAD présent → refus typé) / B (non vide → confirmation cas B) /
//!   C (vide → direct) ; le staging app ne compte PAS comme contenu.

use std::collections::HashMap;
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};

use sha2::{Digest, Sha256};

// --- Taxonomie d'erreurs (AD-29 / table arch-epic — une ligne française par code) --------------------

/// Erreur typée d'installation — chaque code porte une ligne française courte pour la ligne
/// d'erreur du panneau (idiome REQ-14 ; INV-2 : jamais de faux vert ni d'erreur anonyme).
#[derive(Debug)]
pub enum ErreurInstallation {
    /// DNS, connexion, timeout, HTTP non-200 (dont rate-limit GitHub), redirect cassé.
    Reseau { cause: String },
    /// Réponse release JSON inattendue : draft/prerelease vrai, `tarball_url` absent, tag vide.
    SourceInvalide { detail: String },
    /// Flux coupé avant la fin, gzip CRC KO, tar illisible.
    ArchiveIncomplete,
    /// Entrée `..`/absolue/symlink/fichier spécial dans le tarball, ou décompression-bombe.
    ArchiveInvalide { detail: String },
    /// Contrat de charge AD-29 violé — `detail` nomme le dossier/fichier manquant.
    PayloadIncomplet { detail: String },
    /// Projet BMAD déjà présent (prévol cas A, AD-36) — `_bmad/bmad.lock.toml` OU `.agents/skills/`.
    /// `chemin` : diagnostic (jamais affiché — la ligne française est figée, REQ-14).
    #[allow(dead_code)]
    EmplacementOccupe { chemin: PathBuf },
    /// Échec d'écriture, de renommage ou de purge staging.
    Disque { cause: String },
}

impl ErreurInstallation {
    /// Ligne française courte affichée dans le panneau (REQ-14) — citable, jamais anonyme.
    pub fn message(&self) -> String {
        match self {
            ErreurInstallation::Reseau { cause } => {
                format!("Réseau : {cause} — installation annulée, rien n'a été posé.")
            }
            ErreurInstallation::SourceInvalide { detail } => {
                format!("Source amont invalide ({detail}) — installation annulée.")
            }
            ErreurInstallation::ArchiveIncomplete => {
                "Archive téléchargée incomplète ou corrompue — installation annulée.".to_owned()
            }
            ErreurInstallation::ArchiveInvalide { detail } => {
                format!("Archive invalide ({detail}) — installation annulée.")
            }
            ErreurInstallation::PayloadIncomplet { detail } => {
                format!("Charge du payload incomplète ({detail}) — installation annulée.")
            }
            ErreurInstallation::EmplacementOccupe { .. } => {
                "Ce dossier est déjà un projet BMAD — ouvre-le avec « Ouvrir ce dossier ».".to_owned()
            }
            ErreurInstallation::Disque { cause } => {
                format!("Disque : {cause} — installation annulée, staging purgé.")
            }
        }
    }
}

// --- Bornes contractuelles AD-27 (idiome `PLAFOND_*` d'E08 — valeurs PROPOSÉES, calibrage pilote) ----

/// Timeout de la résolution API GitHub.
pub const PLAFOND_API_SECONDES: u64 = 15;
/// Connexion du téléchargement du tarball.
pub const PLAFOND_TARBALL_CONNEXION_SECONDES: u64 = 10;
/// Transfert total du tarball (connexion incluse côté reqwest `timeout`).
pub const PLAFOND_TARBALL_TRANSFERT_SECONDES: u64 = 90;
/// Archive compressée ≤ 64 Mi (mesure v7.3.0 : 3,1 Mi — ~20× de marge).
pub const PLAFOND_ARCHIVE_OCTETS: u64 = 64 * 1024 * 1024;
/// Payload décompressé ≤ 256 Mi (décompression-bombe refusée).
pub const PLAFOND_DECOMPRESSE_OCTETS: u64 = 256 * 1024 * 1024;
/// Entrées du tarball ≤ 20 000.
pub const PLAFOND_ENTREES: usize = 20_000;

/// Nom du répertoire de staging (propriété app — purgé à chaque tentative d'installation,
/// JAMAIS sur le chemin « Ouvrir ce dossier » ; AD-31/AD-36).
pub const NOM_STAGING: &str = ".bmad-telechargement";

/// Les 11 `SHARED_SCRIPTS` figés v7.3.0 (`setup.py` du tag — liste vérifiée égale au
/// `_bmad/scripts/` de ce repo). Les autres scripts du dossier (`migrate_v6.py`, `modules.py`,
/// `setup.py`, `stamp_release.py`, `startup_check.py`, `validate_manifests.py`) servent à
/// `/bmad setup` et à l'auteur de skills — JAMAIS posés (AD-30, driver 3 « projet propre »).
pub const SHARED_SCRIPTS: [&str; 11] = [
    "bmod_utils.py",
    "config_utils.py",
    "detect_env.py",
    "frontmatter.py",
    "knowledge.py",
    "list_templates.py",
    "render_skill.py",
    "resolve_config.py",
    "resolve_customization.py",
    "roster.py",
    "setup_check.py",
];

/// Anchor du contrat de charge (AD-29 #2) — chemin TAR du skill `bmad` du bundle `core-tools`.
pub const ANCHOR_SKILL: &str = "skills/core-tools/bmad/SKILL.md";
/// Template de config amont (AD-29 #4) → `_bmad/config.toml` avec `{directory_name}` substitué.
pub const TEMPLATE_CONFIG: &str = "skills/core-tools/bmad/assets/config.template.toml";

// --- Cœur pur : sécurité des chemins -------------------------------------------------------------------

/// Un chemin de tarball est-il SÛR ? Refus : vide, absolu (`/x`), traversée (`..` en composant),
/// préfixes Windows/racine. Pur, testé — toute entrée dangereuse = `ArchiveInvalide` (AD-29).
pub fn chemin_relif_sur(rel: &Path) -> bool {
    if rel.as_os_str().is_empty() {
        return false;
    }
    for composant in rel.components() {
        match composant {
            Component::Normal(_) => {}
            Component::CurDir => {} // « a/./b » : toléré, normalisé au join de la cible.
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => return false,
        }
    }
    true
}

// --- Cœur pur : mapping du payload (AD-30 — table canonique arch-epic) ---------------------------------

/// Cible d'une entrée tarball mappée, RELATIVE au dossier `pose/` du staging (le commit ne fait
/// que renommer `pose/_bmad` et `pose/.agents` vers le root — AD-31).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CiblePose {
    /// `skills/<bundle>/<skill>/…` → `.agents/skills/<skill>/…` (aplati par nom de skill).
    Skill { skill: String, reste: PathBuf },
    /// Un des 11 SHARED_SCRIPTS → `_bmad/scripts/<nom>`.
    SharedScript(String),
    /// Template de config → `_bmad/config.toml` (`{directory_name}` substitué à la pose).
    ConfigTemplate,
}

/// Mapping PUR d'un chemin relatif (déjà privée de sa racine tarball) vers sa cible — `None` =
/// entrée hors payload (docs/, tests/, evals/, tools/, .github/, manifests : JAMAIS posés).
/// Pur, testé sur chemins synthétiques (matrice arch-epic).
pub fn cible_depuis_chemin(rel: &Path) -> Option<CiblePose> {
    // Template de config amont (AD-29 #4) — chemin TAR complet comparé tel quel (l'appelant a
    // déjà privé l'entrée de sa racine tarball).
    if rel == Path::new(TEMPLATE_CONFIG) {
        return Some(CiblePose::ConfigTemplate);
    }
    let mut comps = rel.components();
    // `skills/<bundle>/<skill>/…` — au moins bundle + skill + un reste.
    if comps.next()?.as_os_str() != "skills" {
        return None;
    }
    let bundle = comps.next()?.as_os_str().to_owned();
    let skill = comps.next()?.as_os_str().to_owned();
    let reste: PathBuf = comps.collect();
    if bundle == "core-tools" && skill == "bmad" {
        // Sous-arbres spéciaux du module `bmad` : les 11 shared scripts + le template.
        if reste.starts_with("scripts") {
            if let Some(nom) = reste.file_name().map(|n| n.to_string_lossy().into_owned()) {
                if SHARED_SCRIPTS.contains(&nom.as_str()) {
                    return Some(CiblePose::SharedScript(nom));
                }
            }
        }
    }
    Some(CiblePose::Skill {
        skill: skill.to_string_lossy().into_owned(),
        reste,
    })
}

/// Le chemin tarball d'un `bmod.toml` de module (`skills/<bundle>/<module>/bmod.toml`) ?
/// Pur — les modules sont lus pour leurs scripts déclarés (AD-30, méthode `read_module_scripts`
/// de `setup.py` SANS l'exécuter).
pub fn est_bmod_module(rel: &Path) -> bool {
    let mut comps = rel.components();
    matches!(comps.next(), Some(c) if c.as_os_str() == "skills")
        && comps.next().is_some()
        && comps.next().is_some()
        && rel.file_name().is_some_and(|n| n == "bmod.toml")
}

/// Substitution `{directory_name}` du template de config — le nom du dossier root. Le token
/// runtime `{project-root}` (résolu par `resolve_config.py`) n'est JAMAIS substitué (AD-30).
/// Pur, testé.
pub fn substituer_directory_name(contenu: &str, nom_dossier: &str) -> String {
    contenu.replace("{directory_name}", nom_dossier)
}

// --- Cœur pur : mini-parser `bmod.toml` (code + scripts déclarés) ---------------------------------------

/// Un module BMAD tel que déclaré par son `bmod.toml` : code (répertoire `_bmad/<code>/`) +
/// chemins des scripts déclarés (`scripts = [...]`, relatifs au dossier du module).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModuleBmod {
    pub code: String,
    pub scripts: Vec<String>,
}

/// Parser MINIMAL PUR de `code = "…"` et `scripts = ["…", …]` — sous-ensemble observé des
/// `bmod.toml` amont (section `[bmod]`). Lignes `#` ignorées, guillemets doubles uniquement
/// (format amont vérifié v7.3.0), tableaux sur une ligne. `None` = `code` absent (bmod.toml
/// imparsable au contrat → `PayloadIncomplet`, AD-29 #6).
pub fn parser_bmod(contenu: &str) -> Option<ModuleBmod> {
    let mut dans_bmod = false;
    let mut code: Option<String> = None;
    let mut scripts: Vec<String> = Vec::new();
    for ligne_brute in contenu.lines() {
        let ligne = ligne_brute.trim();
        if ligne.is_empty() || ligne.starts_with('#') {
            continue;
        }
        if ligne.starts_with('[') {
            // Suivi de la section courante : les clés ne sont acceptées QUE dans `[bmod]`
            // (une section `[skill]` ne doit rien fuiter — revue 2026-12-27).
            dans_bmod = ligne == "[bmod]";
            continue;
        }
        if !dans_bmod {
            continue;
        }
        if let Some(valeur) = ligne.strip_prefix("code") {
            if let Some(valeur) = valeur.trim_start().strip_prefix('=') {
                code = scalar_quote(valeur.trim());
            }
            continue;
        }
        if let Some(valeur) = ligne.strip_prefix("scripts") {
            if let Some(valeur) = valeur.trim_start().strip_prefix('=') {
                let valeur = valeur.trim();
                // Tableau MULTI-LIGNES (`scripts = [` non refermé sur la même ligne) : hors du
                // contrat minimal → None (jamais une liste vide silencieuse — revue 2026-12-27).
                if valeur.starts_with('[') && !valeur.ends_with(']') {
                    return None;
                }
                scripts = tableau_quotes(valeur);
            }
        }
    }
    let code = code?;
    if code.is_empty() {
        return None;
    }
    Some(ModuleBmod { code, scripts })
}

/// Scalaire entre guillemets doubles (`"x"` → `x`) ; `None` si la valeur est vide ou non quotée.
fn scalar_quote(v: &str) -> Option<String> {
    let v = v.trim();
    let interieur = v.strip_prefix('"')?.strip_suffix('"')?;
    Some(interieur.to_owned())
}

/// Tableau une ligne de scalaires quotés (`["a", "b"]` → [`a`, `b`]) — défensif : entrées non
/// quotées écartées silencieusement (le contrat amont ne en que des scalaires).
fn tableau_quotes(v: &str) -> Vec<String> {
    let Some(interieur) = v.strip_prefix('[').and_then(|s| s.strip_suffix(']')) else {
        return Vec::new();
    };
    interieur
        .split(',')
        .filter_map(|element| scalar_quote(element.trim()))
        .collect()
}

// --- Cœur pur : sérialiseur du verrou (AD-32 — idiom `memoire_projet::serialiser`) ----------------------

/// Sérialisation du verrou `_bmad/bmad.lock.toml` : en-tête commenté + 4 champs, lisible d'un
/// `cat` (INV-3). Écrit en tout dernier par temp + renommage ; JAMAIS relu par l'app. Pur, testé.
pub fn serialiser_verrou(version: &str, date: &str, commit: &str, sha256_archive: &str) -> String {
    format!(
        "# BMAStudio — verrou d'installation BMad (E15). Diagnostic : trace la pose, ne conditionne\n\
         # aucun droit ni aucun affichage. La garde honnêteté vit dans .agents/skills/ (E02-REQ-05).\n\
         version = \"{version}\"                                  # tag de release amont (releases/latest)\n\
         date = \"{date}\"                      # horodatage ISO 8601 local de la pose\n\
         commit = \"{commit}\"                  # target_commitish déclaré par la release\n\
         archive_sha256 = \"{sha256_archive}\"                    # sha256 de l'archive téléchargée\n"
    )
}

// --- Cœur pur : date ISO 8601 locale (AD-32 — libc `localtime_r`, décalage calculé à la main) ----------

/// Horodatage ISO 8601 local « YYYY-MM-DDTHH:MM:SS±HH:MM » de `maintenant`. `libc::localtime_r`
/// (idiome `heure_locale` de main.rs) + décalage local calculé à la main : `libc::tm` Linux n'a
/// pas `tm_gmtoff` — le décalage se déduit en réinterprétant l'heure murale locale comme UTC
/// (`timegm`) : `offset = epoch − timegm(tm_local)`. Pur (aucun I/O), testé par identité
/// d'aller-retour. Pas de chrono (Stack AD-27 : « aucune autre dépendance »).
pub fn date_iso8601_locale(maintenant: std::time::SystemTime) -> String {
    let secs = match maintenant.duration_since(std::time::UNIX_EPOCH) {
        Ok(d) => d.as_secs() as i64,
        Err(e) => -(e.duration().as_secs() as i64),
    };
    formater_date_iso(secs).unwrap_or_else(|| format!("{secs:?}"))
}

/// `epoch` (secondes Unix) → « YYYY-MM-DDTHH:MM:SS±HH:MM » local. `None` si `localtime_r` échoue.
pub fn formater_date_iso(secs: i64) -> Option<String> {
    let tt = secs as libc::time_t;
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    // SAFETY : `tt` est un nombre de secondes valide, `tm` tampon zeroed initialisé par le contrat C.
    if unsafe { libc::localtime_r(&tt, &mut tm) }.is_null() {
        return None;
    }
    // Décalage local : l'heure murale locale réinterprétée comme UTC (timegm, tm_isdst forcé à 0
    // sur la COPIE) MOINS l'epoch réel — signé EST (Europe/Paris : positif à l'heure normale,
    // l'heure murale locale VALUT UTC + offset).
    let mut tm_local_comme_utc = tm;
    tm_local_comme_utc.tm_isdst = 0;
    let local_reinterpretee = unsafe { libc::timegm(&mut tm_local_comme_utc) };
    let offset = local_reinterpretee - secs;
    let signe = if offset < 0 { '-' } else { '+' };
    let abs = offset.unsigned_abs();
    Some(format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}{signe}{:02}:{:02}",
        tm.tm_year + 1900,
        tm.tm_mon + 1,
        tm.tm_mday,
        tm.tm_hour,
        tm.tm_min,
        tm.tm_sec,
        abs / 3600,
        (abs % 3600) / 60,
    ))
}

// --- Cœur pur + disque : classification du prévol (AD-36) ------------------------------------------------

/// Les trois cas du clic « Créer le projet ici » (AD-36 amendé — opérationnalisation Winston).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Prevol {
    /// Cas A — projet BMAD déjà présent (`_bmad/bmad.lock.toml` OU `.agents/skills/`) : refus
    /// typé `EmplacementOccupe`, ni mémoire ni réseau.
    Occupe,
    /// Cas B — dossier non vide sans projet BMAD : fenêtre de confirmation ; `payloads` nomme
    /// les chemins existants à remplacer (`.agents/`, `_bmad/`) — vide = variante 1 du comp.
    Confirmation { payloads: Vec<String> },
    /// Cas C — dossier vide (staging résiduel app EXCLU) : pas de fenêtre, flux direct.
    Vide,
}

/// `root/.bmad-telechargement/` n'est le staging de l'APP que s'il porte une de ses marques
/// (`pose/` ou `archive.tar.gz`). Un dossier UTILISATEUR portant ce nom est du CONTENU (cas B →
/// confirmation) et n'est JAMAIS purgé — le nom seul ne doit pas détruire de données (revue
/// 2026-12-27). Pur de lecture.
pub fn est_staging_app(staging: &Path) -> bool {
    staging.join("pose").is_dir() || staging.join("archive.tar.gz").is_file()
}

/// Un projet BMAD est-il déjà présent dans `root` ? Verrou OU `.agents/skills/` — PAS `.agents/`
/// nu (un `.agents/hooks.json` sans skills n'est pas un projet BMAD — AD-36). Pur de lecture.
pub fn projet_bmad_present(root: &Path) -> bool {
    root.join("_bmad").join("bmad.lock.toml").is_file()
        || root.join(".agents").join("skills").is_dir()
}

/// Classification du prévol sur le disque : staging `.bmad-telechargement/` EXCLU du contenu
/// (propriété app — AD-36). Le résidu `_bmad/` d'un commit interrompu sans verrou retombe ici en
/// cas B → ré-installation possible, jamais d'impasse (bord AD-34).
pub fn classer_prevol(root: &Path) -> Prevol {
    if projet_bmad_present(root) {
        return Prevol::Occupe;
    }
    let Ok(lu) = std::fs::read_dir(root) else {
        // Root illisible : traité comme non vide (honnête — la confirmation nommera au plus les
        // payloads ; le commit re-prévole et le disque tranchera).
        return Prevol::Confirmation { payloads: Vec::new() };
    };
    let mut contenu = false;
    let mut payloads = Vec::new();
    for entree in lu.filter_map(|e| e.ok()) {
        let nom = entree.file_name();
        if nom == NOM_STAGING && est_staging_app(&entree.path()) {
            continue; // staging résiduel de l'app (marque pose/ ou archive.tar.gz), pas du contenu.
        }
        contenu = true;
        let nom = nom.to_string_lossy().into_owned();
        if nom == ".agents" || nom == "_bmad" {
            payloads.push(format!("{nom}/"));
        }
    }
    if !contenu {
        return Prevol::Vide;
    }
    payloads.sort(); // ordre déterministe (copy de la confirmation : « .agents/ et _bmad/ »).
    Prevol::Confirmation { payloads }
}

// --- Vérification de charge AD-29 (contrat requis — avant TOUT commit) -----------------------------------

/// Vérifie le contrat de charge sur l'arbre `pose/` du staging (déjà extrait sélectivement) :
/// anchor parsable, chaque `SKILL.md` posé parsé par `bmad_core::skill::parse_skill` (réutilisation
/// du parser du catalogue — zéro nouvelle couche), template de config, les 11 SHARED_SCRIPTS,
/// scripts déclarés des modules présents. Un seul maillon KO = [`ErreurInstallation::PayloadIncomplet`]
/// avec le nom du dossier/fichier dans `detail` — zéro pose.
pub fn verifier_charge(pose: &Path, modules: &[(PathBuf, ModuleBmod)]) -> Result<(), ErreurInstallation> {
    // #2 — anchor (AD-29 #2) : l'entrée TAR [`ANCHOR_SKILL`] doit avoir été posée, chemin dérivé
    // du mapping canonique AD-30 (skill aplati → `.agents/skills/bmad/SKILL.md`) — zéro hardcode.
    let anchor = match cible_depuis_chemin(Path::new(ANCHOR_SKILL)) {
        Some(CiblePose::Skill { skill, reste }) => pose.join(".agents").join("skills").join(skill).join(reste),
        autre => {
            return Err(ErreurInstallation::PayloadIncomplet {
                detail: format!("anchor {ANCHOR_SKILL} non mappé : {autre:?}"),
            });
        }
    };
    verifier_skill_md(&anchor)?;
    // #3 — chaque SKILL.md posé parsable (un seul frontmatter cassé = PayloadIncomplet).
    let skills_dir = pose.join(".agents").join("skills");
    if let Ok(lu) = std::fs::read_dir(&skills_dir) {
        for entree in lu.filter_map(|e| e.ok()) {
            let chemin = entree.path().join("SKILL.md");
            if chemin.is_file() {
                verifier_skill_md(&chemin)?;
            }
        }
    }
    // #5 — les 11 SHARED_SCRIPTS posés dans `_bmad/scripts/`.
    for nom in SHARED_SCRIPTS {
        let chemin = pose.join("_bmad").join("scripts").join(nom);
        if !chemin.is_file() {
            return Err(ErreurInstallation::PayloadIncomplet {
                detail: format!("_bmad/scripts/{nom} absent du payload"),
            });
        }
    }
    // #4 — template de config substitué posé.
    if !pose.join("_bmad").join("config.toml").is_file() {
        return Err(ErreurInstallation::PayloadIncomplet {
            detail: "_bmad/config.toml absent du payload".to_owned(),
        });
    }
    // #6 — scripts déclarés de chaque module présents sous `_bmad/<code>/scripts/`.
    for (_, module) in modules {
        for script in &module.scripts {
            let chemin = pose
                .join("_bmad")
                .join(&module.code)
                .join("scripts")
                .join(script.trim_start_matches("scripts/"));
            if !chemin.is_file() {
                return Err(ErreurInstallation::PayloadIncomplet {
                    detail: format!("_bmad/{code}/scripts manquant pour le script déclaré « {script} »", code = module.code),
                });
            }
        }
    }
    Ok(())
}

/// Lit et parse un `SKILL.md` posé (parser du catalogue réutilisé — AD-29 #3).
fn verifier_skill_md(chemin: &Path) -> Result<(), ErreurInstallation> {
    match bmad_core::skill::read_skill(chemin) {
        Ok(_) => Ok(()),
        Err(cause) => Err(ErreurInstallation::PayloadIncomplet {
            detail: format!("{} : {cause}", chemin.display()),
        }),
    }
}

// --- Seam 2 — Source amont injectable ----------------------------------------------------------------------

/// Release amont résolue (AD-28 — seuls ces trois champs sont lus).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Release {
    pub tag: String,
    pub tarball_url: String,
    pub commit: String,
}

/// Source amont — seam d'injection des tests (release JSON fixture + archive mini tar.gz écrite
/// par les encodeurs `tar`+`flate2`) ; l'implémentation réelle parle SEULEMENT à GitHub
/// (INV-1 : zéro requête modèle, zéro token).
pub trait SourceAmont: Send + Sync {
    /// Résout la dernière release stable (`releases/latest`).
    fn resoudre(&self) -> Result<Release, ErreurInstallation>;
    /// Télécharge le tarball vers `destination` (staging) et rend le sha256 hex de l'archive.
    fn telecharger(&self, release: &Release, destination: &Path) -> Result<String, ErreurInstallation>;
}

/// Implémentation réelle — HTTPS GitHub via `reqwest::blocking` + `rustls-tls` (AD-27/AD-28).
pub struct SourceGitHub {
    user_agent: String,
}

impl SourceGitHub {
    pub fn neuf() -> Self {
        Self {
            // UA traçabilité recommandé par la doc REST GitHub : `bma-studio/<version>`.
            user_agent: format!("bma-studio/{}", env!("CARGO_PKG_VERSION")),
        }
    }
}

const URL_RELEASE: &str = "https://api.github.com/repos/bmad-code-org/BMAD-METHOD/releases/latest";

impl SourceAmont for SourceGitHub {
    fn resoudre(&self) -> Result<Release, ErreurInstallation> {
        let client = reqwest::blocking::Client::builder()
            .timeout(std::time::Duration::from_secs(PLAFOND_API_SECONDES))
            .build()
            .map_err(|cause| ErreurInstallation::Reseau { cause: cause.to_string() })?;
        let reponse = client
            .get(URL_RELEASE)
            .header(reqwest::header::USER_AGENT, self.user_agent.clone())
            .header(reqwest::header::ACCEPT, "application/vnd.github+json")
            .send()
            .map_err(|cause| ErreurInstallation::Reseau { cause: cause.to_string() })?;
        let statut = reponse.status().as_u16();
        if statut != 200 {
            return Err(ErreurInstallation::Reseau {
                cause: format!("GitHub a répondu HTTP {statut}"),
            });
        }
        let brut = reponse
            .text()
            .map_err(|cause| ErreurInstallation::Reseau { cause: cause.to_string() })?;
        parser_release(&brut)
    }

    fn telecharger(&self, release: &Release, destination: &Path) -> Result<String, ErreurInstallation> {
        let client = reqwest::blocking::Client::builder()
            .connect_timeout(std::time::Duration::from_secs(PLAFOND_TARBALL_CONNEXION_SECONDES))
            .timeout(std::time::Duration::from_secs(PLAFOND_TARBALL_TRANSFERT_SECONDES))
            .build()
            .map_err(|cause| ErreurInstallation::Reseau { cause: cause.to_string() })?;
        let reponse = client
            .get(&release.tarball_url)
            .header(reqwest::header::USER_AGENT, self.user_agent.clone())
            .send()
            .map_err(|cause| ErreurInstallation::Reseau { cause: cause.to_string() })?;
        let statut = reponse.status().as_u16();
        if statut != 200 {
            return Err(ErreurInstallation::Reseau {
                cause: format!("téléchargement du tarball : HTTP {statut}"),
            });
        }
        telecharger_vers_fichier(reponse, destination)
    }
}

/// Parse défensif de la réponse `releases/latest` (AD-28) : contrôles défensifs draft/prerelease,
/// champs `tag_name`/`tarball_url`/`target_commitish`. Pur, testé sur fixture JSON.
pub fn parser_release(brut: &str) -> Result<Release, ErreurInstallation> {
    let valeur: serde_json::Value = serde_json::from_str(brut)
        .map_err(|cause| ErreurInstallation::SourceInvalide { detail: format!("JSON illisible : {cause}") })?;
    if valeur.get("draft").and_then(serde_json::Value::as_bool) == Some(true) {
        return Err(ErreurInstallation::SourceInvalide { detail: "draft = true".to_owned() });
    }
    if valeur.get("prerelease").and_then(serde_json::Value::as_bool) == Some(true) {
        return Err(ErreurInstallation::SourceInvalide { detail: "prerelease = true".to_owned() });
    }
    let tag = valeur
        .get("tag_name")
        .and_then(serde_json::Value::as_str)
        .filter(|t| !t.is_empty())
        .ok_or_else(|| ErreurInstallation::SourceInvalide { detail: "tag_name absent ou vide".to_owned() })?;
    let tarball_url = valeur
        .get("tarball_url")
        .and_then(serde_json::Value::as_str)
        .filter(|u| !u.is_empty())
        .ok_or_else(|| ErreurInstallation::SourceInvalide { detail: "tarball_url absent".to_owned() })?;
    let commit = valeur
        .get("target_commitish")
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default()
        .to_owned();
    Ok(Release {
        tag: tag.to_owned(),
        tarball_url: tarball_url.to_owned(),
        commit,
    })
}

/// Téléversement du flux vers `destination` avec comptage d'octets (plafond archive AD-27) et
/// sha256 au fil de l'eau (AD-32 — consigné au verrou, jamais comparé). Erreurs de TRANSPORT →
/// [`ErreurInstallation::Reseau`] ; coupure du corps → [`ErreurInstallation::ArchiveIncomplete`].
fn telecharger_vers_fichier(mut flux: impl Read, destination: &Path) -> Result<String, ErreurInstallation> {
    let mut fichier = std::fs::File::create(destination)
        .map_err(|cause| ErreurInstallation::Disque { cause: cause.to_string() })?;
    let mut hasher = Sha256::new();
    let mut total: u64 = 0;
    let mut tampon = [0u8; 64 * 1024];
    loop {
        let lu = match flux.read(&mut tampon) {
            Ok(0) => break,
            Ok(n) => n,
            Err(_cause) => {
                // Coupure du corps : archive incomplète (le détail transport est un bruit réseau).
                return Err(ErreurInstallation::ArchiveIncomplete);
            }
        };
        total += lu as u64;
        if total > PLAFOND_ARCHIVE_OCTETS {
            return Err(ErreurInstallation::ArchiveInvalide {
                detail: format!("archive > {} Mi", PLAFOND_ARCHIVE_OCTETS / (1024 * 1024)),
            });
        }
        hasher.update(&tampon[..lu]);
        fichier
            .write_all(&tampon[..lu])
            .map_err(|cause| ErreurInstallation::Disque { cause: cause.to_string() })?;
    }
    Ok(hex_sha256(&hasher.finalize()))
}

/// Hex lowercase d'un digest sha256.
pub fn hex_sha256(digest: &sha2::digest::generic_array::GenericArray<u8, sha2::digest::typenum::U32>) -> String {
    digest.iter().map(|octet| format!("{octet:02x}")).collect()
}

// --- Seam 3 — Pose : `installer` avec hook d'interruption par étape ------------------------------------------

/// Options de la pose.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OptionsInstallation {
    /// Cas B confirmé (AD-36) : les payloads existants `.agents/`/`_bmad/` sont supprimés AU
    /// COMMIT (après vérification de charge, avec re-prévol TOCTOU) puis posés sur cibles propres.
    pub remplacer_payloads: bool,
}

/// Ce que la pose a posé — rejoué au verrou (AD-32).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerrouPose {
    pub version: String,
    pub date: String,
    pub commit: String,
    pub sha256: String,
}

/// Noms des étapes du hook d'interruption (REQ-02b — les tests avortent ENTRE chaque étape du
/// commit et assertent « chaque cible finale absente ou complète »).
pub mod etapes {
    pub const PREVOL: &str = "prevol";
    pub const STAGING: &str = "staging";
    pub const RESOLUTION: &str = "resolution";
    pub const TELECHARGEMENT: &str = "telechargement";
    pub const EXTRACTION: &str = "extraction";
    pub const VERIFICATION: &str = "verification";
    pub const COMMIT_BMAD: &str = "commit_bmad";
    pub const COMMIT_AGENTS: &str = "commit_agents";
    pub const VERROU: &str = "verrou";
    pub const PURGE: &str = "purge";
}

/// Installe BMAD dans `root` — orchestration AD-31 : prévol → purge staging → résolution →
/// téléchargement → extraction sélective → vérification de charge → commit ordonné (`_bmad` puis
/// `.agents` puis verrou temp+rename+`sync_all`) → purge staging. `hook_apres_etape` est le point
/// d'injection des tests d'interruption (matrice arch-epic) : chaque état intermédiaire du root
/// est asserté sans `kill -9` réel. Tout échec AVANT commit = zéro écriture dans les chemins
/// finaux + staging purgé ; retry = cycle complet (jamais de reprise partielle).
pub fn installer(
    root: &Path,
    source: &dyn SourceAmont,
    options: OptionsInstallation,
    hook_apres_etape: &mut dyn FnMut(&str) -> Result<(), ErreurInstallation>,
) -> Result<VerrouPose, ErreurInstallation> {
    let resultat = installer_interne(root, source, options, hook_apres_etape);
    if resultat.is_err() {
        // Échec à toute étape : staging purgé (le retry re-télécharge de toute façon — AD-31),
        // l'erreur typée remonte telle quelle.
        purger_staging(root);
    }
    resultat
}

fn installer_interne(
    root: &Path,
    source: &dyn SourceAmont,
    options: OptionsInstallation,
    hook: &mut dyn FnMut(&str) -> Result<(), ErreurInstallation>,
) -> Result<VerrouPose, ErreurInstallation> {
    // 1. Prévol — cas A : refus typé, ni réseau ni écriture (compteur source = 0 en test).
    hook(etapes::PREVOL)?;
    if projet_bmad_present(root) {
        return Err(ErreurInstallation::EmplacementOccupe { chemin: root.to_path_buf() });
    }

    // 2. Staging dans le root (même filesystem → rename(2) atomique ; écriture 100 % dans le root).
    hook(etapes::STAGING)?;
    let staging = root.join(NOM_STAGING);
    purger_staging(root); // ne purge que le résidu marqué app.
    if staging.exists() && !est_staging_app(&staging) {
        // Dossier du nom du staging SANS marque app = donnée utilisateur : ni recyclé (nos
        // artefacts le marqueraient et le purge finale détruirait ses fichiers), ni purgé —
        // échec typé, zéro écriture dans les chemins finaux (INV-2).
        return Err(ErreurInstallation::Disque {
            cause: format!("« {NOM_STAGING}/ » existe sans marque de l'app — donnée utilisateur, non recyclée"),
        });
    }
    std::fs::create_dir_all(&staging).map_err(disque)?;
    let pose = staging.join("pose");
    std::fs::create_dir_all(&pose).map_err(disque)?;

    // 3. Résolution de la dernière release stable (AD-28 — un seul appel API).
    hook(etapes::RESOLUTION)?;
    let release = source.resoudre()?;

    // 4. Téléchargement borné + sha256 au fil de l'eau (AD-27/AD-32).
    hook(etapes::TELECHARGEMENT)?;
    let archive = staging.join("archive.tar.gz");
    let sha256 = source.telecharger(&release, &archive)?;

    // 5. Extraction SéLECTIVE (AD-30 — seul le payload mappé traverse ; la racine du tarball quel
    //    que soit son nom) + capture des `bmod.toml` et des bytes des scripts modules.
    hook(etapes::EXTRACTION)?;
    let nom_dossier = root
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let extraction = extraire_selectivement(&archive, &pose, &nom_dossier)?;

    // 6. Vérification de charge AVANT tout commit (AD-29 — échec = zéro écriture finale).
    hook(etapes::VERIFICATION)?;
    verifier_charge(&pose, &extraction.modules)?;

    // 7. Commit ordonné (AD-31) — chaque renommage atomique ; le hook avorte ENTRE les étapes
    //    (REQ-02b) : chaque cible finale est alors absente ou complète.
    commit(root, &staging, &pose, options, hook)?;

    // 8. Verrou EN TOUT DERNIER (AD-32 — « verrou présent ⇒ arbre complet »).
    let date = date_iso8601_locale(std::time::SystemTime::now());
    let verrou = VerrouPose {
        version: release.tag.clone(),
        date: date.clone(),
        commit: release.commit.clone(),
        sha256: sha256.clone(),
    };
    let contenu = serialiser_verrou(&verrou.version, &verrou.date, &verrou.commit, &verrou.sha256);
    let temporaire = root.join("_bmad").join("bmad.lock.toml.tmp");
    {
        let mut fichier = std::fs::File::create(&temporaire).map_err(disque)?;
        fichier
            .write_all(contenu.as_bytes())
            .and_then(|()| fichier.sync_all())
            .map_err(disque)?;
    }
    std::fs::rename(&temporaire, root.join("_bmad").join("bmad.lock.toml")).map_err(disque)?;
    hook(etapes::VERROU)?;

    // 9. Purge du staging (résidu jamais laissé après un cycle réussi).
    purger_staging(root);
    hook(etapes::PURGE)?;
    Ok(verrou)
}

/// Commit AD-31 : suppression des payloads confirmés AU COMMIT avec re-prévol TOCTOU (AD-36
/// « garde de dernier recours » — jamais de vraie destruction sur un projet apparu après le OK),
/// puis renommages `_bmad` puis `.agents`.
fn commit(
    root: &Path,
    staging: &Path,
    pose: &Path,
    options: OptionsInstallation,
    hook: &mut dyn FnMut(&str) -> Result<(), ErreurInstallation>,
) -> Result<(), ErreurInstallation> {
    if options.remplacer_payloads {
        // Re-prévol TOCTOU : un vrai projet BMAD apparu entre la confirmation et ici → refus.
        if projet_bmad_present(root) {
            return Err(ErreurInstallation::EmplacementOccupe { chemin: root.to_path_buf() });
        }
        for payload in [".agents", "_bmad"] {
            let chemin = root.join(payload);
            if chemin.exists() {
                std::fs::remove_dir_all(&chemin).map_err(disque)?;
            }
        }
    }
    // Renommage `_bmad` puis `.agents` — « skills présents ⇒ runtime présent » (le catalogue ne
    // s'allume jamais sur un projet moteur manquant — AD-31).
    std::fs::rename(pose.join("_bmad"), root.join("_bmad")).map_err(disque)?;
    hook(etapes::COMMIT_BMAD)?;
    std::fs::rename(pose.join(".agents"), root.join(".agents")).map_err(disque)?;
    hook(etapes::COMMIT_AGENTS)?;
    let _ = staging; // le staging est purgé par l'appelant (succès comme échec).
    Ok(())
}

/// Purge best-effort du staging (propriété app — nom fixe, AD-31).
fn purger_staging(root: &Path) {
    // Ne purge QUE le staging marqué app — un dossier du même nom sans marque est une donnée
    // utilisateur : jamais de destruction sans confirmation (revue 2026-12-27).
    let staging = root.join(NOM_STAGING);
    if est_staging_app(&staging) {
        let _ = std::fs::remove_dir_all(staging);
    }
}

fn disque(cause: std::io::Error) -> ErreurInstallation {
    ErreurInstallation::Disque { cause: cause.to_string() }
}

/// Résultat de l'extraction sélective : les modules lus (bmod.toml parsés + leurs bytes de
/// scripts déclarés) pour la vérification de charge.
struct Extraction {
    modules: Vec<(PathBuf, ModuleBmod)>,
}

/// Extraction sélective du tarball `archive` vers `pose/` (AD-30). Refus : entrées dangereuses
/// (`ArchiveInvalide`), symlink/fichier spécial (`ArchiveInvalide`), décompression-bombe
/// (`ArchiveInvalide`), flux coupé/CRC KO (`ArchiveIncomplete`), plusieurs racines
/// (`PayloadIncomplet`). Le nom de la racine du tarball n'est JAMAIS hardcodé.
fn extraire_selectivement(
    archive: &Path,
    pose: &Path,
    nom_dossier_root: &str,
) -> Result<Extraction, ErreurInstallation> {
    let metadata = std::fs::metadata(archive).map_err(disque)?;
    if metadata.len() > PLAFOND_ARCHIVE_OCTETS {
        return Err(ErreurInstallation::ArchiveInvalide {
            detail: format!("archive {} octets > plafond {} Mi", metadata.len(), PLAFOND_ARCHIVE_OCTETS / (1024 * 1024)),
        });
    }
    let fichier = std::fs::File::open(archive).map_err(disque)?;
    let decompression = flate2::read::GzDecoder::new(std::io::BufReader::new(fichier));
    let mut archive_tar = tar::Archive::new(decompression);

    let mut racine: Option<String> = None;
    let mut nombre_entrees = 0usize;
    let mut octets_decompresses: u64 = 0;
    // Bytes des scripts des modules (capturés pendant le flux — les `bmod.toml` ne sont lus
    // qu'après, et les déclarations ne sont connues qu'ensuite).
    let mut bytes_scripts: HashMap<String, Vec<u8>> = HashMap::new();
    let mut bmods: Vec<(String, String)> = Vec::new(); // (chemin tar relatif, contenu)

    for entree in archive_tar
        .entries()
        .map_err(|_| ErreurInstallation::ArchiveIncomplete)?
    {
        let mut entree = entree.map_err(|_| ErreurInstallation::ArchiveIncomplete)?;
        nombre_entrees += 1;
        if nombre_entrees > PLAFOND_ENTREES {
            return Err(ErreurInstallation::ArchiveInvalide {
                detail: format!("> {PLAFOND_ENTREES} entrées"),
            });
        }
        // Racine unique (AD-29 #1) — son nom change à chaque release (il porte le sha).
        let chemin_complet = entree.path().map_err(|_| ErreurInstallation::ArchiveInvalide {
            detail: "chemin d'entrée illisible".to_owned(),
        })?;
        // Entêtes MÉTADONNÉES (pax global header `g`, noms/links longs GNU `L`/`K`) : ce ne
        // sont pas du payload — elles ne doivent jamais poser de racine ni être posées. Le
        // tarball GitHub RÉEL (v7.3.0) ouvre avec `pax_global_header` (revue visuelle
        // 2026-12-27, install réelle) ; les fixtures fichiers-seules ne le portaient pas.
        // Les symlinks/fichiers spéciaux restent refusés plus bas (AD-29) — ce saut ne
        // relativise AUCUNE garde : ces types ne portent que du nommage, pas de contenu posé.
        let type_entree = entree.header().entry_type();
        if type_entree == tar::EntryType::XGlobalHeader
            || type_entree == tar::EntryType::GNULongName
            || type_entree == tar::EntryType::GNULongLink
        {
            continue;
        }
        let mut comps = chemin_complet.components();
        let premiere = comps
            .next()
            .and_then(|c| match c {
                Component::Normal(n) => Some(n.to_string_lossy().into_owned()),
                _ => None,
            })
            .ok_or_else(|| ErreurInstallation::ArchiveInvalide {
                detail: "entrée sans nom ou absolue".to_owned(),
            })?;
        match &racine {
            None => racine = Some(premiere.clone()),
            Some(r) if r == &premiere => {}
            Some(_) => {
                return Err(ErreurInstallation::PayloadIncomplet {
                    detail: "plusieurs entrées racine dans le tarball".to_owned(),
                })
            }
        }
        let rel: PathBuf = comps.collect();
        // L'entrée RACINE du tarball elle-même (`<racine>/`, dossier) : `rel` vide après
        // privation du préfixe. Rien à poser (les dossiers sont recréés par les joins des
        // fichiers) — JAMAIS « dangereux ». Trou vérifié sur l'install RÉELLE v7.3.0
        // (revue visuelle 2026-12-27) : le tarball GitHub porte l'entrée dossier racine en
        // première position ; les fixtures sans cette entrée la laissaient passer inaperçue.
        if rel.as_os_str().is_empty() {
            continue;
        }
        if !chemin_relif_sur(&rel) {
            return Err(ErreurInstallation::ArchiveInvalide {
                detail: format!("entrée dangereuse « {} » (`..`, absolue ou préfixe)", rel.display()),
            });
        }
        // Détermination du payload AVANT le refus de type : une entrée HORS payload
        // (`docs-site/…`, manifests, tests…) n'est jamais posée — son type ne peut rien
        // poser sur le root. Le tarball GitHub RÉEL v7.3.0 porte un symlink hors payload
        // (`docs-site/src/content/docs -> ../../../docs`) ; le refuser ferait échouer
        // toute install réelle (revue visuelle 2026-12-27). Les entrées qui SERAIENT posées
        // ou capturées gardent le refus intégral ci-dessous (AD-29).
        let capture_module = est_bmod_module(&rel);
        let capture_script = sous_arbre_skills_scripts(&rel);
        let cible = cible_depuis_chemin(&rel);
        if !capture_module && !capture_script && cible.is_none() {
            continue; // hors payload : docs/, tests/, tools/, manifests — jamais posés (AD-30).
        }
        // Types refusés : symlinks, hardlinks, fichiers spéciaux (AD-29 — jamais posés).
        if !(type_entree.is_file() || type_entree.is_dir()) {
            return Err(ErreurInstallation::ArchiveInvalide {
                detail: format!("entrée « {} » : type non fichier/dossier (symlink ou spécial)", rel.display()),
            });
        }
        if type_entree.is_dir() {
            continue; // les dossiers sont recréés par les joins des fichiers.
        }

        // Lecture UNIQUE du contenu : un flux d'entrée tar ne se relit pas (le second
        // read_to_end rendrait VIDE la copie posée — les fixtures ne le voyaient pas car
        // elles n'assertaient que sur `is_file()`). Trou tracé revue visuelle 2026-12-27.
        let mut contenu: Vec<u8> = Vec::new();
        let mut contenu_lu = false;

        // Captures specials AVANT mapping : bmod.toml + scripts de modules.
        if capture_module {
            lire_entree_bornee(&mut entree, &mut contenu, &mut octets_decompresses)?;
            bmods.push((rel.to_string_lossy().into_owned(), String::from_utf8_lossy(&contenu).into_owned()));
            continue;
        }
        if capture_script {
            lire_entree_bornee(&mut entree, &mut contenu, &mut octets_decompresses)?;
            bytes_scripts.insert(rel.to_string_lossy().into_owned(), contenu.clone());
            // Le script est aussi posé via la copie intégrale du skill (règle générale ci-dessous).
            contenu_lu = true;
        }

        let Some(cible) = cible else {
            continue; // script capturé sans cible de pose.
        };
        if !contenu_lu {
            lire_entree_bornee(&mut entree, &mut contenu, &mut octets_decompresses)?;
        }
        match cible {
            CiblePose::Skill { skill, reste } => {
                ecrire_pose(pose, &Path::new(".agents").join("skills").join(&skill).join(&reste), &contenu)?;
            }
            CiblePose::SharedScript(nom) => {
                ecrire_pose(pose, &Path::new("_bmad").join("scripts").join(&nom), &contenu)?;
            }
            CiblePose::ConfigTemplate => {
                let substitue = substituer_directory_name(&String::from_utf8_lossy(&contenu), nom_dossier_root);
                ecrire_pose(pose, &Path::new("_bmad").join("config.toml"), substitue.as_bytes())?;
            }
        }
    }

    // Modules : parsage minimal + placement des scripts déclarés sous `_bmad/<code>/scripts/`.
    let mut modules = Vec::new();
    for (chemin_tar, contenu) in &bmods {
        // Le repo RÉEL v7.3.0 porte aussi des `bmod.toml` de niveau SKILL (`[skill]`, ex.
        // `skills/core-tools/bmad-advanced-elicitation/bmod.toml`) à la même profondeur que
        // les manifests de module — la profondeur ne les distingue pas. Sans section
        // `[bmod]`, ce n'est PAS un manifeste de module : ignoré silencieusement (revue
        // visuelle 2026-12-27). Un `[bmod]` présent mais imparsable reste une erreur (AD-29).
        let module = match parser_bmod(contenu) {
            Some(m) => m,
            None if !contenu.contains("[bmod]") => continue,
            None => {
                return Err(ErreurInstallation::PayloadIncomplet {
                    detail: format!("{chemin_tar} : bmod.toml imparsable (code absent)"),
                })
            }
        };
        // Chemin tar du dossier module : `skills/<bundle>/<module>/`.
        let dossier_module = Path::new(chemin_tar).parent().expect("bmod.toml a un parent").to_path_buf();
        for script in &module.scripts {
            let source_script = dossier_module.join(script);
            let bytes = bytes_scripts.get(&source_script.to_string_lossy().into_owned()).ok_or_else(|| {
                ErreurInstallation::PayloadIncomplet {
                    detail: format!("script déclaré « {script} » ({}) absent de la source", dossier_module.display()),
                }
            })?;
            let nom_script = Path::new(script)
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| script.clone());
            ecrire_pose(
                pose,
                &Path::new("_bmad").join(&module.code).join("scripts").join(&nom_script),
                bytes,
            )?;
        }
        modules.push((dossier_module, module));
    }

    if racine.is_none() {
        return Err(ErreurInstallation::PayloadIncomplet {
            detail: "tarball vide".to_owned(),
        });
    }
    Ok(Extraction { modules })
}

/// `skills/<bundle>/<module>/scripts/…` — bytes capturés pour la résolution des modules.
fn sous_arbre_skills_scripts(rel: &Path) -> bool {
    let mut comps = rel.components();
    comps.next().is_some_and(|c| c.as_os_str() == "skills")
        && comps.next().is_some()
        && comps.next().is_some()
        && rel.to_string_lossy().contains("/scripts/")
}

/// Lecture bornée d'une entrée tar : décompression-bombe refusée (plafond AD-27), coupure →
/// `ArchiveIncomplete`.
fn lire_entree_bornee<R: Read>(
    entree: &mut tar::Entry<'_, R>,
    destination: &mut Vec<u8>,
    total_decompresse: &mut u64,
) -> Result<(), ErreurInstallation> {
    let reste = PLAFOND_DECOMPRESSE_OCTETS.saturating_sub(*total_decompresse);
    let mut bornee = entree.by_ref().take(reste + 1);
    bornee
        .read_to_end(destination)
        .map_err(|_| ErreurInstallation::ArchiveIncomplete)?;
    if destination.len() as u64 > reste {
        return Err(ErreurInstallation::ArchiveInvalide {
            detail: format!("payload décompressé > {} Mi", PLAFOND_DECOMPRESSE_OCTETS / (1024 * 1024)),
        });
    }
    *total_decompresse += destination.len() as u64;
    Ok(())
}

/// Écrit un fichier dans l'arbre `pose/` du staging (parents créés).
fn ecrire_pose(pose: &Path, relatif: &Path, contenu: &[u8]) -> Result<(), ErreurInstallation> {
    let chemin = pose.join(relatif);
    if let Some(parent) = chemin.parent() {
        std::fs::create_dir_all(parent).map_err(disque)?;
    }
    std::fs::write(&chemin, contenu).map_err(disque)
}

// --- Tests : cœur pur zéro I/O + bout en bout sur répertoire temporaire (idiome `memoire_projet`) --------

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::sync::Arc;

    /// Répertoire temporaire unique (compteur + pid — idiome bmad-ui, zéro crate tempfile).
    fn rep_temporaire(nom: &str) -> PathBuf {
        static COMPTEUR: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!(
            "bmad-bootstrap-{}-{}-{}",
            std::process::id(),
            nom,
            COMPTEUR.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&dir).expect("répertoire temporaire créé");
        dir
    }

    // --- Fixtures : mini tar.gz écrit par les encodeurs `tar`+`flate2` (aucun fichier externe) -------------

    const SKILL_VALIDE: &str = "---\nname: demo\ndescription: skill de fixture\n---\n\ncorps\n";

    /// Archive factice v7.3.0-complète : racine `bmad-factice-deadbeef/` (nom arbitraire — le
    /// code ne le hardcode JAMAIS), anchor + 11 SHARED_SCRIPTS + un script hors runtime,
    /// template de config, module `method` (bmod.toml + 2 scripts déclarés), un skill method,
    /// et du contenu hors payload (docs/) qui ne doit JAMAIS être posé.
    pub(crate) fn archive_factice_complet() -> Vec<u8> {
        construire_archive(&entrees_factice())
    }

    /// Entrées de la fixture complète (cf. `archive_factice_complet`) — réutilisées pour
    /// dériver des variantes structurelles (entrée racine, etc.).
    pub(crate) fn entrees_factice() -> Vec<(std::borrow::Cow<'static, str>, &'static [u8])> {
        use std::borrow::Cow;
        let mut entrees: Vec<(Cow<'_, str>, &[u8])> = vec![
            (Cow::Owned(format!("bmad-factice-deadbeef/{ANCHOR_SKILL}")), SKILL_VALIDE.as_bytes()),
            ("bmad-factice-deadbeef/skills/method/bmad-agent-dev/SKILL.md".into(), SKILL_VALIDE.as_bytes()),
            (
                Cow::Owned(format!("bmad-factice-deadbeef/{TEMPLATE_CONFIG}")),
                b"project_name = \"{directory_name}\"\noutput_folder = \"{project-root}/_bmad-output\"\n",
            ),
            ("bmad-factice-deadbeef/skills/method/bmod-method/bmod.toml".into(), MODULE_BMOD.as_bytes()),
            ("bmad-factice-deadbeef/docs/README.md".into(), b"ne jamais poser"),
        ];
        for nom in SHARED_SCRIPTS {
            entrees.push((
                Cow::Owned(format!("bmad-factice-deadbeef/skills/core-tools/bmad/scripts/{nom}")),
                b"# script partage",
            ));
        }
        // Script du dossier bmad qui N'EST PAS un SHARED_SCRIPT : posé dans la copie du skill,
        // jamais dans `_bmad/scripts/` (AD-30 — il sert à `/bmad setup`).
        entrees.push((
            "bmad-factice-deadbeef/skills/core-tools/bmad/scripts/setup.py".into(),
            b"# setup amont",
        ));
        entrees.push((
            "bmad-factice-deadbeef/skills/method/bmod-method/scripts/tickets.py".into(),
            b"# tickets",
        ));
        entrees.push((
            "bmad-factice-deadbeef/skills/method/bmod-method/scripts/frontmatter.py".into(),
            b"# frontmatter",
        ));
        entrees
    }

    /// Fixture reproduisant la structure du tarball GitHub RÉEL (revue visuelle 2026-12-27) :
    /// l'entête pax `pax_global_header` en tout premier, puis l'entrée DOSSIER RACINE
    /// `<racine>/`, devant les entrées fichiers.
    /// Les fixtures fichiers-seules ne la portaient pas et masquaient un bug (voir test
    /// `entree_dossier_racine_sautee_non_refusee`).
    pub(crate) fn archive_factice_avec_entree_racine() -> Vec<u8> {
        let mut brut = Vec::new();
        {
            let mut builder = tar::Builder::new(&mut brut);
            // Entête pax global (`pax_global_header`, type `g`) : présente dans le tarball
            // GitHub RÉEL v7.3.0 en première position (revue visuelle 2026-12-27).
            let mut entete = tar::Header::new_gnu();
            entete.set_entry_type(tar::EntryType::XGlobalHeader);
            entete.set_mode(0o644);
            entete.set_size(100);
            entete.set_cksum();
            builder
                .append_data(&mut entete, "pax_global_header", &mut std::io::Cursor::new(vec![b'='; 100]))
                .expect("entête pax écrite");
            // Entrée dossier racine : type Directory, mode 0o755, taille nulle — comme le fait
            // `tar` côté GitHub (entrée `BMAD-METHOD-<sha>/`).
            let mut entete = tar::Header::new_gnu();
            entete.set_entry_type(tar::EntryType::Directory);
            entete.set_mode(0o755);
            entete.set_size(0);
            entete.set_cksum();
            builder
                .append_data(&mut entete, "bmad-factice-deadbeef/", &mut std::io::empty())
                .expect("entrée racine tar écrite");
            for (nom, contenu) in entrees_factice() {
                let mut entete = tar::Header::new_gnu();
                entete.set_size(contenu.len() as u64);
                entete.set_mode(0o644);
                entete.set_cksum();
                builder
                    .append_data(&mut entete, nom.as_ref(), &mut std::io::Cursor::new(contenu))
                    .expect("entrée tar écrite");
            }
            builder.finish().expect("tar complété");
        }
        gzipper(&brut)
    }

    const MODULE_BMOD: &str = "[bmod]\ncode = \"method\"\nversion = \"9.9.9\"\nscripts = [\"scripts/tickets.py\", \"scripts/frontmatter.py\"]\n";

    /// Construit un tar.gz gzip en mémoire (encodeurs `tar` + `flate2` — matrice arch-epic).
    pub(crate) fn construire_archive(entrees: &[(std::borrow::Cow<'_, str>, &[u8])]) -> Vec<u8> {
        let mut brut = Vec::new();
        {
            let mut builder = tar::Builder::new(&mut brut);
            for (nom, contenu) in entrees {
                let mut entete = tar::Header::new_gnu();
                entete.set_size(contenu.len() as u64);
                entete.set_mode(0o644);
                entete.set_cksum();
                builder
                    .append_data(&mut entete, nom.as_ref(), &mut std::io::Cursor::new(*contenu))
                    .expect("entrée tar écrite");
            }
            builder.finish().expect("tar complété");
        }
        let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        std::io::Write::write_all(&mut gz, &brut).expect("gzip écrit");
        gz.finish().expect("gzip complété")
    }

    /// Compteurs + injections PARTAGÉS entre tentatives (E15 S2 — REQ-05b « Réessayer » rejoue
    /// le cycle COMPLET : deux tentatives comptent sur le MÊME état via le wrapper `Arc`).
    #[derive(Default)]
    pub(crate) struct EtatSourceFactice {
        pub resolutions: AtomicUsize,
        pub telechargements: AtomicUsize,
        /// Échecs `Reseau` typés injectés AVANT succès sur `resoudre` (E15-REQ-05 réseau).
        /// Décomptés à chaque échec : « N échecs puis succès » (one-shot, pas un mur durable).
        pub echecs_resolution: AtomicUsize,
        /// Idem sur `telecharger`.
        pub echecs_telechargement: AtomicUsize,
        /// Cas TOCTOU (AD-36) : un vrai projet BMAD apparaît pendant le téléchargement.
        pub projet_apparu: AtomicBool,
    }

    /// Source factice : archive fixe, compteurs d'appels (matrice : « compteur source = 0 »)
    /// et injection d'échecs réseau typés (E15 S2). L'état vit dans un `Arc` partagé — les
    /// compteurs survivent à deux tentatives (« Réessayer » : cycle complet rejoué, REQ-05b).
    pub(crate) struct SourceFactice {
        archive: Vec<u8>,
        etat: Arc<EtatSourceFactice>,
    }

    impl SourceFactice {
        pub(crate) fn neuf(archive: Vec<u8>) -> Self {
            Self { archive, etat: Arc::new(EtatSourceFactice::default()) }
        }

        /// Seconde source PARTAGEANT le même état (compteurs + injections) — la tentative de
        /// relance d'un test E15 S2 compte à travers les deux tentatives.
        pub(crate) fn partagee(archive: Vec<u8>, etat: Arc<EtatSourceFactice>) -> Self {
            Self { archive, etat }
        }

        /// Handle partagé vers les compteurs/injections (assertions E15 S2).
        pub(crate) fn etat(&self) -> Arc<EtatSourceFactice> {
            Arc::clone(&self.etat)
        }

        /// Cas TOCTOU : un vrai projet BMAD apparaît pendant le téléchargement.
        pub(crate) fn marquer_projet_apparu(&self) {
            self.etat.projet_apparu.store(true, Ordering::Relaxed);
        }
    }

    impl SourceAmont for SourceFactice {
        fn resoudre(&self) -> Result<Release, ErreurInstallation> {
            self.etat.resolutions.fetch_add(1, Ordering::Relaxed);
            // E15 S2 (REQ-05 réseau) — échec typé `Reseau` avant succès (compteur décompté :
            // « N échecs puis succès » — la relance retrouve le réseau rétabli).
            // (Lecture + décrémentation : le worker de test est mono-appel par tentative.)
            if self.etat.echecs_resolution.load(Ordering::Relaxed) > 0 {
                self.etat.echecs_resolution.fetch_sub(1, Ordering::Relaxed);
                return Err(ErreurInstallation::Reseau { cause: "coupure simulée (fixture réseau)".to_owned() });
            }
            Ok(Release {
                tag: "v9.9.9-factice".to_owned(),
                tarball_url: "factice://archive".to_owned(),
                commit: "cafe1234".to_owned(),
            })
        }
        fn telecharger(&self, _release: &Release, destination: &Path) -> Result<String, ErreurInstallation> {
            self.etat.telechargements.fetch_add(1, Ordering::Relaxed);
            if self.etat.echecs_telechargement.load(Ordering::Relaxed) > 0 {
                self.etat.echecs_telechargement.fetch_sub(1, Ordering::Relaxed);
                return Err(ErreurInstallation::Reseau { cause: "coupure simulée (fixture réseau)".to_owned() });
            }
            if self.etat.projet_apparu.load(Ordering::Relaxed) {
                // TOCTOU (AD-36 garde de dernier recours) : un projet BMAD a été créé entre le
                // OK et le commit — le re-prévol doit refuser.
                std::fs::create_dir_all(destination.parent().unwrap().parent().unwrap().join("_bmad")).ok();
                std::fs::write(destination.parent().unwrap().parent().unwrap().join("_bmad").join("bmad.lock.toml"), b"x").ok();
            }
            std::fs::write(destination, &self.archive).map_err(|cause| ErreurInstallation::Disque { cause: cause.to_string() })?;
            let mut hasher = Sha256::new();
            hasher.update(&self.archive);
            Ok(hex_sha256(&hasher.finalize()))
        }
    }

    /// Hook qui n'avorte jamais (chemin heureux).
    fn hook_neutre(_: &str) -> Result<(), ErreurInstallation> {
        Ok(())
    }

    /// Décompresse un gzip en mémoire (outillage des fixtures).
    fn decomprimer_gzip(comprime: &[u8]) -> Vec<u8> {
        let mut brut = Vec::new();
        std::io::Read::read_to_end(
            &mut flate2::read::GzDecoder::new(comprime),
            &mut brut,
        ).expect("gzip décompressé");
        brut
    }

    /// Recomprime en gzip (outillage des fixtures).
    fn gzipper(brut: &[u8]) -> Vec<u8> {
        let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        std::io::Write::write_all(&mut gz, brut).expect("gzip écrit");
        gz.finish().expect("gzip complété")
    }

    /// Un bloc tar (entête 512 + contenu padé 512) avec un nom BRUT quelconque — y compris `..`,
    /// que le writer `tar` refuse par construction : c'est précisément l'entrée malveillante à
    /// tester côté LECTURE. Checksum ustar recalculée sur l'entête.
    fn bloc_tar_nom_brut(nom: &str, contenu: &[u8]) -> Vec<u8> {
        let mut entete = [0u8; 512];
        entete[0..nom.len()].copy_from_slice(nom.as_bytes());
        entete[100..108].copy_from_slice(b"0000644\0"); // mode
        entete[108..116].copy_from_slice(b"0000000\0"); // uid
        entete[116..124].copy_from_slice(b"0000000\0"); // gid
        let size = format!("{:011o}\0", contenu.len());
        entete[124..136].copy_from_slice(size.as_bytes());
        let mtime = format!("{:011o}\0", 1703689391u64);
        entete[136..148].copy_from_slice(mtime.as_bytes());
        for octet in &mut entete[148..156] {
            *octet = b' '; // checksum : espaces pendant le calcul
        }
        entete[156] = b'0'; // typeflag : fichier régulier
        entete[257..263].copy_from_slice(b"ustar\0");
        entete[263..265].copy_from_slice(b"00");
        let somme: u32 = entete.iter().map(|octet| *octet as u32).sum();
        entete[148..156].copy_from_slice(format!("{:06o}\0 ", somme).as_bytes());
        let mut bloc = entete.to_vec();
        bloc.extend_from_slice(contenu);
        let reste = contenu.len() % 512;
        if reste != 0 {
            bloc.extend(std::iter::repeat_n(0, 512 - reste));
        }
        bloc
    }

    // --- Cœur pur ------------------------------------------------------------------------------------------

    #[test]
    fn chemin_relif_matrice_securite() {
        assert!(chemin_relif_sur(Path::new("skills/core-tools/bmad/SKILL.md")));
        assert!(!chemin_relif_sur(Path::new("../evil")), "traversée refusée");
        assert!(!chemin_relif_sur(Path::new("a/../../evil")));
        assert!(!chemin_relif_sur(Path::new("/absolu")), "absolu refusé");
        assert!(!chemin_relif_sur(Path::new("")), "vide refusé");
    }

    #[test]
    fn cible_mapping_table_ad30() {
        use CiblePose::*;
        assert_eq!(
            cible_depuis_chemin(Path::new("skills/method/bmad-agent-dev/SKILL.md")),
            Some(Skill { skill: "bmad-agent-dev".to_owned(), reste: Path::new("SKILL.md").to_path_buf() }),
            "skill aplati par nom (le niveau bundle disparaît)"
        );
        assert_eq!(
            cible_depuis_chemin(Path::new("skills/core-tools/bmad/scripts/roster.py")),
            Some(SharedScript("roster.py".to_owned()))
        );
        assert_eq!(
            cible_depuis_chemin(Path::new("skills/core-tools/bmad/assets/config.template.toml")),
            Some(ConfigTemplate)
        );
        // Script du dossier bmad hors SHARED_SCRIPTS : copie intégrale du skill, PAS `_bmad/scripts/`.
        assert!(matches!(
            cible_depuis_chemin(Path::new("skills/core-tools/bmad/scripts/setup.py")),
            Some(Skill { .. })
        ));
        // Hors payload : jamais posé (AD-30).
        assert_eq!(cible_depuis_chemin(Path::new("docs/README.md")), None);
        assert_eq!(cible_depuis_chemin(Path::new("tools/x.py")), None);
        assert_eq!(cible_depuis_chemin(Path::new("tests/t.py")), None);
        // bmod.toml de module : capturé (pas une cible de pose).
        assert!(est_bmod_module(Path::new("skills/method/bmod-method/bmod.toml")));
        assert!(!est_bmod_module(Path::new("skills/method/bmod-method/scripts/tickets.py")));
    }

    #[test]
    fn parser_bmod_minimal() {
        let module = parser_bmod(MODULE_BMOD).expect("module parsé");
        assert_eq!(module.code, "method");
        assert_eq!(module.scripts, vec!["scripts/tickets.py".to_owned(), "scripts/frontmatter.py".to_owned()]);
        assert!(parser_bmod("[bmod]\nversion = \"1\"\n").is_none(), "code absent → imparsable");
        assert!(parser_bmod("").is_none());
        // Revue 2026-12-27 — clés acceptées uniquement dans [bmod] ; tableau multi-lignes
        // imparsable (jamais une liste vide silencieuse).
        assert!(parser_bmod("[skill]\nbmod = \"bmod-core-tools\"\nscripts = [\"x.py\"]\n").is_none(), "une section [skill] ne fait rien fuiter");
        assert!(parser_bmod("[bmod]\ncode = \"m\"\nscripts = [\n\"a.py\",\n]\n").is_none(), "tableau multi-lignes → None");
    }

    #[test]
    fn substitution_annuaire_seule_project_root_intact() {
        let substitue = substituer_directory_name("project_name = \"{directory_name}\"\noutput_folder = \"{project-root}/_bmad-output\"", "mon-projet");
        assert!(substitue.contains("project_name = \"mon-projet\""), "{{directory_name}} substitué au nom du dossier root");
        assert!(substitue.contains("{project-root}"), "{{project-root}} est un token RUNTIME — jamais substitué");
    }

    #[test]
    fn serialiseur_verrou_lisible_cat() {
        let contenu = serialiser_verrou("v7.3.0", "2026-12-27T14:03:11+01:00", "8ab4695", "aabb");
        assert!(contenu.starts_with('#'), "en-tête commenté (idiome memoire_projet)");
        for champ in ["version = \"v7.3.0\"", "date = \"2026-12-27T14:03:11+01:00\"", "commit = \"8ab4695\"", "archive_sha256 = \"aabb\""] {
            assert!(contenu.contains(champ), "champ {champ} présent (4 champs AD-32)");
        }
    }

    /// Aller-retour d'identité epoch → format → epoch (Design Notes du plan : « test par identité
    /// d'aller-retour », pas de chrono). Le parser de retour est purement test.
    #[test]
    fn date_iso_aller_retour_identite() {
        for secs in [0i64, 1_000_000_000, 1_703_689_391, 1_798_000_000] {
            let format = formater_date_iso(secs).expect("formaté");
            let relu = epoch_depuis_date_iso(&format).expect("relu");
            assert_eq!(relu, secs, "identité d'aller-retour pour {secs} ({format})");
        }
    }

    /// Parser de test : « YYYY-MM-DDTHH:MM:SS±HH:MM » → epoch (algorithme jours-civils).
    fn epoch_depuis_date_iso(s: &str) -> Option<i64> {
        let (date, heure_offset) = s.split_once('T')?;
        if heure_offset.len() < 8 { return None; }
        let (heure, offset) = heure_offset.split_at(heure_offset.len() - 6);
        let mut annee_it = date.split('-');
        let annee: i64 = annee_it.next()?.parse().ok()?;
        let mois: u32 = annee_it.next()?.parse().ok()?;
        let jour: u32 = annee_it.next()?.parse().ok()?;
        let mut h_it = heure.split(':');
        let h: i64 = h_it.next()?.parse().ok()?;
        let m: i64 = h_it.next()?.parse().ok()?;
        let sec: i64 = h_it.next()?.parse().ok()?;
        let signe = match offset.as_bytes().first()? { b'+' => 1, b'-' => -1, _ => return None };
        let mut off_it = offset[1..].split(':');
        let oh: i64 = off_it.next()?.parse().ok()?;
        let om: i64 = off_it.next()?.parse().ok()?;
        let offset_secs = signe * (oh * 3600 + om * 60);
        // Jours civils depuis l'epoch (Howard Hinnant — `days_from_civil`).
        let y = annee - i64::from(mois <= 2);
        let era = if y >= 0 { y } else { y - 399 } / 400;
        let yoe = y - era * 400;
        let doy = (153 * (mois as i64 + if mois > 2 { -3 } else { 9 }) + 2) / 5 + jour as i64 - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        let jours = era * 146097 + doe - 719468;
        Some(jours * 86400 + h * 3600 + m * 60 + sec - offset_secs)
    }

    #[test]
    fn parser_release_defensif_ad28() {
        let ok = parser_release(r#"{"tag_name":"v7.3.0","tarball_url":"https://x/t.tar.gz","target_commitish":"abc","draft":false,"prerelease":false}"#).expect("release");
        assert_eq!(ok.tag, "v7.3.0");
        assert_eq!(ok.commit, "abc");
        assert!(matches!(parser_release(r#"{"tag_name":"v","tarball_url":"u","draft":true}"#), Err(ErreurInstallation::SourceInvalide { .. })), "draft refusé");
        assert!(matches!(parser_release(r#"{"tag_name":"v","tarball_url":"u","prerelease":true}"#), Err(ErreurInstallation::SourceInvalide { .. })), "prerelease refusé");
        assert!(matches!(parser_release(r#"{"tag_name":"v"}"#), Err(ErreurInstallation::SourceInvalide { .. })), "tarball_url absent refusé");
        assert!(matches!(parser_release("corps"), Err(ErreurInstallation::SourceInvalide { .. })), "JSON illisible");
    }

    // --- Prévol (AD-36) sur disque temporaire ----------------------------------------------------------------

    #[test]
    fn prevol_trois_cas_ad36() {
        // Cas A — verrou présent.
        let root = rep_temporaire("prevol-a-verrou");
        std::fs::create_dir_all(root.join("_bmad")).unwrap();
        std::fs::write(root.join("_bmad").join("bmad.lock.toml"), b"x").unwrap();
        assert_eq!(classer_prevol(&root), Prevol::Occupe);
        std::fs::remove_dir_all(&root).ok();

        // Cas A — `.agents/skills/` présent (sans verrou).
        let root = rep_temporaire("prevol-a-skills");
        std::fs::create_dir_all(root.join(".agents").join("skills")).unwrap();
        assert_eq!(classer_prevol(&root), Prevol::Occupe);
        std::fs::remove_dir_all(&root).ok();

        // Cas B — contenu utilisateur, aucun payload.
        let root = rep_temporaire("prevol-b");
        std::fs::write(root.join("notes.txt"), b"x").unwrap();
        assert_eq!(classer_prevol(&root), Prevol::Confirmation { payloads: vec![] });

        // Cas B — payloads résiduels nommés (`.agents/` nu + `_bmad/` sans verrou : pas un projet).
        let root = rep_temporaire("prevol-b-payloads");
        std::fs::create_dir_all(root.join(".agents")).unwrap();
        std::fs::create_dir_all(root.join("_bmad")).unwrap();
        assert_eq!(
            classer_prevol(&root),
            Prevol::Confirmation { payloads: vec![".agents/".to_owned(), "_bmad/".to_owned()] }
        );

        // Cas C — vide ; staging résiduel app SEUL → toujours vide.
        let root = rep_temporaire("prevol-c");
        assert_eq!(classer_prevol(&root), Prevol::Vide);
        std::fs::create_dir_all(root.join(NOM_STAGING)).unwrap();
        std::fs::write(root.join(NOM_STAGING).join("archive.tar.gz"), b"x").unwrap();
        assert_eq!(classer_prevol(&root), Prevol::Vide, "staging résiduel exclu du contenu");
        std::fs::remove_dir_all(&root).ok();
    }

    // --- Bout en bout : installation complète (source injectée, vrai filesystem) ------------------------------

    #[test]
    fn installation_complete_arbre_posu_et_verrou() {
        let root = rep_temporaire("install-ok");
        let source = SourceFactice::neuf(archive_factice_complet());
        let verrou = installer(&root, &source, OptionsInstallation::default(), &mut hook_neutre).expect("installation");

        // E15-REQ-02 — LU DU DISQUE (INV-3) : skills aplattis avec SKILL.md.
        assert!(root.join(".agents").join("skills").join("bmad").join("SKILL.md").is_file());
        assert!(root.join(".agents").join("skills").join("bmad-agent-dev").join("SKILL.md").is_file());
        // Copie intégrale du skill : le script hors runtime vit dans la copie du skill — et
        // avec SON CONTENU (un flux tar ne se relit pas ; un double-lire posait un fichier vide).
        let setup = std::fs::read_to_string(root.join(".agents").join("skills").join("bmad").join("scripts").join("setup.py")).expect("setup.py");
        assert_eq!(setup, "# setup amont", "copie du skill avec contenu réel");
        // `_bmad/scripts/` = exactement les 11 SHARED_SCRIPTS.
        let lu = std::fs::read_dir(root.join("_bmad").join("scripts")).expect("_bmad/scripts");
        let mut noms: Vec<String> = lu.filter_map(|e| e.ok()).map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        noms.sort();
        let mut attendu: Vec<String> = SHARED_SCRIPTS.iter().map(|s| (*s).to_owned()).collect();
        attendu.sort();
        assert_eq!(noms, attendu, "11 SHARED_SCRIPTS exactement");
        // Scripts de module sous `_bmad/<code>/scripts/`.
        assert!(root.join("_bmad").join("method").join("scripts").join("tickets.py").is_file());
        assert!(root.join("_bmad").join("method").join("scripts").join("frontmatter.py").is_file());
        // Config : `{directory_name}` substitué, `{project-root}` intact.
        let config = std::fs::read_to_string(root.join("_bmad").join("config.toml")).expect("config");
        let nom_root = root.file_name().unwrap().to_string_lossy().into_owned();
        assert!(config.contains(&format!("project_name = \"{nom_root}\"")), "{{directory_name}} substitué : {config}");
        assert!(config.contains("{project-root}"), "{{project-root}} intact");
        // Verrou : version + date + commit + sha256 (AD-32).
        let lock = std::fs::read_to_string(root.join("_bmad").join("bmad.lock.toml")).expect("verrou");
        assert!(lock.contains("v9.9.9-factice") && lock.contains("cafe1234") && lock.contains(&verrou.sha256));
        assert!(verrou.date.contains('T') && (verrou.date.contains('+') || verrou.date.contains('-')));
        // Hors payload : jamais posé (AD-30).
        assert!(!root.join("docs").exists());
        // Staging purgé.
        assert!(!root.join(NOM_STAGING).exists(), "staging purgé après succès");
        // E15-REQ-02 AC — le scan catalogue du root rend le projet VIVANT sans manipulation.
        let scan = bmad_core::skill::scan_skills_dir(root.join(".agents").join("skills")).expect("scan");
        assert!(scan.iter().any(|e| e.result.is_ok()), "catalogue vivant après pose");
        std::fs::remove_dir_all(&root).ok();
    }

    /// RÉGRESSION (revue visuelle 2026-12-27) — le tarball GitHub réel (v7.3.0) porte l'entrée
    /// DOSSIER RACINE en première position ; les fixtures fichiers-seules ne la portaient pas
    /// et masquaient un bug : après privation du préfixe, `rel` est vide → refus à tort
    /// « Archive invalide (entrée dangereuse) ». Fix : entrée vide = SAUT (les dossiers sont
    /// recréés par les joins des fichiers), JAMAIS un refus.
    #[test]
    fn entree_dossier_racine_sautee_non_refusee() {
        let root = rep_temporaire("install-racine");
        let source = SourceFactice::neuf(archive_factice_avec_entree_racine());
        let verrou = installer(&root, &source, OptionsInstallation::default(), &mut hook_neutre)
            .expect("installation — l'entrée racine vide ne doit pas être refusée");
        // L'arbre complet est bien posé malgré l'entrée racine.
        assert!(root.join(".agents").join("skills").join("bmad").join("SKILL.md").is_file());
        assert!(root.join(".agents").join("skills").join("bmad-agent-dev").join("SKILL.md").is_file());
        assert!(root.join("_bmad").join("config.toml").is_file());
        assert!(root.join("_bmad").join("bmad.lock.toml").is_file());
        let lock = std::fs::read_to_string(root.join("_bmad").join("bmad.lock.toml")).expect("verrou");
        assert!(lock.contains("v9.9.9-factice"), "verrou présent et lisible : {lock}");
        assert!(verrou.version.contains("v9.9.9-factice"));
        // Staging purgé après succès.
        assert!(!root.join(NOM_STAGING).exists(), "staging purgé après succès");
        std::fs::remove_dir_all(&root).ok();
    }

    /// Revue 2026-12-27 — un dossier UTILISATEUR nommé `.bmad-telechargement` SANS marque app
    /// (`pose/`/`archive.tar.gz`) est du CONTENU (cas B), jamais purgé, jamais recyclé (échec
    /// typé, zéro écriture dans les chemins finaux) ; le résidu marqué, lui, reste exclu.
    #[test]
    fn dossier_utilisateur_nom_staging_cas_b_non_purge() {
        let root = rep_temporaire("staging-utilisateur");
        std::fs::create_dir_all(root.join(NOM_STAGING).join("mes-notes")).unwrap();
        std::fs::write(root.join(NOM_STAGING).join("mes-notes").join("a.txt"), b"x").unwrap();
        assert!(
            matches!(classer_prevol(&root), Prevol::Confirmation { .. }),
            "dossier utilisateur au nom du staging = contenu (cas B)"
        );
        purger_staging(&root);
        assert!(root.join(NOM_STAGING).join("mes-notes").join("a.txt").is_file(), "jamais purgé");
        // L'install refuse sans recycler : échec typé, donnée intacte, zéro écriture finale.
        let source = SourceFactice::neuf(archive_factice_complet());
        let err = installer(&root, &source, OptionsInstallation::default(), &mut hook_neutre).unwrap_err();
        assert!(matches!(err, ErreurInstallation::Disque { .. }), "échec typé : {err:?}");
        assert!(root.join(NOM_STAGING).join("mes-notes").join("a.txt").is_file(), "donnée intacte");
        assert!(!root.join(".agents").exists() && !root.join("_bmad").exists(), "zéro écriture finale");
        std::fs::remove_dir_all(&root).ok();
    }

    /// AD-27 (revue 2026-12-27) — plafond de décompression franchi d'un octet → ArchiveInvalide
    /// (JAMAIS une troncature silencieuse) ; la borne exacte passe avec le contenu INTÉGRAL.
    #[test]
    fn borne_decompression_un_octet_au_dessus_refusee() {
        let mut brut = Vec::new();
        {
            let mut builder = tar::Builder::new(&mut brut);
            let mut entete = tar::Header::new_gnu();
            entete.set_size(6);
            entete.set_mode(0o644);
            entete.set_cksum();
            builder.append_data(&mut entete, "f.txt", &mut std::io::Cursor::new(b"123456")).expect("entrée");
            builder.finish().expect("tar");
        }
        let mut archive = tar::Archive::new(&brut[..]);
        let mut entree = archive.entries().unwrap().next().unwrap().unwrap();
        let mut total = PLAFOND_DECOMPRESSE_OCTETS - 5; // reste = 5, entrée 6 octets.
        let mut dest = Vec::new();
        let err = lire_entree_bornee(&mut entree, &mut dest, &mut total).unwrap_err();
        assert!(matches!(err, ErreurInstallation::ArchiveInvalide { .. }), "refus, pas troncature : {err:?}");
        // Borne exacte : contenu intégral, aucune troncature.
        let mut archive2 = tar::Archive::new(&brut[..]);
        let mut entree2 = archive2.entries().unwrap().next().unwrap().unwrap();
        let mut total2 = PLAFOND_DECOMPRESSE_OCTETS - 6; // reste = 6 = exact.
        let mut dest2 = Vec::new();
        lire_entree_bornee(&mut entree2, &mut dest2, &mut total2).expect("borne exacte acceptée");
        assert_eq!(dest2, b"123456", "aucune troncature sous le plafond");
    }

    /// AD-27 (revue 2026-12-27) — plus de PLAFOND_ENTREES entrées → ArchiveInvalide.
    #[test]
    fn plafond_entrees_depasse_refuse() {
        let mut brut = Vec::new();
        {
            let mut builder = tar::Builder::new(&mut brut);
            for i in 0..=PLAFOND_ENTREES {
                let mut entete = tar::Header::new_gnu();
                entete.set_size(0);
                entete.set_mode(0o644);
                entete.set_cksum();
                builder
                    .append_data(&mut entete, format!("racine-factice/f{i:05}"), &mut std::io::empty())
                    .expect("entrée");
            }
            builder.finish().expect("tar");
        }
        let archive = gzipper(&brut);
        let root = rep_temporaire("plafond-entrees");
        let source = SourceFactice::neuf(archive);
        let err = installer(&root, &source, OptionsInstallation::default(), &mut hook_neutre).unwrap_err();
        assert!(matches!(err, ErreurInstallation::ArchiveInvalide { .. }), "> {PLAFOND_ENTREES} entrées : {err:?}");
        std::fs::remove_dir_all(&root).ok();
    }

    /// Revue 2026-12-27 — trou #3 : un symlink HORS payload (le `docs-site/…` du tarball réel)
    /// est sauté AVANT le refus de type ; l'installation complète réussit.
    #[test]
    fn symlink_hors_payload_saute_installation_ok() {
        let mut brut = Vec::new();
        {
            let mut builder = tar::Builder::new(&mut brut);
            for (nom, contenu) in entrees_factice() {
                let mut entete = tar::Header::new_gnu();
                entete.set_size(contenu.len() as u64);
                entete.set_mode(0o644);
                entete.set_cksum();
                builder
                    .append_data(&mut entete, nom.as_ref(), &mut std::io::Cursor::new(contenu))
                    .expect("entrée");
            }
            let mut entete = tar::Header::new_gnu();
            entete.set_entry_type(tar::EntryType::Symlink);
            entete.set_mode(0o777);
            entete.set_size(0);
            entete.set_link_name("../../../docs").expect("nom de lien");
            entete.set_cksum();
            builder
                .append_data(&mut entete, "bmad-factice-deadbeef/docs-site/src/content/docs", &mut std::io::empty())
                .expect("symlink");
            builder.finish().expect("tar");
        }
        let archive = gzipper(&brut);
        let root = rep_temporaire("install-symlink-hors");
        let source = SourceFactice::neuf(archive);
        installer(&root, &source, OptionsInstallation::default(), &mut hook_neutre)
            .expect("symlink hors payload sauté, pas refusé");
        assert!(root.join(".agents").join("skills").join("bmad").join("SKILL.md").is_file());
        std::fs::remove_dir_all(&root).ok();
    }

    /// Revue 2026-12-27 — trou #3 (autre côté) : un symlink DANS le payload reste refusé
    /// ArchiveInvalide (AD-29 intact pour tout ce qui serait posé), zéro écriture finale.
    #[test]
    fn symlink_dans_payload_refusee() {
        let mut brut = Vec::new();
        {
            let mut builder = tar::Builder::new(&mut brut);
            let mut entete = tar::Header::new_gnu();
            entete.set_entry_type(tar::EntryType::Symlink);
            entete.set_mode(0o777);
            entete.set_size(0);
            entete.set_link_name("../../../docs").expect("nom de lien");
            entete.set_cksum();
            builder
                .append_data(&mut entete, format!("bmad-factice-deadbeef/{ANCHOR_SKILL}"), &mut std::io::empty())
                .expect("symlink");
            builder.finish().expect("tar");
        }
        let archive = gzipper(&brut);
        let root = rep_temporaire("install-symlink-dans");
        let source = SourceFactice::neuf(archive);
        let err = installer(&root, &source, OptionsInstallation::default(), &mut hook_neutre).unwrap_err();
        assert!(matches!(err, ErreurInstallation::ArchiveInvalide { .. }), "symlink dans le payload refusé : {err:?}");
        assert!(!root.join(".agents").exists() && !root.join("_bmad").exists(), "zéro écriture finale");
        std::fs::remove_dir_all(&root).ok();
    }

    /// Revue 2026-12-27 — trou #4 : un `bmod.toml` de niveau SKILL (`[skill]`, sans `[bmod]`) à
    /// la profondeur d'un manifeste de module est ignoré silencieusement ; le module réel, lui,
    /// est bien posé.
    #[test]
    fn bmod_toml_niveau_skill_ignore_silencieusement() {
        let mut entrees = entrees_factice();
        entrees.push((
            "bmad-factice-deadbeef/skills/core-tools/bmad-advanced-elicitation/bmod.toml".into(),
            b"[skill]\nbmod = \"bmod-core-tools\"\nsource = \"github:bmad-code-org/BMAD-METHOD\"\n",
        ));
        let archive = construire_archive(&entrees);
        let root = rep_temporaire("install-bskill");
        let source = SourceFactice::neuf(archive);
        installer(&root, &source, OptionsInstallation::default(), &mut hook_neutre)
            .expect("bmod.toml de niveau skill ignoré");
        assert!(root.join("_bmad").join("method").is_dir(), "module réel posé");
        assert!(!root.join("_bmad").join("bmod-core-tools").exists(), "aucun module créé depuis une référence [skill]");
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn aucune_ecriture_finale_avant_commit() {
        let root = rep_temporaire("install-avant-commit");
        let source = SourceFactice::neuf(archive_factice_complet());
        // Hook à la vérification : le root ne porte AUCUNE cible finale (staging seul — AD-29).
        let mut vu_avant_commit = false;
        let mut hook = |etape: &str| -> Result<(), ErreurInstallation> {
            if etape == etapes::VERIFICATION {
                assert!(!root.join(".agents").exists(), ".agents absent avant commit");
                assert!(!root.join("_bmad").exists(), "_bmad absent avant commit");
                assert!(root.join(NOM_STAGING).join("pose").join(".agents").exists(), "payload staged dans le staging");
                vu_avant_commit = true;
            }
            Ok(())
        };
        installer(&root, &source, OptionsInstallation::default(), &mut hook).expect("installation");
        assert!(vu_avant_commit, "le hook de vérification a bien tourné");
        std::fs::remove_dir_all(&root).ok();
    }

    /// E15-REQ-02b — kill en pleine pose : hook avorte ENTRE chaque étape du commit ; à chaque
    /// point, chaque cible finale est ABSENTE ou COMPLÈTE ; garde RootErr tant que `.agents/`
    /// est absent ; staging purgé (retry = cycle complet).
    #[test]
    fn interruption_par_etape_cibles_absentes_ou_completes() {
        for etape_avort in [etapes::COMMIT_BMAD, etapes::COMMIT_AGENTS, etapes::VERROU] {
            let root = rep_temporaire(&format!("install-kill-{etape_avort}"));
            let source = SourceFactice::neuf(archive_factice_complet());
            let mut hook = |etape: &str| -> Result<(), ErreurInstallation> {
                if etape == etape_avort {
                    return Err(ErreurInstallation::Disque { cause: "interruption simulée".to_owned() });
                }
                Ok(())
            };
            let erreur = installer(&root, &source, OptionsInstallation::default(), &mut hook)
                .expect_err("le hook avorte");
            assert!(matches!(erreur, ErreurInstallation::Disque { .. }));

            // Chaque cible finale : absente ou complète.
            let skills_poses = root.join(".agents").join("skills").join("bmad").join("SKILL.md").is_file();
            let bmad_posé = root.join("_bmad").join("scripts").join("roster.py").is_file();
            let verrou_present = root.join("_bmad").join("bmad.lock.toml").is_file();
            match etape_avort {
                etapes::COMMIT_BMAD => {
                    // `_bmad/` renommé COMPLET, `.agents/` absent, verrou absent.
                    assert!(bmad_posé && !skills_poses && !verrou_present);
                    let scan = bmad_core::skill::scan_skills_dir(root.join(".agents").join("skills"));
                    assert!(scan.is_err(), "garde RootErr tant que .agents/ est absent (E02-REQ-05)");
                }
                etapes::COMMIT_AGENTS => {
                    // Arbre fonctionnel complet, verrou absent (fenêtre µs tolérée — AD-31).
                    assert!(skills_poses && bmad_posé && !verrou_present);
                }
                _ => {
                    // Verrou écrit mais hook avorté après : arbre + verrou complets.
                    assert!(skills_poses && bmad_posé && verrou_present);
                }
            }
            // Staging purgé à l'échec (AD-31 — le retry re-télécharge de toute façon).
            assert!(!root.join(NOM_STAGING).exists(), "staging purgé après interruption");
            std::fs::remove_dir_all(&root).ok();
        }
    }

    #[test]
    fn cas_a_refus_typé_compteur_source_zero() {
        let root = rep_temporaire("install-cas-a");
        std::fs::create_dir_all(root.join(".agents").join("skills")).unwrap();
        let source = SourceFactice::neuf(archive_factice_complet());
        let etat = source.etat();
        let erreur = installer(&root, &source, OptionsInstallation::default(), &mut hook_neutre)
            .expect_err("cas A : refus");
        assert!(matches!(erreur, ErreurInstallation::EmplacementOccupe { .. }));
        assert_eq!(etat.resolutions.load(Ordering::Relaxed), 0, "aucun téléchargement déclenché");
        assert_eq!(etat.telechargements.load(Ordering::Relaxed), 0);
        assert!(!root.join(".agents").join("skills").is_empty(), "projet existant intact");
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn cas_b_remplacement_des_payloads_au_commit() {
        let root = rep_temporaire("install-cas-b");
        // Payloads résiduels : un marqueur utilisateur prouve la SUPPRESSION puis la pose propre.
        std::fs::create_dir_all(root.join(".agents").join("vieux")).unwrap();
        std::fs::write(root.join(".agents").join("marqueur.txt"), b"x").unwrap();
        std::fs::create_dir_all(root.join("_bmad")).unwrap();
        std::fs::write(root.join("_bmad").join("marqueur.txt"), b"x").unwrap();
        let source = SourceFactice::neuf(archive_factice_complet());
        installer(
            &root,
            &source,
            OptionsInstallation { remplacer_payloads: true },
            &mut hook_neutre,
        ).expect("installation cas B");
        assert!(!root.join(".agents").join("marqueur.txt").exists(), "payload existant supprimé au commit");
        assert!(root.join(".agents").join("skills").join("bmad").join("SKILL.md").is_file(), "posé sur cible propre");
        assert!(!root.join("_bmad").join("marqueur.txt").exists());
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn toctou_projet_apparu_pendant_le_vol_refus() {
        let root = rep_temporaire("install-toctou");
        let source = SourceFactice::neuf(archive_factice_complet());
        source.marquer_projet_apparu(); // un vrai projet BMAD apparaît pendant le téléchargement.
        let erreur = installer(
            &root,
            &source,
            OptionsInstallation { remplacer_payloads: true },
            &mut hook_neutre,
        ).expect_err("re-prévol TOCTOU (AD-36 garde de dernier recours)");
        assert!(matches!(erreur, ErreurInstallation::EmplacementOccupe { .. }));
        // Le projet apparu est INTACT (jamais de vraie destruction — AD-36).
        assert!(root.join("_bmad").join("bmad.lock.toml").is_file());
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn archives_corrompues_typpees() {
        // Octets poubelle → ArchiveIncomplete.
        let root = rep_temporaire("corrompu-poubelle");
        let source = SourceFactice::neuf(b"pas-du-gzip".to_vec());
        assert!(matches!(
            installer(&root, &source, OptionsInstallation::default(), &mut hook_neutre),
            Err(ErreurInstallation::ArchiveIncomplete)
        ));
        std::fs::remove_dir_all(&root).ok();

        // Gzip tronqué (archive complète amputée) → ArchiveIncomplete (CRC/flux KO).
        let complete = archive_factice_complet();
        let root = rep_temporaire("corrompu-tronque");
        let tronquee = complete[..complete.len() / 2].to_vec();
        let source = SourceFactice::neuf(tronquee);
        assert!(matches!(
            installer(&root, &source, OptionsInstallation::default(), &mut hook_neutre),
            Err(ErreurInstallation::ArchiveIncomplete)
        ));
        std::fs::remove_dir_all(&root).ok();

        // Tar valide mais anchor absent → PayloadIncomplet (détail nomme le fichier).
        let root = rep_temporaire("corrompu-anchor");
        let sans_anchor = construire_archive(&[
            ("bmad-x/skills/method/bmad-agent-dev/SKILL.md".into(), SKILL_VALIDE.as_bytes()),
            ("bmad-x/skills/method/bmod-method/bmod.toml".into(), MODULE_BMOD.as_bytes()),
            ("bmad-x/skills/method/bmod-method/scripts/tickets.py".into(), b"x"),
            ("bmad-x/skills/method/bmod-method/scripts/frontmatter.py".into(), b"x"),
        ]);
        let source = SourceFactice::neuf(sans_anchor);
        let erreur = installer(&root, &source, OptionsInstallation::default(), &mut hook_neutre)
            .expect_err("anchor absent");
        match erreur {
            ErreurInstallation::PayloadIncomplet { detail } => assert!(detail.contains("SKILL.md"), "{detail}"),
            autre => panic!("PayloadIncomplet attendu, reçu : {autre:?}"),
        }
        // Zéro écriture finale + staging purgé.
        assert!(!root.join(".agents").exists() && !root.join(NOM_STAGING).exists());
        std::fs::remove_dir_all(&root).ok();

        // Entrée dangereuse `../evil` → ArchiveInvalide. Le writer `tar` REFUSE les chemins `..`
        // par construction — l'entrée est donc fabriquée au niveau des octets (entête tar brut),
        // exactement ce qu'un tarball malveillant porterait.
        let root = rep_temporaire("corrompu-dangereuse");
        let normale = construire_archive(&[(
            "bmad-x/skills/core-tools/bmad/SKILL.md".into(),
            SKILL_VALIDE.as_bytes(),
        )]);
        // Reconstruction : décompresser la normale, remplacer sa fin de tar (1024 octets nuls)
        // par une entrée `../evil` + sa fin de tar, re-gziper.
        let brut = decomprimer_gzip(&normale);
        let fin = brut.len() - 1024;
        let mut nouveau_brut = brut[..fin].to_vec();
        nouveau_brut.extend_from_slice(&bloc_tar_nom_brut("../evil", b"x"));
        nouveau_brut.extend_from_slice(&vec![0u8; 1024]);
        let source = SourceFactice::neuf(gzipper(&nouveau_brut));
        let erreur = installer(&root, &source, OptionsInstallation::default(), &mut hook_neutre)
            .expect_err("entrée `..` refusée");
        assert!(matches!(erreur, ErreurInstallation::ArchiveInvalide { .. }), "reçu : {erreur:?}");
        std::fs::remove_dir_all(&root).ok();
    }

    /// E15 S2 (REQ-05 — domaine réseau, ajouté en S2 ; le domaine archive est déjà piné par
    /// `archives_corrompues_typpees`) — réseau coupé sur l'API OU sur le tarball : `Reseau` typé
    /// (ligne française « Réseau : … », REQ-14), zéro écriture dans les chemins finaux, staging
    /// purgé (le retry re-télécharge de toute façon — AD-31).
    #[test]
    fn reseau_coupe_api_ou_tarball_typed_zero_ecriture() {
        // API coupée : le premier `resoudre` échoue → cycle interrompu avant téléchargement.
        let root = rep_temporaire("reseau-api-coupee");
        let source = SourceFactice::neuf(archive_factice_complet());
        source.etat().echecs_resolution.store(1, Ordering::Relaxed);
        let erreur = installer(&root, &source, OptionsInstallation::default(), &mut hook_neutre)
            .expect_err("réseau coupé sur l'API");
        assert!(matches!(erreur, ErreurInstallation::Reseau { .. }), "reçu : {erreur:?}");
        assert!(erreur.message().starts_with("Réseau"), "ligne REQ-14 française : {}", erreur.message());
        assert!(!root.join(".agents").exists() && !root.join("_bmad").exists(), "zéro écriture finale");
        assert!(!root.join(NOM_STAGING).exists(), "staging purgé à l'échec");
        assert_eq!(source.etat().telechargements.load(Ordering::Relaxed), 0, "jamais de téléchargement sans release");
        std::fs::remove_dir_all(&root).ok();

        // Tarball coupé : `resoudre` OK, `telecharger` échoue → idem.
        let root = rep_temporaire("reseau-tarball-coupe");
        let source = SourceFactice::neuf(archive_factice_complet());
        source.etat().echecs_telechargement.store(1, Ordering::Relaxed);
        let erreur = installer(&root, &source, OptionsInstallation::default(), &mut hook_neutre)
            .expect_err("réseau coupé sur le tarball");
        assert!(matches!(erreur, ErreurInstallation::Reseau { .. }), "reçu : {erreur:?}");
        assert!(erreur.message().starts_with("Réseau"));
        assert!(!root.join(".agents").exists() && !root.join("_bmad").exists(), "zéro écriture finale");
        assert!(!root.join(NOM_STAGING).exists(), "staging purgé à l'échec");
        std::fs::remove_dir_all(&root).ok();
    }

    /// E15 S2 (REQ-05b au niveau module) — relance = cycle COMPLET, jamais de reprise partielle :
    /// réseau rétabli, MÊME état partagé (`Arc`) → la deuxième tentative réussit ET les compteurs
    /// comptent à travers les deux tentatives (résolution + téléchargement rejoués).
    #[test]
    fn reseau_retabli_relance_cycle_complet_compteurs_partages() {
        let root = rep_temporaire("reseau-relance");
        let source = SourceFactice::neuf(archive_factice_complet());
        let etat = source.etat();
        etat.echecs_telechargement.store(1, Ordering::Relaxed);
        let erreur = installer(&root, &source, OptionsInstallation::default(), &mut hook_neutre)
            .expect_err("première tentative coupée sur le tarball");
        assert!(matches!(erreur, ErreurInstallation::Reseau { .. }));
        // Réseau rétabli : la relance rejoue le cycle COMPLET avec le même état partagé.
        installer(&root, &source, OptionsInstallation::default(), &mut hook_neutre)
            .expect("deuxième tentative : succès");
        assert_eq!(etat.resolutions.load(Ordering::Relaxed), 2, "cycle complet rejoué — pas de reprise partielle");
        assert_eq!(etat.telechargements.load(Ordering::Relaxed), 2, "tarball re-téléchargé intégralement");
        // Succès final : arbre + verrou posés (INV-3 : lus du disque).
        assert!(root.join(".agents").join("skills").join("bmad").join("SKILL.md").is_file());
        assert!(root.join("_bmad").join("bmad.lock.toml").is_file());
        assert!(!root.join(NOM_STAGING).exists(), "staging purgé après succès");
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn wordings_erreurs_une_ligne_francaise_par_code() {
        // Taxonomie citable (idiome arch-epic) — chaque code porte sa ligne.
        assert!(ErreurInstallation::Reseau { cause: "HTTP 403".into() }.message().contains("HTTP 403"));
        assert!(ErreurInstallation::ArchiveIncomplete.message().contains("corrompue"));
        assert!(ErreurInstallation::EmplacementOccupe { chemin: "/x".into() }.message().contains("Ouvrir ce dossier"));
        assert!(ErreurInstallation::Disque { cause: "ENOSPC".into() }.message().contains("ENOSPC"));
    }
}