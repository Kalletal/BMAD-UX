//! bmad-watch — watcher filesystem (notify + debounce) du cockpit BMAStudio.
//!
//! Émet des snapshots complets versionnés (vN), jamais des diffs incrémentaux ;
//! l'état affiché ne peut donc pas diverger du disque. Coquille pour l'instant :
//! le watcher arrive avec l'initiative native-views (Decision 2026-12-16).
