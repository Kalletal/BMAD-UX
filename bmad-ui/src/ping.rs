//! E05-REQ-03/04/05 (slice S2) — le SEUL appel réseau du P2 : ping `GET {url}/models` côté Rust.
//! Module pur de sémantique (idiome `reglages` / `documents_view`) : classification des cas figés,
//! parse défensif de `data[].id`, thread std + reqwest blocking + canal mpsc typé dans le process
//! (décision solution design « canaux mpsc typés » — jamais d'async/tokio dans bmad-ui).
//!
//! Contrat FIGÉ (`sally-brief-connexion-inference.md` + table « States and microcopy ») :
//! exactement UN `GET /models` par clic avec le timeout du champ `timeout_s`, zéro requête modèle
//! (INV-1) ; trois états uniques réutilisant les dots (INV-2) — pulsé accent EnCours, vert +
//! latence au succès, rouge + wording chaud par cas + Réessayer à l'échec. Les wordings sont des
//! constantes de test : la table figée gagne sur tout détail de formulation.

use std::sync::mpsc;
use std::time::{Duration, Instant};

/// Cas d'échec nommés de la matrice gelée — pas de quatrième état (décision 2.a : tout statut
/// hors des trois cas nommés tombe ici avec son code citable).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CasEchec {
    /// Connexion refusée / URL invalide / erreur non-timeout : le serveur ne répond pas.
    ServeurEteint,
    /// Rien ne répond au bout de `timeout_s`.
    Timeout,
    /// HTTP 200 mais liste `data[]` vide ou illisible : modèle non chargé côté serveur.
    ModeleNonCharge,
    /// Réponse HTTP hors 200 (401/403/404/5xx…) — wording dédié citant le code.
    Http(u16),
}

/// Réponse de ping réussie : ids rendus par le serveur TELS QUELS, ordre rendu (E05-REQ-05),
/// plus la latence du ping affichée à l'écran (INV-2 « Connecté » = preuve + latence).
#[derive(Debug, Clone, PartialEq)]
pub struct ReponsePing {
    pub modeles: Vec<String>,
    pub latence: Duration,
}

/// Les trois états uniques de la fenêtre (INV-2) : jamais testé → en vol → répondu.
/// `EnCours` est l'état pulsé du bouton désactivé (E05-REQ-04 TEST_RUNNING).
#[derive(Debug, Clone, PartialEq, Default)]
pub enum EtatPing {
    #[default]
    JamaisTeste,
    EnCours,
    Repondu(Result<ReponsePing, CasEchec>),
}

/// Résultat transporté par le canal mpsc thread ping → UI (typé : jamais de `serde` dans le flux).
pub type ResultatPing = Result<ReponsePing, CasEchec>;

/// Cible du ping : `{url}/models` — l'URL de base est bornée par `/v1` au contrat ; les slashes
/// de trop en queue sont rognés pour ne jamais produire `//models`. URL vide → `/models` (invalide :
/// reqwest renverra une erreur non-timeout classée ServeurEteint, jamais un panic).
pub fn url_ping(url_base: &str) -> String {
    format!("{}/models", url_base.trim_end_matches('/'))
}

/// Classification d'une erreur reqwest : timeout → Timeout ; tout le reste (refus connexion,
/// URL invalide, coupure corps) → ServeurEteint (décision du plan : pas de cas intermédiaire).
pub fn classer_err(e: &reqwest::Error) -> CasEchec {
    classer_booleens(e.is_timeout())
}

/// Cœur pur de la classification — testable SANS réseau (un `reqwest::Error` n'est pas
/// constructible hors requête réelle).
fn classer_booleens(timeout: bool) -> CasEchec {
    if timeout {
        CasEchec::Timeout
    } else {
        CasEchec::ServeurEteint
    }
}

/// Parse défensif du corps `data[].id` (E05-REQ-05) : JSON invalide, `data` absent ou non-tableau,
/// entrées sans `id` ou à `id` non-textuel → ligne écartée, jamais de panique (esprit EDGE_CORRUPT).
pub fn parser_modeles(brut: &str) -> Vec<String> {
    serde_json::from_str::<serde_json::Value>(brut)
        .ok()
        .and_then(|v| v.get("data").cloned())
        .and_then(|d| d.as_array().cloned())
        .map(|tableau| {
            tableau
                .iter()
                .filter_map(|entree| entree.get("id").and_then(|id| id.as_str()).map(str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}

/// Statut + corps → résultat typé : 200 + ≥1 modèle = succès ; 200 + liste vide/illisible =
/// ModeleNonCharge ; tout autre statut = Http(code) (décision 2.a : wording citant le code).
pub fn reponse_depuis_status(code: u16, brut: &str, latence: Duration) -> Result<ReponsePing, CasEchec> {
    if code != 200 {
        return Err(CasEchec::Http(code));
    }
    let modeles = parser_modeles(brut);
    if modeles.is_empty() {
        return Err(CasEchec::ModeleNonCharge);
    }
    Ok(ReponsePing { modeles, latence })
}

/// Wordings FIGÉS de la table « States and microcopy » — tels quels, contrat gagné.
/// Le timeout cite le champ configuré : à 30 s (défaut) la chaîne est exactement celle de la table.
pub fn wording(cas: &CasEchec, timeout_s: u64) -> String {
    match cas {
        CasEchec::ServeurEteint => "LM Studio semble éteint — vérifie qu'il tourne, puis Réessayer".to_owned(),
        CasEchec::ModeleNonCharge => {
            "Le serveur répond mais aucun modèle n'est chargé — ouvre LM Studio et charge Qwen4.".to_owned()
        }
        CasEchec::Timeout => format!("Pas de réponse en {timeout_s} s — le PC fixe est-il joignable en accès distant ? Réessayer"),
        CasEchec::Http(code) => format!("Le serveur a répondu HTTP {code} — vérifie l'URL et la clé API, puis Réessayer"),
    }
}

/// Déclenche le ping au clic (E05-REQ-03) : garde EnCours (un 2e clic ne relance JAMAIS de ping,
/// E05-REQ-04 TEST_RUNNING), pose l'état pulsé immédiatement, puis thread std + reqwest blocking ;
/// le résultat remonte par le canal et `request_repaint()` réveille l'UI (pompé dans `update()`).
pub fn lancer_ping(ctx: &egui::Context, tx: &mpsc::Sender<ResultatPing>, etat: &mut EtatPing, url: &str, cle: &str, timeout_s: u64) {
    if matches!(etat, EtatPing::EnCours) {
        return; // bouton désactivé + garde structurelle : pas de double thread par clic.
    }
    *etat = EtatPing::EnCours;
    let tx = tx.clone();
    let url = url.to_owned();
    let cle = cle.to_owned();
    // egui::Context est Clone + Send + Sync : on clone le handle pour le thread spawned
    // (même mécanisme que les threads de réveil des watchers dans main.rs).
    let ctx = ctx.clone();
    std::thread::spawn(move || {
        let _ = tx.send(ping_blocking(&url, &cle, timeout_s)); // canal fermé (fenêtre morte) : silencieux.
        ctx.request_repaint();
    });
}

/// Requête blocking isolée : client borné par `timeout_s` (contrat INV-1), Bearer si clé saisie,
/// UN seul `GET {url}/models` — aucun autre chemin n'est jamais ouvert (INV-1 par construction :
/// cette fonction est le seul point de sortie réseau du workspace).
fn ping_blocking(url: &str, cle: &str, timeout_s: u64) -> ResultatPing {
    let debut = Instant::now();
    let Ok(client) = reqwest::blocking::Client::builder().timeout(Duration::from_secs(timeout_s)).build() else {
        return Err(CasEchec::ServeurEteint);
    };
    let mut requete = client.get(url_ping(url));
    if !cle.is_empty() {
        requete = requete.bearer_auth(cle);
    }
    match requete.send() {
        Ok(reponse) => {
            let code = reponse.status().as_u16();
            let latence = debut.elapsed();
            match reponse.text() {
                Ok(brut) => reponse_depuis_status(code, &brut, latence),
                Err(e) => Err(classer_err(&e)),
            }
        }
        Err(e) => Err(classer_err(&e)), // refus connexion, URL invalide, timeout — classés purs.
    }
}

// --- Tests : sémantique pure de la slice S2, SANS réseau -------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    /// E05-REQ-03 — cible du ping : `/models` collé à l'URL de base, slashes de trop rognés.
    #[test]
    fn url_ping_colle_models() {
        assert_eq!(url_ping("http://localhost:1234/v1"), "http://localhost:1234/v1/models");
        assert_eq!(url_ping("http://pc-fixe.local:1234/v1/"), "http://pc-fixe.local:1234/v1/models");
        assert_eq!(url_ping(""), "/models", "URL vide : chaîne invalide classée ServeurEteint côté reqwest");
    }

    /// Classification des cas nommés de la matrice — purge testable sans réseau.
    #[test]
    fn classification_sans_reseau() {
        assert_eq!(classer_booleens(false), CasEchec::ServeurEteint, "refus connexion → serveur éteint");
        assert_eq!(classer_booleens(true), CasEchec::Timeout);
    }

    /// Wordings FIGÉS de la table « States and microcopy » — exactement, contrat gagné.
    #[test]
    fn wordings_figes_exacts() {
        assert_eq!(
            wording(&CasEchec::ServeurEteint, 30),
            "LM Studio semble éteint — vérifie qu'il tourne, puis Réessayer"
        );
        assert_eq!(
            wording(&CasEchec::ModeleNonCharge, 30),
            "Le serveur répond mais aucun modèle n'est chargé — ouvre LM Studio et charge Qwen4."
        );
        // Timeout à 30 s (défaut) : la chaîne EST celle de la table figée ; à 75 s le champ est cité.
        assert_eq!(
            wording(&CasEchec::Timeout, 30),
            "Pas de réponse en 30 s — le PC fixe est-il joignable en accès distant ? Réessayer"
        );
        assert_eq!(
            wording(&CasEchec::Timeout, 75),
            "Pas de réponse en 75 s — le PC fixe est-il joignable en accès distant ? Réessayer"
        );
        assert_eq!(
            wording(&CasEchec::Http(401), 30),
            "Le serveur a répondu HTTP 401 — vérifie l'URL et la clé API, puis Réessayer"
        );
        assert_eq!(
            wording(&CasEchec::Http(503), 30),
            "Le serveur a répondu HTTP 503 — vérifie l'URL et la clé API, puis Réessayer"
        );
    }

    /// E05-REQ-05 — parse `data[].id` défensif : ids rendus tels quels, ordre rendu ; garbage ou
    /// structure inattendue → liste vide (jamais de panique, esprit EDGE_CORRUPT_FILE).
    #[test]
    fn parse_modeles_defensif() {
        let brut = r#"{"object":"list","data":[{"id":"qwen4-14b","object":"model"},{"id":"llama-3-8b","object":"model"}]}"#;
        assert_eq!(parser_modeles(brut), vec!["qwen4-14b".to_owned(), "llama-3-8b".to_owned()]);
        assert!(parser_modeles("").is_empty());
        assert!(parser_modeles("pas du json").is_empty());
        assert!(parser_modeles(r#"{"data":"non-tableau"}"#).is_empty());
        assert!(parser_modeles(r#"{"autre":1}"#).is_empty());
        // Entrées sans id ou id non-textuel écartées, les valides conservés dans l'ordre.
        let mixte = r#"{"data":[{"id":"ok"},{"sans_id":1},{"id":42},{"id":"aussi-ok"}]}"#;
        assert_eq!(parser_modeles(mixte), vec!["ok".to_owned(), "aussi-ok".to_owned()]);
    }

    /// Statut → résultat : 200 + modèles = succès avec latence ; 200 + vide/garbage =
    /// ModeleNonCharge ; 4xx/5xx = Http(code) (décision 2.a — pas de quatrième état).
    #[test]
    fn reponse_depuis_status_matrice() {
        let latence = Duration::from_millis(42);
        let ok = reponse_depuis_status(200, r#"{"data":[{"id":"qwen4"}]}"#, latence);
        assert_eq!(
            ok,
            Ok(ReponsePing { modeles: vec!["qwen4".to_owned()], latence })
        );
        assert_eq!(reponse_depuis_status(200, r#"{"data":[]}"#, latence), Err(CasEchec::ModeleNonCharge));
        assert_eq!(reponse_depuis_status(200, "corps illisible", latence), Err(CasEchec::ModeleNonCharge));
        assert_eq!(reponse_depuis_status(401, "{}", latence), Err(CasEchec::Http(401)));
        assert_eq!(reponse_depuis_status(503, "", latence), Err(CasEchec::Http(503)));
    }

    /// E05-REQ-04 TEST_RUNNING — un 2e clic EnCours ne relance JAMAIS de ping : état inchangé,
    /// aucun thread spawné (donc rien sur le canal, même après un instant).
    #[test]
    fn garde_second_clic_en_cours() {
        let ctx = egui::Context::default(); // contexte headless : request_repaint no-op inoffensif.
        let (tx, rx) = mpsc::channel();
        let mut etat = EtatPing::EnCours;
        lancer_ping(&ctx, &tx, &mut etat, "http://127.0.0.1:1/v1", "", 1);
        assert_eq!(etat, EtatPing::EnCours, "état inchangé : le clic pendant un vol ne repart pas");
        assert!(rx.try_recv().is_err(), "aucun ping lancé donc aucune réponse sur le canal");
    }

    /// Le clic pose immédiatement l'état pulsé (bouton désactivé dès ce frame).
    #[test]
    fn lancer_pose_etat_en_cours() {
        let ctx = egui::Context::default();
        let (tx, _rx) = mpsc::channel();
        let mut etat = EtatPing::default();
        lancer_ping(&ctx, &tx, &mut etat, "http://127.0.0.1:1/v1", "", 1);
        assert_eq!(etat, EtatPing::EnCours, "l'état pulsé est posé avant même la réponse du thread");
    }
}
