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

use std::path::{Path, PathBuf};

use bmad_engine::MethodeCompactage;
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

/// Alpha (sur 255) de la teinte de la ligne web, sur les canaux du token ACCENT — constante
/// calibrée par échantillonnage pixel d'une capture fraîche contre regfloat.png (revue 2026-12-21) :
/// dans le chemin de blend de ce painter, l'alpha codé rend ~4× plus fort (quirk systémique suivi
/// séparément) ; cette constante fait correspondre la bande rendue au comp (28,35,46).
const TEINTE_WEB: u8 = 1;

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
    /// E05-REQ-06 — ligne web « Recherche web des agents » : éteinte par défaut, AUCUN consommateur
    /// avant P5. Le basculer ne peut rien casser : l'inertie est structurelle (rien ne lit ce flag).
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
    format!(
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
    )
}

/// Parser défensif : ligne inconnue, champ absent ou valeur invalide → repli sur le défaut figé
/// DE CE CHAMP (matrice EDGE_CORRUPT_FILE — jamais de panique, jamais d'écrasage silencieux).
pub fn parser(brut: &str) -> EtatReglages {
    let mut etat = EtatReglages::default();
    for ligne in brut.lines() {
        let ligne = ligne.trim();
        if ligne.is_empty() || ligne.starts_with('#') {
            continue;
        }
        let Some((cle, valeur)) = ligne.split_once('=') else { continue };
        let valeur = valeur.trim();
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
            _ => {} // ligne inconnue : compatibilité forward — n'écrase jamais un champ connu.
        }
    }
    etat
}

/// Chemin du fichier documenté sous la base de config utilisateur ; `None` si aucune base
/// résoluble (ni XDG_CONFIG_HOME ni HOME) — l'app continue alors sans persistance, log explicite.
pub fn chemin_config() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").filter(|v| !v.is_empty()).map(|h| PathBuf::from(h).join(".config")))?;
    Some(chemin_sous(&base))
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
    // onglets, au-dessus des onglets. Tint accent translucide du comp (.regweb gradient
    // rgba(90,162,255,.08)) — approximation plate dérivée du token ACCENT.
    let y_web = rect.top() + entree_h;
    let web_h = 46.0 * p;
    let ligne_web = Rect::from_min_size(pos2(rect.left(), y_web), egui::vec2(rect.width(), web_h));
    // Tint accent translucide du comp (.regweb gradient rgba(90,162,255,.08)) — constante calibrée
    // par échantillonnage pixel contre regfloat.png (revue 2026-12-21) : dans le chemin de blend
    // de ce painter, un alpha codé de 20/255 rend ~4× trop fort (quirk systémique suivi séparément)
    // ; TEINTE_WEB est la constante qui fait correspondre la bande rendue au comp (28,35,46).
    let [ar, ag, ab, _] = super::ACCENT.to_srgba_unmultiplied();
    ui.painter().rect_filled(ligne_web, CornerRadius::ZERO, Color32::from_rgba_unmultiplied(ar, ag, ab, TEINTE_WEB));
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
    peindre_onglets(ui, ligne_onglets, etat, interactive);

    // --- Corps en deux colonnes (grille du comp 1.35fr/1fr) ou état vide MCP honnête.
    let corps = Rect::from_min_max(
        pos2(rect.left(), ligne_onglets.bottom() + 14.0 * p),
        pos2(rect.right(), rect.bottom()),
    );
    if etat.voir_mcp {
        peindre_corps_mcp_vide(ui, corps);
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
fn peindre_onglets(ui: &egui::Ui, ligne: Rect, etat: &mut EtatReglages, interactive: bool) {
    let p = ui.pixels_per_point();
    let labels = ["Serveur d'inférence", "Serveurs MCP"];
    let actif = usize::from(etat.voir_mcp);
    let mut x = ligne.left();
    for (i, libelle) in labels.iter().enumerate() {
        let g = galley(ui, libelle, 12.0, if i == actif { super::TEXT } else { super::MUTED });
        let w = g.size().x + 32.0 * p;
        let zone = Rect::from_min_size(pos2(x, ligne.top()), egui::vec2(w, ligne.height()));
        if interactive && ui.interact(zone, Id::new(("reglages_onglet", i)), Sense::click()).clicked() {
            etat.voir_mcp = i == 1;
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
/// inerte par construction jusqu'à P5 (aucun code ne lit `searxng`).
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
    let r_pill = CornerRadius::same((sw_h * 0.5).round() as u8);
    if etat.searxng {
        ui.painter().rect_filled(zone, r_pill, super::ACCENT);
    } else {
        ui.painter().rect_filled(zone, r_pill, super::P2);
        ui.painter().rect_stroke(zone, r_pill, Stroke::new(1.5 * p, super::LINE), egui::StrokeKind::Middle);
    }
    let knob_r = sw_h * 0.5 - 4.5 * p;
    let knob_x = if etat.searxng { zone.right() - 4.5 * p - knob_r } else { zone.left() + 4.5 * p + knob_r };
    ui.painter().circle_filled(pos2(knob_x, cy), knob_r, if etat.searxng { super::TEXT } else { super::FAINT });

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

/// État vide honnête de l'onglet « Serveurs MCP » (borne epic : posé vide jusqu'à P5 — rien
/// d'inventé, rien de configurable dans cette slice).
fn peindre_corps_mcp_vide(ui: &egui::Ui, contenu: Rect) {
    let p = ui.pixels_per_point();
    let g_t = galley(ui, "Serveurs MCP — à venir", 13.0, super::TEXT);
    let g_l1 = galley(
        ui,
        "Les outils externes gategardés (stdio local, sélection d'outils par session) s'installeront ici,",
        11.0,
        super::MUTED,
    );
    let g_l2 = galley(ui, "à l'étape outils externes. Rien n'est encore configurable dans cette étape.", 11.0, super::MUTED);
    // Hauteurs d'abord, peinture ensuite (les galleys sont des Arc — peindre les move).
    let (h_t, h_1, h_2, w_t, w_1, w_2) = (g_t.size().y, g_l1.size().y, g_l2.size().y, g_t.size().x, g_l1.size().x, g_l2.size().x);
    let y = contenu.center().y - (h_t + h_1 + h_2) * 0.5 - 6.0 * p;
    let cx = contenu.center().x;
    ui.painter().galley(pos2(cx - w_t * 0.5, y), g_t, super::TEXT);
    ui.painter().galley(pos2(cx - w_1 * 0.5, y + h_t + 14.0 * p), g_l1, super::MUTED);
    ui.painter().galley(pos2(cx - w_2 * 0.5, y + h_t + h_1 + 20.0 * p), g_l2, super::MUTED);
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
}