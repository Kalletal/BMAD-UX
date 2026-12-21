//! Enregistrements du ledger de chat AD-4 (E06 / INV-3) — livraison story « conversation live ».
//!
//! Un fichier JSONL par session sous `_bmad-output/chat/<session-id>.jsonl`, envelope
//! `{"v":1,"ts","kind"}` — append-only, UTF-8, LF, flush par ligne. **`bmad-engine` est le seul
//! writer** (ce module ne fait que TYPÉ et SÉRIALISER les lignes — aucune I/O ici, règle dure du
//! solution design) ; les lecteurs (UI, S2) passent par [`lire_lignes`], le parser pur défensif.
//!
//! Kinds AD-4 : `session_start`, `message`, `turn_done`, `turn_abort`, `turn_error`,
//! `session_end`. Le champ `v` garde la migration v2 (parts multimodales, AD-8) propre.
//! Aucune rotation ni purge en P3 (INV-3 : filesystem = base de données).
//!
//! L'horodatage `ts` (ISO 8601) est fourni par l'appelant — le moteur formate l'heure LOCALE
//! (libc `localtime_r`, déjà dans l'arbre verrouillé) ; ce module reste pur, `std` + serde seule.

use serde::Serialize;

/// Version du schéma d'envelope — migration v2 garantie propre par ce champ (AD-4/AD-8).
pub const VERSION: u8 = 1;

/// Une ligne du ledger : l'envelope `{"v":1,"ts",…}` aplati avec le détail typé du kind.
#[derive(Debug, Clone, Serialize)]
pub struct Ligne {
    pub v: u8,
    /// Horodatage ISO 8601 fourni par l'appelant (heure locale côté moteur).
    pub ts: String,
    #[serde(flatten)]
    pub details: Details,
}

impl Ligne {
    pub fn nouvelle(ts: impl Into<String>, details: Details) -> Self {
        Self { v: VERSION, ts: ts.into(), details }
    }
}

/// Le détail typé d'une ligne — le `kind` est la clé tag de l'enum (snake_case = vocabulaire AD-4).
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Details {
    /// Premier envoi d'une session — le handle moteur naît ici (AD-5).
    SessionStart { agent: String, modele: String },
    /// Chaque message du fil ; l'assistant avec son partiel à `TourAnnule`/`TourErreur`.
    Message {
        role: String,
        contenu: String,
        tour: u32,
        #[serde(skip_serializing_if = "Option::is_none")]
        tentative: Option<u32>,
        #[serde(skip_serializing_if = "Option::is_none")]
        partiel: Option<bool>,
        /// `"user"` (annulation à ta demande) ou `"erreur"` (coupe/timeout/serveur).
        #[serde(skip_serializing_if = "Option::is_none")]
        interrompu: Option<String>,
    },
    /// Fin de tour saine — la preuve chiffrée. `usage` ABSENT en mode estimation-seule
    /// (AD-6 : jamais de faux usage quand le serveur ne l'émet pas).
    TurnDone {
        #[serde(skip_serializing_if = "Option::is_none")]
        usage: Option<Usage>,
        tokens_est: usize,
        ttft_ms: u64,
        #[serde(skip_serializing_if = "Option::is_none")]
        tok_s: Option<f64>,
        budget: usize,
    },
    /// Annulation acquittée — longueur du texte reçu à l'arrêt.
    TurnAbort { texte_recu: usize },
    /// Échec de tour — le code citable ; le texte partiel est déjà dans sa ligne `message`.
    TurnError { cause: String, texte_recu: usize },
    /// Shutdown propre uniquement (`"app_exit"` / `"user"`).
    SessionEnd { raison: String },
}

/// Usage serveur du chunk final (contrat OpenAI `stream_options.include_usage`).
#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
pub struct Usage {
    pub prompt: u64,
    pub completion: u64,
    pub total: u64,
}

/// Sérialise une ligne en une ligne JSONL (LF final, jamais de panic — serde_json ne peut pas
/// échouer sur ces types ; en cas d'impossible, la ligne est vidée proprement plutôt que paniquée).
pub fn ecrire_ligne(ligne: &Ligne) -> String {
    match serde_json::to_string(ligne) {
        Ok(json) => format!("{json}\n"),
        Err(_) => String::new(),
    }
}

/// Parser pur défensif pour la relecture (S2 et tests) : une ligne JSON illisible est ÉCARTÉE
/// (esprit EDGE_CORRUPT — jamais de panique), les lignes valides sont rendues telles quelles.
pub fn lire_lignes(brut: &str) -> Vec<serde_json::Value> {
    brut.lines()
        .filter(|l| !l.trim().is_empty())
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .collect()
}

/// Le `kind` d'une ligne relue — `None` si absent ou non-textuel (défensif).
pub fn kind(ligne: &serde_json::Value) -> Option<&str> {
    ligne.get("kind").and_then(|k| k.as_str())
}

// --- Tests : fixtures AD-4, zéro réseau / zéro I/O ---------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    /// Envelope contractuelle : `{"v":1,"ts",kind…}` — le kind est bien la clé tag snake_case.
    #[test]
    fn envelope_v_ts_kind() {
        let ligne = Ligne::nouvelle(
            "2026-12-21T14:03:05+01:00",
            Details::SessionStart { agent: "bmad-agent-architect".to_owned(), modele: "qwen4".to_owned() },
        );
        let json = ecrire_ligne(&ligne);
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(v["v"], 1);
        assert_eq!(v["ts"], "2026-12-21T14:03:05+01:00");
        assert_eq!(v["kind"], "session_start");
        assert_eq!(v["agent"], "bmad-agent-architect");
        assert!(json.ends_with('\n'), "flush par ligne : LF final");
    }

    /// Tous les kinds AD-4 sérialisent au vocabulaire contractuel, champs optionnels absents
    /// quand None (jamais de `null` parasite).
    #[test]
    fn kinds_ad4_vocabulaire() {
        let lignes = [
            Details::Message { role: "user".to_owned(), contenu: "bonjour".to_owned(), tour: 1, tentative: None, partiel: None, interrompu: None },
            Details::Message { role: "assistant".to_owned(), contenu: "par".to_owned(), tour: 1, tentative: Some(1), partiel: Some(true), interrompu: Some("user".to_owned()) },
            Details::TurnDone { usage: Some(Usage { prompt: 27, completion: 5, total: 32 }), tokens_est: 4, ttft_ms: 21, tok_s: Some(148.9), budget: 16384 },
            Details::TurnDone { usage: None, tokens_est: 9, ttft_ms: 0, tok_s: None, budget: 16384 }, // estimation-seule : JAMAIS de faux usage.
            Details::TurnAbort { texte_recu: 42 },
            Details::TurnError { cause: "http_503".to_owned(), texte_recu: 0 },
            Details::SessionEnd { raison: "app_exit".to_owned() },
        ];
        let attendus = ["message", "message", "turn_done", "turn_done", "turn_abort", "turn_error", "session_end"];
        for (details, attendu) in lignes.iter().zip(attendus) {
            let json = ecrire_ligne(&Ligne::nouvelle("ts", details.clone()));
            let v: serde_json::Value = serde_json::from_str(&json).unwrap();
            assert_eq!(v["kind"], attendu);
        }
        // Estimation-seule : ni `usage` ni `tok_s` dans la ligne (jamais de faux).
        let estimation = ecrire_ligne(&Ligne::nouvelle("ts", lignes[3].clone()));
        assert!(!estimation.contains("usage"));
        assert!(!estimation.contains("tok_s"));
        // Champs optionnels absents quand None.
        let simple = ecrire_ligne(&Ligne::nouvelle("ts", lignes[0].clone()));
        assert!(!simple.contains("tentative"));
        assert!(!simple.contains("partiel"));
    }

    /// Relecture défensive : garbage écarté ligne à ligne, valides conserves dans l'ordre.
    #[test]
    fn relecture_defensive() {
        let brut = concat!(
            r#"{"v":1,"ts":"a","kind":"session_start"}"#, "\n",
            "pas du json\n",
            r#"{"v":1,"ts":"b","kind":"session_end","raison":"app_exit"}"#, "\n",
            "\n",
        );
        let relues = lire_lignes(brut);
        assert_eq!(relues.len(), 2);
        assert_eq!(kind(&relues[0]), Some("session_start"));
        assert_eq!(kind(&relues[1]), Some("session_end"));
        assert!(lire_lignes("").is_empty());
    }
}