//! E10-REQ-03 — palette Ctrl+K sur données réelles (epic-surfaces-p4) : la couche
//! `Couche::Palette` délègue sa peinture à ce module — fuzzy sur le snapshot watch courant
//! (skills = scan réel `.agents/skills/`, agents = roster scanné du disque), groupes AGENTS puis
//! SKILLS avec dédoublonnage, `Enter` OU clic sur une ligne copie `/{slug}` au presse-papiers +
//! pied « Copié … » puis fermeture ~1,1 s (tween 150 ms). Le placeholder D2 a disparu : aucune
//! ligne inventée (INV-2),
//! aucun catalogue recopié (INV-3), aucun envoi ni ouverture (la copie est une RÉFÉRENCE — le
//! moteur P4 n'a pas de parseur slash).
//!
//! Séparation assumée (discipline E03) : la sémantique (fuzzy, dédup, ordre, états nommés) vit
//! dans des fonctions PURES testées plus bas ; `peindre_palette` ne fait que peindre cet état
//! avec les idiomes validés (lignes 40 px du sélecteur E06, scrollbar overlay 8 px
//! `documents_view`, focus ring `rail::FOCUS_RING_W`).

use std::time::Instant;

use egui::{pos2, Color32, CornerRadius, Id, Rect, Sense, Stroke};

/// Géométrie dédiée du gabarit palette (plan : min(560,92vw) × min(480,72vh), clamp écran appliqué
/// par `rail::geom_couche`).
pub const PALETTE_W: f32 = 560.0;
pub const PALETTE_H: f32 = 480.0;

/// Délai avant fermeture après copie (contrat : « ~1,1 s ») puis tween de fermeture 150 ms
/// (fenêtre contractuelle 120–180 ms, idiome chat E06).
const FERMETRE_APRES_COPIE_S: f32 = 1.1;
const FERMETURE_TWEEN_S: f32 = 0.15;

// Wording FIGÉ (EXPERIENCE § palette, mot pour mot) — jamais reformulé.
pub const W_RIEN_CORRESPOND: &str =
    "Rien ne correspond — essaie un autre nom. Le catalogue vient du projet ouvert.";
pub const W_CATALOGUE_VIDE: &str = "Rien sur le disque — le catalogue vient du projet ouvert.";
pub const W_PLACEHOLDER_CHAMP: &str = "Rechercher skills, agents…";
pub const W_AIDE_PIED: &str = "Échap referme · clic hors panneau";
/// Caption explicative au-dessus du champ de recherche (une phrase, FIGÉE mot pour mot — demande
/// utilisateur 2026-12-24 : la palette ne sert QU'À copier la commande d'un agent ou d'un skill).
pub const W_CAPTION_PALETTE: &str =
    "Cherche un agent ou un skill, puis Entrée ou clic copie sa commande /nom à coller dans une conversation.";
/// Pied de confirmation après copie (mot pour mot ; `/{slug}` interpolé).
pub fn pied_copie(slug: &str) -> String {
    format!("Copié : /{slug} — colle-le dans une conversation")
}

/// Groupe d'une ligne — contractuel AGENTS puis SKILLS (micro-labels capitales).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Groupe {
    Agents,
    Skills,
}

/// Une ligne de résultat : agent (avatar hue + nom graisse + rôle) ou skill (nom + description
/// tronquée à une ligne). `slug` = commande canonique sans le `/` (agent → `code`, skill → nom).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LignePalette {
    pub groupe: Groupe,
    pub slug: String,
    pub titre: String,
    /// Rôle (agent) ou description (skill) — déjà tronquée à l'affichage par la peinture.
    pub sous_titre: String,
    /// Hue avatar FNV-1a du `code` (agent uniquement — couleur-data, même graine que le chat).
    pub hue: u16,
}

/// Commande canonique copiée par `Enter` OU clic sur une ligne : `/{slug}` (agent → son code,
/// skill autonome → son nom).
pub fn slug_commande(ligne: &LignePalette) -> String {
    format!("/{}", ligne.slug)
}

/// Validation d'une ligne — UNE SEULE implémentation pour `Enter` ET pour le clic : copie la
/// commande canonique [`slug_commande`] (`/{slug}`) au presse-papiers + arme la machine
/// copie→fermeture (contrat V4 : la copie est une RÉFÉRENCE, jamais un envoi ni une ouverture).
/// Le clic sur une ligne produit donc exactement la même action validée que `Enter` (remonté
/// 2026-12-24 : « les résultats ne sont pas cliquables » — un clic qui ne ferait que re-sélectionner
/// ce que le survol affiche déjà est invisible).
fn valider_ligne(ctx: &egui::Context, etat: &mut EtatPalette, ligne: &LignePalette) {
    ctx.copy_text(slug_commande(ligne));
    etat.copie = Some((ligne.slug.clone(), Instant::now()));
    ctx.request_repaint();
}

/// Prédicat PUR de requalification du shell (audit matrice step-03, ligne REQ-03 « Catalogue
/// réel + vN ») : la palette se requalifie si elle est OUVERTE et (vient d'ouvrir OU un vN du
/// watcher STRICTEMENT supérieur au dernier build). Le call site de `main.rs` reste le seul juge
/// (il compare SES versions) ; la décision vit ici pour être testée sans egui ni shell.
pub fn palette_requalifiee(ouverte: bool, ouverte_avant: bool, version_courante: u64, version_built: u64) -> bool {
    ouverte && (!ouverte_avant || version_courante > version_built)
}

/// Machine PURE copie → fermeture (audit matrice step-03, ligne REQ-03 « Enter ») : échantillonnée
/// par frame depuis des INSTANTS ÉCOULÉS en secondes (aucun `Instant`, aucun egui — testable).
/// `elapsed_copie` = secondes depuis la copie ; `elapsed_fermeture` = secondes depuis l'armement
/// du tween, `None` tant qu'il n'est pas armé. La peinture ne fait que traduire ces phases.
pub enum PhaseApresCopie {
    /// Copie affichée — pied « Copié … », fermeture pas encore échue (~1,1 s).
    Attente,
    /// Tween de fermeture en cours — progression brute ∈ [0,1) (l'easing CSS vit à la peinture).
    Tween(f32),
    /// Tween terminé — la couche doit être poppée.
    Pop,
}

/// Décision pure de la machine copie → fermeture : ~1,1 s d'affiche puis tween 150 ms puis pop.
pub fn phase_apres_copie(elapsed_copie: f32, elapsed_fermeture: Option<f32>) -> PhaseApresCopie {
    match elapsed_fermeture {
        None => {
            if elapsed_copie >= FERMETRE_APRES_COPIE_S {
                PhaseApresCopie::Tween(0.0)
            } else {
                PhaseApresCopie::Attente
            }
        }
        Some(e) => {
            let brut = (e / FERMETURE_TWEEN_S).clamp(0.0, 1.0);
            if brut >= 1.0 { PhaseApresCopie::Pop } else { PhaseApresCopie::Tween(brut) }
        }
    }
}

// --- Fuzzy (Design Notes du plan : tiers + variante tolérante transposition) ----------------------

/// Classe un match en tiers : 0 = préfixe, 1 = début de mot, 2 = subséquence ; `None` = pas de
/// match. Casse indifférente. Fonction pure — les tests gèlent les trois tiers.
pub fn fuzzy(query: &str, cible: &str) -> Option<u8> {
    matcher(query, cible).or_else(|| transposition_tolérante(query, cible))
}

/// Match direct sur la query telle quelle — les trois tiers, du plus fort au plus faible.
fn matcher(query: &str, cible: &str) -> Option<u8> {
    if query.is_empty() {
        return Some(0);
    }
    let q = query.to_lowercase();
    let c = cible.to_lowercase();
    // Tiers 0 — préfixe.
    if c.starts_with(&q) {
        return Some(0);
    }
    // Tiers 1 — début de mot : la query préfixe un mot de la cible (séparateur non-alphanumérique).
    for (i, ch) in c.char_indices() {
        let en_debut_de_mot = i == 0 || !c[..i].chars().next_back().is_some_and(|p| p.is_alphanumeric());
        if en_debut_de_mot && c[i..].starts_with(&q) && ch == q.chars().next().unwrap_or(ch) {
            return Some(1);
        }
    }
    // Tiers 2 — subséquence (chaîne ordonnée, caractère par caractère — aucun espace n'est sauté).
    let mut it = c.chars();
    if q.chars().all(|qc| it.by_ref().any(|cc| cc == qc)) {
        return Some(2);
    }
    None
}

/// Variante tolérante aux fautes de frappe : chaque transposition ADJACENTE de la query est
/// ré-évaluée aux MÊMES tiers (« brainstrom » → « brainstorm » = préfixe). La meilleure tier
/// trouvée gagne ; aucune query inventée n'est affichée (seul le match guide le tri).
fn transposition_tolérante(query: &str, cible: &str) -> Option<u8> {
    let chars: Vec<char> = query.chars().collect();
    if chars.len() < 2 {
        return None;
    }
    let mut meilleur: Option<u8> = None;
    for i in 0..chars.len() - 1 {
        let mut transpose: Vec<char> = chars.clone();
        transpose.swap(i, i + 1);
        let transposee: String = transpose.into_iter().collect();
        if let Some(t) = matcher(&transposee, cible) {
            meilleur = Some(meilleur.map_or(t, |m: u8| m.min(t)));
        }
    }
    meilleur
}

// --- Construction des lignes (dédup, groupes, ordre) ----------------------------------------------

/// Construit la liste affichée : dédoublonnage (un skill qui est le skill d'un agent ne vit QU'UNE
/// FOIS sous Agents, comparaison insensible à la casse), filtrage fuzzy, ordre = tier puis groupe
/// (Agents avant Skills) puis alphabétique. Query vide = catalogue complet (la palette ouvre aussi
/// comme navigateur). Pure — INV-3 : les sources viennent du disque, jamais d'un store recopié.
pub fn construire_lignes(
    skills: &[bmad_core::Skill],
    roster: &[bmad_core::Membre],
    query: &str,
) -> Vec<LignePalette> {
    let skills_agents: Vec<String> =
        roster.iter().map(|m| m.skill.to_lowercase()).collect();

    let mut candidates: Vec<(u8, LignePalette)> = Vec::new();

    for membre in roster {
        if let Some(tier) = mieux(query, &membre.name, &membre.code) {
            candidates.push((
                tier,
                LignePalette {
                    groupe: Groupe::Agents,
                    slug: membre.code.clone(),
                    titre: membre.name.clone(),
                    sous_titre: membre.title.clone(),
                    hue: bmad_core::hue_avatar(&membre.code),
                },
            ));
        }
    }

    for skill in skills {
        // Dédup : le skill d'un agent est porté par SA ligne agent (pas de doublon Sofia/Sofia).
        if skills_agents.iter().any(|s| *s == skill.name.to_lowercase()) {
            continue;
        }
        if let Some(tier) = fuzzy(query, &skill.name) {
            candidates.push((
                tier,
                LignePalette {
                    groupe: Groupe::Skills,
                    slug: skill.name.clone(),
                    titre: skill.name.clone(),
                    sous_titre: skill.description.clone(),
                    hue: 0,
                },
            ));
        }
    }

    candidates.sort_by(|a, b| {
        a.0.cmp(&b.0)
            .then_with(|| rank_groupe(a.1.groupe).cmp(&rank_groupe(b.1.groupe)))
            .then_with(|| a.1.titre.to_lowercase().cmp(&b.1.titre.to_lowercase()))
    });
    candidates.into_iter().map(|(_, l)| l).collect()
}

fn rank_groupe(g: Groupe) -> u8 {
    match g {
        Groupe::Agents => 0,
        Groupe::Skills => 1,
    }
}

/// Meilleur (plus petit) tier sur plusieurs cibles d'une même entrée (nom OU code pour un agent).
fn mieux(query: &str, a: &str, b: &str) -> Option<u8> {
    match (fuzzy(query, a), fuzzy(query, b)) {
        (Some(x), Some(y)) => Some(x.min(y)),
        (Some(x), None) => Some(x),
        (None, Some(y)) => Some(y),
        (None, None) => None,
    }
}

// --- État porté par l'app ---------------------------------------------------------------------------

/// Sources du build courant — snapshot watch + roster scannés DU DISQUE à chaque requalification
/// (INV-3) ; conservés en mémoire uniquement pour re-filtrer à chaque frappe sans rescan par frame.
#[derive(Default)]
struct Sources {
    skills: Vec<bmad_core::Skill>,
    roster: Vec<bmad_core::Membre>,
}

/// État de la palette — query, sélection, lignes qualifiées, version du build, scroll et copie.
#[derive(Default)]
pub struct EtatPalette {
    pub query: String,
    pub selection: usize,
    /// Sélection du frame PRÉCÉDENT (privé) — l'auto-scroll de `peindre_liste` ne se déclenche
    /// QUE sur un changement de sélection, jamais à chaque frame (sinon il ramenait le scroll
    /// vers la sélection et tuait le drag du thumb en pleine gestuelle, 2026-12-24).
    selection_avant: usize,
    pub lignes: Vec<LignePalette>,
    /// Version du snapshot watch au dernier build (requalification à chaque vN STRICTEMENT
    /// supérieur — contrat E10-REQ-03 ; le shell compare avant d'appeler [`EtatPalette::reconstruire`]).
    pub version_built: u64,
    /// Scan vide des DEUX sources (état « Rien sur le disque », jamais inventé).
    pub catalogue_vide: bool,
    /// RootErr du scan racine : cause portée honnêtement (« Catalogue indisponible — … »,
    /// idiome barre de statut) plutôt que « Rien sur le disque » qui prétendrait un scan vide.
    pub indisponible: Option<String>,
    pub scroll: f32,
    /// Copie en cours : `(slug, instant)` — le pied bascule en « Copié … » puis la fermeture
    /// s'arme à ~1,1 s (tween 150 ms puis pop de la pile).
    pub copie: Option<(String, Instant)>,
    /// Instant de début du tween de fermeture (armé à l'échéance des ~1,1 s après copie).
    pub fermeture: Option<Instant>,
    sources: Sources,
}

impl EtatPalette {
    /// Requalifie la liste depuis les sources DU DISQUE (snapshot watch + roster) — appelé à
    /// l'ouverture et à chaque vN strictement supérieur tant que la palette est ouverte.
    pub fn reconstruire(&mut self, skills: &[bmad_core::Skill], roster: &[bmad_core::Membre], version: u64) {
        self.sources.skills = skills.to_vec();
        self.sources.roster = roster.to_vec();
        self.indisponible = None;
        self.catalogue_vide = skills.is_empty() && roster.is_empty();
        self.lignes = construire_lignes(skills, roster, &self.query);
        self.version_built = version;
        self.borner_selection();
    }

    /// (Ré)ouverture de la palette (chemin Ctrl+K du shell) : efface toute copie/fermeture
    /// résiduelle d'une session précédente — sans ce reset, un Ctrl+K après copie→fermeture
    /// retomberait direct sur `PhaseApresCopie::Pop` (palette refermée instantanément) ou sur un
    /// vieux pied « Copié … » avec saisie+Enter désactivés. VOLONTAIREMENT hors de
    /// [`EtatPalette::reconstruire`] : celle-ci tourne aussi à chaque vN pendant la fenêtre copie.
    pub fn ouvrir(&mut self) {
        self.copie = None;
        self.fermeture = None;
    }

    /// RootErr racine : état nommé honnête (cause portée), JAMAIS « Rien sur le disque ».
    pub fn marquer_indisponible(&mut self, cause: String, version: u64) {
        self.sources = Sources::default();
        self.lignes = Vec::new();
        self.catalogue_vide = false;
        self.indisponible = Some(cause);
        self.version_built = version;
    }

    /// Frappe capturée (anneau `ChampPalette`) — re-filtre depuis les sources en mémoire, la
    /// sélection revient en tête.
    pub fn saisir(&mut self, texte: &str) {
        self.query.push_str(texte);
        self.refiltrer();
    }

    /// Backspace — retire le dernier caractère (coupe au frontière caractère).
    pub fn effacer_dernier(&mut self) {
        self.query.pop();
        self.refiltrer();
    }

    fn refiltrer(&mut self) {
        self.lignes = construire_lignes(&self.sources.skills, &self.sources.roster, &self.query);
        self.selection = 0;
        self.scroll = 0.0;
    }

    pub fn monter(&mut self) {
        self.selection = self.selection.saturating_sub(1);
    }

    pub fn descendre(&mut self) {
        if !self.lignes.is_empty() {
            self.selection = (self.selection + 1).min(self.lignes.len() - 1);
        }
    }

    /// Bornage PAR FRAME de la sélection au nombre de lignes (le scroll la garde visible).
    pub fn borner_selection(&mut self) {
        if let Some(dernier) = self.lignes.len().checked_sub(1) {
            self.selection = self.selection.min(dernier);
        } else {
            self.selection = 0;
        }
    }

    /// La ligne `i` est-elle la sélection ? (helper de peinture / tests)
    pub fn selectionnee(&self, i: usize) -> bool {
        i == self.selection
    }
}

// --- Peinture --------------------------------------------------------------------------------------

const LIGNE_H: f32 = 40.0; // idiome sélecteur E06 (contrat : lignes 40 px).
const LIGNE_GAP: f32 = 4.0;
const GROUPE_H: f32 = 24.0; // micro-label AGENTS / SKILLS.

fn accent_soft() -> Color32 {
    let a = super::ACCENT;
    Color32::from_rgba_unmultiplied(a.r(), a.g(), a.b(), (0.13 * 255.0) as u8)
}

fn teinte(c: Color32, alpha: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (alpha * c.a() as f32).round() as u8)
}

/// Tronque à `max` caractères avec « … » — description de skill sur une ligne (idiome catalogue).
fn tronquer(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        return s.to_owned();
    }
    let mut out: String = s.chars().take(max.saturating_sub(1)).collect();
    out.push('…');
    out
}

/// Position verticale relative (dans la liste non scrollée) de chaque ligne — les micro-labels
/// de groupe sont comptés. Pure : la peinture ET l'auto-scroll la partagent.
fn positions_lignes(lignes: &[LignePalette]) -> Vec<f32> {
    let mut positions = Vec::with_capacity(lignes.len());
    let mut y = 0.0;
    let mut groupe_courant: Option<Groupe> = None;
    for ligne in lignes {
        if groupe_courant != Some(ligne.groupe) {
            y += GROUPE_H;
            groupe_courant = Some(ligne.groupe);
        }
        positions.push(y);
        y += LIGNE_H + LIGNE_GAP;
    }
    positions
}

/// Hauteur totale du contenu de liste (positions incluses).
fn hauteur_contenu(lignes: &[LignePalette]) -> f32 {
    if lignes.is_empty() {
        return 0.0;
    }
    let groupes = 1 + lignes.windows(2).filter(|w| w[0].groupe != w[1].groupe).count();
    // Dernière position + LIGNE_H + labels de groupes — PAS de gap après la dernière ligne
    // (`positions_lignes` ne l'émet jamais ; le compter mesurerait l'overflow 4 px de trop).
    lignes.len() as f32 * LIGNE_H + (lignes.len() - 1) as f32 * LIGNE_GAP + groupes as f32 * GROUPE_H
}

/// Peint la couche palette dans `rect` (géométré par `rail::geom_couche`). `actif` = couche du
/// dessus (seule elle est interactive) ; `nav` porte le pop de la fermeture après copie ;
/// `profondeur` discrimine les ids d'interaction (pile).
pub fn peindre_palette(
    ui: &egui::Ui,
    rect: Rect,
    etat: &mut EtatPalette,
    actif: bool,
    nav: &mut super::rail::NavState,
    profondeur: usize,
) {
    let p = ui.pixels_per_point();
    let maintenant = Instant::now();

    // --- Machine de fermeture après copie : ~1,1 s d'affiche puis tween 150 ms puis pop --------
    // La DÉCISION est pure (`phase_apres_copie`, testée sans egui) ; la peinture ne fait que
    // traduire les phases : armer le tween au passage de l'échéance, fondu via l'easing CSS, pop.
    // BORNÉE SUR `actif` : une palette enterrée sous une couche ouverte au clavier ne doit jamais
    // avancer sa machine — l'échéance tomberait sinon sur `pop_couche()` qui pop la couche DU
    // DESSUS (la mauvaise).
    let mut alpha = 1.0;
    if actif {
        if let Some((_, t_copie)) = etat.copie {
            let elapsed = maintenant.duration_since(t_copie).as_secs_f32();
            let elapsed_fermeture = etat.fermeture.map(|f| maintenant.duration_since(f).as_secs_f32());
            match phase_apres_copie(elapsed, elapsed_fermeture) {
                PhaseApresCopie::Attente => {}
                PhaseApresCopie::Tween(brut) => {
                    if etat.fermeture.is_none() {
                        etat.fermeture = Some(maintenant); // armé au premier frame passés les ~1,1 s.
                    }
                    alpha = 1.0 - super::css_bezier(brut, 0.0, 0.0, 0.2, 1.0);
                }
                PhaseApresCopie::Pop => {
                    // E14-REQ-04 — pop SANS signature : la machine vient de finir SON propre
                    // tween de fade 150 ms (mouvement hors signature conservé) ; un reverse
                    // 200 ms par-dessus ferait réapparaître une couche déjà éteinte.
                    nav.pop_couche_sans_signature();
                    // Le backdrop de CETTE frame est déjà peint SANS la palette (pile clonée avant
                    // le pop) : demander un repaint sinon l'UI peut rester sur une frame éteinte
                    // périmée jusqu'à un événement tiers.
                    ui.ctx().request_repaint();
                    return;
                }
            }
            ui.ctx().request_repaint(); // copie/tween : redessiner chaque frame (jamais de timer caché).
        }
    }

    // --- Carte : radius rounded.lg 14 (idiome couches E03 — jamais le 20 du face-pop) ----------
    let r = CornerRadius::same((14.0 * p).round() as u8);
    ui.painter().rect_filled(rect, r, teinte(super::PANEL, alpha));
    ui.painter().rect_stroke(rect, r, Stroke::new(p, teinte(super::LINE, alpha)), egui::StrokeKind::Middle);

    let pad = 20.0 * p;
    // Caption explicative au-dessus du champ (une phrase, FIGÉE — demande utilisateur 2026-12-24).
    // Micro-typo FAINT (idiome micro-labels), CLIPPÉE au padding : sur écran étroit la carte
    // rétrécit et la phrase est tronquée comme la query du champ.
    let g_caption = galley(ui, W_CAPTION_PALETTE, 9.5, teinte(super::FAINT, alpha));
    let mut peintre_caption = ui.painter().clone();
    peintre_caption.set_clip_rect(Rect::from_min_max(
        pos2(rect.left() + pad, rect.top() + pad),
        pos2(rect.right() - pad, rect.top() + pad + 14.0 * p),
    ));
    peintre_caption.galley(pos2(rect.left() + pad, rect.top() + pad), g_caption, teinte(super::FAINT, alpha));
    // Champ décalé sous la ligne de caption (18 = ligne 12 + gouttière 6) — `geom_test` mirror.
    let champ_rect = Rect::from_min_size(
        pos2(rect.left() + pad, rect.top() + pad + 18.0 * p),
        egui::vec2(rect.width() - 2.0 * pad, 38.0 * p),
    );
    ui.painter().rect_filled(champ_rect, CornerRadius::same((10.0 * p).round() as u8), teinte(super::BG_DARK, alpha));
    ui.painter().rect_stroke(
        champ_rect,
        CornerRadius::same((10.0 * p).round() as u8),
        Stroke::new(p, teinte(super::LINE, alpha)),
        egui::StrokeKind::Middle,
    );

    // Texte du champ : query réelle ou placeholder figé — jamais de contenu fantôme.
    if etat.query.is_empty() {
        let g = galley(ui, W_PLACEHOLDER_CHAMP, 12.0, teinte(super::FAINT, alpha));
        ui.painter().galley(
            pos2(champ_rect.left() + 14.0 * p, champ_rect.center().y - g.size().y * 0.5),
            g,
            teinte(super::FAINT, alpha),
        );
    } else {
        let g = galley(ui, &etat.query, 12.5, teinte(super::TEXT, alpha));
        // Peinture CLIPPÉE au champ : une query longue (paste) déborderait sinon du champ ET de
        // la carte (pas de wrap dans un champ d'une ligne).
        let mut peintre_champ = ui.painter().clone();
        peintre_champ.set_clip_rect(champ_rect);
        peintre_champ.galley(
            pos2(champ_rect.left() + 14.0 * p, champ_rect.center().y - g.size().y * 0.5),
            g,
            teinte(super::TEXT, alpha),
        );
    }
    // Focus ring clavier sur le champ quand l'anneau l'y a amené (E03-REQ-06 — inchangé).
    if nav.focus == Some(super::rail::Stop::ChampPalette) {
        ui.painter().rect_stroke(
            champ_rect.expand(super::rail::FOCUS_RING_W * p),
            CornerRadius::same(((10.0 + super::rail::FOCUS_RING_W) * p).round() as u8),
            Stroke::new(super::rail::FOCUS_RING_W * p, teinte(super::ACCENT, alpha)),
            egui::StrokeKind::Middle,
        );
    }

    // --- Saisie capturée (anneau ChampPalette uniquement, hors état « Copié ») ------------------
    let saisie_active = actif
        && nav.focus == Some(super::rail::Stop::ChampPalette)
        && etat.copie.is_none();
    if saisie_active {
        let events: Vec<egui::Event> = ui.input(|i| i.events.clone());
        for ev in events {
            match ev {
                egui::Event::Text(t) => etat.saisir(&t),
                egui::Event::Key { key: egui::Key::Backspace, pressed: true, .. } => etat.effacer_dernier(),
                _ => {}
            }
        }
    }

    let liste_haut = champ_rect.bottom() + 10.0 * p;
    let pied_haut = rect.bottom() - 26.0 * p;
    let corps_liste = Rect::from_min_max(pos2(rect.left(), liste_haut), pos2(rect.right(), pied_haut));

    // --- Clavier de liste (↑↓ borné PAR FRAME, Enter = copie) — seulement si couche au-dessus ---
    if actif && etat.copie.is_none() {
        if ui.input(|i| i.key_pressed(egui::Key::ArrowDown)) {
            etat.descendre();
            ui.ctx().request_repaint();
        }
        if ui.input(|i| i.key_pressed(egui::Key::ArrowUp)) {
            etat.monter();
            ui.ctx().request_repaint();
        }
        if ui.input(|i| i.key_pressed(egui::Key::Enter)) && !etat.lignes.is_empty() {
            if let Some(ligne) = etat.lignes.get(etat.selection) {
                let ligne = LignePalette::clone(ligne); // cloné : `valider_ligne` reprend `etat` en mut.
                valider_ligne(ui.ctx(), etat, &ligne);
            }
        }
    }

    // --- Corps : états nommés (jamais de résultat inventé — INV-2) ------------------------------
    if let Some(cause) = &etat.indisponible {
        let texte = format!("Catalogue indisponible — {cause}");
        let g = galley_wrap(ui, &texte, 12.0, teinte(super::MUTED, alpha), corps_liste.width() - 2.0 * pad);
        ui.painter().galley(
            pos2(corps_liste.center().x - g.size().x * 0.5, corps_liste.center().y - g.size().y * 0.5),
            g,
            teinte(super::MUTED, alpha),
        );
    } else if etat.lignes.is_empty() {
        let (texte, _) = if etat.catalogue_vide {
            (W_CATALOGUE_VIDE, 0)
        } else {
            (W_RIEN_CORRESPOND, 1)
        };
        let g = galley_wrap(ui, texte, 12.0, teinte(super::MUTED, alpha), corps_liste.width() - 2.0 * pad);
        ui.painter().galley(
            pos2(corps_liste.center().x - g.size().x * 0.5, corps_liste.center().y - g.size().y * 0.5),
            g,
            teinte(super::MUTED, alpha),
        );
    } else {
        peindre_liste(ui, corps_liste, etat, actif, p, alpha, profondeur);
    }

    // --- Pied : « Copié … » (FAINT) remplace l'aide ; l'aide survit hors de l'état copie --------
    if let Some((slug, _)) = &etat.copie {
        let g = galley(ui, &pied_copie(slug), 10.5, teinte(super::FAINT, alpha));
        ui.painter().galley(
            pos2(rect.center().x - g.size().x * 0.5, pied_haut + 4.0 * p),
            g,
            teinte(super::FAINT, alpha),
        );
    } else {
        let g = galley(ui, W_AIDE_PIED, 10.5, teinte(super::FAINT, alpha));
        ui.painter().galley(
            pos2(rect.right() - pad - g.size().x, pied_haut + 4.0 * p),
            g,
            teinte(super::FAINT, alpha),
        );
    }
}

/// Liste scrollable : micro-labels AGENTS / SKILLS, lignes 40 px (agent = avatar hue + nom
/// graisse + rôle ; skill = nom + description tronquée), sélection accent-soft + survol =
/// sélection, clic = la MÊME validation que `Enter` (contrat V4), scrollbar overlay 8 px.
fn peindre_liste(
    ui: &egui::Ui,
    corps: Rect,
    etat: &mut EtatPalette,
    actif: bool,
    p: f32,
    alpha: f32,
    profondeur: usize,
) {
    let positions = positions_lignes(&etat.lignes);
    let hauteur = hauteur_contenu(&etat.lignes);
    let overflow = (hauteur - corps.height()).max(0.0);
    etat.scroll = etat.scroll.clamp(0.0, overflow);
    etat.borner_selection();

    // Auto-scroll : la sélection reste visible (↑↓ ne peut pas lancer une ligne hors écran).
    // Déclenché au CHANGEMENT de sélection uniquement, et jamais tant qu'un bouton est enfoncé :
    // un auto-scroll à chaque frame ramenait le scroll vers la sélection et tuait le drag du
    // thumb en pleine gestuelle (« il faut relâcher la souris et re-cliquer pour reprendre la
    // main », 2026-12-24). `selection_avant` continue de suivre la sélection pendant le geste
    // (sans snap) pour qu'aucun snap tardif ne se déclenche après le relâchement.
    if etat.selection != etat.selection_avant {
        if !ui.input(|i| i.pointer.any_down()) {
            if let Some(&y) = positions.get(etat.selection) {
                let haut_vis = etat.scroll;
                let bas_vis = haut_vis + corps.height();
                if y < haut_vis {
                    etat.scroll = y;
                } else if y + LIGNE_H > bas_vis {
                    etat.scroll = (y + LIGNE_H - corps.height()).max(0.0);
                }
            }
        }
        etat.selection_avant = etat.selection;
    }

    let mut peintre = ui.painter().clone();
    peintre.set_clip_rect(corps);

    let x_ligne = corps.left() + 12.0 * p;
    let largeur_ligne = corps.width() - 24.0 * p - super::SB_SLOT * p;
    let mut groupe_courant: Option<Groupe> = None;
    // Ligne cliquée, validée APRÈS la boucle : l'itérateur retient un emprunt de `etat.lignes`,
    // incompatible avec `&mut EtatPalette` dans la boucle (la ligne est clonée à la capture).
    let mut clic: Option<LignePalette> = None;
    for (i, ligne) in etat.lignes.iter().enumerate() {
        let y_rel = positions[i];
        // Micro-label de groupe (capitales, FAINT — idiom micro DESIGN.md).
        if groupe_courant != Some(ligne.groupe) {
            // Micro-label AU-DESSUS de la première ligne du groupe (la position `y_rel` inclut
            // déjà la hauteur du label : le dessin remonte de GROUPE_H).
            let label = match ligne.groupe {
                Groupe::Agents => "AGENTS",
                Groupe::Skills => "SKILLS",
            };
            let g = galley(ui, label, 9.5, teinte(super::FAINT, alpha));
            peintre.galley(pos2(x_ligne + 8.0 * p, corps.top() + y_rel - GROUPE_H + 4.0 * p - etat.scroll), g, teinte(super::FAINT, alpha));
            groupe_courant = Some(ligne.groupe);
        }
        let rect = Rect::from_min_size(
            pos2(x_ligne, corps.top() + y_rel - etat.scroll),
            egui::vec2(largeur_ligne, LIGNE_H * p),
        );
        if rect.max.y < corps.top() || rect.min.y > corps.bottom() {
            continue; // hors vue : peinture économe, le scroll porte le reste.
        }

        // UNE SEULE réponse d'interaction par ligne (hover + clic) — deux `interact` sur le même
        // `Id` doublobaient l'allocation de hit-test pour un rien.
        let resp = ui.interact(rect, Id::new(("palette_ligne", profondeur, i)), Sense::click());
        let survol = actif && resp.hovered();
        let selectionnee = survol || etat.selectionnee(i);
        if survol {
            etat.selection = i;
        }
        if actif && resp.clicked() {
            etat.selection = i;
            // Clic = MÊME validation que `Enter` (contrat V4) — gated comme le clavier pendant
            // la fenêtre « Copié … ».
            if etat.copie.is_none() {
                clic = Some(LignePalette::clone(ligne));
            }
        }
        if selectionnee {
            peintre.rect_filled(rect, CornerRadius::same((8.0 * p).round() as u8), teinte(accent_soft(), alpha));
            if etat.selectionnee(i) {
                peintre.rect_stroke(
                    rect,
                    CornerRadius::same((8.0 * p).round() as u8),
                    Stroke::new(p, teinte(super::ACCENT.gamma_multiply(0.5), alpha)),
                    egui::StrokeKind::Inside,
                );
            }
        }

        match ligne.groupe {
            Groupe::Agents => {
                // Avatar hue (même FNV-1a que le chat) + initiale, nom en graisse (double tracé),
                // rôle en caption — idiome sélecteur E06 repris tel quel.
                let centre = pos2(rect.left() + 20.0 * p, rect.center().y);
                peintre.circle_filled(centre, 13.0 * p, teinte(super::chat::couleur_avatar(ligne.hue), alpha));
                let initiale = ligne.titre.chars().next().unwrap_or('?').to_uppercase().collect::<String>();
                let g_init = galley(ui, &initiale, 12.0, teinte(super::BG_DARK, alpha));
                peintre.galley(
                    pos2(centre.x - g_init.size().x * 0.5, centre.y - g_init.size().y * 0.5),
                    g_init,
                    teinte(super::BG_DARK, alpha),
                );
                let x_nom = centre.x + 24.0 * p;
                let g_nom = galley(ui, &ligne.titre, 13.0, teinte(super::TEXT, alpha));
                peintre.galley(pos2(x_nom, rect.center().y - g_nom.size().y - 1.0 * p), g_nom.clone(), teinte(super::TEXT, alpha));
                peintre.galley(pos2(x_nom + 0.5 * p, rect.center().y - g_nom.size().y - 1.0 * p), g_nom, teinte(super::TEXT, alpha));
                if !ligne.sous_titre.is_empty() {
                    let g_role = galley(ui, &tronquer(&ligne.sous_titre, 60), 10.5, teinte(super::MUTED, alpha));
                    peintre.galley(pos2(x_nom, rect.center().y + 2.0 * p), g_role, teinte(super::MUTED, alpha));
                }
            }
            Groupe::Skills => {
                let x_nom = rect.left() + 12.0 * p;
                let g_nom = galley(ui, &ligne.titre, 13.0, teinte(super::TEXT, alpha));
                peintre.galley(pos2(x_nom, rect.center().y - g_nom.size().y - 1.0 * p), g_nom.clone(), teinte(super::TEXT, alpha));
                peintre.galley(pos2(x_nom + 0.5 * p, rect.center().y - g_nom.size().y - 1.0 * p), g_nom, teinte(super::TEXT, alpha));
                if !ligne.sous_titre.is_empty() {
                    let g_desc = galley(ui, &tronquer(&ligne.sous_titre, 80), 10.5, teinte(super::MUTED, alpha));
                    peintre.galley(pos2(x_nom, rect.center().y + 2.0 * p), g_desc, teinte(super::MUTED, alpha));
                }
            }
        }
    }
    if let Some(ligne) = clic {
        valider_ligne(ui.ctx(), etat, &ligne);
    }

    // Scrollbar overlay 8 px (idiome `documents_view` — thumb drag + géométrie pure testée).
    if overflow > 0.0 {
        let (y_rel, thumb_len) = super::documents_view::geometrie_thumb(corps.height(), hauteur, etat.scroll, p);
        let y_thumb = corps.top() + y_rel;
        let travel = (corps.height() - thumb_len).max(1.0);
        let thumb_rect = Rect::from_min_max(
            pos2(corps.right() - super::SB_SLOT * p, y_thumb),
            pos2(corps.right(), (y_thumb + thumb_len).min(corps.bottom())),
        );
        if actif {
            let resp = ui.interact(thumb_rect, Id::new(("palette_thumb", profondeur)), Sense::drag());
            if resp.dragged() {
                etat.scroll = (etat.scroll + resp.drag_delta().y * (overflow / travel)).clamp(0.0, overflow);
            }
        }
        super::documents_view::peindre_thumb(
            &mut ui.painter().clone(),
            pos2(corps.right() - super::SB_SLOT * p * 0.5, y_thumb + thumb_len * 0.5),
            thumb_len,
            4.0 * p,
        );
    }
}

fn galley(ui: &egui::Ui, texte: &str, taille: f32, couleur: Color32) -> std::sync::Arc<egui::Galley> {
    ui.ctx().fonts(|f| f.layout_no_wrap(texte.to_owned(), egui::FontId::new(taille, egui::FontFamily::Proportional), couleur))
}

fn galley_wrap(ui: &egui::Ui, texte: &str, taille: f32, couleur: Color32, largeur: f32) -> std::sync::Arc<egui::Galley> {
    let job = egui::text::LayoutJob::simple(texte.to_owned(), egui::FontId::new(taille, egui::FontFamily::Proportional), couleur, largeur);
    ui.ctx().fonts(|f| f.layout_job(job))
}

// --- Tests : sémantique PURE du plan -----------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn skill(name: &str, description: &str) -> bmad_core::Skill {
        bmad_core::Skill { name: name.to_owned(), description: description.to_owned() }
    }

    fn membre(code: &str, name: &str, title: &str, skill_slug: &str) -> bmad_core::Membre {
        bmad_core::Membre {
            code: code.to_owned(),
            name: name.to_owned(),
            title: title.to_owned(),
            skill: skill_slug.to_owned(),
            module: "mod-test".into(),
            module_installe: true,
        }
    }

    /// Tiers gelés : préfixe (0) < début de mot (1) < subséquence (2), casse indifférente.
    #[test]
    fn fuzzy_tiers_et_casse() {
        assert_eq!(fuzzy("bmad", "bmad-build"), Some(0), "préfixe");
        assert_eq!(fuzzy("BMAD", "bmad-build"), Some(0), "casse indifférente");
        assert_eq!(fuzzy("build", "bmad-build"), Some(1), "début de mot après le séparateur");
        assert_eq!(fuzzy("BUILD", "bmad-build"), Some(1), "casse indifférente au tiers 1 aussi");
        assert_eq!(fuzzy("review", "la revue review code"), Some(1), "début de mot");
        assert_eq!(fuzzy("bld", "bmad-build"), Some(2), "subséquence ordonnée");
        assert_eq!(fuzzy("zzz", "bmad-build"), None, "pas de match");
        assert_eq!(fuzzy("", "bmad-build"), Some(0), "query vide = catalogue complet");
    }

    /// Exemple GELÉ du DESIGN.md : « brainstrom » → brainstorming (transposition adjacente).
    #[test]
    fn fuzzy_faute_de_frappe_gelée() {
        assert_eq!(fuzzy("brainstrom", "brainstorming"), Some(0), "« brainstrom » → brainstorming = préfixe via transposition");
    }

    /// Dédup : un skill qui est le skill d'un agent ne vit QU'UNE FOIS, sous Agents.
    #[test]
    fn dedup_skill_porte_par_agent() {
        let skills = [skill("bmad-agent-po", "Sofia"), skill("bmad-build", "Amelia")];
        let roster = [membre("bmad-agent-po", "Sofia", "PM", "bmad-agent-po")];
        let lignes = construire_lignes(&skills, &roster, "");
        assert_eq!(lignes.len(), 2, "Sofia (agent) + bmad-build (skill autonome)");
        let sofia = lignes.iter().filter(|l| l.titre == "Sofia").count();
        assert_eq!(sofia, 1, "pas de doublon Sofia/Sofia");
        assert_eq!(lignes[0].groupe, Groupe::Agents, "Agents d'abord");
        assert_eq!(lignes[1].groupe, Groupe::Skills);
        // Dédup insensible à la casse.
        let roster_casse = [membre("bmad-agent-po", "Sofia", "PM", "BMD-AGENT-PO".to_lowercase().as_str())];
        let skills_casse = [skill("bmd-agent-po", "Sofia")];
        let lignes2 = construire_lignes(&skills_casse, &roster_casse, "");
        assert_eq!(lignes2.len(), 1, "dédup par nom insensible à la casse");
    }

    /// Ordre : tier, puis Agents avant Skills à égalité, puis alphabétique.
    #[test]
    fn ordre_tier_groupe_alpha() {
        let skills = [skill("zeta", "Z"), skill("alpha", "A")];
        let roster = [membre("ag1", "Alpha Agent", "", "s1")];
        let lignes = construire_lignes(&skills, &roster, ""); // query vide : tout, tier 0.
        assert_eq!(
            lignes.iter().map(|l| l.titre.as_str()).collect::<Vec<_>>(),
            vec!["Alpha Agent", "alpha", "zeta"],
            "Agents avant Skills à égalité de tier, puis alpha"
        );
        // Un match préfixe bat un début de mot, quel que soit le groupe.
        let roster2 = [membre("ag1", "zzz builder", "", "s1")];
        let skills2 = [skill("builder-x", "B")];
        let lignes2 = construire_lignes(&skills2, &roster2, "build");
        assert_eq!(lignes2[0].titre, "builder-x", "préfixe (skill) avant début de mot (agent)");
        assert_eq!(lignes2[1].titre, "zzz builder");
    }

    /// Sortie exacte d'`Enter` : agent → `/{code}`, skill autonome → `/{nom}`.
    #[test]
    fn slug_commande_canonique() {
        let skills = [skill("bmad-build", "Amelia")];
        let roster = [membre("bmad-agent-po", "Sofia", "PM", "bmad-agent-po")];
        let lignes = construire_lignes(&skills, &roster, "");
        assert_eq!(slug_commande(&lignes[0]), "/bmad-agent-po");
        assert_eq!(slug_commande(&lignes[1]), "/bmad-build");
    }

    /// Wording FIGÉ (demande utilisateur 2026-12-24) : la caption explicative au-dessus du champ,
    /// mot pour mot — la palette ne sert qu'à copier la commande, le texte doit le dire.
    #[test]
    fn caption_explicative_word_for_word() {
        assert_eq!(
            W_CAPTION_PALETTE,
            "Cherche un agent ou un skill, puis Entrée ou clic copie sa commande /nom à coller dans une conversation."
        );
    }

    /// Query sans match → liste vide (l'état nommé « Rien ne correspond » est choisi par la
    /// peinture — jamais une ligne inventée, INV-2).
    #[test]
    fn query_sans_match_vide() {
        let skills = [skill("bmad-build", "Amelia")];
        let roster = [membre("bmad-agent-po", "Sofia", "PM", "bmad-agent-po")];
        assert!(construire_lignes(&skills, &roster, "zzzqqq").is_empty());
    }

    /// Saisie/backspace re-filtrent depuis les sources en mémoire ; sélection bornée.
    #[test]
    fn etat_saisie_et_bornage() {
        let mut etat = EtatPalette::default();
        let skills = [skill("brainstorming", "B"), skill("bmad-build", "A")];
        let roster: Vec<bmad_core::Membre> = vec![];
        etat.reconstruire(&skills, &roster, 3);
        assert_eq!(etat.lignes.len(), 2);
        assert_eq!(etat.version_built, 3);
        etat.saisir("brainstrom");
        assert_eq!(etat.lignes.len(), 1, "faute de frappe tolérée");
        assert_eq!(etat.lignes[0].titre, "brainstorming");
        etat.effacer_dernier();
        assert_eq!(etat.query, "brainstro");
        while !etat.query.is_empty() {
            etat.effacer_dernier();
        }
        assert_eq!(etat.lignes.len(), 2, "query vide : catalogue complet");
        etat.saisir("zzz");
        assert!(etat.lignes.is_empty());
        etat.descendre();
        etat.borner_selection();
        assert_eq!(etat.selection, 0, "bornage PAR FRAME sur liste vide");
        // Scan vide des deux sources → état catalogue vide.
        let mut etat2 = EtatPalette::default();
        etat2.reconstruire(&[], &[], 1);
        assert!(etat2.catalogue_vide);
        // RootErr → état nommé honnête, jamais « rien sur le disque ».
        etat2.marquer_indisponible("SKILL.md sans frontmatter".to_owned(), 2);
        assert!(etat2.indisponible.is_some());
        assert!(!etat2.catalogue_vide);
    }

    /// Audit matrice step-03 — ligne REQ-03 « Catalogue réel + vN » : le prédicat de
    /// requalification du shell, ses QUATRE cas (fermée ; ouverte mais vN égal ; vN supérieur ;
    /// premier frame d'ouverture). Strictement supérieur : un vN ÉGAL ne requalifie jamais.
    #[test]
    fn predicat_requalification_quatre_cas() {
        // Fermée : jamais de requalification, même avec un vN supérieur en attente.
        assert!(!palette_requalifiee(false, false, 5, 3));
        assert!(!palette_requalifiee(false, true, 5, 3));
        // Ouverte, déjà ouverte au frame précédent, vN ÉGAL au dernier build : pas de requalif.
        assert!(!palette_requalifiee(true, true, 3, 3));
        // Ouverte, vN STRICTEMENT supérieur : requalifiée (un skill installé apparaît).
        assert!(palette_requalifiee(true, true, 4, 3));
        // Premier frame d'ouverture (venue d'ouvrir) : requalifiée même à version égale.
        assert!(palette_requalifiee(true, false, 3, 3));
    }

    /// Audit matrice step-03 — ligne REQ-03 « Enter » : le pied de confirmation FIGÉ, mot pour
    /// mot (table « States and microcopy » d'EXPERIENCE : « Copié : /{slug} — colle-le dans une
    /// conversation ») — aucun reformulable ne le remplace.
    #[test]
    fn pied_copie_word_for_word() {
        assert_eq!(
            pied_copie("bmad-agent-po"),
            "Copié : /bmad-agent-po — colle-le dans une conversation"
        );
        assert_eq!(
            pied_copie("bmad-build"),
            "Copié : /bmad-build — colle-le dans une conversation"
        );
    }

    /// Audit matrice step-03 — ligne REQ-03 « Query vide / sans résultat / catalogue vide » :
    /// les deux wordings d'état FIGÉS, assertés mot pour mot (jamais reformulés à la peinture).
    #[test]
    fn wordings_etats_figes() {
        assert_eq!(
            W_RIEN_CORRESPOND,
            "Rien ne correspond — essaie un autre nom. Le catalogue vient du projet ouvert."
        );
        assert_eq!(
            W_CATALOGUE_VIDE,
            "Rien sur le disque — le catalogue vient du projet ouvert."
        );
    }

    /// Audit matrice step-03 — ligne REQ-03 « Enter » : la machine copie → fermeture rendue PURE
    /// (`phase_apres_copie` sur des instants écoulés, sans egui) : ~1,1 s d'affiche puis tween
    /// 150 ms puis pop. Les bornes exactes sont gélées par le contrat (« ~1,1 s », tween
    /// 120–180 ms) — les tests verrouillent le timing CONTANT, pas l'easing (à la peinture).
    #[test]
    fn machine_copie_fermeture() {
        use PhaseApresCopie::*;
        // Pas encore d'échéance : la copie s'affiche (« Copié … » au pied).
        assert!(matches!(phase_apres_copie(0.0, None), Attente));
        assert!(matches!(phase_apres_copie(1.0, None), Attente));
        // Échéance atteinte (~1,1 s) : le tween s'arme, progression 0 au premier frame.
        assert!(matches!(phase_apres_copie(1.1, None), Tween(b) if b == 0.0));
        assert!(matches!(phase_apres_copie(2.5, None), Tween(b) if b == 0.0));
        // Tween en cours : progression brute bornée [0,1).
        assert!(matches!(phase_apres_copie(1.2, Some(0.075)), Tween(b) if (b - 0.5).abs() < 1e-6));
        assert!(matches!(phase_apres_copie(1.2, Some(0.149)), Tween(_)));
        // Tween terminé : pop de la couche (jamais au-delà de 1 — clamp).
        assert!(matches!(phase_apres_copie(1.2, Some(0.15)), Pop));
        assert!(matches!(phase_apres_copie(9.0, Some(30.0)), Pop));
    }

    /// Positions de liste : un micro-label par groupe, lignes 40 px + gap.
    #[test]
    fn positions_et_hauteur() {
        let skills = [skill("s1", "D"), skill("s2", "D")];
        let roster = [membre("a1", "Agent", "", "sa")];
        let lignes = construire_lignes(&skills, &roster, "");
        let positions = positions_lignes(&lignes);
        assert_eq!(positions.len(), lignes.len());
        // Premier groupe (Agents) : le micro-label précède sa première ligne (hauteur incluse).
        assert_eq!(positions[0], GROUPE_H);
        // Le skill suivant ouvre un second groupe.
        let y_apres = positions.iter().map(|y| *y).last().unwrap();
        assert!(y_apres > 0.0);
        // Invariant GELÉ de la correction d'overflow : hauteur = dernière position + LIGNE_H
        // (+ les labels de groupes déjà inclus dans les positions) — JAMAIS de gap final :
        // l'ancien gap comptait 4 px de trop et faisait mesurer un scrollbar fantôme.
        assert_eq!(hauteur_contenu(&lignes), y_apres + LIGNE_H);
        assert_eq!(hauteur_contenu(&[]), 0.0);
    }
}

/// Câblage egui de la palette EXERCÉ headless (audit matrice step-03) : un vrai `egui::Context`
/// piloté par `Context::run` avec un event `Enter` synthétique — même harnais que
/// `rail::tests_couches`. Couvre ce que les tests purs ne peuvent pas : `copy_text`, l'armement
/// `etat.copie`, le `pop_couche` de la machine, et le reset de ré-ouverture (`ouvrir`).
#[cfg(test)]
mod tests_peinture {
    use super::*;

    fn etat_figé() -> EtatPalette {
        let mut etat = EtatPalette::default();
        let skills = [bmad_core::Skill {
            name: "bmad-build".to_owned(),
            description: "Amelia".to_owned(),
        }];
        let roster = vec![bmad_core::Membre {
            code: "bmad-agent-po".to_owned(),
            name: "Sofia".to_owned(),
            title: "Product Owner".to_owned(),
            skill: "bmad-agent-po".to_owned(),
            module: "bmod-method".into(),
            module_installe: true,
        }];
        etat.reconstruire(&skills, &roster, 1);
        etat // lignes figées : Agents (Sofia, sélection 0) puis Skills (bmad-build).
    }

    fn enter() -> egui::Event {
        egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: Some(egui::Key::Enter),
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::default(),
        }
    }

    #[test]
    fn enter_copie_puis_machine_pop_puis_reouverture_vivante() {
        let ctx = egui::Context::default();
        let screen = Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(1280.0, 800.0));
        let carte = Rect::from_center_size(screen.center(), egui::vec2(560.0, 480.0));
        let mut nav = super::super::rail::NavState::default();
        nav.ouvrir_palette(); // focus ChampPalette + couche poussée.
        let mut etat = etat_figé();

        // `copy_text` egui 0.31 pousse un `OutputCommand::CopyText` dans le `PlatformOutput` de
        // la frame — capturé ICI (dans le pass) puisque l'intégration winit/eframe, seule
        // consommatrice, n'existe pas headless. Fonction libre (pas de closure) pour ne pas
        // emprunter `etat`/`nav` au-delà des asserts intermédiaires.
        let mut copies: Vec<egui::OutputCommand> = Vec::new();
        fn peindre_frame(
            ctx: &egui::Context,
            screen: Rect,
            carte: Rect,
            etat: &mut EtatPalette,
            nav: &mut super::super::rail::NavState,
            events: Vec<egui::Event>,
            copies: &mut Vec<egui::OutputCommand>,
        ) {
            let _ = ctx.run(
                egui::RawInput { screen_rect: Some(screen), events, ..Default::default() },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        // Couche du DESSUS (pile d'une seule couche) → `actif` vrai.
                        peindre_palette(ui, carte, etat, true, nav, 0);
                    });
                    copies.extend(ctx.output(|o| o.commands.clone()));
                },
            );
        }

        // 1) Enter sur la palette ouverte : la commande canonique part au presse-papiers et la
        //    copie s'arme — la couche reste ouverte pendant la fenêtre ~1,1 s.
        peindre_frame(&ctx, screen, carte, &mut etat, &mut nav, vec![enter()], &mut copies);
        assert!(
            copies.iter().any(|c| matches!(c, egui::OutputCommand::CopyText(t) if t == "/bmad-agent-po")),
            "Enter copie la commande canonique (agent → son code) : {copies:?}"
        );
        assert!(etat.copie.is_some(), "la copie s'arme (pied « Copié … »)");
        assert_eq!(nav.couches, vec![super::super::rail::Couche::Palette], "pas de pop premature");

        // 2) Échéance ~1,1 s dépassée : le frame suivant ARME le tween (pas encore de pop).
        if let Some((slug, t)) = etat.copie {
            etat.copie = Some((slug, t - std::time::Duration::from_secs(5)));
        }
        peindre_frame(&ctx, screen, carte, &mut etat, &mut nav, vec![], &mut copies);
        assert!(etat.fermeture.is_some(), "l'échéance arme le tween de fermeture");
        assert_eq!(nav.couches.len(), 1, "le tween tourne : pas encore de pop");

        // 3) Tween dépassé (150 ms) : la couche est poppée — la machine vit bout-en-bout.
        if let Some(t) = etat.fermeture {
            etat.fermeture = Some(t - std::time::Duration::from_secs(5));
        }
        peindre_frame(&ctx, screen, carte, &mut etat, &mut nav, vec![], &mut copies);
        assert!(nav.couches.is_empty(), "tween terminé → pop_couche (machine complète)");

        // 4) Ré-ouverture (reset G1 — chemin Ctrl+K du shell) : copie/fermeture vidées et la
        //    palette est VIVANTE — un Enter copie de nouveau au lieu d'un pop immédiat.
        nav.ouvrir_palette();
        etat.ouvrir();
        assert!(etat.copie.is_none() && etat.fermeture.is_none(), "reset de ré-ouverture");
        peindre_frame(&ctx, screen, carte, &mut etat, &mut nav, vec![enter()], &mut copies);
        assert!(etat.copie.is_some(), "palette ré-ouverte : vivante (copie ré-armable)");
        assert_eq!(nav.couches.len(), 1, "la palette ré-ouverte ne se pop pas instantanément");
    }

    /// Géométrie du champ et du corps de liste — même calcul que `peindre_palette` (p = 1 en
    /// test headless) : sert à viser le thumb et les lignes sans dupliquer la peinture. La ligne
    /// de caption explicative (18 = ligne 12 + gouttière 6) fait partie du décalage du champ.
    fn geom_test(carte: Rect) -> (Rect, Rect) {
        let pad = 20.0;
        let champ = Rect::from_min_size(
            pos2(carte.left() + pad, carte.top() + pad + 18.0),
            egui::vec2(carte.width() - 2.0 * pad, 38.0),
        );
        let liste_haut = champ.bottom() + 10.0;
        let pied_haut = carte.bottom() - 26.0;
        let corps = Rect::from_min_max(pos2(carte.left(), liste_haut), pos2(carte.right(), pied_haut));
        (champ, corps)
    }

    /// Un frame headless complet (contexte réel + commandes de sortie capturées).
    fn peindre_une_frame(
        ctx: &egui::Context,
        screen: Rect,
        carte: Rect,
        etat: &mut EtatPalette,
        nav: &mut super::super::rail::NavState,
        events: Vec<egui::Event>,
        copies: &mut Vec<egui::OutputCommand>,
    ) {
        let _ = ctx.run(
            egui::RawInput { screen_rect: Some(screen), events, ..Default::default() },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    peindre_palette(ui, carte, etat, true, nav, 0);
                });
                copies.extend(ctx.output(|o| o.commands.clone()));
            },
        );
    }

    /// BUG-1 (reproduction gelée) : UN SEUL geste de drag sur le thumb doit emmener le scroll
    /// jusqu'en bas sans relâcher ni re-grabber. L'auto-scroll par frame vers la sélection
    /// ramenait le scroll à chaque frame et tuait le contrôle en pleine gestuelle (remonté par
    /// Gilles le 2026-12-24 : « il faut relâcher la souris et re-cliquer pour reprendre la main »).
    #[test]
    fn drag_thumb_un_geste_descend_tout_en_bas() {
        let ctx = egui::Context::default();
        let screen = Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(1280.0, 800.0));
        let carte = Rect::from_center_size(screen.center(), egui::vec2(560.0, 480.0));
        let mut nav = super::super::rail::NavState::default();
        nav.ouvrir_palette();
        let skills: Vec<bmad_core::Skill> = (0..30)
            .map(|i| bmad_core::Skill { name: format!("skill-{i:02}"), description: "D".to_owned() })
            .collect();
        let mut etat = EtatPalette::default();
        etat.reconstruire(&skills, &[], 1);
        let (_, corps) = geom_test(carte);
        let hauteur = hauteur_contenu(&etat.lignes);
        let overflow = (hauteur - corps.height()).max(0.0);
        assert!(overflow > 0.0, "liste overflowante pour le test");

        // Thumb à scroll 0 : haut du corps, slot droit de 8 px.
        let (y_rel, thumb_len) =
            super::super::documents_view::geometrie_thumb(corps.height(), hauteur, etat.scroll, 1.0);
        let x_thumb = corps.right() - 4.0;
        let press = pos2(x_thumb, corps.top() + y_rel + thumb_len * 0.5);
        let bouton = |pos: egui::Pos2, pressed: bool| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::default(),
        };

        let mut copies: Vec<egui::OutputCommand> = Vec::new();
        peindre_une_frame(&ctx, screen, carte, &mut etat, &mut nav, vec![], &mut copies);
        // GESTE UNIQUE : press sur le thumb, puis déplacements continus SANS relâcher.
        peindre_une_frame(&ctx, screen, carte, &mut etat, &mut nav, vec![bouton(press, true)], &mut copies);
        let mut y = press.y;
        // Matrice BUG-1 : « scroll suit le geste frame par frame … le thumb peint reste sous le
        // pointeur » — relevés à CHAQUE mouvement : avant correctif l'auto-scroll par frame
        // ramenait le scroll et le thumb quittait le pointeur en pleine gestuelle.
        let mut scrolls: Vec<f32> = Vec::new();
        let mut pointeurs: Vec<f32> = Vec::new();
        for _ in 0..40 {
            y += 18.0;
            peindre_une_frame(&ctx, screen, carte, &mut etat, &mut nav, vec![egui::Event::PointerMoved(pos2(press.x, y))], &mut copies);
            scrolls.push(etat.scroll);
            pointeurs.push(y);
        }
        peindre_une_frame(&ctx, screen, carte, &mut etat, &mut nav, vec![bouton(pos2(press.x, y), false)], &mut copies);
        assert!(
            etat.scroll >= overflow - 1.0,
            "un seul geste emmène le scroll en bas : {} / {overflow}",
            etat.scroll
        );
        // Le scroll ne régresse jamais pendant le geste (l'auto-scroll par frame faisait sauter
        // le scroll à chaque frame avant correctif).
        for fenetre in scrolls.windows(2) {
            assert!(fenetre[1] >= fenetre[0], "le scroll ne régresse pas en pleine gestuelle : {scrolls:?}");
        }
        // « Le thumb peint reste sous le pointeur » : hors borne, le centre du thumb suit le
        // pointeur 1:1 (y_rel = scroll × travel/overflow ; le drag applique dy × overflow/travel)
        // — marge 2 px ; borné, le thumb s'arrête au plancher pendant que le pointeur continue.
        let bord = scrolls.iter().position(|&s| s >= overflow - 1.0).unwrap_or(scrolls.len());
        assert!(bord < scrolls.len(), "le geste atteint la borne basse : {scrolls:?}");
        for i in 0..bord {
            let (y_rel, thumb_len) =
                super::super::documents_view::geometrie_thumb(corps.height(), hauteur, scrolls[i], 1.0);
            let centre_thumb = corps.top() + y_rel + thumb_len * 0.5;
            assert!(
                (centre_thumb - pointeurs[i]).abs() <= 2.0,
                "thumb sous le pointeur en pleine gestuelle : frame {i} — thumb {centre_thumb:.1} vs pointeur {:.1}",
                pointeurs[i]
            );
        }
    }

    /// BUG-2 (reproduction gelée) : un clic press+release sur une ligne produit la MÊME validation
    /// que `Enter` (copie `/{slug}` + armement) — un clic qui ne fait que re-sélectionner ce que
    /// le survol affiche déjà était invisible (« les résultats ne sont pas cliquables »).
    #[test]
    fn clic_ligne_valide_comme_enter() {
        let ctx = egui::Context::default();
        let screen = Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(1280.0, 800.0));
        let carte = Rect::from_center_size(screen.center(), egui::vec2(560.0, 480.0));
        let mut nav = super::super::rail::NavState::default();
        nav.ouvrir_palette();
        let mut etat = etat_figé(); // Agents (Sofia, sélection 0) puis Skills (bmad-build).
        let (_, corps) = geom_test(carte);
        // Ligne 0 : y = corps.top() + GROUPE_H, hauteur LIGNE_H — centre visé.
        let centre_ligne = pos2(corps.left() + 100.0, corps.top() + GROUPE_H + LIGNE_H * 0.5);
        let bouton = |pos: egui::Pos2, pressed: bool| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::default(),
        };

        let mut copies: Vec<egui::OutputCommand> = Vec::new();
        peindre_une_frame(&ctx, screen, carte, &mut etat, &mut nav, vec![], &mut copies);
        peindre_une_frame(
            &ctx,
            screen,
            carte,
            &mut etat,
            &mut nav,
            vec![bouton(centre_ligne, true), bouton(centre_ligne, false)],
            &mut copies,
        );
        assert!(
            copies.iter().any(|c| matches!(c, egui::OutputCommand::CopyText(t) if t == "/bmad-agent-po")),
            "le clic valide comme Enter (copie de la commande canonique) : {copies:?}"
        );
        assert!(etat.copie.is_some(), "le clic arme la machine copie→fermeture");
    }

    /// Machine bornée sur `actif` : une palette ENTERRÉE (couche du dessus = une autre couche)
    /// avec une copie échue ne pop RIEN — l'échéance attend que la palette remonte au sommet.
    #[test]
    fn machine_enterrée_ne_pop_pas() {
        let ctx = egui::Context::default();
        let screen = Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(1280.0, 800.0));
        let carte = Rect::from_center_size(screen.center(), egui::vec2(560.0, 480.0));
        let mut nav = super::super::rail::NavState::default();
        nav.ouvrir_couche(super::super::rail::SKILLS); // dessous : placeholder.
        nav.ouvrir_palette(); // dessus : palette — puis on l'enterre.
        nav.couches.push(super::super::rail::Couche::Chat);
        let mut etat = etat_figé();
        etat.copie = Some(("bmad-agent-po".to_owned(), std::time::Instant::now() - std::time::Duration::from_secs(5)));

        let _ = ctx.run(
            egui::RawInput { screen_rect: Some(screen), events: vec![], ..Default::default() },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    // `actif = false` : la palette n'est PAS la couche du dessus.
                    peindre_palette(ui, carte, &mut etat, false, &mut nav, 0);
                });
            },
        );
        assert_eq!(
            nav.couches.last(),
            Some(&super::super::rail::Couche::Chat),
            "palette enterrée : l'échéance ne pop PAS la couche du dessus"
        );
        assert!(etat.fermeture.is_none(), "la machine n'avance pas tant qu'elle est enterrée");
    }
}
