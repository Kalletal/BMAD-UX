//! Types wire OpenAI-compatible (E06 / AD-2/AD-3) — livraison story « conversation live ».
//!
//! Le contrat réseau du P3 : UN `POST {url}/chat/completions` avec `stream: true` +
//! `stream_options: {include_usage: true}` ; les chunks de réponse sont parsés défensivement
//! (champs inconnus ignorés — le serveur est celui de LM Studio/Radiance, pas un pair strict) ;
//! la frame d'erreur milieu-de-flux `data: {"error":…}` est extraite en [`ErreurFluxWire`].
//!
//! Seuls `delta.content` est consommé comme texte visible : les reasoning éventuels
//! (`reasoning_content`/`reasoning`, observés au curl de vérification 2026-12-21) sont du bruit
//! de raisonnement interne du modèle — jamais affichés, jamais comptés comme réponse.

use serde::{Deserialize, Serialize};

/// Un message du fil au format OpenAI (`role` + `content` texte seul — AD-8 : pas de parts
/// multimodales en P3).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MessageWire {
    pub role: String,
    pub content: String,
}

impl MessageWire {
    pub fn user(contenu: impl Into<String>) -> Self {
        Self { role: "user".to_owned(), content: contenu.into() }
    }
    pub fn assistant(contenu: impl Into<String>) -> Self {
        Self { role: "assistant".to_owned(), content: contenu.into() }
    }
}

/// `stream_options` de la requête — `include_usage: true` demande le chunk final d'usage (AD-6).
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct OptionsFlux {
    pub include_usage: bool,
}

/// La requête d'un tour : modèle effectif, fil complet, streaming activé, usage demandé.
#[derive(Debug, Clone, Serialize)]
pub struct RequeteTour {
    pub model: String,
    pub messages: Vec<MessageWire>,
    pub stream: bool,
    pub stream_options: OptionsFlux,
}

impl RequeteTour {
    pub fn nouveau(modele: impl Into<String>, messages: Vec<MessageWire>) -> Self {
        Self {
            model: modele.into(),
            messages,
            stream: true,
            stream_options: OptionsFlux { include_usage: true },
        }
    }
}

/// Usage serveur du chunk final (`stream_options.include_usage`) — les trois nombres du contrat.
#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
pub struct Usage {
    pub prompt_tokens: u64,
    pub completion_tokens: u64,
    pub total_tokens: u64,
}

/// Un chunk `chat.completion.chunk` : choices (dont le delta) + usage optionnel du chunk final.
/// Défensif : toute structure inattendue parse en valeurs par défaut — jamais de panique.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct ChunkFlux {
    #[serde(default)]
    pub choices: Vec<ChoixFlux>,
    pub usage: Option<Usage>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct ChoixFlux {
    #[serde(default)]
    pub delta: DeltaFlux,
    /// `finish_reason` : présent mais non consommé en P3 (la fin est signée par `data: [DONE]`).
    #[serde(default)]
    pub finish_reason: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct DeltaFlux {
    /// Le texte visible du tour — SEUL champ consommé comme réponse (voir en-tête de module).
    #[serde(default)]
    pub content: Option<String>,
}

impl ChunkFlux {
    /// Fragment de texte visible de ce chunk, si le delta en porte un.
    pub fn contenu(&self) -> Option<&str> {
        self.choices.first().and_then(|c| c.delta.content.as_deref())
    }
}

/// Erreur milieu-de-flux : `data: {"error":{…}}` → code citable + message (AD-3, `ErreurFlux`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErreurFluxWire {
    pub code: String,
    pub message: String,
}

/// Extrait une erreur d'une payload `data:` — `None` si la payload n'est pas une frame d'erreur
/// (chunk normal, JSON invalide, structure inattendue). Le `code` OpenAI est tantôt une chaîne
/// tantôt un nombre : tous deux sont rendus en chaîne citable.
pub fn erreur_depuis_payload(payload: &str) -> Option<ErreurFluxWire> {
    let brut: serde_json::Value = serde_json::from_str(payload).ok()?;
    let erreur = brut.get("error")?;
    let message = erreur
        .get("message")
        .and_then(|m| m.as_str())
        .unwrap_or("erreur du serveur sans message")
        .to_owned();
    let code = erreur
        .get("code")
        .map(|c| match c {
            serde_json::Value::String(s) => s.clone(),
            autre => autre.to_string(),
        })
        .or_else(|| erreur.get("type").and_then(|t| t.as_str()).map(str::to_owned))
        .unwrap_or_else(|| "inconnu".to_owned());
    Some(ErreurFluxWire { code, message })
}

// --- Tests : fixtures wire, zéro réseau ------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    /// La requête porte exactement le contrat AD-3 : stream true + include_usage true.
    #[test]
    fn requete_contrat_ad3() {
        let req = RequeteTour::nouveau("qwen4", vec![MessageWire::user("bonjour")]);
        let json = serde_json::to_value(&req).unwrap();
        assert_eq!(json["stream"], true);
        assert_eq!(json["stream_options"]["include_usage"], true);
        assert_eq!(json["model"], "qwen4");
        assert_eq!(json["messages"][0]["role"], "user");
        assert_eq!(json["messages"][0]["content"], "bonjour");
    }

    /// Chunk nominal (fixture curl LM Studio réel 2026-12-21) : delta.content consommé,
    /// reasoning_content ignoré, usage absent sur les chunks intermédiaires.
    #[test]
    fn chunk_nominal_content_seul() {
        let chunk: ChunkFlux = serde_json::from_str(
            r#"{"id":"chatcmpl-1","object":"chat.completion.chunk","choices":[{"index":0,"delta":{"role":"assistant","content":"Bonjour"},"finish_reason":null}]}"#,
        )
        .unwrap();
        assert_eq!(chunk.contenu(), Some("Bonjour"));
        assert!(chunk.usage.is_none());

        // Frame de reasoning (observée au curl réel) : PAS de contenu visible.
        let reasoning: ChunkFlux = serde_json::from_str(
            r#"{"choices":[{"index":0,"delta":{"reasoning_content":"The","reasoning":"The"},"finish_reason":null}]}"#,
        )
        .unwrap();
        assert_eq!(reasoning.contenu(), None);
    }

    /// Chunk final d'usage : choices vides + usage porté (contrat vérifié au curl réel).
    #[test]
    fn chunk_usage_final() {
        let chunk: ChunkFlux = serde_json::from_str(
            r#"{"choices":[],"usage":{"prompt_tokens":27,"completion_tokens":5,"total_tokens":32}}"#,
        )
        .unwrap();
        assert_eq!(chunk.contenu(), None);
        assert_eq!(chunk.usage, Some(Usage { prompt_tokens: 27, completion_tokens: 5, total_tokens: 32 }));
    }

    /// Défense : JSON invalide ou structure inattendue → chunk par défaut, jamais de panique.
    #[test]
    fn chunk_defensif() {
        assert!(serde_json::from_str::<ChunkFlux>("pas du json").is_err());
        let bizarre: ChunkFlux = serde_json::from_str(r#"{"choices":[{"delta":{}}]}"#).unwrap();
        assert_eq!(bizarre.contenu(), None);
    }

    /// Frame d'erreur milieu de flux : code citable (chaîne OU nombre) + message.
    #[test]
    fn erreur_flux_extraite() {
        let e = erreur_depuis_payload(r#"{"error":{"message":"serveur saturé","code":"overloaded"}}"#).unwrap();
        assert_eq!(e.code, "overloaded");
        assert_eq!(e.message, "serveur saturé");

        let e2 = erreur_depuis_payload(r#"{"error":{"message":"x","code":429}}"#).unwrap();
        assert_eq!(e2.code, "429", "code numérique rendu en chaîne citable");

        // Pas une erreur : chunk normal, garbage, error sans message.
        assert!(erreur_depuis_payload(r#"{"choices":[]}"#).is_none());
        assert!(erreur_depuis_payload("pas du json").is_none());
        let e3 = erreur_depuis_payload(r#"{"error":{"type":"server_error"}}"#).unwrap();
        assert_eq!(e3.code, "server_error");
        assert_eq!(e3.message, "erreur du serveur sans message");
    }
}