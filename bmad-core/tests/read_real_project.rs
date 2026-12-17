//! Preuve INV-3 sur le disque réel — slice E02-REQ-03 : chaque `SKILL.md` du `.agents/skills/`
//! de CE repo parse Ok en lecture directe (`std::fs`, aucun store interne, aucune copie).
//! Pas d'effectif épinglé ici volontairement : l'install réelle doit pouvoir évoluer sans casser
//! ce test (l'ancre des 31 fixtures est le contrat du slice E02-REQ-02).

use bmad_core::read_skill;
use std::fs;
use std::path::{Path, PathBuf};

/// `.agents/skills/` réel à la racine du repo (`CARGO_MANIFEST_DIR` = `BMAD-UX/bmad-core`,
/// un seul parent remonte à la racine de l'espace).
fn skills_dir_reel() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent() // racine du repo
        .expect("arborescence inattendue")
        .join(".agents")
        .join("skills")
}

#[test]
fn skills_reels_du_repo_parsent_en_lecture_directe() {
    let dir = skills_dir_reel();
    assert!(dir.is_dir(), "install réelle absente : {}", dir.display());

    // Scan AU PREMIER NIVEAU uniquement — piège hérité : un SKILL.md imbriqué existe sous
    // bmad-toolsmith (asset modèle), il n'est pas un skill installé.
    let mut total = 0;
    for entree in fs::read_dir(&dir).expect("lecture directe du disque impossible") {
        let entree = entree.expect("entrée lisible");
        if !entree.file_type().expect("type lisible").is_dir() {
            continue;
        }
        let chemin = entree.path().join("SKILL.md");
        if !chemin.is_file() {
            continue; // dossier sans SKILL.md : hors contrat skill, ignoré.
        }

        let skill = read_skill(&chemin)
            .unwrap_or_else(|e| panic!("{} : parse refusé — {e}", chemin.display()));
        assert!(!skill.name.is_empty() && !skill.description.is_empty(), "{}", chemin.display());
        total += 1;
    }

    // Garde anti-test-vacuous : le repo BMad-UX est une install réelle, elle contient des skills.
    assert!(total > 0, "aucun SKILL.md trouvé au premier niveau de {}", dir.display());
}
