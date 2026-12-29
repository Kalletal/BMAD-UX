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

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

/// Un message du fil au format OpenAI (`role` + `content` texte seul — AD-8 : pas de parts
/// multimodales en P3). E08 S3 (additif, discipline E07) : les champs d'échanges outils
/// (`tool_calls` côté assistant, `tool_call_id` côté tool) sont OPTIONNELS et sérialisés
/// seulement quand présents — un message texte E06 reste byte-identique au byte près.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MessageWire {
    pub role: String,
    pub content: ContenuWire,
    /// `tool_calls` d'un message assistant (E08 S3) — présent uniquement sur un assistant qui
    /// appelle des outils ; absent (jamais `null`) sur un message texte.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_calls: Option<Vec<MessageToolCallWire>>,
    /// `tool_call_id` d'un message `role:"tool"` (E08 S3) — la clé OpenAI appariant le résultat
    /// à son appel ; absent sur user/assistant.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
}

impl MessageWire {
    pub fn user(contenu: impl Into<String>) -> Self {
        Self { role: "user".to_owned(), content: ContenuWire::Texte(contenu.into()), tool_calls: None, tool_call_id: None }
    }
    pub fn user_parts(parts: Vec<PartWire>) -> Self {
        Self { role: "user".to_owned(), content: ContenuWire::Parts(parts), tool_calls: None, tool_call_id: None }
    }
    pub fn assistant(contenu: impl Into<String>) -> Self {
        Self { role: "assistant".to_owned(), content: ContenuWire::Texte(contenu.into()), tool_calls: None, tool_call_id: None }
    }
    /// Texte concaténé des parts textuelles (lecture existante des `.content`).
    pub fn texte(&self) -> String { self.content.texte() }
    pub fn nb_images(&self) -> usize { self.content.nb_images() }
    /// Assistant E08 S3 porteur d'appels d'outils (AD-9) : le texte éventuel du pas interne
    /// (souvent vide) + les tool calls fusionnés (E07) sérialisés au format OpenAI.
    pub fn assistant_outils(contenu: impl Into<String>, tool_calls: Vec<MessageToolCallWire>) -> Self {
        Self { role: "assistant".to_owned(), content: ContenuWire::Texte(contenu.into()), tool_calls: Some(tool_calls), tool_call_id: None }
    }
    /// Résultat d'outil rendu au modèle (E08-REQ-09 : le refus comme le succès sont des
    /// résultats d'outils — jamais un silence) : `role:"tool"` + `tool_call_id` de l'appel.
    pub fn tool_result(tool_call_id: impl Into<String>, contenu: impl Into<String>) -> Self {
        Self { role: "tool".to_owned(), content: ContenuWire::Texte(contenu.into()), tool_calls: None, tool_call_id: Some(tool_call_id.into()) }
    }
}

/// Contenu d'un message : texte seul (sérialisé byte-identique) ou parts (image présente).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(untagged)]
pub enum ContenuWire {
    Texte(String),
    Parts(Vec<PartWire>),
}
impl ContenuWire {
    pub fn texte(&self) -> String {
        match self { Self::Texte(t) => t.clone(), Self::Parts(p) => p.iter().filter_map(|x| x.text.clone()).collect() }
    }
    pub fn nb_images(&self) -> usize {
        match self { Self::Texte(_) => 0, Self::Parts(p) => p.iter().filter(|x| x.image_url.is_some()).count() }
    }
    pub fn est_texte_seul(&self) -> bool { matches!(self, Self::Texte(_)) }
}
/// Une part OpenAI-compatible : `{type:"text",text}` ou `{type:"image_url",image_url:{url}}`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PartWire {
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub image_url: Option<ImageUrlWire>,
}
impl PartWire {
    pub fn text(t: impl Into<String>) -> Self { Self { kind: "text".into(), text: Some(t.into()), image_url: None } }
    pub fn image_url(url: impl Into<String>) -> Self { Self { kind: "image_url".into(), text: None, image_url: Some(ImageUrlWire { url: url.into() }) } }
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ImageUrlWire { pub url: String }

/// Un tool call complet d'un message assistant sérialisé (E08 S3, additif) — le format OpenAI
/// `tool_calls[i] = {id, type:"function", function:{name, arguments}}`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MessageToolCallWire {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub function: MessageFonctionWire,
}

impl MessageToolCallWire {
    pub fn fonction(id: impl Into<String>, name: impl Into<String>, arguments: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            kind: "function".to_owned(),
            function: MessageFonctionWire { name: name.into(), arguments: arguments.into() },
        }
    }
}

/// La fonction d'un [`MessageToolCallWire`] : nom + arguments JSON bruts (concaténés par
/// [`fusionner_tool_calls`] avant re-sérialisation).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MessageFonctionWire {
    pub name: String,
    pub arguments: String,
}

/// `stream_options` de la requête — `include_usage: true` demande le chunk final d'usage (AD-6).
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct OptionsFlux {
    pub include_usage: bool,
}

/// La requête d'un tour : modèle effectif, fil complet, streaming activé, usage demandé.
/// E08 S3 (AD-9, additif) : `tools` optionnel — la boucle de `tour()` le porte (whitelist
/// Annexe A) ; absent → sérialisé ABSENT (byte-identique E06/E07, discipline prouvée par
/// `RequeteGate.avec_tools`).
#[derive(Debug, Clone, Serialize)]
pub struct RequeteTour {
    pub model: String,
    pub messages: Vec<MessageWire>,
    pub stream: bool,
    pub stream_options: OptionsFlux,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tools: Option<Vec<ToolSpecWire>>,
}

impl RequeteTour {
    pub fn nouveau(modele: impl Into<String>, messages: Vec<MessageWire>) -> Self {
        Self {
            model: modele.into(),
            messages,
            stream: true,
            stream_options: OptionsFlux { include_usage: true },
            tools: None,
        }
    }

    /// Requête de tour portant la whitelist d'outils (E08 S3, AD-9) — contrat AD-3 identique.
    pub fn avec_tools(modele: impl Into<String>, messages: Vec<MessageWire>, tools: Vec<ToolSpecWire>) -> Self {
        Self { tools: Some(tools), ..Self::nouveau(modele, messages) }
    }
}

/// AD-21 (E11 S1) — l'appel de RÉSUMÉ du compactage hybride a SA PROPRE forme JSON :
/// `stream:false` (réponse JSON régulière, pas de flux), `max_tokens` plafonné par la constante
/// interne du moteur, SANS `tools` (sélection et synthèse par le modèle du tour lui-même —
/// AD-21 point 1). La réponse est parsée défensivement côté moteur
/// (`choices[0].message.content` + `usage` optionnel).
#[derive(Debug, Clone, Serialize)]
pub struct RequeteResume {
    pub model: String,
    pub messages: Vec<MessageWire>,
    pub stream: bool,
    pub max_tokens: usize,
}

impl RequeteResume {
    pub fn nouveau(modele: impl Into<String>, messages: Vec<MessageWire>, max_tokens: usize) -> Self {
        Self { model: modele.into(), messages, stream: false, max_tokens }
    }
}

/// La requête du gate capacité (E07-REQ-02) : même contrat AD-3 qu'un tour, PLUS `tools[]`
/// optionnel pour les probes outil. `tools` absent → sérialisé absent (chat et passe 1
/// n'emportent jamais la clé).
#[derive(Debug, Clone, Serialize)]
pub struct RequeteGate {
    pub model: String,
    pub messages: Vec<MessageWire>,
    pub stream: bool,
    pub stream_options: OptionsFlux,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tools: Option<Vec<ToolSpecWire>>,
}

impl RequeteGate {
    /// Requête gate sans outils (repli JSON deux passes, long-contexte) — contrat AD-3 identique
    /// à [`RequeteTour`].
    pub fn nouveau(modele: impl Into<String>, messages: Vec<MessageWire>) -> Self {
        Self {
            model: modele.into(),
            messages,
            stream: true,
            stream_options: OptionsFlux { include_usage: true },
            tools: None,
        }
    }

    /// Requête gate avec la whitelist d'outils des probes (détection du chemin natif, E07-REQ-02).
    pub fn avec_tools(modele: impl Into<String>, messages: Vec<MessageWire>, tools: Vec<ToolSpecWire>) -> Self {
        Self { tools: Some(tools), ..Self::nouveau(modele, messages) }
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
    /// Deltas `delta.tool_calls` (E07 gate capacité, AD-1 additif) : présents uniquement quand la
    /// requête portait `tools` ; `#[serde(default)]` = additif à la désérialisation, le chat E06
    /// (qui ne pose jamais `tools`) n'est pas affecté au byte près.
    #[serde(default)]
    pub tool_calls: Vec<ToolCallDeltaWire>,
}

// --- Types wire gate ADDITIFS (E07-REQ-02/03, AD-1) — purs, fixtures, chat non affecté ----------------

/// Une entrée `tools[]` de la requête OpenAI : une fonction et son schéma JSON (`parameters`).
/// Le schéma est un `serde_json::Value` libre — le harnais du gate l'inspecte, il ne l'exécute
/// JAMAIS (P3 texte seul).
#[derive(Debug, Clone, Serialize)]
pub struct ToolSpecWire {
    #[serde(rename = "type")]
    pub kind: &'static str,
    pub function: FonctionWire,
}

/// La fonction décrite par un [`ToolSpecWire`] : nom, description, schéma JSON des paramètres.
#[derive(Debug, Clone, Serialize)]
pub struct FonctionWire {
    pub name: String,
    pub description: String,
    pub parameters: serde_json::Value,
}

impl ToolSpecWire {
    /// Spécification d'un outil au format OpenAI (`type: "function"`).
    pub fn fonction(name: impl Into<String>, description: impl Into<String>, parameters: serde_json::Value) -> Self {
        Self {
            kind: "function",
            function: FonctionWire { name: name.into(), description: description.into(), parameters },
        }
    }
}

/// Un delta `delta.tool_calls[i]` : l'index ordonne la fusion, `id`/`name` arrivent une fois,
/// `arguments` arrive par fragments (concaténation par index — [`fusionner_tool_calls`]).
#[derive(Debug, Clone, Default, Deserialize)]
pub struct ToolCallDeltaWire {
    #[serde(default)]
    pub index: u32,
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default)]
    pub function: Option<FonctionDeltaWire>,
}

/// Les fragments `function.name` / `function.arguments` d'un delta de tool call.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct FonctionDeltaWire {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub arguments: Option<String>,
}

/// Un tool call reconstruit après fusion des deltas par index : nom + arguments (JSON brut à
/// parser côté consommateur) + id serveur le cas échéant.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ToolCallAccumule {
    pub id: Option<String>,
    pub nom: String,
    pub arguments: String,
}

/// Fusion PURE des deltas `delta.tool_calls` par index (E07-REQ-02) : un accumulateur par index
/// distinct, dans l'ordre de première apparition ; `nom` et `arguments` concaténés dans l'ordre
/// de venue ; `id` pris au premier fragment non vide. Zéro I/O, zéro état — testé sur fixtures.
pub fn fusionner_tool_calls(deltas: &[ToolCallDeltaWire]) -> Vec<ToolCallAccumule> {
    let mut accumules: Vec<ToolCallAccumule> = Vec::new();
    let mut positions: HashMap<u32, usize> = HashMap::new();
    for delta in deltas {
        let place = match positions.get(&delta.index) {
            Some(p) => *p,
            None => {
                accumules.push(ToolCallAccumule::default());
                let p = accumules.len() - 1;
                positions.insert(delta.index, p);
                p
            }
        };
        let acc = &mut accumules[place];
        if acc.id.is_none() {
            acc.id = delta.id.clone();
        }
        if let Some(f) = &delta.function {
            // Nom ET arguments concaténés dans l'ordre de venue : le format OpenAI nominal envoie
            // le nom ENTIER au premier delta (concaténation sans effet), mais les serveurs qui le
            // fragmentent sont couverts au même titre — déterministe dans les deux cas.
            if let Some(name) = &f.name {
                acc.nom.push_str(name);
            }
            if let Some(args) = &f.arguments {
                acc.arguments.push_str(args);
            }
        }
    }
    accumules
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

    /// E07 additif : un delta SANS `tool_calls` (chat E06) désérialise avec la liste vide —
    /// la désérialisation chat est inchangée au byte près (fixture curl réel 2026-12-21).
    #[test]
    fn delta_chat_sans_tool_calls_inchange() {
        let chunk: ChunkFlux = serde_json::from_str(
            r#"{"choices":[{"index":0,"delta":{"role":"assistant","content":"Bonjour"},"finish_reason":null}]}"#,
        )
        .unwrap();
        assert_eq!(chunk.contenu(), Some("Bonjour"));
        assert!(chunk.choices[0].delta.tool_calls.is_empty(), "#[serde(default)] : champ absent → vide");
    }

    /// Deltas `delta.tool_calls` : fusion pure par index — arguments concaténés dans l'ordre,
    /// nom/id au premier fragment non vide, ordre de première apparition conservé.
    #[test]
    fn tool_calls_fusion_par_index() {
        let chunk: ChunkFlux = serde_json::from_str(
            r#"{"choices":[{"index":0,"delta":{"tool_calls":[{"index":0,"id":"call_a","function":{"name":"inventorier","arguments":"{\"so"}}]},"finish_reason":null}]}"#,
        )
        .unwrap();
        assert_eq!(chunk.choices[0].delta.tool_calls.len(), 1);

        let deltas = [
            ToolCallDeltaWire { index: 0, id: Some("call_a".into()), function: Some(FonctionDeltaWire { name: Some("inventorier".into()), arguments: Some("{\"source\":".into()) }) },
            ToolCallDeltaWire { index: 1, id: Some("call_b".into()), function: Some(FonctionDeltaWire { name: Some("autre".into()), arguments: Some("{\"x\":".into()) }) },
            ToolCallDeltaWire { index: 0, id: None, function: Some(FonctionDeltaWire { name: Some("_raccord".into()), arguments: Some("\"projet\"}".into()) }) },
            ToolCallDeltaWire { index: 1, id: None, function: Some(FonctionDeltaWire { name: None, arguments: Some("1}".into()) }) },
        ];
        let fusion = fusionner_tool_calls(&deltas);
        assert_eq!(fusion.len(), 2, "un accumulateur par index distinct");
        assert_eq!(fusion[0].id.as_deref(), Some("call_a"));
        assert_eq!(fusion[0].nom, "inventorier_raccord", "nom complété par fragments, premier non vide");
        assert_eq!(fusion[0].arguments, "{\"source\":\"projet\"}", "arguments concaténés dans l'ordre");
        assert_eq!(fusion[1].nom, "autre");
        assert_eq!(fusion[1].arguments, "{\"x\":1}");

        // Le delta du chunk désérialisé fusionne aussi :
        let fusion_chunk = fusionner_tool_calls(&chunk.choices[0].delta.tool_calls);
        assert_eq!(fusion_chunk[0].id.as_deref(), Some("call_a"));
        assert_eq!(fusion_chunk[0].arguments, "{\"so");
    }

    /// Fusion pure sur liste vide → liste vide (défense).
    #[test]
    fn fusion_vide() {
        assert!(fusionner_tool_calls(&[]).is_empty());
    }

    /// Requête gate : `tools` sérialisé au format OpenAI quand présent, ABSENT sinon (chat et
    /// passe 1 n'emportent jamais la clé). Contrat AD-3 (stream + include_usage) identique.
    #[test]
    fn requete_gate_avec_et_sans_tools() {
        let sans = RequeteGate::nouveau("qwen4", vec![MessageWire::user("salut")]);
        let json = serde_json::to_value(&sans).unwrap();
        assert!(json.get("tools").is_none(), "skip_serializing_if : pas de clé tools fantôme");
        assert_eq!(json["stream"], true);
        assert_eq!(json["stream_options"]["include_usage"], true);
        assert_eq!(json["messages"][0]["role"], "user");

        let schema = serde_json::json!({"type":"object","properties":{"a":{"type":"string"}},"required":["a"]});
        let avec = RequeteGate::avec_tools(
            "qwen4",
            vec![MessageWire::user("inventorie")],
            vec![ToolSpecWire::fonction("mon_outil", "description", schema.clone())],
        );
        let json = serde_json::to_value(&avec).unwrap();
        assert_eq!(json["tools"][0]["type"], "function");
        assert_eq!(json["tools"][0]["function"]["name"], "mon_outil");
        assert_eq!(json["tools"][0]["function"]["parameters"], schema);
    }

    /// E08 S3 non-régression (discipline additive E07/E06) : une requête de tour SANS `tools`
    /// sérialise EXACTEMENT le contrat E06 — aucune clé `tools` fantôme, messages texte
    /// byte-identiques (`role` + `content` seuls).
    #[test]
    fn requete_tour_sans_tools_byte_identique_e06() {
        let req = RequeteTour::nouveau("qwen4", vec![MessageWire::user("bonjour"), MessageWire::assistant("salut")]);
        let json = serde_json::to_value(&req).unwrap();
        assert!(json.get("tools").is_none(), "skip_serializing_if : pas de clé tools fantôme");
        // Byte-identity stricte : sérialisation DIRECTE du message (un `Value` trierait les clés).
        assert_eq!(serde_json::to_string(&req.messages[0]).unwrap(), r#"{"role":"user","content":"bonjour"}"#);
        assert_eq!(serde_json::to_string(&req.messages[1]).unwrap(), r#"{"role":"assistant","content":"salut"}"#);

        let schema = serde_json::json!({"type":"object","properties":{},"required":[]});
        let avec = RequeteTour::avec_tools(
            "qwen4",
            vec![MessageWire::user("x")],
            vec![ToolSpecWire::fonction("mon_outil", "description", schema)],
        );
        let json = serde_json::to_value(&avec).unwrap();
        assert_eq!(json["tools"][0]["function"]["name"], "mon_outil");
    }

    /// E08 S3 : échanges outils sérialisés au format OpenAI — assistant porteur de `tool_calls`
    /// et message `role:"tool"` clé par `tool_call_id` (le protocole exige l'appariement).
    #[test]
    fn message_outils_format_openai() {
        let assistant = MessageWire::assistant_outils(
            "",
            vec![MessageToolCallWire::fonction("call_1", "read_file", r#"{"chemin":"a.md"}"#)],
        );
        let json = serde_json::to_value(&assistant).unwrap();
        assert_eq!(json["role"], "assistant");
        assert_eq!(json["tool_calls"][0]["id"], "call_1");
        assert_eq!(json["tool_calls"][0]["type"], "function");
        assert_eq!(json["tool_calls"][0]["function"]["name"], "read_file");
        assert_eq!(json["tool_calls"][0]["function"]["arguments"], r#"{"chemin":"a.md"}"#);
        assert!(json.get("tool_call_id").is_none());

        let outil = MessageWire::tool_result("call_1", "contenu");
        let json = serde_json::to_value(&outil).unwrap();
        assert_eq!(json["role"], "tool");
        assert_eq!(json["tool_call_id"], "call_1");
        assert!(json.get("tool_calls").is_none());

        // Aller-retour désérialisation défensive : un fil avec échanges outils parse.
        let brut = serde_json::to_string(&assistant).unwrap();
        let relu: MessageWire = serde_json::from_str(&brut).unwrap();
        assert_eq!(relu, assistant);
    }

    /// AD-21 (E11 S1) — requête de résumé : `stream:false` + `max_tokens`, JAMAIS `tools` ni
    /// `stream_options` (forme propre au compactage hybride).
    #[test]
    fn requete_resume_sans_tools_stream_faux() {
        let req = RequeteResume::nouveau("qwen4", vec![MessageWire::user("x")], 1024);
        let json = serde_json::to_value(&req).unwrap();
        assert_eq!(json["stream"], false);
        assert_eq!(json["max_tokens"], 1024);
        assert!(json.get("tools").is_none(), "l'appel de résumé ne porte JAMAIS d'outils");
        assert!(json.get("stream_options").is_none());
        assert_eq!(json["model"], "qwen4");
    }

    #[test]
    fn parts_image_forme_openai_et_texte_extrait() {
        let m = MessageWire::user_parts(vec![PartWire::text("regarde"), PartWire::image_url("data:image/png;base64,AAA"), PartWire::text(" puis")]);
        assert_eq!(serde_json::to_string(&m).unwrap(), r#"{"role":"user","content":[{"type":"text","text":"regarde"},{"type":"image_url","image_url":{"url":"data:image/png;base64,AAA"}},{"type":"text","text":" puis"}]}"#);
        assert_eq!(m.texte(), "regarde puis");
        assert_eq!(m.nb_images(), 1);
        let relu: MessageWire = serde_json::from_str(&serde_json::to_string(&m).unwrap()).unwrap();
        assert_eq!(relu, m);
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