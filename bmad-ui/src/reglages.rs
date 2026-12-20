//! E05-REQ-01/02/06/07 (slice S1 réglages) — fenêtre flottante Réglages : contenant de la
//! configuration d'inférence au contrat Sally FIGÉ, zéro réseau dans ce slice. La sémantique
//! (défauts figés, parser/sérialiseur de persistance) vit ici, testée ; la peinture du panneau
//! suit l'idiome « état pur + `peindre_panneau` » déjà validé (tickets_view / documents_view).
//!
//! Contrat figé (`sally-brief-connexion-inference.md` + EXPERIENCE.md v2) : URL
//! `http://localhost:1234/v1` pré-remplie, clé API optionnelle vide, timeout 30 s ; bandeau bas
//! « Recherche web des agents » éteint par défaut et structurellement inerte jusqu'à P5.
//! Config app JAMAIS sous `_bmad/` (solution design §Configuration) — fichier documenté
//! `$XDG_CONFIG_HOME/bma-studio/config.toml` (décision Gilles 2026-12-20, option A ; trousseau
//! OS reporté à S2/moteur — note de ticket pour mémoire). Le ping `GET /v1/models` et ses trois
//! états sont la story S2 : rien de réseau ici.

use std::path::{Path, PathBuf};

use egui::{pos2, Color32, CornerRadius, Id, Rect, Sense, Stroke};

/// Défauts FIGÉS du contrat — sally-brief + EXPERIENCE.md v2 (ne pas rouvrir).
pub const URL_DEFAUT: &str = "http://localhost:1234/v1";
pub const TIMEOUT_DEFAUT_S: u64 = 30;

/// État mémoire de la fenêtre Réglages. `voir_mcp` est l'onglet affiché (state UI transitoire —
/// jamais sérialisé) ; les quatre champs restants sont la config app persistée (E05-REQ-07).
pub struct EtatReglages {
    pub url: String,
    pub cle: String,
    pub timeout_s: u64,
    /// E05-REQ-06 — bandeau « Recherche web des agents » : éteint par défaut, AUCUN consommateur
    /// avant P5. Le basculer ne peut rien casser : l'inertie est structurelle (rien ne lit ce flag).
    pub searxng: bool,
    pub voir_mcp: bool,
}

impl Default for EtatReglages {
    fn default() -> Self {
        Self {
            url: URL_DEFAUT.to_owned(),
            cle: String::new(),
            timeout_s: TIMEOUT_DEFAUT_S,
            searxng: false,
            voir_mcp: false,
        }
    }
}

impl EtatReglages {
    /// Les champs persistés sont-ils exactement aux défauts figés du contrat ? (test uniquement)
    #[cfg(test)]
    pub fn est_defaut(&self) -> bool {
        self.url == URL_DEFAUT && self.cle.is_empty() && self.timeout_s == TIMEOUT_DEFAUT_S && !self.searxng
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
         searxng = {}\n",
        etat.url,
        etat.cle,
        etat.timeout_s,
        if etat.searxng { 1 } else { 0 },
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

// --- Peinture du panneau flottant (E05-REQ-01) -----------------------------------------------------

fn galley(ui: &egui::Ui, texte: &str, taille: f32, couleur: Color32) -> std::sync::Arc<egui::Galley> {
    ui.ctx()
        .fonts(|f| f.layout_no_wrap(texte.to_owned(), egui::FontId::new(taille, egui::FontFamily::Proportional), couleur))
}

/// Peint la fenêtre flottante Réglages dans la carte de couche (même frame radius 14 que
/// Sprint/Documents/Sessions — idiome carte E03). SEULE la couche du dessus est interactive :
/// les couches dessous restent peintes mais inertes (`interactive = false`).
pub fn peindre_panneau(ui: &mut egui::Ui, rect: Rect, etat: &mut EtatReglages, interactive: bool) {
    let p = ui.pixels_per_point();

    // Frame identique aux panneaux à contenu réel (idiomes S1/E03/E04).
    let r = CornerRadius::same((14.0 * p).round() as u8);
    ui.painter().rect_filled(rect, r, super::PANEL);
    ui.painter().rect_stroke(rect, r, Stroke::new(p, super::LINE), egui::StrokeKind::Middle);

    let pad = 20.0 * p;
    let entree_h = 46.0 * p; // même rangée pastille + titre que Sprint/Documents/Sessions.
    let cy_entree = rect.top() + entree_h * 0.5;
    ui.painter().circle_filled(pos2(rect.left() + pad, cy_entree), 6.0 * p, super::ACCENT);
    let g_titre = galley(ui, "Réglages", 14.0, super::TEXT);
    ui.painter().galley(
        pos2(rect.left() + pad + 16.0 * p, cy_entree - g_titre.size().y * 0.5),
        g_titre,
        super::TEXT,
    );
    ui.painter().line_segment(
        [pos2(rect.left(), rect.top() + entree_h), pos2(rect.right(), rect.top() + entree_h)],
        Stroke::new(p, super::LINE),
    );

    // Pied d'aide Échap — même idiome que les autres cartes de la pile.
    let g_aide = galley(ui, "Échap referme · clic hors panneau", 10.5, super::FAINT);
    ui.painter().galley(
        pos2(rect.right() - pad - g_aide.size().x, rect.bottom() - 14.0 * p - g_aide.size().y),
        g_aide,
        super::FAINT,
    );

    // Bandeau bas « Recherche web des agents » (E05-REQ-06) : présent dès que la fenêtre est
    // affichée, switch éteint par défaut — et inerte par construction jusqu'à P5 (aucun code ne
    // lit `searxng` ; le basculer n'a donc AUCUN effet observable ailleurs dans l'app).
    let bandeau_h = 52.0 * p;
    let y_bandeau = rect.bottom() - 34.0 * p - bandeau_h;
    ui.painter().line_segment(
        [pos2(rect.left() + pad, y_bandeau), pos2(rect.right() - pad, y_bandeau)],
        Stroke::new(p, super::LINE),
    );
    peindre_bandeau_searxng(ui, rect.left() + pad, y_bandeau, rect.right() - pad, bandeau_h, etat, interactive, p);

    // Onglets EXPERIENCE.md v2 (« Serveur d'inférence · Serveurs MCP ») — le second est posé vide
    // jusqu'à P5 (borne epic) : état vide honnête, rien d'inventé.
    let ligne_onglets = Rect::from_min_size(
        pos2(rect.left() + pad, rect.top() + entree_h + 8.0 * p),
        egui::vec2(rect.width() - 2.0 * pad, 30.0 * p),
    );
    peindre_onglets(ui, ligne_onglets, etat, interactive);

    // Corps entre onglets et bandeau.
    let contenu = Rect::from_min_max(
        pos2(rect.left() + pad, ligne_onglets.bottom() + 12.0 * p),
        pos2(rect.right() - pad, y_bandeau - 10.0 * p),
    );
    if etat.voir_mcp {
        peindre_corps_mcp_vide(ui, contenu);
    } else {
        peindre_champs_serveur(ui, contenu, etat, interactive);
    }
}


/// Onglets de la fenêtre : pastille active = soulignement accent 2 px (idiome indicateur actif
/// du rail). Clic → change d'onglet (state UI transitoire `voir_mcp`, jamais persisté).
fn peindre_onglets(ui: &egui::Ui, ligne: Rect, etat: &mut EtatReglages, interactive: bool) {
    let p = ui.pixels_per_point();
    let labels = ["Serveur d'inférence", "Serveurs MCP"];
    let actif = usize::from(etat.voir_mcp);
    let mut x = ligne.left();
    for (i, libelle) in labels.iter().enumerate() {
        let couleur = if i == actif { super::TEXT } else { super::FAINT };
        let g = galley(ui, libelle, 12.5, couleur);
        let w = g.size().x + 24.0 * p;
        let zone = Rect::from_min_size(pos2(x, ligne.top()), egui::vec2(w, ligne.height()));
        if interactive && ui.interact(zone, Id::new(("reglages_onglet", i)), Sense::click()).clicked() {
            etat.voir_mcp = i == 1;
        }
        ui.painter().galley(pos2(x + 12.0 * p, zone.center().y - g.size().y * 0.5), g, couleur);
        if i == actif {
            ui.painter().line_segment(
                [pos2(x + 12.0 * p, ligne.bottom()), pos2(x + w - 12.0 * p, ligne.bottom())],
                Stroke::new(2.0 * p, super::ACCENT),
            );
        }
        x += w;
    }
}

/// Champs de l'onglet « Serveur d'inférence » au contrat figé (E05-REQ-02) : URL pré-remplie,
/// clé optionnelle masquée, timeout en secondes. Pas de bouton tester ici — c'est la story S2.
fn peindre_champs_serveur(ui: &mut egui::Ui, contenu: Rect, etat: &mut EtatReglages, interactive: bool) {
    // Sous-UI bornée au corps du panneau (idiome egui pour les widgets de saisie).
    ui.allocate_new_ui(egui::UiBuilder::new().max_rect(contenu), |enfant| {
        if !interactive {
            enfant.disable(); // couche dessous de pile : peinte mais inertes.
        }
        enfant.add_space(2.0);
        champ_texte(enfant, "URL du serveur d'inférence", URL_DEFAUT, &mut etat.url, false);
        champ_texte(enfant, "Clé API (optionnelle)", "aucune clé nécessaire en local", &mut etat.cle, true);
        // Timeout : contrôle toujours valide (bornes 1..=3600 s) — 30 s pré-remplies au contrat.
        let g_to = galley(enfant, "Timeout", 11.5, super::MUTED);
        enfant.painter().galley(enfant.cursor().min, g_to, super::MUTED);
        enfant.add_space(4.0);
        enfant.add_sized(
            egui::vec2(enfant.available_width(), 30.0),
            egui::DragValue::new(&mut etat.timeout_s).range(1..=3600).suffix(" s"),
        );
        enfant.add_space(10.0);
        // Honnêteté (esprit INV-2) : dire ce qui MANQUE plutôt que peindre un bouton mort.
        let g_note = galley(
            enfant,
            "Le test de connexion et la liste des modèles viennent à l'étape suivante.",
            10.5,
            super::FAINT,
        );
        enfant.painter().galley(enfant.cursor().min, g_note, super::FAINT);
    });
}

/// Champ texte étiqueté : galley MUTED au-dessus, saisie pleine largeur dessous.
fn champ_texte(ui: &mut egui::Ui, etiquette: &str, indice: &str, texte: &mut String, secret: bool) {
    let g = galley(ui, etiquette, 11.5, super::MUTED);
    ui.painter().galley(ui.cursor().min, g, super::MUTED);
    ui.add_space(4.0);
    let mut edit = egui::TextEdit::singleline(texte).hint_text(indice.to_owned()).desired_width(f32::INFINITY);
    if secret {
        edit = edit.password(true);
    }
    ui.add_sized(egui::vec2(ui.available_width(), 32.0), edit);
    ui.add_space(10.0);
}

/// Bandeau bas « Recherche web des agents » (E05-REQ-06) : label + note d'inertie + switch simple
/// (pilule + poignée, idiome comp). Le clic ne fait que basculer le flag — aucun consommateur.
fn peindre_bandeau_searxng(
    ui: &egui::Ui,
    x0: f32,
    y: f32,
    x1: f32,
    h: f32,
    etat: &mut EtatReglages,
    interactive: bool,
    p: f32,
) {
    let cy = y + h * 0.5;
    let g_t = galley(ui, "Recherche web des agents", 12.5, super::TEXT);
    ui.painter().galley(pos2(x0, cy - g_t.size().y * 0.5 - 8.0 * p), g_t, super::TEXT);
    let g_s = galley(ui, "Moteur SearXNG sans clé — inerte jusqu'à l'étape outils externes.", 10.5, super::FAINT);
    ui.painter().galley(pos2(x0, cy + 3.0 * p), g_s, super::FAINT);

    let sw_w = 34.0 * p;
    let sw_h = 18.0 * p;
    let zone = Rect::from_min_size(pos2(x1 - sw_w, cy - sw_h * 0.5), egui::vec2(sw_w, sw_h));
    if interactive && ui.interact(zone, Id::new("reglages_switch_searxng"), Sense::click()).clicked() {
        etat.searxng = !etat.searxng; // inerte par construction : rien ne lit ce flag avant P5.
    }
    let r = CornerRadius::same((sw_h * 0.5).round() as u8);
    ui.painter().rect_filled(zone, r, if etat.searxng { super::ACCENT } else { super::LINE });
    let knob_x = if etat.searxng { zone.right() - sw_h * 0.5 } else { zone.left() + sw_h * 0.5 };
    ui.painter().circle_filled(pos2(knob_x, cy), sw_h * 0.5 - 3.0 * p, super::TEXT);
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
        let relu = parser(&serialiser(&e));
        assert_eq!(relu.url, e.url);
        assert_eq!(relu.cle, e.cle);
        assert_eq!(relu.timeout_s, e.timeout_s);
        assert_eq!(relu.searxng, e.searxng);
        assert!(!relu.est_defaut());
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
        }
        // Fichier partiel VALIDE : le champ connu est pris, les autres retombent sur les défauts.
        let e = parser("timeout_s = 90\n");
        assert_eq!(e.timeout_s, 90);
        assert_eq!(e.url, URL_DEFAUT);
        // timeout_s = 0 est refusé (le contrat exige un timeout positif).
        let e = parser("timeout_s = 0\n");
        assert_eq!(e.timeout_s, TIMEOUT_DEFAUT_S);
    }

    /// E05-REQ-06 / state UI — `voir_mcp` (onglet affiché) n'est JAMAIS persisté : la config ne
    /// contient que les champs du contrat.
    #[test]
    fn voir_mcp_non_serialise() {
        let mut e = EtatReglages::default();
        e.voir_mcp = true;
        let brut = serialiser(&e);
        assert!(!brut.contains("voir_mcp"));
        assert!(!parser(&brut).voir_mcp);
    }

    /// E05-REQ-07 — chemin de la config : base XDG sinon `~/.config`, sous `bma-studio/`.
    /// Jamais sous le repo ni `_bmad/` par construction (aucune référence au cwd dans le module).
    #[test]
    fn chemin_config_hors_repo() {
        assert_eq!(chemin_sous(Path::new("/tmp/xdg-test")), PathBuf::from("/tmp/xdg-test/bma-studio/config.toml"));
    }
}