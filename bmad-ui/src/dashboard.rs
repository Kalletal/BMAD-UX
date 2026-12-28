//! E14-REQ-01/02 (epic accueil-dashboard, story S1) — le dashboard d'accueil au comp
//! `dash.png` : vue de base peinte sur DONNÉES RÉELLES (arbres tickets vN, roster disque,
//! sessions vivantes moteur) — salutation horodatée, compteurs recomptés, ribbon des 6 phases
//! à phase active honnête, hero « Prochaine action », carte sprint, table ronde à dots vivants,
//! dock épics. Aucun chrome de démo (le chip face-pop et son overlay sont retirés — le face-pop
//! redevient l'idiome d'ouverture des fenêtres réelles, story S2 de l'épic).
//!
//! Discipline du module : la sémantique vit dans des fonctions PURES testables (salutation,
//! phase active, prochaine story, stats sprint, état d'épic, slots de table ronde) ; `peindre`
//! ne fait qu'échantillonner ces helpers et porter les gestes. INV-2 : jamais de faux vert —
//! un dot « En cours » ⇔ session vivante à preuve moteur ; compteurs recomptés, jamais en dur.
//! INV-3 : disque = base de données — tout vient des snapshots vN (arbres) et d'un rescan
//! roster + ledger à chaque snapshot / fin de tour / boot.
//!
//! Tout est peint par `ui.interact` + painter (aucun `allocate_*`) : la zone du CentralPanel est
//! positionnée en absolu d'après le comp — aucune allocation de layout ne doit dériver le dessin.

use std::path::Path;
use std::sync::OnceLock;
use std::time::Instant;

use bmad_core::TicketState;
use egui::{pos2, vec2, Color32, CornerRadius, Id, Rect, Sense, Stroke};

use crate::rail::{couleur_dot_session, LigneSession, SessionVivante, StatutSession};
use crate::tickets_view::ArbresDisque;

/// Capacité contractuelle de la table ronde (DESIGN.md : au-delà, la table se replie en rangées
/// — hors périmètre v2 ; le dock/la pill reflètent ce plafond).
pub const MAX_SEATS: usize = 12;

/// motion.slide v1 — glisse du dock épics (.3s cubic-bezier(.4,0,.2,1)) : DESIGN.md ligne 53
/// (`slide: '{ duration: .3s, curve: cubic-bezier(.4,0,.2,1) }'` — « sidebar, epics dock,
/// table shift ») et mockup `dashboard-native.html` ligne 117 (`.epicpanel` :
/// `transition:transform .3s cubic-bezier(.4,0,.2,1)`). Décision Gilles 2026-12-28 :
/// le panel DOIT glisser au survol (« il ne glisse pas du tout »).
const DOCK_SLIDE_S: f32 = 0.3;

/// Décalage horizontal du dock pour la progression de glisse `e` (unité languette+panel
/// attenante, correction Gilles 2026-12-28 sur `captures/dock.png`) : `e=0` caché = décalé à
/// droite de sa largeur propre (panel hors écran, languette seule au bord) ; `e=1` repos = 0.
/// Pur, pinné par test.
pub fn dock_slide_offset(w_panel: f32, p: f32, e: f32) -> f32 {
    (1.0 - e) * w_panel * p
}

/// Shimmer du fill sprint (décision D1 du plan « dégradés conformes mockup ») — mécanique reprise
/// du comp `@keyframes shimmer` : `0% {translateX(-100%)} 60%,100% {translateX(100%)}` sur un cycle
/// de 2,4 s. Position normalisée de la bande : −1 (début du balayage, bande pleine à gauche du
/// fill) → +1 (fin du balayage, bande pleine à droite), LINÉAIRE sur les 60 % premiers du cycle
/// puis MAINTIEN à +1 (clip au track). Pure, pinnée par test aux bornes CSS (GRAD-7).
pub fn shimmer_offset(u_cycle: f32) -> f32 {
    let u = u_cycle.rem_euclid(1.0);
    if u >= 0.6 {
        1.0
    } else {
        -1.0 + 2.0 * (u / 0.6)
    }
}

/// Cycle du shimmer du comp (`animation:shimmer 2.4s infinite`), en secondes.
pub const SHIMMER_CYCLE_S: f32 = 2.4;

/// Phase normalisée du shimmer à l'instant `t_s` (secondes) : `t / SHIMMER_CYCLE_S`. Pure —
/// pinnée par test (review #3 : la division par le cycle sinon non observée, une régression de
/// tempo laisserait la suite verte).
pub fn phase_shimmer(t_s: f32) -> f32 {
    t_s / SHIMMER_CYCLE_S
}

/// Position X (px) du rect de la bande blanche à l'instant `t_s` : `fill_left + fill_w × offset(u)`.
/// La portée du balayage est la LARGEUR DU FILL (comp : la bande fait la largeur du fill et la
/// balaie de −100 % à +100 %), PAS celle du track. Pure — pinnée par test (review #3).
pub fn x_bande_shimmer(fill_left: f32, fill_w: f32, t_s: f32) -> f32 {
    fill_left + fill_w * shimmer_offset(phase_shimmer(t_s))
}

/// Les 6 phases de la méthode (comp `.ribbon`) — statiques au comp, la phase ACTIVE est dérivée
/// de l'arbre (règle honnête du plan, INV-3).
pub const PHASES: [&str; 6] = ["Cadrage", "Planification", "Solution", "Implémentation", "QA", "Rétro"];

/// Dot d'une phase « à venir » — `.pdot{background:#333a47}` du comp (gris data, pas un token UI).
const PDOT_TODO: Color32 = Color32::from_rgb(0x33, 0x3a, 0x47);
/// Connecteur du ribbon (`.pconn{background:#2b3140}` du comp).
const PCONN: Color32 = Color32::from_rgb(0x2b, 0x31, 0x40);
/// Texte des boutons primary — `.btn-primary{color:#F4FAFF}` du comp.
const BTN_PRIMARY_TEXT: Color32 = Color32::from_rgb(0xf4, 0xfa, 0xff);

// --- Helpers purs -----------------------------------------------------------------------------

/// Salutation selon l'heure locale du frame : 6–18 h = « Bonjour », sinon « Bonsoir »
/// (contrat E14-REQ-01). Pure — les tests pincent les bornes.
pub fn salutation(heure: u32) -> &'static str {
    if (6..=17).contains(&heure) {
        "Bonjour"
    } else {
        "Bonsoir"
    }
}

/// Majuscule initiale, suite verbatim (« gilles » → « Gilles ») : la voix du comp
/// (`dashboard-native.html:297` « Bonsoir, Gilles ») garde sa casse quelle que soit la source
/// du nom. Pure.
pub fn majuscule_initiale(nom: &str) -> String {
    let mut chars = nom.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

/// Titre de la salutation (contrat E14-REQ-01, décision Gilles 2026-12-28) : « {salutation},
/// {Nom} » avec le nom de session en majuscule initiale ; `None`, vide ou blanc → salutation
/// seule (état honnête — jamais de nom inventé, idiome « jamais de faux »). Pure.
pub fn titre_salutation(salutation: &str, nom: Option<&str>) -> String {
    match nom.filter(|n| !n.trim().is_empty()) {
        Some(n) => format!("{salutation}, {}", majuscule_initiale(n)),
        None => salutation.to_string(),
    }
}

/// Nom de l'utilisateur de la session OS — résolu UNE FOIS puis mis en cache (le dashboard se
/// peint à chaque frame ; `getpwuid` peut interroger NSS). Chaîne de résolution (décision Gilles
/// 2026-12-28 : « récupéré du nom d'utilisateur connecté à la session Ubuntu » — remplace la
/// constante mono-utilisateur tracée au plan S1) : `getpwuid(uid réel du processus)` (nom
/// /etc/passwd de l'utilisateur qui a lancé l'app) → `$USER` → `$LOGNAME`. `None` = aucune
/// source ne répond → la salutation se fait sans nom (état honnête).
fn nom_utilisateur_session() -> Option<String> {
    static NOM: OnceLock<Option<String>> = OnceLock::new();
    NOM.get_or_init(resoudre_nom_session).clone()
}

fn resoudre_nom_session() -> Option<String> {
    // 1. Nom passwd de l'uid réel du processus = l'utilisateur de la session qui a lancé l'app.
    // SAFETY : appels FFI standards ; `getpwuid` renvoie NULL si l'uid est inconnu (géré ci-dessous).
    // CONTRAINTE : `getpwuid` renvoie un pointeur vers un stockage statique, non thread-safe face
    // à d'autres appels `getpw*` — sûr ICI seulement car `OnceLock` garantit un appel unique.
    let uid = unsafe { libc::getuid() };
    let pw = unsafe { libc::getpwuid(uid) };
    if !pw.is_null() {
        // SAFETY : POSIX ne garantit PAS les champs de `struct passwd` non NULL (entrée malformée) ;
        // le test explicite ci-dessous dégrade honnêtement vers les variables d'environnement.
        let brut = unsafe { (*pw).pw_name };
        if !brut.is_null() {
            let nom = unsafe { std::ffi::CStr::from_ptr(brut) }.to_string_lossy();
            if !nom.is_empty() {
                return Some(nom.into_owned());
            }
        }
    }
    // 2. Repli : variables d'environnement de session (peuvent manquer hors login complet).
    for var in ["USER", "LOGNAME"] {
        if let Ok(v) = std::env::var(var) {
            if !v.is_empty() {
                return Some(v);
            }
        }
    }
    None
}

/// Heure locale (0–23) maintenant — `libc::localtime_r`, même source que `heure_locale` de la
/// barre de statut (cockpit français : jamais d'UTC affiché tel quel).
fn heure_locale_now() -> u32 {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    // SAFETY : `secs` est un nombre de secondes valide, `tm` tampon zeroed initialisé par le contrat C.
    if unsafe { libc::localtime_r(&(secs as libc::time_t), &mut tm) }.is_null() {
        return 12; // neutralité honnête : pas d'heure lisible → salutation neutre de midi.
    }
    tm.tm_hour as u32
}

/// Phase active du ribbon (indices [`PHASES`]) — règle honnête dérivée de l'arbre (Design Notes
/// du plan) : aucune story ⇒ AUCUNE phase active (None, tout FAINT — jamais un placeholder
/// prétendant un état) ; toute story mais aucune done ⇒ « Solution » ; TOUTES les stories de
/// l'arbre done (comptage de stories, pas de clôture d'épics) ⇒ « Rétro » ; sinon ⇒
/// « Implémentation ». Pure.
pub fn phase_active(nb_stories: usize, nb_done: usize) -> Option<usize> {
    if nb_stories == 0 {
        return None;
    }
    if nb_done == 0 {
        return Some(2); // Solution — le comp montre ce placeholder ; la règle live gagne (INV-3).
    }
    if nb_done >= nb_stories {
        return Some(5); // Rétro — toutes les stories de l'arbre sont done.
    }
    Some(3) // Implémentation.
}

/// La prochaine story de l'arbre : première entrée (ordre programme → initiative → épic →
/// entrée) ni `Done` ni `Dropped` — AUCUN filtre de « ready »/raffinage n'est appliqué, la
/// règle se compte sur les états seuls (Backlog inclus). `None` = arbre vide, tout finished
/// ou parcours en erreur — le hero passe alors en état honnête « — » sans bouton actif
/// (matrice EMPTY_TREE).
pub struct HeroStory {
    pub init_id: u32,
    pub epic_id: u32,
    /// Ref du tree (ex. « 4.1 » = épic.entrée) — la commande réelle de reprise `bmad-build-auto <ref>`.
    pub ref_str: String,
    pub titre: String,
    pub titre_epic: String,
    /// Chemin absolu du plan `*-plan.md` joined (INV-3) — pour « Voir la story » ; `None` sans plan.
    pub plan_chemin: Option<std::path::PathBuf>,
}

/// Commande réelle de reprise d'une story dans ce dépôt (skill bmad-build-auto) : le format
/// `bmad-build-auto <ref>` est épinglé par test — hero « Copier la commande » (E14-REQ-02).
pub fn commande_reprise(ref_str: &str) -> String {
    format!("bmad-build-auto {ref_str}")
}

pub fn prochaine_story(arbres: &ArbresDisque) -> Option<HeroStory> {
    let ArbresDisque::Ok(programmes) = arbres else {
        return None; // erreur de parcours : pas de hero inventé — l'état honnête « — » s'affiche.
    };
    for p in programmes {
        for init in &p.arbre.initiatives {
            for epic in &init.epics {
                for entry in &epic.entries {
                    if matches!(entry.state, TicketState::Done | TicketState::Dropped) {
                        continue;
                    }
                    return Some(HeroStory {
                        init_id: init.id,
                        epic_id: epic.id,
                        ref_str: format!("{}.{}", epic.id, entry.id),
                        titre: entry.title.clone(),
                        titre_epic: epic.title.clone(),
                        plan_chemin: entry.plan_chemin.clone(),
                    });
                }
            }
        }
    }
    None
}

/// Stats d'un épic (carte sprint) — tout recompté du disque, jamais en dur (INV-2/INV-3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StatsSprint {
    pub done: usize,
    pub total: usize,
    pub en_cours: usize,
    pub en_revue: usize,
    pub a_faire: usize,
    /// 0..=100 — 0 si total = 0 (division protégée).
    pub pct: u32,
}

pub fn stats_epic(entries: &[bmad_core::TicketEntry]) -> StatsSprint {
    let total = entries.len();
    let done = entries.iter().filter(|e| e.state == TicketState::Done).count();
    let en_cours = entries.iter().filter(|e| e.state == TicketState::InProgress).count();
    let en_revue = entries.iter().filter(|e| e.state == TicketState::Review).count();
    let a_faire = entries.iter().filter(|e| e.state == TicketState::Backlog).count();
    let pct = if total == 0 { 0 } else { ((done as f32 / total as f32) * 100.0).round() as u32 };
    StatsSprint { done, total, en_cours, en_revue, a_faire, pct }
}

/// État dérivé d'un épic pour la chip du dock (vocabulaire board EXACT de
/// [`crate::tickets_view::libelle_etat`]) : entrée vide ⇒ Backlog ; toute entrée Backlog ⇒
/// Backlog ; sinon InProgress ; sinon Review ; sinon Dropped si toutes Dropped ; sinon Done.
/// Pure — la surface ne devine jamais un état.
pub fn etat_epic(entries: &[bmad_core::TicketEntry]) -> TicketState {
    if entries.is_empty() {
        return TicketState::Backlog;
    }
    let any = |s: TicketState| entries.iter().any(|e| e.state == s);
    if any(TicketState::Backlog) {
        TicketState::Backlog
    } else if any(TicketState::InProgress) {
        TicketState::InProgress
    } else if any(TicketState::Review) {
        TicketState::Review
    } else if entries.iter().all(|e| e.state == TicketState::Done) {
        TicketState::Done
    } else {
        TicketState::Dropped
    }
}

/// Carte agent de la table ronde — avatar = initiale + `hue_avatar(code)` (couleur-data FNV-1a) ;
/// dot = [`crate::rail::statut_session`] sur les lignes rescannées ; sans ledger ⇒ « Dispo »
/// (FAINT — jamais d'accent sans preuve, INV-2). Le `titre` est le rôle du roster : JAMAIS un
/// texte de tâche inventé (contrat du plan).
pub struct CarteAgent {
    pub nom: String,
    pub initiale: char,
    pub couleur: Color32,
    pub titre: String,
    /// ⇔ dot « En cours » (preuve moteur : ligne vivante à preuve dans `vivantes`).
    pub vivante: bool,
}

/// Les membres ASSIS, dans l'ordre des sièges — résolution PURE des sièges (codes du roster)
/// contre le roster DISC courant : un siège dont le membre a quitté le disque est ÉCARTÉ au
/// rescan (matrice SEED_BOOT), jamais inventé. Source UNIQUE de la peinture ET du routage
/// `agent_clic` (même ordre, rien de deviné).
pub fn membres_assis(sieges: &[String], roster: &[bmad_core::Membre]) -> Vec<bmad_core::Membre> {
    sieges
        .iter()
        .filter_map(|code| roster.iter().find(|m| &m.code == code).cloned())
        .collect()
}

/// Semis des sièges au boot/reset du projet (matrice SEED_BOOT, raffinée décision Gilles
/// 2026-12-28) : seuls les membres de modules INSTALLÉS (`bmod.toml` à côté du `roster.toml`)
/// sèment la table — `take(MAX_SEATS)` sur ce sous-ensemble. Les membres de modules sans
/// record (cast custom, roster jeté) attendent dans le POOL d'invitation : la table démarre
/// avec le cast installé (ici 9), les 3 custom rejoignent la table par l'invitation — forme
/// du comp (9 assis + 3 candidats). Un module installé EN COURS DE run ne sème pas non plus :
/// l'invitation reste le chemin d'entrée (Design Notes, conséquence assumée de l'option A). Pure.
pub fn semis_sieges(roster: &[bmad_core::Membre]) -> Vec<String> {
    roster
        .iter()
        .filter(|m| m.module_installe)
        .take(MAX_SEATS)
        .map(|m| m.code.clone())
        .collect()
}

/// Pool du popover d'invitation (option A, Gilles 2026-12-28) : les membres du roster NON ASSIS,
/// dans l'ordre du roster. JAMAIS de candidats inventés (guests hors roster, skills hors roster).
/// Tous assis ⇒ liste vide ⇒ le popover ouvre son état vide honnête ([`W_POPOVER_VIDE`]). Pure.
pub fn codes_candidats(roster: &[bmad_core::Membre], sieges: &[String]) -> Vec<String> {
    roster
        .iter()
        .filter(|m| !sieges.iter().any(|s| s == &m.code))
        .map(|m| m.code.clone())
        .collect()
}

/// Asseoir un candidat (matrice SEAT_AGENT) : le code JOINT au siège si — et seulement si — il
/// est AU ROSTER (jamais de siège fantôme), pas déjà assis, et que la table RÉSOLUE n'est pas
/// pleine (garde MAX_SEATS sur `membres_assis` — un siège d'un membre parti au rescan libère sa
/// place ; la pill affiche le compte résolu : la garde et l'affichage ne divergent jamais).
/// Retour : le siège a-t-il été ajouté ? L'ellipse et les compteurs suivent d'eux-mêmes
/// (`cartes_table` recompte, `n` alimente `ellipse_rayons`) — pas de tween seat-in en S1
/// (Design Notes). Pure.
pub fn asseoir(sieges: &mut Vec<String>, roster: &[bmad_core::Membre], code: &str) -> bool {
    if membres_assis(sieges, roster).len() >= MAX_SEATS {
        return false; // table pleine (compte RÉSOLU) : le geste ne passe pas (pill FAINT sans hit, matrice).
    }
    if !roster.iter().any(|m| &m.code == code) {
        return false; // candidat inventé : jamais assis.
    }
    if sieges.iter().any(|s| s == code) {
        return false; // déjà assis : un siège par membre.
    }
    sieges.push(code.to_owned());
    true
}

/// Microcopy INTERIMAIRE de l'état vide du popover (Design Notes option A, final à Sally) :
/// aujourd'hui le roster est tout entier assis (9/9) — l'honnêteté avant le vide muet.
pub const W_POPOVER_VIDE: &str =
    "Aucun candidat au siège pour l'instant — les agents du disque sont déjà à la table.";

/// Microcopy INTERIMAIRE de l'état « disque vide » (roster SANS membre : projet vide, table
/// 0/12) — [`W_POPOVER_VIDE`] y serait FAUX (rien n'est « déjà à la table »). On DÉCRIT l'état
/// du disque, aucune guidance inventée. Interim final à Sally — même statut que
/// [`W_POPOVER_VIDE`] (Design Notes).
pub const W_POPOVER_ROSTER_VIDE: &str = "Aucun agent trouvé sur le disque pour l'instant.";

/// Capacité du corps du popover d'invitation : nombre de lignes candidats qui TIENNENT dans
/// `h_dispo` (hauteur de ligne `h_row`) — plancher, jamais d'arrondi vers le haut. Précédent du
/// panneau retiré : « au-delà du corps : on s'arrête honnêtement — scroll en P4 ». Les lignes au-
/// delà ne se peignent PAS ni ne se cliquent (pas de zone cliquable invisible). Pure.
fn capacite_lignes(h_dispo: f32, h_row: f32) -> usize {
    if h_row <= 0.0 {
        return 0;
    }
    (h_dispo / h_row).max(0.0) as usize
}

pub fn cartes_table(
    sieges: &[String],
    roster: &[bmad_core::Membre],
    lignes: &[LigneSession],
    vivantes: &[SessionVivante],
) -> Vec<CarteAgent> {
    membres_assis(sieges, roster)
        .iter()
        .take(MAX_SEATS) // garantie capacité E14 : la peinture ne dépasse JAMAIS 12 tuiles,
        // même avec des sièges bruts au-delà du cap (churn rescan).
        .map(|m| {
            let vivante = lignes.iter().any(|l| {
                l.resume.agent == m.code && crate::rail::statut_session(l, vivantes) == StatutSession::Vivante
            });
            CarteAgent {
                nom: m.name.clone(),
                initiale: m.name.chars().next().unwrap_or('?'),
                couleur: crate::chat::couleur_avatar(bmad_core::hue_avatar(&m.code)),
                titre: m.title.clone(),
                vivante,
            }
        })
        .collect()
}

/// Compteurs « N agents en cours » — agents DISTINCTS dont une ligne de ledger est vivante à
/// preuve moteur (miroir des dots de la table ; recompté, jamais en dur). Pure.
pub fn agents_en_cours(lignes: &[LigneSession], vivantes: &[SessionVivante]) -> usize {
    let mut codes: Vec<&str> = Vec::new();
    for l in lignes {
        if crate::rail::statut_session(l, vivantes) == StatutSession::Vivante
            && !codes.contains(&l.resume.agent.as_str())
        {
            codes.push(l.resume.agent.as_str());
        }
    }
    codes.len()
}

/// Carte épics du dock — épics NON done de l'initiative qui porte la prochaine action (hero).
/// Sans hero : liste vide honnête (le dock affiche alors son état vide). Pure.
pub struct CarteEpicDock {
    pub init_id: u32,
    pub epic_id: u32,
    pub titre: String,
    /// Texte du `tickets.toml` — jamais inventé.
    pub description: String,
    pub etat: TicketState,
    pub finis: usize,
    pub total: usize,
}

pub fn epics_dock(arbres: &ArbresDisque, hero: Option<&HeroStory>) -> Vec<CarteEpicDock> {
    let Some(hero) = hero else {
        return Vec::new();
    };
    let ArbresDisque::Ok(programmes) = arbres else {
        return Vec::new();
    };
    let Some(init) = programmes
        .iter()
        .flat_map(|p| p.arbre.initiatives.iter())
        .find(|i| i.id == hero.init_id)
    else {
        return Vec::new();
    };
    init.epics
        .iter()
        .map(|e| CarteEpicDock {
            init_id: init.id,
            epic_id: e.id,
            titre: e.title.clone(),
            description: e.description.clone(),
            etat: etat_epic(&e.entries),
            finis: e.entries.iter().filter(|x| x.state == TicketState::Done).count(),
            total: e.entries.len(),
        })
        .filter(|c| c.etat != TicketState::Done) // N = épics NON done (contrat E14-REQ-01).
        .collect()
}

/// Ligne d'état du hub (comp `.hub .d`) : « N travaillent · M à la table » + « — complète » au
/// plafond. Pure. La puce « ● » du comp est PEINTE AU VECTOR (cercle) : U+25CF est un tofu de la
/// police embarquée (carré signalé Gilles 2026-12-27) — le wording survit sans glyphe.
pub fn hub_stat(travaille: usize, a_table: usize) -> String {
    let complete = if a_table >= MAX_SEATS { " — complète" } else { "" };
    format!("{travaille} travaillent · {a_table} à la table{complete}")
}

/// Rayons de l'ellipse des sièges, en % du stage — formule du comp `ellipse(n)` (l'ellipse
/// grandit d'elle-même à chaque siège, bornes DESIGN.md). Pure.
pub fn ellipse_rayons(n: usize) -> (f32, f32) {
    let n = n as f32;
    (
        (26.5 + n * 0.88).min(44.0),
        (23.5 + n * 1.02).min(41.0),
    )
}

/// Angle (radians) du siège i — départ en haut (−π/2), pas régulier (comp `layout()`). Pure.
pub fn angle_siege(i: usize, n: usize) -> f32 {
    -std::f32::consts::FRAC_PI_2 + i as f32 * (2.0 * std::f32::consts::PI / n.max(1) as f32)
}

// --- État du dashboard ---------------------------------------------------------------------------

/// État porté par l'app (rescan à chaque snapshot vN + boot + fin de tour moteur) : roster
/// disque et lignes de ledger relues — les MÊMES sources que les dots, recomptées (INV-3).
#[derive(Default)]
pub struct EtatDashboard {
    pub roster: Vec<bmad_core::Membre>,
    pub lignes: Vec<LigneSession>,
    /// Les sièges de la table ronde (codes du roster, ordre d'arrivée) — état de session SEUL
    /// (story « Rail nu, invitation chez soi », Design Notes) : semés au boot/reset
    /// ([`semer_sieges`]), mis à jour par l'invitation ; le rescan ne touche JAMAIS les sièges
    /// (il met à jour les données — roster/lignes — ; un siège absent du roster est écarté au
    /// rendu par [`membres_assis`]). Pas de persistance entre lancements.
    pub sieges: Vec<String>,
    /// Popover d'invitation ouvert ? (toggle pill ; fermeture aussi au clic hors popover —
    /// [`peindre_table`]).
    pub invopop_ouvert: bool,
    /// Survol du dock épics (languette OU panneau) — le panneau reste ouvert tant que la
    /// souris y vit, état vide compris (contrat v1 : sortie de souris → refermeture ; backlog 15).
    pub dock_survol: bool,
    /// Panneau épics épinglé ouvert — état `.open` du mockup Sally `dashboard-native.html`
    /// (`.dockwrap.open .epicpanel`) : ouvert sans survol tant que l'épingle tient ;
    /// le clic sur la languette bascule l'épingle (backlog 15, REQ-01).
    pub dock_epingle: bool,
    /// Progression du glisse du panel épics : 0 = caché (décalé hors écran à droite, position
    /// cachée du mockup), 1 = repos. motion.slide v1 (.3s cubic-bezier(.4,0,.2,1)).
    pub dock_e: f32,
    /// Cible du glisse (0/1) — un changement de cible lance une animation depuis la progression
    /// courante (inversion douce à la CSS, comme le comp).
    pub dock_target: f32,
    /// Animation de glisse en cours : (instant de départ, e0, e1) ; `None` = au repos.
    pub dock_anim: Option<(Instant, f32, f32)>,
    /// Dernier copie « Copier la commande » : `(commande, instant)` — pied de confirmation
    /// affiché ~1,5 s puis retiré (même idiome que la palette).
    pub copie: Option<(String, Instant)>,
}

impl EtatDashboard {
    /// Rescan COMPLET du disque : roster `.agents/skills` + ledger `_bmad-output/chat`
    /// (INV-3 — lecture directe à chaque prise, jamais de store). Dossier absent = état vide
    /// honnête, jamais de panic. Les sièges ne sont JAMAIS retouchés ici (Design Notes).
    pub fn rescanner(&mut self, racine: &Path) {
        self.roster = bmad_core::scanner_roster(&racine.join(".agents").join("skills")).membres;
        self.lignes = crate::rail::rescanner_ledgers(racine, &self.roster);
    }

    /// Semis des sièges (matrice SEED_BOOT) : appelé UNIQUEMENT au boot et au reset de projet —
    /// le roster courant sème la table (`take(MAX_SEATS)`), apparence de démarrage inchangée.
    pub fn semer_sieges(&mut self) {
        self.sieges = semis_sieges(&self.roster);
    }
}

/// Gestes du dashboard remontés au shell (dispatch main.rs) — chaque geste se replie sur une
/// surface RÉELLE existante (contrat E14-REQ-02).
#[derive(Debug, Default)]
pub struct GestesDashboard {
    /// Clic sur la barre de recherche → palette Ctrl+K (`nav.ouvrir_palette`).
    pub recherche: bool,
    /// Clic « Ouvrir le kanban » → couche Sprint (`Couche::Attente(SPRINT)`).
    pub kanban: bool,
    /// Clic pill « Inviter un agent · N/12 » → toggle du popover de roster au-dessus de la
    /// table (REQ-03 ; le shell bascule `etat.invopop_ouvert`). Table complète : pill FAINT
    /// sans hit — le geste ne part jamais.
    pub inviter: bool,
    /// Clic sur un candidat du popover (REQ-03, SEAT_AGENT) : le CODE du membre à asseoir —
    /// résolu depuis le roster peint (jamais deviné) ; le shell s'assied + ferme le popover.
    pub inviter_agent: Option<String>,
    /// Clic sur une carte agent de la table ronde → SA fenêtre de discussion (panneau chat de
    /// l'agent — surface RÉELLE E14-REQ-02). Index du siège TEL QUE PEINT (même ordre que
    /// [`cartes_table`] : la i-ème carte est le i-ème membre du roster). Contrats : comp
    /// `.tile` cliquable (`dashboard-native.html` — `cursor:pointer` + onclick) + demande
    /// Gilles 2026-12-28 (« clic sur un agent → sa fenêtre de discussion »).
    pub agent_clic: Option<usize>,
    /// Clic « Continuer » du hero → couche Sprint au niveau de LA story (init, épic).
    pub hero_continuer: Option<(u32, u32)>,
    /// Clic « Copier la commande » du hero → presse-papier `bmad-build-auto <ref>`.
    pub hero_copier: Option<String>,
    /// Clic « Voir la story » du hero → preview du plan réel (chemin absolu + chemin affiché).
    pub hero_voir: Option<(std::path::PathBuf, String)>,
    /// Clic carte épics du dock → couche Sprint au niveau de l'épic (init, épic).
    pub dock_carte: Option<(u32, u32)>,
}

// --- Primitives de peinture (idiome maison : tout est dessiné à la main depuis les tokens) -----

fn galley(ui: &egui::Ui, texte: &str, taille: f32, couleur: Color32) -> std::sync::Arc<egui::Galley> {
    ui.ctx()
        .fonts(|f| f.layout_no_wrap(texte.to_owned(), egui::FontId::new(taille, egui::FontFamily::Proportional), couleur))
}

/// Double tracé du même galley — graisse 800 simulée (idiome rail : egui n'a pas de graisse par
/// FontId, finding F2 slice 5 consigné).
fn galley_gras(ui: &egui::Ui, pos: egui::Pos2, texte: &str, taille: f32, couleur: Color32) {
    let g = galley(ui, texte, taille, couleur);
    ui.painter().galley(pos, g.clone(), couleur);
    ui.painter().galley(pos + vec2(0.5, 0.0), g, couleur);
}

/// Bouton primary (comp `.btn-primary`) posé en ABSOLU à `pos` (coin haut-gauche) : fond accent
/// (dégradé deep→glow aplati au milieu de la famille — approximation documentée comme le halo du
/// mark), rayon 9, triangle play, état pressé contractuel ([`crate::pressed_scale`]).
/// `actif = false` ⇒ FAINT sans hit (matrice : ref/plan absent). Renvoie (rect, cliqué).
fn bouton_primary(ui: &egui::Ui, id: Id, pos: egui::Pos2, texte: &str, actif: bool) -> (Rect, bool) {
    let p = ui.pixels_per_point();
    let g_txt = galley(ui, texte, 12.8, BTN_PRIMARY_TEXT);
    let size = vec2(g_txt.size().x + 52.0 * p, 36.0 * p); // triangle 10 px + paddings comp 9/20.
    let rect = Rect::from_min_size(pos, size);
    let resp = ui.interact(rect, id, if actif { Sense::click() } else { Sense::hover() });
    let s = if actif {
        crate::pressed_scale(ui, id.with("press"), resp.is_pointer_button_down_on())
    } else {
        1.0
    };
    let box_ = Rect::from_center_size(rect.center(), rect.size() * s);
    // Plan « dégradés conformes mockup » : `.btn-primary` du comp est
    // `linear-gradient(135deg, var(--deep), var(--accent))` ; hover = `filter:brightness(1.08)`
    // appliqué aux STOPS (décision du plan — [`degrade::eclaircir`], clampé 255). Inactif : P2 plat.
    if actif {
        let (from, to) = if resp.hovered() {
            (crate::degrade::eclaircir(super::ACCENT_DEEP, 1.08), crate::degrade::eclaircir(super::ACCENT, 1.08))
        } else {
            (super::ACCENT_DEEP, super::ACCENT)
        };
        crate::degrade::peindre_lineaire(ui.ctx(), ui.painter(), box_, 135.0, from, to, 9.0 * p, crate::degrade::BLANC);
    } else {
        ui.painter().rect_filled(box_, CornerRadius::same((9.0 * p).round() as u8), super::P2);
    }
    let couleur_txt = if actif { BTN_PRIMARY_TEXT } else { super::FAINT };
    // Triangle play (comp `<polygon points="2,1 9,5 2,9">`).
    let cx = box_.center().x - g_txt.size().x * 0.5 - 8.0 * p;
    let cy = box_.center().y;
    // Triangle plein via un mini-mesh (epaint 0.31 n'a pas de variant « triangle » ; même
    // technique que `add_galley_mapped` — mesh direct 3 sommets).
    let mut mesh = egui::epaint::Mesh::default();
    for q in [pos2(cx, cy - 4.5 * p), pos2(cx + 7.0 * p, cy), pos2(cx, cy + 4.5 * p)] {
        mesh.vertices.push(egui::epaint::Vertex { pos: q, uv: pos2(0.0, 0.0), color: couleur_txt });
    }
    mesh.indices.extend([0u32, 1, 2]);
    ui.painter().add(egui::epaint::Shape::Mesh(std::sync::Arc::new(mesh)));
    let g = galley(ui, texte, 12.8, couleur_txt);
    ui.painter().galley(
        pos2(box_.center().x - g.size().x * 0.5 + 6.0 * p, box_.center().y - g.size().y * 0.5),
        g,
        couleur_txt,
    );
    (rect, actif && resp.clicked())
}

/// Pill secondaire (comp `.pillbtn`) posée en ABSOLU à `pos` : fond P2, bordure LINE, rayon pill,
/// état pressé contractuel. `actif = false` ⇒ FAINT sans hit. Renvoie (rect, cliqué).
fn pill(ui: &egui::Ui, id: Id, pos: egui::Pos2, texte: &str, actif: bool) -> (Rect, bool) {
    let p = ui.pixels_per_point();
    let couleur_txt = if actif { super::MUTED } else { super::FAINT };
    let g_txt = galley(ui, texte, 11.7, couleur_txt);
    let size = vec2(g_txt.size().x + 30.0 * p, 30.0 * p); // padding comp 6/15.
    let rect = Rect::from_min_size(pos, size);
    let resp = ui.interact(rect, id, if actif { Sense::click() } else { Sense::hover() });
    let s = if actif {
        crate::pressed_scale(ui, id.with("press"), resp.is_pointer_button_down_on())
    } else {
        1.0
    };
    let box_ = Rect::from_center_size(rect.center(), rect.size() * s);
    let r = CornerRadius::same((box_.height() / 2.0).round() as u8);
    ui.painter().rect_filled(box_, r, super::P2);
    ui.painter().rect_stroke(box_, r, Stroke::new(p, super::LINE), egui::StrokeKind::Middle);
    let couleur = if actif && resp.hovered() { super::TEXT } else { couleur_txt };
    let g = galley(ui, texte, 11.7, couleur);
    ui.painter().galley(
        pos2(box_.center().x - g.size().x * 0.5, box_.center().y - g.size().y * 0.5),
        g,
        couleur,
    );
    (rect, actif && resp.clicked())
}

/// Chip raccourci `.key` du searchbox (réutilise l'idiome de la barre de statut), posée en absolu.
fn chip_key(ui: &egui::Ui, label: &str, p: f32, pos: egui::Pos2) {
    let g = galley(ui, label, 10.0, super::MUTED);
    let size = vec2(g.size().x + 14.0 * p, g.size().y + 5.0 * p);
    let rect = Rect::from_min_size(pos, size);
    ui.painter().rect_filled(rect, CornerRadius::same((6.0 * p).round() as u8), super::P2);
    ui.painter().rect_stroke(rect, CornerRadius::same((6.0 * p).round() as u8), Stroke::new(p, super::LINE), egui::StrokeKind::Middle);
    ui.painter().galley(rect.center() - g.size() * 0.5, g, super::MUTED);
}

/// Dot « En cours / Dispo » d'une carte agent (comp `.tstat`) : dot 6 px + label, posé en absolu.
/// Couleur via le vocabulaire FIGÉ des dots ([`couleur_dot_session`] — INV-2 : accent ssi
/// preuve moteur, FAINT statique sinon, jamais un accent pulsé sans preuve).
fn statut_carte(ui: &egui::Ui, pos: egui::Pos2, vivante: bool, p: f32) {
    let (couleur, texte) = if vivante {
        (couleur_dot_session(StatutSession::Vivante), "En cours")
    } else {
        (couleur_dot_session(StatutSession::NonCloturee), "Dispo")
    };
    ui.painter().circle_filled(pos2(pos.x + 3.0 * p, pos.y + 5.0 * p), 3.0 * p, couleur);
    let g = galley(ui, texte, 10.2, couleur);
    ui.painter().galley(pos2(pos.x + 10.0 * p, pos.y), g, couleur);
}

// --- Peinture du dashboard ------------------------------------------------------------------------

/// Peint le dashboard COMPLET dans `rect` (la zone du CentralPanel, sous titlebar/rail/status).
/// `vivantes` = sessions vivantes à preuve moteur (la même source que les dots de la table
/// ronde — INV-2) ;
/// `racine` = projet ouvert (chemins affichés depuis la racine). Renvoie les gestes du frame.
/// Pulsations échantillonnées au mur : repaint armé seulement quand quelque chose vit.
pub fn peindre(
    ui: &mut egui::Ui,
    rect: Rect,
    arbres: &ArbresDisque,
    etat: &mut EtatDashboard,
    vivantes: &[SessionVivante],
    racine: &Path,
) -> GestesDashboard {
    let p = ui.pixels_per_point();
    let maintenant = Instant::now();
    let mut gestes = GestesDashboard::default();
    let painter = ui.painter();

    let hero = prochaine_story(arbres);
    let cartes = cartes_table(&etat.sieges, &etat.roster, &etat.lignes, vivantes);
    let en_cours = agents_en_cours(&etat.lignes, vivantes);
    let pulse_vivant = en_cours > 0;
    let stats_hero = hero.as_ref().and_then(|h| stats_du_hero(arbres, h));

    // --- Topbar : salutation + compteurs recomptés + searchbox ---------------------------------
    let pad_x = 34.0 * p;
    let x0 = rect.left() + pad_x;
    let sal = salutation(heure_locale_now());
    let titre_hello = titre_salutation(sal, nom_utilisateur_session().as_deref());
    let g_hello = galley(ui, &titre_hello, 21.0, super::TEXT);
    let y_hello = rect.top() + 20.0 * p;
    galley_gras(ui, pos2(x0, y_hello), &titre_hello, 21.0, super::TEXT);

    // Searchbox à droite (comp `.searchbox` 290 px, radius 10) — cliquable → palette.
    let sb_w = 290.0 * p;
    let sb_rect = Rect::from_min_max(
        pos2(rect.right() - pad_x - sb_w, rect.top() + 18.0 * p),
        pos2(rect.right() - pad_x, rect.top() + 18.0 * p + 36.0 * p),
    );
    let sb_resp = ui.interact(sb_rect, Id::new("dash_search"), Sense::click());
    let r_sb = CornerRadius::same((10.0 * p).round() as u8);
    painter.rect_filled(sb_rect, r_sb, super::PANEL);
    painter.rect_stroke(
        sb_rect,
        r_sb,
        Stroke::new(
            p,
            if sb_resp.hovered() { Color32::from_rgb(0x39, 0x40, 0x4f) } else { super::LINE },
        ),
        egui::StrokeKind::Middle,
    );
    // Loupe filaire (comp `<circle cx=7 cy=7 r=4.5>` + trait).
    let c_loupe = pos2(sb_rect.left() + 20.0 * p, sb_rect.center().y);
    painter.circle_stroke(c_loupe, 6.0 * p, Stroke::new(1.8 * p, super::FAINT));
    painter.line_segment(
        [pos2(c_loupe.x + 4.5 * p, c_loupe.y + 4.5 * p), pos2(c_loupe.x + 8.0 * p, c_loupe.y + 8.0 * p)],
        Stroke::new(1.8 * p, super::FAINT),
    );
    let g_ph = galley(ui, "Rechercher skills, agents…", 12.2, super::FAINT);
    painter.galley(pos2(c_loupe.x + 14.0 * p, sb_rect.center().y - g_ph.size().y * 0.5), g_ph, super::FAINT);
    chip_key(ui, "Ctrl K", p, pos2(sb_rect.right() - 12.0 * p - 46.0 * p, sb_rect.center().y - 9.0 * p));
    if sb_resp.clicked() {
        gestes.recherche = true;
    }

    // Sous-ligne compteurs (recomptés — jamais en dur, INV-2) : dot pulsé si agents vivants.
    let y_sub = y_hello + g_hello.size().y + 6.0 * p;
    let texte_sub = match (&stats_hero, en_cours) {
        (Some(s), n) if n > 0 => format!("{n} agent{} en cours de travail · Sprint à {} %", pluriel(n), s.pct),
        (Some(s), _) => format!("Sprint à {} % — aucune session en cours", s.pct),
        (None, n) if n > 0 => format!("{n} agent{} en cours de travail", pluriel(n)),
        (None, _) => "Aucune session en cours — données du disque".to_owned(),
    };
    if pulse_vivant {
        let t = ui.input(|i| i.time) as f32;
        let pulse = 0.35 + 0.65 * (0.5 + 0.5 * (std::f32::consts::TAU * t / 1.6).sin());
        painter.circle_filled(pos2(x0 + 4.0 * p, y_sub + 7.0 * p), 3.5 * p, super::ACCENT.gamma_multiply(pulse));
    } else {
        painter.circle_filled(pos2(x0 + 4.0 * p, y_sub + 7.0 * p), 3.5 * p, super::FAINT);
    }
    let g_sub = galley(ui, &texte_sub, 13.0, super::MUTED);
    painter.galley(pos2(x0 + 14.0 * p, y_sub), g_sub, super::MUTED);

    // --- Ribbon 6 phases (phase active dérivée de l'arbre — INV-3) ------------------------------
    let active = phase_active(total_stories(arbres), total_done(arbres));
    let y_ribbon = y_sub + 26.0 * p;
    let mut x = x0;
    for (i, phase) in PHASES.iter().enumerate() {
        if i > 0 {
            // Connecteur `.pconn` — plan « dégradés conformes mockup » : `.pconn.done` du comp est
            // `linear-gradient(90deg, rgba(126,207,142,.7), #2b3140)` — vrai dégradé 26×1.5 via
            // [`crate::degrade`] (le line_segment plat vert .5 était un aplat inventé).
            let prec_done = active.is_some_and(|a| i <= a);
            if prec_done {
                // comp rgba(126,207,142,.7) = byte 179 ; calibré par mesure (plan « recalibrage famille
                // translucide ») : segment pconn.done — app (106,172,123) vs comp promu dash.png
                // (90,142,103) sur le même segment 26 px (ribbon y123 app / y144 comp) — delta
                // gamma ~0,81× constant sur 3 canaux → byte 144 (itération 1 mesurée (98,158,114)
                // vs cible (90,142,103), encore sur) ; itération 2 : pentes locales concordantes
                // (~102-110) → byte 105.
                // Itération 3 MESURÉE (7 points x165→184 pas 3, y=123 app / x180→199, y=144
                // comp) : app (88,141,103),(82,129,98),(76,118,93),(71,107,89),(65,95,83),
                // (59,83,78),(54,72,74) vs dash.png (90,142,103),(84,130,98),(77,118,94),
                // (72,107,89),(66,96,84),(61,82,79),(54,72,74) → Δ ≤ (−2,+1,0) sur tout le
                // segment, bout à bout identiques : CONVERGÉ ±2 par canal.
                let vert70 = Color32::from_rgba_unmultiplied(super::GREEN.r(), super::GREEN.g(), super::GREEN.b(), 105);
                crate::degrade::peindre_lineaire(
                    ui.ctx(),
                    &painter,
                    Rect::from_min_size(pos2(x, y_ribbon + 8.0 * p - 0.75 * p), vec2(26.0 * p, 1.5 * p)),
                    90.0,
                    vert70,
                    PCONN,
                    0.0, // rayon 2px du comp : sub-pixel à 1.5px de haut — angles francs.
                    crate::degrade::BLANC,
                );
            } else {
                painter.line_segment(
                    [pos2(x, y_ribbon + 8.0 * p), pos2(x + 26.0 * p, y_ribbon + 8.0 * p)],
                    Stroke::new(1.5 * p, PCONN),
                );
            }
            x += 34.0 * p;
        }
        let (dot_c, txt_c) = match active {
            Some(a) if i < a => (super::GREEN, super::MUTED),
            Some(a) if i == a => (super::ACCENT, super::TEXT),
            _ => (PDOT_TODO, super::FAINT),
        };
        if active == Some(i) && pulse_vivant {
            // Phase active pulsée (comp `.phase.now .pdot` — animation pulse 1.6 s).
            let t = ui.input(|i| i.time) as f32;
            let pulse = 0.35 + 0.65 * (0.5 + 0.5 * (std::f32::consts::TAU * t / 1.6).sin());
            painter.circle_filled(pos2(x + 4.0 * p, y_ribbon + 8.0 * p), 4.0 * p, super::ACCENT.gamma_multiply(pulse));
        } else {
            painter.circle_filled(pos2(x + 4.0 * p, y_ribbon + 8.0 * p), 4.0 * p, dot_c);
        }
        if active == Some(i) {
            galley_gras(ui, pos2(x + 14.0 * p, y_ribbon + 1.0 * p), phase, 11.5, super::TEXT);
        } else {
            let g = galley(ui, phase, 11.5, txt_c);
            painter.galley(pos2(x + 14.0 * p, y_ribbon + 1.0 * p), g, txt_c);
        }
        x += 14.0 * p + galley(ui, phase, 11.5, txt_c).size().x + 8.0 * p;
    }

    // --- Hero grid : hero-a (1.15fr) + carte sprint (1fr) ---------------------------------------
    let y_heros = y_ribbon + 34.0 * p;
    let gap = 16.0 * p;
    let total_w = rect.width() - 2.0 * pad_x;
    let w_a = (total_w - gap) * (1.15 / 2.15);
    let h_card = 150.0 * p;
    let rect_a = Rect::from_min_size(pos2(x0, y_heros), vec2(w_a, h_card));
    let rect_b = Rect::from_min_size(pos2(rect_a.right() + gap, y_heros), vec2(total_w - gap - w_a, h_card));

    // Carte A — hero (liseré accent gauche + glow radial aplati : uniques décorations permises,
    // DESIGN.md « Next-action hero »).
    let r_card = CornerRadius::same((13.0 * p).round() as u8);
    painter.rect_filled(rect_a, r_card, super::PANEL);
    painter.rect_stroke(rect_a, r_card, Stroke::new(p, super::LINE), egui::StrokeKind::Middle);
    {
        let clip = painter.with_clip_rect(rect_a);
        // Glow haut-droite (comp `hero-a::after` : cercle 260 px à right:−70/top:−90 — centre
        // (right−60, top+40), `radial-gradient(circle, rgba(110,212,245,.13), transparent 65%)`,
        // clipé à la carte). Plan « dégradés conformes mockup » + décision D2 : radial RÉEL en
        // teinte GLOW #6ED4F5 (pas accent), fade transparent à 65 % du rayon 130 px.
        let centre_glow = pos2(rect_a.right() - 60.0 * p, rect_a.top() + 40.0 * p);
        let r_glow = 130.0 * p;
        // comp rgba(110,212,245,.13) = byte 33 ; calibré par mesure (plan « recalibrage famille
        // translucide ») : radial du glow — app (57,98,117) à d=10 du centre vs comp promu
        // dash.png (36,52,63), centres locaux (right−60, top+40) fenêtre 1520×1060 — delta gamma
        // ~0,32× constant sur 3 canaux → byte 11 (itération 1 mesurée (41,69,85) vs cible
        // (36,52,63), encore sur) ; itération 2 : pente locale → byte 5.
        // Itération 3 MESURÉE (d∈{10,30,50,70} en −x du centre local, y=188 app / y=220 comp) :
        // app (34,55,68),(31,48,60),(29,41,51),(28,35,43) vs dash.png (36,52,63),(35,48,59),
        // (32,44,54),(31,41,49) → tête Δ(−2,+3,+5) bleu sur, queue Δ(−3,−6,−6) sous, milieux
        // Δ(−4,0,+1)/(−3,−3,−3) : forme de courbe du fade — un seul alpha ne ferme pas les deux
        // bouts (baisser le byte améliore la tête et aggrave la queue) → résiduel de courbe
        // consigné, byte 5 retenu.
        let glow33 = Color32::from_rgba_unmultiplied(super::ACCENT_GLOW.r(), super::ACCENT_GLOW.g(), super::ACCENT_GLOW.b(), 5);
        let transparent = Color32::from_rgba_unmultiplied(super::ACCENT_GLOW.r(), super::ACCENT_GLOW.g(), super::ACCENT_GLOW.b(), 0);
        crate::degrade::peindre_radial(
            ui.ctx(),
            &clip,
            Rect::from_center_size(centre_glow, vec2(2.0 * r_glow, 2.0 * r_glow)),
            0.5,
            0.5,
            r_glow,
            r_glow,
            &[(0.0, glow33), (0.65, transparent), (1.0, transparent)],
            0.0,
            crate::degrade::BLANC,
        );
        // Liseré gauche 3 px (12 %–88 % de la hauteur) : `linear-gradient(180deg, var(--deep),
        // var(--glow))` du comp — dégradé réel via [`crate::degrade`].
        crate::degrade::peindre_lineaire(
            ui.ctx(),
            &clip,
            Rect::from_min_max(
                pos2(rect_a.left(), rect_a.top() + h_card * 0.12),
                pos2(rect_a.left() + 3.0 * p, rect_a.bottom() - h_card * 0.12),
            ),
            180.0,
            super::ACCENT_DEEP,
            super::ACCENT_GLOW,
            0.0, // rayon 0 3px 3px 0 du comp : sub-pixel à 3 px de large — angles francs.
            crate::degrade::BLANC,
        );
    }
    let gx = rect_a.left() + 28.0 * p;
    let gy = rect_a.top() + 18.0 * p;
    let g_micro = galley(ui, "PROCHAINE ACTION · STATE MACHINE", 10.0, super::FAINT);
    painter.galley(pos2(gx, gy), g_micro, super::FAINT);

    match &hero {
        Some(h) => {
            let titre = format!("Story {} — {}", h.ref_str, crate::tronquer(&h.titre, 58));
            galley_gras(ui, pos2(gx, gy + 18.0 * p), &titre, 15.5, super::TEXT);
            let sub = format!("Épic « {} » — la suite est prête.", crate::tronquer(&h.titre_epic, 46));
            let g_sub = galley(ui, &sub, 12.5, super::MUTED);
            painter.galley(pos2(gx, gy + 42.0 * p), g_sub, super::MUTED);

            let y_btn = gy + 66.0 * p;
            let (_r_cont, clic_cont) = bouton_primary(ui, Id::new("dash_hero_continuer"), pos2(gx, y_btn), "Continuer", true);
            if clic_cont {
                gestes.hero_continuer = Some((h.init_id, h.epic_id));
            }
            let w_cont = galley(ui, "Continuer", 12.8, BTN_PRIMARY_TEXT).size().x + 52.0 * p;
            let (_r_copy, clic_copy) = pill(
                ui,
                Id::new("dash_hero_copier"),
                pos2(gx + w_cont + 9.0 * p, y_btn + 3.0 * p),
                "Copier la commande",
                true,
            );
            if clic_copy {
                gestes.hero_copier = Some(commande_reprise(&h.ref_str));
            }
            let w_copy = galley(ui, "Copier la commande", 11.7, super::MUTED).size().x + 30.0 * p;
            // « Voir la story » : FAINT sans hit si le plan est absent du disque (matrice).
            let (_r_voir, clic_voir) = pill(
                ui,
                Id::new("dash_hero_voir"),
                pos2(gx + w_cont + w_copy + 18.0 * p, y_btn + 3.0 * p),
                "Voir la story",
                h.plan_chemin.is_some(),
            );
            if clic_voir {
                if let Some(chemin) = &h.plan_chemin {
                    let rel = chemin
                        .strip_prefix(racine)
                        .map(|r| r.to_string_lossy().replace('\\', "/"))
                        .unwrap_or_else(|_| chemin.to_string_lossy().into_owned());
                    gestes.hero_voir = Some((chemin.clone(), rel));
                }
            }
        }
        None => {
            // EMPTY_TREE : état honnête « — » sans bouton actif (peint FAINT, sans hit).
            galley_gras(ui, pos2(gx, gy + 18.0 * p), "—", 15.5, super::FAINT);
            let g_sub = galley(ui, "Aucune story non terminée dans l'arbre.", 12.5, super::FAINT);
            painter.galley(pos2(gx, gy + 42.0 * p), g_sub, super::FAINT);
        }
    }

    // Carte B — sprint courant (stats de L'épic du hero, recomptées du disque).
    painter.rect_filled(rect_b, r_card, super::PANEL);
    painter.rect_stroke(rect_b, r_card, Stroke::new(p, super::LINE), egui::StrokeKind::Middle);
    let gx_b = rect_b.left() + 22.0 * p;
    let gy_b = rect_b.top() + 18.0 * p;
    match (&stats_hero, &hero) {
        (Some(stats), Some(h)) => {
            let g_micro = galley(ui, &format!("SPRINT COURANT · {} %", stats.pct), 10.0, super::FAINT);
            painter.galley(pos2(gx_b, gy_b), g_micro, super::FAINT);
            let titre = format!(
                "{} — {} / {} stories",
                crate::tronquer(&h.titre_epic, 30),
                stats.done,
                stats.total
            );
            galley_gras(ui, pos2(gx_b, gy_b + 18.0 * p), &titre, 15.5, super::TEXT);
            // Track 6 px (`.track`) + fill pill (`.fill` : `linear-gradient(90deg, var(--deep),
            // #6DB3F2)` du comp — dégradé réel via [`crate::degrade`], plan « dégradés conformes
            // mockup ») + SHIMMER (décision D1) : bande blanche transparent→rgba(255,255,255,.28)
            // →transparent de la largeur du fill, balayage −100 %→+100 % sur les 60 % premiers du
            // cycle 2,4 s puis maintien, clipé au track (`.fill::after` + `@keyframes shimmer`).
            let track = Rect::from_min_size(pos2(gx_b, gy_b + 48.0 * p), vec2(rect_b.width() - 44.0 * p, 6.0 * p));
            painter.rect_filled(track, CornerRadius::same((3.0 * p).round() as u8), super::P2);
            let fill_w = track.width() * (stats.pct as f32 / 100.0);
            if fill_w > 1.0 {
                let rect_fill = Rect::from_min_size(track.min, vec2(fill_w, track.height()));
                crate::degrade::peindre_lineaire(
                    ui.ctx(),
                    &painter,
                    rect_fill,
                    90.0,
                    super::ACCENT_DEEP,
                    super::BLEU,
                    3.0 * p, // pilule : rayon = h/2.
                    crate::degrade::BLANC,
                );
                // Reflet blanc animé : texture STATIQUE (pas de régénération par frame), c'est le
                // RECT de peinture qui bouge ; clip au track (l'arrondi pilule du track à 6 px de
                // haut est sub-pixel). Repaint continu armé plus bas (coût assumé — D1).
                let t = ui.input(|i| i.time) as f32;
                let x_bande = x_bande_shimmer(rect_fill.left(), fill_w, t);
                let blanc0 = Color32::from_rgba_unmultiplied(255, 255, 255, 0);
                let blanc71 = Color32::from_rgba_unmultiplied(255, 255, 255, 71); // .28×255 ≈ 71
                let clip_track = painter.with_clip_rect(track);
                crate::degrade::peindre_lineaire_stops(
                    ui.ctx(),
                    &clip_track,
                    Rect::from_min_size(pos2(x_bande, rect_fill.top()), vec2(fill_w, rect_fill.height())),
                    90.0,
                    &[(0.0, blanc0), (0.5, blanc71), (1.0, blanc0)],
                    0.0,
                    crate::degrade::BLANC,
                );
            }
            let y_meta = gy_b + 62.0 * p;
            let mut xm = gx_b;
            for (nombre, label) in [
                (stats.en_cours.to_string(), "en cours"),
                (stats.en_revue.to_string(), "en revue"),
                (stats.a_faire.to_string(), "à faire"),
            ] {
                let g_n = galley(ui, &nombre, 11.7, super::TEXT);
                galley_gras(ui, pos2(xm, y_meta), &nombre, 11.7, super::TEXT);
                xm += g_n.size().x + 4.0 * p;
                let g_l = galley(ui, label, 11.7, super::MUTED);
                painter.galley(pos2(xm, y_meta), g_l.clone(), super::MUTED);
                xm += g_l.size().x + 14.0 * p;
            }
            let (_r_k, clic_k) = pill(ui, Id::new("dash_kanban"), pos2(gx_b, gy_b + 88.0 * p), "Ouvrir le kanban", true);
            if clic_k {
                gestes.kanban = true;
            }
        }
        _ => {
            let g_micro = galley(ui, "SPRINT COURANT", 10.0, super::FAINT);
            painter.galley(pos2(gx_b, gy_b), g_micro, super::FAINT);
            galley_gras(ui, pos2(gx_b, gy_b + 18.0 * p), "—", 15.5, super::FAINT);
            let g_sub = galley(ui, "Aucun sprint sur disque.", 12.5, super::FAINT);
            painter.galley(pos2(gx_b, gy_b + 42.0 * p), g_sub, super::FAINT);
        }
    }

    // --- Table ronde (stage) ---------------------------------------------------------------------
    let y_stage = y_heros + h_card + 10.0 * p;
    let rect_stage = Rect::from_min_max(
        pos2(rect.left() + 24.0 * p, y_stage),
        pos2(rect.right() - 24.0 * p, rect.bottom() - 14.0 * p),
    );
    peindre_table(ui, &rect_stage, etat, &cartes, en_cours, &mut gestes, p);

    // --- Dock épics (languette droite + panel au survol) ------------------------------------------
    peindre_dock(ui, &rect, arbres, hero.as_ref(), etat, &mut gestes, p);

    // --- Pied de confirmation copie (~1,5 s puis retiré) ------------------------------------------
    if let Some((cmd, t)) = &etat.copie {
        let elapsed = maintenant.duration_since(*t).as_secs_f32();
        if elapsed < 1.5 {
            let g = galley(ui, &format!("Commande copiée « {cmd} »"), 11.5, super::ACCENT);
            painter.galley(pos2(rect.center().x - g.size().x * 0.5, rect.bottom() - 26.0 * p), g, super::ACCENT);
            ui.ctx().request_repaint();
        }
    }

    // Pulsations vivantes : repaint armé seulement quand quelque chose vit (jamais de timer caché).
    if pulse_vivant {
        ui.ctx().request_repaint();
    }
    // Shimmer du fill sprint (décision D1 du plan « dégradés conformes mockup ») : le comp CSS
    // anime sa bande en boucle — repaint continu armé TANT QUE LE DASHBOARD EST AFFICHÉ (coût
    // assumé par la décision ; la texture de la bande reste cachée, seul le rect bouge).
    ui.ctx().request_repaint();
    gestes
}

/// Pluriel francisé minimal (« 1 agent » / « 2 agents »).
fn pluriel(n: usize) -> &'static str {
    if n > 1 { "s" } else { "" }
}

/// Stats du hero (épic qui porte la prochaine action) — `None` si l'épic a disparu du disque
/// entre deux snapshots (la carte sprint retombe alors sur son état honnête).
fn stats_du_hero(arbres: &ArbresDisque, hero: &HeroStory) -> Option<StatsSprint> {
    let ArbresDisque::Ok(programmes) = arbres else {
        return None;
    };
    let epic = programmes
        .iter()
        .flat_map(|p| p.arbre.initiatives.iter())
        .find(|i| i.id == hero.init_id)
        .and_then(|i| i.epics.iter().find(|e| e.id == hero.epic_id))?;
    Some(stats_epic(&epic.entries))
}

fn total_stories(arbres: &ArbresDisque) -> usize {
    match arbres {
        ArbresDisque::Ok(ps) => ps
            .iter()
            .flat_map(|p| p.arbre.initiatives.iter())
            .flat_map(|i| i.epics.iter())
            .map(|e| e.entries.len())
            .sum(),
        _ => 0,
    }
}

fn total_done(arbres: &ArbresDisque) -> usize {
    match arbres {
        ArbresDisque::Ok(ps) => ps
            .iter()
            .flat_map(|p| p.arbre.initiatives.iter())
            .flat_map(|i| i.epics.iter())
            .flat_map(|e| e.entries.iter())
            .filter(|x| x.state == TicketState::Done)
            .count(),
        _ => 0,
    }
}

/// Table ronde : ellipse pointillée + halo + hub central + cartes agents + pill d'invitation
/// (+ popover de roster au-dessus de la table quand il est ouvert — REQ-03).
fn peindre_table(
    ui: &egui::Ui,
    stage: &Rect,
    etat: &mut EtatDashboard,
    cartes: &[CarteAgent],
    en_cours: usize,
    gestes: &mut GestesDashboard,
    p: f32,
) {
    let painter = ui.painter();
    let centre = stage.center();
    let n = cartes.len();
    let (rx_pct, ry_pct) = ellipse_rayons(n);

    // Ellipse extérieure pointillée (comp `stroke-dasharray="4 6"`) — échantillonnée en segments.
    let rx = stage.width() * rx_pct / 100.0;
    let ry = stage.height() * ry_pct / 100.0;
    const PAS: usize = 96;
    for i in 0..PAS {
        if i % 4 >= 2 {
            continue; // motif pointillé.
        }
        let a0 = angle_siege(i, PAS);
        let a1 = angle_siege(i + 1, PAS);
        painter.line_segment(
            [
                pos2(centre.x + rx * a0.cos(), centre.y + ry * a0.sin()),
                pos2(centre.x + rx * a1.cos(), centre.y + ry * a1.sin()),
            ],
            Stroke::new(p, super::LINE.gamma_multiply(0.8)),
        );
    }
    // Halo intérieur (décision D2 du plan) : l'ellipse `hglow` du SVG du comp
    // (`radialGradient` accent .14→0, `preserveAspectRatio=none` → étirement non uniforme).
    // Géométrie exacte du comp : rings[1] rx = max(rx−8,20)·12 / viewBox 1200, ry = max(ry−7,14)·6
    // / 600 → demi-axes en % du stage. Radial RÉEL étiré sur le rect de l'ellipse (texture basse
    // résolution bornée au CAP — upscale GPU assumé sur contenu doux).
    let ax = stage.width() * (rx_pct - 8.0).max(20.0) / 100.0;
    let ay = stage.height() * (ry_pct - 7.0).max(14.0) / 100.0;
    // comp rgba(90,162,255,.14) = byte 36 ; calibré par mesure (plan « recalibrage famille
    // translucide ») : ellipse du halo — app (19,24,33) à +200 px du centre de la table vs comp
    // promu dash.png (21,26,36) à ±200 px du centre de la table (791,649 app / 792,673 comp),
    // mêmes décentages locaux : itération 0 mesurée (19,24,33) sur un MAUVAIS point (y=532),
    // itération 1 (byte 32) mesurée (28,43,65) vs cible (21,26,36) — encore sur ; itération 2
    // (byte 22) mesurée (25,38,58) — encore sur ; itération 3 : pente locale → byte 6.
    // Itération 3 MESURÉE (byte 6 ; ±200 px du centre, y=649 app / y=673 comp, des deux côtés) :
    // app (19,27,40),(19,27,40) vs dash.png (21,26,36),(21,26,36) → Δ(−2,+1,+4) : r/g convergés
    // ±2, résiduel bleu +4 PAR CANAL consigné (blend linéaire egui — même mécanisme que
    // .regweb +7 et la tête de bulle +5..+6) ; pentes mesurées 22→6 (r ≈ 0,38/byte, b ≈
    // 1,13/byte) : fermer le bleu ferait passer r sous la cible → un seul alpha ne ferme pas
    // l'écart par canal.
    let accent36 = Color32::from_rgba_unmultiplied(super::ACCENT.r(), super::ACCENT.g(), super::ACCENT.b(), 6);
    let transparent = Color32::from_rgba_unmultiplied(super::ACCENT.r(), super::ACCENT.g(), super::ACCENT.b(), 0);
    crate::degrade::peindre_radial(
        ui.ctx(),
        &painter,
        Rect::from_center_size(centre, vec2(2.0 * ax, 2.0 * ay)),
        0.5,
        0.5,
        ax,
        ay,
        &[(0.0, accent36), (1.0, transparent)],
        0.0,
        crate::degrade::BLANC,
    );

    // Hub central (comp `.hub` 218 px) : « Table ronde » + stat ligne. Fond du comp
    // `radial-gradient(circle at 35% 30%, #222734, var(--panel) 70%)` — radial focal réel (plan
    // « dégradés conformes mockup »), masqué cercle.
    let r_hub = 109.0 * p;
    crate::degrade::peindre_radial(
        ui.ctx(),
        &painter,
        Rect::from_center_size(centre, vec2(2.0 * r_hub, 2.0 * r_hub)),
        0.35,
        0.30,
        r_hub,
        r_hub,
        &[(0.0, super::HUB_HAUTE), (0.7, super::PANEL), (1.0, super::PANEL)],
        r_hub,
        crate::degrade::BLANC,
    );
    painter.circle_stroke(centre, r_hub, Stroke::new(p, super::LINE));
    let g_hub = galley(ui, "Table ronde", 21.0, super::TEXT);
    galley_gras(ui, pos2(centre.x - g_hub.size().x * 0.5, centre.y - 26.0 * p), "Table ronde", 21.0, super::TEXT);
    let stat = hub_stat(en_cours, n);
    // Miroir INV-2 : « 0 travaillent » ne porte AUCUN accent — FAINT au repos, ACCENT ssi > 0.
    let couleur_stat = if en_cours == 0 { super::FAINT } else { super::ACCENT };
    // Puce VECTORIELLE au cercle (le « ● » U+25CF est un tofu de la police embarquée — carré
    // signalé Gilles 2026-12-27 ; même décision que la flèche « ← Sessions » et le « + » ASCII).
    // Le groupe [puce + jour + texte] reste centré sur le hub comme avant.
    let g_stat = galley(ui, &stat, 10.8, couleur_stat);
    let r_puce = 2.6 * p;
    let jour = 6.0 * p;
    let total = r_puce * 2.0 + jour + g_stat.size().x;
    let x0 = centre.x - total * 0.5;
    let y_stat = centre.y + 4.0 * p;
    painter.circle_filled(pos2(x0 + r_puce, y_stat + g_stat.size().y * 0.5), r_puce, couleur_stat);
    galley_gras(ui, pos2(x0 + r_puce * 2.0 + jour, y_stat), &stat, 10.8, couleur_stat);

    // Cartes agents autour (comp `.tile` 182 px ; working = liseré accent). Les cartes sont
    // CLIQUABLES (comp `.tile` : `cursor:pointer` + onclick, `dashboard-native.html`) — clic →
    // geste `agent_clic` replié sur la surface RÉELLE du chat (E14-REQ-02 ; demande Gilles
    // 2026-12-28). Hover du comp : lift −3 px + bordure `#465066` (`.tile:hover`) ; le hit-test
    // garde le rect de BASE — le lift ne déplace que la peinture, donc la bande de 3 px reste
    // cliquable (leçon backlog-15 : jamais de zone peinte hors du hit). Les sièges « En cours »
    // gardent leur liseré accent au survol (`.tile.working` écrit après `:hover` dans le comp —
    // spécificité égale, la dernière règle gagne).
    let w_tile = 182.0 * p;
    let h_tile = 84.0 * p;
    for (i, carte) in cartes.iter().enumerate() {
        let a = angle_siege(i, n);
        let cx = centre.x + rx * a.cos();
        let cy = centre.y + ry * a.sin();
        let tile_hit = Rect::from_center_size(pos2(cx, cy), vec2(w_tile, h_tile));
        let resp = ui.interact(tile_hit, Id::new(("dash_carte_agent", i)), Sense::click());
        if resp.clicked() {
            gestes.agent_clic = Some(i);
        }
        let tile = if resp.hovered() {
            Rect::from_center_size(pos2(cx, cy - 3.0 * p), vec2(w_tile, h_tile))
        } else {
            tile_hit
        };
        let r_tile = CornerRadius::same((13.0 * p).round() as u8);
        painter.rect_filled(tile, r_tile, super::PANEL);
        let bordure = if carte.vivante {
            super::ACCENT.gamma_multiply(0.6)
        } else if resp.hovered() {
            super::TILE_HOVER_BORDER
        } else {
            super::LINE
        };
        painter.rect_stroke(tile, r_tile, Stroke::new(p, bordure), egui::StrokeKind::Middle);
        // Avatar hue + initiale (couleur-data FNV-1a — même source que les avatars du popover).
        let c_av = pos2(tile.left() + 29.0 * p, tile.top() + 27.0 * p);
        painter.circle_filled(c_av, 15.0 * p, carte.couleur);
        let initiale = carte.initiale.to_uppercase().collect::<String>();
        let g_init = galley(ui, &initiale, 12.0, super::BG_DARK);
        painter.galley(
            pos2(c_av.x - g_init.size().x * 0.5, c_av.y - g_init.size().y * 0.5),
            g_init,
            super::BG_DARK,
        );
        // Nom (plus grand texte de la carte) + rôle caption + dot statut.
        galley_gras(ui, pos2(c_av.x + 24.0 * p, tile.top() + 12.0 * p), &crate::tronquer(&carte.nom, 16), 15.0, super::TEXT);
        if !carte.titre.is_empty() {
            let g_t = galley(ui, &crate::tronquer(&carte.titre, 24), 10.8, super::MUTED);
            painter.galley(pos2(tile.left() + 14.0 * p, tile.top() + 44.0 * p), g_t, super::MUTED);
        }
        statut_carte(ui, pos2(tile.left() + 14.0 * p, tile.top() + 62.0 * p), carte.vivante, p);
    }

    // Pill d'invitation (bas-gauche du stage) → popover de roster au-dessus de la table (REQ-03).
    // Table complète ⇒ FAINT sans hit.
    let complete = n >= MAX_SEATS;
    let txt_inv = if complete {
        format!("— Table complète · {n}/{MAX_SEATS}")
    } else {
        format!("+ Inviter un agent · {n}/{MAX_SEATS}") // « + » ASCII — le « ＋ » U+FF0B est un tofu egui (décision 2026-12-27).
    };
    let g_inv = galley(ui, &txt_inv, 11.9, super::ACCENT);
    let size_inv = vec2(g_inv.size().x + 34.0 * p, 36.0 * p);
    let rect_inv = Rect::from_min_size(
        pos2(stage.left() + 16.0 * p, stage.bottom() - size_inv.y - 16.0 * p),
        size_inv,
    );
    let resp_inv = ui.interact(rect_inv, Id::new("dash_inviter"), if complete { Sense::hover() } else { Sense::click() });
    let r_inv = CornerRadius::same((rect_inv.height() / 2.0).round() as u8);
    painter.rect_filled(rect_inv, r_inv, super::PANEL);
    // Bordure pointillée du comp approximée par un trait plein accent délavé (pas de dash egui —
    // approximation documentée comme le halo du mark).
    painter.rect_stroke(
        rect_inv,
        r_inv,
        Stroke::new(1.5 * p, if complete { super::LINE } else { super::ACCENT.gamma_multiply(0.45) }),
        egui::StrokeKind::Middle,
    );
    let couleur_inv = if complete { super::FAINT } else { super::ACCENT };
    let g_inv2 = galley(ui, &txt_inv, 11.9, couleur_inv);
    painter.galley(
        pos2(rect_inv.center().x - g_inv2.size().x * 0.5, rect_inv.center().y - g_inv2.size().y * 0.5),
        g_inv2,
        couleur_inv,
    );
    if !complete && resp_inv.clicked() {
        gestes.inviter = true;
    }

    // --- Popover d'invitation (REQ-03, comp `.invopop`/`.invitemp` de `cockpit-flux-conversation.html`) ---
    // 250 px de large, radius 13, pad 9, posé AU-DESSUS de la pill (comp `left:16px;bottom:66px`).
    // Pool = membres du roster NON ASSIS (option A, Gilles 2026-12-28) — tous assis ⇒ microcopy
    // honnête ([`W_POPOVER_VIDE`]), roster vide ⇒ [`W_POPOVER_ROSTER_VIDE`] ; corps borné au
    // stage ([`capacite_lignes`]). Fermeture : toggle pill (shell) ou clic
    // HORS popover — position pointeur globale, SANS avaler les clics tuiles (pas de catcher :
    // Design Notes). Pas d'Esc ni de stop clavier (comp/story silencieux — tracé, pas deviné).
    // Ombre popup du comp (`0 30px 60px rgba(0,0,0,.45)`) : egui n'a pas de flou — omission
    // documentée, même précédent que le tooltip catalogue (« un quad noir dur rendrait pire »).
    if etat.invopop_ouvert {
        let w_pop = 250.0 * p;
        let pad_pop = 9.0 * p;
        let candidates = codes_candidats(&etat.roster, &etat.sieges);
        // En-tête micro (comp `.micro`) + corps : lignes candidats OU microcopy vide.
        let g_micro = galley(ui, "Candidats au siège", 9.6, super::FAINT);
        let h_head = g_micro.size().y + 12.0 * p;
        let h_row = 42.0 * p; // comp `.invitemp` : pad 8/9 + avatar 26 px.
        // Corps BORNE au stage (revue) : la place utile court de `stage.top() + 8p` jusqu'à la
        // pill — au-delà du corps on s'arrête honnêtement (précédent du panneau retiré : « scroll
        // en P4 ») ; les lignes qui ne tiennent pas ne se peignent PAS (pas de zone cliquable
        // invisible hors du popover).
        let y_haut = stage.top() + 8.0 * p;
        let h_max = (rect_inv.top() - 8.0 * p - y_haut).max(0.0);
        let n_lignes = capacite_lignes(h_max - h_head - 2.0 * pad_pop, h_row);
        // Roster VIDE ⇒ microcopy décrivant l'état du disque (projet vide, table 0/12) —
        // `W_POPOVER_VIDE` y serait faux (rien n'est « déjà à la table »).
        let texte_vide = if etat.roster.is_empty() { W_POPOVER_ROSTER_VIDE } else { W_POPOVER_VIDE };
        let g_vide = if candidates.is_empty() {
            Some(ui.ctx().fonts(|f| {
                f.layout(
                    texte_vide.to_owned(),
                    egui::FontId::new(10.8, egui::FontFamily::Proportional),
                    super::MUTED,
                    w_pop - 2.0 * pad_pop - 24.0 * p,
                )
            }))
        } else {
            None
        };
        let h_corps = match &g_vide {
            Some(g) => (g.size().y + 16.0 * p).min(h_max),
            // Corps = lignes PEINTES (candidats bornés à la capacité), JAMAIS la capacité pleine :
            // un seul candidat ne doit pas ouvrir un corps de N lignes vides (DEMO #22, revue P8).
            None => (candidates.len().min(n_lignes) as f32) * h_row,
        };
        let rect_pop = Rect::from_min_size(
            pos2(
                rect_inv.left(),
                (rect_inv.top() - 8.0 * p - h_head - h_corps - 2.0 * pad_pop).max(stage.top() + 8.0 * p),
            ),
            egui::vec2(w_pop, h_head + h_corps + 2.0 * pad_pop),
        );
        // Clic hors popover (ni popover ni pill) = fermeture — geste brut, aucun widget capturé.
        let clic_hors = ui.input(|i| i.pointer.primary_clicked()).then(|| ui.input(|i| i.pointer.latest_pos()))
            .flatten()
            .is_some_and(|pt| !rect_pop.contains(pt) && !rect_inv.contains(pt));
        if clic_hors {
            etat.invopop_ouvert = false;
        } else {
            let r_pop = CornerRadius::same((13.0 * p).round() as u8);
            painter.rect_filled(rect_pop, r_pop, super::PANEL);
            painter.rect_stroke(rect_pop, r_pop, Stroke::new(p, super::LINE), egui::StrokeKind::Middle);
            painter.galley(pos2(rect_pop.left() + pad_pop + 6.0 * p, rect_pop.top() + pad_pop), g_micro, super::FAINT);
            if let Some(g) = &g_vide {
                // État vide honnête : microcopy centrée dans le corps, aucune ligne candidat.
                painter.galley(
                    pos2(
                        rect_pop.center().x - g.size().x * 0.5,
                        rect_pop.top() + pad_pop + h_head + (h_corps - g.size().y) * 0.5,
                    ),
                    g.clone(),
                    super::MUTED,
                );
            }
            for (i, code) in candidates.iter().take(n_lignes).enumerate() {
                let Some(membre) = etat.roster.iter().find(|m| &m.code == code) else { continue };
                let rect_item = Rect::from_min_size(
                    pos2(rect_pop.left() + pad_pop, rect_pop.top() + pad_pop + h_head + i as f32 * h_row),
                    egui::vec2(w_pop - 2.0 * pad_pop, h_row - 2.0 * p),
                );
                let resp = ui.interact(rect_item, Id::new(("dash_invopop_item", i)), Sense::click());
                if resp.hovered() {
                    painter.rect_filled(
                        rect_item,
                        CornerRadius::same((9.0 * p).round() as u8),
                        super::ACCENT_SOFT,
                    );
                }
                // Avatar 26 px (comp `.invitemp .av`) + initiale, nom + rôle — données du roster.
                let c_av = pos2(rect_item.left() + 13.0 * p + 9.0 * p, rect_item.center().y);
                painter.circle_filled(c_av, 13.0 * p, crate::chat::couleur_avatar(bmad_core::hue_avatar(&membre.code)));
                let initiale = membre.name.chars().next().unwrap_or('?').to_uppercase().collect::<String>();
                let g_init = galley(ui, &initiale, 10.5, super::BG_DARK);
                painter.galley(
                    pos2(c_av.x - g_init.size().x * 0.5, c_av.y - g_init.size().y * 0.5),
                    g_init.clone(),
                    super::BG_DARK,
                );
                let x_nom = c_av.x + 19.0 * p;
                galley_gras(ui, pos2(x_nom, rect_item.center().y - g_init.size().y - 2.0 * p), &crate::tronquer(&membre.name, 18), 12.4, super::TEXT);
                if !membre.title.is_empty() {
                    let g_role = galley(ui, &crate::tronquer(&membre.title, 22), 9.8, super::MUTED);
                    painter.galley(pos2(x_nom, rect_item.center().y + 2.0 * p), g_role, super::MUTED);
                }
                if resp.clicked() {
                    // SEAT_AGENT : le geste porte le CODE résolu du roster peint — le shell
                    // asseoie (`asseoir`, garde MAX_SEATS) et ferme le popover. INV-1 : zéro
                    // requête modèle (ni ping, ni session).
                    gestes.inviter_agent = Some(code.clone());
                }
            }
        }
    }
}

/// Dock épics : languette verticale droite « ÉPICS · N » (comp `.epictab`) + panel des cartes
/// épics au survol (`.epicpanel` — motion.slide hors périmètre tween : ouverture immédiate au
/// hover, fermeture à la sortie — contrat v1). Clic carte ⇒ couche Sprint (geste remonté).
fn peindre_dock(
    ui: &egui::Ui,
    rect: &Rect,
    arbres: &ArbresDisque,
    hero: Option<&HeroStory>,
    etat: &mut EtatDashboard,
    gestes: &mut GestesDashboard,
    p: f32,
) {
    let painter = ui.painter();
    let epics = epics_dock(arbres, hero);
    let n = epics.len();

    // Languette : colonne de caractères (egui n'a pas de `writing-mode`), bord gauche arrondi.
    let label = format!("ÉPICS · {n}");
    let g_un_seul = galley(ui, "É", 10.5, super::MUTED);
    let pas_ligne = g_un_seul.size().y + 2.0 * p;
    let col_h = pas_ligne * label.chars().count() as f32;
    let w_tab = 30.0 * p;
    let w_panel = 316.0 * p;
    // Backlog 15 (Gilles 2026-12-28) : hauteur du panel du dock = 3× la hauteur actuelle
    // + 10 px en haut et 10 px en bas (vide 62 → 206 px). La languette garde sa hauteur
    // d'origine (base contenu ≈ 163 px) : « n'augmente pas la taille de la languette » (Gilles) —
    // le ×3 et les +10 px visent le dock, pas la languette (l'écart initial : la languette
    // dépassait un dock trop petit). Garde-fou : hauteur utile du dashboard (la formule brute
    // débordait l'écran à 3 cartes). Comportement (hover/clic/épingle/glisse) inchangé.
    let h_panel = ((46.0 + 82.0 * n as f32 + 16.0) * 3.0 * p + 20.0 * p).min(rect.height() - 60.0 * p);
    let h_tab = col_h + 28.0 * p; // languette : taille d'origine, intacte.
    // Languette à sa position de repos OUVERT : adjacente À GAUCHE du panel (correction Gilles
    // 2026-12-28 sur `captures/dock.png`). Caché (e=0), le décalage +largeur du panel la ramène
    // seule au bord droit de la fenêtre.
    let rect_tab_cache = Rect::from_min_max(
        pos2(rect.right() - w_panel - w_tab, rect.center().y - h_tab / 2.0),
        pos2(rect.right() - w_panel, rect.center().y + h_tab / 2.0),
    );
    // Zone interact sur la position visuelle de la languette (frame précédente : frame de
    // retard pendant le glisse, imperceptible ; le maintien couvre le panel).
    let dx_prev = dock_slide_offset(w_panel, p, etat.dock_e);
    let rect_tab_prev = rect_tab_cache.translate(vec2(dx_prev, 0.0));
    // Backlog 15 (REQ-01/06) : zone ÉLARGIE invisible — la bande peinte de 30 px en bord de
    // fenêtre n'était jamais atteinte par le pointeur réel (« ni au clic ni au survol »,
    // plainte Gilles 2026-12-28). Zone = languette + 26 px vers l'intérieur, ±60 px verticalement.
    let rect_zone =
        Rect::from_center_size(rect_tab_prev.center(), vec2(w_tab + 26.0 * p, h_tab + 120.0 * p)).intersect(*rect);
    let resp_tab = ui.interact(rect_zone, Id::new("dash_dock_tab"), Sense::click());
    // Backlog 15 (REQ-01) — clic = épingle le panneau : état `.open` du mockup Sally
    // `dashboard-native.html` (`.dockwrap.open .epicpanel`, ligne 118) — ouvert SANS survol tant
    // que l'épingle tient ; clic suivant = dé-épingle. Sans épingle, cycle de vie du contrat v1
    // (hover ouvre, sortie de souris referme). Un clic carte épics dé-épingle aussi (on navigue).
    if resp_tab.clicked() {
        etat.dock_epingle = !etat.dock_epingle;
    }
    // Panel ouvert ⇔ épinglé OU languette survolée OU souris déjà dans le panneau (pas de flicker au bord).
    let ouvert = etat.dock_epingle || resp_tab.hovered() || etat.dock_survol;
    // motion.slide v1 — le dock GLISSE hors écran/vers son repos au lieu d'apparaître en dur
    // (DESIGN.md ligne 53 : `slide .3s cubic-bezier(.4,0,.2,1)`) ; un changement de cible lance
    // une animation depuis la progression courante — inversion douce à la CSS en pleine fermeture.
    let maintenant = Instant::now();
    let cible = if ouvert { 1.0 } else { 0.0 };
    if (etat.dock_target - cible).abs() > f32::EPSILON {
        etat.dock_anim = Some((maintenant, etat.dock_e, cible));
        etat.dock_target = cible;
    }
    let e = match etat.dock_anim {
        Some((t0, e0, e1)) => {
            let u = maintenant.duration_since(t0).as_secs_f32() / DOCK_SLIDE_S;
            if u >= 1.0 {
                etat.dock_anim = None;
                e1
            } else {
                e0 + (e1 - e0) * super::css_bezier(u, 0.4, 0.0, 0.2, 1.0)
            }
        }
        None => etat.dock_e,
    };
    etat.dock_e = e;
    if etat.dock_anim.is_some() {
        ui.ctx().request_repaint(); // glisse en cours : le tween suit sans event disque.
    }
    // Unité dock = languette + panel ATTENANTE, languette adjacente À GAUCHE du panel (correction
    // Gilles 2026-12-28 sur `captures/dock.png` : le mockup HTML épinglait la languette au bord,
    // panel à sa droite — écart relevé, surchargé par la spec). La languette GLISSE avec le dock.
    let dx = dock_slide_offset(w_panel, p, e);
    let rect_tab = rect_tab_cache.translate(vec2(dx, 0.0));
    let r_tab = CornerRadius {
        nw: (12.0 * p).round() as u8,
        ne: CornerRadius::ZERO.ne,
        sw: (12.0 * p).round() as u8,
        se: CornerRadius::ZERO.se,
    };
    painter.rect_filled(rect_tab, r_tab, super::PANEL);
    painter.rect_stroke(rect_tab, r_tab, Stroke::new(p, super::LINE), egui::StrokeKind::Middle);
    let couleur_tab = if etat.dock_epingle || resp_tab.hovered() || etat.dock_survol {
        super::ACCENT
    } else {
        super::MUTED
    };
    let mut y = rect_tab.center().y - col_h / 2.0; // colonne recentrée (languette = hauteur du dock).
    for c in label.chars() {
        let g = galley(ui, &c.to_string(), 10.5, couleur_tab);
        painter.galley(pos2(rect_tab.center().x - g.size().x * 0.5, y), g, couleur_tab);
        y += pas_ligne;
    }

    let pad = 16.0 * p;
    if e <= 0.003 {
        etat.dock_survol = false; // entièrement caché : rien à maintenir ouvert.
        return;
    }
    // Panel au repos : [right−316, right] ; décalé par le glisse (caché = hors écran à droite).
    let rect_panel = Rect::from_min_max(
        pos2(rect.right() - w_panel + dx, rect.center().y - h_panel / 2.0),
        pos2(rect.right() + dx, rect.center().y + h_panel / 2.0),
    );
    let r_panel = CornerRadius::same((14.0 * p).round() as u8);
    painter.rect_filled(rect_panel, r_panel, super::PANEL);
    painter.rect_stroke(rect_panel, r_panel, Stroke::new(p, super::LINE), egui::StrokeKind::Middle);

    // Souris dans le panneau OU sur la languette ⇒ le dock reste ouvert (contrat v1 ;
    // backlog 15 REQ-03/06 : uniformément, y compris en état vide).
    let dans_panel = ui.input(|i| i.pointer.latest_pos()).is_some_and(|pt| rect_panel.contains(pt));

    let g_micro = galley(ui, "ÉPICS · PROCHAINE ACTION", 10.0, super::FAINT);
    painter.galley(pos2(rect_panel.left() + pad, rect_panel.top() + 14.0 * p), g_micro, super::FAINT);

    if epics.is_empty() {
        let g_vide = galley(ui, "Aucun épic non terminé.", 11.5, super::FAINT);
        painter.galley(
            pos2(rect_panel.center().x - g_vide.size().x * 0.5, rect_panel.center().y),
            g_vide,
            super::FAINT,
        );
        // Backlog 15 (REQ-03/06) : même maintien que le cas non vide — l'early return précédent
        // reset `dock_survol`, si bien qu'en état vide le panneau se refermait dès que la souris
        // quitte la languette (asymétrie avec le cas non vide).
        etat.dock_survol = resp_tab.hovered() || dans_panel;
        if etat.dock_survol {
            ui.ctx().request_repaint();
        }
        return;
    }

    let mut y = rect_panel.top() + 34.0 * p;
    for (i, epic) in epics.iter().enumerate() {
        let h_carte = 70.0 * p;
        let carte = Rect::from_min_size(pos2(rect_panel.left() + pad, y), vec2(rect_panel.width() - 2.0 * pad, h_carte));
        let resp = ui.interact(carte, Id::new(("dash_dock_epic", i)), Sense::click());
        let r_carte = CornerRadius::same((11.0 * p).round() as u8);
        painter.rect_filled(carte, r_carte, super::P2);
        painter.rect_stroke(
            carte,
            r_carte,
            Stroke::new(p, if resp.hovered() { super::ACCENT.gamma_multiply(0.45) } else { super::LINE }),
            egui::StrokeKind::Middle,
        );
        // Nom + chip d'état (vocabulaire board exact, palette de données réutilisée).
        galley_gras(ui, pos2(carte.left() + 13.0 * p, carte.top() + 10.0 * p), &crate::tronquer(&epic.titre, 26), 12.6, super::TEXT);
        let libelle = format!("{} · {}/{}", crate::tickets_view::libelle_etat(epic.etat), epic.finis, epic.total);
        let couleur = crate::tickets_view::couleur_etat(epic.etat);
        let g_chip = galley(ui, &libelle, 9.5, couleur);
        let chip = Rect::from_min_max(
            pos2(carte.right() - 13.0 * p - g_chip.size().x - 18.0 * p, carte.top() + 10.0 * p),
            pos2(carte.right() - 13.0 * p, carte.top() + 10.0 * p + g_chip.size().y + 6.0 * p),
        );
        painter.rect_filled(chip, CornerRadius::same((chip.height() / 2.0).round() as u8), couleur.gamma_multiply(0.16));
        painter.galley(
            pos2(chip.center().x - g_chip.size().x * 0.5, chip.center().y - g_chip.size().y * 0.5),
            g_chip,
            couleur,
        );
        // Description du disque (jamais inventée) + mini-track de progression.
        if !epic.description.is_empty() {
            let g_desc = galley(ui, &crate::tronquer(&epic.description, 52), 10.5, super::MUTED);
            painter.galley(pos2(carte.left() + 13.0 * p, carte.top() + 30.0 * p), g_desc, super::MUTED);
        }
        let track = Rect::from_min_size(
            pos2(carte.left() + 13.0 * p, carte.bottom() - 12.0 * p),
            vec2(carte.width() - 26.0 * p, 4.0 * p),
        );
        painter.rect_filled(track, CornerRadius::same((2.0 * p).round() as u8), super::BG_DARK);
        let pct = if epic.total == 0 { 0 } else { epic.finis * 100 / epic.total };
        let fill_w = track.width() * (pct as f32 / 100.0);
        if fill_w > 1.0 {
            let rect_fill = Rect::from_min_size(track.min, vec2(fill_w, track.height()));
            // Plan « dégradés conformes mockup » : l'efill « En cours » du comp est
            // `linear-gradient(90deg, var(--deep), var(--accent))` — dégradé réel ; les autres
            // états gardent leur couleur plate (vocabulaire board piné, hors périmètre).
            if epic.etat == TicketState::InProgress {
                crate::degrade::peindre_lineaire(
                    ui.ctx(),
                    &painter,
                    rect_fill,
                    90.0,
                    super::ACCENT_DEEP,
                    super::ACCENT,
                    2.0 * p,
                    crate::degrade::BLANC,
                );
            } else {
                painter.rect_filled(rect_fill, CornerRadius::same((2.0 * p).round() as u8), couleur);
            }
        }
        if resp.clicked() {
            etat.dock_epingle = false; // navigation vers la couche Sprint : l'épingle n'a plus d'objet.
            gestes.dock_carte = Some((epic.init_id, epic.epic_id));
        }
        y += h_carte + 8.0 * p;
    }

    etat.dock_survol = resp_tab.hovered() || dans_panel;
    if etat.dock_survol {
        ui.ctx().request_repaint(); // hover en cours : le panel suit le pointeur sans event disque.
    }
}

// --- Tests ---------------------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use bmad_core::{Cloture, ResumeSession, TicketEntry, TicketKind, TicketState, TicketTree};

    /// GRAD-7 (décision D1) — `shimmer_offset` pinné aux bornes CSS du comp
    /// (`@keyframes shimmer` : −100 % à 0 %, +100 % à 60 % puis maintien, cycle 2,4 s).
    #[test]
    fn grad7_shimmer_offset() {
        assert_eq!(shimmer_offset(0.0), -1.0, "u=0 : début du balayage");
        assert_eq!(shimmer_offset(0.3), 0.0, "milin du balayage");
        assert_eq!(shimmer_offset(0.6), 1.0, "u=0,6 : fin du balayage");
        assert_eq!(shimmer_offset(0.8), 1.0, "maintien après 60 %");
        assert_eq!(shimmer_offset(1.0), -1.0, "le cycle reboucle");
        // Linéaire entre les bornes.
        for i in 0..=12 {
            let u = 0.6 * i as f32 / 12.0;
            let attendu = -1.0 + 2.0 * (u / 0.6);
            assert!((shimmer_offset(u) - attendu).abs() < 1e-4, "linéaire en u={u}");
        }
    }

    /// Review #3 — câblage shimmer D1 pinné AU-DELÀ de la fonction pure : le cycle du comp
    /// (2,4 s), la division `t / cycle` ([`phase_shimmer`]) et la position de bande par phase
    /// ([`x_bande_shimmer`], portée = largeur du FILL pas du track). Sans ce test, trois
    /// régressions silencieuses (tempo, portée, gel) laissaient la suite verte.
    #[test]
    fn shimmer_cyclage_pine() {
        assert_eq!(SHIMMER_CYCLE_S, 2.4, "cycle du comp `animation:shimmer 2.4s infinite`");
        // Phase : t = 0 → 0 ; t = 0,6 × cycle → 0,6 (fin du balayage) ; recouvrement : t = 2,4 ≡ t = 0.
        assert_eq!(phase_shimmer(0.0), 0.0, "t=0 → phase 0");
        assert!((phase_shimmer(0.6 * SHIMMER_CYCLE_S) - 0.6).abs() < 1e-6, "t=0,6×cycle → phase 0,6");
        assert_eq!(phase_shimmer(SHIMMER_CYCLE_S), 1.0, "t=2,4 → phase 1 (recouvrement)");
        assert_eq!(shimmer_offset(phase_shimmer(0.0)), -1.0, "t=0 → offset −1");
        assert_eq!(shimmer_offset(phase_shimmer(0.6 * SHIMMER_CYCLE_S)), 1.0, "t=0,6×cycle → offset +1");
        assert_eq!(shimmer_offset(phase_shimmer(SHIMMER_CYCLE_S)), -1.0, "t=2,4 (recouvrement) → offset −1");
        // Position de bande par phase : fill_left + fill_w × offset — gauche du fill à t=0,
        // droite à 60 % du cycle, retour gauche au recouvrement.
        assert_eq!(x_bande_shimmer(100.0, 200.0, 0.0), -100.0, "t=0 : bande à fill_left − fill_w");
        assert_eq!(x_bande_shimmer(100.0, 200.0, 0.3 * SHIMMER_CYCLE_S), 100.0, "milieu du balayage : bande sur fill_left");
        assert_eq!(x_bande_shimmer(100.0, 200.0, 0.6 * SHIMMER_CYCLE_S), 300.0, "t=0,6×cycle : bande à fill_left + fill_w");
        assert_eq!(x_bande_shimmer(100.0, 200.0, SHIMMER_CYCLE_S), -100.0, "recouvrement : retour à gauche");
        // Portée = largeur du FILL (pas du track) : doubling fill_w double le débattement.
        assert_eq!(x_bande_shimmer(100.0, 400.0, 0.6 * SHIMMER_CYCLE_S), 500.0, "portée proportionnelle à fill_w");
    }
    use crate::rail::LigneSession;
    use crate::tickets_view::{ArbresDisque, ProgrammeArbre};

    fn entry(id: u32, state: TicketState) -> TicketEntry {
        TicketEntry {
            id,
            kind: TicketKind::Story,
            title: format!("Story {id}"),
            covers: vec![],
            plan_status: None,
            plan_chemin: None,
            state,
        }
    }

    fn arbre(init_id: u32, epic_id: u32, entries: Vec<TicketEntry>) -> ArbresDisque {
        ArbresDisque::Ok(vec![ProgrammeArbre {
            arbre: TicketTree {
                initiatives: vec![bmad_core::Initiative {
                    id: init_id,
                    slug: "init".into(),
                    title: "Initiative".into(),
                    epics: vec![bmad_core::Epic {
                        id: epic_id,
                        slug: "epic".into(),
                        title: "Épic".into(),
                        description: "Description du disque.".into(),
                        entries,
                    }],
                }],
            },
        }])
    }

    fn ligne(agent: &str, id: &str) -> LigneSession {
        LigneSession {
            id: id.to_owned(),
            nom: agent.to_owned(),
            resume: ResumeSession {
                id: id.to_owned(),
                agent: agent.to_owned(),
                modele: String::new(),
                date: "2026-12-27T10:00:00".into(),
                nb_messages: 1,
                tokens: 10,
                close: Cloture::NonCloturee,
            },
        }
    }

    fn membre(code: &str, name: &str) -> bmad_core::Membre {
        bmad_core::Membre {
            code: code.to_owned(),
            name: name.to_owned(),
            title: "Rôle".into(),
            skill: "skill".into(),
            module: "mod-test".into(),
            module_installe: true, // cast installé par défaut : le semis historique.
        }
    }

    /// Membre d'un module SANS record (cast custom) : non installé ⇒ jamais semé au boot.
    fn membre_custom(code: &str, name: &str) -> bmad_core::Membre {
        bmad_core::Membre {
            module_installe: false,
            ..membre(code, name)
        }
    }

    /// E14-REQ-01 — bornes de la salutation : 6–18 h = « Bonjour », sinon « Bonsoir ».
    #[test]
    fn salutation_bornes() {
        assert_eq!(salutation(0), "Bonsoir");
        assert_eq!(salutation(5), "Bonsoir");
        assert_eq!(salutation(6), "Bonjour");
        assert_eq!(salutation(12), "Bonjour");
        assert_eq!(salutation(17), "Bonjour");
        assert_eq!(salutation(18), "Bonsoir");
        assert_eq!(salutation(23), "Bonsoir");
    }

    /// Décision Gilles 2026-12-28 — le nom salué vient de la session OS (plus de constante
    /// « Gilles ») : majuscule initiale, suite verbatim ; sans source de nom, salutation seule
    /// (état honnête — jamais de nom inventé).
    #[test]
    fn titre_salutation_nom_de_session() {
        assert_eq!(titre_salutation("Bonjour", Some("gilles")), "Bonjour, Gilles");
        assert_eq!(titre_salutation("Bonsoir", Some("alice")), "Bonsoir, Alice");
        assert_eq!(titre_salutation("Bonjour", Some("jean-pierre")), "Bonjour, Jean-pierre");
        assert_eq!(titre_salutation("Bonjour", None), "Bonjour", "état honnête : pas de nom → pas de virgule");
        assert_eq!(titre_salutation("Bonjour", Some("")), "Bonjour");
        assert_eq!(titre_salutation("Bonjour", Some("  ")), "Bonjour", "blanc seul → état honnête (revue quick)");
    }

    #[test]
    fn majuscule_initiale_suite_verbatim() {
        assert_eq!(majuscule_initiale("gilles"), "Gilles");
        assert_eq!(majuscule_initiale("Gilles"), "Gilles");
        assert_eq!(majuscule_initiale("jean-pierre"), "Jean-pierre");
        assert_eq!(majuscule_initiale(""), "");
    }

    /// La résolution session ne panique jamais quelle que soit la machine ; le contenu dépend de
    /// l'environnement (la forme du titre est pinnée par `titre_salutation_nom_de_session`).
    #[test]
    fn nom_utilisateur_session_sans_panique() {
        let _ = nom_utilisateur_session();
    }

    /// Phase active dérivée de l'arbre (règle honnête du plan) : vide ⇒ None ; sans done ⇒
    /// Solution ; partiellement done ⇒ Implémentation ; toutes done ⇒ Rétro.
    #[test]
    fn phase_active_derivee_de_l_arbre() {
        assert_eq!(phase_active(0, 0), None, "arbre vide : aucune phase active");
        assert_eq!(phase_active(5, 0), Some(2), "stories sans done ⇒ Solution");
        assert_eq!(phase_active(5, 2), Some(3), "partiellement done ⇒ Implémentation");
        assert_eq!(phase_active(5, 5), Some(5), "toutes done ⇒ Rétro");
    }

    /// Hero : première story non done/non dropped dans l'ordre ; ref du tree ; état vide honnête.
    #[test]
    fn prochaine_story_premiere_non_finie() {
        let a = arbre(
            4,
            1,
            vec![entry(1, TicketState::Done), entry(2, TicketState::Dropped), entry(3, TicketState::Backlog)],
        );
        let h = prochaine_story(&a).expect("hero présent");
        assert_eq!(h.ref_str, "1.3");
        assert_eq!(h.epic_id, 1);
        assert_eq!(h.init_id, 4);

        // Tout fini (ou vide ou en erreur) ⇒ None — le hero passe en état honnête « — ».
        let b = arbre(4, 1, vec![entry(1, TicketState::Done)]);
        assert!(prochaine_story(&b).is_none());
        let c = ArbresDisque::Ok(vec![]);
        assert!(prochaine_story(&c).is_none());
        let d = ArbresDisque::Erreur(bmad_core::TreeError::ChampRequisManquant {
            fichier: std::path::PathBuf::from("x"),
            cle: "id",
        });
        assert!(prochaine_story(&d).is_none(), "arbre en erreur : jamais de hero inventé");
    }

    /// Stats sprint recomptées + protection division par zéro.
    #[test]
    fn stats_epic_recompte() {
        let entries = vec![
            entry(1, TicketState::Done),
            entry(2, TicketState::Done),
            entry(3, TicketState::InProgress),
            entry(4, TicketState::Review),
            entry(5, TicketState::Backlog),
        ];
        let s = stats_epic(&entries);
        assert_eq!((s.done, s.total, s.en_cours, s.en_revue, s.a_faire), (2, 5, 1, 1, 1));
        assert_eq!(s.pct, 40);
        let vide = stats_epic(&[]);
        assert_eq!(vide.pct, 0, "total 0 ⇒ pct 0, jamais de division");
    }

    /// État dérivé d'un épic (chip du dock) — vocabulaire board exact, jamais inventé.
    #[test]
    fn etat_epic_derive() {
        assert_eq!(etat_epic(&[]), TicketState::Backlog);
        assert_eq!(etat_epic(&[entry(1, TicketState::Done)]), TicketState::Done);
        assert_eq!(etat_epic(&[entry(1, TicketState::Done), entry(2, TicketState::Backlog)]), TicketState::Backlog);
        assert_eq!(
            etat_epic(&[entry(1, TicketState::Done), entry(2, TicketState::InProgress)]),
            TicketState::InProgress
        );
        assert_eq!(etat_epic(&[entry(1, TicketState::Done), entry(2, TicketState::Review)]), TicketState::Review);
        assert_eq!(etat_epic(&[entry(1, TicketState::Dropped)]), TicketState::Dropped);
    }

    /// INV-2 — dots sans preuve : vivantes vide ⇒ tous « Dispo », aucun accent ; un dot
    /// « En cours » exige une ligne vivante à preuve (id présent dans `vivantes`).
    #[test]
    fn dots_sans_preuve_tous_dispo() {
        let roster = vec![membre("a", "Alice"), membre("b", "Bob")];
        let sieges = semis_sieges(&roster);
        let lignes = vec![ligne("a", "led-a"), ligne("b", "led-b")];
        let cartes = cartes_table(&sieges, &roster, &lignes, &[]);
        assert!(cartes.iter().all(|c| !c.vivante), "vivantes vide ⇒ aucun dot En cours");
        assert_eq!(agents_en_cours(&lignes, &[]), 0);

        // Preuve moteur : vivantes contient l'id du ledger de Alice.
        let vivantes = vec![SessionVivante { cle: "k".into(), id: "led-a".into() }];
        let cartes = cartes_table(&sieges, &roster, &lignes, &vivantes);
        assert!(cartes[0].vivante && !cartes[1].vivante);
        assert_eq!(agents_en_cours(&lignes, &vivantes), 1);

        // Agents distincts : deux lignes vivantes du MÊME agent ⇒ 1.
        let lignes2 = vec![ligne("a", "led-a"), ligne("a", "led-a2")];
        let viv2 = vec![
            SessionVivante { cle: "k".into(), id: "led-a".into() },
            SessionVivante { cle: "k2".into(), id: "led-a2".into() },
        ];
        assert_eq!(agents_en_cours(&lignes2, &viv2), 1);
    }

    /// Contrat de `gestes.agent_clic` (demande Gilles 2026-12-28 — clic sur un agent → sa
    /// fenêtre de discussion) : la i-ème carte EST le i-ème MEMBRE ASSI (sièges résolus dans
    /// leur ordre, [`membres_assis`]) — le routage ouvre le membre d'index identique, jamais
    /// deviné (story « Rail nu, invitation chez soi » : sièges d'état).
    #[test]
    fn index_carte_eq_index_siege() {
        let roster: Vec<bmad_core::Membre> = (0..15).map(|i| membre(&format!("a{i}"), &format!("A{i}"))).collect();
        let sieges = semis_sieges(&roster);
        let cartes = cartes_table(&sieges, &roster, &[], &[]);
        for (i, c) in cartes.iter().enumerate() {
            assert_eq!(c.nom, roster[i].name, "la i-ème carte est le i-ème siège");
        }
    }

    /// Sièges d'état (story « Rail nu, invitation chez soi ») : semis = `roster.take(MAX_SEATS)`
    /// au boot/reset (SEED_BOOT — apparence de démarrage inchangée) ; un membre QUITTÉ le roster
    /// est écarté au rendu (siège absent ignoré, jamais inventé) ; l'assise suit la matrice.
    #[test]
    fn sieges_semis_pool_et_assise() {
        let roster: Vec<bmad_core::Membre> = (0..15).map(|i| membre(&format!("a{i}"), &format!("A{i}"))).collect();
        // Semis : 12 premiers codes, dans l'ordre du roster.
        let sieges = semis_sieges(&roster);
        assert_eq!(sieges.len(), MAX_SEATS);
        assert_eq!(sieges[0], "a0");
        assert_eq!(sieges[11], "a11", "take(MAX_SEATS) : les 12 premiers");
        // Roster plus petit que la capacité : tous assis, pool vide (état vide honnête).
        let petit = vec![membre("x", "X"), membre("y", "Y")];
        let sieges_petit = semis_sieges(&petit);
        assert_eq!(sieges_petit, vec!["x".to_string(), "y".to_string()]);
        assert!(codes_candidats(&petit, &sieges_petit).is_empty(), "tous assis ⇒ pool vide");
        // Pool = roster NON ASSI, ordre du roster (option A — jamais de guest inventé).
        let pool = codes_candidats(&roster, &sieges);
        assert_eq!(pool, vec!["a12".to_string(), "a13".to_string(), "a14".to_string()]);
        // Assise sur table NON pleine : le candidat rejoint la table (tuile + ellipse +
        // compteurs suivent au recompte — `cartes_table` recompte, `n` alimente l'ellipse).
        let mut sieges2 = semis_sieges(&roster[..10]); // 10 sièges : la place existe.
        assert!(asseoir(&mut sieges2, &roster, "a12"));
        assert_eq!(sieges2.len(), 11);
        assert!(codes_candidats(&roster, &sieges2).contains(&"a13".to_string()));
        // Garde MAX_SEATS : table pleine ⇒ le geste ne passe pas (pill FAINT sans hit, doublure).
        let mut pleins = semis_sieges(&roster); // 12 sièges = MAX_SEATS.
        assert!(!asseoir(&mut pleins, &roster, "a12"), "pleine : bloque");
        // Candidat inventé (hors roster) : jamais assis.
        assert!(!asseoir(&mut sieges2, &roster, "fantome"));
        // Déjà assis : un siège par membre.
        assert!(!asseoir(&mut sieges2, &roster, "a12"));
        // Membre absent du roster au rescan : siège ÉCARTÉ au rendu (jamais de tuile fantôme).
        let assis = membres_assis(&["x".to_string(), "parti".to_string()], &petit);
        assert_eq!(assis.len(), 1);
        assert_eq!(assis[0].code, "x", "le siège absent est écarté, l'ordre des autres tenu");
    }

    /// Semis raffiné (décision Gilles 2026-12-28) : seuls les membres de modules INSTALLÉS
    /// (bmod.toml) sèment la table ; les membres d'un module sans record (cast custom —
    /// Quinn/Rita/Leo) attendent dans le POOL : 9 assis + 3 candidats, forme du comp.
    #[test]
    fn semis_installe_seul_pool_custom() {
        let mut roster: Vec<bmad_core::Membre> = (0..9).map(|i| membre(&format!("a{i}"), &format!("A{i}"))).collect();
        roster.extend([
            membre_custom("quinn", "Quinn"),
            membre_custom("rita", "Rita"),
            membre_custom("leo", "Leo"),
        ]);
        let sieges = semis_sieges(&roster);
        assert_eq!(sieges.len(), 9, "seuls les 9 installés sèment");
        assert!(!sieges.contains(&"quinn".to_string()), "custom non semé");
        // Le pool porte exactement les 3 custom, dans l'ordre du roster.
        assert_eq!(
            codes_candidats(&roster, &sieges),
            vec!["quinn".to_string(), "rita".to_string(), "leo".to_string()]
        );
        // L'invitation les assied (la place existe) — l'assise n'exige pas `module_installe`.
        let mut sieges2 = sieges.clone();
        assert!(asseoir(&mut sieges2, &roster, "quinn"));
        assert_eq!(sieges2.len(), 10);
    }

    /// État vide du popover d'invitation (matrice POPOVER_EMPTY, option A) : microcopy honnête
    /// pinnée — aucune ligne candidat, aucun chiffre inventé. Roster VIDE (projet vide, table
    /// 0/12) ⇒ microcopy DISTINCTE décrivant l'état du disque — `W_POPOVER_VIDE` y serait faux
    /// (« déjà à la table » : mensonge à 0/12).
    #[test]
    fn popover_vide_microcopy_honnete() {
        assert_eq!(
            W_POPOVER_VIDE,
            "Aucun candidat au siège pour l'instant — les agents du disque sont déjà à la table."
        );
        assert!(!W_POPOVER_VIDE.chars().any(|c| c.is_ascii_digit()), "aucun chiffre inventé");
        assert_eq!(
            W_POPOVER_ROSTER_VIDE,
            "Aucun agent trouvé sur le disque pour l'instant."
        );
        assert!(!W_POPOVER_ROSTER_VIDE.contains("table"), "la description du disque ne prétend rien de la table");
        assert_ne!(W_POPOVER_ROSTER_VIDE, W_POPOVER_VIDE, "les deux états vides sont distincts");
    }

    /// Churn rescan + capacité (revue) : un membre ASSI qui quitte le roster libère sa place —
    /// la table RÉSOLUE compte < MAX_SEATS donc l'invitation passe (la pill affiche le compte
    /// résolu, elle reste clickable à juste titre) ; symétriquement la peinture ne dépasse
    /// JAMAIS la capacité (take(MAX_SEATS) dans `cartes_table`, garantie E14).
    #[test]
    fn sieges_churn_rescan_et_capacite_peinture() {
        let tous: Vec<bmad_core::Membre> = (0..13).map(|i| membre(&format!("a{i}"), &format!("A{i}"))).collect();
        // CAS 1 — « a0 » assis parti au rescan watcher : 12 sièges BRUTS mais compte RÉSOLU 11 →
        // l'invitation d'un membre du roster DOIT passer (sinon blocage silencieux contredisant
        // le « 11/12 » affiché).
        let mut sieges: Vec<String> = (0..12).map(|i| format!("a{i}")).collect();
        let roster: Vec<bmad_core::Membre> = tous.iter().filter(|m| m.code != "a0").cloned().collect();
        assert_eq!(membres_assis(&sieges, &roster).len(), MAX_SEATS - 1, "résolu < 12 malgré 12 sièges bruts");
        assert!(asseoir(&mut sieges, &roster, "a12"), "siège résolu libre : l'invitation passe");
        // CAS 2 — peinture bornée : 13 sièges RÉSOLUS (sièges bruts au-delà du cap) → la table
        // ne peint que MAX_SEATS cartes, jamais une tuile de trop.
        let sieges_surcap: Vec<String> = (0..13).map(|i| format!("a{i}")).collect();
        let cartes = cartes_table(&sieges_surcap, &tous, &[], &[]);
        assert_eq!(cartes.len(), MAX_SEATS, "peinture bornée à MAX_SEATS même avec 13 sièges résolus");
    }

    /// Capacité de lignes du corps du popover : plancher de `h_dispo / h_row` — au-delà du corps
    /// on s'arrête honnêtement (scroll en P4), aucune ligne peinte ni cliquable hors du popover.
    #[test]
    fn capacite_lignes_planche() {
        assert_eq!(capacite_lignes(84.0, 42.0), 2);
        assert_eq!(capacite_lignes(100.0, 42.0), 2, "plancher, pas d'arrondi vers le haut");
        assert_eq!(capacite_lignes(41.0, 42.0), 0, "une place manquante : aucune ligne");
        assert_eq!(capacite_lignes(0.0, 42.0), 0);
        assert_eq!(capacite_lignes(-50.0, 42.0), 0, "espace négatif : aucune ligne");
    }

    /// P8 (DEMO #22, 2026-12-28) — le corps du popover porte la hauteur des lignes PEINTES
    /// (candidats bornés à la capacité), jamais la capacité pleine : un seul candidat ouvrait un
    /// corps de N lignes vides. Défaut attrapé par la preuve visuelle, pas par les pins texte —
    /// le pin source garde l'invariant désormais.
    #[test]
    fn corps_popover_hauteur_des_candidats_non_de_la_capacite() {
        const DASH: &str = include_str!("dashboard.rs");
        assert!(
            DASH.contains("(candidates.len().min(n_lignes) as f32) * h_row"),
            "hauteur du corps = candidats bornés à la capacité, jamais la capacité pleine"
        );
    }

    /// Table ronde : plafond 12 sièges (capacité DESIGN.md) ; l'ellipse grandit avec les sièges
    /// dans ses bornes.
    #[test]
    fn table_plafond_12() {
        let roster: Vec<bmad_core::Membre> = (0..15).map(|i| membre(&format!("a{i}"), &format!("A{i}"))).collect();
        let sieges = semis_sieges(&roster);
        let cartes = cartes_table(&sieges, &roster, &[], &[]);
        assert_eq!(cartes.len(), MAX_SEATS, "capacité 12 max");
        let (rx, ry) = ellipse_rayons(20);
        assert!(rx <= 44.0 && ry <= 41.0, "rayons bornés DESIGN.md");
        let (rx8, ry8) = ellipse_rayons(8);
        assert!(rx8 > ellipse_rayons(4).0 && ry8 > ellipse_rayons(4).1, "l'ellipse grandit avec les sièges");
    }

    /// Glisse motion.slide v1 (unité languette+panel attenante) : caché = décalage largeur panel ;
    /// repos = 0 ; monotone entre les deux.
    #[test]
    fn dock_slide_offset_pins() {
        assert_eq!(dock_slide_offset(316.0, 1.0, 1.0), 0.0);
        assert_eq!(dock_slide_offset(316.0, 1.0, 0.0), 316.0);
        let mid = dock_slide_offset(316.0, 1.0, 0.5);
        assert!(mid > 0.0 && mid < 316.0, "monotone en progression");
    }

    /// Dock épics : N = épics NON done de l'initiative du hero ; sans hero ⇒ vide honnête ;
    /// description du tickets.toml citée telle quelle.
    #[test]
    fn dock_epics_non_done_seulement() {
        let a = arbre(2, 4, vec![entry(1, TicketState::Done), entry(2, TicketState::InProgress)]);
        let hero = prochaine_story(&a).expect("hero");
        let dock = epics_dock(&a, Some(&hero));
        assert_eq!(dock.len(), 1, "l'épic In Progress n'est pas done");
        assert_eq!(dock[0].etat, TicketState::InProgress);
        assert_eq!(dock[0].description, "Description du disque.");

        assert!(epics_dock(&a, None).is_empty(), "sans hero : dock vide honnête");
    }

    /// Format épinglé de la commande de reprise (hero « Copier la commande », E14-REQ-02).
    #[test]
    fn commande_reprise_format() {
        assert_eq!(commande_reprise("4.1"), "bmad-build-auto 4.1");
        assert_eq!(commande_reprise("12.10"), "bmad-build-auto 12.10");
    }

    /// Hub : wording du comp + mention « complète » au plafond.
    #[test]
    fn hub_stat_wording() {
        assert_eq!(hub_stat(3, 9), "3 travaillent · 9 à la table");
        assert_eq!(hub_stat(0, 12), "0 travaillent · 12 à la table — complète");
    }

    /// 2026-12-28 (demande Gilles) — clic sur un agent de la table ronde → sa fenêtre de
    /// discussion. Le câblage peinture → dispatch est pinné sur les deux fichiers (même discipline
    /// que `chip_demo_absent_du_code` : la peinture ne s'exerce pas headless ici — polices + mise
    /// en page complètes — ; le contrat d'index, lui, est testé pur par `index_carte_eq_index_siege`).
    #[test]
    fn clic_carte_agent_cable_de_bout_en_bout() {
        const DASH: &str = include_str!("dashboard.rs");
        const MAIN: &str = include_str!("main.rs");
        // 1. Peinture : chaque carte porte une cible clic (id par siège) et pose le geste ; le
        // popover d'invitation porte ses propres cibles (candidats, REQ-03).
        assert!(DASH.contains("Id::new((\"dash_carte_agent\", i))"), "la carte doit être interact() cliquable");
        assert!(DASH.contains("gestes.agent_clic = Some(i)"), "le clic doit poser le geste");
        assert!(DASH.contains("Id::new((\"dash_invopop_item\", i))"), "les candidats du popover sont cliquables");
        assert!(DASH.contains("gestes.inviter_agent = Some(code.clone())"), "le choix d'un candidat pose le geste");
        // 2. Dispatch : le geste se replie sur la surface RÉELLE du chat — définition + appel
        // (table ronde), zéro comportement parallèle ; l'assise passe par la garde pure.
        assert!(MAIN.contains("gestes_dash.agent_clic.take()"), "le geste doit être consommé au dispatch");
        assert!(MAIN.contains("dashboard::asseoir(&mut dash.sieges"), "l'assise passe par la garde pure");
        assert!(MAIN.matches("ouvrir_discussion_agent(").count() >= 2, "surface partagée : définition + table ronde");
        // 3. SEED_BOOT (revue) : le semis suit le rescan AU BOOT ET AU RESET DE PROJET — l'ordre
        // compte (un roster vide ne sème rien ; semer avant rescan sème le root précédent).
        let boot = MAIN.find("dash.rescanner(&racine_projet);").expect("rescan au boot");
        let semis_boot = MAIN.find("dash.semer_sieges();").expect("semis au boot");
        assert!(semis_boot > boot, "boot : semer APRÈS rescanner");
        let reset = MAIN.find("self.dash.rescanner(&self.racine_projet);").expect("rescan au reset");
        let semis_reset = MAIN.find("self.dash.semer_sieges();").expect("semis au reset");
        assert!(semis_reset > reset, "reset : semer APRÈS rescanner");
        // 4. `agent_clic` résout les sièges via la MÊME fonction pure que la peinture — jamais
        // `dash.roster.get(i)` en dur (index de siège ≠ index de roster après écart rescan).
        assert!(MAIN.contains("dashboard::membres_assis(&dash.sieges"), "agent_clic résout via la fonction pure");
        assert!(!MAIN.contains("dash.roster.get(i)"), "pas de résolution en dur du roster");
    }

    /// E14-REQ-03 — non-régression : le chip de DÉMO a disparu du code (Id + libellé pinnés).
    /// Refactor borné tracé au triage S1 (B10/V4, reprise à S2) : depuis que la signature
    /// face-pop ouvre toutes les fenêtres réelles (E14-REQ-04), main.rs porte légitimement des
    /// noms proches (`FP_KEYS_*`, `fp_open_pose`, `FACEPOP_*`) — le test ne pinse plus que
    /// l'Id et le libellé du chip de démo, jamais la mécanique de signature même.
    #[test]
    fn chip_demo_absent_du_code() {
        const MAIN: &str = include_str!("main.rs");
        assert!(!MAIN.contains("facepop_chip"), "l'Id du chip de démo doit avoir disparu");
        assert!(!MAIN.contains("Déclencher le face-pop"), "le libellé du chip de démo doit avoir disparu");
    }

    /// REQ-02 (story « Rail nu, invitation chez soi ») — le panneau Sessions et son sélecteur
    /// inline sont RETIRÉS du code : plus aucun chemin mort ni référence résiduelle (Note du
    /// ticket, risque high — « chercher dans le code les références résiduelles au panneau ou au
    /// sélecteur Sessions »). Aucune vue (Documents, Sprint, Agents, Réglages, palette Ctrl+K)
    /// ne peut plus lister de sessions ni proposer de sélecteur : les seules surfaces qui le
    /// faisaient ont disparu. Pinné depuis dashboard.rs — rail.rs/main.rs inclus bruts (aucune
    /// auto-référence), même idiome que `chip_demo_absent_du_code`.
    #[test]
    fn panneau_sessions_absent_du_code() {
        const RAIL: &str = include_str!("rail.rs");
        const MAIN: &str = include_str!("main.rs");
        for identifiant in [
            "peindre_panneau_sessions",
            "peindre_lignes_sessions",
            "peindre_selecteur",
            "GestesSessions",
            "entrer_selecteur",
            "set_nouvelle_active",
            "BoutonNouvelleConversation",
            "W_SESSIONS_VIDE",
            "W_RETOUR_SESSIONS",
            "W_NOUVELLE_CONVERSATION",
            "W_ROSTER_VIDE",
            "decision_clic_ligne",
            "chat_li_a_son_ledger",
        ] {
            assert!(!RAIL.contains(identifiant), "chemin mort résiduel dans rail.rs : {identifiant}");
            assert!(!MAIN.contains(identifiant), "chemin mort résiduel dans main.rs : {identifiant}");
        }
        // Aucun texte user-facing du rail ne cite le panneau retiré (dont le repli carte Chat).
        assert!(!RAIL.contains("au-dessus de Sessions"), "le repli carte Chat ne doit plus nommer le panneau retiré");
    }

    /// REQ-03 POPOVER_OPEN (matrice) — le popover s'ouvre au clic pill (toggle : re-clic =
    /// fermeture), se ferme au clic HORS popover (position pointeur globale — les clics tuiles ne
    /// sont pas avalés, pas de catcher : Design Notes), et la table pleine hit JAMAIS (pill FAINT
    /// sans geste). La peinture du dashboard ne s'exerce pas headless (discipline du fichier —
    /// polices + mise en page complètes) : le contrat est pinné sur les deux fichiers (même
    /// idiome que `clic_carte_agent_cable_de_bout_en_bout`).
    #[test]
    fn invopop_toggle_et_fermeture_cables() {
        const DASH: &str = include_str!("dashboard.rs");
        const MAIN: &str = include_str!("main.rs");
        // 1. Pill : geste posé seulement table NON pleine ; pleine ⇒ Sense::hover() (pas de clic).
        assert!(DASH.contains("if complete { Sense::hover() } else { Sense::click() }"), "pill pleine : aucun hit (matrice)");
        assert!(DASH.contains("if !complete && resp_inv.clicked()"), "le geste inviter ne part que table non pleine");
        assert!(DASH.contains("gestes.inviter = true;"), "le clic pill pose le geste");
        // 2. Toggle : re-clic pill = fermeture (dispatch shell — état seul, zéro moteur).
        assert!(MAIN.contains("dash.invopop_ouvert = !dash.invopop_ouvert;"), "re-clic pill : toggle");
        // 3. Clic HORS popover (ni popover ni pill) = fermeture ; geste brut, aucun widget capturé.
        assert!(DASH.contains("let clic_hors = ui.input(|i| i.pointer.primary_clicked())"), "fermeture par position pointeur globale");
        assert!(DASH.contains("!rect_pop.contains(pt) && !rect_inv.contains(pt)"), "hors = ni popover ni pill");
        assert!(DASH.contains("etat.invopop_ouvert = false;"), "le clic hors referme l'état");
        // 4. Géométrie comp `.invopop` (cockpit-flux-conversation.html) : 250 px, radius 13, pad 9.
        assert!(DASH.contains("let w_pop = 250.0 * p;"), "largeur comp 250 px");
        assert!(DASH.contains("CornerRadius::same((13.0 * p).round() as u8)"), "radius comp 13");
        assert!(DASH.contains("let pad_pop = 9.0 * p;"), "pad comp 9");
    }

    /// INV-1 ZERO_TOKEN (matrice) — les clics pill + lignes popover n'émettent AUCUNE requête
    /// modèle : le dispatch d'invitation ne fait que basculer l'état local (toggle, assise par la
    /// garde PURE `asseoir`, fermeture). Le périmètre est pinné entre les marqueurs du dispatch :
    /// aucune émission ni commande moteur entre le bras `inviter` et le bras `agent_clic`. Les
    /// clics rail sont de même nature par construction — `NavState::ouvrir_couche` ne pousse
    /// qu'une couche de pile (zéro accès moteur), exercé headless par les tests nav.
    /// Preuve empirique jointe : journal moteur muet (`_bmad-output/evidence-rail-nu/`).
    #[test]
    fn invitation_zero_emission_moteur() {
        const MAIN: &str = include_str!("main.rs");
        let debut = MAIN.find("if gestes_dash.inviter {").expect("bras inviter présent au dispatch");
        let fin = MAIN.find("gestes_dash.agent_clic.take()").expect("bras agent_clic après l'invitation");
        assert!(fin > debut, "ordre du dispatch : inviter puis inviter_agent puis agent_clic");
        let zone = &MAIN[debut..fin];
        assert!(!zone.contains("engine_tx"), "zéro requête modèle : aucune émission dans les bras d'invitation");
        assert!(!zone.contains("EngineCommand"), "aucune commande moteur construite dans les bras d'invitation");
        assert!(zone.contains("dash.invopop_ouvert = !dash.invopop_ouvert;"), "toggle d'état seul");
        assert!(zone.contains("dashboard::asseoir(&mut dash.sieges"), "assise par la garde pure");
    }
}
