//! Test d'intégrité du corpus fixtures BMad réel (slice E02-REQ-02, INV-3).
//!
//! Le corpus vit dans `tests/fixtures/bmad-project/.agents/skills/` — une copie intégrale et
//! épinglée de l'install réelle du repo (voir le README du dossier fixture pour la provenance).
//! Ce test prouve que les fixtures se lisent directement du disque, sans dépendance aucune
//! (règle dure : `bmad-core` reste std-only jusqu'à ce que le parser typé arrive au slice
//! E02-REQ-03 ; il ne fait donc AUCUN parsing ici — juste un sanity structurel du frontmatter).

use std::fs;
use std::path::{Path, PathBuf};

/// Liste épinglée des 31 skills de l'install BMad reproduite dans le corpus.
/// Sert d'ancre contre la dérive du format/contenu BMad (risque « dérive du format » du
/// solution design) : tout skill ajouté ou retiré de la vraie install doit être recopié ici
/// explicitement, jamais accepté en silence.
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

/// Racine « projet ouvert » du corpus : `<crate>/tests/fixtures/bmad-project`.
fn fixture_project_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("bmad-project")
}

fn skills_dir() -> PathBuf {
    fixture_project_root().join(".agents").join("skills")
}

#[test]
fn corpus_reel_premier_niveau_exactly_epingle() {
    let dir = skills_dir();
    assert!(dir.is_dir(), "corpus absent : {}", dir.display());

    let mut found: Vec<String> = fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("lecture directe du disque impossible ({e})"))
        .map(|entry| entry.expect("entrée lisible").file_name().to_string_lossy().into_owned())
        .collect();

    let expected: Vec<String> = EXPECTED_SKILLS.iter().map(|s| s.to_string()).collect();
    found.sort();
    let mut expected_sorted = expected.clone();
    expected_sorted.sort();

    assert_eq!(
        found.len(),
        EXPECTED_SKILLS.len(),
        "effectif du corpus != effectif épinglé"
    );
    for name in &expected {
        assert!(found.contains(name), "skill manquant dans le corpus : {name}");
    }
    for name in &found {
        assert!(
            expected_sorted.contains(name),
            "skill hors install réelle reproduite (surplus à recopier explicitement) : {name}"
        );
    }
}

#[test]
fn chaque_skill_a_un_skill_md_au_frontmatter_saine() {
    // Sanity structurel std-only — le parsing typé complet est le contrat du slice E02-REQ-03.
    for name in EXPECTED_SKILLS {
        let path = skills_dir().join(name).join("SKILL.md");
        let content = fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("{} : lecture directe impossible ({e})", path.display()));

        assert!(
            content.starts_with("---\n") || content.starts_with("---\r\n"),
            "{name} : SKILL.md sans frontmatter ouvrant '---'"
        );

        let body_after_open = &content[3..];
        let end = find_frontmatter_end(body_after_open);
        assert!(end.is_some(), "{name} : frontmatter non clôturé par une ligne '---'");
        let fm = &body_after_open[..end.unwrap()];

        for key in ["name:", "description:"] {
            let line = fm
                .lines()
                .find(|l| l.starts_with(key))
                .unwrap_or_else(|| panic!("{name} : champ frontmatter '{key}' absent"));
            let value = &line[key.len()..];
            assert!(
                !value.trim().is_empty(),
                "{name} : champ frontmatter '{key}' vide"
            );
        }
    }
}

/// Index de la fin du bloc frontmatter (ligne '---' fermante) dans le contenu après l'ouvreuse.
fn find_frontmatter_end(after_open: &str) -> Option<usize> {
    let mut offset = 0;
    for line in after_open.split_inclusive('\n') {
        if line.trim_end_matches(['\r', '\n']) == "---" {
            return Some(offset);
        }
        offset += line.len();
    }
    None
}
