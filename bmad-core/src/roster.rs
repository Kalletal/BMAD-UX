//! Roster P3 du sélecteur d'agent (E06-REQ-01, option A validée Gilles 2026-12-21 — memo
//! Winston `winston-proposition-roster-p3.md`) : les membres à `skill` des `roster.toml` des
//! modules installés, lus en direct du disque (INV-3), filtrés par « le répertoire du skill
//! existe » (même règle qu'`installed` dans `_bmad/scripts/roster.py`, sémantique de référence).
//!
//! Sous-ensemble TOML maison (discipline `ticket_tree`, zéro dep de parsing) : paires
//! `cle = "valeur"` entre quotes doubles avec escapes minimaux `\"` et `\\` dans les blocs
//! `[[members]]` ; tout le reste des fichiers roster (en-têtes de commentaires, `[[groups]]`
//! et leurs tableaux multi-lignes, clés non consommées) est ignoré proprement. Un module
//! corrompu est ÉCARTÉ ISOLÉMENT (esprit EDGE_CORRUPT : les autres restent listés — la
//! boucle ne s'interrompt jamais), consigné dans [`RosterScan::modules_ecartes`].
//!
//! Hue avatar : hash FNV-1a déterministe du `code` membre → teinte [0,360) (memo Winston pt 3,
//! confirmé au build) — couleur-data persistante comme les couleurs de données DESIGN.md, pas
//! un nouveau token UI ; reproductible d'une session à l'autre.

use std::fmt;
use std::fs;
use std::path::Path;

/// Un membre à `skill` d'un `roster.toml` installé — ce que le sélecteur affiche et ce que le
/// chat consomme (system prompt = SKILL.md du `skill`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Membre {
    /// Identifiant du membre (`code = "…"`) — aussi graine de la hue avatar.
    pub code: String,
    /// Nom affiché (`name`, défaut : le code — règle roster.py `entry.setdefault("name", code)`).
    pub name: String,
    /// Rôle en caption (`title`) ; vide si absent.
    pub title: String,
    /// Slug du skill de l'agent (jamais vide ici : les invités sans `skill` sont exclus).
    pub skill: String,
    /// Dossier du module dont le `roster.toml` porte le membre (nom du répertoire).
    pub module: String,
    /// Le module porte un `bmod.toml` à côté du `roster.toml` — c'est un module INSTALLÉ
    /// (sémantique roster.py : le roster vit dans le dossier du module record). Un module sans
    /// `bmod.toml` (cast custom, roster jeté) n'est pas « installé » : ses membres rejoignent
    /// la table par l'invitation, jamais au semis du boot (décision Gilles 2026-12-28).
    pub module_installe: bool,
}

/// Erreur typée de parsing d'un `roster.toml` — portée par module dans [`RosterScan`], jamais
/// propagée en échec global du scan.
#[derive(Debug)]
pub struct RosterError {
    pub chemin: String,
    pub cause: String,
}

impl fmt::Display for RosterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} : {}", self.chemin, self.cause)
    }
}

/// Résultat du scan du roster P3 : les membres retenus + les modules écartés isolément
/// (roster corrompu ou illisible — consignés, jamais avalés en silence).
#[derive(Debug, Default, PartialEq)]
pub struct RosterScan {
    pub membres: Vec<Membre>,
    /// Noms de dossiers de modules dont le `roster.toml` est corrompu/illisible.
    pub modules_ecartes: Vec<String>,
}

/// Parse un `roster.toml` au sous-ensemble contractuel : rend les membres À `skill` dans
/// l'ordre du fichier (les invités sans `skill` sont exclus — règle roster.py : un invité
/// n'est jamais dans la room par défaut). Erreur typée sur structure réellement invalide.
pub fn parser_roster(brut: &str, module: &str, installe: bool) -> Result<Vec<Membre>, RosterError> {
    let mut membres = Vec::new();
    let mut dans_members = false;
    let mut courant: Option<MembreBrut> = None;

    for (index, ligne_brute) in brut.lines().enumerate() {
        let ligne = ligne_brute.trim();
        let numero = index + 1;

        if ligne.starts_with("[[") {
            // Nouvelle table : le membre en cours (s'il y en a un) se clôture d'abord.
            if let Some(m) = courant.take() {
                if let Some(retenu) = finaliser(m, module, installe)? {
                    membres.push(retenu);
                }
            }
            dans_members = ligne == "[[members]]";
            continue;
        }
        if !dans_members || ligne.is_empty() || ligne.starts_with('#') {
            continue; // groupes, commentaires, vides : hors contrat members.
        }

        let Some((cle, valeur)) = ligne.split_once('=') else {
            return Err(RosterError {
                chemin: String::new(),
                cause: format!("ligne {numero} : pas une paire `cle = valeur`"),
            });
        };
        let cle = cle.trim();
        let valeur = valeur.trim();

        // Tableaux et structures non consommées (ex. `members = [` des groupes) : ignorés.
        if valeur.starts_with('[') || valeur.starts_with('{') {
            continue;
        }
        let texte = resoudre_chaine(valeur)
            .ok_or_else(|| RosterError { chemin: String::new(), cause: format!("ligne {numero} : valeur non-chaîne hors contrat") })?;

        match cle {
            "code" => {
                if let Some(m) = courant.take() {
                    if let Some(retenu) = finaliser(m, module, installe)? {
                        membres.push(retenu);
                    }
                }
                courant = Some(MembreBrut { code: texte, name: None, title: None, skill: None });
            }
            "name" => {
                champ(&mut courant, numero, "name")?.name = Some(texte);
            }
            "title" => {
                champ(&mut courant, numero, "title")?.title = Some(texte);
            }
            "skill" => {
                champ(&mut courant, numero, "skill")?.skill = Some(texte);
            }
            // intro, persona, icon… : clés non consommées du contrat sélecteur — ignorées.
            _ => {}
        }
    }
    if let Some(m) = courant {
        if let Some(retenu) = finaliser(m, module, installe)? {
            membres.push(retenu);
        }
    }
    Ok(membres)
}

/// Accès au membre en cours avec erreur typée si un champ arrive hors d'un bloc `[[members]]`
/// avec `code` (structure réellement invalide — jamais de silence).
fn champ<'a>(
    courant: &'a mut Option<MembreBrut>,
    numero: usize,
    cle: &str,
) -> Result<&'a mut MembreBrut, RosterError> {
    match courant {
        Some(m) => Ok(m),
        None => Err(RosterError {
            chemin: String::new(),
            cause: format!("ligne {numero} : champ `{cle}` hors d'un bloc [[members]] avec `code`"),
        }),
    }
}

#[derive(Default)]
struct MembreBrut {
    code: String,
    name: Option<String>,
    title: Option<String>,
    skill: Option<String>,
}

/// Clôture un membre brut : `code` requis non vide ; `skill` absent/vide = invité — EXCLU du
/// roster P3 silencieusement (règle roster.py : l'invité n'est jamais dans la room par défaut),
/// d'où le `Option` ; `name` par défaut le code.
fn finaliser(m: MembreBrut, module: &str, installe: bool) -> Result<Option<Membre>, RosterError> {
    if m.code.is_empty() {
        return Err(RosterError { chemin: String::new(), cause: "membre sans `code`".to_owned() });
    }
    let Some(skill) = m.skill.filter(|s| !s.is_empty()) else {
        return Ok(None); // invité : hors roster P3.
    };
    Ok(Some(Membre {
        code: m.code.clone(),
        name: m.name.filter(|s| !s.is_empty()).unwrap_or_else(|| m.code.clone()),
        title: m.title.unwrap_or_default(),
        skill,
        module: module.to_owned(),
        module_installe: installe,
    }))
}

/// Valeur entre quotes doubles au sous-ensemble contractuel : escapes minimaux `\"` et `\\`.
/// Toute autre forme (nombre, booléen, quote simple, non clôturé) → `None` (hors contrat).
fn resoudre_chaine(valeur: &str) -> Option<String> {
    let v = valeur.strip_prefix('"')?;
    let mut out = String::new();
    let mut it = v.chars();
    loop {
        let c = it.next()?;
        match c {
            '"' => return Some(out), // quote fermante : dernier caractère consommé.
            '\\' => {
                let esc = it.next()?;
                match esc {
                    '"' => out.push('"'),
                    '\\' => out.push('\\'),
                    _ => return None, // escape hors contrat : plutôt une erreur que du silence.
                }
            }
            _ => out.push(c),
        }
    }
}

/// Hue avatar déterministe [0,360) : FNV-1a 32 bits du `code` (memo Winston pt 3 — source
/// unique reproductible d'une session à l'autre ; couleur-data, pas un token UI).
pub fn hue_avatar(code: &str) -> u16 {
    let mut hash: u32 = 2_166_136_261; // offset basis FNV-1a 32 bits.
    for octet in code.as_bytes() {
        hash ^= *octet as u32;
        hash = hash.wrapping_mul(16_777_619); // prime FNV-1a.
    }
    (hash % 360) as u16
}

/// Scanne `.agents/skills/*/roster.toml` au PREMIER niveau (idiome `scan_skills_dir`) et rend
/// les membres à `skill` dont le répertoire du skill EXISTE sur disque (filtre `installed` de
/// roster.py). Isolation par module : un `roster.toml` corrompu ou illisible écarte SON module
/// (`modules_ecartes`), les autres restent listés. Ordre déterministe : dossiers triés.
pub fn scanner_roster(skills_dir: &Path) -> RosterScan {
    let mut scan = RosterScan::default();
    let entrees = match fs::read_dir(skills_dir) {
        Ok(e) => e,
        Err(_) => return scan, // dossier absent/illisible : roster vide honnête, jamais de panique.
    };
    let mut dossiers: Vec<std::ffi::OsString> = Vec::new();
    for entree in entrees.flatten() {
        let est_dossier = entree.file_type().map(|t| t.is_dir()).unwrap_or(false);
        if !est_dossier {
            continue;
        }
        if entree.path().join("roster.toml").is_file() {
            dossiers.push(entree.file_name());
        }
    }
    dossiers.sort();
    for nom in dossiers {
        let chemin = skills_dir.join(&nom).join("roster.toml");
        let brut = match fs::read_to_string(&chemin) {
            Ok(b) => b,
            Err(_) => {
                scan.modules_ecartes.push(nom.to_string_lossy().into_owned());
                continue;
            }
        };
        // Module INSTALLÉ ⇔ `bmod.toml` à côté du `roster.toml` (sémantique roster.py) —
        // les membres d'un module sans record attendent dans le pool d'invitation (semis).
        let installe = chemin.parent().is_some_and(|d| d.join("bmod.toml").is_file());
        match parser_roster(&brut, &nom.to_string_lossy(), installe) {
            Ok(membres) => {
                for m in membres {
                    // Filtre installed : le répertoire du skill doit exister sur disque.
                    if skills_dir.join(&m.skill).is_dir() {
                        scan.membres.push(m);
                    }
                }
            }
            Err(_) => scan.modules_ecartes.push(nom.to_string_lossy().into_owned()),
        }
    }
    scan
}

// --- Tests : fixtures roster, zéro réseau -----------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    /// Fixture calquée sur le vrai `bmod-method/roster.toml` : membres à skill + un groupe
    /// multi-lignes + invités sans skill (exclus) + clés non consommées (ignorées).
    const ROSTER_FIXTURE: &str = r#"# commentaire
[[members]]
code = "bmad-agent-analyst"
skill = "bmad-agent-analyst"
name = "Mary"
icon = "x"
title = "Business Analyst"
intro = "longue intro ignorée"
persona = "idem"

[[members]]
code = "invite-sans-skill"
name = "Invité"

[[groups]]
id = "product-team"
name = "The Product Team"
members = [
  "bmad-agent-analyst",
]
memory = true
"#;

    #[test]
    fn parse_membres_a_skill_seuls() {
        let membres = parser_roster(ROSTER_FIXTURE, "bmod-method", true).unwrap();
        assert_eq!(
            membres,
            vec![Membre {
                code: "bmad-agent-analyst".to_owned(),
                name: "Mary".to_owned(),
                title: "Business Analyst".to_owned(),
                skill: "bmad-agent-analyst".to_owned(),
                module: "bmod-method".to_owned(),
                module_installe: true,
            }]
        );
    }

    /// Module sans `bmod.toml` (cast custom) : les membres portent `module_installe = false`
    /// — ils rejoindront la table par l'invitation, jamais au semis (décision Gilles 2026-12-28).
    #[test]
    fn parse_module_non_installe_flag() {
        let membres = parser_roster(
            "[[members]]\ncode = \"quinn\"\nskill = \"quinn\"\n",
            "bmod-cast-gilles",
            false,
        )
        .unwrap();
        assert_eq!(membres.len(), 1);
        assert_eq!(membres[0].module, "bmod-cast-gilles");
        assert!(!membres[0].module_installe, "sans bmod.toml ⇒ non installé");
    }

    #[test]
    fn name_par_defaut_le_code() {
        let brut = "[[members]]\ncode = \"solo\"\nskill = \"skill-solo\"\n";
        let membres = parser_roster(brut, "mod-test", true).unwrap();
        assert_eq!(membres[0].name, "solo");
        assert_eq!(membres[0].title, "");
    }

    /// Roster corrompu → erreur typée (le scanner l'isolera ; le parseur refuse poliment).
    #[test]
    fn corrompu_erreur_typed() {
        assert!(parser_roster("[[members]]\ncode = 42\n", "m", true).is_err(), "valeur non-chaîne hors contrat");
        assert!(parser_roster("ligne sans structure = bizarre !\n", "m", true).is_ok(), "hors [[members]] : ignoré proprement");
        assert!(parser_roster("[[members]]\nname = \"sans code\"\nskill = \"x\"\n", "m", true).is_err(), "champ hors bloc code");
    }

    /// Hue avatar : FNV-1a déterministe, toujours dans [0,360), stable d'une session à l'autre.
    #[test]
    fn hue_avatar_deterministe() {
        let h = hue_avatar("bmad-agent-architect");
        assert_eq!(h, hue_avatar("bmad-agent-architect"));
        assert!((0..360).contains(&h));
        // Valeurs figées FNV-1a (régression : la couleur-data ne doit jamais dériver).
        assert_eq!(hue_avatar("bmad-agent-analyst"), 354);
        assert_eq!(hue_avatar("bmad-agent-architect"), 299);
        assert_ne!(hue_avatar("bmad-agent-analyst"), hue_avatar("bmad-agent-pm"));
    }

    /// Scan sur disque réel : skills_dir fixture — module corrompu écarté isolément, invités
    /// et skills absents filtrés, ordre déterministe par dossier.
    #[test]
    fn scan_isolation_par_module() {
        let dir = std::env::temp_dir().join("bmad-core-roster-test").join(format!("{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        // Module A : deux membres, un avec skill présent, un avec skill absent + un invité.
        // Le skill « présent » vit AU MÊME niveau que le module (réel `.agents/skills/` : modules
        // et skills de l'écosystème partagent le répertoire).
        fs::create_dir_all(dir.join("module-a")).unwrap();
        fs::create_dir_all(dir.join("skill-present")).unwrap();
        fs::write(
            dir.join("module-a").join("roster.toml"),
            "[[members]]\ncode = \"a1\"\nskill = \"skill-present\"\nname = \"A1\"\n\
             [[members]]\ncode = \"a2\"\nskill = \"skill-absent\"\n\
             [[members]]\ncode = \"a3\"\nname = \"A3\"\n",
        )
        .unwrap();
        // Module B : roster corrompu — écarté isolément.
        fs::create_dir_all(dir.join("module-b")).unwrap();
        fs::write(dir.join("module-b").join("roster.toml"), "[[members]]\ncode = 42\n").unwrap();
        // Sans roster : ignoré.
        fs::create_dir_all(dir.join("module-c")).unwrap();

        let scan = scanner_roster(&dir);
        assert_eq!(scan.membres.len(), 1, "seul le membre à skill présent sur disque est retenu");
        assert_eq!(scan.membres[0].code, "a1");
        assert_eq!(scan.modules_ecartes, vec!["module-b".to_owned()]);

        let _ = fs::remove_dir_all(&dir);
    }
}