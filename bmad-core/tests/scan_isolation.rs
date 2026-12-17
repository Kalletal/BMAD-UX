//! Test d'intégration du scan catalogue — slice E02-REQ-04 (EARS : « IF un artefact du corpus est
//! malformé, THEN le parser retourne une erreur `Result` pour cet artefact seul et continue les
//! autres sans s'arrêter »). std-only, lecture directe du disque (INV-3).

use bmad_core::{scan_skills_dir, EntryScan, ParseError};
use std::path::{Path, PathBuf};

/// Racine « projet ouvert » de la fixture dédiée au cas malformé (voir son README : données
/// synthétiques — le corpus épinglé 31 vit à côté dans `bmad-project/`, intact).
fn corrompu_skills_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("bmad-projet-corrompu")
        .join(".agents")
        .join("skills")
}

/// Le corpus fixtures épinglé 31 (slice E02-REQ-02) — sert ici de garde « premier niveau ».
fn corpus_skills_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("bmad-project")
        .join(".agents")
        .join("skills")
}

/// Nom du dossier skill porteur d'un chemin de SKILL.md rendu par le scan.
fn nom_du_dossier(entree: &EntryScan) -> String {
    entree.path
        .parent()
        .and_then(|d| d.file_name())
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

#[test]
fn artefact_malforme_est_irole_les_autres_parsent_quand_meme() {
    let entrees = scan_skills_dir(corrompu_skills_dir()).expect("répertoire de fixture lisible");

    // Une entrée par skill, triées par nom — le mauvais est ENTRE deux bons.
    assert_eq!(entrees.len(), 3, "trois skills attendus au premier niveau");
    let noms: Vec<String> = entrees.iter().map(nom_du_dossier).collect();
    assert_eq!(noms, ["skill-alpha", "skill-beta-malforme", "skill-gamma"]);

    // alpha (avant la malformée) : Ok résolu.
    match &entrees[0].result {
        Ok(skill) => assert_eq!(skill.name, "skill-alpha"),
        autre => panic!("alpha aurait dû parser, obtenu : {autre:?}"),
    }

    // beta : Err typée portée par CE fichier seul, avec sa clé de contexte.
    match &entrees[1].result {
        Err(ParseError::ScalaireHorsContrat { cle }) => assert_eq!(cle, "description"),
        autre => panic!("beta aurait dû être ScalaireHorsContrat{{description}}, obtenu : {autre:?}"),
    }
    assert!(
        entrees[1].path.ends_with("skill-beta-malforme/SKILL.md"),
        "l'erreur doit porter le chemin de l'artefact malformé"
    );

    // gamma (APRÈS la malformée) : Ok — preuve que la boucle a continué sans s'arrêter.
    match &entrees[2].result {
        Ok(skill) => assert_eq!(skill.name, "skill-gamma"),
        autre => panic!("gamma aurait dû parser malgré l'échec précédent, obtenu : {autre:?}"),
    }

    // Aucune erreur globale : l'isolation laisse le scan entier vivant.
    let erreurs = entrees.iter().filter(|e| e.result.is_err()).count();
    assert_eq!(erreurs, 1, "exactement une seule entrée en échec");
}

#[test]
fn corpus_epingle_31_scane_en_premier_niveau_tout_ok() {
    let entrees = scan_skills_dir(corpus_skills_dir()).expect("corpus fixtures lisible");

    // Garde premier niveau : l'asset imbriqué bmad-toolsmith ne compte PAS (sinon 32).
    assert_eq!(entrees.len(), 31, "effectif du corpus != 31 épinglés au premier niveau");
    for entree in &entrees {
        match &entree.result {
            Ok(skill) => assert!(!skill.name.is_empty() && !skill.description.is_empty()),
            Err(e) => panic!("{} : fixture saine refusée par le scan — {e}", nom_du_dossier(entree)),
        }
    }
}

#[test]
fn repertoire_de_scan_illisible_remonte_en_io_sans_panique() {
    // Chemin absent.
    let absent = corrompu_skills_dir().join("dossier-inexistant");
    match scan_skills_dir(&absent) {
        Err(ParseError::Io { path, source }) => {
            assert_eq!(path, absent);
            assert_eq!(source.kind(), std::io::ErrorKind::NotFound);
        }
        autre => panic!("variante attendue Io sur chemin absent, obtenu : {autre:?}"),
    }

    // Un fichier à la place d'un répertoire.
    let fichier = corrompu_skills_dir().join("skill-alpha").join("SKILL.md");
    match scan_skills_dir(&fichier) {
        Err(ParseError::Io { path, .. }) => assert_eq!(path, fichier),
        autre => panic!("variante attendue Io sur chemin non-répertoire, obtenu : {autre:?}"),
    }
}
