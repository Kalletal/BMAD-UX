//! Backlog 16 — panneau projet : ouvrir / créer / clôturer. Navigateur d'arborescence MAISON en
//! egui (décision 5 du coaching John 2026-12-17 — jamais un dialog OS) au comp validé Gilles
//! 2026-12-18 (`mockups/modal-ouverture-projet.html`) : panneau flottant ~640 px SANS TITRE
//! (breadcrumb première ligne), arborescence moderne (chevrons pivotants, guides 1 px, pastilles
//! hover/sélection accent translucide, icônes dossier en trait, lignes 32 px — dossiers seuls à
//! l'écran), création en ligne « ＋ Nouveau dossier », pied chemin mono FAINT + « Ouvrir ce
//! dossier » fantôme / « Créer le projet ici » accent.
//!
//! Contrats : EXPERIENCE.md « Panneau projet — ouvrir / clôturer » + story backlog 16
//! (REQ-04..REQ-19, REQ-25) + décisions Gilles 2026-12-27 (clavier, ordre Tab, mémoire gagne).
//! Discipline du module (E03) : la SÉMANTIQUE (modèle d'arbre, navigation, validation de
//! création, miettes) vit dans des fonctions/méthodes PURES testées ; `peindre_panneau_projet`
//! ne fait que peindre cet état avec les idiomes validés au gate P1.
//!
//! INV-3 : l'arborescence est lue du disque (readdir par répertoire, cache de session invalidé
//! à chaque dépliage), jamais recopiée dans un store interne. INV-2 : dossier vide tagué
//! « (vide) », dossier illisible tagué « (illisible) », erreurs de création typées — rien
//! d'inventé, jamais de faux état.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use egui::{pos2, Color32, CornerRadius, Id, Rect, Sense, Stroke};

// --- Tokens du comp (`modal-ouverture-projet.html`) -----------------------------------------------

/// Largeur contractuelle du panneau (comp `.modal{width:640px}`) — REQ-04 « flotte ~640 px ».
pub const LARGEUR: f32 = 640.0;
/// Sections du panneau (hauteurs du comp) : breadcrumb 36 + toolbar 45 + liste 264 + pied 58.
const H_BASCULE: f32 = 36.0; // `.crumbs{padding:9px 42px 9px 14px}` + bordure basse.
const H_TOOLBAR: f32 = 45.0; // `.nav-toolbar{padding:9px 14px}` + bouton 26 + bordure basse.
const H_LISTE: f32 = 264.0; // `.rows{height:256px;padding:4px 0}`.
const H_PIED: f32 = 58.0; // `.m-foot{padding:12px 14px}` + boutons 32 + bordure haute.
/// Hauteur de gabarit = somme des sections du comp (le plan ne fixe que la largeur ~640 px ;
/// la hauteur découne du comp section par section — Design Notes du plan).
pub const HAUTEUR: f32 = H_BASCULE + H_TOOLBAR + H_LISTE + H_PIED;

/// Ligne d'arborescence (comp `.row.t-row{height:32px}`).
const H_LIGNE: f32 = 32.0;
/// Marge verticale 1 px par côté (comp `.row.t-row{margin:1px 8px}`) — sépare les pastilles
/// voisines : le bandeau hover d'une ligne ne doit jamais toucher ni chevaucher le bandeau de
/// sélection ni son anneau de focus 2 px (chevauchement signalé par Gilles 2026-12-27).
const MARGE_LIGNE: f32 = 1.0;
/// Pas d'une ligne d'arborescence = bande 32 px + marges 2×1 px (comp).
const PAS_LIGNE: f32 = H_LIGNE + 2.0 * MARGE_LIGNE;
/// Ligne de création en ligne (comp `.new-input{height:36px}`) et ligne d'erreur (`.row{height:36px}`).
const H_SAISIE: f32 = 36.0;
/// Cellule de guide d'indentation (comp `.gd{width:16px}` — trait 1 px à left:8px).
const LARGEUR_GUIDE: f32 = 16.0;
/// Case du twisty (comp `.t-twist{width:20px;height:30px}`).
const LARGEUR_TWISTY: f32 = 20.0;
/// Rotation complète du chevron au dépliage (comp `.t-twist.open svg{transform:rotate(90deg)}`).
const TWISTY_PLEIN_DEG: f32 = 90.0;
/// Durée du pivot du chevron (comp `transition:transform .16s ease`).
const TWISTY_S: f32 = 0.16;

// Couleurs du comp non portées par DESIGN.md — composition avec les tokens existants (même
// arbitrage documenté que RISK/RED côté catalogue) : le rouge foncé destructif existe déjà
// (`CLOSE_HOVER_BG/TEXT` = `--err-bg/--err-tx` du comp), le « #2a303c » du hover toolbar est un
// P2 éclairci, la sélection est l'accent translucide du comp (`.14`). Translucides en FONCTIONS
// (idiome `rail::softacc`) : `from_rgba_unmultiplied` n'est pas const dans ecolor 0.31.
fn selection_fond() -> Color32 {
    Color32::from_rgba_unmultiplied(0x5a, 0xa2, 0xff, 36) // comp `.sel{background:rgba(90,162,255,.14)}`
}
fn hover_twisty() -> Color32 {
    Color32::from_rgba_unmultiplied(0xe8, 0xeb, 0xf0, 18) // comp `.t-twist:hover`
}

/// Éclaircissement multiplicatif aux canaux bornés à 255 (comp `filter:brightness(1.08)` du
/// bouton-primary) — `gamma_multiply` d'ecolor n'est pas utilisé : il déborde sur 255.
fn eclaircir(c: Color32, facteur: f32) -> Color32 {
    let ch = |v: u8| (v as f32 * facteur).min(255.0).round() as u8;
    Color32::from_rgb(ch(c.r()), ch(c.g()), ch(c.b()))
}
const TOOLBAR_HOVER_BG: Color32 = Color32::from_rgb(0x2a, 0x30, 0x3c); // comp `.btn-newdir:hover`
const ERREUR_ICONE: Color32 = Color32::from_rgb(0xc9, 0x6a, 0x6a); // comp `.error-row .dir-ico`
const PRIMAIRE_TEXTE: Color32 = Color32::from_rgb(0x0c, 0x15, 0x24); // comp `.btn-primary{color:#0c1524}`

// --- Wording FIGÉ (comp validé + microcopy validée Gilles 2026-12-27) --------------------------------

/// Geste principal accent (comp `.btn-primary`) — REQ-16.
pub const W_CREER_LE_PROJET_ICI: &str = "Créer le projet ici";
/// Geste secondaire fantôme (comp `.btn-ghost`) — REQ-18.
pub const W_OUVRIR_CE_DOSSIER: &str = "Ouvrir ce dossier";
/// Bouton titlebar (comp `.tb-close`) — REQ-21.
pub const W_CLOTURER_LE_PROJET: &str = "Clôturer le projet";
/// Tag dossier vide (comp `(vide)`) — REQ-09.
pub const W_VIDE: &str = "(vide)";
/// Tag dossier illisible — trou tracé : le comp ne couvre pas EACCES à la lecture ; INV-2 exige
/// l'honnêteté, le tag tient le même emplacement visuel que « (vide) » (Design Notes du plan).
pub const W_ILLISIBLE: &str = "(illisible)";
/// Nom pré-rempli du champ de création — le comp portait `value="nouveau-dossier"`, mais
/// décision Gilles 2026-12-27 : AUCUN tiré entre « nouveau » et « dossier » (la valeur du comp
/// cède pour ce wording) ET majuscule à « Nouveau » (demande Gilles 2026-12-27).
pub const W_NOM_DEFAUT: &str = "Nouveau dossier";
/// Indice du champ de création (comp `.new-input .ok`).
pub const W_INDICE_CREATION: &str = "Entrée : créer · Échap : annuler";
/// Erreur typée — nom vide (comp `errLine='Nom de dossier vide.'`).
pub const W_NOM_VIDE: &str = "Nom de dossier vide.";
/// Légende neutre derrière le panneau bloquant (D2, microcopy validée Gilles 2026-12-27 — seul
/// wording neuf de la story) : peinte par le shell dans la zone contenu du cockpit.
pub const W_AUCUN_PROJET_OUVERT: &str = "Aucun projet ouvert — choisissez un dossier";

/// Wording d'erreur de création hors des trois cas contractés (REQ-14 nomme vide/collision/
/// droits ; les autres causes IO portent la cause typée — INV-2, jamais un faux « vide »).
fn erreur_creation(nom: &str, cause: &std::io::Error) -> String {
    use std::io::ErrorKind;
    match cause.kind() {
        ErrorKind::AlreadyExists => format!("« {nom} » existe déjà dans ce dossier."),
        ErrorKind::PermissionDenied => format!("Droits refusés pour créer « {nom} »."),
        _ => format!("Création impossible — {cause}."),
    }
}

// --- Modèle (pur, testé) ---------------------------------------------------------------------------

/// Mode du panneau (contrat EXPERIENCE « Modes »).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mode {
    /// Premier lancement — STRICTEMENT bloquant : ni ✕ ni Échap interne, backdrop inerte ;
    /// seule sortie le bouton fenêtre de la titlebar (REQ-03). La validation converge toujours
    /// vers une ouverture (tout dossier vaut root).
    Bloquant,
    /// En session (« Clôturer le projet ») : ✕/Échap disponibles — annuler préserve le projet
    /// chargé et son contexte (REQ-23/24). La mémoire du root a déjà été effacée au clic.
    Cloturer,
}

/// Zone de focus clavier du panneau — stops LOCAUX au panneau (le cycle Tab global reste
/// inchangé ; décision Gilles 2026-12-27 : ordre gauche→droite du pied).
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum ZoneFocus {
    /// Arborescence — focus par défaut à l'ouverture (↑↓/Entrée).
    #[default]
    Arbre,
    /// « Ouvrir ce dossier » (fantôme) — reçoit le focus d'abord dans le pied.
    BoutonOuvrir,
    /// « Créer le projet ici » (accent).
    BoutonCreer,
}

impl ZoneFocus {
    /// Tab local : Arbre → Ouvrir → Créer → Arbre (ordre gauche→droite du comp + décision
    /// 2026-12-27). Pur et testé.
    pub fn suivant(&self) -> ZoneFocus {
        match self {
            ZoneFocus::Arbre => ZoneFocus::BoutonOuvrir,
            ZoneFocus::BoutonOuvrir => ZoneFocus::BoutonCreer,
            ZoneFocus::BoutonCreer => ZoneFocus::Arbre,
        }
    }
}

/// Lecture d'un répertoire (cache de session — INV-3 : relu du disque à chaque dépliage).
#[derive(Clone, Debug, PartialEq)]
pub struct DossierLu {
    /// Sous-dossiers triés par nom (ordre déterministe, idiome `scan_skills_dir`). Dossiers
    /// SEULS : les fichiers ne sont jamais à l'écran (verdict comp Gilles 2026-12-18).
    pub sous_dossiers: Vec<String>,
    /// Vrai si le répertoire ne contient AUCUNE entrée (fichiers compris) — le tag « (vide) »
    /// REQ-09 ne ment jamais (INV-2) : un dossier avec fichiers mais sans sous-dossier n'est
    /// pas « vide », il est simplement sans rien à dérouler (dossiers seuls à l'écran).
    pub vide: bool,
    /// Cause de lecture typée (EACCES…) — tag « (illisible) », jamais un faux vide.
    pub erreur: Option<String>,
}

/// Une ligne rendue de l'arborescence (fenêtrage REQ-06 : seules les lignes visibles sont
/// peintes — le modèle aplati ne couvre QUE les sous-arbres dépliés, jamais l'arbre entier).
#[derive(Clone, Debug, PartialEq)]
pub struct LigneArbre {
    pub chemin: PathBuf,
    pub nom: String,
    pub profondeur: usize,
    /// Le dossier a au moins un sous-dossier → twisty cliquable (dossiers seuls : un dossier
    /// sans sous-dossier n'a rien à dérouler, pas de twisty).
    pub a_enfants: bool,
    pub deplie: bool,
    pub tag: Option<TagLigne>,
}

/// Tag discret en bout de ligne (REQ-09).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TagLigne {
    Vide,
    Illisible,
}

/// Création en ligne (REQ-12) : champ nommé ouvert sur la liste. Décision Gilles 2026-12-27 :
/// l'édition se fait EN PLACE dans le sous-dossier choisi (juste après sa ligne), plus jamais
/// pinnée à la racine — la tête de liste du comp `.new-input` ne reste que pour une création à
/// `$HOME` (sans sélection).
#[derive(Clone, Debug)]
pub struct Creation {
    pub nom: String,
    /// Le focus egui du champ a été demandé (une fois, à l'ouverture — pas à chaque frame).
    pub focus_pris: bool,
}

/// E15 S1 (AD-36 cas B) — état de la fenêtre de confirmation « dossier non vide » : ouverte
/// APRÈS un prévol cas B (dossier non vide sans projet BMAD). La variante de copy se déduit de
/// `payloads` : vide = variante 1 (rien à remplacer), sinon variante 2 (payloads nommés — le
/// comp `modal-confirmation-dossier-non-vide.html` fige les deux textes).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Confirmation {
    /// Chemins payload déjà présents qui seront supprimés puis réinstallés (`.agents/`, `_bmad/`) —
    /// triés (ordre déterministe de la copy).
    pub payloads: Vec<String>,
}

/// E15 S1/S2 (seam 4 arch-epic) — état d'installation du bouton « Créer le projet ici ».
/// Contrat S2 câblé : `Echec` est un état À PART ENTIÈRE des quatre d'EXPERIENCE.md (« Échec :
/// ligne d'erreur typée … plus bouton « Réessayer » (idiome Réglages), panneau intact ») — le
/// bouton n'est peint QUE là. L'échec du worker (`Err`) et sa mort (`Disconnected`) retombent
/// tous deux ici : rien n'a été posé, relançable (INV-2 — jamais d'« Installation… » figé).
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum EtatInstallation {
    #[default]
    Repos,
    /// Thread worker en vol (AD-35) : bouton désactivé pulsé « Installation… », pied désactivé.
    Occupe,
    /// E15 S2 (INV-2) — échec typé : ligne REQ-14 + bouton « Réessayer » (cycle COMPLET rejoué
    /// sur le root pinné, REQ-05b). Tout geste de sélection efface l'état (→ Repos) : la cible
    /// pinnée de la relance devient inatteignable (matrice INV-2).
    Echec(String),
}

/// E15 S2 (EXPERIENCE.md « Échec ») — bouton de relance dédié : copy FIGÉE,idiome Réglages.
pub const W_REESSAYER: &str = "Réessayer";

/// Wording FIGÉ de l'état occupé (comp `.btn-primary.busy` + EXPERIENCE.md « Installation à la
/// création ») — repris tels quels, contrat gagné.
pub const W_INSTALLATION_EN_COURS: &str = "Installation…";
/// Bouton unique de la confirmation (décision Gilles : « un bouton ok » — comp `.btn-ok`).
pub const W_CONFIRMATION_OK: &str = "OK";
/// Indice clavier de la confirmation (comp `.c-hint`).
pub const W_CONFIRMATION_INDICE: &str = "Entrée : installer · Échap : annuler";

/// Copy FIGÉE variante 1 du comp (rien à remplacer — `modal-confirmation-dossier-non-vide.html`).
pub const W_CONFIRMATION_V1: &str =
    "Ce dossier contient déjà des fichiers. BMAD sera installé à l'intérieur, à côté — rien d'existant ne sera touché.";

/// Copy de la confirmation — variante 2 du comp quand des payloads existent (`.agents/` et
/// `_bmad/` nommés, annoncés supprimés puis réinstallés proprement), variante 1 sinon.
/// TROU TRACÉ : le comp ne couvre qu'un SEUL payload absent — l'adaptation grammaticale au singulier
/// (« Il sera supprimé ») est la seule liberté prise, consignée en Design Notes du plan.
pub fn texte_confirmation(payloads: &[String]) -> String {
    if payloads.is_empty() {
        return W_CONFIRMATION_V1.to_owned();
    }
    let noms: Vec<String> = payloads
        .iter()
        .map(|p| format!("`{p}`"))
        .collect();
    let listes = match noms.len() {
        1 => noms[0].clone(),
        _ => format!("{} et {}", noms[0], noms[noms.len() - 1]),
    };
    if payloads.len() == 1 {
        format!("Ce dossier contient déjà {listes}, sans projet BMAD complet. Il sera supprimé puis réinstallé proprement.")
    } else {
        format!("Ce dossier contient déjà {listes}, sans projet BMAD complet. Ils seront supprimés puis réinstallés proprement.")
    }
}

/// État complet du panneau — porté par l'app (idiome des états de couches : la sémantique vit
/// ici, le shell ne fait que câbler).
#[derive(Debug)]
pub struct EtatPanneauProjet {
    pub mode: Mode,
    /// D3 — enracinement : premier niveau = dossiers de `$HOME`, miettes depuis `$HOME`, aucune
    /// navigation au-dessus. Les projets hors `$HOME` sont hors de portée par conception.
    pub home: PathBuf,
    /// Dossier sélectionné comme root candidat (REQ-07 : le clic sélectionne, ne navigue pas).
    pub selection: Option<PathBuf>,
    /// Répertoires dépliés (twisty ou twisty-Entrée).
    pub deploies: HashSet<PathBuf>,
    /// Cache de session des readdir — invalidé à CHAQUE dépliage (fraîcheur INV-3 : « re-readdir
    /// à chaque dépliage », Design Notes du plan).
    pub cache: HashMap<PathBuf, DossierLu>,
    /// Instant du dernier basculement dépliage/repli par dossier — échantillonne le pivot .16 s
    /// du chevron en immediate-mode (jamais de timer caché).
    pub anims: HashMap<PathBuf, std::time::Instant>,
    pub creation: Option<Creation>,
    /// E15 S1 (AD-36 cas B) — fenêtre de confirmation « dossier non vide » ouverte ; `None` =
    /// fermée. Posée par le shell APRÈS classification du prévol cas B (la sémantique vit ici).
    pub confirmation: Option<Confirmation>,
    /// E15 S1 — état d'installation (occupé = thread worker en vol, AD-35).
    pub installation: EtatInstallation,
    /// Ligne d'erreur typée visible (REQ-14) — panneau intact, jamais de dialog OS.
    pub erreur: Option<String>,
    pub focus: ZoneFocus,
    /// Offset vertical de la zone liste (points), clampé à chaque frame (idiome catalogue).
    pub scroll: f32,
    /// Backlog 16 — gestes remontés par le DERNIER frame peint, drainés par le shell en tête du
    /// frame suivant (`std::mem::take` — idiom `pending_*`) : le shell déstructure `self` APRÈS
    /// la peinture, les gestes ne peuvent plus y être routés directement. La peinture reste un
    /// retour pur ; le routage (ouvrir/créer/annuler) est le travail du shell.
    pub gestes: GestesPanneauProjet,
}

impl EtatPanneauProjet {
    /// Nouveau panneau. `racine_courante` : en mode [`Mode::Cloturer`], le projet chargé —
    /// si elle vaut sous `$HOME`, elle est dépliée et sélectionnée d'office (le comp ouvre le
    /// mode Clôturer sur le projet courant). `None` (ou hors `$HOME`) → `$HOME` sans sélection.
    pub fn nouveau(mode: Mode, racine_courante: Option<&Path>) -> Self {
        // D3 — enracinement à $HOME. HOME absent (cas dégénéré Linux desktop) : repli cwd,
        // tracé ici — le contrat D3 présuppose un home par utilisateur.
        let home = std::env::var_os("HOME")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from("/")));
        let mut etat = Self {
            mode,
            home,
            selection: None,
            deploies: HashSet::new(),
            cache: HashMap::new(),
            anims: HashMap::new(),
            creation: None,
            confirmation: None,
            installation: EtatInstallation::default(),
            erreur: None,
            focus: ZoneFocus::default(),
            scroll: 0.0,
            gestes: GestesPanneauProjet::default(),
        };
        if mode == Mode::Cloturer {
            if let Some(racine) = racine_courante {
                if let Some(cible) = sous_arbre(racine, &etat.home) {
                    etat.deplier_chaine(cible);
                    etat.selection = Some(cible.to_path_buf());
                }
            }
        }
        etat
    }

    /// Lecture d'un répertoire : cache de session d'abord, readdir du disque sinon (INV-3).
    /// Les erreurs de lecture sont portées typées (jamais un faux vide — INV-2).
    pub fn lire(&mut self, chemin: &Path) -> DossierLu {
        if let Some(lu) = self.cache.get(chemin) {
            return lu.clone();
        }
        let lu = lire_dossier(chemin);
        self.cache.insert(chemin.to_path_buf(), lu.clone());
        lu
    }

    /// Déplie un répertoire : fraîcheur INV-3 — le cache du dossier est invalidé (re-readdir à
    /// CHAQUE dépliage) et l'instant du basculement horodate le pivot du chevron.
    pub fn deplier(&mut self, chemin: &Path) {
        self.cache.remove(chemin);
        self.deploies.insert(chemin.to_path_buf());
        self.anims.insert(chemin.to_path_buf(), std::time::Instant::now());
    }

    /// Replie — le cache est CONSERVÉ (seul le dépliage re-read, Design Notes du plan).
    pub fn replier(&mut self, chemin: &Path) {
        self.deploies.remove(chemin);
        self.anims.insert(chemin.to_path_buf(), std::time::Instant::now());
    }

    /// Bascule twisty (clic ou clavier) — replie si déjà déplié, sinon déplie (fraîcheur).
    pub fn basculer(&mut self, chemin: &Path) {
        if self.deploies.contains(chemin) {
            self.replier(chemin);
        } else {
            self.deplier(chemin);
        }
    }

    /// Déplie toute la chaîne d'ancêtres stricts d'un dossier (jusqu'à `$HOME` exclu) — la
    /// sélection par miette garantit une ligne VISIBLE (REQ-08 honnête).
    fn deplier_chaine(&mut self, cible: &Path) {
        if cible == &self.home {
            return; // la base elle-même (D3) n'a pas d'ancêtre à déplier.
        }
        let mut courant = cible.parent();
        while let Some(d) = courant {
            if d == self.home {
                break;
            }
            self.deploies.insert(d.to_path_buf());
            self.anims.entry(d.to_path_buf()).or_insert_with(std::time::Instant::now);
            courant = d.parent();
        }
    }

    /// Arbre aplati des lignes à afficher — preorder, ordre alphabétique, SOUS-ARBRES DÉPLIÉS
    /// SEULEMENT (REQ-06 : jamais l'arbre entier). Chaque ligne est lue (cache) pour son twisty
    /// et son tag — borné aux lignes dépliées/visibles, jamais un parcours récursif complet.
    pub fn lignes(&mut self) -> Vec<LigneArbre> {
        let mut lignes: Vec<LigneArbre> = Vec::new();
        // Pile LIFO : on empile les enfants en ordre INVERSE pour restituer l'ordre trié.
        let mut pile: Vec<(PathBuf, usize)> = Vec::new();
        let home = self.home.clone(); // `lire` prend &mut self — l'emprunt du champ doit mourir avant.
        let lu_home = self.lire(&home);
        for nom in lu_home.sous_dossiers.iter().rev() {
            pile.push((home.join(nom), 0));
        }
        while let Some((chemin, profondeur)) = pile.pop() {
            let lu = self.lire(&chemin);
            let deplie = self.deploies.contains(&chemin);
            let nom = chemin
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| chemin.to_string_lossy().into_owned());
            let tag = if lu.erreur.is_some() {
                Some(TagLigne::Illisible)
            } else if lu.vide {
                Some(TagLigne::Vide)
            } else {
                None
            };
            lignes.push(LigneArbre {
                chemin: chemin.clone(),
                nom,
                profondeur,
                a_enfants: !lu.sous_dossiers.is_empty(),
                deplie,
                tag,
            });
            if deplie {
                for nom in lu.sous_dossiers.iter().rev() {
                    pile.push((chemin.join(nom), profondeur + 1));
                }
            }
        }
        lignes
    }

    /// Sélection par clic sur un nom (REQ-07 : sélectionne comme root candidat, ne navigue pas).
    ///
    /// Un changement de sélection avec le champ de création OUVERT ANNULE la création
    /// (décision Gilles 2026-12-27 : pas de re-ciblage silencieux dans le nouveau dossier —
    /// « cette action annule tout simplement la création du répertoire » ; un clic sur la même
    /// ligne ne fait rien). `valider_creation` prend le champ AVANT de sélectionner → jamais
    /// d'auto-annulation après création.
    pub fn selectionner(&mut self, chemin: PathBuf) {
        if self.creation.is_some() && self.selection.as_deref() != Some(chemin.as_path()) {
            self.creation = None;
        }
        self.selection = Some(chemin);
        self.erreur = None; // idiome comp : tout geste de sélection efface la ligne d'erreur.
        self.effacer_echec(); // E15 S2 (matrice INV-2) : idiom étendu à l'état `Echec`.
    }

    /// E15 S2 (matrice INV-2) — « tout geste de sélection efface la ligne typée » étendu à
    /// l'état : un [`EtatInstallation::Echec`] redevient [`EtatInstallation::Repos`]. La cible
    /// pinnée de la relance (`installation_courante` côté shell) devient alors inatteignable —
    /// le routage [`plan_reessayer`](crate::plan_reessayer) exige l'état `Echec`.
    fn effacer_echec(&mut self) {
        if matches!(self.installation, EtatInstallation::Echec(_)) {
            self.installation = EtatInstallation::Repos;
        }
    }

    /// ↑↓ dans l'arborescence (REQ-10) — déplace la sélection sur les lignes aplatie ; sans
    /// sélection : ↓ entre par la première ligne, ↑ par la dernière. Bornes sans bouclage
    /// (idiome listes du cockpit). Pur de l'IO : l'appelant passe les lignes déjà apladies.
    pub fn deplacer_selection(&mut self, lignes: &[LigneArbre], vers: i32) {
        if lignes.is_empty() {
            return;
        }
        let courant = self
            .selection
            .as_ref()
            .and_then(|sel| lignes.iter().position(|l| &l.chemin == sel));
        let indice = match (courant, vers) {
            (Some(pos), _) => (pos as i32 + vers).clamp(0, lignes.len() as i32 - 1) as usize,
            (None, v) if v > 0 => 0,
            (None, _) => lignes.len() - 1,
        };
        self.selectionner(lignes[indice].chemin.clone());
    }

    /// Entrée sur l'arborescence (REQ-10 + Design Notes du plan) : descend dans les
    /// sous-répertoires du dossier sélectionné — déplie le sélectionné (fraîcheur) et sélectionne
    /// le premier sous-dossier ; dossier sans sous-dossier → dépliage seul, la sélection ne bouge
    /// pas (matrice REQ-10). Sans sélection : no-op (le contrat cible « le dossier sélectionné »).
    pub fn descendre(&mut self) {
        let Some(sel) = self.selection.clone() else { return };
        self.deplier(&sel);
        // Re-aplatir APRÈS le dépliage : le `lignes` peint en tête de frame est périmé ici — les
        // enfants révélés ne s'y trouvent pas, et la première Entrée sur un dossier replié
        // n'aurait que déplié (revue step-04, finding F-C).
        let lignes = self.lignes();
        let Some(pos) = lignes.iter().position(|l| l.chemin == sel) else { return };
        let profondeur_sel = lignes[pos].profondeur;
        // La ligne qui suit le sélectionné dans l'ordre preorder EST son premier sous-dossier
        // (s'il en a un — sinon c'est un frère/père, profondeur différente).
        if let Some(suivante) = lignes.get(pos + 1) {
            if suivante.profondeur == profondeur_sel + 1 {
                self.selectionner(suivante.chemin.clone());
            }
        }
    }

    /// Miettes du breadcrumb (REQ-08) : `$HOME` en première miette, puis les segments de la
    /// cible (sélection, sinon le dossier courant de la navigation). Une cible hors `$HOME`
    /// (cas dégénéré : projet hors portée D3) s'affiche en une miette absolue honnête.
    pub fn miettes(&self) -> Vec<String> {
        let cible = self.selection.clone().unwrap_or_else(|| self.home.clone());
        let nom_home = self
            .home
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "~".to_owned());
        if cible == self.home {
            return vec![nom_home];
        }
        match cible.strip_prefix(&self.home) {
            Ok(rel) => {
                let mut segs = vec![nom_home];
                segs.extend(rel.components().map(|c| c.as_os_str().to_string_lossy().into_owned()));
                segs
            }
            Err(_) => vec![cible.to_string_lossy().into_owned()],
        }
    }

    /// Clic sur une miette (REQ-08 : sélectionner les ancêtres) — la miette 0 (`$HOME`) remet
    /// à « aucune sélection » (idiome comp `jump(0)`), les autres sélectionnent l'ancêtre et
    /// déplient sa chaîne (ligne visible garantie).
    pub fn clic_miette(&mut self, index: usize) {
        let miettes = self.miettes();
        if index >= miettes.len() {
            return;
        }
        self.erreur = None;
        self.effacer_echec(); // E15 S2 (matrice INV-2) : la miette 0 (« aucune sélection ») aussi.
        if index == 0 {
            self.selection = None;
            return;
        }
        let mut chemin = self.home.clone();
        for seg in &miettes[1..=index] {
            chemin = chemin.join(seg);
        }
        self.deplier_chaine(&chemin);
        self.selectionner(chemin);
    }

    /// Dossier visé par les actions du pied (REQ-11 : sans sélection, le dossier courant de la
    /// navigation — la base `$HOME` depuis laquelle on parcourt l'arborescence).
    pub fn cible_pied(&self) -> PathBuf {
        self.selection.clone().unwrap_or_else(|| self.home.clone())
    }

    /// Ligne de chemin du pied (comp `.path` : `~/…   (root)`, mono FAINT) — abrégé `~/` sous
    /// `$HOME`, absolu sinon.
    pub fn chemin_pied(&self) -> String {
        let cible = self.cible_pied();
        let abbr = match cible.strip_prefix(&self.home) {
            Ok(rel) if !as_os_str_vide(rel) => format!("~/{}", rel.display()),
            _ => cible.to_string_lossy().into_owned(),
        };
        format!("{abbr}   (root)")
    }

    /// « ＋ Nouveau dossier » (REQ-12) : champ nommé pré-rempli ; la vue amène sur le champ.
    /// En place dans le sous-dossier choisi (décision Gilles 2026-12-27) : le saut est différé
    /// au premier frame peint (la position du champ dépend de l'index du parent dans les
    /// lignes apladies). No-op si la création est déjà ouverte.
    pub fn lancer_creation(&mut self) {
        if self.creation.is_some() {
            return;
        }
        self.creation = Some(Creation { nom: W_NOM_DEFAUT.to_owned(), focus_pris: false });
        self.erreur = None;
        // E15 S2 (matrice INV-2) — ouvrir le champ nommé change d'intention : idiom « tout geste
        // qui efface la ligne typée » étendu à l'état — sinon « Réessayer » se peindrait à côté
        // d'une erreur de création non-installation et le message d'échec d'origine serait perdu.
        self.effacer_echec();
        // La vue NE BOUGE PAS à l'ouverture du champ (décision Gilles 2026-12-27 : « il ne faut
        // pas qu'il bouge ») — ni reset en tête ni saut one-shot vers le champ.
    }

    /// Échap pendant la création : annule le champ (REQ-12), le panneau reste intact.
    pub fn annuler_creation(&mut self) {
        self.creation = None;
        self.focus = ZoneFocus::Arbre;
    }

    /// Entrée valide le nom (REQ-13/14/15) : création dans le dossier SÉLECTIONNÉ (sinon le
    /// courant), SÉULEMENT par création de répertoire à demande explicite (REQ-15 — aucune autre
    /// écriture silencieuse). Succès : le nouveau dossier est sélectionné pour les actions du
    /// pied, ses ancêtres dépliés (visible), la cible re-lue. Échec : ligne d'erreur typée,
    /// panneau intact (ni sélection ni navigation touchées — INV-2).
    pub fn valider_creation(&mut self) {
        let Some(creation) = self.creation.take() else { return };
        let nom = creation.nom.trim().to_owned();
        // Garde structurelle AVANT toute IO : vide (comp), séparateur/points isolés (un nom ne
        // peut pas traverser l'arborescence — la création est un seul niveau, REQ-15).
        if nom.is_empty() {
            self.erreur = Some(W_NOM_VIDE.to_owned());
            self.scroll = 0.0;
            return;
        }
        if nom.contains('/') || nom == "." || nom == ".." {
            self.erreur = Some(format!("Nom de dossier invalide — « {nom} »."));
            self.scroll = 0.0;
            return;
        }
        let cible = self.cible_pied();
        let chemin = cible.join(&nom);
        match std::fs::create_dir(&chemin) {
            Ok(()) => {
                // Fraîcheur : la cible est dépliée ET re-lue (le nouveau dossier apparaît en
                // place sous elle) et la chaîne d'ancêtres dépliée pour que la nouvelle ligne
                // soit visible.
                self.deplier(&cible);
                self.deplier_chaine(&cible);
                self.selectionner(chemin);
            }
            Err(cause) => {
                self.erreur = Some(erreur_creation(&nom, &cause));
                self.scroll = 0.0; // l'erreur doit être VOYABLE (INV-2) — haut de liste.
            }
        }
    }

    /// Hauteur du préfixe de liste — ligne d'erreur seule (au-dessus des lignes d'arbre, comp
    /// `.rows`). Le champ de création n'est plus un préfixe : il s'insère EN PLACE dans
    /// l'arborescence (`index_creation`, décision Gilles 2026-12-27). Pure, testée.
    pub fn prefixe_h(&self, p: f32) -> f32 {
        (self.erreur.is_some() as u8 as f32) * H_SAISIE * p
    }

    /// Index (liste aplatie) de la ligne de création insérée en place : juste APRÈS le dossier
    /// sélectionné (décision Gilles 2026-12-27 — l'édition du nom se fait dans le sous-dossier
    /// choisi, plus à la racine). `Some(0)` en tête de liste ($HOME sans sélection, ou parent
    /// hors liste) : le champ réserve SON créneau et pousse les lignes (comp `.new-input`) —
    /// jamais de chevauchement avec la ligne 0. **Garde champ fermé** : sans `creation.is_some()`,
    /// aucune ligne n'est insérée et les lignes restent contiguës (sinon un créneau vide de
    /// 36 px apparaissait après la ligne sélectionnée — bug d'affichage signalé Gilles 2026-12-27).
    pub fn index_creation(&self, lignes: &[LigneArbre]) -> Option<usize> {
        if self.creation.is_none() {
            return None;
        }
        let cible = self.cible_pied();
        Some(lignes.iter().position(|l| l.chemin == cible).map_or(0, |i| i + 1))
    }

    /// Défilement maximal (points) pour `n` lignes — clampé à chaque frame (idiome catalogue).
    pub fn defilement_max(&self, n_lignes: usize, p: f32, vue_h: f32, creation_en_place: bool) -> f32 {
        let extra = if creation_en_place { H_SAISIE * p } else { 0.0 };
        (self.prefixe_h(p) + n_lignes as f32 * PAS_LIGNE * p + extra - vue_h).max(0.0)
    }

    /// Fenêtre de lignes visibles `[premier, dernier)` sur le rect rendu (REQ-06 — fenêtrage
    /// manuel sur l'offset × hauteur de ligne, Design Notes du plan). Pure, testée.
    pub fn fenetre_lignes(&self, p: f32, vue_h: f32, n_lignes: usize, k: Option<usize>) -> (usize, usize) {
        let prefixe = self.prefixe_h(p);
        let haut = self.scroll;
        let bas = self.scroll + vue_h;
        let mut premier = usize::MAX;
        let mut dernier = 0;
        for i in 0..n_lignes {
            let y = y_slot(i, k, prefixe, p);
            if y + PAS_LIGNE * p > haut && y < bas {
                if premier == usize::MAX {
                    premier = i;
                }
                dernier = i + 1;
            }
        }
        (premier.min(n_lignes), dernier.min(n_lignes))
    }

    /// Ramène une ligne dans la vue (↑↓ clavier + validation de création) — pur, testé.
    pub fn rendre_visible(&mut self, index: usize, p: f32, vue_h: f32, k: Option<usize>) {
        let ligne_h = PAS_LIGNE * p;
        let prefixe = self.prefixe_h(p);
        let y_haut = y_slot(index, k, prefixe, p);
        let y_bas = y_haut + ligne_h;
        if y_haut < self.scroll {
            self.scroll = y_haut;
        } else if y_bas > self.scroll + vue_h {
            self.scroll = y_bas - vue_h;
        }
        self.scroll = self.scroll.max(0.0);
    }

}

fn as_os_str_vide(s: &Path) -> bool {
    s.as_os_str().is_empty()
}

/// readdir d'UN répertoire : sous-dossiers triés + vacuité honnête (toutes entrées comprises)
/// + erreur typée. Jamais panique : un dossier illisible porte sa cause (INV-2).
fn lire_dossier(chemin: &Path) -> DossierLu {
    let lue = std::fs::read_dir(chemin);
    let entrees = match lue {
        Ok(e) => e,
        Err(cause) => {
            return DossierLu {
                sous_dossiers: Vec::new(),
                vide: false,
                erreur: Some(cause.to_string()),
            }
        }
    };
    let mut sous_dossiers: Vec<String> = Vec::new();
    let mut vide = true;
    for entree in entrees {
        // Entrée illisible (métadonnée KO) : comptée comme CONTENU — jamais un faux « vide ».
        let Ok(entree) = entree else {
            vide = false;
            continue;
        };
        vide = false;
        let est_dossier = entree
            .file_type()
            .map(|t| t.is_dir())
            // Métadonnée impossible : traité comme contenu (honnête), jamais masqué.
            .unwrap_or(true);
        if est_dossier {
            let nom = entree.file_name().to_string_lossy().into_owned();
            // Entrées cachées (préfixe « . ») MASQUÉES à l'arborescence — décision Gilles
            // 2026-12-27 : sans intérêt à l'écran, améliore la visibilité. La vacuité `vide`
            // reste la vérité DISQUE (toutes entrées comprises) : un dossier à contenu
            // exclusivement caché ne porte ni twisty ni « (vide) » — idiom « fichiers seuls ».
            if !nom.starts_with('.') {
                sous_dossiers.push(nom);
            }
        }
    }
    sous_dossiers.sort(); // déterminisme (idiome `scan_skills_dir`).
    DossierLu { sous_dossiers, vide, erreur: None }
}

/// `cible` vaut-elle sous `racine` (chaîne) ? — le préfixe est vérifié par composant (pas de
/// tromperie par préfixe de chaîne : `/home/gilles2` n'est PAS sous `/home/gilles`).
fn sous_arbre<'a>(cible: &'a Path, racine: &Path) -> Option<&'a Path> {
    cible.strip_prefix(racine).ok()?;
    Some(cible)
}

/// Gestes du panneau remontés au shell (dispatch main.rs — idiome `GestesPile`).
#[derive(Debug, Default)]
pub struct GestesPanneauProjet {
    /// « Ouvrir ce dossier » (REQ-18) : charge la racine telle quelle (reprise), intention
    /// « nouveau » effacée. Le chemin est celui visé par le pied (sélection ou dossier courant).
    pub ouvrir: Option<PathBuf>,
    /// « Créer le projet ici » (REQ-16/17) : ouvre le dossier comme root d'un NOUVEAU projet —
    /// la mémoire porte l'intention (`projet_nouveau`). E15 : le shell route ce geste par le
    /// PRÉVOL (AD-36) avant toute mémoire ni réseau.
    pub creer: Option<PathBuf>,
    /// ✕ / Échap en mode [`Mode::Cloturer`] (REQ-24) : annuler préserve le projet chargé.
    pub annuler: bool,
    /// E15 S1 (AD-36 cas B) — « OK » de la fenêtre de confirmation : l'installation démarre
    /// (payloads existants remplacés si la variante 2 les nommait).
    pub confirmer: bool,
    /// E15 S1 (AD-36 cas B) — Échap/✕ de la confirmation : annuler (rien d'écrit, panneau intact).
    pub annuler_confirmation: bool,
    /// E15 S2 (REQ-05b) — clic « Réessayer » (état [`EtatInstallation::Echec`], souris seule —
    /// le cycle Tab clavier est gelé, le chemin clavier existant reste « Créer le projet ici »).
    /// Le shell route par [`plan_reessayer`](crate::plan_reessayer) : root pinné + options
    /// mémorisées, cycle COMPLET rejoué (jamais de reprise partielle — seam 2).
    pub reessayer: bool,
}

// --- Peinture --------------------------------------------------------------------------------------

/// Peint le panneau projet COMPLET dans `rect` (chrome compris). `actif` = couche AU-DESSUS de
/// la pile : seule elle reçoit les gestes (règle E03 — pas de navigation invisible).
pub fn peindre_panneau_projet(
    ui: &mut egui::Ui,
    rect: Rect,
    etat: &mut EtatPanneauProjet,
    actif: bool,
    profondeur: usize,
) -> GestesPanneauProjet {
    let mut gestes = GestesPanneauProjet::default();
    let p = ui.pixels_per_point();

    // E15 S1 (AD-36 cas B) — confirmation ouverte : le panneau RESTE visible mais INERTE
    // (comp `.scrim2` : la confirmation flotte AU-DESSUS, les clics du panneau dessous sont
    // absorbés) ; le clavier lui appartient en priorité (Entrée/Échap).
    let confirmation_ouverte = etat.confirmation.is_some();
    let actif_panneau = actif && !confirmation_ouverte;

    // Cadre du panneau (comp `.modal` : fond --panel, bordure 1 px --line, radius 12). L'ombre
    // du comp (`0 24px 70px rgba(0,0,0,.55)`) est omise comme pour le tooltip et le mark :
    // egui n'a pas de flou — approximation actée (même arbitrage que `draw_tooltip_custom`).
    let r_cadre = CornerRadius::same((12.0 * p).round() as u8);
    ui.painter().rect_filled(rect, r_cadre, super::PANEL);
    ui.painter().rect_stroke(rect, r_cadre, Stroke::new(p, super::LINE), egui::StrokeKind::Middle);

    // Sections verticales (hauteurs du comp) : breadcrumb, toolbar, liste (le reste), pied.
    let y_bascule = rect.top() + H_BASCULE * p;
    let y_toolbar = y_bascule + H_TOOLBAR * p;
    let y_pied = rect.bottom() - H_PIED * p;
    let zone_liste = Rect::from_min_max(pos2(rect.left(), y_toolbar), pos2(rect.right(), y_pied));

    peindre_bascule(ui, rect, etat, actif_panneau, p, profondeur);
    peindre_toolbar(ui, rect, zone_liste.top() - H_TOOLBAR * p, etat, actif_panneau, p, profondeur, &mut gestes);
    let lignes = etat.lignes();
    peindre_liste(ui, zone_liste, etat, actif_panneau, p, profondeur, &lignes, &mut gestes);
    peindre_pied(ui, Rect::from_min_max(pos2(rect.left(), y_pied), pos2(rect.right(), rect.bottom())), etat, actif_panneau, p, profondeur, &mut gestes);

    // ✕ de sortie : SEULEMENT en mode Clôturer (comp `.m-x` ; premier lancement = bloquant,
    // aucune sortie interne — REQ-03/23).
    if etat.mode == Mode::Cloturer {
        peindre_croix_sortie(ui, rect, actif_panneau, p, profondeur, &mut gestes);
    }

    // Clavier du panneau — stops LOCAUX (le cycle Tab global est écarté par le shell tant que
    // le panneau est au-dessus). La CONFIRMATION ouverte capture Entrée/Échap EN PRIORITÉ
    // (AD-36 cas B), puis la création ouverte (saisie/Entrée/Échap).
    if actif {
        gerer_clavier(ui, rect, etat, actif, &lignes, p, &mut gestes);
    }

    // E15 S1 — fenêtre de confirmation « dossier non vide » : second scrim + fenêtre 440 px
    // (comp `modal-confirmation-dossier-non-vide.html`), peinte AU-DESSUS du panneau.
    if confirmation_ouverte && actif {
        peindre_confirmation(ui, etat, p, profondeur, &mut gestes);
    }

    gestes
}

/// Facteur de luminosite de la pulsation « Installation… » (comp `@keyframes occupe{0%,100%{
/// filter:brightness(1)}50%{filter:brightness(.7)}}` — période 1,6 s ease-in-out) : échantillonnée
/// au mur (idiome `peindre_dot_busy` des Réglages — jamais de timer caché en immediate-mode).
fn facteur_pulsation_occupe() -> f32 {
    let t = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs_f32();
    let phase = (t % 1.6) / 1.6;
    0.85 + 0.15 * (phase * std::f32::consts::TAU).cos() // 1.0 au bornes, 0.7 à mi-période.
}

/// E15 S1 (AD-36 cas B) — fenêtre de confirmation « dossier non vide » au comp :
/// second scrim rgba(5,7,10,.38) sur tout le viewport, fenêtre 440 px centrée en X et à 46 % de
/// la hauteur (comp `.confirm{left:50%;top:46%;width:440px;max-width:calc(100% - 120px)}`),
/// IDIOME PANNEAU : zéro titre — la ligne de contexte porte le chemin mono FAINT, copy figée des
/// deux variantes, indice clavier, bouton OK accent (focus ring 2 px — focus initial comp), ✕
/// discret hover err. Annuler (Échap/✕) : rien d'écrit, panneau intact.
#[allow(clippy::too_many_arguments)]
fn peindre_confirmation(
    ui: &mut egui::Ui,
    etat: &EtatPanneauProjet,
    p: f32,
    profondeur: usize,
    gestes: &mut GestesPanneauProjet,
) {
    let screen = ui.ctx().screen_rect();
    // Second scrim (comp `.scrim2`) — absorbe les clics du viewport sans les router.
    let scrim = Color32::from_rgba_unmultiplied(5, 7, 10, 97); // rgba(5,7,10,.38)
    ui.painter().rect_filled(screen, CornerRadius::ZERO, scrim);
    let _ = ui.interact(screen, Id::new(("projet_scrim_confirmation", profondeur)), Sense::click());

    let Some(confirmation) = &etat.confirmation else { return };
    let payloads = confirmation.payloads.clone();

    // Géométrie comp : largeur 440 clampée écran−120, centrée en X, centre à 46 % de la hauteur.
    let largeur = (440.0 * p).min((screen.width() - 120.0 * p).max(280.0 * p));
    let centre = pos2(screen.center().x, screen.top() + screen.height() * 0.46);

    // Contenu : ligne chemin (mono FAINT .7rem→11 px), corps 13 px interligne 1.6, pied SOFT.
    let chemin = chemin_confirme(etat);
    let g_chemin = ui.ctx().fonts(|f| {
        f.layout_no_wrap(chemin, egui::FontId::new(11.0, egui::FontFamily::Monospace), super::FAINT)
    });
    let h_chemin = 33.0 * p; // padding 9+9 + ligne 13 + bordure 1 (comp `.c-path`).

    // Corps : copy figée — les payloads nommés rendus en MONOSPACE (comp `.pm`) via les sections
    // d'un LayoutJob ; repli sur la largeur intérieure (padding 18×2).
    let texte = texte_confirmation(&payloads);
    let largeur_texte = largeur - 36.0 * p;
    let job = layout_corps_confirmation(ui, &texte, largeur_texte, p);
    let g_corps = ui.ctx().fonts(|f| f.layout_job(job));
    let h_corps = 16.0 * p + g_corps.size().y + 14.0 * p; // padding comp `.c-body`.
    let h_pied = 50.0 * p; // padding 10+10 + bouton 29 + bordure 1 (comp `.c-foot`).

    let hauteur = h_chemin + h_corps + h_pied;
    let rect = Rect::from_center_size(centre, egui::vec2(largeur, hauteur));

    // Cadre idiome panneau : fond PANEL, bordure 1 px LINE, radius 12.
    let r = CornerRadius::same((12.0 * p).round() as u8);
    ui.painter().rect_filled(rect, r, super::PANEL);
    ui.painter().rect_stroke(rect, r, Stroke::new(p, super::LINE), egui::StrokeKind::Middle);

    // Ligne de contexte (comp `.c-path`) : chemin mono FAINT + bordure basse ; padding droit 42
    // (place du ✕).
    ui.painter().galley(
        pos2(rect.left() + 14.0 * p, rect.top() + (h_chemin - 1.0 * p) * 0.5 - g_chemin.size().y * 0.5),
        g_chemin,
        super::FAINT,
    );
    ui.painter().line_segment(
        [pos2(rect.left(), rect.top() + h_chemin), pos2(rect.right(), rect.top() + h_chemin)],
        Stroke::new(p, super::LINE),
    );

    // Corps (copy figée du comp).
    ui.painter().galley(
        pos2(rect.left() + 18.0 * p, rect.top() + h_chemin + 16.0 * p),
        g_corps,
        super::TEXT,
    );

    // Pied (comp `.c-foot`) : fond SOFT + bordure haute, indice FAINT à gauche, OK accent à droite.
    let rect_pied = Rect::from_min_max(
        pos2(rect.left(), rect.bottom() - h_pied),
        pos2(rect.right(), rect.bottom()),
    );
    ui.painter().rect_filled(rect_pied, CornerRadius::ZERO, super::SOFT);
    ui.painter().line_segment(
        [pos2(rect_pied.left(), rect_pied.top()), pos2(rect_pied.right(), rect_pied.top())],
        Stroke::new(p, super::LINE),
    );
    let g_indice = ui.ctx().fonts(|f| {
        f.layout_no_wrap(
            W_CONFIRMATION_INDICE.to_owned(),
            egui::FontId::new(10.5, egui::FontFamily::Proportional),
            super::FAINT,
        )
    });
    let h_bouton = 29.0 * p;
    let g_ok = ui.ctx().fonts(|f| {
        f.layout_no_wrap(W_CONFIRMATION_OK.to_owned(), egui::FontId::new(12.5, egui::FontFamily::Proportional), PRIMAIRE_TEXTE)
    });
    let l_ok = (72.0 * p).max(g_ok.size().x + 44.0 * p); // comp `.btn-ok{min-width:72px;padding:7px 22px}`.
    let rect_ok = Rect::from_min_max(
        pos2(rect_pied.right() - 14.0 * p - l_ok, rect_pied.center().y - h_bouton * 0.5),
        pos2(rect_pied.right() - 14.0 * p, rect_pied.center().y + h_bouton * 0.5),
    );
    ui.painter().galley(
        pos2(rect_pied.left() + 14.0 * p, rect_pied.center().y - g_indice.size().y * 0.5),
        g_indice,
        super::FAINT,
    );

    // Bouton OK accent — focus ring 2 px accent discret (comp `.btn-ok:focus` : focus initial OK).
    ui.painter().rect_filled(rect_ok, CornerRadius::same((8.0 * p).round() as u8), super::ACCENT);
    ui.painter().galley(rect_ok.center() - g_ok.size() * 0.5, g_ok.clone(), PRIMAIRE_TEXTE);
    ui.painter().rect_stroke(
        rect_ok.expand(2.0 * p),
        CornerRadius::same((10.0 * p).round() as u8),
        Stroke::new(2.0 * p, Color32::from_rgba_unmultiplied(super::ACCENT.r(), super::ACCENT.g(), super::ACCENT.b(), 128)),
        egui::StrokeKind::Middle,
    );

    // ✕ discret (comp `.c-x` : top:6 right:8, padding 4×9, radius 6, hover err).
    let zone_x = Rect::from_min_max(
        pos2(rect.right() - 8.0 * p - 30.0 * p, rect.top() + 6.0 * p),
        pos2(rect.right() - 8.0 * p, rect.top() + 6.0 * p + 24.0 * p),
    );

    // Interactions : OK et ✕ (le scrim a déjà absorbé le reste du viewport).
    let resp_ok = ui.interact(rect_ok, Id::new(("projet_confirmation_ok", profondeur)), Sense::click());
    if resp_ok.hovered() {
        ui.painter().rect_filled(rect_ok, CornerRadius::same((8.0 * p).round() as u8), eclaircir(super::ACCENT, 1.08));
        ui.painter().galley(rect_ok.center() - g_ok.size() * 0.5, g_ok.clone(), PRIMAIRE_TEXTE);
    }
    let resp_x = ui.interact(zone_x, Id::new(("projet_confirmation_x", profondeur)), Sense::click());
    if resp_x.hovered() {
        ui.painter().rect_filled(zone_x, CornerRadius::same((6.0 * p).round() as u8), super::CLOSE_HOVER_BG);
    }
    let couleur_x = if resp_x.hovered() { super::CLOSE_HOVER_TEXT } else { super::FAINT };
    let g_x = ui.ctx().fonts(|f| f.layout_no_wrap("✕".to_owned(), egui::FontId::new(13.0, egui::FontFamily::Proportional), couleur_x));
    ui.painter().galley(zone_x.center(), g_x, couleur_x);
    if resp_ok.clicked() {
        gestes.confirmer = true;
        ui.ctx().request_repaint();
    }
    if resp_x.clicked() {
        gestes.annuler_confirmation = true;
        ui.ctx().request_repaint();
    }
}

/// Chemin mono de la ligne de contexte de la confirmation (comp `.c-path`) — même abrégé `~/`
/// que le pied du panneau, SANS le suffixe « (root) » (la confirmation n'est pas le pied).
fn chemin_confirme(etat: &EtatPanneauProjet) -> String {
    let cible = etat.cible_pied();
    match cible.strip_prefix(&etat.home) {
        Ok(rel) if !rel.as_os_str().is_empty() => format!("~/{}", rel.display()),
        _ => cible.to_string_lossy().into_owned(),
    }
}

/// LayoutJob du corps de la confirmation : texte replié 13 px, les payloads entre backticks de
/// [`texte_confirmation`] rendus en monospace (comp `.pm`). Pur de l'egui interactif.
fn layout_corps_confirmation(_ui: &egui::Ui, texte: &str, largeur: f32, p: f32) -> egui::text::LayoutJob {
    use egui::text::{LayoutSection, TextFormat};
    let fmt_texte = TextFormat {
        font_id: egui::FontId::new(13.0, egui::FontFamily::Proportional),
        color: super::TEXT,
        ..Default::default()
    };
    let fmt_mono = TextFormat {
        font_id: egui::FontId::new(11.5, egui::FontFamily::Monospace),
        color: super::TEXT,
        ..Default::default()
    };
    let mut sections = Vec::new();
    let mut debut = 0;
    let mut dans_mono = false;
    for (i, c) in texte.char_indices() {
        if c == '`' {
            if dans_mono {
                // Backticks EXCORIÉS de la section (comp `.pm` : le nom nu en monospace).
                sections.push(LayoutSection {
                    leading_space: 0.0,
                    byte_range: debut..i,
                    format: fmt_mono.clone(),
                });
            } else {
                if i > debut {
                    sections.push(LayoutSection {
                        leading_space: 0.0,
                        byte_range: debut..i,
                        format: fmt_texte.clone(),
                    });
                }
                debut = i + 1;
            }
            dans_mono = !dans_mono;
        }
    }
    if debut < texte.len() {
        sections.push(LayoutSection { leading_space: 0.0, byte_range: debut..texte.len(), format: fmt_texte.clone() });
    }
    if sections.is_empty() {
        sections.push(LayoutSection { leading_space: 0.0, byte_range: 0..0, format: fmt_texte });
    }
    let _ = p;
    egui::text::LayoutJob {
        text: texte.to_owned(),
        sections,
        wrap: egui::text::TextWrapping { max_width: largeur, ..Default::default() },
        break_on_newline: true,
        ..Default::default()
    }
}

/// Breadcrumb — PREMIER élément du panneau (décision Gilles : zéro titre, « Pourquoi mettre un
/// titre ? ») : segments accent cliquables, miette courante FAINT, séparateurs `›` (comp `.crumbs`).
fn peindre_bascule(ui: &mut egui::Ui, rect: Rect, etat: &mut EtatPanneauProjet, actif: bool, p: f32, profondeur: usize) {
    let y = rect.top();
    let h = H_BASCULE * p;
    // Bordure basse (comp `.crumbs{border-bottom:1px solid var(--line)}`).
    ui.painter().line_segment(
        [pos2(rect.left(), y + h), pos2(rect.right(), y + h)],
        Stroke::new(p, super::LINE),
    );
    // Padding comp : gauche 14, droite 42 (place du ✕ en mode Clôturer).
    let x0 = rect.left() + 14.0 * p;
    let x_max = rect.right() - 42.0 * p;
    let miettes = etat.miettes();
    let font = egui::FontId::new(12.0, egui::FontFamily::Proportional);
    let mut x = x0;
    let cy = y + h * 0.5;
    for (i, seg) in miettes.iter().enumerate() {
        let dernier = i + 1 == miettes.len();
        let couleur = if dernier { super::FAINT } else { super::ACCENT };
        let g = ui.ctx().fonts(|f| f.layout_no_wrap(seg.clone(), font.clone(), couleur));
        let (g_x, g_y) = (g.size().x, g.size().y); // tailles capturées AVANT le move dans `galley`.
        if x + g_x > x_max {
            break; // troncature honnête : mieux vaut fewer segments que déborder sous le ✕.
        }
        if !dernier && actif {
            let zone = Rect::from_min_size(pos2(x, cy - 9.0 * p), egui::vec2(g_x + 6.0 * p, 18.0 * p));
            let resp = ui.interact(zone, Id::new(("projet_miette", profondeur, i)), Sense::click());
            if resp.hovered() {
                // Soulignement comp `a:hover{text-decoration:underline}`.
                ui.painter().line_segment(
                    [pos2(x, cy + 7.0 * p), pos2(x + g_x, cy + 7.0 * p)],
                    Stroke::new(p, couleur),
                );
            }
            if resp.clicked() {
                etat.clic_miette(i);
                ui.ctx().request_repaint();
            }
        }
        ui.painter().galley(pos2(x, cy - g_y * 0.5), g, couleur);
        x += g_x;
        if !dernier {
            let g_sep = ui.ctx().fonts(|f| {
                f.layout_no_wrap("›".to_owned(), egui::FontId::new(12.0, egui::FontFamily::Proportional), super::FAINT)
            });
            let (s_x, s_y) = (g_sep.size().x, g_sep.size().y);
            x += 6.0 * p;
            ui.painter().galley(pos2(x, cy - s_y * 0.5), g_sep, super::FAINT);
            x += s_x + 6.0 * p;
        }
    }
}

/// Fine barre d'outils sous le breadcrumb portant le VRAI bouton « ＋ Nouveau dossier »
/// (comp `.nav-toolbar` — décision Gilles 2026-12-18 : pas une ligne de liste déguisée).
fn peindre_toolbar(
    ui: &mut egui::Ui,
    rect: Rect,
    y: f32,
    etat: &mut EtatPanneauProjet,
    actif: bool,
    p: f32,
    profondeur: usize,
    gestes: &mut GestesPanneauProjet,
) {
    let h = H_TOOLBAR * p;
    // Bordure basse sur la LARGEUR DU PANNEAU (jamais celle de l'Area/écran — clip_rect serait
    // le viewport entier).
    ui.painter().line_segment(
        [pos2(rect.left(), y + h), pos2(rect.right(), y + h)],
        Stroke::new(p, super::LINE),
    );
    let _ = gestes; // la toolbar ne remonte pas de geste (la création vit dans l'état du panneau).
    if !actif {
        return;
    }
    let galley_texte = ui.ctx().fonts(|f| {
        f.layout_no_wrap("Nouveau dossier".to_owned(), egui::FontId::new(11.5, egui::FontFamily::Proportional), super::TEXT)
    });
    let galley_plus = ui.ctx().fonts(|f| {
        // « + » ASCII : le « ＋ » pleine chasse du comp (U+FF0B) est un tofu carré dans la police
        // embarquée egui (carré constaté Gilles 2026-12-27 — même glyphe sur les boutons Sessions
        // et dashboard) ; « + » rend le même signe sans dépendance de glyphe.
        f.layout_no_wrap("+".to_owned(), egui::FontId::new(13.0, egui::FontFamily::Proportional), super::ACCENT)
    });
    let (plus_x, plus_y) = (galley_plus.size().x, galley_plus.size().y);
    let texte_y = galley_texte.size().y; // tailles capturées AVANT les moves dans `galley`.
    let l_bouton = plus_x + 7.0 * p + galley_texte.size().x + 26.0 * p; // padding 13×2 + gap 7
    let h_bouton = 26.0 * p;
    let rect_bouton = Rect::from_min_size(
        pos2(rect.left() + 14.0 * p, y + (h - h_bouton) * 0.5),
        egui::vec2(l_bouton, h_bouton),
    );
    let resp = ui.interact(rect_bouton, Id::new(("projet_toolbar", profondeur)), Sense::click());
    let r = CornerRadius::same((8.0 * p).round() as u8); // rounded.sm
    let fond = if resp.hovered() { TOOLBAR_HOVER_BG } else { super::P2 };
    ui.painter().rect_filled(rect_bouton, r, fond);
    ui.painter().rect_stroke(
        rect_bouton,
        r,
        Stroke::new(p, if resp.hovered() { super::ACCENT } else { super::FAINT }),
        egui::StrokeKind::Middle,
    );
    let cx = rect_bouton.left() + 13.0 * p;
    let cy = rect_bouton.center().y;
    ui.painter().galley(pos2(cx, cy - plus_y * 0.5), galley_plus, super::ACCENT);
    ui.painter().galley(
        pos2(cx + plus_x + 7.0 * p, cy - texte_y * 0.5),
        galley_texte,
        super::TEXT,
    );
    if resp.clicked() {
        etat.lancer_creation();
        ui.ctx().request_repaint();
    }
}

/// Corps — arborescence moderne au comp (REQ-05/06) : rendu paresseux (fenêtrage sur le rect
/// rendu), guides 1 px, twistys pivotants, pastilles hover/sélection, tag « (vide) »/« (illisible) ».
/// Ligne d'erreur en tête de liste ; champ de création EN PLACE dans l'arborescence (décision
/// Gilles 2026-12-27 — plus jamais pinné à la racine).
#[allow(clippy::too_many_arguments)]
fn peindre_liste(
    ui: &mut egui::Ui,
    zone: Rect,
    etat: &mut EtatPanneauProjet,
    actif: bool,
    p: f32,
    profondeur: usize,
    lignes: &[LigneArbre],
    gestes: &mut GestesPanneauProjet,
) {
    // Chrome de la zone liste : padding 4 px haut/bas (comp `.rows{padding:4px 0}`).
    let contenu = Rect::from_min_max(
        pos2(zone.left(), zone.top() + 4.0 * p),
        pos2(zone.right() - super::SB_SLOT * p, zone.bottom() - 4.0 * p),
    );
    let vue_h = contenu.height();
    let prefixe = etat.prefixe_h(p);
    let pas = PAS_LIGNE * p;
    // Champ de création EN PLACE (décision Gilles 2026-12-27) : juste après la ligne du dossier
    // choisi ; None → tête de liste (comp `.new-input`, création à $HOME).
    let k = etat.index_creation(lignes);
    // Pas de saut de vue à l'ouverture du champ : la position de défilement est CONSERVÉE
    // (décision Gilles 2026-12-27 — « il ne faut pas qu'il bouge »).
    let overflow = etat.defilement_max(lignes.len(), p, vue_h, k.is_some());
    etat.scroll = etat.scroll.clamp(0.0, overflow);

    // Clip : rien ne se peint hors de la zone liste (les lignes défilent contre l'offset).
    let peinture = ui.painter().with_clip_rect(contenu);

    // Ligne d'erreur typée en tête de liste (REQ-14 — comp `.error-row` : icône « ! » + cause,
    // panneau intact). E15 S2 : en état [`EtatInstallation::Echec`], le message se replie à la
    // largeur restante et le bouton outline « Réessayer » (idiome Réglages) tient la droite —
    // le SEUL widget neuf des quatre états EXPERIENCE.md, visible en état Échec seulement.
    if let Some(erreur) = &etat.erreur {
        let y_erreur = contenu.top() - etat.scroll;
        let rect_erreur = Rect::from_min_size(pos2(contenu.left() + 8.0 * p, y_erreur), egui::vec2(contenu.width() - 16.0 * p, H_SAISIE * p));
        let en_echec = matches!(etat.installation, EtatInstallation::Echec(_));
        let g_reessayer = ui.ctx().fonts(|f| {
            f.layout_no_wrap(W_REESSAYER.to_owned(), egui::FontId::new(11.0, egui::FontFamily::Proportional), super::TEXT)
        });
        // Largeur RÉSERVÉE du bouton (mesure réelle + padding 11×2 du comp + gap) : 0 hors Échec.
        let reserve = if en_echec {
            g_reessayer.size().x + REESSAYER_PAD_X * 2.0 * p + GAP_REESSAYER * p
        } else {
            0.0
        };
        let x_texte = rect_erreur.left() + 22.0 * p;
        let largeur_texte = (rect_erreur.right() - reserve - 8.0 * p - x_texte).max(40.0 * p);
        let g = if en_echec {
            // Message replié à la largeur restante (causes `reqwest` longues — Design Notes du
            // plan) ; la ligne garde sa hauteur 36 px, le clip liste est inchangé.
            let job = egui::text::LayoutJob {
                text: erreur.clone(),
                sections: vec![egui::text::LayoutSection {
                    leading_space: 0.0,
                    byte_range: 0..erreur.len(),
                    format: egui::text::TextFormat {
                        font_id: egui::FontId::new(11.5, egui::FontFamily::Proportional),
                        color: super::CLOSE_HOVER_TEXT,
                        ..Default::default()
                    },
                }],
                wrap: egui::text::TextWrapping { max_width: largeur_texte, ..Default::default() },
                ..Default::default()
            };
            ui.ctx().fonts(|f| f.layout_job(job))
        } else {
            ui.ctx().fonts(|f| {
                f.layout_no_wrap(erreur.clone(), egui::FontId::new(11.5, egui::FontFamily::Proportional), super::CLOSE_HOVER_TEXT)
            })
        };
        peinture.galley(
            pos2(x_texte, rect_erreur.center().y - g.size().y * 0.5),
            g,
            super::CLOSE_HOVER_TEXT,
        );
        let g_ponct = ui.ctx().fonts(|f| {
            f.layout_no_wrap("!".to_owned(), egui::FontId::new(12.0, egui::FontFamily::Proportional), ERREUR_ICONE)
        });
        peinture.galley(
            pos2(rect_erreur.left() + 6.0 * p, rect_erreur.center().y - g_ponct.size().y * 0.5),
            g_ponct,
            ERREUR_ICONE,
        );
        if en_echec {
            peindre_bouton_reessayer(ui, &peinture, rect_erreur, g_reessayer.size().x, actif, p, profondeur, gestes);
        }
    }

    // Champ de création en place (REQ-12 — comp `.new-input` peint à sa position dans
    // l'arborescence) : entre la ligne du parent et les lignes suivantes.
    if etat.creation.is_some() {
        let y_champ = contenu.top() + prefixe + k.map_or(0.0, |kk| kk as f32 * pas) - etat.scroll;
        let rect_saisie = Rect::from_min_size(pos2(contenu.left() + 8.0 * p, y_champ), egui::vec2(contenu.width() - 16.0 * p, H_SAISIE * p));
        // Indentation comme ligne enfant (décision Gilles 2026-12-27) : le champ en place s'aligne
        // sur la colonne enfant (guides + twisty) du dossier sélectionné ; 0 en tête de liste.
        let indent = k
            .and_then(|kk| lignes.get(kk.wrapping_sub(1)).map(|l| (l.profondeur as f32 + 1.0) * LARGEUR_GUIDE * p))
            .unwrap_or(0.0);
        peindre_champ_creation(ui, peinture.clone(), rect_saisie, etat, actif, p, indent);
    }

    // Fenêtrage REQ-06 : seules les lignes intersectant la vue sont peintes.
    let (premier, dernier) = etat.fenetre_lignes(p, vue_h, lignes.len(), k);
    for (i, ligne) in lignes.iter().enumerate().skip(premier).take(dernier - premier) {
        let rect_ligne = rect_ligne_arbre(contenu, i, prefixe, etat.scroll, p, k);
        peindre_ligne_arbre(ui, peinture.clone(), rect_ligne, etat, ligne, actif, p, profondeur, i);
    }

    // Thumb overlay 8 px (idiome scrollbar contractuelle — géométrie réutilisée de Documents) +
    // SON DRAG : même idiome que le scrollbar du catalogue et de Documents (`Sense::drag` +
    // delta proportionnel au trajet, zone de préhension = le slot entier). Sans ce geste la
    // scrollbar était purement décorative — « la scrollbar ne fonctionne pas », signalé par
    // Gilles 2026-12-27 (même classe de bug que celle corrigée 2026-12-22 dans Documents).
    if overflow > 0.5 {
        let contenu_h = prefixe + lignes.len() as f32 * pas + if k.is_some() { H_SAISIE * p } else { 0.0 };
        let (y_rel, longueur) = super::documents_view::geometrie_thumb(vue_h, contenu_h, etat.scroll, p);
        let travel = (vue_h - longueur).max(1.0);
        let thumb_rect = Rect::from_min_max(
            pos2(contenu.right(), contenu.top() + y_rel),
            pos2(zone.right(), (contenu.top() + y_rel + longueur).min(contenu.bottom())),
        );
        if actif {
            let resp = ui.interact(thumb_rect, Id::new(("projet_thumb", profondeur)), Sense::drag());
            if resp.dragged() {
                etat.scroll = (etat.scroll + resp.drag_delta().y * (overflow / travel)).clamp(0.0, overflow);
                ui.ctx().request_repaint();
            }
        }
        let centre = pos2(contenu.right() + (super::SB_SLOT * 0.5 - super::SB_BORDER * 0.5) * p, contenu.top() + y_rel + longueur * 0.5);
        super::documents_view::peindre_thumb(&mut ui.painter().clone(), centre, longueur - 2.0 * p, (super::SB_SLOT - 2.0 * super::SB_BORDER) * p);
    }

    // Molette : seulement pointeur posé sur la surface, seulement couche au-dessus, jamais en
    // zoom (Ctrl/Cmd+molette = idiome zoom egui — même filtrage que le catalogue).
    if actif {
        let resp = ui.interact(contenu, Id::new(("projet_scroll", profondeur)), Sense::hover());
        if resp.hovered() {
            let zoom = ui.input(|i| i.modifiers.command || i.modifiers.ctrl);
            if !zoom {
                let delta = ui.input(|i| i.raw_scroll_delta.y);
                if delta != 0.0 {
                    // Signe du catalogue (`cat_surface`) : `raw_scroll_delta` est négatif au
                    // défilement vers le bas — on SOUSTRAIT pour que le contenu descende avec la
                    // molette (le `+` initial inversait la direction — signalé 2026-12-27).
                    etat.scroll = (etat.scroll - delta).clamp(0.0, overflow);
                    ui.ctx().request_repaint();
                }
            }
        }
    }
}

/// E15 S2 — padding horizontal du bouton « Réessayer » (idiome outline Réglages `+ 22 px`) et
/// gap entre le message replié et le bouton (gabarit libre — placement pixel délégué au builder).
const REESSAYER_PAD_X: f32 = 11.0;
/// Gap message↔bouton de la ligne d'échec.
const GAP_REESSAYER: f32 = 10.0;

/// Géométrie PURE du bouton « Réessayer » sur la ligne REQ-14 (état `Echec`) : droite de la
/// ligne, hauteur 26 px (idiome Réglages), centré verticalement sur la ligne de 36 px. Pinée en
/// test glue (clic) — la peinture ne fait que consommer ce rect.
fn rect_bouton_reessayer(rect_ligne: Rect, largeur_bouton: f32, p: f32) -> Rect {
    let hauteur = H_SAISIE_REESSAYER * p;
    Rect::from_min_max(
        pos2(rect_ligne.right() - largeur_bouton, rect_ligne.center().y - hauteur * 0.5),
        pos2(rect_ligne.right(), rect_ligne.center().y + hauteur * 0.5),
    )
}

/// Hauteur du bouton « Réessayer » (idiome Réglages outline : 26 px).
const H_SAISIE_REESSAYER: f32 = 26.0;

/// Bouton outline « Réessayer » (E15 S2, EXPERIENCE.md « Échec ») — idiome `peindre_bouton_outline`
/// des Réglages : contour LINE, rayon 7 px, hauteur 26 px, hover = teinte dérivée du token texte
/// (`gamma_multiply(0.10)` — jamais de RGB en dur). Clic → geste [`GestesPanneauProjet::reessayer`]
/// (souris seule — le cycle Tab clavier est gelé, décision Gilles 2026-12-27).
#[allow(clippy::too_many_arguments)]
fn peindre_bouton_reessayer(
    ui: &mut egui::Ui,
    peinture: &egui::Painter,
    rect_ligne: Rect,
    largeur_texte: f32,
    actif: bool,
    p: f32,
    profondeur: usize,
    gestes: &mut GestesPanneauProjet,
) {
    let largeur_bouton = largeur_texte + REESSAYER_PAD_X * 2.0 * p;
    let rect = rect_bouton_reessayer(rect_ligne, largeur_bouton, p);
    let r = CornerRadius::same((7.0 * p).round() as u8);
    let mut clic = false;
    if actif {
        let resp = ui.interact(rect, Id::new(("projet_bouton_reessayer", profondeur)), Sense::click());
        if resp.hovered() {
            peinture.rect_filled(rect, r, super::TEXT.gamma_multiply(0.10));
        }
        clic = resp.clicked();
    }
    peinture.rect_stroke(rect, r, Stroke::new(p, super::LINE), egui::StrokeKind::Inside);
    let g = ui.ctx().fonts(|f| {
        f.layout_no_wrap(W_REESSAYER.to_owned(), egui::FontId::new(11.0, egui::FontFamily::Proportional), super::TEXT)
    });
    peinture.galley(rect.center() - g.size() * 0.5, g, super::TEXT);
    if clic {
        gestes.reessayer = true; // E15 S2 (REQ-05b) : le shell rejoue le cycle COMPLET sur le root pinné.
        ui.ctx().request_repaint();
    }
}

/// Y (espace liste, préfixe inclus) de la ligne d'arborescence `i` : pas 34 px (comp `.row.t-row`),
/// et si le champ de création (36 px, comp `.new-input`) est inséré en `k`, les lignes `i ≥ k`
/// se décalent de exactement la hauteur du champ (le champ occupe son propre créneau).
fn y_slot(i: usize, k: Option<usize>, prefixe: f32, p: f32) -> f32 {
    let decalage = if k.is_some_and(|kk| i >= kk) { H_SAISIE * p } else { 0.0 };
    prefixe + i as f32 * PAS_LIGNE * p + decalage
}

/// Bande de la ligne d'arborescence `i` dans la zone liste (comp `.row.t-row{height:32px;
/// margin:1px 8px}`) : PURE, testée — la marge 1 px par côté garde les bandes séparées des
/// voisines (chevauchement hover/sélection signalé par Gilles 2026-12-27).
fn rect_ligne_arbre(contenu: Rect, index: usize, prefixe: f32, scroll: f32, p: f32, k: Option<usize>) -> Rect {
    let y = contenu.top() + y_slot(index, k, prefixe, p) - scroll;
    Rect::from_min_size(
        pos2(contenu.left() + 8.0 * p, y + MARGE_LIGNE * p),
        egui::vec2(contenu.width() - 16.0 * p, H_LIGNE * p),
    )
}

/// Une ligne de l'arborescence au comp `.t-row` : guides 1 px par niveau, twisty 20×30 pivotant,
/// icône dossier en trait, nom TEXT, tag FAINT italique à droite. Pastille hover `--p2`,
/// sélection accent translucide (REQ-05/07/09).
#[allow(clippy::too_many_arguments)]
fn peindre_ligne_arbre(
    ui: &mut egui::Ui,
    peinture: egui::Painter,
    rect: Rect,
    etat: &mut EtatPanneauProjet,
    ligne: &LigneArbre,
    actif: bool,
    p: f32,
    profondeur: usize,
    index: usize,
) {
    let selected = etat.selection.as_ref().is_some_and(|s| s == &ligne.chemin);

    // Pastilles hover/sélection (comp `.t-row:hover{background:var(--p2)}` / `.sel{background:
    // rgba(90,162,255,.14)}`) — radius 7 (comp `.row.t-row{border-radius:7px}`). Le clic est
    // traité PLUS BAS (après la case twisty) : un clic visant le twisty ne doit jamais
    // sélectionner la ligne.
    let mut resp_ligne = None;
    if actif {
        let resp = ui.interact(rect, Id::new(("projet_ligne", profondeur, index)), Sense::click());
        if selected {
            peinture.rect_filled(rect, CornerRadius::same((7.0 * p).round() as u8), selection_fond());
        } else if resp.hovered() {
            peinture.rect_filled(rect, CornerRadius::same((7.0 * p).round() as u8), super::P2);
        }
        // Focus ring clavier 2 px accent quand l'anneau du panneau est sur l'arbre (REQ-25) —
        // il entoure la ligne sélectionnée.
        if selected && etat.focus == ZoneFocus::Arbre {
            peinture.rect_stroke(
                rect.expand(super::rail::FOCUS_RING_W * p),
                CornerRadius::same(((7.0 + super::rail::FOCUS_RING_W) * p).round() as u8),
                Stroke::new(super::rail::FOCUS_RING_W * p, super::ACCENT),
                egui::StrokeKind::Middle,
            );
        }
        resp_ligne = Some(resp);
    } else if selected {
        peinture.rect_filled(rect, CornerRadius::same((7.0 * p).round() as u8), selection_fond());
    }

    let cy = rect.center().y;
    let mut x = rect.left() + 6.0 * p; // padding-left comp.

    // Guides d'indentation 1 px discrets par niveau (comp `.gd::before` : left:8px, --line .5).
    let guide = Stroke::new(p, Color32::from_rgba_unmultiplied(super::LINE.r(), super::LINE.g(), super::LINE.b(), 128));
    for g in 0..ligne.profondeur {
        let x_g = x + g as f32 * LARGEUR_GUIDE * p + 8.0 * p;
        peinture.line_segment(
            [pos2(x_g, rect.top() - 1.0 * p), pos2(x_g, rect.bottom() + 2.0 * p)],
            guide,
        );
    }
    x += ligne.profondeur as f32 * LARGEUR_GUIDE * p;

    // Twisty (comp `.t-twist` 20×30) — chevrons fins pivotants .16 s ; SEULEMENT s'il y a des
    // sous-dossiers à dérouler (dossiers seuls à l'écran). UN SEUL `interact` par case : hover
    // et clic viennent du même respond (pas de double interaction).
    let mut twisty_clic = false;
    if ligne.a_enfants {
        let rect_twist = Rect::from_min_size(pos2(x, cy - 15.0 * p), egui::vec2(LARGEUR_TWISTY * p, 30.0 * p));
        let centre = rect_twist.center();
        let angle = angle_twisty(etat, &ligne.chemin);
        // L'easing de 0,16 s a besoin de frames : sans re-repeint planifié tant que l'animation
        // court, le chevron figerait entre 0° et 90° jusqu'au prochain geste (revue step-04 F-E).
        if angle > 0.0 && (angle - TWISTY_PLEIN_DEG).abs() > 0.5 {
            ui.ctx().request_repaint();
        }
        let couleur = if actif {
            let resp = ui.interact(rect_twist, Id::new(("projet_twisty", profondeur, index)), Sense::click());
            twisty_clic = resp.clicked();
            if resp.hovered() {
                peinture.rect_filled(rect_twist, CornerRadius::same((5.0 * p).round() as u8), hover_twisty());
                super::TEXT
            } else {
                super::FAINT
            }
        } else {
            super::FAINT
        };
        peindre_chevron(&peinture, centre, 6.0 * p, angle, couleur, p);
        if twisty_clic {
            etat.basculer(&ligne.chemin); // fraîcheur INV-3 : dépliage = re-read du disque.
            ui.ctx().request_repaint();
        }
    }

    // Clic sur la ligne : sélection SANS navigation (REQ-07) — JAMAIS quand le clic vise la case
    // twisty (elle vient de basculer le dépliage).
    if let Some(resp) = resp_ligne {
        if resp.clicked() && !twisty_clic {
            etat.selectionner(ligne.chemin.clone());
            ui.ctx().request_repaint();
        }
    }
    x += LARGEUR_TWISTY * p;

    // Icône dossier en trait (comp `ICO_DIR`, viewBox 24) — FAINT au repos, ACCENT sélectionné.
    let couleur_icone = if selected { super::ACCENT } else { super::FAINT };
    peindre_icone_dossier(&peinture, pos2(x + 6.5 * p, cy), 13.0 * p, couleur_icone, p);
    x += 13.0 * p + 8.0 * p; // icône 13 + gap 8 (comp `.t-row{gap:4px}` + marge icône).

    // Nom du dossier — TEXT (comp `.row{font-size:.8rem}` → 13 px ici).
    let g_nom = ui.ctx().fonts(|f| {
        f.layout_no_wrap(ligne.nom.clone(), egui::FontId::new(13.0, egui::FontFamily::Proportional), super::TEXT)
    });
    peinture.galley(pos2(x, cy - g_nom.size().y * 0.5), g_nom, super::TEXT);

    // Tag discret à droite (REQ-09) — « (vide) »/« (illisible) », FAINT italique (comp).
    if let Some(tag) = ligne.tag {
        let texte = if tag == TagLigne::Vide { W_VIDE } else { W_ILLISIBLE };
        let job = egui::text::LayoutJob {
            text: texte.to_owned(),
            sections: vec![egui::text::LayoutSection {
                leading_space: 0.0,
                byte_range: 0..texte.len(),
                format: egui::text::TextFormat {
                    font_id: egui::FontId::new(10.5, egui::FontFamily::Proportional),
                    color: super::FAINT,
                    italics: true,
                    ..Default::default()
                },
            }],
            ..Default::default()
        };
        let g = ui.ctx().fonts(|f| f.layout_job(job));
        peinture.galley(
            pos2(rect.right() - 10.0 * p - g.size().x, cy - g.size().y * 0.5),
            g,
            super::FAINT,
        );
    }
}

/// Champ de création en ligne (REQ-12 — comp `.new-input` : bordure gauche accent 2 px, fond P2,
/// saisie nue, indice FAINT à droite). Saisie via `TextEdit::singleline` + `lock_focus` (l'idiome
/// composeur du chat) : le champ garde le focus tant qu'il est ouvert — les clics inertes du
/// backdrop ne peuvent pas le voler.
#[allow(clippy::too_many_arguments)]
fn peindre_champ_creation(
    ui: &mut egui::Ui,
    peinture: egui::Painter,
    rect: Rect,
    etat: &mut EtatPanneauProjet,
    _actif: bool,
    p: f32,
    indent: f32,
) {
    // Indentation comme ligne enfant (décision Gilles 2026-12-27) : en place, le champ s'aligne
    // sur la colonne enfant du dossier choisi ; 0 en tête de liste.
    let content_x = rect.left() + 6.0 * p + indent;
    peinture.rect_filled(rect, CornerRadius::ZERO, super::P2);
    peinture.line_segment(
        [pos2(content_x, rect.min.y), pos2(content_x, rect.max.y)],
        Stroke::new(2.0 * p, super::ACCENT), // comp `border-left:2px solid var(--accent)`.
    );
    let g_plus = ui.ctx().fonts(|f| {
        // « + » ASCII — le « ＋ » du comp (U+FF0B) est un tofu carré dans la police egui (constaté
        // 2026-12-27) ; « + » rend le même signe sans dépendance de glyphe.
        f.layout_no_wrap("+".to_owned(), egui::FontId::new(13.0, egui::FontFamily::Proportional), super::ACCENT)
    });
    let g_indice = ui.ctx().fonts(|f| {
        f.layout_no_wrap(W_INDICE_CREATION.to_owned(), egui::FontId::new(10.0, egui::FontFamily::Proportional), super::FAINT)
    });
    let (_plus_x, plus_y) = (g_plus.size().x, g_plus.size().y);
    let (indice_x, indice_y) = (g_indice.size().x, g_indice.size().y); // tailles AVANT les moves.
    peinture.galley(pos2(content_x + 5.0 * p, rect.center().y - plus_y * 0.5), g_plus, super::ACCENT);
    peinture.galley(
        pos2(rect.right() - 8.0 * p - indice_x, rect.center().y - indice_y * 0.5),
        g_indice,
        super::FAINT,
    );

    // Le TextEdit vit dans une sous-ui allouée entre le « ＋ » et l'indice. Le focus est demandé
    // UNE fois à l'ouverture : `focus_pris` est LU avant la closure (qui capture `nom`, emprunt
    // mutuel de `etat.creation`) et POSÉ après — pas de double emprunt.
    let x_saisie = content_x + (LARGEUR_TWISTY + 13.0 + 8.0) * p; // colonne NOM de la ligne enfant (twist 20 + icône 13 + jour 8) — le texte s'aligne sur les noms des enfants.
    let largeur_saisie = (rect.right() - 8.0 * p - indice_x - 8.0 * p - x_saisie).max(40.0 * p);
    // Cellule de saisie centrée au milieu du rang : la hauteur naturelle du TextEdit singleline
    // est `row_height` de la police 13 (egui pose le widget EN HAUT de la ui, il ne le centre
    // pas — `vertical_centered` centre horizontalement, pas verticalement). On lui alloue un rect
    // de cette hauteur centré sur `rect.center().y` — le « + » et le texte partagent ainsi le
    // milieu de la cellule (demande Gilles 2026-12-27).
    let row_h = ui.ctx().fonts(|f| f.row_height(&egui::FontId::new(13.0, egui::FontFamily::Proportional)));
    let inner = Rect::from_min_size(pos2(x_saisie, rect.center().y - row_h * 0.5), egui::vec2(largeur_saisie, row_h));
    let focus_pris = etat.creation.as_ref().is_some_and(|c| c.focus_pris);
    let mut nom = None;
    if let Some(c) = etat.creation.as_mut() {
        nom = Some(&mut c.nom);
    }
    let Some(nom) = nom else { return };
    ui.allocate_new_ui(egui::UiBuilder::new().max_rect(inner), |ui| {
        let edit = egui::TextEdit::singleline(nom)
            .id(Id::new("projet_champ_creation"))
            .font(egui::FontId::new(13.0, egui::FontFamily::Proportional)) // police du nom de ligne (comp `.row{font-size:.8rem}`)
            .text_color(super::TEXT)
            .frame(false)
            .desired_width(f32::INFINITY)
            .vertical_align(egui::Align::Center)
            // Le champ garde le focus tant qu'il est ouvert (les clics inertes du backdrop ne
            // doivent pas relâcher la saisie — idiome composeur du chat).
            .lock_focus(true);
        let reponse = ui.add(edit);
        if !focus_pris {
            reponse.request_focus();
        }
    });
    if !focus_pris {
        if let Some(c) = etat.creation.as_mut() {
            c.focus_pris = true;
        }
    }
}

/// Pied du panneau (comp `.m-foot` : fond --soft, bordure haute, chemin mono FAINT à gauche,
/// « Ouvrir ce dossier » fantôme puis « Créer le projet ici » accent à droite — ordre gauche→
/// droite validé Gilles 2026-12-27, l'ordre Tab suit).
#[allow(clippy::too_many_arguments)]
fn peindre_pied(
    ui: &mut egui::Ui,
    rect: Rect,
    etat: &mut EtatPanneauProjet,
    actif: bool,
    p: f32,
    profondeur: usize,
    gestes: &mut GestesPanneauProjet,
) {
    // Fond SOFT d'abord, puis la bordure haute LINE (dans l'autre ordre, le remplissage
    // effacerait le trait).
    ui.painter().rect_filled(rect, CornerRadius::ZERO, super::SOFT);
    ui.painter().line_segment(
        [pos2(rect.left(), rect.top()), pos2(rect.right(), rect.top())],
        Stroke::new(p, super::LINE),
    );

    // Chemin mono FAINT (comp `.path` : ui-monospace .7rem, max-width 38 %, ellipsis).
    let chemin = etat.chemin_pied();
    let largeur_max = (rect.width() * 0.38).max(80.0 * p);
    let galley = ui.ctx().fonts(|f| {
        f.layout_no_wrap(chemin.clone(), egui::FontId::new(11.0, egui::FontFamily::Monospace), super::FAINT)
    });
    let (galley, tronque) = if galley.size().x > largeur_max {
        // Ellipsis honnête : troncature par caractères avec « … » (jamais de coupe silencieuse).
        let brut = chemin.trim_end();
        let mut tete: String = brut.chars().take((largeur_max / (6.2 * p)).max(4.0) as usize).collect();
        tete.push('…');
        let g = ui.ctx().fonts(|f| {
            f.layout_no_wrap(tete, egui::FontId::new(11.0, egui::FontFamily::Monospace), super::FAINT)
        });
        (g, true)
    } else {
        (galley, false)
    };
    let _ = tronque;
    ui.painter().galley(
        pos2(rect.left() + 14.0 * p, rect.center().y - galley.size().y * 0.5),
        galley,
        super::FAINT,
    );

    if !actif {
        return;
    }

    // Boutons à droite — ordre du comp : fantôme « Ouvrir ce dossier » PUIS accent « Créer le
    // projet ici » (gauche→droite ; décision 2026-12-27 : l'ordre Tab suit le même sens).
    let h_bouton = 32.0 * p;
    let y_bouton = rect.center().y - h_bouton * 0.5;
    let galley_creer = ui.ctx().fonts(|f| {
        f.layout_no_wrap(W_CREER_LE_PROJET_ICI.to_owned(), egui::FontId::new(12.0, egui::FontFamily::Proportional), PRIMAIRE_TEXTE)
    });
    let galley_ouvrir = ui.ctx().fonts(|f| {
        f.layout_no_wrap(W_OUVRIR_CE_DOSSIER.to_owned(), egui::FontId::new(11.5, egui::FontFamily::Proportional), super::TEXT)
    });
    let l_creer = galley_creer.size().x + 32.0 * p;
    let l_ouvrir = galley_ouvrir.size().x + 28.0 * p;
    let x_creer = rect.right() - 14.0 * p - l_creer;
    let x_ouvrir = x_creer - 10.0 * p - l_ouvrir;
    let rect_creer = Rect::from_min_size(pos2(x_creer, y_bouton), egui::vec2(l_creer, h_bouton));
    let rect_ouvrir = Rect::from_min_size(pos2(x_ouvrir, y_bouton), egui::vec2(l_ouvrir, h_bouton));

    // E15 S1 (AD-35) — état Occupe : boutons du pied DÉSACTIVÉS (comp `.btn-primary.busy` :
    // accent pulsé 1,6 s + libellé « Installation… » ; `.btn-ghost:disabled` : opacité .45),
    // arborescence intacte, clic pendant le vol = no-op (garde structurelle + shell).
    if etat.installation == EtatInstallation::Occupe {
        peindre_pied_occupe(ui, rect_creer, rect_ouvrir, p);
        return;
    }

    // Cible du pied capturée AVANT la peinture des boutons (REQ-11 : sélection, sinon le
    // dossier courant) — les deux boutons la portent dans leur geste.
    let cible = etat.cible_pied();
    peindre_bouton_pied(
        ui,
        rect_ouvrir,
        galley_ouvrir,
        if etat.focus == ZoneFocus::BoutonOuvrir { super::ACCENT } else { super::LINE },
        false,
        Id::new(("projet_bouton_ouvrir", profondeur)),
        &cible,
        gestes,
        false,
    );
    peindre_bouton_pied(
        ui,
        rect_creer,
        galley_creer,
        super::ACCENT,
        true,
        Id::new(("projet_bouton_creer", profondeur)),
        &cible,
        gestes,
        etat.focus == ZoneFocus::BoutonCreer,
    );
}

/// Pied en état Occupe (E15 S1, AD-35) : « Créer le projet ici » prend l'état occupé de
/// Réglages « Test en cours » — accent pulsé (phase-mur 1,6 s, comp `@keyframes occupe`), libellé
/// FIGÉ « Installation… », AUCUNE interaction ; « Ouvrir ce dossier » désactivé (comp
/// `.btn-ghost:disabled{opacity:.45}`).
fn peindre_pied_occupe(ui: &egui::Ui, rect_creer: Rect, rect_ouvrir: Rect, p: f32) {
    // « Ouvrir ce dossier » désactivé — mêmes tracés que le fantôme, opacité .45 (comp).
    let galley_ouvrir = ui.ctx().fonts(|f| {
        f.layout_no_wrap(W_OUVRIR_CE_DOSSIER.to_owned(), egui::FontId::new(11.5, egui::FontFamily::Proportional), super::TEXT)
    });
    let r = CornerRadius::same((8.0 * p).round() as u8);
    let couleur_desactivee = |c: Color32| {
        Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (c.a() as f32 * 0.45) as u8)
    };
    ui.painter().rect_stroke(rect_ouvrir, r, Stroke::new(p, couleur_desactivee(super::LINE)), egui::StrokeKind::Middle);
    ui.painter().galley(
        rect_ouvrir.center() - galley_ouvrir.size() * 0.5,
        galley_ouvrir,
        couleur_desactivee(super::TEXT),
    );

    // « Installation… » — accent pulsé (luminosité 1.0 ↔ 0.7, période 1,6 s, phase au mur).
    let galley_occupe = ui.ctx().fonts(|f| {
        f.layout_no_wrap(
            W_INSTALLATION_EN_COURS.to_owned(),
            egui::FontId::new(12.0, egui::FontFamily::Proportional),
            PRIMAIRE_TEXTE,
        )
    });
    let fond = eclaircir(super::ACCENT, facteur_pulsation_occupe());
    ui.painter().rect_filled(rect_creer, r, fond);
    ui.painter().rect_stroke(rect_creer, r, Stroke::new(p, fond), egui::StrokeKind::Middle);
    ui.painter().galley(rect_creer.center() - galley_occupe.size() * 0.5, galley_occupe, PRIMAIRE_TEXTE);
}

/// Bouton du pied — fantôme (bordure LINE, hover P2/bordure FAINT) ou accent (fond ACCENT,
/// hover éclairci, texte sombre). Focus ring 2 px quand l'anneau local l'y a amené (REQ-25).
#[allow(clippy::too_many_arguments)]
fn peindre_bouton_pied(
    ui: &mut egui::Ui,
    rect: Rect,
    galley: std::sync::Arc<egui::Galley>,
    bordure: Color32,
    accent: bool,
    id: Id,
    cible: &Path,
    gestes: &mut GestesPanneauProjet,
    focus_ring: bool,
) {
    let p = ui.pixels_per_point();
    let resp = ui.interact(rect, id, Sense::click());
    let r = CornerRadius::same((8.0 * p).round() as u8);
    let mut fond;
    let mut bord = bordure;
    if accent {
        // bouton-primary DESIGN.md : fond accent aplati (arbitrage gradient du comp déjà acté
        // pour le chat), hover = éclaircissement (comp `filter:brightness(1.08)`).
        fond = super::ACCENT;
        if resp.hovered() {
            fond = eclaircir(super::ACCENT, 1.08); // comp `filter:brightness(1.08)`.
            bord = fond;
        }
    } else {
        fond = Color32::TRANSPARENT;
        if resp.hovered() {
            fond = super::P2;
            bord = super::FAINT;
        }
    }
    ui.painter().rect_filled(rect, r, fond);
    ui.painter().rect_stroke(rect, r, Stroke::new(p, bord), egui::StrokeKind::Middle);
    ui.painter().galley(rect.center() - galley.size() * 0.5, galley, if accent { PRIMAIRE_TEXTE } else { super::TEXT });
    if focus_ring {
        ui.painter().rect_stroke(
            rect.expand(super::rail::FOCUS_RING_W * p),
            CornerRadius::same(((8.0 + super::rail::FOCUS_RING_W) * p).round() as u8),
            Stroke::new(super::rail::FOCUS_RING_W * p, super::ACCENT),
            egui::StrokeKind::Middle,
        );
    }
    if resp.clicked() {
        if accent {
            gestes.creer = Some(cible.to_path_buf()); // REQ-16/17 : root d'un NOUVEAU projet.
        } else {
            gestes.ouvrir = Some(cible.to_path_buf()); // REQ-18 : reprise telle quelle.
        }
        ui.ctx().request_repaint();
    }
}

/// ✕ de sortie (comp `.m-x`) — mode Clôturer SEULEMENT : hover rouge-foncé destructif.
fn peindre_croix_sortie(
    ui: &mut egui::Ui,
    rect: Rect,
    actif: bool,
    p: f32,
    profondeur: usize,
    gestes: &mut GestesPanneauProjet,
) {
    let taille = egui::vec2(30.0 * p, 24.0 * p);
    let zone = Rect::from_min_max(
        pos2(rect.right() - 8.0 * p - taille.x, rect.top() + 6.0 * p),
        pos2(rect.right() - 8.0 * p, rect.top() + 6.0 * p + taille.y),
    );
    let resp = ui.interact(zone, Id::new(("projet_croix", profondeur)), Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(zone, CornerRadius::same((6.0 * p).round() as u8), super::CLOSE_HOVER_BG);
    }
    let couleur = if resp.hovered() { super::CLOSE_HOVER_TEXT } else { super::FAINT };
    let g = ui.ctx().fonts(|f| f.layout_no_wrap("✕".to_owned(), egui::FontId::new(13.0, egui::FontFamily::Proportional), couleur));
    ui.painter().galley(zone.center(), g, couleur);
    if actif && resp.clicked() {
        gestes.annuler = true; // REQ-24 : annuler préserve le projet chargé.
        ui.ctx().request_repaint();
    }
}

/// Clavier local du panneau (REQ-10/25 + décisions Gilles 2026-12-27). Ordre de priorité :
/// création ouverte (saisie/Entrée/Échap) → zones Arbre (↑↓/Entrée) / boutons du pied (Entrée).
/// Tab : cycle LOCAL Arbre → Ouvrir → Créer (le cycle global est écarté par le shell).
fn gerer_clavier(
    ui: &mut egui::Ui,
    _rect: Rect,
    etat: &mut EtatPanneauProjet,
    _actif: bool,
    lignes: &[LigneArbre],
    p: f32,
    gestes: &mut GestesPanneauProjet,
) {
    // --- E15 S1 : CONFIRMATION ouverte — Entrée/Échap lui appartiennent EN PRIORITÉ ------------
    // (AD-36 cas B : « Entrée active / Échap annule » — idiome champ « Nouveau dossier »).
    if etat.confirmation.is_some() {
        if ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            gestes.confirmer = true;
            ui.ctx().request_repaint();
        } else if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            gestes.annuler_confirmation = true;
            ui.ctx().request_repaint();
        }
        return;
    }

    // --- E15 S1 : état Occupe — aucun geste de pied (boutons désactivés, AD-35) -----------------
    if etat.installation == EtatInstallation::Occupe {
        return;
    }
    // --- Création ouverte : la saisie lui appartient -------------------------------------------
    // Garde STRUCTURELLE `creation.is_some()` seule — PAS de garde « le TextEdit a le focus
    // egui » : le focus egui du champ ne tient pas d'un frame à l'autre (constaté sur build
    // réel, revue visuelle backlog 16 : Entrée/Échap jamais vus par `gerer_clavier`), alors que
    // le contrat comp affiche l'indice « Entrée : créer · Échap : annuler » TANT QUE le champ
    // est ouvert — la touche appartient au champ ouvert, point. La saisie clavier, elle, passe
    // par le TextEdit (focus réel) ; ce routage-ci ne fait que consommer Entrée/Échap.
    if etat.creation.is_some() {
        if ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            etat.valider_creation(); // REQ-13 : crée dans la sélection, sélectionne le neuf.
            ui.ctx().request_repaint();
        } else if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            etat.annuler_creation(); // REQ-12 : Échap annule le champ, panneau intact.
            ui.ctx().request_repaint();
        }
        return; // Tab inertes tant que le champ est ouvert (contrat comp : Entrée/Échap seules sorties).
    }

    // --- Tab local (REQ-25) : Arbre → Ouvrir → Créer → Arbre ------------------------------------
    if ui.input(|i| i.key_pressed(egui::Key::Tab)) {
        let backward = ui.input(|i| i.modifiers.shift);
        etat.focus = if backward {
            match etat.focus {
                ZoneFocus::Arbre => ZoneFocus::BoutonCreer,
                ZoneFocus::BoutonOuvrir => ZoneFocus::Arbre,
                ZoneFocus::BoutonCreer => ZoneFocus::BoutonOuvrir,
            }
        } else {
            etat.focus.suivant()
        };
        ui.ctx().request_repaint();
    }

    // --- Zone Arbre : ↑↓ déplace, Entrée descend (REQ-10) ---------------------------------------
    if etat.focus == ZoneFocus::Arbre {
        if ui.input(|i| i.key_pressed(egui::Key::ArrowDown)) {
            etat.deplacer_selection(lignes, 1);
            rendre_selection_visible(ui, etat, lignes, p);
            ui.ctx().request_repaint();
        }
        if ui.input(|i| i.key_pressed(egui::Key::ArrowUp)) {
            etat.deplacer_selection(lignes, -1);
            rendre_selection_visible(ui, etat, lignes, p);
            ui.ctx().request_repaint();
        }
        if ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            etat.descendre(); // déplie + sélectionne le premier sous-dossier (re-aplati dedans).
            let lignes = etat.lignes();
            rendre_selection_visible(ui, etat, &lignes, p);
            ui.ctx().request_repaint();
        }
        return;
    }

    // --- Boutons du pied : Entrée active le bouton visé (REQ-25) --------------------------------
    if ui.input(|i| i.key_pressed(egui::Key::Enter)) {
        match etat.focus {
            ZoneFocus::BoutonOuvrir => gestes.ouvrir = Some(etat.cible_pied()),
            ZoneFocus::BoutonCreer => gestes.creer = Some(etat.cible_pied()),
            ZoneFocus::Arbre => {}
        }
        if !matches!(etat.focus, ZoneFocus::Arbre) {
            ui.ctx().request_repaint();
        }
    }
}

/// Ramène la ligne sélectionnée dans la vue après un geste clavier (↑↓/Entrée).
fn rendre_selection_visible(ui: &egui::Ui, etat: &mut EtatPanneauProjet, lignes: &[LigneArbre], p: f32) {
    let Some(sel) = &etat.selection else { return };
    let Some(index) = lignes.iter().position(|l| &l.chemin == sel) else { return };
    let zone_h = (H_LISTE - 8.0) * p; // zone liste moins le padding 4×2 (comp `.rows`).
    let k = etat.index_creation(lignes);
    etat.rendre_visible(index, p, zone_h, k);
    let _ = ui;
}

/// Angle du chevron (degrees) — pivot .16 s ease échantillonné au mur (comp `transition:
/// transform .16s ease`) ; au terme 90° déplié / 0° replié. Un re-bascule en cours repart de la
/// pose courante (approximation CSS documentée : l'instant du basculement est re-daté).
fn angle_twisty(etat: &EtatPanneauProjet, chemin: &Path) -> f32 {
    let maintenant = std::time::Instant::now();
    let Some(debut) = etat.anims.get(chemin) else {
        return if etat.deploies.contains(chemin) { TWISTY_PLEIN_DEG } else { 0.0 };
    };
    let u = ((maintenant.duration_since(*debut).as_secs_f32()) / TWISTY_S).clamp(0.0, 1.0);
    let e = super::css_bezier(u, 0.25, 0.1, 0.25, 1.0); // `ease` CSS standard (arbitrage pressed_scale).
    let cible = if etat.deploies.contains(chemin) { TWISTY_PLEIN_DEG } else { 0.0 };
    let depart = if cible > 0.0 { 0.0 } else { TWISTY_PLEIN_DEG };
    depart + (cible - depart) * e
}

/// Chevron fin (comp `ICO_CHEV` viewBox 24 `M9 6l6 6-6 6`, stroke 2.6) pivoté de `angle_deg`
/// autour de son centre — deux segments tracés trigonométriquement (tout est traçable en egui).
fn peindre_chevron(peinture: &egui::Painter, centre: egui::Pos2, taille: f32, angle_deg: f32, couleur: Color32, p: f32) {
    let stroke = Stroke::new(2.0 * p, couleur);
    let rad = angle_deg.to_radians();
    let (sin, cos) = rad.sin_cos();
    // Points du comp en unités viewBox centrées sur (12,12), échelle `taille/12`.
    let pts = [(9.0f32, 6.0f32), (15.0, 12.0), (9.0, 18.0)];
    let transforme = |x: f32, y: f32| {
        let (dx, dy) = ((x - 12.0) * taille / 12.0, (y - 12.0) * taille / 12.0);
        pos2(centre.x + dx * cos - dy * sin, centre.y + dx * sin + dy * cos)
    };
    let a = transforme(pts[0].0, pts[0].1);
    let b = transforme(pts[1].0, pts[1].1);
    let c = transforme(pts[2].0, pts[2].1);
    peinture.line_segment([a, b], stroke);
    peinture.line_segment([b, c], stroke);
}

/// Icône dossier en trait (comp `ICO_DIR` viewBox 24 `M3 7a2 2 0 0 1 2-2h4l2.2 2.6H19A2 2 0 0 1
/// 21 9.6V17a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z`, stroke 2) — contourapproché par segments, coins
/// arrondis approximés (13 px : la fidélité du comp tient à l'échelle).
pub(crate) fn peindre_icone_dossier(peinture: &egui::Painter, centre: egui::Pos2, taille: f32, couleur: Color32, p: f32) {
    let stroke = Stroke::new(1.8 * p, couleur);
    let s = taille / 24.0; // échelle viewBox → points.
    let pt = |x: f32, y: f32| pos2(centre.x + (x - 12.0) * s, centre.y + (y - 12.0) * s);
    // Contour : gauche-bas → haut-gauche (onglet) → droite → bas → fermeture.
    let contour = [
        pt(3.0, 17.0), pt(3.0, 7.0), pt(5.0, 5.0), pt(9.0, 5.0), pt(11.2, 7.6), pt(19.0, 7.6),
        pt(21.0, 9.6), pt(21.0, 17.0), pt(19.0, 19.0), pt(5.0, 19.0), pt(3.0, 17.0),
    ];
    for segment in contour.windows(2) {
        peinture.line_segment([segment[0], segment[1]], stroke);
    }
}

// --- Tests : sémantique pure + disque temporaire zéro-dépendance -----------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    /// Home fixture sur disque temporaire : `home/{alpha/{a1 (vide), a2 (avec fichier)},
    /// bata (avec fichier), video (vide)}`. Le « disque » est VRAI — le dépliage re-read
    /// réellement (fraîcheur INV-3 testée en conditions réelles). Chaque appel crée son propre
    /// répertoire (compteur atomic) ; les tests nettoient via `remove_dir_all`.
    fn fixture() -> (EtatPanneauProjet, PathBuf) {
        static COMPTEUR_FIXTURE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let n = COMPTEUR_FIXTURE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let home = std::env::temp_dir().join(format!("bmad-panneau-fixture-{}-{}", std::process::id(), n));
        std::fs::create_dir_all(home.join("alpha/a1")).expect("fixture : alpha/a1");
        std::fs::create_dir_all(home.join("alpha/a2")).expect("fixture : alpha/a2");
        std::fs::write(home.join("alpha/a2/fichier.txt"), b"x").expect("fixture : fichier de a2");
        std::fs::create_dir_all(home.join("bata")).expect("fixture : bata");
        std::fs::write(home.join("bata/fichier.txt"), b"x").expect("fixture : fichier de bata");
        std::fs::create_dir_all(home.join("video")).expect("fixture : video");
        let etat = EtatPanneauProjet {
            mode: Mode::Bloquant,
            home: home.clone(),
            selection: None,
            deploies: HashSet::new(),
            cache: HashMap::new(),
            anims: HashMap::new(),
            creation: None,
            confirmation: None,
            installation: EtatInstallation::default(),
            erreur: None,
            focus: ZoneFocus::default(),
            scroll: 0.0,
            gestes: GestesPanneauProjet::default(),
        };
        (etat, home)
    }

    /// REQ-05/06 — aplati preorder, ordre trié, SOUS-ARBRES DÉPLIÉS seulement (jamais l'arbre
    /// entier : `alpha` replié → ses enfants n'apparaissent pas).
    #[test]
    fn lignes_aplaties_preorder_triées_et_paresseuses() {
        let (mut etat, home) = fixture();
        let lignes = etat.lignes();
        let noms: Vec<&str> = lignes.iter().map(|l| l.nom.as_str()).collect();
        assert_eq!(noms, vec!["alpha", "bata", "video"], "premier niveau trié, dossiers seuls");
        assert_eq!(lignes[0].profondeur, 0);
        assert!(lignes[0].a_enfants && !lignes[0].deplie);

        // Dépliage d'alpha : le cache du dossier est INVALIDÉ (fraîcheur INV-3 — re-read réel
        // au dépliage), puis ses enfants apparaissent JUSTE après lui (preorder, profondeur +1).
        etat.deplier(&home.join("alpha"));
        assert!(!etat.cache.contains_key(&home.join("alpha")), "dépliage : cache invalidé (INV-3)");
        let lignes = etat.lignes();
        let noms: Vec<&str> = lignes.iter().map(|l| l.nom.as_str()).collect();
        assert_eq!(noms, vec!["alpha", "a1", "a2", "bata", "video"]);
        assert_eq!(lignes[1].profondeur, 1);
        // a1 est vide (aucune entrée), a2 a un fichier mais pas de sous-dossier — tag honnête.
        assert_eq!(lignes[1].tag, Some(TagLigne::Vide));
        assert_eq!(lignes[2].tag, None, "dossier avec fichiers mais sans sous-dossier : PAS « vide »");
        assert!(!lignes[2].a_enfants, "fichiers seuls : rien à dérouler (dossiers seuls à l'écran)");
        std::fs::remove_dir_all(&home).ok();
    }

    /// Décision Gilles 2026-12-27 : les entrées cachées (préfixe « . ») n'apparaissent pas à
    /// l'arborescence d'exploration de la création de projet ; `vide` reste la vérité disque.
    #[test]
    fn fichiers_caches_masques_a_l_arborescence() {
        let home = std::env::temp_dir().join(format!("bmad-panneau-caches-{}", std::process::id()));
        std::fs::remove_dir_all(&home).ok();
        std::fs::create_dir_all(home.join(".cache")).expect("fixture : .cache");
        std::fs::create_dir_all(home.join(".ssh")).expect("fixture : .ssh");
        std::fs::create_dir_all(home.join("visible")).expect("fixture : visible");
        let lu = lire_dossier(&home);
        assert_eq!(lu.sous_dossiers, vec!["visible".to_owned()], "cachés masqués, visibles montrés");
        assert!(!lu.vide, "la vacuité reste la vérité DISQUE (toutes entrées comprises)");
        // Contenu exclusivement caché : rien à dérouler, pas de faux « (vide) » non plus.
        std::fs::write(home.join(".cache/secret"), b"x").expect("fixture : fichier caché");
        let lu2 = lire_dossier(&home.join(".cache"));
        assert!(lu2.sous_dossiers.is_empty(), "dossier caché : rien à dérouler");
        assert!(!lu2.vide, "le fichier caché compte comme contenu (honnêteté disque)");
        std::fs::remove_dir_all(&home).ok();
    }

    /// REQ-07 — le clic sélectionne sans naviguer ; REQ-10 : ↑↓ déplacent sur l'aplati, Entrée
    /// descend dans les sous-répertoires (déplie + premier sous-dossier).
    #[test]
    fn selection_et_navigation_clavier() {
        let (mut etat, home) = fixture();

        // Sélection par clic (REQ-07) : sans navigation — la base reste $HOME.
        etat.selectionner(home.join("bata").clone());
        assert_eq!(etat.cible_pied(), home.join("bata"));

        // ↓ sans sélection → première ligne ; ↑↓ bornés sans bouclage.
        let (mut etat2, home2) = fixture();
        let lignes2 = etat2.lignes();
        etat2.deplacer_selection(&lignes2, 1);
        assert_eq!(etat2.selection, Some(home2.join("alpha")));
        etat2.deplacer_selection(&lignes2, -1);
        assert_eq!(etat2.selection, Some(home2.join("alpha")), "borne basse : pas de bouclage");

        // Entrée sur alpha (déplié) : descend + sélectionne le premier sous-dossier (a1).
        let (mut etat3, home3) = fixture();
        etat3.deplier(&home3.join("alpha"));
        etat3.selectionner(home3.join("alpha"));
        etat3.descendre();
        assert_eq!(etat3.selection, Some(home3.join("alpha/a1")), "Entrée descend dans les sous-dossiers");

        // Entrée sur un dossier SANS sous-dossier : dépliage seul, sélection intacte (matrice).
        etat3.selectionner(home3.join("alpha/a1"));
        etat3.descendre();
        assert_eq!(etat3.selection, Some(home3.join("alpha/a1")), "sans sous-dossier : la sélection ne bouge pas");
        assert!(etat3.deploies.contains(&home3.join("alpha/a1")), "dépliage seul");

        // Entrée sur un dossier REPLIERIÉ : déplie ET sélectionne le premier sous-dossier en UNE
        // action (régression revue step-04 F-C — le `lignes` de tête de frame est périmé après le
        // dépliage ; `descendre` re-aplatit lui-même).
        let (mut etat5, home5) = fixture();
        etat5.selectionner(home5.join("alpha"));
        assert!(!etat5.deploies.contains(&home5.join("alpha")), "précondition : replié");
        etat5.descendre();
        assert_eq!(etat5.selection, Some(home5.join("alpha/a1")), "une seule Entrée descend d'un dossier replié");
        std::fs::remove_dir_all(&home5).ok();

        std::fs::remove_dir_all(&home).ok();
        std::fs::remove_dir_all(&home2).ok();
        std::fs::remove_dir_all(&home3).ok();
    }

    /// REQ-08 — miettes depuis $HOME ; clic sur une miette sélectionne l'ancêtre (chaîne dépliée,
    /// ligne visible) ; la miette 0 remet à « aucune sélection ».
    #[test]
    fn miettes_et_clic_ancetres() {
        let (mut etat, home) = fixture();
        etat.deplier(&home.join("alpha"));
        let lignes = etat.lignes();
        etat.selectionner(home.join("alpha/a1"));
        let nom_home = home.file_name().expect("nom du home fixture").to_string_lossy().into_owned();
        assert_eq!(etat.miettes(), vec![nom_home, "alpha".to_owned(), "a1".to_owned()]);

        // Clic miette 1 (« alpha ») : sélectionne l'ancêtre.
        etat.clic_miette(1);
        assert_eq!(etat.selection, Some(home.join("alpha")));
        assert!(etat.deploies.contains(&home.join("alpha")));

        // Clic miette 0 ($HOME) : aucune sélection (idiome comp jump(0)).
        etat.clic_miette(0);
        assert_eq!(etat.selection, None);
        assert_eq!(etat.cible_pied(), home, "REQ-11 : sans sélection, le pied porte sur le courant");
        let _ = lignes;
        std::fs::remove_dir_all(&home).ok();
    }

    /// REQ-11/REQ-16 — la cible du pied suit la sélection, sinon le dossier courant.
    #[test]
    fn cible_pied_selection_ou_courant() {
        let (mut etat, home) = fixture();
        assert_eq!(etat.cible_pied(), home, "sans sélection : dossier courant ($HOME)");
        etat.selectionner(home.join("video"));
        assert_eq!(etat.cible_pied(), home.join("video"));
        assert!(etat.chemin_pied().ends_with("(root)"), "comp `.path` : suffixe (root)");
        assert!(etat.chemin_pied().starts_with("~/"), "abrégé ~/ sous $HOME");
        std::fs::remove_dir_all(&home).ok();
    }

    /// REQ-12 — « ＋ Nouveau dossier » : champ pré-rempli, Échap annule le champ (le panneau
    /// reste intact) ; la vue NE BOUGE PAS à l'ouverture du champ (décision Gilles 2026-12-27).
    #[test]
    fn creation_champ_pre_rempli_et_annulation() {
        let (mut etat, home) = fixture();
        etat.scroll = 120.0;
        etat.lancer_creation();
        let creation = etat.creation.as_ref().expect("champ ouvert");
        assert_eq!(creation.nom, W_NOM_DEFAUT);
        assert_eq!(etat.scroll, 120.0, "la vue ne bouge pas à l'ouverture du champ");
        etat.lancer_creation(); // no-op : déjà ouvert.
        etat.annuler_creation();
        assert!(etat.creation.is_none());
        assert_eq!(etat.focus, ZoneFocus::Arbre);
        std::fs::remove_dir_all(&home).ok();
    }

    /// Décision Gilles 2026-12-27 : sélectionner un AUTRE dossier avec le champ de création
    /// OUVERT annule la création (pas de re-ciblage silencieux) ; la même ligne ne fait rien ;
    /// la validation prend le champ AVANT de sélectionner → jamais d'auto-annulation.
    #[test]
    fn reselection_annule_la_creation() {
        let (mut etat, home) = fixture();
        etat.selectionner(home.join("bata"));
        etat.lancer_creation();
        assert!(etat.creation.is_some(), "champ ouvert");
        // Même ligne : la création survit.
        etat.selectionner(home.join("bata"));
        assert!(etat.creation.is_some(), "même ligne : la création survit");
        // Autre dossier : la création est annulée.
        etat.selectionner(home.join("video"));
        assert!(etat.creation.is_none(), "re-sélection : la création est annulée");
        // Valider après annulation : no-op (aucun dossier créé).
        etat.valider_creation();
        assert!(!home.join("video").join(W_NOM_DEFAUT).exists(), "no-op après annulation");
        std::fs::remove_dir_all(&home).ok();
    }

    /// REQ-13/14/15 — création réelle sur disque temporaire : dossier créé dans la sélection,
    /// sélectionné pour le pied, ancêtres dépliés ; collision → erreur typée, panneau intact.
    #[test]
    fn creation_disque_succes_et_collision() {
        static COMPTEUR: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let n = COMPTEUR.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let base = std::env::temp_dir().join(format!("bmad-panneau-projet-{}-{}", std::process::id(), n));
        std::fs::create_dir_all(&base).expect("base temporaire");
        // home factice SOUS le répertoire temporaire : la création cible un vrai disque.
        let mut etat = EtatPanneauProjet {
            mode: Mode::Bloquant,
            home: base.clone(),
            selection: None,
            deploies: HashSet::new(),
            cache: HashMap::new(),
            anims: HashMap::new(),
            creation: None,
            confirmation: None,
            installation: EtatInstallation::default(),
            erreur: None,
            focus: ZoneFocus::Arbre,
            scroll: 0.0,
            gestes: GestesPanneauProjet::default(),
        };
        etat.lancer_creation();
        etat.creation.as_mut().unwrap().nom = "demo-projet".to_owned();
        etat.valider_creation();
        assert!(base.join("demo-projet").is_dir(), "REQ-13 : dossier créé dans la cible");
        assert_eq!(etat.selection, Some(base.join("demo-projet")), "sélectionné pour les actions du pied");
        assert!(etat.erreur.is_none());
        assert!(etat.creation.is_none(), "le champ se ferme à la validation");

        // Collision : la première création a SÉLECTIONNÉ le neuf (REQ-13) — la cible du pied
        // est dès lors `demo-projet` lui-même ; on revient à la base pour recréer le MÊME nom
        // dans le MÊME dossier → erreur typée, panneau intact (ni sélection ni champ touchés).
        etat.selectionner(base.clone());
        etat.lancer_creation();
        etat.creation.as_mut().unwrap().nom = "demo-projet".to_owned();
        etat.valider_creation();
        assert!(etat.erreur.as_deref().is_some_and(|e| e.contains("existe déjà")), "collision typée : {}", etat.erreur.as_deref().unwrap_or(""));

        // Nom vide → « Nom de dossier vide. » (wording comp).
        etat.erreur = None;
        etat.lancer_creation();
        etat.creation.as_mut().unwrap().nom = "   ".to_owned();
        etat.valider_creation();
        assert_eq!(etat.erreur.as_deref(), Some(W_NOM_VIDE));

        std::fs::remove_dir_all(&base).ok();
    }

    /// REQ-12/13 — le champ de création capture le clavier par sa garde STRUCTURELLE
    /// (`creation.is_some()` seule) : Entrée valide la création, Échap annule le champ panneau
    /// intact. Le routage NE dépend PAS du focus egui du TextEdit (il ne tient pas d'un frame à
    /// l'autre — régression observée sur build réel, revue visuelle backlog 16) ; la saisie,
    /// elle, passe par le TextEdit focusé.
    #[test]
    fn creation_champ_focus_egui_et_touches() {
        let ctx = egui::Context::default();
        let screen = Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(1280.0, 800.0));
        let mut etat = EtatPanneauProjet {
            mode: Mode::Bloquant,
            home: PathBuf::from("/non-fixture-lecture-seule"),
            selection: None,
            deploies: HashSet::new(),
            cache: HashMap::new(),
            anims: HashMap::new(),
            creation: None,
            confirmation: None,
            installation: EtatInstallation::default(),
            erreur: None,
            focus: ZoneFocus::Arbre,
            scroll: 0.0,
            gestes: GestesPanneauProjet::default(),
        };
        etat.lancer_creation();
        let mut gestes = GestesPanneauProjet::default();
        let frame = |ctx: &egui::Context, events: Vec<egui::Event>, etat: &mut EtatPanneauProjet, gestes_out: &mut GestesPanneauProjet| {
            let _ = ctx.run(
                egui::RawInput { screen_rect: Some(screen), events, ..Default::default() },
                |ctx| {
                    let _ = egui::Area::new(Id::new("panneau_probe"))
                        .fixed_pos(pos2(0.0, 0.0))
                        .movable(false)
                        .interactable(false)
                        .show(ctx, |ui| {
                            ui.allocate_rect(screen, egui::Sense::empty());
                            let rect = Rect::from_min_size(pos2(320.0, 180.0), egui::vec2(LARGEUR, HAUTEUR));
                            *gestes_out = peindre_panneau_projet(ui, rect, etat, true, 0);
                        })
                        .inner;
                },
            );
        };
        let entree = |pressed: bool| egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: Some(egui::Key::Enter),
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::default(),
        };
        let echap = |pressed: bool| egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: Some(egui::Key::Escape),
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::default(),
        };
        for _ in 0..2 {
            frame(&ctx, vec![], &mut etat, &mut gestes);
        }
        // Entrée → valide la création (ici sur un home hors disque : erreur typée, champ fermé).
        frame(&ctx, vec![entree(true), entree(false)], &mut etat, &mut gestes);
        assert!(etat.creation.is_none(), "REQ-13 : Entrée consomme le champ");
        assert!(etat.erreur.is_some(), "cause typée surfaced (home hors disque)");
        // Rouvrir + Échap → annule le champ, panneau intact.
        etat.erreur = None;
        etat.lancer_creation();
        for _ in 0..2 {
            frame(&ctx, vec![], &mut etat, &mut gestes);
        }
        frame(&ctx, vec![echap(true), echap(false)], &mut etat, &mut gestes);
        assert!(etat.creation.is_none(), "REQ-12 : Échap annule le champ");
        assert!(etat.erreur.is_none(), "panneau intact : pas d'erreur parasite");
    }

    /// REQ-14 — droits refusés à la création : cause IO typée « Droits refusés pour créer … »,
    /// panneau intact, RIEN de créé côté disque. chmod 0o555 sur le dossier cible (utilisateur
    /// non-root — le desktop Linux du repo) ; permissions restaurées IMMÉDIATEMENT après la
    /// tentative : le répertoire temporaire n'est jamais laissé illisible, même en cas d'échec.
    #[test]
    fn creation_droits_refuses_erreur_tipee() {
        use std::os::unix::fs::PermissionsExt;
        static COMPTEUR_DROITS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let n = COMPTEUR_DROITS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let base = std::env::temp_dir().join(format!("bmad-panneau-droits-{}-{}", std::process::id(), n));
        std::fs::create_dir_all(&base).expect("base temporaire");
        let mut etat = EtatPanneauProjet {
            mode: Mode::Bloquant,
            home: base.clone(),
            selection: None,
            deploies: HashSet::new(),
            cache: HashMap::new(),
            anims: HashMap::new(),
            creation: None,
            confirmation: None,
            installation: EtatInstallation::default(),
            erreur: None,
            focus: ZoneFocus::Arbre,
            scroll: 0.0,
            gestes: GestesPanneauProjet::default(),
        };
        // Cible du pied = le home lui-même (aucune sélection) → mkdir refusé par le chmod.
        std::fs::set_permissions(&base, std::fs::Permissions::from_mode(0o555)).expect("chmod 0o555");
        etat.lancer_creation();
        etat.creation.as_mut().unwrap().nom = "bloque-moi".to_owned();
        etat.valider_creation();
        // Permissions RESTAURÉES avant tout assert — cleanup garanti.
        std::fs::set_permissions(&base, std::fs::Permissions::from_mode(0o755)).expect("chmod 0o755");
        let erreur = etat.erreur.as_deref().unwrap_or("");
        assert!(erreur.contains("Droits refusés"), "REQ-14 : droits refusés typés, reçu : {erreur:?}");
        assert!(!base.join("bloque-moi").exists(), "rien de créé côté disque");
        std::fs::remove_dir_all(&base).ok();
    }

    /// REQ-06 — fenêtrage : la fenêtre de lignes ne couvre que la vue (jamais l'arbre entier),
    /// clampée aux bornes ; `rendre_visible` ramène une ligne hors vue.
    #[test]
    fn fenetrage_lignes_visibles_seules() {
        let (mut etat, home) = fixture();
        let p = 1.0;
        let vue_h = 4.0 * PAS_LIGNE; // 4 lignes au pas du comp (34 px).
        // 100 lignes fictives : la fenêtre tient dans la vue.
        let (premier, dernier) = etat.fenetre_lignes(p, vue_h, 100, None);
        assert_eq!((premier, dernier), (0, 4), "4 lignes visibles au repos");
        etat.scroll = PAS_LIGNE * 10.0;
        let (premier, dernier) = etat.fenetre_lignes(p, vue_h, 100, None);
        assert_eq!((premier, dernier), (10, 14), "la fenêtre suit l'offset");
        // Préfixe = ligne d'erreur seule (le champ de création s'insère en place, plus préfixe).
        etat.scroll = 0.0;
        etat.erreur = Some("e".into());
        let (premier, dernier) = etat.fenetre_lignes(p, vue_h, 100, None);
        assert_eq!(premier, 0);
        assert!(dernier <= 4, "le préfixe consomme la vue : {}", dernier);
        // Création EN PLACE en k=2 : les lignes ≥ k se décalent de H_SAISIE — la fenêtre les
        // inclut toujours (le champ occupe un créneau entre elles).
        etat.erreur = None;
        let (premier, dernier) = etat.fenetre_lignes(p, vue_h, 100, Some(2));
        assert!(premier <= 2 && dernier >= 3, "l'insertion en place reste fenêtrée (premier={premier}, dernier={dernier})");
        // rendre_visible : ligne 50 → scroll assez bas pour la voir.
        etat.rendre_visible(50, p, vue_h, None);
        let (premier, _) = etat.fenetre_lignes(p, vue_h, 100, None);
        assert!(premier <= 50 && premier >= 47, "la ligne 50 est rendue visible (premier={premier})");
        std::fs::remove_dir_all(&home).ok();
    }

    /// REQ-25 + décision 2026-12-27 — Tab local : Arbre → Ouvrir → Créer → Arbre (gauche→droite),
    /// Shift+Tab recule.
    #[test]
    fn tab_local_ordre_gauche_droite() {
        let mut zone = ZoneFocus::Arbre;
        assert_eq!(zone.suivant(), ZoneFocus::BoutonOuvrir, "« Ouvrir ce dossier » reçoit le focus d'abord");
        zone = zone.suivant(); // → BoutonOuvrir.
        assert_eq!(zone, ZoneFocus::BoutonOuvrir);
        assert_eq!(zone.suivant(), ZoneFocus::BoutonCreer, "puis « Créer le projet ici »");
        zone = zone.suivant(); // → BoutonCreer.
        assert_eq!(zone.suivant(), ZoneFocus::Arbre, "le cycle reboucle sur l'arbre");
    }

    /// D3 + mode Clôturer : enracinement à $HOME ; la racine courante (si sous $HOME) est
    /// dépliée et sélectionnée d'office ; hors $HOME → $HOME sans sélection.
    #[test]
    fn cloturer_ouvre_sur_le_projet_courant_si_sous_home() {
        let home_reel = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("/home/inconnu"));
        // Projet courant IMBRIQUÉ sous $HOME (aucune IO : `nouveau` ne touche pas le disque).
        let sous = home_reel.join("sous-dossier-test-panneau").join("interieur");
        let etat = EtatPanneauProjet::nouveau(Mode::Cloturer, Some(&sous));
        if sous.starts_with(&home_reel) {
            assert_eq!(etat.selection.as_ref(), Some(&sous), "le projet courant est pré-sélectionné");
            assert!(
                etat.deploies.contains(&home_reel.join("sous-dossier-test-panneau")),
                "chaîne d'ancêtres dépliée — la ligne du projet est visible (REQ-08 honnête)"
            );
        }
        let etat_bloquant = EtatPanneauProjet::nouveau(Mode::Bloquant, None);
        assert_eq!(etat_bloquant.home, home_reel, "D3 : enracinement à $HOME");
        assert_eq!(etat_bloquant.selection, None, "premier lancement : aucune sélection");
    }

    /// Chevron pivotant : au terme 90° déplié / 0° replié ; mi-chemin entre les deux (le pivot
    /// .16 s est échantillonné — REQ-05 « chevrons pivotants »).
    #[test]
    fn angle_chevron_terms_et_milieu() {
        let (mut etat, home) = fixture();
        assert_eq!(angle_twisty(&etat, &home.join("alpha")), 0.0, "replié : 0°");
        let maintenant = std::time::Instant::now();
        etat.anims.insert(home.join("alpha"), maintenant);
        etat.deploies.insert(home.join("alpha"));
        assert!(angle_twisty(&etat, &home.join("alpha")) < TWISTY_PLEIN_DEG, "mi-chemin : entre 0 et 90°");
        std::thread::sleep(std::time::Duration::from_millis((TWISTY_S * 1000.0) as u64 + 20));
        assert!((angle_twisty(&etat, &home.join("alpha")) - TWISTY_PLEIN_DEG).abs() < 1.0, "au terme : 90° exact");
        std::fs::remove_dir_all(&home).ok();
    }

    /// Harnais headless : le panneau se peint sans panique dans ses DEUX modes, le clic sur une
    /// ligne sélectionne (REQ-07) et le ✕ de mode Clôturer remonte `annuler` (REQ-24) — idiome
    /// `tests_area_couche_clic` (Area plein viewport `interactable(false)`, frames de chauffe,
    /// rects lus au pass précédent).
    #[test]
    fn peinture_headless_deux_modes_et_clic_ligne() {
        use egui::{Event, PointerButton, RawInput};

        /// Un frame : l'Area du shell (plein viewport, non movable) avec le panneau peint dedans.
        fn frame(
            ctx: &egui::Context,
            events: Vec<Event>,
            etat: &mut EtatPanneauProjet,
            gestes_out: &mut GestesPanneauProjet,
        ) {
            let screen = Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(1280.0, 800.0));
            let _ = ctx.run(RawInput { screen_rect: Some(screen), events, ..Default::default() }, |ctx| {
                let _ = egui::Area::new(Id::new("panneau_projet_headless"))
                    .fixed_pos(pos2(0.0, 0.0))
                    .movable(false)
                    .interactable(false)
                    .show(ctx, |ui| {
                        ui.allocate_rect(screen, egui::Sense::empty());
                        let rect = Rect::from_min_size(pos2(320.0, 180.0), egui::vec2(LARGEUR, HAUTEUR));
                        *gestes_out = peindre_panneau_projet(ui, rect, etat, true, 0);
                    })
                    .inner;
            });
        }

        /// Press + release sur `cible` (les deux événements dont egui a besoin pour `clicked()`).
        fn clic(cible: Rect) -> Vec<Event> {
            vec![
                Event::PointerButton { pos: cible.center(), button: PointerButton::Primary, pressed: true, modifiers: egui::Modifiers::default() },
                Event::PointerButton { pos: cible.center(), button: PointerButton::Primary, pressed: false, modifiers: egui::Modifiers::default() },
            ]
        }

        /// Rect de la ligne `index` dans la zone liste (géométrie du comp : breadcrumb 36 +
        /// toolbar 45, padding liste 4 px, lignes 32 px, p = 1) — comme `peindre_liste` la calcule.
        fn rect_ligne(index: usize) -> Rect {
            let y = 180.0 + 36.0 + 45.0 + 4.0 + index as f32 * 32.0;
            Rect::from_min_size(pos2(328.0, y), egui::vec2(600.0, 32.0))
        }

        static COMPTEUR_HL: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

        // --- Mode Bloquant : peinture sans panique + clic ligne sélectionne (REQ-07) -----------
        let n = COMPTEUR_HL.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let home = std::env::temp_dir().join(format!("bmad-panneau-headless-{}-{}", std::process::id(), n));
        std::fs::create_dir_all(home.join("alpha")).expect("fixture headless : alpha");
        std::fs::create_dir_all(home.join("beta")).expect("fixture headless : beta");
        let mut etat = EtatPanneauProjet {
            mode: Mode::Bloquant,
            home: home.clone(),
            selection: None,
            deploies: HashSet::new(),
            cache: HashMap::new(),
            anims: HashMap::new(),
            creation: None,
            confirmation: None,
            installation: EtatInstallation::default(),
            erreur: None,
            focus: ZoneFocus::default(),
            scroll: 0.0,
            gestes: GestesPanneauProjet::default(),
        };
        let ctx = egui::Context::default();
        let mut gestes = GestesPanneauProjet::default();
        for _ in 0..2 {
            frame(&ctx, vec![], &mut etat, &mut gestes); // chauffe : rects du pass précédent.
        }
        frame(&ctx, clic(rect_ligne(0)), &mut etat, &mut gestes);
        assert_eq!(etat.selection, Some(home.join("alpha")), "clic ligne 0 → sélection « alpha » (tri)");
        assert!(gestes.ouvrir.is_none() && gestes.creer.is_none(), "clic ligne : aucun geste pied");

        // REQ-25 — Entrée ACTIVE le bouton du pied visé : focus « Ouvrir ce dossier » → geste
        // ouvrir sur la cible du pied (la sélection courante) ; focus « Créer le projet ici » →
        // geste creer. Le cycle Tab local est testé à part (`tab_local_ordre_gauche_droite`).
        let touche_entree = |pressed: bool| Event::Key {
            key: egui::Key::Enter,
            physical_key: Some(egui::Key::Enter),
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::default(),
        };
        etat.focus = ZoneFocus::BoutonOuvrir;
        frame(&ctx, vec![touche_entree(true), touche_entree(false)], &mut etat, &mut gestes);
        assert_eq!(gestes.ouvrir, Some(home.join("alpha")), "REQ-25 : Entrée sur « Ouvrir » → cible du pied");
        assert!(gestes.creer.is_none(), "un seul geste par frame");
        etat.focus = ZoneFocus::BoutonCreer;
        frame(&ctx, vec![touche_entree(true), touche_entree(false)], &mut etat, &mut gestes);
        assert_eq!(gestes.creer, Some(home.join("alpha")), "REQ-25 : Entrée sur « Créer » → cible du pied");
        std::fs::remove_dir_all(&home).ok();

        // --- Mode Clôturer : peinture sans panique + ✕ → geste annuler (REQ-24) ----------------
        let n2 = COMPTEUR_HL.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let home2 = std::env::temp_dir().join(format!("bmad-panneau-headless-{}-{}", std::process::id(), n2));
        std::fs::create_dir_all(home2.join("gamma")).expect("fixture headless : gamma");
        let mut etat2 = EtatPanneauProjet {
            mode: Mode::Cloturer,
            home: home2.clone(),
            selection: None,
            deploies: HashSet::new(),
            cache: HashMap::new(),
            anims: HashMap::new(),
            creation: None,
            confirmation: None,
            installation: EtatInstallation::default(),
            erreur: None,
            focus: ZoneFocus::default(),
            scroll: 0.0,
            gestes: GestesPanneauProjet::default(),
        };
        let ctx2 = egui::Context::default();
        let mut gestes2 = GestesPanneauProjet::default();
        for _ in 0..2 {
            frame(&ctx2, vec![], &mut etat2, &mut gestes2);
        }
        // ✕ (comp `.m-x`) : zone 30×24 en haut à droite du panneau (géométrie `peindre_croix_sortie`).
        let rect_croix = Rect::from_min_size(pos2(960.0 - 8.0 - 30.0, 180.0 + 6.0), egui::vec2(30.0, 24.0));
        frame(&ctx2, clic(rect_croix), &mut etat2, &mut gestes2);
        assert!(gestes2.annuler, "✕ en mode Clôturer → geste annuler (REQ-24)");
        std::fs::remove_dir_all(&home2).ok();
    }

    /// Revue 2026-12-27 (finding Gilles : « la scrollbar ne fonctionne pas ») — la molette et le
    /// DRAG du thumb défilent réellement l'arborescence : sens de la molette conforme au
    /// catalogue (négatif vers le bas → scroll augmente) et drag proportionnel au trajet.
    #[test]
    fn molette_et_thumb_defilent_l_arborescence() {
        use egui::{Event, MouseWheelUnit, PointerButton, RawInput};

        fn frame(ctx: &egui::Context, events: Vec<Event>, etat: &mut EtatPanneauProjet) {
            let screen = Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(1280.0, 800.0));
            let _ = ctx.run(RawInput { screen_rect: Some(screen), events, ..Default::default() }, |ctx| {
                let _ = egui::Area::new(Id::new("panneau_scroll_headless"))
                    .fixed_pos(pos2(0.0, 0.0))
                    .movable(false)
                    .interactable(false)
                    .show(ctx, |ui| {
                        ui.allocate_rect(screen, egui::Sense::empty());
                        let rect = Rect::from_min_size(pos2(320.0, 180.0), egui::vec2(LARGEUR, HAUTEUR));
                        let _ = peindre_panneau_projet(ui, rect, etat, true, 0);
                    })
                    .inner;
            });
        }

        static COMPTEUR_SCR: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let n = COMPTEUR_SCR.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let home = std::env::temp_dir().join(format!("bmad-panneau-scroll-{}-{}", std::process::id(), n));
        std::fs::create_dir_all(&home).expect("fixture scroll");
        for i in 0..14 {
            std::fs::create_dir_all(home.join(format!("d{i:02}"))).expect("fixture dossier");
        }
        let mut etat = EtatPanneauProjet {
            mode: Mode::Bloquant,
            home: home.clone(),
            selection: None,
            deploies: HashSet::new(),
            cache: HashMap::new(),
            anims: HashMap::new(),
            creation: None,
            confirmation: None,
            installation: EtatInstallation::default(),
            erreur: None,
            focus: ZoneFocus::default(),
            scroll: 0.0,
            gestes: GestesPanneauProjet::default(),
        };
        let ctx = egui::Context::default();
        // Géométrie de la zone liste et du slot scrollbar (p = 1) — comme `peindre_liste` la calcule.
        let contenu = Rect::from_min_max(
            pos2(320.0, 180.0 + H_BASCULE + H_TOOLBAR + 4.0),
            pos2(960.0 - crate::SB_SLOT, 180.0 + HAUTEUR - H_PIED - 4.0),
        );
        let vue_h = contenu.height();

        // Molette vers le bas : delta négatif (idiome catalogue) → scroll AUGMENTE.
        frame(&ctx, vec![Event::PointerMoved(contenu.center())], &mut etat);
        frame(
            &ctx,
            vec![Event::MouseWheel { unit: MouseWheelUnit::Point, delta: egui::vec2(0.0, -100.0), modifiers: egui::Modifiers::default() }],
            &mut etat,
        );
        assert!(etat.scroll > 0.0, "molette vers le bas : le contenu descend (scroll {})", etat.scroll);
        let scroll_apres_molette = etat.scroll;

        // Drag du thumb : press au centre de la pilule, puis trajet +80 px sous pression —
        // le scroll suit le trajet proportionnellement (overflow / travel).
        let (y_rel, longueur) = crate::documents_view::geometrie_thumb(vue_h, 14.0 * PAS_LIGNE, scroll_apres_molette, 1.0);
        let centre_thumb = pos2(
            contenu.right() + (crate::SB_SLOT * 0.5 - crate::SB_BORDER * 0.5),
            contenu.top() + y_rel + longueur * 0.5,
        );
        frame(&ctx, vec![Event::PointerMoved(centre_thumb)], &mut etat);
        frame(
            &ctx,
            vec![Event::PointerButton { pos: centre_thumb, button: PointerButton::Primary, pressed: true, modifiers: egui::Modifiers::default() }],
            &mut etat,
        );
        frame(
            &ctx,
            vec![Event::PointerMoved(centre_thumb + egui::vec2(0.0, 80.0))],
            &mut etat,
        );
        assert!(
            etat.scroll > scroll_apres_molette,
            "drag du thumb : le scroll suit le trajet ({} > {})",
            etat.scroll,
            scroll_apres_molette
        );
        std::fs::remove_dir_all(&home).ok();
    }

    /// Revue 2026-12-27 (finding Gilles : « les deux camps se chevauchent ») — la marge 1 px par
    /// côté du comp `.row.t-row{margin:1px 8px}` doit rester : jour de 2 px entre bandes
    /// consécutives (hover/sélection jamais en contact), et l'anneau de focus 2 px (débord
    /// extérieur 1 px, StrokeKind::Middle) loge dans la marge sans toucher la bande voisine.
    #[test]
    fn les_bandes_de_lignes_ne_se_chevauchent_pas() {
        let contenu = Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(624.0, 256.0));
        let p = 1.0;
        for i in 0..8 {
            let a = rect_ligne_arbre(contenu, i, 0.0, 0.0, p, None);
            let b = rect_ligne_arbre(contenu, i + 1, 0.0, 0.0, p, None);
            assert_eq!(a.height(), H_LIGNE, "hauteur de bande = 32 px (comp `.t-row`)" );
            let jour = b.top() - a.bottom();
            assert!(
                (jour - 2.0 * MARGE_LIGNE).abs() < 0.01,
                "jour entre bandes consécutives = 2×1 px du comp (obtenu {jour})"
            );
            let anneau = a.expand(crate::rail::FOCUS_RING_W * p * 0.5);
            assert!(
                anneau.bottom() < b.top(),
                "l'anneau de focus (débord 1 px) loge dans la marge : bas anneau {} < bande suivante {}",
                anneau.bottom(),
                b.top()
            );
        }
    }

    /// E15 S1 (AD-36 cas B) — copy figée du comp : variante 1 (rien à remplacer) mot pour mot ;
    /// variante 2 avec les payloads nommés (`.agents/` et `_bmad/`) — le comp ne couvre qu'un
    /// seul payload : l'adaptation au singulier est tracée (Design Notes du plan).
    #[test]
    fn texte_confirmation_variantes_comp() {
        assert_eq!(
            texte_confirmation(&[]),
            "Ce dossier contient déjà des fichiers. BMAD sera installé à l'intérieur, à côté — rien d'existant ne sera touché."
        );
        let deux = vec![".agents/".to_owned(), "_bmad/".to_owned()];
        assert_eq!(
            texte_confirmation(&deux),
            "Ce dossier contient déjà `.agents/` et `_bmad/`, sans projet BMAD complet. Ils seront supprimés puis réinstallés proprement."
        );
        let un = vec!["_bmad/".to_owned()];
        assert!(texte_confirmation(&un).contains("Il sera supprimé puis réinstallé proprement"), "singulier grammatical");
    }

    /// E15 S1 — la confirmation ouverte capture le clavier EN PRIORITÉ (AD-36 cas B : Entrée
    /// installe, Échap annule — idiome champ « Nouveau dossier ») et le clavier du panneau est
    /// écarté tant qu'elle est ouverte.
    #[test]
    fn confirmation_capture_entree_echap_en_priorite() {
        let ctx = egui::Context::default();
        let screen = Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(1280.0, 800.0));
        let mut etat = EtatPanneauProjet {
            mode: Mode::Bloquant,
            home: PathBuf::from("/non-fixture-lecture-seule"),
            selection: None,
            deploies: HashSet::new(),
            cache: HashMap::new(),
            anims: HashMap::new(),
            creation: None,
            confirmation: Some(Confirmation { payloads: vec![".agents/".to_owned()] }),
            installation: EtatInstallation::Repos,
            erreur: None,
            focus: ZoneFocus::default(),
            scroll: 0.0,
            gestes: GestesPanneauProjet::default(),
        };
        let touche = |key: egui::Key, pressed: bool| egui::Event::Key {
            key,
            physical_key: Some(key),
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::default(),
        };
        let frame = |events: Vec<egui::Event>, etat: &mut EtatPanneauProjet, gestes_out: &mut GestesPanneauProjet| {
            let _ = ctx.run(
                egui::RawInput { screen_rect: Some(screen), events, ..Default::default() },
                |ctx| {
                    egui::Area::new(Id::new("panneau_confirmation_probe"))
                        .fixed_pos(pos2(0.0, 0.0))
                        .movable(false)
                        .interactable(false)
                        .show(ctx, |ui| {
                            ui.allocate_rect(screen, egui::Sense::empty());
                            let rect = Rect::from_min_size(pos2(320.0, 180.0), egui::vec2(LARGEUR, HAUTEUR));
                            *gestes_out = peindre_panneau_projet(ui, rect, etat, true, 0);
                        });
                },
            );
        };
        let mut gestes = GestesPanneauProjet::default();
        for _ in 0..2 {
            frame(vec![], &mut etat, &mut gestes); // chauffe (rects du pass précédent).
        }
        // Entrée → geste confirmer (la confirmation reste posée : le shell décidera).
        frame(vec![touche(egui::Key::Enter, true), touche(egui::Key::Enter, false)], &mut etat, &mut gestes);
        assert!(gestes.confirmer, "Entrée sur la confirmation ouverte → geste confirmer");
        assert!(!gestes.annuler_confirmation);
        // Échap → geste annuler_confirmation (rien d'écrit, panneau intact — INV-2).
        etat.confirmation = Some(Confirmation { payloads: vec![".agents/".to_owned()] });
        frame(vec![touche(egui::Key::Escape, true), touche(egui::Key::Escape, false)], &mut etat, &mut gestes);
        assert!(gestes.annuler_confirmation, "Échap sur la confirmation → geste annuler_confirmation");
        assert!(!gestes.confirmer);
        // Le clavier du panneau (Tab) est ÉCARTÉ tant que la confirmation est ouverte.
        etat.confirmation = Some(Confirmation { payloads: vec![] });
        frame(vec![touche(egui::Key::Tab, true), touche(egui::Key::Tab, false)], &mut etat, &mut gestes);
        assert_eq!(etat.focus, ZoneFocus::Arbre, "Tab inertes tant que la confirmation est ouverte");
    }

    /// E15 S1 (E15-REQ-03) — état Occupe : aucune interaction de pied (clic pendant le vol =
    /// no-op, clavier inerte), arborescence intacte.
    #[test]
    fn etat_occupe_bouton_installation_sans_interaction() {
        let ctx = egui::Context::default();
        let screen = Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(1280.0, 800.0));
        static COMPTEUR_OCC: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let n = COMPTEUR_OCC.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let home = std::env::temp_dir().join(format!("bmad-panneau-occupe-{}-{}", std::process::id(), n));
        std::fs::create_dir_all(home.join("alpha")).expect("fixture occupe");
        let mut etat = EtatPanneauProjet {
            mode: Mode::Bloquant,
            home: home.clone(),
            selection: Some(home.join("alpha")),
            deploies: HashSet::new(),
            cache: HashMap::new(),
            anims: HashMap::new(),
            creation: None,
            confirmation: None,
            installation: EtatInstallation::Occupe,
            erreur: None,
            focus: ZoneFocus::BoutonCreer,
            scroll: 0.0,
            gestes: GestesPanneauProjet::default(),
        };
        let mut gestes = GestesPanneauProjet::default();
        // Zone du bouton accent « Créer » dans le pied (p = 1) : droite du pied, 32 px de haut.
        let y_pied = 180.0 + HAUTEUR - H_PIED;
        let rect_creer = Rect::from_min_size(pos2(960.0 - 14.0 - 150.0, y_pied + 13.0), egui::vec2(150.0, 32.0));
        let frame = |events: Vec<egui::Event>, etat: &mut EtatPanneauProjet, gestes_out: &mut GestesPanneauProjet| {
            let _ = ctx.run(
                egui::RawInput { screen_rect: Some(screen), events, ..Default::default() },
                |ctx| {
                    egui::Area::new(Id::new("panneau_occupe_probe"))
                        .fixed_pos(pos2(0.0, 0.0))
                        .movable(false)
                        .interactable(false)
                        .show(ctx, |ui| {
                            ui.allocate_rect(screen, egui::Sense::empty());
                            let rect = Rect::from_min_size(pos2(320.0, 180.0), egui::vec2(LARGEUR, HAUTEUR));
                            *gestes_out = peindre_panneau_projet(ui, rect, etat, true, 0);
                        });
                },
            );
        };
        for _ in 0..2 {
            frame(vec![], &mut etat, &mut gestes);
        }
        // Clic sur la zone du bouton « Créer » pendant le vol : AUCUN geste (no-op contractuel).
        let clic = vec![
            egui::Event::PointerButton { pos: rect_creer.center(), button: egui::PointerButton::Primary, pressed: true, modifiers: egui::Modifiers::default() },
            egui::Event::PointerButton { pos: rect_creer.center(), button: egui::PointerButton::Primary, pressed: false, modifiers: egui::Modifiers::default() },
        ];
        frame(clic, &mut etat, &mut gestes);
        assert!(gestes.creer.is_none() && gestes.ouvrir.is_none(), "clic pendant le vol = no-op (E15-REQ-03)");
        // Clavier de pied inerte : Entrée sur « Créer » ne remonte aucun geste.
        let entree = egui::Event::Key { key: egui::Key::Enter, physical_key: Some(egui::Key::Enter), pressed: true, repeat: false, modifiers: egui::Modifiers::default() };
        frame(vec![entree], &mut etat, &mut gestes);
        assert!(gestes.creer.is_none(), "clavier de pied inerte en état Occupe");
        // Panneau intact : la sélection survit (arborescence visible).
        assert_eq!(etat.selection, Some(home.join("alpha")), "arborescence intacte en état Occupe");
        std::fs::remove_dir_all(&home).ok();
    }

    /// E15 S2 (matrice INV-2) — tout geste de sélection efface l'état `Echec` (→ Repos) :
    /// la cible pinnée de la relance n'est plus atteignable. Sélection, ↓↑ (via `selectionner`),
    /// miette 0 (« aucune sélection ») et « ＋ Nouveau dossier » (`lancer_creation` — changement
    /// d'intention) passent tous par le même effacement ; hors `Echec`, les états Repos/Occupe
    /// ne sont jamais touchés.
    #[test]
    fn selection_efface_etat_echec() {
        let (mut etat, home) = fixture();
        etat.installation = EtatInstallation::Echec("Réseau : coupure".to_owned());
        etat.erreur = Some("Réseau : coupure".to_owned());
        // Sélection d'un autre dossier : l'état Echec redevient Repos (ligne effacée aussi).
        etat.selectionner(home.join("alpha"));
        assert!(matches!(etat.installation, EtatInstallation::Repos), "sélection → Repos");
        assert!(etat.erreur.is_none(), "idiome : la ligne typée est effacée");
        // Occupe n'est JAMAIS effacé par un geste de sélection (worker en vol — AD-35).
        etat.installation = EtatInstallation::Occupe;
        etat.selectionner(home.join("bata"));
        assert!(matches!(etat.installation, EtatInstallation::Occupe), "Occupe intact");
        // Miette 0 (« aucune sélection ») : aussi un geste de sélection → efface Echec.
        etat.installation = EtatInstallation::Echec("x".to_owned());
        etat.clic_miette(0);
        assert!(matches!(etat.installation, EtatInstallation::Repos), "miette 0 → Repos");
        // ↓↑ clavier passe par `selectionner` : même effacement.
        etat.installation = EtatInstallation::Echec("x".to_owned());
        let lignes = etat.lignes();
        etat.deplacer_selection(&lignes, 1);
        assert!(matches!(etat.installation, EtatInstallation::Repos), "↑↓ → Repos");
        // « ＋ Nouveau dossier » change d'intention : Echec → Repos — sinon le bouton
        // « Réessayer » se peindrait à côté d'une erreur de création non-installation.
        etat.installation = EtatInstallation::Echec("Réseau : coupure".to_owned());
        etat.erreur = Some("Réseau : coupure".to_owned());
        etat.lancer_creation();
        assert!(matches!(etat.installation, EtatInstallation::Repos), "lancer_creation → Repos");
        assert!(etat.creation.is_some(), "le champ nommé s'ouvre");
        std::fs::remove_dir_all(&home).ok();
    }

    /// E15 S2 (glue EXPERIENCE.md « Échec ») — le bouton « Réessayer » n'existe QU'EN état
    /// `Echec` : son clic lève le geste `reessayer` ; hors `Echec` (Repos + même ligne typée),
    /// le même clic ne lève RIEN (bouton absent — pas de zone fantôme).
    #[test]
    fn bouton_reessayer_echec_seulement_et_clic() {
        use egui::{Event, PointerButton, RawInput};
        let ctx = egui::Context::default();
        let screen = Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(1280.0, 800.0));
        static COMPTEUR_REC: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let n = COMPTEUR_REC.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let home = std::env::temp_dir().join(format!("bmad-panneau-reessayer-{}-{}", std::process::id(), n));
        std::fs::create_dir_all(home.join("alpha")).expect("fixture reessayer");
        let message = "Réseau : coupure simulée — installation annulée, rien n'a été posé.".to_owned();
        let mut etat = EtatPanneauProjet {
            mode: Mode::Bloquant,
            home: home.clone(),
            selection: None,
            deploies: HashSet::new(),
            cache: HashMap::new(),
            anims: HashMap::new(),
            creation: None,
            confirmation: None,
            installation: EtatInstallation::Echec(message.clone()),
            erreur: Some(message.clone()),
            focus: ZoneFocus::default(),
            scroll: 0.0,
            gestes: GestesPanneauProjet::default(),
        };
        let frame = |events: Vec<Event>, etat: &mut EtatPanneauProjet, gestes_out: &mut GestesPanneauProjet| {
            let _ = ctx.run(RawInput { screen_rect: Some(screen), events, ..Default::default() }, |ctx| {
                egui::Area::new(Id::new("panneau_reessayer_probe"))
                    .fixed_pos(pos2(0.0, 0.0))
                    .movable(false)
                    .interactable(false)
                    .show(ctx, |ui| {
                        ui.allocate_rect(screen, egui::Sense::empty());
                        let rect = Rect::from_min_size(pos2(320.0, 180.0), egui::vec2(LARGEUR, HAUTEUR));
                        *gestes_out = peindre_panneau_projet(ui, rect, etat, true, 0);
                    });
            });
        };
        // Géométrie du bouton (p = 1) — MÊME calcul que `peindre_liste`/`rect_bouton_reessayer`.
        let contenu = Rect::from_min_max(
            pos2(320.0, 180.0 + H_BASCULE + H_TOOLBAR + 4.0),
            pos2(960.0 - crate::SB_SLOT, 180.0 + HAUTEUR - H_PIED - 4.0),
        );
        let rect_erreur = Rect::from_min_size(pos2(contenu.left() + 8.0, contenu.top()), egui::vec2(contenu.width() - 16.0, H_SAISIE));
        let mut gestes = GestesPanneauProjet::default();
        for _ in 0..2 {
            frame(vec![], &mut etat, &mut gestes); // chauffe : rects + polices du pass précédent.
        }
        // Mesure APRÈS la chauffe (les polices n'existent qu'après un premier `Context::run`).
        let largeur_texte = ui_largeur_reessayer(&ctx);
        let rect_bouton = rect_bouton_reessayer(rect_erreur, largeur_texte + 2.0 * REESSAYER_PAD_X, 1.0);
        let clic = vec![
            Event::PointerButton { pos: rect_bouton.center(), button: PointerButton::Primary, pressed: true, modifiers: egui::Modifiers::default() },
            Event::PointerButton { pos: rect_bouton.center(), button: PointerButton::Primary, pressed: false, modifiers: egui::Modifiers::default() },
        ];
        frame(clic.clone(), &mut etat, &mut gestes);
        assert!(gestes.reessayer, "clic « Réessayer » en état Echec → geste reessayer (REQ-05b)");
        assert!(gestes.creer.is_none() && gestes.ouvrir.is_none(), "un seul geste par frame");
        // Hors Echec (même ligne typée, bouton au repos S1) : le même clic ne lève RIEN.
        etat.installation = EtatInstallation::Repos;
        frame(vec![], &mut etat, &mut gestes);
        frame(clic, &mut etat, &mut gestes);
        assert!(!gestes.reessayer, "bouton absent hors Echec : pas de zone fantôme");
        std::fs::remove_dir_all(&home).ok();
    }

    /// Largeur mesurée du texte « Réessayer » (11 px) dans le contexte de test — même mesure que
    /// la peinture (`ctx.fonts`), pour pinner le rect cliquable du test glue.
    fn ui_largeur_reessayer(ctx: &egui::Context) -> f32 {
        ctx.fonts(|f| {
            f.layout_no_wrap(W_REESSAYER.to_owned(), egui::FontId::new(11.0, egui::FontFamily::Proportional), Color32::WHITE)
                .size()
                .x
        })
    }

    /// Décision Gilles 2026-12-27 — l'édition du nom du nouveau dossier se fait EN PLACE dans le
    /// sous-dossier choisi (plus à la racine) : le champ s'insère juste après la ligne du
    /// dossier sélectionné, l'ouverture amène la vue sur le champ, la validation crée DEDANS
    /// (jamais à la racine) et la cible est dépliée (nouvelle ligne visible en place).
    #[test]
    fn creation_en_place_dans_le_sous_dossier_choisi() {
        static COMPTEUR_PL: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let n = COMPTEUR_PL.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let home = std::env::temp_dir().join(format!("bmad-panneau-enplace-{}-{}", std::process::id(), n));
        std::fs::create_dir_all(home.join("alpha/a1")).expect("fixture alpha/a1");
        std::fs::create_dir_all(home.join("beta")).expect("fixture beta");
        for i in 0..16 {
            std::fs::create_dir_all(home.join(format!("d{i:02}"))).expect("fixture dossier");
        }
        let mut etat = EtatPanneauProjet {
            mode: Mode::Bloquant,
            home: home.clone(),
            selection: None,
            deploies: HashSet::new(),
            cache: HashMap::new(),
            anims: HashMap::new(),
            creation: None,
            confirmation: None,
            installation: EtatInstallation::default(),
            erreur: None,
            focus: ZoneFocus::default(),
            scroll: 0.0,
            gestes: GestesPanneauProjet::default(),
        };

        // Champ FERMÉ : aucune insertion (lignes contiguës).
        let lignes = etat.lignes();
        assert_eq!(etat.index_creation(&lignes), None, "champ fermé : pas d'insertion");

        // Sans sélection + champ OUVERT : tête de liste (comp `.new-input`, création à $HOME) —
        // créneau réservé en index 0 : le champ pousse les lignes (jamais de chevauchement avec
        // la ligne 0 — bug de chevauchement constaté en revue visuelle 2026-12-27).
        etat.lancer_creation();
        let lignes = etat.lignes();
        assert_eq!(etat.index_creation(&lignes), Some(0), "sans sélection : tête de liste, créneau en index 0");
        etat.annuler_creation();

        // Sélection d'un sous-dossier, champ FERMÉ : aucune ligne insérée (lignes contiguës —
        // bug d'affichage du créneau vide après la ligne sélectionnée, signalé Gilles 2026-12-27).
        etat.selectionner(home.join("beta"));
        let lignes = etat.lignes();
        let idx_beta = lignes.iter().position(|l| l.chemin == home.join("beta")).expect("beta dans la liste");
        assert_eq!(etat.index_creation(&lignes), None, "champ fermé : pas d'insertion, lignes contiguës");

        // Ouverture en place : le champ s'insère juste après la ligne du dossier choisi ; la vue
        // NE BOUGE PAS à l'ouverture (décision Gilles 2026-12-27).
        etat.scroll = 600.0; // position conservée : l'ouverture ne la remet pas à zéro.
        etat.lancer_creation();
        assert_eq!(etat.scroll, 600.0, "la vue ne bouge pas à l'ouverture du champ (décision Gilles 2026-12-27)");
        let lignes_ouvertes = etat.lignes();
        assert_eq!(etat.index_creation(&lignes_ouvertes), Some(idx_beta + 1), "le champ suit la ligne du dossier choisi");
        let ctx = egui::Context::default();
        let screen = Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(1280.0, 800.0));
        let _ = ctx.run(egui::RawInput { screen_rect: Some(screen), events: vec![], ..Default::default() }, |ctx| {
            let _ = egui::Area::new(Id::new("panneau_enplace_headless"))
                .fixed_pos(pos2(0.0, 0.0))
                .movable(false)
                .interactable(false)
                .show(ctx, |ui| {
                    ui.allocate_rect(screen, egui::Sense::empty());
                    let rect = Rect::from_min_size(pos2(320.0, 180.0), egui::vec2(LARGEUR, HAUTEUR));
                    let _ = peindre_panneau_projet(ui, rect, &mut etat, true, 0);
                })
                .inner;
        });
        assert!(etat.creation.is_some(), "le champ reste ouvert après rendu");

        // Validation : créé DANS beta (jamais à la racine), cible dépliée, neuf sélectionné.
        etat.creation.as_mut().unwrap().nom = "neuf".to_owned();
        etat.valider_creation();
        assert!(home.join("beta/neuf").is_dir(), "REQ-13 en place : créé dans le sous-dossier choisi");
        assert!(!home.join("neuf").exists(), "jamais à la racine de l'arborescence");
        assert!(etat.deploies.contains(&home.join("beta")), "cible dépliée : la nouvelle ligne apparaît en place");
        assert_eq!(etat.selection, Some(home.join("beta/neuf")));
        let lignes_apres = etat.lignes();
        let idx_neuf = lignes_apres.iter().position(|l| l.chemin == home.join("beta/neuf")).expect("neuf listé en place sous beta");
        let idx_beta2 = lignes_apres.iter().position(|l| l.chemin == home.join("beta")).expect("beta listé");
        assert!(idx_neuf > idx_beta2, "le neuf suit son parent dans l'arborescence");
        std::fs::remove_dir_all(&home).ok();
    }
}