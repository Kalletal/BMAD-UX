//! bmad-ui — vue Sprint drill-down paginée (E04-REQ-02, retayage commit `81768d1`).
//!
//! Contrat visuel gelé au comp validé à l'œil par Gilles le 2026-12-20 :
//! `_bmad-output/prototypes/bmad-studio-native/mockups/sprint-panel-drilldown.html` —
//! liste d'initiatives → glissement vers la gauche → épics de l'initiative → glissement →
//! stories avec chips d'état ; fil d'ariane en tête pour remonter (Échap reste contracté =
//! fermer TOUT le panneau, jamais « retour ») ; pages vides honnêtes quand l'arborescence
//! n'existe pas sur disque. PAS de tableau kanban — retayage tracé Decision epic 2026-12-20.
//!
//! Deuxième watcher dédié aux tickets (D3) : `charger_arbres` est le recompute pur lu du
//! disque à chaque snapshot vN (INV-3 — aucun store interne), découverte des dossiers
//! `program-*` de `_bmad-output/` SANS slug codé en dur. La sémantique de navigation vit ici
//! (testée comme `rail::NavState`) ; la peinture suit l'idiome maison : tout est peint à la main
//! depuis les tokens DESIGN.md, le glissement est un tween horodaté (.3 s, même courbe que le
//! rail D1 via `crate::css_bezier`) échantillonné par frame — pas d'API d'animation egui.

use std::path::Path;
use std::time::Instant;

use bmad_core::{TicketKind, TicketState, TreeError};
use egui::{pos2, vec2, Color32, CornerRadius, Id, Rect, Sense, Stroke};

// --- D3/D4 : le recompute disque (lus à chaque appel, jamais mis en cache) ------------------

/// Un programme BMad découvert sous `_bmad-output/` avec son arbre chargé du disque. Pas de
/// champ « nom » : à plusieurs programmes, les initiatives s'empilent sans concept UI supérieur
/// (Design Notes) — le nom ne serait affiché nulle part, donc il n'existe pas.
pub struct ProgrammeArbre {
    pub arbre: bmad_core::TicketTree,
}

/// Résultat typé du recompute — l'état affiché vient TOUJOURS d'une prise disque fraîche ;
/// les cas dégradés sont portés honnêtement (INV-2/D4), jamais paniqués ni inventés.
pub enum ArbresDisque {
    /// Programmes découverts et chargés, ordre déterministe (nom de dossier trié).
    Ok(Vec<ProgrammeArbre>),
    /// Premier échec du parcours — dont `_bmad-output/` absent ou illisible : la cause typée
    /// porte son chemin exact (D4 frozen : jamais d'état inventé, jamais un « absent » muet).
    Erreur(TreeError),
}

impl ArbresDisque {
    /// Total de stories réelles (tous programmes confondus) — le pied du panneau compte du disque.
    pub fn total_stories(&self) -> usize {
        match self {
            ArbresDisque::Ok(ps) => ps.iter().map(|p| total_stories_arbre(&p.arbre)).sum(),
            _ => 0,
        }
    }
}

fn total_stories_arbre(arbre: &bmad_core::TicketTree) -> usize {
    arbre.initiatives.iter().flat_map(|i| i.epics.iter()).map(|e| e.entries.len()).sum()
}

/// Recompute PUR (INV-3) : walk de `<racine>/_bmad-output/program-*` ayant un `tickets/`,
/// chargement direct de chacun via le parseur closé du slice S1. Aucun slug codé en dur ; l'ordre
/// des dossiers est trié pour rester déterministe d'un snapshot à l'autre. Le premier fichier
/// invalide arrête le parcours avec sa cause typée — jamais de silence sur l'invalide.
pub fn charger_arbres(racine_projet: &Path) -> ArbresDisque {
    let dir = racine_projet.join("_bmad-output");
    let litteral = match std::fs::read_dir(&dir) {
        Ok(l) => l,
        // D4 frozen (matrice ECHEC_LECTURE_TYPE) : racine absente OU illisible → même politique,
        // la cause typée porte son chemin — pas de downgrade en « page vide ».
        Err(e) => return ArbresDisque::Erreur(TreeError::Io { path: dir, source: e }),
    };

    let mut dossiers = Vec::new();
    for entree in litteral.flatten() {
        let chemin = entree.path();
        let est_programme = chemin.is_dir()
            && chemin
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("program-"))
            // Un programme « chargé » = son tickets.toml racine existe ; le reste est ignoré
            // silencieusement au parcours (dossier non-programme, dossier vide) — l'honnêteté
            // vit dans les pages vides en dessous, pas dans une erreur inventée.
            && chemin.join("tickets").join("tickets.toml").is_file();
        if est_programme {
            dossiers.push(chemin);
        }
    }
    dossiers.sort();

    let mut programmes = Vec::new();
    for dossier in dossiers {
        match bmad_core::load_ticket_tree(dossier.join("tickets")) {
            Ok(arbre) => programmes.push(ProgrammeArbre { arbre }),
            Err(e) => return ArbresDisque::Erreur(e),
        }
    }
    ArbresDisque::Ok(programmes)
}

// --- Projections pures : modèle typé → lignes affichées --------------------------------------

/// Ligne « initiatives » (racine du drill-down). `total == 0` = initiative pas encore découpée.
#[derive(Debug, Clone, PartialEq)]
pub struct LigneInitiative {
    pub id: u32,
    pub titre: String,
    pub finis: usize,
    pub total: usize,
}

/// Ligne « épics » d'une initiative — même vocabulaire de compteurs que la racine.
#[derive(Debug, Clone, PartialEq)]
pub struct LigneEpic {
    pub id: u32,
    pub titre: String,
    pub finis: usize,
    pub total: usize,
}

/// Ligne « story » — lecture seule (édition hors périmètre v2.x initial).
#[derive(Debug, Clone, PartialEq)]
pub struct LigneStory {
    pub libelle_type: &'static str,
    pub titre: String,
    pub etat: TicketState,
}

/// L'entrée est-elle FINIE au vocabulaire board (Done) — règle de comptage « done » des lignes
/// initiative/épic de la vue Sprint (`lignes_initiatives`, `lignes_epics`) ; rendue `pub` en E14
/// pour que toute vue externe partage LA règle Done du board plutôt que de dupliquer un `matches!`.
/// (Le dashboard compte ses « done » en direct — même vocabulaire, autre point d'entrée.)
pub fn est_finie(state: &TicketState) -> bool {
    matches!(state, TicketState::Done)
}

/// Vocabulaire board EXACT de `tickets.py` (table STATE_OF — D2 du slice S1) : la chip n'invente
/// jamais un autre mot.
pub fn libelle_etat(state: TicketState) -> &'static str {
    match state {
        TicketState::Backlog => "Backlog",
        TicketState::InProgress => "In Progress",
        TicketState::Review => "Review",
        TicketState::Done => "Done",
        TicketState::Dropped => "Dropped",
    }
}

/// Initiatives de TOUS les programmes, dans l'ordre du build (racine d'affichage unique — avec un
/// seul programme c'est exactement son arbre ; à plusieurs, elles s'empilent sans concept UI).
pub fn lignes_initiatives(arbres: &ArbresDisque) -> Vec<LigneInitiative> {
    match arbres {
        ArbresDisque::Ok(ps) => ps
            .iter()
            .flat_map(|p| p.arbre.initiatives.iter())
            .map(|i| {
                let total: usize = i.epics.iter().map(|e| e.entries.len()).sum();
                let finis: usize = i
                    .epics
                    .iter()
                    .flat_map(|e| e.entries.iter())
                    .filter(|entry| est_finie(&entry.state))
                    .count();
                LigneInitiative { id: i.id, titre: i.title.clone(), finis, total }
            })
            .collect(),
        _ => Vec::new(),
    }
}

fn trouver_initiative(arbres: &ArbresDisque, init_id: u32) -> Option<&bmad_core::Initiative> {
    match arbres {
        ArbresDisque::Ok(ps) => ps.iter().flat_map(|p| p.arbre.initiatives.iter()).find(|i| i.id == init_id),
        _ => None,
    }
}

/// Épics d'une initiative ; `None` = l'id n'existe plus sur disque (édition pendant que la vue
/// est ouverte) — la peinture le dit honnêtement au lieu de montrer un fantôme.
pub fn lignes_epics(arbres: &ArbresDisque, init_id: u32) -> Option<Vec<LigneEpic>> {
    trouver_initiative(arbres, init_id).map(|i| {
        i.epics
            .iter()
            .map(|e| LigneEpic {
                id: e.id,
                titre: e.title.clone(),
                finis: e.entries.iter().filter(|entry| est_finie(&entry.state)).count(),
                total: e.entries.len(),
            })
            .collect()
    })
}

/// Stories d'un épic (chips d'état D2) ; `None` = l'entrée a disparu du disque.
pub fn lignes_stories(arbres: &ArbresDisque, init_id: u32, epic_id: u32) -> Option<Vec<LigneStory>> {
    trouver_initiative(arbres, init_id)?.epics.iter().find(|e| e.id == epic_id).map(|e| {
        e.entries
            .iter()
            .map(|entry| LigneStory {
                libelle_type: match entry.kind {
                    TicketKind::Story => "story",
                    TicketKind::Spike => "spike",
                    TicketKind::Bug => "bug",
                },
                titre: entry.title.clone(),
                etat: entry.state,
            })
            .collect()
    })
}

// --- Navigation paginée (sémantique pure ; le tween échantillonne la même courbe que rail D1) --

/// Niveau du drill-down — les IDS portent le chemin, pas des index : une édition sur disque ne
/// peut pas décaler la vue vers un mauvais nœud.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Niveau {
    #[default]
    Racine,
    Epics { init_id: u32 },
    Stories { init_id: u32, epic_id: u32 },
}

impl Niveau {
    fn profondeur(&self) -> u8 {
        match self {
            Niveau::Racine => 0,
            Niveau::Epics { .. } => 1,
            Niveau::Stories { .. } => 2,
        }
    }
}

/// Glissement des pages — le comp validé : la page qui sort va vers la gauche à l'aller et vers
/// la droite au retour ; la nouvelle entre en miroir. Même durée que le rail D1.
const SLIDE_S: f32 = 0.3;

#[derive(Clone)]
struct Transit {
    depuis: Niveau,
    debut: Instant,
}

/// État de navigation du panneau Sprint — même discipline que `rail::NavState` : la sémantique
/// vit ici et se teste avec un `Instant` injecté ; la peinture n'échantillonne que des facteurs.
/// Le niveau de départ est toujours la racine (derive Default via `#[default]` sur la variante).
#[derive(Default)]
pub struct EtatSprint {
    pub niveau: Niveau,
    transit: Option<Transit>,
}

impl EtatSprint {
    /// Clic sur une ligne (ou segment du fil) : la nouvelle page devient courante. Un transit en
    /// cours est redirigé sans à-coup depuis l'état courant (même règle que le re-toggle rail D1).
    pub fn aller(&mut self, vers: Niveau, maintenant: Instant) {
        if vers == self.niveau {
            return;
        }
        // Le SENS du glissement (aller/retour) est dérivé de la profondeur aux deux extrémités —
        // aucune donnée dupliquée à désynchroniser.
        self.transit = Some(Transit { depuis: self.niveau, debut: maintenant });
        self.niveau = vers;
    }

    /// Niveau de la page qui sort pendant un glissement (la peinture la recalcule depuis le frais).
    pub fn niveau_de_depart(&self) -> Option<Niveau> {
        self.transit.as_ref().map(|t| t.depuis)
    }

    /// Le glissement tourne-t-il encore ? (l'appelant arme le repaint — idiome immediate-mode.)
    pub fn en_mouvement(&self, maintenant: Instant) -> bool {
        self.transit
            .as_ref()
            .is_some_and(|t| maintenant.duration_since(t.debut).as_secs_f32() < SLIDE_S)
    }

    /// Progression du glissement [0..1] sur la courbe EXACTE du comp (`cubic-bezier(.4,0,.2,1)`
    /// = `crate::css_bezier`, même fonction que le rail D1). None = pas de transit.
    pub fn progression(&self, maintenant: Instant) -> Option<f32> {
        let t = self.transit.as_ref()?;
        let u = (maintenant.duration_since(t.debut).as_secs_f32() / SLIDE_S).clamp(0.0, 1.0);
        Some(crate::css_bezier(u, 0.4, 0.0, 0.2, 1.0))
    }

    /// Le transit a-t-il atteint sa durée ? La peinture nettoie alors l'état (fin du repaint).
    pub fn nettoyer(&mut self, maintenant: Instant) {
        if let Some(t) = &self.transit {
            if maintenant.duration_since(t.debut).as_secs_f32() >= SLIDE_S {
                self.transit = None;
            }
        }
    }
}

// --- Peinture (idiome maison : tout est dessiné à la main depuis les tokens) ------------------

/// Ce que le rendu de la couche Sprint consomme : l'état disque du dernier snapshot vN appliqué,
/// et l'état de navigation du panneau. Passé par `rail::dessiner_couches` — même primitive
/// overlay E03, le catalogue dessous n'est jamais touché.
pub struct VueSprint<'a> {
    pub arbres: &'a ArbresDisque,
    pub etat: &'a mut EtatSprint,
}

// Dimensions au comp `.panneau{width:min(680px,92vw);height:min(540px,86vh)}` ; le clamp écran
// est appliqué côté géométrie rail (comme les cartes placeholder).
pub const PANNEAU_W: f32 = 680.0;
pub const PANNEAU_H: f32 = 540.0;

const HAUTEUR_LIGNE: f32 = 44.0; // comp `.ligne` ≈ 44 px (padding .84rem + police)

/// Couleur de DONNÉE d'un état board — DESIGN.md : « status colors exist only for data (sprint
/// states), never as brand decoration ». Valeurs exactes des variables du comp ; l'ambre de
/// revue réutilise le token `RISK` transplanté (--yellow-risk = --amber du comp). Le bleu
/// d'état est le token racine `BLEU` (--blue-story DESIGN.md = --blue du comp ; promu à la racine
/// par le plan « dégradés conformes mockup », plus de constante locale dupliquée).
///
/// Exposée pour le dashboard (E14) : la chip d'état du dock épics réutilise exactement cette
/// palette de données (même table, jamais une seconde).
pub fn couleur_etat(state: TicketState) -> Color32 {
    match state {
        TicketState::Done => super::GREEN,
        TicketState::InProgress => super::BLEU,
        TicketState::Review => super::RISK,
        TicketState::Backlog | TicketState::Dropped => super::MUTED,
    }
}

/// Applique un alpha à une couleur de token (fondu des pages pendant le glissement).
fn teinte(couleur: Color32, alpha: f32) -> Color32 {
    let a = ((couleur.a() as f32 / 255.0) * alpha.clamp(0.0, 1.0) * 255.0).round() as u8;
    Color32::from_rgba_unmultiplied(couleur.r(), couleur.g(), couleur.b(), a)
}

/// Fond de chip d'état : `.c-*{background:rgba(...,.13)}` du comp — alpha .13 sur la couleur.
fn fond_etat(state: TicketState) -> Color32 {
    let c = couleur_etat(state);
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), 33) // .13 × 255 ≈ 33 — même dérivation que --softacc.
}

/// Coupe à l'ellipsis (politique `crate::tronquer`, en caractères : les titres sont peints sans
/// largeur contrainte, la coupe évite le débordement dans le panneau).
fn couper(texte: &str, max_caracteres: usize) -> String {
    if texte.chars().count() <= max_caracteres {
        return texte.to_owned();
    }
    let garde: String = texte.chars().take(max_caracteres.saturating_sub(1)).collect();
    format!("{garde}…")
}

/// Ligne peinte dans une page — variant unique pour la peinture (dérivé des projections pures).
enum LignePeinte {
    Init(LigneInitiative),
    Epic(LigneEpic),
    Story(LigneStory),
    /// État vide honnête : (titre, sous-texte) exacts du comp.
    Vide(&'static str, &'static str),
}

/// Segments du fil d'ariane : `(texte, cible)` — `cible = Some(niveau)` → segment cliquable qui
/// y remonte ; le segment courant porte None (TEXT, non cliquable). Convention unique : la racine
/// « Sprint · Epics » est toujours présente et cliquable sauf si elle EST la page courante.
fn segments_fil(arbres: &ArbresDisque, niveau: Niveau) -> Vec<(String, Option<Niveau>)> {
    const RACINE: &str = "Sprint · Epics";
    match niveau {
        Niveau::Racine => vec![(RACINE.to_owned(), None)],
        Niveau::Epics { init_id } => {
            let titre = trouver_initiative(arbres, init_id)
                .map(|i| couper(&i.title, 34))
                .unwrap_or_else(|| "introuvable".to_owned());
            vec![(RACINE.to_owned(), Some(Niveau::Racine)), (format!("{init_id} · {titre}"), None)]
        }
        Niveau::Stories { init_id, epic_id } => {
            let titre_init = trouver_initiative(arbres, init_id)
                .map(|i| couper(&i.title, 28))
                .unwrap_or_else(|| "introuvable".to_owned());
            let titre_epic = lignes_epics(arbres, init_id)
                .and_then(|ls| ls.into_iter().find(|e| e.id == epic_id))
                .map(|e| couper(&e.titre, 30))
                .unwrap_or_else(|| "introuvable".to_owned());
            vec![
                (RACINE.to_owned(), Some(Niveau::Racine)),
                (format!("{init_id} · {titre_init}"), Some(Niveau::Epics { init_id })),
                (titre_epic, None),
            ]
        }
    }
}

/// Les lignes d'un niveau donné — recalculées depuis le DISK FRAIS à chaque appel : si une
/// édition tombe en pleine transition, la page de départ comme la nouvelle montrent déjà la
/// vérité courante (INV-3 par construction).
fn lignes_pour(arbres: &ArbresDisque, niveau: Niveau) -> Vec<LignePeinte> {
    match arbres {
        // Erreur (dont racine absente) : pas de lignes — la cause typée RISK, chemin compris,
        // est peinte au centre en dessous.
        ArbresDisque::Erreur(_) => Vec::new(),
        ArbresDisque::Ok(ps) if ps.is_empty() => vec![LignePeinte::Vide(
            "Aucun programme BMad",
            "Rien sous _bmad-output/ — la vue reste honnêtement vide.",
        )],
        _ => match niveau {
            Niveau::Racine => lignes_initiatives(arbres).into_iter().map(LignePeinte::Init).collect(),
            Niveau::Epics { init_id } => match lignes_epics(arbres, init_id) {
                None => vec![LignePeinte::Vide(
                    "Initiative introuvable sur disque",
                    "Renommée ou supprimée ? Le prochain snapshot vN corrigera l'affichage.",
                )],
                Some(ls) if ls.is_empty() => vec![LignePeinte::Vide(
                    "Pas encore d'arborescence",
                    "Cette initiative n'a pas d'épics sur disque.",
                )],
                Some(ls) => ls.into_iter().map(LignePeinte::Epic).collect(),
            },
            Niveau::Stories { init_id, epic_id } => match lignes_stories(arbres, init_id, epic_id) {
                None => vec![LignePeinte::Vide(
                    "Entrée introuvable sur disque",
                    "Le prochain snapshot vN corrigera l'affichage.",
                )],
                Some(ls) if ls.is_empty() => {
                    vec![LignePeinte::Vide("Aucun ticket", "Cet épic n'a pas d'entrées sur disque.")]
                }
                Some(ls) => ls.into_iter().map(LignePeinte::Story).collect(),
            },
        },
    }
}

/// Peint le panneau Sprint COMPLET (chrome compris) dans `rect`. `interactive` = cette couche est
/// AU-DESSUS de la pile : les panneaux cachés ne reçoivent AUCUN clic — une navigation invisible
/// serait un faux geste.
pub fn peindre_panneau(ui: &egui::Ui, rect: Rect, vue: &mut VueSprint, interactive: bool) {
    let p = ui.pixels_per_point();
    let maintenant = Instant::now();

    // Frame du panneau — même idiom que les cartes E03 (radius 14 `rounded.lg`, PANEL/LINE).
    let r = CornerRadius::same((14.0 * p).round() as u8);
    ui.painter().rect_filled(rect, r, super::PANEL);
    ui.painter().rect_stroke(rect, r, Stroke::new(p, super::LINE), egui::StrokeKind::Middle);

    let pad = 20.0 * p;
    let entree_h = 46.0 * p; // rangée pastille + fil d'ariane (comp `.ph`)
    let pied_h = 32.0 * p; // comp `.pied`
    let corps = Rect::from_min_max(
        pos2(rect.left(), rect.top() + entree_h),
        pos2(rect.right(), rect.bottom() - pied_h),
    );

    vue.etat.nettoyer(maintenant);
    let niveau = vue.etat.niveau;
    let stable = !vue.etat.en_mouvement(maintenant);

    // --- Fil d'ariane (mesure puis pose en chaîne) --------------------------------------------
    let segments = segments_fil(vue.arbres, niveau);
    let cy_entree = rect.top() + entree_h * 0.5;
    ui.painter().circle_filled(pos2(rect.left() + pad, cy_entree), 6.0 * p, super::ACCENT);

    #[derive(Clone, Copy)]
    struct Hit {
        rect: Rect,
        cible: Niveau,
    }
    let mut hits_fil = Vec::new();
    let mut x = rect.left() + pad + 16.0 * p;
    for (i, (texte, cible)) in segments.iter().enumerate() {
        if i > 0 {
            let g_sep = galley(ui, "›", 12.5, super::FAINT);
            let (h_sep, w_sep) = (g_sep.size().y, g_sep.size().x);
            ui.painter().galley(pos2(x, cy_entree - h_sep * 0.5), g_sep, super::FAINT);
            x += w_sep + 6.0 * p;
        }
        let courant = cible.is_none();
        let couleur = if courant { super::TEXT } else { super::MUTED };
        let g = galley(ui, texte, 13.0, couleur);
        ui.painter().galley(pos2(x, cy_entree - g.size().y * 0.5), g.clone(), couleur);
        if !courant {
            hits_fil.push(Hit {
                rect: Rect::from_min_size(
                    pos2(x - 3.0 * p, cy_entree - 11.0 * p),
                    vec2(g.size().x + 6.0 * p, 22.0 * p),
                ),
                cible: cible.unwrap_or(Niveau::Racine),
            });
        }
        x += g.size().x + 6.0 * p;
    }

    // Séparateur tête/corps en --line (comp `.ph` border-bottom).
    ui.painter().line_segment(
        [pos2(rect.left(), rect.top() + entree_h), pos2(rect.right(), rect.top() + entree_h)],
        Stroke::new(p, super::LINE),
    );

    // --- Corps : lignes du niveau courant -------------------------------------------------------
    let lignes = lignes_pour(vue.arbres, niveau);
    let y0 = corps.top() + 4.0 * p;
    let rects_lignes: Vec<Rect> = (0..lignes.len())
        .map(|i| {
            Rect::from_min_size(
                pos2(corps.left(), y0 + i as f32 * HAUTEUR_LIGNE * p),
                vec2(corps.width(), HAUTEUR_LIGNE * p),
            )
        })
        .collect();

    // Passe d'interactions AVANT la peinture (idiom des cartes E03 : les hits se résolvent par
    // priorité de widget — un clic sur une ligne ne déclenche jamais « hors panneau »).
    #[derive(Clone, Copy, PartialEq)]
    enum Action {
        Init(u32),
        Epic(u32),
        Fil(Niveau),
        Rien,
    }
    let mut action = Action::Rien;
    for (k, hit) in hits_fil.iter().enumerate() {
        let sense = if interactive { Sense::click() | Sense::hover() } else { Sense::empty() };
        let resp = ui.interact(hit.rect, Id::new(("sprint_fil", k)), sense);
        if interactive && stable && resp.clicked() {
            action = Action::Fil(hit.cible);
        }
    }
    let mut survolee: Option<usize> = None;
    for (i, ligne) in lignes.iter().enumerate() {
        let cliquable = matches!(ligne, LignePeinte::Init(_) | LignePeinte::Epic(_));
        let sense = if !interactive {
            Sense::empty()
        } else if cliquable {
            Sense::click() | Sense::hover()
        } else {
            Sense::hover()
        };
        let resp = ui.interact(rects_lignes[i], Id::new(("sprint_ligne", i)), sense);
        if interactive && resp.hovered() {
            survolee = Some(i);
        }
        if interactive && stable && cliquable && resp.clicked() {
            match ligne {
                LignePeinte::Init(l) => action = Action::Init(l.id),
                LignePeinte::Epic(l) => action = Action::Epic(l.id),
                _ => {}
            }
        }
    }

    // --- Peinture : une page stable, ou DEUX pages pendant le glissement -----------------------
    {
        let mut peintre = ui.painter().clone();
        peintre.set_clip_rect(corps); // set_clip_rect REMPLACE (with_clip_rect INTERSECTE — discipline documentée E01/E03).
        match vue.etat.progression(maintenant) {
            None => peindre_page(ui, &mut peintre, &lignes, corps, 0.0, 1.0, survolee),
            Some(e) => {
                let retour = vue.etat.niveau_de_depart().is_some_and(|d| niveau.profondeur() < d.profondeur());
                let signe = if retour { 1.0 } else { -1.0 };
                // Sortie vers ∓30 %, entrée en miroir depuis ±60 % → 0, fondu croisé (comp `.page`).
                peindre_page(
                    ui,
                    &mut peintre,
                    &lignes_pour(vue.arbres, vue.etat.niveau_de_depart().unwrap_or(niveau)),
                    corps,
                    signe * e * corps.width() * 0.3,
                    1.0 - e,
                    None,
                );
                peindre_page(ui, &mut peintre, &lignes, corps, -signe * (1.0 - e) * corps.width() * 0.6, e, None);
            }
        }
    }

    // Cas erreur : cause typée RISK au centre (même politique que la ligne d'erreur du catalogue).
    if let ArbresDisque::Erreur(err) = vue.arbres {
        let g_titre = galley(ui, "Arbre de tickets illisible", 14.0, super::TEXT);
        let cx = corps.center().x;
        let cy = corps.center().y - 12.0 * p;
        ui.painter().galley(pos2(cx - g_titre.size().x * 0.5, cy), g_titre, super::TEXT);
        let g_cause = galley(ui, &couper(&err.to_string(), 110), 11.5, super::RISK);
        ui.painter().galley(pos2(cx - g_cause.size().x * 0.5, cy + 26.0 * p), g_cause.clone(), super::RISK);
    }

    // --- Pied : compte honnête à gauche, aide Échap à droite (idiome carte E03) -----------------
    let pied_cy = rect.bottom() - pied_h * 0.5;
    if matches!(vue.arbres, ArbresDisque::Ok(ps) if !ps.is_empty()) {
        let g_compte = galley(
            ui,
            &format!("{} stories réelles — lecture directe du disque", vue.arbres.total_stories()),
            10.5,
            super::FAINT,
        );
        ui.painter().galley(pos2(rect.left() + pad, pied_cy - g_compte.size().y * 0.5), g_compte, super::FAINT);
    }
    let g_aide = galley(ui, "Échap referme · clic hors panneau", 10.5, super::FAINT);
    ui.painter().galley(
        pos2(rect.right() - pad - g_aide.size().x, pied_cy - g_aide.size().y * 0.5),
        g_aide,
        super::FAINT,
    );

    // --- Application de l'action (APRÈS la peinture : aucune mutation pendant le borrow) -------
    let apres = Instant::now();
    match action {
        Action::Init(id) => vue.etat.aller(Niveau::Epics { init_id: id }, apres),
        Action::Epic(id) => {
            if let Niveau::Epics { init_id } = niveau {
                vue.etat.aller(Niveau::Stories { init_id, epic_id: id }, apres);
            }
        }
        Action::Fil(cible) => vue.etat.aller(cible, apres),
        Action::Rien => {}
    }
    if action != Action::Rien || vue.etat.en_mouvement(apres) {
        ui.ctx().request_repaint(); // le tween tourne : redessiner chaque frame jusqu'au terme.
    }
}

/// Galley utilitaire — même appel `ui.ctx().fonts(|f| f.layout_no_wrap(...))` que rail/catalogue ;
/// les tailles sont en points écran bruts (convention du codebase, jamais multipliées par p).
fn galley(ui: &egui::Ui, texte: &str, taille: f32, _couleur: Color32) -> std::sync::Arc<egui::Galley> {
    ui.ctx().fonts(|f| f.layout_no_wrap(texte.to_owned(), egui::FontId::new(taille, egui::FontFamily::Proportional), _couleur))
}

/// Peint une page (une liste de lignes) décalée de `dx` et fondue à `alpha`. `survolee = None`
/// pendant un glissement — aucune surbrillance fantôme en mouvement.
fn peindre_page(ui: &egui::Ui, peintre: &mut egui::Painter, lignes: &[LignePeinte], zone: Rect, dx: f32, alpha: f32, survolee: Option<usize>) {
    let p = ui.pixels_per_point();
    if lignes.len() == 1 && matches!(lignes[0], LignePeinte::Vide(_, _)) {
        // État vide honnête : deux lignes centrées (comp `.vide`).
        if let LignePeinte::Vide(titre, sous) = &lignes[0] {
            let g_t = galley(ui, titre, 14.0, teinte(super::MUTED, alpha));
            peintre.galley(pos2(zone.center().x - g_t.size().x * 0.5 + dx, zone.center().y - 22.0 * p), g_t, teinte(super::MUTED, alpha));
            let g_s = galley(ui, sous, 11.5, teinte(super::FAINT, alpha));
            peintre.galley(pos2(zone.center().x - g_s.size().x * 0.5 + dx, zone.center().y + 4.0 * p), g_s.clone(), teinte(super::FAINT, alpha));
        }
        return;
    }
    for (i, ligne) in lignes.iter().enumerate() {
        let y = zone.top() + i as f32 * HAUTEUR_LIGNE * p + dx * 0.0; // le décalage est horizontal seul.
        let x_dx = zone.left() + 12.0 * p + dx;
        let row = Rect::from_min_size(pos2(zone.left(), y), vec2(zone.width(), HAUTEUR_LIGNE * p));
        if survolee == Some(i) {
            peintre.rect_filled(row, CornerRadius::same((10.0 * p).round() as u8), teinte(super::P2, alpha));
        }
        let cy = y + HAUTEUR_LIGNE * p * 0.5;
        // Projection vers un type uniforme : les deux pages « conteneur » (initiatives/épics)
        // partagent exactement le même rendu — seule la coupe du titre diffère.
        let (id_ligne, titre_ligne, finis_ligne, total_ligne, est_racine) = match ligne {
            LignePeinte::Init(l) => (l.id, l.titre.clone(), l.finis, l.total, true),
            LignePeinte::Epic(l) => (l.id, l.titre.clone(), l.finis, l.total, false),
            LignePeinte::Story(_) | LignePeinte::Vide(_, _) => {
                peindre_ligne_feuille(ui, peintre, ligne, zone, x_dx, cy, alpha);
                continue;
            }
        };
        {
            // Colonne numéro (id), titre, compteurs « n/m ✓ » ou état vide, chevron.
            let id_txt = id_ligne.to_string();
            let g_id = galley(ui, &id_txt, 11.0, teinte(super::FAINT, alpha));
            peintre.galley(pos2(x_dx, cy - g_id.size().y * 0.5), g_id.clone(), teinte(super::FAINT, alpha));
            let x_titre = x_dx + 30.0 * p;
            let titre_coupe = couper(&titre_ligne, if est_racine { 64 } else { 58 });
            let couleur_titre = if survolee == Some(i) { teinte(super::ACCENT, alpha) } else { teinte(super::TEXT, alpha) };
            let g_t = galley(ui, &titre_coupe, 13.0, couleur_titre);
            peintre.galley(pos2(x_titre, cy - g_t.size().y * 0.5), g_t.clone(), couleur_titre);

            if total_ligne == 0 {
                let etiquette = if est_racine { "à découper" } else { "vide" };
                let g_c = galley(ui, etiquette, 11.0, teinte(super::FAINT, alpha));
                peintre.galley(pos2(zone.right() - 46.0 * p - g_c.size().x + 24.0 * p, cy - g_c.size().y * 0.5), g_c.clone(), teinte(super::FAINT, alpha));
            } else {
                let complet = finis_ligne == total_ligne;
                let couleur_compte = if complet { super::GREEN } else { super::MUTED };
                let g_c = galley(ui, &format!("{finis_ligne}/{total_ligne} ✓"), 11.0, teinte(couleur_compte, alpha));
                peintre.galley(pos2(zone.right() - 46.0 * p - g_c.size().x + 24.0 * p, cy - g_c.size().y * 0.5), g_c.clone(), teinte(couleur_compte, alpha));
            }
            let g_chev = galley(ui, "›", 13.0, teinte(super::FAINT, alpha));
            peintre.galley(pos2(zone.right() - 24.0 * p, cy - g_chev.size().y * 0.5), g_chev.clone(), teinte(super::FAINT, alpha));
        }
    }
}

/// Ligne « story » — les conteneurs sont traités dans `peindre_page` ; un état Vide ne passe
/// jamais ici (la page mono-Vide est peinte centrée en amont).
fn peindre_ligne_feuille(ui: &egui::Ui, peintre: &mut egui::Painter, ligne: &LignePeinte, zone: Rect, x_dx: f32, cy: f32, alpha: f32) {
    let p = ui.pixels_per_point();
    if let LignePeinte::Story(s) = ligne {
        {
                // Libellé de type en petites capitales espacées (comp `.etypo`), titre, chip état.
                let g_type = galley(ui, &s.libelle_type.to_uppercase(), 9.5, teinte(super::FAINT, alpha));
                peintre.galley(pos2(x_dx + 14.0 * p, cy - g_type.size().y * 0.5), g_type.clone(), teinte(super::FAINT, alpha));
                let x_titre = x_dx + 70.0 * p;
                let titre_coupe = couper(&s.titre, 62);
                let g_t = galley(ui, &titre_coupe, 13.0, teinte(super::TEXT, alpha));
                peintre.galley(pos2(x_titre, cy - g_t.size().y * 0.5), g_t.clone(), teinte(super::TEXT, alpha));

                let libelle = libelle_etat(s.etat);
                let couleur = teinte(couleur_etat(s.etat), alpha);
                let g_chip = galley(ui, libelle, 10.0, couleur);
                let chip = Rect::from_center_size(
                    pos2(zone.right() - 24.0 * p - g_chip.size().x * 0.5 - 9.0 * p, cy),
                    vec2(g_chip.size().x + 18.0 * p, 19.0 * p),
                );
                peintre.rect_filled(chip, CornerRadius::same((9.0 * p).round() as u8), fond_etat(s.etat));
                peintre.galley(
                    pos2(chip.center().x - g_chip.size().x * 0.5, chip.center().y - g_chip.size().y * 0.5),
                    g_chip,
                    couleur,
                );
        }
    }
}

// --- Tests unitaires : lignes PURES de la matrice gelée du plan --------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use bmad_core::{Epic, Initiative, TicketEntry, TicketTree};

    fn arbres_test() -> ArbresDisque {
        let arbre = TicketTree {
            initiatives: vec![
                Initiative {
                    id: 1,
                    slug: "alpha".into(),
                    title: "Initiative alpha".into(),
                    epics: vec![Epic {
                        id: 2,
                        slug: "epic-un".into(),
                        title: "Épic un".into(),
                        description: String::new(),
                        entries: vec![
                            TicketEntry { id: 1, kind: TicketKind::Story, title: "Fait".into(), covers: vec![], plan_status: Some("done".into()), plan_chemin: None, state: TicketState::Done },
                            TicketEntry { id: 2, kind: TicketKind::Story, title: "En cours".into(), covers: vec![], plan_status: Some("in-progress".into()), plan_chemin: None, state: TicketState::InProgress },
                        ],
                    }],
                },
                Initiative { id: 3, slug: "beta".into(), title: "Initiative beta non découpée".into(), epics: vec![] },
            ],
        };
        ArbresDisque::Ok(vec![ProgrammeArbre { arbre }])
    }

    /// E04-REQ-02 / D2 — le vocabulaire des chips est EXACTEMENT celui de tickets.py.
    #[test]
    fn libelle_etat_vocabulaire_board_exact() {
        assert_eq!(libelle_etat(TicketState::Backlog), "Backlog");
        assert_eq!(libelle_etat(TicketState::InProgress), "In Progress");
        assert_eq!(libelle_etat(TicketState::Review), "Review");
        assert_eq!(libelle_etat(TicketState::Done), "Done");
        assert_eq!(libelle_etat(TicketState::Dropped), "Dropped");
    }

    /// E04-REQ-02 / D5 — navigation : aller (initiatives→épics→stories) et retour un niveau à la
    /// fois ; direction du glissement inversée au retour ; clic sur le niveau courant = no-op.
    #[test]
    fn navigation_aller_retour_et_directions() {
        let t0 = Instant::now();
        let mut etat = EtatSprint::default();
        assert_eq!(etat.niveau, Niveau::Racine);

        etat.aller(Niveau::Epics { init_id: 1 }, t0);
        assert_eq!(etat.niveau, Niveau::Epics { init_id: 1 });
        assert!(!etat.en_mouvement(t0 + std::time::Duration::from_secs(9)), "transit déjà expiré");

        etat.aller(Niveau::Stories { init_id: 1, epic_id: 2 }, t0);
        let en_cours = etat.progression(t0).unwrap();
        assert!(en_cours.abs() < 1e-6, "au tout début du glissement, factor ~nul (obtenu {en_cours})");
        assert!(etat.en_mouvement(t0 + std::time::Duration::from_millis(150)));

        // Retour via le fil : un seul niveau remonte, et le sens s'inverse.
        let tarde = t0 + std::time::Duration::from_secs(9);
        etat.aller(Niveau::Epics { init_id: 1 }, tarde);
        assert_eq!(etat.niveau, Niveau::Epics { init_id: 1 });
        // Clic sur le niveau courant UNE FOIS le transit consommé (au-delà de .3 s) : no-op strict.
        etat.nettoyer(tarde + std::time::Duration::from_millis(500));
        etat.aller(Niveau::Epics { init_id: 1 }, tarde + std::time::Duration::from_millis(600));
        assert!(etat.niveau_de_depart().is_none(), "no-op = aucun transit parasite");

        // Racine : profondeur décroissante ⇒ retour.
        etat.aller(Niveau::Racine, tarde + std::time::Duration::from_millis(2));
        assert_eq!(etat.niveau, Niveau::Racine);
    }

    /// Bornes exactes du tween .3 s (même discipline que facteur_glissement_bornes_exactes D1).
    #[test]
    fn progression_bornes_exactes() {
        let t0 = Instant::now();
        let mut etat = EtatSprint::default();
        etat.aller(Niveau::Epics { init_id: 7 }, t0);
        assert!(etat.progression(t0).unwrap().abs() < 1e-6, "départ : factor ~nul");
        let apres = t0 + std::time::Duration::from_secs(1);
        assert!((1.0 - etat.progression(apres).unwrap()).abs() < 1e-6, "au-delà de .3 s : pose finale");
        etat.nettoyer(apres);
        assert!(etat.niveau_de_depart().is_none(), "nettoyage = transit consommé");
    }

    /// E04-REQ-02 / D5 — projections : compteurs « finis/total », initiative non découpée, id
    /// introuvable après édition disque (None), dégradation typée Erreur.
    #[test]
    fn projections_compteurs_vide_et_introuvables() {
        let arbres = arbres_test();

        let inits = lignes_initiatives(&arbres);
        assert_eq!(inits.len(), 2);
        assert_eq!((inits[0].finis, inits[0].total), (1, 2));
        assert_eq!(inits[1].total, 0, "initiative non découpée = total 0 → « à découper »");

        let epics = lignes_epics(&arbres, 1).unwrap();
        assert_eq!((epics[0].finis, epics[0].total), (1, 2));
        assert!(lignes_epics(&arbres, 99).is_none(), "id disparu du disque = None (jamais un fantôme)");

        let stories = lignes_stories(&arbres, 1, 2).unwrap();
        assert_eq!(stories.len(), 2);
        assert_eq!(libelle_etat(stories[0].etat), "Done");
        assert_eq!(libelle_etat(stories[1].etat), "In Progress");
        assert_eq!(stories[0].libelle_type, "story");

        assert_eq!(arbres.total_stories(), 2);
    }

    // --- charger_arbres : découverte, dégradation honnête, INV-3 (double-read disque) --------

    struct ArbreTemporaire(std::path::PathBuf);
    impl Drop for ArbreTemporaire {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn fixture(racine: &std::path::Path, titre_init: &str) {
        use std::fs;
        // program-alpha : initiative 1 (épic + deux stories dont une « done » via plan joint),
        // plus l'initiative 3 sans arborescence (cas réel du repo).
        let base = racine.join("_bmad-output").join("program-alpha");
        fs::create_dir_all(base.join("tickets")).unwrap();
        fs::write(
            base.join("tickets").join("tickets.toml"),
            format!("[[initiative]]\nid = 1\nslug = \"init-alpha\"\ntitle = \"{titre_init}\"\n\n[[initiative]]\nid = 3\nslug = \"init-trois\"\ntitle = \"Non découpée\"\n"),
        ).unwrap();
        fs::create_dir_all(base.join("tickets").join("init-alpha").join("tickets").join("epic-uno").join("tickets")).unwrap();
        fs::write(
            base.join("tickets").join("init-alpha").join("tickets").join("tickets.toml"),
            "[[epic]]\nid = 1\nslug = \"epic-uno\"\ntitle = \"Épic un\"\n",
        ).unwrap();
        let dir_entries = base.join("tickets").join("init-alpha").join("tickets").join("epic-uno").join("tickets");
        fs::write(
            dir_entries.join("tickets.toml"),
            "[[entry]]\nid = 1\ntype = \"story\"\ntitle = \"Story faite\"\n\n[[entry]]\nid = 2\ntype = \"story\"\ntitle = \"Story backlog\"\n",
        ).unwrap();
        fs::write(
            dir_entries.join("story-faite-plan.md"),
            "---\nticket: 1\nstatus: done\n---\n\ncorps du plan.\n",
        ).unwrap();
        // Bruit : un dossier program-* SANS tickets/ et un dossier non-programme → ignorés.
        fs::create_dir_all(racine.join("_bmad-output").join("program-sans-arbre")).unwrap();
        fs::create_dir_all(racine.join("_bmad-output").join("documentation")).unwrap();
    }

    #[test]
    fn charger_arbres_decouvre_ignore_le_bruit_et_porte_les_etats() {
        let tmp = std::env::temp_dir().join(format!("tickets-view-test-{}", std::process::id()));
        let _garde = ArbreTemporaire(tmp.clone());
        fixture(&tmp, "Initiative alpha");

        match charger_arbres(&tmp) {
            ArbresDisque::Ok(ps) => {
                assert_eq!(ps.len(), 1, "seul program-alpha a un tickets/ — le reste est ignoré");
                let inits = lignes_initiatives(&ArbresDisque::Ok(ps));
                assert_eq!(inits.len(), 2);
                assert_eq!((inits[0].finis, inits[0].total), (1, 2), "plan joint done → Done dans le compte");
                assert_eq!(inits[1].total, 0);
            }
            autre => panic!("attendu Ok, obtenu {:?}", autres_variante(&autre)),
        }
    }

    #[test]
    fn charger_arbres_racine_absente_est_erreur_typee_localisee() {
        let tmp = std::env::temp_dir().join(format!("tickets-view-absent-{}", std::process::id()));
        match charger_arbres(&tmp) {
            ArbresDisque::Erreur(TreeError::Io { path, source }) => {
                assert!(path.ends_with("_bmad-output"), "l'erreur porte son chemin : {}", path.display());
                assert_eq!(source.kind(), std::io::ErrorKind::NotFound);
            }
            autre => panic!("D4 frozen : racine absente = erreur typée localisée, obtenu {:?}", autres_variante(&autre)),
        }
    }

    #[test]
    fn charger_arbres_erreur_typee_localisee() {
        let tmp = std::env::temp_dir().join(format!("tickets-view-err-{}", std::process::id()));
        let _garde = ArbreTemporaire(tmp.clone());
        let base = tmp.join("_bmad-output").join("program-casse");
        std::fs::create_dir_all(base.join("tickets")).unwrap();
        // [[initiative]] sans id → ChampRequisManquant portant le chemin du fichier fautif.
        std::fs::write(
            base.join("tickets").join("tickets.toml"),
            "[[initiative]]\nslug = \"sans-id\"\ntitle = \"Sans id\"\n",
        ).unwrap();
        match charger_arbres(&tmp) {
            ArbresDisque::Erreur(TreeError::ChampRequisManquant { fichier, cle }) => {
                assert_eq!(cle, "id");
                assert!(fichier.ends_with("tickets.toml"), "la cause porte son chemin : {}", fichier.display());
            }
            autre => panic!("attendu Erreur typée, obtenu {:?}", autres_variante(&autre)),
        }
    }

    /// INV-3 / SNAPSHOT_EDIT_VIVANT au niveau des données : deux prises disque autour d'une
    /// édition voient chacune la vérité de l'instant — aucun état conservé entre appels.
    #[test]
    fn inv3_deux_prises_autour_d_une_edition() {
        let tmp = std::env::temp_dir().join(format!("tickets-view-inv3-{}", std::process::id()));
        let _garde = ArbreTemporaire(tmp.clone());
        fixture(&tmp, "Titre avant édition");

        let avant = charger_arbres(&tmp);
        assert_eq!(lignes_initiatives(&avant)[0].titre, "Titre avant édition");

        // Édition sur disque entre les deux prises (ce que le watcher vN recompute ensuite).
        let chemin = tmp.join("_bmad-output").join("program-alpha").join("tickets").join("tickets.toml");
        let contenu = std::fs::read_to_string(&chemin).unwrap().replace("Titre avant édition", "Titre APRÈS édition");
        std::fs::write(&chemin, contenu).unwrap();

        let apres = charger_arbres(&tmp);
        assert_eq!(lignes_initiatives(&apres)[0].titre, "Titre APRÈS édition", "chaque prise reflète le disque de l'instant");
    }

    fn autres_variante(a: &ArbresDisque) -> &'static str {
        match a {
            ArbresDisque::Ok(_) => "Ok",
            ArbresDisque::Erreur(_) => "Erreur",
        }
    }
}