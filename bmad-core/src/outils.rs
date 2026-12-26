//! Outils moteur Annexe A (E08 S3 / AD-11/AD-12) — module PUR de validation et de schémas.
//!
//! Règle dure du core (AD-1) : ZÉRO I/O d'écriture ici — ce module TYPÉ et VALIDE, le point
//! d'exécution unique vit dans `bmad-engine/src/outils.rs` (AD-11), atteint uniquement depuis la
//! boucle de dispatch de `tour()`. Deux faces garantissant le même contrat (coût de double
//! maintenance assumé, AD-11) :
//!
//! 1. les specs [`ToolSpecWire`] des 5 outils Annexe A cœur (`read_file`, `glob`,
//!    `write_artifact`, `run_script`, `update_state`) avec leurs schémas JSON publiés au modèle ;
//! 2. les structs d'arguments TYPÉES (`deny_unknown_fields` — champ inconnu = `schema_invalide`,
//!    E08-REQ-06) et les validations pures : confinement lexical racine (`hors_racine`),
//!    préfixe `_bmad-output/` obligatoire à l'écriture (`hors_whitelist_ecriture`), whitelist de
//!    scripts LECTURE audités (AD-12 — chemins relatifs EXACTS des 3 racines) + sous-commandes
//!    `tickets.py` lecture seules (tout le reste = `mutation_interdite`).
//!
//! Sortie : [`valider_appel`] → `Result<ArgumentsValidees, RefusOutil>` avec codes citables —
//! la matrice de refus est testée sur fixtures (tests ci-dessous), zéro disque.
//!
//! Audit AD-12 (lecture-écriture script par script) : verdicts consignés dans les Implementation
//! Notes du plan de story ; [`WHITELIST_SCRIPTS`] ne contient que des scripts LECTURE audités +
//! `tickets.py` (schéma sous-commandes). Tout script à effet d'écriture est EXCLU — la mutation
//! passe par `update_state` (approbation, AD-13) ou `write_artifact`.

use serde::Deserialize;

use crate::wire::{FonctionWire, ToolSpecWire};

// --- Plafonds contractuels (AD-12 — valeurs PROPOSÉES, recalibrage pilote) -------------------------------

/// `read_file` borné 256 KiB — troncature avec marqueur explicite, jamais silencieuse.
pub const PLAFOND_LECTURE_OCTETS: usize = 256 * 1024;
/// `glob` plafonné à 500 entrées — marqueur explicite au-delà.
pub const PLAFOND_GLOB_ENTREES: usize = 500;
/// Sortie stdout d'un script bornée 64 KiB (marqueur de troncature au-delà).
pub const PLAFOND_SCRIPT_STDOUT_OCTETS: usize = 64 * 1024;
/// Sortie stderr d'un script bornée 16 KiB (marqueur de troncature au-delà).
pub const PLAFOND_SCRIPT_STDERR_OCTETS: usize = 16 * 1024;
/// Garde-fou d'arguments : au-delà, `trop_gros` (le fil re-POSTé reste maniable, AD-20).
pub const PLAFOND_ARGUMENTS_OCTETS: usize = 256 * 1024;

/// Marqueur de troncature LECTURE — contractuel : toute troncature porte un marqueur explicite
/// (E08-REQ-10), jamais silencieuse.
pub const MARQUEUR_TRONCATURE_LECTURE: &str = "\n[tronqué : 256 KiB atteints]";
/// Marqueur de troncature GLOB (500e entrée atteinte).
pub const MARQUEUR_TRONCATURE_GLOB: &str = "[tronqué : 500 entrées atteintes]";
/// Marqueur de troncature stdout script.
pub const MARQUEUR_TRONCATURE_SCRIPT_STDOUT: &str = "\n[tronqué : 64 KiB atteints]";
/// Marqueur de troncature stderr script.
pub const MARQUEUR_TRONCATURE_SCRIPT_STDERR: &str = "\n[tronqué : 16 KiB atteints]";

// --- Les 5 outils Annexe A cœur ----------------------------------------------------------------------------

/// Les noms d'outils exposés au modèle — RIGIDEMENT ceux-ci (E08-REQ-03) : jamais d'outil shell
/// générique. Un nom hors liste = refus `schema_invalide` au dispatch.
pub const OUTILS: [&str; 5] = ["read_file", "glob", "write_artifact", "run_script", "update_state"];

/// Les 2 outils WEB (Annexe A révisée, AD-22) — publiés SEULEMENT switch « Recherche web des
/// agents » ACTIVÉ (E13-REQ-01, niveau 1 du zéro émission : le gate de publication ne teste que
/// `actif`, lecture verbatim de la story) ; l'état atteignable « activé sans instance configurée »
/// est couvert au DISPATCH par le refus typé `recherche_desactivee` à message actionnable
/// (voie `bmad-engine::outils::executer_appel_web`) ;
/// noms RÉSERVÉS côté MCP ([`crate::mcp::NOMS_RESERVES_MCP`]) — un serveur MCP ne peut jamais
/// les porter. Exécution : voie dédiée du seam unique ([bmad-engine src/outils.rs], AD-11) ;
/// [`valider_appel`] continue de les REFUSER (défense en profondeur si la voie était sautée).
pub const OUTILS_WEB: [&str; 2] = ["web_search", "fetch_url"];

/// Les specs `tools[]` publiées à CHAQUE POST de la boucle (AD-9) — schémas JSON des arguments
/// typées ci-dessous (double maintenance garantie par la même matrice de refus, AD-11).
pub fn specs_outils() -> Vec<ToolSpecWire> {
    vec![
        ToolSpecWire {
            kind: "function",
            function: FonctionWire {
                name: "read_file".to_owned(),
                description: "Lit un fichier texte du projet (racine projet incluse). Sortie bornée 256 KiB avec marqueur de troncature explicite.".to_owned(),
                parameters: serde_json::json!({
                    "type": "object",
                    "properties": {
                        "chemin": {"type": "string", "description": "Chemin RELATIF au projet (ex. `_bmad-output/x/y.md`)."}
                    },
                    "required": ["chemin"],
                    "additionalProperties": false
                }),
            },
        },
        ToolSpecWire {
            kind: "function",
            function: FonctionWire {
                name: "glob".to_owned(),
                description: "Liste les fichiers du projet correspondant à un motif glob (`*` dans un segment, `**` sur plusieurs segments). Plafond 500 entrées.".to_owned(),
                parameters: serde_json::json!({
                    "type": "object",
                    "properties": {
                        "motif": {"type": "string", "description": "Motif glob, ex. `_bmad-output/**/*.md` ou `docs/*.md`."},
                        "repertoire": {"type": "string", "description": "Répertoire RELATIF de départ (défaut : racine du projet)."}
                    },
                    "required": ["motif"],
                    "additionalProperties": false
                }),
            },
        },
        ToolSpecWire {
            kind: "function",
            function: FonctionWire {
                name: "write_artifact".to_owned(),
                description: "Écrit un artefact sous `_bmad-output/**` uniquement. Sur une cible EXISTANTE (sortie destructrice, AD-13), l'appel attend l'approbation explicite de l'utilisateur ; `resume` (optionnel) explique le geste et est reliné tel quel. Le contenu n'est jamais consigné au ledger.".to_owned(),
                parameters: serde_json::json!({
                    "type": "object",
                    "properties": {
                        "chemin": {"type": "string", "description": "Chemin RELATIF sous `_bmad-output/` (ex. `_bmad-output/docs/prd.md`)."},
                        "contenu": {"type": "string", "description": "Contenu texte de l'artefact."},
                        "resume": {"type": "string", "description": "OPTIONNEL — une phrase expliquant ce geste destructeur ; relayée VERBATIM à l'utilisateur."}
                    },
                    "required": ["chemin", "contenu"],
                    "additionalProperties": false
                }),
            },
        },
        ToolSpecWire {
            kind: "function",
            function: FonctionWire {
                name: "run_script".to_owned(),
                description: "Exécute un script Python LECTURE audité de la whitelist via `uv run` (argv array, jamais un shell). Sorties bornées 64 KiB stdout / 16 KiB stderr.".to_owned(),
                parameters: serde_json::json!({
                    "type": "object",
                    "properties": {
                        "script": {"type": "string", "description": "Chemin RELATIF EXACT d'un script de la whitelist (ex. `_bmad/method/scripts/tickets.py`)."},
                        "args": {"type": "array", "items": {"type": "string"}, "description": "Arguments passés en argv (jamais concaténés en chaîne shell)."}
                    },
                    "required": ["script"],
                    "additionalProperties": false
                }),
            },
        },
        ToolSpecWire {
            kind: "function",
            function: FonctionWire {
                name: "update_state".to_owned(),
                description: "Met à jour l'état d'un ticket du board. Toujours destructeur (AD-13) : la mutation passe par `tickets.py mark` médiatisée par le moteur, après approbation explicite de l'utilisateur ; `resume` (optionnel) explique le geste et est reliné tel quel.".to_owned(),
                parameters: serde_json::json!({
                    "type": "object", "properties": {
                        "dossier": {"type": "string", "description": "Dossier de l'épopée (chemin relatif sous la racine des tickets)."},
                        "ticket": {"type": "string", "description": "Id du ticket."},
                        "etat": {"type": "string", "description": "Nouvel état du ticket."},
                        "resume": {"type": "string", "description": "OPTIONNEL — une phrase expliquant cette mise à jour ; relayée VERBATIM à l'utilisateur."}
                    },
                    "required": ["dossier", "ticket", "etat"],
                    "additionalProperties": false
                }),
            },
        },
    ]
}

// --- Specs des 2 outils web (E13 S1, AD-22 point 5) ------------------------------------------------------------

/// Les specs `tools[]` des 2 outils web — SOURCE UNIQUE des schémas publiés (même discipline
/// AD-11 que [`specs_outils`] : double maintenance schéma/voie-d'exécution garantie par le même
/// contrat). Bornes citées dans les descriptions (AD-22 point 5) : ≤ 10 résultats + marqueur,
/// bloc ≤ 32 KiB + marqueur, timeout 15 s ; `fetch_url` : http(s) seuls, texte seuls,
/// 256 KiB + marqueur, redirections ≤ 3, JAMAIS d'exécution ni d'écriture.
pub fn specs_web() -> Vec<ToolSpecWire> {
    vec![
        ToolSpecWire {
            kind: "function",
            function: FonctionWire {
                name: "web_search".to_owned(),
                description: "Recherche web via l'instance SearXNG locale configurée (sans clé, opt-in). ≤ 10 résultats (marqueur explicite au-delà), titre/URL/extrait tronqués — le HTML complet n'entre jamais au fil. Timeout 15 s. Résultat marqué contenu externe non fiable.".to_owned(),
                parameters: serde_json::json!({
                    "type": "object",
                    "properties": {
                        "requete": {"type": "string", "description": "La requête de recherche."},
                        "categories": {"type": "string", "description": "OPTIONNEL — catégories SearXNG (ex. `general`, `images`, `news`)."},
                        "language": {"type": "string", "description": "OPTIONNEL — langue des résultats (ex. `fr`)."},
                        "pageno": {"type": "integer", "description": "OPTIONNEL — numéro de page de résultats (à partir de 1)."}
                    },
                    "required": ["requete"],
                    "additionalProperties": false
                }),
            },
        },
        ToolSpecWire {
            kind: "function",
            function: FonctionWire {
                name: "fetch_url".to_owned(),
                description: "Récupère une URL http/https en TEXTE SEUL — schémas http(s) seuls (`file://` refusé), types `text/*` et `application/json` seuls (binaire refusé), redirections ≤ 3, corps borné 256 KiB avec marqueur de troncature explicite. N'exécute JAMAIS et n'écrit JAMAIS rien — le résultat est du texte au fil, marqué contenu externe non fiable.".to_owned(),
                parameters: serde_json::json!({
                    "type": "object",
                    "properties": {
                        "url": {"type": "string", "description": "URL http(s) à récupérer en texte seul."}
                    },
                    "required": ["url"],
                    "additionalProperties": false
                }),
            },
        },
    ]
}

// --- Refus typés (codes citables au ledger et au modèle) ----------------------------------------------------

/// Un refus de garde-fou — TOUJOURS tracé (`tool_result`) et rendu au modèle comme résultat
/// d'outil (E08-REQ-09), JAMAIS exécuté. Le `code` est citable (turn-independent).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RefusOutil {
    /// Chemin résolvant hors de la racine projet (E08-REQ-04).
    HorsRacine { message: String },
    /// Écriture hors `_bmad-output/**` (E08-REQ-05).
    HorsWhitelistEcriture { message: String },
    /// Arguments à champ inconnu ou schéma invalide (E08-REQ-06) ; nom d'outil hors whitelist.
    SchemaInvalide { message: String },
    /// Script hors whitelist des chemins relatifs exacts audités (E08-REQ-07/08).
    ScriptNonWhiteliste { message: String },
    /// `tickets.py` hors sous-commandes lecture (E08-REQ-08).
    MutationInterdite { message: String },
    /// Arguments au-delà du plafond (garde de fil re-POSTé, AD-20).
    TropGros { message: String },
}

impl RefusOutil {
    /// Code citable (`tool_result.cause`).
    pub fn code(&self) -> &'static str {
        match self {
            RefusOutil::HorsRacine { .. } => "hors_racine",
            RefusOutil::HorsWhitelistEcriture { .. } => "hors_whitelist_ecriture",
            RefusOutil::SchemaInvalide { .. } => "schema_invalide",
            RefusOutil::ScriptNonWhiteliste { .. } => "script_non_whiteliste",
            RefusOutil::MutationInterdite { .. } => "mutation_interdite",
            RefusOutil::TropGros { .. } => "trop_gros",
        }
    }

    /// Message lisible (rendu au modèle + `extrait` du `tool_result` — une ligne bornée).
    pub fn message(&self) -> String {
        match self {
            RefusOutil::HorsRacine { message } => message.clone(),
            RefusOutil::HorsWhitelistEcriture { message } => message.clone(),
            RefusOutil::SchemaInvalide { message } => message.clone(),
            RefusOutil::ScriptNonWhiteliste { message } => message.clone(),
            RefusOutil::MutationInterdite { message } => message.clone(),
            RefusOutil::TropGros { message } => message.clone(),
        }
    }

    /// Texte rendu au modèle comme résultat d'outil (E08-REQ-09 : jamais un silence — le
    /// protocole OpenAI exige un message `role:"tool"` par tool call, refus compris).
    pub fn texte_pour_modele(&self) -> String {
        format!("refus ({}): {}", self.code(), self.message())
    }
}

// --- Arguments typées (schéma publié au modèle ↔ validation réelle) ------------------------------------------

/// `read_file` — un chemin relatif confinés à la racine.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArgsReadFile {
    pub chemin: String,
}

/// `glob` — motif + répertoire de départ optionnel (défaut : racine).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArgsGlob {
    pub motif: String,
    #[serde(default)]
    pub repertoire: Option<String>,
}

/// `write_artifact` — chemin sous `_bmad-output/**` + contenu + `resume` OPTIONNEL (décision B
/// E08 S4 : additif au schéma publié, hors `required` — le modèle peut expliquer son geste
/// destructeur ; le moteur le relie VERBATIM dans `ApprobationRequise.resume`).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArgsWriteArtifact {
    pub chemin: String,
    pub contenu: String,
    #[serde(default)]
    pub resume: Option<String>,
}

/// `run_script` — script whitelisté + argv array (jamais une chaîne shell).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArgsRunScript {
    pub script: String,
    #[serde(default)]
    pub args: Vec<String>,
}

/// `update_state` — mutation ticket tree (toujours destructrice, AD-13 ; S4 : suspension
/// `ApprobationRequise` côté moteur, exécution médiatisée via `tickets.py mark`). `resume`
/// OPTIONNEL (décision B E08 S4 — relayé verbatim).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArgsUpdateState {
    pub dossier: String,
    pub ticket: String,
    pub etat: String,
    #[serde(default)]
    pub resume: Option<String>,
}

/// Les arguments VALIDÉS d'un appel — prêts pour le point d'exécution unique (`bmad-engine`).
/// En S4 la validation pure n'émet PLUS de refus d'approbation : `update_state` valide en
/// [`ArgumentsValidees::MettreAJour`] et le CLASSIFICATEUR destructeur côté moteur décide de la
/// suspension [`ApprobationRequise`](bmad_engine) (AD-13/S4). `resume` (décision B) est porté
/// tel que vu — le moteur le relie verbatim ou synthétise un repli honnête par kind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArgumentsValidees {
    /// Chemin RELATIF canonique (lexical) de la racine, confinement déjà vérifié.
    LectureChemin { chemin: String },
    /// Glob : répertoire relatif (défaut `""` = racine) + motif.
    Glob { repertoire: String, motif: String },
    /// Écriture confinée sous `_bmad-output/` ; contenu JAMAIS au ledger. Destructeur si la
    /// cible existe déjà au disque (classificateur côté moteur).
    EcrireArtefact { chemin: String, contenu: String, resume: Option<String> },
    /// Script whitelisté (chemin relatif exact) + argv validés.
    Script { script: String, argv: Vec<String> },
    /// Mise à jour d'état de ticket — TOUJOURS destructrice (AD-13) : exécution médiatisée par
    /// le moteur via `tickets.py mark` (argv fixé), après approbation explicite (S4).
    MettreAJour { dossier: String, ticket: String, etat: String, resume: Option<String> },
}

// --- Confinement lexical (pur — le point d'exécution re-canonise au disque, défense en profondeur) ------------

/// Confinement LEXICAL pur : résout `chemin` contre la racine du projet et le rend relatif
/// normalisé (composants `.`/`` aplatis, `..` absorbés). Hors racine (absorption `..` au-delà de
/// la racine), absolu, vide ou NUL → [`RefusOutil::HorsRacine`]. Zéro I/O : la canonisation
/// système (symlinks) est faite au point d'exécution, qui re-vérifie `starts_with(racine)`.
pub fn confiner(chemin: &str) -> Result<String, RefusOutil> {
    let invalide = |m: &str| RefusOutil::HorsRacine { message: format!("chemin refusé ({m}) : {chemin:?}") };
    if chemin.is_empty() || chemin.contains('\0') {
        return Err(invalide("vide ou NUL"));
    }
    if chemin.starts_with('/') {
        return Err(invalide("absolu"));
    }
    let mut empile: Vec<&str> = Vec::new();
    for composant in chemin.split('/') {
        match composant {
            "" | "." => {}
            ".." => {
                if empile.is_empty() {
                    return Err(invalide("sort de la racine par `..`"));
                }
                empile.pop();
            }
            autre => empile.push(autre),
        }
    }
    if empile.is_empty() {
        return Err(invalide("racine seule — un fichier est attendu"));
    }
    Ok(empile.join("/"))
}

/// Confinement + préfixe `_bmad-output/` OBLIGATOIRE à l'écriture (E08-REQ-05).
pub fn confiner_ecriture(chemin: &str) -> Result<String, RefusOutil> {
    let confine = confiner(chemin)?;
    if !confine.starts_with("_bmad-output/") {
        return Err(RefusOutil::HorsWhitelistEcriture {
            message: format!("l'écriture est limitée à `_bmad-output/**` — refusé : {chemin:?}"),
        });
    }
    Ok(confine)
}

// --- Whitelist scripts (AD-12 — audit LECTURE consigné dans les Implementation Notes du plan) -------------------

/// La whitelist de production : chemins RELATIFS EXACTS des scripts LECTURE audités sous les 3
/// racines (`_bmad/scripts/`, `_bmad/method/scripts/`, `.agents/skills/*/scripts/`) + `tickets.py`
/// (restreint aux sous-commandes lecture par schéma — [`SUBCOMMANDES_TICKETS_LECTURE`]).
/// Chaque entrée a été lue une fois (audit AD-12, verdicts en Implementation Notes) ; tout script
/// à effet d'écriture — même derrière un flag — est EXCLU (`render_skill.py`, `detect_env.py`,
/// `list_templates.py`, `setup.py`, `migrate_v6.py`, `stamp_release.py`, `startup_check.py`,
/// `modules.py`, `validate_manifests.py`, `memlog.py`, `ideas.py`, `brain.py`, `recon_kit.py`,
/// `party_memory.py`, `founder_numbers.py`, `convert_cases.py`, `eval_common.py`, `run_evals.py`,
/// `run_matrix.py`, `run_triggers.py`, `shard_tool.py`, `init_skill.py`, `process_template.py`…).
/// Les tests d'intégration (racine temp) surchargent cette liste via `OptionsMoteur`.
pub const WHITELIST_SCRIPTS: &[&str] = &[
    // `_bmad/scripts/` — LECTURE audités.
    "_bmad/scripts/bmod_utils.py",
    "_bmad/scripts/config_utils.py",
    "_bmad/scripts/frontmatter.py",
    "_bmad/scripts/knowledge.py",
    "_bmad/scripts/resolve_config.py",
    "_bmad/scripts/resolve_customization.py",
    "_bmad/scripts/roster.py",
    "_bmad/scripts/setup_check.py",
    // `_bmad/method/scripts/` — LECTURE audités + tickets.py (schéma sous-commandes).
    "_bmad/method/scripts/frontmatter.py",
    "_bmad/method/scripts/spec_lint.py",
    "_bmad/method/scripts/tickets.py",
    // `.agents/skills/bmad/scripts/` — LECTURE audités (mêmes fichiers que `_bmad/scripts/`).
    ".agents/skills/bmad/scripts/bmod_utils.py",
    ".agents/skills/bmad/scripts/config_utils.py",
    ".agents/skills/bmad/scripts/frontmatter.py",
    ".agents/skills/bmad/scripts/knowledge.py",
    ".agents/skills/bmad/scripts/resolve_config.py",
    ".agents/skills/bmad/scripts/resolve_customization.py",
    ".agents/skills/bmad/scripts/roster.py",
    ".agents/skills/bmad/scripts/setup_check.py",
    // Scripts LECTURE des autres skills installés.
    ".agents/skills/bmad-advanced-elicitation/scripts/pick_methods.py",
    ".agents/skills/bmad-agent-po/scripts/frontmatter.py",
    ".agents/skills/bmad-agent-po/scripts/read_store.py",
    ".agents/skills/bmad-brainstorming/scripts/frontmatter.py",
    ".agents/skills/bmad-creative-agent-director/scripts/creative_lint.py",
    ".agents/skills/bmad-creative-agent-director/scripts/frontmatter.py",
    ".agents/skills/bmad-customize/scripts/frontmatter.py",
    ".agents/skills/bmad-customize/scripts/list_customizable_skills.py",
    ".agents/skills/bmad-deep-recon/scripts/frontmatter.py",
    ".agents/skills/bmad-eval/scripts/aggregate_benchmark.py",
    ".agents/skills/bmad-eval/scripts/frontmatter.py",
    ".agents/skills/bmad-facilitate/scripts/frontmatter.py",
    ".agents/skills/bmad-facilitate/scripts/progress.py",
    // Délègue aux résolveurs LECTURE audités (resolve_config/resolve_customization) en subprocess.
    ".agents/skills/bmad-forge-idea/scripts/resolve_personas.py",
    ".agents/skills/bmad-party-mode/scripts/resolve_party.py",
    // git en lecture seule (`git log`) — aucun sous-commande git d'écriture.
    ".agents/skills/bmad-retrospective/scripts/git_evidence.py",
    ".agents/skills/bmad-shard-pro/scripts/frontmatter.py",
    ".agents/skills/bmad-toolsmith/scripts/count_tokens.py",
    ".agents/skills/bmad-toolsmith/scripts/cut_check.py",
    ".agents/skills/bmad-toolsmith/scripts/frontmatter.py",
    ".agents/skills/bmad-toolsmith/scripts/prepass.py",
    ".agents/skills/bmad-toolsmith/scripts/registry.py",
    ".agents/skills/bmad-toolsmith/scripts/scan_config_reads.py",
    ".agents/skills/bmad-toolsmith/scripts/scan_legacy_module.py",
    ".agents/skills/bmad-toolsmith/scripts/scan_paths.py",
    ".agents/skills/bmad-toolsmith/scripts/scan_scripts.py",
    ".agents/skills/bmad-toolsmith/scripts/validate_bmod.py",
    ".agents/skills/bmod-method/scripts/frontmatter.py",
    ".agents/skills/bmod-method/scripts/spec_lint.py",
    ".agents/skills/bmod-method/scripts/tickets.py",
];

/// Les sous-commandes `tickets.py` de LECTURE autorisées (E08-REQ-08) ; TOUTES les autres
/// (`pull`/`mark`/`move`/`add`/`note`/`mirror` et toute inconnue) → `mutation_interdite`.
pub const SUBCOMMANDES_TICKETS_LECTURE: &[&str] = &["next", "status", "trace", "find", "body"];

/// Vrai si le script (chemin relatif confiné) est un `tickets.py` de la whitelist — restreint aux
/// sous-commandes lecture par schéma.
pub fn est_tickets_py(script: &str) -> bool {
    script.ends_with("/tickets.py") || script == "tickets.py"
}

// --- Validation pure d'un appel soumis au dispatch (E08-REQ-06) ------------------------------------------------

/// Valide UN appel soumis au dispatch : nom dans les 5 outils, arguments JSON parsés par la
/// struct typée (`deny_unknown_fields`), confinement, whitelist scripts, sous-commandes
/// `tickets.py`. Sortie : arguments validées ou refus typé citable — JAMAIS d'exécution ici.
///
/// `whitelist_scripts` : la whitelist de référence (production = [`WHITELIST_SCRIPTS`] ; les
/// tests surchargent via `OptionsMoteur`, idiom `idle_par_frame`).
pub fn valider_appel(nom: &str, arguments_bruts: &str, whitelist_scripts: &[&str]) -> Result<ArgumentsValidees, RefusOutil> {
    if !OUTILS.contains(&nom) {
        return Err(RefusOutil::SchemaInvalide {
            message: format!("outil inconnu {nom:?} — seuls read_file, glob, write_artifact, run_script et update_state existent"),
        });
    }
    if arguments_bruts.len() > PLAFOND_ARGUMENTS_OCTETS {
        return Err(RefusOutil::TropGros {
            message: format!("arguments au-delà de {} octets", PLAFOND_ARGUMENTS_OCTETS),
        });
    }
    match nom {
        "read_file" => {
            let args: ArgsReadFile = parser(arguments_bruts)?;
            Ok(ArgumentsValidees::LectureChemin { chemin: confiner(&args.chemin)? })
        }
        "glob" => {
            let args: ArgsGlob = parser(arguments_bruts)?;
            let repertoire = match &args.repertoire {
                Some(r) if r.is_empty() || r == "." => String::new(),
                Some(r) => confiner(r)?,
                None => String::new(),
            };
            if args.motif.is_empty() || args.motif.contains('\0') {
                return Err(RefusOutil::SchemaInvalide { message: "motif glob vide ou NUL".to_owned() });
            }
            Ok(ArgumentsValidees::Glob { repertoire, motif: args.motif })
        }
        "write_artifact" => {
            let args: ArgsWriteArtifact = parser(arguments_bruts)?;
            Ok(ArgumentsValidees::EcrireArtefact {
                chemin: confiner_ecriture(&args.chemin)?,
                contenu: args.contenu,
                resume: args.resume,
            })
        }
        "run_script" => {
            let args: ArgsRunScript = parser(arguments_bruts)?;
            let confine = confiner(&args.script)?;
            if !confine.ends_with(".py") {
                return Err(RefusOutil::ScriptNonWhiteliste {
                    message: format!("les scripts whitelistés portent l'extension `.py` — refusé : {:?}", args.script),
                });
            }
            if !whitelist_scripts.iter().any(|s| *s == confine) {
                return Err(RefusOutil::ScriptNonWhiteliste {
                    message: format!("{:?} n'est pas un script LECTURE de la whitelist auditée", args.script),
                });
            }
            if est_tickets_py(&confine) {
                let Some(sous_commande) = args.args.first() else {
                    return Err(RefusOutil::SchemaInvalide { message: "tickets.py exige une sous-commande".to_owned() });
                };
                if !SUBCOMMANDES_TICKETS_LECTURE.contains(&sous_commande.as_str()) {
                    return Err(RefusOutil::MutationInterdite {
                        message: format!(
                            "tickets.py n'exécute que les sous-commandes lecture {} — refusé : {sous_commande:?}",
                            SUBCOMMANDES_TICKETS_LECTURE.join("/")
                        ),
                    });
                }
            }
            for (i, arg) in args.args.iter().enumerate() {
                if arg.contains('\0') {
                    return Err(RefusOutil::SchemaInvalide { message: format!("argument argv[{i}] contient un NUL") });
                }
            }
            Ok(ArgumentsValidees::Script { script: confine, argv: args.args })
        }
        // `update_state` : destructeur TOUJOURS (AD-13) — mais la validation PURE ne refuse plus
        // (S4) : elle valide en `MettreAJour` ; le classificateur destructeur côté moteur suspend
        // l'appel (`ApprobationRequise`) et l'exécute médiatisé via `tickets.py mark` après
        // approbation explicite. Le modèle n'écrit JAMAIS le ledger (AD-4).
        "update_state" => {
            let args: ArgsUpdateState = parser(arguments_bruts)?;
            Ok(ArgumentsValidees::MettreAJour { dossier: args.dossier, ticket: args.ticket, etat: args.etat, resume: args.resume })
        }
        _ => unreachable!("OUTILS garde le nom"),
    }
}

/// Parse défensif d'arguments JSON par la struct typée — tout échec (JSON invalide, champ
/// inconnu, type faux) = `schema_invalide` citable avec le message serde (E08-REQ-06).
fn parser<T: serde::de::DeserializeOwned>(brut: &str) -> Result<T, RefusOutil> {
    serde_json::from_str::<T>(brut).map_err(|e| RefusOutil::SchemaInvalide { message: format!("arguments invalides : {e}") })
}

/// La `cible` citable d'un appel pour le ledger (`tool_call.cible`) — chemin confiné lexiquement
/// ou argv joiné en texte (« every command leaves as text »), tracée AVANT exécution ; repli
/// honnête sur le brut tronqué si les arguments ne parsent pas (le refus `schema_invalide` est
/// tracé avec sa cible brute) — SAUF pour `write_artifact`, dont les arguments portent du
/// CONTENU : jamais de brut au ledger (E08-REQ-19/AD-14), placeholder masqué à la place.
pub fn cible_pour_ledger(nom: &str, arguments_bruts: &str) -> String {
    let brut = serde_json::from_str::<serde_json::Value>(arguments_bruts).ok();
    let champ = |cle: &str| brut.as_ref().and_then(|v| v.get(cle)).and_then(|c| c.as_str()).map(str::to_owned);
    let texte = match nom {
        "read_file" | "write_artifact" => champ("chemin"),
        "glob" => match (champ("repertoire"), champ("motif")) {
            (Some(r), Some(m)) => Some(format!("{r}/{m}")),
            (None, Some(m)) => Some(m),
            _ => None,
        },
        "run_script" => match champ("script") {
            Some(script) => {
                let args = brut.as_ref().and_then(|v| v.get("args")).and_then(|a| a.as_array());
                match args {
                    Some(liste) => {
                        let joint: Vec<String> = liste.iter().filter_map(|a| a.as_str()).map(str::to_owned).collect();
                        Some(std::iter::once(script).chain(joint).collect::<Vec<String>>().join(" "))
                    }
                    None => Some(script),
                }
            }
            None => None,
        },
        "update_state" => match (champ("dossier"), champ("ticket"), champ("etat")) {
            (Some(d), Some(t), Some(e)) => Some(format!("{d} #{t} → {e}")),
            _ => None,
        },
        _ => None,
    };
    match texte {
        Some(t) => t,
        // E08-REQ-19/AD-14 : `write_artifact` porte du CONTENU — ses arguments bruts ne
        // retombent JAMAIS au ledger, même tronqués : placeholder masqué.
        None if nom == "write_artifact" => "write_artifact <arguments illisibles>".to_owned(),
        None => {
            let tronqué: String = arguments_bruts.chars().take(200).collect();
            format!("{nom} {arguments:?}", arguments = tronqué)
        }
    }
}

// --- Tests : matrice de refus sur fixtures (zéro I/O, zéro disque) ------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    const WL: &[&str] = WHITELIST_SCRIPTS;

    fn valider(nom: &str, args: serde_json::Value) -> Result<ArgumentsValidees, RefusOutil> {
        valider_appel(nom, &args.to_string(), WL)
    }

    /// E08-REQ-03 : les 5 outils Annexe A sont exposés, aucun autre ; schémas présents.
    #[test]
    fn specs_cinq_outils_annexe_a() {
        let specs = specs_outils();
        let noms: Vec<&str> = specs.iter().map(|s| s.function.name.as_str()).collect();
        assert_eq!(noms, vec!["read_file", "glob", "write_artifact", "run_script", "update_state"]);
        for spec in &specs {
            assert_eq!(spec.kind, "function");
            assert!(spec.function.parameters.get("properties").is_some());
            assert!(!spec.function.description.is_empty());
        }
    }

    /// E13 S1 (AD-22 point 5) — les 2 outils web : noms EXACTEMENT [`OUTILS_WEB`], schémas
    /// présents, `requete`/`url` requis, bornes citées aux descriptions (source unique des
    /// schémas publiés — même discipline que [`specs_outils`], AD-11). Défense en profondeur :
    /// [`valider_appel`] (cœur PUR) refuse TOUJOURS ces noms — la voie web vit dans le seam.
    #[test]
    fn specs_web_deux_outils() {
        let specs = specs_web();
        let noms: Vec<&str> = specs.iter().map(|s| s.function.name.as_str()).collect();
        assert_eq!(noms, OUTILS_WEB.to_vec());
        for spec in &specs {
            assert_eq!(spec.kind, "function");
            assert!(!spec.function.description.is_empty());
            assert!(spec.function.parameters.get("properties").is_some());
            assert_eq!(spec.function.parameters["additionalProperties"], serde_json::json!(false));
        }
        let recherche = &specs[0].function.parameters;
        assert_eq!(recherche["required"], serde_json::json!(["requete"]));
        assert!(recherche["properties"].get("categories").is_some());
        assert!(recherche["properties"].get("language").is_some());
        assert!(recherche["properties"].get("pageno").is_some());
        let fetch = &specs[1].function.parameters;
        assert_eq!(fetch["required"], serde_json::json!(["url"]));
        // Les bornes AD-22 pt 5 sont CITÉES aux descriptions (contrat lisible par le modèle).
        assert!(specs[0].function.description.contains("10"), "borne résultats citée");
        assert!(specs[1].function.description.contains("256"), "borne corps citée");
        // Défense en profondeur : le cœur PUR refuse ces noms (la voie web passe AVANT, comme
        // la voie MCP — idiomme `executer_appel`).
        assert_eq!(valider_appel("web_search", "{}", WL).unwrap_err().code(), "schema_invalide");
        assert_eq!(valider_appel("fetch_url", "{}", WL).unwrap_err().code(), "schema_invalide");
    }

    /// Nom hors whitelist → schema_invalide (jamais d'outil shell générique, E08-REQ-03).
    #[test]
    fn refus_outil_inconnu() {
        let refus = valider_appel("bash", "{}", WL).unwrap_err();
        assert_eq!(refus.code(), "schema_invalide");
    }

    /// E08-REQ-06 : champ inconnu / schéma invalide → schema_invalide.
    #[test]
    fn refus_schema_invalide() {
        let refus = valider("read_file", serde_json::json!({"chemin": "a.md", "flag:": true})).unwrap_err();
        assert_eq!(refus.code(), "schema_invalide", "deny_unknown_fields : champ inconnu refusé");
        let refus = valider("read_file", serde_json::json!({})).unwrap_err();
        assert_eq!(refus.code(), "schema_invalide", "champ requis absent");
        let refus = valider("run_script", serde_json::json!({"script": "x.py", "args": "pas-un-tableau"})).unwrap_err();
        assert_eq!(refus.code(), "schema_invalide");
        assert!(valider_appel("read_file", "pas du json", WL).is_err(), "JSON brut invalide");
    }

    /// E08-REQ-04 : chemin hors racine (absolu, `..` fugueur) → hors_racine.
    #[test]
    fn refus_hors_racine() {
        for chemin in ["/etc/passwd", "../../etc/passwd", "docs/../../../secret", "../x"] {
            let refus = valider("read_file", serde_json::json!({"chemin": chemin})).unwrap_err();
            assert_eq!(refus.code(), "hors_racine", "{chemin}");
        }
        // Confinement nominal : `..` interne absorbé, normalisation POSIX.
        assert_eq!(confiner("docs/../_bmad-output/a.md").unwrap(), "_bmad-output/a.md");
        assert_eq!(confiner("./a/./b").unwrap(), "a/b");
    }

    /// E08-REQ-05 : écriture hors `_bmad-output/**` → hors_whitelist_ecriture.
    #[test]
    fn refus_hors_whitelist_ecriture() {
        for chemin in ["src/main.rs", "_bmad/scripts/x.py", ".agents/skills/a/SKILL.md", "_bmad-output-x/a.md"] {
            let refus = valider("write_artifact", serde_json::json!({"chemin": chemin, "contenu": "x"})).unwrap_err();
            assert_eq!(refus.code(), "hors_whitelist_ecriture", "{chemin}");
        }
        assert_eq!(confiner_ecriture("_bmad-output/docs/prd.md").unwrap(), "_bmad-output/docs/prd.md");
    }

    /// E08-REQ-07/08 : script hors whitelist → script_non_whiteliste ; extension non `.py` refusée.
    #[test]
    fn refus_script_non_whiteliste() {
        let refus = valider("run_script", serde_json::json!({"script": "_bmad/scripts/render_skill.py"})).unwrap_err();
        assert_eq!(refus.code(), "script_non_whiteliste", "mutateur EXCLU de la whitelist (audit AD-12)");
        let refus = valider("run_script", serde_json::json!({"script": "outillage/inconnu.py"})).unwrap_err();
        assert_eq!(refus.code(), "script_non_whiteliste");
        let refus = valider("run_script", serde_json::json!({"script": "_bmad/scripts/knowledge.sh"})).unwrap_err();
        assert_eq!(refus.code(), "script_non_whiteliste", "extension `.py` seule");
        // Whitelist de test surchargée (idiom OptionsMoteur) : entrée exacte acceptée.
        assert!(valider_appel("run_script", r#"{"script":"script_test.py"}"#, &["script_test.py"]).is_ok());
    }

    /// E08-REQ-08 : `tickets.py` hors sous-commandes lecture → mutation_interdite.
    #[test]
    fn refus_tickets_py_mutation() {
        for sous in ["mark", "pull", "move", "add", "note", "mirror", "brate"] {
            let refus = valider(
                "run_script",
                serde_json::json!({"script": "_bmad/method/scripts/tickets.py", "args": [sous, "x"]}),
            )
            .unwrap_err();
            assert_eq!(refus.code(), "mutation_interdite", "{sous}");
        }
        let refus =
            valider("run_script", serde_json::json!({"script": "_bmad/method/scripts/tickets.py"})).unwrap_err();
        assert_eq!(refus.code(), "schema_invalide", "sous-commande exigée");
        // Sous-commandes lecture seules acceptées.
        for sous in ["next", "status", "trace", "find", "body"] {
            assert!(
                valider("run_script", serde_json::json!({"script": "_bmad/method/scripts/tickets.py", "args": [sous]})).is_ok(),
                "{sous}"
            );
        }
    }

    /// AD-13 en S4 : `update_state` VALIDE en `MettreAJour` — le refus d'approbation n'existe
    /// plus dans la validation pure (la suspension `ApprobationRequise` vit côté moteur) ; le
    /// schéma passe TOUJOURS avant (champ requis absent = schema_invalide).
    #[test]
    fn update_state_valide_mettre_a_jour() {
        assert_eq!(
            valider("update_state", serde_json::json!({"dossier": "e1", "ticket": "3", "etat": "done"})).unwrap(),
            ArgumentsValidees::MettreAJour {
                dossier: "e1".to_owned(),
                ticket: "3".to_owned(),
                etat: "done".to_owned(),
                resume: None,
            }
        );
        // Décision B (E08 S4) : `resume` OPTIONNEL, relu tel quel dans les arguments validées.
        assert_eq!(
            valider("update_state", serde_json::json!({"dossier": "e1", "ticket": "3", "etat": "done", "resume": "je passe le ticket en done"})).unwrap(),
            ArgumentsValidees::MettreAJour {
                dossier: "e1".to_owned(),
                ticket: "3".to_owned(),
                etat: "done".to_owned(),
                resume: Some("je passe le ticket en done".to_owned()),
            }
        );
        let refus = valider("update_state", serde_json::json!({"dossier": "e1"})).unwrap_err();
        assert_eq!(refus.code(), "schema_invalide", "le schéma passe avant tout");
    }

    /// Nominal : arguments validées pour les 4 outils exécutables.
    #[test]
    fn validation_nominales() {
        assert_eq!(
            valider("read_file", serde_json::json!({"chemin": "_bmad-output/chat/x.jsonl"})).unwrap(),
            ArgumentsValidees::LectureChemin { chemin: "_bmad-output/chat/x.jsonl".to_owned() }
        );
        assert_eq!(
            valider("glob", serde_json::json!({"motif": "**/*.md"})).unwrap(),
            ArgumentsValidees::Glob { repertoire: String::new(), motif: "**/*.md".to_owned() }
        );
        assert_eq!(
            valider("write_artifact", serde_json::json!({"chemin": "_bmad-output/a/b.md", "contenu": "texte"})).unwrap(),
            ArgumentsValidees::EcrireArtefact { chemin: "_bmad-output/a/b.md".to_owned(), contenu: "texte".to_owned(), resume: None }
        );
        // Décision B (E08 S4) : `resume` optionnel sur `write_artifact` aussi.
        assert_eq!(
            valider("write_artifact", serde_json::json!({"chemin": "_bmad-output/a/b.md", "contenu": "texte", "resume": "rafraîchis la note"})).unwrap(),
            ArgumentsValidees::EcrireArtefact {
                chemin: "_bmad-output/a/b.md".to_owned(),
                contenu: "texte".to_owned(),
                resume: Some("rafraîchis la note".to_owned()),
            }
        );
        assert_eq!(
            valider("run_script", serde_json::json!({"script": "_bmad/scripts/knowledge.py", "args": ["--json"]})).unwrap(),
            ArgumentsValidees::Script { script: "_bmad/scripts/knowledge.py".to_owned(), argv: vec!["--json".to_owned()] }
        );
    }

    /// `trop_gros` : arguments au-delà du plafond (garde de fil re-POSTé, AD-20).
    #[test]
    fn refus_trop_gros() {
        let gros = "x".repeat(PLAFOND_ARGUMENTS_OCTETS + 1);
        let refus = valider_appel("write_artifact", &format!(r#"{{"chemin":"_bmad-output/a.md","contenu":"{gros}"}}"#), WL).unwrap_err();
        assert_eq!(refus.code(), "trop_gros");
    }

    /// Cible ledger citable : chemin, argv joiné en texte (« every command leaves as text »),
    /// repli honnête sur le brut tronqué si arguments illisibles.
    #[test]
    fn cible_ledger_texte() {
        assert_eq!(cible_pour_ledger("read_file", r#"{"chemin":"docs/a.md"}"#), "docs/a.md");
        assert_eq!(
            cible_pour_ledger("run_script", r#"{"script":"a.py","args":["x","y"]}"#),
            "a.py x y"
        );
        assert_eq!(cible_pour_ledger("update_state", r#"{"dossier":"e","ticket":"3","etat":"done"}"#), "e #3 → done");
        assert!(cible_pour_ledger("read_file", "pas du json").starts_with("read_file"));
    }

    /// E08-REQ-19/AD-14 : JSON valide SANS `chemin` → `schema_invalide` tracé côté appelant, mais
    /// la cible ledger ne contient JAMAIS un fragment du contenu — placeholder masqué.
    #[test]
    fn cible_write_artifact_illisible_jamais_de_brut_au_ledger() {
        let cible = cible_pour_ledger("write_artifact", r#"{"contenu":"FRAGMENT-SECRET-DU-CONTENU"}"#);
        assert!(!cible.contains("FRAGMENT-SECRET-DU-CONTENU"), "contenu jamais au ledger via la cible");
        assert_eq!(cible, "write_artifact <arguments illisibles>");
        // Les autres outils gardent le repli brut tronqué (honnête, sans contenu sensible).
        assert!(cible_pour_ledger("glob", r#"{"repertoire":123}"#).starts_with("glob"));
    }

    /// Whitelist de production : chaque entrée est un chemin relatif `.py` sous les 3 racines,
    /// confined (aucune entrée absolute ni fugueuse), sans doublon.
    #[test]
    fn whitelist_production_saine() {
        let mut vue = std::collections::HashSet::new();
        for entree in WHITELIST_SCRIPTS {
            assert!(entree.ends_with(".py"), "{entree}");
            assert!(
                entree.starts_with("_bmad/scripts/")
                    || entree.starts_with("_bmad/method/scripts/")
                    || entree.starts_with(".agents/skills/"),
                "racine attendue — {entree}"
            );
            assert_eq!(confiner(entree).unwrap(), *entree, "chaque entrée est confinée — {entree}");
            assert!(vue.insert(*entree), "doublon — {entree}");
        }
        // Les mutateurs attendus de l'audit sont ABSENTS (blocage story s'ils figuraient).
        for muet in ["render_skill.py", "detect_env.py", "list_templates.py", "setup.py", "migrate_v6.py"] {
            assert!(!WHITELIST_SCRIPTS.iter().any(|e| e.ends_with(muet)), "{muet} doit être EXCLU");
        }
    }
}
