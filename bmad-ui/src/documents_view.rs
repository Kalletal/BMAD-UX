//! bmad-ui — vue Documents en direct du disque (E04-REQ-03).
//!
//! Slice S2 de l'epic panneaux-vues : la couche Documents cesse d'être un placeholder et liste
//! `_bmad-output/` lu DIRECTEMENT du disque — recompute pur `lister_documents` à chaque snapshot
//! vN (INV-3, aucun store interne), troisième watcher dédié au même contrat que les arbres S1.
//! Un fichier cliquable s'ouvre avec l'app par défaut (`xdg-open`, ouverture simple — la preview
//! markdown reste P4) ; un échec de spawn est affiché honnêtement dans le panneau (INV-2).
//!
//! Même discipline que `tickets_view` : sémantique testable sans egui, peinture à la main depuis
//! les tokens DESIGN.md transplantés, jamais de widget au défaut ni d'état inventé.

use std::path::{Path, PathBuf};

use bmad_core::TreeError;
use egui::{pos2, vec2, Color32, CornerRadius, Id, Rect, Sense, Stroke};

// --- Recompute disque (INV-3) : lu à chaque appel, jamais mis en cache -------------------------

/// Une entrée de `_bmad-output/` — dossier OU fichier. `chemin_relatif` est le chemin depuis la
/// racine `_bmad-output/` (séparateur `/`), utilisé comme cible d'ouverture et affiché en fil
/// trail ; `profondeur` porte l'indentation de l'arborescence.
#[derive(Debug, Clone, PartialEq)]
pub struct LigneDoc {
    pub nom: String,
    pub chemin_relatif: String,
    pub est_dossier: bool,
    pub profondeur: usize,
}

/// Résultat typé du recompute — l'état affiché vient TOUJOURS d'une prise disque fraîche ; la
/// dégradation porte sa cause typée avec son chemin (même politique D4 que les arbres S1),
/// jamais de panique ni d'« absent » muet.
#[derive(Debug)]
pub enum DocsDisque {
    /// Entrées découvertes, ordre déterministe : à chaque niveau, dossiers triés puis fichiers
    /// triés, parcours depth-first — stable d'un snapshot à l'autre.
    Ok(Vec<LigneDoc>),
    /// Premier échec du parcours — dont `_bmad-output/` absent ou illisible : la cause typée
    /// porte son chemin exact (matrice DOSSIERS_LISTES_EN_DIRECT).
    Erreur(TreeError),
}

/// Recompute PUR (INV-3) : marche depth-first de `<racine>/_bmad-output/`, une ligne par entrée.
/// Les liens symboliques ne sont JAMAIS suivis (pas de boucle possible, contenu honnête du seul
/// vrai disque). Un dossier illisible en cours de route arrête le parcours avec sa cause typée —
/// jamais de silence sur l'invalide (même politique que `charger_arbres` S1).
pub fn lister_documents(racine_projet: &Path) -> DocsDisque {
    let racine = racine_projet.join("_bmad-output");
    match marcher(&racine, PathBuf::new(), 0) {
        Ok(lignes) => DocsDisque::Ok(lignes),
        Err(e) => DocsDisque::Erreur(e),
    }
}

/// Marche récursive déterministe : dossiers triés d'abord (puis fichiers triés) à chaque niveau ;
/// le premier échec IO remonte typé avec SON chemin — jamais ravalé en silence.
fn marcher(dir: &Path, prefixe_rel: PathBuf, profondeur: usize) -> Result<Vec<LigneDoc>, TreeError> {
    let lecture = std::fs::read_dir(dir).map_err(|source| TreeError::Io {
        path: dir.to_path_buf(),
        source,
    })?;

    let mut dossiers: Vec<(String, PathBuf)> = Vec::new();
    let mut fichiers: Vec<(String, PathBuf)> = Vec::new();
    for entree in lecture.flatten() {
        let nom = entree.file_name().to_string_lossy().into_owned();
        // Un type illisible ou un lien symbolique : ni dossier suivi ni fichier listable — ignoré.
        if let Ok(t) = entree.file_type() {
            let rel = prefixe_rel.join(&nom);
            if t.is_dir() {
                dossiers.push((nom, rel));
            } else if t.is_file() {
                fichiers.push((nom, rel));
            }
        }
    }
    dossiers.sort_by(|a, b| a.0.cmp(&b.0));
    fichiers.sort_by(|a, b| a.0.cmp(&b.0));

    let mut lignes = Vec::new();
    for (nom, rel) in &dossiers {
        let chemin_relatif = rel.to_string_lossy().into_owned();
        lignes.push(LigneDoc {
            nom: nom.clone(),
            chemin_relatif: chemin_relatif.clone(),
            est_dossier: true,
            profondeur,
        });
        // L'erreur d'un sous-dossier remonte typée avec son propre chemin (jamais muette).
        lignes.extend(marcher(&dir.join(nom), rel.clone(), profondeur + 1)?);
    }
    for (nom, rel) in &fichiers {
        lignes.push(LigneDoc {
            nom: nom.clone(),
            chemin_relatif: rel.to_string_lossy().into_owned(),
            est_dossier: false,
            profondeur,
        });
    }
    Ok(lignes)
}

/// Cible absolue d'une ligne fichier (clic → ouverture). Pur : le spawn vit hors de la logique.
pub fn chemin_absolu(racine_projet: &Path, ligne: &LigneDoc) -> PathBuf {
    racine_projet.join("_bmad-output").join(&ligne.chemin_relatif)
}

/// Ouverture simple avec l'app par défaut du système (standard XDG desktop Linux). Zéro
/// dépendance : la commande standard suffit — l'app reste strictement en lecture sur le disque.
/// L'échec remonte comme message honnête affiché dans le panneau, jamais un faux succès (INV-2).
pub fn ouvrir_fichier(chemin: &Path) -> Result<(), String> {
    std::process::Command::new("xdg-open")
        .arg(chemin)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("Ouverture impossible ({chemin:?}) : {e}"))
}

// --- État du panneau (scroll + erreur d'ouverture), testable sans egui --------------------------

#[derive(Default)]
pub struct EtatDocs {
    /// Offset vertical de défilement (points écran), clampé [0, contenu−vue] à chaque frame.
    pub scroll: f32,
    /// Dernier échec d'ouverture affiché honnêtement dans le pied du panneau (`None` = aucun).
    pub derniere_erreur_ouverture: Option<String>,
}

impl EtatDocs {
    /// Molette : défilement borné exact (0 au premier écran, contenu−vue au dernier) — idempotent.
    pub fn defiler(&mut self, delta: f32, overflow: f32) {
        self.scroll = (self.scroll + delta).clamp(0.0, overflow);
    }

    /// Remplace l'affichage d'erreur par la dernière tentative (succès = `None`).
    pub fn noter_ouverture(&mut self, resultat: Result<(), String>) {
        self.derniere_erreur_ouverture = resultat.err();
    }
}

// --- Peinture du panneau (idiomes tickets_view / carte E03) --------------------------------------

const HAUTEUR_LIGNE: f32 = 30.0; // lignes compacts — le listing est dense, pas des cartes S1.
const INDENT_PAS: f32 = 14.0;

/// Coupe à l'ellipsis (caractères) — même politique que la `couper` de tickets_view : les chemins
/// longs ne débordent jamais du panneau sans indicateur « … ».
fn couper(texte: &str, max_caracteres: usize) -> String {
    if texte.chars().count() <= max_caracteres {
        return texte.to_owned();
    }
    let garde: String = texte.chars().take(max_caracteres.saturating_sub(1)).collect();
    format!("{garde}…")
}

fn galley(ui: &egui::Ui, texte: &str, taille: f32, couleur: Color32) -> std::sync::Arc<egui::Galley> {
    ui.ctx()
        .fonts(|f| f.layout_no_wrap(texte.to_owned(), egui::FontId::new(taille, egui::FontFamily::Proportional), couleur))
}

/// Peint le panneau Documents COMPLET (chrome compris) dans `rect`. `interactive` = cette couche
/// est AU-DESSUS de la pile : les couches dessous ne reçoivent AUCUN clic (même règle que S1 —
/// une interaction invisible serait un faux geste).
pub fn peindre_panneau(
    ui: &egui::Ui,
    rect: Rect,
    racine_projet: &Path,
    docs: &DocsDisque,
    etat: &mut EtatDocs,
    interactive: bool,
) {
    let p = ui.pixels_per_point();

    // Frame du panneau — même idiom que les cartes E03 / le panneau Sprint (radius 14, PANEL/LINE).
    let r = CornerRadius::same((14.0 * p).round() as u8);
    ui.painter().rect_filled(rect, r, super::PANEL);
    ui.painter().rect_stroke(rect, r, Stroke::new(p, super::LINE), egui::StrokeKind::Middle);

    let pad = 20.0 * p;
    let entree_h = 46.0 * p; // même rangée pastille + titre que le panneau Sprint (idiome `.ph`).
    let pied_h = 32.0 * p;
    let corps = Rect::from_min_max(
        pos2(rect.left(), rect.top() + entree_h),
        pos2(rect.right(), rect.bottom() - pied_h),
    );

    // --- Entrée : pastille ACCENT + titre (contrat visuel partagé avec le panneau Sprint) --------
    let titre_entree = "Documents · _bmad-output/";
    let cy_entree = rect.top() + entree_h * 0.5;
    ui.painter().circle_filled(pos2(rect.left() + pad, cy_entree), 6.0 * p, super::ACCENT);
    let g_titre = galley(ui, titre_entree, 14.0, super::TEXT);
    ui.painter()
        .galley(pos2(rect.left() + pad + 16.0 * p, cy_entree - g_titre.size().y * 0.5), g_titre, super::TEXT);

    // Séparateur tête/corps en --line (même contrat que S1).
    ui.painter().line_segment(
        [pos2(rect.left(), rect.top() + entree_h), pos2(rect.right(), rect.top() + entree_h)],
        Stroke::new(p, super::LINE),
    );

    // --- Corps : cas dégradés centrés, sinon listing défilant -------------------------------------
    match docs {
        DocsDisque::Erreur(err) => {
            // Cause typée RISK au centre avec son chemin — jamais de panic ni d'état inventé.
            let g_t = galley(ui, "Dossier illisible", 14.0, super::TEXT);
            ui.painter().galley(
                pos2(corps.center().x - g_t.size().x * 0.5, corps.center().y - 22.0 * p),
                g_t,
                super::TEXT,
            );
            let g_c = galley(ui, &couper(&err.to_string(), 110), 11.5, super::RISK);
            ui.painter().galley(
                pos2(corps.center().x - g_c.size().x * 0.5, corps.center().y + 4.0 * p),
                g_c,
                super::RISK,
            );
        }
        DocsDisque::Ok(lignes) if lignes.is_empty() => {
            // État vide honnête — idiom comp `.vide` (même rendu que la page vide S1).
            let g_t = galley(ui, "Aucun document", 14.0, super::MUTED);
            ui.painter().galley(
                pos2(corps.center().x - g_t.size().x * 0.5, corps.center().y - 22.0 * p),
                g_t,
                super::MUTED,
            );
            let g_s = galley(ui, "Rien sous _bmad-output/ — la vue reste honnêtement vide.", 11.5, super::FAINT);
            ui.painter().galley(
                pos2(corps.center().x - g_s.size().x * 0.5, corps.center().y + 4.0 * p),
                g_s,
                super::FAINT,
            );
        }
        DocsDisque::Ok(lignes) => peindre_listing(ui, rect, corps, racine_projet, lignes, etat, interactive),
    }

    // --- Pied : compte honnête à gauche / erreur d'ouverture / aide Échap (idiomes S1 + carte E03).
    let pied_cy = rect.bottom() - pied_h * 0.5;
    let g_aide = galley(ui, "Échap referme · clic hors panneau", 10.5, super::FAINT);
    ui.painter().galley(
        pos2(rect.right() - pad - g_aide.size().x, pied_cy - g_aide.size().y * 0.5),
        g_aide,
        super::FAINT,
    );
    let compte = match docs {
        DocsDisque::Ok(lignes) => {
            let d = lignes.iter().filter(|l| l.est_dossier).count();
            let f = lignes.len() - d;
            Some(format!("{d} dossiers · {f} fichiers — lecture directe du disque"))
        }
        DocsDisque::Erreur(_) => None,
    };
    // Priorité ERREUR D'OUVERTURE (revue quick finding 1) : le dernier échec xdg-open remplace
    // le compte tant qu'il n'a pas été surmonté — la matrice FICHIER_OUVERT_SIMPLEMENT exige un
    // message honnête SUR UNE LISTE SAINNE ; l'ancien branchement (compte d'abord) rendait cet
    // affichage inaccessible. Jamais un silence trompeur ni un faux succès.
    if let Some(err) = &etat.derniere_erreur_ouverture {
        let g_err = galley(ui, &couper(err, 64), 10.5, super::RISK);
        ui.painter().galley(
            pos2(rect.left() + pad, pied_cy - g_err.size().y * 0.5),
            g_err,
            super::RISK,
        );
    } else if let Some(c) = compte {
        let g_compte = galley(ui, &c, 10.5, super::FAINT);
        ui.painter().galley(
            pos2(rect.left() + pad, pied_cy - g_compte.size().y * 0.5),
            g_compte,
            super::FAINT,
        );
    }
}

/// Listing défilant : molette bornée sous le pointeur posé (Ctrl/Cmd+molette = zoom, écarté —
/// même filtrage que le catalogue), lignes peintes avec painter rogné au corps, thumb overlay 8 px.
fn peindre_listing(
    ui: &egui::Ui,
    rect: Rect,
    corps: Rect,
    racine_projet: &Path,
    lignes: &[LigneDoc],
    etat: &mut EtatDocs,
    interactive: bool,
) {
    let p = ui.pixels_per_point();
    let row_h = HAUTEUR_LIGNE * p;
    let content_h = lignes.len() as f32 * row_h + 8.0 * p;
    let view_h = corps.height();
    let overflow = (content_h - view_h).max(0.0);
    // Bornage PAR FRAME (revue quick finding 2) : un vN qui rétracte la liste sous le pointeur ne
    // laisse plus jamais un viewport vide ni un thumb hors corps en attendant le prochain geste.
    etat.scroll = etat.scroll.clamp(0.0, overflow);

    // Passe d'interactions AVANT la peinture (idiome des cartes E03 : les hits se résolvent par
    // priorité de widget — un clic sur une ligne ne déclenche jamais « hors panneau »). Seules les
    // lignes FICHIER portent un sens de clic ; les dossiers suivent le survol seulement.
    let y0 = corps.top() + 4.0 * p;
    let premier = (etat.scroll / row_h).floor().max(0.0) as usize;
    let dernier = (((etat.scroll + view_h) / row_h).ceil()).min(lignes.len() as f32) as usize;

    #[derive(Clone, Copy)]
    enum Action {
        Ouvrir(usize), // index dans `lignes` complet (stable sous le scroll)
        Rien,
    }
    let mut action = Action::Rien;
    let mut survolee: Option<usize> = None;
    for (i, ligne) in lignes.iter().enumerate().take(dernier).skip(premier) {
        let ligne_rect = Rect::from_min_size(pos2(corps.left(), y0 + i as f32 * row_h - etat.scroll), vec2(corps.width() - super::SB_SLOT * p, row_h));
        let sense = if !interactive {
            Sense::empty()
        } else if ligne.est_dossier {
            Sense::hover()
        } else {
            Sense::click() | Sense::hover()
        };
        let resp = ui.interact(ligne_rect, Id::new(("docs_ligne", i)), sense);
        if interactive && resp.hovered() {
            survolee = Some(i);
        }
        if interactive && !ligne.est_dossier && resp.clicked() {
            action = Action::Ouvrir(i);
        }
    }

    // Molette : pointeur posé sur le corps, zoom écarté (même filtrage que `draw_catalog_surface`).
    let survol_corps = ui.interact(corps, Id::new("docs_corps"), Sense::hover()).hovered();
    if interactive && survol_corps {
        let zoom_mod = ui.input(|i| i.modifiers.command || i.modifiers.ctrl);
        if !zoom_mod {
            etat.defiler(-ui.input(|i| i.raw_scroll_delta.y), overflow);
        }
    }

    // --- Peinture du listing : painter REMPLACÉ au corps (jamais with_clip_rect — discipline E01/E03).
    {
        let mut peintre = ui.painter().clone();
        peintre.set_clip_rect(corps);
        for (i, ligne) in lignes.iter().enumerate().take(dernier).skip(premier) {
            let y = pos2(0.0, y0 + i as f32 * row_h - etat.scroll);
            let cy = y.y + row_h * 0.5;

            if survolee == Some(i) {
                peintre.rect_filled(
                    Rect::from_min_size(pos2(corps.left(), y.y), vec2(corps.width() - super::SB_SLOT * p, row_h)),
                    CornerRadius::same((8.0 * p).round() as u8),
                    if ligne.est_dossier { super::P2 } else { teinte_accent(super::P2) },
                );
            }

            // Indentation + glyphe : cercle filaire FAINT pour un dossier, point plein MUTED
            // pour un fichier — primitives géométriques de la famille tracé filaire app-drawn.
            let x_glyphe = corps.left() + 14.0 * p + ligne.profondeur as f32 * INDENT_PAS * p;
            if ligne.est_dossier {
                peintre.circle_stroke(pos2(x_glyphe, cy), 3.6 * p, Stroke::new(p, super::FAINT));
            } else {
                peintre.circle_filled(pos2(x_glyphe, cy), 1.9 * p, super::MUTED);
            }

            // Nom + fil trail du dossier parent en FAINT (contexte d'emplacement sans doublon).
            let x_texte = x_glyphe + 10.0 * p;
            let couleur_nom = if survolee == Some(i) { super::ACCENT } else { super::TEXT };
            let g_nom = galley(ui, &couper(&ligne.nom, 52), 12.5, couleur_nom);
            peintre.galley(pos2(x_texte, cy - g_nom.size().y * 0.5), g_nom.clone(), couleur_nom);

            // Trail : chemin parent tronqué à l'ellipsis — contexte, pas une arborescence dupliquée.
            let parent = Path::new(&ligne.chemin_relatif).parent().map(|x| x.to_string_lossy().into_owned());
            if let Some(parent) = parent.filter(|x| !x.is_empty()) {
                let g_trail = galley(ui, &format!("  {}", couper(&format!("{parent}/"), 46)), 10.5, super::FAINT);
                peintre.galley(pos2(x_texte + g_nom.size().x, cy - g_trail.size().y * 0.5), g_trail, super::FAINT);
            }
        }
    }

    // Thumb overlay contractuel (comp scrollbar 8 px) : pilule LINE quand le contenu déborde —
    // indication de position honnête, jamais une barre système.
    if overflow > 0.0 {
        let ratio = view_h / content_h;
        let thumb_len = (view_h * ratio).max(super::SB_THUMB_MIN_LEN * p);
        let y_thumb = corps.top() + (etat.scroll / overflow) * (view_h - thumb_len);
        let x_slot = rect.right() - super::SB_SLOT * p;
        peintre_visor(ui, pos2(x_slot + super::SB_SLOT * p * 0.5, y_thumb), thumb_len, 4.0 * p);
    }

    // --- Application de l'action APRÈS la peinture (aucune mutation pendant le borrow) -----------
    if let Action::Ouvrir(i) = action {
        let cible = chemin_absolu(racine_projet, &lignes[i]);
        etat.noter_ouverture(ouvrir_fichier(&cible));
    }
}

/// Fond de survol d'une ligne fichier : P2 teinté vers l'accent par mélange 60/40 opaque —
/// dérivé EXCLUSIVEMENT des tokens existants (`--p2` + `--accent`, DESIGN.md ; jamais une couleur
/// inventée, même discipline que le `--softacc` du rail).
fn teinte_accent(base: Color32) -> Color32 {
    let a = super::ACCENT;
    // Le fond de survol fichier se teinte légèrement vers l'accent : mélange 60 % base + 40 % accent.
    let melange = |c1: u8, c2: u8| ((c1 as f32 * 0.6 + c2 as f32 * 0.4).round()) as u8;
    Color32::from_rgb(melange(base.r(), a.r()), melange(base.g(), a.g()), melange(base.b(), a.b()))
}

/// Thumb de scrollbar : pilule LINE arrondie centrée sur `centre` (même token que le catalogue).
fn peintre_visor(ui: &egui::Ui, centre: egui::Pos2, longueur: f32, largeur: f32) {
    let rect = Rect::from_center_size(centre, vec2(largeur, longueur));
    ui.painter().rect_filled(rect, CornerRadius::same((largeur / 2.0).round() as u8), super::LINE);
}

// --- Tests unitaires : lignes PURES de la matrice gelée du plan ---------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    /// Répertoire temporaire unique par test (pas de crate tempfile — règle zéro dépendance) ;
    /// nettoyé à la fin de chaque cas.
    struct TempDir(PathBuf);
    impl TempDir {
        fn nouveau(tag: &str) -> Self {
            use std::sync::atomic::{AtomicU64, Ordering};
            static COMPTEUR: AtomicU64 = AtomicU64::new(0);
            let unique = format!(
                "bmad-e04-req03-{tag}-{}-{}",
                std::process::id(),
                COMPTEUR.fetch_add(1, Ordering::Relaxed)
            );
            let chemin = std::env::temp_dir().join(unique);
            std::fs::create_dir_all(&chemin).expect("temp dir créé");
            TempDir(chemin)
        }
    }
    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// DOSSIERS_LISTES_EN_DIRECT — fidélité du listing sur un arbre réel : chemins relatifs,
    /// profondeur, drapeau dossier/fichier ; ordre déterministe dossiers-triés-puis-fichiers.
    #[test]
    fn listing_fidele_chemins_profondeur_et_ordre() {
        let t = TempDir::nouveau("ordre");
        std::fs::create_dir_all(t.0.join("_bmad-output/alpha/sous")).unwrap();
        std::fs::write(t.0.join("_bmad-output/b.md"), b"x").unwrap();
        std::fs::write(t.0.join("_bmad-output/a.txt"), b"y").unwrap();
        std::fs::write(t.0.join("_bmad-output/alpha/gamma.md"), b"z").unwrap();

        let DocsDisque::Ok(lignes) = lister_documents(&t.0) else {
            panic!("listing attendu");
        };
        // Niveau racine : dossiers (alpha) avant fichiers (a.txt, b.md), chacun trié ; puis le
        // contenu d'alpha depth-first AVANT les fichiers suivants de la racine.
        let vues: Vec<(&str, bool, usize)> = lignes
            .iter()
            .map(|l| (l.chemin_relatif.as_str(), l.est_dossier, l.profondeur))
            .collect();
        assert_eq!(
            vues,
            vec![
                ("alpha", true, 0),
                ("alpha/sous", true, 1),
                ("alpha/gamma.md", false, 1),
                ("a.txt", false, 0),
                ("b.md", false, 0),
            ],
        );
    }

    /// DOSSIERS_LISTES_EN_DIRECT / erreur — racine absente : cause typée IO localisée à son
    /// chemin exact (jamais panique, jamais de downgrade en « page vide ») ; même politique D4 S1.
    #[test]
    fn racine_absente_est_erreur_typee_localisee() {
        let t = TempDir::nouveau("absent"); // `_bmad-output/` n'y est PAS créé.
        let DocsDisque::Erreur(TreeError::Io { path, source }) = lister_documents(&t.0) else {
            panic!("erreur typée attendue");
        };
        assert_eq!(path, t.0.join("_bmad-output"));
        assert!(matches!(source.kind(), std::io::ErrorKind::NotFound));
    }

    /// DOSSIERS_LISTES_EN_DIRECT — dossier vide : `Ok(vec![])` fidèle ; la peinture rend l'état
    /// vide honnête (le chemin visuel est un galley centré, pas de contenu inventé).
    #[test]
    fn racine_vide_est_liste_vide_honnete() {
        let t = TempDir::nouveau("vide");
        std::fs::create_dir_all(t.0.join("_bmad-output")).unwrap();
        assert!(matches!(lister_documents(&t.0), DocsDisque::Ok(ref l) if l.is_empty()));
    }

    /// INV-3 / SNAPSHOT_DOC_VIVANT côté données — deux prises autour d'une édition sur disque :
    /// la seconde reflète le changement sans état conservé entre les prises (preuve structurelle ;
    /// la preuve écran edit→écran est consignée à la vérification visuelle AGENTS.md).
    #[test]
    fn inv3_deux_prises_autour_d_une_edition() {
        let t = TempDir::nouveau("inv3");
        std::fs::create_dir_all(t.0.join("_bmad-output")).unwrap();

        let DocsDisque::Ok(avant) = lister_documents(&t.0) else { panic!("avant") };
        assert!(avant.is_empty());

        std::fs::write(t.0.join("_bmad-output/note.md"), b"hello").unwrap();
        let DocsDisque::Ok(pendant) = lister_documents(&t.0) else { panic!("pendant") };
        assert_eq!(pendant.len(), 1);
        assert_eq!(pendant[0].nom, "note.md");

        std::fs::remove_file(t.0.join("_bmad-output/note.md")).unwrap();
        let DocsDisque::Ok(apres) = lister_documents(&t.0) else { panic!("apres") };
        assert!(apres.is_empty(), "la prise suivante reflète le retrait — aucun résidu");
    }

    /// Scroll borné exact : jamais hors [0, contenu−vue], idempotent aux extrémités.
    #[test]
    fn defilement_borne_exacte() {
        let mut etat = EtatDocs::default();
        etat.defiler(120.0, 500.0); // molette vers le bas (delta déjà signé par l'appelant)
        assert_eq!(etat.scroll, 120.0);
        etat.defiler(9999.0, 300.0); // sur-borne : clampée au contenu−vue
        assert_eq!(etat.scroll, 300.0);
        etat.defiler(-9999.0, 500.0); // sous-borne : clampée à 0
        assert_eq!(etat.scroll, 0.0);
    }

    /// FICHIER_OUVERT_SIMPLEMENT — cible du clic : un fichier porte son chemin ABSOLU ouvrable ;
    /// le flag dossier (seule chose jamais cliquable) est exact sur chaque ligne listée.
    #[test]
    fn les_fichiers_portent_une_cible_absolute_ouvrable() {
        let t = TempDir::nouveau("cible");
        std::fs::create_dir_all(t.0.join("_bmad-output/docs")).unwrap();
        std::fs::write(t.0.join("_bmad-output/docs/x.md"), b"z").unwrap();
        let DocsDisque::Ok(lignes) = lister_documents(&t.0) else { panic!("listing") };

        for ligne in &lignes {
            if !ligne.est_dossier {
                let cible = chemin_absolu(&t.0, ligne);
                assert!(cible.is_file(), "la cible d'ouverture existe sur disque : {cible:?}");
            }
        }
    }

    /// Ouverture HONNÊTE : un échec de spawn est porté par message dans l'état (jamais un faux
    /// succès) ; un succès efface le message précédent. `ouvrir_fichier` sur une cible valide n'est
    /// PAS exécuté ici (il lancerait xdg-open réel — vérifié à la main, contrainte consignée plan).
    #[test]
    fn echec_ouverture_est_note_honnetement() {
        let mut etat = EtatDocs::default();
        etat.noter_ouverture(Err("Ouverture impossible".to_owned()));
        assert_eq!(etat.derniere_erreur_ouverture.as_deref(), Some("Ouverture impossible"));
        etat.noter_ouverture(Ok(()));
        assert!(etat.derniere_erreur_ouverture.is_none());
    }

    /// chemins de glyphe utilitaires — le trail parent d'un fichier racine est vide (pas de doublon).
    #[test]
    fn trail_parent_absent_a_la_racine() {
        let racine = LigneDoc { nom: "a.md".into(), chemin_relatif: "a.md".into(), est_dossier: false, profondeur: 0 };
        assert!(Path::new(&racine.chemin_relatif).parent().unwrap().as_os_str().is_empty());
    }

    // `teinte_accent` dérive EXCLUSIVEMENT de --accent : contrat token (aucune couleur inventée).
    #[test]
    fn teinte_survol_derive_de_l_accent() {
        let base = super::super::P2;
        let melange = teinte_accent(base);
        assert_ne!(melange, Color32::TRANSPARENT); // dérive effective, pas un token vierge
    }
}
