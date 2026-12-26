//! `bmad-core/src/mcp.rs` — module PUR des parties MCP sans I/O (E12 S1 / AD-22).
//!
//! Règle dure du core (AD-1) : ZÉRO I/O ici. Ce module TYPÉ et VALIDE ; le client MCP vit dans
//! `bmad-engine/src/mcp.rs` (spawn, sonde, appels, discipline SIGTERM), atteint uniquement depuis
//! le seam unique E08 (AD-9/AD-11). Trois familles pures :
//!
//! 1. les types de config MIROITÉS par le moteur depuis `EngineCommand::ConfigurerMcp` —
//!    [`ServeurMcpMiroir`] (nom, commande, défaut cochés, cache d'inventaire) et
//!    [`SelectionMcp`] (serveur → outils cochés ; précédence override session > défaut > vide) ;
//! 2. [`tokeniser_commande`] — tokenisation shell-words PUR (guillemets + échappements, expansion
//!    du `~` INITIAL seul) : la commande n'est JAMAIS passée à un shell (AD-12 étendue — pas de
//!    `sh -c`, argv tableau) ;
//! 3. les helpers de nommage — namespace `<serveur>__<outil>`, noms RÉSERVÉS (5 cœurs Annexe A +
//!    `web_search` + `fetch_url`) et détection de collision [`detecter_collisions`] (refus typé
//!    `collision_nommage` À L'ASSEMBLAGE — jamais d'ombre silencieuse, AD-22 point 2).

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::outils::OUTILS;

// --- Nommage namespaceé (AD-22 point 2) --------------------------------------------------------------------

/// Le séparateur du namespace MCP : `<serveur>__<outil>` (double underscore, contrat gelé).
pub const SEPARATEUR_NAMESPACE: &str = "__";

/// Les noms RÉSERVÉS — jamais atteignables par un outil MCP : les 5 cœurs Annexe A (E08) + les
/// deux réservés E13 (`web_search`/`fetch_url`, publiés seulement switch web activé). Un serveur
/// qui expose l'un de ces noms en BRUT est en collision (`collision_nommage`, tracé à l'assemblage).
pub const NOMS_RESERVES_MCP: [&str; 7] =
    ["read_file", "glob", "write_artifact", "run_script", "update_state", "web_search", "fetch_url"];

/// Vrai si `nom` est un nom RÉSERVÉ (cœur ou web) — un outil MCP portant l'un de ces noms bruts
/// est fautif d'une [`CollisionNommage::NomReserve`].
pub fn est_nom_reserve(nom: &str) -> bool {
    NOMS_RESERVES_MCP.contains(&nom) || OUTILS.contains(&nom)
}

/// Le nom EXPOSÉ au modèle d'un outil MCP : `<serveur>__<outil>` (noms OpenAI plats — deux
/// serveurs peuvent exposer `read_file` ; le namespace rend la cohabitation déterministe, le
/// mapping arrière est mécanique).
pub fn nom_namespace(serveur: &str, outil: &str) -> String {
    format!("{serveur}{SEPARATEUR_NAMESPACE}{outil}")
}

/// Mapping ARRIÈRE mécanique : `S__t` → `Some((S, t))`. Le séparateur est cherché à sa PREMIÈRE
/// occurrence (le nom de serveur peut porter des underscores simples ; un serveur dont le nom
/// contient lui-même `__` resterait ambigu — les noms de serveur sont laissés à l'utilisateur,
/// le premier séparateur fait foi, documenté). `None` si pas de namespace (outil cœur).
pub fn decomposer_namespace(nom: &str) -> Option<(&str, &str)> {
    let (serveur, reste) = nom.split_once(SEPARATEUR_NAMESPACE)?;
    if serveur.is_empty() || reste.is_empty() {
        return None;
    }
    Some((serveur, reste))
}

// --- Types de config miroités (AD-22 point 3) ------------------------------------------------------------------

/// Un outil découvert par une sonde — cache d'inventaire (INV-3 : mis en config app à chaque
/// sonde ; la publication au modèle n'exige JAMAIS de respawn). `schema` = le schéma d'entrée
/// TEL QUE PUBLIÉ par le serveur (il est la source de son propre schéma — pas de validateur
/// JSON Schema ajouté, AD-22 point 2).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OutilDecouvert {
    pub nom: String,
    #[serde(default)]
    pub description: String,
    pub schema: serde_json::Value,
}

/// Un serveur MCP miroité par le moteur depuis la config app (l'UI la POSSÈDE — AD-18/C-2 : le
/// moteur ne la lit ni ne l'écrit JAMAIS depuis un lancement ; [`tokeniser_commande`]/tokenise à
/// l'usage). `outils_coches` = le DÉFAUT persisté (tous les outils découverts cochés à l'ajout,
/// spec gelé) ; un override ponctuel de session vit EN MÉMOIRE (`SelectionMcp`), jamais réécrit.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ServeurMcpMiroir {
    pub nom: String,
    /// La commande TELLE QUE SAISIE (tokenizée à l'usage — jamais un shell).
    pub commande: String,
    /// Le défaut coché (serveur → outils), survit au redémarrage par la config miroitée.
    #[serde(default)]
    pub outils_coches: Vec<String>,
    /// Cache d'inventaire rafraîchi à chaque sonde (daté de la dernière sonde — honnête).
    #[serde(default)]
    pub outils_decouverts: Vec<OutilDecouvert>,
}

/// La sélection EFFECTIVE d'une session : serveur → outils cochés. Forme partagée par le défaut
/// miroité et l'override ponctuel `OuvrirSession.selection_mcp` (champ additif, E12-REQ-04).
pub type SelectionMcp = HashMap<String, Vec<String>>;

/// La sélection effective D'UN serveur : précédence override de session > défaut miroité > vide
/// (même forme que `knobs_assemblage`, AD-21 — RELUE À CHAQUE assemblage : un `ConfigurerMcp`
/// en plein tour vaut au prochain appel interne). PUR et testé.
pub fn selection_effective_serveur(
    override_session: Option<&SelectionMcp>,
    miroir: &ServeurMcpMiroir,
) -> Vec<String> {
    if let Some(coches) = override_session.and_then(|o| o.get(&miroir.nom)) {
        return coches.clone();
    }
    miroir.outils_coches.clone()
}

// --- Tokenisation shell-words (AD-12 étendue — argv JAMAIS shell) ----------------------------------------------

/// Tokenise une commande en argv TABELAU — découpage type shell-words PUR :
/// - espaces (espaces/tabulations) séparent les tokens ;
/// - guillemets simples : contenu LITTÉRAL (aucun échappement, idiome POSIX) ;
/// - guillemets doubles : `\"` et `\\` échappent, tout le reste est littéral (PAS d'expansion
///   `$VAR` ni de backticks — zéro sémantique shell au-delà du découpage) ;
/// - `\` hors guillemets : échappe le caractère suivant ;
/// - expansion du `~` : SEULEMENT en préfixe du PREMIER token (`~` ou `~/...` → `$HOME`) ;
///   un `~` ailleurs reste littéral (contrat « expansion `~` initiale seule ») ;
/// - guillemets non refermés : le contenu consommé forme le token (défensif — jamais de panique).
///
/// Zéro I/O hormis la lecture de `$HOME` pour l'expansion initiale ; `HOME` absent → `~` littéral.
pub fn tokeniser_commande(commande: &str) -> Vec<String> {
    let mut tokens: Vec<String> = Vec::new();
    let mut courant = String::new();
    let mut dans_token = false; // un token existe dès qu'un caractère ou un guillemet est vu.
    let mut simple = false;
    let mut double = false;
    let mut chars = commande.chars().peekable();
    while let Some(c) = chars.next() {
        match (simple, double) {
            (true, _) => {
                if c == '\'' {
                    simple = false;
                } else {
                    courant.push(c);
                }
            }
            (_, true) => match c {
                '"' => double = false,
                '\\' => match chars.next() {
                    Some('\\') => courant.push('\\'),
                    Some('"') => courant.push('"'),
                    Some(autre) => {
                        courant.push('\\');
                        courant.push(autre);
                    }
                    None => courant.push('\\'),
                },
                _ => courant.push(c),
            },
            (false, false) => match c {
                ' ' | '\t' => {
                    if dans_token {
                        tokens.push(std::mem::take(&mut courant));
                        dans_token = false;
                    }
                }
                '\'' => {
                    simple = true;
                    dans_token = true;
                }
                '"' => {
                    double = true;
                    dans_token = true;
                }
                '\\' => match chars.next() {
                    Some(next) => {
                        courant.push(next);
                        dans_token = true;
                    }
                    None => courant.push('\\'),
                },
                _ => {
                    courant.push(c);
                    dans_token = true;
                }
            },
        }
    }
    if dans_token {
        tokens.push(courant);
    }
    // Expansion du `~` INITIAL seul : préfixe du PREMIER token uniquement.
    if let Some(premier) = tokens.first_mut() {
        if premier == "~" || premier.starts_with("~/") {
            if let Ok(home) = std::env::var("HOME") {
                *premier = format!("{}{}", home, &premier[1..]);
            }
        }
    }
    tokens
}

// --- Collisions de nommage (AD-22 point 2 — refus typé À L'ASSEMBLAGE) -------------------------------------------

/// Le motif d'une collision de nommage — citable (`collision_nommage`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MotifCollision {
    /// Le serveur expose un nom RÉSERVÉ (cœur ou web) en brut — jamais publiable.
    NomReserve,
    /// Le nom namespaceé d'un serveur DOUBLONNE celui d'un serveur traité AVANT LU (dans l'ordre
    /// du miroir) — le serveur fautif est le SECOND (le premier garde son nom, déterminisme).
    DoublonServeur { avec: String },
}

/// Une collision constatée à l'assemblage : LE serveur fautif est nommé (tracé, JAMAIS une ombre
/// silencieuse) ; ses outils ne sont pas publiés tant que la collision tient (chips barrées —
/// état exposé par [`ServeurMcpEtat`](bmad_engine) côté moteur).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CollisionNommage {
    pub serveur: String,
    /// Le nom d'outil BRUT fautif du serveur (celui exposé tel quel par `tools/list`).
    pub outil: String,
    /// Le nom EXPOSÉ au modèle qui entre en collision (`<serveur>__<outil>`).
    pub nom: String,
    pub motif: MotifCollision,
}

/// Détection PURE des collisions sur le miroir complet (ordre du miroir = ordre de traitement) :
/// - un outil dont le nom BRUT est réservé → [`MotifCollision::NomReserve`] ;
/// - un nom namespaceé déjà pris par un serveur ANTÉRIEUR → [`MotifCollision::DoublonServeur`] ;
/// - un nom namespaceé tombant sur un nom réservé (cas dégénéré) → [`MotifCollision::NomReserve`].
///
/// Chaque serveur fautif est rendu UNE FOIS (son premier motif fautif) — l'assemblage exclut ses
/// outils et le trace ; les collisions des serveurs sains ne masquent pas celles des fautifs.
pub fn detecter_collisions(serveurs: &[ServeurMcpMiroir]) -> Vec<CollisionNommage> {
    let mut collisions = Vec::new();
    let mut pris: HashMap<String, String> = HashMap::new(); // nom namespaceé → serveur qui l'a.
    let mut fautifs: Vec<&str> = Vec::new();
    for serveur in serveurs {
        if fautifs.contains(&serveur.nom.as_str()) {
            continue;
        }
        for outil in &serveur.outils_decouverts {
            let nom = nom_namespace(&serveur.nom, &outil.nom);
            let collision = if est_nom_reserve(&outil.nom) {
                Some(MotifCollision::NomReserve)
            } else if est_nom_reserve(&nom) {
                Some(MotifCollision::NomReserve)
            } else if let Some(pris_par) = pris.get(&nom) {
                Some(MotifCollision::DoublonServeur { avec: pris_par.clone() })
            } else {
                None
            };
            match collision {
                Some(motif) => {
                    collisions.push(CollisionNommage {
                        serveur: serveur.nom.clone(),
                        outil: outil.nom.clone(),
                        nom,
                        motif,
                    });
                    fautifs.push(&serveur.nom);
                    break; // un motif suffit : le serveur entier est fautif.
                }
                None => {
                    pris.insert(nom, serveur.nom.clone());
                }
            }
        }
    }
    collisions
}

// --- Tests : matrice pure (zéro I/O, zéro disque) ------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn serveur(nom: &str, outils: &[&str]) -> ServeurMcpMiroir {
        ServeurMcpMiroir {
            nom: nom.to_owned(),
            commande: "serveur-test".to_owned(),
            outils_coches: outils.iter().map(|o| (*o).to_owned()).collect(),
            outils_decouverts: outils
                .iter()
                .map(|o| OutilDecouvert { nom: (*o).to_owned(), description: String::new(), schema: serde_json::json!({"type": "object"}) })
                .collect(),
        }
    }

    /// Namespace aller-retour : `S__t` ↔ (S, t) ; pas de namespace = outil cœur.
    #[test]
    fn namespace_aller_retour() {
        assert_eq!(nom_namespace("mon-serveur", "lire"), "mon-serveur__lire");
        assert_eq!(decomposer_namespace("mon-serveur__lire"), Some(("mon-serveur", "lire")));
        assert_eq!(decomposer_namespace("read_file"), None, "outil cœur = pas de namespace");
        assert_eq!(decomposer_namespace("__t"), None, "serveur vide = pas de namespace");
        assert_eq!(decomposer_namespace("s__"), None, "outil vide = pas de namespace");
    }

    /// Noms réservés : les 5 cœurs + web_search/fetch_url ; un autre nom ne l'est pas.
    #[test]
    fn noms_reserves() {
        for reserve in ["read_file", "glob", "write_artifact", "run_script", "update_state", "web_search", "fetch_url"] {
            assert!(est_nom_reserve(reserve), "{reserve}");
        }
        assert!(!est_nom_reserve("mon_outil"));
    }

    /// Tokenisation shell-words : espaces, guillemets simples (littéral), doubles (échappements
    /// `"\\` et `\"` seulement), backslash hors guillemets, token vide entre guillemets conservé.
    #[test]
    fn tokenisation_shell_words() {
        assert_eq!(tokeniser_commande("npx -y serveur"), vec!["npx", "-y", "serveur"]);
        assert_eq!(tokeniser_commande("prog 'un texte' \"deux texte\""), vec!["prog", "un texte", "deux texte"]);
        assert_eq!(tokeniser_commande(r#"prog "a\"b\\c""#), vec!["prog", r#"a"b\c"#]);
        assert_eq!(tokeniser_commande(r#"prog a\ b"#), vec!["prog", "a b"], "backslash échappe l'espace");
        assert_eq!(tokeniser_commande("prog '' x"), vec!["prog", "", "x"], "guillemets vides = token vide");
        assert_eq!(tokeniser_commande("  prog   x  "), vec!["prog", "x"], "espaces absorbés");
        assert_eq!(tokeniser_commande(""), Vec::<String>::new());
        // Pas d'expansion `$VAR` ni de backticks — zéro sémantique shell.
        assert_eq!(tokeniser_commande("prog $HOME `date`"), vec!["prog", "$HOME", "`date`"]);
        // Guillemets non refermés : défensif, jamais de panique.
        assert_eq!(tokeniser_commande("prog 'non ferme"), vec!["prog", "non ferme"]);
    }

    /// Expansion du `~` INITIAL seul : préfixe du premier token (`~` seul et `~/...`) ; un `~`
    /// ailleurs (ou dans un token non premier) reste LITTÉRAL.
    #[test]
    fn expansion_tilde_initiale_seule() {
        let home = std::env::var("HOME").expect("HOME posé dans le harnais de test");
        // `~` seul et `~/...` en PREMIER token → expansion $HOME.
        assert_eq!(tokeniser_commande("~/x prog"), vec![format!("{home}/x"), "prog".to_owned()]);
        assert_eq!(tokeniser_commande("~ prog"), vec![home, "prog".to_owned()]);
        // Les `~` non initiaux restent littéraux — jamais expansés.
        let tokens = tokeniser_commande("prog ~autre ~/encore");
        assert_eq!(tokens, vec!["prog".to_owned(), "~autre".to_owned(), "~/encore".to_owned()]);
    }

    /// Sélection effective : override de session > défaut miroité > vide (précédence AD-21).
    #[test]
    fn selection_effective_precedence() {
        let miroir = serveur("srv", &["a", "b"]);
        // Pas d'override → défaut miroité.
        assert_eq!(selection_effective_serveur(None, &miroir), vec!["a", "b"]);
        // Override présent (même partiel) → il fait FOI, jamais fusionné avec le défaut.
        let override_session: SelectionMcp = [("srv".to_owned(), vec!["a".to_owned()])].into();
        assert_eq!(selection_effective_serveur(Some(&override_session), &miroir), vec!["a"]);
        // Override VIDE sur ce serveur → vide (désélection totale honnête, pas de repli sournois).
        let override_vide: SelectionMcp = [("srv".to_owned(), Vec::new())].into();
        assert_eq!(selection_effective_serveur(Some(&override_vide), &miroir), Vec::<String>::new());
        // Serveur absent de l'override → défaut miroité.
        let override_autre: SelectionMcp = [("autre".to_owned(), vec!["z".to_owned()])].into();
        assert_eq!(selection_effective_serveur(Some(&override_autre), &miroir), vec!["a", "b"]);
        // Défaut vide (jamais sondé) → vide.
        let jamais_sonde = ServeurMcpMiroir { nom: "neuf".to_owned(), commande: "x".to_owned(), outils_coches: Vec::new(), outils_decouverts: Vec::new() };
        assert!(selection_effective_serveur(None, &jamais_sonde).is_empty());
    }

    /// Collisions : doublon serveur↔serveur (le SECOND est fautif — le premier garde son nom),
    /// nom cœur réservé en brut, nom namespaceé dégénéré réservé ; serveur sain non affecté.
    #[test]
    fn collisions_detectees_sans_ombre() {
        // MÊME nom d'outil sur deux serveurs ≠ collision : le namespace les sépare (c'est tout
        // l'intérêt du choix A d'AD-22 — `alpha__lire` et `beta__lire` cohabitent sans ombre).
        assert!(detecter_collisions(&[serveur("alpha", &["lire"]), serveur("beta", &["lire"])]).is_empty());

        // Doublon de nom NAMESPACEÉ (cas dégénéré : « a__b »+« c » vs « a »+« b__c ») → le
        // serveur traité APRÈS est fautif, tracé avec le premier (le premier garde son nom).
        let collisions = detecter_collisions(&[serveur("a__b", &["c"]), serveur("a", &["b__c"])]);
        assert_eq!(collisions.len(), 1);
        assert_eq!(collisions[0].serveur, "a");
        assert_eq!(collisions[0].nom, "a__b__c");
        assert!(matches!(collisions[0].motif, MotifCollision::DoublonServeur { ref avec } if avec == "a__b"));

        // Nom cœur réservé en brut : fautif même si personne d'autre ne l'expose.
        let collisions = detecter_collisions(&[serveur("srv", &["read_file"])]);
        assert_eq!(collisions.len(), 1);
        assert_eq!(collisions[0].motif, MotifCollision::NomReserve);

        // Nom web réservé (E13) : idem.
        assert_eq!(detecter_collisions(&[serveur("srv", &["web_search"])]).len(), 1);

        // Deux motifs sur le même serveur : UNE collision par serveur fautif (le premier motif).
        let collisions = detecter_collisions(&[serveur("srv", &["glob", "write_artifact"])]);
        assert_eq!(collisions.len(), 1, "un serveur fautif est tracé une fois");
        assert_eq!(collisions[0].outil, "glob", "premier motif fautif dans l'ordre du serveur");

        // Serveurs sains : zéro collision, les DEUX gardent leurs noms namespaceés.
        assert!(detecter_collisions(&[serveur("alpha", &["lire"]), serveur("beta", &["ecrire"])]).is_empty());
    }

    /// Miroir/sélection : sérialisation aller-retour (la config app portera ces formes — S2).
    #[test]
    fn miroir_serde_aller_retour() {
        let miroir = serveur("srv", &["a"]);
        let json = serde_json::to_string(&miroir).unwrap();
        let relu: ServeurMcpMiroir = serde_json::from_str(&json).unwrap();
        assert_eq!(relu, miroir);
        // Champs additifs défauts : une forme minimale (sans caches) parse.
        let minimal: ServeurMcpMiroir = serde_json::from_str(r#"{"nom":"n","commande":"c"}"#).unwrap();
        assert!(minimal.outils_coches.is_empty() && minimal.outils_decouverts.is_empty());
    }
}
