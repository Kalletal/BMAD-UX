//! bmad-core — modèles typés et parsers purs du cockpit BMAStudio.
//!
//! Règle dure (solution design) : aucun type de ce crate ne dépend d'egui ni du
//! moteur de rendu ; pas de dépendance UI, pas d'I/O en écriture. Chaque artefact
//! parse en `Result` typé. Coquille pour l'instant : les parsers arriveront dans
//! les slices suivants de la story catalogue-natif.
