//! Parser typé du frontmatter SKILL.md — épinglé contre le format BMad Method v7.2.1
//! (`.agents/skills/bmod-method/bmod.toml`, `version = "7.2.1"`).
//!
//! Sous-ensemble YAML accepté, strictement celui observé sur le corpus v7.2.1 (31/31) :
//! - scalaire simple non quoté (`name: bmad-build`) — repris tel quel ;
//! - chaîne entre quotes simples avec escape `''` → `'` (`description: '... ''mot'' ...'`).
//!
//! Tout ce qui sort de ce contrat produit une [`ParseError`] typée plutôt qu'un silence :
//! scalaires repliés/multilignes (`>`, `|`, variantes `>-`, `|-`, `>+`, …), quotes doubles
//! (`"…"` — jamais vues sur le corpus v7.2.1, hors contrat donc refusées), ancres/alias
//! (`&`/`*`) ou collections inline (`{…}`/`[…]`) → [`ParseError::ScalaireHorsContrat`].
//! Un champ requis absent OU résolu vide donne la même variante typée [`ParseError::ChampVide`]
//! (le contrat v7.2.1 ne distingue pas les deux ; les deux sont refusés).

use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

/// Un skill installé sur disque : frontmatter résolu du `SKILL.md`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Skill {
    /// Nom résolu (champ frontmatter `name:`), jamais vide.
    pub name: String,
    /// Description résolue (champ frontmatter `description:`), quotes retirées et
    /// escapes `''` → `'` appliqués, jamais vide.
    pub description: String,
}

/// Erreur typée de lecture/parsing d'un artefact SKILL.md. Chaque cause a sa variante,
/// avec le contexte utile (ligne 1-indexée du fichier, clé concernée, chemin du fichier).
#[derive(Debug)]
pub enum ParseError {
    /// Le fichier n'a pas pu être lu (`read_skill`) — chemin et erreur IO d'origine portés.
    Io { path: PathBuf, source: std::io::Error },
    /// L'ouvreuse `---` de première ligne est absente (frontmatter introuvable).
    OuvreuseAbsente,
    /// Frontmatter ouvert mais jamais clôturé par une ligne `---`.
    FrontmatterNonCloture,
    /// Ligne du frontmatter hors contrat : ni vide, ni `cleave: valeur` au sous-ensemble v7.2.1.
    LigneMalformee { ligne: usize },
    /// Champ requis (`name` ou `description`) absent du frontmatter, ou résolu vide.
    ChampVide { champ: &'static str },
    /// Valeur hors contrat v7.2.1 (scalaire replié/multiligne `>`/`|`, quote double, ancre,
    /// alias, collection inline) — clé concernée portée pour diagnostic.
    ScalaireHorsContrat { cle: String },
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::Io { path, source } => write!(f, "lecture impossible de {} : {source}", path.display()),
            ParseError::OuvreuseAbsente => write!(f, "SKILL.md sans frontmatter ouvrant '---'"),
            ParseError::FrontmatterNonCloture => write!(f, "frontmatter non clôturé par une ligne '---'"),
            ParseError::LigneMalformee { ligne } => write!(f, "ligne {ligne} : hors contrat YAML v7.2.1 (attendu `cleave: valeur`)"),
            ParseError::ChampVide { champ } => write!(f, "champ frontmatter requis '{champ}' absent ou vide"),
            ParseError::ScalaireHorsContrat { cle } => {
                write!(f, "clé '{cle}' : scalaire hors contrat v7.2.1 (replié/multiligne `>`/`|`, quote double, ancre, alias ou collection inline)")
            }
        }
    }
}

impl std::error::Error for ParseError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ParseError::Io { source, .. } => Some(source),
            _ => None,
        }
    }
}

/// Lis un `SKILL.md` directement du disque (`std::fs`, INV-3 : le filesystem est la base de
/// données — aucun store interne) puis résout son frontmatter au contrat v7.2.1.
pub fn read_skill(path: impl AsRef<Path>) -> Result<Skill, ParseError> {
    let path = path.as_ref();
    let contenu = fs::read_to_string(path).map_err(|source| ParseError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    parse_skill(&contenu)
}

/// Parse un `SKILL.md` déjà lu en mémoire : ouvreuse + frontmatter v7.2.1 → [`Skill`] résolu.
/// Le corps markdown n'entre pas dans le contrat de ce slice (il appartient aux slices moteur).
pub fn parse_skill(contenu: &str) -> Result<Skill, ParseError> {
    let mut lignes = contenu.split('\n');

    // Ligne 1 : l'ouvreuse `---`, exactement (CRLF toléré ; pas de BOM dans le contrat v7.2.1).
    if lignes.next().map(enlever_cr) != Some("---") {
        return Err(ParseError::OuvreuseAbsente);
    }

    let mut name: Option<String> = None;
    let mut description: Option<String> = None;
    let mut cloture = false;

    for (index, brute) in lignes.enumerate() {
        let ligne = enlever_cr(brute);
        let numero_ligne = index + 2; // ligne 1 = l'ouvreuse.

        if ligne == "---" {
            cloture = true;
            break;
        }
        if ligne.trim().is_empty() {
            continue; // ligne blanche tolérée dans le bloc frontmatter.
        }

        let (cle, valeur) = separer_cleave(ligne).ok_or(ParseError::LigneMalformee { ligne: numero_ligne })?;
        let resolue = resoudre_valeur(valeur).map_err(|e| match e {
            ErreurValeur::Malformee => ParseError::LigneMalformee { ligne: numero_ligne },
            ErreurValeur::HorsContrat => ParseError::ScalaireHorsContrat { cle: cle.to_owned() },
        })?;

        match cle {
            "name" => name = Some(resolue),
            "description" => description = Some(resolue),
            _ => {} // autres clés du frontmatter : ignorées (v7.2.1 n'en a que deux).
        }
    }

    if !cloture {
        return Err(ParseError::FrontmatterNonCloture);
    }

    let name = name.filter(|s| !s.is_empty()).ok_or(ParseError::ChampVide { champ: "name" })?;
    let description = description.filter(|s| !s.is_empty()).ok_or(ParseError::ChampVide { champ: "description" })?;

    Ok(Skill { name, description })
}

/// Erreurs internes de résolution d'une valeur — mappées en [`ParseError`] par l'appelant,
/// qui seul connaît le numéro de ligne.
enum ErreurValeur {
    /// Quote simple non clôturée (ligne malformée).
    Malformee,
    /// Syntaxe hors contrat v7.2.1 (`>`/`|`, `"`, `&`, `*`, `{`, `[`).
    HorsContrat,
}

/// Sépare une ligne de frontmatter en `(clé, valeur brute)` au premier `:` ; la clé doit être
/// un mot simple (`[A-Za-z0-9_-]+`). Returns None si la ligne est hors contrat.
fn separer_cleave(ligne: &str) -> Option<(&str, &str)> {
    let (cle_brute, reste) = ligne.split_once(':')?;
    if cle_brute.is_empty() || !cle_brute.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') {
        return None;
    }
    Some((cle_brute.trim_end(), reste))
}

/// Résout la valeur d'un champ au sous-ensemble YAML v7.2.1 : scalaire simple tel quel, ou
/// quote simple avec escape `''` → `'` (quote fermante = dernier caractère de la valeur).
fn resoudre_valeur(valeur_brute: &str) -> Result<String, ErreurValeur> {
    let v = valeur_brute.trim();

    // Valeur vide : résolue en chaîne vide — le contrat la refuse au niveau du champ requis
    // (`ChampVide`), pas ici où l'on ne connaît pas encore la clé porteuse.
    if v.is_empty() {
        return Ok(String::new());
    }
    // Indicateurs YAML hors contrat : blocs repliés/littéraux (+ variantes), quotes doubles
    // (jamais vues sur le corpus v7.2.1 — refusées plutôt que résolues en silence), ancres/alias,
    // collections inline. Le premier caractère suffit pour les discriminer ici.
    if matches!(v.chars().next(), Some('>' | '|' | '"' | '&' | '*' | '{' | '[')) {
        return Err(ErreurValeur::HorsContrat);
    }

    if v.starts_with('\'') {
        // Quote simple : doit se clôturer sur le dernier caractère ; `''` interne est l'échappement.
        let fin = v.chars().count();
        if fin < 2 || !v.ends_with('\'') {
            return Err(ErreurValeur::Malformee);
        }
        let interior = &v[1..v.len() - 1]; // bornes ASCII sûres (les quotes sont des octets simples).
        return Ok(interior.replace("''", "'"));
    }

    Ok(v.to_owned())
}

fn enlever_cr(ligne: &str) -> &str {
    ligne.strip_suffix('\r').unwrap_or(ligne)
}

/// Une ligne du scan catalogue : exactement un [`Result`] par artefact lu du disque.
/// L'erreur éventuelle vit dans SON entrée — jamais elle n'interrompt le parcours des autres.
#[derive(Debug)]
pub struct EntryScan {
    /// Chemin du `SKILL.md` de l'artefact (contexte de diagnostic portés par [`ParseError`]).
    pub path: PathBuf,
    /// Résultat typé pour CE artefact seul : [`Skill`] résolu, ou la cause d'échec du fichier.
    pub result: Result<Skill, ParseError>,
}

/// Scanne un répertoire de skills au PREMIER NIVEAU uniquement et rend une entrée par skill,
/// triées par nom de dossier (ordre déterministe).
///
/// Contrat d'isolation : chaque artefact parse en `read_skill` et son [`Result`] vit dans SON
/// [`EntryScan`] — un frontmatter malformé ne fait PAS échouer le scan des autres fichiers.
/// Les entrées non-skill sont ignorées (fichiers, dossiers sans `SKILL.md`) : même convention
/// que le test disque réel — un scan récursif compterait les assets imbriqués comme des skills.
///
/// Le [`Result`] racine ne porte QUE les échecs IO du parcours du répertoire lui-même
/// (`ParseError::Io` — listage, métadonnées d'entrées) : c'est la seule cause d'échec global ;
/// toute erreur d'artefact reste dans les entrées. Un seul `SKILL.md` absent est un ignoré normal,
/// jamais un échec avalé en silence.
pub fn scan_skills_dir(dir: impl AsRef<Path>) -> Result<Vec<EntryScan>, ParseError> {
    let dir = dir.as_ref();
    let entrees = fs::read_dir(dir).map_err(|source| ParseError::Io {
        path: dir.to_path_buf(),
        source,
    })?;

    // D'abord les dossiers contenant un SKILL.md, triés par nom (déterminisme ; OsString,
    // aucune perte sur des noms non UTF-8).
    let mut skill_dirs: Vec<std::ffi::OsString> = Vec::new();
    for entree in entrees {
        let entree = match entree {
            Ok(e) => e,
            Err(source) => return Err(ParseError::Io { path: dir.to_path_buf(), source }),
        };
        // Échec de métadonnée d'une entrée = échec IO du parcours : remonté, jamais avalé
        // (sinon un skill sous EACCES disparaîtrait du catalogue sans signal).
        let est_dossier = match entree.file_type() {
            Ok(t) => t.is_dir(),
            Err(source) => return Err(ParseError::Io { path: dir.to_path_buf(), source }),
        };
        if !est_dossier {
            continue; // fichiers du répertoire : hors contrat skill.
        }
        let chemin_skill = entree.path().join("SKILL.md");
        match fs::metadata(&chemin_skill) {
            Ok(m) if m.is_file() => skill_dirs.push(entree.file_name()),
            // Absent OU pas un fichier : hors contrat skill — ignoré normalement.
            Err(source) if source.kind() == std::io::ErrorKind::NotFound => {}
            Ok(_) => {}
            Err(source) => return Err(ParseError::Io { path: dir.to_path_buf(), source }),
        }
    }
    skill_dirs.sort();

    let mut scan = Vec::with_capacity(skill_dirs.len());
    for nom in skill_dirs {
        let chemin_skill = dir.join(&nom).join("SKILL.md");
        // Isolation par artefact : le Result de CE fichier est porté, la boucle continue.
        let resultat = read_skill(&chemin_skill);
        scan.push(EntryScan { path: chemin_skill, result: resultat });
    }
    Ok(scan)
}
