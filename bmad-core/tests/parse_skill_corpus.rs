//! Test d'intégration du parser typé SKILL.md — slice E02-REQ-03 (INV-3).
//!
//! Deux surfaces prouvées :
//! 1. les 31 `SKILL.md` des fixtures lus EN DIRECT DU DISQUE via [`bmad_core::read_skill`]
//!    rendent un modèle typé résolu (names égaux aux dossiers épinglés, descriptions déquotées) ;
//! 2. chaque variante de [`ParseError`] est atteinte au moins une fois sur des chaînes négatives
//!    unitaires (le contrat livre le Result par artefact ; la boucle d'isolation multi-artefacts
//!    qui continue sur les autres fichiers est le slice E02-REQ-04).

use bmad_core::{parse_skill, read_skill, ParseError};
use std::fs;
use std::path::{Path, PathBuf};

/// Liste épinglée des 31 skills du corpus (miroir de `corpus_fixtures.rs` — ancre contre la
/// dérive BMad, même convention : tout ajout/retrait se recopie ici explicitement).
const EXPECTED_SKILLS: [&str; 31] = [
    "bmad",
    "bmad-advanced-elicitation",
    "bmad-agent-analyst",
    "bmad-agent-architect",
    "bmad-agent-dev",
    "bmad-agent-pm",
    "bmad-agent-po",
    "bmad-agent-ux-designer",
    "bmad-brainstorming",
    "bmad-build",
    "bmad-build-auto",
    "bmad-code-review",
    "bmad-creative-agent-director",
    "bmad-customize",
    "bmad-deep-recon",
    "bmad-eval",
    "bmad-facilitate",
    "bmad-forge-idea",
    "bmad-founder-agent-advisor",
    "bmad-ingest",
    "bmad-party-mode",
    "bmad-project-context",
    "bmad-qa-generate-e2e-tests",
    "bmad-retrospective",
    "bmad-review",
    "bmad-shard-pro",
    "bmad-toolsmith",
    "bmad-walkthrough",
    "bmod-core-tools",
    "bmod-method",
    "bmod-toolsmith",
];

fn fixture_skills_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("bmad-project")
        .join(".agents")
        .join("skills")
}

#[test]
fn les_31_fixtures_parsent_en_direct_du_disque() {
    let dir = fixture_skills_dir();
    assert!(dir.is_dir(), "corpus absent : {}", dir.display());

    for nom in EXPECTED_SKILLS {
        let chemin = dir.join(nom).join("SKILL.md");
        let brut = fs::read_to_string(&chemin)
            .unwrap_or_else(|e| panic!("{nom} : lecture directe impossible ({e})"));

        let skill = read_skill(&chemin).unwrap_or_else(|e| panic!("{nom} : parse refusé — {e}"));

        // Name résolu exactement égal au nom du dossier (et donc à la liste épinglée).
        assert_eq!(skill.name, nom, "{nom} : name frontmatter résolu inattendu");

        let d = &skill.description;
        assert!(!d.is_empty(), "{nom} : description vide après résolution");
        // Pas de quote brute résiduelle ni d'escape '' non traité dans la valeur résolue.
        assert!(
            !d.contains("''"),
            "{nom} : escape '' résiduel dans la description résolue"
        );
        if brut.contains("description: '") {
            // Fixture à quote simple (26/31) : la valeur résolue ne peut pas commencer par une
            // quote brute — preuve que le déquottage a bien eu lieu.
            assert!(
                !d.starts_with('\''),
                "{nom} : description encore entamée d'une quote brute"
            );
        }
    }

    // Cas réel du corpus à escape '' : bmad-agent-dev (extrait « says 'how should I build this' »).
    let dev = read_skill(dir.join("bmad-agent-dev").join("SKILL.md")).expect("fixture lisible");
    assert!(
        dev.description.contains("'how should I build this',"),
        "escape '' non résolu dans bmad-agent-dev"
    );
}

#[test]
fn variante_erreur_ouvreuse_absente() {
    for entree in ["", "name: x\ndescription: y\n---\n"] {
        assert!(matches!(parse_skill(entree), Err(ParseError::OuvreuseAbsente)));
    }
}

#[test]
fn variante_erreur_frontmatter_non_cloture() {
    // Frontmatter ouvert puis épuisé sans ligne '---' fermante (toutes lignes internes valides :
    // c'est la clôture manquante qui est la cause isolée ici).
    let entree = "---\nname: bmad-x\ndescription: 'sans clôture'";
    assert!(matches!(parse_skill(entree), Err(ParseError::FrontmatterNonCloture)));

    // Note de contrat : dans un bloc non clôturé, une ligne de corps hors `cle: valeur` serait
    // d'abord refusée en LigneMalformee — la cause détectée en premier gagne, le contrat exige
    // une erreur typée par artefact plutôt qu'un silence (l'isolation corpus est E02-REQ-04).
    let troncature_au_corps = "---\r\nname: bmad-x\r\ndescription: y\r\ncorps markdown qui continue";
    assert!(matches!(parse_skill(troncature_au_corps), Err(ParseError::LigneMalformee { ligne: 4 })));
}

#[test]
fn variante_erreur_ligne_malformee_porte_son_numero_de_ligne() {
    // Ligne 3 (1-indexée, l'ouvreuse étant la ligne 1) : quote simple non clôturée.
    let quote_non_cloturee = "---\nname: bmad-x\ndescription: 'jamais fermee\n---\ncorps";
    match parse_skill(quote_non_cloturee) {
        Err(ParseError::LigneMalformee { ligne }) => assert_eq!(ligne, 3),
        autre => panic!("variante attendue LigneMalformee, obtenu : {autre:?}"),
    }

    // Ligne 3 : ni vide ni `cle: valeur`.
    let pas_de_cle = "---\nname: bmad-x\nceseci n'est pas yaml\n---";
    match parse_skill(pas_de_cle) {
        Err(ParseError::LigneMalformee { ligne }) => assert_eq!(ligne, 3),
        autre => panic!("variante attendue LigneMalformee, obtenu : {autre:?}"),
    }
}

#[test]
fn variante_erreur_champ_absent_ou_vide() {
    // Champ présent mais vide.
    match parse_skill("---\nname:\ndescription: y\n---") {
        Err(ParseError::ChampVide { champ }) => assert_eq!(champ, "name"),
        autre => panic!("variante attendue ChampVide{{name}}, obtenu : {autre:?}"),
    }

    // Champ requis totalement absent — même variante typée (contrat v7.2.1 : absent OU vide).
    match parse_skill("---\ndescription: y\n---") {
        Err(ParseError::ChampVide { champ }) => assert_eq!(champ, "name"),
        autre => panic!("variante attendue ChampVide{{name}}, obtenu : {autre:?}"),
    }

    // Description vide seule.
    match parse_skill("---\nname: x\ndescription: ''\n---") {
        Err(ParseError::ChampVide { champ }) => assert_eq!(champ, "description"),
        autre => panic!("variante attendue ChampVide{{description}}, obtenu : {autre:?}"),
    }
}

#[test]
fn variante_erreur_scalaire_hors_contrat_porte_sa_cle() {
    for (entree, cle_attendue) in [
        ("---\nname: x\ndescription: >-\ncorps replié\n---", "description"),
        ("---\nname: |\nbloque litteral\n---", "name"),
        ("---\nname: &ancre x\ndescription: y\n---", "name"),
        ("---\nname: {a: b}\ndescription: y\n---", "name"),
        // Scalaire entre quotes doubles : hors contrat v7.2.1 — refusé, pas résolu en silence.
        ("---\nname: \"skill-x\"\ndescription: y\n---", "name"),
    ] {
        match parse_skill(entree) {
            Err(ParseError::ScalaireHorsContrat { cle }) => assert_eq!(cle, cle_attendue),
            autre => panic!("variante attendue ScalaireHorsContrat, obtenu : {autre:?}"),
        }
    }
}

#[test]
fn variante_erreur_io_porte_le_chemin() {
    let absent = fixture_skills_dir().join("skill-inexistant").join("SKILL.md");
    match read_skill(&absent) {
        Err(ParseError::Io { path, source }) => {
            assert_eq!(path, absent);
            assert_eq!(source.kind(), std::io::ErrorKind::NotFound);
        }
        autre => panic!("variante attendue Io, obtenu : {autre:?}"),
    }
}

#[test]
fn resolution_happy_path_sous_ensemble_v721() {
    // Scalaire simple + quote simple avec escape '' — les deux formes du corpus v7.2.1.
    let contenu = "---\nname: skill-x\ndescription: 'Fait A et dit ''salut'', puis B.'\n---\ncorps markdown";
    let skill = parse_skill(contenu).expect("entrée conforme v7.2.1");
    assert_eq!(skill.name, "skill-x");
    assert_eq!(skill.description, "Fait A et dit 'salut', puis B.");

    // CRLF toléré (mêmes fichiers sur les deux conventions de fin de ligne).
    let contenu_crlf = "---\r\nname: skill-y\r\ndescription: scalaire simple\r\n---\r\ncorps";
    let skill = parse_skill(contenu_crlf).expect("entrée conforme v7.2.1 en CRLF");
    assert_eq!(skill.name, "skill-y");
    assert_eq!(skill.description, "scalaire simple");
}
