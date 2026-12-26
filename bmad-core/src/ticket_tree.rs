//! Parser typé de l'arbre de tickets BMad — livraison E04-REQ-01 (story panneaux-vues S1).
//!
//! Lit les `tickets.toml` réels du repo (`[[initiative]]` / `[[epic]]` / `[[entry]]`) en lecture
//! directe du disque ([`std::fs`], INV-3 : le filesystem est la base de données, jamais de store
//! interne — chaque appel à [`load_ticket_tree`] repart du disque), et rend un modèle typé
//! [`TicketTree`] avec les états dérivés façon `_bmad/method/scripts/tickets.py` (table `STATE_OF`).
//!
//! Sous-ensemble TOML accepté, strictement celui observé sur les tickets.toml du repo : en-têtes
//! `[[table]]`, paires `cle = valeur` où la valeur est un entier non négatif, un booléen, une
//! chaîne entre quotes doubles (escapes minimaux `\"` et `\\`), ou un tableau de ces valeurs sur
//! une ou plusieurs lignes. Les valeurs que ce module ne consomme pas (`after`, `references`,…)
//! sont sautées proprement — tableaux inline de tables inclus (`[{ epic = 1, needs = "…" }]`).
//! Toute structure réellement invalide produit une [`TreeError`] typée (fichier + ligne) plutôt
//! qu'un silence : c'est la règle « jamais de faux » appliquée au parseur. Si un jour les
//! tickets.toml dépassent ce sous-ensemble (multi-lignes, triple-quotes), l'erreur le dira.
//!
//! Les statuts viennent du join des plans : chaque dossier d'epic peut porter des fichiers
//! `*-plan.md` dont le frontmatter minimal (`ticket:` + `status:`, clés scalaires) est lu ici —
//! tout autre champ du plan est ignoré. Un plan nommé par aucun id d'entrée (orphelin) n'affecte
//! aucune entrée ; un statut hors vocabulaire `STATUSES` de tickets.py est une erreur typée, pas
//! un état inventé. Les états agrégés des conteneurs (comptes epic/initiative du board) restent
//! au consommateur — ce module rend les états par entrée seulement (décision D2 du slice).

use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

// ---------------------------------------------------------------------------
// Modèle typé
// ---------------------------------------------------------------------------

/// Le type d'une entrée feuille de ticket (valeurs `type = "…"` des tables `[[entry]]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TicketKind {
    Story,
    Spike,
    Bug,
}

impl TicketKind {
    fn depuis(type_brut: &str) -> Option<Self> {
        match type_brut {
            "story" => Some(TicketKind::Story),
            "spike" => Some(TicketKind::Spike),
            "bug" => Some(TicketKind::Bug),
            _ => None,
        }
    }
}

/// État d'un ticket au vocabulaire board de `tickets.py` — table `STATE_OF` fidèle (L61-71) :
/// draft/ready-for-dev → Backlog, in-progress/blocked → InProgress, in-review/built → Review.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TicketState {
    Backlog,
    InProgress,
    Review,
    Done,
    Dropped,
}

/// Table `STATE_OF` de tickets.py : statut brut (celui du frontmatter d'un plan) → état board.
/// Le statut vide vaut backlog ; tout autre inconnu sort en `None` — jamais un état inventé.
fn etat_depuis_statut(statut: &str) -> Option<TicketState> {
    match statut {
        "" | "draft" | "ready-for-dev" => Some(TicketState::Backlog),
        "in-progress" | "blocked" => Some(TicketState::InProgress),
        "in-review" | "built" => Some(TicketState::Review),
        "done" => Some(TicketState::Done),
        "dropped" => Some(TicketState::Dropped),
        _ => None,
    }
}

/// L'arbre de tickets complet d'un programme BMad : ses initiatives, dans l'ordre du build.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TicketTree {
    pub initiatives: Vec<Initiative>,
}

/// Une initiative (`[[initiative]]` du `tickets.toml` racine du programme), avec ses epics.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Initiative {
    pub id: u32,
    pub slug: String,
    pub title: String,
    /// Epics dans l'ordre des tables `[[epic]]` ; vide quand l'initiative n'a pas encore
    /// d'arborescence sur disque (dossier `tickets/` absent — cas réel des initiatives vides).
    pub epics: Vec<Epic>,
}

/// Un epic (`[[epic]]` du `tickets.toml` de son initiative), avec ses entrées feuille.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Epic {
    pub id: u32,
    pub slug: String,
    pub title: String,
    /// Description de la table `[[epic]]` (clé `description`) — vide si absente. Portée pour les
    /// cartes du dock épics du dashboard (E14) : la surface cite le texte du disque, jamais un
    /// texte inventé (INV-3 / « roster + ledger seulement »).
    pub description: String,
    /// Entrées dans l'ordre des tables `[[entry]]` ; vide quand l'epic n'a pas encore de tickets.
    pub entries: Vec<TicketEntry>,
}

/// Une entrée feuille (story/spike/bug) avec son statut brut et son état dérivé.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TicketEntry {
    /// Id permanent dans son epic (`id = …` de la table `[[entry]]`).
    pub id: u32,
    /// story / spike / bug (champ `type`).
    pub kind: TicketKind,
    /// Titre résolu ; vide si absent du tickets.toml comme_tickets.py le fait.
    pub title: String,
    /// Identifiants couverts (`covers = […]`) ; vide quand la table n'en porte pas.
    pub covers: Vec<String>,
    /// Statut brut du plan joint (`status:` de son frontmatter), `None` sans plan ou sans statut.
    pub plan_status: Option<String>,
    /// Chemin ABSOLU du plan `*-plan.md` qui a rejoint CETTE entrée (premier nom trié gagne —
    /// même règle que [`lire_plans_du_dossier`]), `None` sans plan. Porté pour le geste
    /// « Voir la story » du dashboard (E14) : la preview s'ouvre sur le fichier réel du disque.
    pub plan_chemin: Option<std::path::PathBuf>,
    /// État dérivé (D2) : `etat_depuis_statut(plan_status)` ; Backlog sans plan ni statut.
    pub state: TicketState,
}

/// Erreur typée de lecture/parsing de l'arbre de tickets. Chaque cause a sa variante avec le
/// contexte utile (chemin du fichier fautif, ligne 1-indexée) — jamais de panic sur un arbre
/// corrompu : la vue appelante affichera l'erreur plutôt qu'un état inventé.
#[derive(Debug)]
pub enum TreeError {
    /// Un fichier ou dossier n'a pas pu être lu (INV-3 : lecture directe, chemin porté).
    Io { path: PathBuf, source: std::io::Error },
    /// Ligne hors sous-ensemble TOML des tickets.toml (structure invalide, table mal close…).
    TomlMalforme { fichier: PathBuf, ligne: usize },
    /// Clé requise absente d'une table (`id`, `slug` ou `type` selon le niveau).
    ChampRequisManquant { fichier: PathBuf, cle: &'static str },
    /// Frontmatter d'un plan `*-plan.md` absent (ligne 1 ≠ `---`) ou non clôturé par une ligne `---`.
    PlanMalforme { chemin: PathBuf },
    /// Statut de plan hors vocabulaire `STATUSES` de tickets.py — l'état ne serait pas dérivable,
    /// donc on refuse plutôt que d'inventer.
    StatutHorsContrat { chemin: PathBuf, statut: String },
}

impl fmt::Display for TreeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TreeError::Io { path, source } => write!(f, "lecture impossible de {} : {source}", path.display()),
            TreeError::TomlMalforme { fichier, ligne } => {
                write!(f, "{file} ligne {ligne} : hors sous-ensemble TOML des tickets.toml", file = fichier.display())
            }
            TreeError::ChampRequisManquant { fichier, cle } => {
                write!(f, "{} : clé requise '{cle}' absente de sa table", fichier.display())
            }
            TreeError::PlanMalforme { chemin } => {
                write!(f, "plan {} : frontmatter absent (ligne 1 ≠ '---') ou non clôturé par une ligne '---'", chemin.display())
            }
            TreeError::StatutHorsContrat { chemin, statut } => {
                write!(f, "{} : statut de plan '{statut}' hors vocabulaire tickets.py", chemin.display())
            }
        }
    }
}

impl std::error::Error for TreeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            TreeError::Io { source, .. } => Some(source),
            _ => None,
        }
    }
}

// ---------------------------------------------------------------------------
// Chargement direct du disque (INV-3)
// ---------------------------------------------------------------------------

/// Charge l'arbre de tickets d'un programme depuis son dossier `tickets/` — ex.
/// `_bmad-output/<programme>/tickets`. Chaque appel relit tout depuis le disque : aucune donnée
/// n'est conservée entre deux appels (INV-3), donc une édition sur disque est visible au load
/// suivant, sans redémarrage ni cache à invalider.
pub fn load_ticket_tree(program_tickets_dir: impl AsRef<Path>) -> Result<TicketTree, TreeError> {
    let dir = program_tickets_dir.as_ref();

    // Niveau programme : les [[initiative]], dans l'ordre des tables (ordre de build).
    let chemin_racine = dir.join("tickets.toml");
    let groupes = parse_toml(&chemin_racine)?;
    let mut initiatives = Vec::new();
    for groupe in groupes.iter().filter(|g| g.nom == "initiative") {
        let id = exiger_entier(groupe, &chemin_racine, "id")?;
        let slug = exiger_chaine(groupe, &chemin_racine, "slug")?;
        let title = chaine_optionnelle(groupe, "title");

        // Niveau initiative : <dir>/<initiative-slug>/tickets/tickets.toml ([[epic]]).
        let base_epics = dir.join(&slug).join("tickets");
        let chemin_epics = base_epics.join("tickets.toml");
        let mut epics = Vec::new();
        if chemin_epics.is_file() {
            for groupe_epic in parse_toml(&chemin_epics)?.iter().filter(|g| g.nom == "epic") {
                let epic_id = exiger_entier(groupe_epic, &chemin_epics, "id")?;
                let epic_slug = exiger_chaine(groupe_epic, &chemin_epics, "slug")?;
                let epic_title = chaine_optionnelle(groupe_epic, "title");
                let epic_description = chaine_optionnelle(groupe_epic, "description");

                // Niveau epic : <base>/<epic-slug>/tickets/tickets.toml ([[entry]]) + plans cotés.
                let base_entrees = base_epics.join(&epic_slug).join("tickets");
                let chemin_entries = base_entrees.join("tickets.toml");
                let plans = lire_plans_du_dossier(&base_entrees)?;
                let mut entries = Vec::new();
                if chemin_entries.is_file() {
                    for groupe_entry in parse_toml(&chemin_entries)?.iter().filter(|g| g.nom == "entry") {
                        entries.push(construire_entree(groupe_entry, &chemin_entries, &plans)?);
                    }
                }
                epics.push(Epic { id: epic_id, slug: epic_slug, title: epic_title, description: epic_description, entries });
            }
        }
        initiatives.push(Initiative { id, slug, title, epics });
    }

    Ok(TicketTree { initiatives })
}

/// Construit une entrée `[[entry]]` : ids et type requis, titre/covers par défaut vide ;
/// état dérivé du plan joint (D2), statut de plan hors vocabulaire = erreur typée.
fn construire_entree(
    groupe: &GroupeToml,
    fichier: &Path,
    plans: &[(String, Option<String>, PathBuf)], // (ticket brut, status brut, chemin du plan)
) -> Result<TicketEntry, TreeError> {
    let id = exiger_entier(groupe, fichier, "id")?;
    let type_brut = exiger_chaine(groupe, fichier, "type")?;
    let kind = TicketKind::depuis(&type_brut).ok_or(TreeError::TomlMalforme {
        fichier: fichier.to_path_buf(),
        ligne: ligne_de(groupe, "type").unwrap_or(0),
    })?;

    // Join du plan porteur de cet id (tri déterministe côté lecteur : premier nom gagne).
    // Un statut hors vocabulaire tickets.py est refusé ici — jamais un état inventé en aval ;
    // un plan sans clé `status:` laisse le ticket sans statut → Backlog, défaut assumé.
    let mut plan_status: Option<String> = None;
    let mut plan_chemin: Option<std::path::PathBuf> = None;
    for (ticket, status, chemin) in plans {
        if &id.to_string() != ticket {
            continue; // plans orphelins : aucun impact sur les entrées (lignée JOIN_PLAN_STATUTS).
        }
        if plan_chemin.is_none() {
            plan_chemin = Some(chemin.clone()); // premier nom trié gagne (doc du champ), pas le dernier.
        }
        if let Some(statut_brut) = status {
            if etat_depuis_statut(statut_brut).is_none() {
                return Err(TreeError::StatutHorsContrat { chemin: chemin.clone(), statut: statut_brut.clone() });
            }
            plan_status = Some(statut_brut.clone());
        }
    }

    let state = etat_depuis_statut(plan_status.as_deref().unwrap_or("")).expect("statut déjà validé");

    Ok(TicketEntry {
        id,
        kind,
        title: chaine_optionnelle(groupe, "title"),
        covers: liste_chaines(groupe, fichier, "covers")?,
        plan_status,
        plan_chemin,
        state,
    })
}

/// Lit les fichiers `*-plan.md` d'un dossier de plans et rend `(ticket brut, status brut, chemin)`
/// par frontmatter nominal. Tri déterministe par nom de fichier : en cas de doublon (interdit par
/// tickets.py), le premier nom gagne plutôt que l'ordre du disque. Un plan sans clé `ticket:` ne
/// rejoint rien (réservé côté consommateur) — il est simplement absent de la liste.
fn lire_plans_du_dossier(dir: &Path) -> Result<Vec<(String, Option<String>, PathBuf)>, TreeError> {
    let mut plans = Vec::new();
    let entrees = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(source) if source.kind() == std::io::ErrorKind::NotFound => return Ok(plans), // pas de dossier : pas de plans.
        Err(source) => {
            return Err(TreeError::Io { path: dir.to_path_buf(), source });
        }
    };

    let mut chemins = Vec::new();
    for entree in entrees {
        let entree = entree.map_err(|source| TreeError::Io { path: dir.to_path_buf(), source })?;
        let nom = entree.file_name();
        let est_plan = nom.as_encoded_bytes().ends_with(b"-plan.md");
        if !est_plan || !entree.path().is_file() {
            continue;
        }
        chemins.push(entree.path());
    }
    chemins.sort();

    for chemin in chemins {
        let fm = lire_frontmatter_minimal(&chemin)?;
        plans.push((fm.0.unwrap_or_default(), fm.1, chemin));
    }
    Ok(plans)
}

/// Frontmatter scalaire minimal d'un plan : clés `ticket:` et `status:` uniquement (valeurs nues
/// ou entre quotes simples/doubles, escapes YAML non résolus au-delà du retrait des quotes).
/// Tout autre champ est ignoré silencieusement. Ouvreuse absente OU clôture manquante =
/// [`TreeError::PlanMalforme`] : un plan `*-plan.md` sans frontmatter exploitable est malformé.
fn lire_frontmatter_minimal(chemin: &Path) -> Result<(Option<String>, Option<String>), TreeError> {
    let contenu = fs::read_to_string(chemin).map_err(|source| TreeError::Io { path: chemin.to_path_buf(), source })?;

    let mut lignes = contenu.split('\n');
    if lignes.next().map(enlever_cr) != Some("---") {
        return Err(TreeError::PlanMalforme { chemin: chemin.to_path_buf() });
    }

    let mut ticket: Option<String> = None;
    let mut status: Option<String> = None;
    let mut cloture = false;
    for brute in lignes {
        let ligne = enlever_cr(brute);
        if ligne == "---" {
            cloture = true;
            break;
        }
        let Some((cle, valeur)) = ligne.split_once(':') else { continue }; // lignes non `cle: …` ignorées.
        match cle.trim() {
            "ticket" => ticket = Some(dequoter(valeur.trim())),
            "status" => status = Some(dequoter(valeur.trim())),
            _ => {} // tout le reste du frontmatter des plans est hors contrat de ce module.
        }
    }
    if !cloture {
        return Err(TreeError::PlanMalforme { chemin: chemin.to_path_buf() });
    }

    Ok((ticket, status))
}

/// Retire une paire de quotes identiques (`'…'` ou `"…"`) autour d'une valeur scalaire YAML.
fn dequoter(valeur: &str) -> String {
    let v = valeur.trim();
    for quote in ['\'', '"'] {
        if v.len() >= 2 && v.starts_with(quote) && v.ends_with(quote) {
            return v[1..v.len() - 1].to_owned();
        }
    }
    v.to_owned()
}

// ---------------------------------------------------------------------------
// Sous-ensemble TOML des tickets.toml — parseur maison volontairement étroit
// (règle dure : bmad-core sans aucune dépendance).
// ---------------------------------------------------------------------------

/// Valeur d'une paire `cle = valeur`, résolue au sous-semble du format. [`ValeurToml::Brute`]
/// porte ce que le parseur ne résout pas (table inline, scalaire non quoté…) : ignorée si la clé
/// n'est pas consommée, refusée typiquement ([`TreeError::TomlMalforme`]) si elle l'est.
#[derive(Debug)]
enum ValeurToml {
    Chaine(String),
    Entier(i64),
    /// Booléen reconnu (`true`/`false`) : la forme suffit — aucune clé booléenne du repo n'est
    /// consommée par ce module (refine/hitl sont ignorées comme les autres valeurs non lues).
    Booleen,
    Liste(Vec<ValeurToml>),
    Brute,
}

/// Une table `[[nom]]` du fichier : ses paires dans l'ordre du fichier, avec leur ligne 1-indexée.
#[derive(Debug)]
struct GroupeToml {
    nom: String,
    paires: Vec<(String, ValeurToml, usize)>, // (clé, valeur, ligne de la paire)
}

impl GroupeToml {
    fn paire(&self, cle: &str) -> Option<&(String, ValeurToml, usize)> {
        self.paires.iter().find(|(k, _, _)| k == cle)
    }
}

/// Parse un tickets.toml du disque en tables `[[…]]` ordonnées. Échec IO = [`TreeError::Io`] ;
/// structure hors sous-ensemble = [`TreeError::TomlMalforme`] avec le fichier et la ligne fautifs.
fn parse_toml(fichier: &Path) -> Result<Vec<GroupeToml>, TreeError> {
    let contenu = fs::read_to_string(fichier).map_err(|source| TreeError::Io { path: fichier.to_path_buf(), source })?;

    // Lignes pré-stripées (CR retiré) ; le stripping des commentaires `#` hors strings se fait
    // au moment de la consommation, là où les quotes sont suivies.
    let lignes: Vec<&str> = contenu.split('\n').map(enlever_cr).collect();
    let mut groupes: Vec<GroupeToml> = Vec::new();
    let mut i = 0;

    while i < lignes.len() {
        let brut = lignes[i].trim();
        let numero = i + 1;
        if brut.is_empty() || brut.starts_with('#') {
            i += 1;
            continue;
        }

        if let Some(reste) = brut.strip_prefix("[[") {
            // En-tête de table : `[[nom]]`, nom simple sans crochets. Les lignes restent strictes —
            // pas de `[]` imbriqué dans ce format.
            let Some(nom) = reste.strip_suffix("]]") else {
                return Err(TreeError::TomlMalforme { fichier: fichier.to_path_buf(), ligne: numero });
            };
            if nom.is_empty() || nom.contains('[') || nom.contains(']') {
                return Err(TreeError::TomlMalforme { fichier: fichier.to_path_buf(), ligne: numero });
            }
            groupes.push(GroupeToml { nom: nom.trim().to_owned(), paires: Vec::new() });
            i += 1;
            continue;
        }

        // Paire `cle = valeur` — la clé doit être un mot simple avant le premier `=`.
        let Some((cle_brute, reste)) = brut.split_once('=') else {
            return Err(TreeError::TomlMalforme { fichier: fichier.to_path_buf(), ligne: numero });
        };
        let cle = cle_brute.trim();
        if cle.is_empty() || !cle.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') {
            return Err(TreeError::TomlMalforme { fichier: fichier.to_path_buf(), ligne: numero });
        }

        // Assemblage de la valeur : un tableau non clos sur sa ligne d'ouverture se poursuit sur
        // les lignes suivantes jusqu'à équilibre des crochets (strings suivies, `#` retirés par
        // ligne). Les tableaux réels du repo le pratiquent (`references = [` multi-lignes).
        let mut valeur_brute = couper_commentaire(reste);
        let multi_lignes = commence_tableau_non_close(&valeur_brute);
        if multi_lignes {
            i += 1; // la ligne d'ouverture est consommée ici.
            while i < lignes.len() {
                valeur_brute.push('\n');
                valeur_brute.push_str(&couper_commentaire(lignes[i]));
                let clos = profondeur_crochets(&valeur_brute) <= 0;
                i += 1; // chaque ligne poussée est consommée, la clôtureuse jamais re-traitée.
                if clos {
                    break;
                }
            }
            if profondeur_crochets(&valeur_brute) > 0 {
                return Err(TreeError::TomlMalforme { fichier: fichier.to_path_buf(), ligne: numero });
            }
        }

        let Some(groupe) = groupes.last_mut() else {
            return Err(TreeError::TomlMalforme { fichier: fichier.to_path_buf(), ligne: numero }); // `cle = …` hors table.
        };
        groupe.paires.push((cle.to_owned(), resoudre_valeur(&valeur_brute), numero));
        if !multi_lignes {
            i += 1; // en multi-lignes, `i` est déjà positionné après la ligne clôtureuse — jamais double-compté.
        }
    }

    Ok(groupes)
}

/// Résout la valeur brute d'une paire au sous-ensemble : chaîne quotée double, entier, booléen,
/// tableau (multi-lignes déjà assemblé). Tout le reste → [`ValeurToml::Brute`].
fn resoudre_valeur(valeur_brute: &str) -> ValeurToml {
    let v = valeur_brute.trim();

    match v.chars().next() {
        Some('"') => dequoter_chaine_toml(v).map_or(ValeurToml::Brute, ValeurToml::Chaine),
        Some('[') => parse_liste(v).map_or(ValeurToml::Brute, ValeurToml::Liste),
        Some('{') | None => ValeurToml::Brute, // table inline ou valeur vide : non consommée ici.
        Some(_) => {
            if v == "true" || v == "false" {
                ValeurToml::Booleen
            } else {
                v.parse::<i64>().map(ValeurToml::Entier).unwrap_or(ValeurToml::Brute)
            }
        }
    }
}

/// Déquote une chaîne TOML basique (`"…"`) en résolvant les deux escapes du sous-ensemble
/// (`\"` → `"`, `\\` → `\`). Quote non clôturée ou escape inconnu = pas de résolution (Brute).
fn dequoter_chaine_toml(v: &str) -> Option<String> {
    if v.len() < 2 || !v.starts_with('"') || !v.ends_with('"') {
        return None;
    }
    let interior = &v[1..v.len() - 1];
    let mut sortie = String::with_capacity(interior.len());
    let mut chars = interior.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next()? {
                '"' => sortie.push('"'),
                '\\' => sortie.push('\\'),
                _ => return None, // autres escapes hors sous-ensemble (\n, \u… jamais vus).
            }
        } else {
            sortie.push(c);
        }
    }
    Some(sortie)
}

/// Parse un tableau déjà équilibré (`[…]`, possiblement sur plusieurs lignes) en éléments
/// résolus ; crochets et quotes suivis pour séparer aux virgules de premier niveau seulement.
fn parse_liste(v: &str) -> Option<Vec<ValeurToml>> {
    let interior = v.strip_prefix('[')?.strip_suffix(']')?;
    if interior.trim().is_empty() {
        return Some(Vec::new()); // `[]` : liste vide légitime.
    }

    let mut elements: Vec<String> = Vec::new();
    let mut courant = String::new();
    // Profondeur COMBINED des `[` et `{` : une table inline (`{…}`) protège ses virgules —
    // `[{ epic = 1, needs = "x" }]` est alors UN élément opaque, pas deux fragments cassés.
    let mut prof_opaque = 0i32;
    let mut dans_string = false;
    for c in interior.chars() {
        match c {
            '"' if !dans_string => {
                dans_string = true;
                courant.push(c);
            }
            '"' if dans_string => {
                dans_string = false;
                courant.push(c);
            }
            '[' | '{' if !dans_string => {
                prof_opaque += 1;
                courant.push(c);
            }
            ']' | '}' if !dans_string => {
                prof_opaque -= 1;
                courant.push(c);
            }
            ',' if !dans_string && prof_opaque == 0 => {
                elements.push(std::mem::take(&mut courant));
            }
            _ => courant.push(c),
        }
    }
    elements.push(courant);

    elements.into_iter().map(|e| {
        let e = e.trim();
        if e.is_empty() {
            None // virgule orpheline : hors sous-ensemble plutôt qu'élément fantôme.
        } else {
            Some(resoudre_valeur(e))
        }
    }).collect()
}

/// `true` si la valeur ouvre un tableau non clos sur cette ligne (`[` dont les crochets ne se
/// compensent pas encore, strings suivies) — critère de continuation multi-lignes.
fn commence_tableau_non_close(valeur: &str) -> bool {
    profondeur_crochets(valeur) > 0
}

/// Profondeur des crochets d'un fragment, en suivant les strings quotées doubles et les escapes.
fn profondeur_crochets(frag: &str) -> i32 {
    let mut prof = 0i32;
    let mut dans_string = false;
    let mut echappe = false;
    for c in frag.chars() {
        if dans_string {
            if echappe {
                echappe = false;
            } else if c == '\\' {
                echappe = true;
            } else if c == '"' {
                dans_string = false;
            }
            continue;
        }
        match c {
            '"' => dans_string = true,
            '[' => prof += 1,
            ']' => prof -= 1,
            _ => {}
        }
    }
    prof
}

/// Retire le commentaire `#` d'une ligne physique — un `#` hors string commence le reste de la
/// ligne en commentaire ; à l'intérieur d'une string (`"…"`, escapes suivis) il est littéral.
fn couper_commentaire(ligne: &str) -> String {
    let mut dans_string = false;
    let mut echappe = false;
    for (index, c) in ligne.char_indices() {
        if dans_string {
            if echappe {
                echappe = false;
            } else if c == '\\' {
                echappe = true;
            } else if c == '"' {
                dans_string = false;
            }
        } else {
            match c {
                '"' => dans_string = true,
                '#' => return ligne[..index].to_owned(),
                _ => {}
            }
        }
    }
    ligne.to_owned()
}

fn enlever_cr(ligne: &str) -> &str {
    ligne.strip_suffix('\r').unwrap_or(ligne)
}

// ---------------------------------------------------------------------------
// Consommateurs de paires — requis typés, défauts assumés (comme tickets.py).
// ---------------------------------------------------------------------------

fn exiger_entier(groupe: &GroupeToml, fichier: &Path, cle: &'static str) -> Result<u32, TreeError> {
    match groupe.paire(cle) {
        None => Err(TreeError::ChampRequisManquant { fichier: fichier.to_path_buf(), cle }),
        Some((_, ValeurToml::Entier(n), _)) if (0..=u32::MAX as i64).contains(n) => Ok(*n as u32),
        Some((_, _, ligne)) => Err(TreeError::TomlMalforme { fichier: fichier.to_path_buf(), ligne: *ligne }),
    }
}

fn exiger_chaine(groupe: &GroupeToml, fichier: &Path, cle: &'static str) -> Result<String, TreeError> {
    match groupe.paire(cle) {
        None => Err(TreeError::ChampRequisManquant { fichier: fichier.to_path_buf(), cle }),
        Some((_, ValeurToml::Chaine(v), _)) => Ok(v.clone()),
        Some((_, _, ligne)) => Err(TreeError::TomlMalforme { fichier: fichier.to_path_buf(), ligne: *ligne }),
    }
}

/// Chaîne optionnelle : absente OU hors type → vide (même défaut que tickets.py pour `title`).
fn chaine_optionnelle(groupe: &GroupeToml, cle: &str) -> String {
    match groupe.paire(cle) {
        Some((_, ValeurToml::Chaine(v), _)) => v.clone(),
        _ => String::new(),
    }
}

/// Liste de chaînes optionnelle : absente → vide ; présente mais mal typée (élément non chaîne,
/// valeur non tableau) → erreur typée — un `covers` mal résolu en silence serait un faux affiché.
fn liste_chaines(groupe: &GroupeToml, fichier: &Path, cle: &'static str) -> Result<Vec<String>, TreeError> {
    match groupe.paire(cle) {
        None => Ok(Vec::new()),
        Some((_, ValeurToml::Liste(elements), _)) => elements
            .iter()
            .map(|e| match e {
                ValeurToml::Chaine(v) => Ok(v.clone()),
                _ => Err(TreeError::TomlMalforme { fichier: fichier.to_path_buf(), ligne: 0 }),
            })
            .collect(),
        Some((_, _, ligne)) => Err(TreeError::TomlMalforme { fichier: fichier.to_path_buf(), ligne: *ligne }),
    }
}

fn ligne_de(groupe: &GroupeToml, cle: &str) -> Option<usize> {
    groupe.paire(cle).map(|(_, _, ligne)| *ligne)
}

#[cfg(test)]
mod tests_sous_ensemble_toml {
    //! Tests unitaires du sous-ensemble TOML — les lignes structurelles de la matrice I/O qui ne
    //! dépendent d'aucun dossier ; le parcours disque vit dans `tests/parse_ticket_tree.rs`.

    use super::*;

    #[test]
    fn commentaire_hors_string_retire_dans_string_litteral() {
        // Le `#` DANS la string reste littéral ; celui après la string fermante démarre le commentaire.
        let ligne = r#"title = "dièse # pas un commentaire" # note"#;
        assert_eq!(couper_commentaire(ligne), r#"title = "dièse # pas un commentaire" "#);
    }

    #[test]
    fn tableaux_multi_lignes_et_valeurs_ignorables() {
        // Un tableau ouvert non clos déclenche la continuation multi-lignes.
        assert!(commence_tableau_non_close("["));
        assert!(!commence_tableau_non_close(r#"["MINI-01"] "#));
        // Un `]` dans une string ne referme pas le tableau.
        assert!(commence_tableau_non_close(r#"["a ] b", "#));

        let liste = parse_liste("[\n  \"design — path\",\n  \"autre\"\n]").expect("liste équilibrée");
        assert_eq!(liste.len(), 2);
        assert!(matches!(&liste[0], ValeurToml::Chaine(v) if v.contains('—')));

        // Tableau de tables inline : UN élément opaque dans la liste, jamais un fragment cassé
        // (la virgule interne est protégée par l'accolade) ; la clé ignorée ne sera pas consommée.
        assert!(matches!(
            resoudre_valeur("[{ epic = 1, needs = \"dépendance\" }]"),
            ValeurToml::Liste(ref els) if els.len() == 1 && matches!(els[0], ValeurToml::Brute)
        ));
    }

    #[test]
    fn scalaires_du_sous_ensemble() {
        assert!(matches!(resoudre_valeur("42"), ValeurToml::Entier(42)));
        assert!(matches!(resoudre_valeur("true"), ValeurToml::Booleen));
        assert!(matches!(resoudre_valeur(r#""accentué & échappé \" quote""#), ValeurToml::Chaine(_)));
        // Scalaire non quoté hors contrat / chaîne mal close → brut, jamais un panic.
        assert!(matches!(resoudre_valeur("nu"), ValeurToml::Brute));
        assert!(matches!(resoudre_valeur(r#""mal close"#), ValeurToml::Brute));
    }

    #[test]
    fn etats_fidèles_a_tickets_py() {
        // Table STATE_OF (tickets.py L61-71) — chaque statut du vocabulaire mappé sans trou.
        let cas = [
            ("", TicketState::Backlog),
            ("draft", TicketState::Backlog),
            ("ready-for-dev", TicketState::Backlog),
            ("in-progress", TicketState::InProgress),
            ("blocked", TicketState::InProgress),
            ("in-review", TicketState::Review),
            ("built", TicketState::Review),
            ("done", TicketState::Done),
            ("dropped", TicketState::Dropped),
        ];
        for (statut, attendu) in cas {
            assert_eq!(etat_depuis_statut(statut), Some(attendu), "statut {statut:?}");
        }
        assert_eq!(etat_depuis_statut("inventé"), None); // jamais d'état inventé.
    }
}