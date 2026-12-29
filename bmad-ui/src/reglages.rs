//! E05-REQ-01/02/06/07 (slice S1 réglages) + E05-REQ-08 (slice S3 regfloat) — fenêtre flottante
//! Réglages : contenant de la configuration d'inférence au contrat Sally FIGÉ, zéro réseau dans ce
//! module. La sémantique (défauts figés, parser/sérialiseur de persistance) vit ici, testée ; la
//! peinture du panneau suit l'idiome « état pur + `peindre_panneau` » déjà validé (tickets_view /
//! documents_view).
//!
//! Slice S3 (E05-REQ-08) : la peinture suit le comp approuvé `regfloat.png` — en-tête sous-titre
//! fp-role + ✕, ligne web en tête au-dessus des onglets, corps en deux colonnes avec panneau droit
//! explicatif, dropdown modèle au comp, timeout en boîte numérique, libellés entiers. Le comportement
//! du ping (3.2) et la persistance (3.1) ne sont pas touchés.
//!
//! Contrat figé (`sally-brief-connexion-inference.md` + EXPERIENCE.md v2) : URL
//! `http://localhost:1234/v1` pré-remplie, clé API optionnelle vide, timeout 30 s ; ligne web
//! « Recherche web des agents » éteinte par défaut et structurellement inerte jusqu'à P5.
//! Config app JAMAIS sous `_bmad/` (solution design §Configuration) — fichier documenté
//! `$XDG_CONFIG_HOME/bma-studio/config.toml` (décision Gilles 2026-12-20, option A ; trousseau
//! OS reporté à S2/moteur — note de ticket pour mémoire). Le ping `GET /v1/models` et ses trois
//! états vivent dans `ping.rs` (seul appel réseau du P2) ; ce module ne fait que peindre ses états
//! et porter le clic « Tester la connexion » / « Réessayer » (slice S2, E05-REQ-03/04/05).

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use bmad_core::mcp::ServeurMcpMiroir;
use bmad_engine::mcp::{EtatServeurMcp, VerdictSonde};
use bmad_engine::{EngineEvent, MethodeCompactage};
use egui::{pos2, Color32, CornerRadius, Id, Rect, Sense, Stroke};

/// Défauts FIGÉS du contrat — sally-brief + EXPERIENCE.md v2 (ne pas rouvrir).
pub const URL_DEFAUT: &str = "http://localhost:1234/v1";
pub const TIMEOUT_DEFAUT_S: u64 = 30;

/// E11 S2 (AD-21/V10) — défaut du contrat du seuil de compactage : 93,75 % (virgule à l'écran,
/// point au fichier — le parser accepte les deux).
pub const SEUIL_COMPACTAGE_DEFAUT_PCT: f64 = 93.75;

/// E11 S2 (V10) — intro de section FIGÉE (EXPERIENCE « Compactage du contexte », mot pour mot,
/// MUTED 10.5 px).
const INTRO_COMPACTAGE: &str = "Au-delà du seuil, le contexte envoyé se compacte : délestage d'abord, \
résumé par le modèle du tour si nécessaire. Rien ne tourne hors d'un tour que tu as lancé — et \
l'historique complet reste au ledger.";

/// Intro générique au poste du comp (décision OQ2, 2026-12-21) — la copie de démo du comp
/// (nomme LM Studio/Qwen4/Gilles) n'est PAS rendue : le serveur qui sert réellement le modèle
/// est Radiance ; le champ URL reste la seule source de vérité du serveur.
const INTRO_GENERIQUE: &str = "Le serveur d'inférence sert le modèle des agents — en local ou en \
accès distant. Teste la connexion avant de lancer les agents.";

/// E12 S2 — intro FIGÉE de la colonne gauche de l'onglet « Serveurs MCP » (comp `?demo=regmcp`,
/// mot pour mot) : la sélection par session, jamais tout-en-un (spec gelé).
const INTRO_MCP: &str = "Chaque serveur MCP connecté expose des outils aux sessions. Coche uniquement \
ceux utile à la session — jamais tout-en-un.";

// La constante TEINTE_WEB (1/255) calibrée à la revue 2026-12-21 est SUPPRIMÉE par le plan
// « dégradés conformes mockup » (2026-12-28) : le « quirk d'alpha » venait du chemin de blend
// ancien ; la bande `.regweb` est peinte UNE fois par texture [`crate::degrade`]. Le patch de
// revue #1 (interpolation premultipliée correcte) a déplacé la courbe de fade vers le comp mais
// le pipeline premultiplié d'egui (blend en lumière LINEAIRE) surdose encore l'alpha du comp
// (.08) : un byte calibré par échantillonnage pixel contre `captures/regfloat.png` (bande rendue
// cible (28,35,46) côté gauche ; preuve dans `_bmad-output/evidence-degrades-mockup/`) — voir
// le commentaire du call site.

/// Hauteur extérieure des champs du comp regfloat.png (échantillonnée 2026-12-21) : 39 px de
/// remplissage SOFT + 2×1 px de contour LINE. Le 36 px initial (sans contour) ne correspondait
/// pas au comp.
const H_CHAMP: f32 = 41.0;

/// Hauteur extérieure du dropdown modèle du comp (regfloat.png échantillonné 2026-12-21 :
/// 40 px, bordures 624..663) — 1 px de moins que les champs de saisie, contrat CSS.
const H_CHAMP_DROP: f32 = 40.0;

/// Placeholder du champ clé API, libellé entier au comp (« Aucune clé requise en local —
/// laisse vide »), peint en italique FAINT quand la clé est vide.
const HINT_CLE: &str = "Aucune clé requise en local — laisse vide";

/// État mémoire de la fenêtre Réglages. `voir_mcp` est l'onglet affiché (state UI transitoire —
/// jamais sérialisé) ; les quatre champs restants sont la config app persistée (E05-REQ-07).
pub struct EtatReglages {
    pub url: String,
    pub cle: String,
    pub timeout_s: u64,
    /// E05-REQ-06 — ligne web « Recherche web des agents » : éteinte par défaut (décision Gilles
    /// 2026-12-16), visible tous onglets au bandeau commun. CONSOMMÉE depuis E13 S1 : le flag est
    /// persisté (`searxng =`) et miroité au moteur par `ConfigurerMcp` (`recherche_web`) — activé,
    /// le moteur publie `web_search`/`fetch_url` ; éteint, zéro émission (E13-REQ-01, INV-1).
    pub searxng: bool,
    /// E05-REQ-05 (décision 1.b) — modèle par défaut choisi par clic dans la liste vérifiée ;
    /// survit au redémarrage via le champ `modele =` du fichier plat. Vide = aucun choix.
    pub modele: String,
    /// E06-REQ-04 / AD-6 — budget du contexte, OPTIONNEL (`None` → défaut du contrat via
    /// [`budget_effectif`]). E11 S2 (option A V10) : le knob « Budget de contexte » de la section
    /// compactage ÉCRIT cette clé (une seule clé = une seule source) et survit au redémarrage via
    /// le fichier plat ; `chat_args` le passe TOUJOURS au moteur résolu (`Some(budget_effectif)` :
    /// knob ou défaut du contrat), donc la micro-caption et la barre restent affichées (budget
    /// toujours résolu). La calibration Winston (fin P3) écrirait la même clé le jour où elle existe.
    pub budget_calibre: Option<usize>,
    /// E11 S2 (E11-REQ-04, AD-21) — knobs de compactage persistés : seuil EN POURCENTAGE
    /// (50–100, défaut 93,75), méthode (défaut Hybride), automatisme (défaut Activé). Lus par le
    /// moteur À CHAQUE assemblage via `Configurer` étendu (INV-1 : zéro commande modèle).
    pub seuil_compactage: f64,
    pub methode_compactage: MethodeCompactage,
    pub compactage_automatique: bool,
    pub voir_mcp: bool,
    /// State UI transitoire (jamais sérialisé — même précédent que `voir_mcp`) : texte brut en
    /// cours d'édition dans la boîte timeout + indicateur d'édition (commit + clamp 1..=3600 à la
    /// perte du focus). Le comp montre cette boîte comme un champ numérique aligné à gauche ; le
    /// bouton gris idle de DragValue ne correspondait pas au comp (signalé Gilles 2026-12-21).
    pub timeout_brut: String,
    pub timeout_en_edition: bool,
    /// E11 S2 — états d'édition TRANSITOIRES des deux boîtes numériques de la section compactage
    /// (jamais sérialisés — même précédent que `timeout_brut`) : texte brut en cours d'édition +
    /// indicateur d'édition (commit + clamp silencieux à la perte du focus).
    pub budget_brut: String,
    pub budget_en_edition: bool,
    pub seuil_brut: String,
    pub seuil_en_edition: bool,
    /// E12 S2 (AD-18/C-2) — serveurs MCP POSSÉDÉS par l'UI : une entrée par serveur configuré
    /// (nom, commande TELLE QUE SAISIE, défaut coché persisté, cache découvert à chaque sonde).
    /// Sérialisés UNE ligne JSON par serveur (`mcp_serveur =`, Design Notes) ; le moteur ne la
    /// lit JAMAIS lui-même — il la miroite via `ConfigurerMcp` à chaque édition.
    pub serveurs: Vec<ServeurMcpMiroir>,
    /// E13 — URL SearXNG SANS clé (contrainte gelée) persistée (`url_searxng =` scalaire BRUT,
    /// aller-retour identité pincé en test) et portée par `ConfigurerMcp`. AUCUN champ URL en
    /// Réglages — surface différée à décision Gilles (story S2 : « la surface URL ne suit que sur
    /// décision » ; interim sanctuarisé : l'URL vit en config app documentée). Client moteur :
    /// E13 S1 (`bmad-engine/src/searxng.rs`).
    pub url_searxng: String,
    // --- État MCP TRANSITOIRE de l'onglet (jamais sérialisé — précédent `voir_mcp`) ---------------
    /// Dernier état POUSSÉ par serveur (`ServeurMcpEtat`) : pill Actif/Inactif + collision.
    pub mcp_etats: HashMap<String, EtatServeurMcp>,
    /// Verdict de la DERNIÈRE sonde par serveur (le dot) — `Actif`/`Arrete`/`Collision` ne
    /// l'écrasent JAMAIS (INV-2 : dot = verdict de sonde, pill = état réel du processus).
    pub mcp_verdicts: HashMap<String, VerdictSonde>,
    /// Serveurs en attente du verdict de leur sonde immédiate (geste d'ajout) : consommé au
    /// premier verdict terminal — Connecte → tous cochés depuis le cache ; Injoignable → listé
    /// sans coches. Un re-test ne consomme JAMAIS cet état (coche-tout = seul geste d'ajout).
    pub mcp_ajouts_en_cours: Vec<String>,
    /// Formulaire inline d'ajout : ouvert/fermé + saisies BRUTES (la commande part TELLE QUE
    /// SAISIE — la tokenisation vit côté moteur, jamais un shell).
    pub mcp_formulaire_ouvert: bool,
    pub mcp_nom_saisi: String,
    pub mcp_commande_saisie: String,
    /// Serveur en attente de confirmation explicite de retrait (« Retirer « X » ? ») — jamais
    /// destructif au clic nu (spec gelé).
    pub mcp_confirmation_retrait: Option<String>,
    /// Miroirs des rects PEINTS de l'onglet MCP pour les tests de clic synthétiques (precedent
    /// `EtatCarteGate.rect_bouton`) — chips, bouton pointillé d'ajout, « Confirmer », pilule
    /// « Serveurs MCP ». Jamais sérialisés (precedent `voir_mcp`). Remis à zero à chaque peinture
    /// du corps MCP.
    pub mcp_rect_chips: Vec<(String, String, Rect)>,
    pub mcp_rect_ajouter: Option<Rect>,
    pub mcp_rect_confirmer: Option<(String, Rect)>,
    pub mcp_rect_pill_mcp: Option<Rect>,
}

impl Default for EtatReglages {
    fn default() -> Self {
        Self {
            url: URL_DEFAUT.to_owned(),
            cle: String::new(),
            timeout_s: TIMEOUT_DEFAUT_S,
            searxng: false,
            modele: String::new(),
            budget_calibre: None,
            seuil_compactage: SEUIL_COMPACTAGE_DEFAUT_PCT,
            methode_compactage: MethodeCompactage::Hybride,
            compactage_automatique: true,
            voir_mcp: false,
            timeout_brut: String::new(),
            timeout_en_edition: false,
            budget_brut: String::new(),
            budget_en_edition: false,
            seuil_brut: String::new(),
            seuil_en_edition: false,
            serveurs: Vec::new(),
            url_searxng: String::new(),
            mcp_etats: HashMap::new(),
            mcp_verdicts: HashMap::new(),
            mcp_ajouts_en_cours: Vec::new(),
            mcp_formulaire_ouvert: false,
            mcp_nom_saisi: String::new(),
            mcp_commande_saisie: String::new(),
            mcp_confirmation_retrait: None,
            mcp_rect_chips: Vec::new(),
            mcp_rect_ajouter: None,
            mcp_rect_confirmer: None,
            mcp_rect_pill_mcp: None,
        }
    }
}

impl EtatReglages {
    /// Les champs persistés sont-ils exactement aux défauts figés du contrat ? (test uniquement)
    #[cfg(test)]
    pub fn est_defaut(&self) -> bool {
        self.url == URL_DEFAUT
            && self.cle.is_empty()
            && self.timeout_s == TIMEOUT_DEFAUT_S
            && !self.searxng
            && self.modele.is_empty()
            && self.budget_calibre.is_none()
            && self.seuil_compactage == SEUIL_COMPACTAGE_DEFAUT_PCT
            && self.methode_compactage == MethodeCompactage::Hybride
            && self.compactage_automatique
            && self.serveurs.is_empty()
            && self.url_searxng.is_empty()
    }
}

/// E11 S2 (option A V10) — budget EFFECTIF affiché et envoyé : valeur du knob ou défaut du
/// contrat — source unique : la constante moteur [`bmad_engine::BUDGET_TOKENS`] (pas de dupliqué
/// 16 384 côté UI).
pub fn budget_effectif(etat: &EtatReglages) -> usize {
    etat.budget_calibre.unwrap_or(bmad_engine::BUDGET_TOKENS)
}

/// E11 S2 — clamp PUR du knob budget : entier > 0 (contrat), séparateurs de milliers retirés
/// (« 16 384 ») ; ≤ 0 clampé à 1, non parseable → valeur précédente (silencieux, jamais de
/// boîte rouge ni de panique).
pub fn valider_budget(brut: &str, courant: usize) -> usize {
    let nette: String = brut
        .chars()
        .filter(|c| *c != ' ' && *c != '\u{a0}' && *c != '\'')
        .collect();
    nette.trim().parse::<usize>().map(|n| n.max(1)).unwrap_or(courant)
}

/// E11 S2 — clamp PUR du knob seuil : domaine 50–100, décimale virgule OU point (« 93,75 ») ;
/// non parseable ou non fini → valeur précédente (silencieux).
pub fn valider_seuil(brut: &str, courant: f64) -> f64 {
    match brut.trim().replace(',', ".").parse::<f64>() {
        Ok(v) if v.is_finite() => v.clamp(50.0, 100.0),
        _ => courant,
    }
}

/// E11 S2 — affichage du seuil : virgule décimale à l'écran (« 93,75 »), point au fichier.
pub fn afficher_seuil(v: f64) -> String {
    format!("{v}").replace('.', ",")
}

/// E11 S2 — libellés écran des deux méthodes du sélecteur (vocabulaire figé V10 — deux valeurs
/// seulement, aucune saisie libre).
pub fn methode_affichage(m: MethodeCompactage) -> &'static str {
    match m {
        MethodeCompactage::DelestageSeul => "Délestage seul",
        MethodeCompactage::Hybride => "Hybride",
    }
}

/// E11 S2 — vocabulaire FICHIER de la méthode (`methode_compactage =` du fichier plat — même
/// vocabulaire que la ligne `compactage` du ledger).
fn methode_cle(m: MethodeCompactage) -> &'static str {
    match m {
        MethodeCompactage::DelestageSeul => "delestage_seul",
        MethodeCompactage::Hybride => "hybride",
    }
}

// --- Persistance (E05-REQ-07) — premier writer runtime du cockpit ---------------------------------

/// Sérialisation plate « clé = valeur » : zéro dépendance ajoutée à `bmad-ui`, esprit
/// « filesystem = base de données ». L'en-tête documente le fichier — c'est LE fichier documenté
/// du contrat (décision Gilles 2026-12-20).
pub fn serialiser(etat: &EtatReglages) -> String {
    let mut brut = format!(
        "# Config app du cockpit BMAStudio — écrite par l'app elle-même.\n\
         # Jamais sous `_bmad/` (solution design §Configuration). Clé API en clair ici tant que\n\
         # le trousseau OS n'est pas branché (décision 2026-12-20 — reporté à S2/moteur).\n\
         url = {}\n\
         cle_api = {}\n\
         timeout_s = {}\n\
         searxng = {}\n\
         modele = {}\n\
         # E11 S2 (AD-21/V10) — knobs de compactage : point décimal au fichier (machine),\n\
         # virgule à l'écran ; le parser accepte les deux.\n\
         seuil_compactage = {}\n\
         methode_compactage = {}\n\
         compactage_automatique = {}\n{}",
        etat.url,
        etat.cle,
        etat.timeout_s,
        if etat.searxng { 1 } else { 0 },
        etat.modele,
        // E11 S2 — knobs toujours explicites (réglés ou défauts du contrat) : le fichier porte la
        // valeur EFFECTIVE lue par le moteur à chaque assemblage.
        format!("{}", etat.seuil_compactage),
        methode_cle(etat.methode_compactage),
        if etat.compactage_automatique { 1 } else { 0 },
        // E06-REQ-04 / AD-6 — champ OPTIONNEL : non sérialisé quand `None` (défaut), le fichier
        // plat ne porte jamais de `budget_calibre =` fantôme avant la calibration Winston ou un
        // réglage du knob budget (option A V10).
        etat.budget_calibre.map(|b| format!("budget_calibre = {b}\n")).unwrap_or_default(),
    );
    // E12 S2 — MCP : `url_searxng` clé scalaire comme les autres ; UNE ligne `mcp_serveur =
    // <JSON ServeurMcpMiroir>` PAR serveur, dans l'ordre (Design Notes : descriptions/schémas
    // portent des caractères arbitraires — le JSON serde fait l'aller-retour TEL QUEL des types
    // core déjà testés ; le parser split sur le PREMIER `=` — un JSON contenant des `=` reste
    // sans ambiguïté).
    brut.push_str(&format!("url_searxng = {}\n", etat.url_searxng));
    for serveur in &etat.serveurs {
        if let Ok(json) = serde_json::to_string(serveur) {
            brut.push_str(&format!("mcp_serveur = {json}\n"));
        }
    }
    brut
}

/// Parser défensif : ligne inconnue, champ absent ou valeur invalide → repli sur le défaut figé
/// DE CE CHAMP (matrice EDGE_CORRUPT_FILE — jamais de panique, jamais d'écrasage silencieux).
/// Une paire de guillemets identiques environnants est strippée à la lecture (bug backlog 5) :
/// une config écrite à la main emploie l'idiome TOML (`url = "http://…"` dans un fichier
/// `.toml`) — lu littéral, la valeur serait corrompue (F4 E08 S4 : URL invalide, « LM Studio
/// semble éteint » sans connexion TCP). L'écriture n'quote JAMAIS ([`serialiser`]).
pub fn parser(brut: &str) -> EtatReglages {
    let mut etat = EtatReglages::default();
    for ligne in brut.lines() {
        let ligne = ligne.trim();
        if ligne.is_empty() || ligne.starts_with('#') {
            continue;
        }
        let Some((cle, valeur)) = ligne.split_once('=') else { continue };
        // Bug backlog 5 — strip défensif d'une paire de guillemets identiques environnants,
        // appliqué UNIFORMÉMENT aux scalaires avant interprétation : un fichier quoté se charge
        // exactement comme un fichier non quoté (BUG-04 — no-op sans guillemets).
        let valeur = strip_guillemets(valeur.trim());
        match cle.trim() {
            "url" if !valeur.is_empty() => etat.url = valeur.to_owned(),
            "cle_api" => etat.cle = valeur.to_owned(),
            "timeout_s" => {
                if let Ok(n) = valeur.parse::<u64>() {
                    if n > 0 {
                        etat.timeout_s = n;
                    }
                }
            }
            "searxng" => etat.searxng = matches!(valeur, "1" | "true"),
            "modele" => etat.modele = valeur.to_owned(),
            "budget_calibre" => {
                // E11 S2 — contrat entier > 0 : ≤ 0 refusé (comme le timeout refuse 0) — repli
                // défaut honnête, jamais de panique.
                if let Ok(n) = valeur.parse::<usize>() {
                    if n > 0 {
                        etat.budget_calibre = Some(n);
                    }
                }
            }
            "seuil_compactage" => {
                // E11 S2 — point au fichier, virgule acceptée ; domaine 50–100 (bornes du knob) ;
                // hors domaine ou non numérique → défaut du contrat (93,75).
                if let Ok(v) = valeur.replace(',', ".").parse::<f64>() {
                    if v.is_finite() && (50.0..=100.0).contains(&v) {
                        etat.seuil_compactage = v;
                    }
                }
            }
            "methode_compactage" => match valeur {
                "delestage_seul" => etat.methode_compactage = MethodeCompactage::DelestageSeul,
                "hybride" => etat.methode_compactage = MethodeCompactage::Hybride,
                _ => {} // valeur inconnue → défaut du contrat (Hybride).
            },
            "compactage_automatique" => {
                // E11 S2 — défaut Activé : « 0 »/« false » éteignent ; toute autre valeur (y compris
                // inconnue) retombe sur le défaut du contrat.
                etat.compactage_automatique = !matches!(valeur, "0" | "false");
            }
            "url_searxng" => etat.url_searxng = valeur.to_owned(),
            "mcp_serveur" => {
                // E12 S2 — UNE ligne JSON par serveur (accumulateur : les lignes même-clé sont
                // toutes prises, dans l'ordre). Ligne corrompue → sautée SANS écraser les autres
                // entrées ni paniquer (INV-3 — esprit EDGE_CORRUPT_FILE). `nom` déjà présent →
                // ligne sautée (un doublon ferait rendre deux cartes la PREMIÈRE entrée et
                // casserait le toggle chips `position` / retirer `retain`).
                if let Ok(serveur) = serde_json::from_str::<ServeurMcpMiroir>(valeur) {
                    if !serveur.nom.is_empty() && !etat.serveurs.iter().any(|s| s.nom == serveur.nom) {
                        etat.serveurs.push(serveur);
                    }
                }
            }
            _ => {} // ligne inconnue : compatibilité forward — n'écrase jamais un champ connu.
        }
    }
    etat
}

/// Strippe une paire de guillemets identiques environnants (`"x"` → `x`) — défensif LECTURE
/// seule ; l'écriture n'quote JAMAIS ([`serialiser`]). Volontairement identique à
/// `memoire_projet::strip_guillemets` (même format plat, même esprit de lecture défensive —
/// duplication plutôt que couplage inter-modules). Guillemets non appariés : la valeur reste
/// littérale — jamais de réparation à moitié.
///
/// Limite documentée (famille scalaire brut, E13 S2) : une valeur qui COMMENCE ET FINIT par le
/// même guillemet est indissociable d'une chaîne quotée — l'écriture brute + le strip à la
/// lecture acceptent cette limite (l'alternative, citation à l'écriture + escaping, changerait
/// le contrat documenté du `config.toml`).
fn strip_guillemets(v: &str) -> &str {
    if v.len() >= 2 {
        let bytes = v.as_bytes();
        let premier = bytes[0];
        let dernier = bytes[bytes.len() - 1];
        if (premier == b'"' && dernier == b'"') || (premier == b'\'' && dernier == b'\'') {
            return &v[1..v.len() - 1];
        }
    }
    v
}

/// Base de config utilisateur (`$XDG_CONFIG_HOME` ou `~/.config`) ; `None` si aucune base
/// résoluble. RÉUTOIRE partagé : la mémoire projet (`memoire_projet`, backlog 16) vit à côté
/// de `config.toml` — jamais dans le repo du projet ouvert (décision Gilles 2026-12-19).
pub fn base_config() -> Option<PathBuf> {
    std::env::var_os("XDG_CONFIG_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").filter(|v| !v.is_empty()).map(|h| PathBuf::from(h).join(".config")))
}

/// Chemin du fichier documenté sous la base de config utilisateur ; `None` si aucune base
/// résoluble (ni XDG_CONFIG_HOME ni HOME) — l'app continue alors sans persistance, log explicite.
pub fn chemin_config() -> Option<PathBuf> {
    Some(chemin_sous(&base_config()?))
}

fn chemin_sous(base: &Path) -> PathBuf {
    base.join("bma-studio").join("config.toml")
}

/// Chargement au boot : fichier absent ou illisible → défauts figés, sans bruit. La référence
/// « dernier écrit » côté shell est la sérialisation de CET état : le fichier disque n'est donc
/// jamais écrasé avant une édition explicite (matrice EDGE_CORRUPT_FILE).
pub fn charger() -> EtatReglages {
    parser(&chemin_config().and_then(|c| std::fs::read_to_string(c).ok()).unwrap_or_default())
}

/// Écriture du fichier documenté (création du répertoire si absent). Ne touche JAMAIS `_bmad/`.
pub fn enregistrer(contenu: &str) -> std::io::Result<()> {
    let chemin = chemin_config().ok_or_else(|| {
        std::io::Error::new(std::io::ErrorKind::NotFound, "ni XDG_CONFIG_HOME ni HOME résoluble")
    })?;
    if let Some(parent) = chemin.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(chemin, contenu)
}

// --- Événements MCP poussés → état transitoire (E12 S2, fonction PURE — AD-19) ------------------------

/// E12 S2 — consommation PURE des événements MCP poussés (la glu du pompage vit dans `pont`,
/// la sémantique ici — même discipline que [`chat::appliquer`]). Appelée par
/// [`super::pont::pomper_evenements`] à CHAQUE événement (ordre de la file préservé) :
/// - [`EngineEvent::ServeurMcpEtat`] → map des états (pill/collision) + map des verdicts (dot) —
///   `Actif`/`Arrete`/`Collision` n'écrasent JAMAIS le verdict (INV-2 : dot = verdict de la
///   DERNIÈRE sonde, pill = état réel du processus) ; un verdict terminal consomme l'ajout en
///   attente (Connecte → tous cochés depuis le cache ; Injoignable → listé sans coches) ;
/// - [`EngineEvent::ServeurMcpOutils`] (décision Q1) → cache écrit en config + TOUS les noms
///   cochés si l'ajout est en attente (un re-test ne rafraîchit que le cache, jamais les coches —
///   idiome `cache_outils` vs `cocher_tout` de S1) ;
/// - serveur ABSENT de la config → poussée IGNORÉE (le retrait gagne — un état poussé avant un
///   retrait ne ranime jamais une carte disparue) ;
/// - tout autre variant → ignoré (AD-14 — même garde `_ => {}` que `chat::appliquer`).
pub fn appliquer_evt_mcp(etat: &mut EtatReglages, evenement: &EngineEvent) {
    match evenement {
        EngineEvent::ServeurMcpEtat { serveur, etat: etat_serveur } => {
            // Garde : état poussé pour un serveur absent de la config → ignoré (retrait gagne).
            if !etat.serveurs.iter().any(|s| &s.nom == serveur) {
                return;
            }
            match etat_serveur {
                EtatServeurMcp::SondeEnCours => {
                    etat.mcp_verdicts.insert(serveur.clone(), VerdictSonde::EnCours);
                }
                EtatServeurMcp::Connecte { outils } => {
                    etat.mcp_verdicts.insert(serveur.clone(), VerdictSonde::Connecte { outils: *outils });
                }
                EtatServeurMcp::Injoignable { cause } => {
                    etat.mcp_verdicts.insert(serveur.clone(), VerdictSonde::Injoignable { cause: cause.clone() });
                }
                // `Actif`/`Arrete`/`Collision` : pill/collision seulement — le verdict intact (INV-2).
                EtatServeurMcp::Actif { .. } | EtatServeurMcp::Arrete { .. } | EtatServeurMcp::Collision { .. } => {}
            }
            etat.mcp_etats.insert(serveur.clone(), etat_serveur.clone());
            // Ajout en attente consommé au PREMIER verdict terminal (Design Notes : « coche-tout
            // au seul geste d'ajout — l'UI suit le moteur »).
            if matches!(etat_serveur, EtatServeurMcp::Connecte { .. } | EtatServeurMcp::Injoignable { .. })
                && etat.mcp_ajouts_en_cours.iter().any(|n| n == serveur)
            {
                etat.mcp_ajouts_en_cours.retain(|n| n != serveur);
                if let Some(serveur_cfg) = etat.serveurs.iter_mut().find(|s| &s.nom == serveur) {
                    if matches!(etat_serveur, EtatServeurMcp::Connecte { .. }) {
                        serveur_cfg.outils_coches = serveur_cfg.outils_decouverts.iter().map(|o| o.nom.clone()).collect();
                    } else {
                        serveur_cfg.outils_coches.clear(); // listé sans coches — honnête.
                    }
                }
            }
        }
        EngineEvent::ServeurMcpOutils { serveur, outils } => {
            // Garde : serveur absent de la config → poussée ignorée (retrait gagne).
            let Some(serveur_cfg) = etat.serveurs.iter_mut().find(|s| &s.nom == serveur) else {
                return;
            };
            serveur_cfg.outils_decouverts = outils.clone(); // cache rafraîchi à chaque sonde (INV-3).
            if etat.mcp_ajouts_en_cours.iter().any(|n| n == serveur) {
                etat.mcp_ajouts_en_cours.retain(|n| n != serveur);
                serveur_cfg.outils_coches = outils.iter().map(|o| o.nom.clone()).collect(); // spec gelée.
            }
            // Re-test (Tester/Explorer) : cache rafraîchi, COCHES INTACTES.
        }
        _ => {} // AD-14 — variants inconnus ignorés (même garde que `chat::appliquer`, vérifié L511).
    }
}

// --- Peinture du panneau flottant au comp regfloat.png (E05-REQ-08, slice S3) ----------------------

fn galley(ui: &egui::Ui, texte: &str, taille: f32, couleur: Color32) -> std::sync::Arc<egui::Galley> {
    ui.ctx()
        .fonts(|f| f.layout_no_wrap(texte.to_owned(), egui::FontId::new(taille, egui::FontFamily::Proportional), couleur))
}

/// Galley enveloppée à `largeur` — paragraphes du comp (intro, étapes, descriptions d'états).
fn galley_wrap(ui: &egui::Ui, texte: &str, taille: f32, couleur: Color32, largeur: f32) -> std::sync::Arc<egui::Galley> {
    ui.ctx()
        .fonts(|f| f.layout(texte.to_owned(), egui::FontId::new(taille, egui::FontFamily::Proportional), couleur, largeur))
}

/// Galley italique (placeholder « Aucune clé requise… » du comp : italique + FAINT). Shear
/// synthétique d'epaint (`TextFormat::italics` = haut décalé de 25 % de la hauteur, epaint
/// text_layout.rs) — aucune fonte embarquée nécessaire, même principe que le gras simulé
/// (double tracé, revue 3.3). Le hint d'egui ne peut pas servir ici : peint en
/// `weak_text_color` (bien plus clair que FAINT) et sans italique.
fn galley_italique(ui: &egui::Ui, texte: &str, taille: f32, couleur: Color32) -> std::sync::Arc<egui::Galley> {
    let job = egui::text::LayoutJob {
        text: texte.to_owned(),
        sections: vec![egui::text::LayoutSection {
            leading_space: 0.0,
            byte_range: 0..texte.len(),
            format: egui::text::TextFormat {
                font_id: egui::FontId::new(taille, egui::FontFamily::Proportional),
                color: couleur,
                italics: true,
                ..Default::default()
            },
        }],
        ..Default::default()
    };
    ui.ctx().fonts(|f| f.layout_job(job))
}

/// Contour 1 px --line des champs du comp (regfloat.png échantillonné le 2026-12-21 : LINE sur
/// le bord extérieur — border-box CSS, d'où `StrokeKind::Inside`), rayon 8 px comme les boutons
/// du comp. Le remplissage vient du widget TextEdit (`extreme_bg_color` = SOFT, main.rs).
fn contour_champ(painter: &egui::Painter, rect: Rect, p: f32) {
    painter.rect_stroke(
        rect,
        CornerRadius::same((8.0 * p).round() as u8),
        Stroke::new(p, super::LINE),
        egui::StrokeKind::Inside,
    );
}

/// Conteneur comp d'un champ de saisie : remplissage SOFT + contour 1 px --line, rayon 8 px,
/// alloué au curseur puis le TextEdit posé dessus avec `frame(false)`. Le frame d'egui (rect
/// arrondi 4 px + liseré propre) ne correspondait pas au comp et laissait un chevron de
/// remplissage hors contour aux coins (capture Gilles 2026-12-21) ; `response.rect` d'un TextEdit
/// étant le rect intérieur (marge), le rect extérieur est ici donné directement à `put`.
/// Retour d'état de focus non défini au comp : liseré accent sur la boîte focalisée.
fn boite_champ(
    ui: &mut egui::Ui,
    largeur: f32,
    hauteur: f32,
    edit: egui::TextEdit<'_>,
    p: f32,
) -> (egui::Response, Rect) {
    let outer = Rect::from_min_size(ui.cursor().min, egui::vec2(largeur, hauteur));
    ui.allocate_rect(outer, Sense::hover());
    let r = CornerRadius::same((8.0 * p).round() as u8);
    ui.painter().rect_filled(outer, r, super::SOFT);
    contour_champ(ui.painter(), outer, p);
    let resp = ui.put(outer, edit);
    if resp.has_focus() {
        ui.painter().rect_stroke(
            outer,
            r,
            Stroke::new(p, super::ACCENT.gamma_multiply(0.65)),
            egui::StrokeKind::Inside,
        );
    }
    (resp, outer)
}

/// Commit du timeout à la perte du focus : parse le texte brut et borne à l'intervalle du contrat
/// 1..=3600 ; texte non parseable = valeur précédente conservée (jamais d'impasse — même clamp
/// que l'ancien DragValue).
fn valider_timeout(brut: &str, courant: u64) -> u64 {
    brut.trim().parse::<u64>().unwrap_or(courant).clamp(1, 3600)
}

/// Gestes de la fenêtre remontés au shell (dispatch main.rs) : clic ping « Tester la connexion » /
/// « Réessayer » (3.2), clic ✕ de l'en-tête du comp (E05-REQ-08 CLOSE_X — même effet qu'Esc) et
/// clic « Évaluer le modèle » de la carte gate (E07-REQ-04 — le SEUL geste consommant des tokens).
#[derive(Debug, Default, PartialEq)]
pub struct Gestes {
    pub clic_ping: bool,
    pub fermer: bool,
    /// E07-REQ-04 — clic sur « Évaluer le modèle » de la carte gate ; le shell construit un
    /// `ConfigGate` depuis l'`EtatReglages` EN MÉMOIRE et appelle `gate::lancer_evaluation`.
    pub clic_evaluer: bool,
    /// E12 S2 — clic sur la pilule « Serveurs MCP » : listing local + sondes
    /// (`ExplorerServeursMcp`) à CHAQUE ouverture (INV-1 — le seul point qui bascule `voir_mcp`).
    pub explorer_mcp: bool,
    /// E12 S2 — « Tester » par carte : re-sonde manuelle (`TesterServeurMcp`) — le dot redevient
    /// le verdict de CETTE sonde (INV-2).
    pub tester_mcp: Option<String>,
    /// E12 S2 — « Connecter » du formulaire inline : (nom, commande TELLE QUE SAISIE) →
    /// `AjouterServeurMcp` (jamais de commande vide — le bouton est désactivé peinture et le
    /// garde-fou structurel vit au dispatch main.rs).
    pub ajouter_mcp: Option<(String, String)>,
    /// E12 S2 — « Confirmer » de la confirmation de retrait → `RetirerServeurMcp` (le seul clic
    /// destructeur : « Annuler » ne monte AUCUN geste).
    pub retirer_mcp: Option<String>,
}

/// Rect du bouton ✕ dans l'en-tête du comp (`.xbtn` : haut droite) — exposé pour le test
/// d'interaction rail qui pilote un clic synthétique dessus.
pub fn rect_fermer(rect: Rect, p: f32) -> Rect {
    let xbtn = 30.0 * p;
    Rect::from_min_size(
        pos2(rect.right() - 26.0 * p - xbtn, rect.top() + (62.0 * p - xbtn) * 0.5),
        egui::vec2(xbtn, xbtn),
    )
}

/// Peint la fenêtre flottante Réglages au comp `regfloat.png` : en-tête (h2 + sous-titre fp-role
/// par onglet + ✕), ligne web en tête, onglets pilule, corps deux colonnes (formulaire + panneau
/// droit explicatif). SEULE la couche du dessus est interactive. Retourne les gestes (clic ping,
/// clic ✕) — le shell consomme `fermer` par un pop de pile.
pub fn peindre_panneau(
    ui: &mut egui::Ui,
    rect: Rect,
    etat: &mut EtatReglages,
    ping: &mut super::ping::EtatPing,
    carte: &mut EtatCarteGate,
    interactive: bool,
) -> Gestes {
    let p = ui.pixels_per_point();
    let mut gestes = Gestes::default();

    // E11 S2 (V10) — échange de style SCOPED : scrollbar overlay 8 px pour la colonne gauche
    // défilante de cet onglet. Le chat est GELÉ (sa scrollbar native n'est pas touchée) : le
    // style est restauré avant le retour de la peinture du panneau.
    let (bar_avant, flottante_avant) = {
        let s = ui.ctx().style().spacing.scroll;
        (s.bar_width, s.floating_width)
    };
    ui.ctx().style_mut(|s| {
        s.spacing.scroll.bar_width = 8.0;
        s.spacing.scroll.floating_width = 8.0;
    });

    // Frame identique aux panneaux à contenu réel (idiome carte E03).
    let r = CornerRadius::same((14.0 * p).round() as u8);
    ui.painter().rect_filled(rect, r, super::PANEL);
    ui.painter().rect_stroke(rect, r, Stroke::new(p, super::LINE), egui::StrokeKind::Middle);

    let pad = 26.0 * p; // padding horizontal du comp (.reghead/.regweb/.regtabs : 26 px).

    // --- En-tête du comp (.reghead) : h2 + sous-titre fp-role par onglet + ✕. Le chrome S1
    // (pastille titre, pied « Échap referme · clic hors panneau ») est retiré — le fp-role porte
    // l'info Esc (Design Notes S3) ; clic backdrop inchangé.
    let entree_h = 62.0 * p;
    let g_titre = galley(ui, "Réglages", 16.0, super::TEXT);
    ui.painter().galley(pos2(rect.left() + pad, rect.top() + 12.0 * p), g_titre, super::TEXT);
    let sous_titre = if etat.voir_mcp {
        "paramètre courant : Serveurs MCP · sélection des outils par session"
    } else {
        "paramètre courant : Serveur d'inférence · la fenêtre flotte au-dessus du cockpit, Esc pour refermer"
    };
    let g_sous = galley(ui, sous_titre, 11.0, super::MUTED);
    ui.painter().galley(pos2(rect.left() + pad, rect.top() + 34.0 * p), g_sous, super::MUTED);

    // ✕ du comp (CLOSE_X) : la couche se referme exactement comme au clavier (Esc).
    let xbtn = rect_fermer(rect, p);
    let (clic_x, survole_x) = if interactive {
        let resp = ui.interact(xbtn, Id::new("reglages_fermer"), Sense::click());
        (resp.clicked(), resp.hovered())
    } else {
        (false, false)
    };
    // ✕ tracé à la main (deux traits croisés) : le glyphe U+2715 tombe en tofu dans la police
    // embarquée — le trait dessiné est indépendant de la fonte et net au comp (revue visuelle).
    let coul_x = if survole_x { super::TEXT } else { super::FAINT };
    let d = 5.0 * p;
    ui.painter().line_segment(
        [pos2(xbtn.center().x - d, xbtn.center().y - d), pos2(xbtn.center().x + d, xbtn.center().y + d)],
        Stroke::new(1.6 * p, coul_x),
    );
    ui.painter().line_segment(
        [pos2(xbtn.center().x - d, xbtn.center().y + d), pos2(xbtn.center().x + d, xbtn.center().y - d)],
        Stroke::new(1.6 * p, coul_x),
    );
    if clic_x {
        gestes.fermer = true;
    }
    ui.painter().line_segment(
        [pos2(rect.left(), rect.top() + entree_h), pos2(rect.right(), rect.top() + entree_h)],
        Stroke::new(p, super::LINE),
    );

    // --- Ligne web en tête (E05-REQ-06, demande Gilles 2026-12-16) : présente sur les deux
    // onglets, au-dessus des onglets. Plan « dégradés conformes mockup » : la bande `.regweb` du
    // comp est `linear-gradient(90deg, rgba(90,162,255,.08), transparent 75%)` — dégradé RÉEL via
    // [`crate::degrade`].
    let y_web = rect.top() + entree_h;
    let web_h = 46.0 * p;
    let ligne_web = Rect::from_min_size(pos2(rect.left(), y_web), egui::vec2(rect.width(), web_h));
    // SITE-3 « ajuster » (correctif premultiplié review #1, mesuré 2026-12-28) : l'alpha exact du
    // comp (.08 → byte 20) peint dans le pipeline premultiplié d'egui (texture stockée en lumière
    // LINEAIRE, blend linéaire) rendait côté gauche (39,61,90) contre la cible regfloat.png
    // (28,35,46) ; mesures intermédiaires byte 3 → (28,39,56), byte 2 → (28,36,53) = retenu
    // (r exact, g +1, b +7 — le résiduel bleu est un écart PAR CANAL du comp promu, qu'une seule
    // constante ne ferme pas ; descendre plus bas rabattrait r/g sous la cible). Byte CALIBRÉ par
    // échantillonnage pixel (pas l'alpha du comp) : même rôle que l'ancien TEINTE_WEB=1 absorbait
    // pour les 3 cercles additifs — le quirk d'egui, pas le comp, se corrige ici. Recalibrer
    // UNIQUEMENT par mesure (captures evidence-degrades-mockup).
    let accent_web = Color32::from_rgba_unmultiplied(super::ACCENT.r(), super::ACCENT.g(), super::ACCENT.b(), 2);
    let transparent = Color32::from_rgba_unmultiplied(super::ACCENT.r(), super::ACCENT.g(), super::ACCENT.b(), 0);
    crate::degrade::peindre_lineaire_stops(
        ui.ctx(),
        &ui.painter(),
        ligne_web,
        90.0,
        &[(0.0, accent_web), (0.75, transparent), (1.0, transparent)],
        0.0,
        crate::degrade::BLANC,
    );
    ui.painter().line_segment(
        [pos2(rect.left(), ligne_web.bottom()), pos2(rect.right(), ligne_web.bottom())],
        Stroke::new(p, super::LINE),
    );
    peindre_ligne_web(ui, ligne_web, etat, interactive, p);

    // --- Onglets pilule du comp (.regtabs/.regtab) : le second est posé vide honnêtement
    // jusqu'à P5 (borne epic) : état vide honnête, rien d'inventé.
    let ligne_onglets = Rect::from_min_size(
        pos2(rect.left() + pad, ligne_web.bottom() + 14.0 * p),
        egui::vec2(rect.width() - 2.0 * pad, 30.0 * p),
    );
    peindre_onglets(ui, ligne_onglets, etat, interactive, &mut gestes);

    // --- Corps en deux colonnes (grille du comp 1.35fr/1fr) — onglet inférence ou onglet MCP.
    let corps = Rect::from_min_max(
        pos2(rect.left(), ligne_onglets.bottom() + 14.0 * p),
        pos2(rect.right(), rect.bottom()),
    );
    if etat.voir_mcp {
        // Miroirs des rects peints remis à zero à chaque frame (tests de clic synthétiques —
        // precedent `EtatCarteGate.rect_bouton`).
        etat.mcp_rect_chips.clear();
        etat.mcp_rect_ajouter = None;
        etat.mcp_rect_confirmer = None;
        peindre_corps_mcp(ui, corps, etat, interactive, p, &mut gestes);
    } else {
        peindre_corps_serveur(ui, corps, etat, ping, carte, interactive, p, &mut gestes);
    }
    ui.ctx().style_mut(|s| {
        s.spacing.scroll.bar_width = bar_avant;
        s.spacing.scroll.floating_width = flottante_avant;
    });
    gestes
}

/// Onglets pilule du comp : active = fond softacc translucide + liseré accent (`.regtab.on`),
/// inactive = fond panel + liseré line. Clic → change d'onglet (`voir_mcp`, jamais persisté).
fn peindre_onglets(ui: &egui::Ui, ligne: Rect, etat: &mut EtatReglages, interactive: bool, gestes: &mut Gestes) {
    let p = ui.pixels_per_point();
    let labels = ["Serveur d'inférence", "Serveurs MCP"];
    let actif = usize::from(etat.voir_mcp);
    let mut x = ligne.left();
    for (i, libelle) in labels.iter().enumerate() {
        let g = galley(ui, libelle, 12.0, if i == actif { super::TEXT } else { super::MUTED });
        let w = g.size().x + 32.0 * p;
        let zone = Rect::from_min_size(pos2(x, ligne.top()), egui::vec2(w, ligne.height()));
        if i == 1 {
            etat.mcp_rect_pill_mcp = Some(zone); // miroir test clic synthétique.
        }
        if interactive && ui.interact(zone, Id::new(("reglages_onglet", i)), Sense::click()).clicked() {
            etat.voir_mcp = i == 1;
            // E12 S2 (INV-1) — LE clic sur la pilule MCP pose l'exploration : listing local +
            // sondes à CHAQUE affichage de l'onglet (seul point qui bascule `voir_mcp`).
            if i == 1 {
                gestes.explorer_mcp = true;
            }
        }
        let r_pill = CornerRadius::same((ligne.height() * 0.5).round() as u8);
        if i == actif {
            ui.painter().rect_filled(zone, r_pill, super::ACCENT.gamma_multiply(0.13));
            ui.painter().rect_stroke(zone, r_pill, Stroke::new(p, super::ACCENT.gamma_multiply(0.35)), egui::StrokeKind::Middle);
        } else {
            ui.painter().rect_filled(zone, r_pill, super::PANEL);
            ui.painter().rect_stroke(zone, r_pill, Stroke::new(p, super::LINE), egui::StrokeKind::Middle);
        }
        ui.painter().galley(
            pos2(zone.center().x - g.size().x * 0.5, zone.center().y - g.size().y * 0.5),
            g,
            if i == actif { super::TEXT } else { super::MUTED },
        );
        x += w + 9.0 * p; // gap du comp (.regtabs gap 9).
    }
}

/// Ligne web en tête du comp (.regweb) : label micro gras + switch agrandi + wording d'état
/// (toggleWeb) + mention droite « margin-left:auto ». Le clic ne fait que basculer le flag —
/// CONSOMMÉ depuis E13 S1 : le flag est persisté et miroité au moteur par `ConfigurerMcp`
/// (état COMPLET à chaque édition) ; éteint (défaut), zéro émission (E13-REQ-01).
fn peindre_ligne_web(ui: &egui::Ui, ligne: Rect, etat: &mut EtatReglages, interactive: bool, p: f32) {
    let cy = ligne.center().y;
    let x0 = ligne.left() + 26.0 * p;

    // Label micro du comp : color:var(--text) + font-weight:800 (dashboard-native.html L395).
    // La police embarquée n'a qu'une graisse : le gras est simulé par un second tracé décalé
    // d'un demi-pixel — gardé seulement s'il reste net à la taille du comp (jugé sur capture
    // fraîche ; sinon laisser régulier, écart de graisse différé séparément).
    let g_lab = galley(ui, "RECHERCHE WEB DES AGENTS", 10.5, super::TEXT);
    let w_lab = g_lab.size().x;
    let pos_lab = pos2(x0, cy - g_lab.size().y * 0.5);
    ui.painter().galley(pos_lab, g_lab.clone(), super::TEXT);
    ui.painter().galley(pos_lab + egui::vec2(0.5 * p, 0.0), g_lab, super::TEXT);
    let x = x0 + w_lab + 15.0 * p;

    // Switch du comp (54×29, knob) — éteint : fond P2 + liseré ; activé : accent plein.
    let sw_w = 54.0 * p;
    let sw_h = 29.0 * p;
    let zone = Rect::from_min_size(pos2(x, cy - sw_h * 0.5), egui::vec2(sw_w, sw_h));
    if interactive && ui.interact(zone, Id::new("reglages_switch_searxng"), Sense::click()).clicked() {
        etat.searxng = !etat.searxng;
    }
    // Switch du comp : OFF = fond P2 + bord SWITCH_BORD #3a4150 1.5px ; ON =
    // `linear-gradient(135deg, var(--deep), var(--accent))` + knob BLANC_DOUX #F4FAFF (plan
    // « dégradés conformes mockup » — dégradé réel via [`crate::degrade`], bord du comp au lieu
    // de LINE, knob au lieu de TEXT).
    let r_pill = CornerRadius::same((sw_h * 0.5).round() as u8);
    if etat.searxng {
        crate::degrade::peindre_lineaire(
            ui.ctx(),
            &ui.painter(),
            zone,
            135.0,
            super::ACCENT_DEEP,
            super::ACCENT,
            sw_h * 0.5,
            crate::degrade::BLANC,
        );
    } else {
        ui.painter().rect_filled(zone, r_pill, super::P2);
        ui.painter().rect_stroke(zone, r_pill, Stroke::new(1.5 * p, super::SWITCH_BORD), egui::StrokeKind::Middle);
    }
    let knob_r = sw_h * 0.5 - 4.5 * p;
    let knob_x = if etat.searxng { zone.right() - 4.5 * p - knob_r } else { zone.left() + 4.5 * p + knob_r };
    ui.painter().circle_filled(pos2(knob_x, cy), knob_r, if etat.searxng { super::BLANC_DOUX } else { super::FAINT });

    // Wording d'état du comp (toggleWeb : Éteint/Activé).
    let etat_txt = if etat.searxng {
        "Activé — les agents peuvent chercher sur le web (SearXNG, sans clé)."
    } else {
        "Éteint — zéro recherche émise, le modèle joue sans web."
    };
    let g_etat = galley(ui, etat_txt, 11.0, super::MUTED);
    ui.painter().galley(pos2(zone.right() + 15.0 * p, cy - g_etat.size().y * 0.5), g_etat, super::MUTED);

    // Mention droite du comp.
    let g_men = galley(ui, "Moteur libre compatible SearXNG · aucune clé API requise", 10.0, super::FAINT);
    ui.painter().galley(pos2(ligne.right() - 26.0 * p - g_men.size().x, cy - g_men.size().y * 0.5), g_men, super::FAINT);
}

/// Corps deux colonnes de l'onglet « Serveur d'inférence » : formulaire à gauche (1.35fr),
/// panneau droit explicatif à droite (1fr), filet séparateur au bord du comp (.regform).
fn peindre_corps_serveur(
    ui: &mut egui::Ui,
    corps: Rect,
    etat: &mut EtatReglages,
    ping: &mut super::ping::EtatPing,
    carte: &mut EtatCarteGate,
    interactive: bool,
    p: f32,
    gestes: &mut Gestes,
) {
    let col_gauche = corps.width() * 1.35 / 2.35;
    let x_div = corps.left() + col_gauche;
    ui.painter().line_segment(
        [pos2(x_div, corps.top()), pos2(x_div, corps.bottom())],
        Stroke::new(p, super::LINE),
    );
    let zone_form = Rect::from_min_max(pos2(corps.left(), corps.top()), pos2(x_div, corps.bottom()));
    let zone_droit = Rect::from_min_max(pos2(x_div, corps.top()), pos2(corps.right(), corps.bottom()));
    peindre_champs_serveur(ui, zone_form, etat, ping, carte, interactive, p, gestes);
    peindre_panneau_droit(ui, zone_droit, p);
}

/// Champs de l'onglet « Serveur d'inférence » au comp : libellés micro entiers, `rrowline`
/// (clé flex + boîte numérique « Timeout (s) » sans suffixe), ligne d'action et boîte d'échec
/// CONSERVÉES telles quelles de 3.2, section modèle en dropdown au comp.
fn peindre_champs_serveur(
    ui: &mut egui::Ui,
    zone: Rect,
    etat: &mut EtatReglages,
    ping: &mut super::ping::EtatPing,
    carte: &mut EtatCarteGate,
    interactive: bool,
    p: f32,
    gestes: &mut Gestes,
) {
    let mut clic_ping = false;
    let mut clic_evaluer = false;
    // Sous-UI bornée à la colonne gauche (idiome egui pour les widgets de saisie).
    let interne = zone.shrink2(egui::vec2(26.0 * p, 20.0 * p));
    // Largeur utile du contenu : zone entière moins les deux coussins latéraux de 26 px.
    // `Ui::vertical` prend TOUTE la largeur restante d'une rangée horizontale — sans contrainte
    // explicite, les champs débordaient jusqu'au bord droit du `ScrollArea` et le coussin droit
    // (add_space de fermeture) passait hors clip : invisible (captures 2026-12-24 post-build).
    // `set_width` ci-dessous rend le coussin droit réel.
    let largeur_contenu = (zone.width() - 52.0 * p).max(40.0);
    // Correction post-build (report visuel Gilles 2026-12-24) : la zone de défilement s'étale
    // jusqu'au filet séparateur (`zone` entière, pas `interne`) pour que la scrollbar overlay
    // 8 px Colle au liseré ; l'inset du comp (26 px latéraux, 20 px haut/bas) est reappliqué
    // AUTOUR du contenu — espace vertical avant le `ScrollArea`, coussin horizontal dans sa
    // fermeture. Les champs gardent leur position comp ; la barre flottante d'egui (qui ne
    // réserve RIEN de sa largeur par défaut : `floating_allocated_width` = 0) repose désormais
    // sur la bande vide du coussin, plus sur les bords droits des champs.
    ui.allocate_new_ui(egui::UiBuilder::new().max_rect(zone), |enfant| {
        if !interactive {
            enfant.disable(); // couche dessous de pile : peinte mais inertes.
        }
        enfant.add_space(20.0 * p);

        // E11 S2 (V10) — la colonne gauche devient une zone de défilement VERTICAL : la géométrie
        // de la fenêtre reste GELÉE (OQ1), c'est la colonne qui défile (la section compactage
        // ajoute ~250 px — la norme en 90 vh). Scrollbar overlay 8 px (échange de style scoped,
        // voir `peindre_panneau`) ; padding bas identique au reste de la colonne (rien ne touche
        // la bordure).
        egui::ScrollArea::vertical()
            .id_salt("reglages_colonne_gauche")
            .max_height(interne.height())
            .auto_shrink([false, false])
            // Visibilité native `VisibleWhenNeeded` : le contrat E11-REQ-04 veut « contenu court
            // → pas de scrollbar » ; la fade d'egui (largeur × `show_factor`, repaint piloté par
            // l'app) est le comportement natif accepté par les Design Notes (barre éphémère).
            .show(enfant, |conteneur| {
                conteneur.horizontal(|row| {
                    row.add_space(26.0 * p);
                    row.vertical(|enfant| {
                        enfant.set_width(largeur_contenu); // coussin droit réel (voir ci-dessus)

        // Intro générique au poste du comp (décision OQ2) — copie démo LM Studio/Qwen4 absente.
        let g_intro = galley_wrap(enfant, INTRO_GENERIQUE, 12.0, super::MUTED, enfant.available_width());
        let intro_rect = Rect::from_min_size(enfant.cursor().min, g_intro.size());
        enfant.painter().galley(enfant.cursor().min, g_intro, super::MUTED);
        enfant.advance_cursor_after_rect(intro_rect);
        enfant.add_space(16.0);

        champ_texte(enfant, "URL de base du serveur", &mut etat.url);

        // rrowline du comp : clé API flex + boîte numérique Timeout (110 px, sans suffixe).
        let y_lab = enfant.cursor().min.y;
        let g_lk = galley(enfant, "CLÉ API (OPTIONNELLE)", 10.0, super::FAINT);
        let h_lk = g_lk.size().y;
        enfant.painter().galley(pos2(enfant.cursor().min.x, y_lab), g_lk, super::FAINT);
        let to_w = 110.0 * p;
        let gap = 13.0 * p;
        let largeur = enfant.available_width();
        let x_to = enfant.cursor().min.x + largeur - to_w;
        let g_lt = galley(enfant, "TIMEOUT (S)", 10.0, super::FAINT);
        enfant.painter().galley(pos2(x_to, y_lab), g_lt, super::FAINT);
        enfant.allocate_rect(
            Rect::from_min_size(pos2(enfant.cursor().min.x, y_lab), egui::vec2(largeur, h_lk + 6.0 * p)),
            Sense::empty(),
        );
        enfant.horizontal(|ui| {
            // Le `item_spacing` par défaut d'egui (8 px) s'ajoutait à `add_space(gap)` : le bord
            // droit du timeout débordait de 8 px sur celui du champ URL (capture 2026-12-21).
            // L'écart entre les deux boîtes est exactement `gap`.
            ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);
            let mut edit = egui::TextEdit::singleline(&mut etat.cle)
                .desired_width(f32::INFINITY)
                .frame(false)
                .margin(egui::vec2(14.0 * p, 0.0))
                .vertical_align(egui::Align::Center);
            edit = edit.password(true);
            let (_r_cle, outer_cle) = boite_champ(ui, (largeur - to_w - gap).max(40.0), H_CHAMP * p, edit, p);
            // Placeholder au comp : italique FAINT peint à la main (le hint d'egui serait peint
            // en `weak_text_color`, sans italique) — affiché quand la clé est vide, au même
            // retrait 14 px que la saisie.
            if etat.cle.is_empty() {
                let g_ph = galley_italique(ui, HINT_CLE, 13.0, super::FAINT);
                ui.painter().galley(
                    pos2(outer_cle.left() + 14.0 * p, outer_cle.center().y - g_ph.size().y * 0.5),
                    g_ph,
                    super::FAINT,
                );
            }
            ui.add_space(gap);
            // Timeout : boîte numérique au style du comp — même conteneur que les champs (SOFT +
            // contour LINE), valeur alignée à gauche comme au comp ; édition + clamp 1..=3600 à la
            // perte du focus (sémantique de l'ancien DragValue, dont le bouton gris idle ne
            // correspondait pas au comp).
            if !etat.timeout_en_edition {
                etat.timeout_brut = etat.timeout_s.to_string();
            }
            let edit_to = egui::TextEdit::singleline(&mut etat.timeout_brut)
                .desired_width(f32::INFINITY)
                .frame(false)
                .margin(egui::vec2(14.0 * p, 0.0))
                .vertical_align(egui::Align::Center);
            let (r_to, _outer_to) = boite_champ(ui, to_w, H_CHAMP * p, edit_to, p);
            if r_to.has_focus() {
                etat.timeout_en_edition = true;
            } else if etat.timeout_en_edition {
                etat.timeout_s = valider_timeout(&etat.timeout_brut, etat.timeout_s);
                etat.timeout_brut.clear();
                etat.timeout_en_edition = false;
            }
        });
        enfant.add_space(12.0);

        // Ligne d'action + boîte d'échec : CONSERVÉES telles quelles de 3.2 (INV-1/INV-2).
        if peindre_ligne_action(enfant, ping, interactive, p) {
            clic_ping = true;
        }
        enfant.add_space(10.0);
        if let super::ping::EtatPing::Repondu(Err(cas)) = ping {
            if peindre_boite_echec(enfant, cas, etat.timeout_s, interactive, p) {
                clic_ping = true;
            }
            enfant.add_space(10.0);
        }

        // Séparateur du comp avant la section modèle, puis dropdown au comp.
        enfant.add_space(6.0);
        let y_sep = enfant.cursor().min.y;
        enfant.painter().line_segment(
            [pos2(enfant.cursor().min.x, y_sep), pos2(enfant.cursor().min.x + enfant.available_width(), y_sep)],
            Stroke::new(p, super::LINE),
        );
        enfant.add_space(14.0);
        peindre_section_modeles(enfant, etat, ping, interactive, p);

        // E07-REQ-06 — carte gate capacité en bout de colonne gauche : le verdict porte SUR le
        // modèle de la section au-dessus, elle le suit donc (Design Notes du plan).
        if peindre_carte_gate(enfant, carte, &etat.modele, interactive, p) {
            clic_evaluer = true;
        }

        // E11 S2 (V10) — section « Compactage du contexte » EN BOUT de colonne, après la carte
        // gate (elle porte sur le choix vérifié de modèle au-dessus — même ordre de lecture).
        peindre_section_compactage(enfant, etat, interactive, p);
                    }); // vertical : contenu inset du comp (coussin horizontal de chaque côté)
                }); // horizontal : coussin 26 px — la barre overlay repose sur la bande vide
            }); // ScrollArea::show — son bord droit Colle au filet séparateur
    }); // allocate_new_ui
    gestes.clic_ping |= clic_ping;
    gestes.clic_evaluer |= clic_evaluer;
}

/// E11 S2 (E11-REQ-04, addendum V10) — section « Compactage du contexte » en bout de colonne :
/// les quatre knobs du contrat AD-21, wordings figés, idiomes existants (boîte numérique comme le
/// Timeout, sélecteur face+chevron comme la section Modèle, switch 54×29 comme la ligne web).
/// Zéro champ texte libre : les nombres se clampent silencieusement à la perte du focus, les
/// choix se cliquent. Le budget écrit `budget_calibre` (option A — une seule clé = une seule
/// source) ; les défauts du contrat s'affichent quand la config est absente (16 384 / 93,75 /
/// Hybride / Activé).
fn peindre_section_compactage(ui: &mut egui::Ui, etat: &mut EtatReglages, interactive: bool, p: f32) {
    // Séparateur + micro-label de section (idiome existant — même que la carte gate).
    ui.add_space(14.0);
    let y_sep = ui.cursor().min.y;
    ui.painter().line_segment(
        [pos2(ui.cursor().min.x, y_sep), pos2(ui.cursor().min.x + ui.available_width(), y_sep)],
        Stroke::new(p, super::LINE),
    );
    ui.add_space(12.0);
    let g_lab = galley(ui, "COMPACTAGE DU CONTEXTE", 10.0, super::FAINT);
    let lab_rect = Rect::from_min_size(ui.cursor().min, g_lab.size());
    ui.painter().galley(ui.cursor().min, g_lab, super::FAINT);
    ui.advance_cursor_after_rect(lab_rect);
    ui.add_space(8.0);

    // Intro FIGÉE (EXPERIENCE V10, mot pour mot) — MUTED 10.5 enveloppée.
    let g_intro = galley_wrap(ui, INTRO_COMPACTAGE, 10.5, super::MUTED, ui.available_width());
    let intro_rect = Rect::from_min_size(ui.cursor().min, g_intro.size());
    ui.painter().galley(ui.cursor().min, g_intro, super::MUTED);
    ui.advance_cursor_after_rect(intro_rect);
    ui.add_space(12.0);

    // Rangée budget : micro-label à gauche + boîte numérique 110 px à droite (idiome Timeout).
    let budget = budget_effectif(etat);
    let to_w = 110.0 * p;
    let largeur = ui.available_width();
    let y_lab = ui.cursor().min.y;
    let g_lk = galley(ui, "BUDGET DE CONTEXTE (TOKENS)", 10.0, super::FAINT);
    let h_lk = g_lk.size().y;
    ui.painter().galley(pos2(ui.cursor().min.x, y_lab), g_lk, super::FAINT);
    ui.allocate_rect(
        Rect::from_min_size(pos2(ui.cursor().min.x, y_lab), egui::vec2(largeur, h_lk + 6.0 * p)),
        Sense::empty(),
    );
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);
        ui.add_space((largeur - to_w).max(0.0));
        if !etat.budget_en_edition {
            etat.budget_brut = super::rail::miles(budget); // séparateur de milliers « 16 384 ».
        }
        let edit = egui::TextEdit::singleline(&mut etat.budget_brut)
            .desired_width(f32::INFINITY)
            .frame(false)
            .margin(egui::vec2(14.0 * p, 0.0))
            .vertical_align(egui::Align::Center);
        let (r_b, _) = boite_champ(ui, to_w, H_CHAMP * p, edit, p);
        if r_b.has_focus() {
            etat.budget_en_edition = true;
        } else if etat.budget_en_edition {
            // Option A V10 : le knob écrit `budget_calibre` (une seule clé = une seule source).
            etat.budget_calibre = Some(valider_budget(&etat.budget_brut, budget));
            etat.budget_brut.clear();
            etat.budget_en_edition = false;
        }
    });
    ui.add_space(12.0);

    // Rangée seuil : même idiome, décimale virgule (« 93,75 »), domaine 50–100.
    let seuil = etat.seuil_compactage;
    let y_lab = ui.cursor().min.y;
    let g_ls = galley(ui, "SEUIL DE COMPACTAGE (% DU CONTEXTE)", 10.0, super::FAINT);
    let h_ls = g_ls.size().y;
    ui.painter().galley(pos2(ui.cursor().min.x, y_lab), g_ls, super::FAINT);
    ui.allocate_rect(
        Rect::from_min_size(pos2(ui.cursor().min.x, y_lab), egui::vec2(largeur, h_ls + 6.0 * p)),
        Sense::empty(),
    );
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);
        ui.add_space((largeur - to_w).max(0.0));
        if !etat.seuil_en_edition {
            etat.seuil_brut = afficher_seuil(seuil);
        }
        let edit = egui::TextEdit::singleline(&mut etat.seuil_brut)
            .desired_width(f32::INFINITY)
            .frame(false)
            .margin(egui::vec2(14.0 * p, 0.0))
            .vertical_align(egui::Align::Center);
        let (r_s, _) = boite_champ(ui, to_w, H_CHAMP * p, edit, p);
        if r_s.has_focus() {
            etat.seuil_en_edition = true;
        } else if etat.seuil_en_edition {
            etat.seuil_compactage = valider_seuil(&etat.seuil_brut, seuil); // clamp silencieux.
            etat.seuil_brut.clear();
            etat.seuil_en_edition = false;
        }
    });
    ui.add_space(12.0);

    // Méthode : micro-label + sélecteur (face + chevron — idiome section Modèle ; deux valeurs
    // seulement, ZÉRO saisie libre).
    let g_lm = galley(ui, "MÉTHODE DE COMPACTAGE", 10.0, super::FAINT);
    let lm_rect = Rect::from_min_size(ui.cursor().min, g_lm.size());
    ui.painter().galley(ui.cursor().min, g_lm, super::FAINT);
    ui.advance_cursor_after_rect(lm_rect);
    ui.add_space(6.0);
    let rect_face = peindre_face_select(ui, methode_affichage(etat.methode_compactage), p);
    let popup_id = Id::new("reglages_compactage_methode_popup");
    let face = ui.interact(rect_face, Id::new("reglages_compactage_methode_face"), Sense::click());
    if interactive && face.clicked() {
        ui.ctx().memory_mut(|m| m.open_popup(popup_id));
    }
    egui::popup_below_widget(ui, popup_id, &face, egui::PopupCloseBehavior::CloseOnClick, |ui| {
        for (libelle, methode) in [
            ("Délestage seul", MethodeCompactage::DelestageSeul),
            ("Hybride", MethodeCompactage::Hybride),
        ] {
            if interactive && ui.selectable_label(methode == etat.methode_compactage, libelle).clicked() {
                etat.methode_compactage = methode; // choix par clic UNIQUEMENT.
                ui.ctx().memory_mut(|m| m.close_popup());
            }
        }
    });
    ui.add_space(12.0);

    // Rangée automatisme : switch 54×29 (idiome ligne web) + wording d'état « Activé »/« Éteint ».
    let h_rangee = 29.0 * p;
    let y = ui.cursor().min.y;
    let g_la = galley(ui, "COMPACTAGE AUTOMATIQUE", 10.0, super::FAINT);
    let w_la = g_la.size().x; // lu AVANT le move de la galley peinte.
    ui.painter().galley(pos2(ui.cursor().min.x, y + (h_rangee - g_la.size().y) * 0.5), g_la, super::FAINT);
    let sw_w = 54.0 * p;
    let sw_h = 29.0 * p;
    let x_sw = ui.cursor().min.x + w_la + 15.0 * p;
    let zone_sw = Rect::from_min_size(pos2(x_sw, y), egui::vec2(sw_w, sw_h));
    if interactive && ui.interact(zone_sw, Id::new("reglages_compactage_automatisme"), Sense::click()).clicked() {
        etat.compactage_automatique = !etat.compactage_automatique;
    }
    let r_pill = CornerRadius::same((sw_h * 0.5).round() as u8);
    if etat.compactage_automatique {
        ui.painter().rect_filled(zone_sw, r_pill, super::ACCENT);
    } else {
        ui.painter().rect_filled(zone_sw, r_pill, super::P2);
        ui.painter().rect_stroke(zone_sw, r_pill, Stroke::new(1.5 * p, super::LINE), egui::StrokeKind::Middle);
    }
    let knob_r = sw_h * 0.5 - 4.5 * p;
    let knob_x = if etat.compactage_automatique { zone_sw.right() - 4.5 * p - knob_r } else { zone_sw.left() + 4.5 * p + knob_r };
    ui.painter().circle_filled(pos2(knob_x, y + sw_h * 0.5), knob_r, if etat.compactage_automatique { super::TEXT } else { super::FAINT });
    let g_etat = galley(ui, if etat.compactage_automatique { "Activé" } else { "Éteint" }, 11.0, super::MUTED);
    ui.painter().galley(pos2(zone_sw.right() + 15.0 * p, y + (sw_h - g_etat.size().y) * 0.5), g_etat, super::MUTED);
    ui.allocate_rect(Rect::from_min_size(pos2(ui.cursor().min.x, y), egui::vec2(ui.available_width(), h_rangee)), Sense::empty());
    ui.add_space(6.0);
}

/// Ligne d'action (E05-REQ-03/04) : bouton accent UNIQUE « Tester la connexion » — désactivé
/// pendant le vol — et à sa droite la ligne d'état des trois états figés (dot + label + subline).
/// Retourne le clic sur le bouton ; l'état pulsé est échantillonné au mur (le shell réarme le
/// repaint chaque frame tant qu'EnCours).
fn peindre_ligne_action(ui: &mut egui::Ui, ping: &super::ping::EtatPing, interactive: bool, p: f32) -> bool {
    let h = 34.0 * p;
    let y = ui.cursor().min.y;
    let g_btn = galley(ui, "Tester la connexion", 12.5, super::TEXT);
    let bouton = Rect::from_min_size(pos2(ui.cursor().min.x, y), egui::vec2(g_btn.size().x + 28.0 * p, h));
    let en_cours = matches!(ping, super::ping::EtatPing::EnCours);
    // Bouton désactivé EnCours (E05-REQ-04) : accent éteint, aucune interaction.
    let clic = interactive && !en_cours && ui.interact(bouton, Id::new("reglages_tester"), Sense::click()).clicked();
    let (fond, texte) = if en_cours {
        (super::ACCENT.gamma_multiply(0.40), super::TEXT.gamma_multiply(0.55))
    } else {
        (super::ACCENT, super::TEXT)
    };
    let r = CornerRadius::same((8.0 * p).round() as u8);
    ui.painter().rect_filled(bouton, r, fond);
    ui.painter().galley(
        pos2(bouton.center().x - g_btn.size().x * 0.5, bouton.center().y - g_btn.size().y * 0.5),
        g_btn,
        texte,
    );

    // Ligne d'état à droite du bouton — trois états uniques, pas de quatrième (INV-2).
    let x_dot = bouton.right() + 14.0 * p;
    let cy = bouton.center().y;
    match ping {
        super::ping::EtatPing::JamaisTeste => {}
        super::ping::EtatPing::EnCours => {
            // Anneau pulsé : phase au mur, opacité/rayon ondulés 0..1..0.
            peindre_dot_busy(ui, pos2(x_dot + 5.0 * p, cy), p);
            peindre_label_statut(ui, pos2(x_dot + 16.0 * p, cy), "Test en cours…", None);
        }
        super::ping::EtatPing::Repondu(Ok(rep)) => {
            // « Connecté » = preuve du ping + latence affichée (INV-2) ; ids rendus tels quels.
            ui.painter().circle_filled(pos2(x_dot + 5.0 * p, cy), 5.0 * p, super::GREEN);
            let sub = format!(
                "ping GET /v1/models · {} ms · {} modèle(s) chargés",
                rep.latence.as_millis(),
                rep.modeles.len()
            );
            peindre_label_statut(ui, pos2(x_dot + 16.0 * p, cy), "Connecté — serveur joignable", Some(&sub));
        }
        super::ping::EtatPing::Repondu(Err(_)) => {
            ui.painter().circle_filled(pos2(x_dot + 5.0 * p, cy), 5.0 * p, super::RED);
            peindre_label_statut(ui, pos2(x_dot + 16.0 * p, cy), "Injoignable", None);
        }
    }
    // Réserve la rangée pour le curseur (la suite du corps se pose dessous).
    ui.allocate_rect(
        Rect::from_min_size(pos2(ui.cursor().min.x, y), egui::vec2(ui.available_width(), h + 10.0)),
        Sense::empty(),
    );
    clic
}

/// Dot « Test en cours » pulsé à l'idiome phase-mur (même échantillonnage que la ligne d'action)
/// — réutilisé par le panneau droit explicatif.
fn peindre_dot_busy(ui: &egui::Ui, centre: egui::Pos2, p: f32) {
    let phase = {
        let t = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs_f32();
        (t % 1.2) / 1.2
    };
    let onde = 0.5 - 0.5 * (phase * std::f32::consts::TAU).cos();
    ui.painter().circle_stroke(
        centre,
        (6.0 + 3.0 * onde) * p,
        Stroke::new(1.5 * p, super::ACCENT.gamma_multiply(0.25 + 0.55 * onde)),
    );
    ui.painter().circle_filled(centre, 5.0 * p, super::ACCENT);
}

/// Label gras + subline FAINT optionnelle à `pos` — idiome de la ligne d'état (dot + label + subline).
fn peindre_label_statut(ui: &egui::Ui, pos: egui::Pos2, label: &str, sub: Option<&str>) {
    let p = ui.pixels_per_point();
    let g = galley(ui, label, 12.5, super::TEXT);
    let h = g.size().y;
    match sub {
        None => ui.painter().galley(pos2(pos.x, pos.y - h * 0.5), g, super::TEXT),
        Some(s) => {
            let gs = galley(ui, s, 10.5, super::FAINT);
            let total = h + 3.0 * p + gs.size().y;
            ui.painter().galley(pos2(pos.x, pos.y - total * 0.5), g, super::TEXT);
            ui.painter().galley(pos2(pos.x, pos.y - total * 0.5 + h + 3.0 * p), gs, super::FAINT);
        }
    }
}

/// Boîte d'échec (E05-REQ-04) : boîte rouge translucide + wording figé enveloppé au token RED +
/// bouton outline « Réessayer » dans la boîte (chaque cas revient au ping, jamais d'impasse).
/// Retourne le clic sur « Réessayer ».
fn peindre_boite_echec(ui: &mut egui::Ui, cas: &super::ping::CasEchec, timeout_s: u64, interactive: bool, p: f32) -> bool {
    let texte = super::ping::wording(cas, timeout_s);
    let g_btn = galley(ui, "Réessayer", 11.5, super::TEXT);
    let bw = g_btn.size().x + 24.0 * p;
    let bh = 26.0 * p;
    let pad = 12.0 * p;
    // Wording enveloppé à la largeur de boîte moins le bouton Réessayer (galley wrapping).
    let wrap_w = (ui.available_width() - 2.0 * pad - bw - 10.0 * p).max(80.0);
    let g_txt = ui.ctx().fonts(|f| {
        f.layout(texte.into(), egui::FontId::new(11.0, egui::FontFamily::Proportional), super::MUTED, wrap_w)
    });
    let rect = Rect::from_min_size(
        ui.cursor().min,
        egui::vec2(ui.available_width(), (g_txt.size().y + 2.0 * pad).max(bh + 2.0 * pad)),
    );
    let r = CornerRadius::same((8.0 * p).round() as u8);
    // Finding #6 (revue quick 2026-12-21) — variantes translucides DÉRIVÉES du token `RED`
    // (canaux lus sur le token, alpha posé) : plus de RGB en dur, un retint DESIGN.md déplace
    // le dot et la boîte d'un même geste.
    let [rr, rg, rb, _] = super::RED.to_srgba_unmultiplied();
    let rouge_fond = Color32::from_rgba_unmultiplied(rr, rg, rb, 26);
    let rouge_liseré = Color32::from_rgba_unmultiplied(rr, rg, rb, 110);
    ui.painter().rect_filled(rect, r, rouge_fond);
    ui.painter().rect_stroke(rect, r, Stroke::new(p, rouge_liseré), egui::StrokeKind::Middle);
    ui.painter().galley(pos2(rect.left() + pad, rect.center().y - g_txt.size().y * 0.5), g_txt, super::MUTED);
    let bouton = Rect::from_min_size(
        pos2(rect.right() - pad - bw, rect.center().y - bh * 0.5),
        egui::vec2(bw, bh),
    );
    let clic = interactive && ui.interact(bouton, Id::new("reglages_reessayer"), Sense::click()).clicked();
    let rb = CornerRadius::same((6.0 * p).round() as u8);
    ui.painter().rect_stroke(bouton, rb, Stroke::new(p, super::LINE), egui::StrokeKind::Middle);
    ui.painter().galley(
        pos2(bouton.center().x - g_btn.size().x * 0.5, bouton.center().y - g_btn.size().y * 0.5),
        g_btn,
        super::TEXT,
    );
    ui.allocate_rect(rect, Sense::empty());
    clic
}

/// Section modèles (E05-REQ-05/08) : label + tag « ✓ Vérifié par le ping » GREEN après succès,
/// puis DROPDOWN au comp (egui::ComboBox : options = exactement les ids du ping, sélection par
/// clic, défaut persisté pré-sélectionné s'il figure dans la liste). Sans ping réussi : le défaut
/// persisté s'affiche INERTE (boîte peinte sans interaction) — zéro saisie libre par construction.
fn peindre_section_modeles(
    ui: &mut egui::Ui,
    etat: &mut EtatReglages,
    ping: &super::ping::EtatPing,
    interactive: bool,
    p: f32,
) {
    // Label + tag de vérification (après succès uniquement).
    let g_lab = galley(ui, "MODÈLE PAR DÉFAUT POUR L'APP", 10.0, super::FAINT);
    let (w_lab, h_lab) = (g_lab.size().x, g_lab.size().y.max(15.0 * p));
    let y = ui.cursor().min.y;
    ui.painter().galley(pos2(ui.cursor().min.x, y), g_lab, super::FAINT);
    if let super::ping::EtatPing::Repondu(Ok(_)) = ping {
        // Tag du comp — crochet tracé à la main : le glyphe ✓ (U+2713) tombe en tofu dans la
        // police embarquée (revue visuelle 2026-12-21).
        let x_tag = ui.cursor().min.x + w_lab + 10.0 * p;
        let g_tag = galley(ui, "Vérifié par le ping", 10.0, super::GREEN);
        let cy_tag = y + g_tag.size().y * 0.5;
        ui.painter().line_segment(
            [pos2(x_tag, cy_tag), pos2(x_tag + 2.5 * p, cy_tag + 2.5 * p)],
            Stroke::new(1.5 * p, super::GREEN),
        );
        ui.painter().line_segment(
            [pos2(x_tag + 2.5 * p, cy_tag + 2.5 * p), pos2(x_tag + 7.0 * p, cy_tag - 3.0 * p)],
            Stroke::new(1.5 * p, super::GREEN),
        );
        ui.painter().galley(pos2(x_tag + 11.0 * p, y), g_tag, super::GREEN);
    }
    ui.allocate_rect(
        Rect::from_min_size(pos2(ui.cursor().min.x, y), egui::vec2(ui.available_width(), h_lab + 6.0 * p)),
        Sense::empty(),
    );

    if let super::ping::EtatPing::Repondu(Ok(rep)) = ping {
        // Dropdown au comp : la MÊME face que la boîte inerte (conteneur + texte sélectionné +
        // chevron tracé) ; le bouton egui::ComboBox (fond gris, triangle plein, hauteur non
        // pilotable par l'API publique) ne correspondait pas au comp (capture Gilles 2026-12-21).
        // Popup : ouverte par un clic sur la face, comportement CloseOnClick, options = exactement
        // les ids du ping, aucune saisie libre possible.
        let affichage = rep
            .modeles
            .iter()
            .find(|m| **m == etat.modele)
            .cloned()
            .unwrap_or_else(|| "—".to_owned());
        let rect = peindre_face_select(ui, &affichage, p);
        let popup_id = Id::new("reglages_modele_popup");
        let face = ui.interact(rect, Id::new("reglages_modele_face"), Sense::click());
        if interactive && face.clicked() {
            ui.ctx().memory_mut(|m| m.open_popup(popup_id));
        }
        egui::popup_below_widget(ui, popup_id, &face, egui::PopupCloseBehavior::CloseOnClick, |ui| {
            for modele in &rep.modeles {
                if interactive && ui.selectable_label(modele == &etat.modele, modele).clicked() {
                    etat.modele = modele.clone(); // défaut choisi UNIQUEMENT par clic.
                    ui.ctx().memory_mut(|m| m.close_popup());
                }
            }
        });
    } else {
        // Aucun ping réussi : le défaut persisté, inerte — aucune sélection possible (écho honnête).
        let affichage = if etat.modele.is_empty() { "—".to_owned() } else { etat.modele.clone() };
        peindre_face_select(ui, &affichage, p);
    }
    ui.add_space(6.0);

    // Note d'honnêteté permanente (INV-1 : jamais de saisie libre d'un nom de modèle).
    let g_note = galley(
        ui,
        "Liste issue de GET /v1/models — jamais de saisie libre d'un nom de modèle.",
        10.5,
        super::FAINT,
    );
    let note_rect = Rect::from_min_size(ui.cursor().min, g_note.size());
    ui.painter().galley(ui.cursor().min, g_note, super::FAINT);
    ui.advance_cursor_after_rect(note_rect);
}

/// Face « select » du comp : conteneur identique aux champs de saisie (remplissage SOFT +
/// contour 1 px --line, rayon 8 px), texte centré à 14 px, chevron dessiné à droite. Partagée
/// par la boîte inerte (aucun ping réussi — DROPDOWN_INERT, rien n'est cliquable par
/// construction) et le dropdown ACTIF (la popup est gérée à côté, par clic sur la face).
/// Alloue sa hauteur comp au curseur et renvoie son rect.
fn peindre_face_select(ui: &mut egui::Ui, affichage: &str, p: f32) -> Rect {
    let rect = Rect::from_min_size(ui.cursor().min, egui::vec2(ui.available_width(), H_CHAMP_DROP * p));
    ui.allocate_rect(rect, Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::same((8.0 * p).round() as u8), super::SOFT);
    contour_champ(ui.painter(), rect, p);
    let couleur = if affichage == "—" { super::FAINT } else { super::TEXT };
    let g = galley(ui, affichage, 13.0, couleur);
    ui.painter().galley(pos2(rect.left() + 14.0 * p, rect.center().y - g.size().y * 0.5), g, couleur);
    // Chevron du comp (▾) à droite.
    let cx = rect.right() - 16.0 * p;
    let cy = rect.center().y - 1.0 * p;
    ui.painter().line_segment([pos2(cx - 4.0 * p, cy - 2.0 * p), pos2(cx, cy + 2.0 * p)], Stroke::new(1.5 * p, super::MUTED));
    ui.painter().line_segment([pos2(cx, cy + 2.0 * p), pos2(cx + 4.0 * p, cy - 2.0 * p)], Stroke::new(1.5 * p, super::MUTED));
    ui.advance_cursor_after_rect(rect);
    rect
}

// --- Carte gate capacité (E07-REQ-04/06) — le verdict du modèle configuré, jamais silencieux ------------

/// Les TROIS états de la carte — vocabulaire des dots FIGÉ (sally-brief « pas de quatrième
/// état ») : vert « Conforme », rouge « Non conforme », FAINT « Jamais testé ».
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EtatCarte {
    #[default]
    JamaisTeste,
    Conforme,
    NonConforme,
}

/// État mémoire de la carte gate (E07-REQ-04/06) — state UI transitoire (jamais persisté,
/// même précédent que `timeout_brut`) : verdict relu du fichier, évaluation en cours, modèle
/// suivi (relecture directe au changement — fraîcheur INV-3), cause citable d'un échec, miroir
/// du rect du bouton peint (hit-test des tests de clic synthétiques — la peinture est en flux,
/// pas de géométrie fixe comme `rect_fermer`).
#[derive(Debug, Default)]
pub struct EtatCarteGate {
    /// Évaluation en cours — bouton désactivé + garde du second clic (INV-1 : zéro appel
    /// supplémentaire ; la garde structurelle vit au dispatch main.rs).
    pub en_cours: bool,
    /// Verdict du modèle suivi, relu directement du disque (`None` ⇒ « Jamais testé »).
    pub verdict: Option<bmad_engine::gate::Verdict>,
    /// Modèle dont la dernière lecture a été faite — au changement, relecture directe.
    pub modele_suivi: String,
    /// Cause citable d'une évaluation échouée (matrice E07-REQ-04 : un échec est signalé,
    /// jamais masqué) ; `None` = pas d'échec à afficher.
    pub erreur: Option<String>,
    /// Miroir du rect peint du bouton « Évaluer le modèle » (tests de clic synthétiques uniquement).
    pub rect_bouton: Option<Rect>,
}

/// Mapping PUR verdict fichier → état de la carte (INV-2 : jamais de faux vert — le vert n'exige
/// que le fichier porte EXACTEMENT `verdict: "conforme"` ; absent/illisible/inconnu ⇒ FAINT
/// « Jamais testé »). Pas de quatrième état par construction.
pub fn mapper_carte(verdict: Option<&bmad_engine::gate::Verdict>) -> EtatCarte {
    match verdict.map(|v| v.verdict.as_str()) {
        Some("conforme") => EtatCarte::Conforme,
        Some("non conforme") => EtatCarte::NonConforme,
        _ => EtatCarte::JamaisTeste,
    }
}

/// Parse PUR du fichier verdict (schéma JSON exact de l'arch-epic) — garbage, structure attendue
/// absente ⇒ `None` (⇒ FAINT « Jamais testé », jamais de faux vert ; esprit EDGE_CORRUPT).
/// Preuve de vision PUR : vrai SEULEMENT si le verdict porte `vision: true` — absent, `false`
/// ou champ manquant (ancien verdict) ⇒ `false` (INV-2, jamais de faux vert).
pub fn vision_prouvee(verdict: Option<&bmad_engine::gate::Verdict>) -> bool {
    verdict.is_some_and(|v| v.vision)
}

pub fn parser_verdict(brut: &str) -> Option<bmad_engine::gate::Verdict> {
    serde_json::from_str::<bmad_engine::gate::Verdict>(brut).ok()
}

/// Wrapper fs fin : relecture directe de `<racine>/_bmad-output/gate-capacite/<slug>.json`
/// (INV-3 « relecture directe » ; ~300 o — coût négligeable devant la frame egui). Fichier
/// absent/illisible ⇒ `None` (un fichier corrompu = pas de verdict, jamais vert).
pub fn lire_verdict_file(racine: &Path, modele: &str) -> Option<bmad_engine::gate::Verdict> {
    let brut = std::fs::read_to_string(bmad_engine::gate::chemin_verdict(racine, modele)).ok()?;
    parser_verdict(&brut)
}

/// Identifiant de test → mot français (« ✓/✗ tombent en tofu dans la police embarquée —
/// précédent tag « Vérifié » tracé à la main : les mots gagnent toujours). Un id inconnu est
/// cité tel quel — jamais inventé.
fn mot_test(id: &str) -> String {
    match id {
        "outil" => "sondes outil".to_owned(),
        "long-contexte" => "long contexte".to_owned(),
        autre => autre.to_owned(),
    }
}

/// Subline pure de la carte (factuelle, vocabulaire figé réutilisé) :
/// — Conforme : « évalué le {date} · chemin {chemin} » (FAINT) ;
/// — Non conforme : le(s) test(s) échoué(s) cité(s) EN MOTS ;
/// — Jamais testé + `modele` vide : note honnête (jamais d'évaluation aveugle — même principe
///   que l'exit 2 du binaire) ; sinon rien (le label dit déjà tout).
pub fn subline_carte(carte: EtatCarte, verdict: Option<&bmad_engine::gate::Verdict>, modele_vide: bool) -> String {
    match carte {
        EtatCarte::Conforme => verdict
            .map(|v| format!("évalué le {} · chemin {}", v.date, v.chemin))
            .unwrap_or_default(),
        EtatCarte::NonConforme => {
            let echoues: Vec<String> = verdict
                .map(|v| v.tests.iter().filter(|t| !t.pass).map(|t| mot_test(&t.id)).collect())
                .unwrap_or_default();
            if echoues.is_empty() {
                String::new()
            } else {
                format!("tests échoués : {}", echoues.join(" · "))
            }
        }
        EtatCarte::JamaisTeste => {
            if modele_vide {
                "choisis un modèle dans la liste vérifiée".to_owned()
            } else {
                String::new()
            }
        }
    }
}

/// Wording FIGÉ de l'échec d'évaluation (matrice E07-REQ-04 / INV-2) : cause typée citable +
/// « Aucun verdict écrit ; le verdict précédent fait foi » — le même bouton redevient alors
/// le geste de nouvelle tentative (wording chaud, jamais d'impasse silencieuse).
pub fn wording_echec_carte(cause: &str) -> String {
    format!("Évaluation échouée — {cause}. Aucun verdict écrit ; le verdict précédent fait foi.")
}

/// Carte gate capacité (E07-REQ-04/06), sous la section modèles : séparateur + micro-label,
/// dot au vocabulaire FIGÉ (GREEN « Conforme » / RED « Non conforme » / FAINT « Jamais testé », 
/// pulsation accent EnCours — même idiome `peindre_dot_busy` que le ping), subline factuelle,
/// bouton UNIQUE « Évaluer le modèle » (le SEUL geste consommant des tokens — INV-1 ; désactivé
/// EnCours et modèle vide), ligne d'échec. Retourne le clic sur le bouton.
fn peindre_carte_gate(
    ui: &mut egui::Ui,
    carte: &mut EtatCarteGate,
    modele: &str,
    interactive: bool,
    p: f32,
) -> bool {
    let modele_vide = modele.is_empty();
    let etat_carte = mapper_carte(carte.verdict.as_ref());

    // Séparateur + micro-label (vocabulaire micro existant — la carte suit le choix vérifié
    // des Réglages, Design Notes du plan).
    ui.add_space(14.0);
    let y_sep = ui.cursor().min.y;
    ui.painter().line_segment(
        [pos2(ui.cursor().min.x, y_sep), pos2(ui.cursor().min.x + ui.available_width(), y_sep)],
        Stroke::new(p, super::LINE),
    );
    ui.add_space(12.0);
    let g_lab = galley(ui, "GATE CAPACITÉ DU MODÈLE", 10.0, super::FAINT);
    let lab_rect = Rect::from_min_size(ui.cursor().min, g_lab.size());
    ui.painter().galley(ui.cursor().min, g_lab, super::FAINT);
    ui.advance_cursor_after_rect(lab_rect);
    ui.add_space(8.0);

    // Phrase d'explication — UNE phrase (demande Gilles 2026-12-22, post-build) : ce que prouve
    // la carte, dans le vocabulaire factuel des sublines (MUTED, sous le micro-label).
    let g_exp = galley_wrap(
        ui,
        "Vérifie que le modèle sélectionné tient un skill BMAD : trois sondes outil et un long contexte, jugés par critères déterministes.",
        10.5,
        super::MUTED,
        ui.available_width(),
    );
    let exp_rect = Rect::from_min_size(ui.cursor().min, g_exp.size());
    ui.painter().galley(ui.cursor().min, g_exp, super::MUTED);
    ui.advance_cursor_after_rect(exp_rect);
    ui.add_space(8.0);

    // Rangée dot + label + subline — même idiome que la ligne d'action (`peindre_label_statut`).
    let y_ligne = ui.cursor().min.y;
    let h_ligne = 34.0 * p;
    let cy = y_ligne + h_ligne * 0.5;
    let x_dot = ui.cursor().min.x + 5.0 * p;
    let x_txt = x_dot + 16.0 * p;
    if carte.en_cours {
        // « Test en cours… » — wording figé réutilisé tel quel (ping) ; pulsation phase au mur.
        peindre_dot_busy(ui, pos2(x_dot, cy), p);
        peindre_label_statut(ui, pos2(x_txt, cy), "Test en cours…", None);
    } else {
        match etat_carte {
            EtatCarte::Conforme => {
                ui.painter().circle_filled(pos2(x_dot, cy), 5.0 * p, super::GREEN);
            }
            EtatCarte::NonConforme => {
                ui.painter().circle_filled(pos2(x_dot, cy), 5.0 * p, super::RED);
            }
            EtatCarte::JamaisTeste => {
                ui.painter().circle_filled(pos2(x_dot, cy), 5.0 * p, super::FAINT);
            }
        }
        let label = match etat_carte {
            EtatCarte::Conforme => "Conforme",
            EtatCarte::NonConforme => "Non conforme",
            EtatCarte::JamaisTeste => "Jamais testé",
        };
        let sub = subline_carte(etat_carte, carte.verdict.as_ref(), modele_vide);
        peindre_label_statut(ui, pos2(x_txt, cy), label, (!sub.is_empty()).then_some(sub.as_str()));
    }
    // Réserve la rangée pour le curseur (la suite du corps se pose dessous).
    ui.allocate_rect(
        Rect::from_min_size(pos2(ui.cursor().min.x, y_ligne), egui::vec2(ui.available_width(), h_ligne + 6.0)),
        Sense::empty(),
    );

    // Bouton UNIQUE « Évaluer le modèle » (INV-1) — désactivé EnCours (accent éteint 0.40, même
    // rendu que « Tester la connexion ») et modèle vide (jamais d'évaluation aveugle).
    let g_btn = galley(ui, "Évaluer le modèle", 12.5, super::TEXT);
    let bouton = Rect::from_min_size(pos2(ui.cursor().min.x, ui.cursor().min.y), egui::vec2(g_btn.size().x + 28.0 * p, 34.0 * p));
    carte.rect_bouton = Some(bouton);
    let desactive = carte.en_cours || modele_vide;
    let clic = interactive && !desactive && ui.interact(bouton, Id::new("reglages_evaluer"), Sense::click()).clicked();
    let (fond, texte) = if desactive {
        (super::ACCENT.gamma_multiply(0.40), super::TEXT.gamma_multiply(0.55))
    } else {
        (super::ACCENT, super::TEXT)
    };
    let r = CornerRadius::same((8.0 * p).round() as u8);
    ui.painter().rect_filled(bouton, r, fond);
    ui.painter().galley(
        pos2(bouton.center().x - g_btn.size().x * 0.5, bouton.center().y - g_btn.size().y * 0.5),
        g_btn,
        texte,
    );
    ui.advance_cursor_after_rect(bouton);

    // Ligne d'échec (un échec est signalé, jamais masqué — INV-2) : dot RED au début de ligne,
    // wording figé enveloppé. Le verdict précédent, lui, fait foi — affiché tel quel au-dessus.
    if let Some(cause) = carte.erreur.as_ref() {
        ui.add_space(10.0);
        let texte_echec = wording_echec_carte(cause);
        let g_txt = galley_wrap(ui, &texte_echec, 11.0, super::MUTED, (ui.available_width() - 14.0 * p).max(80.0));
        let rect_echec = Rect::from_min_size(pos2(ui.cursor().min.x + 14.0 * p, ui.cursor().min.y), g_txt.size());
        ui.painter().circle_filled(pos2(ui.cursor().min.x + 4.0 * p, rect_echec.center().y), 4.0 * p, super::RED);
        ui.painter().galley(rect_echec.min, g_txt, super::MUTED);
        ui.advance_cursor_after_rect(Rect::from_min_size(
            pos2(ui.cursor().min.x, rect_echec.min.y),
            egui::vec2(rect_echec.width() + 14.0 * p, rect_echec.height()),
        ));
    }
    ui.add_space(6.0);
    clic
}

/// Panneau droit explicatif du comp (.regright) — STATIQUE : « Ce que fait le test » (3 étapes
/// numérotées) + « Les trois états — pas un quatrième » (3 lignes dot ; « Test en cours » pulsé
/// à l'idiome phase-mur). Rien n'y est interactif.
fn peindre_panneau_droit(ui: &egui::Ui, zone: Rect, p: f32) {
    let x0 = zone.left() + 24.0 * p;
    let w_txt = zone.width() - 48.0 * p;
    let mut y = zone.top() + 20.0 * p;

    let g1 = galley(ui, "CE QUE FAIT LE TEST", 10.0, super::FAINT);
    let h1 = g1.size().y;
    ui.painter().galley(pos2(x0, y), g1, super::FAINT);
    y += h1 + 12.0 * p;

    let etapes = [
        "Un seul ping côté Rust — GET /v1/models, gratuit (principe zéro-token).",
        "Les modèles réellement chargés reviennent et remplissent la liste.",
        "Ton choix est persisté ; les dots « en cours » du dashboard s'appuient sur ce socle.",
    ];
    for (i, texte) in etapes.iter().enumerate() {
        // rnum du comp : cercle 21 px fond P2, liseré line, chiffre accent.
        let d = 21.0 * p;
        let cy_num = y + d * 0.5;
        ui.painter().circle_filled(pos2(x0 + d * 0.5, cy_num), d * 0.5, super::P2);
        ui.painter().circle_stroke(pos2(x0 + d * 0.5, cy_num), d * 0.5, Stroke::new(p, super::LINE));
        let g_n = galley(ui, &(i + 1).to_string(), 10.0, super::ACCENT);
        ui.painter().galley(
            pos2(x0 + d * 0.5 - g_n.size().x * 0.5, cy_num - g_n.size().y * 0.5),
            g_n,
            super::ACCENT,
        );
        let g_t = galley_wrap(ui, texte, 11.0, super::MUTED, w_txt - d - 10.0 * p);
        let h_t = g_t.size().y;
        ui.painter().galley(pos2(x0 + d + 10.0 * p, y), g_t, super::MUTED);
        y += h_t.max(d) + 10.0 * p;
    }

    y += 8.0 * p;
    let g2 = galley(ui, "LES TROIS ÉTATS — PAS UN QUATRIÈME", 10.0, super::FAINT);
    let h2 = g2.size().y;
    ui.painter().galley(pos2(x0, y), g2, super::FAINT);
    y += h2 + 12.0 * p;

    // lrow2 du comp : dot + nom + description (texte du comp).
    let lignes: [(&str, &str); 3] = [
        ("Connecté", "Modèles chargés listés dans la surface."),
        ("Injoignable", "« LM Studio semble éteint » + Réessayer. Jamais d'impasse."),
        ("Test en cours", "Bouton désactivé, spinner natif."),
    ];
    for (i, (nom, description)) in lignes.iter().enumerate() {
        let cy = y + 6.0 * p;
        let centre = pos2(x0 + 5.0 * p, cy);
        if i == 0 {
            ui.painter().circle_filled(centre, 5.0 * p, super::GREEN);
        } else if i == 1 {
            ui.painter().circle_filled(centre, 5.0 * p, super::RED);
        } else {
            peindre_dot_busy(ui, centre, p);
        }
        let g_nom = galley(ui, nom, 12.0, super::TEXT);
        let h_nom = g_nom.size().y;
        ui.painter().galley(pos2(x0 + 20.0 * p, y), g_nom, super::TEXT);
        let g_desc = galley_wrap(ui, description, 11.0, super::MUTED, w_txt - 20.0 * p);
        let h_desc = g_desc.size().y;
        ui.painter().galley(pos2(x0 + 20.0 * p, y + h_nom + 3.0 * p), g_desc, super::MUTED);
        y += h_nom + 3.0 * p + h_desc + 10.0 * p;
    }
}

/// Champ texte étiqueté au comp : label micro uppercase FAINT au-dessus, saisie pleine largeur
/// dessous (LIBELLES E05-REQ-08 : entiers, sans troncature). Conteneur au comp regfloat.png
/// (échantillonné 2026-12-21) : hauteur extérieure 41 px (39 de remplissage + 2×1 px de bord),
/// contour --line, rayon 8 px, texte à 14 px du bord intérieur — l'ancienne boîte 36 px sans
/// contour ne correspondait pas au comp (signalé Gilles 2026-12-21). Renvoie le rect du champ
/// (appelants : placeholder éventuel).
fn champ_texte(ui: &mut egui::Ui, etiquette: &str, texte: &mut String) -> Rect {
    let p = ui.pixels_per_point();
    let g = galley(ui, &etiquette.to_uppercase(), 10.0, super::FAINT);
    let lab_rect = Rect::from_min_size(ui.cursor().min, g.size());
    ui.painter().galley(ui.cursor().min, g, super::FAINT);
    // Avancer le curseur au-delà du rect du libellé (même idiome que les sites intro/note de ce
    // fichier) : sans cela la saisie recouvrait le bas du libellé (finding revue 2026-12-21).
    ui.advance_cursor_after_rect(lab_rect);
    ui.add_space(6.0);
    let edit = egui::TextEdit::singleline(texte)
        .desired_width(f32::INFINITY)
        .frame(false) // conteneur peint à la main (boite_champ) — voir sa doc.
        .margin(egui::vec2(14.0 * p, 0.0))
        // Le comp centre le texte verticalement dans la boîte 41 px ; le défaut d'egui le pose
        // en haut (constaté sur capture 2026-12-21).
        .vertical_align(egui::Align::Center);
    let (_resp, outer) = boite_champ(ui, ui.available_width(), H_CHAMP * p, edit, p);
    ui.add_space(12.0);
    outer
}

// --- Onglet « Serveurs MCP » (E12 S2) — comp approuvé `dashboard-native.html?demo=regmcp` ----------
// Cartes (`.mcard` P2 + LINE + rayon 11), chips cochables (`.toolchip` SOFTACC + liseré accent +
// ✓ tracé à la main ; `.off` transparent + texte délavé + BARRÉ), bouton pointillé (`.maddbtn`),
// formulaire inline (`.mform`), panneau droit explicatif. Tokens existants uniquement ; teintes
// translucides DÉRIVÉES des tokens (idiome finding #6 — jamais de RGB en dur).

/// Corps deux colonnes de l'onglet « Serveurs MCP » (grille 1.35fr/1fr comme l'onglet voisin) :
/// colonne gauche DÉFILANTE (idiome V10), panneau droit statique.
fn peindre_corps_mcp(
    ui: &mut egui::Ui,
    corps: Rect,
    etat: &mut EtatReglages,
    interactive: bool,
    p: f32,
    gestes: &mut Gestes,
) {
    let col_gauche = corps.width() * 1.35 / 2.35;
    let x_div = corps.left() + col_gauche;
    ui.painter().line_segment(
        [pos2(x_div, corps.top()), pos2(x_div, corps.bottom())],
        Stroke::new(p, super::LINE),
    );
    let zone_form = Rect::from_min_max(pos2(corps.left(), corps.top()), pos2(x_div, corps.bottom()));
    let zone_droit = Rect::from_min_max(pos2(x_div, corps.top()), pos2(corps.right(), corps.bottom()));
    peindre_colonne_mcp(ui, zone_form, etat, interactive, p, gestes);
    peindre_panneau_droit_mcp(ui, zone_droit, p);
}

/// Colonne gauche de l'onglet MCP : intro FIGÉE + une carte par serveur configuré (ordre de la
/// config = ordre du miroir) + bouton pointillé d'ajout + formulaire inline (quand ouvert).
/// Défilement vertical (idiome ScrollArea V10 — scrollbar overlay 8 px déjà scopée par
/// `peindre_panneau`).
fn peindre_colonne_mcp(
    ui: &mut egui::Ui,
    zone: Rect,
    etat: &mut EtatReglages,
    interactive: bool,
    p: f32,
    gestes: &mut Gestes,
) {
    let interne = zone.shrink2(egui::vec2(26.0 * p, 20.0 * p));
    let largeur_contenu = (zone.width() - 52.0 * p).max(40.0);
    ui.allocate_new_ui(egui::UiBuilder::new().max_rect(zone), |enfant| {
        if !interactive {
            enfant.disable(); // couche dessous de pile : peinte mais inerte.
        }
        enfant.add_space(20.0 * p);
        egui::ScrollArea::vertical()
            .id_salt("reglages_colonne_mcp")
            .max_height(interne.height())
            .auto_shrink([false, false])
            .show(enfant, |conteneur| {
                conteneur.horizontal(|row| {
                    row.add_space(26.0 * p);
                    row.vertical(|contenu| {
                        contenu.set_width(largeur_contenu);

                        // Intro du comp (colonne gauche, mot pour mot).
                        let g_intro = galley_wrap(contenu, INTRO_MCP, 12.0, super::MUTED, contenu.available_width());
                        contenu.painter().galley(contenu.cursor().min, g_intro.clone(), super::MUTED);
                        contenu.advance_cursor_after_rect(Rect::from_min_size(contenu.cursor().min, g_intro.size()));
                        contenu.add_space(6.0);

                        // Une carte par serveur configuré (clonée : la peinture mute l'état).
                        let noms: Vec<String> = etat.serveurs.iter().map(|s| s.nom.clone()).collect();
                        for nom in noms {
                            if let Some(serveur) = etat.serveurs.iter().find(|s| s.nom == nom).cloned() {
                                peindre_carte_mcp(contenu, &serveur, etat, interactive, p, gestes);
                            }
                        }

                        // Bouton pointillé « + Ajouter un serveur MCP… » (`.maddbtn`).
                        peindre_bouton_ajout_mcp(contenu, etat, interactive, p);

                        // Formulaire inline (`.mform`) — ouvert par le bouton pointillé.
                        if etat.mcp_formulaire_ouvert {
                            peindre_formulaire_mcp(contenu, etat, interactive, p, gestes);
                        }
                        contenu.add_space(10.0);
                    });
                });
            });
    });
}

/// Crochet ✓ tracé à la main (le glyphe U+2713 tombe en tofu dans la police embarquée —
/// précédent tag « Vérifié ») : deux traits, centre donné.
fn coche_tracee(painter: &egui::Painter, centre: egui::Pos2, p: f32, couleur: Color32) {
    painter.line_segment(
        [pos2(centre.x - 3.0 * p, centre.y), pos2(centre.x - 0.5 * p, centre.y + 2.5 * p)],
        Stroke::new(1.5 * p, couleur),
    );
    painter.line_segment(
        [pos2(centre.x - 0.5 * p, centre.y + 2.5 * p), pos2(centre.x + 3.5 * p, centre.y - 3.0 * p)],
        Stroke::new(1.5 * p, couleur),
    );
}

/// Bordure pointillée du comp (`.maddbtn` : 1.5 px dashed accent) — segments le long des quatre
/// côtés (egui n'a pas de stroke pointillé natif).
fn rect_pointille(painter: &egui::Painter, rect: Rect, p: f32, couleur: Color32) {
    fn segment(painter: &egui::Painter, a: egui::Pos2, b: egui::Pos2, p: f32, couleur: Color32) {
        let vec = b - a;
        let len = vec.length();
        if len <= 0.0 {
            return;
        }
        let dir = vec / len;
        let dash = 5.0 * p;
        let gap = 4.0 * p;
        let mut t = 0.0;
        while t < len {
            let fin = (t + dash).min(len);
            painter.line_segment([a + dir * t, a + dir * fin], Stroke::new(1.5 * p, couleur));
            t = fin + gap;
        }
    }
    segment(painter, rect.left_top(), rect.right_top(), p, couleur);
    segment(painter, rect.right_top(), rect.right_bottom(), p, couleur);
    segment(painter, rect.right_bottom(), rect.left_bottom(), p, couleur);
    segment(painter, rect.left_bottom(), rect.left_top(), p, couleur);
}

/// Bouton outline discret (idiome « Réessayer ») : contour LINE, texte `couleur`, rayon 7 px.
/// Retourne (clic, largeur peinte).
fn peindre_bouton_outline(
    ui: &egui::Ui,
    pos: egui::Pos2,
    texte: &str,
    id: egui::Id,
    interactive: bool,
    p: f32,
    couleur: Color32,
) -> (bool, f32) {
    let g = galley(ui, texte, 11.0, couleur);
    let w = g.size().x + 22.0 * p;
    let rect = Rect::from_min_size(pos, egui::vec2(w, 26.0 * p));
    let resp = ui.interact(rect, id, Sense::click());
    if resp.hovered() {
        // Hover = teinte DÉRIVÉE du token propre au bouton (idiome comp `.maddbtn` / finding
        // #6 — jamais de RGB en dur), comme les autres boutons du panneau.
        ui.painter().rect_filled(rect, CornerRadius::same((7.0 * p).round() as u8), couleur.gamma_multiply(0.10));
    }
    ui.painter().rect_stroke(rect, CornerRadius::same((7.0 * p).round() as u8), Stroke::new(p, super::LINE), egui::StrokeKind::Inside);
    ui.painter().galley(
        pos2(rect.center().x - g.size().x * 0.5, rect.center().y - g.size().y * 0.5),
        g,
        couleur,
    );
    (interactive && resp.clicked(), w)
}

/// Carte serveur au comp (`.mcard`) : tête dot (verdict de la DERNIÈRE sonde) + nom gras +
/// pill Actif/Inactif (état réel du processus — INV-2), ligne commande FAINT, ligne verdict
/// (wording gelé), chips cochables (coché = exposé, décoché BARRÉ ; collision → toutes barrées +
/// message moteur — jamais d'ombre silencieuse), boutons « Tester »/« Retirer », confirmation de
/// retrait EN LIGNE (jamais destructif au clic nu — spec gelé).
#[allow(clippy::too_many_lines)]
fn peindre_carte_mcp(
    ui: &mut egui::Ui,
    serveur: &ServeurMcpMiroir,
    etat: &mut EtatReglages,
    interactive: bool,
    p: f32,
    gestes: &mut Gestes,
) {
    let hpad = 14.0 * p;
    let vpad = 12.0 * p;
    let x0 = ui.cursor().min.x;
    let w = ui.available_width();
    let w_int = (w - 2.0 * hpad).max(60.0);

    let etat_pousse = etat.mcp_etats.get(&serveur.nom);
    let en_collision = matches!(etat_pousse, Some(EtatServeurMcp::Collision { .. }));
    let message_collision = match etat_pousse {
        Some(EtatServeurMcp::Collision { message }) => Some(message.clone()),
        _ => None,
    };
    let actif = matches!(etat_pousse, Some(EtatServeurMcp::Actif { .. }));

    // Entrée config (coches) — lue AVANT toute mutation ; `idx` pour toggler au clic chip.
    let idx = etat.serveurs.iter().position(|s| s.nom == serveur.nom);
    let coches: Vec<String> = idx.map(|i| etat.serveurs[i].outils_coches.clone()).unwrap_or_default();

    // --- Mesures préalables (la peinture est un flux — géométrie figée dans la carte). ---
    let g_nom = galley(ui, &serveur.nom, 13.0, super::TEXT);
    let n = serveur.outils_decouverts.len();
    let g_cmd = galley(
        ui,
        &format!("{} · stdio · {} outil{} découvert{}", serveur.commande, n, if n > 1 { "s" } else { "" }, if n > 1 { "s" } else { "" }),
        10.0,
        super::FAINT,
    );
    let g_lbl = galley(ui, "OUTILS EXPOSÉS À LA SESSION EN COURS", 9.5, super::FAINT);
    let (label_verdict, couleur_verdict, g_cause) = match etat.mcp_verdicts.get(&serveur.nom) {
        Some(VerdictSonde::EnCours) => ("Sonde en cours…".to_owned(), super::MUTED, None),
        Some(VerdictSonde::Connecte { .. }) => ("Connecté".to_owned(), super::TEXT, None),
        Some(VerdictSonde::Injoignable { cause }) => (
            "Injoignable — vérifie la commande".to_owned(),
            super::RED,
            Some(galley_wrap(ui, cause, 10.0, super::FAINT, w_int)),
        ),
        None => ("Jamais testé".to_owned(), super::FAINT, None), // FAINT honnête — jamais de faux vert.
    };
    let g_verdict = galley(ui, &label_verdict, 11.0, couleur_verdict);

    // Chips : mesures + rangées (wrap à la largeur intérieure).
    let h_chip = 22.0 * p;
    let galeys_chips: Vec<(String, bool, std::sync::Arc<egui::Galley>)> = serveur
        .outils_decouverts
        .iter()
        .map(|o| {
            let coche = !en_collision && coches.iter().any(|c| c == &o.nom);
            (o.nom.clone(), coche, galley(ui, &o.nom, 10.5, super::TEXT))
        })
        .collect();
    let larg_chips: Vec<f32> = galeys_chips
        .iter()
        .map(|(_, coche, g)| g.size().x + 22.0 * p + if *coche { 12.0 * p } else { 0.0 })
        .collect();
    let mut lignes_chips: Vec<Vec<usize>> = Vec::new();
    let mut courante: Vec<usize> = Vec::new();
    let mut x_courant = 0.0;
    for (i, lw) in larg_chips.iter().enumerate() {
        if !courante.is_empty() && x_courant + 6.0 * p + lw > w_int {
            lignes_chips.push(std::mem::take(&mut courante));
            x_courant = 0.0;
        }
        if !courante.is_empty() {
            x_courant += 6.0 * p;
        }
        courante.push(i);
        x_courant += lw;
    }
    if !courante.is_empty() {
        lignes_chips.push(courante);
    }
    let h_chips = if lignes_chips.is_empty() {
        0.0
    } else {
        lignes_chips.len() as f32 * h_chip + (lignes_chips.len() as f32 - 1.0) * 6.0 * p
    };

    // Message de collision (moteur, cité — jamais d'ombre silencieuse) ou note honnête sans outils.
    let g_collision = message_collision.as_ref().map(|m| galley_wrap(ui, m, 10.5, super::RED, w_int - 14.0 * p));
    let g_note_vide = if n == 0 && !en_collision {
        Some(galley_wrap(ui, "Aucun outil découvert pour l'instant — « Tester » sonde le serveur.", 10.5, super::FAINT, w_int))
    } else {
        None
    };

    let confirmation = etat.mcp_confirmation_retrait.as_deref() == Some(serveur.nom.as_str());
    let h_tete = 22.0 * p;
    let h_actions = 26.0 * p;
    let h_confirmation = if confirmation { 8.0 * p + h_actions } else { 0.0 };
    let h_outils = 10.0 * p
        + g_lbl.size().y
        + 6.0 * p
        + h_chips
        + g_collision.as_ref().map_or(0.0, |g| g.size().y + 6.0 * p)
        + g_note_vide.as_ref().map_or(0.0, |g| g.size().y);
    let total = vpad
        + h_tete
        + 4.0 * p
        + g_cmd.size().y
        + 6.0 * p
        + g_verdict.size().y
        + g_cause.as_ref().map_or(0.0, |g| g.size().y + 2.0 * p)
        + h_outils
        + 8.0 * p
        + h_actions
        + h_confirmation
        + vpad;

    let carte = Rect::from_min_size(pos2(x0, ui.cursor().min.y), egui::vec2(w, total));
    ui.allocate_rect(carte, Sense::hover());
    let r_carte = CornerRadius::same((11.0 * p).round() as u8);
    ui.painter().rect_filled(carte, r_carte, super::P2);
    ui.painter().rect_stroke(carte, r_carte, Stroke::new(p, super::LINE), egui::StrokeKind::Inside);

    // --- Tête : dot (verdict de sonde) + nom gras + pill Actif/Inactif (processus réel). ---
    let mut y = carte.top() + vpad;
    let cy_tete = y + h_tete * 0.5;
    let cx_dot = carte.left() + hpad + 5.0 * p;
    match etat.mcp_verdicts.get(&serveur.nom) {
        Some(VerdictSonde::EnCours) => peindre_dot_busy(ui, pos2(cx_dot, cy_tete), p),
        Some(VerdictSonde::Connecte { .. }) => {
            ui.painter().circle_filled(pos2(cx_dot, cy_tete), 4.5 * p, super::GREEN);
        }
        Some(VerdictSonde::Injoignable { .. }) => {
            ui.painter().circle_filled(pos2(cx_dot, cy_tete), 4.5 * p, super::RED);
        }
        None => {
            ui.painter().circle_filled(pos2(cx_dot, cy_tete), 4.5 * p, super::FAINT);
        }
    }
    let x_nom = cx_dot + 14.0 * p;
    // Gras simulé (double tracé décalé d'un demi-pixel — idiome existant du comp).
    ui.painter().galley(pos2(x_nom, cy_tete - g_nom.size().y * 0.5), g_nom.clone(), super::TEXT);
    ui.painter().galley(pos2(x_nom + 0.5 * p, cy_tete - g_nom.size().y * 0.5), g_nom, super::TEXT);

    // Pill — comp `.mpill` : Actif = teinte GREEN DÉRIVÉE du token (comp rgba(126,207,142,.14),
    // idiome finding #6 — jamais de RGB en dur) ; Inactif = neutre honnête (liseré LINE).
    let (g_pill, coul_pill) = if actif {
        (galley(ui, "Actif", 9.0, super::GREEN), super::GREEN)
    } else {
        (galley(ui, "Inactif", 9.0, super::FAINT), super::FAINT)
    };
    let w_pill = g_pill.size().x + 20.0 * p;
    let h_pill = 16.0 * p;
    let pill = Rect::from_min_size(pos2(carte.right() - hpad - w_pill, cy_tete - h_pill * 0.5), egui::vec2(w_pill, h_pill));
    let r_pill = CornerRadius::same((h_pill * 0.5).round() as u8);
    if actif {
        let [gr, gg, gb, _] = super::GREEN.to_srgba_unmultiplied();
        ui.painter().rect_filled(pill, r_pill, Color32::from_rgba_unmultiplied(gr, gg, gb, 36));
    } else {
        ui.painter().rect_stroke(pill, r_pill, Stroke::new(p, super::LINE), egui::StrokeKind::Inside);
    }
    ui.painter().galley(
        pos2(pill.center().x - g_pill.size().x * 0.5, pill.center().y - g_pill.size().y * 0.5),
        g_pill,
        coul_pill,
    );

    // --- Ligne commande (`.mcmd` FAINT) + ligne verdict (wording gelé, INV-2). ---
    y += h_tete + 4.0 * p;
    ui.painter().galley(pos2(carte.left() + hpad, y), g_cmd.clone(), super::FAINT);
    y += g_cmd.size().y + 6.0 * p;
    ui.painter().galley(pos2(carte.left() + hpad, y), g_verdict.clone(), couleur_verdict);
    y += g_verdict.size().y;
    if let Some(g_c) = &g_cause {
        y += 2.0 * p;
        ui.painter().galley(pos2(carte.left() + hpad, y), g_c.clone(), super::FAINT);
        y += g_c.size().y;
    }

    // --- Outils exposés : micro-label + chips cochables (ou note/message honnêtes). ---
    y += 10.0 * p;
    ui.painter().galley(pos2(carte.left() + hpad, y), g_lbl.clone(), super::FAINT);
    y += g_lbl.size().y + 6.0 * p;
    for indices in &lignes_chips {
        let mut x = carte.left() + hpad;
        for i in indices {
            let (nom_tool, coche, g_t) = &galeys_chips[*i];
            let lw = larg_chips[*i];
            let chip = Rect::from_min_size(pos2(x, y), egui::vec2(lw, h_chip));
            let r_chip = CornerRadius::same((h_chip * 0.5).round() as u8);
            if *coche {
                // Coché = exposé à la session : SOFTACC dérivé d'ACCENT + liseré accent + ✓.
                let [ar, ag, ab, _] = super::ACCENT.to_srgba_unmultiplied();
                ui.painter()
                    .rect_filled(chip, r_chip, Color32::from_rgba_unmultiplied(ar, ag, ab, 33));
                ui.painter().rect_stroke(
                    chip,
                    r_chip,
                    Stroke::new(p, Color32::from_rgba_unmultiplied(ar, ag, ab, 102)),
                    egui::StrokeKind::Inside,
                );
                coche_tracee(ui.painter(), pos2(x + 9.0 * p, chip.center().y), p, super::TEXT);
            } else {
                // Décoché = barré FAINT (comp `.toolchip.off`) — jamais d'ombre silencieuse.
                ui.painter().rect_stroke(chip, r_chip, Stroke::new(p, super::LINE), egui::StrokeKind::Inside);
            }
            let x_texte = x + if *coche { 17.0 * p } else { 11.0 * p };
            let coul_texte = if *coche { super::TEXT } else { super::FAINT };
            ui.painter().galley(pos2(x_texte, chip.center().y - g_t.size().y * 0.5), g_t.clone(), coul_texte);
            if !*coche {
                // Barré tracé à la main (line-through du comp).
                ui.painter().line_segment(
                    [pos2(x_texte, chip.center().y), pos2(x_texte + g_t.size().x, chip.center().y)],
                    Stroke::new(1.0 * p, coul_texte),
                );
            }
            // Clic → toggle `outils_coches` (la config EST possédée par l'UI — le miroir
            // `ConfigurerMcp` part au frame suivant via la divergence de `cle_config_mcp`).
            // Collision → chips DÉSACTIVÉES (jamais d'ombre silencieuse — message moteur affiché).
            etat.mcp_rect_chips.push((serveur.nom.clone(), nom_tool.clone(), chip)); // miroir test.
            if interactive && !en_collision {
                if ui
                    .interact(chip, Id::new(("reglages_mcp_chip", serveur.nom.clone(), nom_tool.clone())), Sense::click())
                    .clicked()
                {
                    if let Some(i) = idx {
                        let cfg = &mut etat.serveurs[i];
                        match cfg.outils_coches.iter().position(|c| c == nom_tool) {
                            Some(pos) => {
                                cfg.outils_coches.remove(pos);
                            }
                            None => cfg.outils_coches.push(nom_tool.clone()),
                        }
                    }
                }
            }
            x += lw + 6.0 * p;
        }
        y += h_chip + 6.0 * p;
    }
    // Bloc collision / note : peint au bas des chips (le gap de fin de dernière rangée est
    // récupéré), PUIS `y` avance de la hauteur du bloc peint — la rangée d'actions commence
    // SOUS ce qui a été peint, même wrapé sur plusieurs lignes (revue G8). Mutuellement
    // exclusifs (note seulement sans collision et sans outils découverts).
    if let Some(g_col) = &g_collision {
        let y_bloc = y - 6.0 * p;
        ui.painter().galley(pos2(carte.left() + hpad + 14.0 * p, y_bloc), g_col.clone(), super::RED);
        ui.painter().circle_filled(pos2(carte.left() + hpad + 6.0 * p, y_bloc + g_col.size().y * 0.5), 4.0 * p, super::RED);
        y = y_bloc + g_col.size().y + 6.0 * p;
    } else if let Some(g_nv) = &g_note_vide {
        let y_bloc = y - 6.0 * p;
        ui.painter().galley(pos2(carte.left() + hpad, y_bloc), g_nv.clone(), super::FAINT);
        y = y_bloc + g_nv.size().y;
    }

    // --- Rangée d'actions : « Tester » (re-sonde manuelle) + « Retirer » (confirmation d'abord). ---
    y += 8.0 * p;
    let (clic_tester, w_tester) = peindre_bouton_outline(
        ui,
        pos2(carte.left() + hpad, y),
        "Tester",
        Id::new(("reglages_mcp_tester", serveur.nom.clone())),
        interactive,
        p,
        super::MUTED,
    );
    if clic_tester {
        gestes.tester_mcp = Some(serveur.nom.clone());
    }
    let (clic_retirer, _) = peindre_bouton_outline(
        ui,
        pos2(carte.left() + hpad + w_tester + 8.0 * p, y),
        "Retirer",
        Id::new(("reglages_mcp_retirer", serveur.nom.clone())),
        interactive,
        p,
        super::MUTED,
    );
    if clic_retirer && !confirmation {
        etat.mcp_confirmation_retrait = Some(serveur.nom.clone()); // JAMAIS destructif au clic nu.
    }

    // --- Confirmation EXPLICITE en ligne dans la carte (spec gelé E12-REQ-05) : SOUS la rangée
    // d'actions — le curseur `y` doit franchir la hauteur des actions (la hauteur calculée inclut
    // déjà ce saut ; l'oubli faisait chevaucher la ligne sur les boutons — revue visuelle E12-S2). ---
    if confirmation {
        y += h_actions + 8.0 * p;
        let g_q = galley(ui, &format!("Retirer « {} » ?", serveur.nom), 11.0, super::MUTED);
        ui.painter().galley(
            pos2(carte.left() + hpad, y + (h_actions - g_q.size().y) * 0.5),
            g_q.clone(),
            super::MUTED,
        );
        let x_boutons = carte.left() + hpad + g_q.size().x + 12.0 * p;
        // « Confirmer » au rouge destructif (convention DESIGN.md) ; « Annuler » = RIEN.
        // Largeur mesurée UNE FOIS (miroir test + bouton) — jamais deux galleys dérivantes.
        let w_confirmer = galley(ui, "Confirmer", 11.0, super::RED).size().x + 22.0 * p;
        let rect_confirmer = Rect::from_min_size(pos2(x_boutons, y), egui::vec2(w_confirmer, 26.0 * p));
        etat.mcp_rect_confirmer = Some((serveur.nom.clone(), rect_confirmer)); // miroir test.
        let (clic_conf, w_conf) = peindre_bouton_outline(
            ui,
            pos2(x_boutons, y),
            "Confirmer",
            Id::new(("reglages_mcp_confirmer", serveur.nom.clone())),
            interactive,
            p,
            super::RED,
        );
        if clic_conf {
            gestes.retirer_mcp = Some(serveur.nom.clone());
            etat.mcp_confirmation_retrait = None;
        }
        let (clic_ann, _) = peindre_bouton_outline(
            ui,
            pos2(x_boutons + w_conf + 8.0 * p, y),
            "Annuler",
            Id::new(("reglages_mcp_annuler", serveur.nom.clone())),
            interactive,
            p,
            super::TEXT,
        );
        if clic_ann {
            etat.mcp_confirmation_retrait = None;
        }
    }
    ui.add_space(10.0);
}

/// Bouton pointillé « + Ajouter un serveur MCP… » du comp (`.maddbtn`) : remplit la largeur,
/// liseré accent pointillé, ouvre/ferme le formulaire inline.
fn peindre_bouton_ajout_mcp(ui: &mut egui::Ui, etat: &mut EtatReglages, interactive: bool, p: f32) {
    let rect = Rect::from_min_size(pos2(ui.cursor().min.x, ui.cursor().min.y), egui::vec2(ui.available_width(), 38.0 * p));
    etat.mcp_rect_ajouter = Some(rect); // miroir test clic synthétique.
    let resp = ui.interact(rect, Id::new("reglages_mcp_ajouter"), Sense::click());
    if interactive && resp.clicked() {
        etat.mcp_formulaire_ouvert = !etat.mcp_formulaire_ouvert;
    }
    if resp.hovered() {
        ui.painter().rect_filled(rect, CornerRadius::same((11.0 * p).round() as u8), super::ACCENT.gamma_multiply(0.06));
    }
    rect_pointille(ui.painter(), rect, p, super::ACCENT.gamma_multiply(0.40));
    let g = galley(ui, "+ Ajouter un serveur MCP…", 12.0, super::ACCENT);
    let pos = pos2(rect.center().x - g.size().x * 0.5, rect.center().y - g.size().y * 0.5);
    ui.painter().galley(pos, g.clone(), super::ACCENT);
    ui.painter().galley(pos + egui::vec2(0.5 * p, 0.0), g, super::ACCENT); // gras simulé (idiome).
    ui.advance_cursor_after_rect(rect);
    ui.add_space(4.0);
}

/// Champ de saisie du formulaire MCP : label micro FAINT + boîte au comp (`boite_champ`) +
/// placeholder italique FAINT quand vide (idiome champ clé API).
fn champ_saisie_mcp(ui: &mut egui::Ui, etiquette: &str, hint: &str, texte: &mut String, p: f32) {
    let g = galley(ui, etiquette, 10.0, super::FAINT);
    ui.painter().galley(ui.cursor().min, g.clone(), super::FAINT);
    ui.advance_cursor_after_rect(Rect::from_min_size(ui.cursor().min, g.size()));
    ui.add_space(6.0);
    let edit = egui::TextEdit::singleline(texte)
        .desired_width(f32::INFINITY)
        .frame(false)
        .margin(egui::vec2(14.0 * p, 0.0))
        .vertical_align(egui::Align::Center);
    let (_resp, outer) = boite_champ(ui, ui.available_width(), H_CHAMP * p, edit, p);
    if texte.is_empty() {
        let g_ph = galley_italique(ui, hint, 12.0, super::FAINT);
        ui.painter().galley(
            pos2(outer.left() + 14.0 * p, outer.center().y - g_ph.size().y * 0.5),
            g_ph,
            super::FAINT,
        );
    }
    ui.add_space(12.0);
}

/// Formulaire inline d'ajout au comp (`.mform`) : carte P2 + Nom du serveur + Commande de
/// lancement (stdio) + bouton « Connecter ». E12-REQ-01 : champ vide → bouton DÉSACTIVÉ, ZÉRO
/// commande émise ; la commande part TELLE QUE SAISIE (tokenisation moteur, jamais un shell).
fn peindre_formulaire_mcp(
    ui: &mut egui::Ui,
    etat: &mut EtatReglages,
    interactive: bool,
    p: f32,
    gestes: &mut Gestes,
) {
    let hpad = 14.0 * p;
    let vpad = 13.0 * p;
    // Hauteur mesurée : 2 × (label 15 + 6 + champ 41 + 12) + bouton 34 + padges.
    let h_total = vpad + 2.0 * (15.0 * p + 6.0 * p + H_CHAMP * p + 12.0 * p) + 34.0 * p + vpad;
    let carte = Rect::from_min_size(
        pos2(ui.cursor().min.x, ui.cursor().min.y),
        egui::vec2(ui.available_width(), h_total),
    );
    ui.allocate_rect(carte, Sense::hover());
    let r = CornerRadius::same((11.0 * p).round() as u8);
    ui.painter().rect_filled(carte, r, super::P2);
    ui.painter().rect_stroke(carte, r, Stroke::new(p, super::LINE), egui::StrokeKind::Inside);
    let interior = Rect::from_min_max(
        pos2(carte.left() + hpad, carte.top() + vpad),
        pos2(carte.right() - hpad, carte.bottom() - vpad),
    );
    ui.allocate_new_ui(egui::UiBuilder::new().max_rect(interior), |f| {
        if !interactive {
            f.disable();
        }
        champ_saisie_mcp(f, "NOM DU SERVEUR", "filesystem", &mut etat.mcp_nom_saisi, p);
        champ_saisie_mcp(
            f,
            "COMMANDE DE LANCEMENT (STDIO)",
            "npx -y @modelcontextprotocol/server-filesystem ~/Documents/ProjetsAI",
            &mut etat.mcp_commande_saisie,
            p,
        );
        // « Connecter » — désactivé tant qu'un champ est vide (ZÉRO commande émise, E12-REQ-01).
        let pret = !etat.mcp_nom_saisi.trim().is_empty() && !etat.mcp_commande_saisie.trim().is_empty();
        let g_btn = galley(f, "Connecter", 12.5, super::TEXT);
        let bouton = Rect::from_min_size(f.cursor().min, egui::vec2(g_btn.size().x + 28.0 * p, 34.0 * p));
        let clic = interactive && pret && f.interact(bouton, Id::new("reglages_mcp_connecter"), Sense::click()).clicked();
        let (fond, texte) = if pret {
            (super::ACCENT, super::TEXT)
        } else {
            (super::ACCENT.gamma_multiply(0.40), super::TEXT.gamma_multiply(0.55))
        };
        let r_bouton = CornerRadius::same((8.0 * p).round() as u8);
        f.painter().rect_filled(bouton, r_bouton, fond);
        f.painter().galley(
            pos2(bouton.center().x - g_btn.size().x * 0.5, bouton.center().y - g_btn.size().y * 0.5),
            g_btn,
            texte,
        );
        if clic {
            // Commande TELLE QUE SAISIE — la tokenisation (shell-words, `~` initial seul) vit
            // côté moteur/core, jamais un shell. Le dispatch main.rs pousse l'entrée config +
            // `AjouterServeurMcp` (sonde immédiate).
            gestes.ajouter_mcp = Some((etat.mcp_nom_saisi.clone(), etat.mcp_commande_saisie.clone()));
            // Brouillon frais : rouvrir le formulaire ne doit JAMAIS montrer le texte du
            // serveur précédent (et alimente un ajout dupliqué).
            etat.mcp_nom_saisi.clear();
            etat.mcp_commande_saisie.clear();
            etat.mcp_formulaire_ouvert = false;
        }
    });
}

/// Panneau droit explicatif de l'onglet MCP (comp `.regright`) — STATIQUE : « À quoi ça sert » +
/// « La sélection est PAR SESSION » (textes du comp, rien n'y est interactif).
fn peindre_panneau_droit_mcp(ui: &egui::Ui, zone: Rect, p: f32) {
    let x0 = zone.left() + 24.0 * p;
    let w_txt = zone.width() - 48.0 * p;
    let mut y = zone.top() + 20.0 * p;
    let sections: [(&str, &str); 2] = [
        (
            "À QUOI ÇA SERT",
            "Un serveur MCP donne des mains aux agents : mémoire persistante, contrôle du bureau, \
accès fichiers… Le cockpit liste ce qui est installé sur ta machine et teste chaque connexion.",
        ),
        (
            "LA SÉLECTION EST PAR SESSION",
            "Chaque session ne charge que les outils cochés — moins de bruit pour le modèle, \
surface d'action réduite. Ta sélection par défaut se persiste.",
        ),
    ];
    for (titre, texte) in sections {
        let g_t = galley(ui, titre, 10.0, super::FAINT);
        ui.painter().galley(pos2(x0, y), g_t.clone(), super::FAINT);
        y += g_t.size().y + 8.0 * p;
        let g_p = galley_wrap(ui, texte, 11.0, super::MUTED, w_txt);
        ui.painter().galley(pos2(x0, y), g_p.clone(), super::MUTED);
        y += g_p.size().y + 16.0 * p;
    }
}

// --- Tests : sémantique pure de la slice ------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    /// Commit du timeout à la perte du focus (boîte numérique au comp) : clamp à l'intervalle
    /// du contrat, repli sur la valeur précédente en cas de texte non parseable.
    #[test]
    fn valider_timeout_bornes_et_repli() {
        assert_eq!(valider_timeout("45", 30), 45);
        assert_eq!(valider_timeout(" 45 ", 30), 45, "espaces trimmés");
        assert_eq!(valider_timeout("0", 30), 1, "borne basse clamped");
        assert_eq!(valider_timeout("3601", 30), 3600, "borne haute clamped");
        assert_eq!(valider_timeout("abc", 30), 30, "non parseable : valeur précédente");
        assert_eq!(valider_timeout("", 30), 30);
    }

    /// E05-REQ-02 — défauts figés du contrat (sally-brief + EXPERIENCE.md v2) : URL pré-remplie,
    /// clé vide optionnelle, timeout 30 s, switch SearXNG éteint (E05-REQ-06).
    #[test]
    fn defauts_figés_contrat() {
        let e = EtatReglages::default();
        assert_eq!(e.url, "http://localhost:1234/v1");
        assert_eq!(e.cle, "");
        assert_eq!(e.timeout_s, 30);
        assert!(!e.searxng, "switch éteint par défaut — décision Gilles 2026-12-16");
        assert!(e.est_defaut());
    }

    /// E05-REQ-07 HAPPY_PERSIST — aller-retour complet : édition → sérialisation → parsing =
    /// les valeurs survivent au redémarrage, intactes.
    #[test]
    fn aller_retour_persistance() {
        let mut e = EtatReglages::default();
        e.url = "http://192.168.1.50:1234/v1".to_owned();
        e.cle = "sk-locale-42".to_owned();
        e.timeout_s = 45;
        e.searxng = true;
        e.modele = "qwen4-14b".to_owned(); // décision 1.b — le défaut choisi survit au redémarrage.
        let relu = parser(&serialiser(&e));
        assert_eq!(relu.url, e.url);
        assert_eq!(relu.cle, e.cle);
        assert_eq!(relu.timeout_s, e.timeout_s);
        assert_eq!(relu.searxng, e.searxng);
        assert_eq!(relu.modele, e.modele, "E05-REQ-05 DEFAULT_PERSIST : le champ `modele =` survit");
        assert!(!relu.est_defaut());
    }

    /// E13 S2 — `url_searxng` aller-retour : écrit BRUT par le serializer, lu littéral par le
    /// parser — identité, y compris préfixe de chemin (recette AD-22 pt 7), `=` dans la query
    /// (le parser split sur le PREMIER `=` — sans ambiguïté, même un SECOND `=`) et espaces en
    /// tête/queue (normalisés par le trim du parser — pincés TELS QUELS, pas comme identité).
    /// Interaction vérifiée avec le bug backlog `bug-parser-config-guillemets-url-invalide` :
    /// CETTE clé n'est pas concernée par l'asymétrie guillemets (brut→brut = identité ; le bug
    /// vise les configs écrites quotées à la main — correctif séparé). Les caractères crus
    /// `#`/guillemets/sauts de ligne restent la famille BUG-01 (scalaire brut lu par un vrai
    /// lecteur TOML) — hors périmètre app, délibérément PAS pincés ici comme « identité ».
    #[test]
    fn url_searxng_aller_retour() {
        let mut e = EtatReglages::default();
        e.url_searxng = "http://pc-fixe:8888".to_owned();
        assert_eq!(parser(&serialiser(&e)).url_searxng, "http://pc-fixe:8888");

        let mut e2 = EtatReglages::default();
        e2.url_searxng = "http://192.168.1.50:8888/searxng/?lang=fr".to_owned();
        assert_eq!(parser(&serialiser(&e2)).url_searxng, e2.url_searxng, "identité avec `=` et préfixe");

        // SECOND `=` dans la query : split_once sur le PREMIER — le reste part TEL QUEL.
        let mut e3 = EtatReglages::default();
        e3.url_searxng = "http://pc-fixe:8888/search?q=a+b&lang=fr".to_owned();
        assert_eq!(parser(&serialiser(&e3)).url_searxng, e3.url_searxng, "deux `=` dans la query");

        // Espaces en tête/queue : le parser TRIME la valeur — normalisation pincée TELLE QUELLE
        // (comportement réel du round-trip app), jamais prétendue identité brute.
        let mut e4 = EtatReglages::default();
        e4.url_searxng = "  http://pc-fixe:8888  ".to_owned();
        assert_eq!(parser(&serialiser(&e4)).url_searxng, "http://pc-fixe:8888", "trim normalisé");

        // Défaut éteint + URL vide : la ligne documentée existe sans valeur fantôme cassante.
        let defaut = EtatReglages::default();
        assert!(defaut.url_searxng.is_empty());
        assert_eq!(parser(&serialiser(&defaut)).url_searxng, "", "empty round-trip");
    }

    /// Bug backlog 5 (BUG-01) — config ÉCRITE entre guillemets (idiome TOML écrit à la main dans
    /// un fichier `.toml`) : les valeurs se chargent SANS guillemets littéraux. Échoue sans le
    /// correctif : `"http://…"` lu littéral → URL invalide → « LM Studio semble éteint » sans
    /// connexion TCP (F4 revue visuelle E08 S4, captures v5-21/23/24).
    #[test]
    fn guillemets_strippes_au_chargement() {
        let brut = "url = \"http://127.0.0.1:1234/v1\"\ncle_api = \"sk-locale-42\"\nmodele = 'qwen4-14b'\nurl_searxng = \"http://pc-fixe:8888\"\n";
        let e = parser(brut);
        assert_eq!(e.url, "http://127.0.0.1:1234/v1", "BUG-01 : aucun guillemet littéral");
        assert_eq!(e.cle, "sk-locale-42");
        assert_eq!(e.modele, "qwen4-14b", "guillemets simples strippés pareil");
        assert_eq!(e.url_searxng, "http://pc-fixe:8888");
    }

    /// Bug backlog 5 (BUG-02/BUG-03) — round-trip APRÈS chargement quoté : parsing (strip) →
    /// sérialisation (BRUTE, n'quote jamais) → re-parsing = identité des valeurs. La première
    /// édition en Réglages normalise le fichier en forme brute sans corrompre les valeurs ;
    /// l'identité brute→brut des écritures app est déjà pincée par `aller_retour_persistance`
    /// (url) et `url_searxng_aller_retour` (BUG-04 — non-régression).
    #[test]
    fn round_trip_apres_chargement_quote() {
        let charge = parser("url = \"http://192.168.1.50:1234/v1\"\nmodele = \"qwen4-14b\"\n");
        assert_eq!(charge.url, "http://192.168.1.50:1234/v1", "prémisse : chargement strippé");
        let relu = parser(&serialiser(&charge));
        assert_eq!(relu.url, charge.url, "relecture après réécriture = identité");
        assert_eq!(relu.modele, charge.modele);
    }

    /// Bug backlog 5 — limites défensives du strip (esprit EDGE_CORRUPT_FILE) : guillemets
    /// non appariés littéraux, `""` → valeur vide, espaces internes préservés, scalaires quotés
    /// interprétés après strip (domaines inchangés), non quoté = no-op (BUG-04).
    #[test]
    fn strip_guillemets_limites_defensives() {
        // Guillemets non appariés : valeur littérale — jamais de réparation à moitié.
        assert_eq!(parser("url = \"http://x\n").url, "\"http://x");
        assert_eq!(parser("url = http://x\"\n").url, "http://x\"");
        // Paire vide → valeur vide (jamais les deux caractères `""` — ancienne cle corrompue).
        assert_eq!(parser("cle_api = \"\"\n").cle, "");
        // Espaces internes préservés : le strip ne retire que la paire environnante (sémantique valeur).
        assert_eq!(parser("cle_api = \" sk \"\n").cle, " sk ");
        // Scalaire quoté : interprété après strip ; domaines inchangés (0 toujours refusé).
        assert_eq!(parser("timeout_s = \"45\"\n").timeout_s, 45);
        assert_eq!(parser("timeout_s = \"0\"\n").timeout_s, 30, "0 refusé → défaut du contrat");
        assert!(parser("searxng = \"1\"\n").searxng);
        // BUG-04 : valeur non quotée strictement inchangée (strip no-op sans guillemets).
        assert_eq!(parser("url = http://127.0.0.1:1234/v1\n").url, "http://127.0.0.1:1234/v1");
        // Guillemets MIXÉS (`"x'`) : paire non identique → littéral (même garde que non appariés).
        assert_eq!(parser("url = \"http://x'\n").url, "\"http://x'");
        // BUG-04 — garde complète : la sérialisation du défaut, re-parsée, = l'état par défaut.
        assert!(parser(&serialiser(&EtatReglages::default())).est_defaut());
    }

    /// Bug backlog 5 — la ligne `mcp_serveur = {json}` échappe au strip par construction : sa
    /// valeur commence par `{` (jamais une paire de guillemets identiques) — le JSON miroir des
    /// serveurs MCP survit au chargement tel quel. Claim « no-op » pincé en test, pas seulement
    /// prose (revue thorough bug 5).
    #[test]
    fn mcp_serveur_json_intouché_par_strip() {
        let brut = "mcp_serveur = {\"nom\":\"sonde\",\"commande\":\"/bin/true\"}\n";
        let e = parser(brut);
        assert_eq!(e.serveurs.len(), 1, "ligne JSON chargée malgré le strip uniforme");
        assert_eq!(e.serveurs[0].nom, "sonde");
        assert_eq!(e.serveurs[0].commande, "/bin/true");
    }

    /// E06-REQ-04 / AD-6 — `budget_calibre` OPTIONNEL : absent du fichier par défaut (le
    /// « · X % du contexte » reste masqué par construction), survit au round-trip quand écrit.
    #[test]
    fn budget_calibre_optionnel() {
        let defaut = EtatReglages::default();
        assert!(defaut.budget_calibre.is_none());
        let brut = serialiser(&defaut);
        assert!(!brut.contains("budget_calibre"), "None : jamais de ligne fantôme");
        assert!(defaut.est_defaut());

        let mut calibre = EtatReglages::default();
        calibre.budget_calibre = Some(24_000);
        let relu = parser(&serialiser(&calibre));
        assert_eq!(relu.budget_calibre, Some(24_000), "la calibration survit au redémarrage");
        assert!(!relu.est_defaut());
        // Valeur invalide : repli honnête sur None (jamais de panic, champ OPTIONNEL).
        assert!(parser("budget_calibre = pas-un-nombre\n").budget_calibre.is_none());
        // E11 S2 — contrat entier > 0 : ≤ 0 refusé (comme le timeout refuse 0).
        assert!(parser("budget_calibre = 0\n").budget_calibre.is_none(), "0 refusé — défaut du contrat");
    }

    /// E11 S2 (E11-REQ-04) — knobs de compactage : défauts du contrat (16 384 / 93,75 / Hybride /
    /// Activé) sur config absente, round-trip persistance, valeurs fichier inconnues/hors domaine
    /// → défaut du contrat, point au fichier et virgule acceptée par le parser.
    #[test]
    fn knobs_compactage_persistance_et_defauts() {
        // Défauts du contrat au défaut.
        let defaut = EtatReglages::default();
        assert_eq!(defaut.seuil_compactage, 93.75);
        assert_eq!(defaut.methode_compactage, bmad_engine::MethodeCompactage::Hybride);
        assert!(defaut.compactage_automatique);
        assert_eq!(budget_effectif(&defaut), bmad_engine::BUDGET_TOKENS, "source unique du défaut moteur");
        assert!(defaut.est_defaut());

        // Round-trip : les knobs réglés survivent au redémarrage.
        let mut regle = EtatReglages::default();
        regle.budget_calibre = Some(24_000);
        regle.seuil_compactage = 87.5;
        regle.methode_compactage = bmad_engine::MethodeCompactage::DelestageSeul;
        regle.compactage_automatique = false;
        let relu = parser(&serialiser(&regle));
        assert_eq!(relu.budget_calibre, Some(24_000));
        assert_eq!(relu.seuil_compactage, 87.5, "point au fichier");
        assert_eq!(relu.methode_compactage, bmad_engine::MethodeCompactage::DelestageSeul);
        assert!(!relu.compactage_automatique);
        assert!(!relu.est_defaut());

        // Fichier absent / garbage / partiel : défauts du contrat PAR CHAMP.
        for brut in ["", "pas du tout une config", "seuil_compactage = abc\nmethode_compactage = bizarre"] {
            let e = parser(brut);
            assert_eq!(e.seuil_compactage, 93.75, "défaut seuil pour {brut:?}");
            assert_eq!(e.methode_compactage, bmad_engine::MethodeCompactage::Hybride);
            assert!(e.compactage_automatique, "défaut Activé pour {brut:?}");
        }
        // Hors domaine 50–100 → défaut (le knob ne sort jamais de son domaine).
        assert_eq!(parser("seuil_compactage = 49\n").seuil_compactage, 93.75);
        assert_eq!(parser("seuil_compactage = 101\n").seuil_compactage, 93.75);
        // Virgule décimale acceptée par le parser (compatibilité écran).
        assert_eq!(parser("seuil_compactage = 93,75\n").seuil_compactage, 93.75);
        // Valeur fichier inconnue → défaut du contrat.
        assert_eq!(parser("compactage_automatique = peut-etre\n").compactage_automatique, true);
        assert!(!parser("compactage_automatique = 0\n").compactage_automatique);
    }

    /// E11 S2 — clamps PURS et formats d'affichage : budget entier > 0 (séparateurs retirés,
    /// repli valeur précédente), seuil 50–100 décimales virgule ou point, « 93,75 » à l'écran.
    #[test]
    fn clamps_et_formats_compactage() {
        assert_eq!(valider_budget("24000", 16_384), 24_000);
        assert_eq!(valider_budget("16 384", 1), 16_384, "séparateur de milliers retiré");
        assert_eq!(valider_budget("0", 16_384), 1, "≤ 0 clampé à 1 (contrat entier > 0)");
        assert_eq!(valider_budget("abc", 16_384), 16_384, "non parseable : valeur précédente");
        assert_eq!(valider_budget("", 999), 999);

        assert_eq!(valider_seuil("87,5", 93.75), 87.5, "virgule décimale");
        assert_eq!(valider_seuil("87.5", 93.75), 87.5, "point décimal aussi");
        assert_eq!(valider_seuil("49", 93.75), 50.0, "borne basse clamped");
        assert_eq!(valider_seuil("101", 93.75), 100.0, "borne haute clamped");
        assert_eq!(valider_seuil("abc", 93.75), 93.75, "non parseable : valeur précédente");

        assert_eq!(afficher_seuil(93.75), "93,75", "virgule à l'écran");
        assert_eq!(afficher_seuil(100.0), "100");
        assert_eq!(budget_effectif(&EtatReglages { budget_calibre: Some(24_000), ..Default::default() }), 24_000);
    }

    /// E05-REQ-07 EDGE_CORRUPT_FILE — fichier absent, garbage ou partiel : aucune panique,
    /// repli sur les défauts figés PAR CHAMP ; un champ connu reste pris quand il est valide.
    #[test]
    fn fichier_corrompu_repli_defauts() {
        for brut in ["", "pas du tout une config", "url =\ntimeout_s = abc\nsearxng = oui", "# que du commentaire\n???"] {
            let e = parser(brut);
            assert_eq!(e.url, URL_DEFAUT, "défaut URL pour {brut:?}");
            assert_eq!(e.cle, "");
            assert_eq!(e.timeout_s, TIMEOUT_DEFAUT_S, "défaut timeout pour {brut:?}");
            assert!(!e.searxng);
            assert!(e.modele.is_empty(), "repli défaut `modele` vide pour {brut:?}");
        }
        // Fichier partiel VALIDE : le champ connu est pris, les autres retombent sur les défauts.
        let e = parser("timeout_s = 90\n");
        assert_eq!(e.timeout_s, 90);
        assert_eq!(e.url, URL_DEFAUT);
        // timeout_s = 0 est refusé (le contrat exige un timeout positif).
        let e = parser("timeout_s = 0\n");
        assert_eq!(e.timeout_s, TIMEOUT_DEFAUT_S);
        // `modele =` présent et valide : pris tel quel (compatibilité forward du parser).
        let e = parser("modele = mixte-8b\n");
        assert_eq!(e.modele, "mixte-8b");
    }

    /// E05-REQ-06 / state UI — `voir_mcp` (onglet affiché) n'est JAMAIS persisté : la config ne
    /// contient que les champs du contrat.
    #[test]
    fn voir_mcp_non_serialise() {
        let mut e = EtatReglages::default();
        e.voir_mcp = true;
        let brut = serialiser(&e);
        assert!(!brut.contains("voir_mcp"));
        // L'état transitoire de la boîte timeout suit la même règle (jamais dans le fichier plat).
        assert!(!brut.contains("timeout_brut") && !brut.contains("timeout_en_edition"));
        assert!(!parser(&brut).voir_mcp);
    }

    /// E05-REQ-07 — chemin de la config : base XDG sinon `~/.config`, sous `bma-studio/`.
    /// Jamais sous le repo ni `_bmad/` par construction (aucune référence au cwd dans le module).
    #[test]
    fn chemin_config_hors_repo() {
        assert_eq!(chemin_sous(Path::new("/tmp/xdg-test")), PathBuf::from("/tmp/xdg-test/bma-studio/config.toml"));
    }

    /// E05-REQ-08 — le ✕ est rendu dans l'en-tête du comp (haut droite), à l'intérieur du rect
    /// de la carte ; le clic synthétique du test rail le trouve par `rect_fermer`.
    #[test]
    fn rect_fermer_dans_l_entete_du_comp() {
        let carte = Rect::from_min_size(pos2(12.8, 40.0), egui::vec2(1254.4, 720.0));
        let xbtn = rect_fermer(carte, 1.0);
        assert!(carte.contains(xbtn.center()), "le ✕ doit tomber dans la carte");
        assert!(xbtn.top() < carte.top() + 62.0, "le ✕ vit dans l'en-tête (62 px)");
        assert!(xbtn.right() > carte.right() - 60.0, "le ✕ est à droite du comp");
    }

    // --- Carte gate capacité (E07-REQ-04/06) — sémantique pure, testée -------------------------------

    fn verdict_test(verdict: &str) -> bmad_engine::gate::Verdict {
        bmad_engine::gate::Verdict {
            modele: "qwen4-test".to_owned(),
            date: "2026-12-22T10:00:00+01:00".to_owned(),
            chemin: "natif".to_owned(),
            tests: vec![
                bmad_engine::gate::VerdictTest { id: "outil".to_owned(), type_: "outil".to_owned(), pass: false },
                bmad_engine::gate::VerdictTest { id: "long-contexte".to_owned(), type_: "long-contexte".to_owned(), pass: true },
            ],
            verdict: verdict.to_owned(),
        vision: false,
        }
    }

    /// E07-REQ-06 / INV-2 — mapping pur : JAMAIS de vert sans `verdict: "conforme"` EXACT au
    /// fichier ; inconnu, casse différente, absent ⇒ FAINT « Jamais testé » (pas de quatrième état).
    #[test]
    fn mapping_carte_jamais_de_faux_vert() {
        assert_eq!(mapper_carte(Some(&verdict_test("conforme"))), EtatCarte::Conforme);
        assert_eq!(mapper_carte(Some(&verdict_test("non conforme"))), EtatCarte::NonConforme);
        assert_eq!(mapper_carte(Some(&verdict_test("CONFORME"))), EtatCarte::JamaisTeste, "la casse EST le contrat");
        assert_eq!(mapper_carte(Some(&verdict_test("conforme "))), EtatCarte::JamaisTeste, "espaces : pas d'égalité floue");
        assert_eq!(mapper_carte(Some(&verdict_test("peut-etre"))), EtatCarte::JamaisTeste, "verdict inconnu ⇒ FAINT");
        assert_eq!(mapper_carte(None), EtatCarte::JamaisTeste);
    }

    /// Parse pur du fichier verdict : schéma exact ⇒ Some ; garbage / champ manquant ⇒ None
    /// (⇒ FAINT — un fichier corrompu = pas de verdict, jamais vert).
    #[test]
    fn parser_verdict_defensif() {
        let v = verdict_test("conforme");
        let brut = serde_json::to_string(&v).unwrap();
        assert_eq!(parser_verdict(&brut), Some(v));
        assert!(parser_verdict("").is_none());
        assert!(parser_verdict("pas du json").is_none());
        assert!(parser_verdict(r#"{"modele":"x"}"#).is_none(), "champs du schéma manquants");
        // Verdict INCONNU mais schéma valide : parsé, c'est le MAPPING qui retombe sur FAINT.
        let inconnu = verdict_test("bizarre");
        let relu = parser_verdict(&serde_json::to_string(&inconnu).unwrap()).unwrap();
        assert_eq!(mapper_carte(Some(&relu)), EtatCarte::JamaisTeste);
    }

    /// Preuve de vision : seulement `vision: true` ; absent / `false` / champ manquant ⇒ false.
    #[test]
    fn vision_prouvee_seulement_si_true() {
        assert!(!vision_prouvee(None));
        let mut v = verdict_test("conforme");
        assert!(!vision_prouvee(Some(&v)), "vision: false par défaut");
        v.vision = true;
        assert!(vision_prouvee(Some(&v)));
        // Ancien JSON sans champ `vision` : parse OK, lu `false`.
        let mut brut = serde_json::to_string(&v).unwrap();
        let objet: serde_json::Value = serde_json::from_str(&brut).unwrap();
        let mut objet = objet; objet.as_object_mut().unwrap().remove("vision");
        brut = serde_json::to_string(&objet).unwrap();
        let relu = parser_verdict(&brut).expect("ancien verdict sans vision parse OK");
        assert!(!relu.vision && !vision_prouvee(Some(&relu)));
    }

    /// Aller-retour `vision: true` : écriture via `ecrire_verdict`, relecture via
    /// `lire_verdict_file`/`parser_verdict` — la preuve survit au disque, et `vision_prouvee` la voit.
    #[test]
    fn vision_true_aller_retour_disque() {
        let racine = std::env::temp_dir().join(format!("bmad-ui-vision-{}", std::process::id()));
        let mut v = verdict_test("conforme");
        v.vision = true;
        let chemin = bmad_engine::gate::ecrire_verdict(&racine, &v).unwrap();
        let relu = lire_verdict_file(&racine, "qwen4-test").expect("verdict relu");
        assert!(relu.vision && vision_prouvee(Some(&relu)));
        assert_eq!(parser_verdict(&std::fs::read_to_string(&chemin).unwrap()).unwrap().vision, true);
        let _ = std::fs::remove_dir_all(&racine);
    }

    /// Wrapper fs fin : aller-retour écriture (engine) → relecture directe (INV-3) ; fichier
    /// absent ou corrompu ⇒ None — jamais de vert sur rien.
    #[test]
    fn lire_verdict_file_allee_retour() {
        let racine = std::env::temp_dir().join(format!("bmad-ui-gate-{}", std::process::id()));
        let v = verdict_test("non conforme");
        let chemin = bmad_engine::gate::ecrire_verdict(&racine, &v).unwrap();
        assert_eq!(lire_verdict_file(&racine, "qwen4-test"), Some(v), "relecture directe du fichier écrit");
        // Modèle différent (autre slug) : pas de verdict ⇒ None.
        assert!(lire_verdict_file(&racine, "autre-modele").is_none());
        // Fichier corrompu : None (jamais vert).
        std::fs::write(&chemin, "{corrompu").unwrap();
        assert!(lire_verdict_file(&racine, "qwen4-test").is_none());
        // Fichier absent : None.
        let _ = std::fs::remove_dir_all(&racine);
        assert!(lire_verdict_file(&racine, "qwen4-test").is_none());
    }

    /// Sublines factuelles : Conforme cite date + chemin évalué ; Non conforme cite le(s) test(s)
    /// échoué(s) EN MOTS (pas de glyphe — tofu de la police embarquée) ; modele vide ⇒ note
    /// honnête (jamais d'évaluation aveugle).
    #[test]
    fn sublines_carte_factuelles() {
        let v = verdict_test("non conforme"); // outil échoué, long-contexte passé.
        assert_eq!(
            subline_carte(EtatCarte::Conforme, Some(&v), false),
            "évalué le 2026-12-22T10:00:00+01:00 · chemin natif"
        );
        assert_eq!(subline_carte(EtatCarte::NonConforme, Some(&v), false), "tests échoués : sondes outil");
        // Les deux tests échoués sont cités, en mots, dans l'ordre du fichier.
        let les_deux = bmad_engine::gate::Verdict {
            tests: vec![
                bmad_engine::gate::VerdictTest { id: "outil".to_owned(), type_: "outil".to_owned(), pass: false },
                bmad_engine::gate::VerdictTest { id: "long-contexte".to_owned(), type_: "long-contexte".to_owned(), pass: false },
            ],
            ..verdict_test("non conforme")
        };
        assert_eq!(
            subline_carte(EtatCarte::NonConforme, Some(&les_deux), false),
            "tests échoués : sondes outil · long contexte"
        );
        // Jamais testé : rien par défaut, note honnête si modele vide.
        assert_eq!(subline_carte(EtatCarte::JamaisTeste, None, false), "");
        assert_eq!(subline_carte(EtatCarte::JamaisTeste, None, true), "choisis un modèle dans la liste vérifiée");
    }

    /// Wording FIGÉ de l'échec (matrice E07-REQ-04 / INV-2) : cause citable + « Aucun verdict
    /// écrit ; le verdict précédent fait foi » — tel quel, contrat gagné.
    #[test]
    fn wording_echec_carte_figé() {
        assert_eq!(
            wording_echec_carte("transport [serveur_eteint] — le serveur ne répond pas"),
            "Évaluation échouée — transport [serveur_eteint] — le serveur ne répond pas. Aucun verdict écrit ; le verdict précédent fait foi."
        );
    }

    // --- E12 S2 — persistance des serveurs MCP + consommation pure des événements poussés ----------

    use bmad_core::mcp::OutilDecouvert;
    use bmad_engine::mcp::EtatServeurMcp;

    fn outil(nom: &str) -> OutilDecouvert {
        OutilDecouvert { nom: nom.to_owned(), description: String::new(), schema: serde_json::json!({"type": "object"}) }
    }

    /// E12-REQ-01/persistance (INV-3) — aller-retour : UNE ligne `mcp_serveur = <JSON>` par
    /// serveur, dans l'ordre ; `url_searxng` clé scalaire ; caractères arbitraires (= ; " ✓)
    /// survivent TELLS QUELS (le parser split sur le PREMIER `=` — JSON sans ambiguïté).
    #[test]
    fn serveurs_mcp_persistance_aller_retour() {
        let mut e = EtatReglages::default();
        e.url_searxng = "http://192.168.1.9:8080".to_owned();
        e.serveurs = vec![
            ServeurMcpMiroir {
                nom: "basic-memory".to_owned(),
                commande: "uvx basic-memory --db =x;\"y\" ✓".to_owned(),
                outils_coches: vec!["search_notes".to_owned()],
                outils_decouverts: vec![
                    outil("search_notes"),
                    OutilDecouvert { nom: "remember".to_owned(), description: "lit = « oui » ; ok, \"guillemets\"".to_owned(), schema: serde_json::json!({"type": "object"}) },
                ],
            },
            ServeurMcpMiroir { nom: "filesystem".to_owned(), commande: "npx -y serveur ~/Docs".to_owned(), outils_coches: Vec::new(), outils_decouverts: vec![outil("lire")] },
        ];
        let brut = serialiser(&e);
        assert_eq!(brut.lines().filter(|l| l.starts_with("mcp_serveur =")).count(), 2, "une ligne par serveur");
        let relu = parser(&brut);
        assert_eq!(relu.serveurs, e.serveurs, "ordre + contenu TELLS QUELS");
        assert_eq!(relu.url_searxng, e.url_searxng);
        // Les champs transitoires MCP ne sont JAMAIS sérialisés (precedent `voir_mcp`).
        assert!(!brut.contains("mcp_etats") && !brut.contains("mcp_verdicts") && !brut.contains("mcp_formulaire"));
    }

    /// INV-3 — ligne `mcp_serveur` JSON corrompue : sautée SANS écraser les autres entrées ni
    /// paniquer ; les autres clés du fichier restent prises. Doublon de `nom` (fichier édité à
    /// la main) : ligne sautée, la PREMIÈRE entrée gagne — un doublon casserait le toggle chips
    /// (`position`) et retirer (`retain`).
    #[test]
    fn serveur_mcp_corrompu_ligne_sautee() {
        let bon = serde_json::to_string(&ServeurMcpMiroir { nom: "a".to_owned(), commande: "c".to_owned(), outils_coches: vec!["t".to_owned()], outils_decouverts: vec![outil("t")] }).unwrap();
        let doublon = serde_json::to_string(&ServeurMcpMiroir { nom: "a".to_owned(), commande: "autre.py".to_owned(), outils_coches: Vec::new(), outils_decouverts: vec![] }).unwrap();
        let brut = format!(
            "url = http://serveur/local/v1\nmcp_serveur = {{pas du json\nmcp_serveur = {bon}\nmcp_serveur = \"juste une chaine\"\nmcp_serveur = {doublon}\n"
        );
        let e = parser(&brut);
        assert_eq!(e.serveurs.len(), 1, "seule la ligne valide est prise, doublon sauté");
        assert_eq!(e.serveurs[0].nom, "a");
        assert_eq!(e.serveurs[0].commande, "c", "la PREMIÈRE entrée gagne");
        assert_eq!(e.url, "http://serveur/local/v1", "les autres clés ne sont pas écrasées");
    }

    /// `appliquer_evt_mcp` — chaque variant + guards : verdicts vs états (INV-2), coche-tout au
    /// SEUL geste d'ajout, re-test sans effet sur les coches, serveur absent de la config ignoré
    /// (retrait gagne), variants inconnus ignorés (AD-14).
    #[test]
    fn appliquer_evt_mcp_variants_et_guards() {
        // --- Inventaire + coche-tout au geste d'ajout (Q1). ---
        let mut e = EtatReglages::default();
        e.serveurs.push(ServeurMcpMiroir { nom: "srv".to_owned(), commande: "c".to_owned(), outils_coches: Vec::new(), outils_decouverts: Vec::new() });
        e.mcp_ajouts_en_cours.push("srv".to_owned());
        appliquer_evt_mcp(
            &mut e,
            &EngineEvent::ServeurMcpOutils { serveur: "srv".to_owned(), outils: vec![outil("lire"), outil("ecrire")] },
        );
        assert_eq!(e.serveurs[0].outils_decouverts.len(), 2, "cache écrit en config");
        assert_eq!(e.serveurs[0].outils_coches, vec!["lire", "ecrire"], "coche-tout au seul geste d'ajout");
        assert!(e.mcp_ajouts_en_cours.is_empty(), "ajout en attente consommé");

        // --- Re-test : cache rafraîchi, COCHES INTACTES. ---
        e.serveurs[0].outils_coches = vec!["lire".to_owned()];
        appliquer_evt_mcp(
            &mut e,
            &EngineEvent::ServeurMcpOutils { serveur: "srv".to_owned(), outils: vec![outil("lire"), outil("ecrire"), outil("novel")] },
        );
        assert_eq!(e.serveurs[0].outils_decouverts.len(), 3, "cache rafraîchi à chaque sonde");
        assert_eq!(e.serveurs[0].outils_coches, vec!["lire"], "un re-test ne touche JAMAIS les coches");

        // --- Verdicts vs états (INV-2) : SondeEnCours → Connecte → Actif → Arrete. ---
        appliquer_evt_mcp(&mut e, &EngineEvent::ServeurMcpEtat { serveur: "srv".to_owned(), etat: EtatServeurMcp::SondeEnCours });
        assert_eq!(e.mcp_verdicts["srv"], VerdictSonde::EnCours);
        appliquer_evt_mcp(&mut e, &EngineEvent::ServeurMcpEtat { serveur: "srv".to_owned(), etat: EtatServeurMcp::Connecte { outils: 3 } });
        assert_eq!(e.mcp_verdicts["srv"], VerdictSonde::Connecte { outils: 3 });
        // `Actif`/`Arrete` : pill seulement — le verdict du dot est INTACT.
        appliquer_evt_mcp(&mut e, &EngineEvent::ServeurMcpEtat { serveur: "srv".to_owned(), etat: EtatServeurMcp::Actif { pid: 42 } });
        assert_eq!(e.mcp_etats["srv"], EtatServeurMcp::Actif { pid: 42 });
        assert_eq!(e.mcp_verdicts["srv"], VerdictSonde::Connecte { outils: 3 }, "Actif n'écrase jamais le verdict");
        appliquer_evt_mcp(&mut e, &EngineEvent::ServeurMcpEtat { serveur: "srv".to_owned(), etat: EtatServeurMcp::Arrete { raison: "sonde_ok".to_owned() } });
        assert_eq!(e.mcp_verdicts["srv"], VerdictSonde::Connecte { outils: 3 }, "Arrete n'écrase jamais le verdict");
        // `Collision` : message moteur porté en `mcp_etats` (peinture : chips barrées +
        // désactivées — E12-REQ-03, jamais d'ombre silencieuse) — verdict INTACT (INV-2).
        appliquer_evt_mcp(&mut e, &EngineEvent::ServeurMcpEtat { serveur: "srv".to_owned(), etat: EtatServeurMcp::Collision { message: "collision de nommage".to_owned() } });
        assert_eq!(e.mcp_etats["srv"], EtatServeurMcp::Collision { message: "collision de nommage".to_owned() }, "message moteur porté pour la peinture");
        assert_eq!(e.mcp_verdicts["srv"], VerdictSonde::Connecte { outils: 3 }, "Collision n'écrase jamais le verdict");
        // Injoignable remplace le verdict (la sonde EST la preuve).
        appliquer_evt_mcp(&mut e, &EngineEvent::ServeurMcpEtat { serveur: "srv".to_owned(), etat: EtatServeurMcp::Injoignable { cause: "x".to_owned() } });
        assert_eq!(e.mcp_verdicts["srv"], VerdictSonde::Injoignable { cause: "x".to_owned() });

        // --- Garde retrait : serveur absent de la config → poussée ignorée (retrait gagne). ---
        e.serveurs.retain(|s| s.nom != "srv");
        e.mcp_etats.clear();
        e.mcp_verdicts.clear();
        appliquer_evt_mcp(&mut e, &EngineEvent::ServeurMcpEtat { serveur: "srv".to_owned(), etat: EtatServeurMcp::Connecte { outils: 1 } });
        appliquer_evt_mcp(&mut e, &EngineEvent::ServeurMcpOutils { serveur: "srv".to_owned(), outils: vec![outil("z")] });
        assert!(e.mcp_etats.is_empty() && e.mcp_verdicts.is_empty() && e.serveurs.is_empty(), "retrait gagne");

        // --- Verdict terminal consomme l'ajout en attente (Connecte → coches depuis le cache). ---
        let mut e2 = EtatReglages::default();
        e2.serveurs.push(ServeurMcpMiroir {
            nom: "srv".to_owned(),
            commande: "c".to_owned(),
            outils_coches: Vec::new(),
            outils_decouverts: vec![outil("a"), outil("b")], // cache déjà écrit par l'inventaire.
        });
        e2.mcp_ajouts_en_cours.push("srv".to_owned());
        appliquer_evt_mcp(&mut e2, &EngineEvent::ServeurMcpEtat { serveur: "srv".to_owned(), etat: EtatServeurMcp::Connecte { outils: 2 } });
        assert_eq!(e2.serveurs[0].outils_coches, vec!["a", "b"], "Connecte → tous cochés depuis le cache");
        assert!(e2.mcp_ajouts_en_cours.is_empty());

        // --- Injoignable terminal : listé SANS coches (honnête). ---
        let mut e3 = EtatReglages::default();
        e3.serveurs.push(ServeurMcpMiroir { nom: "srv".to_owned(), commande: "c".to_owned(), outils_coches: vec!["a".to_owned()], outils_decouverts: vec![outil("a")] });
        e3.mcp_ajouts_en_cours.push("srv".to_owned());
        appliquer_evt_mcp(&mut e3, &EngineEvent::ServeurMcpEtat { serveur: "srv".to_owned(), etat: EtatServeurMcp::Injoignable { cause: "x".to_owned() } });
        assert!(e3.serveurs[0].outils_coches.is_empty(), "Injoignable → listé sans coches");
        assert!(e3.mcp_ajouts_en_cours.is_empty());

        // --- AD-14 : variants inconnus ignorés (même garde que `chat::appliquer`). ---
        let mut e4 = EtatReglages::default();
        appliquer_evt_mcp(&mut e4, &EngineEvent::Vivacite { sessions: vec!["x".to_owned()] });
        appliquer_evt_mcp(&mut e4, &EngineEvent::Delta { session: "x".to_owned(), texte: "bruit".to_owned() });
        assert!(e4.est_defaut(), "aucun effet sur l'état pour les variants inconnus");
    }

    /// E12 S2 — l'onglet MCP piloté EN TÊTE (harnais synthétique — même idiome que les tests
    /// rail : frame de chauffe + `Event::PointerButton`) : clic chip → toggle `outils_coches`
    /// (exposé à la session) ; clic « Confirmer » → geste retrait + confirmation consommée ;
    /// clic bouton pointillé → formulaire inline ; clic pilule MCP → geste explorer (INV-1).
    #[test]
    fn peinture_onglet_mcp_gestes_synthetiques() {
        let ctx = egui::Context::default();
        let screen = egui::Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(1280.0, 800.0));
        let clic = |p: egui::Pos2, pressed: bool| egui::Event::PointerButton {
            pos: p,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::default(),
        };
        let mut etat = EtatReglages::default();
        etat.voir_mcp = true;
        etat.serveurs.push(ServeurMcpMiroir {
            nom: "srv".to_owned(),
            commande: "python3 x.py".to_owned(),
            outils_coches: vec!["lire".to_owned()],
            outils_decouverts: vec![outil("lire"), outil("ecrire")],
        });
        etat.mcp_confirmation_retrait = Some("srv".to_owned());
        let run = |etat: &mut EtatReglages, events: Vec<egui::Event>, gestes: &mut Gestes| {
            let _ = ctx.run(
                egui::RawInput { screen_rect: Some(screen), events, ..Default::default() },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        let rect = ui.available_rect_before_wrap();
                        let mut ping = crate::ping::EtatPing::default();
                        let mut carte = EtatCarteGate::default();
                        *gestes = peindre_panneau(ui, rect, etat, &mut ping, &mut carte, true);
                    });
                },
            );
        };

        // Frame de chauffe : les rects peints sont miroités (precedent `EtatCarteGate`).
        let mut gestes = Gestes::default();
        run(&mut etat, vec![], &mut gestes);
        assert!(!etat.mcp_rect_chips.is_empty(), "chips miroitées");
        assert!(etat.mcp_rect_ajouter.is_some(), "bouton pointillé miroité");
        assert!(etat.mcp_rect_confirmer.is_some(), "« Confirmer » miroité");
        assert!(etat.mcp_rect_pill_mcp.is_some(), "pilule MCP miroitée");

        // Clic sur la chip « ecrire » (décochée) → cochée (exposée à la session).
        let rect_ecrire = etat.mcp_rect_chips.iter().find(|(_, t, _)| t == "ecrire").expect("chip ecrire miroitée").2;
        run(&mut etat, vec![clic(rect_ecrire.center(), true), clic(rect_ecrire.center(), false)], &mut gestes);
        assert!(etat.serveurs[0].outils_coches.contains(&"ecrire".to_owned()), "clic chip → coché");

        // Clic « Confirmer » → geste retrait + confirmation consommée (jamais destructif au clic nu).
        let (_, rect_conf) = etat.mcp_rect_confirmer.clone().expect("confirmer miroité");
        run(&mut etat, vec![clic(rect_conf.center(), true), clic(rect_conf.center(), false)], &mut gestes);
        assert_eq!(gestes.retirer_mcp.as_deref(), Some("srv"), "« Confirmer » monte le geste retrait");
        assert!(etat.mcp_confirmation_retrait.is_none(), "confirmation consommée");

        // Clic bouton pointillé → formulaire inline ouvert.
        let rect_aj = etat.mcp_rect_ajouter.expect("ajouter miroité");
        run(&mut etat, vec![clic(rect_aj.center(), true), clic(rect_aj.center(), false)], &mut gestes);
        assert!(etat.mcp_formulaire_ouvert, "bouton pointillé → formulaire");

        // Clic pilule MCP → geste explorer (INV-1 : sondes à chaque affichage de l'onglet).
        let rect_pill = etat.mcp_rect_pill_mcp.expect("pilule miroitée");
        run(&mut etat, vec![clic(rect_pill.center(), true), clic(rect_pill.center(), false)], &mut gestes);
        assert!(gestes.explorer_mcp, "clic pilule MCP → ExplorerServeursMcp");

        // Collision (E12-REQ-03 — contrat figé) : chips barrées + désactivées + message moteur,
        // JAMAIS d'ombre silencieuse — un clic chip ne doit RIEN exposer (coches intactes).
        etat.mcp_etats.insert("srv".to_owned(), EtatServeurMcp::Collision { message: "collision de nommage".to_owned() });
        run(&mut etat, vec![], &mut gestes); // frame collision : message peint, chips désactivées.
        let rect_lire = etat.mcp_rect_chips.iter().find(|(_, t, _)| t == "lire").expect("chip lire miroitée").2;
        run(&mut etat, vec![clic(rect_lire.center(), true), clic(rect_lire.center(), false)], &mut gestes);
        assert_eq!(etat.serveurs[0].outils_coches, vec!["lire".to_owned(), "ecrire".to_owned()], "collision → clic chip sans effet (jamais d'ombre silencieuse)");
    }

    /// E12 S2 — l'état MCP transitoire (cartes, formulaire, confirmation) n'est JAMAIS persisté :
    /// le serializer n'écrit que les clés connues (serveurs + url_searxng), le parser ne restaure
    /// jamais un état transitoire (precedent `voir_mcp`/`timeout_brut`).
    #[test]
    fn etat_mcp_transitoire_non_serialise() {
        let mut e = EtatReglages::default();
        e.voir_mcp = true;
        // UN serveur présent : la clé contractuelle `mcp_serveur =` EST écrite (elle contient
        // « mcp_ » — l'assertion est scopée aux clés transitoires NOMMÉES, revue G9 : le test
        // ne peut pas passer vaculement sur un fichier vide).
        e.serveurs.push(ServeurMcpMiroir { nom: "srv".to_owned(), commande: "c".to_owned(), outils_coches: vec!["a".to_owned()], outils_decouverts: vec![outil("a")] });
        e.mcp_formulaire_ouvert = true;
        e.mcp_nom_saisi = "brouillon".to_owned();
        e.mcp_commande_saisie = "brouillon.py".to_owned();
        e.mcp_confirmation_retrait = Some("srv".to_owned());
        e.mcp_ajouts_en_cours.push("srv".to_owned());
        e.mcp_etats.insert("srv".to_owned(), EtatServeurMcp::SondeEnCours);
        e.mcp_verdicts.insert("srv".to_owned(), VerdictSonde::EnCours);
        let brut = serialiser(&e);
        assert!(brut.contains("mcp_serveur ="), "la clé contractuelle est bien écrite (test non vaculement vrai)");
        for cle in [
            "mcp_etats",
            "mcp_verdicts",
            "mcp_ajouts_en_cours",
            "mcp_formulaire",
            "mcp_nom_saisi",
            "mcp_commande_saisie",
            "mcp_confirmation_retrait",
            "mcp_rect",
        ] {
            assert!(!brut.contains(cle), "clé transitoire `{cle}` jamais au fichier plat");
        }
        let relu = parser(&brut);
        assert!(!relu.mcp_formulaire_ouvert && relu.mcp_nom_saisi.is_empty());
        assert!(relu.mcp_confirmation_retrait.is_none() && relu.mcp_ajouts_en_cours.is_empty());
        assert!(relu.mcp_etats.is_empty() && relu.mcp_verdicts.is_empty());
    }
}
