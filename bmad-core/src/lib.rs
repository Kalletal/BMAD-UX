//! bmad-core — modèles typés et parsers purs du cockpit BMAStudio.
//!
//! Règle dure (solution design) : aucun type de ce crate ne dépend d'egui ni du moteur de
//! rendu ; pas de dépendance UI, pas d'I/O en écriture. Chaque artefact parse en `Result` typé.
//!
//! Livraison E02-REQ-03 (story catalogue-natif) : le parser frontmatter SKILL.md est arrivé —
//! [`skill`] résout le sous-ensemble YAML v7.2.1 (`name:`/`description:`, scalaire simple ou
//! quote simple avec escape `''`) en un modèle typé [`Skill`], avec erreurs typées [`ParseError`].
//! Lecture directe du disque via [`read_skill`] (INV-3 : le filesystem est la base de données,
//! jamais de store interne). Zéro dépendance : uniquement `std`.
//!
//! Livraison E02-REQ-04 (story catalogue-natif) : le scan catalogue [`skill::scan_skills_dir`] est
//! arrivé — un premier niveau de répertoire, une [`skill::EntryScan`] par artefact avec son
//! propre [`Result`] typé : la boucle ne s'interrompt jamais sur un artefact malformé et continue
//! les autres (isolation par artefact).

pub mod skill;

pub use skill::{parse_skill, read_skill, scan_skills_dir, EntryScan, ParseError, Skill};
