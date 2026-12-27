//! bmad-ui — vue Documents en direct du disque, drill-down paginé (E04-REQ-03 re-tayé).
//!
//! Slice de reconstruction 2026-12-20 : la couche Documents cesse d'être une liste plate avec
//! ouverture externe et devient le drill-down glissant validé à l'œil par Gilles sur le comp
//! `documents-panel-drilldown.html` — pages par répertoire, fil d'ariane pour remonter, clic
//! fichier → **aperçu en place** du texte brut relu du disque (la preview markdown reste P4 ;
//! aucune app externe n'est lancée). Renégociation Gilles 2026-12-20 : les images PNG/JPEG sont
//! DÉCODÉES et peintes comme texture dans le même aperçu — un format d'image connu mais non décodé
//! est un état nommé avec son motif, jamais du charabia « fichier non UTF-8 ».
//! Le recompute pur `lister_documents` à chaque snapshot vN
//! (INV-3) est conservé tel quel — seule la présentation change. L'aperçu est un CACHE D'AFFICHAGE :
//! rechargé du disque à chaque vN strictement supérieur tant qu'il est actif, jamais une source.
//!
//! Même discipline que `tickets_view` : sémantique testable sans egui (page + transit datés),
//! copie assumée de la mécanique de glissement (`SLIDE_S`, tween `crate::css_bezier`) — politique
//! du repo = « copie de discipline », seul le tween est factorisé à crate-level. Jamais d'état
//! inventé : pages vides et chemins disparus sont des états nommés (INV-2).

use std::path::{Path, PathBuf};
use std::time::Instant;

use bmad_core::TreeError;
use egui::{pos2, vec2, Color32, CornerRadius, Id, Rect, Sense, Stroke};

// E10 — parseur markdown PUR + peinture egui partagée (aperçu Documents ET couche dédiée).
use crate::markdown::{self, DocMd};
use crate::md_peinture::{self, Echelle};

// --- Recompute disque (INV-3) : lu à chaque appel, jamais mis en cache -------------------------

/// Une entrée de `_bmad-output/` — dossier OU fichier. `chemin_relatif` est le chemin depuis la
/// racine `_bmad-output/` (séparateur `/`) ; `profondeur` sert au filtrage des enfants d'une page.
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
        lignes.push(LigneDoc { nom: nom.clone(), chemin_relatif, est_dossier: true, profondeur });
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

/// Cible absolue d'une entrée sous `_bmad-output/` — sert à la relecture de l'aperçu en place.
/// Ce module ne lance AUCUN processus : plus aucune ouverture externe depuis le re-tayage 2026-12-20.
pub fn chemin_absolu(racine_projet: &Path, chemin_relatif: &str) -> PathBuf {
    racine_projet.join("_bmad-output").join(chemin_relatif)
}

// --- Aperçu en place : chargement PUR du texte brut avec bornes honnêtes ------------------------

/// Plafond d'affichage de l'aperçu TEXTE (octets). Au-delà : troncature EXPLICITE — un fichier massif ne
/// doit ni geler ni noyer le panneau, et la coupe est DITE à l'utilisateur (INV-2).
pub const APERCU_OCTETS_MAX: usize = 256 * 1024;

/// Plafond d'affichage de l'aperçu IMAGE (octets). Même esprit qu'`APERCU_OCTETS_MAX` : décoder une
/// image géante figerait le panneau ; au-delà, l'état nommé porte sa raison — jamais une dégradation muette.
pub const APERCU_IMAGE_OCTETS_MAX: u64 = 16 * 1024 * 1024; // 16 MiB

/// Méta FIGÉE de l'aperçu markdown (contrat E10-REQ-01 — mot pour mot, remplace « lecture seule… »
/// pour les fichiers `.md`/`.markdown` uniquement).
pub const W_META_MARKDOWN: &str = "markdown rendu — relu du disque à chaque snapshot vN";
/// Méta de l'aperçu texte brut (inchangée pour tout ce qui n'est pas markdown).
pub const W_META_LIRE_SEULE: &str = "lecture seule — relu du disque à chaque snapshot vN";
/// Refus typé d'un lien hors du projet ouvert (contrat V2 [ADOPTED] — mot pour mot ; FAINT sous
/// le lien dans l'aperçu, au fil dans le chat — jamais un geste factice, jamais d'app externe).
pub const W_HORS_PROJET: &str = "hors du projet ouvert — pas d'aperçu";

/// Corps d'un aperçu — toujours honnête sur ce qui a été réellement lu du disque.
#[derive(Debug)]
pub enum CorpsApercu {
    /// Texte brut chargé (éventuellement tronqué / lossy — la `note` le dit explicitement).
    Contenu { texte: String, note: Option<String> },
    /// Image PNG/JPEG décodée DU DISQUE (renégociation Gilles 2026-12-20) : dimensions réelles +
    /// source de décodage PUR — aucune dépendance egui dans la donnée, la texture est un cache
    /// d'affichage construit à la peinture.
    Image { largeur: u32, hauteur: u32, source: image::DynamicImage },
    /// Format d'image RECONNU mais non affichable (GIF/WebP/BMP hors decodeurs png+jpeg du build,
    /// taille au-delà du plafond, décodage échoué) — état nommé avec SON motif (INV-2), jamais un
    /// charabia « fichier non UTF-8 » ni un noir muet.
    ImageIllisible { motif: String },
    /// Le fichier n'est plus sur disque au moment de la lecture : état nommé, jamais un blanc muet.
    Introuvable,
}

/// Cache d'affichage d'un aperçu actif (PAS une source — INV-3) : rechargé du disque à chaque vN
/// strictement supérieur tant que sa page est courante. `vN` = version de snapshot au chargement.
#[derive(Debug)]
pub struct ApercuDoc {
    pub nom: String,
    /// Chemin relatif AFFICHÉ (depuis `_bmad-output/` en drill-down, depuis la racine pour la
    /// couche dédiée) — sert à l'état « introuvable ».
    pub chemin_relatif: String,
    /// Source de relecture ABSOLUE (INV-3 — le cache se recharge de CE chemin, jamais d'une copie).
    pub chemin_absolu: PathBuf,
    pub corps: CorpsApercu,
    /// Parse markdown du contenu (`.md`/`.markdown` APRÈS magic bytes) — `None` = texte brut tel quel.
    pub md: Option<DocMd>,
    vn: u64,
}

/// Extension markdown (`.md`/`.markdown`, insensible à la casse) — le sniff MAGIC BYTES a déjà eu
/// lieu : ce n'est que pour le TEXTE que l'extension choisit brut vs rendu (contrat V1).
pub fn est_markdown(chemin: &Path) -> bool {
    chemin
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("md") || e.eq_ignore_ascii_case("markdown"))
        .unwrap_or(false)
}

/// Construit le cache d'affichage d'un aperçu : chargement PUR (magic bytes d'abord — un
/// « README.md » aux octets PNG reste l'état image), puis détection `.md` APRÈS magic bytes →
/// parse markdown (queue brute incluse). Partagée par le drill-down et la couche dédiée.
fn construire_apercu(chemin_absolu: &Path, chemin_relatif: &str, vn: u64) -> ApercuDoc {
    let corps = charger_apercu(chemin_absolu);
    let md = match (&corps, est_markdown(chemin_absolu)) {
        (CorpsApercu::Contenu { texte, .. }, true) => Some(markdown::parse(texte)),
        _ => None,
    };
    let nom = chemin_absolu
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| chemin_relatif.to_owned());
    ApercuDoc { nom, chemin_relatif: chemin_relatif.to_owned(), chemin_absolu: chemin_absolu.to_path_buf(), corps, md, vn }
}

/// Méta de l'en-tête d'aperçu selon le format — figée par le contrat (E10-REQ-01). La méta image
/// garde SES dimensions (discipline existante — le rendu markdown ne change pas le reste).
pub fn meta_apercu(ap: &ApercuDoc) -> String {
    match &ap.corps {
        CorpsApercu::Contenu { .. } if ap.md.is_some() => W_META_MARKDOWN.to_owned(),
        CorpsApercu::Image { largeur, hauteur, .. } => {
            format!("aperçu image — ajustée au cadre · {}×{} px", largeur, hauteur)
        }
        _ => W_META_LIRE_SEULE.to_owned(),
    }
}

/// Chargement PUR d'un fichier pour l'aperçu : les MAGIC BYTES sont sniffrés en premier (en-tête de
/// 12 octets — jamais l'extension, qui ment), puis PNG/JPEG → décodage complet en `CorpsApercu::Image`
/// sous le plafond `APERCU_IMAGE_OCTETS_MAX` ; un format d'image connu mais non décodé devient un état
/// nommé avec son motif. Sinon le texte brut EXACTEMENT comme avant : lecture plafonnée (bornes +1
/// octet pour détecter la coupe SANS tout lire), rendu UTF-8 lossy UNIQUEMENT si le disque ne l'est
/// pas (une ligne d'avertissement accompagne — jamais un remplacement silencieux), NotFound = état nommé.
pub fn charger_apercu(chemin: &Path) -> CorpsApercu {
    use std::io::{Read, Seek};

    let mut f = match std::fs::File::open(chemin) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return CorpsApercu::Introuvable,
        Ok(f) => f,
        Err(e) => return CorpsApercu::Contenu { texte: String::new(), note: Some(format!("Ouverture impossible : {e}")) },
    };

    // Sniff par MAGIC BYTES — l'extension ne fait pas foi (un « photo.png » mal étiqueté reste du texte).
    let mut tete = Vec::with_capacity(12);
    if let Err(e) = f.by_ref().take(12).read_to_end(&mut tete) {
        return CorpsApercu::Contenu { texte: String::new(), note: Some(format!("Lecture impossible : {e}")) };
    }

    const PNG_MAGIC: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    if tete.starts_with(&PNG_MAGIC) || tete.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return charger_apercu_image(f);
    }
    let gif = tete.starts_with(b"GIF8");
    let webp = tete.len() >= 12 && &tete[..4] == b"RIFF" && &tete[8..12] == b"WEBP";
    let bmp = tete.starts_with(b"BM");
    if gif || webp || bmp {
        // Formats d'image connus SANS décodeur dans ce build (png+jpeg seulement) : état nommé avec
        // son motif — jamais le charabia « fichier non UTF-8 » de l'ancien chemin texte.
        let nom = chemin.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        return CorpsApercu::ImageIllisible {
            motif: format!("aperçu visuel du format {nom} pas encore au programme — PNG/JPEG d'abord"),
        };
    }

    // Chemin TEXTE : repositionné au début (l'en-tête sniffé fait partie du fichier) puis le flux
    // exact de toujours.
    if let Err(e) = f.seek(std::io::SeekFrom::Start(0)) {
        return CorpsApercu::Contenu { texte: String::new(), note: Some(format!("Lecture impossible : {e}")) };
    }

    let borne = APERCU_OCTETS_MAX as u64 + 1;
    let mut brut: Vec<u8> = Vec::new();
    if let Err(e) = f.take(borne).read_to_end(&mut brut) {
        // Autre échec IO en cours de lecture (permission…) : message honnête sur contenu vide.
        return CorpsApercu::Contenu { texte: String::new(), note: Some(format!("Lecture impossible : {e}")) };
    }

    let tronque = brut.len() as u64 > APERCU_OCTETS_MAX as u64;
    if tronque {
        brut.truncate(APERCU_OCTETS_MAX);
        // Recul d'au plus 3 octets : ne jamais couper au milieu d'un caractère UTF-8 multi-octets.
        while !brut.is_empty() && (brut[brut.len() - 1] & 0xC0) == 0x80 {
            brut.pop();
        }
    }

    let mut notes: Vec<String> = Vec::new();
    let texte = match String::from_utf8(brut.clone()) {
        Ok(t) => t,
        Err(_) => {
            notes.push("fichier non UTF-8 — rendu approximatif".to_owned());
            String::from_utf8_lossy(&brut).into_owned()
        }
    };
    if tronque {
        notes.push(format!("… (tronqué pour l'affichage — {} Ko max)", APERCU_OCTETS_MAX / 1024));
    }
    CorpsApercu::Contenu { texte, note: (!notes.is_empty()).then(|| notes.join(" · ")) }
}

/// Branche IMAGE complète (magic bytes déjà sniffrés) : taille vérifiée contre le plafond AVANT la
/// lecture intégrale, repositionnement au début du fichier, décodage PNG/JPEG — chaque échec est un
/// état nommé avec son motif (INV-2), jamais une dégradation muette ni un retour au charabia texte.
fn charger_apercu_image(mut f: std::fs::File) -> CorpsApercu {
    use std::io::{Read, Seek};
    let taille = match f.metadata() {
        Ok(m) => m.len(),
        Err(e) => return CorpsApercu::ImageIllisible { motif: format!("taille illisible : {e}") },
    };
    if taille > APERCU_IMAGE_OCTETS_MAX {
        return CorpsApercu::ImageIllisible {
            motif: format!("fichier de {:.1} Mo au-delà du plafond d'aperçu ({} Mo)", taille as f64 / 1_048_576.0, APERCU_IMAGE_OCTETS_MAX / 1_048_576),
        };
    }
    let mut brut = Vec::with_capacity(taille.min(usize::MAX as u64) as usize);
    if let Err(e) = f.seek(std::io::SeekFrom::Start(0)).and_then(|_| f.read_to_end(&mut brut)) {
        return CorpsApercu::ImageIllisible { motif: format!("fichier illisible : {e}") };
    }
    match image::load_from_memory(&brut) {
        Ok(img) => CorpsApercu::Image { largeur: img.width(), hauteur: img.height(), source: img },
        Err(_) => CorpsApercu::ImageIllisible { motif: "fichier corrompu — décodage PNG/JPEG échoué".to_owned() },
    }
}

// --- Page & navigation : copie de la discipline tickets_view (politique « pas de composant partagé ») ---

/// La page courante du panneau. Les chemins portent des NOMS (pas des index) — une édition sur
/// disque ne peut pas décaler la vue vers un mauvais répertoire ; les pages disparues sont rendues
/// honnêtement (« introuvable »), jamais re-ciblées en silence.
#[derive(Clone, PartialEq, Debug)]
pub enum Page {
    /// Un répertoire de `_bmad-output/` (chemin relatif ; vide = racine) — la page de départ
    /// par défaut (`Default` implémenté à la main : `#[default]` exige une variante unitaire).
    Dossier(Vec<String>),
    /// L'aperçu d'un fichier — un cran plus « profond » que son dossier pour la règle des sens.
    Fichier { dir: Vec<String>, nom: String },
}

impl Default for Page {
    fn default() -> Self {
        Self::Dossier(Vec::new()) // le départ est toujours la racine (discipline EtatSprint).
    }
}

impl Page {
    fn pseudo_profondeur(&self) -> usize {
        match self {
            Page::Dossier(c) => c.len(),
            Page::Fichier { dir, .. } => dir.len() + 1,
        }
    }

    /// Chemin relatif affiché par les états dégradés (`a/b/` ; racine = `_bmad-output/`). Pur.
    fn chemin_affiche(&self) -> String {
        match self {
            Page::Dossier(c) if c.is_empty() => "_bmad-output/".to_owned(),
            Page::Dossier(c) => format!("{}/", c.join("/")),
            Page::Fichier { dir, nom } => format!("{}{}", chemin_dir_rel(dir), nom),
        }
    }

}

/// Join « a/b/ » d'un chemin de dirs ("" à la racine). Pur.
fn chemin_dir_rel(dir: &[String]) -> String {
    if dir.is_empty() { String::new() } else { format!("{}/", dir.join("/")) }
}

/// Glissement des pages — la mécanique validée sur les DEUX comps : la page qui sort va vers la
/// gauche à l'aller et vers la droite au retour ; la nouvelle entre en miroir. Même durée/curve que
/// le rail D1 et le panneau Sprint (comp partagé).
const SLIDE_S: f32 = 0.3;

#[derive(Clone)]
struct Transit {
    depuis: Page,
    debut: Instant,
}

/// État du panneau Documents — sémantique pure testable avec un `Instant` injecté ; la peinture
/// n'échantillonne que des facteurs (discipline identique à `EtatSprint`, copie assumée).
#[derive(Default)]
pub struct EtatDocs {
    /// Page courante du drill-down.
    pub page: Page,
    transit: Option<Transit>,
    /// Offset vertical de défilement (points écran), borné PAR FRAME au contenu de la page active.
    pub scroll: f32,
    /// Cache d'affichage de l'aperçu actif — jamais une source de vérité (rechargé à chaque vN).
    apercu: Option<ApercuDoc>,
    /// E10 — refus FAINT « hors du projet ouvert — pas d'aperçu » posé SOUS le lien cliqué
    /// (y = offset dans le contenu du corps, indépendant du scroll). Effacé à navigation et au
    /// recalage vN (contrat E10-REQ-01).
    pub refus_lien: Option<(String, f32)>,
    /// E10 — hauteur MESURÉE du corps markdown rendu (points non mis à l'échelle, frame précédente)
    /// — le bornage PAR FRAME la consomme ; 0 = pas encore mesurée (repli : lignes telles que lues).
    md_hauteur: f32,
}

impl EtatDocs {
    /// Clic sur une ligne (ou segment du fil) : la nouvelle page devient courante. Un transit en
    /// cours est redirigé sans à-coup depuis l'état courant (même règle que le re-toggle rail D1).
    pub fn aller(&mut self, vers: Page, maintenant: Instant) {
        if vers == self.page {
            return;
        }
        // Le SENS du glissement (aller/retour) est dérivé des profondeurs aux deux extrémités —
        // aucune donnée dupliquée à désynchroniser. Chaque page commence en haut de son scroll :
        // un héritage de position serait trompeur sur un contenu différent.
        self.transit = Some(Transit { depuis: std::mem::replace(&mut self.page, vers), debut: maintenant });
        self.scroll = 0.0;
        self.refus_lien = None; // E10 — la navigation efface le refus de lien (contrat).
    }

    /// Page qui sort pendant un glissement (la peinture la recalcule depuis le listing frais).
    pub fn page_de_depart(&self) -> Option<&Page> {
        self.transit.as_ref().map(|t| &t.depuis)
    }

    /// Le glissement tourne-t-il encore ? (l'appelant arme le repaint — idiome immediate-mode.)
    pub fn en_mouvement(&self, maintenant: Instant) -> bool {
        self.transit
            .as_ref()
            .is_some_and(|t| maintenant.duration_since(t.debut).as_secs_f32() < SLIDE_S)
    }

    /// Progression du glissement [0..1] sur la courbe EXACTE des comps (`cubic-bezier(.4,0,.2,1)`
    /// = `crate::css_bezier`). None = pas de transit.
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

    /// Molette : défilement borné exact (0 au premier écran, contenu−vue au dernier) — idempotent.
    pub fn defiler(&mut self, delta: f32, overflow: f32) {
        self.scroll = (self.scroll + delta).clamp(0.0, overflow);
    }

    /// Ouvre l'aperçu d'un fichier : charge le texte brut DU DISQUE maintenant (markdown rendu
    /// si `.md` APRÈS magic bytes) et pose la page. `version_vn` horodate le cache pour la
    /// relecture au snapshot suivant (INV-3).
    pub fn ouvrir_apercu(&mut self, chemin_relatif: &str, nom: &str, racine_projet: &Path, version_vn: u64) {
        let abs = chemin_absolu(racine_projet, chemin_relatif);
        self.apercu = Some(construire_apercu(&abs, chemin_relatif, version_vn));
        self.refus_lien = None; // le refus vit la page fichier courante : navigation = effacement.
        self.md_hauteur = 0.0;
        let dir: Vec<String> = Path::new(chemin_relatif)
            .parent()
            .map(|p| p.to_string_lossy().split('/').filter(|s| !s.is_empty()).map(str::to_owned).collect())
            .unwrap_or_default();
        let nom_affiche = self.apercu.as_ref().map(|a| a.nom.clone()).unwrap_or_else(|| nom.to_owned());
        self.aller(Page::Fichier { dir, nom: nom_affiche }, Instant::now());
    }

    /// Relecture du cache d'aperçu quand un vN STRICTEMENT plus récent est arrivé et que la page
    /// fichier reste courante (INV-3). Les autres pages ne sont jamais préchargées en cachette.
    /// Le refus FAINT de lien est effacé au recalage (contrat E10-REQ-01).
    pub fn rafraichir_apercu_si_vn(&mut self, version_vn: u64, _racine_projet: &Path) {
        if !matches!(self.page, Page::Fichier { .. }) {
            return;
        }
        if let Some(ap) = self.apercu.as_mut() {
            if version_vn > ap.vn {
                let rel = ap.chemin_relatif.clone();
                *ap = construire_apercu(&ap.chemin_absolu, &rel, version_vn);
                self.refus_lien = None; // effacée au recalage vN.
                self.md_hauteur = 0.0;
            }
        }
    }

    /// Aperçu actif (peinture + tests) — lecture seule.
    pub fn apercu(&self) -> Option<&ApercuDoc> {
        self.apercu.as_ref()
    }
}

// --- Pages rendues : projection PURE du listing vers la page courante ---------------------------

/// Un enfant d'un dossier : sa ligne + le compte d'enfants DIRECTS si c'est un répertoire (sémantique
/// comp `compterDossier` — JAMAIS récursif). Les fichiers portent `None`.
pub struct Enfant<'a> {
    pub ligne: &'a LigneDoc,
    pub nb_directs: Option<usize>,
}

/// Ce que le corps d'une page affiche — toutes les dégradations sont NOMMÉES (INV-2) : jamais une
/// page vide par accident, jamais un contenu réassigné à un autre chemin.
pub enum PageRendu<'a> {
    Dossier { enfants: Vec<Enfant<'a>> },
    /// Le répertoire de la page n'est plus sur disque dans ce vN — l'état le dit avec son chemin.
    Introuvable { chemin_affiche: String },
    Vide { titre: &'static str, sous: String },
}

/// Parent d'une ligne (chemin du dossier qui la contient ; "" à la racine). Pur.
fn parent_de(ligne: &LigneDoc) -> &str {
    match ligne.chemin_relatif.rfind('/') {
        Some(i) => &ligne.chemin_relatif[..i],
        None => "",
    }
}

/// Projection pure : la page `Dossier(c)` du listing frais → ses enfants directs dans l'ordre du
/// listing (dossiers puis fichiers — déjà l'ordre de `lister_documents`). La page fichier n'a pas de
/// rendu ici (c'est la peinture d'aperçu qui la porte). Répertoire disparu = état nommé.
pub fn page_courante<'a>(lignes: &'a [LigneDoc], page: &Page) -> Option<PageRendu<'a>> {
    let dir = match page {
        Page::Dossier(c) => c,
        Page::Fichier { .. } => return None,
    };
    // Un répertoire NON VIDE ET ABSENT du listing (supprimé entre deux vN) n'est pas un « vide » :
    // c'est un état nommé distinct — jamais re-ciblé ni rendu comme s'il était vide (INV-2).
    let prefixe = chemin_dir_rel(dir);
    let existe = dir.is_empty() || lignes.iter().any(|l| l.est_dossier && l.chemin_relatif == prefixe.trim_end_matches('/'));

    let enfants: Vec<Enfant> = lignes
        .iter()
        .filter(|l| parent_de(l) == prefixe.trim_end_matches('/'))
        .map(|l| {
            let nb = l.est_dossier.then(|| lignes.iter().filter(|x| parent_de(x) == l.chemin_relatif).count());
            Enfant { ligne: l, nb_directs: nb }
        })
        .collect();

    if enfants.is_empty() && !existe {
        return Some(PageRendu::Introuvable { chemin_affiche: page.chemin_affiche() });
    }
    if enfants.is_empty() {
        return Some(PageRendu::Vide {
            titre: if dir.is_empty() { "Aucun document" } else { "Dossier vide" },
            sous: format!("Rien sur disque dans « {} » — la vue reste honnêtement vide.", page.chemin_affiche()),
        });
    }
    Some(PageRendu::Dossier { enfants })
}

/// Fil d'ariane dérivé de la page courante — tout sauf le DERNIER segment est cliquable (même règle
/// que `segments_fil` du Sprint). Pur : se dérive de la page, jamais de l'état disque.
pub fn segments_fil(page: &Page) -> Vec<(String, Option<Page>)> {
    let mut segs = vec![("_bmad-output".to_owned(), Some(Page::Dossier(Vec::new())))];
    match page {
        Page::Dossier(c) => {
            for (i, nom) in c.iter().enumerate() {
                // Tout sauf le DERNIER est cliquable : on n'a rien à « aller » sur soi-même.
                let cible = if i + 1 == c.len() { None } else { Some(Page::Dossier(c[..=i].to_vec())) };
                segs.push((nom.clone(), cible));
            }
        }
        Page::Fichier { dir, nom } => {
            for (i, d) in dir.iter().enumerate() {
                segs.push((d.clone(), Some(Page::Dossier(dir[..=i].to_vec()))));
            }
            // Le fichier courant est le dernier segment — non cliquable : on y EST déjà.
            segs.push((nom.clone(), None));
        }
    }
    segs
}

/// Hauteur de contenu d'une page en points écran (bornage du scroll PAR FRAME — revue quick S1,
/// finding 2 : un vN qui rétracte le contenu ne laisse jamais un viewport vide). Pur.
fn hauteur_page(lignes: &[LigneDoc], etat: &EtatDocs, p: f32) -> f32 {
    let row_h = HAUTEUR_LIGNE * p;
    match etat.page {
        Page::Fichier { .. } => etat.apercu().map_or(0.0, |ap| match &ap.corps {
            CorpsApercu::Contenu { texte, note } => {
                if ap.md.is_some() {
                    // Corps RENDU : hauteur mesurée à la frame précédente (première frame : repli
                    // honnête sur les lignes telles que lues — le bornage se resserre au frame 2).
                    // `md_hauteur` est DÉJÀ en points écran (planifier scale par p) — ne pas
                    // recompter × p, sinon scroll en p² sur écran mis à l'échelle (BH-01) ;
                    // le repli lignes-tes-ques-lues est en pts non scalés, × p ici.
                    let contenu = if etat.md_hauteur > 0.0 {
                        etat.md_hauteur
                    } else {
                        texte.lines().count() as f32 * LIGNE_APERCU_PTS * p
                    };
                    contenu + 64.0 * p
                } else {
                    (texte.lines().count() as f32 + if note.is_some() { 1.0 } else { 0.0 }) * LIGNE_APERCU_PTS * p + 64.0 * p
                }
            }
            // Images ajustées au cadre : pas de défilement textuel — hauteur de contenu nulle,
            // le thumb de scrollbar reste honnêtement absent (bornage PAR FRAME conservé).
            CorpsApercu::Image { .. } | CorpsApercu::ImageIllisible { .. } => 0.0,
            CorpsApercu::Introuvable => 0.0,
        }),
        Page::Dossier(_) => page_courante(lignes, &etat.page).map_or(0.0, |pr| match pr {
            PageRendu::Dossier { enfants } => enfants.len() as f32 * row_h + 8.0 * p,
            _ => 0.0,
        }),
    }
}

// --- Peinture du panneau (idiomes tickets_view / carte E03) --------------------------------------

const HAUTEUR_LIGNE: f32 = 40.0; // lignes drill-down — densité des pages Sprint validées.
const LIGNE_APERCU_PTS: f32 = 16.5; // hauteur d'une ligne de texte brut (monospace ~11 pts).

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

/// Galley MONOSPACE pour le texte brut de l'aperçu — la distinction police EST le message : du
/// texte tel que lu du disque, pas du contenu mis en forme (la preview markdown reste P4).
fn galley_mono(ui: &egui::Ui, texte: &str, taille: f32, couleur: Color32) -> std::sync::Arc<egui::Galley> {
    ui.ctx()
        .fonts(|f| f.layout_no_wrap(texte.to_owned(), egui::FontId::new(taille, egui::FontFamily::Monospace), couleur))
}

/// Couleur de DONNÉE d'un token avec alpha — fondu croisé des deux pages pendant le glissement
/// (même dérivation que `teinte` de tickets_view).
fn teinte(couleur: Color32, alpha: f32) -> Color32 {
    let a = ((couleur.a() as f32 / 255.0) * alpha.clamp(0.0, 1.0) * 255.0).round() as u8;
    Color32::from_rgba_unmultiplied(couleur.r(), couleur.g(), couleur.b(), a)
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

/// Un segment cliquable du fil d'ariane, collecté pendant la peinture de l'entrée puis résolu
/// AVANT la peinture des pages (idiome E03 : les hits se résolvent par priorité de widget).
struct HitFil {
    rect: Rect,
    cible: Page,
}

/// Thumb de scrollbar contractuel (comp : pilule LINE) — indication de position honnête, jamais une
/// barre système. Le painter est passé en paramètre pour rester hors borrow d'`etat` ; `largeur`
/// arrive prête du corps (points écran × pixels-per-point conventionnels).
pub(crate) fn peindre_thumb(peintre: &mut egui::Painter, centre: egui::Pos2, longueur: f32, largeur: f32) {
    let rect = Rect::from_center_size(centre, vec2(largeur, longueur));
    peintre.rect_filled(rect, CornerRadius::same((largeur / 2.0).round().max(1.0) as u8), super::LINE);
}

/// Géométrie du thumb (pure, testée) : `(bord haut relatif au corps, longueur)`.
/// Invariant tenu par construction : le thumb tient TOUJOURS dans le corps
/// (`0 ≤ y_rel` et `y_rel + longueur ≤ hauteur_corps`) — la revue visuelle E06-S2 a trouvé
/// le thumb peint à cheval hors du panneau (bord haut confondu avec centre au call site).
pub(crate) fn geometrie_thumb(hauteur_corps: f32, hauteur_contenu: f32, scroll: f32, p: f32) -> (f32, f32) {
    let ratio = hauteur_corps / hauteur_contenu;
    let longueur = (hauteur_corps * ratio).max(24.0 * p).min(hauteur_corps);
    let overflow = (hauteur_contenu - hauteur_corps).max(f32::EPSILON);
    let y_rel = ((scroll / overflow) * (hauteur_corps - longueur)).max(0.0);
    (y_rel, longueur)
}

/// Peint le panneau Documents COMPLET (chrome compris) dans `rect`. `interactive` = cette couche
/// est AU-DESSUS de la pile : les couches dessous ne reçoivent AUCUN clic (même règle que S1 —
/// une navigation invisible serait un faux geste). `version_vn` horodate le snapshot affiché et
/// déclenche la relecture du cache d'aperçu (INV-3).
pub fn peindre_panneau(
    ui: &egui::Ui,
    rect: Rect,
    racine_projet: &Path,
    docs: &DocsDisque,
    version_vn: u64,
    etat: &mut EtatDocs,
    interactive: bool,
    profondeur: usize,
) {
    let p = ui.pixels_per_point();

    // Relecture honnête du cache d'aperçu si un vN plus récent est arrivé (INV-3).
    etat.rafraichir_apercu_si_vn(version_vn, racine_projet);

    // Frame du panneau — même idiom que les cartes E03 / le panneau Sprint (radius 14, PANEL/LINE).
    let r = CornerRadius::same((14.0 * p).round() as u8);
    ui.painter().rect_filled(rect, r, super::PANEL);
    ui.painter().rect_stroke(rect, r, Stroke::new(p, super::LINE), egui::StrokeKind::Middle);

    let pad = 20.0 * p;
    let entree_h = 46.0 * p; // rangée pastille + fil d'ariane (comp `.ph`).
    let pied_h = 32.0 * p; // comp `.pied`
    let corps = Rect::from_min_max(
        pos2(rect.left(), rect.top() + entree_h),
        pos2(rect.right(), rect.bottom() - pied_h),
    );

    // --- Entrée : pastille ACCENT + fil d'ariane dérivé de la page courante ----------------------
    let cy_entree = rect.top() + entree_h * 0.5;
    ui.painter().circle_filled(pos2(rect.left() + pad, cy_entree), 6.0 * p, super::ACCENT);

    let mut hits_fil: Vec<HitFil> = Vec::new();
    let mut x = rect.left() + pad + 16.0 * p;
    for (i, (texte, cible)) in segments_fil(&etat.page).iter().enumerate() {
        if i > 0 {
            let g_sep = galley(ui, "›", 12.5, super::FAINT);
            ui.painter().galley(pos2(x, cy_entree - g_sep.size().y * 0.5), g_sep.clone(), super::FAINT);
            x += g_sep.size().x + 6.0 * p;
        }
        let courant = cible.is_none();
        let couleur = if courant { super::TEXT } else { super::MUTED };
        let affiche = if i == 0 { texte.clone() } else { couper(texte, 26) };
        let g = galley(ui, &affiche, 13.0, couleur);
        ui.painter().galley(pos2(x, cy_entree - g.size().y * 0.5), g.clone(), couleur);
        if !courant {
            hits_fil.push(HitFil {
                rect: Rect::from_min_size(pos2(x - 3.0 * p, cy_entree - 11.0 * p), vec2(g.size().x + 6.0 * p, 22.0 * p)),
                cible: cible.clone().unwrap_or_default(),
            });
        }
        x += g.size().x + 6.0 * p;
    }

    // Séparateur tête/corps en --line (même contrat que S1).
    ui.painter().line_segment(
        [pos2(rect.left(), rect.top() + entree_h), pos2(rect.right(), rect.top() + entree_h)],
        Stroke::new(p, super::LINE),
    );

    // --- Corps : cas dégradés typés, sinon pages paginées ----------------------------------------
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
        DocsDisque::Ok(lignes) => {
            peindre_corps(ui, rect, corps, &hits_fil, racine_projet, lignes, version_vn, etat, interactive, profondeur);

            // Thumb contractuel au-dessus des pages (jamais rogné par le clip du corps).
            let hauteur = hauteur_page(lignes, etat, p);
            let overflow = (hauteur - corps.height()).max(0.0);
            if overflow > 0.0 {
                // Géométrie pure (testée) : `y_rel` est le bord HAUT relatif au corps ;
                // `peindre_thumb` centre la pilule → on lui ajoute la moitié de la longueur.
                // (Avant ce correctif, le bord haut était passé comme centre : le thumb était
                // peint décalé de moitié vers le haut — « scrollbar décalée » signalé par
                // Gilles en revue visuelle E06-S2, bug préexistant depuis E04/S1.)
                let (y_rel, thumb_len) = geometrie_thumb(corps.height(), hauteur, etat.scroll, p);
                let y_thumb = corps.top() + y_rel;
                // Drag du thumb — même idiome que le scrollbar du catalogue (main.rs :
                // `Sense::drag` + delta proportionnel au trajet). Sans ce geste la scrollbar
                // était PUREMENT décorative (« la scrollbar ne fonctionne pas », signalé par
                // Gilles 2026-12-22 après le recentrage du thumb). Zone de préhension = le
                // slot entier (8 pt), plus indulgent que la pilule seule.
                let travel = (corps.height() - thumb_len).max(1.0);
                let thumb_rect = Rect::from_min_max(
                    pos2(rect.right() - super::SB_SLOT * p, y_thumb),
                    pos2(rect.right(), (y_thumb + thumb_len).min(corps.bottom())),
                );
                if interactive {
                    let resp = ui.interact(thumb_rect, Id::new(("docs_thumb", profondeur)), Sense::drag());
                    if resp.dragged() {
                        etat.defiler(resp.drag_delta().y * (overflow / travel), overflow);
                    }
                }
                peindre_thumb(
                    &mut ui.painter().clone(),
                    pos2(rect.right() - super::SB_SLOT * p * 0.5, y_thumb + thumb_len * 0.5),
                    thumb_len,
                    4.0 * p,
                );
            }
        }
    }

    // --- Pied : compte honnête à gauche / aide Échap à droite (idiomes S1 + carte E03) ------------
    let pied_cy = rect.bottom() - pied_h * 0.5;
    if let DocsDisque::Ok(lignes) = docs {
        let d = lignes.iter().filter(|l| l.est_dossier).count();
        let f = lignes.len() - d;
        let g_compte = galley(ui, &format!("{d} dossiers · {f} fichiers — lecture directe du disque"), 10.5, super::FAINT);
        ui.painter().galley(
            pos2(rect.left() + pad, pied_cy - g_compte.size().y * 0.5),
            g_compte,
            super::FAINT,
        );
    }
    let g_aide = galley(ui, "Échap referme · clic hors panneau", 10.5, super::FAINT);
    ui.painter().galley(
        pos2(rect.right() - pad - g_aide.size().x, pied_cy - g_aide.size().y * 0.5),
        g_aide,
        super::FAINT,
    );
}

/// Corps paginé : bornage du scroll PAR FRAME, interactions sur la page STABLE seulement (pas de
/// geste pendant le glissement — pas de faux gesture en mouvement), puis peinture d'UNE page stable
/// ou DEUX pages (mêmes décalages ±30/60 % et fondu croisé que les comps validés). L'action est
/// appliquée APRÈS la peinture : aucune mutation pendant un emprunt.
#[allow(clippy::too_many_arguments)] // panneau = chrome + corps + pages : les passes gardent leurs paramètres séparés pour rester hors borrow d'`etat`.
fn peindre_corps(
    ui: &egui::Ui,
    _rect: Rect,
    corps: Rect,
    hits_fil: &[HitFil],
    racine_projet: &Path,
    lignes: &[LigneDoc],
    version_vn: u64,
    etat: &mut EtatDocs,
    interactive: bool,
    profondeur: usize,
) {
    let p = ui.pixels_per_point();
    let maintenant = Instant::now();
    etat.nettoyer(maintenant);

    // Bornage PAR FRAME : un vN qui rétracte le contenu ne laisse jamais de viewport vide.
    let hauteur = hauteur_page(lignes, etat, p);
    let overflow = (hauteur - corps.height()).max(0.0);
    etat.scroll = etat.scroll.clamp(0.0, overflow);

    // --- Passe d'interactions AVANT la peinture (idiome E03 : les hits se résolvent par widget) --
    #[derive(Clone)]
    enum Action {
        Fil(Page),
        Dossier(Page),
        Apercu { rel: String, nom: String },
        /// E10 — clic sur un lien markdown de l'aperçu : cible BRUTE + rect peint (la résolution
        /// Projet/HorsProjet/Externe/Ancre a lieu APRÈS la peinture, avec l'état courant).
        Lien(String, Rect),
        Rien,
    }
    let mut action = Action::Rien;
    let stable = !etat.en_mouvement(maintenant);

    if interactive && stable {
        for (k, hit) in hits_fil.iter().enumerate() {
            let resp = ui.interact(hit.rect, Id::new(("docs_fil", profondeur, k)), Sense::click() | Sense::hover());
            if resp.clicked() {
                action = Action::Fil(hit.cible.clone());
            }
        }
    }

    // Clics des lignes de la page courante (uniquement les pages Dossier portent des lignes ; les
    // pages Fichier n'ont rien à cliquer en corps — le fil et Échap suffisent pour remonter).
    let mut survolee: Option<usize> = None;
    if interactive {
        let y0 = corps.top() + 4.0 * p;
        let row_h = HAUTEUR_LIGNE * p;
        if let Some(PageRendu::Dossier { enfants }) = page_courante(lignes, &etat.page) {
                for (i, e) in enfants.iter().enumerate() {
                    let ligne_rect = Rect::from_min_size(
                        pos2(corps.left(), y0 + i as f32 * row_h - etat.scroll),
                        vec2(corps.width() - super::SB_SLOT * p, row_h),
                    );
                    let sense = if stable { Sense::click() | Sense::hover() } else { Sense::empty() };
                    let resp = ui.interact(ligne_rect, Id::new(("docs_ligne", profondeur, i)), sense);
                    if resp.hovered() && stable {
                        survolee = Some(i);
                    }
                    if stable && resp.clicked() {
                        let dir_courant: Vec<String> = match &etat.page { Page::Dossier(c) => c.clone(), _ => Vec::new() };
                        if e.ligne.est_dossier {
                            action = Action::Dossier(Page::Dossier([dir_courant, vec![e.ligne.nom.clone()]].concat()));
                        } else {
                            action = Action::Apercu { rel: format!("{}{}", chemin_dir_rel(&dir_courant), e.ligne.nom), nom: e.ligne.nom.clone() };
                        }
                    }
                }
        }
    }

    // Molette : pointeur posé sur le corps, page stable (zoom écarté — même filtrage que le catalogue).
    if interactive && stable && overflow > 0.0 {
        let survol_corps = ui.interact(corps, Id::new(("docs_corps", profondeur)), Sense::hover()).hovered();
        if survol_corps {
            let zoom_mod = ui.input(|i| i.modifiers.command || i.modifiers.ctrl);
            if !zoom_mod {
                etat.defiler(-ui.input(|i| i.raw_scroll_delta.y), overflow);
            }
        }
    }

    // --- Peinture : une page stable, ou DEUX pages pendant le glissement -------------------------
    let scroll = etat.scroll;
    // E10 — sorties de la peinture d'aperçu : hauteur mesurée du corps markdown + clic de lien.
    let mut sorties = SortiesApercu::default();
    let refus_courant = etat.refus_lien.as_ref();
    {
        let mut peintre = ui.painter().clone();
        peintre.set_clip_rect(corps); // set_clip_rect REMPLACE (with_clip_rect INTERSECTE — discipline E01/E03).
        match etat.progression(maintenant) {
            None => peindre_page(
                ui,
                &mut peintre,
                corps,
                lignes,
                etat.apercu(),
                &etat.page.clone(),
                scroll,
                0.0,
                1.0,
                survolee,
                interactive,
                profondeur,
                refus_courant,
                &mut sorties,
            ),
            Some(e) => {
                let depart = etat.page_de_depart().cloned().unwrap_or_default();
                let retour = etat.page.pseudo_profondeur() < depart.pseudo_profondeur();
                let signe = if retour { 1.0 } else { -1.0 };
                // Sortie vers ∓30 % en se fanant, entrée en miroir depuis ±60 % — fondu croisé (comp `.page`).
                // Pendant le glissement : AUCUN geste de lien (pas de faux geste en mouvement).
                let mut dummy = SortiesApercu::default();
                peindre_page(ui, &mut peintre, corps, lignes, etat.apercu(), &depart, scroll, signe * e * corps.width() * 0.3, 1.0 - e, None, false, profondeur, None, &mut dummy);
                peindre_page(
                    ui,
                    &mut peintre,
                    corps,
                    lignes,
                    etat.apercu(),
                    &etat.page.clone(),
                    scroll,
                    -signe * (1.0 - e) * corps.width() * 0.6,
                    e,
                    None,
                    false,
                    profondeur,
                    None,
                    &mut dummy,
                );
            }
        }
    }
    // La hauteur mesurée du corps rendu alimente le bornage PAR FRAME de la frame suivante.
    if sorties.md_hauteur > 0.0 {
        etat.md_hauteur = sorties.md_hauteur;
    }

    // --- Application de l'action APRÈS la peinture (aucune mutation pendant le borrow) -----------
    if let Some((cible, rect)) = sorties.clic.take() {
        action = Action::Lien(cible, rect);
    }
    let apres = Instant::now();
    let declenche = !matches!(action, Action::Rien);
    match &action {
        Action::Fil(cible) => etat.aller(cible.clone(), apres),
        Action::Dossier(cible) => etat.aller(cible.clone(), apres),
        Action::Apercu { rel, nom } => etat.ouvrir_apercu(rel, nom, racine_projet, version_vn),
        // E10 — lien markdown de l'aperçu : résolution déléguée à `appliquer_clic_lien`
        // (extraite pour testabilité — la matrice « LIEN PROJET (Documents) » exige la
        // navigation en place, prouvée par `clic_lien_apercu_navigue_en_place_ou_refuse`).
        Action::Lien(cible, rect) => {
            if let Some(porteur) = etat.apercu().map(|a| a.chemin_absolu.clone()) {
                appliquer_clic_lien(etat, cible, *rect, corps, scroll, p, &porteur, racine_projet, version_vn);
            }
        }
        Action::Rien => {}
    }
    if declenche || etat.en_mouvement(apres) {
        ui.ctx().request_repaint(); // le tween tourne : redessiner chaque frame jusqu'au terme.
    }
}

/// E10 — résolution d'un clic de lien markdown depuis l'aperçu courant (application APRÈS la
/// peinture de `peindre_corps`, extraite pour testabilité — matrice E10-REQ-01 « LIEN PROJET
/// (Documents) »). Projet sous `_bmad-output/` → navigation EN PLACE (page suivante, fil
/// d'ariane mis à jour) ; Projet sous la racine mais hors `_bmad-output`, ou HorsProjet →
/// refus FAINT sous le lien (effacé à navigation/recalage vN) ; Externe/Ancre → rien (jamais
/// d'app externe lancée).
fn appliquer_clic_lien(
    etat: &mut EtatDocs,
    cible: &str,
    rect_clic: Rect,
    corps: Rect,
    scroll: f32,
    p: f32,
    porteur_absolu: &Path,
    racine_projet: &Path,
    version_vn: u64,
) {
    let dossier = porteur_absolu.parent().unwrap_or(racine_projet).to_path_buf();
    match markdown::resoudre_lien(cible, &dossier, racine_projet) {
        markdown::CibleLien::Projet(chemin) => {
            let base = racine_projet.join("_bmad-output");
            match chemin.strip_prefix(&base) {
                Ok(rel) => {
                    let rel = rel.to_string_lossy().replace('\\', "/");
                    let nom = chemin
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_else(|| rel.clone());
                    etat.ouvrir_apercu(&rel, &nom, racine_projet, version_vn);
                }
                // Sous la racine mais HORS `_bmad-output` : le drill-down ne couvre
                // que `_bmad-output/` — refus typé, jamais un geste factice.
                Err(_) => {
                    let y = rect_clic.bottom() + 4.0 * p - (corps.top() + 46.0 * p - scroll);
                    etat.refus_lien = Some((W_HORS_PROJET.to_owned(), y));
                }
            }
        }
        markdown::CibleLien::HorsProjet => {
            let y = rect_clic.bottom() + 4.0 * p - (corps.top() + 46.0 * p - scroll);
            etat.refus_lien = Some((W_HORS_PROJET.to_owned(), y));
        }
        markdown::CibleLien::Externe | markdown::CibleLien::Ancre => {
            // EC-03 — un refus périmé (« hors du projet ouvert ») ne survit pas au clic suivant.
            etat.refus_lien = None;
        }
    }
}

/// E10-REQ-02 — résolution d'un clic de lien de BULLE assistante : le dispatch du shell, extrait
/// pour testabilité (VG-A/IA-08 — la matrice « LIEN PROJET (bulle) » doit casser bruyamment).
/// Projet → preview partagée empilée AU-DESSUS du chat (pile UNIQUE, remplacée en place) ;
/// HorsProjet → refus FAINT au fil ; Externe/Ancre → RIEN (jamais d'app externe lancée) +
/// refus périmé effacé (EC-03).
pub fn appliquer_clic_lien_bulle(
    etat_apercu: &mut ApercuCouche,
    nav: &mut super::rail::NavState,
    etat_chat: Option<&mut super::chat::EtatChat>,
    cible: &str,
    racine_projet: &Path,
    version_vn: u64,
) {
    match markdown::resoudre_lien(cible, racine_projet, racine_projet) {
        markdown::CibleLien::Projet(chemin) => {
            let rel = chemin
                .strip_prefix(racine_projet)
                .map(|r| r.to_string_lossy().replace('\\', "/"))
                .unwrap_or_else(|_| chemin.to_string_lossy().into_owned());
            etat_apercu.ouvrir_absolu(&chemin, &rel, version_vn);
            // Une seule preview empilée à la fois : l'ancienne est remplacée en place. E14 S2 (G1) :
            // passe OBLIGATOIRE par `NavState::remonter` — un `couches.push` direct ici désynchronisait
            // `ouvert_at` en production (aperçu invisible au voile alpha 0 + repaint infini via le
            // fallback de pose « maintenant » à chaque frame).
            nav.remonter(super::rail::Couche::Apercu);
        }
        markdown::CibleLien::HorsProjet => {
            if let Some(etat_chat) = etat_chat {
                etat_chat.refus_lien = Some(W_HORS_PROJET.to_owned());
            }
        }
        markdown::CibleLien::Externe | markdown::CibleLien::Ancre => {
            if let Some(etat_chat) = etat_chat {
                etat_chat.refus_lien = None;
            }
        }
    }
}

/// Peint une page (dossier OU aperçu) décalée de `dx` et fondue à `alpha`. `survolee = None`
/// pendant un glissement — aucune surbrillance fantôme en mouvement. Toutes les dégradations sont
/// des états peints nommés, jamais un blanc muet (INV-2).
#[allow(clippy::too_many_arguments)] // idiom du module : passes séparées hors borrow d'`etat`.
fn peindre_page(
    ui: &egui::Ui,
    peintre: &mut egui::Painter,
    zone: Rect,
    lignes: &[LigneDoc],
    ap: Option<&ApercuDoc>,
    page: &Page,
    scroll: f32,
    dx: f32,
    alpha: f32,
    survolee: Option<usize>,
    interactive: bool,
    profondeur: usize,
    refus: Option<&(String, f32)>,
    sorties: &mut SortiesApercu,
) {
    match page {
        Page::Fichier { .. } => peindre_page_apercu(ui, peintre, zone, ap, dx, scroll, alpha, interactive, profondeur, refus, sorties),
        Page::Dossier(_) => match page_courante(lignes, page) {
            None => {} // théoriquement atteint jamais : Dossier renvoie toujours un rendu.
            Some(PageRendu::Introuvable { chemin_affiche }) => etat_centre(
                ui, peintre, zone, dx, alpha,
                "Répertoire introuvable", super::TEXT,
                &couper(&chemin_affiche, 80), super::FAINT,
            ),
            Some(PageRendu::Vide { titre, sous }) => etat_centre(
                ui, peintre, zone, dx, alpha,
                titre, super::MUTED,
                &couper(&sous, 96), super::FAINT,
            ),
            Some(PageRendu::Dossier { enfants }) => peindre_rows(ui, peintre, zone, &enfants, scroll, dx, alpha, survolee),
        },
    }
}

/// État central deux lignes (vide honnête / introuvable) — idiom comp `.vide`, avec décalage et fondu.
#[allow(clippy::too_many_arguments)] // panneau = chrome + corps + pages : les passes gardent leurs paramètres séparés pour rester hors borrow d'`etat`.
fn etat_centre(
    ui: &egui::Ui, peintre: &mut egui::Painter, zone: Rect, dx: f32, alpha: f32,
    titre: &str, couleur_titre: Color32, sous: &str, couleur_sous: Color32,
) {
    let p = ui.pixels_per_point();
    let g_t = galley(ui, titre, 14.0, teinte(couleur_titre, alpha));
    peintre.galley(pos2(zone.center().x - g_t.size().x * 0.5 + dx, zone.center().y - 22.0 * p), g_t, teinte(couleur_titre, alpha));
    let g_s = galley(ui, sous, 11.5, teinte(couleur_sous, alpha));
    peintre.galley(pos2(zone.center().x - g_s.size().x * 0.5 + dx, zone.center().y + 4.0 * p), g_s.clone(), teinte(couleur_sous, alpha));
}

/// Lignes d'un dossier : glyphe (cercle filaire = répertoire, point plein = fichier — primitives de
/// la famille tracé filaire app-drawn déjà en place), nom, compte DIRECT « N élément(s) » + chevrons ›
/// pour un répertoire, chip extension + geste « voir le contenu › » pour un fichier.
#[allow(clippy::too_many_arguments)] // panneau = chrome + corps + pages : les passes gardent leurs paramètres séparés pour rester hors borrow d'`etat`.
fn peindre_rows(
    ui: &egui::Ui, peintre: &mut egui::Painter, zone: Rect, enfants: &[Enfant], scroll: f32, dx: f32, alpha: f32, survolee: Option<usize>,
) {
    let p = ui.pixels_per_point();
    let row_h = HAUTEUR_LIGNE * p;
    for (i, e) in enfants.iter().enumerate() {
        let y = zone.top() + 4.0 * p + i as f32 * row_h - scroll;
        let cy = y + row_h * 0.5;
        if survolee == Some(i) {
            peintre.rect_filled(
                Rect::from_min_size(pos2(zone.left(), y), vec2(zone.width() - super::SB_SLOT * p, row_h)),
                CornerRadius::same((10.0 * p).round() as u8),
                if e.ligne.est_dossier { teinte(super::P2, alpha) } else { teinte(teinte_accent(super::P2), alpha) },
            );
        }

        let x = zone.left() + 16.0 * p + dx;
        if e.ligne.est_dossier {
            peintre.circle_stroke(pos2(x, cy), 3.8 * p, Stroke::new(p, teinte(super::FAINT, alpha)));
        } else {
            peintre.circle_filled(pos2(x, cy), 2.0 * p, teinte(super::MUTED, alpha));
        }

        let x_texte = x + 12.0 * p;
        // Survol : dossier en ACCENT sur fond P2 ; fichier en TEXT — sa teinte de survol est PORTÉE par le fond.
        let couleur_nom = if survolee == Some(i) && e.ligne.est_dossier { super::ACCENT } else { super::TEXT };
        let g_nom = galley(ui, &couper(&e.ligne.nom, 46), 13.0, couleur_nom);
        peintre.galley(pos2(x_texte, cy - g_nom.size().y * 0.5), g_nom.clone(), teinte(couleur_nom, alpha));

        let x_droite = zone.right() - 18.0 * p + dx;
        if e.ligne.est_dossier {
            // Compte d'enfants DIRECTS (sémantique comp compterDossier) — jamais inventé : le listing frais le porte.
            if let Some(nb) = e.nb_directs {
                let libelle = format!("{nb} élément{}", if nb > 1 { "s" } else { "" });
                let g_c = galley(ui, &libelle, 10.5, teinte(super::FAINT, alpha));
                peintre.galley(pos2(x_droite - 16.0 * p - g_c.size().x, cy - g_c.size().y * 0.5), g_c.clone(), teinte(super::FAINT, alpha));
            } else {
                let g_c = galley(ui, "vide", 10.5, teinte(super::FAINT, alpha));
                peintre.galley(pos2(x_droite - 16.0 * p - g_c.size().x, cy - g_c.size().y * 0.5), g_c.clone(), teinte(super::FAINT, alpha));
            }
        } else {
            // Extension lisible du nom (comp `.chipext`) ; sans extension fiable → « FILE » honnête.
            let libelle_ext = match e.ligne.nom.rsplit_once('.') {
                Some((avant, ext)) if !avant.is_empty() && !ext.is_empty() && ext.len() <= 8 => ext.to_uppercase(),
                _ => "FILE".to_owned(),
            };
            // Extension en MUTED à la droite de la ligne (comp `.chipext`) — sans boîte : l'API rect
            // contouré de ce painter n'expose pas un remplissage transparent propre ici ; le texte seul
            // porte l'information et reste fidèle aux tokens.
            let g_e = galley_mono(ui, &libelle_ext, 9.5, teinte(super::MUTED, alpha));
            peintre.galley(pos2(x_droite - 74.0 * p, cy - g_e.size().y * 0.5), g_e.clone(), teinte(super::MUTED, alpha));
        }
        let g_chev = galley(ui, "›", 14.0, teinte(super::FAINT, alpha));
        peintre.galley(pos2(x_droite - g_chev.size().x * 0.5 + 6.0 * p, cy - g_chev.size().y * 0.5), g_chev.clone(), teinte(super::FAINT, alpha));
    }
}

// --- Aperçu image : décodage pur → texture GPU (cache d'affichage, jamais une source — INV-3) --------

/// Plus grand côté envoyé à la VRAM sans réduction. Au-delà, l'image est redimensionnée
/// proportionnellement (filtre Triangle — santé VRAM ; seules les DÉCIMALLES sont sacrifiées, pas la
/// lisibilité d'un aperçu). Valeur d'affichage pure : la source disque reste intacte.
const COTE_TEXTURE_MAX: u32 = 4096;

/// Texture de l'aperçu image actif, cachée en mémoire egui sous la clé `(chemin, vN)` : un snapshot
/// identique réutilise le handle sans re-upload GPU ; un vN strictement plus récent recalcule depuis
/// la source (INV-3 — la texture est un CACHE D'AFFICHAGE, pas une source).
fn texture_de_l_apercu(ui: &egui::Ui, ap: &ApercuDoc) -> Option<egui::TextureHandle> {
    let CorpsApercu::Image { source, .. } = &ap.corps else { return None };
    let cle = egui::Id::new("docs_apercu_texture"); // Id::new n'est pas const (hash de la chaîne).

    if let Some((chemin, vn, handle)) = ui.data(|d| d.get_temp::<(String, u64, egui::TextureHandle)>(cle)) {
        if chemin == ap.chemin_relatif && vn == ap.vn {
            return Some(handle); // cache touché : même snapshot, zéro re-upload GPU.
        }
    }

    let rgba = if source.width().max(source.height()) > COTE_TEXTURE_MAX {
        source.clone().resize(COTE_TEXTURE_MAX, COTE_TEXTURE_MAX, image::imageops::FilterType::Triangle).to_rgba8()
    } else {
        source.to_rgba8()
    };
    let (largeur, hauteur) = rgba.dimensions();
    let couleur = egui::ColorImage::from_rgba_unmultiplied([largeur as usize, hauteur as usize], rgba.as_raw());
    let handle = ui.ctx().load_texture(format!("docs-apercu-{}", ap.chemin_relatif), couleur, egui::TextureOptions::default());
    ui.data_mut(|d| d.insert_temp(cle, (ap.chemin_relatif.clone(), ap.vn, handle.clone())));
    Some(handle)
}

/// Corps IMAGE de l'aperçu : la texture ajustée au cadre disponible — centrée, avec le décalage
/// `dx` du glissement et son fondu (le tint multiplie la couleur échantillonnée : même sémantique
/// que l'alpha d'un galley pendant un transit). L'en-tête (nom + méta) est porté par l'appelant.
fn peindre_texture_apercu(ui: &egui::Ui, peintre: &mut egui::Painter, zone: Rect, ap: &ApercuDoc, dx: f32, alpha: f32) {
    let p = ui.pixels_per_point();

    let (largeur_u32, hauteur_u32) = match &ap.corps {
        CorpsApercu::Image { largeur, hauteur, .. } => (*largeur, *hauteur),
        _ => return, // théoriquement atteint jamais : l'appelant arme cette branche sur Image.
    };

    // Cadre disponible sous l'en-tête (le slot scrollbar reste libre — discipline des autres pages).
    let marge = 16.0 * p;
    let dispo = Rect::from_min_size(
        pos2(zone.left() + marge, zone.top() + 46.0 * p),
        vec2((zone.width() - 2.0 * marge - super::SB_SLOT * p).max(1.0), (zone.height() - 54.0 * p).max(1.0)),
    );
    let echelle = (dispo.width() / largeur_u32.max(1) as f32).min(dispo.height() / hauteur_u32.max(1) as f32);
    if !echelle.is_finite() || echelle <= 0.0 {
        return; // garde honnête : aucune géométrie dégénérée n'est peinte.
    }
    let cible = Rect::from_center_size(
        pos2(dispo.center().x + dx, dispo.center().y),
        vec2(largeur_u32 as f32 * echelle, hauteur_u32 as f32 * echelle),
    );

    if let Some(handle) = texture_de_l_apercu(ui, ap) {
        let options = egui::widgets::ImageOptions {
            tint: teinte(egui::Color32::WHITE, alpha), // alpha=1 à l'arrêt → identité ; fondu pendant le glissement.
            ..Default::default()
        };
        egui::widgets::paint_texture_at(peintre, cible, &options, &egui::load::SizedTexture::from_handle(&handle));
    }
}

/// Sorties de la peinture d'un corps d'aperçu (E10) — collectées pendant la peinture, appliquées
/// APRÈS (aucune mutation pendant le borrow).
#[derive(Default)]
pub struct SortiesApercu {
    /// Hauteur MESURÉE du corps markdown rendu (points écran — planifier scale déjà par p) ; 0 = pas de corps md.
    pub md_hauteur: f32,
    /// Clic de lien markdown : cible BRUTE + rect peint (résolution au apply dans `peindre_corps`).
    pub clic: Option<(String, Rect)>,
}

/// Corps d'un aperçu EN DESSOUS de son en-tête fixe (nom + méta) — corps défilant rendu markdown
/// (`.md` APRÈS magic bytes) ou TEXTE BRUT en monospace tel que lu, note honnête éventuelle
/// (troncature / lossy / lecture impossible) en tête du corps, refus FAINT de lien sous le lien
/// cliqué. Partagé par la page fichier du drill-down et la couche dédiée `Couche::Aperçu`.
#[allow(clippy::too_many_arguments)]
fn peindre_corps_apercu(
    ui: &egui::Ui,
    peintre: &mut egui::Painter,
    zone: Rect,
    ap: &ApercuDoc,
    scroll: f32,
    dx: f32,
    alpha: f32,
    interactive: bool,
    profondeur: usize,
    refus: Option<&(String, f32)>,
    sorties: &mut SortiesApercu,
) {
    let p = ui.pixels_per_point();
    match &ap.corps {
        CorpsApercu::Contenu { texte, note } => {
            let marge = 16.0 * p;
            let x = zone.left() + marge + dx;
            let y_corps = zone.top() + 46.0 * p - scroll;
            let mut y = 0.0;

            // Note honnête (troncature / lossy / lecture impossible) — en tête du corps défilant.
            if let Some(n) = note {
                let g_note = galley(ui, &couper(n, 84), 10.5, teinte(super::MUTED, alpha));
                peintre.galley(pos2(x, y_corps + y), g_note.clone(), teinte(super::MUTED, alpha));
                y += g_note.size().y + 6.0 * p;
            }

            if let Some(doc) = &ap.md {
                // Corps RENDU : markdown au vocabulaire contracté (titres, graisse/italique,
                // listes, citation, hr, code, liens, tables) + queue brute telle que lue.
                let largeur = (zone.width() - 2.0 * marge - super::SB_SLOT * p).max(1.0);
                let plan = md_peinture::planifier(ui, doc, &doc.brut_queue, None, largeur, Echelle::Apercu, alpha);
                let clic = md_peinture::peindre(
                    &plan,
                    ui,
                    peintre,
                    pos2(x, y_corps + y),
                    interactive,
                    Id::new(("docs_lien", profondeur)),
                );
                y += plan.hauteur;
                if let Some((cible, rect)) = clic {
                    sorties.clic = Some((cible, rect));
                }
                // Refus FAINT sous le lien (effacé à navigation/recalage vN).
                if interactive {
                    if let Some((wording, y_refus)) = refus {
                        let g = galley(ui, wording, 10.5, teinte(super::FAINT, alpha));
                        peintre.galley(pos2(x, y_corps + y_refus), g.clone(), teinte(super::FAINT, alpha));
                        y = y.max(y_refus + g.size().y);
                    }
                }
                sorties.md_hauteur = y + 18.0;
            } else {
                // Texte BRUT : une galley MONOSPACE par ligne — tel que lu du disque (inchangé).
                for (i, ligne) in texte.lines().enumerate() {
                    let g_l = galley_mono(ui, &couper(ligne, 84), 11.0, teinte(super::TEXT, alpha));
                    peintre.galley(pos2(x, y_corps + y + i as f32 * LIGNE_APERCU_PTS * p), g_l.clone(), teinte(super::TEXT, alpha));
                }
            }
        }
        CorpsApercu::Image { .. } => peindre_texture_apercu(ui, peintre, zone, ap, dx, alpha),
        CorpsApercu::ImageIllisible { motif } => etat_centre(
            ui, peintre, zone, dx, alpha,
            "Fichier image non affichable", super::MUTED,
            &couper(motif, 96), super::RISK,
        ),
        CorpsApercu::Introuvable => etat_centre(
            ui, peintre, zone, dx, alpha,
            "Fichier introuvable", super::MUTED,
            &format!("plus rien sur disque dans « {} » — relit à chaque snapshot vN", couper(&ap.chemin_relatif, 60)), super::FAINT,
        ),
    }
}

/// Page d'aperçu en place : nom + méta figée (markdown rendu OU lecture seule selon le format),
/// puis le corps défilant partagé. Les états Introuvable et ImageIllisible sont nommés et centrés
/// avec leur motif — jamais un blanc muet ni du charabia (INV-2).
#[allow(clippy::too_many_arguments)]
fn peindre_page_apercu(
    ui: &egui::Ui,
    peintre: &mut egui::Painter,
    zone: Rect,
    ap: Option<&ApercuDoc>,
    dx: f32,
    scroll: f32,
    alpha: f32,
    interactive: bool,
    profondeur: usize,
    refus: Option<&(String, f32)>,
    sorties: &mut SortiesApercu,
) {
    let p = ui.pixels_per_point();
    let Some(ap) = ap else { return };

    // En-tête fixe : nom + méta (le scroll ne porte que le corps du fichier — comme le comp).
    let g_nom = galley(ui, &couper(&ap.nom, 56), 13.0, teinte(super::TEXT, alpha));
    peintre.galley(pos2(zone.left() + 16.0 * p + dx, zone.top() + 8.0 * p), g_nom.clone(), teinte(super::TEXT, alpha));
    let g_meta = galley(ui, &meta_apercu(ap), 10.5, teinte(super::FAINT, alpha));
    peintre.galley(pos2(zone.left() + 16.0 * p + dx, zone.top() + 8.0 * p + g_nom.size().y + 3.0 * p), g_meta.clone(), teinte(super::FAINT, alpha));

    peindre_corps_apercu(ui, peintre, zone, ap, scroll, dx, alpha, interactive, profondeur, refus, sorties);
}

// --- Couche dédiée `Couche::Aperçu` (E10-REQ-01 — preview empilée au-dessus du chat) ----------------

/// Cache d'affichage de la preview partagée (680×540, géométrie `PANNEAU_W/H`) empilée AU-DESSUS
/// du chat quand un lien de bulle vise un fichier du projet — même discipline qu'`EtatDocs::apercu`
/// : rechargé du disque à chaque vN strictement supérieur (INV-3), jamais une source. `scroll`
/// borné PAR FRAME ; `refus_lien` = refus FAINT sous le lien cliqué DANS cette couche.
#[derive(Default)]
pub struct ApercuCouche {
    ap: Option<ApercuDoc>,
    pub scroll: f32,
    md_hauteur: f32,
    refus_lien: Option<(String, f32)>,
}

impl ApercuCouche {
    /// Ouvre un fichier ABSOLU (cible résolue d'un lien de bulle) — la preview s'affiche en place.
    /// `chemin_relatif_affiche` = chemin cité par l'état « introuvable » (depuis la racine).
    pub fn ouvrir_absolu(&mut self, chemin: &Path, chemin_relatif_affiche: &str, vn: u64) {
        self.ap = Some(construire_apercu(chemin, chemin_relatif_affiche, vn));
        self.scroll = 0.0;
        self.md_hauteur = 0.0;
        self.refus_lien = None;
    }

    /// Relecture à chaque vN STRICTEMENT supérieur (INV-3) — no-op sinon ; le refus est effacé au
    /// recalage (contrat E10-REQ-01).
    pub fn rafraichir_si_vn(&mut self, vn: u64) {
        if let Some(ap) = self.ap.as_mut() {
            if vn > ap.vn {
                let rel = ap.chemin_relatif.clone();
                *ap = construire_apercu(&ap.chemin_absolu, &rel, vn);
                self.refus_lien = None;
                self.md_hauteur = 0.0;
            }
        }
    }

    /// Aperçu actif — lecture seule (tests + inspectivité du shell).
    #[allow(dead_code)] // usage hors tests : le shell passe par `peindre_apercu_dedie`.
    pub fn apercu(&self) -> Option<&ApercuDoc> {
        self.ap.as_ref()
    }

    /// Dossier porteur du fichier courant — résolution des liens cliqués EN PLACE dans la couche.
    #[allow(dead_code)] // idem : la résolution en place vit dans `peindre_apercu_dedie`.
    pub fn dossier_porteur(&self) -> Option<&Path> {
        self.ap.as_ref().and_then(|a| a.chemin_absolu.parent())
    }
}

/// Peint la couche dédiée : frame + en-tête (nom + méta figée) + corps défilant partagé — même
/// discipline que `peindre_panneau` (bornage PAR FRAME, scrollbar overlay 8 px avec thumb
/// draggable, molette). Le lien cliqué est résolu EN PLACE par la couche elle-même
/// ([`markdown::resoudre_lien`] : page suivante, refus FAINT, ou rien pour externe/ancre).
pub fn peindre_apercu_dedie(
    ui: &egui::Ui,
    rect: Rect,
    etat: &mut ApercuCouche,
    docs_version: u64,
    racine_projet: &Path,
    interactive: bool,
    profondeur: usize,
) {
    let p = ui.pixels_per_point();

    // Relecture honnête du cache si un vN plus récent est arrivé (INV-3).
    etat.rafraichir_si_vn(docs_version);

    // Frame du panneau — même idiom que les autres couches (radius 14, PANEL/LINE).
    let r = CornerRadius::same((14.0 * p).round() as u8);
    ui.painter().rect_filled(rect, r, super::PANEL);
    ui.painter().rect_stroke(rect, r, Stroke::new(p, super::LINE), egui::StrokeKind::Middle);

    let entree_h = 46.0 * p;
    let Some(ap) = etat.ap.as_ref() else {
        // Couche ouverte sans fichier : état nommé honnête (jamais un blanc muet — INV-2).
        let g = galley(ui, "Aucun fichier à prévisualiser", 13.0, super::MUTED);
        ui.painter().galley(rect.center() - egui::vec2(g.size().x * 0.5, g.size().y * 0.5), g, super::MUTED);
        return;
    };

    // En-tête fixe : pastille ACCENT + nom + méta figée (markdown rendu OU lecture seule).
    let cy_entree = rect.top() + entree_h * 0.5;
    ui.painter().circle_filled(pos2(rect.left() + 20.0 * p, cy_entree), 6.0 * p, super::ACCENT);
    let g_nom = galley(ui, &couper(&ap.nom, 56), 13.0, super::TEXT);
    ui.painter().galley(pos2(rect.left() + 20.0 * p + 16.0 * p, cy_entree - 12.0 * p), g_nom.clone(), super::TEXT);
    let g_meta = galley(ui, &meta_apercu(ap), 10.5, super::FAINT);
    ui.painter().galley(pos2(rect.left() + 20.0 * p + 16.0 * p, cy_entree + 2.0 * p), g_meta, super::FAINT);
    ui.painter().line_segment(
        [pos2(rect.left(), rect.top() + entree_h), pos2(rect.right(), rect.top() + entree_h)],
        Stroke::new(p, super::LINE),
    );

    let corps = Rect::from_min_max(
        pos2(rect.left(), rect.top() + entree_h),
        pos2(rect.right(), rect.bottom()),
    );

    // Corps défilant : bornage PAR FRAME sur la hauteur mesurée (repli : lignes telles que lues).
    let hauteur = match &ap.corps {
        CorpsApercu::Contenu { texte, .. } => {
            let contenu = if ap.md.is_some() {
                // `md_hauteur` déjà en points écran (BH-01) ; repli non scalé × p ici.
                if etat.md_hauteur > 0.0 { etat.md_hauteur } else { texte.lines().count() as f32 * LIGNE_APERCU_PTS * p }
            } else {
                texte.lines().count() as f32 * LIGNE_APERCU_PTS * p
            };
            contenu + 18.0 * p
        }
        _ => 0.0,
    };
    let overflow = (hauteur - corps.height()).max(0.0);
    if interactive {
        etat.scroll = etat.scroll.clamp(0.0, overflow);
    }
    let scroll = etat.scroll;

    // Molette : pointeur posé sur le corps, page stable (même filtrage que le drill-down).
    if interactive && overflow > 0.0 {
        let survol_corps = ui.interact(corps, Id::new(("apercu_couche_corps", profondeur)), Sense::hover()).hovered();
        if survol_corps {
            let zoom_mod = ui.input(|i| i.modifiers.command || i.modifiers.ctrl);
            if !zoom_mod {
                etat.scroll = (etat.scroll - ui.input(|i| i.raw_scroll_delta.y)).clamp(0.0, overflow);
            }
        }
    }

    // Peinture du corps (peintre clippé au corps — le scroll ne déborde jamais hors panneau).
    let mut sorties = SortiesApercu::default();
    let refus_courant = etat.refus_lien.as_ref();
    {
        let mut peintre = ui.painter().clone();
        peintre.set_clip_rect(corps);
        peindre_corps_apercu(
            ui,
            &mut peintre,
            corps,
            ap,
            scroll,
            0.0,
            1.0,
            interactive,
            profondeur + 1000, // ids distincts du drill-down (deux aperçus peuvent coexister).
            refus_courant,
            &mut sorties,
        );
    }
    if sorties.md_hauteur > 0.0 {
        etat.md_hauteur = sorties.md_hauteur;
    }

    // Thumb contractuel (idiome scrollbar overlay 8 px du drill-down).
    if overflow > 0.0 {
        let (y_rel, thumb_len) = geometrie_thumb(corps.height(), hauteur, scroll, p);
        let y_thumb = corps.top() + y_rel;
        let travel = (corps.height() - thumb_len).max(1.0);
        let thumb_rect = Rect::from_min_max(
            pos2(rect.right() - super::SB_SLOT * p, y_thumb),
            pos2(rect.right(), (y_thumb + thumb_len).min(corps.bottom())),
        );
        if interactive {
            let resp = ui.interact(thumb_rect, Id::new(("apercu_couche_thumb", profondeur)), Sense::drag());
            if resp.dragged() {
                etat.scroll = (etat.scroll + resp.drag_delta().y * (overflow / travel)).clamp(0.0, overflow);
            }
        }
        peindre_thumb(
            &mut ui.painter().clone(),
            pos2(rect.right() - super::SB_SLOT * p * 0.5, y_thumb + thumb_len * 0.5),
            thumb_len,
            4.0 * p,
        );
    }

    // Résolution du clic de lien EN PLACE : Projet → navigation dans la couche (page suivante) ;
    // HorsProjet / sous la racine mais hors `_bmad-output` → refus FAINT sous le lien.
    let Some(clic) = sorties.clic else { return; };
    if !interactive {
        return;
    }
    let porteur = etat.ap.as_ref().map(|a| a.chemin_absolu.clone());
    let Some(porteur) = porteur else { return };
    let dossier = porteur.parent().unwrap_or(racine_projet).to_path_buf();
    match markdown::resoudre_lien(&clic.0, &dossier, racine_projet) {
        markdown::CibleLien::Projet(chemin) => {
            let rel = chemin
                .strip_prefix(racine_projet)
                .map(|r| r.to_string_lossy().replace('\\', "/"))
                .unwrap_or_else(|_| chemin.to_string_lossy().into_owned());
            etat.ouvrir_absolu(&chemin, &rel, docs_version);
        }
        markdown::CibleLien::HorsProjet => {
            let y = clic.1.bottom() + 4.0 * p - (corps.top() + 46.0 * p - scroll);
            etat.refus_lien = Some((W_HORS_PROJET.to_owned(), y));
        }
        markdown::CibleLien::Externe | markdown::CibleLien::Ancre => {
            // EC-03 — un refus périmé ne survit pas au clic suivant.
            etat.refus_lien = None;
        }
    }
}

// --- Tests unitaires : lignes PURES de la matrice gelée du plan ---------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    /// Non-régression « scrollbar décalée » (revue visuelle E06-S2, bug Gilles) : la géométrie
    /// du thumb doit tenir DANS le corps à tout scroll — l'ancien call site passait le bord
    /// haut comme centre à `peindre_thumb`, peignant la pilule décalée de moitié vers le haut
    /// (à cheval hors du panneau, jusqu'au titre).
    #[test]
    fn geometrie_thumb_tient_dans_le_corps() {
        // Cas terrain : contenu ≈ 806 pt pour un corps de 564 pt (13 dossiers paginés).
        for scroll in [0.0, 60.0, 121.0, 242.0] {
            let (y_rel, len) = geometrie_thumb(564.0, 806.0, scroll, 1.0);
            assert!(y_rel >= 0.0, "thumb sous le haut du corps : {y_rel}");
            assert!(y_rel + len <= 564.0 + 1e-3, "thumb dans le corps : {y_rel}+{len}");
            assert!(len > 0.0 && len <= 564.0);
        }
        // Corps minuscule : le plancher de saisie est borné par le corps lui-même.
        let (y_rel, len) = geometrie_thumb(10.0, 806.0, 0.0, 1.0);
        assert_eq!(y_rel, 0.0);
        assert!(len <= 10.0, "plancher borné : {len}");
        // Contenu ≤ corps : overflow nul côté appelant, mais la géométrie reste bornée.
        let (y_rel, len) = geometrie_thumb(500.0, 400.0, 0.0, 1.0);
        assert!(y_rel >= 0.0 && len <= 500.0);
    }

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

        let DocsDisque::Ok(lignes) = lister_documents(&t.0) else { panic!("listing attendu") };
        // Niveau racine : dossiers (alpha) avant fichiers (a.txt, b.md), chacun trié ; puis le
        // contenu d'alpha depth-first AVANT les fichiers suivants de la racine.
        let vues: Vec<(&str, bool, usize)> = lignes.iter().map(|l| (l.chemin_relatif.as_str(), l.est_dossier, l.profondeur)).collect();
        assert_eq!(
            vues,
            vec![("alpha", true, 0), ("alpha/sous", true, 1), ("alpha/gamma.md", false, 1), ("a.txt", false, 0), ("b.md", false, 0)],
        );
    }

    /// DOSSIERS_LISTES_EN_DIRECT / erreur — racine absente : cause typée IO localisée à son chemin
    /// exact (jamais panique, jamais de downgrade en « page vide ») ; même politique D4 S1.
    #[test]
    fn racine_absente_est_erreur_typee_localisee() {
        let t = TempDir::nouveau("absent"); // `_bmad-output/` n'y est PAS créé.
        let DocsDisque::Erreur(TreeError::Io { path, source }) = lister_documents(&t.0) else { panic!("erreur typée attendue") };
        assert_eq!(path, t.0.join("_bmad-output"));
        assert!(matches!(source.kind(), std::io::ErrorKind::NotFound));
    }

    /// DOSSIERS_LISTES_EN_DIRECT — dossier vide : `Ok(vec![])` fidèle ET la page racine rend l'état
    /// nommé « Vide » (pas un blanc muet — INV-2).
    #[test]
    fn racine_vide_est_liste_vide_honnete() {
        let t = TempDir::nouveau("vide");
        std::fs::create_dir_all(t.0.join("_bmad-output")).unwrap();
        let DocsDisque::Ok(lignes) = lister_documents(&t.0) else { panic!("listing vide attendu") };
        match page_courante(&lignes, &Page::default()) {
            Some(PageRendu::Vide { titre, .. }) => assert_eq!(titre, "Aucun document", "état Vide nommé — pas un blanc muet (INV-2)"),
            _ => panic!("état Vide nommé attendu pour la racine vide"),
        }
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

    /// Navigation E04-REQ-03 — aller/retour sur chemins nommés (pas d'index) : transit daté, sens
    /// dérivé des profondeurs, redirection sans à-coup en plein glissement, scroll remis à zéro.
    #[test]
    fn navigation_chemin_aller_retour_et_sens() {
        let mut etat = EtatDocs::default();
        assert_eq!(etat.page, Page::Dossier(Vec::new())); // départ toujours racine (Default).

        let t0 = Instant::now();
        etat.scroll = 137.0;
        etat.aller(Page::Dossier(vec!["a".into()]), t0);
        assert_eq!(etat.page, Page::Dossier(vec!["a".into()]));
        assert_eq!(etat.page_de_depart(), Some(&Page::default())); // la racine sort.
        assert!(etat.en_mouvement(t0), "le transit tourne juste après l'aller");
        let prog = etat.progression(t0).expect("progression présente en plein glissement");
        assert!((0.0..=1.0).contains(&prog));
        assert_eq!(etat.scroll, 0.0, "chaque page commence en haut — pas d'héritage de scroll trompeur");

        // Redirection EN PLEIN glissement : le départ devient la page atteinte intermédiaire.
        let t1 = t0 + std::time::Duration::from_millis(100);
        etat.aller(Page::Dossier(vec!["a".into(), "b".into()]), t1);
        assert_eq!(etat.page_de_depart(), Some(&Page::Dossier(vec!["a".into()])));

        // Retour : la pseudo-profondeur diminue → sens « retour » (miroir à la peinture).
        let fond = etat.page.pseudo_profondeur();
        assert_eq!(fond, 2);
        assert!(Page::default().pseudo_profondeur() < fond, "la racine est moins profonde — sens dérivé possible");

        // Fin de glissement : nettoyer purge le transit à la durée du comp.
        etat.nettoyer(t1 + std::time::Duration::from_millis((SLIDE_S * 1000.0) as u64));
        assert!(etat.progression(t1).is_none(), "transit purgé après sa durée");

        // Aller vers la page courante = no-op (jamais de transit fantôme sur soi-même).
        etat.aller(Page::Dossier(vec!["a".into(), "b".into()]), t1);
        assert!(etat.page_de_depart().is_none());
    }

    /// Fil d'ariane E04-REQ-03 — dérivé de la page seule : racine, profondeur, et page fichier où
    /// le DERNIER segment (le nom du fichier) est non cliquable. Tous les cibles sont des Pages.
    #[test]
    fn segments_fil_racine_profondeur_et_fichier() {
        let s = segments_fil(&Page::default());
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].0, "_bmad-output");

        let s = segments_fil(&Page::Dossier(vec!["a".into(), "b".into()]));
        assert_eq!(s.len(), 3);
        assert_eq!(s.last().unwrap().1, None, "segment courant non cliquable (on y EST)");
        assert_eq!(s[0].1, Some(Page::Dossier(Vec::new())), "la racine reste cliquable depuis la profondeur");
        assert_eq!(s[1].1, Some(Page::Dossier(vec!["a".into()])));

        let s = segments_fil(&Page::Fichier { dir: vec!["a".into()], nom: "x.md".into() });
        assert_eq!(s.len(), 3);
        assert_eq!(s.last().unwrap().0, "x.md");
        assert_eq!(s.last().unwrap().1, None, "le fichier courant est le dernier segment, non cliquable");
        // Clic sur « a » depuis l'aperçu = retour vers son dossier porteur.
        assert_eq!(s[1].1, Some(Page::Dossier(vec!["a".into()])));
    }

    /// E04-REQ-03 / compte — les comptes de ligne sont des enfants DIRECTS (sémantique comp
    /// `compterDossier`), JAMAIS récursifs ; la projection d'une page suit l'ordre du listing.
    #[test]
    fn page_courante_enfants_directs_compte_non_recursif() {
        let t = TempDir::nouveau("directs");
        std::fs::create_dir_all(t.0.join("_bmad-output/alpha/sous")).unwrap(); // `sous` est vide.
        std::fs::write(t.0.join("_bmad-output/alpha/gamma.md"), b"z").unwrap();
        let DocsDisque::Ok(lignes) = lister_documents(&t.0) else { panic!("listing") };

        let Some(PageRendu::Dossier { enfants }) = page_courante(&lignes, &Page::Dossier(vec!["alpha".into()])) else {
            panic!("page alpha attendue");
        };
        let noms: Vec<&str> = enfants.iter().map(|e| e.ligne.nom.as_str()).collect();
        assert_eq!(noms, vec!["sous", "gamma.md"], "dossiers puis fichiers — ordre du listing");
        assert_eq!(enfants[0].nb_directs, Some(0), "compte DIRECT de `sous` = 0 (récursif serait 1 : INTERDIT)");
        assert_eq!(enfants[1].nb_directs, None, "un fichier ne porte pas de compte");

        // La racine compte alpha avec ses 2 enfants directs.
        let Some(PageRendu::Dossier { enfants: racine }) = page_courante(&lignes, &Page::default()) else { panic!("racine") };
        assert_eq!(racine[0].nb_directs, Some(2));

        // Page fichier : pas de projection corps (c'est la peinture d'aperçu qui la porte).
        assert!(page_courante(&lignes, &Page::Fichier { dir: vec![], nom: "gamma.md".into() }).is_none());
    }

    /// E04-REQ-03 / degradation — le répertoire de la page n'est plus au vN courant : état nommé
    /// « Introuvable » portant SON chemin, jamais re-ciblé ni rendu comme une page vide ordinaire.
    #[test]
    fn introuvable_quand_chemin_disparu_du_listing() {
        let t = TempDir::nouveau("fantome");
        std::fs::create_dir_all(t.0.join("_bmad-output/reste")).unwrap();
        let DocsDisque::Ok(lignes) = lister_documents(&t.0) else { panic!("listing") };

        match page_courante(&lignes, &Page::Dossier(vec!["fantome".into()])) {
            Some(PageRendu::Introuvable { chemin_affiche }) => assert_eq!(chemin_affiche, "fantome/"),
            _ => panic!("état Introuvable attendu pour un chemin disparu du vN courant"),
        }
    }

    /// E04-REQ-03 / aperçu — texte brut chargé tel quel ; au-delà du plafond : coupe EXPLICITE avec
    /// sa note (INV-2 — la limite est dite à l'utilisateur, jamais subie en silence).
    #[test]
    fn apercu_texte_brut_et_note_de_troncature() {
        let t = TempDir::nouveau("apercu");
        std::fs::create_dir_all(t.0.join("_bmad-output")).unwrap();
        std::fs::write(t.0.join("_bmad-output/petit.md"), b"# titre\nligne 2").unwrap();

        match charger_apercu(&t.0.join("_bmad-output/petit.md")) {
            CorpsApercu::Contenu { texte, note } => {
                assert_eq!(texte, "# titre\nligne 2");
                assert_eq!(note, None);
            }
            autre => panic!("contenu attendu : {autre:?}"),
        }

        let gros = vec![b'a'; APERCU_OCTETS_MAX + 4096];
        std::fs::write(t.0.join("_bmad-output/gros.txt"), &gros).unwrap();
        match charger_apercu(&t.0.join("_bmad-output/gros.txt")) {
            CorpsApercu::Contenu { texte, note } => {
                assert_eq!(texte.len(), APERCU_OCTETS_MAX, "troncé EXACTEMENT au plafond");
                let n = note.expect("note de troncature attendue — INV-2 : la coupe est dite");
                assert!(n.contains("tronqué"), "la note dit la troncature : {n}");
            }
            autre => panic!("contenu tronqué attendu : {autre:?}"),
        }
    }

    /// E04-REQ-03 / aperçu — disque non UTF-8 : rendu lossy UNIQUEMENT accompagné d'une ligne
    /// d'avertissement (jamais un remplacement silencieux — INV-2).
    #[test]
    fn apercu_utf8_invalide_est_lossy_avec_avertissement() {
        let t = TempDir::nouveau("bin");
        std::fs::create_dir_all(t.0.join("_bmad-output")).unwrap();
        std::fs::write(t.0.join("_bmad-output/casse.bin"), [0x61u8, 0xC3, 0x28]).unwrap(); // 0xC3 sans continuation : invalide.

        match charger_apercu(&t.0.join("_bmad-output/casse.bin")) {
            CorpsApercu::Contenu { texte, note } => {
                assert!(texte.contains('\u{FFFD}'), "rendu lossy effectif");
                let n = note.expect("avertissement attendu — le lossy est DIT");
                assert!(n.contains("UTF-8"), "l'avertissement nomme la cause : {n}");
            }
            autre => panic!("contenu lossy attendu : {autre:?}"),
        }
    }

    /// INV-3 / aperçu — le cache d'affichage suit les vN : rechargé quand un vN STRICTEMENT plus
    /// récent arrive page fichier active ; no-op sinon ; fichier disparu = état nommé Introuvable.
    #[test]
    fn inv3_apercu_recharge_aux_versions_et_introuvable_honnete() {
        let t = TempDir::nouveau("inv3-apercu");
        std::fs::create_dir_all(t.0.join("_bmad-output/docs")).unwrap();
        std::fs::write(t.0.join("_bmad-output/docs/x.md"), b"version 1").unwrap();

        let mut etat = EtatDocs::default();
        etat.ouvrir_apercu("docs/x.md", "x.md", &t.0, 1);
        assert!(matches!(etat.page, Page::Fichier { .. }), "la page fichier est posée");
        let CorpsApercu::Contenu { texte: ref txt1, .. } = etat.apercu().unwrap().corps else { panic!("v1") };
        assert_eq!(txt1, "version 1");

        // vN pas strictement supérieur : no-op — le cache n'est pas rechargé pour du vent.
        std::fs::write(t.0.join("_bmad-output/docs/x.md"), b"version 2").unwrap();
        etat.rafraichir_apercu_si_vn(1, &t.0);
        let CorpsApercu::Contenu { texte: ref txt_galereux, .. } = etat.apercu().unwrap().corps else { panic!("toujours v1") };
        assert_eq!(txt_galereux, "version 1");

        // vN supérieur : relecture du disque — l'écran reflétera « version 2 » sans redémarrage.
        etat.rafraichir_apercu_si_vn(2, &t.0);
        let CorpsApercu::Contenu { texte: ref txt2, .. } = etat.apercu().unwrap().corps else { panic!("v2") };
        assert_eq!(txt2, "version 2");

        // Fichier disparu entre deux vN : état nommé « Introuvable » — jamais un blanc muet (INV-2).
        std::fs::remove_file(t.0.join("_bmad-output/docs/x.md")).unwrap();
        etat.rafraichir_apercu_si_vn(3, &t.0);
        assert!(matches!(etat.apercu().unwrap().corps, CorpsApercu::Introuvable));

        // Chargement pur d'un chemin absent : même état nommé.
        assert!(matches!(charger_apercu(&t.0.join("_bmad-output/rien.md")), CorpsApercu::Introuvable));
    }

    /// E04-REQ-03 / renégociation Gilles 2026-12-20 — un VRAI PNG encodé ici même est décodé du
    /// disque vers `CorpsApercu::Image` avec ses dimensions réelles (décodeur pur, egui absent de la donnée).
    #[test]
    fn apercu_png_decod_avec_dimensions_reelles() {
        let t = TempDir::nouveau("png");
        std::fs::create_dir_all(t.0.join("_bmad-output")).unwrap();
        // PNG réel encodé via le crate image (même décodeur que charger_apercu) — 3×2 px.
        let img = image::DynamicImage::new_rgb8(3, 2);
        let mut buf = std::io::Cursor::new(Vec::new());
        img.write_to(&mut buf, image::ImageFormat::Png).expect("encodage PNG du fixture");
        std::fs::write(t.0.join("_bmad-output/photo.png"), buf.into_inner()).unwrap();

        match charger_apercu(&t.0.join("_bmad-output/photo.png")) {
            CorpsApercu::Image { largeur, hauteur, .. } => {
                assert_eq!((largeur, hauteur), (3, 2), "dimensions réelles du PNG décodé");
            }
            autre => panic!("variante Image attendue — plus de charabia texte : {autre:?}"),
        }
    }

    /// E04-REQ-03 / renégociation — magic bytes PNG mais contenu corrompu : état nommé `ImageIllisible`
    /// avec SON motif (INV-2), jamais un retour au charabia « fichier non UTF-8 » de l'ancien chemin.
    #[test]
    fn apercu_png_corrompu_est_nomment_illisible() {
        let t = TempDir::nouveau("png-casse");
        std::fs::create_dir_all(t.0.join("_bmad-output")).unwrap();
        // En-tête PNG valide suivi de poubelles : sniff OK, décodage échoué → motif nommé.
        let mut corrompu = vec![0x89u8, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
        corrompu.extend_from_slice(&[0xDE, 0xAD, 0xBE, 0xEF, 0x42]);
        std::fs::write(t.0.join("_bmad-output/casse.png"), &corrompu).unwrap();

        match charger_apercu(&t.0.join("_bmad-output/casse.png")) {
            CorpsApercu::ImageIllisible { motif } => assert!(!motif.is_empty(), "le motif porte la raison (INV-2)"),
            autre => panic!("état nommé ImageIllisible attendu : {autre:?}"),
        }
    }

    /// chemins de glyphe utilitaires — le parent d'un fichier racine est vide (pas de doublon).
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

    /// E06 S2 (bug 3 Gilles : « la scrollbar ne fonctionne pas dans la fenêtre document ») —
    /// non-régression CONTRE le mécanisme egui réel (headless, idiome `tests_couches` du rail) :
    /// presser le slot du thumb et le déplacer doit défiler la liste (`Sense::drag` + delta
    /// proportionnel au trajet, idiome scrollbar du catalogue). Avant le correctif le thumb
    /// était PUREMENT décoratif — aucun `Sense::drag` n'existait dans le module.
    #[test]
    fn drag_du_thumb_fait_defiler_la_liste() {
        let ctx = egui::Context::default();
        let screen = egui::Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(1280.0, 800.0));
        let t = TempDir::nouveau("drag-thumb");
        // 30 dossiers → contenu très au-dessus du corps (overflow garanti, trajet proportionnel).
        for i in 0..30 {
            std::fs::create_dir_all(t.0.join("_bmad-output").join(format!("d{i:02}"))).unwrap();
        }
        let DocsDisque::Ok(lignes) = lister_documents(&t.0) else { panic!("listing attendu") };
        let docs = DocsDisque::Ok(lignes.clone());

        // Géométrie réelle du panneau (1280×800 → carte 680×540 centrée ; corps = carte − en-tête
        // 46 − pied 32 — mêmes constantes que `peindre_panneau`).
        let rect = egui::Rect::from_center_size(screen.center(), egui::vec2(680.0, 540.0));
        let corps = egui::Rect::from_min_max(
            pos2(rect.left(), rect.top() + 46.0),
            pos2(rect.right(), rect.bottom() - 32.0),
        );
        let p = 1.0;
        let hauteur = hauteur_page(&lignes, &EtatDocs::default(), p);
        let overflow = (hauteur - corps.height()).max(0.0);
        assert!(overflow > 100.0, "30 dossiers doivent déborder le corps");
        // Thumb à scroll 0 : bord haut = corps.top() (contrat bug 2) ; zone de préhension = le
        // slot entier (8 pt), son centre porte la prise.
        let (y_rel, thumb_len) = geometrie_thumb(corps.height(), hauteur, 0.0, p);
        let y_prise = corps.top() + y_rel + thumb_len * 0.5;
        let x_slot = rect.right() - super::super::SB_SLOT * p * 0.5;

        let bouton = |y: f32, pressed: bool| egui::Event::PointerButton {
            pos: pos2(x_slot, y),
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::default(),
        };
        let bouger = |y: f32| egui::Event::PointerMoved(pos2(x_slot, y));
        let dessiner = |ctx: &egui::Context, etat: &mut EtatDocs| {
            egui::CentralPanel::default().show(ctx, |ui| {
                super::peindre_panneau(ui, rect, t.0.as_path(), &docs, 0, etat, true, 0);
            });
        };

        let mut etat = EtatDocs::default();
        // Frame 1 : pointer posé sur le thumb (hit-test établi).
        let _ = ctx.run(
            egui::RawInput { screen_rect: Some(screen), events: vec![bouger(y_prise)], ..Default::default() },
            |ctx| dessiner(ctx, &mut etat),
        );
        // Frame 2 : press sur le thumb.
        let _ = ctx.run(
            egui::RawInput { screen_rect: Some(screen), events: vec![bouton(y_prise, true)], ..Default::default() },
            |ctx| dessiner(ctx, &mut etat),
        );
        // Frame 3 : déplacement de 120 px vers le bas → défilement proportionnel (ratio > 1).
        let _ = ctx.run(
            egui::RawInput { screen_rect: Some(screen), events: vec![bouger(y_prise + 120.0)], ..Default::default() },
            |ctx| dessiner(ctx, &mut etat),
        );
        assert!(etat.scroll > 0.0, "le drag du thumb doit défiler la liste (bug 3)");
        // Frame 4 : relâchement — le scroll est conservé et borné à l'overflow.
        let _ = ctx.run(
            egui::RawInput { screen_rect: Some(screen), events: vec![bouton(y_prise + 120.0, false)], ..Default::default() },
            |ctx| dessiner(ctx, &mut etat),
        );
        assert!(etat.scroll <= overflow + 1.0, "scroll borné à l'overflow");
    }

    // --- E10-REQ-01 : détection markdown + parse à l'ouverture + couche dédiée -------------------

    /// E10-REQ-01 — détection `.md`/`.markdown` INSENSIBLE À LA CASSE ; toute autre extension
    /// (y compris « .md.txt ») reste texte brut tel que lu.
    #[test]
    fn est_markdown_insensible_casse_et_extensions() {
        assert!(est_markdown(Path::new("a.md")));
        assert!(est_markdown(Path::new("a.MD")));
        assert!(est_markdown(Path::new("a.markdown")));
        assert!(est_markdown(Path::new("dossier/x.Md")));
        assert!(!est_markdown(Path::new("a.txt")));
        assert!(!est_markdown(Path::new("a.md.txt")));
        assert!(!est_markdown(Path::new("sans_extension")));
    }

    /// E10-REQ-01 — l'ouverture d'un `.md` le PARSE (blocs + queue brute) ; un `.txt` reste brut ;
    /// la méta d'en-tête est figée par le contrat (W_META_MARKDOWN vs W_META_LIRE_SEULE).
    #[test]
    fn apercu_md_parse_a_l_ouverture_txt_brut() {
        let t = TempDir::nouveau("md-parse");
        std::fs::create_dir_all(t.0.join("_bmad-output/docs")).unwrap();
        std::fs::write(t.0.join("_bmad-output/docs/x.md"), b"# titre\n\ncorps **gras**\n\n```rust\nlet x = ").unwrap();

        let ap = construire_apercu(&t.0.join("_bmad-output/docs/x.md"), "docs/x.md", 7);
        let md = ap.md.as_ref().expect("parse markdown attendu pour .md");
        assert!(matches!(md.blocs.first(), Some(markdown::BlocMd::Titre { niveau: 1, .. })), "{:?}", md.blocs);
        assert!(
            md.brut_queue.ends_with("```rust\nlet x = "),
            "fence non fermée → queue brute verbatim : {:?}",
            md.brut_queue
        );
        assert_eq!(meta_apercu(&ap), W_META_MARKDOWN, "méta figée E10-REQ-01");

        std::fs::write(t.0.join("_bmad-output/docs/y.txt"), b"# pas un titre").unwrap();
        let ap_txt = construire_apercu(&t.0.join("_bmad-output/docs/y.txt"), "docs/y.txt", 7);
        assert!(ap_txt.md.is_none(), ".txt = texte brut tel que lu");
        assert_eq!(meta_apercu(&ap_txt), W_META_LIRE_SEULE);

        // Extension en CAPITALES : toujours du markdown rendu.
        std::fs::write(t.0.join("_bmad-output/docs/z.MD"), b"du texte").unwrap();
        let ap_md = construire_apercu(&t.0.join("_bmad-output/docs/z.MD"), "docs/z.MD", 7);
        assert!(ap_md.md.is_some());
    }

    /// E10-REQ-01 / INV-3 — le cache de la couche dédiée `Couche::Aperçu` : ouvre un chemin ABSOLU
    /// (cible résolue d'un lien de bulle), se recharge du disque + re-parse le markdown à chaque vN
    /// strictement supérieur, no-op sinon ; fichier disparu = état nommé Introuvable (md None).
    #[test]
    fn apercu_couche_ouvre_recharge_et_disparus() {
        let t = TempDir::nouveau("couche-md");
        std::fs::create_dir_all(t.0.join("_bmad-output/docs")).unwrap();
        std::fs::write(t.0.join("_bmad-output/docs/x.md"), b"# v1\n").unwrap();

        let mut couche = ApercuCouche::default();
        assert!(couche.apercu().is_none(), "pas de fichier au départ");
        couche.ouvrir_absolu(&t.0.join("_bmad-output/docs/x.md"), "docs/x.md", 1);
        let ap = couche.apercu().expect("aperçu ouvert");
        assert_eq!(ap.nom, "x.md");
        assert!(ap.md.is_some(), "markdown parsé à l'ouverture");
        assert_eq!(couche.dossier_porteur(), Some(t.0.join("_bmad-output/docs").as_path()));

        // vN pas strictement supérieur : no-op — le cache n'est pas rechargé pour du vent.
        std::fs::write(t.0.join("_bmad-output/docs/x.md"), b"# v2\n").unwrap();
        couche.rafraichir_si_vn(1);
        let CorpsApercu::Contenu { texte, .. } = &couche.apercu().unwrap().corps else { panic!("v1") };
        assert_eq!(texte, "# v1\n");

        // vN supérieur : relecture du disque ET re-parse markdown (« relu du disque à chaque
        // snapshot vN » — wording figé W_META_MARKDOWN).
        couche.rafraichir_si_vn(2);
        let CorpsApercu::Contenu { texte, .. } = &couche.apercu().unwrap().corps else { panic!("v2") };
        assert_eq!(texte, "# v2\n");

        // Fichier disparu entre deux vN : état nommé Introuvable, md None — jamais un blanc muet.
        std::fs::remove_file(t.0.join("_bmad-output/docs/x.md")).unwrap();
        couche.rafraichir_si_vn(3);
        assert!(matches!(couche.apercu().unwrap().corps, CorpsApercu::Introuvable));
        assert!(couche.apercu().unwrap().md.is_none());
    }

    /// E10-REQ-01 — le refus FAINT « hors du projet ouvert — pas d'aperçu » est effacé par la
    /// navigation utilisateur (ouverture d'un autre fichier) et par le recalage vN — jamais un
    /// refus périmé à l'écran.
    #[test]
    fn refus_lien_efface_par_navigation_et_vn() {
        let t = TempDir::nouveau("refus-lien");
        std::fs::create_dir_all(t.0.join("_bmad-output/docs")).unwrap();
        std::fs::write(t.0.join("_bmad-output/docs/x.md"), b"v1").unwrap();
        std::fs::write(t.0.join("_bmad-output/docs/y.md"), b"y").unwrap();

        let mut etat = EtatDocs::default();
        etat.ouvrir_apercu("docs/x.md", "x.md", &t.0, 1);
        etat.refus_lien = Some((W_HORS_PROJET.to_owned(), 42.0));

        // Recalage vN strictement supérieur : effacé.
        etat.rafraichir_apercu_si_vn(2, &t.0);
        assert!(etat.refus_lien.is_none(), "effacé au recalage vN");

        // Navigation vers un autre fichier : effacé.
        etat.refus_lien = Some((W_HORS_PROJET.to_owned(), 42.0));
        etat.ouvrir_apercu("docs/y.md", "y.md", &t.0, 3);
        assert!(etat.refus_lien.is_none(), "effacé par la navigation");
    }

    /// E10-REQ-01 « MAGIC BYTES » — un « README.md » aux octets PNG reste l'ÉTAT IMAGE décodée :
    /// l'extension ment, les octets non (le sniff passe AVANT la détection `.md`, et le cache
    /// partagé `construire_apercu` ne parse jamais de markdown sur un corps image).
    #[test]
    fn md_aux_octets_png_reste_image() {
        let t = TempDir::nouveau("png-md");
        std::fs::create_dir_all(t.0.join("_bmad-output")).unwrap();
        // PNG réel encodé ici même (même décodeur que charger_apercu) — 3×2 px.
        let img = image::DynamicImage::new_rgb8(3, 2);
        let mut buf = std::io::Cursor::new(Vec::new());
        img.write_to(&mut buf, image::ImageFormat::Png).expect("encodage PNG du fixture");
        std::fs::write(t.0.join("_bmad-output/README.md"), buf.into_inner()).unwrap();

        let ap = construire_apercu(&t.0.join("_bmad-output/README.md"), "README.md", 1);
        match ap.corps {
            CorpsApercu::Image { largeur, hauteur, .. } => {
                assert_eq!((largeur, hauteur), (3, 2), "octets PNG = état image décodée");
            }
            autre => panic!("l'extension ment, les octets non — état image attendu : {autre:?}"),
        }
        assert!(ap.md.is_none(), "jamais de parse markdown sur un corps image");
        assert_eq!(meta_apercu(&ap), "aperçu image — ajustée au cadre · 3×2 px");
    }

    /// E10-REQ-02 — dispatch des clics de lien de BULLE (VG-A/IA-08) : les quatre classes
    /// de la matrice gelée, via le résolveur pur extrait du shell.
    #[test]
    fn clic_lien_bulle_resout_les_quatre_classes() {
        let t = TempDir::nouveau("lien-bulle");
        std::fs::create_dir_all(t.0.join("_bmad-output/docs")).unwrap();
        std::fs::write(t.0.join("_bmad-output/docs/x.md"), "# X\n").unwrap();
        let racine = t.0.to_path_buf();
        let mut etat_apercu = ApercuCouche::default();
        let mut etat_chat = crate::chat::EtatChat::nouveau("w", "W", "", true, crate::chat::SESSION_CLE);
        // E14 S2 (G1) — la pile passe par `NavState` (plus de `Vec<Couche>` brut) : le test
        // pinse l'adoption du push centralisé ET la sync `ouvert_at`/`couches`.
        let mut nav = crate::rail::NavState::default();
        nav.pousser(crate::rail::Couche::Chat);

        // Projet → preview empilée AU-DESSUS du chat, pile UNIQUE.
        appliquer_clic_lien_bulle(
            &mut etat_apercu,
            &mut nav,
            Some(&mut etat_chat),
            &format!("{}/_bmad-output/docs/x.md", racine.display()),
            &racine,
            1,
        );
        assert!(etat_apercu.ap.is_some(), "projet → aperçu ouvert");
        assert_eq!(
            nav.couches.iter().filter(|c| **c == crate::rail::Couche::Apercu).count(),
            1,
            "pile UNIQUE de preview"
        );
        assert!(matches!(nav.couches.last(), Some(crate::rail::Couche::Apercu)), "preview au-dessus");
        assert_eq!(
            nav.nb_horodatages(),
            nav.couches.len(),
            "G1 : `ouvert_at` synchronisé avec `couches` après le push centralisé"
        );

        // HorsProjet → refus FAINT au fil.
        appliquer_clic_lien_bulle(
            &mut etat_apercu,
            &mut nav,
            Some(&mut etat_chat),
            "/hors/projet/x.md",
            &racine,
            1,
        );
        assert_eq!(etat_chat.refus_lien.as_deref(), Some(W_HORS_PROJET));

        // Externe → RIEN + refus périmé effacé (EC-03).
        etat_chat.refus_lien = Some(W_HORS_PROJET.to_owned());
        appliquer_clic_lien_bulle(
            &mut etat_apercu,
            &mut nav,
            Some(&mut etat_chat),
            "https://exemple.fr",
            &racine,
            1,
        );
        assert!(etat_chat.refus_lien.is_none(), "externe : pas de refus, refus périmé effacé");

        // Ancre → idem (rien en P4).
        etat_chat.refus_lien = Some(W_HORS_PROJET.to_owned());
        appliquer_clic_lien_bulle(
            &mut etat_apercu,
            &mut nav,
            Some(&mut etat_chat),
            "#ancre",
            &racine,
            1,
        );
        assert!(etat_chat.refus_lien.is_none(), "ancre : rien en P4");
    }

    /// E10-REQ-01 « LIEN PROJET (Documents) » — le clic d'un lien de l'aperçu navigue EN PLACE :
    /// page suivante + fil d'ariane mis à jour (la résolution est `appliquer_clic_lien`, appelée
    /// par `peindre_corps` après la peinture). Cible hors `_bmad-output` ou hors racine → refus
    /// FAINT ; externe/ancre → rien (jamais d'app externe lancée).
    #[test]
    fn clic_lien_apercu_navigue_en_place_ou_refuse() {
        let t = TempDir::nouveau("lien-apercu");
        std::fs::create_dir_all(t.0.join("_bmad-output/docs")).unwrap();
        std::fs::write(t.0.join("_bmad-output/docs/a.md"), b"[vers b](b.md)").unwrap();
        std::fs::write(t.0.join("_bmad-output/docs/b.md"), b"# b").unwrap();

        let mut etat = EtatDocs::default();
        etat.ouvrir_apercu("docs/a.md", "a.md", &t.0, 1);
        let porteur = etat.apercu().unwrap().chemin_absolu.clone();
        let corps = Rect::from_min_size(pos2(0.0, 50.0), vec2(600.0, 400.0));
        let rect_clic = Rect::from_min_size(pos2(10.0, 100.0), vec2(40.0, 14.0));

        // Projet sous `_bmad-output/` → navigation EN PLACE vers b.md (fil d'ariane docs/).
        appliquer_clic_lien(&mut etat, "b.md", rect_clic, corps, 0.0, 1.0, &porteur, &t.0, 1);
        match &etat.page {
            Page::Fichier { dir, nom } => {
                assert_eq!(dir, &vec!["docs".to_string()], "fil d'ariane mis à jour");
                assert_eq!(nom, "b.md", "page suivante = la cible");
            }
            ref autre => panic!("page fichier attendue : {autre:?}"),
        }
        assert_eq!(etat.apercu().unwrap().nom, "b.md");

        // Sous la racine mais HORS `_bmad-output` → refus FAINT (jamais un geste factice).
        etat.ouvrir_apercu("docs/a.md", "a.md", &t.0, 2);
        let porteur = etat.apercu().unwrap().chemin_absolu.clone();
        appliquer_clic_lien(&mut etat, "../../hors.md", rect_clic, corps, 0.0, 1.0, &porteur, &t.0, 2);
        assert_eq!(etat.refus_lien.as_ref().map(|(w, _)| w.as_str()), Some(W_HORS_PROJET));

        // HorsProjet (évasion au-delà de la racine) → même refus nommé.
        appliquer_clic_lien(&mut etat, "../../../etc/passwd", rect_clic, corps, 0.0, 1.0, &porteur, &t.0, 2);
        assert_eq!(etat.refus_lien.as_ref().map(|(w, _)| w.as_str()), Some(W_HORS_PROJET));

        // Externe / ancre → RIEN (jamais d'app externe lancée, jamais de geste factice).
        etat.refus_lien = None;
        appliquer_clic_lien(&mut etat, "https://exemple.fr", rect_clic, corps, 0.0, 1.0, &porteur, &t.0, 2);
        assert!(etat.refus_lien.is_none(), "externe : pas de refus, pas de geste");
        appliquer_clic_lien(&mut etat, "#section", rect_clic, corps, 0.0, 1.0, &porteur, &t.0, 2);
        assert!(etat.refus_lien.is_none(), "ancre : rien en P4");
    }
}
