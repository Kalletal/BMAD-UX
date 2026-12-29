//! E06-REQ-01/02/05 (epic chat streaming fenêtre, story « conversation live ») — le panneau chat
//! natif : sémantique pure testable dans ce module (idiome `reglages`/`rail`), peinture au comp
//! EXPERIENCE.md, zéro logique métier (le shell transmet des intentions au moteur `bmad-engine`).
//!
//! Contrat : géométrie 720×min(600,84vh) clamp 94vw (`Couche::Chat` côté rail) ; états K0–K4 —
//! salutation CANNED + cartes-suggestions (jamais générées, INV-1), trois points accent pulsés
//! (1.6 s) en attente du 1er token, bulle qui grossit au vrai flux + caret accent pulsant,
//! « ■ Arrêter »/« Arrêt en cours… », lignes FAINT/rouge typées, règle d'or : **le texte partiel
//! ne disparaît jamais**. Wordings EXPERIENCE réutilisés MOT POUR MOT (tableaux « États de la
//! conversation » + « Microcopy et voix ») — constantes de test ci-dessous.
//!
//! Tokens : chat-bubble-me (gradient deep→accent aplati, même arbitrage que le core du logo mark),
//! chat-bubble-ai = panel-2-dark + liseré line-dark, accent-soft pour la sélection/hover — aucun
//! nouveau token DESIGN.md. Hue avatar = couleur-data FNV-1a du `code` membre (memo Winston pt 3).

use bmad_engine::{CauseEchec, EngineEvent};
use egui::{pos2, Color32, CornerRadius, Id, Rect, Sense, Stroke};

// E10 — markdown rendu des bulles assistant (même vocabulaire de blocs que la preview) :
// parseur PUR + peinture egui partagée avec l'aperçu Documents.
use crate::{markdown, md_peinture};

/// Clé de la PREMIÈRE conversation nouvelle de chaque racine (E09 — sémantique CONTINUE E06
/// conservée) : un chat né de « ＋ Nouvelle conversation » porte cette clé une fois par racine,
/// les suivants dérivent `principale-2`, `principale-3`… (bug 14 v2 — clés uniques, jamais de
/// croisement de ledger) ; un seul handle dessous (né au premier envoi).
/// Ce n'est PLUS la « clé de panneau unique » (EXPERIENCE § Sessions honnêtes, P3) : une ligne
/// REPRISE adopte l'id de SON ledger comme clé (E09-REQ-11 — [`crate::rail::SessionVivante`]).
pub const SESSION_CLE: &str = "principale";

// --- Wordings FIGÉS du contrat EXPERIENCE.md — réutilisés mot pour mot, jamais modifiés ---------------

pub const W_RIEN_ENVOYE: &str = "rien n'est envoyé avant ton premier message";
/// REQ-09 (story « Rail nu, invitation chez soi ») : contrat NÉGATIF — la ligne d'honnêteté ne
/// nomme AUCUN panneau retiré ; vocabulaire déjà shippé (« suivie/relisible dans le ledger »).
pub const W_SESSION_EN_COURS: &str = "session en cours · suivie dans le ledger";
/// 3e temps de l'arc d'honnêteté (S2, contrat EXPERIENCE « Microcopy et voix ») : session
/// relue depuis le ledger, handle non ouverte (« Reprendre » → K4).
pub const W_SESSION_TERMINEE: &str = "session terminée · relisible depuis le ledger";
/// Ligne FAINT de K4 (contrat EXPERIENCE « États de la conversation », mot pour mot).
pub const W_SESSION_TERMINEE_FIL: &str = "Session terminée — le transcript est relu depuis le ledger à chaque ouverture.";
/// E11 S2 (V10 surface 3) — note FAINT par tour quand l'historique a été RÉSUMÉ (figée, mot pour
/// mot) : le fait nommé → ce que voit le modèle → où vit la vérité entière. Pas de compte
/// (anti-panique) : les tokens gagnés vivent au ledger.
pub const W_RESUME_NOTE: &str =
    "Historique résumé pour tenir dans le budget — le modèle voit un résumé ; tout reste au ledger.";
pub const W_INTERROMPU: &str = "Réponse interrompue à ta demande.";
pub const W_PREMIERE_TENTATIVE: &str = "première tentative interrompue";
/// AE-2 (décision Gilles option B, 2026-12-22) : note FAINT dédiée à la fermeture de l'app en
/// plein stream (`interrompu:"app_exit"` au ledger) — ajoute sans toucher aux wordings figés.
pub const W_FERMETURE: &str = "Réponse interrompue par la fermeture de l'app.";
pub const W_COUPPE: &str = "La connexion au serveur s'est coupée en pleine réponse — ce qui est arrivé reste affiché.";
pub const W_SERVEUR_ETEINT: &str = "LM Studio semble éteint — vérifie qu'il tourne, puis Réessayer";
pub const W_BLOC_VIDE: &str = "Aucun modèle n'est encore choisi. Ouvre Réglages → Serveur d'inférence, teste la connexion, puis choisis ton modèle.";
pub const W_OUVRIR_REGLAGES: &str = "Ouvrir les Réglages";
pub const W_BUDGET_IMAGES: &str = "Ces images dépassent le budget de contexte du modèle — décris-les plutôt, ou choisis un modèle plus grand.";
pub const W_VIDEO: &str = "Les vidéos ne passent pas encore — colle ton texte, ou décris ce que tu voulais montrer.";
pub const W_IMAGE_PERDUE: &str = "Image jointe perdue — la conversation reste lisible.";
pub const W_COLLAGE_MUTE: &str = "Les images et vidéos ne passent pas encore — le modèle local est texte pour l'instant. Colle ton texte, ou décris ce que tu voulais montrer.";
pub const W_REESSAYER: &str = "Réessayer";
pub const W_ARRETER: &str = "■ Arrêter";
pub const W_ARRET_EN_COURS: &str = "Arrêt en cours…";
pub const W_ENVOYER: &str = "Envoyer";
pub const W_PIED: &str = "Échap referme · clic hors panneau";
pub const W_HINT_COMPOSER: &str = "Écris ton message… — Entrée envoie · Maj+Entrée : nouvelle ligne";

// --- Wordings de « + Nouvelle conversation » (comp cockpit-flux-conversation.html, verbatim) ------

/// Bouton d'en-tête — entre la micro-caption tokens et le ✕ (comp validé Gilles 2026-12-28).
/// Libellé SEUL : le `+` est dessiné en deux traits par le painter (jamais un glyphe de police —
/// le `＋` U+FF0B est un tofu dans la police embarquée d'egui, carré bleu constaté 2026-12-28).
pub const W_NOUVELLE_CONVERSATION: &str = "Nouvelle conversation";
/// Emprise du `+` dessiné (px à `p` = 1) — partagée par la peinture et la géométrie du bouton.
const EMPRISE_PLUS: f32 = 11.0;
/// Écart entre le `+` dessiné et le libellé (px à `p` = 1).
const ECART_PLUS_TEXTE: f32 = 4.0;
/// Bouton primaire du bandeau de confirmation (accent, idiome AD-36).
pub const W_EFFACER_CONVERSATION: &str = "Effacer la conversation";
/// Bouton fantôme du bandeau de confirmation.
pub const W_ANNULER: &str = "Annuler";
/// Signal FAINT au-dessus du composer quand le fil est déjà vierge (aucun toast n'existe dans
/// le Rust shippé — idiome `ligne_mutee`).
pub const W_DEJA_VIERGE: &str =
    "Conversation déjà vierge — rien à effacer. Le fichier ne naît qu'au premier envoi.";
/// Suffixe brouillon du bandeau (comp : span FAINT italique) — verbatim.
pub const W_BROUILLON_EFFACE_AUSSI: &str = "Ton brouillon en cours sera aussi effacé.";

/// Texte du bandeau de confirmation (comp verbatim) : le nom d'agent est porté tel quel ; le
/// suffixe brouillon n'apparaît que si le composer contient du texte au clic.
pub fn texte_bandeau_effacement(agent_name: &str, brouillon: bool) -> String {
    let mut texte = format!(
        "Effacer cette conversation avec {agent_name} ? Le fil est supprimé — les fichiers générés restent sur disque."
    );
    if brouillon {
        texte.push(' ');
        texte.push_str(W_BROUILLON_EFFACE_AUSSI);
    }
    texte
}

// --- Wordings FIGÉS du bandeau V8 (EXPERIENCE § « Approbation destructrice », addendum E08 S4) ------
//
// Mots pour mots : le titre, les libellés sensibles au cas, la ligne d'honnêteté, la ligne FAINT
// de refus nommée et le hint d'attente. Le payload (`nom`/`cible`/`resume`) est rendu TEL QUE
// ÉMIS — jamais reformulé (INV-2) ; ce ne sont PAS des wordings d'UI par-dessus le payload.
/// Titre du bandeau V8 (figé) — la phrase exacte du solution-design (« sortie destructrice »).
pub const W_APPROBATION_TITRE: &str = "Sortie destructrice — l'agent attend ton accord";
/// Bouton primaire — cas `write_artifact` cible existante (le bouton nomme ce qu'il autorise).
pub const W_APPRUVER_ECRASAGE: &str = "Approuver l'écrasement";
/// Bouton primaire — cas `update_state` (toujours destructeur, AD-13).
pub const W_APPRUVER_MISE_A_JOUR: &str = "Approuver la mise à jour";
/// Bouton primaire — repli pour un nom d'outil inconnu (outils P5) : « Approuver » seul.
pub const W_APPRUVER: &str = "Approuver";
/// Bouton secondaire — idioome fantôme (« Refuser », jamais un OK générique).
pub const W_REFUSER: &str = "Refuser";
/// Ligne d'honnêteté FAINT au-dessus des boutons (figée) — les deux issues dites, rien d'inventé.
pub const W_APPROBATION_HONNETETE: &str =
    "Approuver l'exécute. Refuser le renvoie au modèle — rien ne bouge sans ton geste.";
/// Ligne FAINT nommée dans le fil après un refus (figée, VERBATIM) — jamais rouge : le refus est
/// une décision légitime qui a empêché une destruction (AD-14 : statut normal au même titre que `ok`).
pub const W_REFUS_TRANSMIS: &str = "Refus transmis au modèle — l'appel n'a pas été exécuté.";
/// Hint du composer pendant l'attente (figé) — remplace le hint idle : « Entrée envoie » pendant
/// l'attente serait un faux geste (le tour détient son verrou, l'envoi reviendra à la décision).
pub const W_ATTENTE_ACCORD: &str =
    "Le tour attend ton accord — l'envoi reviendra à la décision du bandeau.";
/// Ligne honnête INV-2 (figée) : payload d'approbation INCOMPLET = cette ligne à la place du
/// bandeau — JAMAIS un bouton fabriqué, jamais un champ deviné.
pub const W_APPROBATION_INDISPONIBLE: &str =
    "approbation indisponible — le moteur a émis un appel incomplet";

/// Timeout cité tel quel dans la phrase-racine FIGÉE (« Pas de réponse du serveur depuis 30 s » —
/// EXPERIENCE figée : même phrase-racine pour l'idle par frame et la connexion ; le littéral 30 s
/// ne bouge jamais. `timeout_s` des Réglages reste le timeout de CONNEXION côté moteur, il n'est
/// jamais cité à l'écran).
pub fn w_timeout() -> String {
    "Pas de réponse du serveur depuis 30 s".to_owned()
}

/// Wording famille « code serveur » — EXPERIENCE § états, mot pour motif.
pub fn w_erreur_serveur(code: &str) -> String {
    format!("Le serveur d'inférence a renvoyé une erreur ({code}) — le texte reçu reste affiché.")
}

/// Codes d'échec LOCALS du moteur (gate budget, modèle non choisi, ledger inaccessible) : la
/// phrase serveur figée serait un mensonge — la ligne rouge cite la cause réelle portée par le
/// message moteur (vocabulaire existant, aucune nouvelle microcopy figée).
fn est_cause_locale(code: &str) -> bool {
    matches!(code, "budget" | "modele_non_choisi" | "ledger_inaccessible")
}

/// Cause typée moteur → wording du contrat : phrase serveur figée pour les codes serveur,
/// cause réelle citée pour les codes locaux.
pub fn wording_cause(cause: &CauseEchec) -> String {
    match cause {
        CauseEchec::ServeurEteint => W_SERVEUR_ETEINT.to_owned(),
        CauseEchec::Timeout => w_timeout(),
        CauseEchec::Http(code) => w_erreur_serveur(&code.to_string()),
        CauseEchec::ErreurFlux { code, message } if est_cause_locale(code) => message.clone(),
        CauseEchec::ErreurFlux { code, .. } => w_erreur_serveur(code),
        CauseEchec::CoupeInattendue => W_COUPPE.to_owned(),
    }
}

/// Salutation CANNED — gabarit du contrat (« {Name} est là — pose ta question ou choisis une
/// carte ci-dessous. ») ; jamais générée par le modèle (INV-1).
pub fn salutation(name: &str) -> String {
    format!("{name} est là — pose ta question ou choisis une carte ci-dessous.")
}

// --- Cartes-suggestions (comp v1 conservées en natif) ---------------------------------------------------

/// Une carte : titre + description ; clic = PRÉ-REMPLIT le composer + focus, JAMAIS d'envoi auto
/// (INV-1). `prefill: None` = focus seul (« Faire autre chose… »).
pub struct Carte {
    pub titre: &'static str,
    pub description: &'static str,
    pub prefill: Option<&'static str>,
}

/// Cartes du panneau — la carte « Lancer ton skill habituel » est CONDITIONNELLE : masquée si
/// l'agent choisi n'a aucun skill sur disque (pas de carte vide).
pub fn cartes(skill_sur_disque: bool) -> Vec<Carte> {
    let mut cartes = Vec::new();
    if skill_sur_disque {
        cartes.push(Carte {
            titre: "▶ Lancer ton skill habituel",
            description: "Ouvre la conversation avec le skill installé de cet agent.",
            prefill: Some("Lance mon skill habituel — guide-moi pas à pas."),
        });
    }
    cartes.push(Carte {
        titre: "Où en es-tu exactement ?",
        description: "Décris-moi où tu en es — on y voit clair ensemble.",
        prefill: Some("Où en es-tu exactement ?"),
    });
    cartes.push(Carte {
        titre: "Faire autre chose…",
        description: "Écris toi-même ton message dans le composer.",
        prefill: None,
    });
    cartes
}

// --- État de la conversation (sémantique pure) ------------------------------------------------------------

/// Les quatre phases vivantes du fil (K0–K4 du storyboard ; `Repos` couvre K0 et K4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Phase {
    #[default]
    Repos,
    /// Envoyé, 1er token absent — trois points accent pulsés (1.6 s).
    Attente,
    /// Bulle qui grossit au vrai flux + caret accent pulsant.
    Streaming,
    /// « Arrêt en cours… » jusqu'à l'acquit `TourAnnule`.
    ArretEnCours,
}

/// Note FAINT sous une bulle (règle d'or : l'info vit dessous, la bulle ne disparaît jamais).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoteBulle {
    /// « Réponse interrompue à ta demande. » (annulation acquittée).
    Interrompu,
    /// « première tentative interrompue » (relecture après « Réessayer »).
    PremiereTentative,
    /// « Réponse interrompue par la fermeture de l'app. » (relecture d'un shutdown en plein
    /// stream — AE-2, `interrompu:"app_exit"`). Sa seule CONSTRUCTION vive vivait dans
    /// [`appliquer_relecture`], dont le producteur (le panneau Sessions) est retiré par la story
    /// « Rail nu, invitation chez soi » 2026-12-28 ; la variante reste peinte et testée (arc
    /// clos REQ-09) — d'où l'allow ciblé.
    #[allow(dead_code)]
    Fermeture,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageJointe { pub octets: Vec<u8>, pub mime: String }
impl ImageJointe {
    pub fn taille_ok(&self) -> bool { self.octets.len() <= 16 * 1024 * 1024 }
    pub fn est_video(&self) -> bool { self.mime.starts_with("video/") }
}
#[derive(Debug, Clone, PartialEq)]
pub enum Segment { Texte(String), Image(ImageJointe) }
pub fn segments_depuis_texte(t: &str) -> Vec<Segment> { if t.is_empty() { Vec::new() } else { vec![Segment::Texte(t.to_owned())] } }
pub fn texte_des_segments(segs: &[Segment]) -> String { segs.iter().filter_map(|x| if let Segment::Texte(t) = x { Some(t.as_str()) } else { None }).collect() }
pub fn nb_images_segments(segs: &[Segment]) -> usize { segs.iter().filter(|x| matches!(x, Segment::Image(_))).count() }
pub fn segments_vides(segs: &[Segment]) -> bool { texte_des_segments(segs).trim().is_empty() && nb_images_segments(segs) == 0 }
/// Insertion AU CURSEUR CLIGNOTANT (demande Gilles 2026-12-29) : le segment texte
/// `curseur` est DÉCOUPÉ à `curseur_caractere` (index de caractère) et l'image est
/// insérée entre les deux moitiés — jamais en tête de ligne, jamais à la fin du flux.
/// Renvoie l'index du segment APRÈS l'image insérée (le curseur y continue).
/// Segment image ou hors limites : insertion juste après le segment (repli historique).
pub fn inserer_image(segs: &mut Vec<Segment>, curseur: usize, curseur_caractere: usize, img: ImageJointe) -> usize {
    if let Some(Segment::Texte(t)) = segs.get_mut(curseur) {
        let n = t.chars().count().min(curseur_caractere);
        let byte = t.char_indices().nth(n).map(|(b, _)| b).unwrap_or(t.len());
        let apres = t[byte..].to_owned();
        t.truncate(byte);
        segs.insert(curseur + 1, Segment::Image(img));
        segs.insert(curseur + 2, Segment::Texte(apres));
        curseur + 2
    } else if curseur < segs.len() {
        segs.insert(curseur + 1, Segment::Image(img));
        curseur + 1
    } else {
        if segs.is_empty() { segs.push(Segment::Texte(String::new())); }
        segs.push(Segment::Image(img));
        segs.len() - 1
    }
}
/// Modèle curseur UNIQUE du composer (remplace les TextEdit par segment) : le curseur
/// est (curseur_segment, curseur_caractere) et pointe TOUJOURS sur un segment `Texte`.
/// Les fonctions ci-dessous sont pures et franchissent les frontières image/texte :
/// pas de zone morte entre segments, pas de double action sur une touche.
fn octets_au_caractere(t: &str, car: usize) -> usize {
    t.char_indices().nth(car).map(|(b, _)| b).unwrap_or(t.len())
}
/// Garantit que le curseur pointe sur un segment texte (déplace vers le segment texte
/// suivant, sinon précédent ; crée un segment texte vide si le flux n'en porte aucun).
pub fn assurer_curseur_texte(segs: &mut Vec<Segment>, curseur: &mut usize, caractere: &mut usize) {
    if matches!(segs.get(*curseur), Some(Segment::Texte(_))) {
        if let Some(Segment::Texte(t)) = segs.get(*curseur) { *caractere = (*caractere).min(t.chars().count()); }
        return;
    }
    if let Some(i) = segs.iter().position(|s| matches!(s, Segment::Texte(_))) { *curseur = i; *caractere = 0; return; }
    segs.push(Segment::Texte(String::new()));
    *curseur = segs.len() - 1;
    *caractere = 0;
}
pub fn inserer_texte(segs: &mut Vec<Segment>, curseur: usize, caractere: usize, texte: &str) -> usize {
    let Some(Segment::Texte(t)) = segs.get_mut(curseur) else { return caractere; };
    let b = octets_au_caractere(t, caractere);
    t.insert_str(b, texte);
    caractere + texte.chars().count()
}
/// Backspace : supprime le caractère avant le curseur ; en tête de segment, supprime
/// l'image précédente (ou fusionne le segment texte précédent). Renvoie `true` si
/// quelque chose a été supprimé.
pub fn retirer_avant_curseur(segs: &mut Vec<Segment>, curseur: &mut usize, caractere: &mut usize) -> bool {
    if *caractere > 0 {
        if let Some(Segment::Texte(t)) = segs.get_mut(*curseur) {
            let b = octets_au_caractere(t, *caractere - 1);
            let fin = octets_au_caractere(t, *caractere);
            t.drain(b..fin);
            *caractere -= 1;
            return true;
        }
        return false;
    }
    if *curseur == 0 { return false; }
    match segs.get(*curseur - 1) {
        Some(Segment::Image(_)) => { segs.remove(*curseur - 1); *curseur -= 1; true }
        Some(Segment::Texte(avant)) => {
            let mut n_avant = avant.chars().count();
            // Le caractère avant le curseur est le DERNIER du segment précédent :
            // il est supprimé, puis les deux segments fusionnent.
            if n_avant > 0 {
                if let Some(Segment::Texte(a)) = segs.get_mut(*curseur - 1) { let b = octets_au_caractere(a, n_avant - 1); a.truncate(b); }
                n_avant -= 1;
            }
            if let Some(Segment::Texte(courant)) = segs.get_mut(*curseur) { let c = courant.clone(); segs.remove(*curseur); if let Some(Segment::Texte(a)) = segs.get_mut(*curseur - 1) { a.push_str(&c); } *curseur -= 1; *caractere = n_avant; }
            true
        }
        None => false,
    }
}
/// Suppression avant le curseur : supprime le caractère après le curseur ; en fin de
/// segment, supprime l'image suivante (ou fusionne le segment texte suivant).
pub fn supprimer_apres_curseur(segs: &mut Vec<Segment>, curseur: &mut usize, caractere: &mut usize) -> bool {
    let Some(Segment::Texte(t)) = segs.get(*curseur) else { return false; };
    if *caractere < t.chars().count() {
        if let Some(Segment::Texte(t)) = segs.get_mut(*curseur) { let b = octets_au_caractere(t, *caractere); let fin = octets_au_caractere(t, *caractere + 1); t.drain(b..fin); }
        return true;
    }
    match segs.get(*curseur + 1) {
        Some(Segment::Image(_)) => { segs.remove(*curseur + 1); true }
        Some(Segment::Texte(suivant)) => { let mut s = suivant.clone(); if !s.is_empty() { let b = octets_au_caractere(&s, 1); s.drain(..b); } segs.remove(*curseur + 1); if let Some(Segment::Texte(c)) = segs.get_mut(*curseur) { c.push_str(&s); } true }
        None => false,
    }
}
pub fn deplacer_gauche(segs: &[Segment], curseur: &mut usize, caractere: &mut usize) {
    if *caractere > 0 { *caractere -= 1; return; }
    if let Some(i) = (0..*curseur).rev().find(|&j| matches!(segs.get(j), Some(Segment::Texte(_)))) {
        if let Some(Segment::Texte(t)) = segs.get(i) { *curseur = i; *caractere = t.chars().count(); }
    }
}
pub fn deplacer_droite(segs: &[Segment], curseur: &mut usize, caractere: &mut usize) {
    if let Some(Segment::Texte(t)) = segs.get(*curseur) {
        if *caractere < t.chars().count() { *caractere += 1; return; }
    }
    if let Some(i) = (*curseur + 1..segs.len()).find(|&j| matches!(segs.get(j), Some(Segment::Texte(_)))) {
        *curseur = i; *caractere = 0;
    }
}
pub fn aller_debut(segs: &[Segment], curseur: &mut usize, caractere: &mut usize) {
    if let Some(i) = segs.iter().position(|s| matches!(s, Segment::Texte(_))) { *curseur = i; *caractere = 0; }
}
pub fn aller_fin(segs: &[Segment], curseur: &mut usize, caractere: &mut usize) {
    if let Some(i) = segs.iter().rposition(|s| matches!(s, Segment::Texte(_))) { *curseur = i; if let Some(Segment::Texte(t)) = segs.get(i) { *caractere = t.chars().count(); } }
}
/// Suppression d'une image par son ✕ : ajuste le curseur (jamais sur une image).
pub fn supprimer_image_au_segment(segs: &mut Vec<Segment>, idx: usize, curseur: &mut usize, caractere: &mut usize) {
    if matches!(segs.get(idx), Some(Segment::Image(_))) {
        segs.remove(idx);
        if idx < *curseur { *curseur -= 1; }
    }
    assurer_curseur_texte(segs, curseur, caractere);
}
/// Positionnement du curseur par clic : `runs` = (segment texte, x de départ,
/// largeur mesurée) dans l'ordre du dessin. Un clic sur une pastille place le
/// curseur en tête du segment texte suivant (ou en fin du précédent).
fn positionner_curseur_par_clic(ui: &egui::Ui, segs: &mut Vec<Segment>, curseur: &mut usize, caractere: &mut usize, runs: &[(usize, f32, f32)], clic_x: f32) {
    for &(idx, x0, largeur) in runs {
        if clic_x <= x0 {
            *curseur = idx; *caractere = 0; return;
        }
        if clic_x < x0 + largeur {
            if let Some(Segment::Texte(t)) = segs.get(idx) {
                let mut choisi = t.chars().count();
                for k in 0..=t.chars().count() {
                    let prefix: String = t.chars().take(k).collect();
                    if galley(ui, &prefix, TAILLE_COMPOSER, Color32::WHITE).size().x >= clic_x - x0 { choisi = k; break; }
                }
                *curseur = idx; *caractere = choisi;
            }
            return;
        }
    }
    // Au-delà du dernier segment texte (ou sur une pastille terminale) : fin du flux.
    aller_fin(segs, curseur, caractere);
}
pub fn estimation_segments(segs: &[Segment]) -> usize { est_tokens(&texte_des_segments(segs)) + nb_images_segments(segs) * bmad_engine::COUT_IMAGE_TOKENS }
pub fn parts_des_segments(segs: &[Segment]) -> Vec<bmad_engine::PartEnvoyee> {
    segs.iter().filter_map(|x| match x { Segment::Texte(t) if !t.is_empty() => Some(bmad_engine::PartEnvoyee::Texte(t.clone())), Segment::Image(i) => Some(bmad_engine::PartEnvoyee::Image(bmad_engine::ImageEnvoyee { octets: i.octets.clone(), mime: i.mime.clone() })), _ => None }).collect()
}
pub fn mime_depuis_octets(o: &[u8]) -> Option<&'static str> {
    if o.starts_with(&[0x89, b'P', b'N', b'G']) { Some("image/png") }
    else if o.starts_with(&[0xFF, 0xD8, 0xFF]) { Some("image/jpeg") }
    else if o.starts_with(b"RIFF") && o.len() >= 12 && &o[8..12] == b"WEBP" { Some("image/webp") }
    else if o.starts_with(&[0x1A, 0x45, 0xDF, 0xA3]) { Some("video/webm") }
    else { None }
}

#[derive(Debug, Clone)]
pub struct Bulle {
    pub moi: bool,
    pub texte: String,
    pub note: Option<NoteBulle>,
    /// E11 S2 (V10 surface 3) — ligne FAINT AU-DESSUS de la bulle ASSISTANTE : cette réponse a
    /// été produite depuis un contexte résumé (événement typé `compactage{methode:"resume"}` ou
    /// relecture du ledger — jamais deviné, INV-2). UNE note par tour.
    pub note_resume: bool,
    pub images: Vec<ImageJointe>,
    pub images_perdues: usize,
}

/// Ligne rouge typée d'échec — le wording est calculé À LA PEINTURE depuis la cause typée
/// (phrase-racine FIGÉE « 30 s » pour le timeout ; aucune capture périmée).
#[derive(Debug, Clone)]
pub struct ErreurAffichee {
    pub cause: CauseEchec,
}

/// E08 S4 (AD-13/V8) — payload d'une attente d'approbation, rendu TEL QUE ÉMIS (INV-2 :
/// `nom`/`cible`/`resume` verbatim, jamais reformulés). UN SEUL slot par session : un second
/// `ApprobationRequise` REMPLACE ce contenu, jamais il ne s'empile.
#[derive(Debug, Clone)]
pub struct DonneesApprobation {
    /// Id émis par le moteur — rejoué tel quel dans `EngineCommand::RepondreApprobation`.
    pub id: String,
    pub nom: String,
    pub cible: String,
    pub resume: String,
    /// INV-2 : payload COMPLET (aucun champ vide) — un payload incomplet rend la ligne honnête
    /// `W_APPROBATION_INDISPONIBLE` à la place du bandeau, JAMAIS un bouton fabriqué.
    pub complet: bool,
}

/// État complet du panneau chat — la sémantique vit ici (testée), la peinture ne fait que rendre.
pub struct EtatChat {
    pub session_cle: String,
    pub agent_code: String,
    pub agent_name: String,
    pub agent_title: String,
    /// Le skill de l'agent est présent sur disque (carte conditionnelle honnête).
    pub skill_sur_disque: bool,
    pub bulles: Vec<Bulle>,
    pub phase: Phase,
    /// Le handle moteur est né (premier envoi) — arc d'honnêteté de l'en-tête.
    pub session_creee: bool,
    /// S2 : le fil vient d'être RELU du ledger (« Reprendre » / redémarrage honnête) — le
    /// 3e temps de l'arc + la ligne FAINT de K4 vivent tant que le handle n'est pas rouvert.
    pub relue: bool,
    pub session_id: Option<String>,
    pub tour_courant: u32,
    /// Ligne rouge typée + « Réessayer » (effacée au tour suivant).
    pub erreur: Option<ErreurAffichee>,
    pub segments: Vec<Segment>,
    pub curseur_segment: usize,
    /// Position du curseur clignotant DANS le segment texte `curseur_segment`
    /// (index de caractère, lu dans l'état du TextEdit à chaque frame focusée).
    pub curseur_caractere: usize,
    /// Micro-caption tokens en en-tête — masquée tant qu'aucun token n'est dépensé (E06-REQ-04).
    pub tokens_affiches: Option<usize>,
    /// E11 S2 (V10 surface 2) — état « compacté » du tour courant : suffixe caption « · compacté »
    /// posé par l'événement typé `compactage` (TOUTE méthode) et RETIRÉ au `TourDemarre` suivant
    /// (le tour suivant repart d'un contexte non compacté — suffixe par tour, jamais résiduel).
    pub compacte: bool,
    /// E11 S2 — tour ayant déjà reçu SA note `resume` (une note par tour ; les répétitions
    /// restent au ledger). Pendante tant que la réponse du tour n'a pas commencé (premier Delta).
    pub note_resume_tour: Option<u32>,
    /// Ligne muted du collage non-texte — s'efface à la prochaine saisie réelle.
    pub ligne_mutee: Option<String>,
    /// E08 S4 (AD-13/V8) — attente d'approbation destructrice pendante (UN SEUL slot : un second
    /// événement remplace le contenu, jamais il ne s'empile). Retirée à toute fin d'attente
    /// (`TourFini`/`TourAnnule`/`TourErreur`) et par la décision (pont).
    pub approbation: Option<DonneesApprobation>,
    /// E08 S4 (V8) — ligne FAINT nommée « Refus transmis au modèle — l'appel n'a pas été
    /// exécuté. » posée dans le fil au refus (surface seule — le registre est le ledger).
    pub ligne_refus: Option<String>,
    /// E10-REQ-01/02 — refus FAINT « hors du projet ouvert — pas d'aperçu » au fil après un clic
    /// sur un lien de bulle hors de la racine ouverte (remplacé au clic suivant, effacé au geste
    /// utilisateur suivant — jamais un geste factice, jamais d'app externe).
    pub refus_lien: Option<String>,
    /// « ＋ Nouvelle conversation » (story 3.2) — bandeau de confirmation Effacer/Annuler
    /// déployé sous l'en-tête sur un fil non vide en `Repos` (INV-5 : aucun effacement au
    /// clic nu). Le shell le pose/retire ; la peinture ne fait que le rendre.
    pub confirmation_effacement: bool,
    /// Signal FAINT « déjà vierge » au-dessus du composer (fil sans message envoyé) —
    /// transitoire : effacé au prochain envoi ou geste de confirmation.
    pub signal_deja_vierge: bool,
    /// Focus du composer à demander au prochain frame (ouverture, clic carte, envoi).
    pub focus_composer: bool,
    /// Détection collage : snapshot du composer AU CTRL+V (avant que le TextEdit ne traite le
    // presse-papiers) — si rien ne change au relâchement, c'est un collage non-texte : ligne
    /// muted honnête, JAMAIS de dot rouge.
    collage_surveille: bool,
    composer_avant_collage: String,
}

impl EtatChat {
    pub fn texte_composer(&self) -> String { texte_des_segments(&self.segments) }
    /// `session_cle` : la clé DE CE PANNEAU (E09 — V8 généralisée). `appliquer` ne consomme que
    /// les événements portant CETTE clé ; le pont émet que des commandes sur cette clé.
    /// Nouvelle conversation = clé unique en ordre ([`SESSION_CLE`], puis `principale-2`… — bug
    /// 14 v2) ; ligne reprise = l'id de son ledger.
    pub fn nouveau(
        agent_code: &str,
        agent_name: &str,
        agent_title: &str,
        skill_sur_disque: bool,
        session_cle: &str,
    ) -> Self {
        Self {
            session_cle: session_cle.to_owned(),
            agent_code: agent_code.to_owned(),
            agent_name: agent_name.to_owned(),
            agent_title: agent_title.to_owned(),
            skill_sur_disque,
            bulles: Vec::new(),
            phase: Phase::Repos,
            session_creee: false,
            relue: false,
            session_id: None,
            tour_courant: 0,
            erreur: None,
            segments: Vec::new(),
            curseur_segment: 0,
            curseur_caractere: 0,
            tokens_affiches: None,
            compacte: false,
            note_resume_tour: None,
            ligne_mutee: None,
            approbation: None,
            ligne_refus: None,
            refus_lien: None,
            confirmation_effacement: false,
            signal_deja_vierge: false,
            focus_composer: true, // le composer reçoit le focus à l'ouverture (contrat clavier).
            collage_surveille: false,
            composer_avant_collage: String::new(),
        }
    }

    /// Le fil porte-t-il un message envoyé (ou relu) ? Prédicat pur de la story 3.2 :
    /// `bulles` non vide (une bulle utilisateur est poussée à l'envoi) ou handle né
    /// (`session_creee`). Un brouillon seul ne rend PAS le fil non vide (REQ-06).
    pub fn fil_non_vide(&self) -> bool {
        // `session_id` set (handle né OU fil relu du ledger) = un ledger existe déjà :
        // le fil n'est pas vierge même si `bulles` est vide (relecture sans bulles).
        !self.bulles.is_empty() || self.session_creee || self.session_id.is_some()
    }

    /// Ligne d'honnêteté de l'en-tête — arc en TROIS temps (E06-REQ-05 + S2) : avant le 1er
    /// message, session vivante, puis session relue sans handle (« Reprendre » → K4).
    pub fn honnetete(&self) -> &'static str {
        if self.session_creee {
            W_SESSION_EN_COURS
        } else if self.relue {
            W_SESSION_TERMINEE
        } else {
            W_RIEN_ENVOYE
        }
    }

    /// Estimation live du compteur tokens : `ceil(caractères/3)` sur la bulle assistant courante
    /// (AD-6) — masquée tant que 0 (la peinture teste `tokens_affiches`).
    pub fn rafraichir_tokens(&mut self) {
        if let Some(bulle) = self.bulles.last().filter(|b| !b.moi) {
            self.tokens_affiches = Some(est_tokens(&bulle.texte));
        }
    }
}

/// Estimation conservative `ceil(caractères / 3)` (AD-6) — même formule que le gate moteur.
pub fn est_tokens(texte: &str) -> usize {
    let n = texte.chars().count();
    (n + 2) / 3
}

/// Micro-caption tokens de l'en-tête (E06-REQ-04) : « X tok », puis « · X % du contexte »
/// SEULEMENT quand un budget est passé (`Some` — knob `budget_calibre` des Réglages ou défaut du
/// contrat via `reglages::budget_effectif` ; AD-6). `None` = masquée (0 token, ou compteur éteint,
/// ou appelant sans budget résolu) ; depuis l'option A V10, `chat_args` passe toujours un budget
/// résolu : le pourcentage s'affiche donc sur le knob ou sur le défaut du contrat.
pub fn micro_caption(tok: usize, budget: Option<usize>, compacte: bool) -> Option<String> {
    if tok == 0 {
        return None;
    }
    let base = match budget {
        Some(b) if b > 0 => format!("{tok} tok · {} % du contexte", ((tok as f64 / b as f64) * 100.0).round() as i64),
        _ => format!("{tok} tok"),
    };
    // E11 S2 (V10 surface 2) — l'état nommé est UN MOT greffé sur la caption existante (même
    // FAINT 10.5 px, même galley) : pas de compte, pas de date, pas de méthode.
    Some(if compacte { format!("{base} · compacté") } else { base })
}

/// E10-REQ-04 — facteur de remplissage de la barre de budget : `min(tok/budget, 1)` (contrat :
/// au dépassement la barre reste PLEINE à 100 %, la conséquence est portée par la ligne typée
/// du moteur, jamais par une deuxième couleur). Pure et testée ; `budget` > 0 exigé par
/// [`barre_visible`].
pub fn largeur_remplissage(tok: usize, budget: usize) -> f32 {
    if budget == 0 {
        return 0.0;
    }
    ((tok as f64) / (budget as f64)).clamp(0.0, 1.0) as f32
}

/// E10-REQ-04 — la barre est VISIBLE seulement avec compteur > 0 ET budget chiffré Some(>0)
/// (même gate que la caption « · X % du contexte » — un seul nombre honnête ; jamais de jauge
/// sur du vide, INV-2). Pure et testée.
pub fn barre_visible(tok: Option<usize>, budget: Option<usize>) -> bool {
    tok.unwrap_or(0) > 0 && budget.is_some_and(|b| b > 0)
}

/// S2 — construit l'état d'un chat RELU depuis le ledger (« Reprendre » / ouverture sur une
/// session existante) : une bulle par ligne `message` (partials → note FAINT), 3e temps de
/// l'arc, composer actif pour continuer (INV-1 : zéro appel avant `Envoyer`).
/// Fonction PURE conservée (arc clos REQ-09 + tests) : son unique producteur en production — le
/// dispatch clic ligne du panneau Sessions — est retiré par la story « Rail nu, invitation chez
/// soi » 2026-12-28 ; aucune surface de reprise n'existe pour l'instant (d'où l'allow ciblé).
#[allow(dead_code)]
pub fn appliquer_relecture(
    etat: &mut EtatChat,
    fil: &[bmad_core::RelectureLigne],
    racine: &std::path::Path,
    session_id: &str,
) {
    etat.bulles = fil
        .iter()
        .map(|ligne| {
            let (mut images, mut perdues) = (Vec::new(), 0usize);
            for r in &ligne.images {
                let mime = match r.rsplit('.').next() { Some("png") => "image/png", Some("jpg") => "image/jpeg", Some("webp") => "image/webp", _ => { perdues += 1; continue; } };
                let plat = !r.is_empty() && !r.contains('/') && !r.contains('\\') && !r.contains("..");
                match plat.then(|| std::fs::read(racine.join("_bmad-output").join("chat").join(session_id).join(r))).and_then(|x| x.ok()) {
                    Some(o) => images.push(ImageJointe { octets: o, mime: mime.to_owned() }),
                    None => perdues += 1,
                }
            }
            Bulle {
            moi: ligne.role == "user",
            texte: ligne.texte.clone(),
            note: ligne.note.map(|note| match note {
                bmad_core::NoteRelecture::Interrompu => NoteBulle::Interrompu,
                bmad_core::NoteRelecture::PremiereTentative => NoteBulle::PremiereTentative,
                bmad_core::NoteRelecture::Fermeture => NoteBulle::Fermeture,
            }),
            // E11 S2 — la note de tour relue du ledger (dernière ligne assistant d'un tour
            // `resume`) : jamais devinée, la relecture porte le fait (INV-2).
            note_resume: ligne.resume_note,
            images, images_perdues: perdues,
            } })
        .collect();
    etat.relue = true;
    etat.session_id = Some(session_id.to_owned());
    etat.phase = Phase::Repos;
    etat.erreur = None; // la ligne rouge est transitoire : elle ne survit PAS à la relecture.
}

/// Application des événements moteur au state — SÉMANTIQUE PURE (tests ci-dessous). La règle
/// d'or tient ici : aucune branche n'efface une bulle ; l'erreur est une ligne DESSOUS.
pub fn appliquer(etat: &mut EtatChat, evt: &EngineEvent) {
    match evt {
        EngineEvent::SessionCreee { session, id, .. } if session == &etat.session_cle => {
            etat.session_creee = true;
            etat.session_id = Some(id.clone());
        }
        EngineEvent::TourDemarre { session, tour } if session == &etat.session_cle => {
            // « Réessayer » : la bulle partielle précédente garde sa ligne FAINT « première
            // tentative interrompue » à la relecture ; la ligne d'erreur disparaît.
            if let Some(derniere) = etat.bulles.last_mut() {
                if !derniere.moi && !derniere.texte.is_empty() && derniere.note.is_none() {
                    derniere.note = Some(NoteBulle::PremiereTentative);
                }
            }
            etat.erreur = None;
            // E08 S4 — un NOUVEAU tour ne peut pas hériter d'une attente d'approbation périmée
            // (défensif : la vie du bandeau est l'attente, jamais le tour suivant).
            etat.approbation = None;
            // E11 S2 (V10) — le suffixe « · compacté » s'attache AU TOUR qui l'a reçu : un
            // contexte frais non compacté ne prétend jamais l'être (jamais résiduel, INV-2).
            etat.compacte = false;
            etat.phase = Phase::Attente;
            etat.tour_courant = *tour;
        }
        EngineEvent::Delta { session, texte } if session == &etat.session_cle => {
            // Delta TARDIF pendant l'arrêt : le texte partiel continue d'être appendu (règle
            // d'or), mais la phase ne revert PAS en Streaming — « ■ Arrêter » ne doit pas
            // reparaître avant l'acquit `TourAnnule`.
            if etat.phase != Phase::ArretEnCours {
                etat.phase = Phase::Streaming;
            }
            match etat.bulles.last_mut() {
                Some(b) if !b.moi => b.texte.push_str(texte),
                _ => etat.bulles.push(Bulle { moi: false, texte: texte.clone(), note: None, note_resume: false, images: Vec::new(), images_perdues: 0 }),
            }
            // E11 S2 — la note `resume` PENDANTE du tour courant est consommée à la création de
            // sa bulle assistant (premier Delta) ou au premier append après « Réessayer » (la
            // bulle partielle de la tentative précédente EST la réponse que l'utilisateur lit).
            if etat.note_resume_tour == Some(etat.tour_courant) {
                if let Some(b) = etat.bulles.last_mut().filter(|b| !b.moi && !b.note_resume) {
                    b.note_resume = true;
                }
            }
            etat.rafraichir_tokens();
        }
        EngineEvent::TourFini { session, usage, tokens_est, .. } if session == &etat.session_cle => {
            etat.phase = Phase::Repos;
            // E08 S4 — fin d'attente : le bandeau se retire (la vie du bandeau = l'attente).
            etat.approbation = None;
            // Correction en en-tête sur la MÊME quantité que l'estimation live (completion seul,
            // AD-6) — `total_tokens` (prompt+completion) ferait sauter le compteur d'un coup
            // (24 → 241 tok). Masqué tant que 0 token (matrice E06-REQ-04).
            let tok = usage.map(|u| u.completion_tokens as usize).unwrap_or(*tokens_est);
            etat.tokens_affiches = (tok > 0).then_some(tok);
        }
        EngineEvent::TourAnnule { session, .. } if session == &etat.session_cle => {
            etat.phase = Phase::Repos;
            // E08 S4 (E08-REQ-16) — annulation pendant l'attente : le bandeau se retire (K3a
            // mot pour mot reste porté par la note FAINT de la bulle partielle).
            etat.approbation = None;
            if let Some(derniere) = etat.bulles.last_mut() {
                if !derniere.moi {
                    derniere.note = Some(NoteBulle::Interrompu);
                }
            }
        }
        EngineEvent::TourErreur { session, cause, .. } if session == &etat.session_cle => {
            etat.phase = Phase::Repos;
            // E08 S4 — fin d'attente : le bandeau se retire avec le tour.
            etat.approbation = None;
            etat.erreur = Some(ErreurAffichee { cause: cause.clone() });
        }
        EngineEvent::Compactage { session, tour, methode } if session == &etat.session_cle => {
            // E11 S2 (E11-REQ-05 / INV-2) — l'état compacté s'attache AU TOUR qui l'a reçu :
            // le suffixe caption est posé par TOUTE méthode ; la note de tour ne concerne que
            // `resume`, UNE fois par tour (« Réessayer » : les répétitions restent au ledger).
            etat.compacte = true;
            if methode == "resume" && etat.note_resume_tour != Some(*tour) {
                etat.note_resume_tour = Some(*tour);
                // Directe si la réponse DE CE TOUR a déjà commencé (phase Streaming — la bulle
                // assistant existante est celle du tour), sinon PENDANTE — consommée à la
                // création de la bulle (premier Delta du tour). En Attente, la dernière bulle
                // assistant est celle du tour PRÉCÉDENT : jamais marquée (INV-2).
                if matches!(etat.phase, Phase::Streaming | Phase::ArretEnCours) {
                    if let Some(bulle) = etat.bulles.last_mut().filter(|b| !b.moi) {
                        bulle.note_resume = true;
                    }
                }
            }
        }
        // E08 S4 (AD-13/V8) — CONSOMMATION de l'approbation destructrice : UN SEUL slot par
        // session, le payload rendu TEL QUE ÉMIS (INV-2 — jamais reformulé). Un second
        // `ApprobationRequise` REMPLACE le contenu, jamais il ne s'empile. Payload incomplet
        // (champ vide) = ligne honnête `W_APPROBATION_INDISPONIBLE` à la place du bandeau —
        // JAMAIS un bouton fabriqué. Aucune bulle ajoutée : le bandeau est un état du panneau,
        // pas un message du fil (V6 inchangé par ailleurs).
        EngineEvent::ApprobationRequise { session, approbation, nom, cible, resume, .. } if session == &etat.session_cle => {
            etat.approbation = Some(DonneesApprobation {
                id: approbation.clone(),
                nom: nom.clone(),
                cible: cible.clone(),
                resume: resume.clone(),
                complet: !approbation.is_empty() && !nom.is_empty() && !cible.is_empty() && !resume.is_empty(),
            });
        }
        _ => {}
    }
}

// --- Peinture du panneau ------------------------------------------------------------------------------------

/// Gestes du panneau remontés au shell (le shell transmet des intentions au moteur — logique
/// métier interdite dans bmad-ui).
#[derive(Debug, Default)]
pub struct GestesChat {
    /// « Envoyer » : texte du composer (déjà trimmé par la peinture).
    pub envoyer: Option<String>,
    pub envoyer_parts: Vec<bmad_engine::PartEnvoyee>,
    pub envoyer_images: Vec<ImageJointe>,
    /// « ■ Arrêter » (Attente/Streaming).
    pub annuler: bool,
    /// « Réessayer » — même tour (`texte: None` côté moteur).
    pub reessayer: bool,
    /// ✕ de l'en-tête (même effet qu'Esc sur le haut de pile).
    pub fermer: bool,
    /// Bouton « Ouvrir les Réglages » du bloc vide.
    pub ouvrir_reglages: bool,
    /// Clic carte-suggestion : texte à pré-remplir (`None` = focus seul) + focus du composer.
    pub prefill: Option<String>,
    /// E08 S4 (AD-13/V8) — « Approuver l'écrasement »/« Approuver la mise à jour » : décision
    /// POSITIVE sur l'attente pendante (l'id émis voyage dans le pont, jamais fabriqué ici).
    pub approuver: bool,
    /// E08 S4 (AD-13/V8) — « Refuser » : décision NÉGATIVE ; la ligne FAINT nommée suit au pont.
    pub refuser: bool,
    /// E10 — clic sur un lien markdown d'une bulle ASSISTANTE : cible BRUTE du lien (le shell
    /// résout — [`crate::markdown::resoudre_lien`] : preview empilée au-dessus du chat, refus
    /// FAINT au fil, ou rien pour externe/ancre). Les bulles UTILISATEUR n'ont AUCUNE affordance
    /// de lien (brut verbatim — contrat E10-REQ-02).
    pub lien: Option<String>,
    /// Story 3.2 — clic « ＋ Nouvelle conversation » de l'en-tête (le shell décide : bandeau
    /// sur fil non vide en `Repos`, signal « déjà vierge » sinon — jamais d'effet destructif ici).
    pub nouvelle_conversation: bool,
    /// Story 3.2 — « Effacer la conversation » du bandeau (le shell supprime le seul ledger du
    /// `session_id` courant PUIS repart vierge ; sans bandeau déployé, le geste est ignoré).
    pub effacer: bool,
    /// Story 3.2 — « Annuler » du bandeau (referme sans effet ; Échap fait de même).
    pub annuler_effacement: bool,
}

/// Couleur avatar d'un hue [0,360) — saturation/luminosité FIXES (couleur-data persistante,
/// convention DESIGN.md « agent identity colors are data ») ; pas un nouveau token UI.
pub fn couleur_avatar(hue: u16) -> Color32 {
    hsv_to_rgb(hue as f32, 0.55, 0.90)
}

fn hsv_to_rgb(h: f32, s: f32, v: f32) -> Color32 {
    let c = v * s;
    let xp = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = v - c;
    let (r, g, b) = match h {
        0.0..60.0 => (c, xp, 0.0),
        60.0..120.0 => (xp, c, 0.0),
        120.0..180.0 => (0.0, c, xp),
        180.0..240.0 => (0.0, xp, c),
        240.0..300.0 => (xp, 0.0, c),
        _ => (c, 0.0, xp),
    };
    Color32::from_rgb(
        ((r + m) * 255.0).round() as u8,
        ((g + m) * 255.0).round() as u8,
        ((b + m) * 255.0).round() as u8,
    )
}

/// Teinte d'une couleur pour le fade d'ouverture (canal d'opacité de la pose face-pop —
/// E14-REQ-04) : alpha modulé, RGB intacts.
fn teinte(c: Color32, alpha: f32) -> Color32 {
    if alpha >= 1.0 { c } else { Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (c.a() as f32 * alpha).round() as u8) }
}

/// `accent-soft` = rgba(90,162,255,.13) de DESIGN.md — dérivé EXCLUSIVEMENT de --accent (même
/// dérivation que `softacc()` du rail et la sélection texte du style transplanté).
fn accent_soft() -> Color32 {
    Color32::from_rgba_unmultiplied(0x5A, 0xA2, 0xFF, 33)
}

/// Géométrie du composer : pousse ligne à ligne jusqu'à 6 lignes (~150 px), pill sous deux
/// lignes, `{rounded.md}` 12 px à partir de deux lignes (contrat Composer multi-ligne).
pub fn hauteur_composer(nb_lignes: usize, p: f32) -> f32 {
    let lignes = nb_lignes.clamp(1, 6) as f32;
    (14.0 * p + lignes * 19.0 * p).min(164.0 * p)
}

// La hauteur du composer dépend UNIQUEMENT des lignes de texte (demande Gilles
// 2026-12-29) : ajouter une image ne change pas la hauteur du champ — les vignettes
// sont bornées à la hauteur interne du cadre et le surplus défile dans le ScrollArea
// interne. (Ancienne fonction `hauteur_composer_segments` : +36 px par image, supprimée.)

pub fn rayon_composer(nb_lignes: usize, hauteur: f32, p: f32) -> CornerRadius {
    // Même plafond que la hauteur : le rayon ne dépend jamais d'un compte non borné.
    let nb_lignes = nb_lignes.clamp(1, 6);
    if nb_lignes < 2 {
        CornerRadius::same((hauteur / 2.0).round() as u8) // pill (rounded.pill).
    } else {
        CornerRadius::same((12.0 * p).round() as u8) // rounded.md.
    }
}

/// Police du composer : source unique pour le TextEdit et le galley mesure — le cadre doit
/// suivre exactement l'enveloppe de l'editeur, pas une police de comptage differente.
const TAILLE_COMPOSER: f32 = 13.0;

/// Largeur du bloc composer (champ + entourage), partagee entre le calcul de hauteur et la
/// peinture pour que le galley mesure ait la meme largeur que l'editeur reel.
fn largeur_bloc_composer(rect: Rect, p: f32) -> f32 {
    // Largeur du CHAMP seul (mockup `.crow`) : le bouton joindre (cercle 38 px + gap 8 px)
    // vit À GAUCHE du champ, Envoyer à droite — le champ ne les contient plus.
    rect.width() - 2.0 * (20.0 * p) - 96.0 * p - 8.0 * p - 46.0 * p
}

/// Enveloppe textuelle du composer : largeur du bloc moins ses marges internes.
/// L'éditeur unifié dessine avec UN seul retrait de 12 px par côté — plus de marge
/// interne de TextEdit. Source unique : la mesure du cadre et le dessin doivent
/// rester strictement d'accord.
fn largeur_enveloppe_composer(rect: Rect, p: f32) -> f32 {
    largeur_bloc_composer(rect, p) - 24.0 * p
}

/// Nombre de lignes « vues » du composer : les retours explicites ET l'enveloppe visuelle de
/// l'editeur a la largeur du champ — le cadre suit le galley, pas seulement les `\n`.
fn lignes_vues(ui: &egui::Ui, texte: &str, largeur_enveloppe: f32) -> usize {
    if texte.is_empty() {
        return 1;
    }
    galley_wrap(ui, texte, TAILLE_COMPOSER, Color32::WHITE, largeur_enveloppe).rows.len().max(1)
}

fn galley(ui: &egui::Ui, texte: &str, taille: f32, couleur: Color32) -> std::sync::Arc<egui::Galley> {
    ui.ctx().fonts(|f| f.layout_no_wrap(texte.to_owned(), egui::FontId::new(taille, egui::FontFamily::Proportional), couleur))
}

fn galley_wrap(ui: &egui::Ui, texte: &str, taille: f32, couleur: Color32, largeur: f32) -> std::sync::Arc<egui::Galley> {
    ui.ctx().fonts(|f| f.layout(texte.to_owned(), egui::FontId::new(taille, egui::FontFamily::Proportional), couleur, largeur))
}

/// Galley MONOSPACE enveloppé (E08 S4 V8) — `nom`/`cible` du bandeau d'approbation : monospace
/// 11 px, `overflow-wrap:anywhere` côté jetons longs (idiome gelé des jetons).
fn galley_mono_wrap(ui: &egui::Ui, texte: &str, taille: f32, couleur: Color32, largeur: f32) -> std::sync::Arc<egui::Galley> {
    ui.ctx().fonts(|f| f.layout(texte.to_owned(), egui::FontId::new(taille, egui::FontFamily::Monospace), couleur, largeur))
}

/// E08 S4 (V8) — libellé du bouton primaire SENSIBLE AU CAS (whitelist P4 fermée = exactement
/// deux kinds destructeurs) ; nom inconnu (outils P5) → repli « Approuver ».
pub fn libelle_approuver(nom: &str) -> &'static str {
    match nom {
        "write_artifact" => W_APPRUVER_ECRASAGE,
        "update_state" => W_APPRUVER_MISE_A_JOUR,
        _ => W_APPRUVER,
    }
}

/// E08 S4 (V8) — hauteur du bandeau d'approbation pour un contenu donné (mesure AVANT placement :
/// le bandeau grandit avec son contenu, jamais de troncature silencieuse).
fn hauteur_bandeau_approbation(ui: &egui::Ui, approb: &DonneesApprobation, largeur: f32, p: f32) -> f32 {
    let pad = 12.0 * p;
    let w = largeur - 2.0 * pad;
    let g_titre = galley_wrap(ui, W_APPROBATION_TITRE, 12.5, Color32::WHITE, w);
    let g_nom = galley_mono_wrap(ui, &approb.nom, 11.0, Color32::WHITE, w);
    let g_cible = galley_mono_wrap(ui, &approb.cible, 11.0, Color32::WHITE, w);
    let g_resume = galley_wrap(ui, &approb.resume, 12.5, Color32::WHITE, w);
    let g_hon = galley_wrap(ui, W_APPROBATION_HONNETETE, 10.5, Color32::WHITE, w);
    let g_boutons = galley(ui, libelle_approuver(&approb.nom), 12.0, Color32::WHITE);
    let hauteur_boutons = (g_boutons.size().y + 12.0 * p).max(30.0 * p);
    2.0 * pad + g_titre.size().y + g_nom.size().y + g_cible.size().y + g_resume.size().y + g_hon.size().y
        + hauteur_boutons + 5.0 * 6.0 * p
}

/// E08 S4 (V8) — peinture du bandeau entre le fil et le composer : skin idioomes DESIGN.md
/// (`panel-2-dark` + hairline `line-dark`, pas d'ombre, AUCUNE pulsation — la preuve « vivant »
/// est le dot pulsé), payload VERBATIM (`nom` mono 11 accent, `cible` mono 11 muted, `resume`
/// prose enveloppée), ligne d'honnêteté FAINT au-dessus des boutons nommés. Ni ✕, ni auto-focus :
/// les deux boutons sont atteignables au Tab ; `Entrée` n'active que le bouton focusé.
/// `focus_clavier` = focus clavier courant du shell (ligne clavier V8) : le bouton focusé porte
/// l'anneau 2 px accent (`FOCUS_RING_W`) ; l'activation par `Entrée` est routée par le shell.
pub fn peindre_bandeau_approbation(
    ui: &egui::Ui,
    rect: Rect,
    approb: &DonneesApprobation,
    alpha: f32,
    p: f32,
    actif: bool,
    focus_clavier: Option<super::rail::Stop>,
    gestes: &mut GestesChat,
) {
    let r = CornerRadius::same((12.0 * p).round() as u8); // rounded.md.
    ui.painter().rect_filled(rect, r, teinte(super::P2, alpha));
    ui.painter().rect_stroke(rect, r, Stroke::new(p, teinte(super::LINE, alpha)), egui::StrokeKind::Inside);

    let pad = 12.0 * p;
    let w = rect.width() - 2.0 * pad;
    let mut y = rect.min.y + pad;
    let g_titre = galley_wrap(ui, W_APPROBATION_TITRE, 12.5, teinte(super::TEXT, alpha), w);
    ui.painter().galley(pos2(rect.min.x + pad, y), g_titre.clone(), teinte(super::TEXT, alpha));
    y += g_titre.size().y + 6.0 * p;
    let g_nom = galley_mono_wrap(ui, &approb.nom, 11.0, teinte(super::ACCENT, alpha), w);
    let h_nom = g_nom.size().y;
    ui.painter().galley(pos2(rect.min.x + pad, y), g_nom, teinte(super::ACCENT, alpha));
    y += h_nom + 2.0 * p;
    let g_cible = galley_mono_wrap(ui, &approb.cible, 11.0, teinte(super::MUTED, alpha), w);
    let h_cible = g_cible.size().y;
    ui.painter().galley(pos2(rect.min.x + pad, y), g_cible, teinte(super::MUTED, alpha));
    y += h_cible + 6.0 * p;
    let g_resume = galley_wrap(ui, &approb.resume, 12.5, teinte(super::TEXT, alpha), w);
    let h_resume = g_resume.size().y;
    ui.painter().galley(pos2(rect.min.x + pad, y), g_resume, teinte(super::TEXT, alpha));
    y += h_resume + 6.0 * p;
    let g_hon = galley_wrap(ui, W_APPROBATION_HONNETETE, 10.5, teinte(super::FAINT, alpha), w);
    let h_hon = g_hon.size().y;
    ui.painter().galley(pos2(rect.min.x + pad, y), g_hon, teinte(super::FAINT, alpha));
    y += h_hon + 8.0 * p;

    // Boutons nommés : primaire aplati (button-primary DESIGN.md, idioome du composer) +
    // fantôme (panel-2-dark + liseré line-dark, comme « ■ Arrêter »). Pas d'auto-focus ; clic
    // seulement si la couche est au-dessus (discipline pile E03). Ligne clavier V8 : l'anneau
    // 2 px accent (`FOCUS_RING_W`) entoure le bouton FOCUSÉ ; les deux boutons se contractent à
    // .98 au pressage (idiome `PRESSED_SCALE` « États cliquables ») — `Entrée` sur le bouton
    // focusé est routé par le shell (même geste que le clic).
    let hauteur_bouton = 30.0 * p;
    let g_primaire = galley(ui, libelle_approuver(&approb.nom), 12.0, Color32::from_rgb(0xF4, 0xFA, 0xFF));
    let largeur_primaire = g_primaire.size().x + 24.0 * p;
    let rect_primaire = Rect::from_min_size(pos2(rect.min.x + pad, y), egui::vec2(largeur_primaire, hauteur_bouton));
    let r_bouton = CornerRadius::same((8.0 * p).round() as u8); // rounded.sm.
    let g_refus = galley(ui, W_REFUSER, 12.0, teinte(super::TEXT, alpha));
    let largeur_refus = g_refus.size().x + 24.0 * p;
    let rect_refus = Rect::from_min_size(
        pos2(rect_primaire.max.x + 8.0 * p, y),
        egui::vec2(largeur_refus, hauteur_bouton),
    );

    let mut scale_primaire = 1.0;
    let mut scale_refus = 1.0;
    if actif {
        // Décision délibérée : aucun raccourci global, aucun bouton par défaut — seuls les clics
        // (ou Entrée sur le bouton FOCUSÉ, routé par le shell) décident.
        let rep_primaire = ui.interact(rect_primaire, Id::new("chat_approuver"), Sense::click());
        let rep_refus = ui.interact(rect_refus, Id::new("chat_refuser"), Sense::click());
        scale_primaire = super::pressed_scale(ui, Id::new("chat_approuver_press"), rep_primaire.is_pointer_button_down_on());
        scale_refus = super::pressed_scale(ui, Id::new("chat_refuser_press"), rep_refus.is_pointer_button_down_on());
        if rep_primaire.clicked() {
            gestes.approuver = true;
        }
        if rep_refus.clicked() {
            gestes.refuser = true;
        }
    }

    // Anneau de focus clavier (idiome rail : accent 2 px, `StrokeKind::Middle`) — autour du
    // bouton focusé, pose stable (le ring ne se contracte pas avec le pressage).
    for (rect_bouton, focus) in [(rect_primaire, super::rail::Stop::BoutonApprouver), (rect_refus, super::rail::Stop::BoutonRefuser)] {
        if focus_clavier == Some(focus) {
            ui.painter().rect_stroke(
                rect_bouton.expand(super::rail::FOCUS_RING_W * p),
                CornerRadius::same(((8.0 + super::rail::FOCUS_RING_W) * p).round() as u8),
                Stroke::new(super::rail::FOCUS_RING_W * p, teinte(super::ACCENT, alpha)),
                egui::StrokeKind::Middle,
            );
        }
    }

    // Peinture à l'échelle pressée (scale .98 figé au pressage, retour fluide — idiome main.rs).
    let rect_primaire_peint = rect_a_lechelle(rect_primaire, scale_primaire);
    // Plan « dégradés conformes mockup » : bouton primary du comp (`linear-gradient(135deg,
    // var(--deep), var(--accent))`) — dégradé réel via [`crate::degrade`], teinte alpha de page
    // par tint multiplicateur ; l'aplati inventé #4692F0 est supprimé (même discipline que
    // [`crate::dashboard`] `bouton_primary`).
    crate::degrade::peindre_lineaire(
        ui.ctx(),
        &ui.painter(),
        rect_primaire_peint,
        135.0,
        super::ACCENT_DEEP,
        super::ACCENT,
        8.0 * p, // rounded.sm 8px
        crate::degrade::teinte_page(alpha),
    );
    ui.painter().galley(
        pos2(rect_primaire_peint.center().x - g_primaire.size().x * 0.5, rect_primaire_peint.center().y - g_primaire.size().y * 0.5),
        g_primaire,
        teinte(Color32::from_rgb(0xF4, 0xFA, 0xFF), alpha),
    );
    let rect_refus_peint = rect_a_lechelle(rect_refus, scale_refus);
    ui.painter().rect_filled(rect_refus_peint, r_bouton, teinte(super::P2, alpha));
    ui.painter().rect_stroke(rect_refus_peint, r_bouton, Stroke::new(p, teinte(super::LINE, alpha)), egui::StrokeKind::Inside);
    ui.painter().galley(
        pos2(rect_refus_peint.center().x - g_refus.size().x * 0.5, rect_refus_peint.center().y - g_refus.size().y * 0.5),
        g_refus,
        teinte(super::TEXT, alpha),
    );
}

/// E08 S4 (ligne clavier V8) — rect centré à l'échelle `s` (idiome pressé .98 « États
/// cliquables ») : le bouton se contracte vers son CENTRE, jamais vers un coin.
fn rect_a_lechelle(rect: Rect, s: f32) -> Rect {
    if (s - 1.0).abs() < f32::EPSILON {
        return rect;
    }
    let taille = rect.size() * s;
    Rect::from_min_size(rect.center() - taille / 2.0, taille)
}

/// Galley bicolore du flux streaming : texte + caret « ▍ » accent PULSANT en fin (K2 — la preuve
/// visuelle que le moteur vit). Les couleurs de section sont respectées par `Painter::galley`
/// (le paramètre `fallback` ne s'applique qu'aux sections sans couleur).
fn galley_avec_caret(ui: &egui::Ui, texte: &str, taille: f32, couleur: Color32, caret: Color32, largeur: f32) -> std::sync::Arc<egui::Galley> {
    let complet = format!("{texte}▍");
    let byte_texte = texte.len();
    let byte_fin = complet.len();
    let job = egui::text::LayoutJob {
        text: complet,
        sections: vec![
            egui::text::LayoutSection {
                leading_space: 0.0,
                byte_range: 0..byte_texte,
                format: egui::text::TextFormat { font_id: egui::FontId::new(taille, egui::FontFamily::Proportional), color: couleur, ..Default::default() },
            },
            egui::text::LayoutSection {
                leading_space: 0.0,
                byte_range: byte_texte..byte_fin,
                format: egui::text::TextFormat { font_id: egui::FontId::new(taille, egui::FontFamily::Proportional), color: caret, ..Default::default() },
            },
        ],
        wrap: egui::text::TextWrapping::wrap_at_width(largeur),
        ..Default::default()
    };
    ui.ctx().fonts(|f| f.layout_job(job))
}

/// Peint le panneau chat dans `rect` (déjà transformé par la pose courante au rail). `actif` =
/// couche du dessus (seule elle est interactive). E14-REQ-04 — ouverture du chat = signature
/// face-pop comme toute fenêtre de la pile : le transform géométrique (scale/rotateY/translate)
/// et le voile de fade sont portés par le rail (`NavState` + `rect_transforme` + `voile_fade`).
/// Le paramètre `tween` ne porte PLUS le canal d'opacité depuis le shell (E14 S2 G4 : le
/// voile du rail porte le fade, l'alpha interne reste à 1 pendant le tween — arbitrage tracé
/// au dispatch rail) ; il subsiste pour les tests du module et les fades internes futurs.
/// L'ancien tween E06 « fade + montée 12 px SANS face-pop » (le commentaire périmé du plan S2
/// est recopié ici) est remplacé par la signature.
/// `budget` = `budget_calibre` des Réglages (Option, AD-6) : gate du « · X % du contexte ».
/// Garde pure de la surveillance collage : sans preuve de vision du gate, un collage non-textuel
/// arme la ligne muted E06 ; avec `vision: true`, jamais. Les autres conditions (actif, modèle
/// choisi, focus composer, touche de collage) sont nécessaires dans tous les cas.
fn collage_a_surveiller(vision_prouvee: bool, actif: bool, modele_vide: bool, focus_composer: bool, touche_collage: bool) -> bool {
    !vision_prouvee && actif && !modele_vide && focus_composer && touche_collage
}
/// Essai de collage OBSERVABLE : egui-winit intercepte Ctrl/Cmd+V et ne produit
/// que `Event::Paste` (texte) — avec un presse-papiers image seul, AUCUN événement
/// n'arrive à la frappe ; seul le RELÂCHEMENT de V (avec Ctrl encore tenu) est
/// visible. La détection sur `i.modifiers`/`key_pressed` ne peut donc jamais voir
/// le collage image (constaté 2026-12-29, harnais + captures).
fn touche_collage_pressee(ui: &egui::Ui) -> bool {
    ui.input(|i| i.events.iter().any(|e| match e {
        egui::Event::Paste(_) => true,
        egui::Event::Key { key: egui::Key::V, pressed: false, modifiers, .. } => modifiers.ctrl || modifiers.command,
        _ => false,
    }))
}

pub fn peindre_chat(
    ui: &mut egui::Ui,
    rect: Rect,
    etat: &mut EtatChat,
    modele: &str,
    actif: bool,
    tween: f32,
    budget: Option<usize>,
    focus_clavier: Option<super::rail::Stop>,
    vision_prouvee: bool,
) -> GestesChat {
    let mut gestes = GestesChat::default();
    // Dépôt de fichiers : même validation que le bouton joindre.
    for f in ui.input(|i| i.raw.dropped_files.clone()) {
        let Some(path) = f.path else { continue; };
        if !vision_prouvee { etat.ligne_mutee = Some(W_COLLAGE_MUTE.to_owned()); continue; }
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
        if matches!(ext.as_str(), "mp4" | "webm" | "mov" | "avi") { etat.ligne_mutee = Some(W_VIDEO.to_owned()); continue; }
        joindre_fichier(etat, &path);
    }
    let p = ui.pixels_per_point();
    let alpha = tween.clamp(0.0, 1.0);
    // E14-REQ-04 — plus de montée 12 px propre à E06 : le translate de la pose dwPop (porté
    // par le rail via `rect_transforme`) remplace le mouvement — taille de police constante
    // (leçon V2b slice 6), seul le rect est transformé.

    // Carte : fond panel-dark + liseré 1 px line-dark, radius rounded.lg 14 px.
    let r = CornerRadius::same((14.0 * p).round() as u8);
    ui.painter().rect_filled(rect, r, teinte(super::PANEL, alpha));
    ui.painter().rect_stroke(rect, r, Stroke::new(p, teinte(super::LINE, alpha)), egui::StrokeKind::Middle);

    let pad = 20.0 * p;
    let entree_h = 62.0 * p;
    let modele_vide = modele.trim().is_empty();

    // Détection collage NON-TEXTUELLE : le snapshot est pris AVANT que le TextEdit ne traite le
    // presse-papiers ce frame (une image n'insère RIEN → le composer ne bouge pas → refus muted).
    // Le focus du composer est EXIGÉ : un Ctrl+V ailleurs (palette, fil) ne doit jamais afficher
    // une ligne muted fausse.
    // Sans preuve de vision du gate (INV-2), la surveillance arme la ligne muted E06 ; avec
    // `vision: true`, l'affirmation « texte pour l'instant » serait fausse (4.2 livrera l'éditeur).
    let collagepresse = collage_a_surveiller(
        vision_prouvee,
        actif,
        modele_vide,
        ui.memory(|m| m.has_focus(Id::new("chat_composer"))),
        touche_collage_pressee(ui) || ui.input(|i| i.key_pressed(egui::Key::Insert) && i.modifiers.shift),
    );
    if collagepresse {
        etat.collage_surveille = true;
        etat.composer_avant_collage = etat.texte_composer();
    }

    // --- En-tête / fil / composer ----------------------------------------------------------------
    peindre_entete(ui, rect, etat, pad, entree_h, alpha, actif, budget, &mut gestes);

    // E10-REQ-04 — barre de budget 3 px entre en-tête et fil : MÊME compteur que la caption
    // (`tokens_affiches`, corrigé par l'usage serveur à `TourFini` — AD-6) et MÊME gate ; masquée
    // sans budget ou compteur 0 (jamais de jauge sur du vide, INV-2). Au dépassement : pleine à
    // 100 %, AUCUNE couleur nouvelle (la conséquence vit dans la ligne typée du moteur).
    let barre = barre_visible(etat.tokens_affiches, budget);
    let barre_h = 3.0 * p;
    if barre {
        let budget_b = budget.unwrap_or(0);
        let y_barre = rect.top() + entree_h;
        let piste = Rect::from_min_max(pos2(rect.left(), y_barre), pos2(rect.right(), y_barre + barre_h));
        // Piste line-dark — peinte SEULEMENT avec la barre (géométrie chat E06 gelée sinon).
        ui.painter().rect_filled(piste, CornerRadius::ZERO, teinte(super::LINE, alpha));
        let largeur = largeur_remplissage(etat.tokens_affiches.unwrap_or(0), budget_b) * rect.width();
        if largeur > 0.0 {
            // Remplissage dégradé `accent-deep → accent` (progress fill LÉGAL DESIGN.md) : CE
            // mesh 4 sommets est le SEUL dégradé mesh du repo — il reste CONFORME et volontairement
            // inchangé (barre « Never » du plan « dégradés conformes mockup ») ; les autres sites
            // sont passés au helper partagé [`crate::degrade`] (textures procédurales).
            let deep = super::ACCENT_DEEP;
            let accent = super::ACCENT;
            let mesh = egui::epaint::Mesh {
                vertices: vec![
                    egui::epaint::Vertex { pos: piste.min, uv: pos2(0.0, 0.0), color: teinte(deep, alpha) },
                    egui::epaint::Vertex { pos: pos2(piste.min.x, piste.max.y), uv: pos2(0.0, 0.0), color: teinte(deep, alpha) },
                    egui::epaint::Vertex { pos: pos2(piste.min.x + largeur, piste.min.y), uv: pos2(0.0, 0.0), color: teinte(accent, alpha) },
                    egui::epaint::Vertex { pos: pos2(piste.min.x + largeur, piste.max.y), uv: pos2(0.0, 0.0), color: teinte(accent, alpha) },
                ],
                indices: vec![0, 1, 2, 2, 1, 3],
                ..Default::default()
            };
            ui.painter().add(egui::epaint::Shape::Mesh(std::sync::Arc::new(mesh)));
        }
    }

    let corps_haut = rect.top() + entree_h + if barre { barre_h } else { 0.0 };
    let pied_h = 18.0 * p; // ligne d'aide « Échap referme · clic hors panneau ».
    // Le cadre suit les lignes « vues » (retours explicites + enveloppe visuelle de l'editeur),
    // pas seulement les `\n` : un bloc long sans saut s'enveloppe et doit pousser le cadre.
    let lignes = if modele_vide {
        1
    } else {
        lignes_vues(ui, &etat.texte_composer(), largeur_enveloppe_composer(rect, p))
    };
    // Hauteur FIXE sur les lignes de texte : les images n'ajoutent aucune hauteur
    // (demande Gilles 2026-12-29 — les vignettes se bornent au cadre, scroll interne).
    let hauteur_compo = if modele_vide { 34.0 * p } else { hauteur_composer(lignes, p) };
    let lignes_eff = lignes;
    let composer_haut = rect.bottom() - pied_h - hauteur_compo - 8.0 * p;

    let focus_bandeau =
        matches!(focus_clavier, Some(super::rail::Stop::BoutonApprouver) | Some(super::rail::Stop::BoutonRefuser));
    peindre_composer(ui, etat, modele_vide, actif, alpha, p, rect, composer_haut, hauteur_compo, lignes_eff, focus_bandeau, vision_prouvee, budget, &mut gestes);

    // Signal « déjà vierge » (story 3.2) — ligne FAINT transitoire au-dessus du composer,
    // idiome `ligne_mutee` (pas de toast dans le Rust shippé). Le brouillon est préservé.
    if etat.signal_deja_vierge {
        let g = galley_wrap(ui, W_DEJA_VIERGE, 10.5, teinte(super::FAINT, alpha), rect.width() - 2.0 * pad);
        ui.painter().galley(pos2(rect.left() + pad, composer_haut - g.size().y - 8.0 * p), g, teinte(super::FAINT, alpha));
    }
    // Ligne muted du collage non-texte (au-dessus du composer, s'efface à la saisie réelle).
    if !etat.signal_deja_vierge {
        if let Some(mutee) = &etat.ligne_mutee {
            let g = galley_wrap(ui, mutee, 11.0, teinte(super::MUTED, alpha), rect.width() - 2.0 * pad);
            ui.painter().galley(pos2(rect.left() + pad, composer_haut - g.size().y - 8.0 * p), g, teinte(super::MUTED, alpha));
        }
    }

    // E08 S4 (V8) — le bandeau d'approbation vit ENTRE le fil et le composer : il prend sa
    // place dans le flex du fil (jamais scrollé, toujours visible), géométrie du panneau gelée.
    // Payload INCOMPLET (INV-2) = ligne honnête à sa place — jamais un bouton fabriqué.
    let bas_fil = composer_haut - 10.0 * p;
    let bas_fil = match etat.approbation.as_ref() {
        Some(approb) if approb.complet => {
            let largeur = rect.width() - 2.0 * pad;
            let hauteur = hauteur_bandeau_approbation(ui, approb, largeur, p);
            let bas = composer_haut - 8.0 * p;
            let haut = bas - hauteur;
            peindre_bandeau_approbation(ui, Rect::from_min_max(pos2(rect.left() + pad, haut), pos2(rect.right() - pad, bas)), approb, alpha, p, actif, focus_clavier, &mut gestes);
            haut - 6.0 * p
        }
        Some(_) => {
            // INV-2 — payload incomplet : la ligne honnête à la place du bandeau (aucun bouton).
            let g = galley_wrap(ui, W_APPROBATION_INDISPONIBLE, 10.5, teinte(super::FAINT, alpha), rect.width() - 2.0 * pad);
            let hauteur = g.size().y;
            let bas = composer_haut - 8.0 * p;
            ui.painter().galley(pos2(rect.left() + pad, bas - hauteur), g, teinte(super::FAINT, alpha));
            bas - hauteur - 6.0 * p
        }
        None => bas_fil,
    };
    // Story 3.2 — bandeau de confirmation sous l'en-tête (tokens + ✕ restent visibles) : le
    // fil descend de sa hauteur, jamais scrollé ni masqué.
    let fil_haut = if etat.confirmation_effacement {
        let largeur = rect.width() - 2.0 * pad;
        let hauteur = hauteur_bandeau_effacement(ui, etat, largeur, p);
        peindre_bandeau_effacement(
            ui,
            Rect::from_min_max(pos2(rect.left() + pad, corps_haut), pos2(rect.right() - pad, corps_haut + hauteur)),
            etat,
            alpha,
            p,
            actif,
            &mut gestes,
        );
        corps_haut + hauteur
    } else {
        corps_haut
    };
    let fil_rect = Rect::from_min_max(pos2(rect.left() + 6.0 * p, fil_haut), pos2(rect.right() - 6.0 * p, bas_fil));
    peindre_fil(ui, fil_rect, etat, modele_vide, alpha, p, actif, &mut gestes);

    // Pied contractuel FAINT 10.5 px (idiome des couches E03).
    let g_aide = galley(ui, W_PIED, 10.5, teinte(super::FAINT, alpha));
    ui.painter().galley(
        pos2(rect.right() - pad - g_aide.size().x, rect.bottom() - pied_h * 0.5 - g_aide.size().y * 0.5),
        g_aide,
        teinte(super::FAINT, alpha),
    );

    // Verdict collage : texte inséré → saisie réelle (ligne muted s'efface) ; rien bougé au
    // relâchement des modificateurs → collage non-texte (frontière honnête, jamais un dot rouge).
    if etat.collage_surveille {
        if etat.texte_composer() != etat.composer_avant_collage {
            etat.collage_surveille = false;
            etat.ligne_mutee = None;
        } else if !ui.input(|i| i.modifiers.ctrl || i.modifiers.command || i.modifiers.shift) {
            etat.collage_surveille = false;
            etat.ligne_mutee = Some(W_COLLAGE_MUTE.to_owned());
        }
    }

    // Focus du composer demandé (ouverture, clic carte, envoi) — une frame, puis relâché.
    if etat.focus_composer && !modele_vide {
        ui.ctx().memory_mut(|m| m.request_focus(Id::new("chat_composer")));
        etat.focus_composer = false;
    }

    gestes
}

#[allow(clippy::too_many_arguments)]
fn peindre_entete(
    ui: &mut egui::Ui,
    rect: Rect,
    etat: &EtatChat,
    pad: f32,
    entree_h: f32,
    alpha: f32,
    actif: bool,
    budget: Option<usize>,
    gestes: &mut GestesChat,
) {
    let p = ui.pixels_per_point();
    let cy = rect.top() + entree_h * 0.5;

    // Avatar hue de l'agent (couleur-data FNV-1a du code — memo Winston pt 3) + initiale.
    let hue = bmad_core::hue_avatar(&etat.agent_code);
    let rayon = 17.0 * p;
    let centre_avatar = pos2(rect.left() + pad + rayon, cy);
    ui.painter().circle_filled(centre_avatar, rayon, teinte(couleur_avatar(hue), alpha));
    let initiale = etat.agent_name.chars().next().unwrap_or('?').to_uppercase().collect::<String>();
    let g_init = galley(ui, &initiale, 15.0, teinte(super::BG_DARK, alpha));
    ui.painter().galley(
        pos2(centre_avatar.x - g_init.size().x * 0.5, centre_avatar.y - g_init.size().y * 0.5),
        g_init,
        teinte(super::BG_DARK, alpha),
    );

    // Nom en graisse max du panneau (800 simulé par double tracé, idiome reglages) + rôle caption
    // + ligne d'honnêteté (arc E06-REQ-05).
    let x_texte = centre_avatar.x + rayon + 12.0 * p;
    let g_nom = galley(ui, &etat.agent_name, 15.0, teinte(super::TEXT, alpha));
    ui.painter().galley(pos2(x_texte, rect.top() + 9.0 * p), g_nom.clone(), teinte(super::TEXT, alpha));
    ui.painter().galley(pos2(x_texte + 0.5 * p, rect.top() + 9.0 * p), g_nom, teinte(super::TEXT, alpha)); // double tracé = 800.
    if !etat.agent_title.is_empty() {
        let g_role = galley(ui, &etat.agent_title, 11.0, teinte(super::MUTED, alpha));
        ui.painter().galley(pos2(x_texte, rect.top() + 29.0 * p), g_role, teinte(super::MUTED, alpha));
    }
    let g_hon = galley(ui, etat.honnetete(), 10.5, teinte(super::FAINT, alpha));
    ui.painter().galley(pos2(x_texte, rect.top() + 44.0 * p), g_hon, teinte(super::FAINT, alpha));

    // ✕ (même effet qu'Esc sur le haut de pile) — actif seulement si la couche est au-dessus.
    let xbtn = 26.0 * p;
    let rect_x = Rect::from_min_size(pos2(rect.right() - pad - xbtn, rect.top() + (entree_h - xbtn) * 0.5), egui::vec2(xbtn, xbtn));
    if actif {
        let resp = ui.interact(rect_x, Id::new("chat_fermer"), Sense::click());
        if resp.clicked() {
            gestes.fermer = true;
        }
        let croix_color = if resp.hovered() { teinte(super::TEXT, alpha) } else { teinte(super::FAINT, alpha) };
        let stroke = Stroke::new(1.6 * p, croix_color);
        let m = 8.0 * p;
        ui.painter().line_segment([rect_x.min + egui::vec2(m, m), rect_x.max - egui::vec2(m, m)], stroke);
        ui.painter().line_segment([pos2(rect_x.max.x - m, rect_x.min.y + m), pos2(rect_x.min.x + m, rect_x.max.y - m)], stroke);
    }

    // Story 3.2 — « + Nouvelle conversation » : inséré ENTRE la micro-caption tokens et le ✕
    // (comp validé). La caption se décale à gauche du bouton ; le clic ne fait que remonter le
    // geste — le shell décide (bandeau / signal vierge, jamais d'effacement au clic nu).
    let rect_btn = rect_bouton_nouvelle_conversation(ui, rect, pad, entree_h, p);
    let r_btn = CornerRadius::same((rect_btn.height() * 0.5).round() as u8);
    let resp = if actif {
        ui.interact(rect_btn, Id::new("chat_nouvelle_conversation"), Sense::click())
    } else {
        ui.interact(rect_btn, Id::new("chat_nouvelle_conversation"), Sense::hover())
    };
    if resp.clicked() {
        gestes.nouvelle_conversation = true;
    }
    let survol = resp.hovered();
    let g_texte = galley(ui, W_NOUVELLE_CONVERSATION, 11.5, teinte(if survol { super::TEXT } else { super::MUTED }, alpha));
    ui.painter().rect_filled(rect_btn, r_btn, teinte(if survol { accent_soft() } else { super::P2 }, alpha));
    ui.painter().rect_stroke(
        rect_btn,
        r_btn,
        Stroke::new(p, teinte(if survol { super::ACCENT } else { super::LINE }, alpha * if survol { 0.55 } else { 1.0 })),
        egui::StrokeKind::Inside,
    );
    // `+` dessiné en deux traits (idiome du ✕ ci-dessus) : aucun glyphe de police, donc
    // aucun tofu possible — le signe est géométrique, pas typographique.
    let emprise = EMPRISE_PLUS * p;
    let x_plus = rect_btn.center().x - (emprise + ECART_PLUS_TEXTE * p + g_texte.size().x) * 0.5;
    let cy = rect_btn.center().y;
    let stroke_plus = Stroke::new(1.6 * p, teinte(super::ACCENT, alpha));
    ui.painter().line_segment([pos2(x_plus, cy), pos2(x_plus + emprise, cy)], stroke_plus);
    ui.painter().line_segment(
        [pos2(x_plus + emprise * 0.5, cy - emprise * 0.5), pos2(x_plus + emprise * 0.5, cy + emprise * 0.5)],
        stroke_plus,
    );
    ui.painter().galley(
        pos2(x_plus + emprise + ECART_PLUS_TEXTE * p, cy - g_texte.size().y * 0.5),
        g_texte,
        teinte(if survol { super::TEXT } else { super::MUTED }, alpha),
    );

    // Micro-caption tokens (E06-REQ-04) : « N tok », masquée tant qu'aucun token n'est dépensé ;
    // le « · X % du contexte » suit le budget résolu que `chat_args` passe TOUJOURS (`Some`
    // `budget_effectif` : knob ou défaut du contrat — option A V10), donc affiché dès qu'un budget
    // est passé (AD-6) ; `None` ne subsiste que pour les appelants sans budget résolu.
    if let Some(caption) = micro_caption(etat.tokens_affiches.unwrap_or(0), budget, etat.compacte) {
        let g_tok = galley(ui, &caption, 10.5, teinte(super::FAINT, alpha));
        ui.painter().galley(
            pos2(rect_btn.min.x - 10.0 * p - g_tok.size().x, rect.top() + 12.0 * p),
            g_tok,
            teinte(super::FAINT, alpha),
        );
    }
}

/// Géométrie du bouton « + Nouvelle conversation » (en-tête, entre caption et ✕) : hauteur
/// 28 px, largeur = emprise du `+` dessiné + écart + libellé + 26 px de padding horizontal,
/// bord droit à 10 px du ✕. Pure — partagée par la peinture et les tests de routage.
pub fn rect_bouton_nouvelle_conversation(ui: &egui::Ui, rect: Rect, pad: f32, entree_h: f32, p: f32) -> Rect {
    let g_texte = galley(ui, W_NOUVELLE_CONVERSATION, 11.5, Color32::WHITE);
    let largeur = EMPRISE_PLUS * p + ECART_PLUS_TEXTE * p + g_texte.size().x + 26.0 * p;
    let hauteur = 28.0 * p;
    Rect::from_min_size(
        pos2(rect.right() - pad - 26.0 * p - 10.0 * p - largeur, rect.top() + (entree_h - hauteur) * 0.5),
        egui::vec2(largeur, hauteur),
    )
}

/// Largeurs des deux boutons du bandeau de confirmation (Effacer accent / Annuler fantôme).
fn largeurs_boutons_bandeau_effacement(ui: &egui::Ui, p: f32) -> (f32, f32) {
    (
        galley(ui, W_EFFACER_CONVERSATION, 12.0, Color32::WHITE).size().x + 32.0 * p,
        galley(ui, W_ANNULER, 12.0, Color32::WHITE).size().x + 26.0 * p,
    )
}

/// Hauteur du bandeau de confirmation (mesure avant placement, idiome approbation) : le
/// texte enveloppé dans la largeur restante après les boutons, plancher = bouton 30 px.
fn hauteur_bandeau_effacement(ui: &egui::Ui, etat: &EtatChat, largeur: f32, p: f32) -> f32 {
    let (w_eff, w_ann) = largeurs_boutons_bandeau_effacement(ui, p);
    let largeur_texte = (largeur - 2.0 * 18.0 * p - w_eff - w_ann - 14.0 * p - 8.0 * p).max(120.0 * p);
    let g = galley_wrap(
        ui,
        &texte_bandeau_effacement(&etat.agent_name, !segments_vides(&etat.segments)),
        12.0,
        Color32::WHITE,
        largeur_texte,
    );
    g.size().y.max(30.0 * p) + 20.0 * p
}

/// Bandeau de confirmation sous l'en-tête (comp `.cfirm`, idiome AD-36) : fond SOFT, hairline
/// basse, texte MUTED (suffixe brouillon inclus dans le texte pur), « Effacer la conversation »
/// en dégradé accent + « Annuler » fantôme. Le fil et les tokens restent visibles dessous.
fn peindre_bandeau_effacement(
    ui: &mut egui::Ui,
    rect: Rect,
    etat: &EtatChat,
    alpha: f32,
    p: f32,
    actif: bool,
    gestes: &mut GestesChat,
) {
    ui.painter().rect_filled(rect, CornerRadius::ZERO, teinte(super::SOFT, alpha));
    ui.painter().line_segment(
        [pos2(rect.min.x, rect.max.y), pos2(rect.max.x, rect.max.y)],
        Stroke::new(p, teinte(super::LINE, alpha)),
    );
    let (w_eff, w_ann) = largeurs_boutons_bandeau_effacement(ui, p);
    let hauteur_bouton = 30.0 * p;
    let y_bouton = rect.min.y + (rect.height() - hauteur_bouton) * 0.5;
    let rect_eff = Rect::from_min_size(pos2(rect.max.x - 18.0 * p - w_eff, y_bouton), egui::vec2(w_eff, hauteur_bouton));
    let rect_ann = Rect::from_min_size(pos2(rect_eff.min.x - 8.0 * p - w_ann, y_bouton), egui::vec2(w_ann, hauteur_bouton));
    let largeur_texte = (rect.width() - 2.0 * 18.0 * p - w_eff - w_ann - 14.0 * p - 8.0 * p).max(120.0 * p);
    let g_texte = galley_wrap(
        ui,
        &texte_bandeau_effacement(&etat.agent_name, !segments_vides(&etat.segments)),
        12.0,
        teinte(super::MUTED, alpha),
        largeur_texte,
    );
    ui.painter().galley(pos2(rect.min.x + 18.0 * p, rect.min.y + (rect.height() - g_texte.size().y) * 0.5), g_texte, teinte(super::MUTED, alpha));
    if actif {
        if ui.interact(rect_eff, Id::new("chat_effacer_conversation"), Sense::click()).clicked() {
            gestes.effacer = true;
        }
        if ui.interact(rect_ann, Id::new("chat_annuler_effacement"), Sense::click()).clicked() {
            gestes.annuler_effacement = true;
        }
    }
    let r_bouton = CornerRadius::same((8.0 * p).round() as u8);
    let g_eff = galley(ui, W_EFFACER_CONVERSATION, 12.0, Color32::from_rgb(0xF4, 0xFA, 0xFF));
    crate::degrade::peindre_lineaire(ui.ctx(), &ui.painter(), rect_eff, 135.0, super::ACCENT_DEEP, super::ACCENT, 8.0 * p, crate::degrade::teinte_page(alpha));
    ui.painter().galley(
        pos2(rect_eff.center().x - g_eff.size().x * 0.5, rect_eff.center().y - g_eff.size().y * 0.5),
        g_eff,
        teinte(Color32::from_rgb(0xF4, 0xFA, 0xFF), alpha),
    );
    let g_ann = galley(ui, W_ANNULER, 12.0, teinte(super::TEXT, alpha));
    ui.painter().rect_filled(rect_ann, r_bouton, teinte(super::P2, alpha));
    ui.painter().rect_stroke(rect_ann, r_bouton, Stroke::new(p, teinte(super::LINE, alpha)), egui::StrokeKind::Inside);
    ui.painter().galley(
        pos2(rect_ann.center().x - g_ann.size().x * 0.5, rect_ann.center().y - g_ann.size().y * 0.5),
        g_ann,
        teinte(super::TEXT, alpha),
    );
}

/// Fil : bloc vide re-évalué (modele live), sinon ScrollArea `stick_to_bottom` — le fil suit le
/// flux tant qu'on est en bas ; scroller vers le haut PAUSE le suivi (jamais de rappel brutal),
/// revenir en bas le reprend (contrat EXPERIENCE § états).
fn peindre_fil(
    ui: &mut egui::Ui,
    fil_rect: Rect,
    etat: &mut EtatChat,
    modele_vide: bool,
    alpha: f32,
    p: f32,
    actif: bool,
    gestes: &mut GestesChat,
) {
    if modele_vide {
        // Bloc vide re-évalué chaque frame depuis le `modele` live du shell : pas d'impasse
        // périmée — bouton « Ouvrir les Réglages », composer désactivé.
        let g = galley_wrap(ui, W_BLOC_VIDE, 12.5, teinte(super::MUTED, alpha), (fil_rect.width() * 0.72).min(460.0 * p));
        let (largeur_g, hauteur_g) = (g.size().x, g.size().y);
        let centre = pos2(fil_rect.center().x, fil_rect.center().y - hauteur_g * 0.5 - 18.0 * p);
        ui.painter().galley(pos2(centre.x - largeur_g * 0.5, centre.y), g, teinte(super::MUTED, alpha));
        let g_btn = galley(ui, W_OUVRIR_REGLAGES, 12.0, teinte(super::TEXT, alpha));
        let rect_btn = Rect::from_center_size(
            pos2(fil_rect.center().x, fil_rect.center().y + hauteur_g * 0.5 + 22.0 * p),
            egui::vec2(g_btn.size().x + 28.0 * p, 32.0 * p),
        );
        let r_pill = CornerRadius::same((rect_btn.height() / 2.0).round() as u8);
        ui.painter().rect_filled(rect_btn, r_pill, teinte(accent_soft(), alpha));
        ui.painter().rect_stroke(rect_btn, r_pill, Stroke::new(p, teinte(super::ACCENT, alpha * 0.6)), egui::StrokeKind::Inside);
        ui.painter().galley(
            pos2(rect_btn.center().x - g_btn.size().x * 0.5, rect_btn.center().y - g_btn.size().y * 0.5),
            g_btn,
            teinte(super::TEXT, alpha),
        );
        if ui.interact(rect_btn, Id::new("chat_ouvrir_reglages"), Sense::click()).clicked() {
            gestes.ouvrir_reglages = true;
        }
        return;
    }

    // Caret pulsé du flux (K2) : alpha sinusoïdal ~0.9 s — échantillonné au mur (unix_time).
    let t = ui.input(|i| i.time) as f32;
    let pulse_caret = 0.35 + 0.65 * (0.5 + 0.5 * (std::f32::consts::TAU * t / 0.9).sin());
    let caret = teinte(super::ACCENT.gamma_multiply(pulse_caret), alpha);
    let streaming = etat.phase == Phase::Streaming;

    // Le fil est ALLOUÉ dans `fil_rect` (ui enfant) : sans ça le ScrollArea naît au curseur de
    // l'ui plein écran de l'Area `couches_overlay` et `stick_to_bottom` ancre le contenu en bas
    // à l'écran (constaté sur captures — revue visuelle E06).
    ui.allocate_new_ui(egui::UiBuilder::new().max_rect(fil_rect), |ui| {
        egui::ScrollArea::vertical()
            .id_salt("chat_fil")
            .max_height(fil_rect.height())
            .stick_to_bottom(true)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let derniere = etat.bulles.len().saturating_sub(1);
                for (i, bulle) in etat.bulles.iter().enumerate() {
                    peindre_bulle(ui, bulle, alpha, p, streaming && i == derniere, caret, i, actif, gestes);
                }
                peindre_fin_fil(ui, etat, alpha, p, gestes);
            });
    });
}

/// Placement du caret « au bout de la queue brute si le rendu est en retard » : dans la QUEUE
/// si elle existe, sinon dans le DERNIER bloc rendu (section accent pulsante de `md_peinture`).
/// Pur — le placement est asserté par `placement_du_caret_assert` (VG-B/IA-04).
fn placer_caret_dans_queue(caret: bool, queue_non_vide: bool) -> bool {
    caret && queue_non_vide
}

/// Une bulle : chat-bubble-me (gradient deep→accent aplati — même arbitrage que le core du logo)
/// ou chat-bubble-ai (panel-2-dark + liseré line-dark) ; max-width 78 %, jeton long casse
/// (wrap), note FAINT dessous si annulation/relecture.
///
/// E10-REQ-02 : la bulle ASSISTANTE est rendue en markdown (même vocabulaire de blocs que la
/// preview) avec sa queue brute en texte verbatim (jamais de marqueurs parasites une frame) et
/// son caret en bout de queue ; la bulle UTILISATEUR reste brute verbatim — jamais rendu, jamais
/// affordance lien (les mots de Gilles sont immuables à l'écran).
#[allow(clippy::too_many_arguments)]
fn peindre_bulle(
    ui: &mut egui::Ui,
    bulle: &Bulle,
    alpha: f32,
    p: f32,
    caret: bool,
    couleur_caret: Color32,
    idx: usize,
    actif: bool,
    gestes: &mut GestesChat,
) {
    let largeur_dispo = ui.available_size().x;
    let max_largeur = (largeur_dispo * 0.78).min(560.0 * p);
    let couleur_texte = teinte(super::TEXT, alpha);
    let pad_x = 12.0 * p;
    let pad_y = 9.0 * p;
    let r_bulle = CornerRadius::same((12.0 * p).round() as u8); // rounded.md ~11-13.

    // E11 S2 (V10 surface 3) — ligne FAINT AU-DESSUS de la bulle ASSISTANTE : le fait nommé une
    // fois par tour (idiome `ligne_refus` — ni bulle, ni modal, ni bandeau, ni pulsation).
    if bulle.note_resume && !bulle.moi {
        let g_note = galley_wrap(ui, W_RESUME_NOTE, 10.5, teinte(super::FAINT, alpha), largeur_dispo);
        let rangee = Rect::from_min_size(ui.cursor().min, egui::vec2(largeur_dispo, g_note.size().y));
        ui.allocate_rect(rangee, Sense::hover());
        ui.painter().galley(rangee.min, g_note, teinte(super::FAINT, alpha));
        ui.add_space(4.0 * p);
    }

    let rect = if !bulle.moi {
        // --- Bulle ASSISTANTE : markdown rendu + queue brute -------------------------------
        let (rendable, mut queue) = markdown::separer_rendable(&bulle.texte);
        // Caret « au bout de la queue brute si le rendu est en retard » : dans la queue si elle
        // existe, sinon dans le dernier bloc rendu (section accent pulsant de `md_peinture`).
        let caret_dans_queue = placer_caret_dans_queue(caret, !queue.is_empty());
        if caret_dans_queue {
            queue.push('▍');
        }
        let doc = markdown::parse(&rendable);
        let plan = md_peinture::planifier(
            ui,
            &doc,
            &queue,
            if caret && !caret_dans_queue { Some(couleur_caret) } else { None },
            max_largeur,
            md_peinture::Echelle::Bulle,
            alpha,
        );
        let hauteur = plan.hauteur + 2.0 * pad_y;
        let largeur_bulle = (plan.largeur_contenu + 2.0 * pad_x).min(largeur_dispo);

        // Rangée pleine largeur allouée (le fil reste dans le layout du ScrollArea).
        let rangee = Rect::from_min_size(ui.cursor().min, egui::vec2(largeur_dispo, hauteur));
        ui.allocate_rect(rangee, Sense::hover());
        let rect = Rect::from_min_size(pos2(rangee.min.x, rangee.min.y), egui::vec2(largeur_bulle, hauteur));
        ui.painter().rect_filled(rect, r_bulle, teinte(super::P2, alpha));
        ui.painter().rect_stroke(rect, r_bulle, Stroke::new(p, teinte(super::LINE, alpha)), egui::StrokeKind::Inside);
        // Contenu rendu : clip INTERSECTÉ (viewport du ScrollArea ∩ bulle). `set_clip_rect`
        // REMPLACE le clip : sans ça, la partie haute d'une bulle haute — que `stick_to_bottom`
        // pousse au-dessus du viewport — échappait au viewport et fuyait hors du panneau par-
        // dessus le titlebar et l'en-tête (bug signalé par Gilles, revue visuelle 2026-12-24,
        // capture `.tmp-review/captures-e10/bmad-e10-revue-03-bug-gilles.png`).
        let mut peintre = ui.painter().with_clip_rect(rect);
        let clic = md_peinture::peindre(
            &plan,
            ui,
            &mut peintre,
            pos2(rect.min.x + pad_x, rect.min.y + pad_y),
            actif,
            Id::new(("chat_lien", idx)),
        );
        if let Some((cible, _rect)) = clic {
            gestes.lien = Some(cible);
        }
        rect
    } else {
        // --- Bulle UTILISATEUR : brute verbatim, AUCUNE affordance (contrat E10-REQ-02) ------
        let g = if caret {
            galley_avec_caret(ui, &bulle.texte, 13.0, couleur_texte, couleur_caret, max_largeur)
        } else {
            galley_wrap(ui, &bulle.texte, 13.0, couleur_texte, max_largeur)
        };
        let hauteur = g.size().y + 2.0 * pad_y;
        let largeur_bulle = (g.size().x + 2.0 * pad_x).min(largeur_dispo);

        let rangee = Rect::from_min_size(ui.cursor().min, egui::vec2(largeur_dispo, hauteur));
        ui.allocate_rect(rangee, Sense::hover());
        let x_bulle = rangee.max.x - largeur_bulle;
        let rect = Rect::from_min_size(pos2(x_bulle, rangee.min.y), egui::vec2(largeur_bulle, hauteur));
        // chat-bubble-me : linear-gradient(135deg, rgba(61,127,232,.28), rgba(90,162,255,.12))
        // + border rgba(90,162,255,.4) — dégradé RÉEL via [`crate::degrade`] (plan « dégradés
        // conformes mockup » ; l'aplati inventé #4A92F0 est supprimé). La teinte alpha de page
        // (glissement du panneau) passe par le tint multiplicateur de `Painter::image` (GRAD-6) :
        // le dégradé se fonde avec la page comme l'alpha codé le faisait avant.
        // comp rgba(61,127,232,.28) = byte 71 ; calibré par mesure (plan « recalibrage famille
        // translucide ») : stop gauche de la bulle — app (50,90,154) vs composé sRGB du comp sur
        // le fond réel mesuré (26,30,38) = (36,57,92) (cible travaillée, dash.png ne contient pas
        // de bulle) — delta gamma ~0,36× → byte 26 ; itération 1 mesurée (38,65,108) vs cible
        // (36,57,92), encore sur → itération 2 : pente locale → byte 18.
        // Itération 3 MESURÉE (byte 18 ; colonne propre x=1082, hors bordure/glyphes, t en
        // projection du gradient 135°) : app (34,56,92) à t≈0,21 vs cible composée (36,55,86),
        // (33,54,89) à t≈0,30 vs (35,54,84) → Δ(−2,+1,+6)/(−2,0,+5) : r/g dans ±2, bleu +5..+6
        // SUR sur tout le départ (blend linéaire egui — même quirk que .regweb) ; pentes mesurées :
        // baisser le byte ferait passer r/g sous la cible (déjà −2), le hausser empire le bleu
        // → résiduel bleu par canal consigné, byte 18 retenu.
        let deep28 = Color32::from_rgba_unmultiplied(super::ACCENT_DEEP.r(), super::ACCENT_DEEP.g(), super::ACCENT_DEEP.b(), 18);
        // comp rgba(90,162,255,.12) = byte 31 ; calibré par mesure (plan « recalibrage famille
        // translucide ») : stop droit de la bulle — app (52,84,128) au coin bas-droit (t≈1) vs
        // composé sRGB du comp sur fond (26,30,38) = (34,46,64) — delta gamma ~0,30× constant sur
        // 3 canaux → byte 9 ; itération 1 mesurée (46,72,111) au coin t≈1 vs cible (34,46,64),
        // encore sur (quantification premultipliée dominante à bas byte) → itération 2 : byte 3 ;
        // itération 2 mesurée (42,66,99) au coin (1110,321) — ce point touche ensuite l'arc de
        // bordure intérieure (rect_stroke Inside 0.40), il masquait le remplissage ; itération 3 :
        // byte 2, mesuré sur points de remplissage PROPRES (t≈0,8) : app (30,43,68),(29,42,67)
        // vs cible (34,48,68) → Δ(−4,−5,0)/(−5,−6,−1) : plancher de quantification premultipliée
        // (stockage (1,1,2) pour 90/162/255 × 2/255) : r 4–5 sous, g 5–6 sous, bleu 0/−1 ; byte 3
        // mesuré aux mêmes points (31,48,75) → Δ(−3,0,+7), erreur max 7 contre 6 → byte 2 retenu ;
        // résiduel r/g par canal consigné.
        let accent12 = Color32::from_rgba_unmultiplied(super::ACCENT.r(), super::ACCENT.g(), super::ACCENT.b(), 2);
        crate::degrade::peindre_lineaire(
            ui.ctx(),
            &ui.painter(),
            rect,
            135.0,
            deep28,
            accent12,
            12.0 * p, // rounded.md 12px
            crate::degrade::teinte_page(alpha),
        );
        ui.painter().rect_stroke(
            rect,
            r_bulle,
            Stroke::new(p, Color32::from_rgba_unmultiplied(super::ACCENT.r(), super::ACCENT.g(), super::ACCENT.b(), (0.40 * 255.0 * alpha) as u8)),
            egui::StrokeKind::Inside,
        );
        ui.painter().galley(pos2(rect.min.x + pad_x, rect.min.y + pad_y), g, couleur_texte);
        rect
    };
    // Images jointes de la bulle utilisateur + ligne honnête si référence perdue.
    if bulle.moi {
        for img in &bulle.images {
            if let Some(tex) = vignette_texture_grande(ui.ctx(), img, max_largeur) {
                ui.add(egui::Image::new(egui::load::SizedTexture::new(tex.id(), tex.size_vec2())).max_size(egui::vec2(max_largeur, 240.0 * p)).corner_radius(10.0));
            }
        }
        for _ in 0..bulle.images_perdues {
            let g = galley_wrap(ui, W_IMAGE_PERDUE, 11.0, teinte(super::MUTED, alpha), max_largeur);
            let h = g.size().y;
            ui.painter().galley(ui.cursor().min, g, teinte(super::MUTED, alpha));
            ui.add_space(h + 4.0 * p);
        }
    }

    // Note FAINT dessous (règle d'or : l'info vit dessous, la bulle reste).
    if let Some(note) = bulle.note {
        let texte = match note {
            NoteBulle::Interrompu => W_INTERROMPU,
            NoteBulle::PremiereTentative => W_PREMIERE_TENTATIVE,
            NoteBulle::Fermeture => W_FERMETURE,
        };
        let g_note = galley(ui, texte, 10.5, teinte(super::FAINT, alpha));
        let hauteur_note = g_note.size().y;
        let x_note = if bulle.moi { rect.max.x - g_note.size().x } else { rect.min.x };
        ui.painter().galley(pos2(x_note, rect.max.y + 4.0 * p), g_note, teinte(super::FAINT, alpha));
        ui.add_space(hauteur_note + 12.0 * p);
    } else {
        ui.add_space(8.0 * p);
    }
}

/// Cache des textures décodées : sans lui, chaque cadre redécode le PNG depuis
/// les octets (mesuré 2026-12-29 : 14,1 ms/cadre avec une pastille contre
/// 0,7 ms sans — la latence de frappe venait de là). Clé = (hash octets,
/// variante de taille) ; le `TextureHandle` garde la texture en vie.
fn cache_textures() -> &'static std::sync::Mutex<std::collections::HashMap<(u64, u32), egui::TextureHandle>> {
    static CACHE: std::sync::OnceLock<std::sync::Mutex<std::collections::HashMap<(u64, u32), egui::TextureHandle>>> = std::sync::OnceLock::new();
    CACHE.get_or_init(Default::default)
}
fn vignette_texture_grande(ctx: &egui::Context, img: &ImageJointe, max_w: f32) -> Option<egui::TextureHandle> {
    let cle = (fnv(&img.octets), max_w.to_bits());
    if let Some(tex) = cache_textures().lock().ok()?.get(&cle) { return Some(tex.clone()); }
    let decoded = image::load_from_memory(&img.octets).ok()?;
    let scale = (max_w / decoded.width() as f32).min(240.0 / decoded.height() as f32).min(1.0);
    let w = ((decoded.width() as f32 * scale).max(1.0)) as u32; let h = ((decoded.height() as f32 * scale).max(1.0)) as u32;
    let rgba = decoded.resize(w, h, image::imageops::FilterType::Triangle).to_rgba8();
    let pixels: Vec<egui::Color32> = rgba.pixels().map(|px| egui::Color32::from_rgba_unmultiplied(px[0], px[1], px[2], px[3])).collect();
    let tex = ctx.load_texture(&format!("bulle_image-{:x}-{max_w}", fnv(&img.octets)), egui::ColorImage { size: [w as usize, h as usize], pixels }, Default::default());
    if let Ok(mut c) = cache_textures().lock() { c.insert(cle, tex.clone()); }
    Some(tex)
}

/// Fin du fil : salutation canned + cartes (K0), trois points pulsés (K1), ligne rouge +
/// « Réessayer » (K3b). K2 (caret) et K4 (transcript) vivent dans les bulles elles-mêmes.
fn peindre_fin_fil(
    ui: &mut egui::Ui,
    etat: &mut EtatChat,
    alpha: f32,
    p: f32,
    gestes: &mut GestesChat,
) {
    // E10-REQ-01/02 — refus « hors du projet ouvert — pas d'aperçu » au fil après un clic sur un
    // lien de bulle hors racine : FAINT, jamais rouge, jamais un geste factice (contrat V2).
    // Remplacée au clic suivant, effacée au geste utilisateur suivant (`envoyer`).
    if let Some(refus) = &etat.refus_lien {
        let g = galley_wrap(ui, refus, 10.5, teinte(super::FAINT, alpha), ui.available_size().x);
        let rangee = Rect::from_min_size(ui.cursor().min, egui::vec2(ui.available_size().x, g.size().y));
        ui.allocate_rect(rangee, Sense::hover());
        ui.painter().galley(rangee.min, g, teinte(super::FAINT, alpha));
        ui.add_space(8.0 * p);
    }

    // E08 S4 (V8) — ligne FAINT nommée après un refus : « Refus transmis au modèle — l'appel
    // n'a pas été exécuté. » (figée, VERBATIM). Jamais rouge : le refus est une décision
    // légitime qui a empêché une destruction ; les détails (nom, cible) vivent au ledger.
    if let Some(refus) = &etat.ligne_refus {
        let g = galley_wrap(ui, refus, 10.5, teinte(super::FAINT, alpha), ui.available_size().x);
        let rangee = Rect::from_min_size(ui.cursor().min, egui::vec2(ui.available_size().x, g.size().y));
        ui.allocate_rect(rangee, Sense::hover());
        ui.painter().galley(rangee.min, g, teinte(super::FAINT, alpha));
        ui.add_space(8.0 * p);
    }

    // K4 relu (S2) : ligne FAINT contractuelle — le transcript est relu depuis le ledger.
    // Elle survit tant que le handle n'est pas rouvert (premier envoi → `SessionCreee`).
    if etat.relue && !etat.session_creee {
        let g = galley(ui, W_SESSION_TERMINEE_FIL, 10.5, teinte(super::FAINT, alpha));
        let rangee = Rect::from_min_size(ui.cursor().min, egui::vec2(ui.available_size().x, g.size().y));
        ui.allocate_rect(rangee, Sense::hover());
        ui.painter().galley(
            pos2(rangee.center().x - g.size().x * 0.5, rangee.min.y),
            g,
            teinte(super::FAINT, alpha),
        );
        ui.add_space(8.0 * p);
        if etat.bulles.is_empty() {
            return; // fil relu vide : ni salutation canned ni cartes (ce n'est pas une K0).
        }
    }

    // K0 — salutation CANNED + cartes-suggestions (jamais générées par le modèle, INV-1).
    if etat.bulles.is_empty() && etat.phase == Phase::Repos && !etat.relue {
        let g = galley_wrap(ui, &salutation(&etat.agent_name), 13.0, teinte(super::TEXT, alpha), (ui.available_size().x * 0.8).min(520.0 * p));
        let hauteur_g = g.size().y;
        ui.painter().galley(ui.cursor().min, g, teinte(super::TEXT, alpha));
        ui.add_space(hauteur_g + 12.0 * p);
        for carte in cartes(etat.skill_sur_disque) {
            peindre_carte(ui, carte, alpha, p, gestes);
        }
        return;
    }

    // K1 — trois points accent PULSÉS (1.6 s, cycle DESIGN.md status-presence-dot.work).
    if etat.phase == Phase::Attente {
        let t = ui.input(|i| i.time) as f32;
        let pad = 10.0 * p;
        let rayon = 3.2 * p;
        let largeur = 6.0 * rayon + 2.0 * 8.0 * p + 2.0 * pad;
        let rect = Rect::from_min_size(ui.cursor().min, egui::vec2(largeur, 2.0 * rayon + 2.0 * pad));
        ui.allocate_rect(rect, Sense::hover());
        ui.painter().rect_filled(rect, CornerRadius::same((12.0 * p).round() as u8), teinte(super::P2, alpha));
        for point in 0..3 {
            let phase = std::f32::consts::TAU * (t / 1.6) - point as f32 * 0.7;
            let pulse = 0.30 + 0.70 * (0.5 + 0.5 * phase.sin()).max(0.0);
            let centre = pos2(rect.min.x + pad + rayon + point as f32 * (rayon * 2.0 + 8.0 * p), rect.center().y);
            ui.painter().circle_filled(centre, rayon, teinte(super::ACCENT.gamma_multiply(pulse), alpha));
        }
        ui.add_space(8.0 * p);
        return;
    }

    // Ligne rouge typée + « Réessayer » (K3b) — DESSOUS la bulle partielle, qui reste (règle d'or).
    // Le wording est calculé depuis la cause (cause réelle citée pour les codes locaux).
    if let Some(erreur) = &etat.erreur {
        let wording = wording_cause(&erreur.cause);
        let max_largeur = (ui.available_size().x * 0.85).min(560.0 * p);
        let g = galley_wrap(ui, &wording, 11.5, teinte(super::RED, alpha), max_largeur - 100.0 * p);
        let (largeur_g, hauteur_g) = (g.size().x, g.size().y);
        let rangee = Rect::from_min_size(ui.cursor().min, egui::vec2(max_largeur, hauteur_g + 6.0 * p));
        ui.allocate_rect(rangee, Sense::hover());
        ui.painter().galley(rangee.min, g, teinte(super::RED, alpha));
        let g_btn = galley(ui, W_REESSAYER, 11.5, teinte(super::ACCENT, alpha));
        let rect_btn = Rect::from_min_size(
            pos2(rangee.min.x + largeur_g + 10.0 * p, rangee.min.y),
            egui::vec2(g_btn.size().x + 8.0 * p, g_btn.size().y + 6.0 * p),
        );
        if ui.interact(rect_btn, Id::new("chat_reessayer"), Sense::click()).clicked() {
            gestes.reessayer = true;
        }
        ui.painter().galley(
            pos2(rect_btn.center().x - g_btn.size().x * 0.5, rect_btn.center().y - g_btn.size().y * 0.5),
            g_btn,
            teinte(super::ACCENT, alpha),
        );
        ui.add_space(8.0 * p);
    }
}

fn peindre_carte(ui: &mut egui::Ui, carte: Carte, alpha: f32, p: f32, gestes: &mut GestesChat) {
    let max_largeur = (ui.available_size().x * 0.85).min(520.0 * p);
    let g_titre = galley(ui, carte.titre, 12.5, teinte(super::TEXT, alpha));
    let g_desc = galley_wrap(ui, carte.description, 11.0, teinte(super::MUTED, alpha), max_largeur - 28.0 * p);
    let hauteur_titre = g_titre.size().y;
    let hauteur = hauteur_titre + g_desc.size().y + 26.0 * p;
    let rect = Rect::from_min_size(ui.cursor().min, egui::vec2(max_largeur, hauteur));
    let r = CornerRadius::same((12.0 * p).round() as u8);

    // La carte RÉSERVE sa place dans le fil (sans allocation, les cartes se superposent au même
    // curseur — constaté sur captures, revue visuelle E06) puis porte son clic.
    ui.allocate_rect(rect, Sense::hover());
    let resp = ui.interact(rect, Id::new(("carte", carte.titre)), Sense::click());
    let survol = resp.hovered();
    // Hover : accent-soft + liseré accent (idiome hover-lift DESIGN.md).
    ui.painter().rect_filled(rect, r, if survol { teinte(accent_soft(), alpha) } else { teinte(super::P2, alpha) });
    ui.painter().rect_stroke(
        rect,
        r,
        Stroke::new(p, if survol { teinte(super::ACCENT, alpha * 0.7) } else { teinte(super::LINE, alpha) }),
        egui::StrokeKind::Middle,
    );
    ui.painter().galley(pos2(rect.min.x + 14.0 * p, rect.min.y + 8.0 * p), g_titre, teinte(super::TEXT, alpha));
    ui.painter().galley(
        pos2(rect.min.x + 14.0 * p, rect.min.y + 8.0 * p + hauteur_titre + 4.0 * p),
        g_desc,
        teinte(super::MUTED, alpha),
    );
    if resp.clicked() {
        // Clic carte = PRÉ-REMPLIT + focus, JAMAIS d'envoi auto (INV-1).
        gestes.prefill = carte.prefill.map(str::to_owned);
    }
    ui.add_space(8.0 * p);
}

#[allow(clippy::too_many_arguments)]
fn peindre_composer(
    ui: &mut egui::Ui,
    etat: &mut EtatChat,
    modele_vide: bool,
    actif: bool,
    alpha: f32,
    p: f32,
    rect: Rect,
    composer_haut: f32,
    hauteur_compo: f32,
    lignes: usize,
    focus_bandeau: bool,
    vision_prouvee: bool,
    budget: Option<usize>,
    gestes: &mut GestesChat,
) {
    let pad = 20.0 * p;
    let bouton_l = 96.0 * p;
    // Champ (mockup `.crow`) : le cercle joindre (38 px) et le gap de 8 px précèdent le champ.
    let rect_compo = Rect::from_min_size(pos2(rect.left() + pad + 46.0 * p, composer_haut), egui::vec2(largeur_bloc_composer(rect, p), hauteur_compo));
    if modele_vide {
        ui.painter().rect_filled(rect_compo, CornerRadius::same((8.0 * p).round() as u8), teinte(super::SOFT, alpha * 0.6));
        ui.painter().rect_stroke(rect_compo, CornerRadius::same((8.0 * p).round() as u8), Stroke::new(p, teinte(super::LINE, alpha * 0.6)), egui::StrokeKind::Inside);
        let g = galley(ui, "Compose ton message…", 12.5, teinte(super::FAINT, alpha));
        ui.painter().galley(pos2(rect_compo.min.x + 14.0 * p, rect_compo.center().y - g.size().y * 0.5), g, teinte(super::FAINT, alpha));
        return;
    }
    let streaming = matches!(etat.phase, Phase::Attente | Phase::Streaming | Phase::ArretEnCours);
    let entree_pressed = actif && ui.input(|i| i.key_pressed(egui::Key::Enter));
    let shift = actif && ui.input(|i| i.modifiers.shift);
    if entree_pressed && !shift && !focus_bandeau && !streaming && !segments_vides(&etat.segments) {
        if let Some(b) = budget.filter(|b| *b > 0) {
            if estimation_segments(&etat.segments) > b { etat.ligne_mutee = Some(W_BUDGET_IMAGES.to_owned()); return; }
        }
        envoyer_segments(etat, gestes);
        return;
    }
    // Bouton joindre (gauche) — désactivé pendant streaming ou sans preuve de vision.
    let joindre_actif = actif && !streaming && vision_prouvee;
    // Cercle joindre HORS du champ (mockup `.crow` : attach, field, send), centré sur la
    // hauteur du champ — à gauche, dans la marge que le champ ne couvre plus.
    let rect_joindre = Rect::from_min_max(pos2(rect.left() + pad, rect_compo.center().y - 19.0 * p), pos2(rect.left() + pad + 38.0 * p, rect_compo.center().y + 19.0 * p));
    // Éditeur UNIFIÉ : un seul curseur logique (curseur_segment, curseur_caractere),
    // texte et pastilles dessinés CONTIGUËMENT par le painter — plus aucun TextEdit
    // par segment (leurs marges internes de 4 px et les espacements du layout
    // créaient le décalage curseur/pastille et les zones mortes entre segments).
    let composer_id = Id::new("chat_composer");
    let focus = ui.memory(|m| m.has_focus(composer_id));
    if focus && actif && !streaming {
        let mut modifie = false;
        let mut image_collee_ce_frame = false;
        // Collage IMAGE au curseur : pixels d'abord (capture, copier-coller), sinon
        // chemin de fichier du presse-papiers — chargé, jamais collé en texte.
        // Déclenché par `Event::Paste` (texte présent) ou par le relâchement de V
        // avec Ctrl (presse-papiers image seul : egui-winit n'émet rien à la frappe).
        let coller_image = |etat: &mut EtatChat, vision_prouvee: bool| -> bool {
            let Some(img) = image_du_presse_papiers() else { return false; };
            if !vision_prouvee { etat.ligne_mutee = Some(W_COLLAGE_MUTE.to_owned()); }
            else if img.est_video() { etat.ligne_mutee = Some(W_VIDEO.to_owned()); }
            else if !img.taille_ok() { etat.ligne_mutee = Some("Image trop lourde (16 Mo max).".to_owned()); }
            else { etat.curseur_segment = inserer_image(&mut etat.segments, etat.curseur_segment, etat.curseur_caractere, img); etat.curseur_caractere = 0; }
            true
        };
        for ev in ui.input(|i| i.events.clone()) {
            match ev {
                egui::Event::Text(s) if !s.is_empty() && !s.chars().any(|c| c.is_control()) => {
                    etat.curseur_caractere = inserer_texte(&mut etat.segments, etat.curseur_segment, etat.curseur_caractere, &s);
                    modifie = true;
                }
                egui::Event::Paste(s) if !s.is_empty() => {
                    if coller_image(etat, vision_prouvee) { image_collee_ce_frame = true; modifie = true; }
                    else {
                        let propre: String = s.chars().map(|c| if c == '\n' || c == '\r' { ' ' } else { c }).collect();
                        etat.curseur_caractere = inserer_texte(&mut etat.segments, etat.curseur_segment, etat.curseur_caractere, &propre);
                        modifie = true;
                    }
                }
                egui::Event::Key { key: egui::Key::V, pressed: false, modifiers, .. } if !image_collee_ce_frame && (modifiers.ctrl || modifiers.command) => {
                    if coller_image(etat, vision_prouvee) { image_collee_ce_frame = true; modifie = true; }
                }
                egui::Event::Key { key: egui::Key::Insert, pressed: true, modifiers, .. } if modifiers.shift => {
                    if coller_image(etat, vision_prouvee) { image_collee_ce_frame = true; modifie = true; }
                }
                egui::Event::Key { key: egui::Key::Backspace, pressed: true, .. } => { if retirer_avant_curseur(&mut etat.segments, &mut etat.curseur_segment, &mut etat.curseur_caractere) { modifie = true; } }
                egui::Event::Key { key: egui::Key::Delete, pressed: true, .. } => { if supprimer_apres_curseur(&mut etat.segments, &mut etat.curseur_segment, &mut etat.curseur_caractere) { modifie = true; } }
                egui::Event::Key { key: egui::Key::ArrowLeft, pressed: true, modifiers, .. } if !modifiers.ctrl && !modifiers.command => deplacer_gauche(&etat.segments, &mut etat.curseur_segment, &mut etat.curseur_caractere),
                egui::Event::Key { key: egui::Key::ArrowRight, pressed: true, modifiers, .. } if !modifiers.ctrl && !modifiers.command => deplacer_droite(&etat.segments, &mut etat.curseur_segment, &mut etat.curseur_caractere),
                egui::Event::Key { key: egui::Key::Home, pressed: true, .. } => aller_debut(&etat.segments, &mut etat.curseur_segment, &mut etat.curseur_caractere),
                egui::Event::Key { key: egui::Key::End, pressed: true, .. } => aller_fin(&etat.segments, &mut etat.curseur_segment, &mut etat.curseur_caractere),
                _ => {}
            }
        }
        // Consommer les événements clavier du composer pour qu'aucun autre widget
        // ne les rejoue (double action sur Backspace/Suppr).
        ui.ctx().input_mut(|i| i.events.retain(|e| !matches!(e, egui::Event::Text(_) | egui::Event::Paste(_) | egui::Event::Key { key: egui::Key::Backspace | egui::Key::Delete | egui::Key::ArrowLeft | egui::Key::ArrowRight | egui::Key::Home | egui::Key::End, pressed: true, .. })));
        if modifie { etat.ligne_mutee = None; }
    }
    let rayon = rayon_composer(lignes, hauteur_compo, p);
    ui.painter().rect_filled(rect_compo, rayon, teinte(super::SOFT, alpha));
    ui.painter().rect_stroke(rect_compo, rayon, Stroke::new(p, super::LINE), egui::StrokeKind::Inside);
    // Bouton joindre peint APRÈS le remplissage du champ (sinon recouvert) : cercle + icône
    // image au trait (le glyphe emoji est du tofu dans la police embarquée).
    ui.painter().rect_filled(rect_joindre, CornerRadius::same(19), teinte(super::P2, alpha));
    ui.painter().rect_stroke(rect_joindre, CornerRadius::same(19), Stroke::new(p, teinte(super::LINE, alpha)), egui::StrokeKind::Inside);
    {
        let c = teinte(if joindre_actif { super::TEXT } else { super::FAINT }, alpha);
        let r = rect_joindre.shrink2(egui::vec2(9.0 * p, 8.0 * p));
        ui.painter().rect_stroke(r, CornerRadius::same(2), Stroke::new(1.4 * p, c), egui::StrokeKind::Inside);
        ui.painter().circle_filled(pos2(r.min.x + r.width() * 0.28, r.min.y + r.height() * 0.30), 2.2 * p, c);
        ui.painter().line_segment([pos2(r.min.x + 2.0 * p, r.max.y - 2.0 * p), pos2(r.center().x - 2.0 * p, r.center().y)], Stroke::new(1.4 * p, c));
        ui.painter().line_segment([pos2(r.center().x - 2.0 * p, r.center().y), pos2(r.center().x + 4.0 * p, r.max.y - 2.0 * p)], Stroke::new(1.4 * p, c));
        ui.painter().line_segment([pos2(r.center().x + 4.0 * p, r.max.y - 2.0 * p), pos2(r.max.x - 2.0 * p, r.max.y - 6.0 * p)], Stroke::new(1.4 * p, c));
    }
    // Dessin contigu : UN seul retrait de 12 px à gauche du champ, puis chaque
    // segment commence exactement où le précédent finit — aucun espace entre le
    // curseur et une pastille, quel que soit son emplacement dans la phrase.
    if etat.segments.is_empty() { etat.segments.push(Segment::Texte(String::new())); }
    assurer_curseur_texte(&mut etat.segments, &mut etat.curseur_segment, &mut etat.curseur_caractere);
    let x0 = rect_compo.min.x + 12.0 * p;
    let y_centre = rect_compo.center().y;
    let taille_vig = (32.0 * p).min(hauteur_compo - 10.0 * p).max(16.0 * p);
    let mut x = x0;
    let mut curseur_x = x0;
    let mut runs: Vec<(usize, f32, f32)> = Vec::new(); // (segment texte, x de départ, largeur mesurée)
    let mut boutons_x: Vec<(Rect, usize)> = Vec::new(); // (rect ✕, segment image)
    let _clip = ui.painter().with_clip_rect(rect_compo);
    for (idx, seg) in etat.segments.iter().enumerate() {
        match seg {
            Segment::Texte(t) => {
                let g = galley(ui, t, TAILLE_COMPOSER, Color32::WHITE);
                ui.painter().galley(pos2(x, y_centre - g.size().y * 0.5), g.clone(), teinte(super::TEXT, alpha));
                if idx == etat.curseur_segment {
                    let prefix: String = t.chars().take(etat.curseur_caractere).collect();
                    curseur_x = x + galley(ui, &prefix, TAILLE_COMPOSER, Color32::WHITE).size().x;
                }
                runs.push((idx, x, g.size().x));
                x += g.size().x;
            }
            Segment::Image(img) => {
                let img_clone = img.clone();
                // Pastille image (demande Gilles 2026-12-29, idiome Bionic) :
                // vignette + ✕ dans un cadre arrondi à LISERÉ BLANC, dans la
                // ligne — pas de vignette nue. Le ✕ reste TOUJOURS dessiné et
                // TOUJOURS enregistré (jamais sous `hovered()`).
                let rect_pastille = Rect::from_min_size(pos2(x, y_centre - taille_vig * 0.5), egui::vec2(taille_vig + 28.0 * p, taille_vig));
                ui.painter().rect_filled(rect_pastille, CornerRadius::same(6), teinte(super::P2, alpha));
                // Vignette RÉDUITE de 4 px sur TOUS les côtés (demande Gilles
                // 2026-12-29) : avant, elle touchait le haut et le bas de la
                // pastille et recouvrait le liseré blanc. Le liseré est retracé
                // APRÈS la vignette pour qu'il reste visible sur tout le contour.
                let rect_vig = Rect::from_min_size(pos2(rect_pastille.min.x + 4.0 * p, rect_pastille.min.y + 4.0 * p), egui::vec2((taille_vig - 8.0 * p).max(8.0 * p), (taille_vig - 8.0 * p).max(8.0 * p)));
                if let Some(tex) = vignette_texture(ui.ctx(), &img_clone) {
                    ui.painter().image(tex.id(), rect_vig, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
                } else {
                    ui.painter().rect_filled(rect_vig, CornerRadius::same(4), teinte(super::SOFT, alpha));
                }
                ui.painter().rect_stroke(rect_pastille, CornerRadius::same(6), Stroke::new(1.2 * p, teinte(super::BLANC_DOUX, alpha)), egui::StrokeKind::Inside);
                let rect_x = Rect::from_min_size(pos2(rect_pastille.min.x + 4.0 * p + taille_vig + 4.0 * p, rect_pastille.min.y + (taille_vig - 18.0 * p) * 0.5), egui::vec2(18.0 * p, 18.0 * p));
                let c = teinte(super::BLANC_DOUX, alpha);
                ui.painter().line_segment([rect_x.min + egui::vec2(4.0 * p, 4.0 * p), rect_x.max - egui::vec2(4.0 * p, 4.0 * p)], Stroke::new(1.4 * p, c));
                ui.painter().line_segment([pos2(rect_x.min.x + 4.0 * p, rect_x.max.y - 4.0 * p), pos2(rect_x.max.x - 4.0 * p, rect_x.min.y + 4.0 * p)], Stroke::new(1.4 * p, c));
                boutons_x.push((rect_x, idx));
                x += rect_pastille.width();
            }
        }
    }
    if segments_vides(&etat.segments) {
        let hint = if etat.approbation.as_ref().is_some_and(|a| a.complet) { W_ATTENTE_ACCORD } else { W_HINT_COMPOSER };
        let g = galley(ui, hint, TAILLE_COMPOSER, Color32::WHITE);
        ui.painter().galley(pos2(x0, y_centre - g.size().y * 0.5), g, teinte(super::FAINT, alpha));
    }
    if focus {
        // Clignotement à 1,1 s : repeindre au prochain basculement seulement —
        // un request_repaint() inconditionnel forçait un cadre complet en
        // continu (latence de frappe, diagnostic 2026-12-29). Les événements
        // clavier réveillent l'app immédiatement, sans attendre le délai.
        let t = ui.ctx().input(|i| i.time);
        let phase = t % 1.1;
        ui.ctx().request_repaint_after(std::time::Duration::from_secs_f64(if phase < 0.55 { 0.55 - phase } else { 1.1 - phase }));
        if phase < 0.55 {
            ui.painter().line_segment([pos2(curseur_x, y_centre - 8.0 * p), pos2(curseur_x, y_centre + 8.0 * p)], Stroke::new(1.5 * p, teinte(super::TEXT, alpha)));
        }
    }
    drop(_clip);
    // Clics : le champ est enregistré D'ABORD, les ✕ ENSUITE — egui tranche les
    // chevauchements au profit du widget enregistré en DERNIER (« In tie, pick
    // last = topmost ») : l'ordre inverse faisait avaler le clic de la croix par
    // le champ (croix inopérante, constaté Gilles 2026-12-29). Le ✕ reste
    // prioritaire sur le positionnement du curseur.
    let resp = ui.interact(rect_compo, composer_id, Sense::click());
    let mut suppr: Option<usize> = None;
    for (rect_x, idx) in boutons_x {
        if ui.interact(rect_x, Id::new(("chat_suppr_image", idx)), Sense::click()).clicked() { suppr = Some(idx); }
    }
    if let Some(i) = suppr {
        supprimer_image_au_segment(&mut etat.segments, i, &mut etat.curseur_segment, &mut etat.curseur_caractere);
    } else if resp.clicked() {
        ui.ctx().memory_mut(|m| m.request_focus(composer_id));
        if let Some(pos) = ui.input(|i| i.pointer.interact_pos()) {
            positionner_curseur_par_clic(ui, &mut etat.segments, &mut etat.curseur_segment, &mut etat.curseur_caractere, &runs, pos.x);
        }
    }
    // Clic joindre APRÈS l'allocation du champ : l'interact doit être au-dessus (sinon
    // l'allocation du rect_compo le recouvre et le bouton ne répond jamais).
    if actif && ui.interact(rect_joindre, Id::new("chat_joindre"), Sense::click()).clicked() {
        if !vision_prouvee { etat.ligne_mutee = Some(W_COLLAGE_MUTE.to_owned()); }
        else if let Some(chemin) = rfd::FileDialog::new().add_filter("Images", &["png", "jpg", "jpeg", "webp"]).pick_file() {
            joindre_fichier(etat, &chemin);
        }
    }
    let bouton_h = 30.0 * p;
    let rect_bouton = Rect::from_min_max(pos2(rect_compo.max.x + 8.0 * p, rect_compo.max.y - bouton_h), pos2(rect_compo.max.x + 8.0 * p + bouton_l, rect_compo.max.y));
    let (label, actif_clic) = match etat.phase { Phase::Repos => (W_ENVOYER, !segments_vides(&etat.segments)), Phase::Attente | Phase::Streaming => (W_ARRETER, true), Phase::ArretEnCours => (W_ARRET_EN_COURS, false) };
    if !actif_clic { ui.painter().rect_filled(rect_bouton, CornerRadius::same(8), teinte(super::P2, alpha)); }
    else { crate::degrade::peindre_lineaire(ui.ctx(), &ui.painter(), rect_bouton, 135.0, super::ACCENT_DEEP, super::ACCENT, 8.0 * p, crate::degrade::teinte_page(alpha)); }
    let g_label = galley(ui, label, 12.0, teinte(if !actif_clic { super::FAINT } else { super::BLANC_DOUX }, alpha));
    ui.painter().galley(pos2(rect_bouton.center().x - g_label.size().x * 0.5, rect_bouton.center().y - g_label.size().y * 0.5), g_label, teinte(if !actif_clic { super::FAINT } else { super::BLANC_DOUX }, alpha));
    if actif && actif_clic && ui.interact(rect_bouton, Id::new("chat_envoyer"), Sense::click()).clicked() {
        match etat.phase {
            Phase::Repos => {
                if let Some(b) = budget.filter(|b| *b > 0) { if estimation_segments(&etat.segments) > b { etat.ligne_mutee = Some(W_BUDGET_IMAGES.to_owned()); return; } }
                envoyer_segments(etat, gestes);
            }
            Phase::Attente | Phase::Streaming => { etat.phase = Phase::ArretEnCours; gestes.annuler = true; }
            Phase::ArretEnCours => {}
        }
    }
}

fn joindre_fichier(etat: &mut EtatChat, chemin: &std::path::Path) {
    let ext = chemin.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    if matches!(ext.as_str(), "mp4" | "webm" | "mov" | "avi") { etat.ligne_mutee = Some(W_VIDEO.to_owned()); return; }
    let Ok(meta) = std::fs::metadata(chemin) else { etat.ligne_mutee = Some("Fichier illisible.".to_owned()); return; };
    if meta.len() > 16 * 1024 * 1024 { etat.ligne_mutee = Some("Image trop lourde (16 Mo max).".to_owned()); return; }
    let Ok(octets) = std::fs::read(chemin) else { etat.ligne_mutee = Some("Fichier illisible.".to_owned()); return; };
    let Some(mime) = mime_depuis_octets(&octets) else { etat.ligne_mutee = Some("Format non supporté (PNG, JPEG, WebP).".to_owned()); return; };
    if mime.starts_with("video/") { etat.ligne_mutee = Some(W_VIDEO.to_owned()); return; }
    let img = ImageJointe { octets, mime: mime.to_owned() };
    if !img.taille_ok() { etat.ligne_mutee = Some("Image trop lourde (16 Mo max).".to_owned()); return; }
    etat.curseur_segment = inserer_image(&mut etat.segments, etat.curseur_segment, etat.curseur_caractere, img); etat.curseur_caractere = 0;
    etat.focus_composer = true; // le dialogue de fichiers vole le focus : le reprendre
}
/// Presse-papiers image : pixels d'abord (capture d'écran, copier-coller d'une image),
/// sinon un CHEMIN de fichier image copié (gestionnaire de fichiers : le presse-papiers
/// ne porte que le texte du chemin — il faut le charger, pas le coller).
fn image_du_presse_papiers() -> Option<ImageJointe> {
    if let Some(img) = lire_image_presse_papiers() { return Some(img); }
    let mut cb = arboard::Clipboard::new().ok()?;
    let texte = cb.get_text().ok()?;
    image_depuis_texte_presse_papiers(&texte)
}
/// Repli chemin : le presse-papiers texte n'est une image que s'il porte (première
/// ligne) un chemin — brut ou `file://` — vers un fichier PNG/JPEG/WebP existant.
fn image_depuis_texte_presse_papiers(texte: &str) -> Option<ImageJointe> {
    let premiere = texte.lines().next().unwrap_or("").trim();
    let chemin = premiere.strip_prefix("file://").unwrap_or(premiere);
    let ext = std::path::Path::new(chemin).extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    if !matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "webp") { return None; }
    image_depuis_fichier(std::path::Path::new(chemin)).ok()
}
/// Chargement d'un fichier image avec les mêmes bornes que le dialogue (16 MiB,
/// signature PNG/JPEG/WebP) — partagé par le bouton joindre et le collage de chemin.
fn image_depuis_fichier(chemin: &std::path::Path) -> Result<ImageJointe, &'static str> {
    let meta = std::fs::metadata(chemin).map_err(|_| "Fichier illisible.")?;
    if meta.len() > 16 * 1024 * 1024 { return Err("Image trop lourde (16 Mo max)."); }
    let octets = std::fs::read(chemin).map_err(|_| "Fichier illisible.")?;
    let mime = mime_depuis_octets(&octets).ok_or("Format non supporté (PNG, JPEG, WebP).")?;
    if mime.starts_with("video/") { return Err(W_VIDEO); }
    let img = ImageJointe { octets, mime: mime.to_owned() };
    if !img.taille_ok() { return Err("Image trop lourde (16 Mo max)."); }
    Ok(img)
}
fn lire_image_presse_papiers() -> Option<ImageJointe> {
    let mut cb = arboard::Clipboard::new().ok()?;
    let img = cb.get_image().ok()?;
    let rgba = image::ImageBuffer::from_raw(img.width as u32, img.height as u32, img.bytes.into_owned())?;
    let mut buf = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(rgba).write_to(&mut buf, image::ImageFormat::Png).ok()?;
    Some(ImageJointe { octets: buf.into_inner(), mime: "image/png".to_owned() })
}
fn fnv(b: &[u8]) -> u64 { let mut h: u64 = 0xcbf29ce484222325; for x in b { h ^= *x as u64; h = h.wrapping_mul(0x100000001b3); } h }
fn vignette_texture(ctx: &egui::Context, img: &ImageJointe) -> Option<egui::TextureHandle> {
    let cle = (fnv(&img.octets), 0u32); // variante « pastille 32 px »
    if let Some(tex) = cache_textures().lock().ok()?.get(&cle) { return Some(tex.clone()); }
    let decoded = image::load_from_memory(&img.octets).ok()?.resize(32, 32, image::imageops::FilterType::Triangle).to_rgba8();
    let (w, h) = decoded.dimensions();
    let pixels: Vec<egui::Color32> = decoded.pixels().map(|p| egui::Color32::from_rgba_unmultiplied(p[0], p[1], p[2], p[3])).collect();
    let tex = ctx.load_texture(&format!("vignette-{:x}", fnv(&img.octets)), egui::ColorImage { size: [w as usize, h as usize], pixels }, Default::default());
    if let Ok(mut c) = cache_textures().lock() { c.insert(cle, tex.clone()); }
    Some(tex)
}
fn envoyer_segments(etat: &mut EtatChat, gestes: &mut GestesChat) {
    let parts = parts_des_segments(&etat.segments);
    let images: Vec<ImageJointe> = etat.segments.iter().filter_map(|x| if let Segment::Image(i) = x { Some(i.clone()) } else { None }).collect();
    let texte = etat.texte_composer();
    etat.segments.clear(); etat.curseur_segment = 0; etat.curseur_caractere = 0;
    etat.ligne_mutee = None; etat.signal_deja_vierge = false; etat.confirmation_effacement = false; etat.ligne_refus = None; etat.refus_lien = None; etat.collage_surveille = false;
    etat.phase = Phase::Attente; etat.erreur = None; etat.focus_composer = true;
    gestes.envoyer = Some(texte); gestes.envoyer_parts = parts; gestes.envoyer_images = images;
}

// --- Tests : sémantique pure du chat, sans egui réseau (discipline #[cfg(test)] des modules) -------------

#[cfg(test)]
mod tests {
    /// Garde collage appairée : vision prouvée ⇒ pas de surveillance (donc pas de W_COLLAGE_MUTE),
    /// non prouvée ⇒ surveillance armée — et les autres conditions restent nécessaires.
    #[test]
    fn collage_surveillance_gatee_par_la_preuve_vision() {
        assert!(!collage_a_surveiller(true, true, false, true, true), "vision prouvée : pas de ligne muted");
        assert!(collage_a_surveiller(false, true, false, true, true), "sans preuve : surveillance armée");
        assert!(!collage_a_surveiller(false, false, false, true, true), "inactif");
        assert!(!collage_a_surveiller(false, true, true, true, true), "modèle vide");
        assert!(!collage_a_surveiller(false, true, false, false, true), "sans focus composer");
        assert!(!collage_a_surveiller(false, true, false, true, false), "sans touche de collage");
    }

    use super::*;

    /// Estimation tokens : `ceil(car/3)` en caractères (AD-6 — même formule que le gate moteur).
    #[test]
    fn estimation_tokens() {
        assert_eq!(est_tokens(""), 0);
        assert_eq!(est_tokens("abc"), 1);
        assert_eq!(est_tokens("abcd"), 2);
        assert_eq!(est_tokens("éééé"), 2);
    }

    /// Wordings FIGÉS réutilisés mot pour mot (contrat EXPERIENCE — les constantes gagne sur
    /// tout détail de formulation).
    #[test]
    fn wordings_figes() {
        assert_eq!(salutation("Winston"), "Winston est là — pose ta question ou choisis une carte ci-dessous.");
        // Phrase-racine FIGÉE : le littéral « 30 s » ne dépend d'aucun champ live.
        assert_eq!(w_timeout(), "Pas de réponse du serveur depuis 30 s");
        assert_eq!(
            w_erreur_serveur("saturation"),
            "Le serveur d'inférence a renvoyé une erreur (saturation) — le texte reçu reste affiché."
        );
        assert_eq!(wording_cause(&CauseEchec::CoupeInattendue), W_COUPPE);
        assert_eq!(wording_cause(&CauseEchec::ServeurEteint), W_SERVEUR_ETEINT);
        assert_eq!(wording_cause(&CauseEchec::Timeout), "Pas de réponse du serveur depuis 30 s");
        assert_eq!(
            wording_cause(&CauseEchec::Http(503)),
            "Le serveur d'inférence a renvoyé une erreur (503) — le texte reçu reste affiché."
        );
        // Codes SERVEUR : la phrase figée reste ; codes LOCAUX : la cause réelle est citée
        // (aucune nouvelle microcopy figée — le message moteur fait foi).
        assert_eq!(
            wording_cause(&CauseEchec::ErreurFlux { code: "saturation".to_owned(), message: "serveur saturé".to_owned() }),
            w_erreur_serveur("saturation")
        );
        assert_eq!(
            wording_cause(&CauseEchec::ErreurFlux { code: "budget".to_owned(), message: "le contexte dépasse le budget provisoire de 16384 tokens estimés".to_owned() }),
            "le contexte dépasse le budget provisoire de 16384 tokens estimés"
        );
        assert_eq!(
            wording_cause(&CauseEchec::ErreurFlux { code: "modele_non_choisi".to_owned(), message: "aucun modèle n'est encore choisi (Réglages → Serveur d'inférence)".to_owned() }),
            "aucun modèle n'est encore choisi (Réglages → Serveur d'inférence)"
        );
        assert_eq!(
            wording_cause(&CauseEchec::ErreurFlux { code: "ledger_inaccessible".to_owned(), message: "le ledger de session est inaccessible : /x.jsonl".to_owned() }),
            "le ledger de session est inaccessible : /x.jsonl"
        );
        assert_eq!(W_INTERROMPU, "Réponse interrompue à ta demande.");
        assert_eq!(W_FERMETURE, "Réponse interrompue par la fermeture de l'app.");
        assert_eq!(W_RIEN_ENVOYE, "rien n'est envoyé avant ton premier message");
        assert_eq!(W_SESSION_EN_COURS, "session en cours · suivie dans le ledger");
        assert_eq!(W_SESSION_TERMINEE, "session terminée · relisible depuis le ledger");
    }

    /// Cartes conditionnelles : la carte skill est masquée sans skill sur disque (pas de carte
    /// vide) ; « Faire autre chose… » n'a JAMAIS de prefill (focus seul, INV-1).
    #[test]
    fn cartes_conditionnelles() {
        let avec = cartes(true);
        assert_eq!(avec.len(), 3);
        assert_eq!(avec[0].titre, "▶ Lancer ton skill habituel");
        let sans = cartes(false);
        assert_eq!(sans.len(), 2);
        assert!(sans.iter().all(|c| c.titre != "▶ Lancer ton skill habituel"));
        assert!(cartes(true).iter().any(|c| c.titre == "Faire autre chose…" && c.prefill.is_none()));
    }

    /// Arc d'honnêteté en TROIS temps (E06-REQ-05 + S2) : avant le 1er message, session vivante,
    /// puis session relue sans handle (« Reprendre » → K4), et retour à « en cours » au premier
    /// envoi de la reprise (`SessionCreee`).
    #[test]
    fn arc_honnetete() {
        let mut etat = EtatChat::nouveau("bmad-agent-architect", "Winston", "System Architect", true, SESSION_CLE);
        assert_eq!(etat.honnetete(), "rien n'est envoyé avant ton premier message");
        appliquer(&mut etat, &engine_event_cree());
        assert_eq!(etat.honnetete(), "session en cours · suivie dans le ledger");
        assert!(etat.session_creee);

        // S2 : fil relu depuis le ledger, handle non ouverte → 3e temps.
        let mut relu = EtatChat::nouveau("bmad-agent-architect", "Winston", "System Architect", true, SESSION_CLE);
        appliquer_relecture(
            &mut relu,
            &[
                bmad_core::RelectureLigne { role: "user".into(), texte: "salut".into(), note: None, resume_note: false, images: Vec::new() },
                bmad_core::RelectureLigne {
                    role: "assistant".into(),
                    texte: "par".into(),
                    note: Some(bmad_core::NoteRelecture::Interrompu),
                    resume_note: false, images: Vec::new(),
                },
                bmad_core::RelectureLigne {
                    role: "assistant".into(),
                    texte: "début".into(),
                    note: Some(bmad_core::NoteRelecture::Fermeture),
                    resume_note: false, images: Vec::new(),
                },
            ],
            std::path::Path::new("."),
            "20261221-211848-10f7",
        );
        assert_eq!(relu.honnetete(), W_SESSION_TERMINEE, "3e temps de l'arc");
        assert_eq!(relu.bulles.len(), 3);
        assert!(relu.bulles[0].moi && !relu.bulles[1].moi && !relu.bulles[2].moi);
        assert_eq!(relu.bulles[1].note, Some(NoteBulle::Interrompu), "partials → note FAINT");
        assert_eq!(relu.bulles[2].note, Some(NoteBulle::Fermeture), "AE-2 : shutdown en plein stream → note dédiée");
        assert_eq!(relu.session_id.as_deref(), Some("20261221-211848-10f7"));
        // Premier envoi de la reprise : le handle renaît → retour au 2e temps.
        appliquer(&mut relu, &engine_event_cree());
        assert_eq!(relu.honnetete(), W_SESSION_EN_COURS);
        assert!(relu.relue, "la relecture ne s'efface pas — elle continue la conversation");
    }

    /// E06-REQ-04 / AD-6 — gate du pourcentage : « X tok » seul tant que le budget n'est pas
    /// chiffré ; « · X % du contexte » uniquement avec `budget_calibre` ; masqué à 0.
    #[test]
    fn micro_caption_gate_pourcentage() {
        assert_eq!(micro_caption(0, None, false), None, "masqué tant qu'aucun token");
        assert_eq!(micro_caption(0, Some(16_384), false), None);
        assert_eq!(micro_caption(1240, None, false).as_deref(), Some("1240 tok"), "budget non chiffré : pas de %");
        assert_eq!(
            micro_caption(1240, Some(16_000), false).as_deref(),
            Some("1240 tok · 8 % du contexte"),
            "budget chiffré : pourcentage affiché"
        );
        assert_eq!(micro_caption(6, Some(0), false).as_deref(), Some("6 tok"), "budget 0 : jamais de division");
        // E11 S2 (V10 surface 2) — suffixe « · compacté » greffé sur la caption existante ;
        // masquée à 0 token (gate conservé — aucun état résiduel sans compteur).
        assert_eq!(micro_caption(1240, Some(16_000), true).as_deref(), Some("1240 tok · 8 % du contexte · compacté"));
        assert_eq!(micro_caption(1240, None, true).as_deref(), Some("1240 tok · compacté"));
        assert_eq!(micro_caption(0, Some(16_384), true), None, "0 token : caption masquée même compactée");
    }

    /// E10-REQ-04 — barre de budget : MÊME gate que la caption (compteur > 0 ET budget chiffré
    /// Some(>0)) et clamp à 1 au dépassement (pleine à 100 %, jamais de deuxième couleur).
    #[test]
    fn barre_budget_gate_et_clamp() {
        // Gate : masquée sans compteur ou sans budget — jamais de jauge sur du vide (INV-2).
        assert!(!barre_visible(None, Some(16_384)), "compteur absent : masquée");
        assert!(!barre_visible(Some(0), Some(16_384)), "compteur 0 : masquée");
        assert!(!barre_visible(Some(2548), None), "budget absent : masquée");
        assert!(!barre_visible(Some(2548), Some(0)), "budget 0 : masquée");
        // Visible : compteur > 0 ET budget Some(>0) — même gate que la caption.
        assert!(barre_visible(Some(2548), Some(16_384)));
        // Clamp : min(tok/budget, 1) — le dépassement reste PLEIN (caption honnête à part).
        assert_eq!(largeur_remplissage(0, 16_384), 0.0);
        assert_eq!(largeur_remplissage(8_192, 16_384), 0.5);
        assert_eq!(largeur_remplissage(16_384, 16_384), 1.0);
        assert_eq!(largeur_remplissage(17_024, 16_384), 1.0, "dépassement : pleine à 100 %");
        assert_eq!(largeur_remplissage(5, 0), 0.0, "budget 0 : jamais de division");
    }

    /// K1 → K2 → K4 : TourDemarre pose l'attente, les Delta grossissent la bulle au vrai flux
    /// avec compteur tokens, TourFini clôt — la bulle ne disparaît JAMAIS (règle d'or).
    #[test]
    fn cycle_tour_nominal() {
        let mut etat = EtatChat::nouveau("w", "W", "", true, SESSION_CLE);
        appliquer(&mut etat, &EngineEvent::TourDemarre { session: SESSION_CLE.into(), tour: 1 });
        assert_eq!(etat.phase, Phase::Attente);
        assert_eq!(etat.tokens_affiches, None, "compteur masqué tant que 0 token");

        appliquer(&mut etat, &delta("Bon"));
        appliquer(&mut etat, &delta("jour"));
        assert_eq!(etat.phase, Phase::Streaming);
        assert_eq!(etat.bulles.len(), 1);
        assert_eq!(etat.bulles[0].texte, "Bonjour");
        assert_eq!(etat.tokens_affiches, Some(est_tokens("Bonjour")));

        appliquer(
            &mut etat,
            &EngineEvent::TourFini {
                session: SESSION_CLE.into(),
                tour: 1,
                usage: Some(bmad_core::Usage { prompt_tokens: 10, completion_tokens: 2, total_tokens: 12 }),
                tokens_est: 2,
                ttft_ms: 20,
                tok_s: Some(5.0),
            },
        );
        assert_eq!(etat.phase, Phase::Repos);
        // MÊME quantité que l'estimation live : completion seul (2), pas total (12) — pas de
        // saut visible du compteur en en-tête.
        assert_eq!(etat.tokens_affiches, Some(2), "l'usage serveur corrige l'estimation sur la completion (AD-6)");
        assert_eq!(etat.bulles.len(), 1, "la bulle reste");
    }

    /// Tour fini VIDE sans usage : le compteur reste MASQUÉ (None), jamais « 0 tok » (matrice
    /// E06-REQ-04) ; et un usage à completion 0 ne réveille pas le compteur.
    #[test]
    fn tour_fini_vide_compteur_masque() {
        let mut etat = EtatChat::nouveau("w", "W", "", true, SESSION_CLE);
        appliquer(&mut etat, &delta("ok"));
        appliquer(
            &mut etat,
            &EngineEvent::TourFini { session: SESSION_CLE.into(), tour: 1, usage: None, tokens_est: 0, ttft_ms: 5, tok_s: None },
        );
        assert_eq!(etat.tokens_affiches, None, "masqué tant que 0 token");
        appliquer(
            &mut etat,
            &EngineEvent::TourFini {
                session: SESSION_CLE.into(),
                tour: 2,
                usage: Some(bmad_core::Usage { prompt_tokens: 9, completion_tokens: 0, total_tokens: 9 }),
                tokens_est: 0,
                ttft_ms: 5,
                tok_s: None,
            },
        );
        assert_eq!(etat.tokens_affiches, None, "completion 0 → toujours masqué");
    }

    /// Delta TARDIF pendant l'arrêt : le partiel continue d'être appendu (règle d'or) mais la
    /// phase ne revert PAS en Streaming — « ■ Arrêter » ne reparaît pas avant l'acquit.
    #[test]
    fn delta_tardif_pendant_arret_en_cours() {
        let mut etat = EtatChat::nouveau("w", "W", "", true, SESSION_CLE);
        etat.phase = Phase::ArretEnCours;
        appliquer(&mut etat, &delta("suite tardive"));
        assert_eq!(etat.phase, Phase::ArretEnCours, "la phase ne revert pas avant l'acquit");
        assert_eq!(etat.bulles.last().unwrap().texte, "suite tardive", "le partiel continue d'être appendu");
        appliquer(&mut etat, &EngineEvent::TourAnnule { session: SESSION_CLE.into(), partiel: String::new() });
        assert_eq!(etat.phase, Phase::Repos, "l'acquit rend le composer actif");
    }

    /// K3a — annulation acquittée : partiel conservé + ligne FAINT « Réponse interrompue à ta
    /// demande. » ; le composer redevient actif (phase Repos).
    #[test]
    fn annulation_partiel_conserve() {
        let mut etat = EtatChat::nouveau("w", "W", "", true, SESSION_CLE);
        etat.bulles.push(Bulle { moi: true, texte: "salut".into(), note: None, note_resume: false, images: Vec::new(), images_perdues: 0 });
        appliquer(&mut etat, &delta("une réponse"));
        appliquer(&mut etat, &EngineEvent::TourAnnule { session: SESSION_CLE.into(), partiel: "une réponse".into() });
        assert_eq!(etat.phase, Phase::Repos);
        assert_eq!(etat.bulles.last().unwrap().texte, "une réponse", "règle d'or");
        assert_eq!(etat.bulles.last().unwrap().note, Some(NoteBulle::Interrompu));
    }

    /// K3b — erreur : ligne rouge typée SOUS la bulle partielle (qui reste) + « Réessayer » ;
    /// au tour suivant (Réessayer), la ligne d'erreur disparaît et la bulle partielle garde sa
    /// note FAINT « première tentative interrompue » (sémantique ledger AD-3).
    #[test]
    fn erreur_puis_reessayer() {
        let mut etat = EtatChat::nouveau("w", "W", "", true, SESSION_CLE);
        appliquer(&mut etat, &delta("début"));
        appliquer(
            &mut etat,
            &EngineEvent::TourErreur {
                session: SESSION_CLE.into(),
                tour: 1,
                cause: CauseEchec::ErreurFlux { code: "saturation".to_owned(), message: "x".into() },
            },
        );
        assert_eq!(etat.phase, Phase::Repos);
        let erreur = etat.erreur.as_ref().expect("ligne d'erreur typée");
        assert_eq!(erreur.cause, CauseEchec::ErreurFlux { code: "saturation".to_owned(), message: "x".into() });
        assert_eq!(wording_cause(&erreur.cause), w_erreur_serveur("saturation"));
        assert_eq!(etat.bulles.last().unwrap().texte, "début", "le partiel reste");

        // Réessayer : même tour relancé — la bulle partielle note FAINT, l'erreur s'efface.
        appliquer(&mut etat, &EngineEvent::TourDemarre { session: SESSION_CLE.into(), tour: 1 });
        assert!(etat.erreur.is_none(), "la ligne d'erreur disparaît");
        assert_eq!(etat.bulles.last().unwrap().note, Some(NoteBulle::PremiereTentative));
        assert_eq!(etat.phase, Phase::Attente);
    }

    /// ArretEnCours : le bouton « ■ Arrêter » devient « Arrêt en cours… » jusqu'à l'acquit —
    /// la phase est posée par le shell au clic `Annuler` et rendue par `TourAnnule`.
    #[test]
    fn arret_en_cours_jusqu_a_acquit() {
        let mut etat = EtatChat::nouveau("w", "W", "", true, SESSION_CLE);
        etat.phase = Phase::ArretEnCours; // posé par le shell au clic (commande Annuler).
        assert!(matches!(etat.phase, Phase::ArretEnCours));
        appliquer(&mut etat, &EngineEvent::TourAnnule { session: SESSION_CLE.into(), partiel: String::new() });
        assert_eq!(etat.phase, Phase::Repos, "l'acquit rend le composer actif");
    }

    /// Les événements d'UNE AUTRE session sont ignorés (corrélation par clé de panneau).
    #[test]
    fn correlation_session() {
        let mut etat = EtatChat::nouveau("w", "W", "", true, SESSION_CLE);
        appliquer(&mut etat, &EngineEvent::TourDemarre { session: "autre".into(), tour: 1 });
        assert_eq!(etat.phase, Phase::Repos);
        appliquer(&mut etat, &EngineEvent::Delta { session: "autre".into(), texte: "x".into() });
        assert!(etat.bulles.is_empty(), "un Delta d'une autre session ne touche pas le panneau");
        // Le Delta de LA session du panneau, lui, s'applique.
        appliquer(&mut etat, &delta("x"));
        assert_eq!(etat.bulles.len(), 1);
        // V8 généralisée (E09-REQ-12) : le bandeau appartient à la session qui l'a émis — un
        // `ApprobationRequise` CROISÉ (autre clé) ne pose JAMAIS le bandeau de ce panneau ;
        // celui de LA clé du panneau, si.
        let mut croise = event_approbation("appr_x_1", "write_artifact", "c", "r");
        if let EngineEvent::ApprobationRequise { session, .. } = &mut croise {
            *session = "autre".into();
        }
        appliquer(&mut etat, &croise);
        assert!(etat.approbation.is_none(), "un bandeau d'une autre session ne touche pas le panneau");
        appliquer(&mut etat, &event_approbation("appr_1_2", "write_artifact", "c", "r"));
        assert!(etat.approbation.is_some(), "le bandeau de LA session s'applique");
    }

    /// Géométrie composer : pousse 1→6 lignes (~150 px), pill < 2 lignes, rounded.md ≥ 2.
    #[test]
    fn geometrie_composer() {
        let p = 1.0;
        assert!(hauteur_composer(1, p) < hauteur_composer(2, p));
        assert!(hauteur_composer(6, p) <= hauteur_composer(7, p), "plafond 6 lignes");
        assert!(hauteur_composer(6, p) <= 164.0 * p + 1.0, "~150 px de contenu + padding");
        // Hauteur FIXE : les images n'ajoutent aucune hauteur (demande Gilles 2026-12-29) —
        // la hauteur dépend des seules lignes de texte.
        assert_eq!(hauteur_composer(1, p), hauteur_composer(1, p), "hauteur 1 ligne stable");
        let pill = rayon_composer(1, hauteur_composer(1, p), p);
        let md = rayon_composer(2, hauteur_composer(2, p), p);
        assert_eq!(md.nw, 12, "rounded.md 12 px à partir de deux lignes");
        assert!(pill.nw > md.nw, "pill sous deux lignes");
    }

    /// Regression (bug backlog 1) : le cadre suit l'enveloppe VISUELLE du texte, pas seulement
    /// les `\n` — un bloc long sans saut de ligne doit pousser le cadre au-dela d'une ligne ;
    /// Maj+Entrée garde la croissance ligne à ligne ; au-dela de six lignes le plafond tient.
    #[test]
    fn composer_suite_le_wrapping_visuel() {
        let ctx = egui::Context::default();
        let screen = egui::Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(800.0, 700.0));
        let rect = egui::Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(720.0, 600.0));
        let largeur = largeur_enveloppe_composer(rect, 1.0);
        let mut etat = EtatChat::nouveau("w", "W", "", true, SESSION_CLE);
        let (mut vues, mut vues_explicites, mut vues_plafond) = (0, 0, 0);
        let _ = ctx.run(
            egui::RawInput { screen_rect: Some(screen), ..Default::default() },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    etat.segments = segments_depuis_texte(&"mot ".repeat(200));
                    vues = lignes_vues(ui, &etat.texte_composer(), largeur);
                    etat.segments = segments_depuis_texte("ligne un\nligne deux");
                    vues_explicites = lignes_vues(ui, &etat.texte_composer(), largeur);
                    etat.segments = segments_depuis_texte(&"mot ".repeat(2000));
                    vues_plafond = lignes_vues(ui, &etat.texte_composer(), largeur);
                });
            },
        );
        // BUG-01 : texte enveloppe sans saut → le cadre doit depasser une ligne.
        assert!(vues >= 2, "texte enveloppe sans saut de ligne compte >= 2 lignes (obtenu : {vues})");
        assert!(hauteur_composer(vues, 1.0) > hauteur_composer(1, 1.0), "le cadre pousse ligne à ligne");
        // BUG-05 : Maj+Entrée continue de croitre ligne à ligne (E06 S1).
        assert_eq!(vues_explicites, 2, "Maj+Entrée = deux lignes vues");
        // BUG-02 : au-dela de six lignes enveloppees, hauteur plafonnee.
        assert!(vues_plafond > 6, "le texte depasse bien le plafond (obtenu : {vues_plafond})");
        assert_eq!(hauteur_composer(vues_plafond, 1.0), hauteur_composer(6, 1.0), "plafond six lignes");
    }

    /// Hue avatar : déterministe, couleur stable (régression FNV-1a figée au core).
    #[test]
    fn couleur_avatar_stable() {
        let c1 = couleur_avatar(bmad_core::hue_avatar("bmad-agent-architect"));
        let c2 = couleur_avatar(bmad_core::hue_avatar("bmad-agent-architect"));
        assert_eq!(c1, c2);
        assert_ne!(c1, couleur_avatar(bmad_core::hue_avatar("bmad-agent-pm")));
    }

    // --- helpers ---------------------------------------------------------------------------------
    fn delta(texte: &str) -> EngineEvent {
        EngineEvent::Delta { session: SESSION_CLE.into(), texte: texte.into() }
    }
    fn engine_event_cree() -> EngineEvent {
        EngineEvent::SessionCreee { session: SESSION_CLE.into(), id: "20260101-000000-0000".into(), agent: "w".into() }
    }

    /// Harnais headless `peindre_chat` — routage des GESTES par phase (ce que les tests de
    /// sémantique pure ne couvrent pas : la peinture elle-même). Entrée ignorée en streaming,
    /// envoi en Repos, « ■ Arrêter » → Annuler + ArretEnCours, ✕ → fermer, carte → préfill
    /// sans envoi (INV-1).
    #[test]
    fn peindre_chat_routage_des_gestes() {
        let ctx = egui::Context::default();
        let screen = egui::Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(800.0, 700.0));
        let rect = egui::Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(720.0, 600.0));
        let modele = "modele-test".to_owned();
        let mut etat = EtatChat::nouveau("w", "W", "", true, SESSION_CLE);

        // Géométrie composer/bouton/✕ — MÊMES formules que `peindre_chat` (p=1, composer 1 ligne).
        let pad = 20.0;
        let bouton_l = 96.0;
        let hauteur_compo = hauteur_composer(1, 1.0);
        let composer_haut = rect.bottom() - 18.0 - hauteur_compo - 8.0;
        let rect_compo = Rect::from_min_size(
            pos2(rect.left() + pad, composer_haut),
            egui::vec2(rect.width() - 2.0 * pad - bouton_l - 8.0, hauteur_compo),
        );
        let rect_bouton = Rect::from_min_max(
            pos2(rect_compo.max.x + 8.0, rect_compo.max.y - 30.0),
            pos2(rect_compo.max.x + 8.0 + bouton_l, rect_compo.max.y),
        );
        let rect_x = Rect::from_min_size(
            pos2(rect.right() - pad - 26.0, rect.top() + (62.0 - 26.0) * 0.5),
            egui::vec2(26.0, 26.0),
        );

        let clic = |p: egui::Pos2, pressed: bool| egui::Event::PointerButton {
            pos: p,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::default(),
        };
        let entree = || egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: Some(egui::Key::Enter),
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::default(),
        };

        // Les clics sont routés avec les rects du pass PRÉCÉDENT : une frame de chauffe précède
        // chaque clic (même discipline que rail::tests_couches).
        let run = |ctx: &egui::Context,
                  etat: &mut EtatChat,
                  events: Vec<egui::Event>,
                  retours: &mut GestesChat| {
            let _ = ctx.run(
                egui::RawInput { screen_rect: Some(screen), events, ..Default::default() },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        *retours = peindre_chat(ui, rect, etat, &modele, true, 1.0, None, None, false);
                    });
                },
            );
        };

        // 1) Repos + texte + Entrée → envoi (composer vidé, phase Attente).
        let mut ret = GestesChat::default();
        run(&ctx, &mut etat, vec![], &mut ret); // chauffe.
        etat.segments = segments_depuis_texte("salut");
        run(&ctx, &mut etat, vec![entree()], &mut ret);
        assert_eq!(ret.envoyer.as_deref(), Some("salut"), "Entrée en Repos → envoi");
        assert_eq!(etat.phase, Phase::Attente);
        assert!(segments_vides(&etat.segments), "composer vidé après envoi");

        // 2) Entrée en streaming → IGNORÉE (le geste disponible est « ■ Arrêter »), phase intacte.
        etat.phase = Phase::Streaming;
        run(&ctx, &mut etat, vec![], &mut ret); // chauffe.
        run(&ctx, &mut etat, vec![entree()], &mut ret);
        assert!(ret.envoyer.is_none(), "Entrée ignorée en streaming");
        assert_eq!(etat.phase, Phase::Streaming, "phase intacte — seul « ■ Arrêter » agit");

        // 3) « ■ Arrêter » (Attente/Streaming) → annuler + ArretEnCours (« Arrêt en cours… »
        // jusqu'à l'acquit `TourAnnule`).
        run(&ctx, &mut etat, vec![], &mut ret); // chauffe (rects du bouton).
        run(&ctx, &mut etat, vec![clic(rect_bouton.center(), true), clic(rect_bouton.center(), false)], &mut ret);
        assert!(ret.annuler, "clic « ■ Arrêter » → annuler");
        assert_eq!(etat.phase, Phase::ArretEnCours, "« Arrêt en cours… » jusqu'à l'acquit");

        // 4) Repos + clic bouton → envoi.
        etat.phase = Phase::Repos;
        etat.segments = segments_depuis_texte("texte");
        run(&ctx, &mut etat, vec![], &mut ret); // chauffe.
        run(&ctx, &mut etat, vec![clic(rect_bouton.center(), true), clic(rect_bouton.center(), false)], &mut ret);
        assert_eq!(ret.envoyer.as_deref(), Some("texte"), "clic bouton en Repos → envoi");

        // 5) ✕ → fermer (même effet qu'Esc sur le haut de pile).
        run(&ctx, &mut etat, vec![], &mut ret); // chauffe.
        run(&ctx, &mut etat, vec![clic(rect_x.center(), true), clic(rect_x.center(), false)], &mut ret);
        assert!(ret.fermer, "clic ✕ → fermer");

        // 6) Clic carte → PREFILL seul, JAMAIS d'envoi (INV-1). Harness dédié : `peindre_carte`
        // seule dans un CentralPanel, rect capturé avec les MÊMES formules que la peinture.
        let ctx_carte = egui::Context::default();
        let screen_carte = egui::Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(800.0, 700.0));
        let rect_carte: std::cell::RefCell<egui::Rect> = std::cell::RefCell::new(egui::Rect::NOTHING);
        let run_carte = |ctx: &egui::Context, events: Vec<egui::Event>, retours: &mut GestesChat| {
            let _ = ctx.run(
                egui::RawInput { screen_rect: Some(screen_carte), events, ..Default::default() },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        // Rect capturé avec les MÊMES formules que `peindre_carte` (pour le clic).
                        let carte = cartes(true).into_iter().next().unwrap();
                        let max_largeur = (ui.available_size().x * 0.85).min(520.0);
                        let g_titre = ui.ctx().fonts(|f| {
                            f.layout_no_wrap(carte.titre.to_owned(), egui::FontId::new(12.5, egui::FontFamily::Proportional), Color32::WHITE)
                        });
                        let g_desc = ui.ctx().fonts(|f| {
                            f.layout(carte.description.to_owned(), egui::FontId::new(11.0, egui::FontFamily::Proportional), Color32::WHITE, max_largeur - 28.0)
                        });
                        *rect_carte.borrow_mut() = Rect::from_min_size(
                            ui.cursor().min,
                            egui::vec2(max_largeur, g_titre.size().y + g_desc.size().y + 26.0),
                        );
                        *retours = GestesChat::default();
                        // `Carte` non Clone — reconstruite à chaque frame (même valeur).
                        peindre_carte(ui, cartes(true).into_iter().next().unwrap(), 1.0, 1.0, retours);
                    });
                },
            );
        };
        let mut ret_carte = GestesChat::default();
        run_carte(&ctx_carte, vec![], &mut ret_carte); // chauffe (rects de la carte).
        let centre = rect_carte.borrow().center();
        run_carte(
            &ctx_carte,
            vec![clic(centre, true), clic(centre, false)],
            &mut ret_carte,
        );
        assert_eq!(
            ret_carte.prefill.as_deref(),
            Some("Lance mon skill habituel — guide-moi pas à pas."),
            "clic carte → prefill"
        );
        assert!(ret_carte.envoyer.is_none(), "clic carte → JAMAIS d'envoi auto (INV-1)");

        // 7) E08 S4 (V8, E08-REQ-15/INV-1) — routage clic → geste des boutons de décision du
        // bandeau d'approbation : `etat.approbation` pendu (complet:true), clic sur le primaire →
        // `approuver`, clic « Refuser » → `refuser` — le geste explicite que le pont consomme.
        // Rects capturés avec les MÊMES formules que `peindre_chat`/`peindre_bandeau_approbation`
        // (pad bandeau 12, p=1) — une source unique de vérité pour la géométrie du test.
        etat.phase = Phase::Repos;
        etat.segments.clear(); etat.curseur_segment = 0;
        etat.ligne_mutee = None;
        etat.collage_surveille = false;
        etat.approbation = Some(DonneesApprobation {
            id: "appr_1_1".into(),
            nom: "write_artifact".into(),
            cible: "_bmad-output/existe.md".into(),
            resume: "écrase la note".into(),
            complet: true,
        });
        let rect_primaire: std::cell::RefCell<egui::Rect> = std::cell::RefCell::new(egui::Rect::NOTHING);
        let rect_refus: std::cell::RefCell<egui::Rect> = std::cell::RefCell::new(egui::Rect::NOTHING);
        let run_bandeau = |ctx: &egui::Context,
                          etat: &mut EtatChat,
                          events: Vec<egui::Event>,
                          retours: &mut GestesChat| {
            let _ = ctx.run(
                egui::RawInput { screen_rect: Some(screen), events, ..Default::default() },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        // MÊMES formules que la peinture (mesure galley comprise).
                        let approb = etat.approbation.as_ref().unwrap();
                        let pad_b = 12.0;
                        let w = rect.width() - 2.0 * pad_b;
                        let g_titre = galley_wrap(ui, W_APPROBATION_TITRE, 12.5, Color32::WHITE, w);
                        let g_nom = galley_mono_wrap(ui, &approb.nom, 11.0, Color32::WHITE, w);
                        let g_cible = galley_mono_wrap(ui, &approb.cible, 11.0, Color32::WHITE, w);
                        let g_resume = galley_wrap(ui, &approb.resume, 12.5, Color32::WHITE, w);
                        let g_hon = galley_wrap(ui, W_APPROBATION_HONNETETE, 10.5, Color32::WHITE, w);
                        let g_primaire = galley(ui, libelle_approuver(&approb.nom), 12.0, Color32::WHITE);
                        let g_refus = galley(ui, W_REFUSER, 12.0, Color32::WHITE);
                        let hauteur_boutons = (g_primaire.size().y + 12.0).max(30.0);
                        let hauteur = 2.0 * pad_b + g_titre.size().y + g_nom.size().y + g_cible.size().y
                            + g_resume.size().y + g_hon.size().y + hauteur_boutons + 5.0 * 6.0;
                        let bas = composer_haut - 8.0;
                        let mut y = bas - hauteur + pad_b;
                        y += g_titre.size().y + 6.0 + g_nom.size().y + 2.0 + g_cible.size().y + 6.0
                            + g_resume.size().y + 6.0 + g_hon.size().y + 8.0;
                        *rect_primaire.borrow_mut() = Rect::from_min_size(
                            pos2(rect.min.x + pad_b, y),
                            egui::vec2(g_primaire.size().x + 24.0, 30.0),
                        );
                        *rect_refus.borrow_mut() = Rect::from_min_size(
                            pos2(rect_primaire.borrow().max.x + 8.0, y),
                            egui::vec2(g_refus.size().x + 24.0, 30.0),
                        );
                        *retours = peindre_chat(ui, rect, etat, &modele, true, 1.0, None, None, false);
                    });
                },
            );
        };

        let mut ret_b = GestesChat::default();
        run_bandeau(&ctx, &mut etat, vec![], &mut ret_b); // chauffe (rects du pass précédent).
        let centre_a = rect_primaire.borrow().center();
        run_bandeau(&ctx, &mut etat, vec![clic(centre_a, true), clic(centre_a, false)], &mut ret_b);
        assert!(ret_b.approuver, "clic « Approuver l'écrasement » → approuver (E08-REQ-15)");
        assert!(!ret_b.refuser, "le primaire ne produit que `approuver`");
        let centre_r = rect_refus.borrow().center();
        run_bandeau(&ctx, &mut etat, vec![clic(centre_r, true), clic(centre_r, false)], &mut ret_b);
        assert!(ret_b.refuser, "clic « Refuser » → refuser (E08-REQ-15)");
        assert!(!ret_b.approuver, "« Refuser » ne produit que `refuser`");

        // 8) INV-2 — payload INCOMPLET : la ligne honnête tient lieu de bandeau, AUCUN bouton
        // fabriqué cliquable — cliquer où les boutons auraient été ne sort AUCUN geste.
        etat.approbation.as_mut().unwrap().complet = false;
        let mut ret_i = GestesChat::default();
        run_bandeau(&ctx, &mut etat, vec![], &mut ret_i); // chauffe.
        let centre_a = rect_primaire.borrow().center();
        let centre_r = rect_refus.borrow().center();
        run_bandeau(
            &ctx,
            &mut etat,
            vec![clic(centre_a, true), clic(centre_a, false), clic(centre_r, true), clic(centre_r, false)],
            &mut ret_i,
        );
        assert!(!ret_i.approuver && !ret_i.refuser, "payload incomplet → aucun geste (INV-2)");
        assert!(ret_i.envoyer.is_none(), "aucun envoi fantôme non plus");
    }

    /// E08 S3 (E08-REQ-21, V6 [ADOPTED] — watch seul en P4) : le chat IGNORE les événements
    /// d'ACTIVITÉ outils (`OutilAppele`/`OutilTermine`) — aucune bulle, aucune chip, phase et
    /// compteur inchangés. Scindé en S4 : `ApprobationRequise` n'est PLUS ignoré — c'est un
    /// geste obligatoire posé par le moteur, consommé par `appliquer` (test dédié ci-dessous).
    #[test]
    fn evenements_outils_ignores_par_le_chat_v6() {
        let mut etat = EtatChat::nouveau("w", "W", "", true, SESSION_CLE);
        appliquer(&mut etat, &delta("texte visible"));
        let bulles_avant: Vec<(bool, String)> = etat.bulles.iter().map(|b| (b.moi, b.texte.clone())).collect();
        let tokens_avant = etat.tokens_affiches;
        let phase_avant = etat.phase;

        appliquer(
            &mut etat,
            &EngineEvent::OutilAppele { session: SESSION_CLE.into(), tour: 1, appel: 1, nom: "read_file".into(), cible: "a.md".into(), externe: None, source: None },
        );
        appliquer(
            &mut etat,
            &EngineEvent::OutilTermine {
                session: SESSION_CLE.into(),
                tour: 1,
                appel: 1,
                nom: "read_file".into(),
                statut: "ok".into(),
                extrait: "première ligne".into(),
                externe: None,
                source: None,
            },
        );

        let bulles_apres: Vec<(bool, String)> = etat.bulles.iter().map(|b| (b.moi, b.texte.clone())).collect();
        assert_eq!(bulles_apres, bulles_avant, "aucune bulle d'outil (V6)");
        assert_eq!(etat.phase, phase_avant, "Phase inchangée en P4 — l'activité vit dans les événements");
        assert_eq!(etat.tokens_affiches, tokens_avant, "compteur « completion seule » inchangé");
        assert!(etat.approbation.is_none(), "V6 : aucun état d'approbation fantôme");
    }

    // --- E08 S4 : bandeau d'approbation V8 (consommation, unicité, INV-2, fins d'attente) ----------

    fn event_approbation(id: &str, nom: &str, cible: &str, resume: &str) -> EngineEvent {
        EngineEvent::ApprobationRequise {
            session: SESSION_CLE.into(),
            tour: 1,
            appel: 2,
            approbation: id.into(),
            nom: nom.into(),
            cible: cible.into(),
            resume: resume.into(),
        }
    }

    /// AD-13/V8 — `ApprobationRequise` EST consommé : l'état `approbation` porte le payload
    /// VERBATIM (jamais reformulé, INV-2) ; AUCUNE bulle ajoutée par le bandeau (c'est un état
    /// du panneau, pas un message du fil) ; un second événement REMPLACE le contenu — jamais
    /// il ne s'empile (état `Option` = unicité par construction).
    #[test]
    fn approbation_consommee_remplacee_jamais_empilee() {
        let mut etat = EtatChat::nouveau("w", "W", "", true, SESSION_CLE);
        appliquer(&mut etat, &delta("texte visible"));
        let bulles_avant = etat.bulles.len();

        appliquer(&mut etat, &event_approbation("appr_1_2", "write_artifact", "_bmad-output/a.md", "écrase la note"));
        let approb = etat.approbation.as_ref().expect("bandeau pendu");
        assert!(approb.complet);
        assert_eq!(approb.id, "appr_1_2", "l'id émis voyage tel quel vers la décision");
        assert_eq!(approb.nom, "write_artifact", "nom verbatim");
        assert_eq!(approb.cible, "_bmad-output/a.md", "cible verbatim");
        assert_eq!(approb.resume, "écrase la note", "resume verbatim — jamais reformulé (INV-2)");
        assert_eq!(etat.bulles.len(), bulles_avant, "le bandeau n'ajoute AUCUNE bulle");

        // Second `ApprobationRequise` : REMPLACE le contenu, jamais s'empile.
        appliquer(&mut etat, &event_approbation("appr_1_3", "update_state", "e #3 → done", "passe en done"));
        let approb = etat.approbation.as_ref().expect("toujours un seul bandeau");
        assert_eq!(approb.id, "appr_1_3");
        assert_eq!(approb.nom, "update_state");
        assert_eq!(etat.bulles.len(), bulles_avant, "toujours aucune bulle");
    }

    /// INV-2 — payload INCOMPLET (champ vide) : état `complet: false` — la peinture rendra la
    /// ligne honnête `W_APPROBATION_INDISPONIBLE` à la place du bandeau, JAMAIS un bouton
    /// fabriqué. La sémantique garde ici le drapeau ; la peinture n'alloue aucun bouton sur
    /// `complet: false` (gardé par routage des gestes).
    #[test]
    fn approbation_incomplete_ligne_honnete_pas_de_boutons() {
        let mut etat = EtatChat::nouveau("w", "W", "", true, SESSION_CLE);
        for (id, nom, cible, resume) in [
            ("", "write_artifact", "_bmad-output/a.md", "r"),
            ("appr_1_2", "", "_bmad-output/a.md", "r"),
            ("appr_1_2", "write_artifact", "", "r"),
            ("appr_1_2", "write_artifact", "_bmad-output/a.md", ""),
        ] {
            appliquer(&mut etat, &event_approbation(id, nom, cible, resume));
            assert!(!etat.approbation.as_ref().expect("événement consommé").complet, "{id:?} {nom:?} {cible:?} {resume:?}");
        }
        // Wording figé de la ligne honnête (mot pour mot).
        assert_eq!(W_APPROBATION_INDISPONIBLE, "approbation indisponible — le moteur a émis un appel incomplet");
    }

    /// E08-REQ-16 / V8 « Vie » — toute FIN d'attente retire le bandeau : `TourFini`,
    /// `TourAnnule` (annulation en attente, règle d'or K3a portée par la note FAINT),
    /// `TourErreur`. Le tour successeur n'hérite jamais d'une attente périmée.
    #[test]
    fn fin_attente_retire_le_bandeau() {
        let cas: Vec<EngineEvent> = vec![
            EngineEvent::TourFini { session: SESSION_CLE.into(), tour: 1, usage: None, tokens_est: 0, ttft_ms: 1, tok_s: None },
            EngineEvent::TourAnnule { session: SESSION_CLE.into(), partiel: String::new() },
            EngineEvent::TourErreur {
                session: SESSION_CLE.into(),
                tour: 1,
                cause: CauseEchec::Timeout,
            },
        ];
        for evenement in cas {
            let mut etat = EtatChat::nouveau("w", "W", "", true, SESSION_CLE);
            appliquer(&mut etat, &event_approbation("appr_1_2", "write_artifact", "_bmad-output/a.md", "r"));
            assert!(etat.approbation.is_some());
            appliquer(&mut etat, &evenement);
            assert!(etat.approbation.is_none(), "fin d'attente → bandeau retiré ({:?})", evenement);
        }
        // Tour successeur : aucune attente héritée.
        let mut etat = EtatChat::nouveau("w", "W", "", true, SESSION_CLE);
        appliquer(&mut etat, &event_approbation("appr_1_2", "write_artifact", "c", "r"));
        appliquer(&mut etat, &EngineEvent::TourDemarre { session: SESSION_CLE.into(), tour: 2 });
        assert!(etat.approbation.is_none());
    }

    /// E08-REQ-14 — corrélation : l'approbation d'UNE AUTRE session ne touche pas le panneau
    /// (même discipline que `correlation_session`).
    #[test]
    fn approbation_autre_session_ignores() {
        let mut etat = EtatChat::nouveau("w", "W", "", true, SESSION_CLE);
        let mut evt = event_approbation("appr_1_2", "write_artifact", "c", "r");
        if let EngineEvent::ApprobationRequise { session, .. } = &mut evt {
            *session = "autre".into();
        }
        appliquer(&mut etat, &evt);
        assert!(etat.approbation.is_none());
    }

    /// V8 — libellés sensibles au cas du bouton primaire (whitelist P4 fermée) + wordings figés
    /// vérifiés mot pour mot contre la section « Approbation destructrice » d'EXPERIENCE.md.
    #[test]
    fn wordings_v8_figes_et_boutons_sensibles() {
        assert_eq!(libelle_approuver("write_artifact"), W_APPRUVER_ECRASAGE);
        assert_eq!(libelle_approuver("update_state"), W_APPRUVER_MISE_A_JOUR);
        assert_eq!(libelle_approuver("outil_p5"), W_APPRUVER, "repli pour un nom inconnu");
        assert_eq!(W_APPROBATION_TITRE, "Sortie destructrice — l'agent attend ton accord");
        assert_eq!(W_APPRUVER_ECRASAGE, "Approuver l'écrasement");
        assert_eq!(W_APPRUVER_MISE_A_JOUR, "Approuver la mise à jour");
        assert_eq!(W_REFUSER, "Refuser");
        assert_eq!(W_APPROBATION_HONNETETE, "Approuver l'exécute. Refuser le renvoie au modèle — rien ne bouge sans ton geste.");
        assert_eq!(W_REFUS_TRANSMIS, "Refus transmis au modèle — l'appel n'a pas été exécuté.");
        assert_eq!(W_ATTENTE_ACCORD, "Le tour attend ton accord — l'envoi reviendra à la décision du bandeau.");
    }

    /// E10-REQ-01/02 — le refus FAINT de lien disparaît au prochain geste utilisateur (« Envoyer ») :
    /// remplacé au clic suivant, jamais affiché périmé (contrat V2 figé).
    #[test]
    fn envoyer_efface_le_refus_de_lien() {
        let mut etat = EtatChat::nouveau("w", "W", "", true, SESSION_CLE);
        let mut gestes = GestesChat::default();
        etat.refus_lien = Some(crate::documents_view::W_HORS_PROJET.to_owned());
        etat.segments = segments_depuis_texte("salut");
        envoyer_segments(&mut etat, &mut gestes);
        assert!(etat.refus_lien.is_none(), "le prochain geste utilisateur emporte le refus");
        assert_eq!(gestes.envoyer.as_deref(), Some("salut"), "l'envoi est toujours porté");
    }

    /// E10-REQ-02 — fumée headless : bulle ASSISTANTE avec markdown (titre, graisse, lien, fence
    /// non fermée → queue brute) + bulle UTILISATEUR intacte + refus au fil — peint SANS panique ;
    /// la peinture seule ne déclenche AUCUN geste (un lien ne part QUE sur clic réel — routage
    /// mesuré couvert par les tests `md_peinture` à rects mesurés).
    #[test]
    fn bulle_assistante_rendue_utilisateur_brut_smoke() {
        let ctx = egui::Context::default();
        let rect = egui::Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(720.0, 600.0));
        let mut etat = EtatChat::nouveau("w", "W", "", true, SESSION_CLE);
        etat.bulles.push(Bulle { moi: true, texte: "**littéral** pour l'utilisateur".into(), note: None, note_resume: false, images: Vec::new(), images_perdues: 0 });
        etat.bulles.push(Bulle {
            moi: false,
            texte: "# Titre\n\n**gras** et [doc](x.md)\n\n```rust\nlet x = ".into(),
            note: None,
            note_resume: false, images: Vec::new(), images_perdues: 0,
        });
        etat.refus_lien = Some(crate::documents_view::W_HORS_PROJET.to_owned());

        let sortie = std::cell::RefCell::new(None);
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            let reponse = egui::CentralPanel::default().show(ctx, |ui| {
                peindre_chat(ui, rect, &mut etat, "modele-test", true, 1.0, None, None, false)
            });
            *sortie.borrow_mut() = Some(reponse.inner);
        });
        let gestes = sortie.into_inner().expect("une frame peinte");
        assert!(gestes.lien.is_none(), "la peinture ne déclenche pas de lien");
        assert!(gestes.envoyer.is_none());
    }

    /// E10-REQ-02 « STREAM » — file pas encore rendable proprement : la bulle assistante peinte
    /// en phase Streaming garde sa queue brute (le caret `▍` pend au bout de la queue — chemin
    /// `caret_dans_queue` de `peindre_bulle`), et le partiel ne disparaît JAMAIS de l'état
    /// (règle d'or : la peinture n'y touche pas — annulation/erreur conservent tout texte reçu).
    /// VG-B/IA-04 — le placement du caret « au bout de la queue » est asserté par lui-même
    /// (le test `stream_file_brute_caret_en_bout_et_partiel_intact` ne couvrait que
    /// `separer_rendable` ; une régression du placement passait silencieusement).
    #[test]
    fn placement_du_caret_assert() {
        assert!(super::placer_caret_dans_queue(true, true), "queue présente → caret dans la queue");
        assert!(!super::placer_caret_dans_queue(true, false), "pas de queue → caret au dernier bloc rendu");
        assert!(!super::placer_caret_dans_queue(false, true), "pas de caret → rien");
    }

    #[test]
    fn stream_file_brute_caret_en_bout_et_partiel_intact() {
        let ctx = egui::Context::default();
        let rect = egui::Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(720.0, 600.0));
        let mut etat = EtatChat::nouveau("w", "W", "", true, SESSION_CLE);
        etat.bulles.push(Bulle {
            moi: false,
            texte: "# Titre rendu\n\ndu **gras** et [doc](x.md)\n\n```rust\nlet x = ".into(),
            note: None,
            note_resume: false, images: Vec::new(), images_perdues: 0,
        });
        etat.phase = Phase::Streaming;

        let avant = etat.bulles[0].texte.clone();
        let sortie = std::cell::RefCell::new(None);
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            let reponse = egui::CentralPanel::default().show(ctx, |ui| {
                peindre_chat(ui, rect, &mut etat, "modele-test", true, 1.0, None, None, false)
            });
            *sortie.borrow_mut() = Some(reponse.inner);
        });
        let gestes = sortie.into_inner().expect("une frame peinte");
        assert!(gestes.lien.is_none(), "la peinture ne déclenche aucun geste");

        // Règle d'or : le texte reçu reste TEL QUE LUS dans l'état — la peinture n'y touche pas.
        assert_eq!(etat.bulles[0].texte, avant, "le partiel ne disparaît jamais au rendu");
        // Le caret en bout de queue s'appuie sur la queue brute : la séparation la porte
        // (fence non fermée → queue verbatim — le caret y pend dans `peindre_bulle`).
        let (_, queue) = markdown::separer_rendable(&avant);
        assert!(!queue.is_empty(), "fence non fermée → queue brute (caret y pend)");
        assert!(queue.ends_with("let x = "), "queue verbatim telle que lue : {queue:?}");
    }

    // --- E11 S2 (E11-REQ-05 / INV-2) : état compacté et note de tour résumé --------------------------

    fn event_compactage(tour: u32, methode: &str) -> EngineEvent {
        EngineEvent::Compactage { session: SESSION_CLE.into(), tour, methode: methode.into() }
    }

    /// Suffixe par méthode : `delestage_seul` → `compacte` posé, AUCUNE note ; `resume` →
    /// `compacte` + note pendante consommée à la création de la bulle assistant (une bulle, une
    /// note). La note ne touche JAMAIS la bulle du tour précédent (en Attente).
    #[test]
    fn compactage_suffixe_par_methode_et_note_par_tour() {
        // delestage_seul : suffixe seul, pas de ligne au fil.
        let mut etat = EtatChat::nouveau("w", "W", "", true, SESSION_CLE);
        appliquer(&mut etat, &EngineEvent::TourDemarre { session: SESSION_CLE.into(), tour: 1 });
        appliquer(&mut etat, &event_compactage(1, "delestage_seul"));
        assert!(etat.compacte, "suffixe posé par TOUTE méthode");
        assert_eq!(etat.note_resume_tour, None, "delestage_seul : aucune note");
        appliquer(&mut etat, &delta("réponse"));
        assert!(!etat.bulles[0].note_resume, "pas de ligne au fil pour le délestage");

        // resume : note pendante (événement avant le premier token) → consommée à la création.
        let mut etat = EtatChat::nouveau("w", "W", "", true, SESSION_CLE);
        appliquer(&mut etat, &EngineEvent::TourDemarre { session: SESSION_CLE.into(), tour: 1 });
        appliquer(&mut etat, &event_compactage(1, "resume"));
        assert!(etat.compacte && etat.note_resume_tour == Some(1));
        appliquer(&mut etat, &delta("réponse depuis le résumé"));
        assert_eq!(etat.bulles.len(), 1);
        assert!(etat.bulles[0].note_resume, "note pendante consommée à la création de la bulle");

        // resume ARRIVÉ APRÈS le début de la réponse (boucle outil longue) : attachée directe.
        let mut etat = EtatChat::nouveau("w", "W", "", true, SESSION_CLE);
        appliquer(&mut etat, &EngineEvent::TourDemarre { session: SESSION_CLE.into(), tour: 1 });
        appliquer(&mut etat, &delta("début"));
        appliquer(&mut etat, &event_compactage(1, "resume"));
        assert!(etat.bulles[0].note_resume, "attachée directement à la bulle en cours");

        // En Attente d'un NOUVEAU tour, la bulle assistant du tour PRÉCÉDENT n'est JAMAIS marquée.
        let mut etat = EtatChat::nouveau("w", "W", "", true, SESSION_CLE);
        appliquer(&mut etat, &EngineEvent::TourDemarre { session: SESSION_CLE.into(), tour: 1 });
        appliquer(&mut etat, &delta("réponse 1"));
        appliquer(&mut etat, &EngineEvent::TourFini { session: SESSION_CLE.into(), tour: 1, usage: None, tokens_est: 2, ttft_ms: 1, tok_s: None });
        // Le pont pousse la bulle utilisateur AVANT l'envoi du tour suivant (présence d'écran).
        etat.bulles.push(Bulle { moi: true, texte: "suite".into(), note: None, note_resume: false, images: Vec::new(), images_perdues: 0 });
        appliquer(&mut etat, &EngineEvent::TourDemarre { session: SESSION_CLE.into(), tour: 2 });
        appliquer(&mut etat, &event_compactage(2, "resume"));
        assert!(!etat.bulles[0].note_resume, "la bulle du tour précédent n'est jamais marquée (INV-2)");
        appliquer(&mut etat, &delta("réponse 2"));
        assert!(etat.bulles[2].note_resume, "la note s'attache à la bulle du tour qui l'a reçue");
    }

    /// Une note par tour : deux `resume` d'un MÊME tour (« Réessayer », compactages répétés) ne
    /// produisent QU'UNE note — les répétitions restent au ledger seulement.
    #[test]
    fn une_note_par_tour_repetitions_au_ledger_seulement() {
        let mut etat = EtatChat::nouveau("w", "W", "", true, SESSION_CLE);
        appliquer(&mut etat, &EngineEvent::TourDemarre { session: SESSION_CLE.into(), tour: 1 });
        appliquer(&mut etat, &event_compactage(1, "resume"));
        appliquer(&mut etat, &event_compactage(1, "resume")); // répétition même tour.
        appliquer(&mut etat, &delta("réponse"));
        let notes = etat.bulles.iter().filter(|b| b.note_resume).count();
        assert_eq!(notes, 1, "une seule note pour le tour");
        // « Réessayer » (même tour) : la note reste unique — les répétitions au ledger seulement.
        appliquer(&mut etat, &EngineEvent::TourDemarre { session: SESSION_CLE.into(), tour: 1 });
        appliquer(&mut etat, &event_compactage(1, "resume"));
        appliquer(&mut etat, &delta("nouvelle réponse"));
        let notes = etat.bulles.iter().filter(|b| b.note_resume).count();
        assert_eq!(notes, 1, "répétitions au ledger seulement — une note par tour");
    }

    /// Suffixe PAR TOUR, jamais résiduel : `TourDemarre` suivant retire `compacte` (un contexte
    /// frais non compacté ne prétend pas l'être — table de recoupement V10).
    #[test]
    fn suffixe_retire_au_tour_suivant() {
        let mut etat = EtatChat::nouveau("w", "W", "", true, SESSION_CLE);
        appliquer(&mut etat, &EngineEvent::TourDemarre { session: SESSION_CLE.into(), tour: 1 });
        appliquer(&mut etat, &event_compactage(1, "resume"));
        assert!(etat.compacte);
        appliquer(&mut etat, &delta("réponse"));
        appliquer(&mut etat, &EngineEvent::TourDemarre { session: SESSION_CLE.into(), tour: 2 });
        assert!(!etat.compacte, "le tour suivant repart d'un contexte non compacté");
    }

    /// INV-2 — aucun événement → AUCUN suffixe ni note résiduelle : une baisse de compteur ne
    /// produit jamais de note ; corrélation par clé de panneau.
    #[test]
    fn inv2_aucun_residuel_sans_evenement() {
        let mut etat = EtatChat::nouveau("w", "W", "", true, SESSION_CLE);
        appliquer(&mut etat, &delta(&"réponse longue".repeat(10)));
        let tok_avant = etat.tokens_affiches;
        appliquer(&mut etat, &delta("x")); // le compteur baisse après correction d'usage.
        appliquer(
            &mut etat,
            &EngineEvent::TourFini { session: SESSION_CLE.into(), tour: 1, usage: Some(bmad_core::Usage { prompt_tokens: 1, completion_tokens: 1, total_tokens: 2 }), tokens_est: 1, ttft_ms: 1, tok_s: None },
        );
        assert!(etat.tokens_affiches.unwrap() < tok_avant.unwrap(), "le compteur a baissé");
        assert!(!etat.compacte, "aucun événement → aucun suffixe");
        assert!(etat.bulles.iter().all(|b| !b.note_resume), "aucune note résiduelle");
        // Corrélation : un `Compactage` d'UNE AUTRE clé ne touche pas le panneau.
        let mut croise = event_compactage(1, "resume");
        if let EngineEvent::Compactage { session, .. } = &mut croise {
            *session = "autre".into();
        }
        appliquer(&mut etat, &croise);
        assert!(!etat.compacte && etat.note_resume_tour.is_none(), "un compactage d'une autre session ne touche pas le panneau");
    }

    /// Relecture : `resume_note` du ledger → `note_resume` de la bulle (signature inchangée) —
    /// la note appartient au fil du tour qui l'a reçue, elle est RELUE jamais devinée.
    #[test]
    fn relecture_porte_la_note_resume() {
        let mut relu = EtatChat::nouveau("w", "W", "", true, SESSION_CLE);
        appliquer_relecture(
            &mut relu,
            &[
                bmad_core::RelectureLigne { role: "user".into(), texte: "salut".into(), note: None, resume_note: false, images: Vec::new() },
                bmad_core::RelectureLigne {
                    role: "assistant".into(),
                    texte: "réponse depuis le résumé".into(),
                    note: None,
                    resume_note: true, images: Vec::new(),
                },
            ],
            std::path::Path::new("."),
            "20261221-211848-10f7",
        );
        assert!(!relu.bulles[0].note_resume);
        assert!(relu.bulles[1].note_resume, "la note est relue du ledger");
        // En relecture la caption est masquée (0 token) : aucun état de suffixe à reconstruire.
        assert_eq!(relu.tokens_affiches, None);
        assert!(!relu.compacte);
    }

    /// Wording FIGÉ de la note de tour (mot pour mot, contrat V10).
    #[test]
    fn wording_note_resume_fige() {
        assert_eq!(
            W_RESUME_NOTE,
            "Historique résumé pour tenir dans le budget — le modèle voit un résumé ; tout reste au ledger."
        );
    }

    // --- Story 3.2 « Nouvelle conversation » : prédicat, wordings du bandeau, routage des clics ---

    /// REQ-04/06 — `fil_non_vide` : brouillon seul = vierge ; une bulle envoyée ou un handle né
    /// = non vide. Le signal « déjà vierge » ne doit jamais se déclencher sur un fil vivant.
    #[test]
    fn fil_non_vide_predicat() {
        let mut etat = EtatChat::nouveau("w", "Winston", "", true, SESSION_CLE);
        assert!(!etat.fil_non_vide(), "vierge à l'ouverture");
        etat.segments = segments_depuis_texte("brouillon");
        assert!(!etat.fil_non_vide(), "un brouillon seul ne rend pas le fil non vide (REQ-06)");
        etat.bulles.push(Bulle { moi: true, texte: "salut".into(), note: None, note_resume: false, images: Vec::new(), images_perdues: 0 });
        assert!(etat.fil_non_vide(), "une bulle envoyée = fil non vide");
        let mut creee = EtatChat::nouveau("w", "W", "", true, SESSION_CLE);
        appliquer(&mut creee, &engine_event_cree());
        assert!(creee.fil_non_vide(), "handle né = fil non vide");
        assert!(!creee.confirmation_effacement && !creee.signal_deja_vierge, "états 3.2 fermés par défaut");
    }

    /// Signal « déjà vierge » transitoire : l'envoi le retire (et retire aussi un bandeau de
    /// confirmation ouvert si l'utilisateur a envoyé pendant la confirmation).
    #[test]
    fn envoyer_efface_signal_vierge_et_confirmation() {
        let mut etat = EtatChat::nouveau("w", "W", "", true, SESSION_CLE);
        etat.signal_deja_vierge = true;
        etat.confirmation_effacement = true;
        let mut gestes = GestesChat::default();
        etat.segments = segments_depuis_texte("salut");
        envoyer_segments(&mut etat, &mut gestes);
        assert!(!etat.signal_deja_vierge, "signal transitoire effacé au prochain envoi");
        assert!(!etat.confirmation_effacement, "envoi pendant la confirmation → bandeau retiré");
        assert_eq!(gestes.envoyer.as_deref(), Some("salut"));
    }

    /// Fil relu du ledger sans bulles mais avec `session_id` : non vide (un ledger existe).
    #[test]
    fn fil_non_vide_session_id_relu() {
        let mut etat = EtatChat::nouveau("w", "W", "", true, SESSION_CLE);
        etat.session_id = Some("20261228-120000-ab12".into());
        assert!(etat.fil_non_vide(), "session_id présent = ledger existant, jamais « déjà vierge »");
    }

    /// REQ-07 — wordings du bandeau verbatim (comp) : nom d'agent porté, suffixe brouillon
    /// conditionnel ; signal vierge et libellés de boutons figés.
    #[test]
    fn wordings_bandeau_effacement() {
        assert_eq!(
            texte_bandeau_effacement("Winston", false),
            "Effacer cette conversation avec Winston ? Le fil est supprimé — les fichiers générés restent sur disque."
        );
        assert_eq!(
            texte_bandeau_effacement("Winston", true),
            "Effacer cette conversation avec Winston ? Le fil est supprimé — les fichiers générés restent sur disque. Ton brouillon en cours sera aussi effacé."
        );
        assert_eq!(W_DEJA_VIERGE, "Conversation déjà vierge — rien à effacer. Le fichier ne naît qu'au premier envoi.");
        assert_eq!(W_NOUVELLE_CONVERSATION, "Nouvelle conversation", "libellé seul : le `+` est dessiné, pas un glyphe");
        assert!(!W_NOUVELLE_CONVERSATION.contains('＋'), "jamais le glyphe pleine chasse U+FF0B (tofu)");
        assert_eq!(W_EFFACER_CONVERSATION, "Effacer la conversation");
        assert_eq!(W_ANNULER, "Annuler");
    }

    /// Géométrie en-tête : le bouton « + Nouvelle conversation » est à droite du ✕-moins-10px,
    /// donc la caption tokens se place à SA gauche (tokens + ✕ restent visibles, REQ-04).
    #[test]
    fn geometrie_bouton_nouvelle_conversation() {
        let ctx = egui::Context::default();
        let rect = egui::Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(720.0, 600.0));
        // Largeur EXACTE : emprise du `+` dessiné + écart + libellé + padding 26 — la source
        // unique partagée par la peinture ; à `p` = 1 puis à `p` = 2 (échelle).
        for (p, hauteur) in [(1.0_f32, 28.0_f32), (2.0, 56.0)] {
            let mut rect_btn = egui::Rect::NOTHING;
            let mut largeur_libelle = 0.0_f32;
            let _ = ctx.run(
                egui::RawInput { screen_rect: Some(rect), events: vec![], ..Default::default() },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        rect_btn = rect_bouton_nouvelle_conversation(ui, rect, 20.0 * p, 62.0 * p, p);
                        largeur_libelle = galley(ui, W_NOUVELLE_CONVERSATION, 11.5, Color32::WHITE).size().x;
                    });
                },
            );
            assert_eq!(rect_btn.height(), hauteur);
            assert!((rect_btn.max.x - (rect.right() - 20.0 * p - 26.0 * p - 10.0 * p)).abs() < 0.01, "bord droit à 10 px du ✕ (p = {p})");
            assert!(
                (rect_btn.width() - (EMPRISE_PLUS * p + ECART_PLUS_TEXTE * p + largeur_libelle + 26.0 * p)).abs() < 0.01,
                "largeur = emprise `+` + écart + libellé + padding (p = {p}) : {} vs {}",
                rect_btn.width(),
                EMPRISE_PLUS * p + ECART_PLUS_TEXTE * p + largeur_libelle + 26.0 * p,
            );
        }
    }

    /// Routage headless : clic bouton en-tête → `nouvelle_conversation` ; avec le bandeau
    /// déployé, clic Effacer → `effacer`, clic Annuler → `annuler_effacement` (aucun envoi).
    #[test]
    fn peindre_chat_routage_nouvelle_conversation() {
        let ctx = egui::Context::default();
        let screen = egui::Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(800.0, 700.0));
        let rect = egui::Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(720.0, 600.0));
        let modele = "modele-test".to_owned();
        let mut etat = EtatChat::nouveau("w", "Winston", "", true, SESSION_CLE);
        let clic = |p: egui::Pos2, pressed: bool| egui::Event::PointerButton {
            pos: p,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::default(),
        };
        let run = |ctx: &egui::Context, etat: &mut EtatChat, events: Vec<egui::Event>, retours: &mut GestesChat| {
            let _ = ctx.run(
                egui::RawInput { screen_rect: Some(screen), events, ..Default::default() },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        *retours = peindre_chat(ui, rect, etat, &modele, true, 1.0, None, None, false);
                    });
                },
            );
        };
        // Rect du bouton calculé avec la MÊME formule que la peinture.
        let rect_btn = {
            let mut r = egui::Rect::NOTHING;
            let _ = ctx.run(
                egui::RawInput { screen_rect: Some(screen), events: vec![], ..Default::default() },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        r = rect_bouton_nouvelle_conversation(ui, rect, 20.0, 62.0, 1.0);
                    });
                },
            );
            r
        };
        let mut ret = GestesChat::default();
        run(&ctx, &mut etat, vec![], &mut ret); // chauffe.
        run(&ctx, &mut etat, vec![clic(rect_btn.center(), true), clic(rect_btn.center(), false)], &mut ret);
        assert!(ret.nouvelle_conversation, "clic bouton en-tête → geste nouvelle_conversation");
        assert!(ret.envoyer.is_none() && !ret.effacer, "le clic nu n'efface rien (INV-5)");
        // Bandeau déployé : les deux boutons remontent leurs gestes distincts.
        etat.confirmation_effacement = true;
        // Rects des boutons du bandeau : mêmes formules que `peindre_bandeau_effacement`
        // (bandeau sous l'en-tête 62 px, sans barre de budget — tokens masqués).
        let (rect_eff, rect_ann) = {
            let mut eff = egui::Rect::NOTHING;
            let mut ann = egui::Rect::NOTHING;
            let _ = ctx.run(
                egui::RawInput { screen_rect: Some(screen), events: vec![], ..Default::default() },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        let (w_eff, w_ann) = largeurs_boutons_bandeau_effacement(ui, 1.0);
                        let haut = hauteur_bandeau_effacement(ui, &etat, rect.width() - 40.0, 1.0);
                        let y = rect.top() + 62.0 + (haut - 30.0) * 0.5;
                        eff = Rect::from_min_size(pos2(rect.right() - 20.0 - 18.0 - w_eff, y), egui::vec2(w_eff, 30.0));
                        ann = Rect::from_min_size(pos2(eff.min.x - 8.0 - w_ann, y), egui::vec2(w_ann, 30.0));
                    });
                },
            );
            (eff, ann)
        };
        run(&ctx, &mut etat, vec![], &mut ret); // chauffe (rects du pass précédent).
        run(&ctx, &mut etat, vec![clic(rect_eff.center(), true), clic(rect_eff.center(), false)], &mut ret);
        assert!(ret.effacer && !ret.annuler_effacement, "clic Effacer → geste effacer");
        run(&ctx, &mut etat, vec![], &mut ret); // chauffe.
        run(&ctx, &mut etat, vec![clic(rect_ann.center(), true), clic(rect_ann.center(), false)], &mut ret);
        assert!(ret.annuler_effacement && !ret.effacer, "clic Annuler → geste annuler_effacement");
    }

    #[test]
    fn segments_insertion_au_curseur_et_budget() {
        let mut segs = segments_depuis_texte("avant ");
        inserer_image(&mut segs, 0, 6, ImageJointe { octets: vec![1], mime: "image/png".into() });
        assert_eq!(nb_images_segments(&segs), 1);
        assert_eq!(texte_des_segments(&segs), "avant ", "découpage au caractère 6 : aucun espace ajouté");
        // Découpage au milieu : l'image se place ENTRE les deux moitiés du texte.
        let mut segs2 = segments_depuis_texte("bonjour");
        let apres = inserer_image(&mut segs2, 0, 3, ImageJointe { octets: vec![2], mime: "image/png".into() });
        assert_eq!(apres, 2, "curseur après l'image insérée");
        assert_eq!(texte_des_segments(&segs2), "bonjour");
        assert!(matches!(segs2[1], Segment::Image(_)) && matches!(segs2[2], Segment::Texte(ref t) if t == "jour"));
        assert!(estimation_segments(&segs) >= bmad_engine::COUT_IMAGE_TOKENS);
        // Backspace en tête du segment APRÈS l'image (curseur (2, 0)) : l'image
        // précédente part, le curseur retombe sur le segment texte précédent.
        let mut curseur = 2; let mut car = 0;
        assert!(retirer_avant_curseur(&mut segs, &mut curseur, &mut car));
        assert_eq!((curseur, car), (1, 0), "curseur sur le segment texte vide après l'image retirée");
        assert_eq!(nb_images_segments(&segs), 0);
        assert!(segments_vides(&segs) == false);
        assert_eq!(mime_depuis_octets(&[0x89, b'P', b'N', b'G']), Some("image/png"));
        assert_eq!(mime_depuis_octets(&[0x1A, 0x45, 0xDF, 0xA3]), Some("video/webm"));
    }
    #[test]
    fn curseur_unifie_frontieres_image_texte() {
        // Scénario Gilles 2026-12-29 : image insérée au milieu d'une phrase, puis
        // suppression de l'image — le début de la phrase doit rester effaçable
        // (aucune zone morte entre segments).
        let mut segs = segments_depuis_texte("Analyse cette image");
        let apres = inserer_image(&mut segs, 0, 19, ImageJointe { octets: vec![1], mime: "image/png".into() });
        assert_eq!(apres, 2);
        let mut curseur = apres; let mut car = 0;
        // Saisie après l'image : va dans le segment APRÈS (jamais avant).
        car = inserer_texte(&mut segs, curseur, car, " suite");
        assert_eq!(texte_des_segments(&segs), "Analyse cette image suite");
        // Suppression de l'image par ✕ : le curseur reste sur le texte d'après.
        supprimer_image_au_segment(&mut segs, 1, &mut curseur, &mut car);
        assert_eq!(nb_images_segments(&segs), 0);
        assert_eq!((curseur, car), (1, 6));
        // Retour arrière jusqu'en tête du segment, puis franchissement :
        // Backspace continue dans le segment précédent (pas de blocage).
        for _ in 0..6 { assert!(retirer_avant_curseur(&mut segs, &mut curseur, &mut car)); }
        assert_eq!((curseur, car), (1, 0));
        assert!(retirer_avant_curseur(&mut segs, &mut curseur, &mut car), "franchit la frontière");
        assert_eq!((curseur, car), (0, 18), "dernier caractère du segment précédent effacé");
        assert_eq!(texte_des_segments(&segs), "Analyse cette imag");
        // Flèches : franchissent aussi les images.
        let mut segs2 = vec![Segment::Texte("ab".into()), Segment::Image(ImageJointe { octets: vec![1], mime: "image/png".into() }), Segment::Texte("cd".into())];
        let mut c2 = 2; let mut k2 = 0;
        deplacer_gauche(&segs2, &mut c2, &mut k2);
        assert_eq!((c2, k2), (0, 2), "flèche gauche passe l'image");
        deplacer_droite(&segs2, &mut c2, &mut k2);
        assert_eq!((c2, k2), (2, 0), "flèche droite repasse l'image");
        // Suppr en fin de segment supprime l'image suivante.
        let mut c3 = 0; let mut k3 = 2;
        assert!(supprimer_apres_curseur(&mut segs2, &mut c3, &mut k3));
        assert_eq!(nb_images_segments(&segs2), 0);
        assert_eq!((c3, k3), (0, 2));
    }
    #[test]
    fn collage_presse_papiers_repli_chemin_fichier() {
        let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../bmad-engine/tests/fixtures/gate-capacite/probe-vision.png");
        let chemin = fixture.to_str().unwrap();
        assert_eq!(image_depuis_texte_presse_papiers(chemin).map(|i| i.mime), Some("image/png".to_owned()), "chemin brut");
        assert_eq!(image_depuis_texte_presse_papiers(&format!("file://{chemin}")).map(|i| i.mime), Some("image/png".to_owned()), "URI file://");
        assert!(image_depuis_texte_presse_papiers("du texte quelconque").is_none(), "texte pur : pas d'image");
        assert!(image_depuis_texte_presse_papiers("/chemin/inexistant.png").is_none(), "fichier absent");
    }
    #[test]
    fn presse_papiers_pixels_aller_retour_arboard() {
        // Preuve à la racine du collage image : arboard (Wayland data-control)
        // doit pouvoir déposer puis relire une image dans CET environnement.
        let mut cb = arboard::Clipboard::new().expect("presse-papiers arboard accessible");
        cb.set_image(arboard::ImageData { width: 2, height: 2, bytes: std::borrow::Cow::Owned(vec![255u8, 0, 0, 255].repeat(4)) }).expect("dépôt d'image");
        let img = lire_image_presse_papiers().expect("relecture d'image du presse-papiers");
        assert_eq!(img.mime, "image/png");
        assert_eq!(mime_depuis_octets(&img.octets), Some("image/png"));
    }
    #[test]
    fn relecture_charge_images_disque_et_compte_absentes() {
        let racine = std::env::temp_dir().join(format!("bmad-rel-{}", std::process::id()));
        let d = racine.join("_bmad-output/chat/s1"); std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("present.png"), vec![1, 2, 3]).unwrap();
        let mut etat = EtatChat::nouveau("w", "W", "", true, SESSION_CLE);
        appliquer_relecture(&mut etat, &[bmad_core::RelectureLigne { role: "user".into(), texte: "x".into(), note: None, resume_note: false, images: vec!["present.png".into(), "absent.png".into()] }], &racine, "s1");
        assert_eq!(etat.bulles[0].images.len(), 1);
        assert_eq!(etat.bulles[0].images_perdues, 1);
        let _ = std::fs::remove_dir_all(&racine);
    }
    #[test]
    fn parts_des_segments_ordre_intercale() {
        let segs = vec![Segment::Texte("A".into()), Segment::Image(ImageJointe { octets: vec![1], mime: "image/png".into() }), Segment::Texte("B".into()), Segment::Image(ImageJointe { octets: vec![2], mime: "image/jpeg".into() })];
        let parts = parts_des_segments(&segs);
        assert_eq!(parts.len(), 4);
        assert!(matches!(&parts[0], bmad_engine::PartEnvoyee::Texte(t) if t == "A"));
        assert!(matches!(&parts[1], bmad_engine::PartEnvoyee::Image(i) if i.mime == "image/png"));
        assert!(matches!(&parts[2], bmad_engine::PartEnvoyee::Texte(t) if t == "B"));
        assert!(matches!(&parts[3], bmad_engine::PartEnvoyee::Image(i) if i.mime == "image/jpeg"));
    }
    /// Banc de latence du cadre (diagnostic Gilles 2026-12-29) : temps moyen
    /// d'un cadre peindre_chat avec une pastille image vs sans. Ignoré par
    /// défaut (mesure, pas une assertion de seuil) : `cargo test -- --ignored
    /// bench_cadre_composer --nocapture`.
    #[test]
    #[ignore]
    fn bench_cadre_composer() {
        let octets = std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../bmad-engine/tests/fixtures/gate-capacite/probe-vision.png")).unwrap();
        let mesure = |avec_image: bool| {
            let ctx = egui::Context::default();
            let screen = egui::Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(800.0, 700.0));
            let rect = egui::Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(720.0, 600.0));
            let mut etat = EtatChat::nouveau("w", "Winston", "", true, SESSION_CLE);
            etat.segments = vec![Segment::Texte("Analyse cette image".into())];
            if avec_image { etat.segments.push(Segment::Image(ImageJointe { octets: octets.clone(), mime: "image/png".into() })); etat.segments.push(Segment::Texte(String::new())); }
            let run = |ctx: &egui::Context, etat: &mut EtatChat| {
                let _ = ctx.run(egui::RawInput { screen_rect: Some(screen), events: vec![], ..Default::default() }, |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| { let _ = peindre_chat(ui, rect, etat, "modele-test", true, 1.0, None, None, false); });
                });
            };
            for _ in 0..20 { run(&ctx, &mut etat); }
            let t0 = std::time::Instant::now();
            for _ in 0..100 { run(&ctx, &mut etat); }
            t0.elapsed().as_secs_f64() * 10.0 // ms par cadre (100 cadres)
        };
        println!("cadre SANS image : {:.3} ms/cadre", mesure(false));
        println!("cadre AVEC pastille : {:.3} ms/cadre", mesure(true));
    }
    #[test]
    fn budget_refuse_sans_geste_et_conserve_segments() {
        let mut etat = EtatChat::nouveau("w", "W", "", true, SESSION_CLE);
        etat.segments = vec![Segment::Image(ImageJointe { octets: vec![1], mime: "image/png".into() })];
        // budget 100 < 1024 (image) : la garde pure du refus
        assert!(estimation_segments(&etat.segments) > 100);
        let gestes = GestesChat::default();
        if estimation_segments(&etat.segments) > 100 { etat.ligne_mutee = Some(W_BUDGET_IMAGES.to_owned()); }
        assert!(gestes.envoyer.is_none() && gestes.envoyer_parts.is_empty());
        assert_eq!(etat.ligne_mutee.as_deref(), Some(W_BUDGET_IMAGES));
        assert_eq!(nb_images_segments(&etat.segments), 1, "flux conservé");
    }
}
