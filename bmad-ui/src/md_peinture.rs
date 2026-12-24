//! E10-REQ-01/02 (epic surfaces P4) — peinture egui du [`crate::markdown::DocMd`], deux échelles
//! du même vocabulaire de blocs : **preview** (aperçu Documents + couche dédiée `Couche::Aperçu`,
//! corps 12 px) et **bulle** (assistant chat, corps 13 px). Tokens DESIGN.md exclusivement —
//! aucun token neuf : liens accent soulignés (fichiers, cliquables) ou accent SEUL (externes /
//! ancres, sans geste — contrat V2), code inline mono 11 fond `--bg`, pre mono 11 MUTED,
//! citation liseré gauche 2 px `--line`, hr 1 px `--line`, queue brute mono — idioome comp
//! `.queuebrute` (filet pointillé) dans la bulle.
//!
//! Architecture : [`planifier`] produit un [`PlanMd`] positionné RELATIVEMENT à son origine
//! (mesure d'abord — la bulle doit connaître sa hauteur AVANT de poser son fond), [`peindre`]
//! dessine le plan + porte les clics de liens et retourne la cible brute du lien cliqué.

use std::sync::Arc;

use egui::{pos2, Color32, CornerRadius, Galley, Id, Pos2, Rect, Sense, Stroke};

use crate::markdown::{self, BlocMd, DocMd, Sg};

/// Échelle de rendu — le contrat figé (« jamais au-dessus du nom de fichier » = 13 px en preview)
/// prime sur le CSS comp (h1 16 px — technologie de validation seulement).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Echelle {
    /// Aperçu Documents / couche dédiée : corps 12, h1 13 (graisse double-tracé), h2 12.5, h3 12 MUTED.
    Apercu,
    /// Bulle assistant : corps 13 inchangé (géométrie bulles E06), h1 13.5, h2 13, h3 12.5 MUTED.
    Bulle,
}

impl Echelle {
    fn corps(&self) -> f32 {
        match self {
            Self::Apercu => 12.0,
            Self::Bulle => 13.0,
        }
    }
    /// `(taille, double-tracé = graisse simulée, muted)` par niveau de titre.
    fn titre(&self, niveau: u8) -> (f32, bool, bool) {
        match (self, niveau) {
            (Self::Apercu, 1) => (13.0, true, false),
            (Self::Apercu, 2) => (12.5, true, false),
            (Self::Apercu, _) => (12.0, false, true),
            (Self::Bulle, 1) => (13.5, true, false),
            (Self::Bulle, 2) => (13.0, true, false),
            (Self::Bulle, _) => (12.5, false, true),
        }
    }
}

// --- Plan positionné (relatif à l'origine) ----------------------------------------------------------

/// Un élément peint du plan — coordonnées RELATIVES à l'origine, couleurs déjà teintées.
/// (interne au module : seul `peindre` les consume — le champ `PlanMd::elements` est public
/// pour la inspectivité, d'où la visibilité `pub(crate)` alignée sur elle.)
#[derive(Debug, Clone)]
pub(crate) enum Element {
    /// Galley posée à `(x, y)` — la galley porte déjà sections/couleurs/italique/soulignement/fond.
    Galley { x: f32, y: f32, g: Arc<Galley>, double: bool },
    /// Fond rectangulaire (bloc de code, liseré de citation, hr, filet pointillé de queue).
    Fond { rect: Rect, rayon: CornerRadius, couleur: Color32 },
}

/// Un lien cliquable du plan : rect RELATIF + cible brute du markdown.
#[derive(Debug, Clone)]
pub struct LienPlan {
    pub rect: Rect,
    pub cible: String,
}

/// Plan de rendu — hauteur de contenu + éléments + liens cliquables (coordonnées relatives).
#[derive(Debug)]
pub struct PlanMd {
    pub hauteur: f32,
    pub elements: Vec<Element>,
    pub liens: Vec<LienPlan>,
    /// Largeur de contenu réellement atteinte (pour dimensionner une bulle au texte).
    pub largeur_contenu: f32,
}

/// Teinte d'une couleur par l'alpha du fade (idiome des modules peints).
fn teinte(c: Color32, alpha: f32) -> Color32 {
    if alpha >= 1.0 {
        c
    } else {
        Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (c.a() as f32 * alpha).round() as u8)
    }
}

// --- Planification -----------------------------------------------------------------------------------

/// Planifie le rendu de `doc` (+ queue brute + caret optionnel) à `largeur`, sans rien peindre.
/// Le caret (accent pulsant du flux) est accroché au DERNIER bloc textuel — ou pend au bout de la
/// queue brute si le rendu est en retard (contrat E10-REQ-02).
pub fn planifier(
    ui: &egui::Ui,
    doc: &DocMd,
    queue_brute: &str,
    caret: Option<Color32>,
    largeur: f32,
    echelle: Echelle,
    alpha: f32,
) -> PlanMd {
    let p = ui.pixels_per_point();
    let corps = echelle.corps() * p;
    let couleur_texte = teinte(super::TEXT, alpha);
    let couleur_muted = teinte(super::MUTED, alpha);
    let ligne = teinte(super::LINE, alpha);
    let bg = super::BG_DARK;

    // Index du DERNIER bloc textuel (le caret s'y accroche) — Titre/Paragraphe/Liste/Citation.
    let dernier_textuel = doc
        .blocs
        .iter()
        .rposition(|b| matches!(b, BlocMd::Titre { .. } | BlocMd::Paragraphe(_) | BlocMd::Liste { .. } | BlocMd::Citation(_)));

    let mut elements: Vec<Element> = Vec::new();
    let mut liens: Vec<LienPlan> = Vec::new();
    let mut y = 0.0;
    let mut largeur_contenu = 0.0f32;

    for (idx_bloc, bloc) in doc.blocs.iter().enumerate() {
        // Le caret part dans la galley du dernier bloc textuel (section accent en bout).
        let caret_dedans = caret.filter(|_| dernier_textuel == Some(idx_bloc));

        match bloc {
            BlocMd::Titre { niveau, segments } => {
                let (taille, double, muted) = echelle.titre(*niveau);
                let (galley, liens_job) = job_inline(
                    ui,
                    segments,
                    taille * p,
                    11.0 * p,
                    if muted { couleur_muted.clone() } else { couleur_texte.clone() },
                    largeur,
                    alpha,
                    caret_dedans,
                );
                y += 6.0 * p;
                elements.push(Element::Galley { x: 0.0, y, g: galley.clone(), double });
                collecte_liens(&galley, &liens_job, 0.0, y, &mut liens);
                largeur_contenu = largeur_contenu.max(galley.size().x);
                y += galley.size().y + 4.0 * p;
            }
            BlocMd::Paragraphe(segments) => {
                let (galley, liens_job) = job_inline(ui, segments, corps, 11.0 * p, couleur_texte.clone(), largeur, alpha, caret_dedans);
                elements.push(Element::Galley { x: 0.0, y, g: galley.clone(), double: false });
                collecte_liens(&galley, &liens_job, 0.0, y, &mut liens);
                largeur_contenu = largeur_contenu.max(galley.size().x);
                y += galley.size().y + 8.0 * p;
            }
            BlocMd::Liste { items, .. } => {
                let indent = 16.0 * p;
                let dernier_item = items.len().saturating_sub(1);
                for (i_item, (marqueur, segments)) in items.iter().enumerate() {
                    let caret_item = caret_dedans.filter(|_| i_item == dernier_item);
                    // Puce / numéro en MUTED ; texte enveloppé à droite, ancré APRÈS la largeur
                    // RÉELLE du marqueur : un marqueur à ≥ 2 chiffres dépasse l'indent fixe et son
                    // point/espace étaient recouverts par le texte (« 24Environnements » — bug
                    // signalé par Gilles, revue visuelle 2026-12-24).
                    let g_marqueur = ui.ctx().fonts(|f| {
                        f.layout_no_wrap(
                            format!("{marqueur} "),
                            egui::FontId::new(corps, egui::FontFamily::Proportional),
                            couleur_muted.clone(),
                        )
                    });
                    let x_texte = indent.max(g_marqueur.size().x + 2.0 * p);
                    let (galley, liens_job) = job_inline(
                        ui,
                        segments,
                        corps,
                        11.0 * p,
                        couleur_texte.clone(),
                        (largeur - x_texte).max(corps),
                        alpha,
                        caret_item,
                    );
                    elements.push(Element::Galley { x: 0.0, y, g: g_marqueur, double: false });
                    elements.push(Element::Galley { x: x_texte, y, g: galley.clone(), double: false });
                    collecte_liens(&galley, &liens_job, x_texte, y, &mut liens);
                    largeur_contenu = largeur_contenu.max(x_texte + galley.size().x);
                    y += galley.size().y + 3.0 * p;
                }
                y += 5.0 * p;
            }
            BlocMd::Citation(lignes) => {
                let liseré = 2.0 * p;
                let x_texte = 10.0 * p;
                let hauteur_avant = y;
                let derniere_ligne = lignes.len().saturating_sub(1);
                for (i_ligne, ligne_src) in lignes.iter().enumerate() {
                    let caret_ligne = caret_dedans.filter(|_| i_ligne == derniere_ligne);
                    let (galley, liens_job) = job_inline(
                        ui,
                        ligne_src,
                        corps,
                        11.0 * p,
                        couleur_muted.clone(),
                        (largeur - x_texte).max(corps),
                        alpha,
                        caret_ligne,
                    );
                    elements.push(Element::Galley { x: x_texte, y, g: galley.clone(), double: false });
                    collecte_liens(&galley, &liens_job, x_texte, y, &mut liens);
                    largeur_contenu = largeur_contenu.max(x_texte + galley.size().x);
                    y += galley.size().y + 2.0 * p;
                }
                // Liseré gauche 2 px --line (contrat comp surfaces-p4).
                elements.push(Element::Fond {
                    rect: Rect::from_min_size(pos2(0.0, hauteur_avant), egui::vec2(liseré, (y - hauteur_avant - 2.0 * p).max(liseré))),
                    rayon: CornerRadius::ZERO,
                    couleur: ligne.clone(),
                });
                y += 6.0 * p;
            }
            BlocMd::LigneHorizontale => {
                y += 4.0 * p;
                elements.push(Element::Fond {
                    rect: Rect::from_min_size(pos2(0.0, y), egui::vec2(largeur, p)),
                    rayon: CornerRadius::ZERO,
                    couleur: ligne.clone(),
                });
                y += 5.0 * p + p;
            }
            BlocMd::CodeBloc { code } => {
                let pad = 9.0 * p;
                let rayon = CornerRadius::same((8.0 * p).round() as u8); // rounded.sm.
                let g = ui.ctx().fonts(|f| {
                    f.layout(
                        code.clone(),
                        egui::FontId::new(11.0 * p, egui::FontFamily::Monospace),
                        teinte(super::MUTED, alpha),
                        (largeur - 2.0 * pad).max(corps),
                    )
                });
                let hauteur = g.size().y + 2.0 * pad;
                elements.push(Element::Fond {
                    rect: Rect::from_min_size(pos2(0.0, y), egui::vec2(largeur, hauteur)),
                    rayon,
                    couleur: teinte(bg, alpha),
                });
                elements.push(Element::Galley { x: pad, y: y + pad, g, double: false });
                largeur_contenu = largeur_contenu.max(largeur);
                y += hauteur + 8.0 * p;
            }
            BlocMd::Table { lignes, brutes } => {
                // Colonnes simples SI la largeur le permet, sinon texte brut TEL QUE LU —
                // jamais de tableau cassé au milieu d'une phrase (contrat E10-REQ-01).
                let n_colonnes = lignes.iter().map(|r| r.len()).max().unwrap_or(0);
                let pad_cell = 10.0 * p;
                let mut largeurs = vec![0.0f32; n_colonnes];
                let mut rendue_en_colonnes = false;
                if n_colonnes > 0 {
                    for row in lignes {
                        for (c, cell) in row.iter().enumerate() {
                            let texte: String = cell.iter().map(|s| s.texte.as_str()).collect();
                            let g = ui.ctx().fonts(|f| {
                                f.layout_no_wrap(
                                    texte,
                                    egui::FontId::new(corps, egui::FontFamily::Proportional),
                                    couleur_texte.clone(),
                                )
                            });
                            largeurs[c] = largeurs[c].max(g.size().x);
                        }
                    }
                    let total: f32 = largeurs.iter().sum::<f32>() + pad_cell * n_colonnes as f32;
                    rendue_en_colonnes = total <= largeur;
                    if rendue_en_colonnes {
                        for row in lignes {
                            let mut x = 0.0;
                            let mut hauteur_row = 0.0f32;
                            for (c, cell) in row.iter().enumerate() {
                                let g = ui.ctx().fonts(|f| {
                                    f.layout(
                                        cell.iter().map(|s| s.texte.as_str()).collect::<String>(),
                                        egui::FontId::new(corps, egui::FontFamily::Proportional),
                                        couleur_texte.clone(),
                                        largeurs[c].max(corps),
                                    )
                                });
                                let hauteur_galley = g.size().y;
                                elements.push(Element::Galley { x, y, g, double: false });
                                hauteur_row = hauteur_row.max(hauteur_galley);
                                x += largeurs[c] + pad_cell;
                            }
                            y += hauteur_row + 3.0 * p;
                        }
                        y += 5.0 * p;
                    }
                }
                if !rendue_en_colonnes {
                    // Repli : texte brut tel que lu (mono, ligne par ligne).
                    for brute in brutes {
                        let g = ui.ctx().fonts(|f| {
                            f.layout_no_wrap(
                                brute.clone(),
                                egui::FontId::new(11.0 * p, egui::FontFamily::Monospace),
                                couleur_texte.clone(),
                            )
                        });
                        let taille = g.size();
                        elements.push(Element::Galley { x: 0.0, y, g, double: false });
                        largeur_contenu = largeur_contenu.max(taille.x);
                        y += taille.y + 1.0 * p;
                    }
                    y += 5.0 * p;
                }
            }
        }
    }

    // Caret pendard : dernier bloc non textuel (code/table/hr) ou document vide — galley seule.
    if caret.is_some() && dernier_textuel.is_none() {
        let g = ui.ctx().fonts(|f| {
            f.layout_no_wrap("▍".to_owned(), egui::FontId::new(corps, egui::FontFamily::Proportional), caret.unwrap())
        });
        let taille = g.size().y;
        elements.push(Element::Galley { x: 0.0, y, g, double: false });
        y += taille;
    }

    // Queue brute : mono telle que lue (aperçu) ou idioome `.queuebrute` (bulle — filet pointillé).
    if !queue_brute.is_empty() {
        y += 4.0 * p;
        if echelle == Echelle::Bulle {
            // Filet pointillé au-dessus de la queue (idioome comp `.queuebrute`).
            let mut x = 0.0;
            while x < largeur {
                elements.push(Element::Fond {
                    rect: Rect::from_min_size(pos2(x, y), egui::vec2((3.0 * p).min(largeur - x), p)),
                    rayon: CornerRadius::ZERO,
                    couleur: ligne.clone(),
                });
                x += 6.0 * p;
            }
            y += 5.0 * p;
        }
        for ligne in queue_brute.lines() {
            let couleur_queue = if echelle == Echelle::Bulle { couleur_muted.clone() } else { couleur_texte.clone() };
            let g = ui.ctx().fonts(|f| {
                f.layout(
                    ligne.to_owned(),
                    egui::FontId::new(11.0 * p, egui::FontFamily::Monospace),
                    couleur_queue,
                    largeur.max(corps),
                )
            });
            elements.push(Element::Galley { x: 0.0, y, g: g.clone(), double: false });
            largeur_contenu = largeur_contenu.max(g.size().x);
            y += g.size().y + 1.0 * p;
        }
    }

    PlanMd { hauteur: y, elements, liens, largeur_contenu }
}

/// Job LayoutJob d'un contenu inline : texte concaténé + sections (graisse simulée par
/// `extra_letter_spacing`, italique natif, code mono + fond `--bg`, liens accent — soulignés si
/// cliquables). `caret` (Option) ajoute une section « ▍ » accent en bout — le caret du flux.
/// Retourne la galley + les sections de LIENS DE FICHIER (index, cible) pour les rects de hit.
fn job_inline(
    ui: &egui::Ui,
    segments: &[Sg],
    taille: f32,
    taille_mono: f32,
    couleur: Color32,
    largeur: f32,
    alpha: f32,
    caret: Option<Color32>,
) -> (Arc<Galley>, Vec<(usize, String)>) {
    let accent = teinte(super::ACCENT, alpha);
    let bg_code = teinte(super::BG_DARK, alpha);
    let mut texte = String::new();
    let mut sections: Vec<egui::text::LayoutSection> = Vec::new();
    let mut liens: Vec<(usize, String)> = Vec::new();

    for sg in segments {
        if sg.texte.is_empty() {
            continue;
        }
        let debut = texte.len();
        texte.push_str(&sg.texte);
        let fin = texte.len();
        let mut format = egui::text::TextFormat {
            font_id: egui::FontId::new(
                if sg.mono { taille_mono } else { taille },
                if sg.mono { egui::FontFamily::Monospace } else { egui::FontFamily::Proportional },
            ),
            color: couleur.clone(),
            ..Default::default()
        };
        if sg.gras {
            // Graisse simulée : espacement supplemental (egui n'a pas de variante bold dans les
            // fontes par défaut — le double-tracé global ne vaut que pour les titres).
            format.extra_letter_spacing = 0.35;
        }
        if sg.italique {
            format.italics = true;
        }
        if sg.mono {
            format.background = bg_code; // code inline : fond --bg (contrat DESIGN.md).
        }
        if let Some(cible) = &sg.lien {
            format.color = accent;
            if markdown::est_lien_fichier(cible) {
                // Lien de fichier : accent SOULIGNÉ + hit (clic résolu par l'appelant).
                format.underline = Stroke::new(1.0f32, accent);
                liens.push((sections.len(), cible.clone()));
            }
            // Externe / ancre : accent SEUL, sans soulignement ni clic (contrat V2).
        }
        sections.push(egui::text::LayoutSection { leading_space: 0.0, byte_range: debut..fin, format });
    }

    if let Some(couleur_caret) = caret {
        let debut = texte.len();
        texte.push('▍');
        sections.push(egui::text::LayoutSection {
            leading_space: 0.0,
            byte_range: debut..texte.len(),
            format: egui::text::TextFormat {
                font_id: egui::FontId::new(taille, egui::FontFamily::Proportional),
                color: couleur_caret,
                ..Default::default()
            },
        });
    }

    if sections.is_empty() {
        sections.push(egui::text::LayoutSection {
            leading_space: 0.0,
            byte_range: 0..0,
            format: egui::text::TextFormat {
                font_id: egui::FontId::new(taille, egui::FontFamily::Proportional),
                color: couleur,
                ..Default::default()
            },
        });
    }

    let job = egui::text::LayoutJob {
        text: texte,
        sections,
        wrap: egui::text::TextWrapping::wrap_at_width(largeur),
        ..Default::default()
    };
    let galley = ui.ctx().fonts(|f| f.layout_job(job));
    (galley, liens)
}

/// Rects de hit par ligne et par section de lien — coordonnées RELATIVES au plan (`x`/`y` sont
/// la position de la galley dans le plan).
fn collecte_liens(galley: &Galley, sections_liens: &[(usize, String)], x: f32, y: f32, sortie: &mut Vec<LienPlan>) {
    for (idx_section, cible) in sections_liens {
        // Un rect PAR ROW — jamais l'union inter-rows : l'espace entre deux lignes d'un lien
        // enveloppé ne doit pas être cliquable (BH-13).
        for row in &galley.rows {
            let mut rect_ligne: Option<Rect> = None;
            for g in row.glyphs.iter().filter(|g| g.section_index as usize == *idx_section) {
                let rect = g.logical_rect().translate(egui::vec2(x, y));
                rect_ligne = Some(rect_ligne.map_or(rect, |r: Rect| r.union(rect)));
            }
            if let Some(rect) = rect_ligne {
                sortie.push(LienPlan { rect: rect.expand(2.0), cible: cible.clone() });
            }
        }
    }
}

// --- Peinture + clics --------------------------------------------------------------------------------

/// Peint le plan à `origine` et porte les clics des liens cliquables. Retourne la cible BRUTE du
/// lien cliqué ce frame + son rect peint (résolue par l'appelant — [`markdown::resoudre_lien`]).
pub fn peindre(
    plan: &PlanMd,
    ui: &egui::Ui,
    peintre: &mut egui::Painter,
    origine: Pos2,
    interactive: bool,
    id_base: Id,
) -> Option<(String, Rect)> {
    for element in &plan.elements {
        match element {
            Element::Fond { rect, rayon, couleur } => {
                peintre.rect_filled(rect.translate(origine.to_vec2()), *rayon, *couleur);
            }
            Element::Galley { x, y, g, double } => {
                let pos = origine + egui::vec2(*x, *y);
                peintre.galley(pos, g.clone(), Color32::TRANSPARENT);
                if *double {
                    // Graisse simulée par double tracé (idiome reglages/chat — +0.5 pt).
                    peintre.galley(pos + egui::vec2(0.5, 0.0), g.clone(), Color32::TRANSPARENT);
                }
            }
        }
    }

    if !interactive || plan.liens.is_empty() {
        return None;
    }
    let mut clic: Option<(String, Rect)> = None;
    for (k, lien) in plan.liens.iter().enumerate() {
        let rect = lien.rect.translate(origine.to_vec2());
        let reponse = ui.interact(rect, id_base.with(k), Sense::click() | Sense::hover());
        if reponse.clicked() {
            clic = Some((lien.cible.clone(), rect));
        }
    }
    clic
}

// --- Tests headless (planification + clics — la géométrie est MESURÉE, pas recopiée) ----------------

#[cfg(test)]
mod tests {
    use super::*;

    fn doc(texte: &str) -> DocMd {
        markdown::parse(texte)
    }

    /// Liste à ≥ 2 chiffres : le texte de chaque item s'ancre APRÈS la largeur réelle du
    /// marqueur (jamais de recouvrement « 24Texte » — bug revue visuelle 2026-12-24).
    #[test]
    fn liste_multigitre_texte_ancre_apres_le_marqueur() {
        let ctx = egui::Context::default();
        let d = doc("24. alpha\n25. bêta\n");
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let plan = planifier(ui, &d, "", None, 500.0, Echelle::Bulle, 1.0);
                let mut paires = 0;
                for w in plan.elements.windows(2) {
                    if let (Element::Galley { g: m, .. }, Element::Galley { x: xt, .. }) = (&w[0], &w[1]) {
                        if m.job.text.ends_with(". ") {
                            assert!(
                                *xt >= m.size().x,
                                "texte ancré avant la fin du marqueur {:?}",
                                m.job.text
                            );
                            paires += 1;
                        }
                    }
                }
                assert!(paires >= 2, "deux marqueurs à 2 chiffres contrôlés");
            });
        });
    }

    /// Harnais headless : planifie + peint dans un CentralPanel, clics routés par les rects
    /// MESURÉS du plan (une seule source de vérité — aucune formule recopiée).
    #[test]
    fn clic_de_lien_de_fichier_remonte_sa_cible() {
        let ctx = egui::Context::default();
        let screen = Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(800.0, 600.0));
        let d = doc("# Titre\n\nvoici [la doc](docs/x.md) et [le site](https://exemple.fr)\n");

        let origine = pos2(40.0, 40.0);
        let largeur = 500.0;
        let clic: std::cell::RefCell<Option<String>> = std::cell::RefCell::new(None);
        let rect_lien: std::cell::RefCell<Option<Rect>> = std::cell::RefCell::new(None);

        let run = |ctx: &egui::Context, events: Vec<egui::Event>| {
            let _ = ctx.run(
                egui::RawInput { screen_rect: Some(screen), events, ..Default::default() },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        ui.allocate_rect(screen.shrink2(egui::vec2(1.0, 1.0)), Sense::empty());
                        let plan = planifier(ui, &d, "", None, largeur, Echelle::Apercu, 1.0);
                        if let Some(l) = plan.liens.first() {
                            *rect_lien.borrow_mut() = Some(l.rect.translate(origine.to_vec2()));
                        }
                        if let Some((c, _rect)) = peindre(&plan, ui, &mut ui.painter().clone(), origine, true, Id::new("test_liens")) {
                            *clic.borrow_mut() = Some(c);
                        }
                    });
                },
            );
        };

        run(&ctx, vec![]); // chauffe (rects posés).
        assert!(rect_lien.borrow().is_some(), "le plan porte un lien cliquable");
        let rect = rect_lien.borrow().unwrap();
        run(&ctx, vec![
            egui::Event::PointerButton { pos: rect.center(), button: egui::PointerButton::Primary, pressed: true, modifiers: egui::Modifiers::default() },
            egui::Event::PointerButton { pos: rect.center(), button: egui::PointerButton::Primary, pressed: false, modifiers: egui::Modifiers::default() },
        ]);
        assert_eq!(clic.borrow().as_deref(), Some("docs/x.md"), "clic sur le lien de fichier → sa cible BRUTE");
    }

    #[test]
    fn externe_sans_gesture_et_queue_sans_marqueurs() {
        let ctx = egui::Context::default();
        let screen = Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(800.0, 600.0));
        let d = doc("# Titre\n\nvoici [la doc](docs/x.md) et [le site](https://exemple.fr)\n");
        let _ = ctx.run(
            egui::RawInput { screen_rect: Some(screen), ..Default::default() },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let plan = planifier(ui, &d, "", None, 500.0, Echelle::Apercu, 1.0);
                    assert_eq!(plan.liens.len(), 1, "seul le lien de fichier est cliquable (externe sans geste — contrat V2)");
                    assert!(plan.hauteur > 0.0, "hauteur mesurée");
                });
            },
        );

        // Queue brute (fence ouverte) : aucun marqueur parasite dans les galleys du plan.
        let d2 = doc("paragraphe **rendu**\n\n```\nfence ouverte");
        assert!(!d2.brut_queue.is_empty(), "la fence ouverte part en queue brute");
        let _ = ctx.run(
            egui::RawInput { screen_rect: Some(screen), ..Default::default() },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let plan = planifier(ui, &d2, &d2.brut_queue, None, 500.0, Echelle::Bulle, 1.0);
                    for element in &plan.elements {
                        if let Element::Galley { g, .. } = element {
                            // La queue EST brute (marqueurs tolérés dedans) ; le RENDU ne l'est pas.
                            if g.job.text.contains("fence") {
                                continue;
                            }
                            assert!(!g.job.text.contains("**"), "marqueur parasite rendu : {:?}", g.job.text);
                        }
                    }
                });
            },
        );
    }

    /// E10-REQ-01 « TABLE » — une table qui dépasse la largeur du panneau ne devient JAMAIS un
    /// tableau cassé : le repli rejoue les lignes SOURCES telles que lues (délimiteur compris —
    /// seule trace du brut). Une table qui tient reste en colonnes simples (le délimiteur est
    /// consommé au parse, il ne se peint pas).
    #[test]
    fn table_trop_large_rejoue_le_brut_table_tenant_en_colonnes() {
        let ctx = egui::Context::default();
        let screen = Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(800.0, 600.0));
        let d = doc("| colonne très longue | autre |\n|---|---|\n| valeur | 2 |");

        let textes_du_plan = |plan: &PlanMd| -> String {
            plan.elements
                .iter()
                .map(|e| match e {
                    Element::Galley { g, .. } => g.job.text.clone(),
                    Element::Fond { .. } => String::new(),
                })
                .collect()
        };

        // Table TENANTE → colonnes simples : le délimiteur n'est pas peint.
        let _ = ctx.run(
            egui::RawInput { screen_rect: Some(screen), ..Default::default() },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let plan = planifier(ui, &d, "", None, 500.0, Echelle::Apercu, 1.0);
                    let texte = textes_du_plan(&plan);
                    assert!(texte.contains("colonne très longue"), "cellules peintes en colonnes");
                    assert!(!texte.contains("|---"), "colonnes : pas de délimiteur peint");
                });
            },
        );

        // Table TROP LARGE (largeur minuscule) → brut tel que lu : le délimiteur réapparaît,
        // aucun tableau cassé.
        let _ = ctx.run(
            egui::RawInput { screen_rect: Some(screen), ..Default::default() },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let plan = planifier(ui, &d, "", None, 30.0, Echelle::Apercu, 1.0);
                    let texte = textes_du_plan(&plan);
                    assert!(texte.contains("|---"), "brut tel que lu : délimiteur rejoué");
                    assert!(texte.contains("valeur"), "lignes sources rejouées");
                });
            },
        );
    }
}
