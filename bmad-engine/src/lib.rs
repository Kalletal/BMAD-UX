//! bmad-engine — moteur d'agents du cockpit BMAStudio.
//!
//! Client OpenAI-compatible en streaming, assemblage de contexte sous budget mesuré,
//! boucle tool-calling bornée sur une liste blanche fixe (jamais d'outil shell
//! générique) ; seule crate qui exécute. Coquille pour l'instant : le moteur arrive
//! aux phases P3/P4 du rollout.
