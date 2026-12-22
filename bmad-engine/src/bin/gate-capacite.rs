//! `gate-capacite` — LE geste explicite du gate capacité (E07, INV-1) : binaire autonome qui
//! évalue le modèle configuré tel quel et n'écrit un verdict QUE si l'évaluation se termine.
//!
//! Résolution de la configuration (Design Notes — question de Gilles « les réglages ne sont pas
//! lisibles ? » → hybride validé à l'approbation) :
//!
//! 1. DÉFAUT = la config app en LECTURE seule (`$XDG_CONFIG_HOME/bma-studio/config.toml`, repli
//!    `~/.config/`) via [`bmad_engine::gate::config_app_lue`] — le modèle configuré y est évalué
//!    tel quel. Fichier absent/corrompu : défauts figés (URL `localhost:1234/v1`, timeout 30).
//! 2. Surcharges CLI optionnelles : `--url`, `--modele`, `--cle`, `--timeout-s`.
//!
//! `--modele` sans valeur résolue ⇒ erreur honnête exit ≠ 2, JAMAIS d'évaluation aveugle.
//! Échec transport/corpus ⇒ cause typée en stderr, exit ≠ 0/1, AUCUN verdict écrit (« jamais
//! testé » reste jamais testé ; le verdict précédent fait foi). Verdict écrit seulement à
//! complétion : `<racine>/_bmad-output/gate-capacite/<modele-slug>.json` (INV-3).

use std::path::PathBuf;
use std::process::ExitCode;

/// Surcharges CLI optionnelles (toutes `None` = défauts de la config app).
#[derive(Default)]
struct Surcharges {
    url: Option<String>,
    modele: Option<String>,
    cle: Option<String>,
    timeout_s: Option<u64>,
    racine: Option<PathBuf>,
    corpus: Option<PathBuf>,
}

/// Parse les surcharges CLI. `Ok(None)` = aide demandée (déjà affichée) ; `Err(exit 2)` = valeur
/// manquante ou invalide — échec HONNÊTE : une surcharge explicite n'est JAMAIS échangée en
/// silence contre le défaut app (le verdict serait attribué au mauvais serveur/modèle).
fn lire_surcharges(args: &[String]) -> Result<Option<Surcharges>, ExitCode> {
    let mut s = Surcharges::default();
    let mut i = 0;
    while i < args.len() {
        // La valeur du drapeau : argument suivant OBLIGATOIRE, sinon exit 2 citable.
        let valeur = |i: &mut usize, drapeau: &str| -> Result<String, ExitCode> {
            *i += 1;
            args.get(*i).cloned().ok_or_else(|| {
                eprintln!("gate-capacite : {drapeau} exige une valeur — évaluation refusée (aucune surcharge silencieusement ignorée).");
                ExitCode::from(2)
            })
        };
        match args[i].as_str() {
            "--aide" | "-h" | "--help" => {
                println!("{AIDE}");
                return Ok(None);
            }
            "--url" => s.url = Some(valeur(&mut i, "--url")?),
            "--modele" => s.modele = Some(valeur(&mut i, "--modele")?),
            "--cle" => s.cle = Some(valeur(&mut i, "--cle")?),
            "--timeout-s" => {
                let brut = valeur(&mut i, "--timeout-s")?;
                s.timeout_s = Some(brut.parse().map_err(|_| {
                    eprintln!("gate-capacite : --timeout-s attend un entier ≥ 1 (reçu « {brut} »).");
                    ExitCode::from(2)
                })?);
            }
            "--racine" => s.racine = Some(PathBuf::from(valeur(&mut i, "--racine")?)),
            "--corpus" => s.corpus = Some(PathBuf::from(valeur(&mut i, "--corpus")?)),
            autre => {
                eprintln!("gate-capacite : argument inconnu « {autre} » — voir --aide.");
                return Err(ExitCode::from(2));
            }
        }
        i += 1;
    }
    if s.timeout_s == Some(0) {
        eprintln!("gate-capacite : --timeout-s doit être ≥ 1.");
        return Err(ExitCode::from(2));
    }
    Ok(Some(s))
}

use bmad_engine::gate::{charger_corpus, config_app_lue, ecrire_verdict, evaluer};

const AIDE: &str = "\
gate-capacite — évaluation rejouable du modèle configuré (gate capacité E07)

Usage : gate-capacite [--url <URL>] [--modele <nom>] [--cle <clé>] [--timeout-s <n>]
                      [--racine <dossier>] [--corpus <dossier>] [--aide]

Défaut : config app lue en LECTURE seule ($XDG_CONFIG_HOME/bma-studio/config.toml,
repli ~/.config/) — le modèle configuré y est évalué tel quel ; les arguments CI sont
des surcharges optionnelles.

  --url <URL>        URL de base du serveur OpenAI-compatible (défaut : config app)
  --modele <nom>     modèle à évaluer (défaut : config app ; REQUIS si non résolu)
  --cle <clé>        clé API bearer (défaut : config app, vide en local)
  --timeout-s <n>    timeout connexion et idle par frame en secondes (défaut : config app, 30)
  --racine <dir>     racine du projet pour le verdict (défaut : répertoire courant)
  --corpus <dir>     dossier du corpus (défaut : bmad-engine/tests/fixtures/gate-capacite)

Exit : 0 = évaluation terminée (verdict écrit, son stdout) ; 1 = échec transport (aucun
verdict écrit) ; 2 = erreur de corpus ou de résolution du modèle (aucune évaluation).";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();

    // --- Arguments CLI : surcharges optionnelles (jamais avalées en silence) ------------------------
    let sursarges = match lire_surcharges(&args) {
        Ok(Some(s)) => s,
        Ok(None) => return ExitCode::SUCCESS, // --aide
        Err(code) => return code,
    };

    // --- Configuration : config app en DÉFAUT (lecture seule), surcharges CLI ----------------------
    let mut config = config_app_lue();
    if let Some(v) = sursarges.url {
        config.url = v;
    }
    if let Some(v) = sursarges.modele {
        config.modele = v;
    }
    if let Some(v) = sursarges.cle {
        config.cle_api = v;
    }
    if let Some(v) = sursarges.timeout_s {
        config.timeout_s = v;
    }
    let racine = sursarges.racine.unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
    let corpus = sursarges.corpus;
    if config.modele.is_empty() {
        eprintln!(
            "gate-capacite : aucun modèle résolu — la config app ne porte pas de « modele = » \
             lisible et --modele n'a pas été donné. Évaluation refusée (jamais d'évaluation aveugle)."
        );
        return ExitCode::from(2);
    }

    // --- Corpus : dossier explicite, sinon fixtures versionnées du crate ---------------------------
    let corpus_dir = corpus.unwrap_or_else(|| {
        let depuis_cwd = std::env::current_dir()
            .map(|d| d.join("bmad-engine").join("tests").join("fixtures").join("gate-capacite"))
            .unwrap_or_default();
        if depuis_cwd.is_dir() {
            depuis_cwd
        } else {
            // Repli compile-time : le corpus vit dans le crate même.
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests").join("fixtures").join("gate-capacite")
        }
    });
    let corpus = match charger_corpus(&corpus_dir) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("gate-capacite : {e}");
            return ExitCode::from(2);
        }
    };

    eprintln!("gate-capacite : évaluation de « {} » via {}", config.modele, config.url);

    // --- UN seul evaluer() (INV-1 : ce binaire EST le geste ; zéro retry interne) -------------------
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build();
    let Ok(runtime) = runtime else {
        eprintln!("gate-capacite : runtime tokio indisponible.");
        return ExitCode::from(1);
    };
    let verdict = match runtime.block_on(evaluer(&config, &corpus, None)) {
        Ok(v) => v,
        Err(cause) => {
            // Échec transport : AUCUN verdict écrit — « l'évaluation se termine » n'a pas eu
            // lieu ; le verdict précédent reste la vérité (« dernier fait foi »).
            eprintln!("gate-capacite : échec transport [{}] — aucun verdict écrit.", cause.code());
            eprintln!("gate-capacite : cause : {cause:?}");
            return ExitCode::from(1);
        }
    };

    // --- Verdict : écrit seulement à complétion (écrasé — INV-3), puis stdout inspectable -----------
    match ecrire_verdict(&racine, &verdict) {
        Ok(chemin) => {
            eprintln!("verdict écrit : {}", chemin.display());
            match serde_json::to_string_pretty(&verdict) {
                Ok(brut) => println!("{brut}"),
                Err(e) => {
                    eprintln!("gate-capacite : verdict sérialisable mais illisible ({e}).");
                    return ExitCode::from(1);
                }
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("gate-capacite : écriture du verdict impossible ({e}) — l'évaluation a réussi, le disque non.");
            ExitCode::from(1)
        }
    }
}