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
//!
//! Livraison E04-REQ-01 (story panneaux-vues S1) : le parseur de l'arbre de tickets est arrivé —
//! [`ticket_tree`] lit les `tickets.toml` réels (`[[initiative]]`/`[[epic]]`/`[[entry]]`) en
//! lecture directe du disque, joint les plans `*-plan.md` par leur frontmatter minimal et rend un
//! modèle typé [`TicketTree`] avec états dérivés fidèles à `tickets.py`. Sous-ensemble TOML maison,
//! zéro dépendance ; erreurs typées localisées (fichier + ligne), jamais de silence sur l'invalide.
//!
//! Livraison E06 (epic chat streaming fenêtre, story « conversation live ») : les modules purs
//! du chat natif sont arrivés — [`sse`] (parseur de frames SSE, AD-3), [`wire`] (types OpenAI
//! serde du contrat `POST /v1/chat/completions` stream), [`roster`] (parseur `[[members]]` du
//! roster P3 + scan disque avec filtre installed), [`ledger`] (enregistrements AD-4 typés,
//! envelope `{"v":1,"ts",kind}`). `wire`/`ledger` portent serde/serde_json — crates de données
//! PURES déjà dans l'arbre verrouillé ; la règle dure « aucune dépendance UI, pas d'I/O en
//! écriture » tient intacte (voir Cargo.toml du crate).

pub mod ledger;
pub mod mcp;
pub mod outils;
pub mod roster;
pub mod skill;
pub mod sse;
pub mod ticket_tree;
pub mod wire;

pub use ledger::{
    ecrire_ligne, kind, lire_lignes, relire_fil, resume_session, tour_non_termine, Cloture, ContenuLedger,
    Details, Ligne, PartLedger,
    NoteRelecture, RelectureLigne, ResumeSession, Usage as UsageLedger, VERSION as LEDGER_VERSION,
};
pub use roster::{hue_avatar, parser_roster, scanner_roster, Membre, RosterError, RosterScan};
pub use skill::{parse_skill, read_skill, scan_skills_dir, EntryScan, ParseError, Skill};
pub use sse::{Frame, ParseurSse};
pub use ticket_tree::{load_ticket_tree, Epic, Initiative, TicketEntry, TicketKind, TicketState, TicketTree, TreeError};
pub use wire::{
    erreur_depuis_payload, fusionner_tool_calls, ContenuWire, ChunkFlux, ErreurFluxWire, FonctionDeltaWire,
    FonctionWire, ImageUrlWire, MessageFonctionWire, MessageToolCallWire, MessageWire, OptionsFlux,
    PartWire, RequeteGate, RequeteResume, RequeteTour, ToolCallAccumule, ToolCallDeltaWire, ToolSpecWire,
    Usage,
};